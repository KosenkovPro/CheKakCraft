// Pre-rendered by scripts/build_covers.py. The timeline reuses the landscape.
const timelineOverlay='<svg viewBox="0 0 300 50"><path d="M14 30H110M113 30H195M198 30H286" stroke="#61ecd6" stroke-width="5"/><path d="M113 30H195" stroke="#ac9bff" stroke-width="5"/><path d="M14 39H286" stroke="#56ede2" stroke-width="4" stroke-dasharray="2 1"/><path d="M133 20V43" stroke="white" stroke-width="2"/></svg>'
function cover(a){
  const key=a.id==='vectorcraft'?1:a.cover
  const image=Number.isInteger(key)&&key>=0&&key<=5?key:0
  return `<div class="cover"><img class="pic" src="covers/${image}.webp" width="1200" height="540" alt="" decoding="sync">${key===6?timelineOverlay:''}</div>`
}
