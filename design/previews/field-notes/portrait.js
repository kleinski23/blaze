import * as T from 'three';
import {GLTFLoader} from '../../../desktop/node_modules/three/examples/jsm/loaders/GLTFLoader.js';

const model=await new GLTFLoader().loadAsync('../../../assets/farm/people/player.glb');
const scene=new T.Scene(), paints=new Map();
scene.add(model.scene);
model.scene.traverse(node=>{
 if(node.name.startsWith('Tool_'))node.visible=false;
 if(!node.isMesh)return;
 for(const m of [node.material].flat())paints.set(m.name,m);
});
const mixer=new T.AnimationMixer(model.scene);
mixer.clipAction(T.AnimationClip.findByName(model.animations,'idle')).play();
mixer.update(.15);
scene.updateMatrixWorld(true);
const head=model.scene.getObjectByName('mixamorigHead');
const center=head.getWorldPosition(new T.Vector3());
const scale=center.y;
center.y+=scale*.068;
const span=scale*.29;
const camera=new T.OrthographicCamera(-span,span,span,-span,.01,scale*10);
camera.position.copy(center).add(new T.Vector3(-.32,.10,1).multiplyScalar(scale*2));
camera.lookAt(center);
const light=new T.DirectionalLight(0xffedd3,2);
light.position.set(3,6,4);
scene.add(light,new T.HemisphereLight(0xfff7ec,0xffcfb5,1.8));
const renderer=new T.WebGLRenderer({alpha:true,antialias:true});
renderer.setSize(384,384);
function render(){
 renderer.render(scene,camera);
 const url=renderer.domElement.toDataURL();
 document.querySelectorAll('.farmer').forEach(el=>el.src=url);
}
for(const [name,label] of [['hair','Hair'],['skin','Skin'],['accent','Vest'],['eyes','Eyes']]){
 const paint=paints.get(name);
 if(!paint)continue;
 const field=document.createElement('label'),input=document.createElement('input');
 field.textContent=label;input.type='color';input.value='#'+paint.color.getHexString();
 input.addEventListener('change',()=>{paint.color.set(input.value);render()});
 field.append(input);document.getElementById('paints').append(field);
}
render();


// The wardrobe GLB shares the player's rig. Bind only the chosen meshes to it.
const styles=document.createElement('div');
styles.id='styles';
document.getElementById('paints').after(styles);
const options=[
 ['Hair',['Swept','Bob','Braids','Bun','Curly','Cropped','Locs']],
 ['Face',['None','Glasses','Rounds','Shades','Beard','Hoops']],
 ['Top',['Vest','Flannel','Sweater','Coat','Poncho','Tee']]
];
const slots=new Map();
let wardrobe;
const stockHair=model.scene.getObjectByName('hairswept');
let rig;
model.scene.traverse(node=>{if(node.isSkinnedMesh)rig=node.skeleton});
async function replacePart(key,select){
 const variant=select.value.toLowerCase(),name=key.toLowerCase()+variant;
 const useBase=['swept','none','vest'].includes(variant);
 const previous=slots.get(key);
 select.disabled=true;
 try{
  let next;
  if(!useBase){
   wardrobe??=new GLTFLoader().loadAsync('../../../assets/farm/people/villagers.glb');
   const source=(await wardrobe).scene.getObjectByName(name);
   if(!source)throw Error('Part not found');
   next=source.clone();
   next.traverse(mesh=>{
    if(!mesh.isSkinnedMesh)return;
    if(mesh.skeleton.bones.some((b,i)=>b.name!==rig.bones[i]?.name))throw Error('Rig mismatch');
    mesh.bind(rig,mesh.bindMatrix);
    mesh.material=paints.get(mesh.material.name)??mesh.material
   });
  }
  previous?.removeFromParent();
  if(key==='Hair')stockHair.visible=useBase;
  if(key==='Top')for(const n of ['topshirt','topvest'])model.scene.getObjectByName(n).visible=useBase;
  if(next)model.scene.add(next);
  slots.set(key,next);
  render();
  select.dataset.current=variant;
  select.removeAttribute('aria-invalid');
  select.title=key
 }catch(error){
  wardrobe=undefined;
  select.value=select.dataset.previous;
  select.title='Could not load this style. Try again.';
  select.setAttribute('aria-invalid','true');
  console.warn(error.message)
 }finally{select.disabled=false}
}
for(const [key,names] of options){
 const label=document.createElement('label'),select=document.createElement('select');
 label.textContent=key==='Hair'?'Style':key;
 names.forEach(name=>select.add(new Option(name,name)));
 select.dataset.previous=names[0];
 select.addEventListener('change',async()=>{await replacePart(key,select);select.dataset.previous=select.value});
 label.append(select);styles.append(label)
}
