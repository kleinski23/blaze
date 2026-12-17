// Everything that lives on the reef: its painted colours, grain, wet light and caustics.
import bevy_pbr::render::{forward_io::VertexOutput, mesh_view_bindings::{globals, view}};
import package::shaders::ripple::{caustic, cells, noise3, swell};

struct Skin {
    tint: vec4<f32>,
    /// x: shine. y: its own glow. z: surface, 0 creature, 1 stone, 2 coral, 3 leaf. w: the seabed's height.
    look: vec4<f32>,
};

@group(3) @binding(0) var<uniform> skin: Skin;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let at = in.world_position.xyz;
    var base = skin.tint.rgb;
    @if(VERTEX_COLORS) {
        base *= in.color.rgb;
    }
    let toward = normalize(view.world_from_view[2].xyz);
    var n = normalize(in.world_normal);
    if dot(n, toward) < 0.0 {
        n = -n;
    }

    // What stays put is textured by where it stands; creatures carry their own markings.
    let kind = skin.look.z;
    var relief = 0.0;
    var depth = 0.0;
    if kind > 2.5 {
        // Leaves: blotches, fine veins and pinholes.
        let blotch = noise3(at * 13.0);
        let vein = 1.0 - abs(noise3(at * vec3<f32>(34.0, 9.0, 34.0)) * 2.0 - 1.0);
        relief = vein * 0.5 + noise3(at * 70.0) * 0.3;
        depth = 0.006;
        base *= 0.72 + 0.45 * blotch + 0.20 * pow(vein, 6.0);
        base *= 1.0 - 0.35 * smoothstep(0.78, 0.90, noise3(at * 41.0 + 7.0));
    } else if kind > 1.5 {
        // Coral: packed polyps, each a rimmed cup.
        let cup = cells(at * 34.0);
        let rim = smoothstep(0.30, 0.55, cup) * (1.0 - smoothstep(0.62, 0.85, cup));
        relief = rim + noise3(at * 90.0) * 0.25;
        depth = 0.010;
        base *= 0.66 + 0.55 * rim + 0.25 * smoothstep(0.55, 0.9, cup);
        base = mix(base, base * vec3<f32>(1.25, 1.12, 0.92), smoothstep(0.45, 0.75, noise3(at * 7.0)));
    } else if kind > 0.5 {
        // Stone: pitted and layered, crusted with lime, weed and rust-coloured growth.
        let pit = cells(at * 19.0);
        let rough = noise3(at * 8.0) * 0.6 + noise3(at * 23.0) * 0.3 + noise3(at * 61.0) * 0.18;
        relief = rough + smoothstep(0.1, 0.55, pit) * 0.5;
        depth = 0.028;
        base *= (0.55 + 0.85 * rough) * (0.62 + 0.38 * smoothstep(0.12, 0.45, pit));
        let lime = smoothstep(0.62, 0.70, noise3(at * 6.5 + 3.0));
        base = mix(base, vec3<f32>(0.23, 0.22, 0.17) * (0.6 + rough), lime * 0.55);
        let crust = smoothstep(0.60, 0.72, noise3(at * 5.0 + 11.0));
        base = mix(base, vec3<f32>(0.13, 0.045, 0.040) * (0.5 + rough), crust * 0.6);
        let weed = smoothstep(0.45, 0.70, noise3(at * 4.0 + 23.0)) * smoothstep(0.2, 0.8, n.y);
        base = mix(base, vec3<f32>(0.040, 0.085, 0.025) * (0.5 + 1.2 * noise3(at * 90.0)), weed * 0.8);
    }
    // Tip the normal along the slope of the relief, as far as this pixel can resolve it.
    let down = dpdx(at);
    let across = dpdy(at);
    let rise = vec2<f32>(dpdx(relief), dpdy(relief)) * depth;
    let r1 = cross(across, n);
    let r2 = cross(n, down);
    let det = dot(down, r1);
    n = normalize(abs(det) * n - sign(det) * (rise.x * r1 + rise.y * r2) + n * 1e-9);

    let sun = normalize(vec3<f32>(0.20, 1.0, 0.50));
    let wrap = dot(n, sun) * 0.5 + 0.5;
    let sky = mix(vec3<f32>(0.06, 0.13, 0.24), vec3<f32>(0.42, 0.70, 0.78), n.y * 0.5 + 0.5);
    var color = base * (sky * 0.75 + vec3<f32>(1.0, 1.05, 0.95) * wrap * wrap * 1.15);
    let up = max(n.y, 0.0);
    color += (base * 1.4 + 0.02) * caustic(at.xz + at.y * 0.35, globals.time) * up * 0.17;
    color *= swell(at.xz, globals.time);
    // Settle into the sand.
    let height = at.y - skin.look.w;
    color *= mix(1.0, 0.45 + 0.55 * smoothstep(0.0, 0.30, height), min(kind, 1.0));
    let rim = pow(1.0 - clamp(dot(n, toward), 0.0, 1.0), 3.0);
    color += vec3<f32>(0.05, 0.16, 0.19) * rim * 0.5;
    let glint = pow(max(dot(reflect(-sun, n), toward), 0.0), 40.0);
    color += vec3<f32>(0.55, 0.72, 0.78) * glint * skin.look.x;
    color += base * skin.look.y * (0.75 + 0.25 * sin(globals.time * 2.0 + at.x * 3.0));
    return vec4<f32>(color, skin.tint.a);
}
