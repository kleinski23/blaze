// Keeps the depth of whatever moves by itself, before the scenery is drawn over it. WebGL 2 cannot
// copy a depth texture, so it is drawn into one of plain numbers. See `optics.rs`.
@group(0) @binding(0) var depth: texture_2d<f32>;

@fragment
fn fragment(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(depth, vec2<i32>(at.xy), 0).x, 0.0, 0.0, 0.0);
}
