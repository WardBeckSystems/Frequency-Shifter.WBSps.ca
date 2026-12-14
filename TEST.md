# Test: M428 Frequency Shifter

## Automated

DSP (`rust/`, its own workspace; in the Audio Tap it is `modules/Frequency-Shifter.WBSps.ca`): `cargo test` in `rust/`, or
`cargo test -p wbs-frequency-shifter` from a workspace that patches it in. Known answers:

- **one_khz_shifted_up_5_hz_reads_1005_with_the_image_40_db_down**: the done-when of XTM.WBSps.ca#141: 1 kHz shifted +5 Hz: the strongest line of 990 … 1010 Hz (0.25 Hz steps) is 1005 Hz at −6.02 ± 0.1 dB, the image at 995 Hz and the carrier under −40 dB.
- **image_stays_down_across_the_band_and_shifts_down**: 100 Hz … 10 kHz shifted −50 Hz, the image under −40 dB.
- **network_is_90_degrees_and_settings**: I and Q equal and a quarter turn apart; ranges; IN out.

The insert wrapper and its golden file (`tests/golden/M428.json`): `cargo test -p wbs-inserts` in
Ward-Beck-Plugin-Core.

Face, from the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca), where this repo is a submodule):

```sh
node tools/module-test.mjs Frequency-Shifter.WBSps.ca
```

It runs what [test/module-test.json](test/module-test.json) lists: links, the XTM opened headless on the view, and
`/api/racks` when the Tap answers.

## By hand

Start the Audio Tap and open the XTM.

1. On an M428 pick a flow on the RECEIVER. Its output is `<source>.FreqShifted`.
2. SHIFT +5 Hz on a PA feed: the ring moves off its frequency.
3. SHIFT +200 Hz on speech: the voice goes metallic (not higher: the harmonics stop being harmonic).
4. IN off: straight through.
