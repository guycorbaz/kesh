# Story 120-5 : menu et session (lot de 6 bugs)

Status: draft

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API.*

## Story

En tant qu'utilisateur connecté,
je veux un menu qui montre où je suis et ne m'offre que ce que je peux ouvrir, et une session qui survit à un serveur lent,
afin de ne pas me perdre ni être déconnecté pour une panne passagère.

## Comment lire cette fiche

- **Une section par issue.** § 1 et § 2 touchent `refreshTokens` : dans cet ordre. § 3 à § 6 touchent le menu : § 3 d'abord, les autres s'appuient dessus.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **§ 1 est le bug difficile du lot** : une erreur y ferme toutes les sessions de l'utilisateur. S'il se révèle plus lourd que prévu, il sort en story à lui seul, et § 2 avec lui.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `R` = `frontend/src/routes/(app)` ; `A` = `frontend/src/lib/shared/utils/api-client.ts` ; `S` = `frontend/src/lib/app/stores`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #2288 | P2 | `A`, `S/auth.svelte.ts` |
| 2 | #903 | P4 | `A`, `S/auth.svelte.ts`, `S/session-idle.svelte.ts` |
| 3 | #1881 | P3 | `R/+layout.svelte`, `frontend/src/lib/shared/utils/sidebar-accordion.ts` |
| 4 | #2176 | P3 | `R/+layout.svelte`, `R/reconciliation/+page.ts` (neuf) |
| 5 | #2205 | P4 | `R/+layout.svelte`, quatre catalogues |
| 6 | #1882 | P3 | `R/+layout.svelte`, quatre catalogues |
| — | #1888 | P3 | **sortie du lot** : question au Project Lead, en fin de fiche |

**Modules touchés : trois** (coque et menu, session et client d'API, réconciliation).

## § 1 — #2288 : le renouvellement de la session n'a pas de délai

**Défaut.** `doRefresh` (`A`, vers `:118`) appelle `/auth/refresh`, puis `/auth/me`, par `fetch` sans échéance. Comme le renouvellement est partagé (`sharedRefresh`), un serveur muet bloque **toutes** les requêtes qui attendent. `hydrate()` (`S/auth.svelte.ts`) a le même défaut au démarrage. À l'inverse, une simple coupure réseau rend `false`, et `refreshTokens` **déconnecte** l'utilisateur, saisie perdue.

### Le piège : ne pas abandonner le renouvellement au bout de 30 secondes

Le serveur change le jeton à chaque renouvellement (`crates/kesh-api/src/routes/auth.rs`, `refresh`). Si l'écran abandonne une requête que le serveur a déjà traitée, le nouveau cookie est perdu et l'ancien jeton sera représenté :

- dans les 30 secondes (`ROTATION_GRACE_SECS`, `:676`) : refus simple ;
- au-delà : le serveur y voit un **jeton volé** et **ferme toutes les sessions** de l'utilisateur.

Un délai avec abandon, posé naïvement, transformerait donc un serveur lent en déconnexion générale. **Ce qui a un délai, c'est l'attente, non le renouvellement.**

### Correctif

1. **`doRefresh` rend trois issues** au lieu d'un booléen :

   | Issue | Quand | Effet |
   |---|---|---|
   | `renouvele` | `200`, corps valide | la requête est rejouée, comme aujourd'hui |
   | `refuse` | `401`, `403`, ou `200` au corps illisible | `expireSession()`, comme aujourd'hui |
   | `injoignable` | coupure réseau, `5xx`, `429`, tout autre statut | **pas de déconnexion** ; la requête échoue |

2. **L'attente** : dans `refreshTokens`, chaque requête attend le renouvellement partagé **30 secondes au plus** (`REQUEST_TIMEOUT_MS`). Au-delà, elle échoue en `TIMEOUT`, `apiHealth.setDegraded()` est posé, la session et la saisie restent. Le renouvellement, lui, **continue** : sa réponse tardive pose les cookies, et la requête suivante réussit.
3. **Le plafond** : le `fetch` du renouvellement n'est abandonné qu'après **5 minutes**, pour libérer `refreshPromise`. Issue : `injoignable`.
4. **`/auth/me` relu** après un renouvellement réussi : lecture seule, donc abandon sans danger à **10 secondes, lecture du corps comprise**. Repli déjà écrit : `updateExpiresIn`. L'issue reste `renouvele`.
5. **L'erreur d'une issue `injoignable`** : `NETWORK_ERROR` pour une coupure, `TIMEOUT` pour un délai, l'erreur ordinaire du statut pour un `5xx`. Jamais `UNAUTHENTICATED`, que les écrans lisent comme une fin de session.
6. **`tryRefresh`** garde son contrat pour `hydrate()` (vrai si renouvelé), et pose le bandeau si l'issue est `injoignable`. Le premier `/auth/me` de `hydrate()` reçoit une échéance de 30 secondes ; son `catch` actuel (bandeau dégradé) la traite. L'attente de `tryRefresh` est bornée aussi : l'application ne reste pas blanche.
7. **Sous `restoreHold`** : `refuse` inchangé (`UNAUTHENTICATED`, sans redirection) ; `injoignable` suit la règle 5. Relire `AdminRestorePanel.svelte:264`, qui distingue les deux.
8. Les minuteurs sont levés dans un `finally`.

**Tests rouges** (`api-client.test.ts`, horloge simulée ; `auth.svelte.test.ts` pour `hydrate`) :

1. Renouvellement muet : à 30 s, la requête échoue en `TIMEOUT` ; ni effacement, ni redirection ; le signal du `fetch` de renouvellement **n'est pas** abandonné.
2. Le même répond à 40 s : une requête suivante réussit, avec **un seul** appel à `/auth/refresh`.
3. Plafond : à 5 minutes, `refreshPromise` est libérée ; la requête suivante relance un renouvellement.
4. `/auth/me` muet, puis corps muet : la requête d'origine est rejouée après 10 s.
5. Coupure réseau, `503`, `429` : aucune déconnexion. **Le cas existant `:603`** (« refresh fetch échoue (réseau) → clearSession + redirect ») **s'inverse** : l'écrire au Dev Agent Record.
6. Témoins : `401` déconnecte toujours ; deux requêtes simultanées partagent un renouvellement ; sous `restoreHold`, `401` ne redirige pas.
7. `hydrate()` : `/auth/me` muet, le bandeau paraît et le démarrage se termine.

**Manuel** : `premiers-pas.tex`, règles de la session (vers `:36`), ajouter : « Si Kesh ne répond pas au moment de prolonger la session, l'écran le dit. Votre session et votre saisie restent~: réessayez un peu plus tard. »

## § 2 — #903 : l'inactivité s'annonce parfois « session expirée »

**Défaut.** `closeSession` (`S/session-idle.svelte.ts:400`) attend la déconnexion jusqu'à deux secondes avant de mener à `/login?reason=idle`. Une autre requête qui reçoit un 401 dans cet intervalle passe par `refreshTokens`, puis `expireSession`, qui mène à `/login?reason=session_expired` : mauvais motif.

**Correctif.** Un drapeau `idleClosing` dans `authState`, sur le modèle de `restoreHold`.

- Posé par `closeSession` **dès son début** ; remis à faux par `sessionIdle.start()`. `clearSession` ne l'efface pas, sinon la course revient entre l'effacement et la navigation.
- `refreshTokens` : drapeau posé, ni renouvellement ni `expireSession`. Un renouvellement rouvrirait la session que l'on ferme. La requête échoue en `UNAUTHENTICATED`.
- Le drapeau se **relit après l'attente** du renouvellement : la fermeture peut commencer pendant.

**Test rouge** (`session-idle.svelte.test.ts`, `api-client.test.ts`) : déconnexion retenue, 401 sur une autre requête : une seule redirection, vers `reason=idle` avec les minutes ; aucun appel à `/auth/refresh`. Même cas avec un renouvellement déjà en vol. Témoin : hors fermeture, `session_expired` inchangé ; après `start()`, le drapeau est tombé.

**Manuel** : rien, `premiers-pas.tex:37` décrit déjà le bon message.

## § 3 — #1881 : le menu ne montre pas où l'on est

**Défaut.** `findGroupKeyForPath` (`R/+layout.svelte`) compare par égalité stricte : sur la fiche d'une facture, aucun groupe ne s'ouvre. Aucune entrée n'est jamais mise en évidence, même sur sa propre page.

**Correctif.**

- Une fonction pure dans `sidebar-accordion.ts`, `entreeCourante(hrefs, pathname)` : l'adresse la plus **longue** qui égale le chemin ou le précède jusqu'à un `/`. `/` ne correspond qu'à lui-même. Ainsi `/invoices/due-dates` mène à *Échéancier*, `/invoices/42` à *Factures*, `/bank-import/profiles` à *Profils bancaires*, et `/invoicesX` à rien.
- Elle porte sur les **entrées visibles du rôle**, par une fonction `entreesVisibles(groupe)`. Le groupe de l'entrée trouvée devient `landing`.
- Le lien trouvé porte `aria-current` : `page` sur sa propre page, `true` sur une page fille. Style : fond et graisse, avec les jetons du thème ; pas la couleur seule.
- Les trois blocs de rendu identiques (`items`, `comptableOnly`, `adminOnly`) deviennent un seul, sur `entreesVisibles`. Les `data-testid` ne changent pas.
- Un choix fait à la main sur la page garde la priorité : `resolveOpenGroup` ne change pas.

**Test rouge** (`sidebar-accordion.test.ts`) : les cas ci-dessus. Test de la coque : sur `/invoices/42`, *Quotidien* est ouvert et seul *Factures* porte `aria-current`.

**E2E à adapter** (`sidebar-navigation.spec.ts`) : AC4 b (`:248`) et AC-B5 ter (`:781`) emploient `/invoices/new` comme page « hors groupe », ce qu'elle n'est plus. Prendre une page sans entrée mère, comme `/admin/client-number-issues`. Relire `:137` et `:192`, qui supposent aussi une page hors groupe.

**Manuel** : `premiers-pas.tex:109-110`, récrire : « Le groupe de la page où vous êtes s'ouvre de lui-même, et l'entrée de cette page est mise en évidence. Sur la fiche d'une facture, c'est l'entrée *Factures*. » Puis : « Sur une page sans entrée au menu, celui-ci garde votre dernier choix, que le navigateur mémorise. Au premier lancement, seul *Quotidien* est déplié. »

## § 4 — #2176 : *Réconciliation* offerte à qui ne peut pas l'ouvrir

**Défaut.** L'entrée `nav-reconciliation` est montrée à tous les rôles, alors que le serveur réserve les propositions au Comptable et à l'Administrateur (`crates/kesh-api/src/lib.rs:1409`). Consultation arrive sur une erreur.

**Correctif.**

- Un champ facultatif `comptable: true` sur `NavItem`, que lit `entreesVisibles`. L'entrée **garde sa place** ; la passer dans `comptableOnly` la mettrait après *Échéancier TVA*.
- Un fichier `R/reconciliation/+page.ts`, copie de `R/supplier-invoices/import/+page.ts` : un autre rôle est renvoyé à `/bank-import`, sans message. Un `+page.ts` ne garde **que** cette page : `/reconciliation/rules`, que Consultation peut lire, reste ouverte.
- Chercher les liens internes vers `/reconciliation` montrés à Consultation. Celui des contrôles d'un exercice (`FiscalYearChecks.svelte:255`) est déjà gardé.

**Test rouge** : test de la coque, l'entrée est absente pour Consultation, présente et à sa place pour les deux autres ; test de la garde, les trois rôles.

**E2E à adapter** : `consultation-regles-profils-comptes-rapprochement.spec.ts:135-143` attend l'écran et son erreur ; il attend désormais le renvoi à `/bank-import`. Relire les E2E qui comptent les entrées du menu par rôle.

**Manuel** : `reconciliation-bancaire.tex`, § « Accepter ou rejeter les propositions » (`:94`) : « Seuls le Comptable et l'Administrateur ouvrent cette page. Consultation ne voit pas l'entrée ; s'il ouvre l'adresse, Kesh le renvoie à la liste des imports. »

**Hors lot** : les autres entrées sans issue pour Consultation (*Rappels*, *Documents à traiter*…) relèvent de #1883.

## § 5 — #2205 : *Importer des relevés* pour qui ne peut que lire

**Défaut.** Consultation voit l'entrée « Importer des relevés », et n'y trouve qu'une liste à lire.

**Correctif.** Pour Consultation seulement, l'entrée s'appelle « Relevés bancaires ». Les autres rôles gardent « Importer des relevés », libellé choisi par le Project Lead. Même adresse, même `data-testid`. Deux appels à clé littérale, pas de clé construite.

Clé neuve `nav-bank-statements` : fr « Relevés bancaires », de « Kontoauszüge », it « Estratti conto », en « Bank statements ».

**Test rouge** (`layout-i18n.test.ts`) : un cas par rôle.

**Manuel** : `import-bancaire.tex:40`, ajouter : « Son entrée au menu s'appelle *Relevés bancaires*. »

## § 6 — #1882 : un champ de recherche qui ne cherche rien

**Défaut.** L'en-tête porte un champ en lecture seule ; y cliquer affiche « Recherche bientôt disponible ».

**Correctif.** Retirer le bloc « Zone recherche », `handleSearchFocus`, et les imports devenus inutiles (`Search`, `Input`, `toast`, à vérifier un par un). Le menu utilisateur reste à droite (`ml-auto`). Retirer `search-coming-soon` et `layout-search-placeholder` des quatre catalogues (lignes 201 et 202).

**Test rouge** : `layout-i18n.test.ts:75-79` vérifie le texte du champ ; il est remplacé par « aucun champ de recherche dans l'en-tête ».

**Manuel** : retirer `premiers-pas.tex:115` (« Le champ de recherche de la barre supérieure ne cherche rien. Il est en lecture seule. »).

## Critères d'acceptation

1. **AC-1 (#2288)** : aucune requête n'attend plus de 30 secondes le renouvellement de la session.
2. **AC-2 (#2288)** : un serveur lent, muet ou en panne, ou une coupure réseau, ne déconnecte pas ; l'écran dit que Kesh ne répond pas, et la saisie reste.
3. **AC-3 (#2288)** : l'écran n'abandonne pas un renouvellement avant cinq minutes ; une réponse tardive sert à la requête suivante.
4. **AC-4 (#2288)** : un refus du serveur (`401`) déconnecte comme avant.
5. **AC-5 (#903)** : une fermeture pour inactivité mène toujours au message d'inactivité, et aucun renouvellement ne part pendant qu'elle se fait.
6. **AC-6 (#1881)** : sur toute page fille d'une entrée visible, son groupe est ouvert et cette seule entrée est mise en évidence, aussi pour un lecteur d'écran.
7. **AC-7 (#2176)** : Consultation ne voit pas *Réconciliation* et en est renvoyé aux imports ; il lit toujours les règles d'affectation. L'ordre du menu ne change pas pour les autres rôles.
8. **AC-8 (#2205)** : Consultation lit « Relevés bancaires » ; les autres rôles, « Importer des relevés ».
9. **AC-9 (#1882)** : l'en-tête n'a plus de champ de recherche, et les deux clés ont disparu des quatre catalogues.
10. **AC-10** : chaque issue a son commit et son test, vu rouge avant le correctif ; les phrases de manuel sont écrites, sans PDF commité.

## Recoupements

- **Epic 91** (menus) et les epics de la TVA et du 41 ajoutent des entrées à `+layout.svelte` : au conflit, garder les entrées des deux côtés et repasser par `entreesVisibles`.
- **Renouvellement** : `crates/kesh-api/src/routes/auth.rs` n'est **pas** modifié. Si la revue conclut qu'il faut toucher à la rotation, § 1 sort du lot.

## Tâches

- [ ] T1 — § 1, puis § 2 (deux commits).
- [ ] T2 — § 3, puis § 4, § 5, § 6 (un commit chacun).
- [ ] T3 — Catalogues : une clé neuve, deux retirées, quatre langues. Recompter `sitesTotal` de `i18n-keys.test.ts` **depuis la garde**. Relire `i18n-repli-divergent-actif.test.ts` et la garde des clés orphelines.
- [ ] T4 — E2E : adapter les scénarios des § 3 et § 4. `notice-inventory.test.ts` ne bouge pas.
- [ ] T5 — Manuel : phrases des § 1, 3, 4, 5, 6. Relire avec `textes_coherents.rs`.
- [ ] T6 — Recette visuelle, sur données de démonstration : en-tête sans recherche ; menu sur une page et sur une page fille ; menu de Consultation ; bandeau pendant un renouvellement muet.
- [ ] T7 — Relever les captures du manuel, du README et du site qui montrent l'en-tête ou le menu : à reprendre à la release.
- [ ] T8 — Gate frontend, puis E2E complet au dernier commit de code.

## Notes de version (à reprendre au CHANGELOG)

- Un serveur lent ou une coupure au moment de prolonger la session ne déconnecte plus : Kesh dit qu'il ne répond pas, et garde la saisie (#2288).
- Une session fermée pour inactivité le dit toujours, au lieu d'annoncer parfois une session expirée (#903).
- Le menu met en évidence l'entrée de la page où l'on est, aussi sur la fiche d'une facture ou d'un contact (#1881).
- Le rôle Consultation ne voit plus *Réconciliation*, qu'il ne pouvait pas ouvrir (#2176) ; *Importer des relevés* s'appelle pour lui *Relevés bancaires* (#2205).
- Le champ de recherche de la barre supérieure, qui ne cherchait rien, est retiré (#1882).

## Angles morts assumés

- § 1 : si le serveur a changé le jeton mais que sa réponse se perd (coupure en route, ou plafond de cinq minutes atteint), le navigateur garde l'ancien jeton. Le renouvellement suivant sera refusé, et toutes les sessions peuvent être fermées. Cela existe aujourd'hui ; seul un changement du serveur l'éviterait.
- § 1 : un enregistrement refusé en 401, puis suivi d'un renouvellement sans réponse, peut s'annoncer « issue inconnue » alors que rien n'est parti. C'est prudent : l'utilisateur vérifie.
- § 1 : *Se déconnecter* n'a pas d'échéance ; hors lot.
- § 2 : la garde vaut pour l'onglet qui ferme la session. Un autre onglet se ferme par son propre compteur.
- § 3 : une page sans entrée mère au menu n'en met aucune en évidence.

## Questions au Project Lead

**Q1 — #1888 : *PayPal*, *Wise* et *Stripe* au menu de qui n'en a pas.** L'issue sort du lot en attendant la réponse.

- **Constat** : les trois entrées paraissent toujours pour le Comptable et l'Administrateur. Le code (`R/+layout.svelte`, groupe *Mensuel*) et le manuel (`comptes-prestataires.tex:32-33`) disent que c'est voulu : sans compte, la page mène à *Comptes bancaires*. Il s'agit donc d'un changement de règle, non d'un oubli. Le contributeur qui a fait ces pages a laissé la règle libre.
- **Recommandation** : l'entrée paraît dès qu'un compte non archivé de ce prestataire existe, **clos compris**, puisque son historique se consulte encore. Si la lecture des comptes échoue, les trois entrées restent.
- **Coût** : une lecture des comptes bancaires à l'ouverture, et une relecture après la création ou l'archivage d'un compte. Un nouveau venu découvrirait ces pages par *Comptes bancaires*, non par le menu ; le manuel est à récrire.
- **Si oui** : l'issue revient dans le lot, après le § 4 (`entreesVisibles`).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

| Date | Auteur | Changement |
|---|---|---|
| 2026-12-28 | Opus 5.6 | Rédaction, prémisses lues au code (`35b3704f0`). Six issues retenues : #2288, #903, #1881, #2176, #2205, #1882. Sortie du lot : #1888, question au Project Lead. Aucune déjà corrigée. |
