// How far the camera alone has carried each pixel since the last frame. See `optics.rs`.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;
import package::shaders::optics::{Optics, place};

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> optics: Optics;
@group(0) @binding(2) var depth: texture_2d<f32>;
@group(0) @binding(3) var noted: texture_2d<f32>;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let at = vec2<i32>(in.position.xy);
    let here = textureLoad(depth, at, 0).x;
    // Something that moves by itself is in front here, and its own movement is already noted.
    if here > 0.0 && abs(here - textureLoad(noted, at, 0).x) < here * 0.002 {
        discard;
    }
    // Shallow water moves as good as with its bed.
    let sea = select(-1.0e5, optics.look.x, here <= 0.0);
    let p = vec4<f32>(place(in.uv, here, view.world_from_clip, view.world_position, sea), 1.0);
    let now = optics.now * p;
    let before = optics.before * p;
    let moved = now.xy / now.w - before.xy / before.w;
    return vec4<f32>(moved * vec2<f32>(0.5, -0.5), 0.0, 0.0);
}
