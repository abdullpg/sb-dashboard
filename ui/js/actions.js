const TO={task:'toTask',knowledge:'knowledge',research:'research',writing:'writing',archive:'archive'};
function inboxRow(x){const e=el('li'),a=el('div',null,'actions');e.append(el('pre',x.preview));
 for(const [to,key] of Object.entries(TO)){const b=el('button',t(key));b.type='button';b.onclick=()=>{
   let title='';
   if(!['task','archive'].includes(to)){title=prompt(t('noteTitle'),x.preview.split('\n')[0].slice(0,60));if(title===null)return}
   send('inbox',{name:x.file,to,title})};a.append(b)}
 e.append(a);return e}
function view(v){document.body.classList.toggle('today',v==='today');localStorage.view=v;
 document.querySelectorAll('[data-view]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.view===v))}
document.querySelectorAll('[data-view]').forEach(b=>b.onclick=()=>{view(b.dataset.view);load()});
let timer;$('q').oninput=()=>{clearTimeout(timer);timer=setTimeout(async()=>{const q=$('q').value.trim();$('found').hidden=!q;if(!q)return;
 const r=await (await fetch('/api/search',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({q})})).json();
 if(q===$('q').value.trim())list($('results'),r.results,x=>{const li=el('li'),link=el('a',x);link.href='#';link.onclick=ev=>{ev.preventDefault();openFile(x.replace(/:\d+: [\s\S]*$/,''))};li.append(link);return li},t('noMatch'))},200)};
const setTheme=v=>{localStorage.theme=v;if(v)document.documentElement.dataset.theme=v;else delete document.documentElement.dataset.theme};
$('theme').onchange=e=>setTheme(e.target.value);setTheme($('theme').value=localStorage.theme||'');
$('lang').onchange=e=>{localStorage.lang=lang=e.target.value;translate();load();loadUpdates();if($('history').open)loadHistory()};
addEventListener('keydown',e=>{const typing=/INPUT|TEXTAREA|SELECT/.test(e.target.tagName);
 if(e.key==='n'&&!e.ctrlKey&&!e.metaKey&&!typing){e.preventDefault();document.querySelector('.capture textarea').focus()}
 if(e.key==='/'&&!typing){e.preventDefault();$('q').focus()}
 if(e.key==='Escape'&&e.target===$('q')){$('q').value='';$('found').hidden=true}});
/* diff baris (LCS); file template kecil, jadi O(n*m) cukup */
function diff(a,b){const x=a?a.replace(/\r/g,'').split('\n'):[],y=b.split('\n'),n=Array.from({length:x.length+1},()=>new Array(y.length+1).fill(0));
 for(let i=x.length-1;i>=0;i--)for(let j=y.length-1;j>=0;j--)n[i][j]=x[i]===y[j]?n[i+1][j+1]+1:Math.max(n[i+1][j],n[i][j+1]);
 const out=el('pre',null,'diff');let i=0,j=0;
 while(i<x.length||j<y.length){if(x[i]===y[j]&&i<x.length){out.append(el('span','  '+x[i]+'\n'));i++;j++}
  else if(j<y.length&&(i>=x.length||n[i][j+1]>=n[i+1][j])){out.append(el('span','+ '+y[j++]+'\n','plus'))}
  else out.append(el('span','- '+x[i++]+'\n','minus'))}
 return out}
const STATE={new:'stNew',update:'stUpdate',conflict:'stConflict'};
async function loadUpdates(){
 const items=await (await fetch('/api/updates')).json();if(!Array.isArray(items))return;
 $('updates').hidden=!items.length;$('updatestitle').textContent=t('updates')+' ('+items.length+')';
 list($('updatelist'),items,u=>{const e=el('li',u.file),d=el('details'),actions=el('div',null,'actions');e.append(el('small',t(STATE[u.state])));
  d.append(el('summary',t('view')),diff(u.current,u.next));
  for(const [choice,key] of [['apply','apply'],['keep','keep']]){const b=el('button',t(key));b.type='button';b.onclick=async()=>{
    if(choice==='apply'&&!confirm(u.file+'\n'+t('confirmApply')))return;
    await send('update',{file:u.file,choice,current:u.current});loadUpdates()};actions.append(b)}
  e.append(d,actions);return e},'')}
async function send(api,body){
 try{const r=await fetch('/api/'+api,{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
  let error='';if(!r.ok){error=(await r.json()).error;if(lang==='id')error=ERR_ID[error]||error}
  $('msg').textContent=error;await load();return r.ok}
 catch{$('msg').textContent=t('down');return false}
}
$('txform').addEventListener('reset',()=>{const f=$('txform');f.dataset.api='money';f.elements.book.disabled=false;f.elements.id.value='';$('txcancel').hidden=true;$('txsubmit').textContent=t('record');setTimeout(()=>f.elements.date.value=today)});
document.querySelectorAll('form').forEach(f=>f.onsubmit=async e=>{e.preventDefault();
 if(await send(f.dataset.api,Object.fromEntries(new FormData(f)))){f.reset();if(f.elements.date)f.elements.date.value=today}});
document.querySelector('[name=date]').value=today;
translate();view(localStorage.view||'all');
if(location.hash==='#today')view('today');
if(location.hash==='#capture')document.querySelector('.capture textarea').focus();
addEventListener('focus',load);load();loadUpdates();
