// Shade where things meet, thin shadows at their feet, reflections in standing water and the air
// between here and the distance, all from the depth of the finished scene. See `optics.rs`.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::view::View;
import package::shaders::optics::{Optics, place};
import package::shaders::ripple::noise;

@group(0) @binding(0) var<uniform> view: View;
@group(0) @binding(1) var<uniform> optics: Optics;
@group(0) @binding(2) var depth: texture_2d<f32>;
@group(0) @binding(3) var scene: texture_2d<f32>;
@group(0) @binding(4) var scene_sampler: sampler;

const TURN: f32 = 2.399963;
const TAPS: i32 = 9;
/// How far shade reaches from whatever casts it, in metres.
const REACH: f32 = 0.75;
const STRIDES: i32 = 9;
const FOOT: f32 = 0.42;

fn depth_at(uv: vec2<f32>) -> f32 {
    let size = vec2<f32>(textureDimensions(depth));
    return textureLoad(depth, vec2<i32>(clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999)) * size), 0).x;
}

/// Where the solid scene lies there, water or none.
fn solid(uv: vec2<f32>) -> vec3<f32> {
    // Past the picture's edge there is no depth, so the edge itself answers.
    let at = clamp(uv, vec2<f32>(0.0), vec2<f32>(0.9999));
    return place(at, depth_at(at), view.world_from_clip, view.world_position, -1.0e5);
}

fn seen(p: vec3<f32>) -> vec3<f32> {
    let clip = view.clip_from_world * vec4<f32>(p, 1.0);
    return vec3<f32>(clip.xy / clip.w * vec2<f32>(0.5, -0.5) + 0.5, clip.w);
}

/// How far off along the view a depth lies.
fn off(d: f32) -> f32 {
    return view.clip_from_view[3][2] / max(d, 0.00001);
}

fn dither(pixel: vec2<f32>) -> f32 {
    let slid = pixel + 5.588238 * optics.look.w;
    return fract(52.9829189 * fract(dot(slid, vec2<f32>(0.06711056, 0.00583715))));
}

/// The way the surface faces, from whichever neighbours lie on it.
fn facing(uv: vec2<f32>, p: vec3<f32>, texel: vec2<f32>) -> vec3<f32> {
    let right = solid(uv + vec2<f32>(texel.x, 0.0)) - p;
    let left = p - solid(uv - vec2<f32>(texel.x, 0.0));
    let down = solid(uv + vec2<f32>(0.0, texel.y)) - p;
    let up = p - solid(uv - vec2<f32>(0.0, texel.y));
    // At the edge of the picture only the neighbour inside it counts.
    let across = select(left, right, uv.x < texel.x || (uv.x + texel.x < 1.0 && dot(right, right) < dot(left, left)));
    let along = select(up, down, uv.y < texel.y || (uv.y + texel.y < 1.0 && dot(down, down) < dot(up, up)));
    let n = cross(along, across);
    return n / max(length(n), 0.0000001);
}

fn occlusion(uv: vec2<f32>, p: vec3<f32>, n: vec3<f32>, away: f32, grain: f32) -> f32 {
    let tall = REACH * view.clip_from_view[1][1] * 0.5 / away;
    let wide = tall * view.clip_from_view[0][0] / view.clip_from_view[1][1];
    var shade = 0.0;
    for (var i = 0; i < TAPS; i += 1) {
        let out = sqrt((f32(i) + 0.35 + 0.5 * grain) / f32(TAPS));
        let turn = (f32(i) + grain * 2.6) * TURN;
        let v = solid(uv + vec2<f32>(cos(turn) * wide, sin(turn) * tall) * out) - p;
        let far = dot(v, v);
        let near = max(1.0 - far / (REACH * REACH), 0.0);
        shade += near * max(dot(v, n) - 0.02 - 0.0006 * away, 0.0) / sqrt(far + 0.0008);
    }
    return clamp(1.0 - shade * 2.1 / f32(TAPS), 0.0, 1.0);
}

/// Whether something small stands between here and the sun, too close for the shadow map.
fn underfoot(p: vec3<f32>, n: vec3<f32>, grain: f32) -> f32 {
    let toward = optics.sun.xyz;
    if dot(n, toward) < 0.05 {
        return 0.0;
    }
    let start = p + n * 0.018;
    var hidden = 0.0;
    for (var i = 0; i < STRIDES; i += 1) {
        let t = (f32(i) + grain) / f32(STRIDES);
        let at = seen(start + toward * FOOT * t * t);
        let behind = at.z - off(depth_at(at.xy));
        if behind > 0.012 && behind < 0.30 {
            hidden = max(hidden, 1.0 - t * t);
        }
    }
    return hidden;
}

/// What a level sheet of water at `p` mirrors: rgb, and whether anything was there to mirror.
fn mirrored(p: vec3<f32>, way: vec3<f32>, grain: f32) -> vec4<f32> {
    var reach = 0.10 + 0.12 * grain;
    var last = 0.0;
    for (var i = 0; i < 22; i += 1) {
        let at = seen(p + way * reach);
        if any(at.xy < vec2<f32>(0.0)) || any(at.xy > vec2<f32>(1.0)) {
            break;
        }
        let behind = at.z - off(depth_at(at.xy));
        if behind > 0.0 && behind < (reach - last) * 1.6 + 0.10 {
            // Close in on where the ray went under.
            var low = last;
            var high = reach;
            for (var k = 0; k < 4; k += 1) {
                let middle = (low + high) * 0.5;
                let there = seen(p + way * middle);
                if there.z > off(depth_at(there.xy)) {
                    high = middle;
                } else {
                    low = middle;
                }
            }
            let hit = seen(p + way * high).xy;
            let point = solid(hit);
            // The bed under the water is not above it.
            if point.y < p.y + 0.03 {
                return vec4<f32>(0.0);
            }
            let rim = min(min(hit.x, hit.y), min(1.0 - hit.x, 1.0 - hit.y));
            return vec4<f32>(textureSampleLevel(scene, scene_sampler, hit, 0.0).rgb, smoothstep(0.0, 0.08, rim));
        }
        last = reach;
        reach = reach * 1.24 + 0.05;
    }
    return vec4<f32>(0.0);
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let source = textureSampleLevel(scene, scene_sampler, in.uv, 0.0);
    var color = source.rgb;
    let texel = 1.0 / vec2<f32>(textureDimensions(depth));
    let d = depth_at(in.uv);
    let grain = dither(in.position.xy);
    let eye = view.world_position;
    // Alpha notes what the surface is: 1 for most, less the more it mirrors, 0 for open water, and
    // 2 for a painted sky, which has its own air.
    if source.a > 1.5 {
        return vec4<f32>(color, 1.0);
    }
    let mirror = clamp(1.0 - source.a, 0.0, 1.0);
    let under = solid(in.uv);
    let watery = d <= 0.0 || mirror > 0.6;
    let sea = select(-1.0e5, optics.look.x, watery);
    let p = place(in.uv, d, view.world_from_clip, eye, sea);

    if !watery {
        let away = off(d);
        let n = facing(in.uv, under, texel);
        let open = occlusion(in.uv, under, n, away, grain);
        let foot = underfoot(under, n, grain);
        // Flames and lamps light their own corners.
        let lit = 1.0 - smoothstep(0.9, 2.2, max(color.r, max(color.g, color.b)));
        // Shade in a corner keeps some of the colour around it.
        let tint = normalize(color + 0.02) * 1.732;
        let deep = pow(vec3<f32>(open), mix(vec3<f32>(1.45), vec3<f32>(1.05), clamp(tint - 0.5, vec3<f32>(0.0), vec3<f32>(1.0))));
        color *= mix(vec3<f32>(1.0), deep, lit);
        color *= mix(vec3<f32>(1.0), vec3<f32>(0.50, 0.56, 0.68), foot * lit * min(optics.sun.w, 1.0));
    }

    if mirror > 0.02 {
        let to = normalize(p - eye);
        // Small waves break the reflection up, less so in a puddle.
        let stir = (vec2<f32>(noise(p.xz * 2.3 + optics.look.y * 0.8), noise(p.xz * 2.3 + 9.0 - optics.look.y * 0.8)) - 0.5)
            * select(0.03, 0.10, watery);
        let n = normalize(vec3<f32>(stir.x, 1.0, stir.y));
        let found = mirrored(p, reflect(to, n), grain);
        let fresnel = 0.04 + 0.96 * pow(1.0 - max(dot(-to, n), 0.0), 5.0);
        color = mix(color, found.rgb, found.a * mirror * clamp(0.30 + 1.2 * fresnel, 0.0, 0.85));
    }

    // The air: thin overhead, thicker low down, and brighter toward the sun.
    let way = p - eye;
    let far = length(way);
    let past = max(far - optics.glow.w, 0.0);
    let low = exp(-max(p.y, 0.0) * 0.16);
    let thick = 1.0 - exp(-past * optics.air.w * (0.45 + 0.55 * low));
    let mist = optics.look.z * low * smoothstep(0.7, 1.6, far / optics.glow.w);
    let toward = pow(max(dot(way / max(far, 0.001), optics.sun.xyz), 0.0), 3.0);
    let haze = mix(optics.air.rgb, optics.glow.rgb, 0.08 + 0.72 * toward);
    color = mix(color, haze, clamp(thick * 0.85 + mist * 0.3, 0.0, 0.85));
    return vec4<f32>(color, 1.0);
}
