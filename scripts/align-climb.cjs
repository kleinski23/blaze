// Run after rig-player.py. The ladder take has reversed axial bones but
// already reaches forward. Preserve the world rotations of the limbs.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const path = require("node:path");
const file = path.join(__dirname, "../assets/farm/supplier-rig.glb");
const bytes = fs.readFileSync(file);
const end = 20 + bytes.readUInt32LE(12);
const rig = JSON.parse(bytes.toString("utf8", 20, end));
const clip = rig.animations.find(a => a.name === "climb");
const tracks = new Map();
for (const {target, sampler} of clip.channels) {
  if (target.path !== "rotation") continue;
  const node = rig.nodes[target.node];
  const output = clip.samplers[sampler].output;
  const acc = rig.accessors[output];
  const view = rig.bufferViews[acc.bufferView];
  tracks.set(node.name.split(":").pop(), {node, output, acc, view});
}

function multiply([x,y,z,w], [a,b,c,d]) {
  return [w*a+x*d+y*c-z*b, w*b+y*d+z*a-x*c, w*c+z*d+x*b-y*a, w*d-x*a-y*b-z*c];
}
const inverse = ([x,y,z,w]) => [-x,-y,-z,w];
const dot = (a,b) => a.reduce((sum,v,i) => sum + v*b[i], 0);
const chain = ["Hips","Spine","Spine1","Spine2","Neck","Head"];
const rest = chain.reduce((q,name) => multiply(q, tracks.get(name).node.rotation), [0,0,0,1]);
const frames = tracks.get("Head").acc.count;
function rotation(name, frame, value) {
  const {output, acc, view} = tracks.get(name);
  assert.equal(acc.count, frames);
  assert.equal(acc.componentType, 5126);
  const offset = end + 8 + view.byteOffset + (acc.byteOffset ?? 0) + frame * (view.byteStride ?? 16);
  if (!value) return [0,1,2,3].map(i => bytes.readFloatLE(offset + 4*i));
  assert.equal(rig.animations.flatMap(a => a.samplers).filter(s => s.output === output).length, 1);
  const sign = frame && dot(rotation(name, frame-1), value) < 0 ? -1 : 1;
  value.forEach((v,i) => bytes.writeFloatLE(sign*v / Math.hypot(...value), offset + i*4));
}
function head(frame) {
  return chain.reduce((q,name) => multiply(q,rotation(name,frame)), [0,0,0,1]);
}

const check = process.argv.includes("--check");
if (!check && Math.abs(dot(head(0),rest)) < 0.5) {
  const flip = [0,1,0,0];
  for (let f=0; f<frames; f++) {
    let parent = [0,0,0,1];
    for (const name of chain) {
      const local = rotation(name,f);
      let corrected = name === "Hips" ? multiply(local,flip) : multiply(inverse(flip),multiply(local,flip));
      // Share the slightly upward gaze between the neck and head.
      if (name === "Neck") corrected = tracks.get(name).node.rotation;
      if (name === "Head") {
        const pitch = -0.09 + 0.015 * Math.cos(4*Math.PI*f/(frames-1));
        corrected = multiply(inverse(parent),multiply([Math.sin(pitch),0,0,Math.cos(pitch)],rest));
      }
      rotation(name,f,corrected);
      parent = multiply(parent,corrected);
    }
    for (const bone of ["LeftShoulder","RightShoulder","LeftUpLeg","RightUpLeg"]) {
      rotation(bone,f,multiply(inverse(flip),rotation(bone,f)));
    }
  }
}
for (let f=0; f<frames; f++) {
  assert(Math.abs(dot(head(f),rest)) > 0.98, "Head turns away at frame " + f);
  if (f) assert(Math.abs(dot(head(f),head(f-1))) > 0.999, "Head snaps at frame " + f);
}
assert(Math.abs(dot(head(0),head(frames-1))) > 0.99999);
if (!check) fs.writeFileSync(file,bytes);
