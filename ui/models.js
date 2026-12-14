// Local inventory only. License terms for the weights are independent of the runtime.
const aiPage = 'Локальный ИИ'
function modelPanel(){
  return `<section class="panel models">
    <h2>Мои модели</h2>
    <p>Папка «Загрузки / CheKakCraft / Models» и локальный сервер Ollama. Лицензии весов проверяйте у автора каждой модели.</p>
    <div class="row"><button class="outline" data-cmd="models">Открыть папку GGUF ↗</button>
    <button class="outline" data-cmd="refresh-models">Обновить список</button></div>
    <div id="inventory"></div></section>`
}
let modelRequest=0
async function refreshModels(){
  const target=$('#inventory')
  if(!target)return
  const request=++modelRequest
  target.textContent='Читаем локальные модели…'
  if(!api){target.textContent='Доступно в настольном приложении';return}
  const lists=await Promise.allSettled(['local_models','ollama_models'].map(command=>api.core.invoke(command)))
  if(!target.isConnected||request!==modelRequest)return
  target.replaceChildren()
  for (const [i,list] of lists.entries()){
    const origin=i?'Ollama':'GGUF'
    const title=document.createElement('p')
    title.textContent=origin+' · '+(list.status==='rejected'?String(list.reason):list.value.length+' моделей')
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
      label.title='Выбрать основной моделью в CheKakCraft'
      target.appendChild(label)
    }
  }
  if(target.querySelector('input'))target.insertAdjacentHTML('beforeend','<small>Выбор основной модели сохраняется только в CheKakCraft.</small>')
}
