// The afternoon over the pitch: blue overhead, heaped clouds lit from the camera's side, and the
// hills the village lies among. It is painted on the inside of a dome.
import package::shaders::plain::flat_noise;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, globals},
};

/// Heaps upon heaps, in [0, 1].
fn billow(p: vec2<f32>) -> f32 {
    return flat_noise(p) * 0.50
        + flat_noise(p * 2.1 + vec2<f32>(3.7, 9.1)) * 0.27
        + flat_noise(p * 4.4 + vec2<f32>(8.3, 2.9)) * 0.15
        + flat_noise(p * 9.3 + vec2<f32>(1.1, 5.3)) * 0.08;
}

/// Ridgelines behind the houses, with sunlit crowns above cooler undergrowth.
fn land(round: f32, up: f32) -> vec3<f32> {
    let p = vec2<f32>(round, up);
    let crowns = flat_noise(p * 46.0) * 0.65 + flat_noise(p * 185.0) * 0.35;
    let ridge = flat_noise(vec2<f32>(round * 11.0, 2.0)) * 0.05 + crowns * 0.04 - 0.066;
    let leaves = mix(vec3<f32>(0.035, 0.13, 0.09), vec3<f32>(0.34, 0.47, 0.12), crowns);
    let hills = mix(vec3<f32>(0.09, 0.28, 0.18), vec3<f32>(0.23, 0.44, 0.31), crowns);
    return mix(leaves, hills, smoothstep(ridge, ridge + 0.003, up));
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let way = normalize(in.world_position.xyz - view.world_position);
    let up = way.y;
    let round = atan2(way.x, -way.z);
    var color = mix(vec3<f32>(0.20, 0.62, 1.02), vec3<f32>(0.03, 0.27, 0.86), smoothstep(0.02, 0.26, up));

    let at = vec2<f32>(round * 4.2 + globals.time * 0.004, up * 10.0);
    let body = billow(at);
    // Thickest a little over the roofs, thin overhead.
    let cover = mix(0.50, 0.60, smoothstep(0.16, 0.50, up));
    let there = smoothstep(cover, cover + 0.045, body);
    // Brighter where there is less cloud toward the light.
    let lit = smoothstep(-0.05, 0.10, body - billow(at + vec2<f32>(-0.20, 0.34)));
    let shade = mix(vec3<f32>(0.32, 0.60, 0.88), vec3<f32>(0.46, 0.74, 0.96), smoothstep(0.18, 0.02, up));
    let cloud = mix(shade, vec3<f32>(1.12, 1.22, 1.24), lit);
    color = mix(color, cloud, there * 0.96);
    // A few thin streaks high up.
    let wisp = smoothstep(0.60, 0.82, flat_noise(vec2<f32>(round * 2.0 + up * 3.0, up * 34.0)));
    color = mix(color, vec3<f32>(0.80, 0.86, 0.90), wisp * 0.45 * smoothstep(0.20, 0.34, up));

    // Two rows of hills, the further one bluer.
    let far = 0.022 + 0.034 * flat_noise(vec2<f32>(round * 3.1 + 4.0, 1.0));
    let near = 0.006 + 0.024 * flat_noise(vec2<f32>(round * 6.3, 7.0)) + 0.004 * flat_noise(vec2<f32>(round * 60.0, 3.0));
    color = mix(vec3<f32>(0.20, 0.40, 0.52), color, smoothstep(0.0, 0.004, up - far));
    @if(LOW_GRAPHICS)
    color = mix(land(round, up), color, smoothstep(0.0, 0.003, up - near));
    @if(!LOW_GRAPHICS)
    color = mix(land(round, up), color, smoothstep(0.0, 0.003, up - near - 0.008));

    var out: FragmentOutput;
    // Twice opaque says that this is the sky: `air.wesl` leaves it as it is.
    @if(LOW_GRAPHICS)
    out.color = vec4<f32>(color, 1.0);
    @if(!LOW_GRAPHICS)
    out.color = vec4<f32>(color, 2.0);
    return out;
}
