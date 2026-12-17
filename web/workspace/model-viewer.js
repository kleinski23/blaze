import * as THREE from 'three';
import { GLTFLoader } from './vendor/three/addons/loaders/GLTFLoader.js';
import { OrbitControls } from './vendor/three/addons/controls/OrbitControls.js';

export function createViewer(stage, { compare = false, onView } = {}) {
  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  renderer.setClearColor(getComputedStyle(stage).getPropertyValue('--stage-bg').trim());
  renderer.domElement.tabIndex = 0;
  renderer.domElement.setAttribute('aria-label', '3D model. Drag to orbit, use arrow keys to pan, or press + and − to zoom.');
  stage.append(renderer.domElement);

  const scene = new THREE.Scene();
  scene.add(new THREE.HemisphereLight(0xfff2dd, 0x536154, 2.1));
  const sun = new THREE.DirectionalLight(0xffe0b6, 2.6);
  sun.position.set(4, 7, 5);
  scene.add(sun);
  let camera = new THREE.PerspectiveCamera(38, 1, .01, 1000);
  let projection = 'perspective';
  let wireframe = false;
  let applyingView = false;
  const controls = new OrbitControls(camera, renderer.domElement);
  controls.listenToKeyEvents(renderer.domElement);
  renderer.domElement.addEventListener('keydown', event => {
    if (event.key !== '+' && event.key !== '-' && event.key !== '=') return;
    event.preventDefault();
    const factor = event.key === '-' ? 1.15 : .87;
    if (camera.isOrthographicCamera) camera.zoom = THREE.MathUtils.clamp(camera.zoom / factor, .25, 8);
    else camera.position.sub(controls.target).multiplyScalar(factor).add(controls.target);
    controls.update();
    changed();
  });
  const render = () => {
    if (!stage.clientWidth || !stage.clientHeight) return;
    renderer.setSize(stage.clientWidth, stage.clientHeight, false);
    const aspect = stage.clientWidth / stage.clientHeight;
    if (camera.isOrthographicCamera) {
      // Match the farm camera's orthographic AutoMin world dimensions.
      const height = Math.max(5.9, 3.5 / aspect);
      camera.left = -height * aspect / 2;
      camera.right = height * aspect / 2;
      camera.top = height / 2;
      camera.bottom = -height / 2;
    } else {
      camera.aspect = aspect;
    }
    camera.updateProjectionMatrix();
    renderer.render(scene, camera);
  };
  function changed() {
    render();
    if (!applyingView) onView?.({
      projection, position: camera.position.toArray(), target: controls.target.toArray(), zoom: camera.zoom,
    });
  }
  controls.addEventListener('change', changed);
  new ResizeObserver(render).observe(stage);

  let object;
  function dispose(model) {
    const textures = new Set(), materials = new Set(), geometries = new Set();
    model.traverse(child => {
      if (child.geometry) geometries.add(child.geometry);
      if (child.material) {
        for (const mat of [].concat(child.material)) {
          materials.add(mat);
          for (const value of Object.values(mat)) if (value?.isTexture) textures.add(value);
        }
      }
    });
    textures.forEach(texture => texture.dispose());
    materials.forEach(material => material.dispose());
    geometries.forEach(geometry => geometry.dispose());
  }

  function clear() {
    if (object) {
      scene.remove(object);
      dispose(object);
      object = undefined;
    }
    render();
  }

  function applyWireframe(enabled) {
    wireframe = enabled;
    object?.traverse(child => {
      if (child.isMesh) {
        for (const material of [].concat(child.material)) material.wireframe = enabled;
      }
    });
    render();
  }

  return {
    setParts(parts) {
      for (const [name, enabled] of Object.entries(parts)) {
        const part = object.getObjectByName(name);
        part.visible = enabled;
        part.scale.setScalar(enabled ? 1 : 0);
      }
      render();
    },
    clear,
    applyWireframe,
    setView(view) {
      applyingView = true;
      try {
        if (view.projection !== projection) {
          projection = view.projection;
          camera = projection === 'gameplay'
            ? new THREE.OrthographicCamera(-1, 1, 1, -1, .01, 1000)
            : new THREE.PerspectiveCamera(38, 1, .01, 1000);
          controls.object = camera;
          controls.maxDistance = Infinity;
        }
        camera.position.fromArray(view.position);
        controls.target.fromArray(view.target);
        camera.zoom = view.zoom;
        controls.update();
        render();
      } finally {
        applyingView = false;
      }
    },
    async load(source, isCurrent, { rotate = 0, portrait = false } = {}) {
      const manager = new THREE.LoadingManager();
      const loader = new GLTFLoader(manager);
      const localFile = typeof source !== 'string' && !Array.isArray(source);
      if (localFile) {
        manager.setURLModifier(url => {
          if (url.startsWith('blob:') || url.startsWith('data:')) return url;
          throw new Error('The GLB references an external resource.');
        });
      }
      const model = new THREE.Group();
      if (Array.isArray(source)) {
        await Promise.all(source.map(async url => model.add((await loader.loadAsync(url)).scene)));
      } else {
        const result = localFile
          ? await loader.parseAsync(await source.arrayBuffer(), '')
          : await loader.loadAsync(source);
        model.add(result.scene);
      }
      if (!isCurrent()) {
        dispose(model);
        return;
      }
      // Garden tools ride the player's hand and only appear while the game is using them.
      model.traverse(child => { if (child.name.startsWith('Tool_')) child.visible = false; });
      model.rotation.y = rotate;
      const bounds = new THREE.Box3().setFromObject(model);
      const sphere = bounds.getBoundingSphere(new THREE.Sphere());
      if (!(sphere.radius > 0) || !Number.isFinite(sphere.radius)) {
        dispose(model);
        throw new Error('The GLB has no visible geometry.');
      }
      clear();
      object = model;
      scene.add(object);
      if (compare) {
        object.position.set(-sphere.center.x, -bounds.min.y, -sphere.center.z);
        applyWireframe(wireframe);
        return bounds.getSize(new THREE.Vector3()).toArray();
      }
      controls.target.copy(sphere.center);
      const aspect = stage.clientWidth / Math.max(1, stage.clientHeight);
      const distance = portrait ? sphere.radius * 3.15 : sphere.radius * 3.7 / Math.min(1, aspect || 1);
      const direction = portrait ? new THREE.Vector3(.13, .06, 1) : new THREE.Vector3(1, .67, 1);
      camera.position.copy(sphere.center).addScaledVector(direction.normalize(), distance);
      camera.near = Math.max(.0001, sphere.radius / 100);
      camera.far = distance + sphere.radius * 50;
      controls.maxDistance = sphere.radius * 20;
      controls.update();
      render();
    },
  };
}
