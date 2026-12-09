# Story 96-4-comptes-bancaires-relecture-perimee : les bascules de la liste des comptes sont inactives pendant un enregistrement, pour que la relecture d'un conflit de version ne soit plus supplantée

Status: done

*Fiche rédigée le 2026-12-07 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur), réécrite le même jour sur le remède D après la validation P1 (Opus 5.5). Workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (la story se développera sur `story/96-4-comptes-bancaires-relecture-perimee`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1856 (P2, `bug`, milestone v0.26.0 ; priorité gardée par l'orchestrateur)**. Ex-89-5. Modèle de forme : `96-1-lot-reglement-arrondi.md`. Le remède est un **choix technique de l'orchestrateur**, non une décision de Guy.*

## Story

En tant qu'utilisateur qui modifie un compte bancaire alors qu'un autre l'a modifié avant lui, je veux que **l'écran ne permette pas de lancer une autre lecture de la liste pendant l'enregistrement et la relecture qui suit un conflit de version**, pour ne jamais lire « relecture impossible — rechargez la page » alors que la liste vient d'être relue.

## Qui est réellement touché

Établi au code, par lecture (T1 écrit le test).

**Les gestes ordinaires** (tous nécessaires) :

1. Le formulaire de **modification** d'un compte bancaire est ouvert ; le compte a été modifié ailleurs depuis (un autre administrateur, un autre onglet, une clé d'API) ; l'enregistrement reçoit `409 OPTIMISTIC_LOCK_CONFLICT`.
2. Pendant la relecture silencieuse qui suit (`resolveEditConflict`), l'utilisateur clique *Afficher les archivés* ou *Afficher les comptes clos* : les deux boutons (`toggle-archived`, `toggle-closed`, `+page.svelte:1585-1600`) n'ont **aucun `disabled`**.

**Le « Retour » du navigateur ne peut pas supplanter la relecture** (prémisse fausse de la première rédaction, corrigée). `snapshot.restore` (`:429-441`) suit le **montage** de la page (`:339`, `:419-422` : « Au *Retour* et au rechargement, le montage lance `reload()`, puis `restore` ») ; à ce moment `mode` vaut `{ kind: 'none' }` (`:136`) : aucun formulaire n'est ouvert, aucun conflit en cours.

**Inventaire clos des appels de `reload`** (`grep -n "reload(" +page.svelte`, commentaires ôtés, relu le 2026-12-07) : `:421` montage ; `:439` `restore` ; `:651`, `:1056`, `:1120`, `:1198`, `:1230`, `:1249`, `:1282` **sous `submitting`** ; `:1144` le conflit (lui aussi sous `submitting`, `:1074-1133`) ; `:1306` les bascules. **Seules les deux bascules peuvent donc supplanter la relecture du conflit** (le montage et `restore` précèdent tout formulaire ; les autres sont sous `submitting`).

Fenêtre : un aller-retour réseau (quelques centaines de millisecondes). **Cas rare**, réel avec deux utilisateurs (le Project Lead et le contributeur) et une clé d'API qui écrit.

**Depuis quand.** `v0.23.1` (2026-12-04), qui a introduit `reload({ silent: true })` et `resolveEditConflict` (story 73-1a, #984).

**Ce que voit l'utilisateur.** « Conflit de version et relecture impossible — rechargez la page. » (`bank-accounts-conflict-reload-failed`), saisie conservée ; la liste est relue par la bascule, mais `formVersion` et `formBase` restent périmés : le clic suivant sur *Enregistrer* donne un **second** `409`, jugé alors sur une liste à jour.

**Effet sur les comptes et les données : aucun.** Un avis faux, un aller-retour de plus.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche le 2026-12-07. `gh issue view 1856` : ouverte, `bug`, `P2`, milestone `v0.26.0`, aucun commentaire. **Le défaut est présent** :

- `reload` rend `false` quand une lecture plus récente est partie (`:380`) **et** quand la liste n'a pas pu être lue (`:416`) ; `resolveEditConflict` (`:1143`) lit ce booléen (`:1144`) et annonce « relecture impossible » (`:1147-1150`).
- Test existant : l'échec réel (`bank-accounts-conflict-page.test.ts:221-235`, M9) ; aucun test ne couvre la lecture supplantée.
- Manuel : `comptes-bancaires.tex` l. 203 dit « Si la relecture est impossible, l'avis demande de recharger la page » : exact pour l'échec, **et il le restera** une fois le défaut fermé (la lecture n'est plus supplantée).
- Le second site, `refreshAfterVersionConflict` (`:1282` `await reload();`, puis `:1283` `isGoneOrStale`), juge aussi après une lecture éventuellement supplantée (archivage, clôture, réouverture) : l'effet est un dialogue qui reste ouvert avec le message du serveur. **Le remède D le ferme aussi** (ces trois gestes sont sous `submitting`, `:1188`, `:1217`, `:1243`).
- Autres écrans : inventaire fait à la validation P1 (garde de séquence qui rend une valeur) : seuls `bank-accounts:380` et `invoices/due-dates:226, 238` ; `due-dates` traite déjà le cas. **Rien à traiter ni à tracer ailleurs.**

## Les remèdes comparés

**D. Désactiver les deux bascules tant que `submitting` est vrai (recommandé, choix de l'orchestrateur).** `disabled={submitting}` sur `toggle-archived` et `toggle-closed`. `submitting` est vrai de l'envoi jusqu'à la fin de la relecture du conflit (`:1074` à `:1133`, `resolveEditConflict` attendu à `:1127`) : **aucune autre lecture ne peut donc partir pendant la relecture**, ni pendant celles de l'archivage, de la clôture et de la réouverture. Pas de boucle, pas de type à trois valeurs, pas de texte neuf, un seul fichier de production.
- **`submitting` est partagé** par six gestes : solde d'ouverture (`:634`), création (`:988`), modification (`:1074`), archivage (`:1188`, `:1217` clôture, `:1243` réouverture ; relevé `grep -n "submitting = "`). La désactivation ne gêne aucun d'eux : chacun est un envoi court, suivi de sa relecture, et les boutons d'envoi sont déjà inactifs pendant ce temps (`:1750`, `:2041`, `:2070`, `:2119`, `:2152`, `:2180`). Pendant un envoi, deux bascules inactives sont cohérentes avec le reste de l'écran.
- Limite : un échec **réel** de la relecture s'annonce toujours (`failed`), inchangé.
- Contrôle visible modifié : recette visuelle (T6).

**A. Distinguer `'stale'` et relancer sa lecture** : fonctionne, mais type à trois valeurs, boucle, quatre tests d'ordre des réponses, un site de plus (`refreshAfterVersionConflict`). Plus lourd pour le même résultat : écarté par l'orchestrateur.
**B (attendre la lecture supplantante)** et **C (avis neutre, texte en quatre langues, second aller-retour)** : écartés.

## Décisions

- **D1 (orchestrateur, choix technique)** : remède D. Aucune décision de Guy n'est requise ; l'étiquette **P2** de l'issue est gardée.
- **D2** : aucun texte neuf, aucun catalogue ; `reload` garde son type booléen.

## Critères d'acceptation

1. **Pendant l'enregistrement et la relecture d'un conflit**, `toggle-archived` et `toggle-closed` sont **inactifs** (`disabled`) ; un clic n'a aucun effet (aucune lecture de plus : `listBankAccountsMock` n'est pas rappelé). Rouge sur `main`.
2. **Après la relecture**, en succès (conflit jugé, `editConflict` posé) **comme en échec** (`edit-conflict-reload-failed` affiché), les deux bascules sont **actives** de nouveau.
3. **Échec réel inchangé** : lecture de la liste en échec, sans concurrence : `edit-conflict-reload-failed` s'affiche, saisie et version conservées (test M9 existant, sans modification d'assertion).
4. **Les autres gestes sous `submitting`** (création, solde d'ouverture, archivage, clôture, réouverture) : bascules inactives pendant l'envoi, actives ensuite, **y compris après un refus du serveur**.
5. **Mutation** : retirer `disabled={submitting}` de **chacun** des deux boutons fait rougir au moins un test (deux mutations).
6. **Manuel** : § T4. **Notes de version** : § ci-dessous.

## Tâches

*Test rouge d'abord, commité rouge, puis le correctif.*

- **T0. Reprise.** Rebaser `story/96-4-…` sur l'epic. **Epic 91 (91-2)** touche `features/bank-accounts`, même page, lignes distinctes : le second arrivé résout. Aucun recoupement avec la TVA du contributeur (Epics 81 à 88).
- **T1. Tests rouges** (`bank-accounts-conflict-page.test.ts`, motif du M9 `:221-235` ; la promesse de lecture résolue à la main n'existe pas dans ce fichier : `deferred()` est dans `bank-accounts-page-links.test.ts:119`, à reprendre ou à recopier) : AC 1, 2 et 4 (les cinq gestes de l'AC 4 : création, solde d'ouverture, archivage, clôture, réouverture). AC 1 rouge sur `main` ; AC 3 est déjà vert (garde de non-régression).
- **T2. Correctif.** `disabled={submitting}` sur les deux boutons (`+page.svelte:1585-1600`). Réécrire le JSDoc de `toggleAndReload` (`:1290-1301`) : tout le paragraphe de la story 56-3 (bascule cliquée pendant une clôture ou une réouverture, ordre par `reloadSeq`) devient caduc, la bascule étant inactive pendant un envoi ; `reloadSeq` reste utile aux autres lectures.
- **T3. Propagation.** Greper `toggle-archived` et `toggle-closed` (code, tests, E2E `frontend/tests/e2e/`) : aucun test ne clique une bascule pendant un envoi en attendant qu'elle agisse (inventaire par le symptôme, non par la liste des tests traités).
- **T4. Manuel** (`comptes-bancaires.tex`, § *Si le compte a changé entre-temps*, l. 201-209) : **une phrase** : les boutons *Afficher les archivés* et *Afficher les comptes clos* sont inactifs pendant un enregistrement et la relecture qui suit un conflit. PDF aplati avant de greper pour la passe de revue ; aucun PDF commité.
- **T5. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story.
- **T6. Gates et recette visuelle (capture prise, gates du frontend verts ; gate complet et E2E complet à passer sur idefix).** `scripts/mem-guard.sh npm --prefix frontend run test:unit`, `npm run check`, `npm run lint-i18n-ownership`, `npm run build` ; pas de gate Rust ; E2E : les spec des comptes bancaires. **Une capture** de l'état désactivé des deux boutons pendant un enregistrement (elle exige une réponse retardée : interception réseau ; base de démonstration, thème clair, hors dépôt, `kesh-gate-logs/`), jointe au Dev Agent Record.
- **T7. Validation** et revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Comptes bancaires** ([#1856](https://github.com/guycorbaz/kesh/issues/1856)) : les boutons *Afficher les archivés* et *Afficher les comptes clos* sont inactifs pendant un enregistrement ; un conflit de version n'annonce plus « relecture impossible » à tort.

*Aucune migration ; aucun changement de l'API.*

## Angles morts assumés

- **Une relecture réellement échouée** s'annonce comme avant (« relecture impossible ») ; la page se recharge d'un clic.
- ***Lier* et *Délier*** ne relisent pas sur un conflit de version (déjà écrit au manuel, l. 207) : hors de cette fiche.

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/bank-accounts/+page.svelte` (deux boutons, JSDoc) ; manuel `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex`. Tests : `bank-accounts-conflict-page.test.ts`. **Aucun catalogue i18n, aucun fichier Rust.** Module de production : `frontend/src/lib/features/bank-accounts` (page `bank-accounts`) seul. Recoupement : Epic 91 (91-2). **Aucune migration.**

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-07 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted` : remède A (relancer la lecture) recommandé, questions Q1 et Q2.
- 2026-12-07 — Validation P1 (Opus 5.5, 0 CRITICAL / 0 HIGH / 2 MEDIUM / 7 LOW) : M1 (remède D écarté sur une prémisse fausse : le « Retour » du navigateur suit le montage, `mode` vaut `none`) et M2 (tests d'ordre non prouvants) ; L1 à L7. **Changement de remède** : la fiche est réécrite sur le remède D (`disabled={submitting}` sur les deux bascules), choix technique de l'orchestrateur. M1 corrigée (deux affirmations relues au code : `:136`, `:339`, `:419-441` ; inventaire des appels de `reload`) ; M2, L4 sans objet (plus de boucle ni de type, un test et deux mutations) ; L1 fermé par D ; L2 sans objet ; L3 sans objet (plus de scénario Annuler puis bascule) ; L5 : une phrase au manuel ; L6 : ligne de l'epic corrigée ; L7 : inventaire inscrit. Q1 supprimée, Q2 tranchée par l'orchestrateur (P2 gardée). Passe suivante à lancer.
- 2026-12-07 — Validation P2 (Sonnet 5.5, 0 CRITICAL / 0 HIGH / 0 MEDIUM / 5 LOW), validation terminée : L1 (T1 couvre les cinq gestes de l'AC 4), L2 (étiquettes de `submitting` corrigées : `:634` solde d'ouverture, `:988` création), L3 (hors fiche : `sprint-status.yaml` en tête), L4 (`deferred()` situé dans `bank-accounts-page-links.test.ts:119` ; capture par réponse retardée), L5 (JSDoc de `toggleAndReload` : tout le paragraphe 56-3 caduc). Statut `in-progress`.
- 2026-12-07 — Développement (Opus 5.5, agent de développement) : tests rouges puis correctif, mutations, manuel, gates du frontend ; statut `review`. Écarts à la fiche : voir Dev Agent Record.
- 2026-12-07 — Revue de code P1 (Opus 5.5, 0 CRITICAL / 0 HIGH / 0 MEDIUM / 6 LOW), corrigée en un lot par l'agent de développement : L1 (clics natifs assertés), L2 (commentaires `reloadSeq` et `toggleAndReload`), L3 (décomptes recomptés : 20 tests avant, 13 ajoutés, 12 neufs réellement rouges, 32 après retrait du doublon), L4 (doublon AC 3 retiré, M9 asserte `version: 2`), L5 (capture reprise), L6 (paragraphe à part au manuel, six gestes). Mutations rejouées. Passe ciblée à lancer.
- 2026-12-07 — Revue de code P2, passe ciblée (Haiku, 0/0/0/2), boucle terminée. L1 corrigé (texte seul) : le commentaire du test et l'écart (1) disent que l'assertion « aucune lecture » ne prouve rien de plus que `disabled`. L2 (`capture/debug.png`, fichier de travail hors du dépôt, non cité) : sans suite. Modèles : Opus, puis Haiku en passe ciblée. Gate complet à passer.
- 2026-12-08 — **Gate complet vert, statut `done`.** Run idefix `20261207-151507` sur `89a6eef03` : gate-ci 7478 passés, 0 échoué ; frontend 7034 passés ; E2E 650 passés, 22 ignorés, 7 échoués, les sept de la KF-029 (#97) et aucun autre.

## Dev Agent Record

Journaux et capture : `kesh-gate-logs/e96/96-4/` (hors dépôt).

- **T1, tests rouges** (`bank-accounts-conflict-page.test.ts`, 20 tests avant, **32 après** la passe P1 de revue) : douze tests neufs, **12 rouges sur 32** sans le correctif : deux sur le conflit de version (relecture réussie, relecture échouée : AC 1 et 2), dix sur les cinq gestes de l'AC 4 (création, solde d'ouverture, archivage, clôture, réouverture), chacun accepté et refusé par le serveur. L'AC 3 (échec réel) reste couvert par le test M9 existant, qui asserte la saisie et `version: 2`, inchangé ; un test AC 3 redondant, ajouté puis retiré en revue (L4), n'est plus compté. Journaux de la première passe : `rouge-avant-correctif.log`, `vert-apres-correctif.log` (33 tests, avant le retrait).
- **T2, correctif** : `disabled={submitting}` sur `toggle-archived` et `toggle-closed` ; JSDoc de `toggleAndReload` réécrit (paragraphe 56-3 retiré ; `reloadSeq` reste la garde du *Retour* et du rechargement).
- **Mutations** (`mutations.log`) : retrait du `disabled` sur `toggle-archived` seul, sur `toggle-closed` seul, sur les deux : M-A (`toggle-archived` seul), M-B (`toggle-closed` seul), M-C (les deux), rejouées après la revue P1 : **12 rouges sur 32 chacune** (témoin 32 verts), nommées avec leur diff dans `mutations.log`, défaites par `git checkout` puis `touch`.
- **T3, propagation** : `toggle-archived` et `toggle-closed` greppés dans `src` et `tests/e2e` : aucun test ne clique une bascule pendant un envoi ; les clics existants (vitest, E2E) se font au repos ou dialogue ouvert sans envoi.
- **T4, manuel** : une phrase ajoutée à `comptes-bancaires.tex` (§ *Si le compte a changé entre-temps*) ; aucun PDF commité.
- **Gates** (frontend, par `mem-guard.sh`) : `npm run check` 0 erreur ; `lint-i18n-ownership` vert ; `test:unit` **393 fichiers, 7035 tests verts** (avant la passe P1 de revue) ; `build` vert. Manuel modifié : `cargo test -p kesh-api --test textes_coherents` (sous `flock .gate.lock` et mem-guard) : **44 passed, 0 failed**. Gate complet et E2E complet : **non joués** ici, à passer sur idefix.
- **T6, capture** (prise sans backend : build statique servi en local, API interceptée par `page.route`, données inventées, thème clair) : `capture/bascules-inactives-pendant-enregistrement.png` (modification en cours, réponse du PUT retenue : les deux bascules grisées) et `capture/bascules-actives.png` (au repos) ; script `capture/capture.mjs`. Reprise après la fin de la transition CSS (800 ms), revue P1 L5. Le script vérifie `disabled` à l'envoi, puis le retour à actif.
- **Écarts à la fiche** : (1) `fireEvent.click` atteint le gestionnaire de Svelte même sur un bouton désactivé (`events.js:291`) ; les tests cliquent donc par `HTMLElement.click()` natif, qui respecte `disabled` (jsdom `HTMLElement-impl.js:73`), puis assertent qu'aucune lecture n'est partie (revue P1, L1) ; cette assertion dit l'effet, la preuve restant l'attribut `disabled` (passe ciblée, L1). (2) T1 : `deferred()` est recopié dans le fichier de conflit, non importé.

### File List

- `frontend/src/routes/(app)/bank-accounts/+page.svelte` (modifié)
- `frontend/src/routes/(app)/bank-accounts/bank-accounts-conflict-page.test.ts` (modifié)
- `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex` (modifié)
- `_bmad-output/implementation-artifacts/96-4-comptes-bancaires-relecture-perimee.md`, `_bmad-output/implementation-artifacts/sprint-status.yaml` (modifiés)
