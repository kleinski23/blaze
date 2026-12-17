import * as THREE from 'three';
import { GLTFLoader } from './vendor/three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from './vendor/three/addons/controls/OrbitControls.js';

export function createFarm(stage, map, select) {
  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  const canvas = renderer.domElement;
  canvas.setAttribute('aria-label', 'Farm layout. Drag to orbit, scroll to zoom, click to inspect.');
  stage.append(canvas);
  const scene = new THREE.Scene();
  const camera = new THREE.OrthographicCamera(-10, 10, 6, -6, .1, 100);
  camera.position.set(3, 20, 15);
  const controls = new OrbitControls(camera, canvas);
  controls.enablePan = false;
  controls.maxPolarAngle = Math.PI * .46;
  controls.minZoom = .7;
  controls.maxZoom = 6;
  const light = new THREE.DirectionalLight(0xffedd2, 2);
  light.position.set(-6, 10, 5);
  const texture = new THREE.CanvasTexture(map);
  texture.colorSpace = THREE.SRGBColorSpace;
  const ground = new THREE.Mesh(new THREE.PlaneGeometry(), new THREE.MeshBasicMaterial({ map: texture, side: THREE.DoubleSide }));
  ground.rotation.x = -Math.PI / 2;
  const objects = new THREE.Group();
  scene.add(light, new THREE.HemisphereLight(0xffffff, 0xb9ab95, 1.7), ground, objects);
  const draw = () => renderer.render(scene, camera);
  function resize() {
    const { clientWidth: w, clientHeight: h } = stage;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    camera.right = Math.max(10.5, 6.5 * w / h);
    camera.left = -camera.right;
    camera.top = camera.right * h / w;
    camera.bottom = -camera.top;
    camera.updateProjectionMatrix();
    draw();
  }
  controls.addEventListener('change', draw);
  new ResizeObserver(resize).observe(stage);
  const ray = new THREE.Raycaster();
  let start;
  canvas.addEventListener('pointerdown', e => { start = [e.clientX, e.clientY]; });
  canvas.addEventListener('click', e => {
    if (!start || Math.hypot(e.clientX - start[0], e.clientY - start[1]) > 5) return;
    ray.setFromCamera({ x: 2 * e.offsetX / canvas.clientWidth - 1, y: 1 - 2 * e.offsetY / canvas.clientHeight }, camera);
    const hit = ray.intersectObjects([objects, ground])[0];
    if (!hit) return;
    let node = hit.object;
    while (node !== ground && node.parent !== objects) node = node.parent;
    if (node === ground) select(Math.floor(hit.uv.x * ground.scale.x), Math.floor((1-hit.uv.y) * ground.scale.y));
    else select(node.userData.x, node.userData.y);
  });

  const loader = new GLTFLoader();
  const cache = new Map();
  function load(id) {
    if (!cache.has(id)) cache.set(id, loader.loadAsync('../assets/farm/' + id + '.glb').then(({ scene }) => {
      const bounds = new THREE.Box3().setFromObject(scene);
      const size = bounds.getSize(new THREE.Vector3());
      const center = bounds.getCenter(new THREE.Vector3());
      const group = new THREE.Group();
      scene.position.sub(new THREE.Vector3(center.x, bounds.min.y, center.z));
      group.add(scene);
      // Ground cover and animals stay smaller than the cell, so trees still read as trees.
      const fill = id.startsWith('strains/') ? .72 : /^(flora|reef|catch)\//.test(id) ? .6 : .97;
      group.scale.setScalar(fill / Math.max(size.x, size.z, size.y / 1.6));
      return group;
    }).catch(error => { cache.delete(id); throw error; }));
    return cache.get(id);
  }
  let displayed;
  return {
    async prepare(layout) {
      const { width, height, models } = layout;
      const ids = [...new Set(models.flat().filter(Boolean))];
      const assets = new Map(await Promise.all(ids.map(async id => [id, await load(id)])));
      return () => {
        if (displayed !== layout) {
          objects.clear();
          ground.scale.set(width, height, 1);
          models.forEach((row, y) => row.forEach((id, x) => {
            if (!id) return;
            const instance = assets.get(id).clone();
            instance.position.set(x - width/2 + .5, 0, y - height/2 + .5);
            instance.userData = { x, y };
            objects.add(instance);
          }));
          displayed = layout;
        }
        texture.needsUpdate = true;
        resize();
      };
    },
  };
}
