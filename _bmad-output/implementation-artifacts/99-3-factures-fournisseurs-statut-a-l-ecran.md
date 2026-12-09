# Story 99-3-factures-fournisseurs-statut-a-l-ecran : choisir à l'écran le statut des factures fournisseurs listées

Status: drafted

*Fiche rédigée le 2026-12-09 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Branche `story/99-3-factures-fournisseurs-statut`, partie de la tête de l'epic 99 (la clé du planning, `99-3-factures-fournisseurs-statut-a-l-ecran`, nomme la fiche ; la branche est plus courte). Fichier d'epic : `_bmad-output/planning-artifacts/epic-99-listes-et-contacts.md`. Release visée : v0.27.0 (provisoire). Issue : **#1584 (P3, `enhancement`, milestone v0.27.0)** ; accord du Project Lead du 2026-11-25, **plusieurs cases à cocher** tranché par son commentaire du même jour. Modèle de forme : `99-2-fiche-contact-deux-colonnes.md`. Aucune autre issue embarquée.*

## Story

En tant que comptable qui consulte les factures fournisseurs, je veux **choisir à l'écran, par des cases à cocher, les statuts des factures listées** (Brouillon, Validée, Payée, Annulée), pour voir d'un coup, par exemple, tout ce qui n'est pas encore payé (Brouillon et Validée) sans retoucher l'adresse à la main.

## Constat, vérifié au code

Lu le 2026-12-09 sur `story/98-4-tableau-commun` (tête `64faee492`, qui contient déjà `origin/release/2026-12-11`) pour l'écran, et sur la branche de l'epic pour le serveur.

- **Le serveur accepte déjà plusieurs statuts : aucun changement de l'API.** `GET /api/v1/supplier-invoices?status=draft,open` : `ListSupplierInvoicesQuery.status: Option<String>` (`crates/kesh-api/src/routes/supplier_invoices.rs:695`), lu par `factures_fournisseur::statuts_du_filtre` (`crates/kesh-api/src/services/factures_fournisseur.rs:117`) : valeurs de `SUPPLIER_INVOICE_STATUSES` séparées par des virgules, blancs ignorés, doublons fondus ; une valeur inconnue ou un filtre vide : `400 VALIDATION_ERROR`. Le dépôt (`crates/kesh-db/src/repositories/supplier_invoices.rs:318-367`) compose `AND si.status IN (?, …)` ; le `total` compte le filtre. Le client (`supplier-invoices.api.ts`, `buildQueryString`) envoie déjà `status` en liste jointe par des virgules, ne l'envoie pas vide. `docs/api-external.md:858` décrit déjà le filtre. **Rien à ajouter au serveur, au client ni au contrat** : version `c`, sans ⚠️.
- **L'écran n'accepte qu'un seul statut.** `supplier-invoices/+page.svelte:63` (`STATUSES`) et `:75-78` : `statusFilter` ne retient qu'**une** valeur de `?status=` (`STATUSES.find((s) => s === raw)`) ; `?status=draft,open` est donc **ignoré** (liste par défaut) alors que le serveur le servirait. C'est ce que la story corrige.
- **Aucun contrôle pour choisir.** Seuls existent : la case « Afficher les factures annulées » (`:263-272`, `data-testid="supplier-invoices-show-cancelled"`, visible **seulement sans statut imposé**) et, quand un statut est imposé par l'adresse, un bandeau (`:245-261`, `supplier-invoices-filter-banner`) avec son lien *Afficher toutes les factures* (`supplier-invoices-filter-clear`, `href="/supplier-invoices?cancelled=1"`). La case est masquée quand le bandeau est là.
- **Défaut actuel** : `WITHOUT_CANCELLED = ['draft','open','paid']` (`:61`) ; `?cancelled=1` sans statut = aucun filtre envoyé (`:197-201`).
- **Qui produit un `?status=`** : un seul lien dans le code, `features/fiscal-years/FiscalYearChecks.svelte:367` (`/supplier-invoices?status=draft`, contrôle de clôture) ; et les E2E (`supplier-invoices.spec.ts:183`). Le lien du bandeau écrit `?cancelled=1`.
- **Après la 98-4** : la liste est dans le tableau commun (`Table.Root` `:315`, `Table.SortHead`, `Pagination`, `EmptyState`, `StatusBadge`, ligne cliquable `openFromRow`) ; la hauteur des lignes suit le mode (48 px Guidé, 36 px Expert). **Cette story ne touche ni au tableau, ni au tri, ni à la pagination, ni aux lignes** ; elle ajoute un contrôle **au-dessus** du champ de recherche et en retire deux blocs.
- **Tests existants qui bougent** (inventaire par le symptôme, à refaire à l'étape 0) : `supplier-invoices-list-page.test.ts` (défaut M28 ; « la case … relit la liste sans filtre » ; `?status=draft` + bandeau, case masquée ; liste vide filtrée ; `?status=bogus` ; `?cancelled=1` + Suivant ; « retirer le filtre remet offset à 0 ») ; E2E `supplier-invoices.spec.ts:177-194` (bandeau, case) et `supplier-invoice-draft-cycle.spec.ts:568-589` (case cochée et décochée) ; `i18n-un-repli-par-cle.test.ts` (historique de clés `supplier-invoices-filter-*`) ; `i18n-keys.test.ts` (`sitesTotal`).

## Comportement voulu

1. **Un contrôle « Statut »** : un `<fieldset>` avec sa `<legend>`, quatre **cases à cocher natives** (le dépôt n'a pas de composant `checkbox` ; la case actuelle est native), dans l'ordre **Brouillon, Validée, Payée, Annulée**, libellés des statuts déjà traduits (`supplierInvoiceStatusLabel`). Il est placé **au-dessus du champ de recherche**, **hors** des branches `{#if loading}` / erreur / liste vide : il reste monté (le focus ne se perd pas, la liste se relit dessous).
2. **Par défaut** (adresse sans `status` ni `cancelled`) : Brouillon, Validée, Payée cochées, **Annulée décochée** (« tous sauf les annulées », comme aujourd'hui) ; la requête est celle d'aujourd'hui, `status: ['draft','open','paid']`.
3. **Plusieurs statuts à la fois** : la liste montre les factures dont le statut est **l'un des statuts cochés** (ou logique). Cocher ou décocher écrit l'adresse (`navigate`, comme les autres gestes : une entrée d'historique) et relit la liste ; la requête porte exactement les statuts cochés.
4. **L'adresse est la source de vérité**, lue de façon réactive comme aujourd'hui : `?status=draft,open` (valeurs de l'API, **ordre canonique** Brouillon, Validée, Payée, Annulée à l'écriture, quel que soit l'ordre des clics). Retour arrière, rechargement et lien partagé retrouvent le choix.
   - **Défaut** : la sélection `draft,open,paid` s'écrit **sans paramètre** (adresse nue). **Tout cocher** s'écrit `?status=draft,open,paid,cancelled` et la requête **n'envoie pas `status`** (toutes les factures, comme `?cancelled=1` aujourd'hui).
   - **Lecture tolérante** : valeurs inconnues écartées, doublons et blancs fondus, ordre libre ; si **aucune** valeur valable reste (`?status=bogus`, `?status=`, `?status=,`), le défaut. Jamais un `status` vide ni inconnu envoyé au serveur (il répondrait 400).
   - **Liens existants** : `?status=draft` (contrôle de clôture) = Brouillon seul coché ; `?cancelled=1` sans `status` = les quatre cochées ; `?status=…&cancelled=1` : `status` l'emporte, `cancelled` est ignoré (comme aujourd'hui). L'écran n'écrit plus jamais `cancelled`.
5. **Au moins un statut reste coché.** La **dernière** case cochée est `disabled` (aucun geste, aucune navigation) ; elle se réactive dès qu'une autre est cochée. *(Q2.)* *Motif : une sélection vide ne dit rien d'utile et le serveur refuserait un filtre vide.*
6. **Réinitialiser** : un lien (`supplier-invoices-status-reset`, « Statuts par défaut »), **visible seulement quand la sélection n'est pas le défaut**, revient au défaut (retire `status` et `cancelled`, remet `offset` à 0, **garde** `q`, `sort`, `order`, `limit`). Il remplace le lien du bandeau. *(Q1.)*
7. **Le bandeau et la case autonome disparaissent** (le contrôle les fond, point 4 de l'issue) : plus de `supplier-invoices-filter-banner`, `-filter-clear`, `-show-cancelled`. Leurs clés i18n (`supplier-invoices-filter-status`, `-filter-show-all`, `-show-cancelled`) sont **retirées des quatre catalogues**. *(Q1.)* La mention « tous exercices confondus » passe au manuel (règle écrite) : la liste n'est jamais limitée à un exercice.
8. **Message de liste vide** selon la sélection : recherche d'abord (inchangé) ; sinon défaut → « les factures annulées sont masquées » (`-empty-active`, inchangé) ; les quatre → « Aucune facture fournisseur enregistrée » (`-empty`, inchangé) ; **un seul** statut → `-empty-filtered` avec son libellé (inchangé) ; **plusieurs, hors défaut** → **nouvelle clé** `supplier-invoices-empty-filtered-several`, « Aucune facture ne correspond aux statuts choisis. » (pas de liste de libellés jointe : « ou » à traduire et à accorder dans quatre langues).
9. **Gestes** : cocher ou décocher remet `offset` à 0 et **garde** `q`, `sort`, `order`, `limit` ; Suivant et Précédent gardent la sélection ; la page au-delà du total ramène à la dernière page en gardant `status`. Une réponse périmée ne remplace pas la plus récente (`requestSeq`, déjà là).
10. **Rien d'autre ne change** : colonnes, tri par N° interne, recherche, pagination, droits, ligne cliquable, hauteur des lignes, `StatusBadge`, formulaires. L'écran des factures client n'est pas touché (sa liste a déjà son sélecteur ; son filtre « Paiement » est la 99-4).

## Critères d'acceptation

1. **Le contrôle** (Vitest + E2E) : un `fieldset` `data-testid="supplier-invoices-status-filter"` avec `legend` ; quatre `input[type=checkbox]` `supplier-invoices-status-draft|open|paid|cancelled`, dans cet ordre DOM, chacun dans un `label` portant le libellé du statut ; présent **pendant le chargement, en erreur et sur liste vide** (sonde positive : présent dans les trois états, absent d'aucun), et **le même nœud DOM avant et après un geste** (pas remonté).
2. **Défaut** : adresse nue → Brouillon, Validée, Payée cochées, Annulée non ; première requête `status: ['draft','open','paid']` (le test « défaut, jamais les annulées » de l'existant passe **sans modification**) ; le lien de réinitialisation est **absent** (sonde positive sur `?status=draft`).
3. **Plusieurs statuts** : du défaut, décocher Payée → adresse `?status=draft,open`, requête `status: ['draft','open']` ; cocher Annulée en plus → `?status=draft,open,cancelled` ; l'ordre d'écriture est canonique quel que soit l'ordre des clics (Annulée cochée avant Validée donne `draft,open,cancelled`). E2E : un jeu de quatre factures (une par statut) ; « Brouillon + Validée » ne montre que celles-là, le nombre (`supplier-invoices-count`) suit le filtre.
4. **Écritures canoniques** : la sélection du défaut s'écrit **sans** `status` ; les quatre cochées s'écrivent `status=draft,open,paid,cancelled` et la requête n'a **pas** de `status` ; E2E : la facture annulée apparaît avec les quatre, disparaît au défaut.
5. **Au moins un coché** : avec une seule case cochée elle est `disabled` (aucune navigation, aucune requête au clic forcé) ; cocher une autre la réactive ; E2E au clavier (Tab jusqu'à la case, Espace).
6. **Lecture de l'adresse** : tableau de cas, chacun avec sa requête attendue : `?status=draft` (Brouillon seul) ; `?status=draft,open` ; `?status=paid,draft,draft` (blancs et ordre libres, résultat `draft,paid`) ; `?status=open,bogus` (Validée seule) ; `?status=bogus`, `?status=`, `?status=,` (défaut) ; `?cancelled=1` (quatre, **sans** `status` envoyé) ; `?status=draft&cancelled=1` (Brouillon seul). **Aucune** requête ne porte un `status` vide ni inconnu (assertion sur tous les appels du mock). Les anciens tests `?status=bogus` et `?status=draft` passent, sauf leurs assertions sur le bandeau et la case (réécrites, voir AC7).
7. **Bandeau et case autonome retirés** : `supplier-invoices-filter-banner`, `-filter-clear`, `-show-cancelled` absents du DOM **et du code** (`grep -nF` vide sur `frontend/src`, hors historiques de tests nommés), sonde positive : le contrôle est là. Les trois clés sont absentes des quatre catalogues ; **une** clé neuve par besoin (voir T3) présente dans les quatre. Les tests qui visaient la case (`supplier-invoices-list-page.test.ts`, `supplier-invoices.spec.ts:177-194`, `supplier-invoice-draft-cycle.spec.ts:568-589`) sont **réécrits sur le contrôle**, chacun gardant son intention (case cochée relit la liste avec annulées ; adresse nue restaure le défaut).
8. **Réinitialiser** : visible quand la sélection diffère du défaut ; un clic retire `status` et `cancelled`, met `offset` à 0, **garde** `q`, `sort`, `order` (E2E : recherche et tri posés, puis réinitialisation).
9. **Adresse = vérité** (E2E) : choix `draft,open`, rechargement : mêmes cases cochées, même liste ; retour arrière après un geste : la sélection précédente revient ; un lien copié (`?status=draft,open`) ouvert dans un autre onglet donne le même résultat ; le lien du contrôle de clôture (`?status=draft`) mène à Brouillon seul coché.
10. **Gestes et pagination** : cocher remet `offset` à 0 et garde `q`, `sort`, `order` (le test « basculer la case remet offset à 0 » réécrit) ; avec 120 factures, Suivant garde la sélection ; `?status=draft&offset=500` ramène à la dernière page en gardant `status` ; deux bascules rapprochées : la réponse de la première, arrivée **après** la seconde, ne s'affiche pas (test `requestSeq` reconduit sur les cases ; mutation M5).
11. **Listes vides** : une assertion par branche du point 8 (recherche, défaut, quatre, un seul statut, plusieurs hors défaut) ; la branche « plusieurs » porte la clé neuve ; sonde positive : aucune des cinq ne rend le texte d'une autre.
12. **Accessibilité** : `fieldset` nommé par sa `legend` (`getByRole('group', { name })`) ; les quatre cases atteintes dans l'ordre par `Tab`, basculées par Espace ; le **focus reste** sur la case basculée après la navigation (`keepFocus`) ; la case `disabled` de l'AC5 est annoncée désactivée.
13. **API inchangée** : `git diff` sans fichier Rust ni `docs/api-external.md` ; le test `supplier-invoices.api.test.ts` existant (liste jointe par des virgules, jamais vide) passe sans modification ; E2E : la requête réseau du geste porte `status=draft,open` ; le serveur ne rend que ces statuts.
14. **Quatre langues** : le contrôle s'affiche en fr-CH, de-CH, it-CH, en-CH sans libellé coupé ni chevauchement à 1280 et à 768 px, en mode Guidé comme en mode Expert (captures, recette ; le contrôle ne touche pas à la hauteur des lignes). Catalogues : clés retirées et neuves **recomptées**, `sitesTotal` recompté à l'étape 0 puis après (T3).
15. **Manuel** : § T5.

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- [ ] **T0. Reprise.** **Se rebaser sur la 98-4 fusionnée** (cette fiche est bâtie sur l'état de `story/98-4-tableau-commun` à `64faee492`, en clôture : `+page.svelte` y change encore peut-être ; relire la page et refaire l'inventaire des tests de § *Constat* avant tout code). Les numéros de ligne de la fiche sont ceux de `64faee492`. Reconfirmer à l'agent du contributeur (Epics 81 à 88) qu'il ne touche pas la **liste** des factures fournisseurs (kickoff de l'epic 99). Relire `99-2` (sa clôture : catalogues, `sitesTotal`).
- [ ] **T1. Tests rouges.** (a) Vitest `supplier-invoice-status-filter.test.ts` (neuf), sur les **fonctions pures** de T2 : lecture (tableau de l'AC6), écriture canonique (AC3, AC4), bascule, défaut, « dernier coché ». (b) Vitest de page : étendre `supplier-invoices-list-page.test.ts` (AC1, 2, 5, 7, 8, 10, 11, 12), réécrire les tests de la case (AC7). (c) E2E `frontend/tests/e2e/supplier-invoices-statut.spec.ts` (neuf) : AC3 à 5, 8, 9, 12, 13 ; sélecteurs par `data-testid` ou rôle, jamais un libellé traduit (garde KF-043) ; écran fixé par `setViewportSize`. **Sonde positive** avant toute assertion d'absence (le contrôle, puis la ligne attendue). Réécrire `supplier-invoices.spec.ts:177-194` et `supplier-invoice-draft-cycle.spec.ts:568-589`.
- [ ] **T2. Correctif.**
  - `frontend/src/lib/features/supplier-invoices/supplier-invoice-status-filter.ts` (neuf, **fonctions pures**, JSDoc) : `parseStatusFilter(statusParam, cancelledParam): SupplierInvoiceStatus[]` ; `statusFilterParam(selection): string | null` (`null` pour le défaut) ; `toggleStatus(selection, status)` ; `isDefaultSelection`, `isEverySelection`. Les valeurs et l'ordre canonique viennent de `STATUSES` (déplacé ici, **une seule définition**).
  - `routes/(app)/supplier-invoices/+page.svelte` : `statusFilter` (une valeur) devient `selected` (liste) ; contrôle `fieldset` ; lien de réinitialisation ; retrait du bandeau et de la case ; branches de la liste vide (point 8) ; `load` reçoit la liste (défaut : `WITHOUT_CANCELLED`, les quatre : rien) ; commentaire d'en-tête réécrit (les paragraphes v017-4b et v0172-correctifs décrivent la case et le bandeau).
  - **Pas de composant `checkbox` partagé** (hors périmètre : une case native suffit).
  - **Deux modules de production** : `routes/(app)/supplier-invoices` et `features/supplier-invoices` ; plus les catalogues i18n (quatre) : **trois**, sous la borne de cinq. Aucun fichier Rust.
- [ ] **T3. i18n.** Quatre catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), chacun dans son bloc : **neuves** `supplier-invoices-status-filter-legend` (« Statut »), `supplier-invoices-status-reset` (« Statuts par défaut »), `supplier-invoices-empty-filtered-several` ; **retirées** `supplier-invoices-show-cancelled`, `supplier-invoices-filter-status`, `supplier-invoices-filter-show-all`. Les replis `i18nMsg` du code en français. Recompter `sitesTotal` (`i18n-keys.test.ts`) **depuis la source**, après la fusion de la 98-4 et de la 99-2 ; `lint-i18n-ownership` ; relire `i18n-un-repli-par-cle.test.ts` (son historique nomme `-filter-status` et `-filter-show-all` : le décompte par clé se recompte, l'historique ne se réécrit pas, une annotation datée suffit). Libellés allemands et italiens relus à la longueur (colonne de contrôle sur une ligne, retour à la ligne permis : `flex-wrap`).
- [ ] **T4. Propagation** (grep de la valeur, code, tests, E2E, catalogues, manuels, `docs/`) : `supplier-invoices-show-cancelled`, `supplier-invoices-filter-banner`, `supplier-invoices-filter-clear`, `supplier-invoices-filter-status`, `supplier-invoices-filter-show-all`, `cancelled=1`, `status=draft`, `Afficher les factures annulées`, `Afficher toutes les factures` ; `FiscalYearChecks.svelte:367` (le lien reste valable) ; `docs/` et `website/` (aucune page n'est censée citer la case : le prouver par grep).
- [ ] **T5. Manuel** (`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, § *Annuler une facture fournisseur*, paragraphes *Les factures annulées dans la liste* et *Une liste paginée et filtrée*, `:605-625`), règles écrites, numéros **R500 à R506** (libres sur toutes les branches au 2026-12-09, `git grep` sur `story/`, `epic/`, `release/` ; plus haut connu R497 ; la 99-4 prendra la suite, à vérifier à l'étape 0) :
  - **R500.** « Au-dessus de la liste, le contrôle \emph{Statut} offre quatre cases~: \emph{Brouillon}, \emph{Validée}, \emph{Payée}, \emph{Annulée}. À l'ouverture, les trois premières sont cochées~: les factures annulées sont masquées. »
  - **R501.** « Cochez plusieurs cases pour voir les factures de \textbf{l'un ou l'autre} de ces statuts~: \emph{Brouillon} et \emph{Validée} montrent tout ce qui n'est pas encore payé (sans les annulées). Cocher \emph{Annulée} les fait revenir. »
  - **R502.** « Une case au moins reste cochée~: la dernière case cochée est grisée tant qu'une autre n'est pas cochée. »
  - **R503.** « Le choix se garde dans l'adresse de la page~: le retour arrière du navigateur et le rechargement le retrouvent, et le lien se partage (\texttt{/supplier-invoices?status=draft,open}). Les anciens liens (\texttt{?status=draft}, \texttt{?cancelled=1}) fonctionnent toujours. »
  - **R504.** « Un lien \emph{Statuts par défaut} apparaît dès que le choix n'est pas celui d'ouverture~; il y revient et garde la recherche et le tri. Cocher ou décocher ramène à la première page. »
  - **R505.** « La liste n'est jamais limitée à un exercice~: elle montre les factures de tous les exercices (les brouillons, notamment, que le contrôle de clôture signale). »
  - **R506.** « Masquer n'est pas supprimer~: les factures annulées gardent leur achat et sa contre-passation au journal, que la case \emph{Annulée} soit cochée ou non~; une liste vide dit si ce sont les statuts choisis qui ne donnent rien. » (reprend la phrase actuelle, sans « Depuis la version~0.17.0 » : le corps décrit la dernière version.)
  - Reprendre la **capture** de la liste si elle existe au manuel (`\keshscreenshot`, grep à l'étape 0 ; sinon aucune). FR seulement. Aucun PDF commité ; PDF **aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) dans les passes de revue.
- [ ] **T6. Mutations** (chacune nommée, rougit au moins un test nommé) : **M1** `STATUSES.find` rétabli (un seul statut lu : `?status=draft,open` ignoré) ; **M2** l'écriture dans l'ordre des clics au lieu de l'ordre canonique ; **M3** la sélection du défaut écrite dans l'adresse (`?status=draft,open,paid`) ; **M4** les quatre cochées envoient `status` ou, inversement, le défaut n'envoie rien ; **M5** `requestSeq` retiré (réponse périmée affichée) ; **M6** la dernière case non désactivée ; **M7** `cancelled=1` ignoré en lecture ; **M8** un `status` inconnu envoyé tel quel au serveur ; **M9** `offset` non remis à 0 au geste ; **M10** le contrôle placé dans la branche `{:else}` de la liste (remonté, focus perdu) ; **M11** `q` ou `sort` perdus par la réinitialisation ; **M12** la branche « plusieurs statuts » de la liste vide retombe sur le message du défaut. Les équivalentes se déclarent.
- [ ] **T7. Recette visuelle** (thème clair, base de démonstration, **données inventées**, captures hors dépôt dans `kesh-gate-logs/s99-3/`, jointes au Dev Agent Record et au prompt de la revue de code). **Avant et après, en fr-CH et en de-CH, puis it-CH et en-CH (après seulement)** : (1) adresse nue : défaut (trois cases cochées) ; (2) Brouillon + Validée cochées, avec le lien *Statuts par défaut* ; (3) Annulée seule cochée, case désactivée ; (4) les quatre cochées, une annulée dans la liste ; (5) liste vide pour plusieurs statuts, pour un seul statut, pour le défaut ; (6) 768 px d'écran ; (7) mode Guidé et mode Expert (hauteur des lignes inchangée, 98-4) ; (8) `?status=draft` depuis le contrôle de clôture.
- [ ] **T8. Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` par `scripts/mem-guard.sh` ; pas de modification Rust, mais `cargo test -p kesh-api --test textes_coherents` (manuel modifié) et `cargo test -p kesh-i18n` (catalogues) à l'orchestrateur ; E2E : spécifications de T1, `supplier-invoices*.spec.ts`, `supplier-invoice-draft-cycle.spec.ts`, `fiscal-year*` (lien de clôture) puis, au dernier commit de code, la suite complète ; gate complet sur le serveur d'exécution.
- [ ] **T9. Validation** puis revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (v0.27.0)

> **Factures fournisseurs** ([#1584](https://github.com/guycorbaz/kesh/issues/1584)) : la liste se filtre désormais à l'écran, par des cases à cocher (Brouillon, Validée, Payée, Annulée), et plusieurs statuts peuvent être cochés ensemble, par exemple Brouillon et Validée pour voir tout ce qui n'est pas encore payé. Le choix se garde dans l'adresse de la page ; les anciens liens continuent de fonctionner. La case « Afficher les factures annulées » et le bandeau du filtre sont remplacés par ce contrôle.

*Aucune migration ; aucun changement de l'API.*

## Recoupements

- **98-4 (tableau commun)** : même fichier (`supplier-invoices/+page.svelte`) ; la 99-3 vient **après son entrée** (T0). Le tableau, le tri, `openFromRow`, la pagination ne sont pas touchés ; les inventaires `tableaux-inventory.test.ts` et `gabarit-inventory.test.ts` doivent rester verts sans modification (à prouver au gate).
- **99-4 (filtre « Paiement » des factures client)** : autre page, autre fichier ; mêmes catalogues et même compteur `sitesTotal` (recompté après chaque fusion) ; fichiers de manuel distincts (`facturation.tex` pour la 99-4). Les numéros `% R` : la 99-4 ne prend pas R500 à R506 (à lui dire).
- **99-1 et 99-2** : aucun fichier commun.
- **Epic 94 (94-3b)** : `supplier-invoices` (aides) selon le kickoff de l'epic 99 ; **relire à l'étape 0** si la 94-3b est entrée dans `main` ; le second arrivé résout. `supplier-invoice-helpers.ts` est appelé, non modifié.
- **Epic 91** : le menu mène à la liste ; aucun fichier commun attendu.
- **Epics 81 à 88 (TVA, contributeur)** : réponse de l'agent du contributeur du 2026-12-08 : détail et création des factures fournisseurs, **pas leur liste** ; à reconfirmer à l'étape 0 (PR annoncée pour le 10 ou 11 décembre). Catalogues et manuels communs : un bloc chacun.
- **`FiscalYearChecks.svelte`** (contrôle de clôture) : son lien `?status=draft` reste valable et est testé (AC9).

## Angles morts assumés

- **Deux clics très rapprochés** : le second geste calcule la sélection depuis l'adresse **courante** ; si la navigation du premier n'a pas encore abouti, le second peut ne pas voir le premier. Cas rare, sans effet sur les comptes ni les données (l'écran se corrige au clic suivant) : écrit, non codé.
- **Le choix ne se mémorise pas d'une visite à l'autre** : seule l'adresse le garde (décision de l'issue : « par l'adresse »). Une préférence par utilisateur serait une autre demande.
- **Statut futur** : un cinquième statut ajouté au serveur n'aurait pas de case ; la liste « tous » (quatre cochées, aucun `status` envoyé) le montrerait quand même. Le test d'inventaire de `SUPPLIER_INVOICE_STATUSES` n'est pas dans le périmètre.
- **Fiche des Articles et autres listes** : aucune autre liste n'est modifiée.

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/supplier-invoices/+page.svelte` ; `frontend/src/lib/features/supplier-invoices/supplier-invoice-status-filter.ts` (neuf) ; catalogues `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` ; manuel `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`. Tests : `supplier-invoice-status-filter.test.ts` (neuf), `supplier-invoices-list-page.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` (compteur), `i18n-un-repli-par-cle.test.ts` (relevé), E2E `supplier-invoices-statut.spec.ts` (neuf), `supplier-invoices.spec.ts`, `supplier-invoice-draft-cycle.spec.ts`. **Aucun fichier Rust, aucune migration, aucun `docs/api-external.md`.**

## Questions pour Guy

- **Q1. Bandeau et case autonome.** Le contrôle les rend inutiles : il montre à tout moment ce qui est listé. La fiche les **retire** et ajoute un lien *Statuts par défaut*, visible hors défaut, qui remplace le lien *Afficher toutes les factures* du bandeau. L'issue ne parle pas du bandeau (point 4 : « la case se fond dans ce contrôle »). *Recommandation : les retirer, avec le lien de réinitialisation.* Si Guy préfère garder le bandeau, un texte de plus par langue à traduire, et deux états à tester.
- **Q2. Aucune case cochée.** Que faire du clic sur la dernière case cochée ? *Recommandation : l'interdire (case grisée tant qu'une autre n'est pas cochée).* Les alternatives (une sélection vide = liste vide, ou = défaut) surprennent : la première ne montre rien sans le dire, la seconde recoche des cases que l'utilisateur vient de décocher.

## Dev Notes

- **Dépendance : 98-4.** Cette fiche est bâtie sur la lecture de `story/98-4-tableau-commun` à `64faee492` (la 98-4 est en clôture). **L'étape 0 du développement reprend la 98-4 fusionnée** (T0) : relire `+page.svelte`, refaire l'inventaire des tests, recompter `sitesTotal` ; ne pas se fier aux numéros de ligne de cette fiche.
- **Motif repris** : `?status=`, `?offset=`, `?q=`, `?sort=` et `navigate()` sont déjà le motif de la page (« l'adresse est la source de vérité », `page.url` en `$derived`) ; la story généralise `statusFilter` d'une valeur à une liste, elle n'introduit pas d'état local. Le contrôle **navigue**, il ne pose pas d'état.
- **Fonctions pures d'abord** (`supplier-invoice-status-filter.ts`) : lecture, écriture, bascule se testent sans DOM ; la page les appelle. `STATUSES` n'a qu'une définition (dans ce fichier).
- **Pas de nouveau composant** : cases natives, comme la case actuelle ; un `checkbox` partagé n'est pas dans le périmètre (aucune autre page n'en a besoin ici).
- **Pas de `$effect` neuf** : la lecture réactive existante relit la liste.
- **API** : voir § *Constat* ; ne rien ajouter côté Rust, ni dans le client (la liste jointe par des virgules y est déjà).
- **Données de démonstration** : inventées seulement (fournisseurs fictifs) pour les captures.
- **Règles du dépôt** : une issue (#1584), P3, `enhancement` ; aucune autre embarquée ; CHANGELOG non écrit dans la story ; aucun PDF commité ; aucun chemin de la station dans un fichier versionné.

### Project Structure Notes

- `routes/(app)/supplier-invoices/` : page et `supplier-invoices-list-page.test.ts` ; `features/supplier-invoices/` : aides et tests voisins ; E2E dans `frontend/tests/e2e/`.

### References

- Issue #1584 et son commentaire du 2026-11-25 ; `_bmad-output/planning-artifacts/epic-99-listes-et-contacts.md` ; fiches `99-1` et `99-2` (forme) ; `crates/kesh-api/src/services/factures_fournisseur.rs:117` ; `docs/api-external.md:858` ; `CLAUDE.md` (Recette visuelle, Inventorier les sites NON RÉSOLUS, Les cas rares s'écrivent, Toute règle visible s'écrit au manuel).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Notes de version (rappel)

Inchangées : voir la section *Notes de version (v0.27.0)* plus haut.

## Change Log

- 2026-12-09 — Fiche rédigée (Sonnet 5.5, `bmad-create-story`) ; `Status: drafted` ; prémisses prouvées au code (serveur : `supplier_invoices.rs:695`, `factures_fournisseur.rs:117` ; écran sur la 98-4 à `64faee492` : `+page.svelte:63`, `:75-78`, `:245-272`) ; **aucun changement de l'API** (le serveur accepte déjà plusieurs statuts) ; 15 critères, 7 règles de manuel (R500 à R506), 12 mutations ; deux questions pour Guy, recommandations écrites ; validation P1 à lancer (`99-3-validation-prompt-p1.md`, Opus).
