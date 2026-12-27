// Temporal anti-aliasing: every frame looks through the scene a hair to one side, and this lays the
// frames over each other. Bevy's own reads one picture through two samplers, which WebGL 2 cannot
// do; this reads texels straight. See `optics.rs`.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::optics::Optics;

@group(0) @binding(0) var<uniform> optics: Optics;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var history: texture_2d<f32>;
@group(0) @binding(3) var history_sampler: sampler;
@group(0) @binding(4) var moved: texture_2d<f32>;
@group(0) @binding(5) var depth: texture_2d<f32>;

/// The least a new frame counts for: low is smooth, high keeps swaying grass crisp.
const LEAST: f32 = 0.045;
const MOST: f32 = 0.11;
/// The same while the picture moves, where a long memory goes soft.
const MOVING: f32 = 0.22;
/// Gives back the edge that averaging takes.
const CRISP: f32 = 0.32;

struct Output {
    @location(0) picture: vec4<f32>,
    @location(1) history: vec4<f32>,
}

fn brightest(c: vec3<f32>) -> f32 {
    return max(c.r, max(c.g, c.b));
}

/// Brings lamps and glints down to where one bright pixel cannot outvote its neighbours.
fn tame(c: vec3<f32>) -> vec3<f32> {
    return c / (brightest(c) + 1.0);
}

fn free(c: vec3<f32>) -> vec3<f32> {
    return c / max(1.0 - brightest(c), 0.002);
}

fn split(c: vec3<f32>) -> vec3<f32> {
    return vec3<f32>(dot(c, vec3<f32>(0.25, 0.5, 0.25)), 0.5 * (c.r - c.b), dot(c, vec3<f32>(-0.25, 0.5, -0.25)));
}

fn join(c: vec3<f32>) -> vec3<f32> {
    return saturate(vec3<f32>(c.x + c.y - c.z, c.x + c.z, c.x - c.y - c.z));
}

fn before(at: vec2<f32>) -> vec3<f32> {
    return textureSampleLevel(history, history_sampler, at, 0.0).rgb;
}

/// The last picture at `uv`, by five-tap Catmull-Rom, which keeps it from going soft as it moves.
fn recall(uv: vec2<f32>, size: vec2<f32>) -> vec3<f32> {
    let at = uv * size;
    let middle = floor(at - 0.5) + 0.5;
    let f = at - middle;
    let w0 = f * (-0.5 + f * (1.0 - 0.5 * f));
    let w1 = 1.0 + f * f * (-2.5 + 1.5 * f);
    let w2 = f * (0.5 + f * (2.0 - 1.5 * f));
    let w3 = f * f * (-0.5 + 0.5 * f);
    let w = w1 + w2;
    let a = (middle - 1.0) / size;
    let b = (middle + w2 / w) / size;
    let c = (middle + 2.0) / size;
    let sum = before(vec2<f32>(b.x, a.y)) * w.x * w0.y
        + before(vec2<f32>(a.x, b.y)) * w0.x * w.y
        + before(b) * w.x * w.y
        + before(vec2<f32>(c.x, b.y)) * w3.x * w.y
        + before(vec2<f32>(b.x, c.y)) * w.x * w3.y;
    return sum / (w.x * w0.y + w0.x * w.y + w.x * w.y + w3.x * w.y + w.x * w3.y);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> Output {
    let at = vec2<i32>(in.position.xy);
    let last = vec2<i32>(textureDimensions(scene)) - 1;
    let size = vec2<f32>(textureDimensions(scene));
    let source = textureLoad(scene, at, 0);
    let current = split(tame(max(source.rgb, vec3<f32>(0.0))));
    var sum = vec3<f32>(0.0);
    var squares = vec3<f32>(0.0);
    var nearest = at;
    var near = -1.0;
    for (var y = -1; y <= 1; y += 1) {
        for (var x = -1; x <= 1; x += 1) {
            let there = clamp(at + vec2<i32>(x, y), vec2<i32>(0), last);
            let c = split(tame(max(textureLoad(scene, there, 0).rgb, vec3<f32>(0.0))));
            sum += c;
            squares += c * c;
            // An edge moves with whatever stands in front.
            let d = textureLoad(depth, there, 0).x;
            if d > near {
                near = d;
                nearest = there;
            }
        }
    }
    let mean = sum / 9.0;
    let spread = sqrt(max(squares / 9.0 - mean * mean, vec3<f32>(0.0))) * 1.15 + 0.0005;

    let shift = textureLoad(moved, nearest, 0).xy;
    let was = in.uv - shift;
    var out: Output;
    var settled = current;
    var trust = 1.0;
    if optics.cut.x < 0.5 && all(was > vec2<f32>(0.0)) && all(was < vec2<f32>(1.0)) {
        // What came before may not stray from what is around here now, or it would leave ghosts.
        let old = split(recall(was, size)) - mean;
        let out_by = abs(old / spread);
        let kept = mean + old / max(brightest(out_by), 1.0);
        let still = length(shift * size) < 0.02;
        trust = select(1.0, min(textureLoad(history, at, 0).a + 1.0, 32.0), still);
        settled = mix(kept, current, clamp(1.0 / trust, LEAST, select(MOVING, MOST, still)));
    }
    out.history = vec4<f32>(join(settled), trust);
    let crisp = settled.x + clamp((settled.x - mean.x) * CRISP, -0.04, 0.04);
    out.picture = vec4<f32>(free(join(vec3<f32>(crisp, settled.yz))), source.a);
    return out;
}
