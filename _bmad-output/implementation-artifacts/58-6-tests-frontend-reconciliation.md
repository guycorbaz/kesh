# Story 58-6 : Tests frontend de la réconciliation — dix trous de couverture et une garde morte (#1078, #1079, #1080, #1082, #1083, #1084, #1088, #1090, #1091, #1093)

Status: done (close le 2026-11-28 ; validation P1 Opus 0/0/4/6, P2 Sonnet 0/0/0/7 ; revue P1 Opus 0/0/1/7, P2 ciblée Sonnet 0/0/0/1 ; gate complet idefix à d595d3fe6 vert, E2E 563 + 7 KF-029)

*Fiche rédigée le 2026-11-28 (Sonnet 5.5, en autonomie), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-58-6`, branche
`story/58-6-tests-frontend-reconciliation` partie de `epic/65-nettoyage-suite` / `main` à `287deea33` (v0.20.1). Fichier d'epic :
`_bmad-output/planning-artifacts/epic-65-nettoyage-suite.md` (§ *Story 58-6*). Epic 65 (nettoyage), release visée : vendredi 2026-12-04 (coupure jeudi 2026-12-03 au soir).
Port E2E **3656**, bases `kesh_586` et `kesh_e2e_586`. **Aucune migration, aucun changement d'API, aucun texte visible, aucune règle métier changée** : la story ne touche que des
tests, et un seul morceau de code de production, la garde morte de #1088 (retrait). Pour écrire la fiche, une seule mutation a été jouée (retrait de l'effet de
`ManualMatchModal.svelte`, restauré, `git status` vide) ; aucun gate complet n'a tourné.*

## Story

En tant que mainteneur de Kesh, je veux que dix tests de la réconciliation, que la revue de code avait relevés comme verts sans rien prouver (assertion qui passe aussi sur l'ancien
code, état déjà vrai avant ce qu'on attend, clic synthétique, nombre qui accepte « 10 », bornes non testées, comportement non fixé), prouvent ce qu'ils annoncent, et qu'une garde
que plus aucun chemin n'atteint soit retirée, afin qu'une mutation du code de production fasse rougir un test, et non qu'on le découvre sur les livres.

## Contrôle de couverture (règle du 2026-11-26 : on vérifie qu'une issue n'est pas déjà couverte avant de la retenir)

Chaque issue a été relue (`gh issue view`, lecture seule) et le test visé cherché au code de `287deea33`. `git log --all --grep` sur chaque numéro ne rend aucun commit. Les dix issues
sont ouvertes ; **aucune n'est déjà corrigée, aucune ne révèle de défaut de production** : les dix restent. Les numéros de ligne de la colonne « au code » remplacent ceux des issues (qui ont bougé).

| # | Au code (`287deea33`) | Verdict |
|---|---|---|
| #1078 | `reconciliation-manual-entry.spec.ts:239` : `expect(corps.counterpartyAccountId).toBe(capital!.id)` ; le test (l. 173-247) rougit par `toHaveValue(libelle)` (l. 229) avant d'y arriver. Avant la 35-7, le brouillon `zzz` restait affiché mais `2000` partait déjà : l'assertion est verte sur l'ancien code. | **gardée** (l. 239, non 236-237) |
| #1079 | `ManualMatchModal.test.ts:340` `expect(champ().value).toBe('')` précède `:341` `submit.disabled` et `:343` (`manualMatchTransaction` non appelé). **Vérifié par mutation** (effet `keepOfferedCounterparty` du composant neutralisé) : l. 340 **passe**, l. 341 rougit seule. L'assertion du texte est donc muette, mais le test **rougit** déjà ; le défaut est l'ordre et l'absence d'explication. | **gardée**, plus étroite que l'issue : réordonner et dire pourquoi |
| #1080 | `TransactionSplitModal.test.ts:553` (« deux comptes restés proposés ne sont pas touchés ») et `ManualMatchModal.test.ts:348` (« un compte resté proposé n’est pas touché… »). **Vérifié par mutation** : avec l'effet neutralisé, le test Manual de la l. 348 **reste vert** (16 verts sur 17, seul le test de la l. 340 rougit). | **gardée** |
| #1082 | `reconciliation-manual-entry.spec.ts:220` `await option.dispatchEvent('mousedown');` (bloc 35-7). La l. 133 (test de la 34-3, hors issue) fait de même : jumeau corrigé dans la story (D3, C-58-6-k, AC13). | **gardée** |
| #1083 | `TransactionSplitModal.svelte:110-116` (effet par ligne) ; `TransactionSplitModal.test.ts:518` (ligne 1) et `:537` (ligne 2) : deux lignes seulement ; `split-add-line` n'est cliqué qu'aux l. 218, 408 et 695, hors du bloc 35-7. `MAX_SPLITS` = 50. | **gardée** |
| #1084 | `AccountAutocomplete.svelte:343-374` (`handleKeydown`) n'a pas de branche `Tab` ; `commitDraft` (l. 467-505) jette le brouillon d'un champ strict. `grep -n Tab AccountAutocomplete.test.ts` : vide. Aucun test ne fixe « numéro complet puis Tab ». | **gardée** (l. 340-370 et 465-500, non 255-273 et 297-300) |
| #1088 | `ReconciliationProposals.svelte:520` `if (!current) return;`. **Inatteignable** : `proposals` n'est écrit qu'à la l. 204 (dans `load()`), qui commence par `pendingGesture = null` (l. 182) et passe `loading` à vrai, ce qui démonte la confirmation (`{:else}` l. 649 de `{#if loading}` l. 636) ; la sélection est vidée avec elle. Le test d'invariant existe : `ReconciliationProposals.test.ts:1899` (AC4, M4), mais pour quatre gestes sur cinq (voir D2). | **gardée** ; tranchée : **retrait** (D2) |
| #1090 | `reconciliation-already-booked-reject.spec.ts:170-177` `cliquerHors` : `expect(async () => { page.mouse.click(5, 5); expect(confirmation).toHaveCount(0, { timeout: 500 }) }).toPass({ timeout: 5000 })`. Appelée l. 235 et 335. | **gardée** |
| #1091 | `reconciliation-already-booked-reject.spec.ts:242` `toContainText('1')`. | **gardée** (l. 242) ; **site jumeau** `reconciliation-reject-unmatched.spec.ts:173`, corrigé dans la story sans issue (C-58-6-k, AC14) |
| #1093 | `ReconciliationProposals.test.ts:1790` (une signalée parmi deux cochées, `introRejetDes(2)`) et `:1811` (une cochée et signalée, `INTRO_REJET_UNE`). Ni trois cochées dont une signalée, ni toutes signalées. | **gardée** |

## Ce qui se lit au code (`287deea33`)

- **Montage des tests 35-7.** `CounterpartyModalHost.test.svelte` passe les props une à une et ne change que `bankLedgerAccountId` (bouton `host-resolve-bank`) : un `rerender` rejouerait la remise à zéro du dialogue. Les
  deux modales ont le même effet : `ManualMatchModal.svelte:94-97` (un champ) et `TransactionSplitModal.svelte:110-116` (une boucle sur les lignes), tous deux fondés sur
  `keepOfferedCounterparty` (`reconciliation-counterparties.ts:54-63` : `null` si le compte est celui de la banque, l'identifiant sinon, y compris un identifiant absent de `accounts`).
- **Message d'*Éclater*.** `TransactionSplitModal.svelte:232-241` rend « Ligne N : compte requis » pour la **première** ligne sans compte seulement : avec les lignes 2 et 3 vidées, c'est « Ligne 2 ».
- **Le champ vide ne discrimine pas.** Quand le compte de la banque sort des options, le champ s'affiche vide même si la valeur garde l'identifiant ; ce qui discrimine est
  le bouton désactivé et l'absence d'appel de `manualMatchTransaction` / `splitTransaction`.
- **`confirmGesture`** (`ReconciliationProposals.svelte:509-523`) : gère `accept` et `reject` (sélection relue), puis relit la ligne des trois autres gestes dans `proposals` ; seul le `if (!current) return;` de la l. 520 est à l'écart.
  Son doc-comment (l. 494-508) parle de « gardes défensives ».
- **Mutation de contrôle (jouée pour écrire cette fiche, restaurée)** : `if (kept !== counterpartyId) counterpartyId = kept;` remplacé par `void kept;` dans `ManualMatchModal.svelte` → `ManualMatchModal.test.ts` : **1 rouge sur 17**,
  « le compte de la banque choisi, puis identifié… » à la l. 341 (`submit.disabled`), alors que la l. 340 (`champ().value === ''`) passe ; journal `kesh-gate-logs/e65/58-6/mutation-1079-manual.log`.

## Décisions

- **D1 — #1078 : commenter et attacher au libellé, pas inventer un cas.** L'ancien code envoyait déjà le même compte : aucun cas ne fait envoyer à l'ancien code « un autre compte que celui affiché » sans changer le produit. La fiche retient les deux gestes de
  l'issue qui sont honnêtes : (a) l'assertion de la l. 239 se relie au **libellé affiché** (`libelle` relevé à la l. 223 : on en tire le numéro, on retrouve l'identifiant dans `accounts`, on compare au corps du `POST`) — elle dit « le compte affiché est
  le compte envoyé » au lieu d'un identifiant posé d'avance ; (b) un commentaire écrit que l'assertion ne rougit **pas** sur le code d'avant la 35-7 (c'est `toHaveValue` qui porte ce rouge) et qu'elle garde le défaut inverse (un champ
  qui montre un compte et en envoie un autre). Raison : une story de nettoyage ne bâtit pas de produit pour rougir un test ; elle écrit ce que le test prouve.
- **D2 — #1088 : retirer la garde et la relecture qui l'accompagne, après avoir étendu l'invariant au cinquième geste.** *Exercer* la garde exigerait un état que ni l'interface ni `load()` ne produisent (la confirmation est
  fermée avant que `proposals` change : l. 182, 204, 636) : un test qui le fabriquerait (en forçant `pendingGesture`) prouverait un état irréalisable. Le *retrait* demande de ne laisser aucune ligne `find` sans garde (TypeScript la refuse : `current` est
  `ReconciliationProposal | undefined`) : `confirmGesture` devient `const gesture = pendingGesture; pendingGesture = null; if (!gesture) return; runGesture(gesture);` — le `if (!gesture)` reste (typage, et double clic sur *Continuer*) ; les trois gestes `manual`/`split`/`group` reçoivent
  `gesture.proposal`, **le même objet** que `proposals.find(...)` aurait rendu (la ligne vient de `proposals`, qui n'a pas été réécrit depuis). Le doc-comment de la fonction se réécrit (plus de « gardes défensives »).
  **Le retrait repose sur l'invariant « une relecture referme la confirmation »** ; or le test qui le tient (`ReconciliationProposals.test.ts:1899`) ne couvre que `accept`, `reject`, `manual`, `split`, **pas `group`** (déclaré par 43-3). La story l'étend à `group-settlement-button` avant de retirer : sans cela, le retrait
  s'appuierait sur un geste que rien n'éprouve. Si la relecture ne referme pas la confirmation d'un geste `group` (le test rougit), **la garde est conservée** et la story se ferme sur ce constat : un vrai défaut de production, à sortir en issue.
- **D3 — #1082 : le bloc 35-7, et les sites jumeaux du module (C-58-6-k).** `reconciliation-manual-entry.spec.ts:133` (test de la 34-3), `reconciliation-split.spec.ts:152` et `reconciliation-group.spec.ts:304`, `:394`, `:752` emploient aussi `dispatchEvent('mousedown')` : même défaut, même module, même genre (inventaire : `grep -rnF "dispatchEvent('mousedown')" frontend/tests/e2e`, sept sites, dont `credit-card-statement.spec.ts:121`, hors module). Décision de l'orchestrateur du 2026-11-28 : pas d'issue ; le défaut se corrige dans la story (§ *Priorités des défauts*, « un LOW se corrige dans la story »), en tâche **sans issue** rattachée à #1082 (AC13).
- **D4 — #1084 : on fixe le comportement, on ne le change pas.** Tab ne choisit rien (D2 de la 35-7) : le test l'écrit tel quel. Faire choisir l'unique correspondance exacte serait une règle d'interface nouvelle : décision du Project Lead, hors de cette story.
- **D5 — #1090 : un état observable puis un seul clic ; repli à 100 ms mesuré.** Attendre que les animations de la confirmation soient terminées (l'attente par sondage de `destructive-buttons.spec.ts:240-250` (`expect.poll(() => page.evaluate(() => document.getAnimations().filter((a) => a.playState === 'running' && a.effect?.getComputedTiming().iterations !== Infinity).length)).toBe(0)`), déjà éprouvée en revue ; `getAnimations()…finished` est écarté (valeur de retour non sérialisable, et `finished` rejette sur une animation annulée)) puis **un seul** `page.mouse.click(5, 5)` et `toHaveCount(0)` ;
  si le rejeu discriminant (AC8) montre que cela ne suffit pas (les écouteurs de bits-ui se posent après `afterSleep(1)` et le clic est traité après un `debounce` de 10 ms : C-e354-2), repli : `waitForTimeout(100)` documenté, jamais une boucle de clics. Le commentaire de `cliquerHors` se réécrit. L'attente des animations n'est qu'un **indice** : elle mesure la fin des animations de 100 ms du dialogue (`dialog-content.svelte`, `duration-100`), non la pose des écouteurs de bits-ui ; la corrélation est probable, non établie, et c'est le `--repeat-each=10` de l'AC8 qui la confirme.
- **D6 — #1080 pour *Écriture manuelle* : une doublure qui observe l'effet.** *Écriture manuelle* n'a qu'un champ : on ne peut pas y vider « une autre ligne ». L'effet se prouve en enveloppant `keepOfferedCounterparty` d'un espion (`vi.mock('./reconciliation-counterparties', async (importOriginal) => …` avec
  `vi.fn(original)`) et en exigeant qu'il ait été appelé avec le compte conservé et l'identifiant de la banque (410) **après** `host-resolve-bank`. Pour *Éclater*, la forme de l'issue (une autre ligne sur la banque) : trois lignes, deux sur `6900`, une sur `1020`. `vi.mock` est hissé et vaut pour **tout le fichier** `ManualMatchModal.test.ts` : le choix est un mock de fichier avec l'original étalé (`{ ...original, keepOfferedCounterparty: vi.fn(original.keepOfferedCounterparty) }`), sans danger pour les autres tests (`clearAllMocks` garde l'implémentation, `restoreAllMocks` ne touche pas un `vi.fn` sous Vitest 4).
- **D7 — #1091 : le motif des autres specs.** `toHaveText(/^\s*1\s+\D/)`, déjà employé par `reconciliation-priority.spec.ts:247` et `reconciliation-deleted-import.spec.ts:177` : le nombre exact, puis un mot.

## Critères d'acceptation

1. **#1078** — `reconciliation-manual-entry.spec.ts:239` compare le corps du `POST` à l'identifiant du compte dont le **libellé affiché** porte le numéro ; un commentaire dit que cette assertion ne rougit pas sur le code d'avant la 35-7. Aucune autre assertion du test ne change.
2. **#1079** — `ManualMatchModal.test.ts`, test de la l. 340 **et** `TransactionSplitModal.test.ts`, tests des l. 518 et 537 (même ordre : texte vide d'abord, bouton ensuite ; même raisonnement) : l'ordre devient valeur nulle d'abord (`submit.disabled`, appel de l'API non fait), puis texte et message ; un commentaire dit que `champ().value === ''` seul est vrai sans l'effet. Le volet *Éclater* est un **réordonnancement sans effet sur le verdict** (ces tests rougissent déjà, dans l'ordre actuel, sur la suppression de la boucle : `champ.value === ''` passe, `submit.disabled` et le message échouent) : il rend l'échec plus parlant et est **exempté de l'AC11** ; seul le volet *Écriture manuelle* (l. 340) a sa ligne de mutation.
3. **#1080** — *Éclater* : le test « deux comptes restés proposés » (l. 553) a trois lignes (`6900`, `6900`, `1020`) : lignes 1 et 2 intactes, ligne 3 vidée, « Ligne 3 : compte requis », bouton désactivé. *Écriture manuelle* : le test de la l. 348 exige l'appel de `keepOfferedCounterparty` avec `(401, <comptes>, 410)` après `host-resolve-bank`, en plus du champ et du bouton inchangés. Le test de la l. 553 est **renommé** (« deux comptes restés proposés ne sont pas touchés » ne dit plus vrai une fois la ligne 3 sur la banque) : « deux comptes restés proposés ne sont pas touchés, la ligne 3 sur la banque est vidée ».
4. **#1082** — `reconciliation-manual-entry.spec.ts:220` : `await option.click();`. Si le montage (liste qui se referme au `blur` avant le `click`) l'empêche, le site garde `dispatchEvent` avec un commentaire qui dit pourquoi, et la raison va au Dev Agent Record et à l'orchestrateur (voir l'écart déclaré de la preuve du rouge) ; ne jamais retomber en silence sur `dispatchEvent`.
5. **#1083** — un test à trois lignes d'*Éclater* : lignes 2 et 3 sur le compte de la banque, ligne 1 sur `6900` → ligne 1 intacte, lignes 2 et 3 vides, « Ligne 2 : compte requis » (et non « Ligne 3 »), `splitTransaction` non appelé.
6. **#1084** — un test d'`AccountAutocomplete` : valeur `1` (`1000 Caisse`), un second compte `6900`, saisie `6900` (liste ouverte, option désignée), `Tab` (keydown) puis `blur` : `onSelect` **non appelé**, le champ réaffiche `1000 — Caisse`.
7. **#1088** — `confirmGesture` sans `find` ni garde `!current` (D2) ; doc-comment réécrit ; `ReconciliationProposals.test.ts:1899` couvre aussi `group-settlement-button` ; `npm run check` vert.
8. **#1090** — `cliquerHors` n'a plus de boucle de clics (D5), **un seul** clic ; rejoué `--repeat-each=10` sur les deux tests qui l'appellent, sans rouge.
9. **#1091** — l. 242 : `toHaveText(/^\s*1\s+\D/)` (D7).
10. **#1093** — deux tests de plus : trois cochées dont une signalée → `introRejetDes(3)` et un seul élément nommé ; toutes les cochées signalées (deux, ou trois) → autant d'éléments que de lignes, `introRejetDes(n)`.
11. **Preuve du rouge** — chaque test renforcé ou ajouté rougit sur sa mutation nommée (§ *Preuve du rouge*), jouée puis restaurée avec `touch`, journaux dans `kesh-gate-logs/e65/58-6/`.
12. **Aucun effet hors périmètre** — `git diff` : tests, `ReconciliationProposals.svelte` (garde #1088 seulement), le fichier de la story, `sprint-status.yaml` et les artefacts de `_bmad-output/implementation-artifacts/` (prompts de validation et de revue) ; aucun `.ftl`, aucun `.rs`, aucune migration. **Recette visuelle : sans objet, aucun contrôle visible touché.**
13. **Jumeau de #1082 (C-58-6-k, sans issue)** — `reconciliation-manual-entry.spec.ts:133` (test de la 34-3) : `await option.click();` ; même réserve qu'à l'AC4 (si le montage l'empêche, la raison s'écrit et la tâche s'arrête).
14. **Jumeau de #1091 (C-58-6-k, sans issue)** — `reconciliation-reject-unmatched.spec.ts:173` : `toHaveText(/^\s*1\s+\D/)` à la place de `toContainText('1')`.
15. **Jumeau de #1082 (C-58-6-k, sans issue)** — `reconciliation-split.spec.ts:152` : `await option.first().click();` ; même réserve qu'à l'AC4. Le commentaire de `reconciliation-split.spec.ts:145` (« à la souris (`mousedown` sur l'option) ») est réécrit dans le même patch.
16. **Jumeau de #1082 (C-58-6-k, sans issue)** — `reconciliation-group.spec.ts:304` : `.first().click()` à la place de `.first().dispatchEvent('mousedown')` ; même réserve.
17. **Jumeau de #1082 (C-58-6-k, sans issue)** — `reconciliation-group.spec.ts:394` : idem.
18. **Jumeau de #1082 (C-58-6-k, sans issue)** — `reconciliation-group.spec.ts:752` : idem.
19. **Jumeau de #1091 (C-58-6-k, sans issue)** — `reconciliation-show-older.spec.ts:145` : `toContainText(/\b100\b/)` (motif borné par la limite de mot : « 1000 » ne passe plus) à la place de `toContainText('100')`.
20. **Jumeau de #1091 (C-58-6-k, sans issue)** — `reconciliation-show-older.spec.ts:179` : `toContainText(/\b500\b/)` à la place de `toContainText('500')`.

## Preuve du rouge

À appliquer par **Edit** (jamais `sed -i`), faire tourner le test nommé, noter le rouge, **restaurer le fichier puis le `touch`** (un binaire ou un cache de test garde la mutation : `memory/mutation-restauree-binaire-perime`), recontrôler `git status`.

| AC | Test | Mutation (fichier) | Rouge attendu |
|---|---|---|---|
| 2 | `ManualMatchModal.test.ts` (l. 340) | `ManualMatchModal.svelte:96` : `void kept;` à la place de `if (kept !== counterpartyId) counterpartyId = kept;` | rouge sur `submit.disabled` **en premier** (déjà observé le 2026-11-28 : 1 rouge sur 17) ; le texte seul passe |
| 3 | « un compte resté proposé » (Manual) | `ManualMatchModal.svelte:95` : `const kept = counterpartyId;` à la place de l'appel à `keepOfferedCounterparty` (ou retrait du bloc `$effect` l. 93-97) : l'effet **ne tourne plus** | **rouge** sur l'espion non appelé avec `(401, <comptes>, 410)` (aujourd'hui vert). Sous `void kept;` (mutation de l'AC2), ce test reste **vert**, et c'est voulu : l'espion prouve que l'effet tourne, non qu'il écrit |
| 3 | « deux comptes restés proposés » (Éclater, trois lignes) | `TransactionSplitModal.svelte:110-116` : boucle supprimée | rouge sur « ligne 3 vidée » (aujourd'hui vert) |
| 5 | Éclater, lignes 2 et 3 | même boucle, `for (let i = 0; i < 1; i++)` (seule la ligne 1 est examinée) | rouge : lignes 2 et 3 gardent la banque |
| 5 | idem | boucle `for` qui s'arrête à la première ligne retirée (`break` après la première écriture) | rouge : ligne 3 non vidée |
| 5 | idem (message de la **première** ligne en défaut) | `TransactionSplitModal.svelte:233` : boucle de validation parcourue à rebours (`for (let i = splits.length - 1; i >= 0; i--)`) | rouge sur le texte : « Ligne 3 : compte requis » au lieu de « Ligne 2 » |
| 6 | `AccountAutocomplete` « numéro complet puis Tab » | `AccountAutocomplete.svelte` `handleKeydown` : ajouter `else if (e.key === 'Tab') { const d = open ? filtered[highlightIndex] : undefined; if (d) handleSelect(d); }` | rouge : `onSelect` appelé avec 6 |
| 10 | trois cochées, une signalée | `ReconciliationProposals.svelte` `guard()` : `confirmSelectedCount = Math.min(selected.size, 2)` (au lieu de `selected.size`) | rouge (2 ≠ 3) ; les cas existants 1→1 (l. 1811) et 2→2 (l. 1790) restent verts : seul le nouveau test détecte |
| 10 | toutes signalées | `guard()` : `confirmTransactions = flagged.slice(0, 1)` | rouge : un seul élément nommé |
| 9 | E2E de rejet (l. 242) | `ReconciliationProposals.svelte:615` : `lastSuccessCount = r.rejected.length + 9;` (affiche « 10 opération(s) réussie(s). ») | rouge avec le motif ; **vert** avec l'ancien `toContainText('1')` (c'est la démonstration de l'issue) |
| 8 | E2E de rejet, `cliquerHors` | `AlreadyBookedConfirmDialog.svelte` : ignorer la première fermeture (`let ignore = true; onOpenChange={(v) => { if (!v) { if (ignore) { ignore = false; return; } onCancel(); } }}`) | **démonstration valable pour le premier test seulement (l. 235)** : rouge avec **un seul** clic ; vert avec l'ancienne boucle ; elle ne vaut pas pour le second (l. 335), que la mutation fait rougir dès l'Échap (`page.keyboard.press('Escape')`, l. 328), avant `cliquerHors` (démonstration de l'issue) |
| 7 | `ReconciliationProposals.test.ts:1899`, cas `group` | `load()` : supprimer `pendingGesture = null;` (l. 182) | rouge pour les **cinq** gestes (aujourd'hui quatre) : c'est le filet sous le retrait de la garde |
| 1 | E2E 35-7, l. 239 | `ManualMatchModal.svelte` : envoyer `filteredAccounts[0].id` au lieu de `counterpartyId` | rouge sur la comparaison libellé/identifiant ; **ne rougit pas** sur le code d'avant la 35-7 (écrit au commentaire, AC1) |
| 14 | `reconciliation-reject-unmatched` (l. 173) | même mutation que l'AC9 (`lastSuccessCount = r.rejected.length + 9`, chemin *Rejeter*) | rouge avec le motif ; vert avec l'ancien `toContainText('1')` |
| 19 | `reconciliation-show-older` (l. 145) | `ReconciliationProposals.svelte:926` : `{ count: proposals.length * 10 }` (affiche « 1000 ») | rouge avec le motif ; vert avec l'ancien `toContainText('100')` (le `toHaveCount(100)` voisin ne voit pas le texte) |
| 20 | `reconciliation-show-older` (l. 179) | `ReconciliationProposals.svelte:~940` : `{ max: PROPOSALS_MAX_LIMIT * 10 }` (affiche « 5000 ») | rouge avec le motif ; vert avec l'ancien `toContainText('500')` |
| 13, 15 à 18 | E2E `reconciliation-manual-entry.spec.ts:133`, `reconciliation-split.spec.ts:152`, `reconciliation-group.spec.ts:304`, `:394`, `:752` (`option.click()`) | même mutation que l'AC4 (`pointer-events-none` sur le `<li>`), jouée dans `AccountAutocomplete.svelte`, composant commun du champ | rouge avec un vrai clic ; vert avec `dispatchEvent` |
| 4 | E2E 35-7, `option.click()` | `AccountAutocomplete.svelte:615-616` : `pointer-events-none` ajouté à la `class` du `<li>` de l'option | **rouge avec un vrai clic** (`locator.click()` attend en vain que l'option reçoive le pointeur, échec au délai) ; **vert avec `dispatchEvent('mousedown')`**, qui déclenche le gestionnaire sans passer par la cible : c'est la démonstration que l'ancien test ne voyait pas ce que le nouveau voit (grief de #1082). Mutation de repli : choix déplacé de `onmousedown` (l. 617-619) vers `onclick`, sans `preventDefault` (le test à vrai clic rougit ; `dispatchEvent` aussi, faute de gestionnaire) |

*Écart déclaré (F3 de la validation P1, repris en P2)* : un vrai clic ne provoque aucun `blur` ici (l'option choisit sur `mousedown` et annule le geste par défaut, `AccountAutocomplete.svelte:166, 617`) ; la séquence `mousedown` → `blur` → `click` de #1082 n'existe donc pas telle quelle, et aucune mutation de `handleBlur` ne passe avant le choix. La mutation retenue est `pointer-events-none` sur l'option : seul un vrai pointeur la voit. **Un site où le vrai clic est impossible** (le montage l'empêche) **garde `dispatchEvent('mousedown')`, avec un commentaire qui dit pourquoi** ; la raison va au Dev Agent Record **et** à l'orchestrateur, qui ouvre l'issue (règle « on trace toujours ») ; l'AC du site est alors déclarée non tenue pour lui. Aucune exception à l'AC11 pour les sites convertis.

## Tâches

- [ ] **T0 — Base et état** (AC: 11, 12)
  - [ ] `git status` vide, branche `story/58-6-tests-frontend-reconciliation` ; bases `kesh_586` / `kesh_e2e_586` ; `docs/testing.md` § *Prérequis Playwright local* à la lettre (port 3656).
  - [ ] Relire chaque ligne citée ici au code (les numéros de ligne ont pu bouger) ; ne rien écrire que le code ne montre.
- [ ] **T1 — Vitest d'*Écriture manuelle* et d'*Éclater*** (AC: 2, 3, 5)
  - [ ] Réordonner et commenter les tests des l. 340 (Manual) et 518 (Éclater) ; espion `keepOfferedCounterparty` ; trois lignes dans le test « deux comptes restés proposés » ; test des lignes 2 et 3.
  - [ ] Jouer les mutations des AC 2, 3, 5 ; restaurer, `touch`.
- [ ] **T2 — `AccountAutocomplete`** (AC: 6)
  - [ ] Test « numéro complet puis Tab » ; mutation ; restaurer.
- [ ] **T3 — `ReconciliationProposals.test.ts`** (AC: 7, 10)
  - [ ] Deux tests de bornes (AC10) ; `group-settlement-button` dans le `it.each` de l. 1893 (AC7).
  - [ ] Mutation `pendingGesture = null` retirée de `load()` : les cinq gestes rougissent ; restaurer.
- [ ] **T4 — Garde de #1088** (AC: 7)
  - [ ] **Seulement si T3 a montré que les cinq gestes rougissent sans `pendingGesture = null`.** Réécrire `confirmGesture` et son doc-comment (D2) ; `grep -rn "confirmGesture\|défensives" frontend docs _bmad-output/implementation-artifacts` pour propager le symptôme ; `npm run check`. Le `grep` rend aussi des comptes rendus **historiques** (`e34-choix-autonomes-e344.md`, `35-4-rejeter-ligne-signalee.md`, prompts 48-14 et 35-4) : ils ne se réécrivent pas (l'historique reste daté) ; seuls le doc-comment de `ReconciliationProposals.svelte:499-508` et le renvoi éventuel de `ReconciliationProposals.test.ts:1892` à la garde se relisent.
- [ ] **T5 — E2E** (AC: 1, 4, 8, 9)
  - [ ] `reconciliation-manual-entry.spec.ts` : AC1, AC4 ; `reconciliation-already-booked-reject.spec.ts` : AC8, AC9. Mutations des AC 1, 4, 8, 9 (le front se reconstruit pour chaque mutation : `npm run build`).
  - [ ] Jumeaux sans issue (C-58-6-k) : AC13 (`reconciliation-manual-entry.spec.ts:133`), AC19 et AC20 (`reconciliation-show-older.spec.ts:145`, `:179` ; ajouter cette spec aux E2E ciblés), AC15 à AC18 (`reconciliation-split.spec.ts:152`, `reconciliation-group.spec.ts:304`, `:394`, `:752`) et AC14 (`reconciliation-reject-unmatched.spec.ts:173`, ajouter cette spec aux E2E ciblés).
  - [ ] `--repeat-each=10` sur les deux tests de la spec de rejet ; `--repeat-each=3` sur le test 35-7 de la spec d'écriture manuelle.
- [ ] **T6 — Gates et clôture** (AC: 11, 12)
  - [ ] Gates ci-dessous ; Dev Agent Record : mutations jouées (log cité), `git diff --stat`, chiffres recomptés.

## Gates

- **Frontend** (voie frontend, `flock …/.gate-front.lock scripts/mem-guard.sh`) : Vitest ciblé par fichier à chaque tâche — `ManualMatchModal.test.ts`, `TransactionSplitModal.test.ts`, `ReconciliationProposals.test.ts`, `AccountAutocomplete.test.ts` ; en fin de story : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit` (total recompté), `npm run build`.
- **E2E ciblés** (voie base, backend dans la prise ; port 3656, bases `kesh_e2e_586`) : `reconciliation-already-booked-reject.spec.ts`, `reconciliation-manual-entry.spec.ts`, `reconciliation-reject-unmatched.spec.ts` (AC14), `reconciliation-split.spec.ts` (AC15) et `reconciliation-group.spec.ts` (AC16 à AC18) et `reconciliation-show-older.spec.ts` (AC19, AC20) ; noms vérifiés dans `frontend/tests/e2e/`.
- **E2E complet à la clôture** (dernier commit de code) : sous `LANG=fr_CH.UTF-8`, « vert » = les sept échecs de la KF-029 seuls ; ou sur idefix (`gate-distant.sh <branche> tout`, branche poussée).
- **Rust** : aucun fichier Rust ne bouge ; pas de gate Rust, pas de `gate-ci.sh`. Dire au Dev Agent Record « gate Rust non lancé : aucun fichier Rust modifié ».
- **Le story file n'affirme que ce qui a tourné.**

## Note de version

*Pour l'assemblage du CHANGELOG (jamais écrit dans la story).* Section « Interne » : « Tests de la réconciliation renforcés (dix assertions qui passaient aussi sur l'ancien code) ; une garde inatteignable retirée de la confirmation « déjà comptabilisée ». Aucun changement visible. »

## Choix consignés

- **C-58-6-k — les deux défauts jumeaux se corrigent dans la story, sans issue** (décision de l'orchestrateur, 2026-11-28 ; règle du `CLAUDE.md` : un défaut LOW du même module et du même genre se corrige dans la story). Huit tâches sans issue (extension du 2026-11-28 après la validation P1, F4 : tous les sites du même module `reconciliation-*`) : `reconciliation-reject-unmatched.spec.ts:173` (`toContainText('1')`, même correctif que #1091 : AC14) `reconciliation-manual-entry.spec.ts:133`, `reconciliation-split.spec.ts:152` et `reconciliation-group.spec.ts:304`, `:394`, `:752` (`dispatchEvent('mousedown')`, même correctif que #1082 : AC13, AC15 à AC18). Deux sites du même module s'y ajoutent (validation P2, F4) : `reconciliation-show-older.spec.ts:145` et `:179` (AC19, AC20). **Sites hors module, en issue, ouvertes le 2026-11-28** : **#1780** (`credit-card-statement.spec.ts:121`, même `dispatchEvent`) et **#1781** (`reminders.spec.ts:178`, `dunning-roundtrip.spec.ts:89`, `reminder-batch-refus-pdf.spec.ts:57`, et `reminders.spec.ts:255` ajouté à #1781 par l'orchestrateur : même `toContainText` sur un compteur) — **angles morts assumés de la story**, non touchés. Les commits les rattachent à `refs #1091` et `refs #1082` ; aucune issue n'est ouverte. Elles passent par la même boucle de revue que les dix autres.

## Questions (pour l'orchestrateur ; aucune ne bloque)

1. **D2 (#1088)** : retrait avec extension de l'invariant au geste `group`. Si l'orchestrateur préfère **conserver** la garde, la story ne touche plus au code de production et #1088 se réduit à un commentaire ; cette alternative est écartée ici parce que le TypeScript exige une garde sur `current` tant que le `find` reste.
2. **D5 (#1090)** : le repli à 100 ms est une attente fixe ; elle n'est employée que si l'attente des animations ne suffit pas au rejeu.

## Dev Notes

- **Édition par Edit seulement.** Mutations : même règle ; chaque mutation est restaurée par `cp` depuis une copie ou par `git checkout -- <fichier>` **dans le worktree**, puis `touch` du fichier restauré, puis `git status --porcelain` pour s'assurer que rien ne reste muté.
- **`CounterpartyModalHost.test.svelte`** : ne pas passer par `rerender` (il rejoue la remise à zéro du dialogue). Pour ajouter une ligne à *Éclater* dans l'hôte, cliquer `split-add-line`.
- **Montage de l'espion (D6)** : `vi.mock` est hissé et vaut pour tout le fichier (il ne se borne pas à un bloc) ; le chemin est le même module que celui qu'importe le composant (`./reconciliation-counterparties`), l'original se récupère par `importOriginal` et s'étale (`{ ...original, keepOfferedCounterparty: vi.fn(original.keepOfferedCounterparty) }`) pour que les autres tests du fichier gardent le comportement réel.
- **`cliquerHors`** : `page.mouse.click` n'attend pas la stabilité de l'élément, contrairement à `locator.click` ; d'où l'attente explicite des animations (D5).
- **Fichiers communs avec la 58-5** : `ReconciliationProposals.svelte` (zones disjointes de la l. 509-523), `ReconciliationProposals.test.ts`, `AccountAutocomplete.svelte` et `AccountAutocomplete.test.ts` ; la 58-5 le déclare de son côté. Un conflit se résout en gardant les deux côtés.
- **Manuels** : aucun texte visible ne change : pas de `docs/manual/` à toucher. Le prompt de validation nommera le manuel quand même (règle du dépôt) pour que la passe le constate.
- **`docs/testing.md`** § *Les échecs attendus* : le rouge d'un E2E se juge fichier par fichier, jamais au nombre.

### Project Structure Notes

- `frontend/src/lib/features/reconciliation/` (`ManualMatchModal.test.ts`, `TransactionSplitModal.test.ts`, `ReconciliationProposals.test.ts`, `ReconciliationProposals.svelte`), `frontend/src/lib/features/journal-entries/AccountAutocomplete.test.ts`,
  `frontend/tests/e2e/reconciliation-manual-entry.spec.ts`, `frontend/tests/e2e/reconciliation-already-booked-reject.spec.ts`, `frontend/tests/e2e/reconciliation-reject-unmatched.spec.ts`. Aucun nouveau fichier de production.

### References

- Issues #1078, #1079, #1080, #1082, #1083, #1084 (Story 35-7, #1000), #1088, #1090, #1091, #1093 (Story 35-4, #1023).
- `_bmad-output/planning-artifacts/epic-65-nettoyage-suite.md` § *Story 58-6* ; `CLAUDE.md` § *Review Iteration Rule*, § *E2E (Playwright)*, § *Priorités des défauts* ; `docs/testing.md` ; `docs/agents-orchestration.md`.

## Dev Agent Record

### Agent Model Used

Sonnet 5.5 (agent de développement, workflow `bmad-dev-story`, 2026-11-28).

### Debug Log References

- `kesh-gate-logs/e65/58-6/mutation-1079-manual.log` : mutation de contrôle de la rédaction (1 rouge sur 17).
- `kesh-gate-logs/e65/58-6/mutations/` : un journal par mutation, index dans `LISEZMOI-mutations.md`.
- `kesh-gate-logs/e65/58-6/e2e-cibles-1.log` (E2E ciblés), `repeat-10-rejet.log`, `repeat-3-35-7.log`, `front-lint.log`, `front-unit.log`, `gate-distant.log`.

### Completion Notes List

**Ce qui a été fait (AC1 à AC20 tenus).** Tests : #1079 (valeur nulle avant texte, Manual et Éclater), #1080 (espion `keepOfferedCounterparty` `vi.mock` de fichier ; Éclater à trois lignes, test renommé), #1083 (trois lignes, lignes 2 et 3 sur la banque, « Ligne 2 »), #1084 (numéro complet puis Tab), #1093 (trois cochées dont une signalée ; toutes signalées, 2 et 3), #1088 (`group-settlement-button` dans le `it.each` d'invariant, puis retrait de la garde `!current` : `confirmGesture` = `runGesture(gesture)`, doc-comment réécrit ; seul code de production touché), #1078 (assertion reliée au libellé affiché, commentaire sur ce qu'elle ne prouve pas), #1082 (vrais clics, y compris les jumeaux `manual-entry:133`, `split`, `group` ×3 ; aucun site n'a dû rester en `dispatchEvent`), #1090 (`cliquerHors` : attente des animations puis un seul clic ; repli à 100 ms non nécessaire), #1091 (motif `/^\s*1\s+\D/`, jumeaux `reject-unmatched`, `show-older` en `\b100\b` et `\b500\b`). Le `grep` de T4 (`confirmGesture|défensives`) ne rend plus que des comptes rendus historiques, non réécrits.

**Preuve du rouge (AC11), verdict par mutation** (journaux cités ci-dessus) :
- AC2 `void kept;` : rouge sur `submit.disabled` (1 sur 17). AC3 Manual (`const kept = counterpartyId`) : rouge sur l'espion. AC3 Éclater (boucle supprimée) : rouge (4 tests). AC5 boucle à une ligne : rouge (3). AC5 validation à rebours : rouge (test neuf + V-c). AC6 branche `Tab` : rouge. AC10 `Math.min(…, 2)` : rouge (2 tests neufs, 1→1 et 2→2 restent verts) ; `flagged.slice(0, 1)` : rouge (2 tests neufs). AC7 sans `pendingGesture = null` : rouge pour les **cinq** gestes (condition du retrait remplie).
- AC4, AC13, AC15 à AC18 (`pointer-events-none` sur le `<li>`) : rouge, 15 tests à vrai clic ; **seules les anciennes copies de `manual-entry` ont tourné, et restent vertes** ; aucune copie ancienne de `split` ni de `group` n'a tourné, et l'AC11 n'exige que le rouge des tests neufs (la colonne « vert avec `dispatchEvent` » du tableau n'est démontrée que pour `manual-entry`).
- AC9, AC14, AC19 (`+ 9`, `proposals.length * 10`) et AC20 (`PROPOSALS_MAX_LIMIT * 10`) : première passe jouée **ensemble** ; rouge sur les 4 tests neufs, vert sur les 3 copies anciennes. **Dans ce run combiné, seule la l. 145 (AC19) de `show-older` avait tourné avant l'échec : la l. 179 (AC20) n'avait pas été atteinte.** Revue P1 (F1) : AC19 et AC20 sont séparables (un seul test, deux mutations distinctes). **AC20 rejouée SEULE** (`{ max: PROPOSALS_MAX_LIMIT * 10 }`, diff en tête de `mutations/ac20-max-seul.complet.log`) : **ROUGE à `reconciliation-show-older.spec.ts:179`**, la l. 145 passant ; restaurée, `git status` contrôlé. AC19 est prouvée par le run combiné (échec à la l. 145).
- AC1 (`filteredAccounts[0].id` envoyé) : rouge pour le neuf ; l'ancien rougit aussi (pas de discrimination ancien/neuf revendiquée, conforme à la fiche).
- **AC8 : la mutation de la fiche (ignorer la première fermeture dans `onOpenChange`) ne se reproduit pas telle quelle** : elle casse aussi le bouton *Annuler* (échec à la l. 256, avant `cliquerHors`), si bien que l'ancien test rougit autant que le neuf. **Mutation de repli, acceptée par l'orchestrateur** : `onInteractOutside` du `Dialog.Content` ignore le premier clic hors ; rouge pour les 2 tests neufs, vert pour les 2 anciens (boucle de clics) : c'est la démonstration de #1090.
- **Mutation qui SURVIT** : AC5, `break` après la première écriture de l'effet d'Éclater (49 verts ; rejouée en revue avec son diff, `mutations/ac5-split-break-rejeu.log` : 49 verts, survit toujours). Les journaux antérieurs ne portent pas le diff appliqué (F6) ; les nouveaux le portent en tête. Mutant équivalent : l'effet lit `splits[i]` (réactif) et se rejoue après l'écriture, vidant la ligne 3. **Aucune preuve revendiquée** pour elle ; les deux autres mutations de l'AC5 portent la preuve.
- Mutations restaurées par `git checkout --` puis `touch`, `git status` contrôlé ; journaux dans `kesh-gate-logs/e65/58-6/mutations/`.

**Rejeux (AC8)** : `reconciliation-already-booked-reject.spec.ts --repeat-each=10` : 20 passés, 0 rouge (1,4 min) ; test 35-7 de `reconciliation-manual-entry.spec.ts` `--repeat-each=3` : 3 passés.

**Gates exécutés** : Vitest ciblé par fichier (17 + 49 + 62 + 107, tous verts) ; `npm run check` 0 erreur (30 avertissements préexistants) ; `lint-i18n-ownership` PASS ; `npm run test:unit` complet **333 fichiers, 5894 tests, tous verts** ; `npm run build` ok ; E2E ciblés sur les six specs (backend 3656, base `kesh_e2e_586`, `--workers=1`) : 36 passés. **Gate distant** (idefix, `gate-distant.sh story/58-6-tests-frontend-reconciliation tout`, run `20261128-154831-story_58-6-tests-frontend-reconciliation-tout`, au dernier commit de code `d595d3fe6`, journaux `kesh-gate-logs/idefix/<run>/`) : `test-fast` code 0 (7006 tests, 7006 passés, 19 ignorés), `gate-ci` code 0, `front` code 0, **E2E : 563 passés, 7 échecs, 20 ignorés (590 en tout)** (29,4 min), exactement les sept de la KF-029 (#97), comparés ligne à ligne au tableau de `docs/testing.md` § *Les échecs attendus* : `mode-expert.spec.ts:26` et `:41`, `onboarding-path-b.spec.ts:65` et `:92`, `onboarding.spec.ts:57`, `:77` et `:150` ; aucun autre fichier rouge. Vert au sens de la doc. **Gate Rust non lancé : aucun fichier Rust modifié** (le `tout` d'idefix inclut test-fast et gate-ci par construction ; leur résultat n'est pas une preuve de cette story).

**Écarts déclarés.**
1. **Écart à la consigne « Edit seulement »** : le premier bloc de modifications de `ManualMatchModal.test.ts` (T1) est passé par un script Python de remplacement, non par l'outil Edit ; tout le reste par Edit. Le diff est ordinaire, relu et éprouvé par Vitest et par les mutations.
2. AC8 : voir ci-dessus (mutation de la fiche non reproductible, repli accepté).
3. Les numéros de ligne de la fiche pour les mutations de `ReconciliationProposals.svelte` ont bougé (rejet l. 609, textes « more » l. 920 et « capped » l. 942).
4. Pour les mutations E2E, le backend est un binaire déjà compilé (`kesh-rel0201`, même code Rust que `main` à `287deea33`, lu seulement) copié sous `/tmp/kesh-e2e-586/`, non un `cargo build` du worktree.
5. Des copies temporaires des anciennes specs (`zz-old-*`, non suivies) ont servi à montrer qu'elles restent vertes sous mutation ; supprimées, jamais commitées.

**Issues à ouvrir** : aucune (#1780 et #1781 existent déjà pour les sites hors module). **Recette visuelle** : sans objet (aucun contrôle visible touché).

### File List

- `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte` (retrait de la garde de `confirmGesture`, doc-comment)
- `frontend/src/lib/features/reconciliation/ManualMatchModal.test.ts`, `TransactionSplitModal.test.ts`, `ReconciliationProposals.test.ts`
- `frontend/src/lib/features/journal-entries/AccountAutocomplete.test.ts`
- `frontend/tests/e2e/reconciliation-already-booked-reject.spec.ts`, `reconciliation-manual-entry.spec.ts`, `reconciliation-reject-unmatched.spec.ts`, `reconciliation-show-older.spec.ts`, `reconciliation-split.spec.ts`, `reconciliation-group.spec.ts`
- `_bmad-output/implementation-artifacts/58-6-tests-frontend-reconciliation.md`, `sprint-status.yaml`
- Aucun `.rs`, aucun `.ftl`, aucune migration.

## Change Log

- 2026-11-28 — Fiche rédigée (Sonnet 5.5), statut `drafted` ; validation à lancer par l'orchestrateur (alternance de modèles, première passe jamais à Haiku ; le prompt nomme le manuel et exige les axes exercés / non exercés).
- 2026-11-28 — Validation P1 (Opus) : 0/0/4/6, remédiée (F1 mutation AC3 Manual ; F2 mutation AC10 ; F3 mutation du vrai clic ; F4 sites jumeaux du module en AC15 à AC18, site hors module en issue ; F5 AC2 sans condition ; F6 AC8 et D5 ; F7 numéros de ligne ; F8 `vi.mock` de fichier ; F9 angle mort des rappels, une issue ; F10 AC12 et recette visuelle sans objet). Rapport : `kesh-gate-logs/e65/58-6/58-6-validation-p1.md`.
- 2026-11-28 — **Fin de la validation** : P1 Opus 0/0/4/6, puis P2 Sonnet 0/0/0/7 ; les sept LOW de la P2 sont corrigés dans la fiche (F1 volet *Éclater* de l'AC2 exempté, test de la l. 553 renommé ; F2 mutation du message de la première ligne ; F3 mutation `pointer-events-none` et sort d'un site au vrai clic impossible ; F4 #1780 et #1781, `reconciliation-show-older.spec.ts` en AC19 et AC20 ; F5 commentaire de `reconciliation-split.spec.ts:145` et grep de T4 ; F6 attente par sondage de `destructive-buttons.spec.ts` ; F7 numéros de ligne). Aucune passe de plus (aucun code de production touché par la remédiation). Statut : `ready-for-dev`.
- 2026-11-28 — **Développement terminé** (Sonnet 5.5, `bmad-dev-story`), statut `review` : AC1 à AC20 tenus ; mutations nommées toutes rouges, sauf une mutation de l'AC5 (`break`, mutant équivalent, survit, sans preuve revendiquée) ; AC8 prouvé par la mutation de repli (celle de la fiche ne se reproduit pas) ; garde de #1088 retirée (cinq gestes rouges sans `pendingGesture = null`) ; rejeux `--repeat-each=10` 20/20 et `--repeat-each=3` 3/3 ; gate distant au commit `d595d3fe6` : E2E 563 passés, sept échecs KF-029 seuls. Écart déclaré : un script Python de remplacement employé une fois sur `ManualMatchModal.test.ts`. Revue de code à lancer par l'orchestrateur.
- 2026-11-28 — **Revue P1 (Opus) : 0/0/1/7, remédiée.** F1 (MEDIUM) : AC20 rejouée seule, rouge à `show-older.spec.ts:179` ; la phrase « non séparables » est corrigée (fiche et index des mutations) ; F4 : les 20 ignorés du gate distant ajoutés (563 passés + 7 échecs + 20 ignorés = 590) ; F6 : le mutant équivalent d'AC5 rejoué avec son diff tracé, les nouveaux journaux portent le diff ; F7 : seules les copies anciennes de `manual-entry` ont tourné en vert, l'AC11 n'exige que le rouge ; F3 : prompts versionnés par l'orchestrateur ; F5 : deux issues ouvertes par l'orchestrateur ; F2 (commit `b1186a9cf` sans `refs`, historique non réécrit) et F8 : sans action. Aucun code de production ni de test modifié par cette remédiation.

- 2026-11-28 : **story close** (orchestrateur). Revue de code : P1 Opus 0/0/1/7 (F1 MEDIUM : AC20 jamais observé seul) remédiée au commit `42f4d7d4d` (fiche seule ; rejeu d’AC20 seul rouge) ; P2 ciblée Sonnet 0/0/0/1 (LOW : AC19 prouvée par le seul run combiné, écrit honnêtement) : boucle close. Gate complet au dernier commit de code `d595d3fe6` (idefix, run `20261128-154831`) : test-fast, gate-ci, front verts, E2E 563 passés, 7 échecs = KF-029, 20 ignorés. Issues hors module ouvertes : #1780, #1781, #1792, #1793.
