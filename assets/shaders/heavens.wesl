// The painted sky of `heavens.rs`, for shaders that do their own lighting.
import bevy_pbr::render::mesh_view_bindings::{view, lights, light_probes};
@if(ENVIRONMENT_MAP && MULTIPLE_LIGHT_PROBES_IN_ARRAY)
import bevy_pbr::render::mesh_view_bindings::{diffuse_environment_maps, specular_environment_maps, environment_map_sampler};
@if(ENVIRONMENT_MAP && !MULTIPLE_LIGHT_PROBES_IN_ARRAY)
import bevy_pbr::render::mesh_view_bindings::{diffuse_environment_map, specular_environment_map, environment_map_sampler};

/// The sky's light on a matt surface that faces `n`.
@if(ENVIRONMENT_MAP && !MULTIPLE_LIGHT_PROBES_IN_ARRAY)
fn sky_light(n: vec3<f32>) -> vec3<f32> {
    return textureSampleLevel(diffuse_environment_map, environment_map_sampler, n * vec3<f32>(1.0, 1.0, -1.0), 0.0).rgb
        * light_probes.intensity_for_view;
}
@if(ENVIRONMENT_MAP && MULTIPLE_LIGHT_PROBES_IN_ARRAY)
fn sky_light(n: vec3<f32>) -> vec3<f32> {
    if light_probes.view_cubemap_index < 0 {
        return lights.ambient_color.rgb;
    }
    return textureSampleLevel(diffuse_environment_maps[light_probes.view_cubemap_index], environment_map_sampler, n * vec3<f32>(1.0, 1.0, -1.0), 0.0).rgb
        * light_probes.intensity_for_view;
}
@if(!ENVIRONMENT_MAP)
fn sky_light(n: vec3<f32>) -> vec3<f32> {
    return lights.ambient_color.rgb;
}

/// What a surface this rough mirrors along `way`, as it shows on the screen.
@if(ENVIRONMENT_MAP && !MULTIPLE_LIGHT_PROBES_IN_ARRAY)
fn sky_mirror(way: vec3<f32>, rough: f32) -> vec3<f32> {
    return textureSampleLevel(specular_environment_map, environment_map_sampler, way * vec3<f32>(1.0, 1.0, -1.0), rough * 6.0).rgb
        * light_probes.intensity_for_view * view.exposure;
}
@if(ENVIRONMENT_MAP && MULTIPLE_LIGHT_PROBES_IN_ARRAY)
fn sky_mirror(way: vec3<f32>, rough: f32) -> vec3<f32> {
    if light_probes.view_cubemap_index < 0 {
        return lights.ambient_color.rgb * view.exposure;
    }
    return textureSampleLevel(specular_environment_maps[light_probes.view_cubemap_index], environment_map_sampler, way * vec3<f32>(1.0, 1.0, -1.0), rough * 6.0).rgb
        * light_probes.intensity_for_view * view.exposure;
}
@if(!ENVIRONMENT_MAP)
fn sky_mirror(way: vec3<f32>, rough: f32) -> vec3<f32> {
    return lights.ambient_color.rgb * view.exposure;
}
