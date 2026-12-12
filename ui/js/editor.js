let opened=null;
async function openFile(path){
 const r=await fetch('/api/open',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({path})}),d=await r.json();
 if(!r.ok){$('msg').textContent=lang==='id'?ERR_ID[d.error]||d.error:d.error;return}
 opened=d;$('editorpath').textContent=d.path;$('editortext').value=d.content;$('editormsg').textContent='';$('editor').showModal()}
const dirty=()=>opened&&$('editortext').value!==opened.content.replace(/\r\n/g,'\n');
function closeEditor(){if(dirty()&&!confirm(t('unsaved')))return;opened=null;$('editor').close()}
$('editorclose').onclick=closeEditor;
$('editor').addEventListener('cancel',e=>{e.preventDefault();closeEditor()});
$('editorsave').onclick=async()=>{
 const crlf=opened.content.includes('\r\n'),content=crlf?$('editortext').value.replace(/\n/g,'\r\n'):$('editortext').value;
 const r=await fetch('/api/write',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({path:opened.path,content,expected:opened.content})});
 if(!r.ok){const m=(await r.json()).error;$('editormsg').textContent=lang==='id'?ERR_ID[m]||m:m;return}
 opened=null;$('editor').close();load()};
$('settings').onclick=()=>openFile('80_System/dashboard.toml');
const ACTION={edit:'edited',move:'moved'},ACTION_ID={edit:'diubah',move:'dipindah'};
async function loadHistory(){
 const items=await (await fetch('/api/history')).json();if(!Array.isArray(items))return;
 list($('historylist'),items,v=>{const li=el('li',v.path);li.append(el('small',v.time+', '+(lang==='id'?ACTION_ID:ACTION)[v.action]));
  const a=el('div',null,'actions');a.append(button(t('restore'),async()=>{if(confirm(v.path+'\n'+t('confirmRestore'))&&await send('restore',{id:v.id}))loadHistory()}));li.append(a);return li},t('noNotes'))}
$('history').ontoggle=()=>{if($('history').open)loadHistory()};
