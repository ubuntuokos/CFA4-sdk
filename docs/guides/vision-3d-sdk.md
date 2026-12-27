# CFA4 Vision és 3D SDK (F4)

A `cfa4-sdk-vision3d` crate és a `cfa4_sdk.vision3d` Python csomag a
képfeldolgozási, színkezelési (OCIO/EXR), 3D jelenet-, geometria-, anyag-
és sugárkövetési adatleírók, valamint a 12 donor adapter-szerződése.
Donor forráskód nem kerül ebbe a tárolóba (D1). Az SDK nem telepít donor
SDK-t, nem indít külső futtatót, és nem tölt le modellt.

Protokoll v1–v5, manifest v1–v8, a v4 `matte` / `recurrent` / `seek`
szerződés és a `cfa4_ai` nyilvános API változatlan. ADR ebben a
tárolóban nem készül (R1.14e). Nincs `unsafe` (D3). A Python alapcsomag
függőségmentes (D2).

## Adatleírók

- `ImageBuffer`: `gray8`, `rgb8`, `rgba8`. Korlátok: `MAX_WIDTH=7680`,
  `MAX_HEIGHT=4320`, `MAX_IMAGE_BYTES=64 MiB`.
- `MattePlane`: a v4 matte kimenet `gray8` / `gray16` / `gray32f`,
  straight alfa, 0..=1. A `gray32f` NaN, Inf vagy tartományon kívüli
  érték `VisionError`.
- `ColorSpace` / `ColorTransform` / `ExrChannel`: OCIO és EXR leírók.
  Az identity CPU út fut; más transzformáció `unsupported`.
- `Scene3d` / `Mesh` / `Material` / `Ray` / `Hit`: korlátos geometria.
  A CPU referenciaút Möller–Trumbore metszést számol, Embree nélkül.
- A v4 szerződés konstansai: `MATTE_PROTOCOL_VERSION=4`, `matte`,
  `recurrent`, `seek`, `state_stale`. A séma és a minták változatlanok.

## Adapterek

| Adapter | Kapcsolat | F4 viselkedés |
|---|---|---|
| `CpuRefAdapter` | adapter | CPU invert és sugármetszés, külső bináris nélkül |
| OpenCV, Kornia, Open3D, OpenUSD, OpenImageIO, OpenEXR, OpenColorIO, MaterialX, Alembic, OpenImageDenoise, Embree | adapter | probe nem indít futtatót; invert/intersect `unsupported` |
| `ColmapAdapter` | external_process | ugyanígy; nincs COLMAP spawn |

Mintaworker: [`examples/workers/vision_cpu_ref/`](../../examples/workers/vision_cpu_ref/).

## Donor-ellenőrzés (nyilvános forrás, 2026-12-27)

| Donor | Állapot | Verzió | Commit | SPDX | Forrás |
|---|---|---|---|---|---|
| OpenCV | verified | 5.1.0 | `e4f78fbcf1a773fbed69e14500e8b734963eb585` | Apache-2.0 | GitHub release `5.1.0`; `LICENSE` |
| Kornia | verified | 0.9.2 | `0de67ad8f09aa3146ff2fcae57c5ff2970f774bd` | Apache-2.0 | GitHub release `v0.9.2`; `LICENSE` |
| COLMAP | verified | 4.2.1 | `bd1fcf654d2dd8fefa1466999c190a246f83f4b9` | BSD-3-Clause | GitHub tag `4.2.1`; `COPYING.txt`. A dataset tagek nem a szoftver pinjei |
| Open3D | verified | 0.20.0 | `b6c5e196384ad71e75b6e6f9c5da22d046221f1d` | MIT | GitHub release `v0.20.0`; `LICENSE` |
| OpenUSD | verified | 26.11.1 | `96c1989167d2aaab5bd34627f32a321a6b79866b` | LicenseRef-TOST-1.0 | GitHub release `v26.11.1`; `LICENSE.txt` Tomorrow Open Source Technology License 1.0 |
| OpenImageIO | verified | 3.2.3.0 | `3b65ccf4fcc1290e0c7d4088a1999491f2408fa5` | Apache-2.0 | GitHub release `v3.2.3.0`; `LICENSE.md` |
| OpenEXR | verified | 3.5.5 | `486e238dd28ba6fed22528005b05f9f15bef0cc0` | BSD-3-Clause | GitHub release `v3.5.5`; `LICENSE.md` |
| OpenColorIO | verified | 2.6.0 | `10a43ec1df03d072ca9a9e2fb3f26e454b0900d8` | BSD-3-Clause | GitHub release `v2.6.0`; `LICENSE` |
| MaterialX | verified | 1.39.6 | `670d0928feb760bdc7c52f86690aa0837afe35cd` | Apache-2.0 | GitHub release `v1.39.6`; `LICENSE` |
| Alembic | verified | 1.8.13 | `2bcc4e59d5ca66c41badad7713786c79dc030d4e` | BSD-3-Clause | GitHub release `1.8.13`; `LICENSE.txt` |
| OpenImageDenoise | verified | 2.5.1 | `6602ee2ca38a1a2a02135beed8f6e68eed630180` | Apache-2.0 | GitHub release `v2.5.1`; `LICENSE.txt` |
| Embree | verified | 4.5.0 | `3b7e4ee746ce8ed25b206fb2f4d2709e9f8109ce` | Apache-2.0 | GitHub release `v4.5.0`; `LICENSE.txt` |

Minden F4 donor pinje nyilvános GitHub release-ből vagy tagből és a
kiadáshoz tartozó licencfájlból készült. Planned F4 donor nincs.

## R8.1–R8.7

Minden donorra: az SDK csak adapter-szerződést ad, FFI és `unsafe` nincs,
automatikus runtime és modellletöltés nincs. CPU referenciaút a tesztekben
fut. Donor runtime NOT_RUN (az SDK nem indítja). GPU / OIDN eszközút
NOT_RUN, ha nincs mért hardver. Ubuntu 26.04 a CI runneren fut.

### OpenCV
- **R8.1:** képfeldolgozás; SDK adapter.
- **R8.2:** adapter, nincs FFI.
- **R8.3:** Apache-2.0 a 5.1.0 `LICENSE` alapján. Az optional nonfree modulok kimaradnak.
- **R8.4:** szerződéses tesztek donor nélkül.
- **R8.5:** CPU referencia PASS; OpenCV mérés NOT_RUN.
- **R8.6:** nincs autostart.
- **R8.7:** adapter F4-re elfogadva; a runtime a worker felelőssége.

### Kornia
- **R8.1:** differenciálható vision műveletek.
- **R8.2:** adapter; a Python donor a határon kívül marad.
- **R8.3:** Apache-2.0 a v0.9.2 `LICENSE` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### COLMAP
- **R8.1:** SfM / MVS külön folyamatban.
- **R8.2:** external_process.
- **R8.3:** BSD-3-Clause a 4.2.1 `COPYING.txt` alapján. A függőségek külön licencűek, a SDK nem szállítja őket.
- **R8.4–R8.6:** nincs spawn; runtime NOT_RUN.
- **R8.7:** külső folyamat-adapter F4-re elfogadva.

### Open3D
- **R8.1:** 3D geometria.
- **R8.2:** adapter.
- **R8.3:** MIT a v0.20.0 `LICENSE` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### OpenUSD
- **R8.1:** 3D jelenetleírás.
- **R8.2:** adapter.
- **R8.3:** `LICENSE.txt` Tomorrow Open Source Technology License 1.0; registry `LicenseRef-TOST-1.0`.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### OpenImageIO
- **R8.1:** kép I/O.
- **R8.2:** adapter.
- **R8.3:** Apache-2.0 a v3.2.3.0 `LICENSE.md` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### OpenEXR
- **R8.1:** HDR / EXR csatornák.
- **R8.2:** adapter.
- **R8.3:** BSD-3-Clause a v3.5.5 `LICENSE.md` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### OpenColorIO
- **R8.1:** színkezelés.
- **R8.2:** adapter; identity CPU út, OCIO config nélkül.
- **R8.3:** BSD-3-Clause a v2.6.0 `LICENSE` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### MaterialX
- **R8.1:** anyaggráf.
- **R8.2:** adapter.
- **R8.3:** Apache-2.0 a v1.39.6 `LICENSE` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### Alembic
- **R8.1:** geometria cache.
- **R8.2:** adapter.
- **R8.3:** BSD-3-Clause a 1.8.13 `LICENSE.txt` alapján.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### OpenImageDenoise
- **R8.1:** képzajszűrés.
- **R8.2:** adapter; CPU referencia a SDK-ban, OIDN nincs linkelve.
- **R8.3:** Apache-2.0 a v2.5.1 `LICENSE.txt` alapján.
- **R8.4–R8.6:** OIDN runtime NOT_RUN. GPU: NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

### Embree
- **R8.1:** sugárkövetés.
- **R8.2:** adapter; a SDK saját CPU metszést ad.
- **R8.3:** Apache-2.0 a v4.5.0 `LICENSE.txt` alapján.
- **R8.4–R8.6:** Embree runtime NOT_RUN.
- **R8.7:** adapter F4-re elfogadva.

## Ami F4-ben nincs

Nincs donor FFI, nincs automatikus runtime, nincs modellletöltés, nincs
F5–F9. A v4 matte/recurrent szerződés nem változott.
