# CFA4 AI és GPU SDK (F3)

A `cfa4-sdk-ai` crate és a `cfa4_sdk.ai` Python csomag az egységes
`ComputeBackend` és `InferenceAdapter` szerződés, az eszköz- és
memórialeíró (CPU, NVIDIA, AMD, Intel) és a kötelező CPU referenciaút.
A 13 donorhoz csak adapter-interfész tartozik. Donor forráskód és zárt
NVIDIA bináris nem kerül ebbe a tárolóba (D1). Az SDK nem telepít donor
SDK-t, nem indít külső futtatót, és nem tölt le modellt.

Protokoll v1–v5, manifest v1–v8, a llama.cpp v8/`stream` szerződés és a
`cfa4_ai` nyilvános API változatlan. ADR ebben a tárolóban nem készül
(R1.14e). Nincs `unsafe` (D3). A Python alapcsomag függőségmentes (D2).

## Adatleírók

- `DeviceVendor`: `cpu`, `nvidia`, `amd`, `intel`.
- `DeviceDescriptor` / `MemoryDescriptor`: korlátos azonosító és méret.
  `MAX_MEMORY_BYTES=64 MiB`.
- `DeviceProbe`: csak a CPU eszközt adja vissza, amíg nincs mért GPU
  bizonyíték. Hardvertámogatást mérés nélkül nem állít.
- `Tensor`: f32, `MAX_RANK=8`, `MAX_TENSOR_BYTES=64 MiB`. Ellenséges
  alak, NaN és túlcsordulás `AiError`.
- `negotiate_backend`: GPU kérés mért backend nélkül a CPU tartalékra
  esik vissza.

## Adapterek

| Adapter | Kapcsolat | F3 viselkedés |
|---|---|---|
| `CpuRefBackend` / `CpuRefInference` | adapter | CPU allokáció és f32 skálázás, külső bináris nélkül |
| `OnnxRuntimeAdapter` | optional_runtime | probe nem indít futtatót; load/infer `unsupported` |
| `LlamaCppAdapter` | external_process | v5 `stream` és v8 `llamacpp` megőrizve; nincs child process |
| CUDA, ROCm/HIP, MIGraphX, OpenVINO, TensorRT, TensorRT-LLM, cuVS, nvImageCodec, Optical Flow | optional_runtime | probe üres eszközlista; nincs runtime |
| `DeepStreamAdapter` | external_process | ugyanígy |
| `VulkanComputeAdapter` | adapter | nincs Vulkan példány |

Mintaworker: [`examples/workers/ai_cpu_ref/`](../../examples/workers/ai_cpu_ref/).

## Donor-ellenőrzés (nyilvános forrás, 2026-12-27)

| Donor | Állapot | Verzió | Commit | SPDX | Forrás |
|---|---|---|---|---|---|
| ONNX Runtime | verified | 1.32.0 | `fab30a46491a40f5e4c968b80e8a59acbbb91b53` | MIT | GitHub release `v1.32.0`; `LICENSE` |
| llama.cpp | verified | 1.2.0 | `7b923e60af99239b876f33c192b736623ab573cf` | MIT | GitHub tag `v1.2.0`; `LICENSE` |
| CUDA | planned | — | — | — | developer.nvidia.com/cuda-downloads: 13.5.1; nyilvános commit nincs |
| ROCm/HIP | planned | — | — | — | ROCm 10.2.0 nyilvános; a HIP forrás pin nem egyetlen ellenőrzött commit. `ROCm/hip` `LICENSE.md` MIT a develop ágon |
| MIGraphX | verified | 2.19.0 | `92f34981c5fdf2bb6ced168404193b216aab8afe` | MIT | GitHub tag `rocm-10.2`; `CMakeLists.txt`; `LICENSE` |
| OpenVINO | verified | 2026.5.1 | `ab249a03430353404a8946c3dca889f7a469d78f` | Apache-2.0 | GitHub tag `2026.5.1`; `LICENSE` |
| TensorRT | planned | — | — | — | docs: 11.5.1; OSS GitHub `v11.5`; a zárt runtime commit nem nyilvános pin |
| TensorRT-LLM | verified | 1.3.0 | `c66df86d8aab46949d25e072edce20a541f7aea6` | Apache-2.0 | GitHub tag `v1.3.0`; `LICENSE` (egyes kernel könyvtárak NVIDIA SLA, ezek kimaradnak) |
| DeepStream | verified | 9.2.0 | `2a77198174b5d815a57c9ebd1bfd89ca7700ccb2` | Apache-2.0 AND CC-BY-4.0 | GitHub tag `v9.2.0`; `LICENSE`. A zárt runtime bináris kimarad |
| cuVS | verified | 26.12.00 | `696ea9c35cc89cb07c1c10d11b8fec274e4186e5` | Apache-2.0 | GitHub tag `v26.12.00` (`NVIDIA/cuvs`); `LICENSE` |
| nvImageCodec | verified | 0.10.1 | `66a43a0f88de8896392e58b2027ea6e8cf4b7a25` | Apache-2.0 | GitHub tag `v0.10.1`; `LICENSE.txt` |
| NVIDIA Optical Flow SDK | planned | — | — | — | a letöltés vendor loginhez kötött; nyilvános commit nem ellenőrizhető |
| Vulkan Compute | verified | 1.4.370.0 | `ca4ece43971296ea761ab4d80425b2bdc142db71` | Apache-2.0 OR MIT | KhronosGroup/Vulkan-Headers tag `vulkan-sdk-1.4.370.0`; `LICENSE.md` |

A planned donorok registry mezői üresek: kitalált verzió, commit vagy
SPDX nincs.

## R8.1–R8.7

Minden donorra: az SDK csak adapter-szerződést ad, FFI és `unsafe` nincs,
automatikus runtime és modellletöltés nincs. CPU referenciaút PASS a
tesztekben. GPU teszt NOT_RUN (nincs GPU a boxon). Donor runtime NOT_RUN
(az SDK nem indítja). Ubuntu 26.04 a CI runneren fut; a helyi box Ubuntu
24.04.

### ONNX Runtime
- **R8.1:** ONNX inferencia worker; SDK adapter.
- **R8.2:** optional_runtime, nincs FFI.
- **R8.3:** MIT a v1.32.0 `LICENSE` alapján.
- **R8.4:** szerződéses tesztek donor nélkül.
- **R8.5:** CPU referencia PASS; ORT mérés NOT_RUN. GPU: NOT_RUN.
- **R8.6:** nincs letöltés, nincs autostart.
- **R8.7:** adapter F3-ra elfogadva; a runtime a worker felelőssége.

### llama.cpp
- **R8.1:** helyi LLM; meglévő v8 manifest és v5 stream.
- **R8.2:** external_process; a child API nem része az SDK-nak.
- **R8.3:** MIT a v1.2.0 `LICENSE` alapján.
- **R8.4:** `llm-llamacpp.toml` változatlan; regressziós teszt PASS.
- **R8.5:** llama.cpp mérés NOT_RUN. GPU: NOT_RUN.
- **R8.6:** nincs child spawn, nincs modellletöltés.
- **R8.7:** adapter F3-ra elfogadva a meglévő szerződés megőrzésével.

### CUDA
- **R8.1:** NVIDIA compute út CPU tartalékkal.
- **R8.2:** optional_runtime adapter.
- **R8.3:** zárt EULA; nyilvános commit nincs, ezért planned. 0 bináris a repóban.
- **R8.4:** CUDA nincs a tesztútban.
- **R8.5:** GPU NOT_RUN.
- **R8.6:** nincs runtime enable.
- **R8.7:** adapter-szerződés kész; pin planned marad.

### ROCm/HIP
- **R8.1:** AMD compute út CPU tartalékkal.
- **R8.2:** optional_runtime.
- **R8.3:** HIP `LICENSE.md` MIT a develop ágon; a 10.2.0 forráspin nem egyértelmű, planned.
- **R8.4–R8.6:** donor runtime NOT_RUN; nincs autostart.
- **R8.7:** adapter kész; pin planned.

### MIGraphX
- **R8.1:** AMD inferencia.
- **R8.2:** optional_runtime.
- **R8.3:** MIT, tag `rocm-10.2`, version 2.19.0.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F3-ra elfogadva.

### OpenVINO
- **R8.1:** Intel/CPU inferencia.
- **R8.2:** optional_runtime.
- **R8.3:** Apache-2.0, 2026.5.1.
- **R8.4–R8.6:** szerződés donor nélkül; mérés NOT_RUN.
- **R8.7:** adapter F3-ra elfogadva.

### TensorRT
- **R8.1:** NVIDIA inferencia CPU tartalékkal.
- **R8.2:** optional_runtime.
- **R8.3:** zárt runtime; 11.5.1 docs és OSS v11.5 nem elég a pinhez, planned.
- **R8.4–R8.6:** GPU NOT_RUN; 0 bináris a repóban.
- **R8.7:** adapter kész; pin planned.

### TensorRT-LLM
- **R8.1:** NVIDIA LLM inferencia.
- **R8.2:** optional_runtime.
- **R8.3:** Apache-2.0 a v1.3.0 `LICENSE` szerint; NVIDIA SLA kernel könyvtárak kimaradnak.
- **R8.4–R8.6:** mérés NOT_RUN.
- **R8.7:** adapter F3-ra elfogadva.

### DeepStream
- **R8.1:** NVIDIA video analytics pipeline külön folyamatban.
- **R8.2:** external_process.
- **R8.3:** GitHub forrás Apache-2.0 AND CC-BY-4.0; zárt runtime kimarad.
- **R8.4–R8.6:** runtime NOT_RUN.
- **R8.7:** külső folyamat-adapter F3-ra elfogadva.

### cuVS
- **R8.1:** vektor keresés.
- **R8.2:** optional_runtime.
- **R8.3:** Apache-2.0, v26.12.00. CUDA külön planned donor.
- **R8.4–R8.6:** mérés NOT_RUN.
- **R8.7:** adapter F3-ra elfogadva.

### nvImageCodec
- **R8.1:** GPU/CPU képkodek.
- **R8.2:** optional_runtime.
- **R8.3:** Apache-2.0, v0.10.1 `LICENSE.txt`. A terv zártnak jelölte; a nyilvános forrás Apache-2.0.
- **R8.4–R8.6:** mérés NOT_RUN.
- **R8.7:** adapter F3-ra elfogadva.

### NVIDIA Optical Flow SDK
- **R8.1:** hardveres optical flow.
- **R8.2:** optional_runtime.
- **R8.3:** login mögötti letöltés; commit nem ellenőrizhető, planned.
- **R8.4–R8.6:** GPU NOT_RUN; 0 bináris a repóban.
- **R8.7:** adapter kész; pin planned.

### Vulkan Compute
- **R8.1:** gyártósemleges GPU compute.
- **R8.2:** adapter; nincs Vulkan példány F3-ban.
- **R8.3:** Apache-2.0 OR MIT, Vulkan-Headers 1.4.370.0.
- **R8.4–R8.6:** Vulkan runtime NOT_RUN. GPU: NOT_RUN.
- **R8.7:** adapter F3-ra elfogadva.

## Ami F3-ban nincs

Nincs donor FFI, nincs automatikus runtime, nincs modellletöltés, nincs
F4–F9. GPU teszt NOT_RUN, ha nincs mért GPU.
