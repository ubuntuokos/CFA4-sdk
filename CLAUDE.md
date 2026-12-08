@AGENTS.md

# CFA4 SDK

A közös CFA4-szabályok (a CFA4-editorral azonos mag) a fenti `AGENTS.md`-ben vannak, és ebben a repóban is kötelezők. Ellenőrzés: README.md „Ellenőrzés”.

## SDK-specifikus kiegészítés

Az alábbiak a mag mellett érvényesek. **Licenckivétel** (tulajdonosi döntés, 2026-12-08, CFA4-DEV-RULES-SYNC-001): ennek a repónak a licence MIT OR Apache-2.0, az R3.1 (GPL-3.0-or-later) helyett; az R3.2–R3.5 itt is érvényes.

1. **Licenc:** minden fájl MIT OR Apache-2.0. Forrásfájl első soraiban
   `SPDX-License-Identifier: MIT OR Apache-2.0`.
   GPL-es, AGPL-es vagy ismeretlen licencű kód
   nem kerülhet be, a CFA4-ből sem: a kódot frissen kell megírni. Ezt a
   `scripts/check-licence.sh` ellenőrzi.
2. **A protokoll és a sémák szerződés.** Minden változás új protokoll- vagy manifestverziót
   jelent (`docs/protocol.md` §5). A változás ugyanabban a commitban frissíti a sémát, a
   leírást, a mintákat és a teszteket.
3. **Minden minta érvényes, minden hibás minta elutasított.** Új üzenettípus vagy mező csak a
   `examples/` és a `tests/` bővítésével kerülhet be.
4. **Soha ne omoljon össze:** a későbbi SDK-kódra a CFA4 szabályai érvényesek (nincs
   `unwrap`/`panic!`, minden bemenet ellenséges, korlátos foglalás).
5. **Rust:** a `cfa4-ai-protocol` pontosan azt fogadja el, amit a séma: minden minta
   (`examples/messages/*.jsonl`) oda-vissza változatlan, minden hibás minta elutasított. Új
   függőség csak megengedő licenccel (`cargo deny check licenses`), `unsafe` tilos.
6. **Python:** a `python/` csomagnak nem lehet függősége. A `protocol.schema.json` másolata
   bájtra egyezik a `schemas/` alatti sémával, és a saját ellenőrzője ugyanazt fogadja el,
   amit a `jsonschema` (`tests/test_python_sdk.py`).
7. **Commit:** egy feladatazonosító commitonként (`S1: …`), csak zöld állapot.
