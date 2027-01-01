//! Short pitch sounds. Only the controlled player's footfalls are close enough to hear.
use bevy::prelude::*;

use super::{
    Card, Kickabout,
    play::{Act, Event, Phase, Style, Timing},
};
use crate::audio::AudioSettings;
#[cfg(not(target_arch = "wasm32"))]
use crate::startup::Session;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Cue {
    Left,
    Right,
    Touch,
    Strike,
    Slide,
    Cheer,
    Whistle,
    Rewind,
}

const FILES: [&str; 8] = [
    "step-left",
    "step-right",
    "touch",
    "strike",
    "slide",
    "cheer",
    "whistle",
    "rewind",
];

#[derive(Default)]
struct Listener {
    foot: Option<(usize, u32)>,
    rewinding: bool,
    starting: bool,
}

impl Listener {
    fn hear(&mut self, game: &Kickabout, mut play: impl FnMut(Cue, f32, f32)) {
        let rewinding = game.replay.as_ref().is_some_and(|tape| tape.rewinds());
        if rewinding && !self.rewinding {
            play(Cue::Rewind, 0.31, 1.0);
        }
        self.rewinding = rewinding;
        if game.card.is_some() || game.replay.is_some() {
            self.foot = None;
            self.starting = game.card == Some(Card::Start) || game.card == Some(Card::Over);
            return;
        }
        if self.starting {
            play(Cue::Whistle, 0.16, 1.08);
            self.starting = false;
        }
        let now = &game.now;
        let body = now.bodies[now.lead];
        let step = (body.strides * 2.0) as u32;
        if now.phase == Phase::Play && body.act == Act::Move && body.velocity.length_squared() > 1.0
        {
            if let Some((who, last)) = self.foot.replace((now.lead, step))
                && who == now.lead
                && step > last
            {
                let gain = (body.velocity.length() * 0.027).min(0.16);
                let foot = if step.is_multiple_of(2) {
                    Cue::Left
                } else {
                    Cue::Right
                };
                play(foot, gain, 0.96 + (step % 5) as f32 * 0.025);
            }
        } else {
            self.foot = None;
        }
        for event in &game.happened {
            match event {
                Event::Pass | Event::Throw => play(Cue::Touch, 0.34, 1.14),
                Event::Lob => play(Cue::Strike, 0.43, 1.12),
                Event::Shot(_) if now.shot.style == Style::Header => play(Cue::Touch, 0.54, 0.87),
                Event::Shot(Timing::Gold) => play(Cue::Strike, 0.82, 0.91),
                Event::Shot(_) => play(Cue::Strike, 0.64, 1.0),
                Event::Slide(_) => play(Cue::Slide, 0.34, 0.85),
                Event::Dash(who) if *who == now.lead => play(Cue::Slide, 0.19, 1.47),
                Event::Steal(_) | Event::Block | Event::Save(_) => play(Cue::Touch, 0.42, 0.96),
                Event::Fence => play(Cue::Touch, 0.3, 0.72),
                Event::Post => play(Cue::Strike, 0.5, 1.45),
                Event::Goal(_) => play(Cue::Cheer, 0.42, 1.0),
                Event::Over => play(Cue::Whistle, 0.22, 0.94),
                Event::Foul(_) | Event::FreeKick(_) => play(Cue::Whistle, 0.18, 1.12),
                _ => {}
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
type Clip = Handle<AudioSource>;
#[cfg(target_arch = "wasm32")]
type Clip = Option<web_sys::HtmlAudioElement>;

#[derive(Resource)]
pub(super) struct Sounds {
    clips: [Clip; FILES.len()],
    listener: Listener,
}

pub(super) fn load(
    mut commands: Commands,
    #[cfg(not(target_arch = "wasm32"))] server: Res<AssetServer>,
) {
    let clips = FILES.map(|name| {
        let path = format!("audio/football/{name}.ogg");
        #[cfg(not(target_arch = "wasm32"))]
        {
            server.load(path)
        }
        #[cfg(target_arch = "wasm32")]
        {
            web_sys::HtmlAudioElement::new_with_src(&format!("assets/{path}"))
                .inspect_err(|_| warn!("Cannot load football sound {name}"))
                .ok()
        }
    });
    commands.insert_resource(Sounds {
        clips,
        listener: Listener::default(),
    });
}

#[cfg(target_arch = "wasm32")]
impl Drop for Sounds {
    fn drop(&mut self) {
        for player in self.clips.iter().flatten() {
            let _ = player.pause();
        }
    }
}

pub(super) fn play(
    game: Res<Kickabout>,
    settings: Res<AudioSettings>,
    mut sounds: ResMut<Sounds>,
    #[cfg(not(target_arch = "wasm32"))] mut commands: Commands,
) {
    let Sounds { clips, listener } = &mut *sounds;
    listener.hear(&game, |cue, level, speed| {
        let volume = level * settings.master;
        if volume <= 0.0 {
            return;
        }
        let clip = &clips[cue as usize];
        #[cfg(not(target_arch = "wasm32"))]
        commands.spawn((
            AudioPlayer::new(clip.clone()),
            PlaybackSettings::DESPAWN
                .with_volume(bevy::audio::Volume::Linear(volume))
                .with_speed(speed),
            DespawnOnExit(Session::Pitch),
        ));
        #[cfg(target_arch = "wasm32")]
        if let Some(player) = clip {
            player.set_volume(volume as f64);
            player.set_playback_rate(speed as f64);
            player.set_current_time(0.0);
            let _ = player.play();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::football::play::Level;

    #[test]
    fn a_foul_whistles_but_a_miss_has_no_ball_contact_sound() {
        let mut game = Kickabout::new(5, Level::Normal);
        let mut listener = Listener::default();
        let mut heard = Vec::new();
        game.happened = vec![Event::SlideMiss(0), Event::Foul(5)];
        listener.hear(&game, |cue, _, _| heard.push(cue));
        assert_eq!(heard, vec![Cue::Whistle]);
    }

    #[test]
    fn steps_follow_the_lead_and_pause_does_not_repeat_contacts() {
        let mut game = Kickabout::new(5, Level::Normal);
        let mut listener = Listener::default();
        let mut heard = Vec::new();
        let mut listen = |game: &Kickabout| listener.hear(game, |cue, _, _| heard.push(cue));
        game.now.bodies[0].velocity = Vec2::X * 4.0;
        listen(&game);
        game.now.bodies[0].strides = 0.6;
        listen(&game);
        listen(&game);
        game.now.bodies[0].strides = 1.1;
        listen(&game);
        game.happened = vec![Event::Slide(5), Event::Shot(Timing::Gold), Event::Goal(0)];
        listen(&game);
        game.card = Some(Card::Paused);
        listen(&game);
        assert_eq!(
            heard,
            [Cue::Right, Cue::Left, Cue::Slide, Cue::Strike, Cue::Cheer]
        );
    }
}
