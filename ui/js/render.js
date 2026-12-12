async function load(){
 const d=await (await fetch('/api/state')).json();
 if(d.error){$('msg').textContent=d.error;return}
 currency=d.currency;
 if(!localStorage.lang&&lang!==d.lang&&TEXT[d.lang]){lang=d.lang;translate()}
 const only=document.body.classList.contains('today'),dueOf=x=>(x.text.match(/📅 (\S+)/)||[])[1];
 list($('tasks'),only?d.tasks.filter(x=>!x.done&&dueOf(x)<=today):d.tasks,x=>{const e=el('li'),l=el('label'),c=el('input');c.type='checkbox';c.checked=x.done;c.onchange=()=>send('toggle',{n:x.n,line:x.line});
  const due=dueOf(x);e.className=x.done?'done':due<=today?'late':'';
  const projects=[...x.text.matchAll(/\[\[([^\]]+)\]\]/g)].map(m=>m[1]);
  l.append(c,el('div'));l.lastChild.append(el('span',x.text.replace(/\[\[[^\]]+\]\]|[📅✅] \d{4}-\d\d-\d\d/gu,'').trim()));
  const meta=[...projects,due&&day(due)].filter(Boolean).join(', ');if(meta)l.lastChild.append(el('small',meta));
  const a=el('div',null,'actions small');a.append(button(t('edit'),()=>{const next=prompt(t('edit'),x.text);if(next!==null&&next!==x.text)send('task_edit',{n:x.n,line:x.line,text:next})}),
   button(t('del'),()=>{if(confirm(x.text+'\n'+t('confirmDel')))send('task_delete',{n:x.n,line:x.line})}));
  e.append(l,a);return e},t(only?'noTaskToday':'noTask'));
 list($('money'),d.money,moneyRow,'');
 const sel=document.querySelector('[name=book]');if(!sel.options.length)d.money.forEach(m=>sel.add(new Option(m.book)));
 const options=(id,values)=>{$(id).textContent='';[...new Set(values)].filter(Boolean).forEach(v=>$(id).append(new Option(v,v)))};
 const accounts=d.money.flatMap(m=>m.accounts.map(a=>a[0]));options('accounts',accounts);
 options('categories',d.money.flatMap(m=>[...m.categories,...m.sources,...m.limits].map(c=>c[0])).concat(accounts));
 document.querySelectorAll('.src').forEach(e=>e.remove());
 d.sections.filter(s=>s.items.length).forEach(s=>{const box=el('section',null,'src all'),u=el('ul');box.append(el('h2',s.title),u);$('left').append(box);list(u,s.items,note,'')});
 const empty=d.sections.filter(s=>!s.items.length).map(s=>s.title);
 if(empty.length)$('left').append(el('p',t('stillEmpty')+empty.join(', '),'src all soft'));
 $('inboxtitle').textContent='Inbox'+(d.inbox_count?' ('+d.inbox_count+')':'');
 list($('inbox'),d.inbox,inboxRow,t('inboxEmpty'));
 list($('priorities'),d.priorities,p=>el('li',p),t(d.daily?'noPrio':'noDaily'));$('daily').hidden=d.daily;
 list($('recent'),d.recent,note,t('noNotes'));
}
