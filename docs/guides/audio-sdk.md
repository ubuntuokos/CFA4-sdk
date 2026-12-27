# CFA4 Hang SDK (F5)

A `cfa4-sdk-audio` crate és a `cfa4_sdk.audio` Python csomag a
hangpuffer-, csatornaelrendezés-, mintavételi ráta-, DSP- és
szintetizátor-leírók, valamint a 8 donor adapter-szerződése.
Donor forráskód nem kerül ebbe a tárolóba (D1). Az SDK nem telepít donor
SDK-t, nem indít külső futtatót, és nem tölt le modellt.

Protokoll v1–v5, manifest v1–v8, a meglévő `AU-037` és `AU-010`
hang-manifestek és a `cfa4_ai` nyilvános API változatlan. ADR ebben a
tárolóban nem készül (R1.14e). Nincs `unsafe` (D3). A Python alapcsomag
függőségmentes (D2). A hangútban nincs `panic!`.

## Adatleírók

- `AudioBuffer`: interleaved `pcm-f32` / `pcm-i16` / `pcm-i32`. Korlátok:
  `MAX_CHANNELS=32`, `MAX_FRAMES=1048576`, `MAX_AUDIO_BYTES=64 MiB`.
- `ChannelLayout`: `mono`, `stereo`, `5.1`, `discrete`.
- `SampleRate`: 8000..=384000 Hz.
- NaN, Inf vagy nem véges minta `AudioError`.
- `SynthNote`: véges pozitív frekvencia, korlátos időtartam.

## Adapterek

| Adapter | Kapcsolat | F5 viselkedés |
|---|---|---|
| `CpuRefAdapter` | adapter | CPU gain, lineáris átmintavételezés és szinusz, külső bináris nélkül |
| PipeWire, RNNoise, PortAudio, libsamplerate | adapter | probe nem indít futtatót; gain/resample/render `unsupported` |
| JUCE, Rubber Band, libsndfile, FluidSynth | external_process | ugyanígy; nincs donor spawn |

JUCE és Rubber Band a D1 szerint szigorúan külső folyamat/IPC határ
mögött marad. Az RNNoise modellfájlokat a CFA4 nem terjeszti (R4.7).
A FluidSynth SoundFont fájlok licence külön vizsgálandó; a SDK nem
szállít SoundFontot.

Mintaworker: [`examples/workers/audio_cpu_ref/`](../../examples/workers/audio_cpu_ref/).

## Donor-ellenőrzés (nyilvános forrás, 2026-12-27)

| Donor | Állapot | Verzió | Commit | SPDX | Forrás |
|---|---|---|---|---|---|
| PipeWire | verified | 1.6.12 | `d3069f761fe7d6e54980d55d59de22ce8cdf6bb4` | MIT | GitHub tükör tag `1.6.12`; `COPYING` MIT. A kanonikus forrás a freedesktop GitLab |
| JUCE | verified | 9.0.7 | `ae9ad0d7bc5f7a96d11c69b23c1560132aadb99a` | AGPL-3.0-only OR LicenseRef-JUCE-9 | GitHub release `9.0.7`; `LICENSE.md` kettős licenc |
| RNNoise | verified | 0.2 | `904a876dce1f9ab8860c0a5000ed151f9f6eef58` | BSD-3-Clause | GitHub release `v0.2`; `COPYING` |
| Rubber Band | verified | 4.0.0 | `1d95888bec3ae0a17c0c4af791810d5a63f6bc35` | GPL-2.0-or-later OR LicenseRef-RubberBand-Commercial | GitHub tag `v4.0.0`; `README.md` |
| libsndfile | verified | 1.2.2 | `72f6af15e8f85157bd622ed45b979025828b7001` | LGPL-2.1-or-later | GitHub release `1.2.2`; `COPYING` |
| FluidSynth | verified | 2.6.4 | `38a823746e55b19aa703efaecd5933e214bc2d6f` | LGPL-2.1-or-later | GitHub release `v2.6.4`; `LICENSE` |
| PortAudio | verified | 19.7.0 | `147dd722548358763a8b649b3e4b41dfffbcfbb6` | MIT | GitHub release `v19.7.0`; `LICENSE.txt` |
| libsamplerate | verified | 0.2.2 | `c96f5e3de9c4488f4e6c97f59f5245f22fda22f7` | BSD-2-Clause | GitHub release `0.2.2`; `COPYING` és `docs/license.md` |

Minden F5 donor pinje nyilvános GitHub release-ből vagy tagből és a
kiadáshoz tartozó licencfájlból készült. Planned F5 donor nincs.

## Kereskedelmi és bináris terjesztés

- PipeWire, RNNoise, PortAudio, libsamplerate: megengedő licenc; a SDK
  csak adapter-szerződést ad, a donor binárist nem terjeszti.
- libsndfile, FluidSynth: LGPL-2.1-or-later. Dinamikus vagy külön
  folyamat határ kell; a SDK nem linkeli és nem szállítja a könyvtárat.
- JUCE: AGPL-3.0-only vagy kereskedelmi JUCE 9 licenc. A SDK-ba 0 JUCE
  forrás kerül; a worker a felhasználó által telepített folyamat.
- Rubber Band: GPL-2.0-or-later vagy kereskedelmi licenc. A SDK-ba 0
  Rubber Band forrás kerül; külső folyamat.

## R8.1–R8.7

Minden donorra: az SDK csak adapter-szerződést ad, FFI és `unsafe` nincs,
automatikus runtime és modellletöltés nincs. CPU referenciaút a tesztekben
fut. Donor runtime NOT_RUN (az SDK nem indítja). GPU NOT_RUN. Ubuntu 26.04
a CI runneren fut.

### PipeWire
- **R8.1:** Linux rendszer-hangszerver; SDK adapter.
- **R8.2:** adapter, nincs FFI, a daemon nem indul.
- **R8.3:** MIT a 1.6.12 `COPYING` alapján. Kereskedelmi és bináris
  terjesztés megengedő, a SDK a donort nem szállítja.
- **R8.4:** szerződéses tesztek donor nélkül.
- **R8.5:** CPU referencia PASS; PipeWire mérés NOT_RUN.
- **R8.6:** nincs autostart, nincs eszközmegnyitás.
- **R8.7:** adapter F5-re elfogadva; a runtime a worker felelőssége.

### JUCE
- **R8.1:** audio/MIDI keretrendszer külön folyamatban.
- **R8.2:** external_process (D1).
- **R8.3:** `LICENSE.md` kettős licenc: AGPL-3.0-only vagy JUCE 9
  kereskedelmi EULA. A SDK-ba 0 forrás kerül. Bináris terjesztés csak a
  választott licenc szerint, a SDK-n kívül.
- **R8.4–R8.6:** nincs spawn; runtime NOT_RUN.
- **R8.7:** külső folyamat-adapter F5-re elfogadva.

### RNNoise
- **R8.1:** zajszűrés.
- **R8.2:** adapter; modell nincs a SDK-ban.
- **R8.3:** BSD-3-Clause a v0.2 `COPYING` alapján. A modell a
  felhasználóé (R4.7); a SDK nem tölti le.
- **R8.4–R8.6:** szerződés donor nélkül; runtime NOT_RUN.
- **R8.7:** adapter F5-re elfogadva.

### Rubber Band
- **R8.1:** időnyújtás és hangmagasság külön folyamatban.
- **R8.2:** external_process (D1).
- **R8.3:** `README.md` szerint GPL-2.0-or-later vagy kereskedelmi
  licenc. A SDK-ba 0 forrás kerül.
- **R8.4–R8.6:** nincs spawn; runtime NOT_RUN.
- **R8.7:** külső folyamat-adapter F5-re elfogadva.

### libsndfile
- **R8.1:** hangfájl I/O.
- **R8.2:** external_process; a SDK nem nyit fájlt a donorral.
- **R8.3:** LGPL-2.1-or-later a 1.2.2 `COPYING` alapján. Bináris
  terjesztés LGPL kötelezettségekkel jár; a SDK nem szállítja.
- **R8.4–R8.6:** nincs spawn; runtime NOT_RUN.
- **R8.7:** külső folyamat-adapter F5-re elfogadva.

### FluidSynth
- **R8.1:** SoundFont szintetizátor.
- **R8.2:** external_process; SoundFont nincs a SDK-ban.
- **R8.3:** LGPL-2.1-or-later a v2.6.4 `LICENSE` alapján. A SoundFont
  licence külön (R4.2/R4.3); a SDK nem terjeszt hangbankot.
- **R8.4–R8.6:** nincs spawn; runtime NOT_RUN.
- **R8.7:** külső folyamat-adapter F5-re elfogadva.

### PortAudio
- **R8.1:** hordozható audio I/O.
- **R8.2:** adapter; eszköz nincs megnyitva.
- **R8.3:** MIT a v19.7.0 `LICENSE.txt` alapján. A backendek (ALSA,
  JACK) a rendszer részei, a SDK nem szállítja őket.
- **R8.4–R8.6:** szerződés donor nélkül; runtime NOT_RUN.
- **R8.7:** adapter F5-re elfogadva.

### libsamplerate
- **R8.1:** átmintavételezés.
- **R8.2:** adapter; a SDK saját CPU lineáris utat ad.
- **R8.3:** BSD-2-Clause a 0.2.2 `COPYING` alapján. A 0.1.9 előtti
  kiadások kettős GPL/kereskedelmi licence itt nem érvényes.
- **R8.4–R8.6:** szerződés donor nélkül; runtime NOT_RUN.
- **R8.7:** adapter F5-re elfogadva.

## Ami F5-ben nincs

Nincs donor FFI, nincs automatikus runtime, nincs modellletöltés, nincs
F6–F9. Az `AU-037` és `AU-010` manifestek nem változtak.
