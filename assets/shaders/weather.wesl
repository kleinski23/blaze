// Drifting mist.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;

struct Sky {
    /// x: seconds. y: mist.
    look: vec4<f32>,
};

@group(0) @binding(2) var<uniform> sky: Sky;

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
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let t = sky.look.x;
    let size = vec2<f32>(textureDimensions(screen));
    let p = vec2<f32>(in.uv.x * size.x / size.y, in.uv.y);
    var color = textureSample(screen, screen_sampler, in.uv).rgb;

    let drift = noise(p * 2.3 + vec2<f32>(t * 0.05, 0.0)) * 0.65 + noise(p * 6.1 - vec2<f32>(t * 0.09, t * 0.02)) * 0.35;
    let haze = sky.look.y * clamp((1.0 - in.uv.y) * 0.75 + drift * 0.55 - 0.15, 0.0, 0.8);
    let light = dot(color, vec3<f32>(0.30, 0.55, 0.15));
    color = mix(color, vec3<f32>(0.30, 0.36, 0.40) * (0.55 + light), haze);

    return vec4<f32>(color, 1.0);
}
