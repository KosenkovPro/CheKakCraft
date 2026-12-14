const shelf='library', updates='updates'
let inventory={local:{},external:{}},libraryError='',checking=false
const operations=new Map(),reports=new Map()
const installed=id=>inventory.local[id]?.current||inventory.subsystem?.[id]
const managedIds=()=>Object.keys(inventory.local).filter(id=>installed(id)&&appById(id)?.windows_x64?.kind!=='installer')
const manageBtn=(id,task,text,cls='outline')=>`<button class="${cls}" data-manage="${task}" data-id="${id}" ${operations.has(id)?'disabled':''}>${text}</button>`
function switchBtn(id,key,label){
 const enabled=inventory.local[id]?.[key]
 return manageBtn(id,key,label+' · '+(enabled?tr('on'):tr('off')),enabled?'on':'outline')
}
function controls(a){
 const id=a.id,s=inventory.local[id]||{},current=s.current,kind=a.windows_x64?.kind
 if(kind==='wsl'){
  const version=inventory.subsystem?.[id]
  return '<div class="manage"><p>Ubuntu · WSLg '+escapeText(version||'')+'</p><div class="row">'+(version?manageBtn(id,'launch',tr('launch'),'primary'):'')+manageBtn(id,'install',version?tr('updateApt'):tr('installWsl'),version?'outline':'primary')+manageBtn(id,'verify',tr('version'))+'</div><small>'+escapeText(localMessage(operations.get(id)||reports.get(id)||''))+'</small></div>'
 }
 if(kind==='installer')return current?"<div class=\"manage\"><p>"+tr('installed')+" · "+escapeText(current.tag)+'</p><div class="row">'+manageBtn(id,'launch',tr('launch'),'primary')+manageBtn(id,'folder',tr('folder'))+manageBtn(id,'verify',tr('verify'))+'</div><small>'+escapeText(localMessage(reports.get(id)||''))+'</small></div>':''
 if(!a.exe)return ''
 if(s.archived)return manageBtn(id,'restore',tr('restore'))+'<small>'+escapeText(localMessage(reports.get(id)||''))+'</small>'
 const main=current?
   manageBtn(id,'launch',tr('launch'),'primary')+manageBtn(id,'folder',tr('folder'))+manageBtn(id,'verify',tr('verify'))+manageBtn(id,'archive',tr('archive'))+
   manageBtn(id,'check',tr('check'))+
   (s.pinned?'':manageBtn(id,'update',tr('update')))+
   (s.previous?manageBtn(id,'rollback',tr('rollback')+" "+escapeText(s.previous.tag)):''):
   manageBtn(id,'install',tr('portable'),'primary')+manageBtn(id,'location',tr('choose'))
 return `<div class="manage"><p>${current?tr('installed')+" · "+escapeText(current.tag):tr('installHint')}</p>
 <small>${escapeText(s.location||inventory.root||"")}</small><div class="row">${main}</div><div class="row">
 ${current?switchBtn(id,'auto',tr('autoUpdate'))+switchBtn(id,'pin',tr('pin')):''}
 ${switchBtn(id,'agent',tr('allowMcp'))}</div>
 <small>${escapeText(localMessage(operations.get(id)||reports.get(id)||''))}</small></div>`
}
function libraryPage(q){
 const match=a=>a&&(!license.value||a.license===license.value)&&(!q||[a.name,a.description,tr(a.category),a.alternative].join(' ').toLowerCase().includes(q))
 const owned=apps.filter(a=>installed(a.id)&&match(a))
 const archived=Object.keys(inventory.local).filter(id=>inventory.local[id].archived).map(appById).filter(match)
 const detected=Object.keys(inventory.external).map(appById).filter(match)
 const row=a=>`<article class="panel library-row"><div class="row"><img class="app" src="fallback/${a.icon}.svg" alt=""><h3>${a.name}</h3>
 <button class="outline push" data-detail="${a.id}">${tr('details')}</button></div>${controls(a)}</article>`
 const markup=`<div class="title"><h2>${tr('owned')} · ${owned.length}</h2>
 <button class="push" data-library="location">${tr('newFolder')}</button><button data-library="refresh">${tr('refresh')}</button>
 <button class="outline" data-library="check" ${checking?'disabled':''}>${checking?tr('checking'):tr('checkAll')}</button></div>
 <p>${escapeText(localMessage(libraryError)||inventory.root||'')}</p>
 ${section===updates?"<p>"+tr('checkHint')+"</p>":''}
 ${section===updates?"<div class=\"row panel\"><button data-sync>"+tr('syncCatalog')+"</button><button data-version>"+tr('checkLauncher')+"</button></div>":''}
 ${owned.map(row).join('')||"<p class=\"panel\">"+tr('libraryHint')+"</p>"}
 ${section===shelf&&archived.length?heading(tr('archived')+" · "+archived.length)+archived.map(row).join(''):''}
 ${section===shelf&&platformKey==='windows_x64'?heading(tr('detected')+" · "+detected.length)+"<p>"+tr('registryHint')+"</p>"+detected.map(a=>`<div class="row panel"><b>${a.name}</b><small>${escapeText(inventory.external[a.id])}</small><button class="outline push" data-detail="${a.id}">${tr('details')}</button></div>`).join(''):''}`
 if(!libraryAnchor?.isConnected||lastLibrary!==markup){
  result.innerHTML=markup
  lastLibrary=markup
  libraryAnchor=result.firstElementChild
 }
}
let lastLibrary='',libraryAnchor,inventoryRequest=0
async function refreshInventory(redraw=true){
 if(!api)return
 const request=++inventoryRequest
 try{
  const fresh=await api.core.invoke('inventory')
  if(request!==inventoryRequest)return
  if(fresh?.local){inventory=fresh;libraryError=''}
 }catch(error){if(request!==inventoryRequest)return;libraryError=String(error)}
 if(redraw&&[shelf,updates].includes(section))render()
}
async function operate(id,action,background=false){
 if(!api||operations.has(id))return
 const enabled=!inventory.local[id]?.[action]
 if(action==='install'&&appById(id).windows_x64?.kind==='wsl'&&!confirm(tr('confirmWsl')))return
 if(action==='agent'&&enabled&&!confirm(tr('allowAgent')+" "+appById(id).name+" "+tr('noConfirm')))return
 if(action==='archive'&&!confirm(tr('confirmArchive')))return
 if(action==='rollback'&&!confirm(tr('confirmRollback')))return
 if(!background){
  dlg.close()
  if(action==='install')openSection(shelf)
 }
 operations.set(id,action==='install'?'verifying':'working')
 if(!background&&action==='install')detail(appById(id))
 if(!background&&[shelf,updates].includes(section))render()
 try{
  const msg=await api.core.invoke('manage',{id,action,enabled})
  reports.set(id,msg)
 }catch(e){reports.set(id,String(e))}
 operations.delete(id)
 if(!background)await refreshInventory(false)
 if(!background&&[shelf,updates].includes(section))render()
 if(!background&&action!=='launch'&&action!=='folder'){
  if(dlg.open&&dlg.querySelector('[data-manage]')?.dataset.id===id)detail(appById(id))
  else if(!dlg.open&&![shelf,updates].includes(section))detail(appById(id))
 }else if(!background&&reports.get(id)!==nativeOpened)alert(localMessage(reports.get(id)))
}
async function checkAll(scheduled,initial=false){
 if(checking)return
 checking=true
 if(!initial)await refreshInventory()
 try{
  const ids=managedIds()
  async function checkNext(){
   while(ids.length){
    const id=ids.shift()
    await operate(id,scheduled?'scheduled':'check',true)
   }
  }
  await Promise.all([checkNext(),checkNext(),checkNext()])
 }
 finally{checking=false;await refreshInventory()}
}
document.addEventListener('click',e=>{
 const el=e.target.closest('[data-manage],[data-library]')
 if(!el)return
 if(el.dataset.library==='location'){
  if(operations.size||[...tasks.values()].some(t=>!t.done&&!t.error))return alert(tr('wait'))
  return api.core.invoke('choose_library').then(()=>refreshInventory()).catch(e=>alert(localMessage(String(e))))
 }
 if(el.dataset.library==='refresh')return refreshInventory()
 if(el.dataset.library==='check')return checkAll(false)
 operate(el.dataset.id,el.dataset.manage)
})
function monitor(){
 checkAll(true,true)
 setInterval(()=>checkAll(true),6*60*60*1000)
 setInterval(()=>{
  for(const [id,message] of reports)if(message===nativeWaiting&&inventory.local[id]?.auto&&!inventory.local[id]?.pinned)operate(id,'scheduled',true).then(()=>refreshInventory())
 },60000)
 window.addEventListener('focus',()=>refreshInventory())
}
