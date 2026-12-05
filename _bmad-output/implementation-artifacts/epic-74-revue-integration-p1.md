# Epic 74 — revue du code d'intégration, passe 1 (complète, une lentille : les interactions)

*Prompt versionné (`CLAUDE.md` § *Review Iteration Rule*, « Le prompt d'une passe se versionne » ; § *Travailler à
plusieurs développeurs* → *Fusions et fichiers communs* : « Toute PR d'un epic vers `main` passe une revue du code
d'intégration »). Passe 1 : complète, contexte frais, jamais un modèle de passe ciblée.*

## Contexte

Dépôt Kesh (comptabilité suisse ; Rust/Axum, SvelteKit, MariaDB). Worktree de l'epic : `<worktree epic-74>` (le
chemin est donné par l'orchestrateur au lancement). Branche `epic/74-nos-defauts`, tête `36809abae`, base
`origin/main` `fb291efc2` (v0.23.0). Six stories (74-1, 74-2, 74-3, 74-4a/74-4b, 74-5, 74-6) ont chacune eu leur revue
de code sur leur branche, puis ont été fusionnées l'une après l'autre (`--no-ff`), souvent après reprise de l'epic
dans la story. **Personne n'a relu les interactions entre elles** : c'est l'objet de cette passe.

À lire d'abord : `CLAUDE.md` (racine), le fichier d'epic `_bmad-output/planning-artifacts/epic-74-nos-defauts.md`, et
les sections « Notes de version » des fiches `_bmad-output/implementation-artifacts/74-*.md`.

## Ce qu'on cherche — des défauts d'interaction SANS conflit de texte

## Axes (à déclarer exercés / non exercés dans le rapport)

- **A1 — Commits de fusion.** Lire chaque fusion de `git log --merges fb291efc2..36809abae` en diff de re-fusion
  (`git show --remerge-diff <sha>`) ou par `git diff <parent>^1 <merge>` / `<parent>^2 <merge>`. Toute résolution qui
  perd une intention d'un côté, garde deux versions d'une même règle, ou ajoute un code que ni l'un ni l'autre parent
  ne porte.
- **A2 — Ordre des gardes de la réconciliation (74-1 × 74-2).** 74-1 refuse un compte de prestataire
  (`BANK_ACCOUNT_IS_PROVIDER`), 74-2 refuse une réception de versement déjà écrite
  (`RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`) sur les mêmes routes (`crates/kesh-api/src/routes/reconciliation.rs`,
  `reconciliation_group.rs`, `crates/kesh-db/src/repositories/reconciliation_link.rs`). Pour chaque route
  (`proposals`, `accept` — chaque type de proposition et les règlements groupés clients et fournisseur —, `manual`,
  `split`, `link`, `link-candidates`, `group-candidates`, `entry-candidates`, `link-entry`) : quelle garde passe en
  premier, est-elle rejugée sous le verrou dans la transaction d'écriture, l'ordre est-il le même partout, et le dit-on
  pareil dans `docs/api-external.md`, le manuel utilisateur et les notes de version. Un code de refus qui masque
  l'autre de façon incohérente d'une route à l'autre est un défaut. Les tests de l'une passent-ils encore parce qu'ils
  ne croisent pas la garde de l'autre (test muet) ?
- **A3 — Frontend de la réconciliation.** `ReconciliationProposals.svelte`, `already-booked.ts`,
  `failed-proposal-label.ts`, `AlreadyBookedConfirmDialog.svelte`, `+page.svelte` : les libellés et désactivations de
  74-1 et 74-2 coexistent-ils sans se contredire (un bouton désactivé par l'une, réactivé par l'autre ; un code
  `failed[]` sans libellé) ?
- **A4 — Bulle « i » (74-4) × garde des classes de lien (74-5, `link-class.test.ts`) × `AccountLink` /
  `LedgerIconLink` / `EntryLink` touchés par 74-4, 74-5 et 74-6.** La garde de 74-5 couvre-t-elle les sites ajoutés
  par 74-4 (formulaires de facture, facture fournisseur, écriture, vue d'une écriture) ? La bulle introduit-elle des
  liens qui échappent au soulignement léger, ou la garde l'interdit-elle à tort ?
- **A5 — Rapports par groupes (74-3) × Fluent (74-5, 74-6).** Le suffixe « (comptes seuls) » de 74-3 et les clés
  d'exercice/guillemets de 74-5 et 74-6 : mêmes clés touchées en sens contraire, une locale oubliée, un texte en dur,
  un test Vitest ou Rust qui fige l'ancien libellé, la sortie PDF/CSV contre l'écran.
- **A6 — i18n et compteurs.** Les quatre `crates/kesh-i18n/locales/*/messages.ftl` : clés en double, clé ajoutée par
  une story et retirée par une autre, locale manquante ; `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts`
  et ce que la garde recompte ; `i18n-libelle-en-dur.test.ts`.
- **A7 — Docs et manuel.** `docs/api-external.md`, `docs/manual/fr/user-manual.tex`, `admin-manual.tex` : une phrase
  d'une story rendue fausse par une autre ; les deux avertissements de contrat (74-1, 74-2) cohérents entre eux et
  avec le code (codes, statuts, champs de `details`, routes restées ouvertes) ; marque « depuis la v0.24.0 ».
- **A8 — Planification.** `sprint-status.yaml` (bloc de l'epic 74) et le fichier d'epic : statuts, liste des issues,
  notes de version et décomptes cohérents avec les fiches et le code.
- **A9 — Lecture additive `GET /accounts/{id}/summary` (74-4a) × 74-6** (tri des derniers mouvements, libellés
  d'exercice) et × le serveur MCP (non servi) : cohérence code / doc / tests.
- **A10 — Diff complet** `git diff fb291efc2 36809abae` : toute autre interaction (même registre, même helper de test,
  même erreur `DbError`/`AppError` touchés par deux stories).

## Méthode imposée

- **Vérifier chaque finding au code** (`grep -nF`, lecture du fichier à la tête `36809abae`) avant de le rapporter ;
  citer fichier:ligne et l'extrait lu. Un finding non vérifié ne se rapporte pas.
- Sévérités : CRITICAL / HIGH / MEDIUM / LOW (`CLAUDE.md` § *Review Iteration Rule*). Distinguer ce qui est un défaut
  d'interaction de ce qui est un défaut propre à une story (à signaler aussi, marqué comme tel).
- Pour chaque finding : site(s), prémisse vérifiée, effet, correctif proposé, test qui le rougirait.

## Interdits

- Lecture seule : **n'écrire aucun fichier**, aucun commit, aucun `git checkout`/`stash`/`reset`, aucune commande qui
  écrit (dont `scripts/prepare-release.sh`, `scripts/test-fast.sh`, `npm run …`, `cargo build/test`, toute base
  MariaDB). Pas de `git push`, pas de `gh`, pas d'accès réseau.

## Rapport

1. Liste des findings par sévérité, chacun vérifié (extrait cité).
2. **Axes exercés** (A1 à A10, avec ce qui a été lu) et **axes non exercés** ou exercés en partie, avec la raison. Un
   « 0 finding » sans cette liste ne compte pas.
