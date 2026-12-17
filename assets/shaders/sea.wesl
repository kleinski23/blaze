// The sand under the reef, and the dim shape of the boat on the surface overhead.
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::globals};
import package::shaders::ripple::{caustic, noise, swell};

struct Sea {
    /// x: 0 seabed, 1 the boat overhead. yz: where the diver is. w: the seabed's height.
    look: vec4<f32>,
};

@group(3) @binding(0) var<uniform> sea: Sea;

/// Ripples combed into the sand, as a height.
fn ripples(p: vec2<f32>) -> f32 {
    let bend = noise(p * 0.55) * 7.0 + noise(p * 1.7) * 1.5;
    let wave = sin(p.x * 3.4 + p.y * 6.2 + bend);
    return wave * 0.18 * smoothstep(0.25, 0.7, noise(p * 0.35 + 11.0)) + noise(p * 2.6) * 0.9 + noise(p * 7.0) * 0.25;
}

/// A scatter of pebbles: how far into one, and which.
fn pebble(p: vec2<f32>) -> vec2<f32> {
    let cell = floor(p);
    let kind = noise(cell * 7.31 + 3.1);
    let centre = cell + 0.5 + (vec2<f32>(noise(cell * 3.7), noise(cell * 5.9 + 2.0)) - 0.5) * 0.6;
    let size = select(0.0, 0.10 + kind * 0.25, kind > 0.56);
    return vec2<f32>(clamp(1.0 - length((p - centre) * vec2<f32>(1.0, 1.25)) / max(size, 0.001), 0.0, 1.0), kind);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let t = globals.time;
    let at = in.world_position.xyz;

    if sea.look.x > 0.5 {
        // A hull seen from below: dark, soft-edged and shivering with the swell.
        var p = in.uv.yx * 2.0 - 1.0;
        p += vec2<f32>(noise(in.uv * 9.0 + t * 0.9), noise(in.uv * 9.0 - t * 0.7 + 4.0)) * 0.07 - 0.035;
        let along = clamp(abs(p.x) / 0.82, 0.0, 1.0);
        let edge = abs(p.y) - 0.52 * (1.0 - pow(along, 2.6));
        let inside = smoothstep(0.16, -0.16, edge) * step(abs(p.x), 0.86);
        let halo = smoothstep(0.30, 0.02, abs(edge - 0.12)) * smoothstep(1.0, 0.75, abs(p.x));
        let light = halo * (0.35 + caustic(at.xz * 1.6, t * 1.5));
        let color = mix(vec3<f32>(0.25, 0.75, 0.80), vec3<f32>(0.002, 0.016, 0.035), inside);
        return vec4<f32>(color, max(inside * 0.82, light * 0.34));
    }

    let p = at.xz;
    let here = ripples(p);
    let slope = vec2<f32>(ripples(p + vec2<f32>(0.04, 0.0)), ripples(p + vec2<f32>(0.0, 0.04))) - here;
    let n = normalize(vec3<f32>(-slope.x, 0.45, -slope.y));
    let sun = normalize(vec3<f32>(0.20, 1.0, 0.50));
    let lit = 0.35 + 0.75 * pow(max(dot(n, sun), 0.0), 2.0);

    // Pale sand, darker where silt and weed have gathered.
    var color = mix(vec3<f32>(0.205, 0.225, 0.150), vec3<f32>(0.060, 0.120, 0.095), smoothstep(0.35, 0.72, noise(p * 0.45 + 3.0)));
    color *= 0.66 + 0.46 * noise(p * 23.0) + 0.30 * noise(p * 71.0);
    color *= 0.82 + 0.36 * noise(p * 6.0 + 31.0);
    // Shell grit.
    color += vec3<f32>(0.11, 0.10, 0.085) * smoothstep(0.80, 0.90, noise(p * 37.0 + 9.0));
    // Warped so the pebbles gather in drifts rather than rows.
    let stone = pebble(p * 4.6 + vec2<f32>(noise(p * 1.9), noise(p * 1.9 + 7.0)) * 2.4);
    let tone = mix(vec3<f32>(0.075, 0.095, 0.115), vec3<f32>(0.22, 0.16, 0.115), smoothstep(0.62, 0.85, stone.y));
    let drift = smoothstep(0.42, 0.70, noise(p * 0.8 + 21.0));
    color = mix(color, tone * (0.6 + 0.9 * stone.x), smoothstep(0.02, 0.30, stone.x) * drift * 0.8);
    color *= lit * 1.25;
    color += vec3<f32>(0.22, 0.48, 0.38) * caustic(p, t) * 0.20;
    color *= swell(p, t);
    // The diver's soft shadow shows how far off the bottom they are.
    let shadow = 1.0 - smoothstep(0.1, 0.75, length((p - sea.look.yz) * vec2<f32>(1.0, 1.5)));
    color *= 1.0 - 0.45 * shadow;
    // Light falls away into blue with distance from the diver.
    let far = smoothstep(4.5, 14.0, length(p - sea.look.yz));
    color = mix(color, vec3<f32>(0.006, 0.055, 0.100), far * 0.92);
    return vec4<f32>(color, 1.0);
}
