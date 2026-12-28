// Stylised coastal water. uv.x is the distance in metres out from the shoreline.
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
    world.y += (1.0 - smoothstep(0.0, 1.8, in.uv.x)) * 0.022 * sin(globals.time * 1.3 + world.z * 0.75);
    return Water(position_world_to_clip(world), world, in.uv.x, lift, slope);
}

fn hash(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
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
    if p.x < 3.0 || p.x > 22.0 || p.y < -8.0 || p.y > 18.0 {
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

@fragment
fn fragment(in: Water) -> @location(0) vec4<f32> {
    let t = globals.time;
    let p = in.world.xz;
    let d = in.shore;
    let open = smoothstep(0.15, 3.2, d);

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

    // Turquoise over the sand, easing through a wide shelf into deep blue-green.
    let depth = 1.0 - exp(-max(d, 0.0) * 0.20);
    var color = mix(vec3<f32>(0.090, 0.420, 0.335), vec3<f32>(0.012, 0.215, 0.245), smoothstep(0.0, 0.60, depth));
    color = mix(color, vec3<f32>(0.004, 0.092, 0.150), smoothstep(0.50, 1.0, depth));
    color *= 0.96 + 0.08 * noise(p * 0.16 - vec2<f32>(t * 0.03, 0.0));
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
    // Cloud shadows cross the open water.
    let shade = noise(p * 0.085 - vec2<f32>(t * 0.055, t * 0.018)) * 0.7 + noise(p * 0.23 - vec2<f32>(t * 0.11, 0.0)) * 0.3;
    color *= 1.0 - 0.10 * smoothstep(0.48, 0.72, shade) * smoothstep(0.8, 3.0, d);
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
    // Soft strokes of light along the crests, drifting in to shore in loose patches.
    let stroke = noise(vec2<f32>(q.x * 5.2 + q.y * 0.8 + t * 0.9, q.y * 1.25)) * 0.8 + noise(q * 9.0) * 0.2;
    let patchy = smoothstep(0.30, 0.65, noise(p * 0.3 + vec2<f32>(t * 0.05, -t * 0.03)));
    color += vec3<f32>(0.045, 0.130, 0.135) * smoothstep(0.66, 0.80, stroke) * patchy * smoothstep(0.9, 2.8, d);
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

    // Light ripples on the sandy shallows.
    if d < 1.7 {
        let web = abs(noise(q * 3.1 + t * 0.35) - noise(q * 3.1 - t * 0.28 + 4.0));
        color += vec3<f32>(0.10, 0.17, 0.12) * (1.0 - smoothstep(0.0, 0.10, web)) * (1.0 - smoothstep(0.1, 1.7, d));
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
    if d < 3.4 || stir + ring + around > 0.0 {
        let torn = lace(p * 3.2 + vec2<f32>(t * 0.12, -t * 0.08));
        let ragged = noise(vec2<f32>(p.y * 2.6, t * 0.45)) * 0.16;
        // The stones of the bank stand this far out into it.
        let off = d - 0.30;
        let wash = 0.10 + ragged * 1.5 + 0.06 * sin(t * 1.3 + p.y * 0.75);
        let edge = (1.0 - smoothstep(wash * 0.35, wash + 0.05, off)) * (0.55 + 0.45 * torn);
        let fizz = (1.0 - smoothstep(wash, wash + 0.42, off)) * torn;
        // One line after another runs in, breaks up and is gone.
        let beat = t * 0.11 + noise(vec2<f32>(p.y * 0.21, 3.0)) * 1.4;
        let phase = fract(beat);
        let line = off - mix(2.7, 0.15, phase) - (noise(vec2<f32>(p.y * 0.8, floor(beat) * 7.0)) - 0.5) * 0.7;
        let surf = (1.0 - smoothstep(0.03, 0.12 + 0.12 * phase, abs(line))) * smoothstep(0.0, 0.35, phase)
            * (1.0 - smoothstep(0.85, 1.0, phase)) * smoothstep(0.35, 0.6, noise(vec2<f32>(p.y * 0.55 + floor(beat) * 3.0, 11.0)))
            * (0.45 + 0.55 * torn);
        foam = edge + fizz * 0.7 + surf * 0.8 + stir * (0.15 + 0.30 * torn) + ring * torn * 0.5 + around * (0.25 + 0.75 * torn);
    }
    // In a wind the steep tops of the tall sets break and leave streaks behind them.
    let steep = smoothstep(0.16, 0.32, in.lift) * smoothstep(1.15, 1.5, weather.x);
    if steep > 0.0 {
        foam += open * steep * lace(p * vec2<f32>(3.6, 1.7) - vec2<f32>(t * 0.9, 0.0)) * 0.7;
    }
    foam = clamp(foam + breakers(p), 0.0, 1.0);
    color = mix(color, vec3<f32>(0.68, 0.80, 0.80), foam);

    // Fully opaque offshore: the ground ends a few metres out, and any show-through draws its edge.
    let alpha = max(mix(mix(0.45, 0.97, smoothstep(0.0, 1.9, d)), 1.0, smoothstep(2.0, 4.5, d)), foam * 0.95);
    // The sea is unlit, so it takes its colour of day from the sun.
    let day = lights.directional_lights[0].color.rgb * view.exposure;
    let tint = clamp(day / max(max(day.r, max(day.g, day.b)), 0.001), vec3<f32>(0.0), vec3<f32>(1.0));
    let strength = clamp(dot(day, vec3<f32>(0.30, 0.55, 0.15)) / 8.0, 0.32, 1.05);
    // Water keeps its own hue: the hour only warms or cools it.
    // Lantern light comes up as the day goes.
    let dusk = 1.0 - smoothstep(0.34, 0.75, strength);
    var lit = color * mix(vec3<f32>(1.0), tint, 0.14) * strength;
    // The painted sky, and the sun's own glint, mirrored as strongly as real water would.
    @if(!LOW_GRAPHICS) {
        let to = normalize(view.world_position - in.world);
        let facet = normalize(vec3<f32>(-slope.x * 1.3, 1.0, -slope.y * 1.3));
        // The sky lies in broad, calm sheets: mirrored by every ripple it breaks into dark smears.
        let calm = normalize(vec3<f32>(-slope.x * 0.45, 1.0, -slope.y * 0.45));
        let bare = (1.0 - foam) * smoothstep(0.05, 1.2, d);
        let bounce = 0.02 + 0.98 * pow(1.0 - max(dot(calm, to), 0.0), 5.0);
        // The film curve leans blue toward violet, and this sea is teal.
        lit *= mix(vec3<f32>(1.0), vec3<f32>(0.55, 1.18, 0.98), bare);
        lit = mix(lit, sky_mirror(reflect(-to, calm), 0.30) * vec3<f32>(0.66, 0.98, 0.94), clamp(bounce * 1.5 + 0.08, 0.0, 1.0) * bare);
        let half_way = max(dot(facet, normalize(sun + to)), 0.0);
        lit += day * (pow(half_way, 900.0) * 1.6 + pow(half_way, 120.0) * 0.035) * bare * (1.0 - weather.z);
    }
    // After the teal above, which would turn it khaki.
    if dusk > 0.0 {
        lit += lamplight(p, in.world.y, slope, eye) * dusk * (1.0 - foam * 0.5);
    }
    return vec4<f32>(lit, alpha);
}
