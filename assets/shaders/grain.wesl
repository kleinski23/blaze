import package::shaders::cloud::cloud_mask;
@if(LOW_GRAPHICS) import package::shaders::plain::{flat_noise, plain_lighting};
// A hand-painted surface grain laid over the standard material, fixed in world space so it
// stays the same size on every prop and never crawls with the camera.
import bevy_pbr::render::{
    forward_io::{VertexOutput, FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_types::STANDARD_MATERIAL_FLAGS_UNLIT_BIT,
    pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing},
    mesh_bindings::mesh,
    mesh_view_bindings::{view, globals, lights},
};

/// x: how wet the surface is. yzw: where the farmer stands, for seeing through what hides them.
struct GrainData {
    wet: vec4<f32>,
    drift: vec4<f32>,
    /// x: snow cover. y: cloud shadow strength. z: broadleaf foliage lighting.
    snow: vec4<f32>,
}

@if(BINDLESS) {
struct GrainIndices {
    wet: u32,
}

@group(3) @binding(100) var<storage> grain_indices: array<GrainIndices>;
@group(3) @binding(101) var<storage> wets: array<GrainData>;
}
@else {
@group(3) @binding(50) var<uniform> wet_uniform: GrainData;
}

fn speck(cell: vec3<f32>) -> f32 {
    var p = fract(cell * 0.3183099 + vec3<f32>(0.11, 0.37, 0.73));
    p += dot(p, p.yzx + 19.19);
    return fract((p.x + p.y) * p.z);
}

// Smooth value noise in [0, 1].
fn noise(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let s = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let low = mix(
        mix(speck(cell), speck(cell + vec3<f32>(1.0, 0.0, 0.0)), s.x),
        mix(speck(cell + vec3<f32>(0.0, 1.0, 0.0)), speck(cell + vec3<f32>(1.0, 1.0, 0.0)), s.x),
        s.y,
    );
    let high = mix(
        mix(speck(cell + vec3<f32>(0.0, 0.0, 1.0)), speck(cell + vec3<f32>(1.0, 0.0, 1.0)), s.x),
        mix(speck(cell + vec3<f32>(0.0, 1.0, 1.0)), speck(cell + vec3<f32>(1.0, 1.0, 1.0)), s.x),
        s.y,
    );
    return mix(low, high, s.z);
}

// Broad washes, brush dabs, then fine tooth. The finest stays a few pixels wide. Last are
// sparse flecks of darker pigment, like grit caught in the paint.
@if(!LOW_GRAPHICS)
fn paint_grain(p: vec3<f32>) -> vec4<f32> {
    let wash = noise(p * 1.7) - 0.5;
    let dab = noise(p * 8.0 + vec3<f32>(noise(p * 3.0) * 2.0)) - 0.5;
    let tooth = noise(p * 30.0) - 0.5;
    let fleck = smoothstep(0.78, 0.92, noise(p * 19.0 + vec3<f32>(7.3)));
    return vec4<f32>(wash, dab, tooth, fleck);
}

// Low keeps the washes and dabs, from a flat noise slid sideways with height.
@if(LOW_GRAPHICS)
fn paint_grain(p: vec3<f32>) -> vec4<f32> {
    let lie = p.xz + p.y * vec2<f32>(0.79, 0.61);
    return vec4<f32>(flat_noise(lie * 1.7) - 0.5, flat_noise(lie * 8.0) - 0.5, 0.0, 0.0);
}

// Interleaved gradient noise: a steady, even dither for fading a surface out pixel by pixel.
fn dither(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2<f32>(0.06711056, 0.00583715))));
}

// Gathers the light into flat steps a stop apart with soft edges, as a cel painter would,
// keeping its colour.
fn toon(lit: vec3<f32>, paint: vec3<f32>) -> vec3<f32> {
    let luma = vec3<f32>(0.2126, 0.7152, 0.0722);
    let light = max(dot(lit, luma), 0.00001) / max(dot(paint, luma), 0.02);
    let stops = log2(light);
    let step = floor(stops) + smoothstep(0.35, 0.65, fract(stops));
    return lit * exp2((step - stops) * 0.65);
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color,
    );
    @if(BINDLESS)
    let slot = mesh[in.instance_index].material_and_lightmap_bind_group_slot & 0xffffu;
    @if(BINDLESS)
    let data = wets[grain_indices[slot].wet];
    @else
    let data = wet_uniform;
    let wet = data.wet;
    // The farmer's place, carried along their heading since it was last written.
    let carried = clamp(globals.time - data.drift.w + 3600.0 * step(globals.time, data.drift.w), 0.0, 0.4);
    let farmer = wet.yzw + data.drift.xyz * carried;
    let p = in.world_position.xyz;
    // Project onto the farmer's vertical centreline in the orthographic view.
    // All layers share a screen-space threshold so overlapping crowns stay clear.
    let toward = view.world_from_view[2].xyz;
    let up = view.world_from_view[1].xyz;
    let offset = p - farmer;
    let height = clamp(dot(offset, up) / max(up.y, 0.01), 0.28, 1.65);
    let rel = offset - vec3<f32>(0.0, height, 0.0);
    let front = dot(rel, toward);
    let reach = length(rel - toward * front);
    // Only upright structures standing well above the farmer's feet hide them; ground never does.
    let upright = 1.0 - smoothstep(0.35, 0.65, abs(pbr_input.world_normal.y));
    let raised = smoothstep(0.5, 1.0, offset.y);
    let veil = (1.0 - smoothstep(0.43, 1.15, reach)) * smoothstep(0.12, 0.52, front)
        * max(upright, raised);
    if dither(in.position.xy) < veil {
        discard;
    }
    // Lamp glass glows by itself: no grain, light or weather.
    if (pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_UNLIT_BIT) != 0u {
        var glow: FragmentOutput;
        glow.color = main_pass_post_lighting_processing(pbr_input, pbr_input.material.base_color);
        return glow;
    }
    let grit = paint_grain(p);
    let dab = grit.y;
    let tooth = grit.z;
    let shade = 1.0 + grit.x * 0.24 + dab * 0.18 + tooth * 0.12 - grit.w * 0.06;
    // Darker grain leans warm, like pigment settling into paper.
    let tint = mix(vec3<f32>(1.04, 0.99, 0.94), vec3<f32>(1.0), clamp(shade, 0.0, 1.0));
    pbr_input.material.base_color = vec4<f32>(
        pbr_input.material.base_color.rgb * shade * tint,
        pbr_input.material.base_color.a,
    );
    var puddle = 0.0;
    // Rain darkens the ground a touch and leaves a soft sheen, with the odd damp patch.
    if wet.x > 0.0 {
        let flat = smoothstep(0.92, 0.99, pbr_input.world_normal.y);
        let damp = flat * smoothstep(0.66, 0.90, noise(vec3<f32>(p.x * 0.6, 4.0, p.z * 0.6)))
            * (1.0 - smoothstep(0.1, 0.3, p.y)) * wet.x;
        // Broad, stationary depressions fill only after the surface is soaked.
        puddle = flat * (1.0 - smoothstep(0.1, 0.3, p.y))
            * smoothstep(0.68, 0.79, noise(vec3<f32>(p.x * 0.72, 9.4, p.z * 0.72)))
            * smoothstep(0.35, 0.85, wet.x);
        pbr_input.material.base_color = vec4<f32>(
            pbr_input.material.base_color.rgb * (1.0 - 0.12 * wet.x - 0.06 * damp),
            pbr_input.material.base_color.a,
        );
        pbr_input.material.perceptual_roughness =
            mix(pbr_input.material.perceptual_roughness, 0.5, wet.x * (0.5 + 0.5 * damp));
        pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.12, puddle);
    }
    // Snow settles on whatever faces the sky, thinner in patches so that joints, kerbs and
    // boards still show through it.
    if data.snow.x > 0.0 {
        let sky = smoothstep(0.45, 0.85, pbr_input.world_normal.y);
        let patchy = 0.72 + 0.28 * smoothstep(0.3, 0.7, noise(p * 2.3 + vec3<f32>(3.1)));
        let cover = sky * patchy * data.snow.x;
        let white = vec3<f32>(0.76, 0.81, 0.88) * (1.0 + dab * 0.10 + tooth * 0.08);
        pbr_input.material.base_color = vec4<f32>(
            mix(pbr_input.material.base_color.rgb, white, cover * 0.92),
            pbr_input.material.base_color.a,
        );
        pbr_input.material.perceptual_roughness =
            mix(pbr_input.material.perceptual_roughness, 0.85, cover);
    }
    var out: FragmentOutput;
    @if(!LOW_GRAPHICS)
    out.color = apply_pbr_lighting(pbr_input);
    @if(LOW_GRAPHICS)
    out.color = plain_lighting(pbr_input);
    out.color = vec4<f32>(toon(out.color.rgb, pbr_input.material.base_color.rgb), out.color.a);
    // A cheap sky wash, without a reflection pass or another texture lookup.
    let fresnel = pow(1.0 - clamp(abs(dot(normalize(toward), pbr_input.world_normal)), 0.0, 1.0), 5.0);
    let daylight = lights.directional_lights[0].color.rgb * view.exposure;
    let sky_strength = clamp(dot(daylight, vec3<f32>(0.30, 0.55, 0.15)) / 8.0, 0.08, 1.0);
    let reflection = vec3<f32>(0.27, 0.38, 0.46) * sky_strength;
    out.color = vec4<f32>(mix(out.color.rgb, reflection, puddle * (0.12 + 0.48 * fresnel) * (1.0 - data.snow.x)), out.color.a);
    // A cloud's shadow dims the light and cools it.
    let shadow = cloud_mask(p.xz, globals.time) * data.snow.y;
    out.color = vec4<f32>(out.color.rgb * mix(vec3<f32>(1.0), vec3<f32>(0.76, 0.84, 0.97), shadow * 0.8), out.color.a);
    // Thin broadleaf sprays transmit warm sunlight. Reuse the painted material
    // path and a uniform flag, avoiding another shader variant or render pass.
    if data.snow.z > 0.5 {
        let sun = normalize(lights.directional_lights[0].direction_to_light);
        let eye = normalize(toward);
        let normal = normalize(pbr_input.world_normal);
        let edge = pow(1.0 - clamp(abs(dot(normal, eye)), 0.0, 1.0), 3.0);
        let sunward = clamp(abs(dot(normal, sun)), 0.0, 1.0);
        let through = pow(max(dot(-sun, eye), 0.0), 4.0);
        let low_sun = 1.0 - smoothstep(0.25, 0.75, abs(sun.y));
        let daylight = lights.directional_lights[0].color.rgb * view.exposure;
        let energy = clamp(dot(daylight, vec3<f32>(0.30, 0.55, 0.15)) / 8.0, 0.0, 1.0);
        let light_tint = daylight / max(max(daylight.r, max(daylight.g, daylight.b)), 0.001);
        let glow = (edge * sunward * 0.12 + through * (0.2 + 0.8 * low_sun) * 0.18)
            * energy * (1.0 - shadow) * (1.0 - data.snow.x);
        out.color = vec4<f32>(out.color.rgb + pbr_input.material.base_color.rgb
            * light_tint * vec3<f32>(1.0, 0.88, 0.55) * glow, out.color.a);
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
