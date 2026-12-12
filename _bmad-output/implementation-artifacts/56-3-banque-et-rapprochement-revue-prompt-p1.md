# Story 56-3 — revue de code P1 (complète, trois lentilles)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-3/rapport-p<N>.md`.

Objet : les commits de la story, `9514f0c80` (tests rouges), `5d5887cd1` (code), `22f12e612` (correctif), `35670bdea`
(manuel), `005c09f64` (E2E), fichiers hors `_bmad-output` (`git show <sha>` pour chacun ; les commits de la 56-2
intercalés ne sont pas l'objet). Fiche : `_bmad-output/implementation-artifacts/56-3-banque-et-rapprochement.md` (AC-1
à AC-10, décisions du 2026-11-26 soir et du 2026-11-28, T0, écarts E1 à E4, Dev Agent Record) ; fichier d'epic :
`_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`, D1 à D14 et § *Décisions du mainteneur du 2026-11-28*.
Règles : `CLAUDE.md`.

1. **Chasseur aveugle** (le diff seul) : `split-around-placeholder.ts` ; `CancelReconciliationDialog.svelte` (lecture de
   l'écriture, promesse, repli) ; `LetteringGroupPanel.svelte` (`latestLine`) ; `bank-accounts/+page.svelte`
   (`AccountLink`, `snapshot` des bascules, `reloadSeq`, garde du formulaire) ; `BankAccountJournalLinkForm.svelte` ;
   `RulesList.svelte`, `ReconciliationProposals.svelte` (R1) ; la garde `unsaved-changes.svelte.ts` et
   `UnsavedChangesDialog.svelte` (montage au layout, `beforeNavigate`, `beforeunload`, rejeu de la navigation, focus) ;
   les fixtures E2E déplacées.
2. **Cas limites** : la garde — valeur remise à l'origine (garde levée), enregistrement réussi ou en échec, déconnexion
   forcée (session expirée ou révoquée : jamais retenue, décision du mainteneur), *Retour* du navigateur (`popstate`),
   lien externe, fermeture d'onglet, deux formulaires, démontage, navigation rejouée (cible, options perdues) ; la
   séquence des lectures (`reloadSeq`) ; marqueur absent de la traduction ; `matchedEntryId` nul ; lecture de l'écriture
   en échec ; groupe à une ligne, dates égales ; compte non configuré ; Wise.
3. **Auditeur des critères** : chaque AC contre le code et ses tests (les mutations M1 à M10 nommées sont-elles tuées ?),
   les quatre locales des trois clés `common-unsaved-changes-*`, le **manuel** (`docs/manual/fr/user-manual.tex`, `.tex`
   seul) contre le code, et le Dev Agent Record (n'affirme-t-il que ce qui a tourné ? les décomptes se recomptent).

Vérifie toute affirmation « absent/présent » par `grep -nF`. Rapport : findings (R1-n, sévérité, lentille,
`fichier:ligne`, constat, extrait lu, correctif, production ou non), axes exercés et non exercés, décompte C/H/M/L.
