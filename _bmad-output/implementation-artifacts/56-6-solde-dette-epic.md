# Story 56-6 : solde de la dette de l'epic

Status: done

Epic : `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md`. Release : celle de l'epic, **avant le tag**. Règle :
`CLAUDE.md` § *Priorités des défauts*, puces « Un LOW de revue qui touche la production peut se corriger dans la story » et
« Une story de solde à la fin de chaque epic ».

## Story

En tant que mainteneur,
je veux que la dette laissée par les revues des stories 56-1 à 56-5 soit soldée avant la release,
afin que l'epic ne fasse pas monter le compte d'issues ouvertes par sa propre dette.

## Périmètre

- **La dette des stories de l'epic** : les points des revues des stories 56-1 à 56-5 (validation et code), et ceux de la
  revue du code d'intégration. Ils doivent siéger dans du code ou un texte écrit par une story 56-x, et ne pas avoir été
  corrigés dans leur story. Un défaut trouvé dans le code de l'Epic 55, 46, 47 ou 39 reste à son epic, en issue à son nom.
- **Exclus** :
  - les issues a) et b) de l'epic, livrables fermés par la PR de l'epic ;
  - les issues c), d) et e), hors epic ;
  - toute issue antérieure au kickoff ;
  - un LOW corrigé sur place par la boucle de revue de sa story.
- **Plafond : au plus 2 issues**, fixé au kickoff. Au-delà, les suivantes restent ouvertes, nommées à la rétrospective
  avec leur raison. Un correctif qui toucherait plus de cinq modules n'est pas pris.
- Frontend seulement ; aucune migration ; aucun changement de l'API.

## D'où vient la liste (l'agent de l'epic n'a pas `gh`)

- **Source** : les Change Logs et les sections *Issues à ouvrir* des Dev Agent Records des fiches 56-1 à 56-5 ; le journal
  de la revue du code d'intégration (`$GATE_LOGS/s56-integration/`), selon la table de routage
  ci-dessous. Chaque fiche 56-x écrit dans sa section *Issues à ouvrir* les points non
  corrigés : **sévérité, site (`chemin:ligne`), texte de l'issue**, avec « Epic 56, story 56-x » dans le corps.
- **Recoupement** sur GitHub, par le mainteneur ou son agent : `gh issue list --state open --search '"Epic 56" in:body'`.

**Routage d'un point trouvé** (par une revue de story, la revue d'intégration ou un gate de fin d'epic) :

| Le point… | Où il va | Plafond |
|---|---|---|
| bloque l'entrée dans `main` (gate rouge, défaut réel de code d'une story 56-x) | correctif dans la fiche de la story fautive (AC-8) | hors plafond |
| ne bloque pas, connu **avant** le T0 | liste du T0 (AC-1) | compte |
| ne bloque pas, trouvé **après** le T0 | issue à son nom (« Epic 56, revue d'intégration ») | hors plafond |
| siège dans le code d'un autre epic | issue à son nom, ou branche de cet epic ; la PR attend s'il bloque | hors plafond |

**Module** : au sens de la règle D10 du fichier d'epic (comptage strict : chaque dossier de `lib/features/`, de `routes/`,
`lib/shared/`, `kesh-i18n` et le manuel comptent pour un).

## Critères d'acceptation

1. **AC-1 — Liste au départ.** Au T0, le Change Log nomme chaque candidate (numéro, titre, story d'origine, site), les
   exclusions appliquées, et **au plus deux** retenues, avec le motif du choix (priorité, puis effet visible). Zéro ou une
   candidate : la story le dit, ne corrige que ce qu'il y a, et garde T0, T2 et T3. Le numéro peut manquer au T0 ; il est
   reporté avant T1.
2. **AC-2 — Preuve, selon la nature du correctif.**
   - **Comportement** faux : test (Vitest ou E2E) rouge avant le correctif, vert après ; journal
     `$GATE_LOGS/s56-6/`, dossier créé d'abord.
   - **Test manquant** : une mutation du code de production, nommée au Change Log, que le test neuf tue (journal).
   - **Texte, commentaire, manuel** : `grep` du symptôme **par sa valeur** avant et après (`CLAUDE.md` § *Propagation
     post-patch*), plus le recompte des clés i18n s'il y a lieu.
   Dans tous les cas, le symptôme est grepé sur tout le dépôt et les autres sites traités dans le même correctif.
3. **AC-3 — Fermeture par la PR.** Le mot-clé de fermeture ne s'écrit que dans le corps de la PR de l'epic, jamais dans un
   commit (`CLAUDE.md` § *Issue Tracking Rule*) ; commits en `refs #N`.
4. **AC-4 — Aucune fermeture pour le chiffre.** Aucune issue fermée sans correctif ; un défaut réel non traité reste ouvert.
5. **AC-5 — Textes, manuel, captures**, si une correction touche un texte ou un contrôle visible : quatre locales,
   `sitesTotal` de `i18n-keys.test.ts` recompté par la garde, `npm run lint-i18n-ownership` vert ; paragraphe du manuel
   nommé, `.tex` seul, PDF aplati contrôlé avant le correctif (`pdftotext … | tr '\n' ' ' | tr -s ' '`) ; captures
   (`CLAUDE.md` § *Recette visuelle*) ; à la clôture, `cargo nextest run -p kesh-i18n` et
   `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`.
6. **AC-6 — Revue.** Toute correction qui touche du code de production passe une **passe ciblée** de ce seul correctif
   (prompt versionné à côté de la fiche) ; une passe complète si elle touche plus d'un module ou change une règle ; la
   boucle se clôt sur une passe sans finding au-dessus de LOW (`CLAUDE.md` § *Review Iteration Rule* ; les remédiations
   de l'orchestrateur suivent la même boucle).
7. **AC-7 — Gates de fin d'epic** (fichier d'epic, § *Gates*), au dernier commit de code de la branche, après la dernière
   reprise et avant la PR vers `main` : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
   warnings`, les quatre commandes frontend, `scripts/gate-ci.sh kesh_ci_s56_6
   $GATE_LOGS/s56-6/gate-ci.log` (argument : une base jetable, `scripts/gate-ci.sh:8-10` ; dossier du
   journal créé d'abord ; le script refuse de tourner sous un dossier qui porte un `.env`, `scripts/gate-ci.sh:57`, or
   `<dépôt principal>/.env` existe et le worktree `kesh-e56` est dessous : T2 se joue donc dans un worktree voisin de
   `kesh/`, `<dépôt principal>/../kesh-<clé>/`, à la même révision, nommé au journal, `docs/agents-orchestration.md:21-24`), et l'**E2E complet**, jugé fichier par fichier contre
   `docs/testing.md` § *Les échecs attendus*. Tout passe par `$GATE_LOGS/heavy.sh` et le montage E2E ; le Dev Agent Record dit ce qui
   a tourné et à quel commit.
8. **AC-8 — Rouge en fin d'epic, ou défaut trouvé par la revue d'intégration.** L'epic n'entre pas dans `main`.
   - Le défaut siège dans une story 56-x : correctif porté par la fiche de cette story, hors plafond, revue selon l'AC-6.
   - Il siège dans le code d'un autre epic (55, 46, 47, 39) : le mainteneur en est averti ; le correctif va dans la branche
     de cet epic ou en issue à son nom, **jamais dans l'Epic 56** ; la PR attend.
   - Tout commit de code né de ces cas oblige à rejouer l'AC-7.

## Tâches

- [ ] **T0** — Liste des candidates (AC-1). Prérequis souhaité : les issues des sections *Issues à ouvrir* ouvertes et
      leurs numéros transmis ; à défaut, AC-1 s'applique.
- [ ] **T1** — Corrections, preuves et revue (AC-2 à AC-6).
- [ ] **T2** — Gates de fin d'epic (AC-7, AC-8).
- [ ] **T3** — Clôture : numéros des issues a) à e) et des retenues reportés au fichier d'epic (tableau *Issues*), aux
      fiches et au bloc de l'Epic 56 de `sprint-status.yaml` ; décompte des issues ouvertes et des bugs à la préparation
      du tag, demandé au mainteneur.

## Note de version

Chaque correction **visible de l'utilisateur** prend une ligne dans la note de version **de cette fiche**, rédigée pour l'utilisateur (aucun numéro
d'epic), avec `refs #N` par ligne ; une correction sans effet visible (test manquant, commentaire) n'en prend pas. La note de l'epic est assemblée
à la release depuis les notes des fiches.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (orchestrateur de l'epic, 2026-11-30).

### Completion Notes List

**T0 — candidates** (sources : *Issues à ouvrir* et Change Logs des fiches 56-1 à 56-5 à `5862cc8e1`, journal de la
revue d'intégration `$GATE_LOGS/s56-integration/journal.md`). Aucun numéro d'issue : l'agent de l'epic n'a pas `gh`,
les points ne sont pas encore ouverts (AC-1 : « le numéro peut manquer au T0 »).
- C1 — 56-3, P4 : la navigation rejouée par *Quitter sans enregistrer* perd les options d'un `goto` d'origine
  (`unsaved-changes.svelte.ts`, `leaveWithoutSaving`). **Écartée** : l'objet `Navigation` que `beforeNavigate` passe ne
  porte ni `replaceState`, ni `noScroll`, ni `keepFocus` ; le correctif demanderait d'envelopper `goto` partout. Sans
  effet sur les pages gardées (seuls des liens, le menu et le *Retour* du navigateur y partent). Reste en issue.
- C2 — revue d'intégration de la 0.22.0, F2 (LOW) : le dialogue d'annulation lit l'écriture du règlement pour son
  exercice alors que la vue porte sa date depuis la 53-6a (`reversalDate`, « celle de l'écriture du rapprochement »,
  `crates/kesh-api/src/routes/reconciliation.rs:6121-6124`) ; requête redondante, commentaire faux. **Retenue** (code de
  la 56-3).
- C3 — revue d'intégration, F3 (LOW) : commentaires des compteurs de la fusion « à confirmer » alors que la garde les
  avait confirmés. **Retenue** (texte de tests, écrit par la fusion de l'epic).
- Exclues (code antérieur à l'epic, à leur issue) : contraste d'une ligne close des comptes bancaires (28-4b), pied
  `<dl>` des postes ouverts, `<dl>` de la section Organisation de `/settings`, contraste de « Rien à signaler » de K9,
  `Button` dans `Dialog.Close` des exercices ; enhancements : ligne surlignée amenée à l'écran (56-5), bouton *Retour* de
  la vue d'une écriture (antérieur). Soldées dans leur story : les issues 1 et 2 de la 56-4.
- Motif du choix : C2 touche un comportement (une requête par ouverture du dialogue), C3 un texte faux ; C1 n'a pas de
  correctif dans le périmètre.

**T1 — corrections et preuves**
- C2 : rouge d'abord (`$GATE_LOGS/s56-6/vitest-rouge.log` : 1 échec sur 32, le lien restait en `SPAN`) ; `gapAt` dérivé
  (`{ date: reversalDate }`, sinon l'exercice lu), la lecture de l'écriture gardée comme repli ; Vitest
  `features/reconciliation` 611/611 (`vitest-vert.log`). Commits `13abf1d5c`, `bd15465bf`. Symptôme grepé : aucune
  autre lecture d'écriture pour un exercice déjà porté par une vue de rapprochement (`grep -rn getJournalEntry
  frontend/src/lib/features/reconciliation`).
- C3 : `i18n-keys.test.ts:1348`, `i18n-libelle-en-dur.test.ts:529` ; gardes 52/52 (`gardes.log`). Commit `74aed67b0`.

**T2 — gates de fin d'epic** à la tête `917afd2c3` (après la reprise de la 0.22.0 et toutes les stories ; journaux
`$GATE_LOGS/s56-dev2/fin/`) :
- `cargo fmt --all -- --check` vide, `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy/`).
- `scripts/gate-ci.sh kesh_ci_e56` sur un clone `git clone --shared` de la branche à `917afd2c3`, hors de l'arbre qui
  porte le `.env` (`gate-ci.sh` de `fin/`, cible `kesh-targets/gate-ci-e56`) : **7227 passés, 0 échec, 24 ignorés**
  (`gate-ci-3.log`). Un premier essai par `git archive` (`gate-ci-1.log`) faisait échouer les deux gardes de
  `textes_coherents` qui lisent `git ls-files` (G26, chemins de station) : outillage, corrigé par le clone.
- Frontend : `check` 0 erreur (30 avertissements antérieurs), `lint-i18n-ownership` vert, `test:unit` **6423/6423**
  (360 fichiers), `build` vert (`front/`).
- E2E complet, seul en vol : **616 passés, 8 échecs, 20 ignorés** (`e2e-complet/`), jugés fichier par fichier : les sept
  de la KF-029 (#97 : `mode-expert` ×2, `onboarding-path-b` ×2, `onboarding` ×3) et `bank-import.spec.ts:130` (#1489,
  `rowsBefore` compté avant le chargement de la liste ; même échec sur d'autres branches, `$GATE_LOGS/s55-main/`,
  `s47-4/`, `s37-1/final3/` ; l'epic ne touche ni la page ni le module de l'import bancaire). Aucune attente de connexion
  (enquête : `$GATE_LOGS/s56-dev2/enquete-connexion/constat-2026-11-28.md`).
- AC-8 : aucun rouge imputable à l'epic ; aucun commit de code après ces gates.

**T3 — clôture** : les numéros des issues a) à l) et des points des *Issues à ouvrir* restent à reporter par le
mainteneur ou son agent (l'agent de l'epic n'a pas `gh`) ; le décompte des issues ouvertes et des bugs à la préparation
du tag est demandé au mainteneur.

### Issues à ouvrir

- **P4** — C1 ci-dessus (« Epic 56, story 56-6 », site `frontend/src/lib/shared/navigation/unsaved-changes.svelte.ts`,
  `leaveWithoutSaving`) : la navigation rejouée après *Quitter sans enregistrer* part sans les options du `goto`
  d'origine (`replaceState`, `noScroll`, `keepFocus`), que SvelteKit ne transmet pas à `beforeNavigate`.

### File List

- `frontend/src/lib/features/reconciliation/CancelReconciliationDialog.svelte`, `CancelReconciliationDialog.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`

## Change Log

- 2026-11-26 : fiche créée au kickoff de l'Epic 56.
- 2026-11-26 : validation P1 (Sonnet) 0/0/4/5, remédiée : preuve selon la nature du correctif (V1-1), revue des corrections de production (V1-2), fermeture par la PR et note de version de la fiche (V1-3), rouge venu d'un autre epic ou de la revue d'intégration (V1-4) ; LOW V1-5 à V1-9 repris (report des numéros, chemins absolus, `.env` au-dessus de l'arbre, textes et captures, source élargie aux Change Logs). Reprise des garde-fous gagnés par la 55-4 en huit passes.
- 2026-11-26 : validation P2 ciblée (Haiku) 0/0/1/5, remédiée : table de routage des points trouvés (V2-1) ; chemins absolus, `heavy.sh`, dossier créé (V2-2) ; T2 dans un worktree voisin hors de l'arbre au `.env` (V2-3) ; « module » défini (V2-5) ; note de version des seules corrections visibles (V2-6). Annoté : l'entrée de la P1 disait « LOW V1-5 à V1-9 repris » ; V1-6 et V1-7 ne l'étaient qu'à moitié (V2-4).
- 2026-11-26 : validation P3 ciblée (Sonnet) 0/0/0/3 — **validation terminée**. Tendance : P1 Sonnet 0/0/4/5 → P2 ciblée Haiku 0/0/1/5 → P3 ciblée Sonnet 0/0/0/3. Les trois LOW se reprennent au **T0**, ligne lue citée au Change Log : V3-1 (« module » défini par énumération, sans renvoi à D1 ; i18n et manuel suivent la correction), V3-2 (citer `scripts/gate-ci.sh:55-58` et `docs/ci.md:102` ; worktree détaché `git worktree add --detach` puis `cp -al` de `node_modules`), V3-3 (ligne 3 de la table élargie aux passes AC-6 et aux gates).
- 2026-11-26 : définition du module alignée sur D10 (P4 du fichier d'epic, V4-5), sans autre changement ; V3-1 de la P3 est ainsi repris.
- 2026-11-30 : T0 et T1 (orchestrateur) : C2 et C3 retenues, C1 écartée (Completion Notes) ; passe ciblée de C2 à suivre.
- 2026-11-30 : **passe ciblée P1** (Sonnet, `…-revue-prompt-p1.md`, `$GATE_LOGS/s56-6/revue-p1.md`) **0/0/0/2**, aucun
  correctif requis : R1-1 (le repli n'est exercé qu'avec `reversalDate` nul ; `matchedEntryId` nul avec une date ne vient
  pas du serveur) ; R1-2 (résolution par la date et non par l'exercice de l'écriture, identiques tant que l'écriture est
  datée dans son exercice ; une date hors exercice laisse le compte en texte). `reversalDate` vérifié : `je.entry_date`
  de l'écriture liée (`crates/kesh-db/src/repositories/reconciliation_cancel.rs:611-627`). **Revue de T1 terminée.**
  Reste T2 (gates de fin d'epic) et T3.
- 2026-11-30 : T2 (gates de fin d'epic verts à `917afd2c3`) et T3 ; statut `done`.
