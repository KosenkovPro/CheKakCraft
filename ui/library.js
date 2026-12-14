const shelf='Библиотека', updates='Обновления'
let inventory={local:{},external:{}},libraryError='',checking=false
const operations=new Map(),reports=new Map()
const installed=id=>inventory.local[id]?.current||inventory.subsystem?.[id]
const managedIds=()=>Object.keys(inventory.local).filter(id=>installed(id)&&appById(id)?.windows_x64?.kind!=='installer')
const manageBtn=(id,task,text,cls='outline')=>`<button class="${cls}" data-manage="${task}" data-id="${id}" ${operations.has(id)?'disabled':''}>${text}</button>`
function switchBtn(id,key,label){
 const enabled=inventory.local[id]?.[key]
 return manageBtn(id,key,label+' · '+(enabled?'Вкл':'Выкл'),enabled?'on':'outline')
}
function controls(a){
 const id=a.id,s=inventory.local[id]||{},current=s.current,kind=a.windows_x64?.kind
 if(kind==='wsl'){
  const version=inventory.subsystem?.[id]
  return '<div class="manage"><p>Ubuntu · WSLg '+escapeText(version||'')+'</p><div class="row">'+(version?manageBtn(id,'launch','Запустить','primary'):'')+manageBtn(id,'install',version?'Обновить через APT':'Установить через WSLg',version?'outline':'primary')+manageBtn(id,'verify','Проверить версию')+'</div><small>'+escapeText(operations.get(id)||reports.get(id)||'')+'</small></div>'
 }
 if(kind==='installer')return current?'<div class="manage"><p>Установлено · '+escapeText(current.tag)+'</p><div class="row">'+manageBtn(id,'launch','Запустить','primary')+manageBtn(id,'folder','Папка')+manageBtn(id,'verify','Проверить файл')+'</div><small>'+escapeText(reports.get(id)||'')+'</small></div>':''
 if(!a.exe)return ''
 if(s.archived)return manageBtn(id,'restore','Вернуть в библиотеку')+'<small>'+escapeText(reports.get(id)||'')+'</small>'
 const main=current?
   manageBtn(id,'launch','Запустить','primary')+manageBtn(id,'folder','Папка')+manageBtn(id,'verify','Проверить файл')+manageBtn(id,'archive','В архив')+
   manageBtn(id,'check','Проверить обновления')+
   (s.pinned?'':manageBtn(id,'update','Обновить'))+
   (s.previous?manageBtn(id,'rollback','Откат к '+escapeText(s.previous.tag)):''):
   manageBtn(id,'install','Установить portable','primary')+manageBtn(id,'location','Выбрать папку')
 return `<div class="manage"><p>${current?'Установлено · '+escapeText(current.tag):'Установка в отдельную папку библиотеки без запуска.'}</p>
 <small>${escapeText(s.location||inventory.root||"")}</small><div class="row">${main}</div><div class="row">
 ${current?switchBtn(id,'auto','Автообновление')+switchBtn(id,'pin','Закрепить версию'):''}
 ${switchBtn(id,'agent','Установка через MCP')}</div>
 <small>${escapeText(operations.get(id)||reports.get(id)||'')}</small></div>`
}
function libraryPage(q){
 const match=a=>a&&(!license.value||a.license===license.value)&&(!q||[a.name,a.description,a.category,a.alternative].join(' ').toLowerCase().includes(q))
 const owned=apps.filter(a=>installed(a.id)&&match(a))
 const archived=Object.keys(inventory.local).filter(id=>inventory.local[id].archived).map(appById).filter(match)
 const detected=Object.keys(inventory.external).map(appById).filter(match)
 const row=a=>`<article class="panel"><div class="row"><img class="app" src="fallback/${a.icon}.svg" alt=""><h3>${a.name}</h3>
 <button class="outline push" data-detail="${a.id}">Подробнее</button></div>${controls(a)}</article>`
 result.innerHTML=`<div class="title"><h2>В библиотеке · ${owned.length}</h2>
 <button class="push" data-library="location">Папка новых установок</button><button data-library="refresh">Обновить список</button>
 <button class="outline" data-library="check" ${checking?'disabled':''}>${checking?'Проверяем…':'Проверить все сейчас'}</button></div>
 <p>${escapeText(libraryError||inventory.root||'')}</p>
 ${section===updates?'<p>Проверка при запуске и каждые 6 часов, пока открыт лаунчер. Закреплённые версии не обновляются. При запущенной программе обновление откладывается.</p>':''}
 ${section===updates?'<div class="row panel"><button data-sync>Синхронизировать каталог</button><button data-version>Проверить CheKakCraft</button></div>':''}
 ${owned.map(row).join('')||'<p class="panel">Выберите «Установить portable» в карточке программы.</p>'}
 ${section===shelf&&archived.length?heading('Архив · '+archived.length)+archived.map(row).join(''):''}
 ${section===shelf&&platformKey==='windows_x64'?heading('Найдены в Windows · '+detected.length)+'<p>По данным реестра. Управление системными установками отключено.</p>'+detected.map(a=>`<div class="row panel"><b>${a.name}</b><small>${escapeText(inventory.external[a.id])}</small><button class="outline push" data-detail="${a.id}">Подробнее</button></div>`).join(''):''}`
}
async function refreshInventory(redraw=true){
 if(!api)return
 try{
  const fresh=await api.core.invoke('inventory')
  if(fresh?.local){inventory=fresh;libraryError=''}
 }catch(error){libraryError=String(error)}
 if(redraw&&[shelf,updates].includes(section))render()
}
async function operate(id,action,background=false){
 if(!api||operations.has(id))return
 const enabled=!inventory.local[id]?.[action]
 if(action==='install'&&appById(id).windows_x64?.kind==='wsl'&&!confirm('Для Linux-приложения нужен WSL 2 с WSLg. Лаунчер подготовит отдельную Ubuntu CheKakCraft-OSS и загрузит программу с зависимостями через APT. Продолжить?'))return
 if(action==='agent'&&enabled&&!confirm('Разрешить MCP-агентам устанавливать '+appById(id).name+' без дополнительного подтверждения?'))return
 if(action==='archive'&&!confirm('Убрать из библиотеки и отключить автообновление и разрешение MCP? Файлы останутся на диске.'))return
 if(action==='rollback'&&!confirm('Вернуться к предыдущей версии и закрепить её?'))return
 if(!background){
  dlg.close()
  if(action==='install')openSection(shelf)
 }
 operations.set(id,action==='install'?'Скачивание и проверка…':'Выполняется…')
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
 }else if(!background&&reports.get(id)!=='Открыто')alert(reports.get(id))
}
async function checkAll(scheduled){
 if(checking)return
 checking=true
 await refreshInventory()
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
  if(operations.size||[...tasks.values()].some(t=>!t.done&&!t.error))return alert('Дождитесь завершения загрузок и установок.')
  return api.core.invoke('choose_library').then(()=>refreshInventory()).catch(e=>alert(String(e)))
 }
 if(el.dataset.library==='refresh')return refreshInventory()
 if(el.dataset.library==='check')return checkAll(false)
 operate(el.dataset.id,el.dataset.manage)
})
function monitor(){
 checkAll(true)
 setInterval(()=>checkAll(true),6*60*60*1000)
 setInterval(()=>{
  for(const [id,message] of reports)if(message==='Ожидает закрытия'&&inventory.local[id]?.auto&&!inventory.local[id]?.pinned)operate(id,'scheduled',true).then(()=>refreshInventory())
 },60000)
 window.addEventListener('focus',()=>refreshInventory())
}
