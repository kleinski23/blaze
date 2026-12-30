//! Lettering belongs to the farm save. The meshes supply only the faces it sits on.
use super::{Farm, home, yard};
use bevy::{
    asset::RenderAssetUsages,
    input::keyboard::KeyboardInput,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, f32::consts::PI, sync::LazyLock};
use swash::{
    FontRef,
    scale::{Render, ScaleContext, Source},
};

const LIMIT: usize = 24;
/// A round logo only has room for a few characters.
const EMBLEM_LIMIT: usize = 4;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub(super) struct Caption([u8; LIMIT]);

impl TryFrom<String> for Caption {
    type Error = &'static str;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let text = value.trim();
        if text.is_empty()
            || text.len() > LIMIT
            || !text.bytes().all(|b| b.is_ascii_graphic() || b == b' ')
        {
            return Err("Use 1–24 printable ASCII characters");
        }
        let mut bytes = [0; LIMIT];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Ok(Self(bytes))
    }
}

impl From<Caption> for String {
    fn from(value: Caption) -> Self {
        value
            .0
            .into_iter()
            .take_while(|&b| b != 0)
            .map(char::from)
            .collect()
    }
}

pub(super) type Names = BTreeMap<String, Caption>;

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Finish {
    Wood,
    Cream,
    Chalk,
    Ink,
    Pink,
    Mint,
    Amber,
    /// A round logo: the model's own art shows until it is given text.
    Emblem,
}

// Local centre, usable width and height follow the default text.
#[derive(Deserialize)]
struct Face(String, f32, f32, f32, f32, f32, Finish);
static FACES: LazyLock<BTreeMap<String, Face>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("signs.json")).expect("invalid sign layout")
});

#[derive(Clone)]
pub(super) enum Owner {
    Fixed(String),
    Room(home::Piece),
    Yard(yard::Piece),
}

#[derive(Component)]
pub(crate) struct Sign {
    face: &'static Face,
    owner: Owner,
    shown: String,
    editing: bool,
}

pub(crate) fn fixed(commands: &mut Commands, root: Entity, model: &str, key: String) {
    attach(commands, root, model, Owner::Fixed(key));
}

pub(super) fn attach(commands: &mut Commands, root: Entity, model: &str, owner: Owner) {
    let name = model.rsplit('/').next().unwrap_or(model);
    let Some(face) = FACES.get(name) else {
        return;
    };
    let mut at = Transform::from_xyz(face.1, face.2, face.3);
    if face.6 == Finish::Chalk {
        at.rotation = Quat::from_rotation_x(-0.28);
    }
    // A shop repeats one logo on several roundels, listed as `<name>-emblem`, `-emblem-2`, ...
    let roundels = (1..)
        .map_while(|i| match i {
            1 => FACES.get(&format!("{name}-emblem")),
            _ => FACES.get(&format!("{name}-emblem-{i}")),
        })
        .map(|face| (face, Transform::from_xyz(face.1, face.2, face.3)));
    let logo = match &owner {
        Owner::Fixed(key) => Owner::Fixed(format!("{key}-emblem")),
        other => other.clone(),
    };
    // A piece lettered on both sides lists its back as `<name>-back`.
    let back = FACES.get(&format!("{name}-back")).map(|face| {
        (
            face,
            Transform::from_xyz(face.1, face.2, face.3).with_rotation(Quat::from_rotation_y(PI)),
        )
    });
    for (face, at) in std::iter::once((face, at)).chain(back).chain(roundels) {
        let owner = if face.6 == Finish::Emblem {
            logo.clone()
        } else {
            owner.clone()
        };
        commands.spawn((
            Sign {
                face,
                owner,
                shown: String::new(),
                editing: false,
            },
            at,
            Visibility::Inherited,
            ChildOf(root),
        ));
    }
}

impl Sign {
    fn limit(&self) -> usize {
        if self.face.6 == Finish::Emblem {
            EMBLEM_LIMIT
        } else {
            LIMIT
        }
    }

    fn name<'a>(&'a self, farm: &'a Farm) -> &'a str {
        let custom = match &self.owner {
            Owner::Fixed(key) => farm.signs.get(key),
            Owner::Room(piece) => piece.caption.as_ref(),
            Owner::Yard(piece) => piece.caption.as_ref(),
        };
        custom
            .and_then(|c| std::str::from_utf8(&c.0).ok())
            .map(|s| s.trim_end_matches('\0'))
            .unwrap_or(&self.face.0)
    }

    fn set(&self, farm: &mut Farm, text: String) {
        let text: String = text.trim().chars().take(self.limit()).collect();
        let caption = Caption::try_from(text)
            .ok()
            .filter(|&c| String::from(c) != self.face.0);
        match &self.owner {
            Owner::Fixed(key) => {
                if let Some(value) = caption {
                    farm.signs.insert(key.clone(), value);
                } else {
                    farm.signs.remove(key);
                }
            }
            Owner::Room(piece) => farm.home.rename(*piece, caption),
            Owner::Yard(piece) => farm.yard.rename(*piece, caption),
        }
    }
}

/// Averia Serif Libre, by Dan Sayers. Its licence is in `lettering-licence.txt`.
pub(crate) const LETTERS: &[u8] = include_bytes!("lettering.ttf");
/// The paints a wooden shop sign may have.
const BOARDS: [[u8; 3]; 5] = [
    [74, 44, 34],
    [38, 62, 50],
    [104, 38, 32],
    [36, 52, 74],
    [92, 60, 28],
];

fn lettering(text: &str, face: &Face, editing: bool) -> Image {
    let width = 384usize;
    let height = ((width as f32 * face.5 / face.4).round() as usize).max(32);
    let mut pixels = vec![0u8; width * height * 4];
    let panel = face.6 == Finish::Wood || editing;
    // Each shop has its own paint, the same every time.
    let board = BOARDS[text.bytes().map(usize::from).sum::<usize>() % BOARDS.len()];
    if panel {
        for (i, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = (i % width, i / width);
            let edge = x.min(width - x - 1).min(y.min(height - y - 1));
            let color = match edge {
                0..=2 => [54, 30, 23, 255],
                3..=5 => [208, 156, 84, 255],
                _ if editing => [24, 79, 71, 255],
                _ => {
                    // Brushed along the board, thinner here and there.
                    let brush = ((y * 7 + (x / 90 + y) % 3) % 11) as u8;
                    let [r, g, b] = board.map(|tone| tone + brush);
                    [r, g, b, 255]
                }
            };
            p.copy_from_slice(&color);
        }
    }
    let round = face.6 == Finish::Emblem && !editing && !text.is_empty();
    if round {
        let radius = width as f32 / 2.0;
        for (i, p) in pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = ((i % width) as f32, (i / width) as f32);
            let from = (x + 0.5 - radius).hypot(y + 0.5 - radius);
            if from <= radius {
                p.copy_from_slice(if from > radius * 0.9 {
                    &[208, 156, 84, 255]
                } else {
                    &[43, 49, 56, 255]
                });
            }
        }
    }
    let panel = panel || round;
    let ink = match face.6 {
        _ if editing => [255, 255, 243],
        Finish::Ink => [47, 56, 44],
        Finish::Pink => [255, 110, 175],
        Finish::Mint => [105, 255, 213],
        Finish::Amber => [255, 193, 89],
        _ => [255, 237, 189],
    };
    let font = FontRef::from_index(LETTERS, 0).expect("the sign font");
    // A roundel keeps its lettering inside the rim.
    let (tall, wide) = if face.6 == Finish::Emblem {
        (0.55, width as f32 * 0.74)
    } else {
        (0.86, (width - 34) as f32)
    };
    let advances = font.glyph_metrics(&[]);
    let room =
        |ch| advances.advance_width(font.charmap().map(ch)) / f32::from(advances.units_per_em());
    let long = text.chars().map(room).sum::<f32>().max(0.5);
    let size = (height as f32 * tall).min(wide / long);
    let mut context = ScaleContext::new();
    let mut scaler = context.builder(font).size(size).build();
    let start = (width as f32 - size * long) * 0.5;
    let mut stamp = |shift: f32, color: [u8; 3], solid: u32| {
        let mut pen = start;
        for ch in text.chars() {
            let from = pen;
            pen += room(ch) * size;
            let Some(glyph) = Render::new(&[Source::Outline])
                .embolden(size * 0.012)
                .render(&mut scaler, font.charmap().map(ch))
            else {
                continue;
            };
            let left = (from + shift).round() as i32 + glyph.placement.left;
            let top =
                (height as f32 * 0.5 + size * 0.3 + shift).round() as i32 - glyph.placement.top;
            for (j, &coverage) in glyph.data.iter().enumerate() {
                let stride = glyph.placement.width as usize;
                let x = left + (j % stride) as i32;
                let y = top + (j / stride) as i32;
                if !(0..width as i32).contains(&x) || !(0..height as i32).contains(&y) {
                    continue;
                }
                let n = (y as usize * width + x as usize) * 4;
                let alpha = u32::from(coverage) * solid / 255;
                if !panel {
                    pixels[n..n + 3].copy_from_slice(&color);
                    pixels[n + 3] = pixels[n + 3].max(coverage);
                    continue;
                }
                for (channel, &color) in color.iter().enumerate() {
                    let old = u32::from(pixels[n + channel]);
                    pixels[n + channel] =
                        ((old * (255 - alpha) + u32::from(color) * alpha) / 255) as u8;
                }
            }
        }
    };
    if panel {
        // The edge of the cut letter, in shade.
        stamp(size * 0.035, [22, 14, 12], 190);
    }
    stamp(0.0, ink, 255);
    Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

#[derive(Resource, Default)]
pub(crate) struct Editor {
    active: Option<Entity>,
    text: String,
    selected: bool,
    blocked: bool,
    title: String,
}

pub(crate) fn playing(editor: Res<Editor>) -> bool {
    !editor.blocked
}

pub(crate) fn paint(
    mut commands: Commands,
    farm: Res<Farm>,
    editor: Res<Editor>,
    mut signs: Query<(Entity, &mut Sign)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for (entity, mut sign) in &mut signs {
        let active = editor.active == Some(entity);
        let cursor;
        let text = if active {
            cursor = format!("{}|", editor.text);
            &cursor
        } else {
            sign.name(&farm)
        };
        if text == sign.shown && active == sign.editing {
            continue;
        }
        let face = sign.face;
        if sign.shown.is_empty() {
            commands
                .entity(entity)
                .insert(Mesh3d(meshes.add(Rectangle::new(face.4, face.5))));
        }
        let image = images.add(lettering(text, face, active));
        commands
            .entity(entity)
            .insert(MeshMaterial3d(materials.add(StandardMaterial {
                base_color_texture: Some(image),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                ..default()
            })));
        sign.shown = text.to_owned();
        sign.editing = active;
    }
}

impl Editor {
    fn type_text(&mut self, text: &str, limit: usize) {
        for ch in text.chars().filter(|c| c.is_ascii_graphic() || *c == ' ') {
            if self.selected {
                self.text.clear();
                self.selected = false;
            }
            if self.text.len() < limit {
                self.text.push(ch);
            }
        }
    }
}

// Input is consumed before movement and farm actions so typing cannot use tools.
#[allow(clippy::too_many_arguments)]
pub(crate) fn edit(
    mut editor: ResMut<Editor>,
    mut farm: ResMut<Farm>,
    mut keyboard: MessageReader<KeyboardInput>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    cameras: Query<(&Camera, &GlobalTransform), With<crate::world::YardCamera>>,
    signs: Query<(Entity, &Sign, &GlobalTransform)>,
    player: Query<&Transform, With<crate::character::Player>>,
) {
    editor.blocked = editor.active.is_some();
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    if let Some(id) = editor.active {
        #[cfg(target_arch = "wasm32")]
        if let Some(form) = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|doc| doc.get_element_by_id("sign-rename"))
        {
            if let Some(result) = form.get_attribute("data-result") {
                if result == "save"
                    && let Some(value) = form.get_attribute("data-value")
                    && (value.trim().is_empty() || Caption::try_from(value.clone()).is_ok())
                    && let Ok((_, sign, _)) = signs.get(id)
                {
                    sign.set(&mut farm, value);
                }
                editor.active = None;
                let _ = form.set_attribute("hidden", "");
                let _ = form.remove_attribute("data-result");
                window.title = std::mem::take(&mut editor.title);
            }
            keyboard.clear();
            return;
        }

        if keys.just_pressed(KeyCode::Escape)
            || keys.just_pressed(KeyCode::Enter)
            || !signs.contains(id)
        {
            if keys.just_pressed(KeyCode::Enter)
                && let Ok((_, sign, _)) = signs.get(id)
            {
                sign.set(&mut farm, editor.text.clone());
            }
            editor.active = None;
            window.title = std::mem::take(&mut editor.title);
            keyboard.clear();
            return;
        }
        for event in keyboard.read().filter(|e| e.state.is_pressed()) {
            if event.key_code == KeyCode::Backspace {
                if editor.selected {
                    editor.text.clear();
                    editor.selected = false;
                } else {
                    editor.text.pop();
                }
            } else if let Some(text) = &event.text {
                let limit = signs.get(id).map_or(LIMIT, |(_, sign, _)| sign.limit());
                editor.type_text(text, limit);
            }
        }
        window.title = format!(
            "Edit sign — {}   ·   Enter to save   ·   Esc to cancel",
            editor.text
        );
        return;
    }
    keyboard.clear();
    if farm.arranging_yard()
        || farm.decorating()
        || farm.holding().is_some()
        || farm.is_sailing()
        || farm.building.is_some()
        || farm.day_ending
    {
        return;
    }
    let nearest = keys.just_pressed(KeyCode::F2);
    let touch = touches.iter_just_pressed().next().map(|t| t.position());
    let cursor = touch.or_else(|| {
        mouse
            .just_pressed(MouseButton::Left)
            .then(|| window.cursor_position())
            .flatten()
    });
    if !nearest && cursor.is_none() {
        return;
    }
    let (Ok((camera, view)), Ok(player)) = (cameras.single(), player.single()) else {
        return;
    };
    let target = signs
        .iter()
        .filter_map(|(id, sign, at)| {
            let pos = at.translation();
            let center = camera.world_to_viewport(view, pos).ok()?;
            if !camera.logical_viewport_rect()?.contains(center) {
                return None;
            }
            let score = if nearest {
                let distance = player.translation.xz().distance(pos.xz());
                if distance > 4.0 {
                    return None;
                }
                distance
            } else {
                let offset = (cursor? - center).abs();
                let project = |v| {
                    camera
                        .world_to_viewport(view, at.transform_point(v))
                        .ok()
                        .map(|p| (p - center).abs())
                };
                let half =
                    project(Vec3::X * sign.face.4 * 0.5)? + project(Vec3::Y * sign.face.5 * 0.5)?;
                let pad = if touch.is_some() { 22.0 } else { 6.0 };
                if !offset.cmple(half.max(Vec2::splat(pad))).all() {
                    return None;
                }
                offset.length_squared()
            };
            Some((score, id, sign))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, id, sign)) = target else { return };
    editor.blocked = true;
    let name = sign.name(&farm).to_owned();
    #[cfg(target_arch = "wasm32")]
    if let Some(form) = web_sys::window()
        .and_then(|w| w.document())
        .and_then(|doc| doc.get_element_by_id("sign-rename"))
    {
        let _ = form.set_attribute("data-name", &name);
        let _ = form.set_attribute("data-max", &sign.limit().to_string());
        let _ = form.remove_attribute("data-result");
        let _ = form.remove_attribute("hidden");
    }
    editor.active = Some(id);
    editor.title = window.title.clone();
    editor.text = name;
    editor.selected = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_cover_all_storefronts_and_printed_decor() {
        let catalog: serde_json::Value =
            serde_json::from_str(include_str!("../../web/workspace/shop-catalog.json")).unwrap();
        for shop in catalog["shops"].as_array().unwrap() {
            assert!(FACES.contains_key(&format!("shop-{}", shop[1].as_str().unwrap())));
        }
        for item in 1..=10 {
            for kind in ["poster", "neon"] {
                assert!(FACES.contains_key(&format!("decor-{kind}-{item:02}")));
            }
        }
        for face in FACES.values() {
            // A logo stays clear until it is given text.
            let text = if face.6 == Finish::Emblem {
                "420"
            } else {
                &face.0
            };
            let image = lettering(text, face, false);
            assert!(
                image
                    .data
                    .unwrap()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .any(|p| p[3] > 0 && p[0] != 0)
            );
        }
    }

    #[test]
    fn a_logo_is_clear_until_named_and_takes_a_few_characters() {
        let face = &FACES["shop-apothecary-emblem"];
        let clear = lettering("", face, false).data.unwrap();
        assert!(clear.iter().all(|&b| b == 0));
        let mut farm = Farm::default();
        let logo = Sign {
            face,
            owner: Owner::Fixed("logo".into()),
            shown: String::new(),
            editing: false,
        };
        logo.set(&mut farm, "GREEN".into());
        assert_eq!(logo.name(&farm), "GREE");
        logo.set(&mut farm, String::new());
        assert!(farm.signs.is_empty());
    }

    #[test]
    fn signs_edit_independently_and_blank_resets() {
        let mut farm = Farm::default();
        let make = |key: &str| Sign {
            face: &FACES["cottage"],
            owner: Owner::Fixed(key.into()),
            shown: String::new(),
            editing: false,
        };
        let first = make("one");
        first.set(&mut farm, "  The Nest  ".into());
        assert_eq!(first.name(&farm), "The Nest");
        assert_eq!(make("two").name(&farm), "Cottage");
        first.set(&mut farm, String::new());
        assert!(farm.signs.is_empty());
        assert_eq!(first.name(&farm), "Cottage");
        assert!(Caption::try_from("x".repeat(LIMIT + 1)).is_err());
        assert!(Caption::try_from("a\nb".to_string()).is_err());
    }
}
