use super::hit_sound::{raw_wav, scale_wav_volume};
use crate::config::HitSoundKind;

#[test]
fn all_embedded_hitsounds_are_valid_pcm_wav_and_scale_volume() {
    for kind in HitSoundKind::ALL {
        let wav = raw_wav(kind);
        assert!(wav.len() > 44, "{kind:?} wav too short");
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert!(scale_wav_volume(wav, 0.0).is_none());
        assert!(scale_wav_volume(wav, f32::NAN).is_none());

        let full = scale_wav_volume(wav, 1.0).expect("full volume wav");
        let half = scale_wav_volume(wav, 0.5).expect("half volume wav");
        assert_eq!(full.len(), wav.len());
        assert_eq!(half.len(), wav.len());
    }
}

#[test]
fn volume_scaling_halves_pcm16_sample_amplitude() {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&40_u32.to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16_u32.to_le_bytes());
    wav.extend_from_slice(&[0_u8; 16]);
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&4_u32.to_le_bytes());
    wav.extend_from_slice(&1000_i16.to_le_bytes());
    wav.extend_from_slice(&(-2000_i16).to_le_bytes());

    let scaled = scale_wav_volume(&wav, 0.5).unwrap();
    let s0 = i16::from_le_bytes([scaled[44], scaled[45]]);
    let s1 = i16::from_le_bytes([scaled[46], scaled[47]]);
    assert_eq!(s0, 500);
    assert_eq!(s1, -1000);
}
