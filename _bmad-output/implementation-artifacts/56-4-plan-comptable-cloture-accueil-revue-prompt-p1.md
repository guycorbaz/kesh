# Story 56-4 — revue de code P1 (complète, trois lentilles)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-4/rapport-p<N>.md`.

Objet : les commits de la story, `977380994` (tests rouges), `cb44c52a6` (code), `16a7a64f7` (manuel), `5b6ba1be0` (E2E),
fichiers hors `_bmad-output` (`git show <sha>` ; les commits d'intégration intercalés ne sont pas l'objet). Fiche :
`_bmad-output/implementation-artifacts/56-4-plan-comptable-cloture-accueil.md` (décisions du 2026-11-26 soir et du
2026-11-28, AC-1 à AC-9, T0 `a5a3cddd3`, écarts E1 à E7, Dev Agent Record) ; fichier d'epic
`_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, D1 à D14 et § *Décisions du mainteneur du 2026-11-28*
(icône « Grand livre » à côté d'un champ de réglage, groupe A ; garde en dialogue de confirmation ; déconnexion forcée
jamais retenue). Règles : `CLAUDE.md`.

1. **Chasseur aveugle** (le diff seul) : le plan comptable (`AccountLink`, `snapshot` du filtre « archivés », lectures
   doublées), K9 du dialogue *Préparer la clôture*, la réévaluation (garde, liens), l'accueil (H1), les champs de réglage
   S1, S5 à S7 (`LedgerIconLink`), la garde unique de `/settings` (E1 : une clause par bloc, chacune sur sa référence),
   les tests et l'E2E (`account-links.spec.ts`, `account-links-k9.spec.ts`).
2. **Cas limites** : garde de `/settings` — un bloc remis à sa valeur d'origine, un bloc enregistré pendant qu'un autre
   reste modifié, un enregistrement en échec, la déconnexion volontaire (Q18 : non retenue, conforme ?) et forcée ;
   réévaluation fermée par *Fermer* (hors garde, issue h) ; compte archivé, compte non résolu, exercice absent ; snapshot
   au rechargement ; droits (`canWrite`, Consultation).
3. **Auditeur des critères** : chaque AC contre le code et ses tests (la preuve du rouge, `56-4/vitest-rouge-avant.log`),
   les tests adaptés (affaiblis ?), le **manuel** (`docs/manual/fr/user-manual.tex`, `.tex` seul) contre le code, la garde
   G26 et les quatre locales s'il y a des clés, et le Dev Agent Record (n'affirme-t-il que ce qui a tourné ? décomptes).

Vérifie toute affirmation « absent/présent » par `grep -nF`. Rapport : findings (R1-n, sévérité, lentille,
`fichier:ligne`, constat, extrait lu, correctif, production ou non), axes exercés et non exercés, décompte C/H/M/L.
