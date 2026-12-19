# Validation de la fiche 94-4 (tests du frontend et E2E) — passe 2 (ciblée)

Tu es une lentille de validation **adversariale**, en contexte frais. Tu écris en français. **Modèle : Haiku** (passe ciblée ; la première passe, Opus, ne l'était pas). Une seule lentille.

## Objet

**Ce que la remédiation de la passe 1 a écrit, et rien d'autre** : le seul commit de remédiation de `_bmad-output/implementation-artifacts/94-4-tests-frontend-e2e.md` (`git log -2` ; `git diff HEAD~1 HEAD -- _bmad-output/implementation-artifacts/94-4-tests-frontend-e2e.md`, un diff unique aplati). Lentille unique : **ces lignes ajoutées sont-elles vraies au code, et la fiche reste-t-elle cohérente avec elles ?** Ne relis pas le reste de la fiche (validé en passe 1).

Les changements à relire : (1) T2 (Échap pendant l'envoi) et M3 abandonnés, T1 et T2 (ex-T3) gardés ; (2) mutations renumérotées M1 à M17 ; (3) G1 : littéral et échappement interdits, zéro exemption ; (4) G2 à deux motifs, onze sites E2E (dont `contacts.spec.ts:285`) et treize Vitest, 24 sites ; (5) quatorze sites Vitest corrigés dans la story (D9, second tableau) ; (6) #1089 : « inatteignable », preuve bits-ui, fermeture au Project Lead ; (7) Q2 tranchée, #1144 dans la story ; (8) M6 (`toLocaleUpperCase`), M11 « rougit d'autres tests » ; (9) `networkidle` et M8, M9 jouées trois fois ; (10) décomptes : 588 fichiers, 30 U+00A0 dans 15 fichiers, dix sites U+202F dont un littéral, deux copies de `maxlength={70}`.

## Axes (à exercer tous, et à déclarer)

1. **Prémisses des lignes ajoutées**, au code de la branche : `confirmGesture` (`ReconciliationProposals.svelte:560-562`) ferme-t-il le dialogue avant `runGesture` ? `onReject` (`:648-665`) réécrit-il le bilan après l'`await` ? `AlreadyBookedConfirmDialog` sert-il bien tous les gestes ? `ProjectReassignDialog.test.ts:99` lit-il un nœud qui porte « Exercice 2025 » et « 31.03.2026 » ? Les lignes citées des quatorze sites Vitest sont-elles exactes ?
2. **Recompte de zéro** (périmètre : `git ls-files` des `frontend/src/**/*.test.*` et `frontend/tests/**/*.ts`) : fichiers de test (588) ; sites U+202F et U+2009 sous les formes littérale, ` `, `\u{202f}`, `0x202f` (dix, dont un littéral) ; U+00A0 (trente, quinze fichiers) ; `toContainText` d'un nombre nu de 1 à 3 chiffres hors commentaire (onze) et de 4 chiffres (trois) ; `textContent).toContain('<1 à 3 chiffres>')` (treize) et le total Vitest avec l'attribut `title` (quatorze, sept fichiers) ; `maxlength={70}` (deux). Un écart est un finding.
3. **G1 et G2 tels que réécrits.** Le motif de G2 attrape-t-il chacun des 24 sites et aucun des laissés (`'1000'`, `'1026'`, `'1020'`, `TrialBalanceView.test.ts:247`) ? La sonde à option (`toContainText('320', { timeout: 5000 })`) est-elle couverte ? G1 sans exemption passe-t-il à l'état de la branche une fois `AutoBackupSection.test.ts:475` corrigé (les neuf sites formés par code ne portent ni littéral ni échappement) ? Le fichier de la garde peut-il s'écrire sans porter lui-même une forme interdite ?
4. **Numérotation et renvois.** M1 à M17 sans trou ni doublon ; chaque renvoi (AC, tâches, grep, Dev Agent Record, Change Log) pointe la bonne mutation ; plus aucune trace de T3, M6b, Q2 hors de l'entrée historique du Change Log ; « douze issues » vrai ; la liste de fichiers du Dev Agent Record couvre D9 (douze specs, tests Vitest).
5. **Manuel** (`docs/manual/`, PDF compris, aplati : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, sortie standard seulement) : « aucune règle visible attendue » reste-t-il vrai (limite de 70 caractères, « sélectionnée(s) », « Autres (n) ») ?
6. **Hygiène** : aucun chemin de la station, aucun nom de personne, aucun mot-clé de fermeture dans le commit (`git log -1 --format=%B`), YAML de `sprint-status.yaml` lisible, statut `drafted` aligné.

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier (pas de redirection, `tee`, fichier temporaire). N'exécute **aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python`, `cargo`, `make`, `docker`, `gh`, `curl`, `sed -i`, ni `git` autre que `git log`, `git show`, `git diff`, `git grep`, `git ls-files`, ni aucun script du dépôt (**`scripts/prepare-release.sh`, `scripts/langage-clair.py`, `scripts/regen-test-schema.sh` et tout script mutant compris**). Permis : `grep`, `sed -n`, `cat`, `ls`, `find`, `pdftotext … -`. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` (ou `git grep`) **citée**. Un finding CRITICAL ou HIGH qui affirme une absence se prouve par `grep -nF` cité avant d'être retenu.

## Rapport

Moins de 30 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, chaque finding avec sa preuve citée, puis **la liste des axes exercés et non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe.
