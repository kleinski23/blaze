// The pictures behind the pitch, each on the inside of a drum. Their light and their blur are in
// them already.
import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};

/// How much brighter they are shown than they were saved, so that lamps and clouds shine.
const GAIN: f32 = 1.6;

@group(3) @binding(0) var picture: texture_2d<f32>;
@group(3) @binding(1) var picture_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let color = textureSampleLevel(picture, picture_sampler, in.uv, 0.0);
    var out: FragmentOutput;
    @if(CLEAR)
    out.color = vec4<f32>(color.rgb * GAIN, color.a);
    @if(!CLEAR && LOW_GRAPHICS)
    out.color = vec4<f32>(color.rgb * GAIN, 1.0);
    // Twice opaque says that this is the sky: `air.wesl` leaves it as it is.
    @if(!CLEAR && !LOW_GRAPHICS)
    out.color = vec4<f32>(color.rgb * GAIN, 2.0);
    return out;
}
