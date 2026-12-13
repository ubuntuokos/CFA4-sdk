# CFA4 szabályok és tervek az SDK-ban

Ezek a CFA4-editor (`ubuntuokos/CFA4-editor`, `main`, 2026-12-12) szabály- és tervdokumentumainak
tükörmásolatai, változatlan tartalommal. A tulajdonos engedélyével (István, 2026-12-12) MIT OR
Apache-2.0 alatt kiadva; a forrás az editor tárolója, ütközésnél az ott érvényes szöveg nyer.
Az SDK saját, kötelező szabálya a gyökér [`AGENTS.md`](../../AGENTS.md); az itteni `AGENTS.md`
az editor szabálymagja (tájékoztató, az SDK-ra az SDK `AGENTS.md` 8–11. pontja vonatkozik).

Pótlási sorrend (`sdk-hianylista-2026-12-12.md`): A szabálymag (ez a mappa) · B működési
szabályok · C tervek · D ADR-ek és referencia.

Kihagyva (nem dokumentum, SPDX-fejlécük nincs, és az SDK `check-licence.sh` a `*.sh` fájlokra
MIT/Apache-fejlécet vár): `audit/DCPOM-01-build.sh`, `development/spec-kit/cfa4-policy/check-cfa4-policy.sh`.
Ezek az editor tárolójában találhatók.

Terv-mappa (C csoport, 2026-12-13): `plans/` az editor `docs/plans/` mappája. Kihagyva (szkript, nincs SPDX-fejlécük):
- `plans/CFA4-VVC-00-data/run_enc.sh`
- `plans/CFA4-VVC-00-data/conf.sh`
- `plans/CFA4-VVC-00-data/build.sh`
- `plans/CFA4-VVC-00-data/enc.sh`
- `plans/CFA4-VVC-00-data/bd.py`
- `plans/CFA4-BRANCH-OWNERSHIP-001-data/bo1_report.py`
- `plans/backlothub/v1-bench.sh`
