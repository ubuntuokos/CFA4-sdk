# CFA4 SDK Core (F1)

A `cfa4-sdk-core` crate és a `cfa4_sdk` Python csomag a worker-életciklus, a
képességleírók és a helyi nyilvántartás közös szerződése. A
`cfa4-ai-protocol` v1–v5 és a manifest v1–v8 érintetlen. A `cfa4_ai` nyilvános
API-ja változatlan. A Core nem tölt le modellt, és nem kapcsol be külső
futtatót.

## Worker-életciklus

A gazda továbbra is JSON-lines üzeneteket küld. A `WorkerLifecycle` ezeket a
hívásokat képezi le:

| Üzenet | Életciklus |
|---|---|
| `hello` | `init`, majd `caps` |
| `load` | `load` |
| `run` | `run` |
| `cancel` | `cancel` |
| `unload` | `unload` |
| `shutdown` | `shutdown` |

Állapotok: `created` → `ready` → `shutdown`. `hello` előtt `load` nem
fogadható el. Az 1. protokollváltozatú `caps` nem tartalmaz `features` mezőt.
A 2–4. változat elhagyja a `stream` képességet; a 4. alatti változat elhagyja
a `matte`, `recurrent` és `seek` képességet.

Rust: `cfa4_sdk_core::Worker` és `WorkerLifecycle`.
Python: `cfa4_sdk.Worker` és `WorkerLifecycle`. A meglévő
`cfa4_ai.worker.serve` hurok megmarad a socketes workerekhez.

## Capability API

A `CapabilityDescriptor` egy képesség azonosítója, portjai, képességei és
`ExecutionPath` útjai. Ha van út, kötelező egy CPU referencia- vagy
tartalékút, a gyártósemlegesség miatt. Ez a modell nem vezet be új
protokoll- vagy manifestmezőt.

## SDK Registry

A `SdkRegistry` adaptereket, képességeket és donor-metaadatokat tart nyilván.
Betöltés csak helyi fájlból történik (`docs/donors/registry.toml`). Nincs
hálózati felderítés és nincs automatikus letöltés.

F1-ben a donorrekordok `status = "planned"` állapotúak: a verzió, a commit
és az SPDX a donor saját fázisában, ellenőrzés után kerül be. A donor
forráskódja nem kerül ebbe a tárolóba.

Sémák:

- [`schemas/donor-record.schema.json`](../../schemas/donor-record.schema.json)
- [`schemas/sdk-registry.schema.json`](../../schemas/sdk-registry.schema.json)

Ellenőrzés: `python3 scripts/check-donors.py` (a tesztek `jsonschema`
csomagjával).

## Hibák

A Core `SdkError` értéket ad vissza. A lifecycle a workerhibát protokoll
`error` üzenetté alakítja. `unsafe` kód nincs.

## Ami F1-ben nincs

Média-, AI-, hang-, vision-, eszköz- és bővítményadapterek, SBOM és
konformancia-futtató a későbbi fázisok feladata. ADR ebben a tárolóban nem
készül.
