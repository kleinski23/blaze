const $=id=>document.getElementById(id), main=document.querySelector("main"),book=$("book"),world=$("world"),grid=$("grid"),canvas=$("scene"),c=canvas.getContext("2d"),imgs={},ink="#402518",red="#9c3220",paper="#ffeac6",dark="#251709d9";
let coins=1240;function resize(){main.style.setProperty("--s",Math.min(innerWidth/1920,innerHeight/1080))}
resize();onresize=resize;
function box(x,y,w,h,fill=dark,line='#dbbc82',r=14,b=2){
 c.beginPath();c.roundRect(x,y,w,h,r);c.fillStyle=fill;c.fill();c.lineWidth=b;c.strokeStyle=line;c.stroke()
}
function text(s,x,y,size=23,color=ink,align='left',style='bold'){
 c.font=style+' '+size+'px Georgia';c.fillStyle=color;c.textAlign=align;c.textBaseline='middle';c.fillText(s,x,y)
}
function icon(key,x,y,size){
 const im=imgs[key[0]],n=Number(key.slice(1)),w=im.width/4,h=im.height/(key[0]==='s'?2:4);
 c.drawImage(im,n%4*w,Math.floor(n/4)*h,w,h,x-size/2,y-size/2,size,size)
}
function draw(){
 c.clearRect(0,0,canvas.width,canvas.height);
 $('purse').textContent=coins.toLocaleString('en-US');
 box(1597,281,298,47,paper,'#ba9469',7);icon('h3',1621,281,34);icon('h9',1628,307,26);text('Water the beds',1652,306,19);text('3/6',1876,306,22,ink,'right');
 if(!bag){
 box(994,538,137,43);box(1005,545,28,29,paper,ink,6);text('E',1019,561,20,ink,'center');text('Water',1048,559,21,paper);
 }else{c.fillStyle='#180f082e';c.fillRect(0,0,1920,1080)}
}
const motion=matchMedia('(prefers-reduced-motion:reduce)'),categories=['All','Tools','Seeds','Harvest','Fish','Materials'];
const groups=[
 ['t35 t21 t61 t31 t11 t45','Watering can|Pickaxe|Sickle|Hoe|Axe|Basket'],
 ['k11 k12 k13 k14 k21 k22 k23 k24','Blue Dream|Acapulco Gold|Purple Haze|Sour Diesel|Strawberry Cough|OG Kush|Cedar Haze|Hang Krarok',[12,8,7,9,4,5,3,6]],
 ['f52 f53 c65','Cured buds|Packed buds|Harvest basket',[9,7,3]],
 ['o51 o52 o53','Bream|Tuna|Snapper',[4,2,5]],
 ['c17 o65 o68','Wood chips|Shell|Kelp',[26,5,11]]
];
const stock=groups.flatMap(([codes,names,qty],i)=>codes.split(' ').map((id,j)=>({id,name:names.split('|')[j]+(i===1?' Seeds':''),qty:qty?.[j]??1,category:i+1})));
let bag=location.hash==='#inventory',capacity=24,tab=0,selected=stock[6],sorted=false,active=3,leaf,ready=false;
const belt=stock.slice(0,6);
function btn(parent,label,fn){
 const b=document.createElement('button');b.title=label;b.setAttribute('aria-label',label);b.onclick=fn;parent.append(b);return b
}
function picture(parent,id){const img=new Image;img.src='items/'+id+'.png';img.alt='';parent.append(img)}
function renderBelt(){
 $('belt').replaceChildren();
 belt.forEach((item,n)=>{const b=btn($('belt'),item.name,()=>{active=n;renderBelt();$('belt').children[n].focus()});b.classList.toggle('active',n===active);picture(b,item.id);b.insertAdjacentHTML('beforeend','<b>'+(n+1)+'</b>')})
}
function mode(open,map=false){
 if(open||map){$('customize').hidden=true;$('badge').setAttribute('aria-expanded','false')}
 $('playerHUD').inert=open||map;bag=open;book.hidden=!open;world.hidden=!map;
 for(const id of ['menu','belt'])$(id).hidden=open||map;
 $('mini').disabled=open||map;
 if(ready){draw();radar()}
 if(open)render();else leaf?.remove()
}
function inspect(item){
 selected=item;
 for(const b of grid.querySelectorAll('button'))b.setAttribute('aria-pressed',b.dataset.item===item.id);
 const desc=['','Equip this tool to use it on the farm.','Plant in tilled soil and water each day.','Collected on the farm.','Stored in the catch basket.','Collected in the valley.'][item.category];
 const panel=$('detail');panel.replaceChildren();picture(panel,item.id);
 const article=document.createElement('article');panel.append(article);
 article.innerHTML='<h2>'+item.name+'</h2><p>'+desc+'</p><div class="line">In backpack <b>× '+item.qty+'</b></div><div class="line">Category <b>'+categories[item.category]+'</b></div>';
 if(item.category<=2){
 const equip=btn(article,'Equip',()=>{const prev=belt.indexOf(selected);if(prev>=0)active=prev;else belt[active]=selected;mode(false)});equip.id='equip';equip.textContent='Equip'
 }
 if(!motion.matches)panel.animate([{opacity:.45,transform:'translateY(5px)'},{opacity:1,transform:'none'}],{duration:155})
}
function turn(n){
 if(n===tab)return;
 const forward=n>tab;leaf?.remove();
 if(!motion.matches){
 leaf=document.createElement('div');leaf.className='leaf';book.append(leaf);
 leaf.style.left=forward?'865px':'82px';leaf.style.transformOrigin=forward?'left center':'right center';
 const page=leaf;
 const a=page.animate([0,65,112,178].map((v,i)=>({transform:'perspective(2350px) rotateY('+v*(forward?-1:1)+'deg)',filter:'brightness('+[1,.88,.82,1][i]+')',opacity:[.98,1,1,0][i]})),{duration:365,easing:'ease-in-out'});
 a.onfinish=()=>page.remove()
 }
 tab=n;grid.scrollTop=0;render();$('tabs').children[n].focus({preventScroll:true})
}
function render(){
 const tabs=$('tabs');tabs.replaceChildren();
 categories.forEach((name,n)=>{const b=btn(tabs,name,()=>turn(n));b.textContent=name;b.classList.toggle('chosen',n===tab);b.setAttribute('aria-pressed',n===tab)});
 const list=stock.filter(it=>it.qty&&(!tab||it.category===tab));
 if(sorted)list.sort((a,b)=>a.name.localeCompare(b.name));
 const before=grid.scrollTop;grid.replaceChildren();
 for(let i=0;i<capacity;i++){
 const it=list[i];
 if(!it){const empty=document.createElement('div');empty.className='cell';grid.append(empty);continue}
 const b=btn(grid,it.name+' × '+it.qty,()=>inspect(it));b.className='cell';b.dataset.item=it.id;picture(b,it.id);
 if(it.qty>1)b.insertAdjacentHTML('beforeend','<b>'+it.qty+'</b>')
 }
 grid.scrollTop=before;
 if(list.length)inspect(list.includes(selected)?selected:list[0]);
 else $('detail').textContent='No items in this category';
 $('capacity').textContent=stock.filter(i=>i.qty).length+' / '+capacity+' slots'
}
$('more').onclick=()=>{
 capacity+=6;render();grid.scrollTop=grid.scrollHeight
};
$('sort').onclick=()=>{sorted=!sorted;$('sort').textContent=sorted?'Reset sort':'Sort';render();grid.scrollTop=0};
$('closeBook').onclick=()=>mode(false);
$('mini').onclick=()=>mode(false,true);
$('closeMap').onclick=()=>mode(false);
$('clearPin').onclick=()=>{pin=null;radar()};
const mini=$('mini').firstElementChild,map=$('panel').querySelector('canvas');
let x=200,y=160,pin=null;
const land=document.createElement('canvas');land.width=2800;land.height=1560;
async function drawTown(){
 const g=land.getContext('2d');g.scale(2,2);g.drawImage(imgs.v,0,0,1400,780);
 g.translate(940,400);g.lineCap='round';g.lineJoin='round';
 for(const path of town.paths){
 g.beginPath();for(const [u,v] of path)g.lineTo(u*6.5,v*6.5);
 g.strokeStyle='#aa8859';g.lineWidth=9;g.stroke();g.strokeStyle='#ebcf97';g.lineWidth=6;g.stroke()}
 const trees=await Promise.all(['oak-tree','apple-tree','young-oak'].map(async name=>{const i=new Image;i.src='items/'+name+'.webp';await i.decode();return i}));town.trees.forEach(([u,v,size],n)=>{const i=trees[n%3],w=22+size*8,h=w*i.height/i.width;g.drawImage(i,u*6.5-w/2,v*6.5-h/2,w,h)})
 const icons={};
 await Promise.all([...new Set(town.sites.map(([name])=>name))].map(name=>{const i=icons[name]=new Image;i.src='items/'+name+'.webp';return i.decode()}));
 for(const [name,[u,v]] of town.sites){const i=icons[name],w=name==='farmhouse'?47:name==='campfire'?19:33,h=w*i.height/i.width;g.drawImage(i,u*6.5-w/2,v*6.5-h/2,w,h)}
}
function radar(){
 const ctx=mini.getContext('2d'),a=29*Math.PI/180;
 ctx.fillStyle='#77a7ad';ctx.fillRect(0,0,233,233);
 ctx.save();ctx.translate(116.5,116.5);ctx.rotate(a);ctx.scale(233/200,233/200);
 ctx.drawImage(land,-740-x,-240-y,1400,780);
 if(pin){const dx=pin.x-x,dy=pin.y-y,ratio=Math.min(1,82/Math.hypot(dx,dy));dot(ctx,dx*ratio,dy*ratio,4,'#ffbc38')}
 ctx.restore();dot(ctx,116,116,9,red);dot(ctx,165,27,15,paper);
 ctx.fillStyle=ink;ctx.font='bold 18px Georgia';ctx.fillText('N',158,33);
 if(world.hidden)return;
 const g=map.getContext('2d');g.drawImage(land,0,0,1400,780);
 g.font='bold 22px Georgia';g.lineWidth=4;g.strokeStyle=paper;g.fillStyle=ink;
 for(const [name,px,py] of [['Lantern Cape',152,-46],['West Pond',-98,-20],['Farm',224,84],['Stone Terrace',-28,182],['Harbour',396,182],['Marina',362,262],['Town',-12,302]]){
 g.strokeText(name,px+740,py+240);g.fillText(name,px+740,py+240)}
 if(pin){g.save();g.setLineDash([7,6]);g.strokeStyle=red;g.lineWidth=3;g.beginPath();g.moveTo(x+740,y+240);g.lineTo(pin.x+740,pin.y+240);g.stroke();g.restore();dot(g,pin.x+740,pin.y+240,11,'#ffbc38')}
 dot(g,x+740,y+240,10,red);$('distance').textContent=pin?Math.round(Math.hypot(pin.x-x,pin.y-y)/6.5)+' m':'';
 $('clearPin').hidden=!pin
}
function dot(g,x,y,r,color){g.beginPath();g.arc(x,y,r,0,Math.PI*2);g.fillStyle=color;g.fill();g.strokeStyle='#fff3dc';g.lineWidth=2;g.stroke()}
map.onclick=e=>{const r=map.getBoundingClientRect();pin={x:(e.clientX-r.left)*1400/r.width-740,y:(e.clientY-r.top)*780/r.height-240};radar()};
onkeydown=e=>{
 const k=e.key.toLowerCase();if(!ready||!$('customize').hidden||document.querySelector('dialog[open]'))return;
 if(k==='escape')mode(false);
 else if(!e.repeat&&k==='i')mode(!bag);
 else if(!e.repeat&&k==='m')mode(false,world.hidden);
 else if(bag&&['arrowleft','arrowright'].includes(k)&&$('tabs').contains(document.activeElement)){turn((tab+(k==='arrowright'?1:5))%6)}
 else if(!bag){
 if('123456'.includes(k)&&k.length===1&&world.hidden){active=Number(k)-1;renderBelt()}
 if(['w','s','a','d'].includes(k)){x=Math.min(660,Math.max(-740,x+6.5*((k==='d')-(k==='a'))));y=Math.min(540,Math.max(-240,y+6.5*((k==='s')-(k==='w'))));radar()}
 }
};
['Journal','Backpack','Map','Settings'].forEach((label,i)=>{
 const b=btn($('menu'),label,()=>mode(i<2,i===2));b.disabled=i===3;
 const icon=document.createElement('i');icon.style.backgroundPosition=((6+i)%4)*100/3+'% '+Math.floor((6+i)/4)*100/3+'%';b.append(icon)
});
renderBelt();
Promise.all(Object.entries({h:'../../../assets/farm/ui/field-notes/hud.png',v:'items/valley.webp'}).map(([k,url])=>{const img=imgs[k]=new Image;img.src=url;return img.decode()})).then(drawTown).then(()=>{ready=true;mode(bag,location.hash==='#map')})





