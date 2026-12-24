// The standard material's lighting for Low graphics: the same sun, lamps, sky light and glow,
// without what Low never has, such as shadows, reflections and lamps with a size of their own.
import bevy_pbr::render::{
    clustered_forward as clustering,
    mesh_view_bindings::{view, lights, clustered_lights},
    pbr_ambient::ambient_light,
    pbr_functions::calculate_F0,
    pbr_lighting::{getDistanceAttenuation, perceptualRoughnessToRoughness},
    pbr_types::PbrInput,
};

/// Smooth noise in [0, 1] over a plane, from four corners where a solid one takes eight.
fn flat_noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = p - cell;
    let s = f * f * (3.0 - 2.0 * f);
    let k = fract(vec4<f32>(cell, cell + 1.0) * 0.1031);
    let x = k.xzxz;
    let y = k.yyww;
    let d = x * (y + 33.33) + y * (x + 33.33) + x * (x + 33.33);
    let corners = fract((x + y + 2.0 * d) * (x + d));
    let sides = mix(corners.xy, corners.zw, s.y);
    return mix(sides.x, sides.y, s.x);
}

/// Rougher than this, a highlight is too faint and wide to be worth its sums.
const DULL: f32 = 0.75;

/// What one light gives a surface that faces it: its paint, and a highlight where it is smooth.
fn reflected(paint: vec3<f32>, F0: vec3<f32>, a: f32, N: vec3<f32>, V: vec3<f32>, L: vec3<f32>) -> vec3<f32> {
    let facing = max(dot(N, L), 0.0);
    // Burley's diffuse: rough paint brightens where the light or the eye skims it. The dot of
    // two directions gives the half angle's square without finding the half way itself.
    let rise = a * (1.0 + dot(L, V)) - 0.5;
    let skim = vec2<f32>(1.0 - facing, 1.0 - max(dot(N, V), 0.0));
    let square = skim * skim;
    let edge = 1.0 + rise * square * square * skim;
    var light = paint * 0.31831 * edge.x * edge.y;
    if a < DULL * DULL {
        // GGX, with the cheap shadowing term made for phones.
        let H = normalize(L + V);
        let NdotH = max(dot(N, H), 0.0);
        let LdotH = max(dot(L, H), 0.1);
        let a2 = a * a;
        let d = NdotH * NdotH * (a2 - 1.0) + 1.0;
        light += F0 * min(a2 / (12.56637 * d * d * LdotH * LdotH * (a + 0.5)), 64.0);
    }
    return light * facing;
}

fn plain_lighting(in: PbrInput) -> vec4<f32> {
    let base = in.material.base_color;
    let paint = base.rgb * (1.0 - in.material.metallic);
    let F0 = calculate_F0(base.rgb, in.material.metallic, in.material.reflectance);
    let a = perceptualRoughnessToRoughness(in.material.perceptual_roughness);
    let P = in.world_position.xyz;

    var light = vec3<f32>(0.0);
    for (var i = 0u; i < lights.n_directional_lights; i += 1u) {
        light += reflected(paint, F0, a, in.N, in.V, lights.directional_lights[i].direction_to_light)
            * lights.directional_lights[i].color.rgb;
    }

    let depth = dot(vec4<f32>(
        view.view_from_world[0].z,
        view.view_from_world[1].z,
        view.view_from_world[2].z,
        view.view_from_world[3].z,
    ), in.world_position);
    let cluster = clustering::view_fragment_cluster_index(in.frag_coord.xy, depth, in.is_orthographic);
    let near = clustering::unpack_clusterable_object_index_ranges(cluster);
    for (var i = near.first_point_light_index_offset; i < near.first_spot_light_index_offset; i += 1u) {
        let id = clustering::get_clusterable_object_id(i);
        let away = clustered_lights.data[id].position_radius.xyz - P;
        let square = dot(away, away);
        let glow = clustered_lights.data[id].color_inverse_square_range;
        light += reflected(paint, F0, a, in.N, in.V, away * inverseSqrt(max(square, 0.0001)))
            * glow.rgb * getDistanceAttenuation(square, glow.w);
    }

    let NdotV = max(dot(in.N, in.V), 0.0001);
    light += ambient_light(in.world_position, in.N, in.V, NdotV, paint, F0,
        in.material.perceptual_roughness, in.diffuse_occlusion);

    let emissive = in.material.emissive;
    let own = emissive.rgb * base.a * mix(1.0, view.exposure, emissive.a);
    return vec4<f32>(light * view.exposure + own, base.a);
}
