# CFA4 SDK – szabályok közreműködőknek és ügynököknek

1. **Licenc:** minden fájl MIT OR Apache-2.0. Forrásfájl első soraiban
   `SPDX-License-Identifier: MIT OR Apache-2.0`. GPL-es, AGPL-es vagy ismeretlen licencű kód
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
8. **Beolvasztás.** A `main`-be csak az SDK beolvasztási gazdája olvaszt, és csak a tulajdonos
   jóváhagyásával (a CFA4-editor R1.7 szerint). Fejlesztő nem olvaszt, nem címkéz, nem
   rebase-el más PR-ját, és a mainnel, ütközéssel nem foglalkozik: az ütközést a gazda oldja
   fel („az újabb van érvényben”, soha nem egész fájl `--theirs`). Az SDK beolvasztási
   gazdáját csak a tulajdonos jelöli ki. (A protokoll „gazda” szava a CFA4 alkalmazást
   jelenti; ez a pont a beolvasztási gazdáról szól.)
9. **PR jelzése.** Kész PR-t „Ready for review”-nak jelölsz, és nyitsz egy „Gazda: …” kezdetű
   Issue-t a beolvasztandó PR-ral (mit változtat, melyik ellenőrzés futott, melyik nem). A PR
   leírásában `Munkamenet: <hivatkozás>`, a commitok végén `Claude-Session:` (ember vagy más
   ügynök: `Session: <eszköz> – <név>`). Egy PR = egy téma = egy feladatazonosító. A gazda
   időrendben (a régebbi PR először) olvaszt, piszkozatot soha, és csak zöld kapuval; egy PR-t
   senki nem tarthat vissza 2–3 napnál tovább (vagy sorra kerül, vagy visszakerül a
   fejlesztőhöz okkal és határidővel). Beolvasztás után a gazda lezárja az Issue-t (nem
   törli).
10. **Kapu.** Beolvasztás előtt zöld: `Schemas, examples and licence headers`, `Rust SDK (fmt,
    clippy, tests, licences)`, `Python lint and workflow security`, CodeQL. A kapukat nem
    kerüli meg senki; ha egy ellenőrzés nem fut, a PR-ban le van írva, miért (például
    `cargo deny` és `check-licence.sh`).
11. **Kapcsolat az editorral és az AI_modulesszal.** Az SDK külön tároló és külön gazda; az
    editor és az AI_modules fejlesztője SDK-fájlhoz a saját PR-jában nem nyúl. Protokollváltozás
    = új protokoll-/manifestverzió: előbb az SDK PR kerül be, utána az, amelyik az új verziót
    használja (`Függ: CFA4-sdk #N` a PR leírásában; az érintett gazdák egyeztetnek, nem a
    fejlesztők). Az AI_modules-beli SDK-másolat az SDK `main`-jéhez igazodik. A CFA4-ből kód
    nem vehető át, mindent frissen kell írni (1. pont).
