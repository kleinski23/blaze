// Looking through water: sharp around the diver, softening and dimming farther out.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::ripple::noise;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;

struct Water {
    /// x: seconds. y: how strongly the view wavers.
    params: vec4<f32>,
};

@group(0) @binding(2) var<uniform> water: Water;

const TAPS: i32 = 16;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let t = water.params.x;
    let uv = in.uv;
    let size = vec2<f32>(textureDimensions(screen));
    // One long, slow bend, so nothing turns into squiggles.
    let waver = vec2<f32>(sin(uv.y * 9.0 + t * 1.1), sin(uv.x * 7.0 + t * 0.9)) * 0.0016 * water.params.y;

    // The diver rides a little below the middle; focus stays with them.
    let away = (uv - vec2<f32>(0.5, 0.58)) * vec2<f32>(min(size.x / size.y, 1.4), 1.0);
    let out_of_focus = smoothstep(0.32, 0.78, length(away));
    let reach = out_of_focus * size.y * 0.007;
    var color = vec3<f32>(0.0);
    for (var i = 0; i < TAPS; i++) {
        let turn = f32(i) * 2.39996;
        let offset = vec2<f32>(cos(turn), sin(turn)) * sqrt((f32(i) + 0.5) / f32(TAPS)) * reach;
        color += textureSampleLevel(screen, screen_sampler, uv + waver + offset / size, 0.0).rgb;
    }
    color /= f32(TAPS);
    // Water drinks the reds.
    color = max(mix(vec3<f32>(dot(color, vec3<f32>(0.21, 0.72, 0.07))), color, 0.96), vec3<f32>(0.0));
    color *= vec3<f32>(0.84, 0.98, 1.06);
    // Cut the milkiness: deepen the darks without lifting the lights.
    color = color * color / (color + vec3<f32>(0.030)) * 1.08;

    // Water takes the warmth and the light as things fall out of focus.
    color = mix(color, color * vec3<f32>(0.36, 0.62, 0.84) + vec3<f32>(0.001, 0.008, 0.018), out_of_focus * 0.8);

    // Shafts of light slanting down from the surface.
    let slant = uv.x - uv.y * 0.38;
    let shaft = smoothstep(0.50, 0.90, noise(vec2<f32>(slant * 8.0 + t * 0.14, 1.0)))
        + 0.6 * smoothstep(0.55, 0.92, noise(vec2<f32>(slant * 19.0 - t * 0.20, 4.0)));
    color += vec3<f32>(0.02, 0.075, 0.085) * shaft * pow(1.0 - uv.y, 1.6);
    return vec4<f32>(color, 1.0);
}
