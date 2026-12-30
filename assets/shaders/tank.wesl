// A lit fish tank: the fish and where they swim, the weed, the bubbles, and the water with the
// light that falls through it. Unlit, since its own lamp hangs over it day and night.
import bevy_pbr::render::{
    mesh_functions::get_world_from_local,
    mesh_view_bindings::{globals, view},
    view_transformations::position_world_to_clip,
};

/// xyz: half the size of the water. w: 1 where motion is turned down.
@group(3) @binding(0) var<uniform> size: vec4<f32>;

// As `aquarium.rs`.
const FISH = 0;
const WEED = 1;
const BUBBLE = 2;
const WALL = 3;
const SAND = 4;
const WATER = 5;
const SURFACE = 6;

const DEEP = vec3<f32>(0.006, 0.085, 0.135);
const SHALLOW = vec3<f32>(0.050, 0.360, 0.400);
const GLEAM = vec3<f32>(0.62, 0.98, 0.94);

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) kind: vec2<f32>,
    @location(3) way: vec2<f32>,
    @location(5) color: vec4<f32>,
};

struct Seen {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    /// Where it is in the tank, from the middle.
    @location(1) at: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) color: vec3<f32>,
    @location(4) kind: vec2<f32>,
    /// From the middle of the tank, but turned as the world is.
    @location(5) aside: vec3<f32>,
};

fn clock() -> f32 {
    return globals.time * (1.0 - 0.8 * size.w);
}

/// Where a fish is at `t`: a wandering loop at its own depth.
fn swim(t: f32, seed: f32) -> vec3<f32> {
    let level = fract(seed * 7.31 + 0.13) * 1.15 - 0.55;
    return size.xyz * vec3<f32>(
        0.76 * sin(t),
        clamp(level + 0.16 * sin(t * 0.63 + seed * 31.0), -0.62, 0.70),
        0.50 * cos(t + 0.7 * sin(t * 0.41 + seed * 17.0)),
    );
}

@vertex
fn vertex(in: Vertex) -> Seen {
    let kind = i32(in.kind.x + 0.5);
    let seed = in.kind.y;
    let time = clock();
    var at = in.position;
    var normal = in.normal;
    if kind == FISH {
        let pace = mix(0.24, 0.46, fract(seed * 5.17));
        // Every other one goes round the other way.
        let round = select(-1.0, 1.0, fract(seed * 3.7) > 0.5);
        let t = (time * pace + seed * 40.0) * round;
        let here = swim(t, seed);
        var ahead = (swim(t + 0.06 * round, seed) - here) * vec3<f32>(1.0, 0.6, 1.0);
        ahead = normalize(ahead + vec3<f32>(0.00001, 0.0, 0.0));
        let side = normalize(cross(ahead, vec3<f32>(0.0, 1.0, 0.0)));
        let up = cross(side, ahead);
        // The beat runs down the body and is widest at the tail.
        let along = in.way.x;
        let beat = sin(time * mix(6.0, 9.0, seed) + seed * 50.0 - along * 4.2) * along * along * 0.022;
        at = here + ahead * in.position.x + up * in.position.y + side * (in.position.z + beat);
        normal = ahead * in.normal.x + up * in.normal.y + side * in.normal.z;
    } else if kind == WEED {
        let bend = in.way.x * in.way.x * size.y;
        at.x += bend * (0.16 * sin(time * 0.9 + seed * 20.0 + in.way.x * 2.4) + 0.06 * sin(time * 1.7 + seed * 9.0));
        at.z += bend * 0.10 * sin(time * 0.7 + seed * 31.0 + in.way.x * 2.0);
        at.y = min(at.y, size.y * 0.93);
    } else if kind == BUBBLE {
        let rise = fract(time * mix(0.16, 0.26, seed) + seed * 7.0);
        let wobble = sin(rise * 26.0 + seed * 40.0) * 0.012 * rise;
        at = in.position * mix(0.6, 1.2, rise)
            + vec3<f32>(in.way.x + wobble, mix(-0.94, 0.97, rise) * size.y, in.way.y + wobble * 0.6);
    } else if kind == SURFACE {
        at.y += 0.004 * (sin(at.x * 21.0 + time * 2.1) + sin(at.z * 27.0 - at.x * 9.0 + time * 1.6));
    }
    let model = get_world_from_local(in.instance_index);
    let world = (model * vec4<f32>(at, 1.0)).xyz;
    let aside = (model * vec4<f32>(at, 0.0)).xyz;
    return Seen(
        position_world_to_clip(world),
        world,
        at,
        normalize((model * vec4<f32>(normal, 0.0)).xyz),
        in.color.rgb,
        in.kind,
        aside,
    );
}

/// The net of light that ripples throw, 0 to 1.
fn net(at: vec2<f32>, t: f32) -> f32 {
    let p = at - 250.0;
    var i = p;
    var sum = 1.0;
    for (var n = 1; n < 5; n += 1) {
        let s = t * (1.0 - 3.5 / f32(n));
        i = p + vec2<f32>(cos(s - i.x) + sin(s + i.y), sin(s - i.y) + cos(s + i.x));
        sum += 200.0 / length(vec2<f32>(p.x / sin(i.x + s), p.y / cos(i.y + s)));
    }
    return clamp(pow(abs(1.17 - pow(sum / 5.0, 1.4)), 8.0), 0.0, 1.0);
}

/// Beams from the lamp, leaning and drifting.
fn beams(at: vec3<f32>, t: f32) -> f32 {
    let x = at.x * 9.0 + (size.y - at.y) * 2.6;
    let ray = sin(x + t * 0.31) * sin(x * 0.57 - t * 0.23) + 0.5 * sin(x * 1.9 + t * 0.47);
    return smoothstep(0.25, 1.1, ray) * smoothstep(-1.1, 0.9, at.y / size.y);
}

@fragment
fn fragment(in: Seen) -> @location(0) vec4<f32> {
    let kind = i32(in.kind.x + 0.5);
    let t = clock();
    let toward = normalize(view.world_position - in.world);
    let facing = dot(in.normal, toward);
    // Only the far walls and the near panes show, whichever way the tank is turned.
    if (kind == WALL || kind == WATER) && facing <= 0.0 {
        discard;
    }
    let up = in.at.y / size.y * 0.5 + 0.5;
    let light = net(in.at.xz * 12.0 + vec2<f32>(in.at.y * 2.0, 11.0), t * 0.55 + 23.0);
    if kind == WATER {
        // The near glass: a skim of water, beams in it, and what the pane reflects.
        let ray = beams(in.at, t);
        let edge = pow(1.0 - facing, 3.0);
        let lap = up * 2.0 * size.y - 2.0 * size.y + 0.006 + 0.003 * sin((in.at.x + in.at.z) * 24.0 + t * 1.8);
        let line = smoothstep(-0.010, -0.002, lap);
        let slope = fract((in.at.x + in.at.z) * 1.15 + in.at.y * 0.9 + 0.2);
        let streak = smoothstep(0.42, 0.44, slope) * (1.0 - smoothstep(0.56, 0.58, slope))
            + smoothstep(0.61, 0.62, slope) * (1.0 - smoothstep(0.65, 0.66, slope));
        let color = mix(mix(SHALLOW, GLEAM, ray * 0.55), GLEAM, max(line, streak * 0.5));
        let alpha = 0.16 + 0.15 * ray + 0.30 * edge + 0.45 * line + 0.07 * streak;
        return vec4<f32>(color, clamp(alpha, 0.0, 0.85));
    }
    if kind == SURFACE {
        let p = in.at.xz;
        let ripple = sin(p.x * 31.0 + t * 2.3 + 2.0 * sin(p.y * 17.0 + t)) * sin(p.y * 37.0 - t * 1.9);
        let shine = smoothstep(0.55, 0.95, ripple);
        let rim = max(abs(p.x) / size.x, abs(p.y) / size.z);
        let color = mix(SHALLOW * 1.25, GLEAM, max(max(light * 0.55, shine), smoothstep(0.93, 1.0, rim) * 0.6));
        return vec4<f32>(color, 0.42 + 0.3 * max(light, shine));
    }
    // The further back something is, the more of the water it takes on.
    let reach = length(size.xyz);
    let behind = clamp(0.5 - 0.5 * dot(in.aside, toward) / reach, 0.0, 1.0);
    let water = mix(DEEP, SHALLOW, up * up);
    var color: vec3<f32>;
    if kind == WALL {
        // Dim fronds a long way off, swaying.
        let across = in.at.x + in.at.z;
        let sway = 0.05 * sin(t * 0.6 + across * 6.0) * up;
        let frond = 0.5 + 0.5 * sin((across + sway) * 34.0 + 2.0 * sin(across * 13.0));
        let tall = 0.28 + 0.30 * sin(across * 7.0 + 1.0) * sin(across * 17.0);
        let far = smoothstep(0.35, 0.75, frond) * (1.0 - smoothstep(tall, tall + 0.10, up));
        color = mix(water, DEEP * 0.7, far * 0.65);
        color += SHALLOW * 0.55 * beams(in.at, t * 0.8 + 3.0) * up;
        return vec4<f32>(color, 1.0);
    }
    if kind == SAND {
        let fleck = fract(sin(dot(floor(in.at.xz * 240.0), vec2<f32>(127.1, 311.7))) * 43758.5453);
        color = vec3<f32>(0.60, 0.47, 0.26) * (0.72 + 0.3 * fleck);
        color += vec3<f32>(0.42, 0.52, 0.40) * light;
        return vec4<f32>(mix(color, water, 0.16 + 0.34 * behind), 1.0);
    }
    if kind == BUBBLE {
        let rim = pow(1.0 - abs(facing), 1.5);
        return vec4<f32>(mix(SHALLOW * 1.6, GLEAM * 1.3, max(rim, smoothstep(0.75, 0.95, in.normal.y))), 1.0);
    }
    // The lamp is above, and light comes back up off the sand.
    let normal = normalize(in.normal);
    let lit = 0.50 + 0.50 * max(normal.y, 0.0) + 0.16 * max(-normal.y, 0.0) + 0.22 * max(facing, 0.0);
    color = in.color * lit * (0.85 + 0.55 * light);
    if kind == FISH {
        // A wet gleam along the back.
        color += vec3<f32>(0.22, 0.30, 0.28) * smoothstep(0.80, 0.98, normalize(normal + toward * 0.6).y);
    }
    return vec4<f32>(mix(color, water, 0.05 + 0.42 * behind), 1.0);
}
