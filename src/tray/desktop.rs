use super::{icon_rgba, menu, App};
use crate::die;
use tao::{event::{Event, StartCause}, event_loop::{ControlFlow, EventLoopBuilder}};
use tray_icon::{menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem}, Icon, TrayIconBuilder};

pub(super) fn run(app: App, lang: &str) {
    let event_loop = EventLoopBuilder::<MenuEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event| { let _ = proxy.send_event(event); })));

    let tray_menu = Menu::new();
    let mut actions = Vec::new();
    for entry in menu(lang) {
        let added = match entry {
            Some((action, label)) => {
                let item = MenuItem::new(label, true, None);
                actions.push((item.id().clone(), action));
                tray_menu.append(&item)
            }
            None => tray_menu.append(&PredefinedMenuItem::separator()),
        };
        added.unwrap_or_else(|m| die(format!("tray menu: {m}")));
    }

    let mut _tray = None;
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            // ikon dibuat setelah event loop jalan (syarat macOS)
            Event::NewEvents(StartCause::Init) => {
                let icon = Icon::from_rgba(icon_rgba(), 32, 32).unwrap_or_else(|m| die(m));
                _tray = Some(TrayIconBuilder::new()
                    .with_menu(Box::new(tray_menu.clone()))
                    .with_tooltip("Second Brain")
                    .with_icon(icon)
                    .build()
                    .unwrap_or_else(|m| die(format!("tray: {m}"))));
            }
            Event::UserEvent(ev) => {
                if let Some((_, a)) = actions.iter().find(|(id, _)| *id == ev.id) { app.run(*a) }
            }
            _ => {}
        }
    })
}
