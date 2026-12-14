let cachedIds=new Set()
function downloadPreferences(){
 const prefs=inventory.preferences||{}
 return `<section class="panel">
 <div class="row"><b>Папка загрузок</b><button class="push" data-pref="pick">Выбрать папку</button>
 <button class="outline" data-cmd="folder">Открыть</button>
 ${prefs.folder?'<button class="outline" data-pref="default">По умолчанию</button>':''}</div>
 <p style="overflow-wrap:anywhere">${escapeText(inventory.cache||'')}</p>
 <div class="row"><button class="outline" data-pref="scan">Найти скачанные программы</button><small id="found-count"></small></div>
 <div id="found-files"></div>
 <p><label><input id="source-choice" type="checkbox" ${prefs.sources?'checked':''}> Скачивать и обновлять исходный код</label></p>
 <small>При загрузке или обновлении программы ZIP её версии сохраняется в Sources. Если тег недоступен, программа всё равно установится.</small>
 <p id="pref-status" role="status"></p></section>`
}
async function scanDownloads(){
 const msg=$('#found-count')
 if(!api||!msg)return
 msg.textContent='Поиск…'
 try{
  const ids=await api.core.invoke('cached_packages')
  if(!msg.isConnected||!Array.isArray(ids))return
  cachedIds=new Set(ids)
  msg.textContent='Найдено по имени и размеру · '+ids.length
  $('#found-files').innerHTML=ids.length?'<details><summary>Показать файлы · SHA-256 проверяется перед использованием</summary>'+ids.map(appById).filter(Boolean).map(a=>`<div class="row"><b>${escapeText(a.name)}</b><small>${escapeText(a.windows_x64.file)}</small><button class="outline push" data-detail="${a.id}">Подробнее</button></div>`).join('')+'</details>':''
 }catch(e){msg.textContent=String(e)}
}
function sourceButton(a){
 if(!inventory.preferences?.sources||!a.windows_x64||a.windows_x64.kind==='wsl')return ''
 return `<button class="outline" data-source-id="${a.id}">Скачать исходный код</button><small role="status"></small>`
}
async function setPreference(action,enabled=false){
 const error=$('#pref-status')
 try{
  if(action!=='sources'&&(pending.size||[...tasks.values()].some(t=>!t.done&&!t.error)))throw 'Завершите или отмените загрузки перед сменой папки.'
  if(!await api.core.invoke('set_downloads',{action,enabled}))return
  if(action!=='sources'){
   tasks.clear()
   cachedIds.clear()
   limit=await api.core.invoke('parallelism',{limit:null})||4
  }
  await refreshInventory(false)
  if(section===transfers){render();await pollJobs()}
 }catch(e){
  if(error)error.textContent=String(e)
  if($('#source-choice'))$('#source-choice').checked=!!inventory.preferences?.sources
 }
}
document.addEventListener('change',e=>{
 if(e.target.id==='source-choice')setPreference('sources',e.target.checked)
})
document.addEventListener('click',async e=>{
 const button=e.target.closest('[data-pref],[data-source-id]')
 if(!button||!api)return
 const {pref,sourceId}=button.dataset
 if(pref==='scan')return scanDownloads()
 if(pref)return setPreference(pref)
 button.disabled=true
 const msg=button.nextElementSibling
 msg.textContent='Загрузка исходного кода…'
 try{msg.textContent=await api.core.invoke('get_source',{id:sourceId})}
 catch(e){msg.textContent=String(e)}
 finally{button.disabled=false}
})
