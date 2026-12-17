# M428 Frequency Shifter

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M428 Frequency Shifter** | MOVES ALL FREQUENCIES BY THE SAME HERTZ | [#reverb-3](https://xtm.wbsps.ca/#reverb-3) | new module | [wbs-frequency-shifter](https://github.com/WardBeckSystems/M428-Frequency-Shifter.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

A frequency shifter for the Ward-Beck XTM and the Ward-Beck Audio Tap: every frequency of the input moved by the same number of hertz (one sideband; not a pitch shift). A few hertz up calms a ringing PA, a pass-by sounds like one, large shifts are an effect.

A free number in the M42x range. From the DSP Modules Audit of 2026-12-13 (2026|59), item 3.4
([XTM.WBSps.ca#141](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/141)); it stands in the XTM's REVERB bucket 3 (EFFECTS ▸ REVERB).

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M428 Frequency Shifter" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: REVERB in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M428 for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#reverb-3](https://xtm.wbsps.ca/#reverb-3). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PUSH the bottom screw.
2. PICK the source at RECEIVER.
3. PUSH the screw again to close it.
4. TURN SHIFT for steps of 10 Hz.
5. PUSH a FINE key for small steps.
6. TURN MIX to WET.
7. LISTEN to the .FreqShifted flow at an M470W.
<!-- /made:use -->

The red screen shows the exact shift.

- A few hertz up calms a ringing PA. The module starts at +5 Hz.
- A large shift makes a voice metallic. It does not make it higher: for that, use the M426 Pitch Shifter.
- Keep MIX at WET for a clean shift. Between DRY and WET the two sounds beat against each other.
- Push the red key (IN, lettered FREQ) to compare with the input.

## Controls

| Control | Range | What it does |
|---------|-------|--------------|
| IN         | in / out | out: straight through |
| SHIFT      | −2000 … +2000 Hz | the big knob in 10 Hz steps, ▲ ▼ keys of 1, 0.1 and 0.01 Hz (default +5) |
| MIX        | 0 … 100 % | dry … wet |

Meters: `shift_hz`, `lamp`.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M428 | in | any MXL flow (RECEIVER) | 1 … 64 | the rate of the flow |
| M428 | out | `wbs-rack-m428`, named `<source>.FreqShifted` | as the input | as the input |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `racks/m428/shift_hz` is `GetRacksM428ShiftHz` and `SetRacksM428ShiftHz`; by OSC, the address `/racks/m428/shift_hz`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. A second copy has the id `M428.2`, and so on.

**`GET /api/racks`** gives each insert that runs: `{ "modules": […], "racks": { "<id>": { … } }, "max_channels": 64 }`. One entry of `racks`:

```json
{
  "id": "M428",
  "module": "M428",
  "on": true,
  "source": "wbs-flow-ref-tone",
  "source_label": "Ward-Beck POD-33 Precision Tone Flow (Float32 5.1)",
  "keyed": false,
  "key": "",
  "key_label": "",
  "key_dbfs": [],
  "key_db": 0,
  "channels": 6,
  "rate": 48000,
  "settings": {
    "insert": true,
    "shift_hz": 5,
    "mix_pct": 100,
    "pre_gain_db": 0,
    "pre_drive": 0,
    "out_drive": 0,
    "out_db": 0
  },
  "…": "7 more keys",
  "in_dbfs": ["…"],
  "out_dbfs": ["…"]
}
```

**`POST /api/racks`** changes one module. The answer is its entry of `racks`.

```sh
curl -s localhost:8467/api/racks -d '{"id":"M428","source":"wbs-flow-ref-tone"}'   # the source
curl -s localhost:8467/api/racks -d '{"id":"M428","settings":{"shift_hz":5}}'
curl -s localhost:8467/api/racks -d '{"id":"M428","on":false}'   # out: straight through
```
<!-- /made:api -->

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `racks/m428/on` | M428 · IN | bool | true, false | – | – | get, set |
| `racks/m428/insert` | M428 · INSERT | bool | true, false | – | – | get, set |
| `racks/m428/shift_hz` | M428 · SHIFT | number | −2000 … 2000 | Hz | 0.01 | get, set |
| `racks/m428/mix_pct` | M428 · MIX | number | 0 … 100 | % | 1 | get, set |
| `racks/m428/pre_gain_db` | M428 · PRE GAIN | number | −20 … 40 | dB | 0.5 | get, set |
| `racks/m428/pre_drive` | M428 · PRE DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m428/out_drive` | M428 · OUT DRIVE | number | 0 … 100 | % | 1 | get, set |
| `racks/m428/out_db` | M428 · OUT | number | −20 … 20 | dB | 0.5 | get, set |

The same names, without `racks/<id>/`, are the keys of `settings` in `POST /api/racks` (`on` is beside them). A range that is not here is not stated by the registry; the DSP refuses a value that is out of its range and says why.

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-frequency-shifter`](https://github.com/WardBeckSystems/M428-Frequency-Shifter.WBSps.ca/tree/main/rust/src). The code states no latency.

| Public item | What it does |
|---|---|
| `const SHIFT_HZ: (f32, f32) = (-2000.0, 2000.0)` | The range of SHIFT, Hz. |
| `const MIX_PCT: (f32, f32) = (0.0, 100.0)` | The range of MIX, %: 0 dry, 100 wet. |
| `struct M428` | The M428: its controls, the networks, the oscillator. |
| `fn new() -> M428` (`M428`) | In, SHIFT +5 Hz, MIX 100 %. |
| `fn process(&mut self, sample_rate: u32, chans: &mut [&mut [f32]])` (`M428`) | Shifts `chans` (planar, in place). |
| `fn settings(&self) -> Value` (`M428`) | The settings, as the insert grammar has them. |
| `fn set(&mut self, c: &Map<String, Value>) -> Result<(), String>` (`M428`) | Changes any of the settings, each checked; nothing changes if one is wrong. |
| `fn meters(&self) -> Value` (`M428`) | The meters: `shift_hz`, `lamp` (IN). |

Insert id: `M428`, in the list `MODULES` of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). Each one has the same hooks there (`Dsp`): `process`, `settings`, `set`, `meters`. Its meters: `shift_hz`, `lamp`.

### Face

| Export | File | What it is |
|---|---|---|
| `m428(id, rackBreak)` | [web/M428.ts](web/M428.ts) | Makes an M428 face with id `id`. |

The bucket shell of the XTM (`src/modules/insert-rack.ts`) draws the panel and puts `data-ir-mod="<id>"` and `data-ir-key="<setting>"` on each control. The settings on this face: `shift_hz`, `mix_pct`, `insert`.

`data-*` marks (the face writes them; the XTM's shell or CSS reads them): `data-ir-key`, `data-ir-kind`, `data-ir-max`, `data-ir-min`, `data-ir-mod`, `data-ir-step`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
In `Cargo.toml`:

```toml
[dependencies]
wbs-frequency-shifter = { git = "https://github.com/WardBeckSystems/M428-Frequency-Shifter.WBSps.ca" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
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
```

Build and test:

```sh
cargo test --manifest-path rust/Cargo.toml
cargo run --manifest-path rust/Cargo.toml --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a crate**: `wbs-frequency-shifter` depends on no host. Add the Cargo line above to any Rust program.
- **As an insert**: `M428` is an id of [`wbs-inserts`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/inserts). The Audio Tap runs it on any flow (`/api/racks`), and the same DSP runs in a browser as WebAssembly ([`web-dsp`](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core/tree/main/web-dsp)).
- **As a face**: the XTM mounts this repo as `Frequency-Shifter.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/views/reverb-view.ts`):

  ```ts
  import { m428 } from '../../Frequency-Shifter.WBSps.ca/web/M428';
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

Use one `M428` for each flow: it keeps the filters of all the channels of that flow, and one oscillator for them all.
`process` works in place, on blocks of any length and any number of channels. A new channel count starts with empty
filters. At MIX 0 the level is the same, but the phase is not: the dry sound passes the all-pass filters. With IN out the
input is not touched.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Frequency-Shifter.WBSps.ca
```
<!-- /made:test -->

## How it works

1. The analytic signal: two chains of four all-pass sections in z², 90° apart over the audio band (the published polyphase IIR Hilbert pair).
2. The shift: I cos ωt + Q sin ωt: one sideband, the image cancelled.
3. A quadrature oscillator rotated each sample, renormalised each block.

## Layout

- `rust/`: the DSP, crate `wbs-frequency-shifter` (its own workspace). Ward-Beck-Plugin-Core's inserts take it by git URL as the
  insert `M428`; the Audio Tap runs it in its buckets (`/api/racks`, ids `M428`, `M428.2` …, output
  `<source>.FreqShifted`).
- `rust/examples/use_it.rs`: the DSP in a program of your own.
- `web/M428.ts`: the face, for the XTM.
- [module.json](module.json): the card of the module: its number, its engine and its guide.
- [TEST.md](TEST.md), [test/module-test.json](test/module-test.json): the tests.

## Licence

Apache License 2.0. Copyright (c) 2016 Tony Kuzub, contributor and maintainer. Ward-Beck Systems is a trademark.
