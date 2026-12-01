# Story 56-5 — revue de code P1 (complète, trois lentilles)

Contexte frais. **Lecture seule** : aucune écriture dans le dépôt, aucun git qui écrit, ni `gh`, ni script mutant
(`scripts/prepare-release.sh`, `npm install`…), ni serveur, ni base, ni `cargo`/`npm`. Seul fichier écrit :
`$GATE_LOGS/s56-dev2/revue-56-5/rapport-p<N>.md`.

Objet : les commits de la story, `97ddd1488` (tests rouges), `a978acabe` (code), `e9c3a3df6` (manuel), `ad7515faa`
(`sitesTotal`), `1c665d9f8` (E2E), fichiers hors `_bmad-output` (`git show <sha>` ; les commits de la 56-3 intercalés ne
sont pas l'objet). Fiche : `_bmad-output/implementation-artifacts/56-5-liens-vers-l-ecriture.md` (R-1 à R-3, décisions du
2026-11-28, AC, T0, écarts 1 à 9, Dev Agent Record) ; fichier d'epic `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`,
D1 à D14 et § *Décisions du mainteneur du 2026-11-28*. Règles : `CLAUDE.md`.

1. **Chasseur aveugle** (le diff seul) : `EntryLink.svelte` (`entryHref`, `onclick`), `LedgerIconLink.svelte`,
   `AccountLink.svelte` (`hideUnresolved`), `highlight.ts` (`afterFirstPaint`), `JournalReportView`, `GeneralLedgerView`
   (`openEntry`, remplacement de l'URL, focus au lien de la pièce), `ProjectExpensesView`, la vue d'une écriture
   (`journal-entries/[id]/+page.svelte` : ligne surlignée, `editing` remis à la vue au changement d'`id`/`lineId`), la
   liste des écritures (E1), les postes ouverts (BE10 à BE12, L1), la page des rapports (Q1).
2. **Cas limites** : `lineId` absent, inconnu, d'une autre écriture ; écriture en édition puis lien ou *Retour* (R-3 : la
   saisie abandonnée — est-ce conforme à la décision du mainteneur sur la garde ?) ; Grand livre « tous les comptes »,
   URL déjà juste, `replaceState` rejeté ; filtre vide, compte archivé, mode cumulé de Q1 ; droits (`canWrite`) ;
   clavier et lecteur d'écran (le texte `sr-only` de l'icône, focus) ; module de *Retour* de la 56-2 et garde de la 56-3
   face aux nouveaux liens.
3. **Auditeur des critères** : chaque AC contre le code et ses tests (la preuve du rouge, `56-5/vitest-rouge-avant.log`),
   la garde `href` de l'AC-2 (`garde-href-t0.txt`, `garde-href-apres.txt`), les tests existants adaptés (sont-ils affaiblis ?),
   le **manuel** (`docs/manual/fr/user-manual.tex`, `.tex` seul) contre le code, et le Dev Agent Record (n'affirme-t-il que
   ce qui a tourné ? les décomptes se recomptent).

Vérifie toute affirmation « absent/présent » par `grep -nF`. Rapport : findings (R1-n, sévérité, lentille,
`fichier:ligne`, constat, extrait lu, correctif, production ou non), axes exercés et non exercés, décompte C/H/M/L.
