#[cfg(not(target_arch = "wasm32"))]
use bevy::audio::{AudioSink, AudioSinkPlayback, Volume};
use bevy::prelude::*;

use crate::startup::Curtain;

const MUSIC: [&str; 7] = [
    "audio/music/campfire_day.ogg",
    "audio/music/campfire_evening.ogg",
    "audio/music/chillwave_night.ogg",
    "audio/music/lively_market.ogg",
    "audio/music/ragnarok_dawn.ogg",
    "audio/music/ragnarok_grove.ogg",
    "audio/music/ragnarok_tide.ogg",
];

/// Seconds of quiet once the farm is on screen.
const MUSIC_DELAY: f32 = 1.5;
const MUSIC_FADE: f32 = 3.0;

#[derive(Resource)]
pub(crate) struct AudioSettings {
    pub music: f32,
    pub master: f32,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            music: 0.3,
            master: 0.8,
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Component)]
struct MusicTrack;

#[derive(Resource, Default)]
struct MusicPlaylist {
    track: usize,
    elapsed: f32,
}

pub(crate) struct GameAudio;

impl Plugin for GameAudio {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, play_music.run_if(not(resource_exists::<Curtain>)))
            .add_systems(Update, sync_web_settings)
            .init_resource::<MusicPlaylist>()
            .init_resource::<AudioSettings>();
    }
}

fn fade(elapsed: f32) -> f32 {
    ((elapsed - MUSIC_DELAY) / MUSIC_FADE).clamp(0.0, 1.0)
}

/// Each track is loaded only when its turn comes.
#[cfg(not(target_arch = "wasm32"))]
fn play_music(
    mut commands: Commands,
    time: Res<Time>,
    server: Res<AssetServer>,
    settings: Res<AudioSettings>,
    mut playlist: ResMut<MusicPlaylist>,
    mut tracks: Query<(Entity, Option<&mut AudioSink>), With<MusicTrack>>,
) {
    playlist.elapsed += time.delta_secs();
    if playlist.elapsed < MUSIC_DELAY {
        return;
    }
    let volume = Volume::Linear(settings.music * settings.master * fade(playlist.elapsed));
    if let Ok((entity, sink)) = tracks.single_mut() {
        let Some(mut sink) = sink else { return };
        if !sink.empty() {
            sink.set_volume(volume);
            return;
        }
        commands.entity(entity).despawn();
        playlist.track = (playlist.track + 1) % MUSIC.len();
    }
    commands.spawn((
        MusicTrack,
        AudioPlayer::new(server.load(MUSIC[playlist.track])),
        PlaybackSettings::ONCE.with_volume(volume),
    ));
}

/// The browser streams and decodes this on its own thread, so a slow frame cannot
/// break up the music or make it race to catch up.
#[cfg(target_arch = "wasm32")]
fn play_music(
    time: Res<Time<bevy::time::Real>>,
    settings: Res<AudioSettings>,
    mut playlist: ResMut<MusicPlaylist>,
    mut player: Local<Option<web_sys::HtmlAudioElement>>,
    mut retry: Local<f32>,
) {
    playlist.elapsed += time.delta_secs().min(0.1);
    if playlist.elapsed < MUSIC_DELAY {
        return;
    }
    let source = |track: usize| format!("assets/{}", MUSIC[track]);
    if player.is_none() {
        *player = web_sys::HtmlAudioElement::new_with_src(&source(playlist.track)).ok();
    }
    let Some(player) = player.as_ref() else {
        return;
    };
    player.set_volume(f64::from(
        settings.music * settings.master * fade(playlist.elapsed),
    ));
    if player.ended() {
        playlist.track = (playlist.track + 1) % MUSIC.len();
        player.set_src(&source(playlist.track));
        *retry = 0.0;
    }
    *retry -= time.delta_secs();
    // A browser may refuse sound until the page has been clicked, so ask again.
    if player.paused() && *retry <= 0.0 {
        let _ = player.play();
        *retry = 1.0;
    }
}

#[cfg(target_arch = "wasm32")]
fn sync_web_settings(mut settings: ResMut<AudioSettings>) {
    let Some(document) = web_sys::window().and_then(|window| window.document()) else {
        return;
    };
    let Some(root) = document.get_element_by_id("farm-ui") else {
        return;
    };
    let settings = &mut *settings;
    for (name, value) in [
        ("music", &mut settings.music),
        ("master", &mut settings.master),
    ] {
        if let Some(raw) = root.get_attribute(&format!("data-{name}-volume")) {
            if let Ok(parsed) = raw.parse::<f32>() {
                *value = parsed.clamp(0.0, 1.0);
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn sync_web_settings() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_waits_then_fades_in() {
        assert_eq!(fade(0.0), 0.0);
        assert_eq!(fade(MUSIC_DELAY), 0.0);
        assert_eq!(fade(MUSIC_DELAY + MUSIC_FADE * 0.5), 0.5);
        assert_eq!(fade(60.0), 1.0);
    }
}
