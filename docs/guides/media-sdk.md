# CFA4 Media SDK (F2)

A `cfa4-sdk-media` crate és a `cfa4_sdk.media` Python csomag a videókeret,
a pixelformátum, az időbélyeg/időkód, az idővonal-szegmens és az EDL/OTIO-híd
szerződése. A GStreamer, FFmpeg, MLT és OpenTimelineIO donorokhoz csak
adapter-interfész tartozik. Donor forráskód nem kerül ebbe a tárolóba.
A GPL/LGPL donorok (különösen az MLT és az FFmpeg) külső folyamat / IPC
határ mögött maradnak (D1). Az SDK nem telepít donor SDK-t, nem indít
külső futtatót, és nem tölt le modellt.

Protokoll v1–v5, manifest v1–v8 és a `cfa4_ai` nyilvános API változatlan.
ADR ebben a tárolóban nem készül (R1.14e).

## Adatleírók

- `VideoFrame`: szélesség, magasság, `PixelFormat` (`gray8`, `rgb8`, `rgba8`,
  `yuv420p`), `Timestamp`, bájtpuffer.
- Korlátok: `MAX_WIDTH=7680`, `MAX_HEIGHT=4320`, `MAX_FRAME_BYTES=64 MiB`.
  Nulla, túl nagy vagy túlcsorduló dimenzió `MediaError`.
- `Timecode`: SMPTE alak, drop-frame `;` elválasztóval.
- `Timeline` / `TimelineSegment`: JSON oda-vissza, egyszerű EDL, OTIO
  `Timeline.1` JSON híd. Legfeljebb `MAX_SEGMENTS=4096` szegmens.

## Adapterek

| Adapter | Kapcsolat | F2 viselkedés |
|---|---|---|
| `CpuRefAdapter` | adapter | CPU invert, külső bináris nélkül |
| `GstreamerAdapter` | adapter | probe nem indít futtatót; invert `unsupported` |
| `FfmpegAdapter` | external_process | ugyanígy; nincs `ffmpeg` spawn |
| `MltAdapter` | external_process | ugyanígy; nincs `melt` spawn |
| `OtioAdapter` | adapter | helyi OTIO JSON híd; a donor könyvtár nincs linkelve |

Mintaworker: [`examples/workers/media_cpu_ref/`](../../examples/workers/media_cpu_ref/).

## Donor-ellenőrzés (nyilvános forrás, 2026-12-27)

| Donor | Verzió | Commit | SPDX | Forrás |
|---|---|---|---|---|
| GStreamer | 1.28.10 | `fea5694389465beb0db27ded66e40c9be4e705bf` | LGPL-2.1-or-later | gstreamer.freedesktop.org download (current stable 1.28.10) és `/src/gstreamer/gstreamer-1.28.10.tar.xz`; GitLab/GitHub tag `1.28.10` peeled commit; `subprojects/gstreamer/COPYING`; `gst/gst.h` „or later” |
| FFmpeg | 9.1 | `74e4393595cf2b5857f0da925c4e0dd74ea306e5` | LGPL-2.1-or-later | ffmpeg.org: 9.1 „Gauss”, 2026-11-20; GitHub tag `n9.1` peeled commit; `LICENSE.md`; `libavcodec/avcodec.h` |
| MLT | 7.42.0 | `11e84ecf42e1a7bc885953afa58ba35d228a76ad` | LGPL-2.1-or-later | GitHub release `v7.42.0`; tag commit; `COPYING`; `src/framework/mlt.h` |
| OpenTimelineIO | 0.18.1 | `44236713c1db295a6ffc66189ae98dbdfd0cb9c4` | Apache-2.0 | GitHub tag `v0.18.1`; `LICENSE.txt`; `CMakeLists.txt` |

GStreamer magfüggőségek a 1.28.10 `subprojects/gstreamer/meson.build` szerint:
`glib-2.0` (>= 2.64.0), `gobject-2.0`, `gmodule-no-export-2.0`, `gio-2.0`,
`gio-unix-2.0`. A plugin-készlet (köztük GPL plugin) nincs az SDK-ban.

FFmpeg: a `LICENSE.md` szerint az alapértelmezett fordítás LGPL-2.1-or-later;
`--enable-gpl` GPL ágat kapcsol. A n9.1 `configure` `EXTERNAL_LIBRARY_LIST`
117 opcionális könyvtárat sorol, ez több mint a donor-séma 64-es korlátja,
ezért a registry `dependencies` üres, a lista itt van összefoglalva:
alapértelmezésben nincs kötelező külső könyvtár; autodetect például
`zlib`, `bzlib`, `iconv`, `lzma`, `alsa`, `xlib`. A teljes opcionális lista
a donor `configure` fájljában van. Az SDK csak külső folyamat-adaptert ad.

MLT mag: `src/framework/CMakeLists.txt` — Threads, `libdl`, `libm`. A
gyökér `CMakeLists.txt` alapértelmezésben modulokat kapcsol (többek között
FFmpeg `avformat`, és GPL modulok). Ezek a worker folyamatában maradnak.

OpenTimelineIO: CMake alapból `Imath` és `RapidJSON`; Python kötéshez
`pybind11`. A `CMakeLists.txt` „Modified Apache 2.0 License” szöveget ír,
a `LICENSE.txt` Apache License 2.0. A registry SPDX-je `Apache-2.0`.

## R8.1–R8.7

### GStreamer

- **R8.1 Funkció:** média pipeline / plugin modell; CFA4-ben keret- és
  adapter-szerződés, CPU referenciaút.
- **R8.2 Technika:** tiszta Rust/Python interfész, nincs FFI, nincs unsafe.
- **R8.3 Licenc:** LGPL-2.1-or-later a magra; pluginlicencek külön
  vizsgálandók a worker oldalán. Donor kód 0 a repóban.
- **R8.4 Kompatibilitás:** Ubuntu 26.04 a CI runneren; helyi box Ubuntu
  24.04. A GStreamer futtató nincs telepítve és nincs elindítva.
- **R8.5 Teljesítmény:** CPU referencia invert teszt; GStreamer mérés
  NOT_RUN (nincs donor runtime a szerződéses tesztekben). GPU: NOT_RUN.
- **R8.6 Biztonság:** nincs automatikus indítás, nincs letöltés; hostile
  méretek elutasítva.
- **R8.7 Döntés:** adapter-szerződés elfogadva F2-re; a donor bináris a
  felhasználó / worker felelőssége. Tulajdonosi merge a gazdáé.

### FFmpeg

- **R8.1:** demux/decode/encode képesség külön workerben; SDK keretleíró.
- **R8.2:** `external_process` adapter, JSON/CPU referenciaút.
- **R8.3:** alap LGPL-2.1-or-later; GPL build lehetséges, ezért kötelező a
  folyamathatár (D1).
- **R8.4:** szerződéses tesztek donor nélkül futnak. A boxon lévő
  rendszer-FFmpeg-et az SDK nem hívja.
- **R8.5:** CPU referenciaút PASS a tesztekben; FFmpeg teljesítménymérés
  NOT_RUN. GPU: NOT_RUN.
- **R8.6:** nincs spawn, nincs hálózat, korlátos pufferek.
- **R8.7:** külső folyamat-adapter F2-re elfogadva.

### MLT

- **R8.1:** idővonalas lejátszás/render worker; SDK idővonal + adapter.
- **R8.2:** `external_process`; EDL/OTIO híd a saját modellünkön.
- **R8.3:** mag LGPL-2.1-or-later; alap CMake GPL modulokat is kapcsolhat.
- **R8.4:** MLT nincs a szerződéses tesztútban.
- **R8.5:** CPU referenciaút; MLT mérés NOT_RUN. GPU: NOT_RUN.
- **R8.6:** nincs `melt` indítás.
- **R8.7:** külső folyamat-adapter F2-re elfogadva.

### OpenTimelineIO

- **R8.1:** editorial interchange; SDK OTIO JSON híd.
- **R8.2:** helyi szerializáció, nincs C++/Python OTIO függőség az
  alapcsomagban.
- **R8.3:** Apache-2.0 a `LICENSE.txt` alapján.
- **R8.4:** oda-vissza JSON tesztek donor nélkül.
- **R8.5:** szerializációs unit teszt; OTIO könyvtár benchmark NOT_RUN.
- **R8.6:** hostile JSON elutasítva, méretkorlát 1 MiB.
- **R8.7:** adapter + helyi híd F2-re elfogadva.

## Ami F2-ben nincs

Nincs donor FFI, nincs automatikus runtime, nincs F3–F9. GPU teszt
NOT_RUN, ha nincs mért GPU.
