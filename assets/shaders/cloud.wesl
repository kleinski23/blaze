@if(!LOW_GRAPHICS) import package::shaders::ripple::noise;
@if(LOW_GRAPHICS) import package::shaders::plain::flat_noise as noise;

// Both the meadow and the ground sample the same moving patch of sky.
fn cloud_mask(ground: vec2<f32>, time: f32) -> f32 {
    let q = (ground - vec2<f32>(time * 0.55, time * 0.21)) * 0.055;
    return smoothstep(0.46, 0.70, noise(q) * 0.65 + noise(q * 2.3 + vec2<f32>(5.2, 1.3)) * 0.35);
}
