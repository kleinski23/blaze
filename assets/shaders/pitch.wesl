// Everything on the pitch but the ground, under a single sun. It looks as it would on the farm,
// without what never shows out here: rain, snow, lamps and reflections.
import package::shaders::{heavens::{sky_light, sky_mirror}, grain::toon, plain::{flat_noise, reflected}};
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, lights},
    mesh_view_types::DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT,
    pbr_ambient::ambient_light,
    shadows::fetch_directional_shadow,
};

struct Paint {
    color: vec4<f32>,
    /// Light of its own, as in a lit window. w: 1 where nothing shows through.
    glow: vec4<f32>,
    /// x: how rough it is. y: how much it mirrors. z: 1 where its back is lit as a back.
    gloss: vec4<f32>,
}

@group(3) @binding(0) var<uniform> paint: Paint;
@group(3) @binding(1) var weave: texture_2d<f32>;
@group(3) @binding(2) var weave_sampler: sampler;

/// How much of the sky's light rough paint gives back, as the standard material has it.
const SKY: f32 = 0.47;
@if(LOW_GRAPHICS) const LOW: bool = true;
@if(!LOW_GRAPHICS) const LOW: bool = false;

/// The sky's light on people and whatever else moves.
@if(LOW_GRAPHICS)
fn sky(at: vec4<f32>, n: vec3<f32>, eye: vec3<f32>, color: vec3<f32>, mirrored: vec3<f32>, rough: f32) -> vec3<f32> {
    return ambient_light(at, n, eye, max(dot(n, eye), 0.0001), color, mirrored, rough, vec3<f32>(1.0));
}
@if(!LOW_GRAPHICS)
fn sky(at: vec4<f32>, n: vec3<f32>, eye: vec3<f32>, color: vec3<f32>, mirrored: vec3<f32>, rough: f32) -> vec3<f32> {
    let edge = pow(1.0 - max(dot(n, eye), 0.0), 5.0) * (1.0 - rough);
    return color * sky_light(n) + sky_mirror(reflect(-eye, n), rough) / view.exposure * (mirrored + edge);
}

fn own_color(in: VertexOutput) -> vec4<f32> {
    var color = paint.color;
    @if(VERTEX_COLORS)
    color *= in.color;
    @if(VERTEX_UVS_A)
    color *= textureSample(weave, weave_sampler, in.uv);
    return color;
}

// Rings, arrows and the like: no light falls on them.
@if(FLAT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var out: FragmentOutput;
    out.color = own_color(in);
    return out;
}

@if(!FLAT)
@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var color = own_color(in);
    let p = in.world_position.xyz;
    let normal = normalize(select(-in.world_normal, in.world_normal, is_front || paint.gloss.z < 0.5));
    let sun = &lights.directional_lights[0];
    let toward = (*sun).direction_to_light;
    let facing = max(dot(normal, toward), 0.0);
    var reach = 1.0;
    if facing > 0.0 && ((*sun).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u {
        let depth = dot(vec4<f32>(
            view.view_from_world[0].z,
            view.view_from_world[1].z,
            view.view_from_world[2].z,
            view.view_from_world[3].z,
        ), in.world_position);
        reach = fetch_directional_shadow(0u, in.world_position, normal, depth, in.position.xy);
    }
    let sunlight = (*sun).color.rgb * reach;
    var out: FragmentOutput;
    @if(DAUBED) {
        // The washes and dabs that lie on everything on the farm.
        let lie = p.xz + p.y * vec2<f32>(0.79, 0.61);
        let shade = 1.0 + (flat_noise(lie * 1.7) - 0.5) * 0.24 + (flat_noise(lie * 8.0) - 0.5) * 0.18;
        // Darker grain leans warm, like pigment settling into paper.
        let daub = color.rgb * shade * mix(vec3<f32>(1.04, 0.99, 0.94), vec3<f32>(1.0), clamp(shade, 0.0, 1.0));
        let light = sunlight * facing * 0.31831 + sky_light(normal) * select(1.0, SKY, LOW);
        out.color = vec4<f32>(toon(daub * light * view.exposure + paint.glow.rgb, daub), 1.0);
    }
    @if(!DAUBED) {
        let eye = normalize(view.world_position - p);
        let mirrored = vec3<f32>(0.16 * paint.gloss.y * paint.gloss.y);
        let rough = max(paint.gloss.x, 0.089);
        let light = reflected(color.rgb, mirrored, rough * rough, normal, eye, toward) * sunlight
            + sky(in.world_position, normal, eye, color.rgb, mirrored, rough);
        out.color = vec4<f32>(light * view.exposure + paint.glow.rgb, max(color.a, paint.glow.w));
    }
    return out;
}
