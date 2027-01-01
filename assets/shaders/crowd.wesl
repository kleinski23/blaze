// Everybody who watches the football: flat pictures that turn to the camera, and change to others
// when their side scores, misses or saves one. Some wave a flag. See `crowd.rs`.
import bevy_pbr::render::{
    forward_io::{Vertex, VertexOutput, FragmentOutput},
    mesh_view_bindings::{view, globals},
    view_transformations::position_world_to_clip,
};

/// How much brighter they are shown than they were saved.
const GAIN: f32 = 1.45;

struct Moods {
    /// How glad, aghast and full of applause those for Blaze are, and those for the visitors, from none
    /// to one.
    sides: array<vec4<f32>, 2>,
    /// x: 1 where they may move. y: how far over the next picture lies.
    all: vec4<f32>,
    /// What the flags and scarves of the visitors are dyed in.
    visitors: vec4<f32>,
}

@group(3) @binding(0) var<uniform> moods: Moods;
@group(3) @binding(1) var sheet: texture_2d<f32>;
@group(3) @binding(2) var sheet_sampler: sampler;

/// Where they stand is in the position. The normal holds how far this corner is from there, to
/// the right and up, and the colour their own number, whether they are for the visitors and whether this
/// is their flag.
@vertex
fn vertex(in: Vertex) -> VertexOutput {
    let own = in.color.x;
    let moves = moods.all.x;
    let time = globals.time;
    let mood = select(moods.sides[0], moods.sides[1], in.color.y > 0.5);
    // Not all at once, and one thing at a time.
    let late = own * 0.6 + 0.05;
    let glad = step(late, mood.x);
    let aghast = step(late, mood.y) * (1.0 - glad);
    let claps = step(late, mood.z) * (1.0 - glad) * (1.0 - aghast);

    let toward = normalize(view.world_position.xz - in.position.xz + vec2<f32>(0.0, 0.0001));
    let right = vec3<f32>(toward.y, 0.0, -toward.x);
    let hop = abs(sin(time * (6.0 + own * 2.0) + own * 19.0)) * 0.16 * glad * moves;
    var world = in.position;
    var uv = in.uv;
    if in.color.z > 0.5 {
        // Slowly to and fro at rest, and far over from side to side for a goal.
        let along = max(in.uv.x, 0.0);
        let lift = mix(0.0, 0.28, smoothstep(late, late + 0.3, mood.x));
        let wide = mix(0.10, 0.55, smoothstep(late, late + 0.3, mood.x));
        let lean = 0.12 - sin(time * mix(1.1, 1.3, own) + own * 23.0) * 0.10 * moves
            - sin(time * 4.4 + own * 23.0) * (wide - 0.10) * moves;
        let wave = sin(time * 5.0 * moves - along * 5.5 + own * 11.0) * 0.055 * along;
        let flat = vec2<f32>(in.normal.x + 0.24, in.normal.y + wave - along * along * 0.07);
        let turned = vec2<f32>(
            flat.x * cos(lean) + flat.y * sin(lean),
            flat.y * cos(lean) - flat.x * sin(lean),
        );
        world += right * turned.x;
        world.y += turned.y + lift + hop;
    } else {
        let sway = sin(time * (0.9 + own) + own * 31.0) * 0.014 * in.normal.y * moves;
        world += right * (in.normal.x + sway);
        world.y += in.normal.y + hop;
        let beat = step(0.45, fract(time * (2.7 + own * 0.8) + own * 7.0));
        let together = mix(1.0, beat, moves);
        uv.x += (glad + aghast * 2.0 + claps * (3.0 + together)) * moods.all.y;
    }
    var out: VertexOutput;
    out.position = position_world_to_clip(world);
    out.world_position = vec4<f32>(world, 1.0);
    out.world_normal = vec3<f32>(0.0, 1.0, 0.0);
    out.uv = uv;
    out.color = in.color;
    return out;
}

/// The colours of a side in checks, like no country's flag, shaded by its folds, on a wooden pole.
fn flag(uv: vec2<f32>, town: f32, own: f32) -> vec3<f32> {
    let edge = fwidth(uv) * vec2<f32>(3.0, 2.0) + 0.0001;
    if uv.x < 0.0 {
        return vec3<f32>(0.24, 0.13, 0.06);
    }
    let team = mix(vec3<f32>(0.76, 0.12, 0.024), moods.visitors.rgb, town);
    // From one to minus one and back at every line between two checks.
    let line = abs(fract(uv * vec2<f32>(1.5, 1.0)) - 0.5) * 2.0;
    let check = clamp((line - 0.5) / edge, vec2<f32>(-1.0), vec2<f32>(1.0));
    let pale = 0.5 + 0.5 * check.x * check.y;
    let fold = 0.86 + 0.18 * cos(globals.time * 5.0 * moods.all.x - uv.x * 5.5 + own * 11.0);
    return mix(team, vec3<f32>(0.86, 0.78, 0.62), pale) * fold;
}

/// The visitors' scarves are a green in the pictures that nobody wears, lit to four fifths.
fn dyed(picture: vec3<f32>) -> vec3<f32> {
    let green = picture.g - max(picture.r, picture.b);
    let share = clamp(green / 0.8, 0.0, 1.0) * smoothstep(0.20, 0.28, green);
    return picture + (moods.visitors.rgb - vec3<f32>(0.0, 1.0, 0.0)) * 0.8 * share;
}

@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    var picture = textureSample(sheet, sheet_sampler, in.uv);
    if in.color.y > 0.5 {
        picture = vec4<f32>(dyed(picture.rgb), picture.a);
    }
    let cloth = flag(in.uv, in.color.y, in.color.x);
    let color = select(picture, vec4<f32>(cloth, 1.0), in.color.z > 0.5);
    if color.a < 0.03 {
        discard;
    }
    var out: FragmentOutput;
    out.color = vec4<f32>(color.rgb * GAIN, color.a);
    return out;
}
