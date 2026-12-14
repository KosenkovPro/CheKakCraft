// Original illustration studies for the catalog. No third-party artwork.
function paint(c){
let k=+c.dataset.k,w=c.width=1200,h=c.height=540,x=c.getContext("2d"),seed=84
function r(){return (seed=seed*16807%2147483647)/2147483647}
function bg(a,b,d){let g=x.createLinearGradient(0,0,180,h);[a,b,d].forEach((v,i)=>g.addColorStop(i/2,v));x.fillStyle=g;x.fillRect(0,0,w,h)}
function dot(a,b,s,col){x.fillStyle=col;x.beginPath();x.arc(a,b,s,0,7);x.fill()}
if(k===6){bg("#161c32","#424b69","#0b1321");for(let j=0;j<7;j++){for(let i=0;i<6;i++){x.fillStyle=["#478eaa","#895aad","#2eb6af","#6079b2","#ad688a"][(i+j)%5];x.fillRect(i*255-j*60,100+j*54,242,48)}}x.fillStyle="#ff9d67";x.fillRect(716,30,6,490);x.fillRect(696,30,46,24)}else if(k===1||k===4){
bg(...(k===1?['#221449','#884dbf','#ffb89a']:['#10294d','#2288ba','#a1fff1']))
x.translate(682,270);x.rotate(-.43);x.scale(1.14,.86)
for(let i=0;i<572;i++){
let a=i/91,u=Math.cos(a)*249,v=Math.sin(a)*146+Math.sin(a*3)*72,b=105+23*Math.sin(a*4)
let g=x.createRadialGradient(u-25,v-31,3,u,v,b)
;(k===1?['#fff2c6','#ffa5a1','#c455ce','#542482','#281558']:['#d7ffff','#56ffe4','#27aadf','#4242bb','#211060']).forEach((t,j)=>g.addColorStop([0,.31,.59,.9,1][j],t))
dot(u,v,b,g);if(i%2===0){x.strokeStyle='#ffffff42';x.lineWidth=1.5;x.stroke()}
}
}else if(k===2){
bg('#ffe6ae','#ff9677','#bd4565')
for(let i=0;i<24;i++){
x.save();x.translate(r()*1200,r()*540);x.rotate(r()*6);let s=36+r()*120
for(let j=0;j<7;j++){x.rotate(.898);x.fillStyle=['#573052','#e93959','#fff4d2','#ffbc48','#dd3754'][i%5];x.beginPath();x.ellipse(s*.64,0,s*.68,s*.26,0,0,7);x.fill();x.fillStyle='#45172f48';x.fillRect(0,0,s,2)}
dot(0,0,s*.27,'#46213d');for(let j=0;j<28;j++)dot((r()-.5)*s*.36,(r()-.5)*s*.36,2,'#ffb25f');x.restore()
}
}else if(k===3){
bg('#153458','#086e83','#5be5bd')
for(let i=0;i<5;i++){x.save();x.translate(435+i*91,285-i*15);x.rotate(.37);x.fillStyle=['#0a534e','#18b999','#8feabb','#fffdf0','#f4faff'][i];x.fillRect(-155,-189,310,378);x.fillStyle='#0a857d';for(let j=0;j<4;j++)x.fillRect(-112,20+j*24,210-j*19,8);x.fillRect(-112,-125,69,106);x.fillStyle='#39d0aa';x.fillRect(-32,-76,60,57);x.fillStyle='#ffae55';x.fillRect(40,-105,66,86);x.restore()}
}else{
let sunset=k===5
bg(...(sunset?['#502f77','#ff997d','#ffd699']:['#062f48','#44c1c4','#ffdc9b']))
for(let i=0;i<250;i++)dot(r()*1200,r()*215,r()*1.5,'#fff9')
let sun=831;let glow=x.createRadialGradient(sun,230,60,sun,230,265);glow.addColorStop(0,'#ffde90cc');glow.addColorStop(1,'#ffda9100');dot(sun,230,265,glow);dot(sun,230,71,'#fff6d4')
for(let j=0;j<6;j++){
let col=(sunset?['#d86f78','#ac5168','#803f60','#542e54','#30274b','#18192f']:['#67b7b0','#36989d','#1b7c87','#11606d','#094458','#082b3c'])[j]
let n=0
for(let a=0;a<1200;a++){
n=.965*n+(r()-.5)*5;let b=258+j*46-Math.abs(a-805)*.28+Math.sin(a/89+j*3)*41+Math.sin(a/32+j)*14+n
x.fillStyle=col;x.fillRect(a,b,1.3,550)
if(j>=4&&r()<.21){let s=r()**3*(j===5?116:43);for(let z=0;z<9;z++){let d=s*.015*z;x.fillRect(a-d,b-s+z*s/9,2*d+1,s/7)}}
}}
for(let i=0;i<7;i++){let a=660+r()*415,b=100+r()*88;x.beginPath();x.moveTo(a-9,b-3);x.lineTo(a,b+2);x.lineTo(a+9,b-4);x.strokeStyle='#15364b';x.lineWidth=2;x.stroke()}
}
let im=x.getImageData(0,0,w,h),p=im.data
for(let i=0;i<p.length;i+=4){let n=(r()-.5)*15;for(let j=0;j<3;j++)p[i+j]+=n}
x.putImageData(im,0,0)
}

const originalPaint=paint
paint=function(c){
 if(c.closest('.hero'))return lake(c)
 const card=c.closest('.card')
 if(!card)return originalPaint(c)
 let frame=document.createElement('div')
 frame.className='cover';c.replaceWith(frame);frame.appendChild(c)
 if(c.dataset.k==='6'){
 c.dataset.k=0
 frame.insertAdjacentHTML('beforeend','<svg viewBox="0 0 300 50"><path d="M14 30H110M113 30H195M198 30H286" stroke="#61ecd6" stroke-width="5"/><path d="M113 30H195" stroke="#ac9bff" stroke-width="5"/><path d="M14 39H286" stroke="#56ede2" stroke-width="4" stroke-dasharray="2 1"/><path d="M133 20V43" stroke="white" stroke-width="2"/></svg>')
 }
 originalPaint(c)
}
function lake(c){
 const W=c.width=2400,H=c.height=500,x=c.getContext('2d'),Y=338,S=1710
 let seed=73
 function r(){return(seed=seed*16807%2147483647)/2147483647}
 function fill(color){x.fillStyle=color;x.fillRect(0,0,W,H)}
 function disk(a,b,q,color){x.fillStyle=color;x.beginPath();x.arc(a,b,q,0,7);x.fill()}
 const sky=x.createLinearGradient(0,0,0,Y)
 ;['#203661','#50729b','#e78d92','#ffbc82','#ffe3aa'].forEach((v,i)=>sky.addColorStop(i/4,v))
 fill(sky)
 let g=x.createRadialGradient(S,199,44,S,199,490)
 g.addColorStop(0,'#ffde84');g.addColorStop(.38,'#ff996a91');g.addColorStop(1,'#fb735200');fill(g)
 for(let i=0;i<680;i++)disk(r()*W,r()**2*144,r()*1.5,'#fff9')
 for(let j=0;j<90;j++){
 let a=r()*W,b=40+r()*200
 for(let i=0;i<9;i++){
 x.fillStyle='#ffdeae15';x.beginPath();x.ellipse(a+r()*165,b+r()*7,4+r()*95,1+r()*3,-.03,0,7);x.fill()}
 }
 x.shadowBlur=42;x.shadowColor='#fff2a1';disk(S,200,65,'#fffad1');x.shadowBlur=0
 function pine(a,b,h,col){
 x.fillStyle=col;x.fillRect(a-h*.011,b-h,h*.022,h)
 for(let i=1;i<32;i++){
 let t=i/32,s=h*t*(.065+r()*.115),v=b-h+t*h*.91
 x.beginPath();x.moveTo(a,v-h*.12);x.lineTo(a-s,v);x.lineTo(a,v-h*.02);x.lineTo(a+s*r()*1.45,v+h*.025);x.fill()
 }}
 let colors=['#b96c79','#865674','#564968','#333956','#1a344b','#0e293d','#091b2b']
 for(let j=0;j<7;j++){
 let n=0
 for(let i=0;i<W;i++){
 n=n*.973+(r()-.5)*3
 const d=Math.abs(i-S),h=219+j*29-d*(.16+j*.016)+Math.cos(i/73+j*3)*22+Math.sin(i/23+j)*6+n
 x.fillStyle=colors[j];x.fillRect(i,h,1,Y-h>0?Y-h:0)
 if(h<Y&&j>3&&r()<.32)pine(i,h+2,r()**3*(j-3)*10+3,colors[j])
 }}
 for(let y=Y;y<H;y++){
 let t=(y-Y)/(H-Y),dx=(r()-.5)*(10+46*t)
 x.drawImage(c,0,Y-1-(y-Y),W,1,dx,y,W,1)
 x.fillStyle='rgba(12,44,68,'+(.18+t*.55)+')';x.fillRect(0,y,W,1)
 x.fillStyle='#ffdc8d85';x.fillRect(S+(r()-.5)*(60+t*211),y,6+r()*65,1)
 }
 for(let i=0;i<2100;i++){x.fillStyle=r()<.5?'#ffdab51f':'#0a1c3533';x.fillRect(r()*W,Y+r()*(H-Y),r()*83,1+r())}
 for(let i=0;i<W;i++){
 let ground=548-Math.max(0,i-1870)*.35-Math.max(0,1490-i)*.51+Math.sin(i/72)*10
 x.fillStyle='#071827';x.fillRect(i,ground,1,H)
 if(ground<H&&r()<.13)pine(i,ground+6,(H-ground)*r()**3*1.35+9,'#071827')
 }
 for(let i=0;i<8;i++){
 let a=1370+r()*243,b=54+r()*81,z=6+r()*10
 x.beginPath();x.moveTo(a-z,b-4);x.quadraticCurveTo(a-3,b-4,a,b+2);x.quadraticCurveTo(a+4,b-6,a+z,b-6);x.strokeStyle='#282741';x.lineWidth=2.2;x.stroke()
 }
 let im=x.getImageData(0,0,W,H),p=im.data
 for(let i=0;i<p.length;i+=4){let n=(r()-.5)*10;for(let j=0;j<3;j++)p[i+j]+=n}
 x.putImageData(im,0,0)
}

