// The Ember Market's capsule machine, drawn live: machine.glb (scripts/model-capsule.py), the
// capsules tumbling in its globe, and the light and sparks when one opens. It only shows what the
// store has already decided and saved; nothing here chooses a prize.
import { cancelPanelFrame, panelFrame } from './farm-rest.js';

const TONES = { common: [.62, .5, .3], rare: [.03, .3, .5], epic: [.36, .1, .58], legendary: [.95, .4, .03] };
const GLOW = { common: [1, .86, .6], rare: [.35, .8, 1], epic: [.78, .45, 1], legendary: [1, .7, .2] };
const MIX = ['common', 'rare', 'common', 'epic', 'common', 'rare', 'common', 'legendary', 'rare', 'common'];
const GLOBE = [0, 1.98, 0], ROOM = .585, FLOOR = 1.635, R = .135;
const FPS = 30, BURST = 38 / FPS;
const SPRITES = 420;

// ---- Matrices: column-major, as WebGL wants them ----
const multiply = (a, b) => {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) for (let r = 0; r < 4; r++) {
    out[c * 4 + r] = a[r] * b[c * 4] + a[r + 4] * b[c * 4 + 1] + a[r + 8] * b[c * 4 + 2] + a[r + 12] * b[c * 4 + 3];
  }
  return out;
};
const compose = ([x, y, z], [i, j, k, w], [sx, sy, sz]) => new Float32Array([
  (1 - 2 * (j * j + k * k)) * sx, 2 * (i * j + k * w) * sx, 2 * (i * k - j * w) * sx, 0,
  2 * (i * j - k * w) * sy, (1 - 2 * (i * i + k * k)) * sy, 2 * (j * k + i * w) * sy, 0,
  2 * (i * k + j * w) * sz, 2 * (j * k - i * w) * sz, (1 - 2 * (i * i + j * j)) * sz, 0, x, y, z, 1]);
const turnBy = ([x, y, z, w], [i, j, k, l]) => [
  l * x + i * w + j * z - k * y, l * y - i * z + j * w + k * x, l * z + i * y - j * x + k * w, l * w - i * x - j * y - k * z];
const about = (axis, angle) => { const s = Math.sin(angle / 2); return [axis[0] * s, axis[1] * s, axis[2] * s, Math.cos(angle / 2)]; };
const unit = v => { const size = Math.hypot(...v) || 1; return v.map(n => n / size); };
const cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const mix = (a, b, t) => a.map((n, i) => n + (b[i] - n) * t);
const smooth = t => { t = Math.min(1, Math.max(0, t)); return t * t * (3 - 2 * t); };
const spread = size => (Math.random() * 2 - 1) * size;

const SOLID = [`#version 300 es
  layout(location=0) in vec3 at; layout(location=1) in vec3 normal; layout(location=2) in vec2 uv;
  uniform mat4 view, model; out vec3 n, world; out vec2 spot;
  void main() { vec4 w = model * vec4(at, 1.); world = w.xyz; n = mat3(model) * normal; spot = uv; gl_Position = view * w; }`,
`#version 300 es
  precision highp float;
  in vec3 n, world; in vec2 spot; out vec4 color;
  uniform sampler2D paint; uniform vec3 eye, tint, lamp; uniform vec4 light; // lit, shine, dim, glass
  void main() {
    vec3 N = normalize(n), E = normalize(eye - world); if (dot(N, E) < 0.) N = -N;
    vec3 sun = normalize(vec3(-.5, .78, .62)), H = normalize(sun + E);
    float edge = pow(1. - max(dot(N, E), 0.), 3.);
    if (light.w > 0.) {
      // Glass: a cool rim, a window's gleam and a small hard glint.
      float pane = smoothstep(.955, .97, dot(N, normalize(vec3(-.5, .55, .67)))) * .34;
      float glint = pow(max(dot(N, H), 0.), 260.);
      float a = (.05 + edge * .5 + pane + glint) * light.z;
      color = vec4(mix(vec3(.78, .95, .88), vec3(1.), pane + glint) * a, a * .75); return;
    }
    vec3 base = texture(paint, spot).rgb * tint;
    vec3 sky = mix(vec3(.34, .25, .2), vec3(.62, .7, .74), N.y * .5 + .5);
    vec3 c = base * (sky + vec3(1.5, 1.25, .92) * max(dot(N, sun), 0.));
    // The lanterns warm whatever is near and faces them.
    for (int i = 0; i < 2; i++) {
      vec3 d = vec3(i == 0 ? -1.02 : 1.02, 1., .62) - world; float far = dot(d, d);
      c += base * vec3(1., .52, .16) * max(dot(N, normalize(d)) * .7 + .3, 0.) * .32 / (.25 + far * 2.2);
    }
    c += base * lamp;
    c += (pow(max(dot(N, H), 0.), 70.) * .8 + edge * .16) * light.y;
    c = mix(c, base * 1.7, light.x) * light.z;
    c = c * (1.02 + c * .06) / (1. + c * .24);
    color = vec4(pow(c, vec3(1. / 2.2)), 1.);
  }`];
const SPARK = [`#version 300 es
  layout(location=0) in vec2 corner; layout(location=1) in vec4 at; layout(location=2) in vec4 tint; layout(location=3) in vec2 kind;
  uniform mat4 view; uniform vec3 right, up; out vec2 p; out vec4 c; flat out float k;
  void main() { float s = sin(kind.y), o = cos(kind.y); vec2 q = vec2(corner.x * o - corner.y * s, corner.x * s + corner.y * o) * at.w;
    p = corner; c = tint; k = kind.x; gl_Position = view * vec4(at.xyz + right * q.x + up * q.y, 1.); }`,
`#version 300 es
  precision highp float; in vec2 p; in vec4 c; flat in float k; out vec4 color;
  void main() {
    float r = length(p), a = 0.;
    if (k < .5) a = pow(max(1. - r, 0.), 2.2);                                   // glow
    else if (k < 1.5) { float t = atan(p.y, p.x);                                // rays
      a = smoothstep(.1, 1., sin(t * 7.) * .6 + sin(t * 11. + 1.7) * .55) * pow(max(1. - r, 0.), 1.3) * smoothstep(.04, .22, r); }
    else if (k < 2.5) a = max(0., 1. - r) * clamp(.085 / (abs(p.x) + .015) * .085 / (abs(p.y) + .015), 0., 1.); // star
    else if (k < 3.5) { if (max(abs(p.x), abs(p.y) * 2.) > .8) discard; color = vec4(c.rgb * c.a, c.a); return; } // paper
    else a = smoothstep(.12, 0., abs(r - .86)) * .8;                             // ring
    color = vec4(c.rgb * a * c.a, a * c.a * .12);
  }`];

async function readModel(url) {
  const answer = await fetch(url);
  if (!answer.ok) throw new Error(`${url}: ${answer.status}`);
  const file = await answer.arrayBuffer();
  const words = new DataView(file);
  const size = words.getUint32(12, true);
  const json = JSON.parse(new TextDecoder().decode(new Uint8Array(file, 20, size)));
  const body = 28 + size;
  const read = index => {
    const { bufferView, byteOffset = 0, componentType, count, type } = json.accessors[index];
    const wide = { SCALAR: 1, VEC2: 2, VEC3: 3, VEC4: 4 }[type];
    const Kind = { 5121: Uint8Array, 5123: Uint16Array, 5125: Uint32Array, 5126: Float32Array }[componentType];
    const start = body + (json.bufferViews[bufferView].byteOffset ?? 0) + byteOffset;
    return new Kind(file.slice(start, start + count * wide * Kind.BYTES_PER_ELEMENT));
  };
  const view = json.bufferViews[json.images[0].bufferView];
  const picture = await createImageBitmap(new Blob([new Uint8Array(file, body + (view.byteOffset ?? 0), view.byteLength)],
    { type: json.images[0].mimeType }), { premultiplyAlpha: 'none', colorSpaceConversion: 'none' });
  const clips = Object.fromEntries(json.animations.map(({ name, channels, samplers }) => {
    const tracks = channels.map(({ sampler, target }) => ({
      node: target.node, path: target.path, times: read(samplers[sampler].input), values: read(samplers[sampler].output) }));
    return [name, { tracks, length: Math.max(...tracks.map(track => track.times.at(-1))) }];
  }));
  return { json, read, picture, clips };
}

/** The value of a track at `time`, going straight from each key to the next. */
function sample({ times, values, path }, time) {
  const wide = path === 'rotation' ? 4 : 3;
  let next = times.findIndex(t => t > time);
  if (next === 0) return values.subarray(0, wide);
  if (next < 0) return values.subarray(values.length - wide);
  const t = (time - times[next - 1]) / (times[next] - times[next - 1]);
  const a = values.subarray((next - 1) * wide, next * wide), b = values.subarray(next * wide, (next + 1) * wide);
  const turned = wide === 4 && a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3] < 0 ? -1 : 1;
  const out = Array.from(a, (n, i) => n + (b[i] * turned - n) * t);
  return wide === 4 ? unit(out) : out;
}

/** Capsules packed in the globe, as they lie after settling. */
function packed() {
  const found = [];
  for (let layer = 0; layer < 3; layer++) for (let row = -3; row < 4; row++) for (let column = -3; column < 4; column++) {
    const at = [(column + (row % 2) / 2 + (layer % 2) / 2) * .274, FLOOR + layer * .225, (row + (layer % 2) / 3) * .238];
    if (Math.hypot(at[0], at[1] - GLOBE[1], at[2]) < ROOM && (layer < 2 || (row + column * 2) % 3)) found.push(at);
  }
  return found.map((at, i) => ({ at, last: at.map(n => n + spread(.002)), turn: unit([spread(1), spread(1), spread(1), spread(1)]),
    spin: [0, 0, 0], rarity: MIX[i % MIX.length] }));
}

/**
 * Draws the machine on `canvas`. `sound(name)` plays an effect, and `seat()` gives the box on the
 * page in which it should stand: it glides there when that changes. Throws if WebGL is missing.
 * pull(rarity, count) and open() resolve when their show is over, or at once after reset().
 */
export async function capsuleMachine(canvas, url, { sound = () => {}, still = false, seat = () => null } = {}) {
  const gl = canvas.getContext('webgl2', { alpha: true, antialias: true, premultipliedAlpha: true });
  if (!gl) throw new Error('WebGL 2 is not available.');
  const model = await readModel(url);

  function program([vertex, fragment]) {
    const made = gl.createProgram();
    for (const [kind, text] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
      const shader = gl.createShader(kind);
      gl.shaderSource(shader, text.trim());
      gl.compileShader(shader);
      gl.attachShader(made, shader);
      if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS) && !gl.isContextLost()) throw new Error(gl.getShaderInfoLog(shader));
    }
    gl.linkProgram(made);
    const at = {};
    for (let i = 0; i < gl.getProgramParameter(made, gl.ACTIVE_UNIFORMS); i++) {
      const { name } = gl.getActiveUniform(made, i);
      at[name] = gl.getUniformLocation(made, name);
    }
    return { made, at };
  }

  let solid, spark, meshes, sparkShape, sparkBuffer;
  const sparkData = new Float32Array(SPRITES * 10);
  function upload() {
    solid = program(SOLID);
    spark = program(SPARK);
    meshes = model.json.meshes.map(({ primitives: [{ attributes, indices, material }] }) => {
      const shape = gl.createVertexArray();
      gl.bindVertexArray(shape);
      [['POSITION', 3], ['NORMAL', 3], ['TEXCOORD_0', 2]].forEach(([name, wide], slot) => {
        gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
        gl.bufferData(gl.ARRAY_BUFFER, model.read(attributes[name]), gl.STATIC_DRAW);
        gl.enableVertexAttribArray(slot);
        gl.vertexAttribPointer(slot, wide, gl.FLOAT, false, 0, 0);
      });
      const order = model.read(indices);
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, order, gl.STATIC_DRAW);
      return { shape, count: order.length, wide: order.BYTES_PER_ELEMENT === 4 ? gl.UNSIGNED_INT : gl.UNSIGNED_SHORT,
        glass: model.json.materials[material].alphaMode === 'BLEND' };
    });
    gl.bindTexture(gl.TEXTURE_2D, gl.createTexture());
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, model.picture);
    gl.generateMipmap(gl.TEXTURE_2D);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
    sparkShape = gl.createVertexArray();
    gl.bindVertexArray(sparkShape);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, 1, 1]), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
    sparkBuffer = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, sparkBuffer);
    gl.bufferData(gl.ARRAY_BUFFER, sparkData.byteLength, gl.DYNAMIC_DRAW);
    [[1, 4, 0], [2, 4, 16], [3, 2, 32]].forEach(([slot, wide, from]) => {
      gl.enableVertexAttribArray(slot);
      gl.vertexAttribPointer(slot, wide, gl.FLOAT, false, 40, from);
      gl.vertexAttribDivisor(slot, 1);
    });
    gl.bindVertexArray(null);
  }
  upload();

  const nodes = model.json.nodes.map(({ name, mesh, children = [], translation = [0, 0, 0], rotation = [0, 0, 0, 1], scale = [1, 1, 1] }) =>
    ({ name, mesh, children, rest: { translation, rotation, scale } }));
  const named = Object.fromEntries(nodes.map((node, i) => [node.name, i]));
  const roots = model.json.scenes[0].nodes;
  const balls = packed();
  const bits = [];     // sparks and paper in flight
  const extras = [];   // the other nine of a ten
  let mode = 'idle', time = 0, clock = 0, rarity = 'common', done = null, burst = false, played = new Set();
  let camera, frame = 0, before = 0, calm = 0, hovering = false, lean = [0, 0], leaning = [0, 0], owed = 0;
  let stand = null;    // where it stands on the canvas: middle x, middle y, width and height, 0 to 1

  // ---- The capsules in the globe ----
  function tumble(step, stir) {
    for (const ball of balls) {
      const speed = ball.at.map((n, i) => (n - ball.last[i]) * .992);
      ball.last = ball.at;
      const pull = [0, -9.8, 0];
      if (stir) {
        // Round with the handle, and up from below.
        const x = ball.at[0], z = ball.at[2];
        pull[0] += -z * 26 * stir + spread(30) * stir - x * 8 * stir;
        pull[2] += x * 26 * stir + spread(30) * stir - z * 8 * stir;
        pull[1] += (ball.at[1] < 1.85 ? 34 + spread(30) : -6) * stir;
      }
      ball.at = ball.at.map((n, i) => n + speed[i] + pull[i] * step * step);
    }
    for (let pass = 0; pass < 5; pass++) {
      for (let i = 0; i < balls.length; i++) {
        const a = balls[i].at;
        for (let j = i + 1; j < balls.length; j++) {
          const b = balls[j].at;
          const dx = b[0] - a[0], dy = b[1] - a[1], dz = b[2] - a[2], far = dx * dx + dy * dy + dz * dz;
          if (far >= 4 * R * R || far === 0) continue;
          const size = Math.sqrt(far), push = (2 * R - size) / size / 2;
          a[0] -= dx * push; a[1] -= dy * push; a[2] -= dz * push;
          b[0] += dx * push; b[1] += dy * push; b[2] += dz * push;
        }
        const out = [a[0], a[1] - GLOBE[1], a[2]], far = Math.hypot(...out);
        if (far > ROOM) { a[0] *= ROOM / far; a[1] = GLOBE[1] + out[1] * ROOM / far; a[2] *= ROOM / far; }
        if (a[1] < FLOOR) a[1] = FLOOR;
      }
    }
    let fastest = 0;
    for (const ball of balls) {
      const speed = ball.at.map((n, i) => (n - ball.last[i]) / step), size = Math.hypot(...speed);
      fastest = Math.max(fastest, size);
      // Rubbing takes the last of the movement, or they would creep for ever.
      if (!stir && size < .12) { ball.last = ball.last.map((n, i) => n + (ball.at[i] - n) * .5); continue; }
      ball.turn = unit(turnBy(ball.turn, about(unit(cross([0, 1, 0], speed)), Math.min(size, 3) / R * step * .7)));
    }
    calm = fastest < .05 && !stir ? calm + 1 : 0;
  }

  // ---- Sparks ----
  const throwBit = bit => { if (bits.length < SPRITES - 60) bits.push({ age: 0, drag: 1.6, fall: 1.6, turn: spread(3), spin: spread(6), ...bit }); };
  function sparkle(at, color, howMany, speed, size = .07) {
    for (let i = 0; i < howMany; i++) {
      const way = unit([spread(1), spread(1), spread(1)]), fast = speed * (.35 + Math.random());
      throwBit({ at: [...at], go: way.map(n => n * fast), life: .5 + Math.random() * .7, size: size * (.5 + Math.random()), color, kind: 2 });
    }
  }
  function celebrate(at) {
    const rank = Object.keys(TONES).indexOf(rarity), glow = GLOW[rarity];
    sparkle(at, glow, 26 + rank * 26, 2.2 + rank * .5, .1);
    sparkle(at, [1, .95, .8], 14 + rank * 8, 3.2, .07);
    for (let i = 0; i < 4 + rank * 26; i++) {
      const a = Math.random() * Math.PI * 2, fast = 1 + Math.random() * 2.4;
      throwBit({ at: [...at], go: [Math.cos(a) * fast, 1.2 + Math.random() * 2.6, Math.sin(a) * fast * .4], life: 1.5 + Math.random(), size: .045,
        color: [[.93, .72, .28], [.35, .62, .36], [.86, .4, .26], glow][i % 4], kind: 3, fall: 3.4, drag: 1.9, spin: spread(12) });
    }
    throwBit({ at: [...at], go: [0, 0, 0], life: .55, size: .3, grow: 3.4, color: glow, kind: 4, fall: 0 });
  }

  // ---- Placing everything ----
  const once = (key, act) => { if (!played.has(key)) { played.add(key); act(); } };
  const center = matrix => [matrix[12], matrix[13], matrix[14]];

  function place() {
    const pose = nodes.map(node => ({ ...node.rest }));
    const clip = mode === 'pull' || mode === 'ready' ? 'pull' : mode === 'open' ? 'open' : null;
    if (clip) for (const track of model.clips[clip].tracks) pose[track.node][track.path] = sample(track, Math.min(time, model.clips[clip].length));
    const sway = (name, size, pace) => { const at = pose[named[name]]; at.rotation = turnBy(at.rotation, about([0, 0, 1], Math.sin(clock * pace) * size)); };
    if (!still) { sway('LanternL', .045, 1.3); sway('LanternR', .05, 1.15); }
    if (mode === 'idle' && !still) {
      // Now and then the handle gives a little twitch, and more under the pointer.
      const beat = clock % 5, itch = hovering ? .16 : beat < .7 ? Math.sin(beat / .7 * Math.PI) * .13 : 0;
      pose[named.Knob].rotation = about([0, 0, 1], Math.sin(clock * (hovering ? 9 : 24)) * itch);
    }
    if (mode === 'ready' && !still) {
      const beat = clock % 1.5, size = beat < .55 ? Math.sin(beat / .55 * Math.PI) : 0;
      const drop = pose[named.Drop];
      drop.rotation = turnBy(drop.rotation, about([0, 0, 1], Math.sin(clock * 30) * .16 * size));
      drop.translation = [drop.translation[0], drop.translation[1] + size * .05, drop.translation[2]];
    }
    if (mode === 'open') {
      const drop = pose[named.Drop], size = 1 + 1.8 * smooth(time / .5);
      drop.scale = Array.from(drop.scale, n => n * size);
    }
    const flame = pose[named.Flame];
    if (!still) flame.scale = [1 + Math.sin(clock * 13) * .06, 1 + Math.sin(clock * 9) * .1 + Math.sin(clock * 21) * .05, 1];
    const world = new Array(nodes.length);
    const visit = (index, parent) => {
      const { translation, rotation, scale } = pose[index];
      world[index] = parent ? multiply(parent, compose(translation, rotation, scale)) : compose(translation, rotation, scale);
      nodes[index].children.forEach(child => visit(child, world[index]));
    };
    roots.forEach(index => visit(index, null));
    return world;
  }

  function look() {
    const [x, y, across, tall] = stand ?? [.5, .5, 1, 1];
    const whole = canvas.width / canvas.height || 1, wide = whole * across / tall;
    // Closer while a capsule opens, so that it fills the view.
    const near = mode === 'open' ? smooth(time / .5) : 0;
    const angle = .42, half = Math.tan(angle / 2);
    const far = mix([Math.max(2.24 / half, 1.8 / (half * wide))], [Math.max(1.25 / half, .95 / (half * wide)) + 2.7], near)[0];
    const at = mix([0, 1.7, 0], [0, 1.62, 1.2], near);
    const eye = [at[0] + lean[0] * 1.6 + .5 * (1 - near), at[1] + far * .13 * (1 - near) - lean[1] * .5, at[2] + far];
    const back = unit(eye.map((n, i) => n - at[i])), right = unit(cross([0, 1, 0], back)), up = cross(back, right);
    const dot = v => -(v[0] * eye[0] + v[1] * eye[1] + v[2] * eye[2]);
    const put = new Float32Array([right[0], up[0], back[0], 0, right[1], up[1], back[1], 0, right[2], up[2], back[2], 0, dot(right), dot(up), dot(back), 1]);
    const n = 1, f = 60, project = new Float32Array([across / (half * wide), 0, 0, 0, 0, tall / half, 0, 0, 1 - 2 * x, 2 * y - 1, (f + n) / (n - f), -1, 0, 0, 2 * f * n / (n - f), 0]);
    return { view: multiply(project, put), eye, right, up };
  }

  function draw() {
    const world = place();
    const { view, eye, right, up } = camera = look();
    const opening = mode === 'open', dropping = mode === 'pull' || mode === 'ready' || opening;
    const dim = opening ? 1 - .62 * smooth(time / .45) : 1;
    gl.viewport(0, 0, canvas.width, canvas.height);
    gl.clearColor(0, 0, 0, 0);
    gl.enable(gl.DEPTH_TEST);
    gl.depthMask(true);
    gl.disable(gl.BLEND);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.useProgram(solid.made);
    gl.uniformMatrix4fv(solid.at.view, false, view);
    gl.uniform3fv(solid.at.eye, eye);
    const mesh = (index, matrix, tint = [1, 1, 1], lit = 0, shine = 0, dark = dim, glass = 0, lamp = [0, 0, 0]) => {
      const { shape, count: many, wide } = meshes[index];
      gl.uniformMatrix4fv(solid.at.model, false, matrix);
      gl.uniform3fv(solid.at.tint, tint);
      gl.uniform3fv(solid.at.lamp, lamp);
      gl.uniform4f(solid.at.light, lit, shine, dark, glass);
      gl.bindVertexArray(shape);
      gl.drawElements(gl.TRIANGLES, many, wide, 0);
    };
    const excited = mode === 'pull';
    const bulbLight = i => still ? .8 : excited ? (Math.floor(clock * 14) % 4 === i % 4 ? 1.25 : .3) : .62 + .3 * Math.sin(clock * 2.2 + i * 1.9);
    const shell = (matrix, tone, dark, lamp) => {
      mesh(nodes[named.DropTop].mesh, matrix, TONES[tone], 0, .7, dark, 0, lamp);
      mesh(nodes[named.DropBottom].mesh, matrix, [1, 1, 1], 0, .5, dark, 0, lamp);
    };
    nodes.forEach((node, i) => {
      if (node.mesh === undefined || node.name.startsWith('Drop') || node.name === 'Glass') return;
      const bulb = node.name.startsWith('Bulb') ? Number(node.name.slice(5)) : -1;
      mesh(node.mesh, world[i], [1, 1, 1], bulb >= 0 ? .4 + bulbLight(bulb) * .6 : node.name === 'Flame' ? 1 : node.name.startsWith('Lantern') ? .55 : 0);
    });
    for (const ball of balls) shell(multiply(world[named.Machine], compose(ball.at, ball.turn, [1, 1, 1])), ball.rarity, dim);
    for (const extra of extras) if (extra.age > 0) shell(compose(extra.at, extra.turn, [1, 1, 1]), extra.rarity, dim);
    if (dropping && !(opening && time > BURST + .6)) {
      // The one that counts glows from inside as it is about to go.
      const heat = opening ? smooth((time - .4) / .8) * 1.4 : 0, lamp = GLOW[rarity].map(n => n * heat);
      mesh(nodes[named.DropTop].mesh, world[named.DropTop], TONES[rarity], 0, .8, 1, 0, lamp);
      mesh(nodes[named.DropBottom].mesh, world[named.DropBottom], [1, 1, 1], 0, .6, 1, 0, lamp);
    }

    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
    gl.depthMask(false);
    mesh(nodes[named.Glass].mesh, world[named.Glass], [1, 1, 1], 0, 0, dim, 1);

    let many = 0;
    const sprite = (at, size, color, strength, kind = 0, turn = 0) => {
      if (many >= SPRITES || strength <= 0) return;
      sparkData.set([...at, size, ...color, strength, kind, turn], many++ * 10);
    };
    const warm = [1, .72, .34];
    for (let i = 0; i < 16; i++) sprite(center(world[named[`Bulb_${i}`]]), .15, warm, bulbLight(i) * .62 * dim);
    const flicker = still ? 1 : .88 + .12 * Math.sin(clock * 11) * Math.sin(clock * 4.3);
    sprite(center(world[named.Flame]).map((n, i) => n + (i === 1 ? .09 : 0)), .62, [1, .62, .22], .8 * flicker * dim);
    for (const name of ['LanternL', 'LanternR']) {
      const m = world[named[name]];
      sprite([m[12] - m[4] * .25, m[13] - m[5] * .25, m[14] - m[6] * .25 + .08], .5, [1, .6, .2], .6 * flicker * dim);
    }
    if (mode === 'ready' || (mode === 'pull' && time > 1.5)) {
      const strength = mode === 'ready' ? .75 + .25 * Math.sin(clock * 5) : smooth((time - 1.5) / .6);
      sprite(center(world[named.Drop]), .5, GLOW[rarity], strength * .75);
    }
    if (opening) {
      const at = center(world[named.Drop]), swell = smooth((time - .35) / .85), after = burst ? Math.max(.34, Math.exp(-(time - BURST) * 1.1)) : 1;
      if (!burst) at[2] -= .15;
      sprite(at, burst ? 1.7 : .3 + swell * .8, GLOW[rarity], (burst ? after : swell) * .85);
      sprite(at, burst ? 2.6 : .2 + swell * 1.3, GLOW[rarity], (burst ? after * .8 : swell * .5), 1, clock * .35);
      if (burst) sprite(at, 1.1, [1, .97, .88], Math.exp(-(time - BURST) * 7) * 1.4);
    }
    for (const bit of bits) {
      const old = bit.age / bit.life;
      sprite(bit.at, bit.size * (1 + (bit.grow ?? 0) * old), bit.color, bit.kind === 4 ? 1 - old : Math.min(1, (1 - old) * 2.4), bit.kind, bit.turn);
    }
    gl.useProgram(spark.made);
    gl.uniformMatrix4fv(spark.at.view, false, view);
    gl.uniform3fv(spark.at.right, right);
    gl.uniform3fv(spark.at.up, up);
    gl.bindVertexArray(sparkShape);
    gl.bindBuffer(gl.ARRAY_BUFFER, sparkBuffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, sparkData, 0, many * 10);
    gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, many);
    gl.bindVertexArray(null);
  }

  // ---- Time ----
  function advance(step) {
    clock += step;
    if (mode !== 'idle') time += step;
    lean = mix(lean, leaning, 1 - Math.exp(-step * 5));
    const stir = mode === 'pull' && time > .15 && time < 1.15 ? 1 : 0;
    owed = Math.min(owed + step, .05);
    while (owed >= 1 / 120) {
      owed -= 1 / 120;
      if (stir || calm < 40) tumble(1 / 120, stir);
    }
    for (let i = bits.length - 1; i >= 0; i--) {
      const bit = bits[i];
      if ((bit.age += step) > bit.life) { bits.splice(i, 1); continue; }
      const drag = Math.exp(-bit.drag * step);
      bit.go = [bit.go[0] * drag, bit.go[1] * drag - bit.fall * step, bit.go[2] * drag];
      bit.at = bit.at.map((n, axis) => n + bit.go[axis] * step);
      bit.turn += bit.spin * step;
    }
    for (const extra of extras) {
      if ((extra.age += step) < 0) continue;
      if (!extra.out) { extra.out = true; sound('drop', .35); }
      extra.go[1] -= 9 * step;
      extra.at = extra.at.map((n, axis) => n + extra.go[axis] * step);
      if (extra.at[1] < R) {
        extra.at[1] = R;
        extra.go = [extra.go[0] * .62, Math.abs(extra.go[1]) > .5 ? -extra.go[1] * .42 : 0, extra.go[2] * .62];
      }
      const fast = Math.hypot(extra.go[0], extra.go[2]);
      if (fast > .02) extra.turn = unit(turnBy(extra.turn, about(unit([extra.go[2], 0, -extra.go[0]]), fast / R * step)));
    }
    if (mode === 'pull') {
      once('coin', () => sound('coin'));
      if (time > .2) once('crank', () => sound('crank'));
      if (time > 1.35) once('out', () => { sound('drop'); sparkle([0, .5, .9], GLOW[rarity], 12, 1.4); });
      const over = extras.length ? model.clips.pull.length + .5 : model.clips.pull.length;
      if (time >= over) { mode = 'ready'; finish(); }
    } else if (mode === 'open') {
      // A few motes gather before it goes.
      if (time > .45 && time < BURST - .1 && Math.random() < step * 60) {
        const way = unit([spread(1), spread(1), spread(.4)]);
        throwBit({ at: [way[0] * .9, 1.62 + way[1] * .9, 2.7 + way[2]], go: way.map(n => n * -2.2), life: .42, size: .06, color: GLOW[rarity], kind: 2, fall: 0, drag: 0 });
      }
      if (time > .1) once('lift', () => sound('lift'));
      if (time >= BURST) once('burst', () => { burst = true; sound(rarity === 'common' ? 'drop' : 'prize'); celebrate([0, 1.62, 2.7]); });
      if (time >= BURST + .55) finish();
    }
  }
  function finish() { const tell = done; done = null; tell?.(true); }
  function start(next) {
    finish();
    mode = next; time = 0; burst = false; played = new Set();
    return new Promise(resolve => { done = resolve; });
  }

  function settle(step) {
    const box = canvas.getBoundingClientRect(), to = seat();
    if (!to?.width || !box.width) return;
    const goal = [(to.left + to.width / 2 - box.left) / box.width, (to.top + to.height / 2 - box.top) / box.height,
      to.width / box.width, to.height / box.height];
    // It glides only when the seat moves, not when it first appears.
    stand = stand && !still ? mix(stand, goal, 1 - Math.exp(-step * 7)) : goal;
  }
  function fit() {
    const box = canvas.getBoundingClientRect(), sharp = Math.min(devicePixelRatio, 2);
    const wide = Math.round(box.width * sharp), high = Math.round(box.height * sharp);
    if (wide && high && (canvas.width !== wide || canvas.height !== high)) { canvas.width = wide; canvas.height = high; }
    return wide && high;
  }
  function tick(now) {
    frame = panelFrame(tick);
    // Twice as fast on a slow computer would be wrong, so long gaps are only partly made up.
    const step = Math.min(.05, (now - before) / 1000 || 0);
    before = now;
    if (!fit() || gl.isContextLost()) return;
    settle(step);
    advance(step);
    draw();
  }
  canvas.addEventListener('webglcontextlost', event => event.preventDefault());
  canvas.addEventListener('webglcontextrestored', upload);

  /** Where a part shows on the page, and about how large. */
  function spot(at, size) {
    if (!camera) return null;
    const box = canvas.getBoundingClientRect(), m = camera.view;
    const [x, y, w] = [0, 1, 3].map(r => m[r] * at[0] + m[r + 4] * at[1] + m[r + 8] * at[2] + m[r + 12]);
    return { x: box.left + (x / w + 1) * box.width / 2, y: box.top + (1 - y / w) * box.height / 2, r: size * m[5] / w * box.height / 2 };
  }

  return {
    get mode() { return mode; },
    run() { if (!frame) { stand = null; before = performance.now(); frame = panelFrame(tick); } },
    rest() { cancelPanelFrame(frame); frame = 0; },
    pull(best, others = []) {
      rarity = best;
      extras.length = 0;
      others.forEach((tone, i) => {
        const side = i % 2 ? 1 : -1, out = Math.ceil((i + 1) / 2);
        extras.push({ age: -1.45 - i * .09, at: [0, .5, .85], go: [side * (.45 + out * .42), 1.7 + (i % 3) * .3, .55 + ((i * 7) % 5) * .13],
          turn: unit([spread(1), spread(1), spread(1), 1]), rarity: tone });
      });
      return start('pull');
    },
    open() { return start('open'); },
    reset() { finish(); mode = 'idle'; time = 0; extras.length = 0; bits.length = 0; burst = false; },
    /** Whether a page position is on the handle, or on the capsule that is waiting. */
    on(x, y) {
      const part = mode === 'idle' ? spot([0, .93, .75], .3) : mode === 'ready' ? spot([.03, .37, .95], .34) : null;
      return !!part && Math.hypot(x - part.x, y - part.y) < Math.max(part.r, 24);
    },
    point(x, y, over) { leaning = still ? [0, 0] : [x, y]; hovering = over; },
    /** One frame at a chosen moment, for checking pictures. */
    frame(seconds = 0) { fit(); settle(1); for (let t = 0; t < seconds; t += 1 / 60) advance(1 / 60); draw(); },
  };
}
