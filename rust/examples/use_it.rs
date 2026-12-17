// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The M428 Frequency Shifter in a program of your own: make it, set it, give it a block of audio.

use serde_json::json;

fn main() -> Result<(), String> {
    let mut fx = wbs_frequency_shifter::M428::new();
    // 5 Hz up, all wet: calms a ringing PA
    fx.set(json!({"shift_hz": 5.0, "mix_pct": 100.0}).as_object().unwrap())?;
    // one block of 256 samples at 48 kHz, stereo: one slice for each channel, changed in place
    let (mut left, mut right) = (vec![0.1f32; 256], vec![0.1f32; 256]);
    fx.process(48_000, &mut [&mut left, &mut right]);
    println!("settings: {}", fx.settings());
    println!("meters: {}", fx.meters());
    Ok(())
}
