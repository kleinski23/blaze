// The grassfield's vertex stage: blades stir in a travelling breeze and lean away from the
// farmer. The mesh is built in world space, so its entity keeps an identity transform.
import bevy_pbr::render::{
    forward_io::VertexOutput,
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
};

/// x and y: where the farmer stands. z: how hard the wind blows. w: how wet it is.
@group(3) @binding(100) var<uniform> stir: vec4<f32>;
/// x: how much snow lies on the field. y: how strongly cloud shadows cross it.
@group(3) @binding(101) var<uniform> snow: vec4<f32>;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    /// x: how freely this point moves. y: the blade's place in the breeze.
    @location(2) sway: vec2<f32>,
    @location(5) color: vec4<f32>,
};

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn value(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let s = f * f * (vec2<f32>(3.0) - 2.0 * f);
    return mix(mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), s.x),
        mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), s.x), s.y);
}

// Where a drifting cloud's shadow falls on the ground, 0 to 1. The clouds travel with the wind.
fn cloud_mask(ground: vec2<f32>, time: f32) -> f32 {
    let q = (ground - vec2<f32>(time * 0.55, time * 0.21)) * 0.055;
    return smoothstep(0.46, 0.70, value(q) * 0.65 + value(q * 2.3 + vec2<f32>(5.2, 1.3)) * 0.35);
}

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    var world = in.position;
    let give = in.sway.x;
    let time = globals.time;
    // Gusts roll across the field, with a little flutter of each leaf's own.
    let gust = sin(world.x * 0.55 + world.z * 0.35 - time * 1.6);
    let flutter = sin(time * 3.1 + in.sway.y * 6.28);
    let wind = (gust * 0.030 + flutter * 0.008) * stir.z;
    world.x += wind * give;
    world.z += wind * 0.6 * give;
    let away = world.xz - stir.xy;
    let near = 1.0 - smoothstep(0.12, 0.70, length(away));
    if near > 0.0 {
        let push = normalize(away + vec2<f32>(0.001, 0.0)) * near * give * 0.16;
        world.x += push.x;
        world.z += push.y;
        world.y -= near * give * 0.10;
    }
    var out: VertexOutput;
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
    out.uv = in.sway;
    // The wind shows as light running over the tips, in long bands.
    let band = smoothstep(0.35, 1.0, sin(world.x * 0.31 + world.z * 0.19 - time * 0.9 + sin(world.z * 0.23) * 1.5));
    let sheen = 1.0 + (0.20 * band + 0.07 * gust) * give * stir.z;
    // Frost takes the tips first.
    let frost = snow.x * (0.55 + 0.35 * smoothstep(0.0, 0.8, give));
    let shadow = cloud_mask(world.xz, time) * snow.y;
    let cooled = mix(vec3<f32>(1.0), vec3<f32>(0.76, 0.84, 0.97), shadow * 0.8);
    let blade = in.color.rgb * sheen * cooled * (1.0 - 0.12 * stir.w);
    out.color = vec4<f32>(mix(blade, vec3<f32>(0.74, 0.80, 0.86), frost), in.color.a);
    return out;
}
