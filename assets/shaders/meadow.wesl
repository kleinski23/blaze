import package::shaders::cloud::cloud_mask;
// The grassfield's vertex stage: blades stir in a travelling breeze and lean away from the
// farmer.
@if(LOW_GRAPHICS) import package::shaders::plain::plain_lighting;
@if(LOW_GRAPHICS) import bevy_pbr::render::{
    forward_io::FragmentOutput,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::main_pass_post_lighting_processing,
};
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput},
    mesh_functions::get_world_from_local,
    mesh_view_bindings::globals,
    view_transformations::position_world_to_clip,
};

/// x and y: where the farmer stands. z: how hard the wind blows. w: how wet it is.
@group(3) @binding(100) var<uniform> stir: vec4<f32>;
/// x: how much snow lies on the field. y: how strongly cloud shadows cross it.
@group(3) @binding(101) var<uniform> snow: vec4<f32>;

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    // Packed about the middle of the blade's own square.
    var world = (get_world_from_local(in.instance_index) * vec4<f32>(in.position, 1.0)).xyz;
    // uv.x: how freely this point moves. uv.y: the blade's place in the breeze.
    let give = in.uv.x;
    let time = globals.time;
    // Gusts roll across the field, with a little flutter of each leaf's own.
    let gust = sin(world.x * 0.55 + world.z * 0.35 - time * 1.6);
    let flutter = sin(time * 3.1 + in.uv.y * 6.28);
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
    out.uv = in.uv;
    // The wind shows as light running over the tips, in long bands.
    let band = smoothstep(0.35, 1.0, sin(world.x * 0.31 + world.z * 0.19 - time * 0.9 + sin(world.z * 0.23) * 1.5));
    let sheen = 1.0 + (0.20 * band + 0.07 * gust) * give * stir.z;
    // Frost takes the tips first.
    @if(LOW_GRAPHICS)
    let frost = snow.x * (0.55 + 0.35 * smoothstep(0.0, 0.8, give));
    @if(!LOW_GRAPHICS)
    let frost = snow.x * (0.90 + 0.08 * smoothstep(0.0, 0.8, give));
    let shadow = cloud_mask(world.xz, time) * snow.y;
    let cooled = mix(vec3<f32>(1.0), vec3<f32>(0.76, 0.84, 0.97), shadow * 0.8);
    // Stored as square roots, which keeps the dark greens smooth in one byte.
    let blade = in.color.rgb * in.color.rgb * sheen * cooled * (1.0 - 0.12 * stir.w);
    @if(LOW_GRAPHICS)
    let rime = vec3<f32>(0.74, 0.80, 0.86);
    @if(!LOW_GRAPHICS)
    let rime = vec3<f32>(0.86, 0.88, 0.91);
    out.color = vec4<f32>(mix(blade, rime, frost), in.color.a);
    return out;
}

// Low graphics only. Full lights the blades with the standard material's own shader.
@if(LOW_GRAPHICS)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let pbr_input = pbr_input_from_standard_material(in, is_front);
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, plain_lighting(pbr_input));
    return out;
}
