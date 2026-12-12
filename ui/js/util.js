const $=id=>document.getElementById(id);
const money=n=>new Intl.NumberFormat(locale(),{style:'currency',currency,maximumFractionDigits:0}).format(n);
const today=new Date().toLocaleDateString('sv');
const el=(tag,text,cls)=>{const e=document.createElement(tag);if(text!=null)e.textContent=text;if(cls)e.className=cls;return e};
function list(ul,items,row,empty){ul.textContent='';items.forEach(x=>ul.append(row(x)));if(!items.length)ul.append(el('li',empty,'empty'))}
const day=d=>/^\d{4}-\d\d-\d\d$/.test(d)?new Date(d+'T00:00').toLocaleDateString(locale(),{day:'numeric',month:'short',year:d.startsWith(today.slice(0,4))?undefined:'numeric'}):d;
const status=s=>lang==='id'?STATUS_ID[s]||s:s;
const note=x=>{const e=el('li'),name=el('a',x.name);name.href='#';name.onclick=ev=>{ev.preventDefault();openFile(x.path)};e.append(name);const sub=[status(x.status),x.next&&t('next')+x.next,x.deadline&&t('deadline')+day(x.deadline)].filter(Boolean).join(', ');e.append(el('small',sub||x.path));return e};
