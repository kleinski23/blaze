// The pitch, the open ground about it and the grass there. They fill most of the picture, so they
// get only what level ground needs: the sun and its shadows, the sky, and a little grain.
import package::shaders::{heavens::sky_light, plain::flat_noise};
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, lights},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    shadows::fetch_directional_shadow,
};

struct Turf {
    /// x: how far the blades stand out. y: how much sky light reaches the ground. z: how much of
    /// the painter's washes lies on it. w: how deep the shade of the trees about it is.
    look: vec4<f32>,
}

@group(3) @binding(0) var<uniform> turf: Turf;

/// How much of the sun the trees along the touchline keep off, in patches with ragged edges and
/// flecks of light in them.
fn leaves(p: vec2<f32>) -> f32 {
    let crowns = flat_noise(p * vec2<f32>(0.17, 0.26) + 7.0) * 0.62 + flat_noise(p * 0.47) * 0.38;
    let twigs = flat_noise(p * 2.3 + 3.0) - 0.5;
    let shade = smoothstep(0.48, 0.56, crowns + twigs * 0.34 + smoothstep(2.0, 7.0, p.y) * 0.16);
    return shade * (1.0 - 0.85 * smoothstep(0.66, 0.78, flat_noise(p * 1.5 + 21.0)));
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let p = in.world_position.xz;
    let depth = dot(vec4<f32>(
        view.view_from_world[0].z,
        view.view_from_world[1].z,
        view.view_from_world[2].z,
        view.view_from_world[3].z,
    ), in.world_position);
    // The washes and dabs that lie on everything else, then blades. Those run away from the
    // camera, so they stand up in the picture, and are lost in the distance.
    let blades = (flat_noise(vec2<f32>(p.x * 38.0 + p.y * 9.0, p.y * 6.0)) - 0.5) * smoothstep(-42.0, -14.0, depth);
    let washes = (flat_noise(p * 1.7) - 0.5) * 0.24 + (flat_noise(p * 8.0) - 0.5) * 0.18;
    let shade = 1.0 + washes * turf.look.z + blades * turf.look.x;
    // Darker grain leans warm, like pigment settling into paper.
    let tint = mix(vec3<f32>(1.04, 0.99, 0.94), vec3<f32>(1.0), clamp(shade, 0.0, 1.0));
    let cool = leaves(p);
    let paint = in.color.rgb * shade * tint * mix(vec3<f32>(1.38, 1.07, 0.92), vec3<f32>(0.46, 0.88, 1.75), cool);

    let sun = &lights.directional_lights[0];
    var lit = max((*sun).direction_to_light.y, 0.0);
    if ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        lit *= fetch_directional_shadow(0u, in.world_position, vec3<f32>(0.0, 1.0, 0.0), depth, in.position.xy);
    }
    lit *= 1.0 - cool * turf.look.w;
    let light = (*sun).color.rgb * lit * 0.31831 + sky_light(vec3<f32>(0.0, 1.0, 0.0)) * turf.look.y;
    var out: FragmentOutput;
    out.color = vec4<f32>(paint * light * view.exposure, 1.0);
    return out;
}
