const $ = s => document.querySelector(s)
const icon = name => `<svg class="ico" viewBox="0 0 24 24"><path d="${paths[name]}"/></svg>`
const escapeText = text => String(text).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;')
const mib = n => decimal.format(n/1048576)+" "+tr('mb')
const search = $('input'), license = $('#license'), result = $('#results'), dlg = $('dialog')
const home='home', catalog='catalog', favorites='favorites', transfers='downloads'
let apps=[], section=home, timer
const saved = new Set(JSON.parse(localStorage.getItem('saved')||'[]'))
const tasks = new Map()
let byId=new Map(),searchIndex=new Map()
const appById = id => byId.get(id)

const featured = ['filmcraft','photocraft','vectorcraft','wordcraft']
const basics = ['obs-studio','tdesktop','keepassxc','flameshot','throne','myxterm']
const api = window.__TAURI__

function openSection(name){
  clearTimeout(timer)
  section=name
  search.value=''
  license.value=''
  $('main').scrollTop=0
  render()
}
function menu(names,icons){
  return names.map((n,i)=>`<button title="${escapeText(tr(n))}" data-page="${n}" class="${section===n?'on':''}">${icon(icons[i]||'grid')}<span>${tr(n)}</span></button>`).join('')
}
function github(a){
  return `<div class="stats"><a data-cmd="github" data-id="${a.id}" href="https://github.com/${a.github}" target="_blank" rel="noopener">${a.id==='tor-browser'?tr('githubLoader'):a.id==='librewolf'?tr('githubAuthors'):'GitHub'} ↗</a>${a.source?`<a data-cmd="source" data-id="${a.id}" href="${a.source}" target="_blank" rel="noopener">${tr('code')}</a>`:`<small title="${escapeText(tr('popularity'))}">★ ${integer.format(a.stars)}　⑂ ${integer.format(a.forks)}</small>`}</div>`
}
function action(a,inside=false){
  if(!inside&&installed(a.id)&&section!==transfers&&section!==shelf&&section!==updates)return manageBtn(a.id,"launch",tr('launch'),"down push")
  if(a.windows_x64?.kind==='wsl')return inside?'':`<button class="outline push">WSLg</button>`
  const job=tasks.get(a.id)
  const task=job?.file&&job.file!==a.windows_x64?.file?null:job
  if(!a.windows_x64)return `<a data-cmd="official" data-id="${a.id}" href="${a.official}" target="_blank" rel="noopener">${a.sourceOnly?tr('sources'):a.platform==='linux'?tr('linux'):tr('website')} ↗</a>`
  return `<button class="down push" data-id="${a.id}" data-cmd="${task&&!task.error&&!task.done?'tasks':'get'}">${icon('down')}${task?(task.error?tr('retry'):task.done?tr('verify'):tr('queued')):cachedIds.has(a.id)?tr('verify'):tr('download')}</button>`
}
function terms(a){
  if(a.secondLicense)return '<a data-cmd="license" data-id="'+a.id+'" href="'+a.licenseUrl+'">MIT ↗</a> / <a data-cmd="secondLicense" data-id="'+a.id+'" href="'+a.secondLicense+'">MPL-2.0 ↗</a>'
  return `<a data-id="${a.id}" data-cmd="license" href="${a.licenseUrl}" target="_blank" rel="noopener" title="${escapeText(tr('license'))}">${a.license} ↗</a>`
}
function card(a){
  const pkg=a.windows_x64
  return `<article class="card" data-detail="${a.id}">${cover(a)}
  <div class="info"><div class="row"><img class="app" src="fallback/${a.icon}.svg" alt=""><div><h3>${a.name}</h3><small>${terms(a)}</small></div></div>
  <p>${a.description}<br><small>${a.alternative?tr('alternative')+" "+a.alternative:tr(a.category)}</small></p>
  ${github(a)}<div class="row"><small>${pkg?mib(pkg.bytes):''}</small>${action(a)}</div></div></article>`
}
function grid(list){
  return list.length?'<div class="grid">'+list.map(card).join('')+'</div>':"<p class=\"title\">"+tr('empty')+"</p>"
}
function heading(t){return '<div class="title"><h2>'+t+'</h2></div>'}
let menuSection
function render(){
  const q=normalize(search.value.trim())
  if(menuSection!==section){
    menuSection=section
    for(const button of document.querySelectorAll('aside [data-page]')){
      button.classList.toggle('on',button.dataset.page===section)
    }
  }
  const filtering=q||license.value
  license.hidden=section===transfers&&!q
  $('h1').textContent=q?tr('results'):tr(section)
  if([shelf,updates].includes(section)){libraryPage(q);status();return}
  if(!filtering&&section===transfers){result.innerHTML=queueSettings();status();scanDownloads();if(api){pollJobs();scheduleJobs()}return}
  if(section===aiPage&&!q){
    result.innerHTML=modelPanel()+heading(tr('aiApps'))+grid(apps.filter(a=>a.category===aiPage&&(!license.value||a.license===license.value)))
    refreshModels()
  }else if(!filtering&&section===home){
    result.innerHTML=`<div class="hero" data-cmd="pack"><img class="pic" src="covers/hero.webp" fetchpriority="high" alt=""><div class="label">${tr('heroLabel')}</div>
    <h1>${tr('heroTitle')}</h1><p>${tr('heroSubtitle')}</p>
    <div class="row"><button class="primary">${tr('viewKit')} ${icon('arrow')}</button></div></div>
    <div class="title"><h2>${tr('featured')}</h2><button class="push" data-page="${catalog}">${tr('fullCatalog')} ${icon('arrow')}</button></div>`
    +grid(featured.map(appById))+heading(tr('daily'))+grid(basics.map(appById))
    +heading(tr('otherStudio'))+grid(apps.filter(a=>a.github.startsWith('storytold/')&&!featured.includes(a.id)))
    +heading(tr('otherApps'))+grid(apps.filter(a=>!a.github.startsWith('storytold/')&&!basics.includes(a.id)))
  }else{
    const words=q.split(/\s+/)
    const found=apps.filter(a=>{
      if(license.value&&a.license!==license.value)return false
      if(!q&&section===favorites&&!saved.has(a.id))return false
      if(!q&&![home,catalog,favorites,transfers].includes(section)&&a.category!==section)return false
      const terms=searchIndex.get(a.id)
      return words.every(word=>matchesWord(terms,word))
    })
    if(!found.length&&q.length>=5){
      for(const a of apps){
        if(license.value&&a.license!==license.value)continue
        if(normalize(a.name+' '+a.alternative).split(/\s+/).some(word=>nearWord(word,q)))found.push(a)
      }
    }
    result.innerHTML=grid(found)
  }
  status()
}
function modal(title,body){
  dlg.onchange=null
  dlg.classList.toggle('full',body.includes('class="compare"'))
  dlg.innerHTML=`<div class="row"><h2>${title}</h2><button class="push" data-language aria-label="${escapeText(tr('language'))}">🌐</button><button data-cmd="close">${icon('close')}</button></div>`+body
  if(!dlg.open)dlg.showModal()
}
function detail(a){
  dlg.dataset.item=a.id
  const p=a.windows_x64
  modal(a.name,`<p>${a.description} · ${terms(a)}</p>${github(a)}${a.note?'<p>'+a.note+'</p>':''}
    <p>${p?(p.kind==='wsl'?tr('ubuntuImage'):platformName)+' · '+p.tag+' · '+mib(p.bytes)+'<br>'+p.file+'<br><small>SHA-256 · '+p.sha256+'</small>':a.sourceOnly?tr('sourceOnly'):a.platform==='linux'?tr('linuxOnly'):tr('official')}</p>
    <div class="row"><button class="outline" data-cmd="save" data-id="${a.id}">${saved.has(a.id)?tr('unsave'):tr('save')}</button>${sourceButton(a)}${action(a,true)}</div>${controls(a)}<div class="row">${installerButtons(a)}</div>${screenFor(a)}${compare(a)}`)
}
let profiles=[],platformName='Windows x64',platformKey='windows_x64',catalogRevision=0
function pack(index=0,level=3){
  delete dlg.dataset.item
  const profile=profiles[index]
  const choices=profiles.map((p,i)=>'<option value="'+i+'" '+(i===index?'selected':'')+'>'+p.name+'</option>').join('')
  const levels=['Junior','Middle','Senior'].map((l,i)=>'<option value="'+(i+1)+'" '+(level===i+1?'selected':'')+'>'+l+'</option>').join('')
  modal(tr('kit'),'<div class="row"><select id="role">'+choices+'</select><select id="level">'+levels+'</select></div>'+
  profile.ids.slice(0,level).map(appById).map(a=>'<p><label><input type="checkbox" '+(a.windows_x64&&a.windows_x64.kind!=='wsl'?'checked':'disabled')+' value="'+a.id+'"> <b>'+a.name+'</b> · '+a.description+' · '+(a.windows_x64?mib(a.windows_x64.bytes):tr('website'))+'</label></p>'+github(a)).join('')+"<p id=\"total\"></p><div class=\"row\"><button class=\"outline\" data-cmd=\"batch\">"+tr('selected')+"</button><button class=\"primary\" data-cmd=\"install-set\">"+tr('installKit')+"</button></div>")
  const update=()=>{$('#total').textContent=tr('total')+" "+mib(selected().reduce((s,a)=>s+a.windows_x64.bytes,0));dlg.querySelector('[data-cmd=batch]').disabled=!selected().length;dlg.querySelector('[data-cmd=install-set]').disabled=!selected().some(canInstall)}
  dlg.onchange=e=>e.target.matches('select')?pack(+$('#role').value,+$('#level').value):update()
  update()
}
const canInstall=a=>a.exe&&!installed(a.id)&&!inventory.local[a.id]?.archived&&a.windows_x64?.kind!=='installer'
async function installSet(){
 const items=selected().filter(canInstall)
 if(!items.length||!confirm(tr('confirmKit')+"\n"+items.map(a=>a.name+' · '+a.windows_x64.tag).join('\n')))return
 dlg.close();openSection(transfers)
 await Promise.all(items.map(a=>operate(a.id,'install',true)))
 await refreshInventory(false)
 if(section===transfers)openSection(shelf)
 const errors=items.filter(a=>!installed(a.id))
 if(errors.length)alert(errors.map(a=>a.name+' · '+localMessage(reports.get(a.id))).join('\n'))
}
function screenFor(a){
 const key=({'notepad-plus-plus':'notepad',soundcraft:'soundcraft',anicraft:'anicraft'})[a.id]
 return key?"<details open><summary>"+tr('screenshot')+"</summary><img class=\"screen\" src=\"screens/"+key+'.png" alt="'+a.name+'"></details>':''
}
function compare(a){
 const candidates=apps.filter(x=>x.id!==a.id&&x.category===a.category).sort((x,y)=>Number(y.alternative===a.alternative)-Number(x.alternative===a.alternative))
 return "<h3>"+tr('compare')+' · '+tr(a.category)+'</h3>'+[a,...candidates.slice(0,2)].map(x=>'<button class="compare" data-detail="'+x.id+'"><img class="app" src="fallback/'+x.icon+'.svg" alt=""><span><b>'+x.name+'</b><br>'+x.description+'</span><small class="push">'+x.license+'<br>'+(x.windows_x64?mib(x.windows_x64.bytes):tr('site'))+'</small></button>').join('')
}
function installerButtons(a){
 if(a.windows_x64?.kind==='wsl')return ''
 return (a.installers||[]).map((p,i)=>'<button class="outline" data-installer="'+i+'" data-id="'+a.id+"\">"+tr('installer')+" "+p.file.split('.').pop().toUpperCase()+' · '+mib(p.bytes)+'</button>').join('')
}
const pending=new Set()
function startDownload(id){
 if(pending.has(id))return
 pending.add(id)
 scheduleJobs()
 api.core.invoke('download',{id}).catch(e=>{const t=tasks.get(id);if(t)t.error=String(e)}).finally(()=>{pending.delete(id);pollJobs()})
}
function queueButtons(t){
 if(t.done||t.error||t.state==='source')return ''
 return ['cancel',t.state==='paused'?'resume':'pause'].reverse().map(key=>'<button class="outline" data-control="'+key+'" data-id="'+t.app.id+'">'+({pause:tr('pause'),resume:tr('resume'),cancel:tr('cancel')})[key]+'</button>').join('')
}
let polling=false,limit=4,lastJobs=""
function queueSettings(){
 return downloadPreferences()+"<div class=\"row\"><label for=\"parallel\">"+tr('parallel')+"</label><select id=\"parallel\">"+Array.from({length:16},(_,i)=>'<option '+(i+1===limit?'selected':'')+'>'+(i+1)+'</option>').join('')+'</select></div><div id="transfers"></div>'
}
document.addEventListener('change',async e=>{
 if(e.target.id==='parallel'){
 try{limit=await api.core.invoke('parallelism',{limit:+e.target.value})}catch(err){alert(localMessage(String(err)))}
 }
})
async function pollJobs(recover=false){
 if(polling)return
 polling=true
 try{
  const list=await api.core.invoke('jobs')
  if(!Array.isArray(list))return
  const signature=JSON.stringify(list)
  if(!recover&&signature===lastJobs&&!pending.size&&![...tasks.values()].some(t=>t.busy||!t.state))return
  lastJobs=signature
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
    done:job.state==='done',job,
    error:job.error||job.state==='cancelled'||interrupted&&!retryable||job.state==='source'&&!job.active,
    errorKey:job.state==='source'&&!job.active?'interrupted':job.state==='cancelled'?'cancelled':interrupted&&!retryable?'retryCard':''})
  }
  if(list.length||previousSize!==tasks.size)status()
 }catch(e){if(section===transfers)$('#transfers').textContent=localMessage(String(e))}finally{polling=false}
}
let jobTimer
function scheduleJobs(){
 clearTimeout(jobTimer)
 const active=pending.size||[...tasks.values()].some(t=>t.busy||t.state==='queued'||t.state==='source')
 const delay=active||section===transfers?800:document.hidden?12000:3000
 jobTimer=setTimeout(async()=>{await pollJobs();scheduleJobs()},delay)
}
function enqueue(items){
 for(const app of items){tasks.set(app.id,{app,bytes:0,speed:0,total:app.windows_x64.bytes});startDownload(app.id)}
 openSection(transfers)
}
function applyCatalog(data){
 if(!data?.apps)return
 originalCatalog=data
 profiles=originalRoles.map(p=>({...p,name:strings[roleKeys.get(p.name)]||p.name}))
 apps=data.apps.map(translateApp);catalogRevision=data.revision;platformKey=data.target||'windows_x64'
 platformName=({windows_x64:'Windows x64',linux_x64:'Linux x64',macos_arm64:'macOS Apple Silicon',macos_x64:'macOS Intel'})[platformKey]||platformKey
 byId=new Map(apps.map(a=>[a.id,a]))
 searchIndex=buildSearch(data.apps)
 $('#menu').innerHTML=menu([home,catalog,shelf,updates,aiPage,favorites,transfers],['home','grid','book','sync','code','star','down'])
 $('#categories').innerHTML=menu([...new Set(apps.map(a=>a.category).filter(c=>c!==aiPage))],['book','grid','tool','play','list','code','tool','bag'])
 menuSection=section
 const current=license.value
 license.length=1
 for(const name of new Set(apps.map(a=>a.license)))license.add(new Option(name,name))
 license.value=current
}
async function synchronize(manual=false){
 try{
 const next=await api.core.invoke('sync_catalog')
 if(next?.revision>catalogRevision){applyCatalog(next);render()}
 if(manual)alert(tr('revision')+" "+catalogRevision)
 }catch(e){if(manual)alert(localMessage(String(e)))}
}
async function checkLauncher(manual=false){
 try{
 const v=await api.core.invoke('launcher_update',{install:false})
 if(v){$('#launcher').dataset.version=v;$('#launcher').textContent=tr('updateNow')+" · "+v;$('#launcher').hidden=false}
 else {$('#launcher').hidden=true;delete $('#launcher').dataset.version;if(manual)alert(tr('noUpdates'))}
 }catch(e){if(manual)alert(localMessage(String(e)))}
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
 if(!confirm(tr('confirmInstaller')+" "+a.installers[installer].file+'?'))return
 dlg.close();openSection(transfers)
 await api.core.invoke('installer',{id,index:+installer});return
 }
 await api.core.invoke('control_job',{id,action:control})
 if(control==='resume'){
 const jobs=await api.core.invoke('jobs')
 if(jobs.some(j=>j.id===id&&!j.active&&j.state==='queued'))startDownload(id)
 }
 await pollJobs()
 }catch(err){alert(localMessage(String(err)))}
})
const selected=()=>Array.from(dlg.querySelectorAll('input:checked'),el=>appById(el.value))
let lastFooter=''
function taskMessage(t){
 if(t.errorKey)return tr(t.errorKey)
 if(t.error)return localMessage(t.error)
 if(!t.done)return ''
 const j=t.job,source=j.sourcePath||localMessage(j.sourceError)
 return tr('verified')+' · '+j.path+(source?' · '+tr('sourceLabel')+' '+source:'')
}
function status(){
  const all=[...tasks.values()]
  const history=all.filter(t=>t.done||t.error)
  const paused=all.filter(t=>!t.done&&!t.error&&t.state==='paused')
  const list=all.filter(t=>!t.done&&!t.error&&t.state!=='paused')
  const bytes=list.reduce((s,t)=>s+t.bytes,0),total=list.reduce((s,t)=>s+t.total,0)
  const speed=list.reduce((s,t)=>s+(t.busy?t.speed:0),0)
  const footerMarkup=`<button data-cmd="tasks">${icon('down')} ${tr('downloads')} · ${list.length}</button>`+
    (total?`<progress value="${bytes}" max="${total}"></progress><small>${mib(bytes)} / ${mib(total)}</small><b class="accent">${mib(speed)}${tr('perSecond')}</b>`:paused.length?'':"<small>"+tr('noJobs')+"</small>")+
    (paused.length?"<small>"+tr('paused')+" · "+paused.length+'</small>':'')+
    "<button class=\"push\" data-cmd=\"folder\">"+tr('openFolder')+"</button>"
  if(footerMarkup!==lastFooter){$('footer').innerHTML=footerMarkup;lastFooter=footerMarkup}
  if(section===transfers&&!search.value.trim()&&!license.value){
    if(!$('#transfers'))result.innerHTML=queueSettings()
    const rows=items=>items.map(t=>
    `<div class="panel"><div class="row"><b>${t.app.name}</b><small>${mib(t.bytes)} / ${mib(t.total)}</small><progress value="${t.bytes}" max="${t.total}"></progress><small>${t.busy?mib(t.speed)+tr('perSecond')+(t.speed>1024?' · ~'+Math.ceil((t.total-t.bytes)/t.speed)+" "+tr('seconds'):''):''}</small>${t.error&&t.file===t.app.windows_x64?.file?action(t.app):queueButtons(t)}</div><p>${escapeText(taskMessage(t)||(t.state==='source'?tr('fetchingSource'):t.state==='paused'?tr('pause'):t.busy?tr('downloading'):tr('waiting')))}</p>${github(t.app)}</div>`
    ).join('')
    $('#transfers').innerHTML=(rows(list)||heading(tr('noJobs')))+
      (paused.length?heading(tr('paused')+" · "+paused.length)+rows(paused):'')+
      (history.length?heading(tr('history')+" · "+history.length)+rows(history):'')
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
  if(cmd==='refresh-models')return refreshModels(true)
  if(['github','store','official','folder','models','license','secondLicense','source'].includes(cmd)){
    if(api){e.preventDefault();api.core.invoke('visit',{id:id||'',kind:cmd}).catch(err=>alert(localMessage(String(err))))}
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
search.oninput=()=>{clearTimeout(timer);timer=setTimeout(()=>{$('main').scrollTop=0;render()},50)}
license.onchange=render
async function init(){
  const media=matchMedia('(prefers-color-scheme: light)')
  const theme=()=>document.body.classList.toggle('light',media.matches)
  theme();media.addEventListener('change',theme)
  const [roles,data]=await Promise.all([
    fetch('profiles.json').then(r=>r.json()),
    (async()=>api&&await api.core.invoke('snapshot')||fetch('catalog.json').then(r=>r.json()))(),
    refreshInventory(false),initLanguages()
  ])
  originalRoles=roles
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
  render()
  if(api){limit=await api.core.invoke("parallelism",{limit:null}).catch(()=>4)||4;monitor();pollJobs(true);scheduleJobs();synchronize();checkLauncher();setInterval(()=>{synchronize();checkLauncher()},6*3600000)}
}
init().catch(err=>result.textContent=localMessage(String(err)))
