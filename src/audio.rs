//! Android için prosedürel, dosya varlığı gerektirmeyen oyun sesleri.
//! Web sürümü kendi Web Audio sentezleyicisini kullanmaya devam eder.
use macroquad::audio::{self, PlaySoundParams, Sound};
use std::cell::RefCell;

const RATE: u32 = 22_050;
const NOTES: [f32; 8] = [523.25, 587.33, 659.25, 783.99, 880.0, 1046.5, 1174.66, 1318.51];
const TUNE: [usize; 16] = [0, 2, 3, 5, 4, 3, 2, 4, 3, 5, 6, 7, 5, 4, 3, 1];

#[derive(Clone, Copy)]
struct Tone {
    start: f32,
    length: f32,
    from: f32,
    to: f32,
    volume: f32,
    shape: u8, // 0 sine, 1 triangle, 2 square, 3 saw
}

impl Tone {
    fn new(from: f32, length: f32, volume: f32, shape: u8) -> Self {
        Self { start: 0.0, length, from, to: from, volume, shape }
    }
    fn at(mut self, start: f32) -> Self { self.start = start; self }
    fn slide(mut self, to: f32) -> Self { self.to = to; self }
}

fn oscillator(phase: f32, shape: u8) -> f32 {
    let p = phase.fract();
    match shape {
        1 => 1.0 - 4.0 * (p - 0.5).abs(),
        2 => if p < 0.5 { 1.0 } else { -1.0 },
        3 => 2.0 * p - 1.0,
        _ => (phase * std::f32::consts::TAU).sin(),
    }
}

fn wav(tones: &[Tone], seconds: f32) -> Vec<u8> {
    let count = (RATE as f32 * seconds) as usize;
    let mut pcm = Vec::with_capacity(count * 2);
    for i in 0..count {
        let time = i as f32 / RATE as f32;
        let mut mixed = 0.0f32;
        for tone in tones {
            let local = time - tone.start;
            if local < 0.0 || local >= tone.length { continue; }
            let progress = local / tone.length;
            let freq = tone.from + (tone.to - tone.from) * progress;
            let attack = (local / 0.008).min(1.0);
            let release = ((tone.length - local) / 0.045).min(1.0);
            let phase = (tone.from + freq) * 0.5 * local;
            mixed += oscillator(phase, tone.shape) * tone.volume * attack * release;
        }
        let sample = (mixed.clamp(-0.92, 0.92) * i16::MAX as f32) as i16;
        pcm.extend_from_slice(&sample.to_le_bytes());
    }
    let data_len = pcm.len() as u32;
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&RATE.to_le_bytes());
    out.extend_from_slice(&(RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(&pcm);
    out
}

fn pack_note(pack: usize, note: usize) -> Vec<u8> {
    let f = NOTES[note];
    let tones = match pack {
        1 => vec![
            Tone::new(f * 2.0, 0.9, 0.075, 0),
            Tone::new(f * 5.52, 0.35, 0.025, 0),
        ],
        2 => vec![
            Tone::new(f / 2.0, 0.7, 0.16, 1),
            Tone::new(f, 0.4, 0.06, 0),
            Tone::new(f * 1.5, 0.2, 0.015, 0),
        ],
        3 => vec![
            Tone::new(f, 0.09, 0.06, 2),
            Tone::new(f * 2.0, 0.08, 0.035, 2).at(0.05),
        ],
        _ => vec![
            Tone::new(f, 0.5, 0.17, 0),
            Tone::new(f * 5.4, 0.06, 0.035, 0),
            Tone::new(f / 2.0, 0.22, 0.04, 1),
        ],
    };
    wav(&tones, if pack == 1 { 0.95 } else { 0.75 })
}

fn preview_wav(pack: usize) -> Vec<u8> {
    let mut tones = Vec::new();
    for (i, note) in [0usize, 2, 3, 5, 4, 3].iter().enumerate() {
        let f = NOTES[*note];
        let at = i as f32 * 0.14;
        match pack {
            1 => {
                tones.push(Tone::new(f * 2.0, 0.72, 0.075, 0).at(at));
                tones.push(Tone::new(f * 5.52, 0.28, 0.025, 0).at(at));
            }
            2 => {
                tones.push(Tone::new(f / 2.0, 0.55, 0.16, 1).at(at));
                tones.push(Tone::new(f, 0.32, 0.06, 0).at(at));
            }
            3 => tones.push(Tone::new(f, 0.09, 0.06, 2).at(at)),
            _ => {
                tones.push(Tone::new(f, 0.42, 0.17, 0).at(at));
                tones.push(Tone::new(f / 2.0, 0.2, 0.04, 1).at(at));
            }
        }
    }
    wav(&tones, 1.35)
}

fn effect(id: usize) -> Vec<u8> {
    let t = match id {
        0 => vec![Tone::new(660.0, 0.07, 0.16, 0).slide(500.0)],
        1 => vec![Tone::new(170.0, 0.2, 0.12, 1).slide(340.0), Tone::new(400.0, 0.3, 0.035, 0).slide(2400.0)],
        3 => vec![Tone::new(1318.5, 0.14, 0.10, 0), Tone::new(1760.0, 0.24, 0.09, 0).at(0.07)],
        4 => vec![Tone::new(280.0, 0.18, 0.24, 1).slide(140.0)],
        5 => vec![Tone::new(494.0, 0.12, 0.20, 1), Tone::new(494.0, 0.12, 0.20, 1).at(0.17)],
        6 => [523.25, 659.25, 783.99, 1046.5, 1318.5].iter().enumerate()
            .map(|(i, f)| Tone::new(*f, 0.55, 0.17, 1).at(i as f32 * 0.09))
            .chain([Tone::new(1567.98, 1.1, 0.11, 0).at(0.48), Tone::new(261.63, 1.3, 0.10, 0).at(0.45)])
            .collect(),
        7 => [392.0, 329.63, 261.63].iter().enumerate()
            .map(|(i, f)| Tone::new(*f, 0.36, 0.20, 1).at(i as f32 * 0.17).slide(*f * 0.94))
            .collect(),
        8 => (0..7).map(|i| Tone::new(660.0 + i as f32 * 210.0, 0.25, 0.09, 0).at(i as f32 * 0.045)).collect(),
        9 => vec![Tone::new(987.77, 0.10, 0.15, 0), Tone::new(1318.5, 0.32, 0.15, 0).at(0.08)],
        _ => vec![Tone::new(180.0, 0.17, 0.11, 3).slide(130.0)],
    };
    let end = t.iter().map(|x| x.start + x.length).fold(0.25f32, f32::max) + 0.04;
    wav(&t, end)
}

fn music_wav() -> Vec<u8> {
    let chords = [
        [261.63, 329.63, 392.0],
        [220.0, 261.63, 329.63],
        [174.61, 220.0, 261.63],
        [196.0, 246.94, 293.66],
    ];
    let mut tones = Vec::new();
    for (bar, chord) in chords.iter().enumerate() {
        for (i, f) in chord.iter().enumerate() {
            tones.push(Tone::new(*f, 3.6, 0.022, 0).at(bar as f32 * 3.6));
            let _ = i;
        }
        if bar % 2 == 1 {
            tones.push(Tone::new(NOTES[(bar * 3) % NOTES.len()], 1.1, 0.025, 0).at(bar as f32 * 3.6 + 1.6));
        }
    }
    wav(&tones, 14.4)
}

struct NativeAudio {
    packs: Vec<Vec<Option<Sound>>>,
    effects: Vec<Option<Sound>>,
    previews: Vec<Option<Sound>>,
    music: Option<Sound>,
    engine: Option<Sound>,
    active_pack: usize,
    sound_on: bool,
    music_on: bool,
    music_playing: bool,
    engine_cars: usize,
    engine_playing: bool,
}

thread_local! {
    static AUDIO: RefCell<Option<NativeAudio>> = RefCell::new(None);
}

pub async fn init() {
    let mut packs = Vec::new();
    let mut previews = Vec::new();
    for pack in 0..4 {
        let mut notes = Vec::new();
        for note in 0..NOTES.len() {
            notes.push(audio::load_sound_from_bytes(&pack_note(pack, note)).await.ok());
        }
        packs.push(notes);
        previews.push(audio::load_sound_from_bytes(&preview_wav(pack)).await.ok());
    }
    let mut effects = Vec::new();
    for id in 0..11 {
        if id == 2 {
            effects.push(None);
        } else {
            effects.push(audio::load_sound_from_bytes(&effect(id)).await.ok());
        }
    }
    let music = audio::load_sound_from_bytes(&music_wav()).await.ok();
    let engine_wav = wav(&[
        Tone::new(92.0, 1.2, 0.16, 3),
        Tone::new(139.0, 1.2, 0.08, 1),
    ], 1.2);
    let engine = audio::load_sound_from_bytes(&engine_wav).await.ok();
    AUDIO.with(|slot| {
        *slot.borrow_mut() = Some(NativeAudio {
            packs, effects, previews, music, engine, active_pack: 0,
            sound_on: true, music_on: true, music_playing: false,
            engine_cars: 0, engine_playing: false,
        });
    });
    set_audio(true, true);
}

pub fn sound(id: usize, step: u32) {
    AUDIO.with(|slot| {
        let slot = slot.borrow();
        let Some(state) = slot.as_ref() else { return };
        if !state.sound_on { return; }
        if id == 2 {
            let note = TUNE[step as usize % TUNE.len()];
            if let Some(Some(sound)) = state.packs.get(state.active_pack).and_then(|p| p.get(note)) {
                audio::play_sound_once(sound);
            }
        } else if let Some(Some(sound)) = state.effects.get(id) {
            audio::play_sound_once(sound);
        }
    });
}

pub fn set_audio(sound_on: bool, music_on: bool) {
    AUDIO.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(state) = slot.as_mut() else { return };
        state.sound_on = sound_on;
        state.music_on = music_on;
        if let Some(music) = state.music.as_ref() {
            if music_on && !state.music_playing {
                audio::play_sound(music, PlaySoundParams { looped: true, volume: 0.45 });
                state.music_playing = true;
            } else if !music_on && state.music_playing {
                audio::stop_sound(music);
                state.music_playing = false;
            }
        }
        if !sound_on && state.engine_playing {
            if let Some(engine) = state.engine.as_ref() { audio::stop_sound(engine); }
            state.engine_playing = false;
            state.engine_cars = 0;
        }
    });
}

pub fn set_pack(pack: usize) {
    AUDIO.with(|slot| {
        if let Some(state) = slot.borrow_mut().as_mut() {
            state.active_pack = pack.min(3);
        }
    });
}

pub fn preview(pack: usize) {
    AUDIO.with(|slot| {
        let slot = slot.borrow();
        let Some(state) = slot.as_ref() else { return };
        if state.sound_on {
            if let Some(Some(sound)) = state.previews.get(pack) { audio::play_sound_once(sound); }
        }
    });
}

pub fn engine(cars: usize) {
    AUDIO.with(|slot| {
        let mut slot = slot.borrow_mut();
        let Some(state) = slot.as_mut() else { return };
        let wanted = if state.sound_on { cars.min(5) } else { 0 };
        if wanted == state.engine_cars { return; }
        if wanted == 0 {
            if let Some(engine) = state.engine.as_ref() {
                if state.engine_playing { audio::stop_sound(engine); }
            }
            state.engine_playing = false;
            state.engine_cars = 0;
        } else if let Some(engine) = state.engine.as_ref() {
            let volume = (0.18 + wanted as f32 * 0.06).min(0.48);
            if state.engine_playing {
                audio::set_sound_volume(engine, volume);
            } else {
                audio::play_sound(engine, PlaySoundParams { looped: true, volume });
                state.engine_playing = true;
            }
            state.engine_cars = wanted;
        }
    });
}
