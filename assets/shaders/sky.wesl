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

/// Hills folding toward the village, one behind the other: each a pasture with trees along its
/// brow and copses down its side, clearer the nearer it lies.
@if(!LOW_GRAPHICS)
fn land(round: f32, up: f32) -> vec3<f32> {
    var color = vec3<f32>(0.22, 0.38, 0.32);
    for (var i = 0; i < 5; i++) {
        let near = f32(i) / 4.0;
        let spread = mix(7.0, 3.4, near);
        let roll = flat_noise(vec2<f32>(round * spread + f32(i) * 5.7, 3.0 + f32(i)));
        let brow = mix(0.012, -0.110, near * near * 0.6 + near * 0.4) + (roll - 0.5) * mix(0.030, 0.062, near);
        // Round crowns against the hill behind, in groups with open brow between them.
        let across = round * mix(150.0, 62.0, near) + f32(i) * 3.1;
        let crown = sqrt(max(0.0, 1.0 - pow(fract(across) * 2.0 - 1.0, 2.0)));
        let grown = smoothstep(0.42, 0.56, flat_noise(vec2<f32>(round * 17.0 + f32(i) * 9.0, 5.0)));
        let size = mix(0.45, 1.0, fract(sin(floor(across) * 12.99) * 437.5));
        let trees = crown * size * grown * mix(0.006, 0.017, near);
        let down = brow - up;
        let haze = vec3<f32>(0.30, 0.50, 0.55);
        let slope = flat_noise(vec2<f32>(round * spread * 2.0 + down * 14.0, down * 30.0 + f32(i) * 4.0));
        let grass = mix(vec3<f32>(0.17, 0.33, 0.09), vec3<f32>(0.40, 0.50, 0.15), slope)
            * mix(0.80, 1.10, smoothstep(0.05, 0.0, down));
        let copse = smoothstep(0.62, 0.70, flat_noise(vec2<f32>(round * 34.0 + f32(i) * 2.0, down * 60.0 + f32(i))));
        let leaf = mix(vec3<f32>(0.07, 0.17, 0.06), vec3<f32>(0.17, 0.31, 0.09), flat_noise(vec2<f32>(across * 3.0, up * 420.0)));
        let side = mix(mix(grass, leaf, copse), haze, mix(0.52, 0.10, near));
        let brows = mix(leaf, haze, mix(0.48, 0.08, near));
        color = mix(color, brows, smoothstep(0.0016, 0.0, up - brow - trees));
        color = mix(color, side, smoothstep(0.0016, 0.0, up - brow));
    }
    return color;
}

/// Fields and hedgerows as far as the hills, paler the further off.
@if(LOW_GRAPHICS)
fn land(round: f32, up: f32) -> vec3<f32> {
    // Distance squeezes them together toward the horizon.
    let away = 1.0 / max(0.012 - up, 0.004);
    let plot = floor(vec2<f32>(round * 9.0 + floor(away * 0.13) * 0.37, away * 0.13));
    let crop = fract(sin(dot(plot, vec2<f32>(12.99, 78.23))) * 437.5);
    let field = mix(vec3<f32>(0.19, 0.36, 0.08), vec3<f32>(0.42, 0.46, 0.13), crop);
    let edge = fract(away * 0.13);
    let hedge = smoothstep(0.80, 0.90, edge + 0.12 * flat_noise(vec2<f32>(round * 90.0, plot.y)));
    let ground = mix(field, vec3<f32>(0.08, 0.20, 0.07), hedge);
    let wood = mix(vec3<f32>(0.08, 0.21, 0.08), vec3<f32>(0.15, 0.32, 0.12), flat_noise(vec2<f32>(round * 80.0, up * 260.0)));
    return mix(mix(ground, wood, smoothstep(-0.004, 0.0, up)), vec3<f32>(0.24, 0.50, 0.50), 0.22);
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
