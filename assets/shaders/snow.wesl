// The lying snow: the sheet rises from the ground as the fall deepens, and sinks and shades
// where it has been trodden. The mesh is built in world space, so its entity keeps an
// identity transform.
@if(LOW_GRAPHICS) import package::shaders::plain::plain_lighting;
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing},
    view_transformations::position_world_to_clip,
};

/// x: how deep the fall is, in metres. y and z: the south-west corner of this square.
@group(3) @binding(100) var<uniform> depth: vec4<f32>;
/// How hard each spot of the square has been trodden.
@group(3) @binding(101) var marks: texture_2d<f32>;
@group(3) @binding(102) var marks_sampler: sampler;

struct Vertex {
    @location(0) position: vec3<f32>,
    /// x: the share of the fall that settles here.
    @location(2) cover: vec2<f32>,
    /// How that share changes per metre east and south.
    @location(3) slope: vec2<f32>,
    @location(5) color: vec4<f32>,
};

/// A six metre square is 96 cells across, with one borrowed cell all round.
fn pressed(at: vec2<f32>) -> f32 {
    let uv = ((at - depth.yz) * 16.0 + vec2<f32>(1.0)) / 98.0;
    return textureSampleLevel(marks, marks_sampler, uv, 0.0).r;
}

@vertex
fn vertex(in: Vertex) -> VertexOutput {
    var world = in.position;
    // Sunk a little below the ground, so that a thin or bare spot shows none. A print never
    // goes under the ground itself, which would show through it as if nothing had trodden.
    let lying = depth.x * in.cover.x;
    let left = max(lying * (1.0 - 0.8 * pressed(world.xz)), min(lying, 0.05));
    world.y += left - 0.025;
    var out: VertexOutput;
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    let lie = in.slope * depth.x;
    out.world_normal = normalize(vec3<f32>(-lie.x, 1.0, -lie.y));
    out.uv = in.cover;
    out.uv_b = in.slope;
    out.color = in.color;
    return out;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let at = in.world_position.xz;
    // A print is barely wider than a cell, so even a lightly marked one has to read.
    let here = smoothstep(0.02, 0.5, pressed(at));
    // The walls of a print catch and lose the low sun.
    let step = 0.035;
    let lean = vec2<f32>(
        pressed(at + vec2<f32>(step, 0.0)) - pressed(at - vec2<f32>(step, 0.0)),
        pressed(at + vec2<f32>(0.0, step)) - pressed(at - vec2<f32>(0.0, step)),
    ) * min(depth.x * 5.0, 1.0);
    pbr_input.N = normalize(pbr_input.N + vec3<f32>(lean.x, 0.0, lean.y) * 2.0);
    // The lip of a print keeps a pale edge, so it reads by night as well as by day.
    let lip = clamp(length(lean) * 3.0, 0.0, 1.0) * (1.0 - here);
    // Blue gathers in the hollows.
    pbr_input.material.base_color = vec4<f32>(
        pbr_input.material.base_color.rgb * mix(vec3<f32>(1.0), vec3<f32>(0.34, 0.43, 0.72), here) * (1.0 + 0.35 * lip),
        pbr_input.material.base_color.a,
    );
    // Fresh snow is nearly white. Its drifts are shallow swells the wind has left across the lie of
    // the ground, and here and there a crystal catches the light.
    @if(!LOW_GRAPHICS) {
        let blown = at.x * 1.1 + at.y * 2.3;
        let swell = vec2<f32>(cos(blown + sin(at.x * 0.7) * 1.6), cos(blown * 0.47 + at.y * 0.9 + 2.0));
        pbr_input.N = normalize(pbr_input.N + vec3<f32>(swell.x * 0.10, 0.0, swell.x * 0.16 + swell.y * 0.12));
        let cell = floor(at * 34.0);
        let glint = fract(sin(dot(cell, vec2<f32>(12.9898, 78.233))) * 43758.5453);
        let white = pbr_input.material.base_color.rgb * vec3<f32>(1.24, 1.32, 1.44);
        pbr_input.material.base_color = vec4<f32>(min(white, vec3<f32>(0.95)), pbr_input.material.base_color.a);
        pbr_input.material.perceptual_roughness = select(0.78, 0.22, glint > 0.988);
    }
    var out: FragmentOutput;
    @if(!LOW_GRAPHICS)
    out.color = apply_pbr_lighting(pbr_input);
    @if(LOW_GRAPHICS)
    out.color = plain_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
