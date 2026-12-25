use macroquad::audio::{load_sound_from_bytes, Sound};
use std::f32::consts::PI;

fn make_wav(samples: &[f32], sample_rate: u32) -> Vec<u8> {
    let num_samples = samples.len() as u32;
    let data_size = num_samples * 2;
    let file_size = 36 + data_size;
    let mut buf = Vec::with_capacity(file_size as usize + 8);

    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&file_size.to_le_bytes());
    buf.extend_from_slice(b"WAVE");

    buf.extend_from_slice(b"fmt ");
    buf.extend_from_slice(&16u32.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&1u16.to_le_bytes());
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2u16.to_le_bytes());
    buf.extend_from_slice(&16u16.to_le_bytes());

    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_size.to_le_bytes());

    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        buf.extend_from_slice(&v.to_le_bytes());
    }

    buf
}

fn synth_shoot() -> Vec<f32> {
    let sr = 44100;
    let dur = 0.08;
    let n = (sr as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let env = (1.0 - t / dur).powi(2);
        let freq = 1800.0 * (1.0 - t / dur * 0.7);
        let saw = (t * freq).fract() * 2.0 - 1.0;
        let noise = (i as f32 * 12.9898).sin() * 0.3;
        out[i] = (saw * 0.5 + noise) * env * 0.55;
    }
    out
}

fn synth_explode() -> Vec<f32> {
    let sr = 44100;
    let dur = 0.45;
    let n = (sr as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    let mut phase = 0.0f32;
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let env = (1.0 - t / dur).powf(1.5);
        let noise = ((i as f32 * 78.233).sin() * 43758.5453).fract() * 2.0 - 1.0;
        phase += 60.0 * (1.0 - t / dur * 0.8) / sr as f32;
        let sub = (phase * 2.0 * PI).sin() * 0.6;
        let crack = noise * (1.0 - t / dur * 3.0).max(0.0) * 0.5;
        out[i] = (sub + crack) * env * 0.7;
    }
    out
}

fn synth_hit() -> Vec<f32> {
    let sr = 44100;
    let dur = 0.12;
    let n = (sr as f32 * dur) as usize;
    let mut out = vec![0.0; n];
    for i in 0..n {
        let t = i as f32 / sr as f32;
        let env = (1.0 - t / dur).powi(3);
        let f = 400.0 + 800.0 * (1.0 - t / dur);
        out[i] = ((t * f).fract() * 2.0 - 1.0) * env * 0.45;
    }
    out
}

fn synth_music_loop() -> Vec<f32> {
    let sr = 44100u32;
    let bpm = 160.0f32;
    let beat_dur = 60.0 / bpm;
    let total_beats = 16.0;
    let dur = beat_dur * total_beats;
    let n = (sr as f32 * dur) as usize;
    let mut out = vec![0.0; n];

    let bass_pattern = [0.0, 0.0, 3.0, 0.0, 5.0, 0.0, 3.0, 0.0, 0.0, 0.0, 7.0, 0.0, 5.0, 0.0, 3.0, 0.0];
    let lead_pattern = [12.0, 12.0, 15.0, 12.0, 17.0, 15.0, 12.0, 10.0, 12.0, 12.0, 15.0, 17.0, 19.0, 17.0, 15.0, 12.0];

    for i in 0..n {
        let t = i as f32 / sr as f32;
        let beat = t / beat_dur;
        let beat_idx = (beat.floor() as usize) % 16;
        let beat_frac = beat.fract();

        let kick_env = if beat_frac < 0.12 { (1.0 - beat_frac / 0.12).powi(2) } else { 0.0 };
        let kick_phase = t * 55.0 * 2.0 * PI;
        let kick = kick_phase.sin() * kick_env * 0.5;

        let snare_env = if (beat_idx % 4 == 1 || beat_idx % 4 == 3) && beat_frac < 0.1 {
            (1.0 - beat_frac / 0.1).powi(2)
        } else { 0.0 };
        let snare_noise = ((i as f32 * 45.123).sin() * 43758.5453).fract() * 2.0 - 1.0;
        let snare = snare_noise * snare_env * 0.35;

        let bass_note = bass_pattern[beat_idx];
        let bass_freq = 55.0 * 2.0f32.powf(bass_note / 12.0);
        let bass_phase = t * bass_freq * 2.0 * PI;
        let bass = (bass_phase.sin() * 0.5 + (bass_phase * 2.0).sin() * 0.25) * 0.45;

        let lead_note = lead_pattern[beat_idx];
        let lead_freq = 220.0 * 2.0f32.powf(lead_note / 12.0);
        let lead_phase = t * lead_freq;
        let lead = ((lead_phase.fract() * 2.0 - 1.0) * 0.35) * 0.35;

        out[i] = (kick + snare + bass + lead).clamp(-1.0, 1.0) * 0.8;
    }

    out
}

pub async fn init_audio() -> (Option<Sound>, Option<Sound>, Option<Sound>, Option<Sound>) {
    let shoot_wav = make_wav(&synth_shoot(), 44100);
    let explode_wav = make_wav(&synth_explode(), 44100);
    let hit_wav = make_wav(&synth_hit(), 44100);
    let music_wav = make_wav(&synth_music_loop(), 44100);

    let shoot = load_sound_from_bytes(&shoot_wav).await.ok();
    let explode = load_sound_from_bytes(&explode_wav).await.ok();
    let hit = load_sound_from_bytes(&hit_wav).await.ok();
    let music = load_sound_from_bytes(&music_wav).await.ok();

    (shoot, explode, hit, music)
}
