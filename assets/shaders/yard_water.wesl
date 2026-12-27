// Water standing in the yard's decorations: still basins, the rings where water lands and
// the jets that fall into them. Unlit, taking its colour of day from the sun like the sea.
@if(!LOW_GRAPHICS) import package::shaders::heavens::sky_mirror;
import bevy_pbr::render::{
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{globals, lights, view},
    view_transformations::position_world_to_clip,
};

/// x: which kind of water. y: 1 where motion is turned down.
@group(3) @binding(0) var<uniform> look: vec4<f32>;

const POOL = 0;
const DEEP = 1;
const SPLASH = 2;
const STREAM = 3;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct Water {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) uv: vec2<f32>,
};

fn clock() -> f32 {
    return globals.time * (1.0 - look.y);
}

@vertex
fn vertex(in: Vertex) -> Water {
    var world = (get_world_from_local(in.instance_index) * vec4<f32>(in.position, 1.0)).xyz;
    let kind = i32(look.x + 0.5);
    if kind == POOL || kind == DEEP {
        // A slight heave in the middle; the rim stays put against the stone.
        world.y += 0.006 * (1.0 - in.uv.x * in.uv.x) * sin(world.x * 9.0 + world.z * 7.0 + clock() * 2.4);
    }
    return Water(position_world_to_clip(world), world, in.uv);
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

@fragment
fn fragment(in: Water) -> @location(0) vec4<f32> {
    let t = clock();
    let p = in.world.xz;
    let kind = i32(look.x + 0.5);
    var color: vec3<f32>;
    var alpha: f32;
    if kind == POOL || kind == DEEP {
        let rim = in.uv.x;
        let deep = kind == DEEP;
        color = mix(vec3<f32>(0.010, 0.130, 0.190), vec3<f32>(0.055, 0.330, 0.360), smoothstep(0.2, 1.0, rim));
        // A drifting net of light over the surface.
        let web = abs(noise(p * 7.0 + vec2<f32>(t * 0.55, t * 0.3)) - noise(p * 7.0 - vec2<f32>(t * 0.35, t * 0.5) + 4.0));
        color += vec3<f32>(0.13, 0.28, 0.27) * (1.0 - smoothstep(0.0, 0.11, web));
        // A broken bright lip where it laps the edge.
        let lap = noise(p * 16.0 + vec2<f32>(t * 0.9, -t * 0.7));
        let lip = smoothstep(0.86, 0.98, rim + (lap - 0.5) * 0.12);
        color = mix(color, vec3<f32>(0.50, 0.70, 0.72), lip * 0.7);
        let glint = smoothstep(0.80, 0.94, noise(p * 19.0 + vec2<f32>(-t * 1.1, t * 0.8)));
        color += vec3<f32>(0.55, 0.62, 0.60) * glint * 0.6;
        // Deep water is clear enough to watch the fish.
        alpha = select(0.94, 0.30 + 0.45 * lip, deep);
    } else if kind == SPLASH {
        let r = length(in.uv);
        let wave = fract(r * 1.7 - t * 0.9 + noise(p * 3.0) * 0.4);
        let ring = smoothstep(0.62, 0.82, wave) * (1.0 - smoothstep(0.82, 1.0, wave)) * (1.0 - smoothstep(0.55, 1.0, r));
        let froth = (1.0 - smoothstep(0.1, 0.45, r)) * smoothstep(0.42, 0.75, noise(p * 26.0 + vec2<f32>(t * 3.0, -t * 2.2)));
        color = vec3<f32>(0.66, 0.82, 0.85);
        alpha = max(ring * 0.75, froth * 0.9);
    } else {
        // Beads racing down the jet.
        let bead = noise(vec2<f32>(in.uv.y * 5.0, in.uv.x * 11.0 - t * 8.0));
        let white = smoothstep(0.45, 0.80, bead);
        color = mix(vec3<f32>(0.20, 0.52, 0.62), vec3<f32>(0.82, 0.93, 0.96), white);
        alpha = 0.55 + 0.4 * white;
    }
    let day = lights.directional_lights[0].color.rgb * view.exposure;
    let tint = clamp(day / max(max(day.r, max(day.g, day.b)), 0.001), vec3<f32>(0.0), vec3<f32>(1.0));
    let strength = clamp(dot(day, vec3<f32>(0.30, 0.55, 0.15)) / 8.0, 0.32, 1.05);
    var lit = color * mix(vec3<f32>(1.0), tint, 0.14) * strength;
    @if(!LOW_GRAPHICS)
    if kind == POOL || kind == DEEP {
        let to = normalize(view.world_position - in.world);
        let stir = vec2<f32>(noise(p * 9.0 + t), noise(p * 9.0 - t + 5.0)) - 0.5;
        let facet = normalize(vec3<f32>(stir.x * 0.16, 1.0, stir.y * 0.16));
        let bounce = 0.02 + 0.98 * pow(1.0 - max(dot(facet, to), 0.0), 5.0);
        lit = mix(lit, sky_mirror(reflect(-to, facet), 0.1) * vec3<f32>(0.70, 0.98, 0.94), clamp(bounce * 1.6 + 0.12, 0.0, 1.0));
        let half_way = max(dot(facet, normalize(lights.directional_lights[0].direction_to_light + to)), 0.0);
        lit += day * pow(half_way, 400.0) * 0.8;
    }
    return vec4<f32>(lit, alpha);
}
