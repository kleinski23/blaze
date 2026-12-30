import * as THREE from 'three';
import { GLTFLoader } from './vendor/three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from './vendor/three/addons/controls/OrbitControls.js';
import { modules } from './layout.js';

export function createFarm(stage, bindBrush) {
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
  const cube = new THREE.BoxGeometry();
  const material = new THREE.MeshLambertMaterial();
  const ground = new THREE.Group();
  const objects = new THREE.Group();
  scene.add(light, new THREE.HemisphereLight(0xffffff, 0xb9ab95, 1.7), ground, objects);
  const draw = () => renderer.render(scene, camera);
  function resize() {
    const { clientWidth: w, clientHeight: h } = stage;
    if (!w || !h) return;
    renderer.setSize(w, h, false);
    const radius = displayed ? Math.hypot(displayed.width, displayed.height) / 2 : 10.5;
    camera.right = Math.max(radius, (displayed ? displayed.height / 2 + displayed.width * .11 : 7) * w / h);
    camera.left = -camera.right;
    camera.top = camera.right * h / w;
    camera.bottom = -camera.top;
    camera.updateProjectionMatrix();
    draw();
  }
  controls.addEventListener('change', draw);
  new ResizeObserver(resize).observe(stage);
  const ray = new THREE.Raycaster();
  bindBrush(canvas, e => {
    ray.setFromCamera({ x: 2 * e.offsetX / canvas.clientWidth - 1, y: 1 - 2 * e.offsetY / canvas.clientHeight }, camera);
    const hit = ray.intersectObjects([objects, ground])[0];
    if (!hit) return;
    if (hit.instanceId !== undefined && hit.object.parent === ground)
      return [hit.instanceId % displayed.width, Math.floor(hit.instanceId / displayed.width)];
    let node = hit.object;
    while (node.parent !== objects) node = node.parent;
    return [node.userData.x, node.userData.y];
  }, enabled => { controls.enabled = enabled; });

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
    async prepare(layout, selected) {
      const { width, height, models } = layout;
      const ids = [...new Set(models.flat().filter(Boolean))];
      const assets = new Map(await Promise.all(ids.map(async id => [id, await load(id)])));
      return () => {
        if (displayed !== layout) {
          if (displayed?.models !== models) objects.clear();
          for (const mesh of ground.children) mesh.dispose();
          ground.clear();
          const earth = new THREE.InstancedMesh(cube, material, width * height);
          const surface = new THREE.InstancedMesh(cube, material, width * height);
          ground.add(earth, surface);
          let index = 0;
          models.forEach((row, y) => row.forEach((id, x) => {
            const i = y * width + x;
            const h = layout.levels[y][x] * .42;
            const px = x - width/2 + .5, pz = y - height/2 + .5;
            earth.setMatrixAt(i, new THREE.Matrix4().makeScale(1, h + .32, 1).setPosition(px, h/2 - .25, pz));
            earth.setColorAt(i, new THREE.Color('#815d40'));
            surface.setMatrixAt(i, new THREE.Matrix4().makeScale(.995, .1, .995).setPosition(px, h - .05, pz));
            if (!id) return;
            const instance = objects.children[index++] ?? assets.get(id).clone();
            instance.position.set(px, h, pz);
            instance.userData = { x, y };
            if (!instance.parent) objects.add(instance);
          }));
          displayed = layout;
        }
        const surface = ground.children[1];
        layout.tiles.forEach((row, y) => row.forEach((tile, x) => {
          const color = new THREE.Color(modules[tile][1]);
          if (tile === selected) color.lerp(new THREE.Color('#f5e7bd'), .35);
          surface.setColorAt(y * width + x, color);
        }));
        surface.instanceColor.needsUpdate = true;
        resize();
      };
    },
  };
}
