// People, with the side away from the sun lifted so that a face still reads there.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_view_bindings::{view, lights},
};
@if(LOW_GRAPHICS) import package::shaders::plain::plain_lighting;

const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
/// How bright the shaded side is kept, beside a wall in full sun or in full moonlight.
const BY_DAY: f32 = 0.62;
const BY_NIGHT: f32 = 1.3;

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    var out: FragmentOutput;
    @if(!LOW_GRAPHICS)
    out.color = apply_pbr_lighting(pbr_input);
    @if(LOW_GRAPHICS)
    out.color = plain_lighting(pbr_input);
    let paint = pbr_input.material.base_color.rgb;
    let sun = lights.directional_lights[0].color.rgb * view.exposure * 0.31831;
    let level = dot(out.color.rgb, LUMA) / max(dot(paint, LUMA), 0.01);
    // Most where it faces us, so that the shape stays.
    let facing = max(dot(normalize(pbr_input.world_normal), pbr_input.V), 0.0);
    let bright = dot(sun, LUMA);
    let floor = mix(BY_NIGHT, BY_DAY, smoothstep(0.10, 0.45, bright));
    let kept = bright * floor * mix(0.55, 1.0, facing);
    let tint = mix(vec3<f32>(1.0), sun / max(bright, 0.0001), 0.5);
    out.color = vec4<f32>(out.color.rgb + paint * tint * max(kept - level, 0.0) * 0.85, out.color.a);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
