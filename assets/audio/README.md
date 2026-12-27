# Orchard Farm audio

The seven music tracks are the user's generated files, renamed and transcoded to
Ogg Vorbis at 44.1 kHz stereo, quality 4. The game starts with the daytime
campfire track; the remaining tracks are kept in the playlist table in
`src/audio.rs` for future track rotation.

The eight mono Ogg Vorbis clips in `football/` were generated with Sound and edited for the match. Master controls their volume independently of Music.

The files in `sfx/` are no longer loaded; most are from
[BlipBoom Retro SFX](https://anyoneplaying.com/en/tools/free-sound-effects) (CC0 1.0), and
`sea_*`, `hull_creak`, `gull` and `fish_*` were synthesised for this game.
