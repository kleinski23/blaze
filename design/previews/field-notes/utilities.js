(() => {
const names=['Farm shop','Greenhouse','Breeding','Sell basket'];
const routes=['shop','greenhouse','breeding','selling'];
const prices=[3,5,6,8,10,12,9,11];
const seeds=stock.filter(i=>i.category===2);
const basket=stock.filter(i=>i.category===4);
const values=[6,9,14];
const trays=[];
let shop=0,sow=1,mother=0,donor=2,quantity=1,crossed=false,kind=0;
const dock=document.createElement('nav');dock.id='utilities';main.append(dock);
const dialog=document.createElement('dialog');dialog.id='counter';dialog.setAttribute('aria-labelledby','utilityTitle');document.body.append(dialog);
function key(b,n){
 b.classList.add('keyArt');
 b.style.setProperty('--kx',((n%4)*100/3)+'%');
 b.style.setProperty('--ky',(Math.floor(n/4)*100/3)+'%');
 return b
}
function control(parent,n,label,fn){return key(btn(parent,label,fn),n)}
control(book,0,'Close backpack',()=>mode(false));
$('closeMap').textContent='';$('closeMap').setAttribute('aria-label','Close map');key($('closeMap'),0);
function fitDialog(){dialog.style.setProperty('--scale',0.4*Math.min(innerWidth/1260,innerHeight/705,1.2))}
fitDialog();addEventListener('resize',fitDialog);
function open(i){
 kind=i;quantity=1;update();
 dialog.showModal();
}
names.forEach((name,i)=>control(dock,12+i,name,()=>open(i)));
dialog.addEventListener('close',()=>{if(ready)draw()});
function node(parent,tag,cls,label){
 const el=document.createElement(tag);el.className=cls;if(label!==undefined)el.textContent=label;parent.append(el);return el
}
function row(parent,l,r){
 const line=node(parent,'div','row');node(line,'span','',l);node(line,'b','',r);return line
}
function update(message=''){
 const focus=document.activeElement?.getAttribute('aria-label');
 dialog.replaceChildren();dialog.dataset.kind=routes[kind];
 dialog.style.setProperty('--x',(kind%2)*100+'%');dialog.style.setProperty('--y',kind>1?'100%':'0%');
 control(dialog,0,'Close '+names[kind],()=>dialog.close());
 const content=node(dialog,'div','content'),head=node(content,'div','row heading');
 node(head,'h2','',names[kind]).id='utilityTitle';
 const balance=node(head,'div','balance');node(balance,'i','coin');node(balance,'b','',coins.toLocaleString('en-US'));
 const body=node(content,'div','body'),foot=node(content,'div','bottom');
 function action(info,label,fn,disabled=false){
 const status=node(foot,'span','',message||info);status.setAttribute('role','status');
 const start=btn(foot,label,fn);start.className='action';start.textContent=label;start.disabled=disabled
 }
 function choice(label,index,set,avoid=-1){
 const seed=seeds[index],pick=node(body,'div','choice');
 node(pick,'span','',label);const bar=node(pick,'div','row');
 function move(step){
 let next=(index+step+seeds.length)%seeds.length;
 if(next===avoid)next=(next+step+seeds.length)%seeds.length;
 set(next);update()
 }
 control(bar,6,'Previous '+label,()=>move(-1));picture(bar,seed.id);control(bar,7,'Next '+label,()=>move(1));
 node(pick,'b','',seed.name.replace(/ Seeds$/,''));
 return seed
 }
 if(kind===0){
 const seed=choice('Seed packet',shop,i=>{shop=i;quantity=1});
 const nums=node(body,'div','numbers'),price=prices[shop],cost=price*quantity;
 row(nums,'Price per seed',price+' coins');row(nums,'In backpack',seed.qty);
 const q=node(nums,'div','row');node(q,'span','','Quantity');const step=node(q,'div','row');
 control(step,4,'Decrease quantity',()=>{quantity--;update()}).disabled=quantity<=1;
 node(step,'b','quantity',quantity);
 control(step,5,'Increase quantity',()=>{quantity++;update()}).disabled=cost+price>coins||quantity>=99;
 action(cost>coins?'Not enough coins':'Total · '+cost+' coins','Buy for '+cost,()=>{
 coins-=cost;seed.qty+=quantity;quantity=1;update('Added to backpack')
 },cost>coins)
 }else if(kind===1){
 const seed=choice('Seed packet',sow,i=>sow=i);
 const info=node(body,'div','numbers');row(info,'Nursery trays',trays.length+' / 4');
 const slots=node(info,'div','trays');
 for(let i=0;i<4;i++){const cell=node(slots,'div','');if(trays[i])picture(cell,trays[i])}
 action(trays.length===4?'All trays full':seed.qty+' seeds in backpack','Sow seed',()=>{
 trays.push(seed.id);seed.qty--;update('Sown · Ready tomorrow')
 },trays.length===4||!seed.qty)
 }else if(kind===2){
 if(crossed){
 const done=node(body,'div','notice');picture(done,'k13');node(done,'div','',seeds[mother].name.replace(' Seeds','')+' × '+seeds[donor].name.replace(' Seeds',''));
 action('Ready tomorrow','Close',()=>dialog.close())
 }else{
 const a=choice('Mother',mother,i=>mother=i,donor);node(body,'b','cross','×');const b=choice('Donor',donor,i=>donor=i,mother);
 action(a.qty&&b.qty?'Uses one seed from each parent':'Out of seeds','Cross strains',()=>{a.qty--;b.qty--;crossed=true;update()},!a.qty||!b.qty)
 }
 }else{
 const total=basket.reduce((acc,it,i)=>acc+it.qty*values[i],0);
 if(total){
 const table=node(body,'table','receipt');
 basket.forEach((it,i)=>{if(!it.qty)return;const tr=table.insertRow(),first=tr.insertCell();picture(first,it.id);first.append(it.name);
 tr.insertCell().textContent=it.qty+' × '+values[i];tr.insertCell().textContent=it.qty*values[i]+' coins'});
 action('Total · '+total+' coins','Sell basket',()=>{coins+=total;basket.forEach(it=>it.qty=0);update('Received '+total+' coins')})
 }else{
 node(body,'div','notice','Your basket is empty');action('No fish to sell','Close',()=>dialog.close())
 }
 }
 if(ready)draw();
 if(dialog.open)([...dialog.querySelectorAll('button:enabled')].find(b=>b.getAttribute('aria-label')===focus)||dialog.querySelector('button')).focus({preventScroll:true});
}
const route=routes.indexOf(location.hash.slice(1));if(route>=0)open(route)
})();
