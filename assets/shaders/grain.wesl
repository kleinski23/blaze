import package::shaders::cloud::cloud_mask;
@if(LOW_GRAPHICS) import package::shaders::plain::{flat_noise, plain_lighting};
// A hand-painted surface grain laid over the standard material, fixed in world space so it
// stays the same size on every prop and never crawls with the camera.
@if(BINDLESS) import bevy_render::bindless::{bindless_samplers_filtering, bindless_textures_2d_array};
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
    /// x: snow cover. y: cloud shadow strength. z: broadleaf foliage lighting. w: terrain.
    snow: vec4<f32>,
}

@if(BINDLESS) {
struct GrainIndices {
    wet: u32,
    relief: u32,
    relief_sampler: u32,
}

@group(3) @binding(100) var<storage> grain_indices: array<GrainIndices>;
@group(3) @binding(101) var<storage> wets: array<GrainData>;
}
@else {
@group(3) @binding(50) var<uniform> wet_uniform: GrainData;
@group(3) @binding(51) var relief: texture_2d_array<f32>;
@group(3) @binding(52) var relief_sampler: sampler;
}

/// The maps of `surface.rs`, in its order.
const EARTH: i32 = 0;
const WOOD: i32 = 1;
const STONE: i32 = 2;
const PLASTER: i32 = 3;
const LEAF: i32 = 4;
const METAL: i32 = 5;
const TURF: i32 = 7;

@if(!LOW_GRAPHICS && BINDLESS)
fn relief_at(slot: u32, uv: vec2<f32>, layer: i32, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    return textureSampleGrad(
        bindless_textures_2d_array[grain_indices[slot].relief],
        bindless_samplers_filtering[grain_indices[slot].relief_sampler],
        uv, layer, dx, dy,
    );
}
@if(!LOW_GRAPHICS && !BINDLESS)
fn relief_at(slot: u32, uv: vec2<f32>, layer: i32, dx: vec2<f32>, dy: vec2<f32>) -> vec4<f32> {
    return textureSampleGrad(relief, relief_sampler, uv, layer, dx, dy);
}

/// What a surface is made of, going by its colour, its shine and the way it faces. Models are
/// joined whole, so neither their names nor their materials can say.
struct Make {
    layer: i32,
    /// How many metres one tile of its map covers.
    size: f32,
    /// How far its relief stands out, and how much its hollows darken.
    depth: f32,
    /// How rough it is beside what its material says.
    rough: f32,
}

fn make_of(paint: vec3<f32>, metallic: f32, ground: bool, foliage: bool, terrain: bool) -> Make {
    if terrain {
        if !ground {
            return Make(STONE, 2.2, 0.5, 0.9);
        }
        if paint.g > paint.r && paint.g > paint.b {
            return Make(TURF, 2.2, 0.32, 1.0);
        }
        return Make(EARTH, 2.6, 0.7, 1.0);
    }
    if metallic > 0.4 {
        return Make(METAL, 0.9, 0.55, 0.75);
    }
    let high = max(paint.r, max(paint.g, paint.b));
    let sat = 1.0 - min(paint.r, min(paint.g, paint.b)) / max(high, 0.001);
    let green = paint.g > paint.r * 1.10 && paint.g > paint.b * select(3.2, 1.25, ground);
    // The leaves of a tree are modelled, and its puffs are to look smooth.
    if foliage {
        return Make(LEAF, 1.5, 0.12, 1.0);
    }
    if green {
        if ground {
            return Make(TURF, 2.2, 0.4, 1.0);
        }
        return Make(LEAF, 1.5, 0.95, 0.85);
    }
    if ground && paint.r > paint.b * 1.2 {
        return Make(EARTH, 2.6, 1.0, 1.0);
    }
    if sat < 0.34 {
        if high > 0.50 {
            return Make(PLASTER, 2.4, 0.8, 1.0);
        }
        // Underfoot, cobbles are worn smooth.
        return Make(STONE, 2.2, select(0.75, 0.5, ground), 0.9);
    }
    if paint.r > paint.g * 1.12 && paint.g > paint.b * 1.15 && paint.r < paint.g * 3.2 {
        if high > 0.55 {
            return Make(PLASTER, 2.4, 0.8, 1.0);
        }
        return Make(WOOD, 1.7, 0.9, 0.85);
    }
    // Strong colours are glazed tile, enamel or fired clay.
    return Make(PLASTER, 1.6, 0.6, 0.55);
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

// Broad washes and brush dabs. The maps bring everything finer.
@if(!LOW_GRAPHICS)
fn paint_grain(p: vec3<f32>) -> vec4<f32> {
    let wash = noise(p * 1.7) - 0.5;
    let dab = noise(p * 8.0 + vec3<f32>(noise(p * 3.0) * 2.0)) - 0.5;
    return vec4<f32>(wash, dab, 0.0, 0.0);
}

// Low keeps the washes and dabs, from a flat noise slid sideways with height.
@if(LOW_GRAPHICS)
fn paint_grain(p: vec3<f32>) -> vec4<f32> {
    let lie = p.xz + p.y * vec2<f32>(0.79, 0.61);
    return vec4<f32>(flat_noise(lie * 1.7) - 0.5, flat_noise(lie * 8.0) - 0.5, 0.0, 0.0);
}

@if(LOW_GRAPHICS)
const SNOW_HIDES: f32 = 0.92;
@if(!LOW_GRAPHICS)
const SNOW_HIDES: f32 = 0.985;

// Interleaved gradient noise: a steady, even dither for fading a surface out pixel by pixel.
fn dither(pixel: vec2<f32>) -> f32 {
    return fract(52.9829189 * fract(dot(pixel, vec2<f32>(0.06711056, 0.00583715))));
}

/// Whether this is the kits' window glass, `Lit window`, going by the light it gives. Models are
/// joined whole, so nothing else tells it from the wall.
fn glazed(glow: vec3<f32>) -> bool {
    return glow.r > 0.3 && glow.r < 0.62
        && abs(glow.g - glow.r * 0.571) < 0.03 && abs(glow.b - glow.r * 0.133) < 0.02;
}

/// A pane by day: a dim room behind, the sky and the trees over the way lying on it, and two
/// strokes of light across. What it mirrors slides a little as the view moves.
fn pane(p: vec3<f32>, face: vec3<f32>) -> vec3<f32> {
    let aside = normalize(vec3<f32>(face.z, 0.0, -face.x) + vec3<f32>(0.0001, 0.0, 0.0));
    let slide = dot(view.world_position.xyz, aside) * 0.12;
    let along = dot(p, aside);
    let room = vec3<f32>(0.075, 0.055, 0.042) + vec3<f32>(0.10, 0.055, 0.02) * noise(p * 2.6);
    let mirrored = along * 1.7 + slide;
    let crowns = 0.55 * noise(vec3<f32>(mirrored, 3.0, 7.0)) + 0.25 * noise(vec3<f32>(mirrored * 3.1, 9.0, 2.0));
    let sky = smoothstep(-0.10, 0.16, fract(p.y * 0.62 + 0.18) - crowns);
    let over = mix(vec3<f32>(0.060, 0.095, 0.055), vec3<f32>(0.14, 0.27, 0.37), sky);
    let sweep = fract((along + p.y * 0.8 + slide) * 0.85);
    let stroke = smoothstep(0.30, 0.34, sweep) * (1.0 - smoothstep(0.50, 0.54, sweep))
        + smoothstep(0.59, 0.62, sweep) * (1.0 - smoothstep(0.66, 0.69, sweep));
    return mix(room, over, 0.5) + vec3<f32>(0.09, 0.13, 0.15) * stroke;
}

/// The farmhouse room, whose far corner is here: see `home.rs`.
const ROOM: vec2<f32> = vec2<f32>(-300.0, 0.0);
const ROOM_SIZE: vec2<f32> = vec2<f32>(14.0, 10.0);

/// How much of one window, `u` along the wall from its middle and `y` up, light comes through.
fn opening(u: f32, y: f32) -> f32 {
    let v = y - 1.45;
    let soft = 0.045;
    let frame = (1.0 - smoothstep(0.33 - soft, 0.33 + soft, abs(u))) * (1.0 - smoothstep(0.48 - soft, 0.48 + soft, abs(v)));
    let bars = smoothstep(0.012, 0.012 + soft, abs(u)) * smoothstep(0.012, 0.012 + soft, abs(v));
    return frame * bars;
}

/// The light that falls in at the farmhouse windows, traced back from `p` to the wall it came by.
fn window_fall(p: vec3<f32>, face: vec3<f32>, strength: f32) -> f32 {
    let at = p.xz - ROOM;
    // Lower in the sky, it reaches further in.
    let slant = mix(1.55, 1.05, strength);
    let way = vec3<f32>(0.62 * slant, -1.0, slant);
    // The windows are at x 1, 5, 9 and 13 and at z 1, 4 and 7.
    let north = at.y / way.z;
    let west = at.x / way.x;
    let x = at.x - north * way.x;
    let z = at.y - west * way.z;
    var fall = opening(fract(x * 0.25) * 4.0 - 1.5, p.y + north) * step(0.0, x);
    fall = max(fall, opening(fract(z / 3.0) * 3.0 - 1.5, p.y + west) * step(0.0, z) * step(z, 9.0));
    return fall * max(dot(face, normalize(-way)), 0.0);
}

/// How shut in a place is, from 1 in the open to less along the foot of the walls and in the corners.
fn nook(p: vec3<f32>, face: vec3<f32>) -> f32 {
    let at = p.xz - ROOM;
    let far = min(at, ROOM_SIZE - at);
    let floor = mix(0.58, 1.0, smoothstep(0.0, 1.1, far.x)) * mix(0.58, 1.0, smoothstep(0.0, 1.1, far.y));
    let wall = mix(0.62, 1.0, smoothstep(0.0, 0.8, p.y)) * mix(0.74, 1.0, smoothstep(2.05, 1.5, p.y));
    return mix(wall, floor, smoothstep(0.4, 0.8, face.y) * (1.0 - smoothstep(0.1, 0.5, p.y)));
}

// Gathers the light into flat steps a stop apart with soft edges, as a cel painter would,
// keeping its colour.
@if(!LOW_GRAPHICS)
fn toon(lit: vec3<f32>, paint: vec3<f32>) -> vec3<f32> {
    // Full shades as real surfaces do.
    return lit;
}
@if(LOW_GRAPHICS)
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
    // `LAND` in `world.rs`.
    @if(!LOW_GRAPHICS)
    let land = pbr_input.material.base_color.a < 0.75;
    // `LYING` in `town-finish.py`: logs and boards laid along a wall.
    @if(!LOW_GRAPHICS)
    let lying = !land && pbr_input.material.base_color.a < 0.95;
    // `CROWN` in `treehouse-crown.py`: a tree that is part of a building.
    @if(!LOW_GRAPHICS)
    let crown = pbr_input.material.base_color.a > 0.955 && pbr_input.material.base_color.a < 0.985;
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
    @if(!LOW_GRAPHICS && !BINDLESS)
    let slot = 0u;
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
    @if(LOW_GRAPHICS)
    let hides = max(upright, raised);
    // Small things at their feet hide nothing.
    @if(!LOW_GRAPHICS)
    let hides = max(upright * smoothstep(0.15, 0.45, offset.y), raised);
    let veil = (1.0 - smoothstep(0.43, 1.15, reach)) * smoothstep(0.12, 0.52, front) * hides;
    @if(LOW_GRAPHICS)
    let speck = in.position.xy;
    // The grain moves on every frame, which the smoothing of frames lays into an even fade.
    @if(!LOW_GRAPHICS)
    let speck = in.position.xy + 5.588238 * f32(globals.frame_count % 64u);
    if dither(speck) < veil {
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
    let glass = glazed(pbr_input.material.emissive.rgb);
    if glass {
        let sun = dot(lights.directional_lights[0].color.rgb * view.exposure, vec3<f32>(0.30, 0.55, 0.15)) / 8.0;
        // The rooms are built far west of the farm. A lamp there glows whatever the hour.
        let day = smoothstep(0.10, 0.45, sun) * step(-290.0, p.x);
        pbr_input.material.base_color = vec4<f32>(
            mix(pbr_input.material.base_color.rgb * vec3<f32>(0.55, 0.45, 0.35), pane(p, pbr_input.world_normal), day),
            pbr_input.material.base_color.a,
        );
        // Lit from somewhere inside, so no two panes glow quite alike.
        let lamp = vec3<f32>(1.0, 0.80, 0.62) * mix(0.45, 1.6, noise(p * vec3<f32>(1.6, 2.2, 1.6)));
        pbr_input.material.emissive = vec4<f32>(pbr_input.material.emissive.rgb * mix(lamp, vec3<f32>(0.06), day), pbr_input.material.emissive.a);
        pbr_input.material.perceptual_roughness = mix(pbr_input.material.perceptual_roughness, 0.12, day);
        // What it mirrors is painted on already.
        pbr_input.material.reflectance *= mix(1.0, 0.3, day);
    }
    @if(!LOW_GRAPHICS)
    if !glass {
        let face = pbr_input.world_normal;
        let side = abs(face);
        let terrain = data.snow.w > 0.5;
        let ground = face.y > 0.75 && (terrain || p.y < 0.35);
        var make = make_of(pbr_input.material.base_color.rgb, pbr_input.material.metallic, ground, data.snow.z > 0.5 || crown, terrain);
        // A bank or a cliff is rock and soil, however brown.
        if land && (make.layer == LEAF || make.layer == TURF) {
            make = Make(TURF, 2.2, 0.3, 1.0);
        } else if land && face.y > 0.75 {
            make = Make(EARTH, 2.6, 1.0, 1.0);
        } else if land {
            make = Make(STONE, 1.5, 1.0, 1.0);
        }
        // One side of the box the map is wrapped on, picked pixel by pixel where two meet.
        let fray = 0.12 * (dither(in.position.xy) - 0.5);
        var u = vec3<f32>(1.0, 0.0, 0.0);
        var v = vec3<f32>(0.0, 0.0, 1.0);
        if side.y + fray < max(side.x, side.z) {
            v = vec3<f32>(0.0, 1.0, 0.0);
            u = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), side.x > side.z + fray);
        }
        // Grain runs up trunks, posts and doors.
        if make.layer == WOOD && !lying && u.y + v.y > 0.5 {
            let swap = u;
            u = v;
            v = swap;
        }
        let across = dpdx(p) / make.size;
        let down = dpdy(p) / make.size;
        let map = relief_at(
            slot,
            vec2<f32>(dot(p, u), dot(p, v)) / make.size,
            make.layer,
            vec2<f32>(dot(across, u), dot(across, v)) * 0.7,
            vec2<f32>(dot(down, u), dot(down, v)) * 0.7,
        );
        let lean = (map.xy * 2.0 - 1.0) * make.depth;
        pbr_input.N = normalize(pbr_input.N + u * lean.x + v * lean.y);
        pbr_input.material.perceptual_roughness = clamp(
            pbr_input.material.perceptual_roughness * make.rough * mix(0.62, 1.25, map.z), 0.12, 1.0);
        let hollow = mix(1.0, mix(0.62, 1.24, map.w), make.depth);
        pbr_input.material.base_color = vec4<f32>(pbr_input.material.base_color.rgb * hollow, pbr_input.material.base_color.a);
        pbr_input.diffuse_occlusion *= mix(1.0, smoothstep(0.0, 0.6, map.w), 0.5 * make.depth);
    }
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
        @if(!LOW_GRAPHICS)
        pbr_input.N = normalize(mix(pbr_input.N, vec3<f32>(0.0, 1.0, 0.0), puddle));
    }
    // Snow settles on whatever faces the sky, thinner in patches so that joints, kerbs and
    // boards still show through it.
    if data.snow.x > 0.0 {
        @if(LOW_GRAPHICS)
        let trodden = 0.0;
        @if(LOW_GRAPHICS)
        let sky = smoothstep(0.45, 0.85, pbr_input.world_normal.y);
        // It lies on the crowns of trees as well, whose leaves face every way.
        @if(!LOW_GRAPHICS)
        let sky = smoothstep(select(0.36, -0.05, data.snow.z > 0.5), select(0.66, 0.55, data.snow.z > 0.5), pbr_input.world_normal.y);
        let patchy = 0.72 + 0.28 * smoothstep(0.3, 0.7, noise(p * 2.3 + vec3<f32>(3.1)));
        @if(LOW_GRAPHICS)
        let cover = sky * patchy * data.snow.x;
        @if(!LOW_GRAPHICS)
        let cover = sky * mix(patchy, 1.0, select(0.85, 0.0, data.snow.z > 0.5)) * data.snow.x;
        // Lanes and yards are trodden to slush, so they still lead the eye across the white.
        @if(!LOW_GRAPHICS)
        let trodden = select(0.0, 0.62, p.y < 0.35 && pbr_input.world_normal.y > 0.75)
            * smoothstep(0.08, 0.20, pbr_input.material.base_color.r - pbr_input.material.base_color.b);
        @if(LOW_GRAPHICS)
        let clean = vec3<f32>(0.76, 0.81, 0.88);
        @if(!LOW_GRAPHICS)
        let clean = vec3<f32>(0.88, 0.90, 0.93);
        let white = clean * (1.0 + dab * 0.10 + tooth * 0.08);
        pbr_input.material.base_color = vec4<f32>(
            mix(pbr_input.material.base_color.rgb, white, cover * SNOW_HIDES * (1.0 - trodden)),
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
    @if(LOW_GRAPHICS) {
    let fresnel = pow(1.0 - clamp(abs(dot(normalize(toward), pbr_input.world_normal)), 0.0, 1.0), 5.0);
    let daylight = lights.directional_lights[0].color.rgb * view.exposure;
    let sky_strength = clamp(dot(daylight, vec3<f32>(0.30, 0.55, 0.15)) / 8.0, 0.08, 1.0);
    let reflection = vec3<f32>(0.27, 0.38, 0.46) * sky_strength;
    out.color = vec4<f32>(mix(out.color.rgb, reflection, puddle * (0.12 + 0.48 * fresnel) * (1.0 - data.snow.x)), out.color.a);
    }
    // The farmhouse has no roof to shade it, so its corners and what the windows let in are laid on.
    let indoors = p.xz - ROOM;
    if all(indoors > vec2<f32>(-0.01)) && all(indoors < ROOM_SIZE + 0.01) {
        let sun = lights.directional_lights[0].color.rgb * view.exposure;
        let strength = clamp(dot(sun, vec3<f32>(0.30, 0.55, 0.15)) / 4.4, 0.0, 1.0);
        let near = nook(p, pbr_input.world_normal);
        let fall = window_fall(p, pbr_input.world_normal, strength);
        out.color = vec4<f32>(
            out.color.rgb * near + pbr_input.material.base_color.rgb * sun * fall * 0.62,
            out.color.a,
        );
    }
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
    // How much a level surface mirrors goes into the alpha, for `air.wesl`.
    @if(!LOW_GRAPHICS) {
        let level = smoothstep(0.92, 0.99, pbr_input.world_normal.y) * (1.0 - data.snow.x);
        let polish = smoothstep(0.45, 0.15, pbr_input.material.perceptual_roughness);
        out.color.a = 1.0 - 0.5 * level * max(puddle, polish);
    }
    return out;
}
