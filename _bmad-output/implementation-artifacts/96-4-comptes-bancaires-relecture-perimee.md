# Story 96-4-comptes-bancaires-relecture-perimee : un conflit de version relu pendant un autre rechargement n'annonce plus « relecture impossible » à tort

Status: drafted

*Fiche rédigée le 2026-12-07 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur), workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (la story se développera sur `story/96-4-comptes-bancaires-relecture-perimee`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1856 (P2 proposée, `bug`, milestone v0.26.0)**. Ex-89-5. Modèle de forme : `96-1-lot-reglement-arrondi.md`. Aucune décision de Guy n'est prise sur cette fiche : § *Questions au Project Lead*.*

## Story

En tant qu'utilisateur qui modifie un compte bancaire pendant qu'un autre l'a modifié avant lui, je veux que **l'écran juge le conflit de version sur la liste la plus récente** quand une autre lecture part pendant sa relecture, pour ne pas lire « relecture impossible — rechargez la page » alors que la liste vient d'être relue.

## Qui est réellement touché

Établi au code, par lecture (T1 écrit le test qui le prouve).

**Les gestes ordinaires** (tous nécessaires) :

1. Le formulaire de **modification** d'un compte bancaire est ouvert (`mode.kind === 'edit-full'`) ; le compte a été modifié ailleurs depuis (un autre administrateur, un autre onglet, une clé d'API) ; l'enregistrement reçoit `409 OPTIMISTIC_LOCK_CONFLICT`.
2. Pendant la relecture silencieuse qui suit (`resolveEditConflict`), **une autre lecture de la page part** : le plus simple est un clic sur *Afficher les archivés* ou *Afficher les comptes clos*, **toujours actifs** formulaire ouvert (`+page.svelte:1585-1600`, aucun `disabled`) ; ou le rétablissement des bascules d'un *Retour* du navigateur (`snapshot.restore`, `:431-440`).

La fenêtre est celle d'un aller-retour réseau (quelques centaines de millisecondes) : il faut un conflit **et** un second geste à ce moment-là. **Cas rare**, mais réel avec deux utilisateurs (le Project Lead et le contributeur) et une clé d'API qui écrit.

**Depuis quand.** `v0.23.1` (2026-12-04), qui a introduit `reload({ silent: true })` et `resolveEditConflict` (story 73-1a, #984) ; aucune version antérieure.

**Ce que voit l'utilisateur.** Le message « Conflit de version et relecture impossible — rechargez la page. » (`bank-accounts-conflict-reload-failed`), sa saisie conservée, la liste **bel et bien relue** quelques instants plus tard par l'autre lecture, **mais la version et la copie du formulaire restent périmées** (`formVersion`, `formBase`). Le clic suivant sur *Enregistrer* repart avec l'ancienne version : un **second** `409`, jugé cette fois sur une liste à jour : le bon avis s'affiche alors.

**Effet sur les comptes et les données : aucun.** Un avis faux, un aller-retour de plus ; la page recharge d'un clic. **La taille du remède en dépend : quelques lignes dans une seule fonction, sans règle nouvelle.**

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de la branche (`epic/96-corrections-p2`) le 2026-12-07. `gh issue view 1856` : ouverte, `bug`, `triage`, `P2`, milestone `v0.26.0`, aucun commentaire. **Le défaut est présent**, tel que l'issue le décrit :

- `reload` (`frontend/src/routes/(app)/bank-accounts/+page.svelte:366`) numérote chaque lecture (`const seq = ++reloadSeq`, `:368`) et, après ses `Promise.allSettled`, **rend `false` si une lecture plus récente est partie** (`if (seq !== reloadSeq) return false;`, `:380`), sans rien appliquer. Il rend aussi `false` quand la **liste** n'a pas pu être lue (`listed` reste faux, `return listed;`, `:416`). **Deux issues distinctes, un seul booléen.**
- `resolveEditConflict` (`:1143`) lit ce booléen : `const reloaded = await reload({ silent: true });` (`:1144`), puis `if (!reloaded || formBase === null) { editConflict = { notice: null, reloadFailed: true }; return; }` (`:1147-1150`). Une lecture périmée est donc annoncée comme un échec.
- Seul site concerné : `grep` de `= await reload` (`:1144`) ; les autres appels (`:421`, `:651`, `:1056`, `:1120`, `:1198`, `:1230`, `:1249`, `:1282`, `:1306`) ignorent la valeur rendue.
- Le test existant fige l'avis pour un **échec réel** (`bank-accounts-conflict-page.test.ts:221-235`, « relecture en échec … M9 ») ; **aucun test ne couvre la lecture supplantée**.
- **Une nuance que l'issue n'écrit pas** : quand la lecture silencieuse est supplantée, la lecture qui la supplante **n'a peut-être pas fini** : au retour de `reload`, `bankAccounts` peut encore porter la liste d'**avant** le conflit. « Juger le conflit après la dernière lecture » (l'issue) exige donc d'**attendre** cette dernière lecture, ou d'en relancer une ; rendre seulement un `'stale'` et juger sur la liste en main jugerait sur une liste périmée.
- Le manuel ne décrit pas ce cas : `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex` l. 203 dit seulement « Si la relecture est impossible, l'avis demande de recharger la page et votre saisie reste à l'écran ». Réponse à la question de l'issue (« la règle de l'avis de relecture est-elle écrite au manuel ? ») : **oui pour l'échec, non pour la lecture supplantée** (T4).

## Les remèdes comparés

**A. Distinguer les deux issues, et relancer sa propre lecture tant qu'elle est supplantée (recommandé).** `reload` rend `'ok' | 'failed' | 'stale'` (au lieu d'un booléen). `resolveEditConflict` : sur `'stale'`, il **relance** `reload({ silent: true })` (qui lit les bascules **courantes**, `:371-372`) jusqu'à obtenir `'ok'` ou `'failed'` ; puis juge comme aujourd'hui, avec la garde de mode déjà présente après chaque attente (`:1146`). Une relecture est supplantée seulement par une lecture lancée par un geste de l'utilisateur : la boucle s'arrête quand il cesse d'en lancer.
- **Aucun texte neuf**, donc aucun catalogue, aucune capture d'un état neuf. Une seule fonction de production change, plus `reload` pour le type rendu.
- Détail à régler au développement, écrit ici pour la validation : la lecture de la bascule (non silencieuse) est supplantée, et son indicateur de chargement tombe à l'application de la **dernière** lecture lancée (`:384`) : c'est la nôtre, qui l'abaisse. Si notre relance échoue (`'failed'`), l'échec de **la liste de la bascule** n'est pas posé (lecture silencieuse) : l'avis dit « relecture impossible », exact dans ce cas.

**B. Attendre la lecture qui a supplanté la nôtre.** `reload` garde la promesse de la dernière lecture lancée (état de plus) ; sur `'stale'`, `resolveEditConflict` l'attend, puis juge. Évite une lecture de plus, mais ajoute un état partagé et le cas « la dernière lecture est elle-même supplantée » (boucle d'attente à écrire de toute façon).

**C. Sur `'stale'`, un avis neutre sans jugement** (« la liste vient d'être relue, enregistrez de nouveau »), version non renouvelée, second `409` au clic suivant. Plus simple en code, mais un texte neuf dans quatre locales, une capture, et le **second aller-retour** que le défaut impose déjà : l'utilisateur ne voit toujours pas ce qui a changé au premier conflit.

**D. Désactiver les bascules pendant la relecture d'un conflit.** Supprime la cause visible mais change un contrôle de l'écran (recette visuelle), ne couvre pas le rétablissement d'un *Retour* du navigateur, et traite le symptôme.

**Recommandation : A.** C'est le plus simple qui juge le conflit sur des données justes : pas de texte, pas d'état partagé, un seul site. B est équivalent en effet, plus lourd ; C et D déplacent le défaut.

## Décisions et questions

Rien n'est décidé. Ce qui suit est la recommandation de l'agent de rédaction.

- **D1 (proposée, à confirmer par Q1)** : remède A.
- **D2 (proposée)** : le type rendu devient une union nommée (`'ok' | 'failed' | 'stale'`) ; les neuf autres appels de `reload()` n'en tiennent pas compte, et **un test de source** garde qu'aucun n'en teste la valeur comme un booléen.
- **D3 (proposée)** : **aucun texte, aucune règle d'écran neuve** : le jugement du conflit (champ par champ, 34-6) est inchangé.

**Questions au Project Lead** (à numéroter dans la réponse) :

1. **Le remède.** Retenez-vous que, si la relecture est supplantée par une autre lecture (par exemple un clic sur *Afficher les archivés*), l'écran **relise de nouveau** et juge le conflit sur cette lecture, sans rien afficher d'autre ? L'autre voie, un avis neutre qui demande d'enregistrer de nouveau, ajoute un texte dans quatre langues et un aller-retour de plus.
2. **La priorité.** L'issue propose P2 (une opération annoncée en échec à tort) ou P3 au choix du Project Lead : aucun effet sur les comptes ni sur les données, un cas rare (conflit et second geste dans la même demi-seconde). Gardez-vous P2, ou la repassez-vous en P3 ? *(Un P3 qui change ce que fait Kesh reste une story de correction, § Cadence.)*

## Critères d'acceptation (proposés, sous réserve des réponses)

1. **Le défaut, rouge sur `main`.** Test Vitest : conflit de version à l'enregistrement ; pendant la relecture silencieuse, clic sur `toggle-archived` ; la première lecture est supplantée. L'écran **n'affiche pas** `edit-conflict-reload-failed` ; il juge le conflit sur la dernière lecture : l'avis de conflit (`bank-accounts-conflict-reloaded` ou champs en conflit) s'affiche, `formVersion` est la version relue, le clic suivant sur *Enregistrer* part **avec la version relue**.
2. **Lecture supplantée deux fois** (deux bascules de suite) : même résultat, une seule issue finale.
3. **Échec réel inchangé** : la lecture de la liste échoue (aucune lecture concurrente) : `edit-conflict-reload-failed` s'affiche, saisie et version conservées (test M9 existant, **sans modification d'assertion**).
4. **Échec de la lecture relancée** (la première est supplantée, la relance échoue) : avis « relecture impossible », saisie conservée.
5. **Compte devenu absent, archivé ou clos** pendant la relecture supplantée : même fermeture « n'est plus affiché » que sans concurrence (`:1151-1157`).
6. **Mode changé pendant l'attente** (le formulaire fermé par l'utilisateur) : aucun avis, aucune écriture d'état sur un formulaire fermé (garde `:1146` conservée après **chaque** attente de la boucle).
7. **Les neuf autres appels de `reload()`** se comportent comme avant (mutation : un `reload` qui rendrait toujours `'stale'` rougit au moins un test de chaque site).
8. **Manuel** : § T4. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord : le test de l'AC 1 est commité rouge, puis le correctif.*

- **T0. Reprise et recoupement.** Rebaser `story/96-4-…` sur l'epic. **Epic 91 (91-2)** touche `features/bank-accounts`, même page, lignes distinctes : le second arrivé résout (fichier d'epic) ; **aucun recoupement avec la TVA du contributeur (Epics 81 à 88)** relevé sur ces fichiers.
- **T1. Tests rouges** (`frontend/src/routes/(app)/bank-accounts/bank-accounts-conflict-page.test.ts`, motif du test M9 `:221-235`) : AC 1 à 6, avec des lectures contrôlées (`listBankAccountsMock` rendu en deux temps, promesses résolues à la main) : **le test doit rougir sur `main`**, sans quoi il ne prouve rien (CLAUDE.md : un test vert sur l'ancien code n'établit rien).
- **T2. Correctif.** `reload` : type `'ok' | 'failed' | 'stale'` (les deux `return` actuels, `:380` et `:416`) ; `resolveEditConflict` : la relance sur `'stale'`, la garde de mode après chaque attente ; JSDoc de `reload` réécrit (« rend vrai si… » dit aujourd'hui trois choses fausses une fois le type changé).
- **T3. Propagation.** Greper le symptôme sur tout le dépôt : `reload({ silent` et `Promise<boolean>` dans `frontend/src/lib/features/**` et `frontend/src/routes/**` (**d'autres écrans suivent peut-être le même motif de relecture silencieuse** : l'inventaire se fait par le symptôme, non par la liste des gestes traités ; un site identique ailleurs s'ouvre en issue, un par problème), `relecture impossible` dans les quatre locales et les manuels.
- **T4. Manuel** (« toute règle visible s'écrit au manuel ») : `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex` (§ *Si le compte a changé entre-temps*, l. 201-209) :
  - ajouter ce que fait Kesh quand une autre lecture part pendant la relecture du conflit (il relit de nouveau et juge sur la liste la plus récente) ;
  - **l'avis « relecture impossible » ne paraît que si la liste n'a pas pu être lue** ; ce qui reste à l'écran (saisie, version) ;
  - rappel de ce qui ne relit pas (*Lier* et *Délier*, déjà écrit l. 207).
  PDF **aplati avant de greper** pour la passe de revue ; DE/IT/EN plus tard ; aucun PDF commité.
- **T5. Notes de version** (ci-dessous) ; pas de CHANGELOG dans la story.
- **T6. Gates.** `scripts/mem-guard.sh npm --prefix frontend run test:unit` (Vitest complet), `npm run check`, `npm run lint-i18n-ownership`, `npm run build` ; gate Rust **non requis** (aucun code Rust) ; **E2E : les spec des comptes bancaires** (la recette de la 73-1a) rejouées ; recette visuelle : **aucun contrôle visible ne change** (aucun texte neuf, aucun état neuf) : **non requise**, à confirmer par Guy si une capture de l'avis de conflit après bascule est souhaitée.
- **T7. Validation** et revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige la liste des axes exercés et non exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> **Comptes bancaires : un conflit de version relu pendant un autre rechargement n'annonce plus « relecture impossible » à tort** ([#1856](https://github.com/guycorbaz/kesh/issues/1856)). Quand l'enregistrement d'un compte est refusé parce qu'il a changé ailleurs, et que vous basculez *Afficher les archivés* ou *Afficher les comptes clos* pendant que Kesh relit le compte, l'écran juge désormais le conflit sur la liste la plus récente, au lieu de demander de recharger la page.

*Aucune migration ; aucun changement de l'API ; correction de l'écran seulement.*

## Angles morts assumés (cas rares écrits, non codés)

- **Une relecture qui échoue pendant une bascule** : l'échec de la **liste de la bascule** n'est pas affiché (la relance silencieuse l'a remplacée) ; l'avis « relecture impossible » le couvre, rechargez la page. Une phrase au manuel (T4).
- **Les gestes *Lier* et *Délier*** ne relisent pas sur un conflit de version (déjà écrit au manuel, l. 207) : hors de cette fiche.
- **Conflit puis fermeture du formulaire pendant la relecture** : la garde de mode existante ne juge rien.

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/bank-accounts/+page.svelte` (`reload`, `resolveEditConflict`) ; manuel `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex`. Tests : `frontend/src/routes/(app)/bank-accounts/bank-accounts-conflict-page.test.ts`. **Aucun catalogue i18n, aucun fichier Rust.** **Module de production : `frontend/src/lib/features/bank-accounts` (page `bank-accounts`) seul.** Recoupements : Epic 91 (91-2, même page, lignes distinctes) ; aucun avec la TVA du contributeur (Epics 81 à 88). **Aucune migration.**

## Questions au Project Lead

Voir § *Décisions et questions* (Q1 et Q2). Aucune n'est bloquante pour la rédaction ; Q1 l'est pour le développement.

## Change Log

- 2026-12-07 — Fiche rédigée (agent de rédaction, Sonnet 5.5), statut `drafted`, sans code. Défaut vérifié présent sur la branche, et **plus subtil que l'issue** (la lecture supplantante peut ne pas avoir fini : rendre seulement `'stale'` jugerait sur une liste périmée). Remède A recommandé (relancer la lecture, aucun texte neuf), B, C, D comparés ; questions Q1 et Q2 au Project Lead. Validation à lancer après réponse de Guy.
