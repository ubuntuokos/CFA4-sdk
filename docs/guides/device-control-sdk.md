# CFA4 Eszköz- és vezérlési SDK (F6)

A `cfa4-sdk-device` crate és a `cfa4_sdk.device` Python csomag az
eszközfelderítési leírókat, a host grantet, a képesség-lekérdezést és a
vezérlési események ellenőrzését adja a 9 donorhoz/szabványhoz.
Donor forráskód nem kerül ebbe a tárolóba (D1). Az SDK nem telepít donor
SDK-t, nem nyit eszközt, nem indít külső futtatót, és nem tölt le modellt.

A jogosultságkezelés és a felhasználói jóváhagyás a CFA4 host feladata.
A worker csak explicit, a leíróval egyező `HostGrant` mellett dolgozhat.
Hiányzó vagy eltérő grant `Denied`.

Protokoll v1–v5, manifest v1–v8, host szerződés, llama.cpp támogatás, a
`cfa4_ai` nyilvános API és az F1–F5 szerződések változatlanok. ADR ebben a
tárolóban nem készül (R1.14e). Nincs `unsafe` (D3). A Python alapcsomag
függőségmentes (D2).

## Adatleírók

- `DeviceDescriptor`: azonosító, donor, fajta, címke, képességek.
- `HostGrant`: host által kiadott eszközazonosító és token.
- `DeviceSession::bind`: csak egyező granttel; eszközt nem nyit.
- Eseményellenőrzők: MIDI, OSC 1.0, V4L2 formátum, USB eszközleíró, PTP
  konténer, HID jelentés, GenICam feature név. Minden bemenet ellenséges.

## Adapterek

| Adapter | Kapcsolat | F6 viselkedés |
|---|---|---|
| `MockDeviceAdapter` | adapter | mock felfedezés, granttel kötés, hardver nélkül |
| V4L2, GenICam, HIDAPI, MIDI, OSC, PTP | adapter | probe nem nyit eszközt; discover `unsupported` |
| libcamera, libgphoto2, libusb | external_process | ugyanígy; nincs donor spawn |

Az LGPL könyvtárak (libcamera, libgphoto2, libusb) külső folyamat határ
mögött maradnak. HIDAPI-ból csak a BSD-3-Clause ág tartozik ide.

Mintaworker: [`examples/workers/device_mock_ref/`](../../examples/workers/device_mock_ref/).

## Donor-ellenőrzés (nyilvános forrás, 2026-12-27)

| Donor | Állapot | Verzió | Commit / specifikáció | SPDX | Forrás |
|---|---|---|---|---|---|
| libcamera | verified | 0.8.0 | `df8e348d64b4932a0676256ed24f0da3ee9438bc` | LGPL-2.1-or-later | freedesktop GitLab tag `v0.8.0`; `COPYING.rst` |
| libgphoto2 | verified | 2.5.34 | `a4ec9cc8b799d3e620c89feeaeb3ec86f362a12f` | LGPL-2.0-or-later | GitHub tag `v2.5.34`; `COPYING` és forrásfejléc |
| V4L2 | verified | 7.0 | `028ef9c96e96197026887c0f092424679298aae8` | (GPL-2.0-or-later WITH Linux-syscall-note) OR BSD-3-Clause | Ubuntu 26.04 kernel 7.0; `videodev2.h` |
| GenICam | verified | 2026.07 | csomag SHA-256 `e74b8d98…b64f` | LicenseRef-GenICam-Runtime-Modified-BSD | EMVA letöltési oldal; GenICam License 2023-10-09 |
| libusb | verified | 1.0.30 | `87a55632db62c9bdc58cd31d3ccfa673f1bb017f` | LGPL-2.1-or-later | GitHub tag `v1.0.30`; README és COPYING |
| HIDAPI | verified | 0.16.0 | `750c87abb03282a237297052b84522e6bb3c0616` | BSD-3-Clause | GitHub tag `hidapi-0.16.0`; `LICENSE-bsd.txt` |
| MIDI | verified | M1-v4.2.1 | `MIDI-1.0-Detailed-Specification-96-1-4` | LicenseRef-MIDI-Association | midi.org MIDI 1.0 Detailed Specification |
| OSC | verified | 1.0 | `OSC-Specification-1.0-2002-03-26` | CC-BY-4.0 | opensoundcontrol.stanford.edu spec 1.0 és license oldal |
| PTP | verified | ISO-15740-2013 | `USB-IF-Still-Image-1.0-2000-07-11` | LicenseRef-ISO-15740 | iso.org ISO 15740:2013; USB-IF Still Image 1.0 |

Hiányok, amelyek nem PASS-ként szerepelnek:

- GenICam: nincs nyilvános git commit; a fejlesztői forrás tagsághoz kötött.
  A runtime harmadik feles moduljainak teljes listája a letöltési oldalon
  nincs közzétéve, ezért a registry nem állít üres teljes függőségi listát.
- MIDI: nincs git commit; a specifikáció MMA szerzői jog, nem terjesztjük.
- PTP: az ISO 15740:2013 szöveg szerzői jogvédett. Az IEEE 1588-2019
  óraszinkron egy másik, fizetős IEEE szabvány; F6 a nyilvános USB/PTP
  konténer fejlécet ellenőrzi.
- libgphoto2: a `COPYING` LGPL 2.1 szöveget tartalmaz, a forrásfejléc
  LGPL v2-or-later. A registry a fejléc SPDX-ét rögzíti, a `COPYING`-ot a
  megjegyzés.

## Kereskedelmi és bináris terjesztés

- libcamera, libgphoto2, libusb: LGPL. Külön folyamat határ; a SDK nem
  linkeli és nem szállítja a könyvtárat. A libcamera mintaalkalmazások
  GPL-2.0-or-later licence ide nem kerül.
- V4L2 UAPI: syscall kivétel; a SDK nem másol kernel fejlécet.
- HIDAPI: BSD-3-Clause ág. A GPL-3.0 ág nem kerül a SDK-ba.
- GenICam runtime: módosított BSD, módosítás nélkül. A fejlesztői forrás
  nem nyilvános.
- MIDI, OSC, PTP: specifikáció-adapter. A MIDI és ISO szöveget a SDK nem
  terjeszti.

## R8.1–R8.7

Minden donorra: az SDK csak adapter-szerződést ad, FFI és `unsafe` nincs,
automatikus runtime, eszközmegnyitás és modellletöltés nincs. Mock út a
tesztekben fut. Fizikai hardver NOT_RUN. Donor runtime NOT_RUN. Ubuntu
26.04 a CI runneren fut.

### libcamera
- **R8.1:** Linux kamera stack; SDK adapter.
- **R8.2:** external_process; nincs FFI.
- **R8.3:** mag LGPL-2.1-or-later a v0.8.0 `COPYING.rst` alapján.
- **R8.4:** szerződéses tesztek donor nélkül.
- **R8.5:** mock PASS; kamera mérés NOT_RUN.
- **R8.6:** nincs eszközmegnyitás; grant a hosté.
- **R8.7:** külső folyamat-adapter F6-ra elfogadva.

### libgphoto2
- **R8.1:** fényképezőgép elérés.
- **R8.2:** external_process.
- **R8.3:** LGPL a 2.5.34 `COPYING` és forrásfejléc alapján.
- **R8.4–R8.6:** nincs spawn; hardver NOT_RUN.
- **R8.7:** külső folyamat-adapter F6-ra elfogadva.

### V4L2
- **R8.1:** Linux UAPI videó.
- **R8.2:** adapter; ioctl nincs.
- **R8.3:** kernel 7.0 `videodev2.h` SPDX.
- **R8.4–R8.6:** formátumellenőrzés; `/dev/video*` NOT_RUN.
- **R8.7:** adapter F6-ra elfogadva.

### GenICam
- **R8.1:** ipari kamera feature-név szerződés.
- **R8.2:** adapter; GenApi nincs betöltve.
- **R8.3:** runtime módosított BSD; fejlesztői forrás tagsághoz kötött.
- **R8.4–R8.6:** névellenőrzés; hardver NOT_RUN.
- **R8.7:** adapter F6-ra elfogadva, a hiányok dokumentálva.

### libusb
- **R8.1:** USB eszközleíró.
- **R8.2:** external_process.
- **R8.3:** LGPL-2.1-or-later a 1.0.30 README alapján.
- **R8.4–R8.6:** 18 bájtos leíró; USB megnyitás NOT_RUN.
- **R8.7:** külső folyamat-adapter F6-ra elfogadva.

### HIDAPI
- **R8.1:** HID jelentés.
- **R8.2:** adapter; hidraw nincs megnyitva.
- **R8.3:** BSD-3-Clause ág a 0.16.0 `LICENSE-bsd.txt` alapján.
- **R8.4–R8.6:** jelentésellenőrzés; HID hardver NOT_RUN.
- **R8.7:** adapter F6-ra elfogadva.

### MIDI
- **R8.1:** MIDI 1.0 rövid üzenet.
- **R8.2:** adapter; ALSA port nincs megnyitva.
- **R8.3:** MMA specifikáció M1 v4.2.1; szöveg nem kerül a repóba.
- **R8.4–R8.6:** üzenetellenőrzés; MIDI hardver NOT_RUN.
- **R8.7:** adapter F6-ra elfogadva.

### OSC
- **R8.1:** OSC 1.0 üzenet.
- **R8.2:** adapter; socket nincs megnyitva.
- **R8.3:** CC-BY-4.0 a nyilvános spec és license oldal alapján.
- **R8.4–R8.6:** csomagellenőrzés; hálózati OSC NOT_RUN.
- **R8.7:** adapter F6-ra elfogadva.

### PTP
- **R8.1:** Picture Transfer Protocol konténer.
- **R8.2:** adapter; kamera és óra nincs megnyitva.
- **R8.3:** ISO 15740:2013 és USB-IF Still Image 1.0; ISO szöveg nincs másolva.
- **R8.4–R8.6:** konténerellenőrzés; PTP hardver NOT_RUN.
- **R8.7:** adapter F6-ra elfogadva.

## Ami F6-ben nincs

Nincs donor FFI, nincs automatikus runtime, nincs eszközmegnyitás, nincs
modellletöltés, nincs F7–F9. A korábbi SDK-szerződések nem változtak.
