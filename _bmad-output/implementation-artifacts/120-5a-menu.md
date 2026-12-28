# Story 120-5a : le menu (lot de 5 bugs)

Status: in-progress

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API.*

*Issue de la 120-5, coupée en deux après sa première passe de validation : 120-5a (menu) et 120-5b (session).*

## Story

En tant qu'utilisateur connecté,
je veux un menu qui montre où je suis et ne m'offre que ce qui me sert,
afin de ne pas me perdre ni ouvrir une page vide ou refusée.

## Comment lire cette fiche

- **Une section par issue.** § 1 d'abord : § 2 et § 3 s'appuient sur sa fonction `entreesVisibles`.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #1881 | P3 | `R/+layout.svelte`, `frontend/src/lib/shared/utils/sidebar-accordion.ts` |
| 2 | #2176 | P3 | `R/+layout.svelte`, `R/reconciliation/+page.ts` (neuf) |
| 3 | #1888 | P3 | `R/+layout.svelte`, `F/bank-accounts/provider-menu.svelte.ts` (neuf), `R/bank-accounts/+page.svelte`, `F/provider/ProviderReviewPage.svelte` |
| 4 | #2205 | P4 | `R/+layout.svelte`, quatre catalogues |
| 5 | #1882 | P3 | `R/+layout.svelte`, quatre catalogues |

**Modules touchés : quatre** (coque et menu, réconciliation, comptes bancaires, page commune des prestataires).

## § 1 — #1881 : le menu ne montre pas où l'on est

**Défaut.** `findGroupKeyForPath` (`R/+layout.svelte`) compare par égalité stricte : sur la fiche d'une facture, aucun groupe ne s'ouvre. Aucune entrée n'est jamais mise en évidence, même sur sa propre page.

**Correctif.**

- Une fonction pure dans `sidebar-accordion.ts`, `entreeCourante(hrefs, pathname)` : l'adresse la plus **longue** qui égale le chemin ou le précède jusqu'à un `/`. `/` ne correspond qu'à lui-même. Ainsi `/invoices/due-dates` mène à *Échéancier*, `/invoices/42` à *Factures*, `/bank-import/profiles` à *Profils bancaires*, et `/invoicesX` à rien.
- Elle porte sur les **entrées visibles du rôle**, par une fonction `entreesVisibles(groupe)`. Le groupe de l'entrée trouvée devient `landing`.
- Le lien trouvé porte `aria-current` : `page` sur sa propre page, `true` sur une page fille. Style : fond et graisse, avec les jetons du thème ; pas la couleur seule.
- Les trois blocs de rendu identiques (`items`, `comptableOnly`, `adminOnly`) deviennent un seul, sur `entreesVisibles`. Les `data-testid` ne changent pas.
- Un choix fait à la main sur la page garde la priorité : `resolveOpenGroup` ne change pas.

**Test rouge** (`sidebar-accordion.test.ts`) : les cas ci-dessus. Test de la coque : sur `/invoices/42`, *Quotidien* est ouvert et seul *Factures* porte `aria-current`.

**E2E à adapter** (`sidebar-navigation.spec.ts`). `/invoices/new` y sert partout de page « hors groupe », ce qu'elle n'est plus. Sans changement, des cas rougissent (AC4 b, AC5 b, AC-B5 ter) et d'autres restent **verts sans plus rien prouver** (AC2, AC5 c : *Quotidien* s'ouvrirait de toute façon).

- Une constante `PAGE_HORS_GROUPE = '/admin/client-number-issues'` remplace **toutes** les occurrences de `/invoices/new` de ce fichier, commentaires compris (onze lignes à `35b3704f0` : `:142`, `:143`, `:168`, `:194`, `:332`, `:366`, `:376`, `:397`, `:409`, `:449`, `:820` ; plus `:257`, traitée ci-dessous). Un `grep` le prouve : la seule occurrence qui reste est celle du cas neuf ci-dessous. Cette page est ouverte à l'Administrateur, le rôle de ces cas, et n'a pas d'entrée mère.
- **AC4 b** (`:248-262`) y va par un clic, sans rechargement. Le bouton de création de facture ne convient plus : simuler `GET /api/v1/admin/client-number-issues` avec une fiche à corriger (`page.route`, sur le modèle de `showBackupBanner`), puis cliquer `client-number-issues-banner-link`. Le reste du cas ne change pas.
- Un cas neuf : sur `/invoices/new`, un autre choix mémorisé, *Quotidien* s'ouvre et *Factures* porte `aria-current`.

**Manuel** : `premiers-pas.tex:109-110`, récrire : « Le groupe de la page où vous êtes s'ouvre de lui-même, et l'entrée de cette page est mise en évidence. Sur la fiche d'une facture, c'est l'entrée *Factures*. » Puis : « Sur une page sans entrée au menu, celui-ci garde votre dernier choix, que le navigateur mémorise. Au premier lancement, seul *Quotidien* est déplié. »

## § 2 — #2176 : *Réconciliation* offerte à qui ne peut pas l'ouvrir

**Défaut.** L'entrée `nav-reconciliation` est montrée à tous les rôles, alors que le serveur réserve les propositions au Comptable et à l'Administrateur (`crates/kesh-api/src/lib.rs:1409`). Consultation arrive sur une erreur.

**Correctif.**

- Un champ facultatif `comptable: true` sur `NavItem`, que lit `entreesVisibles`. L'entrée **garde sa place** ; la passer dans `comptableOnly` la mettrait après *Échéancier TVA*.
- Un fichier `R/reconciliation/+page.ts`, copie de `R/supplier-invoices/import/+page.ts` : un autre rôle est renvoyé à `/bank-import`, sans message. Un `+page.ts` ne garde **que** cette page : `/reconciliation/rules`, que Consultation peut lire, reste ouverte.
- Chercher les liens internes vers `/reconciliation` montrés à Consultation. Celui des contrôles d'un exercice (`FiscalYearChecks.svelte:255`) est déjà gardé.

**Test rouge** : test de la coque, l'entrée est absente pour Consultation, présente et à sa place pour les deux autres ; test de la garde, les trois rôles.

**E2E à adapter** : `consultation-regles-profils-comptes-rapprochement.spec.ts:135-143` attend l'écran et son erreur ; il attend désormais le renvoi à `/bank-import`. Relire les E2E qui comptent les entrées du menu par rôle.

**Manuel** : `reconciliation-bancaire.tex:122` dit aujourd'hui « l'entrée du menu reste visible et la page s'ouvre, mais Kesh refuse la liste des propositions et affiche le refus à la place ». Remplacer cette dernière phrase du paragraphe, en gardant le repère `% R1240` : « Seuls le Comptable et l'Administrateur ouvrent la réconciliation~: le rôle Consultation ne voit pas l'entrée du menu, et l'adresse de la page le mène à la liste des imports. » L'écrire à cet endroit seulement.

**Hors lot** : les autres entrées sans issue pour Consultation (*Rappels*, *Documents à traiter*…) relèvent de #1883.

## § 3 — #1888 : *PayPal*, *Wise* et *Stripe* au menu de qui n'en a pas

**Défaut.** Les trois entrées paraissent toujours pour le Comptable et l'Administrateur (`R/+layout.svelte`, `comptableOnly` du groupe *Mensuel*). Sans compte, elles mènent à une page vide.

**Décision du Project Lead (2026-12-28)** : une entrée ne paraît que si la société a un compte **de ce prestataire non archivé, clos compris**. Si la lecture des comptes échoue, les trois restent.

**Correctif.**

- Un petit magasin, `F/bank-accounts/provider-menu.svelte.ts`, sur le modèle de `company-identity.svelte.ts` (compteur d'ordre, `load`, `set`, `clear`) :

  | État | Entrées |
  |---|---|
  | lecture en cours | aucune des trois |
  | lue | celles dont un compte `!archived` porte le `provider` |
  | échec | les trois |

  Pendant la lecture, les cacher évite de les montrer puis de les retirer à qui n'en a pas. `load()` repart toujours de « lecture en cours », comme `companyIdentity.load()` : aucun état d'avant ne survit à une relecture.
- `load()` appelle `listBankAccounts(false, true)` : sans les archivés, avec les clos. `entreesVisibles` (§ 1) consulte le magasin ; les règles sont `isPaypal`, `isWise`, `isStripe` (`provider.ts`).
- **À l'ouverture** : un `$effect` de la coque appelle `load()` (sous `untrack`) pour le Comptable et l'Administrateur, et son nettoyage appelle `clear()`. Il dépend d'une **clé primitive** en `$derived`, l'identifiant et le rôle réunis dans un texte, `null` pour un autre rôle. **Piège** : lire `authState.currentUser?.userId` dans l'effet ne va pas ; `login()` pose un objet neuf à chaque renouvellement de session (`auth.svelte.ts:226`), et le menu se viderait chaque fois. Un `$derived` primitif inchangé ne propage pas.
- **Au changement d'utilisateur ou de société** : la société est celle de l'utilisateur. Un autre utilisateur, même connecté depuis un autre onglet, change la clé : le nettoyage vide le magasin, puis il est relu. Le démontage de la coque passe par le même nettoyage. Le menu ne suit donc jamais les comptes d'une autre société.
- **Après un geste sur un compte** : `reload()` de `R/bank-accounts/+page.svelte:389` relit déjà tous les comptes, archivés et clos compris (`poolResult`). Quand cette lecture réussit, elle est donnée au magasin par `set`. Ce seul point couvre la création, la modification (un compte peut devenir ou cesser d'être celui d'un prestataire), l'archivage, et une réponse perdue suivie d'une relecture. **Aucun appel de plus.** `set` écarte les archivés lui-même.
- **La page derrière l'entrée** doit connaître les mêmes comptes. `ProviderReviewPage.svelte:291` lit `listBankAccounts()`, sans les clos : avec un compte seulement clos, elle dirait « aucun compte » et inviterait à en créer un. Elle lit `listBankAccounts(false, true)`. Le serveur rend déjà la revue d'un compte clos (`list_provider_balances` n'écarte que les archivés) et refuse l'import et l'acceptation (manuel, R017).
- **Le compte choisi à l'ouverture** (`:296`) est aujourd'hui le premier libellé, par ordre alphabétique. Les clos étant maintenant dans la liste, prendre dans `providerAccounts` le premier libellé qui a un compte **ouvert**, à défaut le premier : sinon la page s'ouvrirait sur un compte clos. Comparer par `accountLabelKey` : deux comptes du même libellé peuvent en différer par la casse, et le choix doit être un libellé de la liste.
- Les pages `/reconciliation/paypal`, `wise` et `stripe` restent ouvertes par leur adresse, avec leur message « aucun compte » s'il n'y en a pas de non archivé.
- Commentaires à récrire : « toujours visible pour ces rôles » (`R/+layout.svelte`, 38-11d AC-3, 40-7d, 39-11d).

**Test rouge.**

- Magasin (`provider-menu.svelte.test.ts`) : les trois états ; un compte clos compte, un archivé non ; un `load()` après une réussite repart de « lecture en cours » ; une lecture tardive ne l'emporte pas sur `set` ni sur `clear`.
- Coque (`layout-i18n.test.ts`, qui doit simuler `listBankAccounts`) : aucune entrée sans compte ; *Wise* seul avec un compte Wise clos ; les trois en cas d'échec ; aucune lecture pour Consultation. Utilisateur renouvelé (objet neuf, même identifiant, même rôle) : **pas** de seconde lecture. Autre identifiant : le magasin est vidé, puis relu.
- Page de revue, dans **`paypal-page.test.ts`**, qui a une vraie revue ; `ProviderReviewPage.test.ts` n'en a pas et fige le libellé. Le simulacre de `listBankAccounts` (`:26`) ignore ses arguments : il doit honorer le **second**, et ne rendre les comptes clos que s'il est vrai. Deux cas, rouges avant :
  - un compte clos seul : pas de `paypal-no-account`, et la revue est demandée pour son libellé ;
  - un clos et un ouvert, le libellé du clos venant **avant** l'autre par ordre alphabétique : le sélecteur offre les **deux** libellés (rouge avant) et l'ouvert est choisi. Avec `providerAccounts[0]`, ce cas doit rougir. Ce cas porte aussi un compte clos du **même libellé que l'ouvert, d'une autre casse**, placé avant lui dans la liste : ce libellé doit être choisi (une comparaison par `===` au lieu de `accountLabelKey` doit rougir).
- Page des comptes bancaires : après une création, une modification et un archivage, le magasin reçoit la liste relue.

**E2E à adapter** (`sidebar-navigation.spec.ts`). `MENSUEL` (`:502-517`) attend neuf entrées, dont les trois. La société de test n'a pas de prestataire : simuler la lecture `GET /api/v1/bank-accounts?includeClosed=true` avec trois comptes, pour que le contrôle de défilement garde ses neuf entrées. Un cas neuf, sans simulation : création d'un compte PayPal à l'écran, l'entrée paraît sans rechargement ; archivage, elle part. Les autres specs de prestataires (`paypal-*`, `wise-import`, `stripe-*`, `provider-*`) n'emploient pas l'entrée du menu (`grep nav-link-reconciliation-`) : elles ouvrent l'adresse.

**Manuel** : `comptes-prestataires.tex`.

- `:5` : « Chacun a sa page dans le menu *Mensuel*, dès que vous avez déclaré un compte chez lui. »
- `:32` (R003) : « Le *Comptable* et l'*Administrateur* voient la page d'un prestataire au menu *Mensuel* si la société a chez lui un compte non archivé, même clos. Le rôle *Consultation* ne la voit pas. »
- `:33` (R004) : « Si Kesh n'a pas pu lire les comptes bancaires, les trois pages paraissent. Ouverte par son adresse sans compte non archivé, une page le dit et mène à *Comptes bancaires*. »
- `:46` (R017) reste juste : il suppose déjà la page d'un compte clos ouverte.

Et `comptes-bancaires.tex`, où deux phrases deviennent fausses pour un compte de prestataire :

- `:262` (R075) : « Un compte clos ou archivé n'est proposé nulle part, sauf un compte clos sur la page de son prestataire (\S\ref{sec:clore-compte-bancaire}). »
- `:392` (R106), première phrase : « Le compte quitte les sélecteurs, la tuile de l'accueil et \emph{Paramètres}, même avec un solde. Seule la page de son prestataire, s'il en a un, le propose encore, pour lire sa revue. » La suite ne change pas.

## § 4 — #2205 : *Importer des relevés* pour qui ne peut que lire

**Défaut.** Consultation voit l'entrée « Importer des relevés », et n'y trouve qu'une liste à lire.

**Correctif.** Pour Consultation seulement, l'entrée s'appelle « Relevés bancaires ». Les autres rôles gardent « Importer des relevés », libellé choisi par le Project Lead. Même adresse, même `data-testid`. Deux appels à clé littérale, pas de clé construite.

Clé neuve `nav-bank-statements` : fr « Relevés bancaires », de « Kontoauszüge », it « Estratti conto », en « Bank statements ».

**Test rouge** (`layout-i18n.test.ts`) : un cas par rôle.

**Manuel** : `import-bancaire.tex:40`, ajouter : « Son entrée au menu s'appelle *Relevés bancaires*. »

## § 5 — #1882 : un champ de recherche qui ne cherche rien

**Défaut.** L'en-tête porte un champ en lecture seule ; y cliquer affiche « Recherche bientôt disponible ».

**Correctif.** Retirer le bloc « Zone recherche », `handleSearchFocus`, et les imports devenus inutiles (`Search`, `Input`, `toast`, à vérifier un par un). Le menu utilisateur reste à droite (`ml-auto`). Retirer `search-coming-soon` et `layout-search-placeholder` des quatre catalogues (lignes 201 et 202).

**Test rouge** : `layout-i18n.test.ts:75-79` vérifie le texte du champ ; il est remplacé par « aucun champ de recherche dans l'en-tête ».

**Manuel** : retirer `premiers-pas.tex:115` (« Le champ de recherche de la barre supérieure ne cherche rien. Il est en lecture seule. »).

## Critères d'acceptation

1. **AC-1 (#1881)** : sur toute page fille d'une entrée visible, son groupe est ouvert et cette seule entrée est mise en évidence, aussi pour un lecteur d'écran.
2. **AC-2 (#1881)** : plus aucun E2E du menu n'emploie `/invoices/new` comme page hors groupe.
3. **AC-3 (#2176)** : Consultation ne voit pas *Réconciliation* et en est renvoyé aux imports ; il lit toujours les règles d'affectation. L'ordre du menu ne change pas pour les autres rôles. Le manuel ne dit plus que l'entrée reste visible.
4. **AC-4 (#1888)** : *PayPal*, *Wise* et *Stripe* paraissent chacun si, et seulement si, la société a un compte non archivé de ce prestataire, clos compris ; les trois paraissent si la lecture a échoué. Un renouvellement de session ne fait pas bouger le menu, et un changement d'utilisateur ne garde rien du précédent.
5. **AC-5 (#1888)** : créer, modifier ou archiver un compte met le menu à jour sans rechargement, dès que la page a relu les comptes. Avec un compte seulement clos, l'entrée mène à sa revue, non à « aucun compte ».
6. **AC-6 (#2205)** : Consultation lit « Relevés bancaires » ; les autres rôles, « Importer des relevés ».
7. **AC-7 (#1882)** : l'en-tête n'a plus de champ de recherche, et les deux clés ont disparu des quatre catalogues.
8. **AC-8** : chaque issue a son commit et son test, vu rouge avant le correctif ; les phrases de manuel sont écrites, sans PDF commité.

## Recoupements

- **Epic 91** (menus), les epics de la TVA et du 41 ajoutent des entrées à `+layout.svelte` : au conflit, garder les entrées des deux côtés et repasser par `entreesVisibles`.
- **120-5b** : aucun fichier de production commun.

## Tâches

- [x] T1 — § 1, avec ses E2E.
- [x] T2 — § 2, puis § 3, § 4, § 5 (un commit chacun).
- [x] T3 — Catalogues : une clé neuve, deux retirées, quatre langues. Recompter `sitesTotal` de `i18n-keys.test.ts` **depuis la garde**. Relire `i18n-repli-divergent-actif.test.ts` et la garde des clés orphelines. `notice-inventory.test.ts` ne bouge pas.
- [x] T4 — Chercher les autres tests qui montent `+layout.svelte` : la lecture des comptes y devient un appel de plus à simuler. `layout-i18n.test.ts` simule `authState` sans `userId` et fige `pathname` à `/` : les cas `/invoices/42` et de changement d'utilisateur demandent des simulacres modifiables (`vi.hoisted`) et un état réactif.
- [x] T5 — Manuel : phrases des § 1 à 5, dont le **remplacement** de `reconciliation-bancaire.tex:122`. Relire avec `textes_coherents.rs`.
- [ ] T6 — Recette visuelle, sur données de démonstration : en-tête sans recherche ; menu sur une page et sur une page fille ; menu de Consultation ; menu *Mensuel* sans prestataire et avec un seul.
- [ ] T7 — Relever les captures du manuel, du README et du site qui montrent l'en-tête ou le menu : à reprendre à la release.
- [ ] T8 — Gate frontend, `cargo test -p kesh-i18n` et `textes_coherents`, puis E2E complet au dernier commit de code.

## Notes de version (à reprendre au CHANGELOG)

- Le menu met en évidence l'entrée de la page où l'on est, aussi sur la fiche d'une facture (#1881).
- *PayPal*, *Wise* et *Stripe* ne paraissent au menu que si la société a un compte chez ce prestataire ; déclarez-le d'abord dans *Comptes bancaires*. La page d'un compte clos montre sa revue (#1888).
- Le rôle Consultation ne voit plus *Réconciliation*, qu'il ne pouvait pas employer (#2176) ; *Importer des relevés* s'appelle pour lui *Relevés bancaires* (#2205).
- Le champ de recherche de la barre supérieure, qui ne cherchait rien, est retiré (#1882).

## Angles morts assumés

- § 1 : une page sans entrée mère au menu n'en met aucune en évidence.
- § 1 : une page de réglage dont l'entrée n'est pas visible au rôle, comme `/settings/invoicing` pour un Comptable, met *Paramètres* en évidence. C'est la règle : la plus proche des entrées visibles.
- § 3 : un compte créé ailleurs (autre onglet, autre utilisateur, API) ne paraît au menu qu'au prochain chargement de Kesh ou à l'ouverture de *Comptes bancaires*.
- § 3 : si la page des comptes enregistre un geste mais ne parvient pas à relire tous les comptes, le menu garde l'état d'avant jusqu'à la lecture suivante.
- § 3 : sur la page d'un compte clos, *Importer* et *Télécharger* restent actifs, et rien n'y dit que le compte est clos. Le serveur refuse, au besoin après avoir interrogé le prestataire ; rien n'est écrit.
- § 3 : ouverte par son adresse quand son entrée est cachée, la page d'un prestataire met *Réconciliation* en évidence.
- § 3 : si le seul compte d'un prestataire est archivé, sa page ne s'atteint plus que par son adresse.

## Questions au Project Lead

Aucune. #1888 est tranchée (2026-12-28).

## Dev Agent Record

### Agent Model Used

Sonnet 5.6 (mode « écrire d'abord », puis compilation et mutations sur le serveur d'exécution).

### Debug Log References

### Completion Notes List

**Vert à la tête de code `2a34bfbf9`** (2026-12-28) : `npm ci`, `npm run check` (0 erreur), `lint-i18n-ownership`, Vitest entier (697 fichiers, 12631 tests), `build`, `textes_coherents` (87) et `mcp_matrice_manuel` (2), tests de `kesh-i18n`, `kesh-db --lib le_manuel`. `sitesTotal` à 6686, confirmé par la garde.

**Rouges** relevés sur chaque commit de test, puis verts au commit du correctif. Certains rouges viennent d'un module encore absent (`provider-menu.svelte.test.ts`, `bank-accounts-page.test.ts`, garde de `/reconciliation`), et non d'une assertion. Au commit `b93840035`, un test du magasin restait rouge : sa simulation rendait un compte archivé, ce que le serveur ne fait pas (corrigé en `2a34bfbf9`).

**Mutations**, chacune rouge sur le test visé, source restaurée et arbre contrôlé vide :

| Mutation | Test rouge |
|---|---|
| compte choisi = `providerAccounts[0]` | un clos et un ouvert |
| comparaison des libellés par `===` | le même |
| magasin nourri de la liste affichée | après une création, une modification, un archivage |
| garde sur l'utilisateur retirée de `reload()` | autre utilisateur à l'arrivée |
| l'effet de la coque lit `currentUser` | renouvellement de session |

**E2E** : les specs touchées ont donné 64 verts sur `81ca71135`, avant la remédiation de la revue (`25aaefdcb`, qui touche `reload()` de la page des comptes bancaires) ; l'E2E complet reste à jouer, commun au lot.

**Restent** : T6 (captures, en une fois pour le lot), T7 (reprise des captures à la release), T8 (E2E complet).

Écarts à la fiche :
- Les tests de la coque pour #1881, #2176 et #1888 sont dans `routes/(app)/layout-menu.test.ts` (neuf), sur le vrai `authState` ; `layout-i18n.test.ts` porte #2205 et #1882.
- § 2 touche un second E2E que la fiche ne nommait pas : `reconciliation-unreject.spec.ts`, scénario 2, ouvrait la réconciliation sous Consultation.
- Les trois blocs de rendu réunis en un seul changent les comptes de `link-class.test.ts` (3 → 1, deux endroits), dans un commit à part (`refs #1881`) : entre les deux, cette garde est rouge.

Points pour la revue :
- La page PayPal exclut des destinations de retrait les comptes du plan de tous les soldes du même libellé, clos désormais compris ; la page Wise offre le lien Stripe aussi pour un compte Stripe clos.

T7, relevé partiel : les trois images de `website/img/vitrine/` sont cadrées sur le contenu (tailles lues, `plan-comptable.png` ouverte). Les captures du manuel prises en pleine fenêtre montrent le champ de recherche (vérifié sur `md-devise-verrouillee.png`) : les fichiers larges de 1280 px et plus sous `docs/manual/fr/screenshots/` sont à contrôler et à reprendre à la release.

### File List

- `frontend/src/routes/(app)/+layout.svelte`
- `frontend/src/routes/(app)/reconciliation/+page.ts` (neuf)
- `frontend/src/routes/(app)/bank-accounts/+page.svelte`
- `frontend/src/lib/shared/utils/sidebar-accordion.ts`
- `frontend/src/lib/features/bank-accounts/provider-menu.svelte.ts` (neuf)
- `frontend/src/lib/features/provider/ProviderReviewPage.svelte`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- Manuel (`docs/manual/fr/chapitres/utilisateur/`) : `premiers-pas`, `reconciliation-bancaire`, `comptes-prestataires`, `comptes-bancaires`, `import-bancaire`
- Tests : `layout-menu.test.ts`, `reconciliation-page-guard.test.ts`, `provider-menu.svelte.test.ts` (neufs) ; `layout-i18n.test.ts`, `sidebar-accordion.test.ts`, `paypal-page.test.ts`, `bank-accounts-page.test.ts`, `link-class.test.ts` ; E2E `sidebar-navigation`, `consultation-regles-profils-comptes-rapprochement`, `reconciliation-unreject`

## Change Log

| Date | Auteur | Changement |
|---|---|---|
| 2026-12-28 | Opus 5.6 | Rédaction de la 120-5, prémisses lues au code (`35b3704f0`). Six issues retenues : #2288, #903, #1881, #2176, #2205, #1882. Sortie du lot : #1888, question au Project Lead. Aucune déjà corrigée. |
| 2026-12-28 | Opus 5.6 | Validation, passe 1 (complète) sur la 120-5 : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 11 LOW. Fiche coupée en 120-5a et 120-5b. Ici : M2 (phrase du manuel à remplacer), M3 (tous les E2E « hors groupe ») et L11 (angle mort) remédiés. #1888 revient dans le lot, règle acceptée par le Project Lead le 2026-12-28 : contenu neuf, qu'aucune passe n'a encore lu. |
| 2026-12-28 | Opus 5.6 | Validation, passe 2 (complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW, tous au § 3 sauf L1 (§ 1) et L5 (tests), tous remédiés après relecture au code : M1 (la page de revue lit les comptes clos, et s'ouvre de préférence sur un compte ouvert), M2 (clé primitive, magasin vidé par le nettoyage de l'effet, règle « échec après réussite » retirée), L1 à L5 selon leurs remèdes. |
| 2026-12-28 | Opus 5.6 | Validation, passe 3 (ciblée sur la remédiation de la passe 2) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 2 LOW, nés de cette remédiation, tous traités sans comportement neuf : N1 (tests déplacés dans `paypal-page.test.ts`, simulacre qui lit le second argument), N2 (deux phrases de `comptes-bancaires.tex`), N3 (angle mort), N4 (`accountLabelKey`). |
| 2026-12-28 | Sonnet 5.6 | Validation, passe 4 (ciblée sur la remédiation de la passe 3) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, texte de fiche seulement, reportés à l'étape 0 du développement : L1 (le second cas n'est rouge avant que s'il vérifie que le sélecteur offre les deux libellés), L2 (remède facultatif retenu : compte clos homonyme d'une autre casse). Validation terminée. |
| 2026-12-28 | Sonnet 5.6 | Développement écrit (tests et correctifs, un couple de commits par issue), non compilé ni exécuté. |
| 2026-12-28 | Sonnet 5.6 | Revue de code P1 (Opus 5.6) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, corrigés en un lot sans compilation : L1 (`reload()` ne donne la liste au menu que si l'utilisateur n'a pas changé, avec son test), L2 (deux phrases à `comptes-prestataires.tex`). `sitesTotal` recompté à la main à 6686, à confirmer par la garde. |
| 2026-12-28 | Sonnet 5.6 | Revue de code P2 (ciblée) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, sans suite (texte jugé vrai). Compilation sur le serveur à `2a34bfbf9` : vert, cinq mutations rouges. |
