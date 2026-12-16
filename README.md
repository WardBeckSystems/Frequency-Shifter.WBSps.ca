# M428 Frequency Shifter

A frequency shifter for the Ward-Beck XTM and the Ward-Beck Audio Tap: every frequency of the input moved by the same number of hertz (one sideband; not a pitch shift). A few hertz up calms a ringing PA, a pass-by sounds like one, large shifts are an effect.

A free number in the M42x range. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.4
([XTM.WBSps.ca#141](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/141)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| SHIFT      | −2000 … +2000 Hz | the big knob in 10 Hz steps, ▲ ▼ keys of 1, 0.1 and 0.01 Hz (default +5) |
| MIX        | 0 … 100 % | dry … wet |

Meters: `shift_hz`, `lamp`.

## How it works

1. The analytic signal: two chains of four all-pass sections in z², 90° apart over the audio band (the published polyphase IIR Hilbert pair).
2. The shift: I cos ωt + Q sin ωt: one sideband, the image cancelled.
3. A quadrature oscillator rotated each sample, renormalised each block.

## Layout

- `rust/`: the DSP, crate `wbs-frequency-shifter` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M428`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M428`, `M428.2` …, output
  `<source>.FreqShifted`).
- `web/M428.ts`: the face, for the XTM.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
