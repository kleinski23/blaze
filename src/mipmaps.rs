//! Imported textures arrive at full size only, so anything drawn small sparkles as it moves.
//! This builds the smaller copies the GPU picks from.

use bevy::{
    image::{ImageFilterMode, ImageSampler, ImageSamplerDescriptor},
    prelude::*,
    render::render_resource::{TextureDimension, TextureFormat},
    text::FontAtlasSet,
};

/// The next level down: each texel is the average of the four above it.
fn halve(pixels: &[u8], width: usize, height: usize, smaller: &mut [u8]) {
    let (half_width, half_height) = ((width / 2).max(1), (height / 2).max(1));
    for y in 0..half_height {
        let top = y * 2 * width * 4;
        let bottom = (y * 2 + 1).min(height - 1) * width * 4;
        for x in 0..half_width {
            let left = x * 2 * 4;
            let right = (x * 2 + 1).min(width - 1) * 4;
            let output = (y * half_width + x) * 4;
            for channel in 0..4 {
                let sum = u16::from(pixels[top + left + channel])
                    + u16::from(pixels[top + right + channel])
                    + u16::from(pixels[bottom + left + channel])
                    + u16::from(pixels[bottom + right + channel]);
                smaller[output + channel] = ((sum + 2) / 4) as u8;
            }
        }
    }
}

pub(crate) fn add_levels(image: &mut Image) {
    let size = image.texture_descriptor.size;
    let (mut width, mut height) = (size.width as usize, size.height as usize);
    let Some(data) = &mut image.data else {
        return;
    };
    let mut length = data.len();
    let (mut next_width, mut next_height) = (width, height);
    while next_width > 1 || next_height > 1 {
        next_width = (next_width / 2).max(1);
        next_height = (next_height / 2).max(1);
        length += next_width * next_height * 4;
    }
    data.reserve_exact(length - data.len());
    let mut offset = 0;
    let mut levels = 1;
    while width > 1 || height > 1 {
        let end = data.len();
        (next_width, next_height) = ((width / 2).max(1), (height / 2).max(1));
        data.resize(end + next_width * next_height * 4, 0);
        let (source, target) = data.split_at_mut(end);
        halve(&source[offset..], width, height, target);
        offset = end;
        (width, height) = (next_width, next_height);
        levels += 1;
    }
    image.texture_descriptor.mip_level_count = levels;
    let wrap = match &image.sampler {
        ImageSampler::Descriptor(descriptor) => descriptor.clone(),
        ImageSampler::Default => ImageSamplerDescriptor::default(),
    };
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 4,
        ..wrap
    });
}

/// Sixteen-bit textures (a PNG saved at 16 bits inside a model) have no WebGPU format and
/// take twice the memory, so they are narrowed to eight bits, which keeps the same values.
fn narrow(image: &mut Image) {
    if image.texture_descriptor.format != TextureFormat::Rgba16Unorm {
        return;
    }
    let Some(data) = &mut image.data else {
        return;
    };
    let narrowed: Vec<u8> = data
        .chunks_exact(2)
        .map(|pair| {
            let value = u32::from(u16::from_le_bytes([pair[0], pair[1]]));
            ((value * 255 + 32_767) / 65_535) as u8
        })
        .collect();
    *data = narrowed;
    image.texture_descriptor.format = TextureFormat::Rgba8Unorm;
}

pub(crate) fn mipmap(
    mut events: MessageReader<AssetEvent<Image>>,
    mut images: ResMut<Assets<Image>>,
    fonts: Option<Res<FontAtlasSet>>,
) {
    for event in events.read() {
        // A model's own textures announce themselves only once the model has loaded.
        let (&AssetEvent::Added { id } | &AssetEvent::LoadedWithDependencies { id }) = event else {
            continue;
        };
        // Letters are added to a font's sheet as they are first needed, at full size only, and
        // would be blended with the empty smaller copies.
        if fonts.as_ref().is_some_and(|fonts| {
            fonts
                .values()
                .flatten()
                .any(|sheet| sheet.texture.id() == id)
        }) {
            continue;
        }
        if images
            .get(id)
            .is_some_and(|image| image.texture_descriptor.format == TextureFormat::Rgba16Unorm)
            && let Some(mut image) = images.get_mut(id)
        {
            narrow(&mut image);
        }
        let wanted = images.get(id).is_some_and(|image| {
            let descriptor = &image.texture_descriptor;
            descriptor.mip_level_count == 1
                && descriptor.dimension == TextureDimension::D2
                && descriptor.size.depth_or_array_layers == 1
                && descriptor.size.width.max(descriptor.size.height) > 1
                && matches!(
                    descriptor.format,
                    TextureFormat::Rgba8Unorm | TextureFormat::Rgba8UnormSrgb
                )
                && image.data.is_some()
        });
        if wanted && let Some(mut image) = images.get_mut(id) {
            add_levels(&mut image);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::text::{FontAtlas, FontAtlasKey, FontSmoothing};

    #[test]
    fn font_sheets_are_left_at_full_size() {
        let mut app = App::new();
        app.add_plugins((TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Image>()
            .init_resource::<FontAtlasSet>()
            .add_systems(Last, mipmap);
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        let sheet = FontAtlas::new(&mut images, UVec2::splat(8), FontSmoothing::AntiAliased);
        let letters = sheet.texture.clone();
        let mut picture = images.get(&letters).unwrap().clone();
        picture.sampler = ImageSampler::Default;
        let picture = images.add(picture);
        let key = FontAtlasKey {
            id: 0,
            index: 0,
            font_size_bits: 0,
            variations_hash: 0,
            hinting: default(),
            font_smoothing: FontSmoothing::AntiAliased,
        };
        app.world_mut()
            .resource_mut::<FontAtlasSet>()
            .insert(key, vec![sheet]);
        app.update();
        app.update();
        let images = app.world().resource::<Assets<Image>>();
        let levels = |id| images.get(id).unwrap().texture_descriptor.mip_level_count;
        assert_eq!((levels(&letters), levels(&picture)), (1, 4));
    }

    #[test]
    fn each_level_uses_the_previous_level() {
        let mut image = Image::default();
        image.texture_descriptor.size.width = 4;
        image.data = Some([[0; 4], [40; 4], [80; 4], [120; 4]].concat());
        add_levels(&mut image);
        assert_eq!(image.texture_descriptor.mip_level_count, 3);
        assert_eq!(
            &image.data.unwrap()[16..],
            [[20; 4], [100; 4], [60; 4]].concat()
        );
    }

    #[test]
    fn sixteen_bit_texels_narrow_to_the_same_value() {
        let mut image = Image::default();
        image.texture_descriptor.format = TextureFormat::Rgba16Unorm;
        image.data = Some(
            [0u16, 65_535, 32_768, 257]
                .iter()
                .flat_map(|value| value.to_le_bytes())
                .collect(),
        );
        narrow(&mut image);
        assert_eq!(image.texture_descriptor.format, TextureFormat::Rgba8Unorm);
        assert_eq!(image.data.unwrap(), [0, 255, 128, 1]);
    }

    #[test]
    fn halving_averages_neighbours() {
        let pixels = [[0; 4], [100; 4], [200; 4], [100; 4]].concat();
        let mut target = [0; 4];
        halve(&pixels, 2, 2, &mut target);
        assert_eq!(target, [100; 4]);
        halve(&[8; 4], 1, 1, &mut target);
        assert_eq!(target, [8; 4]);
    }

    #[test]
    fn odd_sizes_and_distinct_channels_keep_the_same_rounding() {
        let pixels = [
            [0, 10, 20, 31],
            [1, 20, 30, 41],
            [255; 4],
            [2, 30, 40, 51],
            [3, 40, 50, 61],
            [255; 4],
            [255; 4],
            [255; 4],
            [255; 4],
        ]
        .concat();
        let mut target = [0; 4];
        halve(&pixels, 3, 3, &mut target);
        assert_eq!(target, [2, 25, 35, 46]);
    }
}
