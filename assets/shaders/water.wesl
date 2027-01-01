// Stylised coastal water. uv.x is the distance in metres out from the shoreline, below zero up
// the beach. uv.y is 1 on an open beach and 0 at the harbour's stone bank and the pond.
import package::shaders::heavens::sky_mirror;
import bevy_pbr::render::{
    mesh_view_bindings::{globals, lights, view},
    view_transformations::position_world_to_clip,
};

@group(3) @binding(0) var<uniform> boat: vec4<f32>;
/// x: swell height. y: rain. z: cloud.
@group(3) @binding(1) var<uniform> weather: vec4<f32>;
/// Heights of the ripple simulation around whoever is on the water.
@group(3) @binding(2) var ripple_map: texture_2d<f32>;
@group(3) @binding(3) var ripple_sampler: sampler;
/// xy: the map's corner in the world. z: its width, zero until there is a map.
@group(3) @binding(4) var<uniform> window: vec4<f32>;
/// Piles and rocks in the sea: xy where, z how wide. Matches `SURF` in `port.rs`.
// Posts and lamps share a binding: the browser allows only so many per shader.
struct Fixed {
    posts: array<vec4<f32>, 32>,
    lamps: array<vec4<f32>, 9>,
}
@group(3) @binding(5) var<uniform> fixed_things: Fixed;

struct Vertex {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(2) uv: vec2<f32>,
};

struct Water {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    @location(1) shore: f32,
    @location(2) lift: f32,
    /// The swell's slope, worked out per vertex so the sea is not summed again for every pixel.
    @location(3) slope: vec2<f32>,
    @location(4) sandy: f32,
};

/// One swell: peaked crests over broad troughs, with crest lines that bend.
fn rise(p: vec2<f32>, d: vec2<f32>, length: f32, speed: f32, height: f32, index: f32) -> f32 {
    let k = 6.28318 / length;
    let bend = 1.1 * sin(k * 0.31 * (d.x * p.y - d.y * p.x) + index * 1.7);
    let phase = k * (dot(d, p) - speed * globals.time) + bend;
    return height * 2.0 * (pow(0.5 + 0.5 * sin(phase), 1.7) - 0.4);
}

/// How high the sea stands at `p`, before the beach calms it. Matches `swell` in `shore.rs`.
fn sea(p: vec2<f32>) -> f32 {
    let t = globals.time;
    let group = 0.7 + 0.45 * sin(0.21 * p.x + 0.13 * p.y - 0.23 * t) * sin(-0.09 * p.x + 0.27 * p.y + 0.17 * t);
    let short = rise(p, vec2<f32>(-0.99, -0.12), 9.5, 1.70, 0.045, 0.0)
        + rise(p, vec2<f32>(-0.97, 0.24), 5.3, 1.30, 0.055, 1.0)
        + rise(p, vec2<f32>(-0.60, -0.80), 3.4, 1.10, 0.034, 2.0)
        + rise(p, vec2<f32>(-0.85, 0.53), 2.2, 0.95, 0.022, 3.0)
        + rise(p, vec2<f32>(0.20, 0.98), 1.6, 0.85, 0.014, 4.0);
    // Rolling higher offshore, calm in the harbour and the lee of the islands. The pond,
    // west of the world's middle, never gets the open sea.
    let offshore = smoothstep(6.0, 30.0, distance(p, vec2<f32>(13.10, -25.0))) * step(0.0, p.x);
    let roller = rise(p, vec2<f32>(-0.95, -0.31), 15.0, 2.6, 0.07, 5.0);
    let shelter = smoothstep(0.0, 4.0, off_island(p));
    return shelter * group * weather.x * (short * (1.0 + 0.5 * offshore) + roller * offshore);
}

@vertex
fn vertex(in: Vertex) -> Water {
    // The sea mesh is built in world space; its entity keeps an identity transform.
    var world = in.position;
    let open = smoothstep(0.15, 3.2, in.uv.x);
    let here = sea(world.xz);
    let slope = open * (vec2<f32>(sea(world.xz + vec2<f32>(0.08, 0.0)), sea(world.xz + vec2<f32>(0.0, 0.08))) - here) / 0.08;
    let lift = open * here;
    world.y += lift;
    // The water's edge breathes up and down the beach.
    world.y += (1.0 - smoothstep(0.0, 1.8, in.uv.x)) * (1.0 - in.uv.y) * 0.022 * sin(globals.time * 1.3 + world.z * 0.75);
    return Water(position_world_to_clip(world), world, in.uv.x, lift, slope, in.uv.y);
}

/// In whole numbers, so that neighbouring cells agree on a corner whatever the driver rounds.
fn hash(p: vec2<f32>) -> f32 {
    let q = bitcast<vec2<u32>>(vec2<i32>(floor(p * 16.0 + 0.5)));
    var n = (q.x * 0x8da6b343u) ^ (q.y * 0xd8163841u);
    n = (n ^ (n >> 13u)) * 0x5bd1e995u;
    n = n ^ (n >> 15u);
    return f32(n >> 8u) / 16777216.0;
}

fn noise(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(
        mix(hash(cell), hash(cell + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash(cell + vec2<f32>(0.0, 1.0)), hash(cell + vec2<f32>(1.0, 1.0)), u.x),
        u.y,
    );
}

/// The lacy net that foam breaks into.
fn lace(p: vec2<f32>) -> f32 {
    let warp = vec2<f32>(noise(p * 0.6), noise(p * 0.6 + 7.0)) * 1.8;
    let web = abs(noise(p + warp) - 0.5) + abs(noise(p * 2.1 - warp) - 0.5) * 0.5;
    return 1.0 - smoothstep(0.05, 0.22, web);
}

/// Slope of one travelling wind wave.
fn wave(p: vec2<f32>, angle: f32, length: f32, height: f32) -> vec2<f32> {
    let k = 6.28318 / length;
    let d = vec2<f32>(cos(angle), sin(angle));
    // Deep water carries long waves faster than short ones.
    let phase = dot(p, d) * k - globals.time * sqrt(9.8 * k) * 0.6;
    return d * cos(phase) * height * k;
}

fn ripple(p: vec2<f32>) -> f32 {
    if window.z <= 0.0 {
        return 0.0;
    }
    let uv = (p - window.xy) / window.z + 0.5 / 128.0;
    let edge = min(min(uv.x, uv.y), min(1.0 - uv.x, 1.0 - uv.y));
    let height = textureSampleLevel(ripple_map, ripple_sampler, uv, 0.0).r;
    return (height - 0.502) * 0.24 * smoothstep(0.0, 0.08, edge);
}

/// Broken arcs spreading where raindrops land. Never a whole circle: the ring is torn
/// into pieces by noise and wobbles out of round as it widens.
fn rings(p: vec2<f32>) -> f32 {
    let cell = floor(p);
    let seed = hash(cell);
    let age = fract(globals.time * 1.4 + seed * 7.0);
    let centre = vec2<f32>(hash(cell + 3.1), hash(cell + 9.7)) * 0.4 + 0.3;
    let q = fract(p) - centre;
    let turn = atan2(q.y, q.x);
    let wide = age * 0.22 + 0.014 * sin(turn * 3.0 + seed * 31.0 + globals.time * 2.5);
    let ring = 1.0 - smoothstep(0.0, 0.035, abs(length(q) - wide));
    let broken = smoothstep(0.32, 0.62, noise(q * 6.0 + vec2<f32>(seed * 21.0, globals.time * 0.3)));
    return ring * broken * (1.0 - age) * (1.0 - age) * step(seed, weather.y * 0.5);
}

/// Foam about the piles and rocks. Each wave slaps the weather face of a post, peels a
/// torn bow crest outward and drags a ragged wake downstream. The shapes are open arcs
/// broken into lace, never a ring around the post.
fn breakers(p: vec2<f32>) -> f32 {
    if p.x < 3.0 || p.x > 30.0 || p.y < -8.0 || p.y > 18.0 {
        return 0.0;
    }
    // The dominant swell runs this way; the bow wave piles up on the far side.
    let flow = normalize(vec2<f32>(-0.97, -0.24));
    let sideways = vec2<f32>(-flow.y, flow.x);
    let torn = lace(p * 4.5 + vec2<f32>(globals.time * 0.25, -globals.time * 0.15));
    var foam = 0.0;
    for (var i = 0; i < 32; i += 1) {
        let post = fixed_things.posts[i];
        if post.z == 0.0 {
            continue;
        }
        let rel = p - post.xy;
        let out = distance(p, post.xy) - post.z;
        if out > 1.35 {
            continue;
        }
        // One break every few seconds, each post at its own beat.
        let seed = post.x * 0.137 + post.y * 0.291;
        let phase = fract(globals.time * 0.3 + seed);
        let crash = smoothstep(0.0, 0.05, phase) * exp(-phase * 4.5);
        let along = dot(rel, flow);
        let across = dot(rel, sideways);
        // 1 straight into the incoming swell, -1 in the lee of the post.
        let facing = -along / max(length(rel), post.z);

        // The sheet that climbs and wraps the weather face of the post.
        let lap = 1.0 - smoothstep(0.04, 0.15 + 0.32 * crash + 0.12 * torn, out);
        let slap = lap * smoothstep(-0.15, 0.65, facing) * (0.42 + 0.34 * torn + 0.38 * crash);

        // The breaking crest: a bow wave ahead of the post that widens, moves off with
        // the wave and curls its arms downstream.
        let reach = post.z + 0.12 + 0.78 * phase;
        let curve = -reach + 0.9 * across * across / max(reach, 0.25);
        let thick = 0.045 + 0.12 * (1.0 - phase) + 0.07 * torn;
        let band = 1.0 - smoothstep(0.0, thick, abs(along - curve));
        let span = 1.0 - smoothstep(0.72 * reach, 1.25 * reach + 0.12, abs(across));
        let crest = band * span * (0.34 + 0.66 * torn) * pow(1.0 - phase, 1.4) * (0.6 + 0.7 * crash);

        // The wake: two lines opening downstream from the flanks, with churned froth
        // behind the post and a few flecks thrown off the crest.
        let run = max(along, 0.0);
        let arm = post.z * 0.9 + run * 0.42;
        let streak = 1.0 - smoothstep(0.0, 0.085 + 0.10 * torn, abs(abs(across) - arm));
        let trail = smoothstep(-0.05, 0.2, along) * (1.0 - smoothstep(0.55, 1.3, along));
        let wake = streak * trail * (0.22 + 0.72 * torn) * (0.4 + 0.6 * crash);
        let churn = (1.0 - smoothstep(0.06, 0.3 + 0.32 * crash, out)) * smoothstep(-0.05, 0.22, along)
            * (0.16 + 0.4 * torn) * crash;
        let speck = noise(p * 13.0 + vec2<f32>(seed * 31.0, -globals.time * 2.4));
        let spray = smoothstep(0.7, 0.9, speck) * smoothstep(-0.1, 0.45, facing)
            * (1.0 - smoothstep(0.1, 0.5 + 0.4 * crash, out)) * (0.3 + 0.9 * crash);
        foam = max(foam, max(max(slap, crest), max(max(wake, churn), spray * 0.7)));
    }
    return foam;
}

/// Metres off the nearest island's waterline. Matches `ISLANDS` and `off_shore` in `relief.rs`.
fn off_island(p: vec2<f32>) -> f32 {
    var isles = array<vec3<f32>, 3>(
        vec3<f32>(56.0, -40.0, 8.0),
        vec3<f32>(63.0, 0.0, 10.0),
        vec3<f32>(48.0, 35.0, 7.0),
    );
    var near = 99.0;
    for (var i = 0; i < 3; i += 1) {
        let out = p - isles[i].xy;
        if length(out) < isles[i].z + 9.0 {
            let angle = atan2(out.y, out.x);
            let island = f32(i);
            let ragged = 1.0 + 0.11 * sin(angle * 3.0 + island * 2.1) + 0.06 * sin(angle * 7.0 + island);
            near = min(near, length(out) - isles[i].z * 0.92 * ragged);
        }
    }
    return near;
}

/// The lanterns in the water: a warm pool about each, and its broken reflection drawn
/// toward the camera, both shaken by the surface.
fn lamplight(p: vec2<f32>, level: f32, slope: vec2<f32>, eye: vec3<f32>) -> vec3<f32> {
    let toward = normalize(eye.xz);
    let across = vec2<f32>(-toward.y, toward.x);
    var light = 0.0;
    for (var i = 0; i < 9; i += 1) {
        let lamp = fixed_things.lamps[i];
        let out = p - lamp.xz;
        if lamp.w > 0.0 && dot(out, out) < 36.0 {
            let pool = max(1.0 - length(out + slope * 0.6) / 3.4, 0.0);
            // Where a mirror would show the lantern.
            let image = out - eye.xz * ((lamp.y - level) / max(eye.y, 0.2)) + slope * 1.6;
            let along = dot(image, toward);
            let wide = dot(image, across);
            let streak = exp(-wide * wide * 9.0 - along * along * 0.42);
            // Broken into short bars that lie across it, as ripples do.
            let torn = smoothstep(0.42, 0.62, noise(vec2<f32>(along * 6.5 - globals.time * 0.9, wide * 1.4 + f32(i) * 9.0)));
            light += pool * pool * 0.10 + streak * (0.12 + 0.88 * torn) * 0.42;
        }
    }
    return vec3<f32>(1.0, 0.36, 0.05) * light;
}

/// How the day lights the sea, which is unlit: its warmth, and its strength in w.
fn daylight(warmth: f32) -> vec4<f32> {
    let day = lights.directional_lights[0].color.rgb * view.exposure;
    let tint = clamp(day / max(max(day.r, max(day.g, day.b)), 0.001), vec3<f32>(0.0), vec3<f32>(1.0));
    let strength = clamp(dot(day, vec3<f32>(0.30, 0.55, 0.15)) / 8.0, 0.32, 1.05);
    return vec4<f32>(mix(vec3<f32>(1.0), tint, warmth), strength);
}

/// Bright enough to come out of the film curve as white.
const FOAM: vec3<f32> = vec3<f32>(1.30, 1.62, 1.42);

/// Sets of waves a second, and how many follow one another in to shore.
const SETS: f32 = 0.075;
const TRAIN: i32 = 3;

/// A wave spent on the sand: a thin sheet slides up behind a lip of foam, drains back and
/// leaves the sand dark behind it. `up` is metres above the waterline.
fn run_up(p: vec2<f32>, up: f32, sandy: f32) -> vec4<f32> {
    let t = globals.time;
    // Each run begins as a line of surf arrives.
    let beat = t * SETS * f32(TRAIN) + 0.10 * sin(p.y * 0.35);
    let phase = fract(beat);
    let run = 0.55 + 1.35 * noise(vec2<f32>(p.y * 0.42, floor(beat) * 7.3));
    let last = 0.55 + 1.35 * noise(vec2<f32>(p.y * 0.42, floor(beat) * 7.3 - 7.3));
    let rush = smoothstep(0.0, 0.30, phase) * (1.0 - smoothstep(0.34, 1.0, phase));
    let frill = (noise(vec2<f32>(p.y * 2.3, floor(beat) * 3.0)) - 0.5) * 0.22 + (noise(p * 5.0) - 0.5) * 0.07;
    let edge = (0.10 + run * rush + frill * (0.3 + rush)) * sandy;
    let torn = lace(p * 3.4 + vec2<f32>(t * 0.05, 0.0));

    // Sand the last wave and this one have soaked, drying from the top.
    let crest = select((run + frill) * sandy, edge, phase < 0.32);
    let fresh = 1.0 - smoothstep(crest - 0.10, crest + 0.05, up + 0.35 * smoothstep(0.35, 1.0, phase));
    let old = (1.0 - smoothstep(last - 0.45, last - 0.05, up + 0.5 * phase)) * (1.0 - phase);
    let soaked = max(fresh, old) * sandy;
    let light = daylight(0.45);
    var color = vec3<f32>(0.215, 0.135, 0.070);
    var alpha = soaked * 0.50;

    if up < edge {
        let deep = clamp((edge - up) / 1.2, 0.0, 1.0);
        let film = mix(vec3<f32>(0.34, 0.50, 0.38), vec3<f32>(0.16, 0.50, 0.40), deep);
        color = mix(color, film, 0.55 + 0.45 * deep);
        alpha = max(alpha, 0.30 + 0.25 * deep);
        // The lip, and the lace it leaves as it drains.
        let lip = 1.0 - smoothstep(0.07, 0.20 + 0.16 * torn, edge - up);
        let drain = torn * (1.0 - smoothstep(0.2, 1.3, edge - up)) * (0.35 + 0.45 * rush);
        let foam = clamp(lip * (0.55 + 0.45 * rush) + drain, 0.0, 1.0);
        color = mix(color, FOAM, foam);
        alpha = mix(alpha, 0.97, foam);
    }
    return vec4<f32>(color * light.rgb * light.w, alpha);
}

@fragment
fn fragment(in: Water) -> @location(0) vec4<f32> {
    let t = globals.time;
    let p = in.world.xz;
    let d = in.shore;
    if d < 0.0 && in.sandy > 0.0 {
        let spent = run_up(p, -d, in.sandy);
        if spent.a < 0.01 {
            discard;
        }
        return spent;
    }
    let open = smoothstep(0.15, 3.2, d);
    let at_sea = step(0.0, p.x);

    // The swell, then wind waves riding on it, then whatever has disturbed the surface.
    let q = p + (vec2<f32>(noise(p * 0.55 + t * 0.07), noise(p * 0.55 - t * 0.06 + 7.3)) - 0.5) * 1.3;
    // Gusts drag patches of rough water across smoother sea.
    let gust = smoothstep(0.3, 0.75, noise(p * 0.2 + vec2<f32>(t * 0.09, t * 0.02)));
    var chop = wave(q, 2.95, 2.3, 0.020) + wave(q, 3.75, 1.45, 0.012) + wave(q, 2.35, 0.97, 0.006)
        + wave(q, 4.35, 0.66, 0.0028);
    chop *= (0.4 + 0.55 * gust) * weather.x;
    let touch = ripple(p);
    let stirred = vec2<f32>(ripple(p + vec2<f32>(0.125, 0.0)) - touch, ripple(p + vec2<f32>(0.0, 0.125)) - touch) / 0.125;
    let slope = in.slope * 1.5 + chop + stirred * 2.4;
    let normal = normalize(vec3<f32>(-slope.x, 1.0, -slope.y));

    let eye = normalize(view.world_from_view[2].xyz);
    @if(!LOW_GRAPHICS)
    let sun = normalize(lights.directional_lights[0].direction_to_light);
    @if(LOW_GRAPHICS)
    let sun = normalize(vec3<f32>(-0.55, 0.62, -0.56));
    // How far this face leans toward the eye: toward it we see into the sea, away we see sky.
    let lean = dot(normal.xz, normalize(eye.xz));

    // Pale over the sand, clear turquoise on the shelf, then deep blue.
    let reach = d + (noise(p * 0.35) - 0.5) * 1.6 * smoothstep(0.5, 3.0, d);
    var color = mix(vec3<f32>(0.32, 0.55, 0.36), vec3<f32>(0.045, 0.54, 0.42), smoothstep(0.0, 1.8, reach));
    color = mix(color, vec3<f32>(0.004, 0.320, 0.335), smoothstep(1.8, 6.0, reach));
    color = mix(color, vec3<f32>(0.002, 0.135, 0.255), smoothstep(5.0, 17.0, reach));
    // The pond is fresh water, green and still.
    let depth = 1.0 - exp(-max(d, 0.0) * 0.20);
    let fresh = mix(vec3<f32>(0.090, 0.420, 0.335), vec3<f32>(0.012, 0.215, 0.245), smoothstep(0.0, 0.60, depth));
    color = mix(fresh, color, at_sea);
    // Pale sand shelves ring the islands.
    let isle = off_island(p);
    color = mix(color, vec3<f32>(0.055, 0.330, 0.270), 1.0 - smoothstep(0.0, 4.5, isle));
    // Seagrass beds and stones seen through the shallows, wavering with the surface.
    let clear = smoothstep(0.35, 1.0, d) * (1.0 - smoothstep(2.6, 7.5, d));
    if clear > 0.0 {
        let below = p + normal.xz * 1.6;
        let bed = noise(below * 0.85) * 0.65 + noise(below * 2.7) * 0.35;
        color = mix(color, vec3<f32>(0.006, 0.070, 0.045), smoothstep(0.50, 0.76, bed) * clear * 0.55);
        let stone = noise(below * 2.2 + 11.0);
        color += vec3<f32>(0.018, 0.032, 0.022) * smoothstep(0.66, 0.92, stone) * clear;
    }
    color *= 1.0 - 0.10 * smoothstep(-0.05, 0.4, lean);
    // The long swell reads by its light crests and darker troughs.
    color *= 1.0 + clamp(in.lift * 2.2, -0.12, 0.22);

    let sky = mix(vec3<f32>(0.27, 0.45, 0.55), vec3<f32>(0.07, 0.19, 0.38), smoothstep(-0.05, 0.25, -lean));
    @if(LOW_GRAPHICS) {
    // Schlick Fresnel strengthens sky reflection at grazing angles.
    let fresnel = 0.02 + 0.98 * pow(1.0 - clamp(dot(normal, eye), 0.0, 1.0), 5.0);
    color = mix(color, sky, (0.10 + 0.40 * fresnel) * smoothstep(0.1, 1.6, d));
    }
    // Light shines through the thin tops of the waves.
    color += vec3<f32>(0.010, 0.140, 0.115) * smoothstep(0.0, 0.14, in.lift + touch) * (0.8 + lean);

    // Sun on the water: long broken glints where the slopes line up, none under cloud.
    let shine = max(dot(normal, normalize(sun + eye)), 0.0);
    color += vec3<f32>(0.80, 0.88, 0.85) * pow(shine, 600.0) * 0.07 * gust * (1.0 - weather.z);
    // Overcast flattens the sea to slate.
    color = mix(color, vec3<f32>(dot(color, vec3<f32>(0.30, 0.55, 0.15))) * vec3<f32>(0.85, 1.0, 1.15), weather.z * 0.5);

    // Points of sun winking out on the roughened water.
    let grain = p * 3.4;
    let wink = hash(floor(grain));
    if wink > 0.992 {
        let dot_ = 1.0 - smoothstep(0.04, 0.16, distance(fract(grain), vec2<f32>(0.5)));
        let pulse = pow(max(sin(t * 2.1 + wink * 260.0), 0.0), 8.0);
        color += vec3<f32>(0.40, 0.42, 0.38) * dot_ * pulse * gust * smoothstep(1.2, 3.0, d) * (1.0 - weather.z);
    }

    // Light gathers in a net on the sandy shelf.
    if d < 6.0 {
        let web = abs(noise(q * 1.9 + t * 0.30) - noise(q * 1.9 - t * 0.24 + 4.0));
        color += vec3<f32>(0.14, 0.20, 0.13) * (1.0 - smoothstep(0.0, 0.09, web)) * smoothstep(0.1, 0.8, d)
            * (1.0 - smoothstep(1.5, 6.0, d)) * (1.0 - 0.7 * weather.z);
    }
    if weather.y > 0.0 {
        color += vec3<f32>(0.10, 0.15, 0.20) * (rings(p * 2.8) + rings(p * 4.3 + 11.0));
    }

    // Foam: a ragged edge and lines rolling up the beach, both torn into lace.
    let speed = length(boat.zw);
    let lap = length((p - boat.xy) * vec2<f32>(1.0, 0.8));
    let ring = (1.0 - smoothstep(0.04, 0.3, abs(lap - 0.72))) * smoothstep(0.1, 2.0, speed);
    let surge = 0.09 * sin(globals.time * 1.7 - isle * 6.0);
    let around = 1.0 - smoothstep(0.02, 0.5, abs(isle) + surge);
    // The wake is whatever the simulation has stirred up.
    let stir = smoothstep(0.008, 0.035, abs(touch));
    var foam = 0.0;
    if d < 8.5 || stir + ring + around > 0.0 {
        let torn = lace(p * 3.2 + vec2<f32>(t * 0.12, -t * 0.08));
        let ragged = noise(vec2<f32>(p.y * 2.6, t * 0.45)) * 0.16;
        // The stones of the harbour bank stand this far out into it.
        let off = d - 0.30 * (1.0 - in.sandy);
        let wash = 0.16 + ragged * 1.5 + 0.06 * sin(t * 1.3 + p.y * 0.75);
        // On sand the edge is the wash's own.
        let hard = 1.0 - 0.75 * in.sandy;
        let edge = (1.0 - smoothstep(wash * 0.35, wash + 0.05, off)) * (0.55 + 0.45 * torn) * hard;
        let fizz = (1.0 - smoothstep(wash, wash + 0.42, off)) * torn * (1.0 - 0.3 * in.sandy);
        // Sets of scalloped lines run in, each dragging lace behind it.
        var surf = 0.0;
        if at_sea > 0.0 && d < 8.5 {
            let bends = (noise(vec2<f32>(p.y * 0.32, 5.0)) - 0.5) * 2.6 + (noise(vec2<f32>(p.y * 1.1, 9.0)) - 0.5) * 0.5;
            for (var i = 0; i < TRAIN; i += 1) {
                let beat = t * SETS + f32(i) / f32(TRAIN);
                let phase = fract(beat);
                let gap = smoothstep(0.22, 0.45, noise(vec2<f32>(p.y * 0.16 + floor(beat) * 5.3 + f32(i) * 11.0, 2.0)));
                let line = off - mix(7.0, 0.0, phase) - bends * (1.0 - 0.85 * phase);
                let crest = 1.0 - smoothstep(0.05, 0.10 + 0.22 * phase, abs(line));
                let trail = smoothstep(0.0, 0.1, line) * (1.0 - smoothstep(0.2, 0.6 + 1.5 * phase, line)) * torn * 0.55;
                surf = max(surf, (crest * (0.7 + 0.3 * torn) + trail) * gap * smoothstep(0.0, 0.3, phase)
                    * (1.0 - smoothstep(0.96, 1.0, phase)));
            }
        }
        foam = edge + fizz * 0.7 + surf + stir * (0.15 + 0.30 * torn) + ring * torn * 0.5 + around * (0.25 + 0.75 * torn);
    }
    // In a wind the steep tops of the tall sets break and leave streaks behind them.
    let steep = smoothstep(0.16, 0.32, in.lift) * smoothstep(1.15, 1.5, weather.x);
    if steep > 0.0 {
        foam += open * steep * lace(p * vec2<f32>(3.6, 1.7) - vec2<f32>(t * 0.9, 0.0)) * 0.7;
    }
    foam = clamp(foam + breakers(p), 0.0, 1.0);
    color = mix(color, FOAM, foam);

    // Fully opaque offshore: the ground ends a few metres out, and any show-through draws its edge.
    let alpha = max(mix(mix(mix(0.45, 0.50, in.sandy), 0.97, smoothstep(0.0, 1.9, d)), 1.0, smoothstep(1.6, mix(4.5, 2.4, at_sea), d)), foam * 0.95);
    // The sea is unlit, so it takes its colour of day from the sun.
    let day = lights.directional_lights[0].color.rgb * view.exposure;
    // Shallows take the hour's warmth from the sand under them.
    let sun_on = daylight(mix(0.14, 0.14 + 0.34 * (1.0 - smoothstep(1.0, 9.0, d)), at_sea));
    let strength = sun_on.w;
    // Water keeps its own hue: the hour only warms or cools it.
    // Lantern light comes up as the day goes.
    let dusk = 1.0 - smoothstep(0.34, 0.75, strength);
    var lit = color * sun_on.rgb * strength;
    // The painted sky, and the sun's own glint, mirrored as strongly as real water would.
    @if(!LOW_GRAPHICS) {
        let to = normalize(view.world_position - in.world);
        let facet = normalize(vec3<f32>(-slope.x * 1.3, 1.0, -slope.y * 1.3));
        // The sky lies in broad, calm sheets: mirrored by every ripple it breaks into dark smears.
        let calm = normalize(vec3<f32>(-slope.x * 0.45, 1.0, -slope.y * 0.45));
        let bare = (1.0 - foam) * smoothstep(0.05, 1.2, d);
        let bounce = 0.02 + 0.98 * pow(1.0 - max(dot(calm, to), 0.0), 5.0);
        // The film curve leans blue toward violet, and this sea is teal.
        lit *= mix(vec3<f32>(1.0), mix(vec3<f32>(0.55, 1.18, 0.98), vec3<f32>(0.62, 1.20, 1.04), at_sea), bare);
        lit = mix(lit, sky_mirror(reflect(-to, calm), 0.30) * vec3<f32>(0.66, 0.98, 0.94), clamp(bounce * mix(1.5, 0.9, at_sea) + mix(0.08, 0.02, at_sea), 0.0, 1.0) * bare);
        let half_way = max(dot(facet, normalize(sun + to)), 0.0);
        lit += day * (pow(half_way, 900.0) * 1.6 + pow(half_way, 120.0) * 0.035) * bare * (1.0 - weather.z);
    }
    // After the teal above, which would turn it khaki.
    if dusk > 0.0 {
        lit += lamplight(p, in.world.y, slope, eye) * dusk * (1.0 - foam * 0.5);
    }
    return vec4<f32>(lit, alpha);
}
