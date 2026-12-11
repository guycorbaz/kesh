# 101-1 — validation P3 (passe complète, Opus, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant, ni `cargo`/`npm` qui écrive dans le worktree, rien sur GitHub. Un PDF se construit sur une copie (`git archive`) dans ton scratchpad.

Fiche : `/home/gcorbaz/devel/kesh-101-1/_bmad-output/implementation-artifacts/101-1-pain001-schema-six.md` (issue #1843). Rapports précédents : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-1/validation-P1.md` et `validation-P2.md`. Lis `/home/gcorbaz/devel/kesh/CLAUDE.md` (Review Iteration Rule, Pattern batch, manuel).

Décisions de Guy du 2026-12-10, qui ne se rediscutent pas : (1) la règle 3 du manuel tient en une phrase, « Si votre banque refuse le fichier, un administrateur annule le lot depuis sa fiche en attestant que les paiements ont été rejetés », avec renvoi au § « Annuler un lot » ; (2) D2-bis : un QR-IBAN comme compte débité est refusé (`PAYMENT_BATCH_ACCOUNT_IS_QR_IBAN`) ; (3) le refus d'un compte non suisse vaut à la création du lot et au premier téléchargement du fichier.

Axes :
1. **Remédiation de la P2** : chaque finding (H1, M1 à M5, L1 à L5) est-il juste, complet, sans défaut né de lui ? Prémisses relues au code.
2. **Inventaire M1** : l'ensemble clos des fixtures et tests qui créent un lot sur un QR-IBAN (grep indépendant de celui de la fiche : `iban` à IID 30000-31999 en position 5-9, dans `crates/` et `frontend/tests/`) ; chaque site manquant est un finding.
3. **AC, tâches, tests et mutations** : chaque AC a son test, chaque test rougit sur la mutation qu'il vise ; pattern batch respecté si un endpoint de lot rend `{accepted, failed}`.
4. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : toute règle visible (refus, codes, moments du refus, qui peut annuler) est-elle prescrite au manuel, et rien ne promet-il plus que le code ?
5. **i18n (quatre locales), `docs/api-external.md`, note de version** : codes et messages cohérents.
6. **Cohérence interne** de la fiche (numéros, lignes citées, décomptes recomptés).
Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e101/101-1/validation-P3.md` — décompte C/H/M/L, findings avec preuve et remède, puis **axes exercés et non exercés**.
