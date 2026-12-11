use nfs4_audio::bank::pcm_to_sample;

#[test]
fn mono_is_duplicated_to_stereo() {
    let pcm = [0, 16384, -16384, 32767];
    let s = pcm_to_sample(&pcm, 1, 8000, 8000, 0, 0).unwrap();
    assert_eq!(s.len(), 4);
    for i in 0..s.len() {
        assert_eq!(s.frames[i * 2], s.frames[i * 2 + 1]);
    }
}

#[test]
fn stereo_order_is_preserved() {
    let pcm = [32767i16, -32768, 1000, 2000];
    let s = pcm_to_sample(&pcm, 2, 8000, 8000, 0, 0).unwrap();
    assert_eq!(s.len(), 2);
    assert!((s.frames[0] - 1.0).abs() < 1e-4);
    assert!((s.frames[1] + 1.0).abs() < 1e-4);
    assert!((s.frames[2] - 1000.0 / 32768.0).abs() < 1e-4);
}

#[test]
fn resampling_scales_length_and_loops() {
    let frames = 800usize; // 0.1 s at 8 kHz
    let pcm: Vec<i16> = (0..frames).map(|i| (i % 100) as i16).collect();
    let s = pcm_to_sample(&pcm, 1, 8000, 48000, 100, 400).unwrap();
    assert_eq!(s.len(), frames * 6);
    assert_eq!(s.loop_start, 600);
    assert_eq!(s.loop_end, 2400);
}

#[test]
fn zero_rate_is_rejected() {
    assert!(pcm_to_sample(&[0i16; 8], 1, 0, 48000, 0, 0).is_err());
}

#[test]
fn empty_pcm_is_rejected() {
    assert!(pcm_to_sample(&[], 1, 8000, 48000, 0, 0).is_err());
}
