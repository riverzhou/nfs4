use std::sync::Arc;

use nfs4_audio::device::AudioState;
use nfs4_audio::{AudioCommand, AudioEvent, Sample};

#[test]
fn event_starts_exactly_at_its_frame() {
    let mut state = AudioState::new(48_000);
    let sample = Arc::new(Sample::new(vec![0.5f32; 2]).unwrap());
    state.add_clip("tick", sample);
    state.push(AudioEvent {
        at_frame: 5,
        command: AudioCommand::Play {
            name: "tick".into(),
            gain: 1.0,
            pan: 0.0,
            looping: false,
        },
    });
    let out = state.process(10).to_vec();
    for frame in 0..5 {
        assert!(out[frame * 2].abs() < 1e-6, "frame {frame} must be silent");
    }
    let (l, _) = nfs4_audio::pan_gains(0.0);
    let expected = 0.5 * l;
    assert!(
        (out[5 * 2] - expected).abs() < 1e-5,
        "frame 5 = {}, expected {expected}",
        out[5 * 2]
    );
}

#[test]
fn late_event_keeps_previous_audio() {
    let mut state = AudioState::new(48_000);
    state.add_clip("a", Arc::new(Sample::new(vec![0.25f32; 2]).unwrap()));
    state.add_clip("b", Arc::new(Sample::new(vec![0.5f32; 2]).unwrap()));
    state.push(AudioEvent {
        at_frame: 0,
        command: AudioCommand::Play {
            name: "a".into(),
            gain: 1.0,
            pan: 0.0,
            looping: true,
        },
    });
    state.process(4);
    state.push(AudioEvent {
        at_frame: 6,
        command: AudioCommand::Play {
            name: "b".into(),
            gain: 1.0,
            pan: 0.0,
            looping: true,
        },
    });
    let out = state.process(10).to_vec();
    let (l, _) = nfs4_audio::pan_gains(0.0);
    // Before the boundary only "a" is audible, after it both mix.
    assert!((out[0] - 0.25 * l).abs() < 1e-5);
    assert!((out[8 * 2] - 0.75 * l).abs() < 1e-5);
}
