const sub=(title,items,row)=>{const box=el('div',null,'sub');if(!items.length)return box;box.append(el('h3',title));const u=el('ul');items.forEach(x=>u.append(row(x)));box.append(u);return box};
const pair=(name,value,cls)=>{const e=el('li',null,'pair');e.append(el('span',name),el('span',value,cls));return e};
const bar=(name,n,max,value,cls)=>{const row=el('li',null,'bar'),b=el('i');b.style.width=Math.min(100,100*n/(max||1))+'%';if(cls)b.className=cls;row.append(el('span',name||t('other')),b,el('span',value));return row};
const button=(label,onclick)=>{const b=el('button',label);b.type='button';b.onclick=onclick;return b};

function editTx(book,r){const f=$('txform');f.dataset.api='money_edit';f.elements.id.value=r.id;
 for(const k of ['type','date','amount','category','note','account'])f.elements[k].value=r[k];
 f.elements.book.value=book;f.elements.book.disabled=true;$('txsubmit').textContent=t('saveEdit');$('txcancel').hidden=false;
 f.closest('details').open=true;f.elements.amount.focus()}

function moneyRow(m){
 const e=el('li',null,'book'),rest=m.income-m.expense;
 e.append(el('span',m.book),el('b',money(rest),rest<0?'minus':''),el('small',t('in')+money(m.income),'plus'),el('small',t('out')+money(m.expense),'minus'));
 if(m.budget){const left=m.budget-m.expense;e.append(el('small',t('budget')+money(left),left<0?'minus':''))}
 if(m.unreadable.length)e.append(el('p',t('unreadable')+m.unreadable.join(', '),'warn'));
 const open=new Set([...document.querySelectorAll('details[data-key][open]')].map(d=>d.dataset.key));
 const max=list=>list.length?list[0][1]:0;
 e.append(
  sub(t('accounts'),m.accounts.length?[...m.accounts,[t('worth'),m.worth]]:[],([n,v])=>pair(n,money(v),v<0?'minus':'')),
  sub(t('goals'),m.goals,g=>bar(g.name,Math.max(g.saved,0),g.target,money(g.saved)+' / '+money(g.target))),
  sub(t('bills'),m.bills,b=>{const li=pair(b.name+', '+day(b.due),money(b.amount),!b.paid&&b.due<=today?'minus':'');
   li.append(b.paid?el('small',t('paid')):button(t('recordBill'),()=>send('money',{book:m.book,type:'expense',date:today,amount:b.amount,category:b.category,note:b.name,account:b.account})));return li}),
  sub(t('budgets'),m.limits,([c,spent,limit])=>bar(c,spent,limit,money(spent)+' / '+money(limit),spent>limit?'over':'')),
  sub(t('spending'),m.categories.slice(0,6),([c,n])=>bar(c,n,max(m.categories),money(n))),
  sub(t('sources'),m.sources.slice(0,6),([c,n])=>bar(c,n,max(m.sources),money(n))));
 const top=Math.max(...m.trend.map(x=>Math.max(x[1],x[2])));
 if(top){const d=el('details');d.dataset.key=m.book+'trend';d.append(el('summary',t('trend')));
  const u=el('ul');m.trend.forEach(([mo,i,o])=>{u.append(bar(mo+' '+t('in').trim(),i,top,money(i),'in'),bar(mo+' '+t('out').trim(),o,top,money(o),'over'))});d.append(u);e.append(d)}
 if(m.rows.length){const d=el('details');d.dataset.key=m.book+'rows';d.append(el('summary',t('transactions')+' ('+m.rows.length+')'));
  const u=el('ul');m.rows.forEach(r=>{const li=pair(day(r.date)+' '+(r.note||r.category),(r.type==='expense'?'−':r.type==='income'?'+':'⇄')+money(r.amount),r.type==='expense'?'minus':r.type==='income'?'plus':'');
   li.append(el('small',[r.category,r.account].filter(Boolean).join(r.type==='transfer'?' ← ':', ')));
   const a=el('div',null,'actions');a.append(button(t('edit'),()=>editTx(m.book,r)),button(t('del'),()=>{if(confirm(t('confirmDel')))send('money_delete',{id:r.id})}));li.append(a);u.append(li)});d.append(u);e.append(d)}
 e.querySelectorAll('details').forEach(d=>d.open=open.has(d.dataset.key));
 const a=el('div',null,'actions');a.append(button(t('report'),async()=>{if(await send('report',{book:m.book,month:m.month}))$('msg').textContent=t('reportSaved')+m.month+'.md'}));e.append(a);
 return e}
