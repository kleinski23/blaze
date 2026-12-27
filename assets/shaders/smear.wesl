// Motion blur: each pixel is smeared along the way it moved while the shutter stood open. See
// `optics.rs`.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import package::shaders::optics::Optics;

@group(0) @binding(0) var<uniform> optics: Optics;
@group(0) @binding(1) var scene: texture_2d<f32>;
@group(0) @binding(2) var scene_sampler: sampler;
@group(0) @binding(3) var moved: texture_2d<f32>;
@group(0) @binding(4) var depth: texture_2d<f32>;

const TAPS: i32 = 7;
/// The longest smear, as a share of the picture.
const LONGEST: f32 = 0.03;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.position.xy);
    let source = textureLoad(scene, at, 0);
    let size = vec2<f32>(textureDimensions(scene));
    var way = textureLoad(moved, at, 0).xy * optics.cut.y;
    if length(way * size) < 1.0 {
        return source;
    }
    way *= min(1.0, LONGEST / length(way));
    let here = textureLoad(depth, at, 0).x;
    let grain = fract(52.9829189 * fract(dot(in.position.xy + 5.588238 * optics.look.w, vec2<f32>(0.06711056, 0.00583715))));
    var sum = source.rgb;
    var total = 1.0;
    for (var i = 0; i < TAPS; i += 1) {
        let uv = in.uv + way * ((f32(i) + grain) / f32(TAPS) - 0.5);
        if any(uv < vec2<f32>(0.0)) || any(uv > vec2<f32>(1.0)) {
            continue;
        }
        let there = vec2<i32>(uv * size);
        // Something nearer that kept still, such as the farmer the camera follows, stays sharp.
        let nearer = textureLoad(depth, there, 0).x > here * 1.02;
        let speed = length(textureLoad(moved, there, 0).xy * optics.cut.y * size);
        if nearer && speed < 1.0 {
            continue;
        }
        sum += textureSampleLevel(scene, scene_sampler, uv, 0.0).rgb;
        total += 1.0;
    }
    return vec4<f32>(sum / total, source.a);
}
