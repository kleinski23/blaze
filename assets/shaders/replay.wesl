// The goal once more on the glass of a camcorder or a television. See `football/screen.rs`, and
// `.fb-tube` in `football.css` for the same in the browser.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct Glass {
    way: mat3x3<f32>,
    field: vec4<f32>,
    tube: vec4<f32>,
    bench: vec4<f32>,
    round: vec4<f32>,
    look: vec4<f32>,
}

@group(0) @binding(0) var<uniform> glass: Glass;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var bench: texture_2d<f32>;
@group(0) @binding(3) var lettering: texture_2d<f32>;
@group(0) @binding(4) var smooth_sampler: sampler;

fn hash(p: vec2<f32>) -> f32 {
    let q = bitcast<vec2<u32>>(vec2<i32>(floor(p)));
    var n = (q.x * 0x8da6b343u) ^ (q.y * 0xd8163841u);
    n = (n ^ (n >> 13u)) * 0x5bd1e995u;
    return f32((n ^ (n >> 15u)) >> 8u) / 16777216.0;
}

/// Much of the match lies under one pixel of a small screen, so it is looked at in nine places.
fn taken(picture: texture_2d<f32>, at: vec2<f32>, across: vec2<f32>, down: vec2<f32>) -> vec4<f32> {
    var sum = vec4<f32>(0.0);
    for (var i = 0; i < 9; i += 1) {
        let step = vec2<f32>(f32(i % 3), f32(i / 3)) / 3.0 - 1.0 / 3.0;
        sum += textureSampleLevel(picture, smooth_sampler, at + across * step.x + down * step.y, 0.0);
    }
    return sum / 9.0;
}

/// Snow in short dashes, as a tape has it.
fn snow(at: vec2<f32>) -> vec3<f32> {
    let beat = floor(glass.look.z * 25.0);
    let grey = hash(floor(at / vec2<f32>(3.0, 1.5)) + vec2<f32>(beat * 37.0, beat * 91.0));
    return vec3<f32>(pow(0.16 + 0.84 * pow(grey, 1.3), 2.2));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let bent = glass.way * vec3<f32>(in.uv, 1.0);
    let on = bent.xy / bent.z;
    let across = dpdx(on);
    let down = dpdy(on);
    let room = textureSampleLevel(bench, smooth_sampler, glass.bench.xy + in.uv * glass.bench.zw, 0.0).rgb;

    // How far inside the edge of the glass this is, in pixels.
    let pixel = max(abs(across) + abs(down), vec2<f32>(1e-6));
    let inside = min(on, 1.0 - on);
    var edge = min(inside.x / pixel.x, inside.y / pixel.y);
    let corner = max(1.0 - inside / max(glass.round.xy, vec2<f32>(1e-4)), vec2<f32>(0.0));
    if corner.x > 0.0 && corner.y > 0.0 && glass.round.x > 0.0 {
        let bow = length(corner);
        edge = min(edge, (1.0 - bow) / max(length(pixel / glass.round.xy), 1e-5));
    }
    let shown = select(1.0, clamp(edge + 0.5, 0.0, 1.0), glass.round.z > 0.5);
    if shown <= 0.0 {
        return vec4<f32>(room, 1.0);
    }

    let field = (on - glass.field.xy) / glass.field.zw;
    var color = taken(scene, field, across / glass.field.zw, down / glass.field.zw).rgb;
    let tube = (on - glass.tube.xy) / glass.tube.zw;
    let window = glass.look.xy;
    let at = tube * window;

    // Lines, where they are wide enough to be told apart.
    let thick = length(vec2<f32>(across.y, down.y)) / glass.tube.w * window.y;
    let line = select(0.0, 1.0, fract(at.y / 4.0) >= 0.5);
    color *= 1.0 - 0.27 * mix(line, 0.5, smoothstep(0.9, 1.8, thick));
    // A shine across it.
    let slant = tube.x * 0.927 + tube.y * 0.375 * window.y / window.x;
    let long = 0.927 + 0.375 * window.y / window.x;
    let shine = smoothstep(0.27, 0.272, slant / long) * (1.0 - smoothstep(0.38, 0.382, slant / long));
    color = mix(color, vec3<f32>(1.0), 0.03 * shine);

    let words = taken(lettering, tube, across / glass.tube.zw, down / glass.tube.zw);
    color = color * (1.0 - words.a) + words.rgb;

    // Bands of noise run through it while the tape runs back.
    if glass.look.w > 0.5 {
        let y = fract(tube.y / 0.7 + glass.look.z * 2.0 * 0.5 / 0.7);
        let band = smoothstep(0.08, 0.09, y) * (1.0 - smoothstep(0.12, 0.15, y))
            + smoothstep(0.47, 0.48, y) * (1.0 - smoothstep(0.54, 0.58, y));
        color = mix(color, snow(at), 0.6 * band);
    }
    color = mix(color, snow(at), glass.round.w);
    return vec4<f32>(mix(room, color, shown), 1.0);
}
