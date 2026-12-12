//! Pure PCM16 WAV volume scaling and embedded hitsound library (tickcount/hitsounds).

use crate::config::HitSoundKind;

const COD_WAV: &[u8] = include_bytes!("../../assets/hitsounds/cod.wav");
const BAMEWARE_WAV: &[u8] = include_bytes!("../../assets/hitsounds/bameware.wav");
const CLICK_WAV: &[u8] = include_bytes!("../../assets/hitsounds/click.wav");
const BELL_WAV: &[u8] = include_bytes!("../../assets/hitsounds/bell.wav");
const BUBBLE_WAV: &[u8] = include_bytes!("../../assets/hitsounds/bubble.wav");
const MINECRAFT_WAV: &[u8] = include_bytes!("../../assets/hitsounds/minecraft.wav");

pub fn raw_wav(kind: HitSoundKind) -> &'static [u8] {
    match kind {
        HitSoundKind::Cod => COD_WAV,
        HitSoundKind::Bameware => BAMEWARE_WAV,
        HitSoundKind::Click => CLICK_WAV,
        HitSoundKind::Bell => BELL_WAV,
        HitSoundKind::Bubble => BUBBLE_WAV,
        HitSoundKind::Minecraft => MINECRAFT_WAV,
    }
}

/// Scales the 16-bit signed PCM payload of a RIFF WAVE buffer by `volume` (`0.0..=1.0`).
/// Returns `None` if `volume` is non-finite/silent or the buffer is not a valid PCM16 WAV.
pub fn scale_wav_volume(wav: &[u8], volume: f32) -> Option<Vec<u8>> {
    if !volume.is_finite() || volume <= 0.001 || wav.len() < 44 {
        return None;
    }
    if &wav[0..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return None;
    }
    let gain = volume.clamp(0.0, 1.0);
    let mut out = wav.to_vec();
    let mut pos = 12;
    while pos + 8 <= out.len() {
        let id = [out[pos], out[pos + 1], out[pos + 2], out[pos + 3]];
        let size =
            u32::from_le_bytes([out[pos + 4], out[pos + 5], out[pos + 6], out[pos + 7]]) as usize;
        let data_start = pos + 8;
        let data_end = data_start.saturating_add(size).min(out.len());
        if &id == b"data" {
            for sample in out[data_start..data_end].as_chunks_mut::<2>().0 {
                let value = i16::from_le_bytes(*sample);
                let scaled = (f32::from(value) * gain)
                    .round()
                    .clamp(f32::from(i16::MIN), f32::from(i16::MAX))
                    as i16;
                *sample = scaled.to_le_bytes();
            }
            return Some(out);
        }
        // RIFF chunks are padded to even byte boundaries.
        pos = data_start.saturating_add(size + (size & 1));
    }
    None
}
