// Noise and the light net shared by the reef's materials.

fn hash(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.3183099 + vec3<f32>(0.11, 0.37, 0.73));
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise3(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let x = vec2<f32>(1.0, 0.0);
    return mix(
        mix(mix(hash(cell), hash(cell + x.xyy), u.x), mix(hash(cell + x.yxy), hash(cell + x.xxy), u.x), u.y),
        mix(mix(hash(cell + x.yyx), hash(cell + x.xyx), u.x), mix(hash(cell + x.yxx), hash(cell + x.xxx), u.x), u.y),
        u.z,
    );
}

fn noise(p: vec2<f32>) -> f32 {
    return noise3(vec3<f32>(p, 0.0));
}

/// Distance to the nearest of one point scattered in each cube.
fn cells(p: vec3<f32>) -> f32 {
    let base = floor(p - 0.5);
    var near = 2.0;
    for (var i = 0; i < 8; i++) {
        let cell = base + vec3<f32>(f32(i & 1), f32((i >> 1) & 1), f32((i >> 2) & 1));
        let point = cell + vec3<f32>(hash(cell), hash(cell + 19.0), hash(cell + 47.0));
        near = min(near, distance(p, point));
    }
    return near;
}

/// Soft broad dapples that rippled water throws on whatever is below it.
fn caustic(p: vec2<f32>, t: f32) -> f32 {
    let warp = vec2<f32>(noise(p * 0.35 + t * 0.12), noise(p * 0.35 - t * 0.10 + 5.0)) * 1.3;
    let a = abs(noise(p * 0.95 + warp + t * 0.20) - 0.5);
    let b = abs(noise(p * 1.15 - warp - t * 0.17 + 9.0) - 0.5);
    return pow(1.0 - min(a + b, 1.0), 3.0);
}

/// Light brightening and dimming as each swell passes over.
fn swell(p: vec2<f32>, t: f32) -> f32 {
    return 1.0 + 0.11 * sin(t * 1.1 - p.x * 0.55 - p.y * 0.35);
}
