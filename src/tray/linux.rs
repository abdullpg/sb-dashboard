use super::{icon_rgba, menu, App};
use crate::die;
use ksni::{blocking::TrayMethods, menu::StandardItem, MenuItem};

struct Tray { app: App, lang: String }

impl ksni::Tray for Tray {
    fn id(&self) -> String { "sb-dashboard".into() }
    fn title(&self) -> String { "Second Brain".into() }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let mut data = icon_rgba();
        data.chunks_exact_mut(4).for_each(|p| p.rotate_right(1)); // RGBA -> ARGB
        vec![ksni::Icon { width: 32, height: 32, data }]
    }
    fn activate(&mut self, _x: i32, _y: i32) { self.app.run(super::Action::Open) }
    fn menu(&self) -> Vec<MenuItem<Self>> {
        menu(&self.lang).into_iter().map(|entry| match entry {
            Some((action, label)) => StandardItem {
                label: label.into(),
                activate: Box::new(move |t: &mut Tray| t.app.run(action)),
                ..Default::default()
            }.into(),
            None => MenuItem::Separator,
        }).collect()
    }
}

pub(super) fn run(app: App, lang: &str) {
    let tray = Tray { app, lang: lang.into() };
    let _handle = tray.spawn().unwrap_or_else(|m| die(format!("tray: {m}")));
    loop { std::thread::park() }
}
