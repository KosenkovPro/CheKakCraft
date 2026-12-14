const $ = s => document.querySelector(s)
const icon = name => `<svg class="ico" viewBox="0 0 24 24"><path d="${paths[name]}"/></svg>`
const escapeText = text => String(text).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const mib = n => (n/1048576).toFixed(1)+' МБ'
const search = $('input'), license = $('#license'), result = $('#results'), dlg = $('dialog')
const home='Главная', catalog='Каталог', favorites='Избранное', transfers='Загрузки'
let apps=[], section=home, timer
const saved = new Set(JSON.parse(localStorage.getItem('saved')||'[]'))
const tasks = new Map()
const appById = id => apps.find(a=>a.id===id)

const featured = ['filmcraft','photocraft','vectorcraft','wordcraft']
const basics = ['obs-studio','tdesktop','keepassxc','flameshot','throne','myxterm']
const api = window.__TAURI__

function openSection(name){
  section=name
  search.value=''
  license.value=''
  $('main').scrollTop=0
  render()
}
function menu(names,icons){
  return names.map((n,i)=>`<button title="${n}" data-page="${n}" class="${section===n?'on':''}">${icon(icons[i]||'grid')}<span>${n}</span></button>`).join('')
}
function github(a){
  return `<div class="stats"><a data-cmd="github" data-id="${a.id}" href="https://github.com/${a.github}" target="_blank" rel="noopener">${a.id==='tor-browser'?'GitHub · загрузчик':a.id==='librewolf'?'GitHub · авторы':'GitHub'} ↗</a>${a.source?`<a data-cmd="source" data-id="${a.id}" href="${a.source}" target="_blank" rel="noopener">Код ↗</a>`:`<small title="Звёзды и форки">★ ${a.stars.toLocaleString('ru')}　⑂ ${a.forks.toLocaleString('ru')}</small>`}</div>`
}
function action(a,inside=false){
  if(!inside&&installed(a.id)&&!dlg.open&&section!==transfers&&section!==shelf&&section!==updates)return manageBtn(a.id,"launch","Запустить","down push")
  if(a.windows_x64?.kind==='wsl')return inside?'':`<button class="outline push">WSLg</button>`
  const job=tasks.get(a.id)
  const task=job?.file&&job.file!==a.windows_x64?.file?null:job
  if(!a.windows_x64)return `<a data-cmd="official" data-id="${a.id}" href="${a.official}" target="_blank" rel="noopener">${a.sourceOnly?'Исходники':a.platform==='linux'?'Для Linux':'Сайт проекта'} ↗</a>`
  return `<button class="down push" data-id="${a.id}" data-cmd="${task&&!task.error&&!task.done?'tasks':'get'}">${icon('down')}${task?(task.error?'Повторить':task.done?'Проверить файл':'В очереди'):cachedIds.has(a.id)?'Проверить файл':'Скачать'}</button>`
}
function terms(a){
  if(a.secondLicense)return '<a data-cmd="license" data-id="'+a.id+'" href="'+a.licenseUrl+'">MIT ↗</a> / <a data-cmd="secondLicense" data-id="'+a.id+'" href="'+a.secondLicense+'">MPL-2.0 ↗</a>'
  return `<a data-id="${a.id}" data-cmd="license" href="${a.licenseUrl}" target="_blank" rel="noopener" title="Открыть условия лицензии">${a.license} ↗</a>`
}
function card(a){
  const pkg=a.windows_x64
  return `<article class="card" data-detail="${a.id}"><canvas class="pic" data-k="${a.id==="vectorcraft"?1:a.cover}"></canvas>
  <div class="info"><div class="row"><img class="app" src="fallback/${a.icon}.svg" alt=""><div><h3>${a.name}</h3><small>${terms(a)}</small></div></div>
  <p>${a.description}<br><small>${a.alternative?'Альтернатива '+a.alternative:a.category}</small></p>
  ${github(a)}<div class="row"><small>${pkg?mib(pkg.bytes):''}</small>${action(a)}</div></div></article>`
}
function grid(list){
  return list.length?'<div class="grid">'+list.map(card).join('')+'</div>':'<p class="title">Здесь пока нет приложений.</p>'
}
function heading(t){return '<div class="title"><h2>'+t+'</h2></div>'}
const covers = new IntersectionObserver(entries=>{
  for(const entry of entries){
    if(entry.isIntersecting&&entry.target.isConnected){
      covers.unobserve(entry.target)
      paint(entry.target)
    }
  }
},{root:$('main'),rootMargin:'180px'})
function render(){
  covers.disconnect()
  const q=search.value.toLowerCase().trim()
  $('#menu').innerHTML=menu([home,catalog,shelf,updates,aiPage,favorites,transfers],['home','grid','book','sync','code','star','down'])
  $('#categories').innerHTML=menu([...new Set(apps.map(a=>a.category).filter(c=>c!==aiPage))],['book','grid','tool','play','list','code','tool','bag'])
  const filtering=q||license.value
  license.hidden=section===transfers&&!q
  $('h1').textContent=q?'Результаты поиска':section
  if([shelf,updates].includes(section)){libraryPage(q);status();return}
  if(!filtering&&section===transfers){result.innerHTML=queueSettings();status();scanDownloads();return}
  if(section===aiPage&&!q){
    result.innerHTML=modelPanel()+heading('Приложения для ИИ')+grid(apps.filter(a=>a.category===aiPage&&(!license.value||a.license===license.value)))
    refreshModels()
  }else if(!filtering&&section===home){
    result.innerHTML=`<div class="hero" data-cmd="pack"><canvas class="pic"></canvas><div class="label">Набор по профессии　 /　 Senior</div>
    <h1>Видеомонтажёр</h1><p>Монтаж, эффекты и звук в одном наборе</p>
    <div class="row"><button class="primary">Смотреть набор ${icon('arrow')}</button></div></div>
    <div class="title"><h2>Главные альтернативы · Storytold</h2><button class="push" data-page="Каталог">Весь каталог ${icon('arrow')}</button></div>`
    +grid(featured.map(appById))+heading('На каждый день')+grid(basics.map(appById))
    +heading('Другие инструменты Storytold')+grid(apps.filter(a=>a.github.startsWith('storytold/')&&!featured.includes(a.id)))
    +heading('Другие приложения')+grid(apps.filter(a=>!a.github.startsWith('storytold/')&&!basics.includes(a.id)))
  }else{
    const found=apps.filter(a=>{
      if(license.value&&a.license!==license.value)return false
      if(!q&&section===favorites&&!saved.has(a.id))return false
      if(!q&&![home,catalog,favorites,transfers].includes(section)&&a.category!==section)return false
      const terms=[a.name,a.alternative,a.description,a.keywords,a.category,a.github,a.license].join(' ').toLowerCase()
      return q.split(/\s+/).every(t=>terms.includes(t))
    })
    result.innerHTML=grid(found)
  }
  result.querySelectorAll('canvas').forEach(canvas=>covers.observe(canvas))
  status()
}
function modal(title,body){
  dlg.onchange=null
  dlg.classList.toggle('full',body.includes('class="compare"'))
  dlg.innerHTML=`<div class="row"><h2>${title}</h2><button class="push" data-cmd="close">${icon('close')}</button></div>`+body
  if(!dlg.open)dlg.showModal()
}
function detail(a){
  const p=a.windows_x64
  modal(a.name,`<p>${a.description} · ${terms(a)}</p>${github(a)}${a.note?'<p>'+a.note+'</p>':''}
    <p>${p?(p.kind==='wsl'?'Образ Ubuntu для WSLg':platformName)+' · '+p.tag+' · '+mib(p.bytes)+'<br>'+p.file+'<br><small>SHA-256 · '+p.sha256+'</small>':a.sourceOnly?'Только исходный код':a.platform==='linux'?'Только Linux':'Официальный источник проекта'}</p>
    <div class="row"><button class="outline" data-cmd="save" data-id="${a.id}">${saved.has(a.id)?'Убрать из избранного':'В избранное'}</button>${sourceButton(a)}${action(a,true)}</div>${controls(a)}<div class="row">${installerButtons(a)}</div>${screenFor(a)}${compare(a)}`)
}
let profiles=[],platformName='Windows x64',platformKey='windows_x64',catalogRevision=0
function pack(index=0,level=3){
  const profile=profiles[index]
  const choices=profiles.map((p,i)=>'<option value="'+i+'" '+(i===index?'selected':'')+'>'+p.name+'</option>').join('')
  const levels=['Junior','Middle','Senior'].map((l,i)=>'<option value="'+(i+1)+'" '+(level===i+1?'selected':'')+'>'+l+'</option>').join('')
  modal('Набор по профессии','<div class="row"><select id="role">'+choices+'</select><select id="level">'+levels+'</select></div>'+
  profile.ids.slice(0,level).map(appById).map(a=>'<p><label><input type="checkbox" '+(a.windows_x64&&a.windows_x64.kind!=='wsl'?'checked':'disabled')+' value="'+a.id+'"> <b>'+a.name+'</b> · '+a.description+' · '+(a.windows_x64?mib(a.windows_x64.bytes):'Сайт проекта')+'</label></p>'+github(a)).join('')+'<p id="total"></p><div class="row"><button class="outline" data-cmd="batch">Скачать выбранные</button><button class="primary" data-cmd="install-set">Установить набор</button></div>')
  const update=()=>{$('#total').textContent='Всего '+mib(selected().reduce((s,a)=>s+a.windows_x64.bytes,0));dlg.querySelector('[data-cmd=batch]').disabled=!selected().length;dlg.querySelector('[data-cmd=install-set]').disabled=!selected().some(canInstall)}
  dlg.onchange=e=>e.target.matches('select')?pack(+$('#role').value,+$('#level').value):update()
  update()
}
const canInstall=a=>a.exe&&!installed(a.id)&&!inventory.local[a.id]?.archived&&a.windows_x64?.kind!=='installer'
async function installSet(){
 const items=selected().filter(canInstall)
 if(!items.length||!confirm('Установить без запуска в библиотеку следующие программы?\n'+items.map(a=>a.name+' · '+a.windows_x64.tag).join('\n')))return
 dlg.close();openSection(transfers)
 await Promise.all(items.map(a=>operate(a.id,'install',true)))
 await refreshInventory(false)
 if(section===transfers)openSection(shelf)
 const errors=items.filter(a=>!installed(a.id))
 if(errors.length)alert(errors.map(a=>a.name+' · '+reports.get(a.id)).join('\n'))
}
function screenFor(a){
 const key=({'notepad-plus-plus':'notepad',soundcraft:'soundcraft',anicraft:'anicraft'})[a.id]
 return key?'<details open><summary>Снимок окна · Windows</summary><img class="screen" src="screens/'+key+'.png" alt="'+a.name+'"></details>':''
}
function compare(a){
 const candidates=apps.filter(x=>x.id!==a.id&&x.category===a.category).sort((x,y)=>Number(y.alternative===a.alternative)-Number(x.alternative===a.alternative))
 return '<h3>Сравнить в категории «'+a.category+'»</h3>'+[a,...candidates.slice(0,2)].map(x=>'<button class="compare" data-detail="'+x.id+'"><img class="app" src="fallback/'+x.icon+'.svg" alt=""><span><b>'+x.name+'</b><br>'+x.description+'</span><small class="push">'+x.license+'<br>'+(x.windows_x64?mib(x.windows_x64.bytes):'На сайте')+'</small></button>').join('')
}
function installerButtons(a){
 if(a.windows_x64?.kind==='wsl')return ''
 return (a.installers||[]).map((p,i)=>'<button class="outline" data-installer="'+i+'" data-id="'+a.id+'">Установщик '+p.file.split('.').pop().toUpperCase()+' · '+mib(p.bytes)+'</button>').join('')
}
const pending=new Set()
function startDownload(id){
 if(pending.has(id))return
 pending.add(id)
 api.core.invoke('download',{id}).catch(e=>{const t=tasks.get(id);if(t)t.error=String(e)}).finally(()=>{pending.delete(id);pollJobs()})
}
function queueButtons(t){
 if(t.done||t.error||t.state==='source')return ''
 return ['cancel',t.state==='paused'?'resume':'pause'].reverse().map(key=>'<button class="outline" data-control="'+key+'" data-id="'+t.app.id+'">'+({pause:'Пауза',resume:'Продолжить',cancel:'Отмена'})[key]+'</button>').join('')
}
let polling=false,limit=4
function queueSettings(){
 return downloadPreferences()+'<div class="row"><label for="parallel">Одновременных загрузок</label><select id="parallel">'+Array.from({length:16},(_,i)=>'<option '+(i+1===limit?'selected':'')+'>'+(i+1)+'</option>').join('')+'</select></div><div id="transfers"></div>'
}
document.addEventListener('change',async e=>{
 if(e.target.id==='parallel'){
 try{limit=await api.core.invoke('parallelism',{limit:+e.target.value})}catch(err){alert(String(err))}
 }
})
async function pollJobs(recover=false){
 if(polling)return
 polling=true
 try{
  const list=await api.core.invoke('jobs')
  if(!Array.isArray(list))return
  const known=new Set(list.map(j=>j.id))
  const previousSize=tasks.size
  for(const id of tasks.keys())if(!known.has(id)&&!pending.has(id))tasks.delete(id)
  for(const job of list){
   const app=appById(job.id)
   if(!app)continue
   const old=tasks.get(job.id), now=performance.now()
   const busy=job.active&&job.state==='running'
   const instant=busy&&old?.time?Math.max(0,job.bytes-old.bytes)*1000/Math.max(1,now-old.time):0
   const speed=busy&&old?.speed?old.speed*.55+instant*.45:instant
   const retryable=app.windows_x64?.sha256===job.sha
   const interrupted=!job.active&&['running','queued','paused'].includes(job.state)
   if(interrupted&&recover&&job.state!=='paused'&&retryable)startDownload(job.id)
   tasks.set(job.id,{app,bytes:job.bytes,total:job.total,state:interrupted?'paused':job.state,busy,speed,time:now,file:job.file,
    done:job.state==='done'?'SHA-256 проверен · '+job.path+(job.sourcePath?' · Исходники: '+job.sourcePath:job.sourceError?' · Исходники: '+job.sourceError:''):'',
    error:job.error||(job.state==='source'&&!job.active?'Загрузка исходников прервана':job.state==='cancelled'?'Отменено':interrupted&&!retryable?'Повторите операцию из карточки':'')})
  }
  if(list.length||previousSize!==tasks.size)status()
 }catch(e){if(section===transfers)$('#transfers').textContent=String(e)}finally{polling=false}
}
function enqueue(items){
 for(const app of items){tasks.set(app.id,{app,bytes:0,speed:0,total:app.windows_x64.bytes});startDownload(app.id)}
 openSection(transfers)
}
function applyCatalog(data){
 if(!data?.apps)return
 apps=data.apps;catalogRevision=data.revision;platformKey=data.target||'windows_x64'
 platformName=({windows_x64:'Windows x64',linux_x64:'Linux x64',macos_arm64:'macOS Apple Silicon',macos_x64:'macOS Intel'})[platformKey]||platformKey
 const current=license.value
 license.length=1
 for(const name of new Set(apps.map(a=>a.license)))license.add(new Option(name,name))
 license.value=current
}
async function synchronize(manual=false){
 try{
 const next=await api.core.invoke('sync_catalog')
 if(next?.revision>catalogRevision){applyCatalog(next);render()}
 if(manual)alert('Каталог · редакция '+catalogRevision)
 }catch(e){if(manual)alert(String(e))}
}
async function checkLauncher(manual=false){
 try{
 const v=await api.core.invoke('launcher_update',{install:false})
 if(v){$('#launcher').textContent='Обновить сейчас · '+v;$('#launcher').hidden=false}
 else if(manual)alert('Новых версий нет')
 }catch(e){if(manual)alert(String(e))}
}
document.addEventListener('click',async e=>{
 const el=e.target.closest('[data-control],[data-installer],#launcher,#tray,[data-sync],[data-version]')
 if(!el||!api)return
 const {control,id,installer}=el.dataset
 try{
 if(el.id==='tray')return await api.core.invoke('hide_to_tray')
 if(el.id==='launcher'){el.disabled=true;try{await api.core.invoke('launcher_update',{install:true})}finally{el.disabled=false}return}
 if(el.hasAttribute('data-sync'))return synchronize(true)
 if(el.hasAttribute('data-version'))return checkLauncher(true)
 if(installer!=null){
 const a=appById(id)
 if(!confirm('Скачать, проверить и открыть системный установщик '+a.installers[installer].file+'?'))return
 dlg.close();openSection(transfers)
 await api.core.invoke('installer',{id,index:+installer});return
 }
 await api.core.invoke('control_job',{id,action:control})
 if(control==='resume'){
 const jobs=await api.core.invoke('jobs')
 if(jobs.some(j=>j.id===id&&!j.active&&j.state==='queued'))startDownload(id)
 }
 await pollJobs()
 }catch(err){alert(String(err))}
})
const selected=()=>Array.from(dlg.querySelectorAll('input:checked'),el=>appById(el.value))
function status(){
  const all=[...tasks.values()]
  const history=all.filter(t=>t.done||t.error)
  const paused=all.filter(t=>!t.done&&!t.error&&t.state==='paused')
  const list=all.filter(t=>!t.done&&!t.error&&t.state!=='paused')
  const bytes=list.reduce((s,t)=>s+t.bytes,0),total=list.reduce((s,t)=>s+t.total,0)
  const speed=list.reduce((s,t)=>s+(t.busy?t.speed:0),0)
  $('footer').innerHTML=`<button data-cmd="tasks">${icon('down')} Загрузки · ${list.length}</button>`+
    (total?`<progress value="${bytes}" max="${total}"></progress><small>${mib(bytes)} / ${mib(total)}</small><b class="accent">${mib(speed)}/с</b>`:paused.length?'':'<small>Очередь пуста</small>')+
    (paused.length?'<small>На паузе · '+paused.length+'</small>':'')+
    '<button class="push" data-cmd="folder">Открыть папку ↗</button>'
  if(section===transfers&&!search.value.trim()&&!license.value){
    if(!$('#transfers'))result.innerHTML=queueSettings()
    const rows=items=>items.map(t=>
    `<div class="panel"><div class="row"><b>${t.app.name}</b><small>${mib(t.bytes)} / ${mib(t.total)}</small><progress value="${t.bytes}" max="${t.total}"></progress><small>${t.busy?mib(t.speed)+'/с'+(t.speed>1024?' · ~'+Math.ceil((t.total-t.bytes)/t.speed)+' с':''):''}</small>${t.error&&t.file===t.app.windows_x64?.file?action(t.app):queueButtons(t)}</div><p>${escapeText(t.error||t.done||(t.state==='source'?'Скачивание исходного кода':t.state==='paused'?'Пауза':t.busy?'Скачивание':'Ожидание'))}</p>${github(t.app)}</div>`
    ).join('')
    $('#transfers').innerHTML=(rows(list)||heading('Очередь пуста'))+
      (paused.length?heading('На паузе · '+paused.length)+rows(paused):'')+
      (history.length?heading('История · '+history.length)+rows(history):'')
  }
}
document.addEventListener('click',e=>{
  if(e.target.closest('[data-manage],[data-library]'))return
  const target=e.target.closest('[data-page],[data-cmd],[data-detail]')
  if(!target)return
  const {cmd,id,page,detail:key}=target.dataset
  if(page)return openSection(page)
  if(key)return detail(appById(key))
  if(cmd==='pack')return pack()
  if(cmd==='install-set')return installSet()
  if(cmd==='batch'){const items=selected();dlg.close();if(items.length)enqueue(items);return}
  if(cmd==='refresh-models')return refreshModels()
  if(['github','store','official','folder','models','license','secondLicense','source'].includes(cmd)){
    if(api){e.preventDefault();api.core.invoke('visit',{id:id||'',kind:cmd}).catch(err=>alert(err))}
    return
  }
  dlg.close()
  if(cmd==='save'){
    if(saved.has(id))saved.delete(id);else saved.add(id)
    localStorage.setItem('saved',JSON.stringify([...saved]));render()
  }
  if(cmd==='tasks')openSection(transfers)
  if(cmd==='get')enqueue([appById(id)])
})
$('#collapse').innerHTML=icon('side')
$('#collapse').onclick=()=>$('#shell').classList.toggle('narrow')
document.onkeydown=e=>{if(e.ctrlKey&&e.code==='KeyK'){e.preventDefault();search.focus()}}
search.oninput=()=>{clearTimeout(timer);timer=setTimeout(render,160)}
license.onchange=render
async function init(){
  const media=matchMedia('(prefers-color-scheme: light)')
  const theme=()=>document.body.classList.toggle('light',media.matches)
  theme();media.addEventListener('change',theme)
  profiles=await (await fetch('profiles.json')).json()
  const data=(api&&await api.core.invoke('snapshot'))||await (await fetch('catalog.json')).json()
  if(!data.target){
   for(const a of data.apps){
    const p=a.windows_v11
    if(!p)continue
    a.windows_x64=p
    a.exe=p.entrypoint?.split('/').pop()||p.localExe
    if(a.windowsNote)a.note=a.windowsNote
    a.installers=p.kind==='installer'?[p]:[]
   }
  }
  applyCatalog(data)
  await refreshInventory(false)
  render()
  if(api){limit=await api.core.invoke("parallelism",{limit:null}).catch(()=>4)||4;monitor();pollJobs(true);setInterval(()=>pollJobs(),800);synchronize();checkLauncher();setInterval(()=>{synchronize();checkLauncher()},6*3600000)}
}
init().catch(err=>result.textContent=String(err))
