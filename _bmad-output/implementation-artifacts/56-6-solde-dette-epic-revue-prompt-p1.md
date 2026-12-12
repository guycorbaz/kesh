# Story 56-6 — revue de code P1 (ciblée, une lentille : chasseur de régressions)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant, ni
serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit : `$GATE_LOGS/s56-6/revue-p<N>.md`.

Objet : `13abf1d5c` (test), `bd15465bf` (code), `74aed67b0` (commentaires), et le T0 de la fiche
`_bmad-output/implementation-artifacts/56-6-solde-dette-epic.md` (AC-1, AC-6). Le dialogue d'annulation
(`CancelReconciliationDialog.svelte`) résout le lien du compte de l'écart par `reversalDate` quand la vue le porte,
et ne lit l'écriture qu'à défaut :
- `reversalDate` est-il bien la date de l'écriture du rapprochement pour un **règlement groupé** (serveur :
  `crates/kesh-api/src/routes/reconciliation.rs`, construction de la vue) — et non la date du jour, ni celle d'une
  contre-passation à venir ? Que vaut-il pour un retrait seul (`unlinkOnly`), un écart nul, `matchedEntryId` nul ?
- l'exercice résolu par la date est-il le même que celui lu sur l'écriture (borne d'exercice, exercice clôturé) ?
- le test rouge l'était-il pour la bonne raison ; les cas du repli (lecture) restent-ils exercés ?
- le choix du T0 (C1 écartée, C2 et C3 retenues, exclusions) respecte-t-il le périmètre et le plafond de la fiche ?
Vérifie toute affirmation par `grep -nF`. Rapport : findings (R1-n, sévérité, `fichier:ligne`, constat, correctif,
production ou non), axes exercés et non exercés, décompte C/H/M/L.
