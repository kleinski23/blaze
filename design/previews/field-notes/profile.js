(() => {
 const hud=$('playerHUD'), calendar=$('calendar'), badge=$('badge'), panel=$('customize');
 const phases=[['dawn','6:00 AM'],['day','10:20 AM'],['dusk','6:20 PM'],['night','10:00 PM']];
 let phase=1,day=8;
 function update(){
  const [name,time]=phases[phase],next=phases[(phase+1)%4][0];
  main.dataset.phase=name;
  $('dayCount').textContent='Day '+day;
  $('dayCount').style.fontSize=day>99?'26px':day>9?'30px':'32px';
  calendar.querySelector('time').textContent=time;
  calendar.title='Advance to '+next;
  calendar.setAttribute('aria-label','Day '+day+', '+time+'. '+calendar.title);
 }
 calendar.onclick=()=>{
  phase=(phase+1)%4;
  if(!phase)day++;
  const page=calendar.firstElementChild,old=page.cloneNode(true);
  update();
  if(motion.matches)return;
  if(!phase){
   old.style.cssText='position:absolute;inset:0;pointer-events:none';
   old.setAttribute('aria-hidden','true');calendar.append(old);
   old.animate([{transform:'rotateX(0deg)'},{transform:'rotateX(60deg)',opacity:.9},{transform:'rotateX(115deg)',opacity:0}],{duration:360,easing:'ease-in-out'}).onfinish=()=>old.remove();
  }
  $('clock').animate([{opacity:0,transform:'translateY(5px)'},{opacity:1,transform:'none'}],{duration:190});
  $('dayCount').animate([{transform:'translateY(3px)',opacity:.65},{transform:'none',opacity:1}],{duration:200,delay:phase?0:180});
 };
 function toggle(open){
  panel.hidden=!open;badge.setAttribute('aria-expanded',String(open));
  if(open){
   $('rarity').selectedIndex=$('theme').selectedIndex=0;
   badges.forEach(b=>b.hidden=false);
   showFrame(worn??0);
   $("record").textContent="Day "+day+" · 56 harvests · 14 fish landed"
  }
  if(open&&!motion.matches)panel.animate([{opacity:0,transform:'translateY(-6px)'},{opacity:1,transform:'none'}],{duration:160})
 }
 badge.onclick=()=>toggle(panel.hidden);
 $('doneBadge').onclick=()=>{toggle(false)};
 document.addEventListener('pointerdown',e=>{if(!panel.hidden&&!panel.contains(e.target)&&!badge.contains(e.target))toggle(false)});
 document.addEventListener('keydown',e=>{if(!panel.hidden&&e.key==='Escape'){e.stopImmediatePropagation();toggle(false);badge.focus()}},true);
 const themes=['Forest','Harvest','Hemp','Coast','Orchard','Alpine','Moon','Sun'];
 const ranks=['Starter','Common','Uncommon','Rare','Epic','Legendary','Mythic','Heirloom'];
 const badges=[],wear=$('wear');
 let worn=0,picked=0;
 function frame(el,n){
  el.hidden=n===null;
  if(n===null)return;
  el.style.setProperty('--col',n%8*100/7+'%');
  el.style.setProperty('--row',Math.floor(n/8)*100/7+'%');
 }
 function showFrame(n){
  picked=n;
  const rank=Math.floor(n/8);
  $('frameName').textContent=themes[n%8]+' · '+ranks[rank];
  frame(panel.querySelector('.rim'),n);
  badges.forEach((b,i)=>{b.setAttribute('aria-pressed',n===i);b.classList.toggle('worn',worn===i)});
  wear.disabled=rank>=4;
  wear.textContent=wear.disabled?'Locked':n===worn?'Unequip':'Equip';
  $('award').textContent=rank<4?['First day','First harvest','Growing roots','Seasoned farmer'][rank]:['Reach farm level 5','Complete 100 harvests','Land 50 fish','Complete all milestones'][rank-4];
  if(!motion.matches)panel.querySelector('.rim').animate([{opacity:.25,scale:'.95'},{opacity:1,scale:'1'}],{duration:180})
 }
 function filter(){
  badges.forEach((b,i)=>b.hidden=($('rarity').selectedIndex&&$('rarity').selectedIndex!==1+Math.floor(i/8))||($('theme').selectedIndex&&$('theme').selectedIndex!==1+i%8));
  showFrame(badges.findIndex(b=>!b.hidden))
 }
 for(const [id,options] of [['rarity',['All rarities',...ranks]],['theme',['All themes',...themes]]]){
  options.forEach(s=>$(id).add(new Option(s)));$(id).onchange=filter;
 }
 for(let n=0;n<64;n++){
  const b=btn($('frames'),themes[n%8]+' · '+ranks[Math.floor(n/8)],()=>showFrame(n));
  b.classList.toggle('locked',n>=32);const sprite=document.createElement('i');frame(sprite,n);b.append(sprite);badges.push(b)
 }
 $('earned').textContent='32 / 64 unlocked';
 wear.onclick=()=>{
  worn=picked===worn?null:picked;frame(badge.querySelector('.rim'),worn);showFrame(picked);
  if(!motion.matches)badge.animate([{scale:'.93'},{scale:'1'}],{duration:180})
 };
 if(location.protocol!=='file:'||navigator.userAgent.includes('Electron/')){
  import('./portrait.js').catch(()=>{$('paints').textContent='3D preview unavailable. Showing the default farmer.'})
 }
 update();
 if(location.hash==='#badges')toggle(true);
})();
