const $ = s => document.querySelector(s)
const icon = name => `<svg class="ico" viewBox="0 0 24 24"><path d="${paths[name]}"/></svg>`
const escapeText = text => String(text).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const mib = n => (n/1048576).toFixed(1)+' МБ'
const search = $('input'), license = $('#license'), result = $('#results'), dlg = $('dialog')
const home='Главная', catalog='Каталог', favorites='Избранное', transfers='Загрузки'
let apps=[], section=home, active=0, timer
const saved = new Set(JSON.parse(localStorage.getItem('saved')||'[]'))
const tasks = new Map()
const appById = id => apps.find(a=>a.id===id)
const video = ['filmcraft','effectcraft','soundcraft']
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
  const task=tasks.get(a.id)
  if(!a.windows_x64)return `<a data-cmd="official" data-id="${a.id}" href="${a.official}" target="_blank" rel="noopener">${a.sourceOnly?'Исходники':a.platform==='linux'?'Для Linux':'Сайт проекта'} ↗</a>`
  return `<button class="down push" data-id="${a.id}" data-cmd="${task&&!task.error?'tasks':'get'}">${icon('down')}${task?(task.error?'Повторить':task.done?'Скачано':'В очереди'):'Скачать'}</button>`
}
function terms(a){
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
  if(!filtering&&section===transfers){status();return}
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
  dlg.innerHTML=`<div class="row"><h2>${title}</h2><button class="push" data-cmd="close">${icon('close')}</button></div>`+body
  if(!dlg.open)dlg.showModal()
}
function detail(a){
  const p=a.windows_x64
  modal(a.name,`<p>${a.description} · ${terms(a)}</p>${github(a)}${a.note?'<p>'+a.note+'</p>':''}
    <p>${p?'Windows x64 · '+p.tag+' · '+mib(p.bytes)+'<br>'+p.file+'<br><small>SHA-256 · '+p.sha256+'</small>':a.sourceOnly?'Только исходный код':a.platform==='linux'?'Только Linux':'Официальный источник проекта'}</p>
    <div class="row"><button class="outline" data-cmd="save" data-id="${a.id}">${saved.has(a.id)?'Убрать из избранного':'В избранное'}</button>${action(a,true)}</div>${controls(a)}`)
}
function pack(){
  modal('Видеомонтажёр · Senior',video.map(appById).map(a=>`<p><label><input type="checkbox" checked value="${a.id}"> ${a.name} · ${a.description} · ${mib(a.windows_x64.bytes)}</label></p>${github(a)}`).join('')+'<p id="total"></p><button class="primary" data-cmd="batch">Скачать выбранные ZIP</button>')
  const update=()=>$('#total').textContent='Всего '+mib(selected().reduce((s,a)=>s+a.windows_x64.bytes,0))
  dlg.onchange=update
  update()
}
const selected=()=>Array.from(dlg.querySelectorAll('input:checked'),el=>appById(el.value))
function status(){
  const list=[...tasks.values()]
  const bytes=list.reduce((s,t)=>s+t.bytes,0),total=list.reduce((s,t)=>s+t.app.windows_x64.bytes,0)
  const speed=list.reduce((s,t)=>s+(t.busy?t.speed:0),0)
  $('footer').innerHTML=`<button data-cmd="tasks">${icon('down')} Загрузки · ${list.length}</button>`+
    (total?`<progress value="${bytes}" max="${total}"></progress><small>${mib(bytes)} / ${mib(total)}</small><b class="accent">${mib(speed)}/с</b>`:'<small>Очередь пуста</small>')+
    '<button class="push" data-cmd="folder">Открыть папку ↗</button>'
  if(section===transfers&&!search.value.trim()&&!license.value)result.innerHTML=list.map(t=>
    `<div class="panel"><div class="row"><b>${t.app.name}</b><progress value="${t.bytes}" max="${t.app.windows_x64.bytes}"></progress><small>${t.busy?mib(t.speed)+'/с':''}</small>${t.error?action(t.app):''}</div><p>${escapeText(t.error||t.done||(t.busy?'Скачивание':'Ожидание'))}</p>${github(t.app)}</div>`
  ).join('')||heading('Очередь пуста')
}
function enqueue(items){
  for(const a of items){
    if(!tasks.has(a.id)||tasks.get(a.id).error)tasks.set(a.id,{app:a,bytes:0,speed:0})
  }
  openSection(transfers)
  pump()
}
function pump(){
  for(const t of tasks.values()){
    if(active>=4)break
    if(t.busy||t.done||t.error)continue
    t.busy=true
    t.time=performance.now()
    active++
    api.core.invoke('download',{id:t.app.id}).then(path=>{
      t.done='SHA-256 проверен · '+path
      t.bytes=t.app.windows_x64.bytes
    }).catch(e=>t.error=String(e)).finally(()=>{t.busy=false;active--;status();pump()})
  }
  status()
}
document.addEventListener('click',e=>{
  if(e.target.closest('[data-manage],[data-library]'))return
  const target=e.target.closest('[data-page],[data-cmd],[data-detail]')
  if(!target)return
  const {cmd,id,page,detail:key}=target.dataset
  if(page)return openSection(page)
  if(key)return detail(appById(key))
  if(cmd==='pack')return pack()
  if(cmd==='batch'){const items=selected();dlg.close();if(items.length)enqueue(items);return}
  if(cmd==='refresh-models')return refreshModels()
  if(['github','store','official','folder','models','license','source'].includes(cmd)){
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
  apps=(await (await fetch('catalog.json')).json()).apps
  for(const name of new Set(apps.map(a=>a.license)))license.add(new Option(name,name))
  if(api)await api.event.listen('progress',({payload:[id,n]})=>{
    const t=tasks.get(id)
    if(!t?.busy)return
    const now=performance.now()
    t.speed=(n-t.bytes)*1000/Math.max(1,now-t.time)
    t.time=now;t.bytes=n;status()
  })
  render()
  monitor()
}
init().catch(err=>result.textContent=String(err))
