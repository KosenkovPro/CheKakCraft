// Load only the official resources packaged with this build.
let prefixes,bindings,languages,locale,languageChoice,originalCatalog,originalRoles,decimal,integer
let strings={},nativeKeys=new Map(),categoryKeys=new Map(),roleKeys=new Map()
const packs=new Map()
const readJSON=async path=>{
 const response=await fetch(path)
 if(!response.ok)throw Error(path)
 return response.json()
}
function resources(code){
 if(!Object.hasOwn(languages,code))throw Error('Unsupported language')
 if(!packs.has(code))packs.set(code,Promise.all(['interface','catalog','messages'].map(group=>
  readJSON('locales/'+code+'/'+group+'.json'))).then(parts=>Object.assign({},...parts)))
 return packs.get(code)
}
function resolveLanguage(choice){
 if(Object.hasOwn(languages,choice))return choice
 for(const name of navigator.languages){
  const prefix=name.split('-')[0]
  const code=Object.keys(languages).find(k=>k===name||k.split('-')[0]===prefix)
  if(code)return code
 }
 return 'en'
}
const tr=key=>strings[key]??key
function localMessage(text){
 if(text===nativeOpened)return tr('opened')
 if(text===nativeWaiting)return tr('waitClose')
 const key=nativeKeys.get(text)
 if(key)return tr(key)
 if(!text)return ''
 if(text==='working'||text==='verifying')return tr(text)
 for(const [id,prefix] of Object.entries(prefixes||{})){
  if(text.startsWith(prefix))return tr(id)+' · '+text.slice(prefix.length)
 }
 if(text.startsWith('WSLg · ')){
  const parts=text.split(' · ')
  if(parts.length===2)return text
  return tr('wslError')+' · '+(parts[1].match(/\d+/)?.[0]||'WSLg')
 }
 if(text===tr('finishJobs')||(locale==='ru'&&/[а-яё]/i.test(text)))return text
 // OS and network libraries can return text in the Windows display language.
 const network=/https?:|request|dns|timed out/i.test(text)
 const code=network?text.match(/\b[45]\d\d\b/)?.[0]:text.match(/(?:os error |0x)([\da-f]+)/i)?.[0]?.replace(/^os error /i,'')
 return tr(network?'networkError':'systemError')+(code?' · '+code:'')
}
let languageChange=0
async function selectLanguage(choice){
 const version=++languageChange
 const code=resolveLanguage(choice)
 const [en,active]=await Promise.all([resources('en'),resources(code)])
 if(version!==languageChange)return false
 if(!i18next.isInitialized)await i18next.init({lng:code,fallbackLng:'en',load:'currentOnly',resources:{en:{translation:en}},keySeparator:false,initAsync:false})
 i18next.addResourceBundle(code,'translation',active,true,true)
 await i18next.changeLanguage(code)
 if(version!==languageChange)return false
 strings=Object.create(null)
 for(const key of Object.keys(en)){
  if(!active[key])console.warn('Missing translation',code,key)
  strings[key]=i18next.t(key)
 }
 if(api)await api.core.invoke('set_language',{code}).catch(console.warn)
 if(version!==languageChange)return false
 locale=code
 languageChoice=choice
 decimal=new Intl.NumberFormat(code,{minimumFractionDigits:1,maximumFractionDigits:1})
 integer=new Intl.NumberFormat(code)
 nativeKeys=new Map(Object.entries(bindings).map(([k,v])=>[v,k]))
 categoryKeys=new Map(Object.entries(bindings).filter(([k])=>k.startsWith('category_')).map(([k,v])=>[v,k]))
 roleKeys=new Map(Object.entries(bindings).filter(([k])=>k.startsWith('profession_')).map(([k,v])=>[v,k]))
 const launcher=document.querySelector('#launcher')
 if(launcher.dataset.version)launcher.textContent=tr('updateNow')+' · '+launcher.dataset.version
 document.documentElement.lang=code
 document.documentElement.dir=code==='ar'?'rtl':'ltr'
 document.querySelectorAll('[data-i18n]').forEach(n=>n.textContent=tr(n.dataset.i18n))
 document.querySelector('input[type=search]').placeholder=tr('search')
 document.querySelector('#collapse').ariaLabel=tr('collapse')
 document.querySelector('#license').ariaLabel=tr('licenseFilter')
 document.querySelector('#language').textContent='🌐 '+code.split('-')[0].toUpperCase()
 document.querySelector('#language').ariaLabel=tr('language')
 return true
}
async function initLanguages(){
 ;[languages,bindings,prefixes]=await Promise.all([readJSON('locales/languages.json'),readJSON('locales/bindings.json'),readJSON('locales/prefixes.json')])
 const choice=localStorage.getItem('language')||'auto'
 await selectLanguage(Object.hasOwn(languages,choice)?choice:'auto')
}
function translateApp(a){
 const noteKey=a.windowsNote===a.note?'windowsNote_':'note_'
 return {...a,alternative:a.alternative==='Проводник'?tr('explorer'):a.alternative,description:strings['app_'+a.id]||a.description,category:categoryKeys.get(a.category)||a.category,
 note:a.note?(strings[noteKey+a.id]||a.note):a.note}
}
const languagePanel=document.getElementById('language-panel')
function showLanguages(){
 const fields=languagePanel.querySelector('input')
 fields.value=''
 fields.placeholder=tr('findLanguage')
 languagePanel.querySelector('h2').textContent=tr('settings')+' · '+tr('language')
 languagePanel.querySelector('button').ariaLabel=tr('close')
 const list=languagePanel.querySelector('.languages')
 const fill=()=>{
  list.replaceChildren()
  for(const [code,name] of Object.entries({auto:tr('automatic'),...languages})){
   if(![name,code].join(' ').toLowerCase().includes(fields.value.toLowerCase().trim()))continue
   const button=document.createElement('button')
   button.dataset.locale=code
   button.textContent=name+'　'+(code==='auto'?resolveLanguage(code):code)+(code===languageChoice?'　✓':'')
   button.setAttribute('aria-pressed',String(code===languageChoice))
   list.append(button)
  }
 }
 fields.oninput=fill
 fill()
 languagePanel.showModal()
 fields.focus()
}
languagePanel.onclick=async event=>{
 const button=event.target.closest('button')
 if(!button)return
 const code=button.dataset.locale
 if(!code){languagePanel.close();return}
 if(!await selectLanguage(code))return
 localStorage.setItem('language',code)
 languagePanel.close()
 const top=$('main').scrollTop,side=$('aside').scrollTop
 const choice=dlg.open&&$('#role')?[+$('#role').value,+$('#level').value]:null
 const checked=choice?selected().map(a=>a.id):[]
 const opened=dlg.open?dlg.dataset.item:null
 applyCatalog(originalCatalog)
 for(const task of tasks.values())task.app=appById(task.app.id)
 lastJobs=''
 render()
 $('main').scrollTop=top
 $('aside').scrollTop=side
 if(choice){
  pack(...choice)
  dlg.querySelectorAll('input[type=checkbox]').forEach(box=>box.checked=checked.includes(box.value))
  dlg.querySelector('input')?.dispatchEvent(new Event('change',{bubbles:true}))
 }else if(opened)detail(appById(opened))
 if(api)pollJobs()
}
document.addEventListener('click',e=>{if(e.target.closest('[data-language]'))showLanguages()})

const nativeOpened='app_opened',nativeWaiting='waiting_for_exit'
const letters='абвгдеёжзийклмнопрстуфхцчшщъыьэюя'
const latin='a b v g d e yo zh z i y k l m n o p r s t u f kh ts ch sh shch _ y _ e yu ya'.split(' ')
const transliterate=s=>s.replace(/[а-яё]/g,c=>latin[letters.indexOf(c)].replace('_',''))
const normalize=s=>s.toLowerCase().replaceAll('ё','е').normalize('NFC')
function buildSearch(raw){
 return new Map(raw.map((a,i)=>{
  const key='app_'+a.id
  const category=apps[i].category
  const corpus=normalize([a.name,a.alternative,apps[i].alternative,a.description,a.keywords,a.category,a.github,a.license,strings[key],tr(category),i18next.getResource('en','translation',key),i18next.getResource('en','translation',category)].join(' '))
  return [a.id,corpus+' '+transliterate(corpus)]
 }))
}
function matchesWord(terms,word){
 if(terms.includes(word))return true
 const en='qwertyuiop[]asdfghjkl;\'zxcvbnm,.',ru='йцукенгшщзхъфывапролджэячсмитьбю'
 const [from,to]=/[а-я]/.test(word)?[ru,en]:[en,ru]
 return word.length>=3&&terms.includes([...word].map(c=>to[from.indexOf(c)]||c).join(''))
}
function nearWord(a,b){
 if(a.length<5||Math.abs(a.length-b.length)>1)return false
 if(a.length>b.length)return nearWord(b,a)
 let i=0
 while(i<a.length&&a[i]===b[i])i++
 return a.slice(i+Number(a.length===b.length))===b.slice(i+1)||
   a[i]===b[i+1]&&a[i+1]===b[i]&&a.slice(i+2)===b.slice(i+2)
}
