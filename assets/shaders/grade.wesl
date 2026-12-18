// The palette grade over the finished picture. See `grade.rs`.
import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

@group(0) @binding(0) var screen: texture_2d<f32>;
@group(0) @binding(1) var screen_sampler: sampler;

struct Grade {
    /// Shadow, cool, leaf, warm and light, as sRGB.
    swatches: array<vec4<f32>, 5>,
    /// x: hue pull. y: saturation. z: black lift. w: how dark the corners fall.
    mix: vec4<f32>,
};

@group(0) @binding(2) var<uniform> grade: Grade;

fn luma(c: vec3<f32>) -> f32 {
    return dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
}

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let source = textureSample(screen, screen_sampler, in.uv);
    // Lamps brighter than white keep their excess for the eye to read as glow.
    let excess = max(source.rgb - vec3<f32>(1.0), vec3<f32>(0.0));
    var c = pow(clamp(source.rgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / 2.2));
    let light = luma(c);
    var chroma = c - vec3<f32>(light);
    let strength = length(chroma);
    if strength > 0.001 {
        // Each hue leans toward whichever of the palette's hues it is nearest.
        let hue = chroma / strength;
        var toward = vec3<f32>(0.0);
        var total = 0.0;
        for (var i = 0; i < 5; i++) {
            let swatch = grade.swatches[i].rgb;
            let other = swatch - vec3<f32>(luma(swatch));
            let size = length(other);
            if size > 0.02 {
                let apart = hue - other / size;
                let weight = exp(-3.5 * dot(apart, apart));
                toward += other / size * weight;
                total += weight;
            }
        }
        if total > 0.0001 {
            let leaned = mix(hue, toward / total, grade.mix.x);
            chroma = leaned / max(length(leaned), 0.001) * strength;
        }
    }
    c = vec3<f32>(light) + chroma * grade.mix.y;
    // Shadows take the deepest colour, highlights the lightest.
    let low = grade.swatches[0].rgb;
    let high = grade.swatches[4].rgb;
    let dark = (1.0 - light) * (1.0 - light);
    c += (low - vec3<f32>(luma(low))) * dark * 0.55;
    c += (high - vec3<f32>(luma(high))) * light * light * 0.6;
    // Lifted blacks and softened whites: the pastel, lightly enough to keep the contrast.
    let soft = mix(low, mix(vec3<f32>(1.0), high, 0.55), c);
    c = mix(c, soft, grade.mix.z * 1.7);
    let graded = pow(clamp(c, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
    // The corners fall away softly, so the eye stays on the farm.
    let corner = length((in.uv - vec2<f32>(0.5)) * vec2<f32>(1.0, 0.85));
    let falloff = 1.0 - grade.mix.w * smoothstep(0.3, 0.8, corner);
    return vec4<f32>(graded * falloff + excess, source.a);
}
