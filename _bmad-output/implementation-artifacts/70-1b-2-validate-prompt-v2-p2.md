# 70-1b-2 — boucle neuve, validation P2 (passe complète, Sonnet, contexte frais)

Lecture seule : n'écris que ton rapport. Ni commit, ni push, ni `scripts/prepare-release.sh`, ni script mutant, ni `cargo`/`npm` qui écrive dans le worktree, rien sur GitHub. Un PDF se construit sur une copie (`git archive`) dans ton scratchpad.

Fiche : `/home/gcorbaz/devel/kesh-70-1b-2/_bmad-output/implementation-artifacts/70-1b-2-facture-prix-dates.md` (Epic 70, prix datés sur la facture). Lis `/home/gcorbaz/devel/kesh/CLAUDE.md` (Review Iteration Rule, manuel, cas rares).

Décision de Guy du 2026-12-10 (premier recyclage, variante A), qui ne se rediscute pas : la story ne livre que le choix de l'article au prix valable à la date de la facture ; le bouton « Prix du catalogue à cette date » est sorti dans la 70-1b-3 (`70-1b-3-bouton-prix-catalogue.md`, hors de ta lecture sauf pour vérifier qu'aucun reste de la 70-1b-2 n'en dépend).

Axes (la remédiation de la v2-P1 est relue d'abord : rapport `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-2/validation-v2-P1.md`, Change Log ; chaque finding juste, complet, sans défaut né de lui) :
1. **Restes du bouton** : AC, tâches, tests, mutations, captures, notes ou décisions qui dépendent encore du bouton ou de ses symboles (`saisieGelee`, `_productId`, `_pickedPrice`, etc.) ; chaque reste est un finding.
2. **Prémisses au code** : chaque ligne et symbole cité existe à la tête de la branche (et de `epic/70-factures-recurrentes`) ; le comportement décrit est celui du code.
3. **AC ↔ tâches ↔ tests ↔ mutations** : chaque AC a son test, chaque test rougit sur la mutation qu'il vise ; cas limites (date de facture sans prix, prix futur, article retiré, changement de date après choix de l'article).
4. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : toute règle visible est prescrite au manuel ; en particulier la phrase demandée par Guy (« un rappel reprend les lignes de la facture d'origine telles qu'émises ; un changement de prix ensuite n'y change rien ») : vraie au code (`invoice_pdf_service.rs` `lignes_pdf`, `build_qrbill_inputs`) et bien placée.
5. **i18n (quatre locales), recette visuelle, gardes du frontend** concernées.
6. **Cohérence interne** (numéros, décomptes recomptés, Q10-13 encore ouverte nommée comme question au Project Lead).
Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-2/validation-v2-P2.md` — décompte C/H/M/L, findings avec preuve et remède, puis **axes exercés et non exercés**.
