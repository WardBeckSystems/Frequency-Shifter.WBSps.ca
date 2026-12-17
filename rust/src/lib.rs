// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M428, the Frequency Shifter: moves every frequency of the input by the same number of hertz (not a pitch shift:
//! the harmonics stop being harmonic). A few hertz up calms a ringing PA, a pass-by sounds like one, large shifts are
//! an effect.
//!
//! A free number in the M42x range (DSP Modules Audit 2026-12-13, 2026|59, item 3.4, XTM.WBSps.ca#141; user,
//! 2026-12-13: "use WBS catalogue model numbers", "each deserves its own repo"). This repo's DSP, wrapped as an insert
//! by Ward-Beck-Plugin-Core (`inserts/src/repo_modules.rs`) and run by the Audio Tap's racks; the face stands in the
//! XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).
//!
//! The signal, per channel:
//!
//! 1. The analytic signal: two chains of four first-order-in-z² all-pass sections whose outputs are 90° apart from
//!    about 15 Hz to 0.45 × the rate (a 90° phase-difference network: I and Q). The coefficients are the published
//!    polyphase IIR Hilbert pair (Niemitalo, 2001), each section y[n] = a² (x[n] + y[n − 2]) − x[n − 2], the I chain
//!    one sample later.
//! 2. The shift: out = I cos ωt + Q sin ωt (Q lags I by 90°), ω = 2π SHIFT (−2000 … +2000 Hz, 0.01 Hz steps): one sideband, the other
//!    cancelled (the image, at least 40 dB down across the speech band).
//! 3. The oscillator: a quadrature pair rotated each sample, renormalised every block. Why: no drift, no table.
//! 4. The output: (1 − MIX) × the input + MIX × the shifted (MIX 0 … 100 %).
//!
//! IN out: straight through.

use serde_json::{json, Map, Value};

// The ranges of the controls (lowest, highest). Why: `set` checks each against them, and the face draws them.
/// The range of SHIFT, Hz.
pub const SHIFT_HZ: (f32, f32) = (-2000.0, 2000.0);
/// The range of MIX, %: 0 dry, 100 wet.
pub const MIX_PCT: (f32, f32) = (0.0, 100.0);

/// The all-pass coefficients of the two chains (a, before squaring). Why: 90° apart over the audio band.
const A_I: [f64; 4] = [0.692_387_851_334_623_8, 0.936_065_432_295_9, 0.988_229_522_686_0, 0.998_748_845_273_7];
const A_Q: [f64; 4] = [0.402_192_116_242_6, 0.856_171_088_242_0, 0.972_290_954_565_1, 0.995_288_479_127_8];

/// Why: a flag setting, checked (the insert grammar of Ward-Beck-Plugin-Core).
fn flag(k: &str, v: &Value) -> Result<bool, String> {
    v.as_bool().ok_or_else(|| format!("{k} must be true or false"))
}

/// Why: a number setting, checked against the panel's range.
fn num(k: &str, v: &Value, (lo, hi): (f32, f32)) -> Result<f32, String> {
    let x = v.as_f64().ok_or_else(|| format!("{k} must be a number"))? as f32;
    if !(lo..=hi).contains(&x) {
        return Err(format!("{k} must be {lo} … {hi}"));
    }
    Ok(x)
}

/// One chain of four all-pass sections in z², with its state. Why: I and Q each one.
#[derive(Clone, Copy, Default)]
struct Chain {
    a2: [f64; 4],
    /// per section: x[n−1], x[n−2], y[n−1], y[n−2]
    s: [[f64; 4]; 4],
}

impl Chain {
    fn new(a: &[f64; 4]) -> Chain {
        Chain { a2: a.map(|v| v * v), s: [[0.0; 4]; 4] }
    }
    #[inline]
    fn run(&mut self, mut x: f64) -> f64 {
        for (k, st) in self.s.iter_mut().enumerate() {
            let y = self.a2[k] * (x + st[3]) - st[1];
            *st = [x, st[0], y, st[2]];
            x = y;
        }
        x
    }
}

/// The 90° network of one channel: the two chains and the I chain's one-sample delay.
#[derive(Clone, Copy)]
struct Hilbert {
    i: Chain,
    q: Chain,
    z: f64,
}

impl Hilbert {
    fn new() -> Hilbert {
        Hilbert { i: Chain::new(&A_I), q: Chain::new(&A_Q), z: 0.0 }
    }
    /// Gives (I, Q) of `x`.
    #[inline]
    fn run(&mut self, x: f64) -> (f64, f64) {
        let i = self.z;
        self.z = self.i.run(x);
        (i, self.q.run(x))
    }
}

/// The M428: its controls, the networks, the oscillator.
pub struct M428 {
    insert: bool,
    shift_hz: f32,
    mix_pct: f32,
    nets: Vec<Hilbert>,
    /// the oscillator: (cos, sin) of ωt
    osc: (f64, f64),
}

impl Default for M428 {
    fn default() -> M428 {
        M428::new()
    }
}

impl M428 {
    /// In, SHIFT +5 Hz, MIX 100 %. Why: the feedback calmer, the first use on a job.
    pub fn new() -> M428 {
        M428 { insert: true, shift_hz: 5.0, mix_pct: 100.0, nets: Vec::new(), osc: (1.0, 0.0) }
    }

    /// Shifts `chans` (planar, in place).
    pub fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]]) {
        if sample_rate == 0 || chans.is_empty() || !self.insert {
            return;
        }
        if self.nets.len() != chans.len() {
            self.nets = vec![Hilbert::new(); chans.len()];
        }
        let w = std::f64::consts::TAU * self.shift_hz as f64 / sample_rate as f64;
        let (cw, sw) = (w.cos(), w.sin());
        let (wet, dry) = (self.mix_pct as f64 / 100.0, 1.0 - self.mix_pct as f64 / 100.0);
        let n = chans[0].len();
        for i in 0..n {
            let (c, s) = self.osc;
            for (ch, buf) in chans.iter_mut().enumerate() {
                let x = buf[i] as f64;
                let (re, im) = self.nets[ch].run(x);
                // the dry is delayed as I is not: the mix uses I, the input as the network passes it (all-pass, 0 dB)
                let y = re * c + im * s;
                buf[i] = (dry * re + wet * y) as f32;
            }
            self.osc = (c * cw - s * sw, s * cw + c * sw);
        }
        // renormalise: |osc| = 1, so rounding never grows or shrinks the shift's level
        let r = (self.osc.0 * self.osc.0 + self.osc.1 * self.osc.1).sqrt();
        self.osc = (self.osc.0 / r, self.osc.1 / r);
    }

    /// The settings, as the insert grammar has them.
    pub fn settings(&self) -> Value {
        json!({"insert": self.insert, "shift_hz": self.shift_hz, "mix_pct": self.mix_pct})
    }

    /// Changes any of the settings, each checked; nothing changes if one is wrong.
    pub fn set(&mut self, c: &Map<String, Value>) -> Result<(), String> {
        let (mut ins, mut s, mut m) = (self.insert, self.shift_hz, self.mix_pct);
        for (k, v) in c {
            match k.as_str() {
                "insert" => ins = flag(k, v)?,
                "shift_hz" => s = num(k, v, SHIFT_HZ)?,
                "mix_pct" => m = num(k, v, MIX_PCT)?,
                _ => return Err(format!("M428 has no setting '{k}'")),
            }
        }
        (self.insert, self.shift_hz, self.mix_pct) = (ins, s, m);
        Ok(())
    }

    /// The meters: `shift_hz`, `lamp` (IN).
    pub fn meters(&self) -> Value {
        json!({"shift_hz": self.shift_hz, "lamp": self.insert})
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level (dB, re 0 dBFS peak) of `hz` in `x` (48 kHz): a Hann-windowed single-bin DFT. Why: reads 1005 Hz and
    /// its image at 995 Hz apart (4 s: 0.25 Hz bins; Hann's sidelobes at 40 bins are far under −100 dB).
    fn level_db(x: &[f32], hz: f64) -> f64 {
        let n = x.len();
        let (mut re, mut im, mut wsum) = (0.0f64, 0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
            let ph = std::f64::consts::TAU * hz * i as f64 / 48000.0;
            re += w * *v as f64 * ph.cos();
            im -= w * *v as f64 * ph.sin();
            wsum += w;
        }
        20.0 * (2.0 * (re * re + im * im).sqrt() / wsum).log10()
    }

    fn shifted(m: &mut M428, hz: f64, secs: f64) -> Vec<f32> {
        let n = (48000.0 * secs) as usize;
        let mut x: Vec<f32> = (0..n).map(|i| (0.5 * (std::f64::consts::TAU * hz * i as f64 / 48000.0).sin()) as f32).collect();
        for c in x.chunks_mut(256) {
            m.process(48000, &mut [c]);
        }
        x
    }

    #[test]
    fn one_khz_shifted_up_5_hz_reads_1005_with_the_image_40_db_down() {
        // The done-when of XTM.WBSps.ca#141: a 1 kHz tone at −6 dBFS, SHIFT +5 Hz: the output is at 1005 Hz (the
        // strongest of 990 … 1010 Hz in 0.25 Hz steps, at −6 dB ± 0.1), the image at 995 Hz under −40 dB re it, and
        // what is left of 1000 Hz too.
        let mut m = M428::new();
        let y = shifted(&mut m, 1000.0, 5.0);
        let tail = &y[48000..];
        let best = (0..=80).map(|k| 990.0 + 0.25 * k as f64).max_by(|a, b| level_db(tail, *a).total_cmp(&level_db(tail, *b))).unwrap();
        assert_eq!(best, 1005.0);
        let main = level_db(tail, 1005.0);
        assert!((main + 6.02).abs() < 0.1, "{main:.2} dB");
        let image = level_db(tail, 995.0) - main;
        let carrier = level_db(tail, 1000.0) - main;
        assert!(image < -40.0 && carrier < -40.0, "image {image:.1} dB, 1 kHz {carrier:.1} dB");
    }

    #[test]
    fn image_stays_down_across_the_band_and_shifts_down() {
        // 100 Hz … 10 kHz, SHIFT −50 Hz: the wanted line at f − 50, the image (f + 50) at least 40 dB down
        let mut m = M428::new();
        m.set(json!({"shift_hz": -50.0}).as_object().unwrap()).unwrap();
        for f in [100.0, 300.0, 1000.0, 3000.0, 10000.0] {
            let y = shifted(&mut m, f, 2.0);
            let tail = &y[24000..];
            let (want, img) = (level_db(tail, f - 50.0), level_db(tail, f + 50.0));
            assert!((want + 6.02).abs() < 0.1 && img - want < -40.0, "{f} Hz: {want:.2} dB, image {:.1}", img - want);
        }
    }

    #[test]
    fn network_is_90_degrees_and_settings() {
        // the I and Q of a 2 kHz sine: equal level, a quarter turn apart (to 1.2°: the correlation under 0.02)
        let mut h = Hilbert::new();
        let (mut ii, mut qq, mut iq) = (0.0, 0.0, 0.0);
        for n in 0..48000 {
            let (i, q) = h.run((std::f64::consts::TAU * 2000.0 * n as f64 / 48000.0).sin());
            if n > 4800 {
                ii += i * i;
                qq += q * q;
                iq += i * q;
            }
        }
        assert!((ii / qq - 1.0).abs() < 1e-3 && (iq / (ii * qq).sqrt()).abs() < 0.02, "{ii} {qq} {iq}");
        let mut m = M428::new();
        assert!(m.set(json!({"shift_hz": 2500.0}).as_object().unwrap()).is_err());
        m.set(json!({"insert": false}).as_object().unwrap()).unwrap();
        let mut x = vec![0.25f32; 100];
        m.process(48000, &mut [&mut x]);
        assert!(x.iter().all(|v| *v == 0.25));
    }
}
