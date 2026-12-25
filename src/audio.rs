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
struct MusicTrack {
    track: usize,
    gain: f32,
}

#[derive(Resource, Default)]
struct MusicPlaylist {
    track: usize,
    elapsed: f32,
    morning: Option<(u32, f32)>,
    hold: f32,
}

pub(crate) struct GameAudio;

impl Plugin for GameAudio {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (choose_music, play_music)
                .chain()
                .run_if(not(resource_exists::<Curtain>)),
        )
        .add_systems(Update, sync_web_settings)
        .init_resource::<MusicPlaylist>()
        .init_resource::<AudioSettings>();
    }
}

fn fade(elapsed: f32) -> f32 {
    ((elapsed - MUSIC_DELAY) / MUSIC_FADE).clamp(0.0, 1.0)
}

/// Weather takes priority over the daily music arc. Existing music assets remain
/// full mixes, so transitions crossfade mixes without introducing sound effects.
fn mood(minute: u32, rain: f32, cloud: f32) -> usize {
    if rain > 0.1 || cloud > 0.6 {
        5
    } else if minute >= 1200 {
        2
    } else if minute >= 1020 {
        1
    } else if minute < 480 {
        4
    } else {
        0
    }
}

fn choose_music(
    time: Res<Time>,
    farm: Option<Res<crate::farm::Farm>>,
    mut playlist: ResMut<MusicPlaylist>,
) {
    playlist.elapsed += time.delta_secs().min(0.1);
    let Some(farm) = farm else { return };
    let now = time.elapsed_secs();
    let start = match playlist.morning {
        Some((day, start)) if day == farm.day() => start,
        _ => {
            playlist.morning = Some((farm.day(), now));
            now
        }
    };
    let weather = crate::weather::at(time.elapsed_secs_wrapped());
    let next = mood(
        crate::world::minutes(now - start),
        weather.rain,
        weather.cloud,
    );
    playlist.hold = (playlist.hold - time.delta_secs().min(0.1)).max(0.0);
    if next != playlist.track && playlist.hold == 0.0 {
        playlist.track = next;
        playlist.hold = MUSIC_FADE + 1.0;
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn play_music(
    mut commands: Commands,
    time: Res<Time>,
    server: Res<AssetServer>,
    settings: Res<AudioSettings>,
    playlist: Res<MusicPlaylist>,
    mut tracks: Query<(Entity, &mut MusicTrack, Option<&mut AudioSink>)>,
) {
    if playlist.elapsed < MUSIC_DELAY {
        return;
    }
    let mut present = false;
    let step = time.delta_secs().min(0.1) / MUSIC_FADE;
    for (entity, mut track, sink) in &mut tracks {
        let active = track.track == playlist.track;
        present |= active;
        track.gain = if active {
            (track.gain + step).min(1.0)
        } else {
            (track.gain - step).max(0.0)
        };
        if let Some(mut sink) = sink {
            sink.set_volume(Volume::Linear(
                settings.music * settings.master * track.gain * fade(playlist.elapsed),
            ));
        }
        if !active && track.gain == 0.0 {
            commands.entity(entity).despawn();
        }
    }
    if !present {
        commands.spawn((
            MusicTrack {
                track: playlist.track,
                gain: 0.0,
            },
            AudioPlayer::new(server.load(MUSIC[playlist.track])),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
}

#[cfg(target_arch = "wasm32")]
struct WebTrack {
    track: usize,
    player: web_sys::HtmlAudioElement,
    gain: f32,
    retry: f32,
}

/// HTML audio keeps streaming and decoding on the browser's audio thread.
#[cfg(target_arch = "wasm32")]
fn play_music(
    time: Res<Time<bevy::time::Real>>,
    settings: Res<AudioSettings>,
    playlist: Res<MusicPlaylist>,
    mut players: Local<Vec<WebTrack>>,
) {
    if playlist.elapsed < MUSIC_DELAY {
        return;
    }
    if !players.iter().any(|p| p.track == playlist.track) {
        if let Ok(player) =
            web_sys::HtmlAudioElement::new_with_src(&format!("assets/{}", MUSIC[playlist.track]))
        {
            player.set_loop(true);
            player.set_volume(0.0);
            players.push(WebTrack {
                track: playlist.track,
                player,
                gain: 0.0,
                retry: 0.0,
            });
        }
    }
    let dt = time.delta_secs().min(0.1);
    for track in players.iter_mut() {
        let active = track.track == playlist.track;
        track.gain = if active {
            (track.gain + dt / MUSIC_FADE).min(1.0)
        } else {
            (track.gain - dt / MUSIC_FADE).max(0.0)
        };
        track.player.set_volume(f64::from(
            settings.music * settings.master * track.gain * fade(playlist.elapsed),
        ));
        track.retry -= dt;
        // A track whose file the host refused still counts as playing, but never will.
        let refused =
            track.player.network_state() == web_sys::HtmlMediaElement::NETWORK_NO_SOURCE;
        if (refused || track.player.paused()) && track.gain > 0.0 && track.retry <= 0.0 {
            if refused {
                track.player.load();
            }
            let _ = track.player.play();
            track.retry = if refused { 10.0 } else { 1.0 };
        }
        if !active && track.gain == 0.0 {
            let _ = track.player.pause();
        }
    }
    players.retain(|p| p.track == playlist.track || p.gain > 0.0);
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
    fn music_follows_daylight_and_weather() {
        assert_eq!(mood(360, 0.0, 0.0), 4);
        assert_eq!(mood(480, 0.0, 0.0), 0);
        assert_eq!(mood(1020, 0.0, 0.0), 1);
        assert_eq!(mood(1200, 0.0, 0.0), 2);
        assert_eq!(mood(1200, 0.2, 0.0), 5);
        assert_eq!(mood(720, 0.0, 0.8), 5);
    }

    #[test]
    fn music_waits_then_fades_in() {
        assert_eq!(fade(0.0), 0.0);
        assert_eq!(fade(MUSIC_DELAY), 0.0);
        assert_eq!(fade(MUSIC_DELAY + MUSIC_FADE * 0.5), 0.5);
        assert_eq!(fade(60.0), 1.0);
    }
}
