# Epic 56 — passe de validation ciblée P3 sur le versement des décisions du mainteneur du 2026-11-28

Lentille unique, contexte frais. **Lecture seule** : n'écris, ne modifie, ne commite rien dans le dépôt ; n'exécute aucun
script mutant (`scripts/prepare-release.sh`, `npm install`, `cargo`, `git commit`, `git stash`…), ni `gh`. Ton seul
fichier écrit est ton rapport, dans `$GATE_LOGS/s56-dev2/validation-decisions/rapport-p<N>.md`.

Dépôt : `le worktree de l'epic (donné par l'orchestrateur)` (branche `epic/56-liens-de-compte-v2`).

## Objet

Le seul diff du versement : `git diff <BASE> <HEAD> -- _bmad-output` (bornes données par l'orchestrateur). Il touche le
fichier d'epic `_bmad-output/planning-artifacts/epic-56-liens-de-compte.md` et les fiches
`_bmad-output/implementation-artifacts/56-2-*.md`, `56-3-*.md`, `56-4-*.md`, `56-5-*.md` (et `sprint-status.yaml`).

La référence : les décisions du mainteneur, verbatim,
`$GATE_LOGS/s56-kickoff/decisions-guy-2026-11-28.md`.

## Axes (déclare, pour chacun, s'il a été exercé)

1. **Fidélité aux décisions** : chaque groupe (A à E), X3, Q4 « non soumis », la garde (texte du dialogue, deux boutons,
   *Rester* par défaut, « modifié » = différent du chargé, valeur remise → garde levée, enregistrement → garde tombe,
   `beforeunload`, jamais de blocage d'une déconnexion forcée, portée), la recherche hors epic (#1647), D → #1774. Rien
   d'ajouté qui contredise, rien d'omis.
2. **Cohérence interne** : le fichier d'epic et les quatre fiches disent la même chose (stories, ordre 56-5 avant 56-4,
   modules, clés i18n, noms de composants, `data-testid`) ; aucune phrase restée de l'ancienne D12 (« refuse de partir »,
   `common-unsaved-changes-blocked`, `UnsavedChangesAlert`, avis `role="alert"`) qui contredise la nouvelle. Grep large.
3. **Faisabilité au code** : vérifie au code les prémisses citées (au moins : `authState.clearSession()` avant
   `window.location.replace` dans `frontend/src/lib/shared/utils/api-client.ts`, `lib/app/stores/session-idle.svelte.ts`,
   `routes/(app)/+layout.svelte` ; `dirty` de `lib/features/settings/CurrencySettingsSection.svelte` ; `AccountLink.svelte`
   et ses `children` ; R1 dans `lib/features/reconciliation/ReconciliationProposals.svelte` ; la sémantique SvelteKit de
   `beforeNavigate`/`cancel()` pour `popstate` et `leave` dans `frontend/node_modules/@sveltejs/kit/src/runtime/client/client.js`).
4. **Testabilité des AC** neufs ou récrits (56-3 AC-9, AC-10 ; 56-4 AC-8, AC-9 ; 56-5 AC-8, AC-9, AC-10) : chacun a un
   constat exécutable, des mutations qui tuent, et rien d'inatteignable.
5. **Comptage des modules** (règle D10 du fichier d'epic) : vérifie les comptes déclarés de 56-3 (six), 56-4 (six,
   Q16), 56-5 (cinq) contre les fichiers nommés.
6. **Taille** : six stories au plus, aucune story neuve.

## Rapport

Pour chaque finding : identifiant (V-n), sévérité (CRITICAL, HIGH, MEDIUM, LOW), fichier et ligne, constat, prémisse
lue (citation du code ou du texte), correctif proposé. Puis la liste des axes **exercés** et **non exercés**. Un « 0 »
sans cette liste ne compte pas. Termine par le décompte C/H/M/L.

## P3 : passe ciblée sur la seule remédiation de la P2

Le rapport P2 est `$GATE_LOGS/s56-dev2/validation-decisions/rapport-p2.md` (0/0/3/3). Relis **le seul commit de la
remédiation P2** : chaque finding W-1 à W-6 est-il traité ? La remédiation introduit-elle une contradiction, une prémisse
fausse au code (vérifie : `crates/kesh-api/src/routes/reconciliation.rs:4489` ; `routes/(app)/settings/+page.svelte`
blocs `nameBase`… `:174-194`, verrou `:1155-1184` ; `lib/features/settings/SessionIdleSection.svelte` ;
`routes/(app)/reports/+page.svelte:732`) ou un AC non testable ? Cherche les copies du symptôme dans les fichiers du
versement (« cinq modules » de la 56-5, `onOpenEntry`).
