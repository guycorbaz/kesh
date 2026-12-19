# 96-8 — Revue de code, passe P2 ciblée (Sonnet, contexte frais)

**Lentille unique : le manuel contre le code.** Périmètre : les seuls commits de l'étape manuel de la story 96-8 (fusion de `origin/main` exclue), soit `git diff <tête avant l'étape>..HEAD` sur `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`, `_bmad-output/implementation-artifacts/77-13-analytique-exports.md` et `96-8-cout-investi.md`.

À vérifier, ligne lue citée pour chaque point :
1. Chaque phrase de R045, des deux puces d'angle mort et de R048 contre `crates/kesh-report/src/project_report.rs` (`generate_project_return`, prédicat `REGEXP '^1[4-8]'`, section omise quand coût, revenus et charges sont nuls, y compris quand des montants s'annulent) et contre les tests `crates/kesh-report/tests/project_return.rs`.
2. « Coût investi » garde le même sens dans tout le chapitre et dans les autres chapitres du manuel FR (grep de la valeur, pas de la formulation).
3. Le PDF du manuel : aplatir avant de greper (`pdftotext f.pdf - | tr '\\n' ' ' | tr -s ' '`), PDF versionnés compris (anciens) et PDF compilé hors dépôt sous `kesh-gate-logs/s96-8/pdf/`.
4. Langage clair (`scripts/langage-clair.py`), aucun numéro d'epic, aucune mention « depuis la version », aucun PDF commité.
5. Annotations datées de la fiche 77-13 (l. 125 et 247) : exactes, tableaux Markdown intacts.
6. Cohérence des manuels DE, IT, EN et de `website/`, brochure, fiche technique (grep de « coût investi »).

Interdits : n'écris aucun fichier, ne lance ni `scripts/prepare-release.sh` ni `make` (écrit les PDF versionnés), aucun script mutant, aucun `git commit`.

Rends les findings (CRITICAL, HIGH, MEDIUM, LOW), puis la liste des **axes exercés et non exercés** : sans elle, un « 0 finding » ne compte pas.
