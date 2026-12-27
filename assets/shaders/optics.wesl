// What `air.wesl` and `moved.wesl` share. The struct matches `Optics` in `optics.rs`.

struct Optics {
    before: mat4x4<f32>,
    now: mat4x4<f32>,
    sun: vec4<f32>,
    air: vec4<f32>,
    glow: vec4<f32>,
    /// x: how high the open water stands. y: the time. z: ground mist. w: frame.
    look: vec4<f32>,
    /// x: 1 when the camera has just cut to another place. y: how long the shutter stands open.
    cut: vec4<f32>,
}

/// Where in the world the pixel at `uv` lies. Water leaves no depth, so whatever lies under the
/// open sea, or beyond where the land ends, is taken to be the water over it.
fn place(uv: vec2<f32>, depth: f32, world_from_clip: mat4x4<f32>, eye: vec3<f32>, sea: f32) -> vec3<f32> {
    let clip = vec2<f32>(uv.x * 2.0 - 1.0, 1.0 - uv.y * 2.0);
    let far = world_from_clip * vec4<f32>(clip, max(depth, 0.0004), 1.0);
    let p = far.xyz / far.w;
    if p.y < sea && eye.y > sea {
        return mix(eye, p, (eye.y - sea) / (eye.y - p.y));
    }
    return p;
}
