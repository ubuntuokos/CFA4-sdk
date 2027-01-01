# Konformancia, biztonsági tesztek és benchmark (F8)

Egy parancs futtatja a teljes készletet:

```bash
python3 -m venv .venv
.venv/bin/python -m pip install -r tests/requirements.txt
bash scripts/run-conformance.sh
```

A CI a `Rust SDK` jobban futtatja. A `cfa4-sdk-conformance` crate csak
ellenőrző eszköz (`publish = false`), a gazda és a worker nem linkeli.

## Mit ellenőriz

| Terület | Hogyan |
|---|---|
| Protokoll v1–v5 | a `cfa4-ai-protocol` tesztjei és a sémateszt-minták |
| Rust–Python paritás | `tests/test_conformance_parity.py`: a minták, mutációik és ellenséges sorok ugyanazt az elfogadás/elutasítás döntést és ugyanazt a kanonikus JSON-t adják mindkét oldalon; a verzióegyeztetés is egyezik |
| Manifest v1–v8 | `tests/conformance/manifest-versions.json` rögzíti, melyik mintamanifest melyik verziójú; a sémaérvényességet a `tests/test_schemas.py` ellenőrzi |
| Host report v1–v5 | `tests/test_schemas.py` |
| Biztonság | fuzzolt sorok (nincs pánik, stabil oda-vissza), mélység, dupla kulcs, számtúlcsordulás, sorhossz, SHM-névtér, a sandbox korlátai (`cfa4-sdk-extension` tesztjei) |

A paritástesztek csak a `CFA4_CONFORMANCE_BIN` beállításával futnak; e nélkül
a `unittest` kihagyottként (`skipped`) jelzi őket, nem sikeresként.

A manifestnek és a host reportnak nincs saját SDK-ellenőrzője (a beépített
sémaellenőrző nem ismeri a szükséges kulcsszavakat), ezért ezekre Rust–Python
paritás nincs.

## Bemeneti szabályok, amelyekre a paritás épül

A séma az irányadó. Ezen felül mindkét oldal ugyanígy dönt:

- dupla kulcs és 64 szintnél mélyebb egymásba ágyazás elutasítva;
- `null` és objektum helyett tömb a szabad `params` mezőn kívül elutasítva;
- egész értékű lebegőpontos szám (`2.0`) egészként érvényes;
- a `params` 64 biten túli egész számai lebegőpontossá válnak;
- a séma felső korlát nélküli mezőiben a Rust-típus határa érvényes
  (32 bit: `hello.protocol`, `caps.protocol`, `chunk`; különben 64 bit).

## Benchmark

`cfa4-sdk-conformance bench` a `session.jsonl` és `full.jsonl` minták
dekódolását és kódolását méri CPU-n, a `schemas/benchmark.schema.json`
alakjában: környezet (processzor, magok, fordító, commit), `ns_per_message`
(min, medián, max) és a kimenet ellenőrző összege. Azonos kimenet mellett az
ellenőrző összeg azonos; az idők gépfüggők. A CUDA-, ROCm- és Vulkan-út
`NOT_RUN`, amíg nincs mérés az adott hardveren.

## SBOM

`bash scripts/generate-sbom.sh [fájl]` CycloneDX 1.6 SBOM-ot ír a
`Cargo.lock`, a Python csomag és a donor-nyilvántartás alapján (a donorok
`excluded` hatókörűek: az SDK nem szállítja őket). Időbélyeg nincs, a kimenet
reprodukálható.
