# Passe ciblée — les deux LOW de documentation de la revue d'intégration (Epic 56, PR #1814)

Contexte frais, lecture seule. Worktree de l'epic, branche
`epic/56-liens-de-compte-v2`. Une seule lentille : **le texte contre le code**.

## Ce qui a changé (`git diff e5cc0c2c4 -- docs/`)

1. `docs/api-external.md`, paragraphe « La fenêtre autour d'une écriture » : la mention de l'epic est remplacée par
   « *(depuis la v0.23.0)* », dans la forme que le guide emploie pour les autres versions.
2. `docs/manual/fr/user-manual.tex`, section du filtre de la liste des écritures : la règle de la période de l'icône
   « Grand livre » du filtre *Compte*.

## Axes à exercer

- **A1** — La phrase du manuel décrit-elle exactement le code ? Lire
  `frontend/src/routes/(app)/journal-entries/+page.svelte` (`ledgerFilterPeriod`, `LEDGER_TODAY`, le rendu des deux
  `LedgerIconLink`), `frontend/src/lib/features/reports/LedgerIconLink.svelte`, `AccountLink.svelte`,
  `link-period.ts` (`fiscalYearBoundsFor`) et `defaultFiscalYearId`. Cas à vérifier un par un : deux dates dans
  l'ordre, dates égales, une seule date, aucune, dates inversées, aucun exercice, compte « Tous ».
- **A2** — La forme « *(depuis la v0.23.0)* » est-elle celle des autres paragraphes du guide ? Reste-t-il dans
  `docs/`, `README.md`, les manuels (`docs/manual/*/*.tex`) ou `website/` une mention de l'Epic 56 ou d'une story
  `56-…` dans un texte destiné aux utilisateurs ou aux intégrateurs ?
- **A3** — Le paragraphe du guide sur `focusEntryId` dit-il vrai par ailleurs (lecture de
  `crates/kesh-api/src/services/rapports.rs` autour de `focus_entry_id`) ? Signaler seulement un écart net.

## Interdits

N'écris aucun fichier, ne lance aucun script ni commande qui écrive (`scripts/prepare-release.sh`, `latexmk`, `cargo`,
`npm`, `git commit`, `git stash`…). Lecture seule : `cat`, `sed -n`, `grep`, `git diff`, `git show`.

## Rapport

Findings classés CRITICAL / HIGH / MEDIUM / LOW, chacun avec fichier:ligne et la ligne de code lue. **Liste des axes
réellement exercés et de ceux qui ne l'ont pas été.** Un « 0 » sans cette liste ne compte pas.
