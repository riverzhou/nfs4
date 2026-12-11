use std::sync::Arc;

use nfs4_audio::{pan_gains, AudioCommand, AudioEvent, EventQueue, Mixer, Sample, Voice};

fn stereo(value: f32, frames: usize) -> Sample {
    Sample::new(vec![value; frames * 2]).unwrap()
}

#[test]
fn silent_mixer_stays_silent_and_advances_clock() {
    let mut mixer = Mixer::new();
    let mut out = vec![0.5f32; 64];
    mixer.render(&mut out);
    assert!(out.iter().all(|s| *s == 0.0));
    assert_eq!(mixer.frame_clock, 32);
}

#[test]
fn gain_and_hard_left_pan() {
    let mut mixer = Mixer::new();
    let mut v = Voice::new(Arc::new(stereo(0.5, 1)));
    v.gain = 0.5;
    v.pan = -1.0;
    mixer.add(v);
    let mut out = vec![0.0f32; 2];
    mixer.render(&mut out);
    assert!((out[0] - 0.25).abs() < 1e-6, "left = {}", out[0]);
    assert!(out[1].abs() < 1e-6, "right = {}", out[1]);
}

#[test]
fn centre_pan_is_equal_power() {
    let (l, r) = pan_gains(0.0);
    assert!((l - r).abs() < 1e-6);
    assert!((l * l + r * r - 1.0).abs() < 1e-6);
}

#[test]
fn loop_keeps_voice_alive() {
    let mut mixer = Mixer::new();
    let mut v = Voice::new(Arc::new(stereo(0.1, 4)));
    v.looping = true;
    mixer.add(v);
    let mut out = vec![0.0f32; 64];
    mixer.render(&mut out);
    assert_eq!(mixer.voices().len(), 1, "looping voice must stay");
}

#[test]
fn non_looping_voice_stops_at_end() {
    let mut mixer = Mixer::new();
    mixer.add(Voice::new(Arc::new(stereo(0.1, 2))));
    let mut out = vec![0.0f32; 32];
    mixer.render(&mut out);
    assert!(mixer.voices().is_empty());
}

#[test]
fn double_rate_finishes_in_half_frames() {
    let mut mixer = Mixer::new();
    let mut v = Voice::new(Arc::new(stereo(0.1, 8)));
    v.rate = 2.0;
    mixer.add(v);
    let mut out = vec![0.0f32; 20]; // 10 stereo frames
    mixer.render(&mut out);
    assert!(mixer.voices().is_empty());
}

#[test]
fn events_pop_only_when_due() {
    let mut q = EventQueue::new();
    q.push(AudioEvent {
        at_frame: 100,
        command: AudioCommand::StopAll,
    });
    q.push(AudioEvent {
        at_frame: 50,
        command: AudioCommand::Play {
            name: "engine".into(),
            gain: 1.0,
            pan: 0.0,
            looping: true,
        },
    });
    assert_eq!(q.pop_due(49).len(), 0);
    assert_eq!(q.pop_due(50).len(), 1);
    assert_eq!(q.pop_due(1000).len(), 1);
    assert!(q.is_empty());
}

#[test]
fn loop_range_is_validated() {
    let sample = Sample::from_mono(&[0.0; 10]).unwrap();
    assert!(sample.clone().with_loop(2, 5).is_ok());
    assert!(sample.with_loop(5, 2).is_err());
}
