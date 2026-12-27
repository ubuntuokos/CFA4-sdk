# CFA4 Bővítmény SDK (F7)

A `cfa4-sdk-extension` crate és a `cfa4_sdk.extension` Python csomag a
képesség-alapú bővítmény-sandbox szerződést és az 5 donor adapterét adja:
Wasmtime, gRPC, Protocol Buffers, Lua, OpenTelemetry. Donor forráskód nem
kerül ebbe a tárolóba. Az SDK nem linkel natív Wasmtime-ot vagy más FFI-t,
nem indít külső futtatót, nem nyit socketet, és nem tölt fel telemetriát.

Protokoll v1–v5, manifest v1–v8, host szerződés, llama.cpp támogatás, a
`cfa4_ai` nyilvános API és az F1–F6 szerződések változatlanok. ADR ebben a
tárolóban nem készül (R1.14e). Nincs `unsafe` (D3). A Python alapcsomag
függőségmentes (D2).

## Sandbox-politika

Az alapértelmezett `SandboxPolicy` nulla külső hozzáférést ad:

- memória: 1 MiB
- CPU: 100 000 lépés
- idő: 1000 ms
- fájlrendszer: üres engedélylista
- hálózat: üres engedélylista
- telemetria: kikapcsolva, export nélkül

A `ReferenceSandbox` a vendégműveleteket a politikához méri. Fájlt és
socketet nem nyit. Abszolút út, `..` és nem engedélyezett hoszt `Denied`.
Memória-, CPU- vagy időtúllépés `Limit`.

A Lua szkenner tiltja az `os`, `io`, `package`, `debug`, `dofile`,
`loadfile`, `load` és `require` azonosítókat, valamint a bájtkódot.

## Adapterek

| Adapter | Kapcsolat | F7 viselkedés |
|---|---|---|
| `MockExtensionAdapter` | adapter | mock sandbox, donor nélkül |
| Wasmtime, gRPC, Protocol Buffers, Lua | adapter | probe nem indít futtatót; start `unsupported` |
| OpenTelemetry | optional_runtime | helyi hook; feltöltés mindig tiltott |

Mintaworker: [`examples/workers/extension_sandbox_ref/`](../../examples/workers/extension_sandbox_ref/).

## Donor-ellenőrzés (nyilvános forrás, 2026-12-27)

| Donor | Állapot | Verzió | Commit / pin | SPDX | Forrás |
|---|---|---|---|---|---|
| Wasmtime | verified | 52.0.1 | `f2806c6e85233af950703a0b7df4a804458563ed` | Apache-2.0 WITH LLVM-exception | GitHub tag `v52.0.1`; LICENSE; `crates/wasmtime/Cargo.toml` |
| gRPC | verified | 1.86.1 | `a06dd0e97b42bebc077fb49c369bffe8308c578e` | Apache-2.0 | GitHub tag `v1.86.1`; NOTICE.txt; MODULE.bazel |
| Protocol Buffers | verified | 37.1 | `cd9ea386b0feb3983d4e9ea59bd5c07bd36f8183` | BSD-3-Clause | GitHub tag `v37.1`; LICENSE; protobuf_deps.bzl |
| Lua | verified | 5.5.1 | tarball SHA-256 `1c4b4068…3dce` | MIT | lua.org letöltési oldal; lua.h; src/Makefile |
| OpenTelemetry | verified | 1.64.0 | `652afd3c1d6da789bd2df9ba1b72820283701bb4` | Apache-2.0 | GitHub tag `v1.64.0` a specification tárolóban; LICENSE |

Hiányok, amelyek nem PASS-ként szerepelnek:

- Wasmtime: a teljes tranzitív függőségi lista meghaladja a registry 64-es
  korlátját. A registry csak a mindig bekapcsolt crate-függőségeket rögzíti.
  A Wasmtime 52 `rust-version` értéke 1.98.0, a SDK MSRV-je 1.85.
- gRPC: a LICENSE Apache-2.0 mellett BSD-3-Clause és MPL-2.0 szöveget is
  tartalmaz egyes fájlokhoz. A registry a NOTICE.txt szerinti Apache-2.0
  projektlicencet rögzíti. A Bazel eszközfüggőségek nincsenek a listán.
- Protocol Buffers: a C++ könyvtárfüggőségek szerepelnek; a Bazel
  eszközlánc további elemei a `protobuf_deps.bzl`-ben vannak.
- Lua: a hivatalos forrás a lua.org tarball. A GitHub `lua/lua` tükör
  szabálytalanul frissül, ezért a pin a tarball SHA-256.
- OpenTelemetry: F7 a specifikációt rögzíti. A nyelvi SDK-k külön
  kiadások; függőségi listájukat ez a fázis nem állítja teljesnek, ezért a
  mező hiányzik.

## Kereskedelmi és bináris terjesztés

- Wasmtime: Apache-2.0 LLVM kivétellel. A SDK nem linkeli és nem szállítja.
- gRPC: Apache-2.0 projekt; a roots.pem MPL-2.0. A SDK nem szállítja.
- Protocol Buffers: BSD-3-Clause. A SDK nem futtat `protoc`-ot.
- Lua: MIT. A SDK nem indít Lua futtatót.
- OpenTelemetry specifikáció: Apache-2.0. Nincs néma külső export.

## R8.1–R8.7

Minden donorra: az SDK csak adapter-szerződést ad, FFI és `unsafe` nincs,
automatikus runtime és hálózati feltöltés nincs. Mock út a tesztekben fut.
Donor runtime NOT_RUN. Ubuntu 26.04 a CI runneren fut.

### Wasmtime
- **R8.1:** WebAssembly sandbox futtató; SDK adapter.
- **R8.2:** adapter; nincs natív linkelés.
- **R8.3:** Apache-2.0 WITH LLVM-exception a 52.0.1 LICENSE és Cargo.toml alapján.
- **R8.4:** szerződéses tesztek donor nélkül.
- **R8.5:** mock sandbox PASS; Wasmtime mérés NOT_RUN.
- **R8.6:** alapból nulla fájl- és hálózati hozzáférés.
- **R8.7:** adapter F7-re elfogadva.

### gRPC
- **R8.1:** length-prefixed üzenetkeret.
- **R8.2:** adapter; csatorna nincs megnyitva.
- **R8.3:** Apache-2.0 a NOTICE.txt alapján; a LICENSE további ágait a megjegyzés írja.
- **R8.4–R8.6:** keretellenőrzés; hálózati gRPC NOT_RUN.
- **R8.7:** adapter F7-re elfogadva.

### Protocol Buffers
- **R8.1:** wire formátum ellenőrzés.
- **R8.2:** adapter; `protoc` nincs indítva.
- **R8.3:** BSD-3-Clause a 37.1 LICENSE alapján.
- **R8.4–R8.6:** hibás wire bemenet elutasítva.
- **R8.7:** adapter F7-re elfogadva.

### Lua
- **R8.1:** korlátozott forrásszkennelés.
- **R8.2:** adapter; Lua VM nincs indítva.
- **R8.3:** MIT a lua.org licencoldal és a lua.h értesítés alapján.
- **R8.4–R8.6:** `os`/`io`/`package` tiltva; Lua runtime NOT_RUN.
- **R8.7:** sandboxolt adapter F7-re elfogadva.

### OpenTelemetry
- **R8.1:** helyi mérési hook.
- **R8.2:** optional_runtime; exporter nincs indítva.
- **R8.3:** Apache-2.0 a specification 1.64.0 LICENSE alapján.
- **R8.4–R8.6:** telemetria alapból ki; feltöltés tiltott.
- **R8.7:** opcionális helyi hook F7-re elfogadva.

## Ami F7-ben nincs

Nincs donor FFI, nincs automatikus runtime, nincs modellletöltés, nincs
hálózati feltöltés, nincs F8–F9. A korábbi SDK-szerződések nem változtak.
