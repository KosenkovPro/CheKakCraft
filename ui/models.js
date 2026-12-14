// Local inventory only. License terms for the weights are independent of the runtime.
const aiPage = 'category_ai'
function modelPanel(){
  return `<section class="panel models">
    <h2>${tr('models')}</h2>
    <p>${tr('modelHint')}</p>
    <div class="row"><button class="outline" data-cmd="models">${tr('modelFolder')}</button>
    <button class="outline" data-cmd="refresh-models">${tr('refresh')}</button></div>
    <div id="inventory"></div></section>`
}
let modelRequest=0,modelCache
async function refreshModels(force=false){
  const target=$('#inventory')
  if(!target)return
  const request=++modelRequest
  target.textContent=tr('reading')
  if(!api){target.textContent=tr('desktop');return}
  if(force||!modelCache||modelCache.folder!==inventory.cache||performance.now()-modelCache.time>15000){
    modelCache={folder:inventory.cache,time:performance.now(),
      lists:Promise.allSettled(['local_models','ollama_models'].map(command=>api.core.invoke(command)))}
  }
  const lists=await modelCache.lists
  if(!target.isConnected||request!==modelRequest)return
  target.replaceChildren()
  for (const [i,list] of lists.entries()){
    const origin=i?'Ollama':'GGUF'
    const title=document.createElement('p')
    title.textContent=origin+' · '+(list.status==='rejected'?localMessage(String(list.reason)):tr('modelCount')+' · '+integer.format(list.value.length))
    target.appendChild(title)
    if(list.status==='rejected')continue
    for(const model of list.value){
      const label=document.createElement('label')
      label.className='row item'
      const input=document.createElement('input')
      input.type='radio'
      input.name='preferred-model'
      input.value=JSON.stringify([origin,model.name])
      input.checked=localStorage.getItem('preferred-model')===input.value
      input.onchange=()=>localStorage.setItem('preferred-model',input.value)
      label.append(input,model.name+' · '+mib(model.size))
      label.title=tr('selectModel')
      target.appendChild(label)
    }
  }
  if(target.querySelector('input'))target.insertAdjacentHTML('beforeend',"<small>"+tr('modelChoice')+"</small>")
}
