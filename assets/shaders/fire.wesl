// Everything that burns, drawn as quads that move entirely in the shader: flames, the bed of
// coals, sparks, smoke and the haloes about the lamps. Premultiplied: alpha 0 adds light.
import bevy_pbr::render::{
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};

/// x: dusk, 0 to 1. y: 1 where motion is turned down. z: how high the fire burns just now.
/// w: what is cooking: 0 nothing, 1 on the grill, 2 in the pot.
@group(3) @binding(0) var<uniform> look: vec4<f32>;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    /// Where the quad is anchored.
    @location(0) position: vec3<f32>,
    /// x: width. y: height. z: which kind of thing.
    @location(1) shape: vec3<f32>,
    /// The corner: x from -1 to 1, y from 0 to 1.
    @location(2) corner: vec2<f32>,
    /// x: a number of its own, 0 to 1.
    @location(3) seed: vec2<f32>,
};

struct Burn {
    @builtin(position) clip: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) kind: f32,
    @location(2) seed: f32,
    @location(3) age: f32,
};

const FLAME = 0;
const COALS = 1;
const SPARK = 2;
const SMOKE = 3;
const HALO = 4;
const STEAM = 5;
const SMOKING = 6;
const FIREFLY = 7;

@vertex
fn vertex(in: Vertex) -> Burn {
    let model = get_world_from_local(in.instance_index);
    var centre = (model * vec4<f32>(in.position, 1.0)).xyz;
    let kind = i32(in.shape.z + 0.5);
    let seed = in.seed.x;
    let right = view.world_from_view[0].xyz;
    let up = view.world_from_view[1].xyz;
    let toward = view.world_from_view[2].xyz;
    let c = in.corner;
    var world = centre;
    var age = 0.0;
    if kind == FLAME {
        // Upright, turned to the eye, standing taller as the fire flares.
        let side = normalize(vec3<f32>(right.x, 0.0, right.z));
        world += side * c.x * in.shape.x * 0.5;
        world.y += c.y * in.shape.y * (1.0 + (look.z - 1.0) * 0.7);
    } else if kind == COALS {
        world += vec3<f32>(c.x, 0.0, c.y * 2.0 - 1.0) * in.shape.x * 0.5;
    } else if kind == SPARK {
        let life = 1.3 + fract(seed * 7.31) * 1.9;
        age = fract(globals.time / life + seed);
        let turn = seed * 40.0 + age * (3.0 + fract(seed * 3.7) * 4.0);
        let spread = 0.10 + age * (0.18 + fract(seed * 13.1) * 0.35);
        world.x += cos(turn) * spread + age * age * 0.22;
        world.z += sin(turn) * spread;
        world.y += 0.35 + age * (1.0 + fract(seed * 5.3) * 1.5);
        let size = in.shape.x * (1.0 - age * 0.6) * (1.0 - look.y * step(0.3, seed));
        world += (right * c.x + up * (c.y * 2.0 - 1.0)) * size;
    } else if kind == SMOKE {
        let life = 7.0;
        age = fract(globals.time / life + seed);
        world.x += age * age * 0.85 + sin(age * 6.0 + seed * 20.0) * 0.12;
        world.z += age * age * 0.25;
        world.y += age * in.shape.y;
        let size = in.shape.x * (0.35 + age * 1.15);
        world += (right * c.x + up * (c.y * 2.0 - 1.0)) * size * 0.5;
    } else if kind == STEAM || kind == SMOKING {
        let life = 2.6;
        age = fract(globals.time / life + seed);
        world.x += sin(age * 5.0 + seed * 20.0) * 0.10 + age * age * 0.25;
        world.y += age * in.shape.y;
        let on = select(2.0, 1.0, kind == SMOKING);
        let size = in.shape.x * (0.3 + age) * step(abs(look.w - on), 0.5);
        world += (right * c.x + up * (c.y * 2.0 - 1.0)) * size * 0.5;
    } else if kind == FIREFLY {
        // Slow wanderers about the camp once the light goes.
        let t = globals.time * 0.22 * (1.0 - 0.7 * look.y) + seed * 40.0;
        world += vec3<f32>(sin(t * 1.3), sin(t * 2.1) * 0.35, cos(t * 0.9)) * 0.45;
        age = seed;
        world += (right * c.x + up * (c.y * 2.0 - 1.0)) * in.shape.x * step(0.05, look.x);
    } else {
        // A halo, held just in front of its lamp.
        world += toward * 0.3 + (right * c.x + up * (c.y * 2.0 - 1.0)) * in.shape.x * 0.5;
    }
    return Burn(position_world_to_clip(world), c, in.shape.z, seed, age);
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

/// A tongue of flame: a tapering body eaten into by noise that climbs through it.
fn flame(at: vec2<f32>, seed: f32) -> vec4<f32> {
    let t = globals.time * 0.65 * (1.0 - 0.6 * look.y) + seed * 17.0;
    let y = at.y;
    let sway = (noise(vec2<f32>(y * 2.2 - t * 2.1, seed * 9.0)) - 0.5) * 0.9 * y
        + (noise(vec2<f32>(y * 5.0 - t * 4.3, seed * 4.0)) - 0.5) * 0.3 * y;
    let x = at.x + sway;
    let wide = mix(0.82, 0.04, pow(y, 0.75)) * smoothstep(-0.12, 0.24, y);
    let big = noise(vec2<f32>(x * 2.4 + seed * 5.0, y * 2.6 - t * 2.6));
    let small = noise(vec2<f32>(x * 5.2, y * 5.4 - t * 4.8));
    let body = 1.0 - abs(x) / max(wide, 0.001) + (big - 0.55) * (0.5 + y * 1.5) + (small - 0.5) * (0.2 + y * 0.8);
    let cover = smoothstep(0.02, 0.22, body) * (1.0 - smoothstep(0.72, 0.98, y)) * smoothstep(0.0, 0.07, y);
    // Hottest low and deep inside, in soft painted bands.
    let heat = clamp(body * 0.75 + (1.0 - y) * 0.55 - 0.28, 0.0, 1.0);
    var color = mix(vec3<f32>(0.85, 0.045, 0.004), vec3<f32>(2.3, 0.42, 0.010), smoothstep(0.10, 0.28, heat));
    color = mix(color, vec3<f32>(3.4, 1.45, 0.07), smoothstep(0.40, 0.58, heat));
    color = mix(color, vec3<f32>(4.2, 3.0, 0.85), smoothstep(0.72, 0.92, heat));
    let alpha = cover * 0.9;
    return vec4<f32>(color * alpha * (0.85 + 0.15 * look.z), alpha * 0.82);
}

/// Coals breathing under the logs, each cell at its own pace.
fn coals(at: vec2<f32>, seed: f32) -> vec4<f32> {
    let p = vec2<f32>(at.x, at.y * 2.0 - 1.0);
    let out = length(p);
    let t = globals.time * (1.0 - 0.6 * look.y);
    let lump = noise(p * 6.0 + seed);
    let breathe = noise(p * 3.0 + vec2<f32>(t * 0.6, -t * 0.45));
    let hot = smoothstep(0.42, 0.85, lump * 0.6 + breathe * 0.6) * (1.0 - smoothstep(0.45, 0.95, out));
    let glow = (1.0 - smoothstep(0.0, 1.0, out)) * 0.35;
    let color = vec3<f32>(2.6, 0.42, 0.015) * hot + vec3<f32>(0.9, 0.16, 0.01) * glow;
    return vec4<f32>(color * look.z, hot * 0.35);
}

@fragment
fn fragment(in: Burn) -> @location(0) vec4<f32> {
    let kind = i32(in.kind + 0.5);
    if kind == FLAME {
        return flame(in.at, in.seed);
    }
    if kind == COALS {
        return coals(in.at, in.seed);
    }
    let p = vec2<f32>(in.at.x, in.at.y * 2.0 - 1.0);
    let out = length(p);
    if kind == SPARK {
        let dot_ = 1.0 - smoothstep(0.25, 1.0, out);
        let wink = 0.65 + 0.35 * sin(globals.time * 21.0 + in.seed * 90.0);
        let fade = smoothstep(0.0, 0.08, in.age) * (1.0 - smoothstep(0.45, 1.0, in.age));
        let color = mix(vec3<f32>(5.0, 2.2, 0.3), vec3<f32>(2.2, 0.35, 0.02), in.age);
        return vec4<f32>(color * dot_ * fade * wink, 0.0);
    }
    if kind == SMOKE {
        let torn = noise(p * 2.2 + vec2<f32>(in.seed * 30.0, -globals.time * 0.25));
        let soft = smoothstep(1.0, 0.15, out + (torn - 0.5) * 0.7);
        let alpha = soft * smoothstep(0.0, 0.18, in.age) * (1.0 - smoothstep(0.4, 1.0, in.age)) * 0.17;
        let color = mix(vec3<f32>(0.34, 0.30, 0.28), vec3<f32>(0.075, 0.065, 0.085), look.x);
        return vec4<f32>(color * alpha, alpha);
    }
    if kind == STEAM || kind == SMOKING {
        let torn = noise(p * 2.4 + vec2<f32>(in.seed * 30.0, -globals.time * 0.6));
        let soft = smoothstep(1.0, 0.2, out + (torn - 0.5) * 0.6);
        let alpha = soft * smoothstep(0.0, 0.15, in.age) * (1.0 - smoothstep(0.45, 1.0, in.age)) * 0.30;
        let color = select(vec3<f32>(0.80, 0.82, 0.86), vec3<f32>(0.45, 0.40, 0.36), kind == SMOKING)
            * (1.0 - 0.6 * look.x);
        return vec4<f32>(color * alpha, alpha);
    }
    if kind == FIREFLY {
        let glow = pow(max(1.0 - out, 0.0), 1.5);
        let pulse = 0.55 + 0.45 * sin(globals.time * 1.1 + in.seed * 50.0);
        return vec4<f32>(vec3<f32>(2.2, 1.7, 0.45) * glow * pulse * look.x, 0.0);
    }
    // The halo: faint by day, a warm bloom of air once the light goes.
    let fall = pow(max(1.0 - out, 0.0), 2.4);
    let waver = 0.94 + 0.06 * noise(vec2<f32>(globals.time * 3.0, in.seed * 50.0));
    return vec4<f32>(vec3<f32>(1.0, 0.52, 0.17) * fall * waver * (0.03 + 0.72 * look.x), 0.0);
}
