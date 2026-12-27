# Story 119-3 : échéancier, contacts, articles, avoirs et envois MCP (lot de 8 bugs simples)

Status: review

*Fiche rédigée le 2026-12-27 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `51c57eb72` (branche `epic/119-bugs-simples`, code identique à `main` `d739ad788`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-119-bugs-simples.md`, § *119-3*. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.30.0 (provisoire). Frontend seulement : ni Rust, ni migration, ni changement d'API, ni code de TVA.*

## Story

En tant qu'utilisateur qui suit ses factures, ses articles et ses avoirs,
je veux que l'écran montre la bonne liste et le bon prix, et garde ce que j'ai saisi,
afin de ne pas agir sur la mauvaise ligne ni croire qu'une donnée manque.

## Comment lire cette fiche

- **Une section par issue, indépendante**, sauf § 1 et § 2, § 7 et § 8, qui touchent les mêmes lignes : dans cet ordre.
- **Un commit par issue** (deux pour #963, § 2 et § 7) (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.

Chemins : `R` = `frontend/src/routes/(app)` ; `E` = `R/invoices/due-dates/+page.svelte` ; `F` = `frontend/src/lib/features`.

| § | Issue | Prio | Fichier de production |
|---|---|---|---|
| 1 | #1007 | P3 | `E` |
| 2 | #963 | P4 | `E` |
| 3 | #2137 | P3 | `E`, `R/invoices/+page.svelte`, quatre catalogues |
| 4 | #1988 | P3 | `E`, `R/contacts/+page.svelte`, `R/products/+page.svelte` |
| 5 | #2228, #2226 | P3 | `F/products/product-helpers.ts`, `lib/components/invoices/ProductPicker.svelte` |
| 6 | #2136 | P3 | `R/credit-notes/+page.svelte`, quatre catalogues |
| 7 | #963 (suite) | P4 | `F/mcp-sends/McpSendDetail.svelte` |
| 8 | #962 | P4 | `F/mcp-sends/McpSendDetail.svelte` |

## § 1 — #1007 : la fin d'un règlement ferme le dialogue d'une autre facture

**Défaut.** `handleSettleConfirm` (`E:346-391`) retient la ligne envoyée (`cible`), mais ses trois fins (succès, issue inconnue, conflit) posent `markOpen = false; markTarget = null` sans regarder quelle ligne est ouverte. On ferme A par Échap pendant l'envoi, on ouvre B : la réponse de A ferme B, sa saisie est perdue.

**Voulu.** La réponse de A ne ferme que le dialogue de A.

**Correctif.** Une fonction `fermerSi(cible)` : elle ferme seulement si `markTarget?.id === cible.id`. Les trois fins l'appellent. Comparer l'**identifiant**, non l'objet : la liste est relue. Le reste ne change pas (notification, avis d'issue inconnue, relecture). `markSubmitting` reste commun : *Régler* de B attend la fin de A, ce qui empêche deux envois croisés.

**Test rouge** (`due-dates-page.test.ts`) : promesse retenue pour A, dialogue fermé, B ouvert avec un montant saisi, réponse de A. Attendu : B ouvert, montant intact. Un cas par fin (succès, réseau coupé, `409 OPTIMISTIC_LOCK_CONFLICT`). Témoin : A resté ouvert se ferme.

**Manuel** : rien, le comportement attendu est celui que l'on suppose.

## § 2 — #963, premier point : l'erreur de A s'écrit dans le dialogue de B

**Défaut.** Même fonction, dernière branche (`E:384-387`) : `markError = err.message` sans contrôle.

**Correctif.** `markError` ne se pose que si `markTarget?.id === cible.id`. Le `notifyError` reste toujours : l'erreur n'est jamais muette.

**Test rouge** : même montage, réponse 400 pour A : aucun texte d'erreur dans B, notification présente.

## § 3 — #2137 : un filtre de contact illisible montre les factures de tous

**Défaut.** `E:174-180` : si `getContact` échoue, `contactFilter = null`. La liste, l'export CSV et les totaux portent alors sur **tous** les clients, et `syncUrl` efface `contactId` de l'adresse. **Même défaut** à la liste des factures, `R/invoices/+page.svelte:131-137` : même correctif, même commit.

**Voulu.** Le filtre demandé reste appliqué, et l'écran le dit.

**Correctif.** L'identifiant suffit au serveur ; seul le nom manque.

- Un état `contactIdSansNom: number | null`, posé dans le `catch`.
- Un `$derived` `contactIdFiltre = contactFilter?.id ?? contactIdSansNom`, employé **partout où `contactFilter?.id` sort de l'écran** : `syncUrl` (deux branches dans la liste des factures, `:166` et `:187`), la lecture, l'export CSV (`E:399`), la dépendance de l'`$effect` de lecture.
- Un `Notice` d'avertissement : « Le contact du filtre n'a pas pu être lu. La liste reste limitée à ses factures. », avec le bouton *Voir tous les contacts* qui vide le filtre et remet `offset` à 0.
- Choisir un contact, ou *Réinitialiser* dans la liste des factures (`:495-500`, condition d'affichage comprise), vide aussi `contactIdSansNom`.

**Test rouge** (les deux pages) : `?contactId=7`, `getContact` rejeté. Attendu : lecture appelée avec `contactId: 7`, avis visible, adresse gardée ; *Voir tous les contacts* relit sans filtre. Dans l'échéancier : l'export reçoit `contactId: 7`.

**Manuel** (`facturation.tex`, règles de la liste et de l'échéancier) : « Si le contact d'un filtre ne peut pas être lu, la liste reste limitée à ses factures et un avis le dit. »

## § 4 — #1988 : la dernière page vidée affiche « aucun »

**Défaut.** Régler la dernière facture d'une dernière page (filtre *Impayées*), ou archiver la dernière ligne d'une page de contacts ou d'articles, laisse `offset` au-delà du total : l'écran dit « Aucune facture à afficher » alors qu'il en reste. `E` `load()`, `R/contacts/+page.svelte:341-345`, `R/products/+page.svelte:316-322`.

**Correctif.** Le motif de `R/invoices/+page.svelte:249-272`, repris tel quel dans les trois `load` : si la page est vide, `total > 0` et la dernière page est avant `offset`, poser `offset` sur elle, sortir sans écrire la liste et **laisser `loading` à vrai** (`replie`) ; l'`$effect` relit.

**Point délicat, l'échéancier.** `load()` y rend un booléen que lit `rereadAfterSettle` (`:138-143`).

- Le repli rend `false` : l'état bloquant tient encore, ce qui est juste, la liste n'étant pas relue.
- La relecture du repli le lève (`load`, bloc « Story 34-5 »).
- `settleRereading` ne retombe pas pendant le repli : même garde `!replie` que `loading`.

**Test rouge** : par page, première réponse `{ items: [], total: 20 }` à `offset` 20, seconde pleine. Attendu : second appel à `offset` 0, lignes affichées, jamais le texte « aucun ». Échéancier : après un règlement d'issue inconnue sur la dernière ligne, l'avis finit en « vérifiez », non en « n'a pas pu être relue ». **Fichier neuf pour les contacts** (`contacts-page-last-page.test.ts`) : `contacts-page.test.ts` est changé par la TVA et l'Epic 72.

**Manuel** : rien.

## § 5 — #2228 et #2226 : un prix de 0.1250 s'affiche 0.13

Deux commits.

**Défaut.** Un prix a jusqu'à quatre décimales. La liste des articles (`R/products/+page.svelte:855`, `formatPrice`) et le sélecteur d'article d'une facture (`ProductPicker.svelte:118`, `formatInvoiceTotal`) l'arrondissent au centime. La ligne de facture, elle, reçoit le prix exact.

**Voulu.** Au centime, ou à quatre décimales si le prix porte une fraction de centime : la règle de `formatExactAmount`.

**Correctif.**

- **#2228 : dans `formatPrice` (`product-helpers.ts:30`), non dans la page.** L'Epic 70 a déjà ce correctif : `formatAmountOr(d, d ?? '', (r) => (hasSubCentime(r) ? 4 : 2))`. **Reprendre ses lignes à l'identique**, commentaire et import compris (`git diff origin/main...origin/epic/70-factures-recurrentes -- frontend/src/lib/features/products/product-helpers.ts`) : la fusion se fait alors sans conflit. La ligne `:855` n'est pas touchée : la consigne du fichier d'epic (« garder `formatExactAmount` dans son `<Amount>` ») tombe.
- **#2226** : `formatExactAmount` à la place de `formatInvoiceTotal`. L'Epic 70 ne change pas cette ligne, mais ajoute dessous.

**Test rouge** : `formatPrice('0.1250')` rend `0.1250`, `'1500.0000'` rend `1’500.00` (`product-helpers.test.ts`, lignes de l'Epic 70) ; dans `ProductPicker.test.ts`, un article à `0.1250` se lit « 0.1250 CHF ».

**Manuel** (`carnet-d-adresses.tex`, *Prix unitaire*) : « Un prix qui porte une fraction de centime s'affiche avec ses quatre décimales. »

## § 6 — #2136 : la liste des avoirs s'arrête à cent

**Défaut.** `R/credit-notes/+page.svelte:32` : `listCreditNotes({ limit: 100 })`, `res.total` ignoré. Le 101ᵉ avoir n'existe pas à l'écran, et rien ne le dit.

**Correctif.** Le composant `Pagination` (`lib/components/ui/pagination`), pages de **50** (charte d'interface). Le serveur rend déjà `total` et accepte `offset`.

- `load(off = 0)` : `onMount` lit la première page, *Réessayer* relit la page demandée en dernier. Un jeton de séquence : deux clics rapides se croisent désormais. Récrire le commentaire « Pas de jeton ».
- La pagination **reste montée pendant la lecture** : « Chargement… » seulement si la liste est vide (`loading && items.length === 0`), sans quoi le focus se perd (défaut de #2229).
- Clés `credit-notes-count-one` et `credit-notes-count-other`, quatre catalogues.

Pas de repli de page : un avoir ne se supprime pas.

**Test rouge** (fichier neuf `credit-notes-pagination.test.ts`) : total 120, *Suivant* appelle `{ limit: 50, offset: 50 }` ; une réponse en retard n'écrase pas la plus récente. **À adapter** : `credit-notes-page-load-error.test.ts:73,:82` et `credit-notes-list-page.test.ts:85`, qui attendent `limit: 100`.

**Manuel** (`facturation.tex`, avoirs) : « La liste des avoirs se parcourt par pages de cinquante, les plus récents d'abord. »

## § 7 — #963, second point : *Recharger* efface le texte non repris

**Défaut.** `F/mcp-sends/McpSendDetail.svelte`, `charger()` : `texteNonRepris = null` dès la première ligne. Après un 409, le texte modifié est montré « non repris » ; un second *Recharger*, réussi ou en échec, l'efface.

**Correctif.** Ne plus l'effacer dans `charger`. Il change en deux cas seulement : une décision réussie le vide (déjà fait), et un nouveau texte non repris le remplace.

**Test rouge** (`McpSendDetail.test.ts`) : texte montré ; une seconde décision, refusée elle aussi, fait reparaître *Recharger* (le bouton n'existe qu'après un refus qui le permet) ; *Recharger* réussi, puis de même en échec : le texte est toujours là. Les tests existants (`:224-291`) restent verts, dont « sans texte modifié, *Recharger* ne signale rien ».

## § 8 — #962 : un envoi disparu emporte le texte modifié

**Défaut.** *Recharger* répond 404 (envoi purgé ou décidé puis effacé) : `detail = null`, l'écran dit « Envoi introuvable. », et le texte modifié disparaît : le bloc qui le montrerait est à l'intérieur de `{:else if detail}`.

**Correctif.** Dans le `catch` du 404, `if (saisie !== null) texteNonRepris = saisie`. Sortir le bloc `mcp-send-edit-not-kept` de `{:else if detail}`, sous l'erreur comme sous le détail, en **un seul exemplaire**. Déplacement visible : quand l'envoi est encore là, le bloc passe de dessus les boutons d'action à dessous. Le texte reste rendu en texte brut (`{texteNonRepris}` dans `<pre>`) : jamais `{@html}`.

**Test rouge** : texte modifié, *Recharger* en 404 : « Envoi introuvable. » **et** le texte. Témoin : sans modification, aucun bloc.

**Manuel** (`l-agent-ia-et-le-serveur-mcp.tex`, pour § 7 et § 8) : « Si l'envoi a changé ou disparu pendant que vous modifiiez son texte, votre version reste affichée pour que vous puissiez la copier ; elle s'efface quand vous quittez la page ou décidez l'envoi. »

## Recoupements

| Branche | Fichier commun | Suite |
|---|---|---|
| **Epic 115** (contributeur, en cours) | `InvoiceForm.svelte`, page d'une facture, routes facture et PDF, `matching.rs` | **aucun de ces fichiers n'est touché ici.** `ProductPicker` est appelé par `InvoiceForm` : son interface ne change pas. **Le second arrivé adapte** ; recontrôler à la clôture, sa branche n'étant pas encore publiée |
| Epic 70 | `product-helpers.ts`, `ProductPicker.svelte`, `R/products/+page.svelte` | § 5 : mêmes lignes à l'identique ; § 4 : `loadProducts`, bloc distinct |
| 118-3, Epic 72 | `R/contacts/+page.svelte` | lecture de la liste ici, création là-bas |
| TVA, Epics 72, 80, 118 | `facturation.tex`, catalogues | chacun son bloc |

## Tâches

- [x] 0. Rejouer les prémisses et les lignes citées ; contrôler la branche de l'Epic 115 si elle est publiée.
- [x] 1 à 8. Une par section : test rouge, correctif, manuel, commit.
- [x] 9. Greper chaque symptôme : autre `contactFilter = null` dans un `catch`, autre liste paginée sans repli, autre `limit: 100` sans `total`. Un site neuf hors des fichiers ci-dessus se relève, il ne s'ajoute pas.
- [x] 10. Compteurs i18n (`i18n-keys.test.ts`, `notice-inventory.test.ts`) recomptés depuis la source.
- [x] 11. Recette visuelle, base de démonstration, captures hors du dépôt : avis du filtre sur les deux pages, prix à quatre décimales (liste et sélecteur), pagination des avoirs (première, dernière page), texte non repris sous « Envoi introuvable. ».
- [ ] 12. Gate frontend et E2E complets à la clôture ; `textes_coherents` lancé, non modifié.

## Notes de version (à reprendre au CHANGELOG)

- Échéancier : la réponse d'un règlement ne ferme plus le dialogue d'une autre facture.
- Factures et échéancier : un filtre dont le contact ne peut pas être lu reste appliqué, au lieu de montrer tous les clients.
- Échéancier, contacts, articles : la liste revient à la dernière page quand la page affichée se vide.
- Articles : un prix à fraction de centime s'affiche avec ses quatre décimales.
- Avoirs : la liste se parcourt en entier, par pages de cinquante.
- Envois du serveur MCP : un texte modifié reste affiché si l'envoi a changé ou disparu.

## Angles morts assumés

- § 3 : un `contactId` qui n'est pas un nombre est ignoré, comme avant. Un contact inexistant donne une liste vide, sous l'avis.
- § 3 : si le contact ne se lit qu'un instant plus tard, l'avis reste jusqu'au rechargement de la page ou au choix d'un contact.
- § 6 : la page n'est pas dans l'adresse : revenir d'un avoir ramène à la première page.
- § 1 : B, ouvert avant la relecture, part avec la version qu'il avait ; si elle a changé, le serveur refuse et la liste est relue.

- § 1 : l'avis « à vérifier » de A, paru derrière le dialogue de B, s'efface si B est ensuite réglé, comme après tout règlement réussi. Le garder demanderait un geste pour le fermer. La liste, relue, montre l'état de A, et le serveur refuse de régler une facture soldée. Depuis la revue P1 (L1), A se notifie en plus ; la notification se ferme au prochain clic sur un bouton, *Régler* de B compris : elle n'est là que pour être vue.
- § 1 : si B a été refermée pendant l'envoi de A, A paraît deux fois, en avis et en notification (revue P2, N1).
- § 1 : après un retour arrière du navigateur pendant l'envoi, la notification peut reprendre le texte d'un avis antérieur, qui nomme une autre facture (N2).
- § 1 : si la relecture est supplantée ou se replie, la notification garde « n'a pas pu être relue » ou « en cours » alors que l'avis de la page se corrige (N3).
- § 1 : si la relecture d'après un conflit ou une issue inconnue de A échoue, les boutons *Régler* disparaissent avec la liste, mais B, déjà ouverte, se valide encore. Le serveur contrôle la version : sans effet sur les comptes (revue P1, L2).
- § 3 : un contact choisi pendant la lecture de celui de l'adresse est encore remplacé par ce dernier si la lecture **réussit** ensuite (antérieur à la story ; la liste et le champ restent d'accord). De même, *Réinitialiser* pendant cette lecture n'empêche pas son échec de reposer le filtre ; l'avis le dit et permet de le retirer (N5).
- § 3 : « Voir tous les contacts » rend le focus au champ Contact, qui déplie alors sa liste, comme à tout focus (N6).
- Italien, hors périmètre : la tournure « non ha potuto essere… » subsiste dans d'autres clés d'`it-CH`, dont les avis `due-dates-settle-*-reread-failed` (N7).

## Questions au Project Lead

Aucune.

## Change Log

- 2026-12-27 : fiche rédigée. Écarts avec le fichier d'epic : #2137 garde le filtre par son identifiant et couvre aussi la liste des factures ; #2228 se corrige dans `formatPrice`, à l'identique de l'Epic 70, non à la ligne `:855`.
- 2026-12-27 : validation P1 (Sonnet), 0/0/0/3 : textes corrigés (§ 6, § 7), un angle mort écrit (§ 1). **Validation terminée.**
- 2026-12-27 : revue de code P1 (Sonnet), 0/0/0/9 ; les neuf LOW traités en un lot. L1 : l'avis de A se notifie quand une autre facture est ouverte. L3 : pas d'avis si un contact a été choisi pendant la lecture. L4, L9 : textes. L7 : le focus revient au champ Contact. L8 : assertion ajoutée. L2 : angle mort écrit. L5 : captures « avant » reprises. L6 : déplacement déclaré au § 8, avec capture. Rouge : 6 échecs sur 140 dans les deux fichiers de page avant correctif (L1, L3, L7, sur les deux pages pour les deux derniers). Contrôles après correctif : Vitest des dossiers factures, contacts, articles, gardes i18n, envois MCP, `check`, `lint-i18n-ownership`, `build`, `kesh-i18n`, `textes_coherents` (81).
- 2026-12-27 : **revue de code terminée.** Passes : P1 0/0/0/9 (Sonnet), P2 ciblée 0/0/0/7 (Opus) ; aucun reclassement ; corrections de texte et de test sans passe de plus (N1, N2, N3, N5, N6 : angles morts ; N4 : commentaire, fiche, test resserré sur le texte d'après relecture ; N7 : hors périmètre).
- 2026-12-27 : développement (Opus 5.6), les huit issues faites, aucune sortie. Précisions :
  - § 2 : le premier test passait à vide (aucune contrepartie choisie pour B : l'erreur de saisie de B masquait celle de A). Montage corrigé ; la mutation qui rétablit l'ancien code le fait alors rougir.
  - § 8 : le texte au-dessus de la version non reprise reste « L'envoi a changé », aussi quand l'envoi a disparu : la phrase « Envoi introuvable. » la précède.
- 2026-12-27 : **réunion du lot 2** (Opus 5.6) : la 119-4 (`68048b9a0`), la 119-5 (`1482bbb19`) et la clôture des 119-1 et 119-6 entrent dans cette branche, une fusion chacune. Conflits : le registre (les deux côtés gardés), `i18n-keys.test.ts` et, avec la 119-5, `i18n-libelle-en-dur.test.ts`. Compteurs relevés par leur garde : `sitesTotal` 5852 → 5853 (119-4) → 5851 (119-5) → 5852 (nom accessible du tableau des lots) ; déclarations de libellé 263, dont 237 conformes. Aucun changement à cette story.
  - Contrôles sur `0d73977e8` : `check`, `lint-i18n-ownership`, `build`, `fmt`, `clippy` de l'espace de travail, test de `controle-milestones.sh`, `shellcheck` verts ; `nextest` ciblé, 3815 tests verts (crates et binaires touchés, gardes) ; E2E ciblé, 75 verts sur 75 (18 fichiers). Vitest entier : 3 échecs sur 11254 (voir la fiche 119-4), corrigés en `35959410b`, qui ne change qu'une aide de test, dont les six cas passent (cinq passages). **Vitest entier et `check` n'ont pas été rejoués depuis** (station occupée) : à faire au gate commun. **N'ont pas tourné** : le gate Rust complet (`gate-ci.sh`), l'E2E complet, les captures, la construction des PDF. La revue de fusion reste à faire.

## Dev Agent Record

Modèle : Opus 5.6. Neuf commits de code sur la branche de la story, depuis `d87fd77ba` : un par issue, deux pour #963.

**Rouge.** Tests posés sur le code de départ : 26 échecs sur 539, dans 10 des 26 fichiers ciblés. Vingt-quatre pour la raison attendue ; les deux « page vide à son propre rang » (contacts, produits) sont des contre-preuves, vertes par nature, atteintes par la réponse que le test voisin n'avait pas consommée. Le test du § 2 n'a pas rougi à cette passe (voir Change Log) : son rouge vient de la mutation, identique au code de départ.

**Vert** : `test:unit` (616 fichiers, 11056 tests), `lint-i18n-ownership`, `build` ; `check` (0 erreur), rejoué après la correction du montage du § 2, avec les 60 tests du fichier de l'échéancier. `cargo nextest` : `kesh-i18n` (45) ; `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry` (132) ; `le_manuel` de `kesh-db` (1). Manuels d'administration et d'utilisation construits hors du dépôt, les quatre phrases neuves relues dans le PDF aplati.

**E2E ciblé**, base jetable : 89 tests verts (avoirs, envois MCP, échéancier, règlements de l'échéancier et des factures, listes de contacts, d'articles et de factures, rôle Consultation).

**Mutations** : 37 jouées, 34 tuées. Trois survivent, équivalentes : éteindre `loading` pendant le repli des contacts et des articles (l'effet relance la lecture dans le même tour, rien ne s'affiche entre deux ; la garde reste, comme à la liste des factures), et suivre `contactFilter` au lieu de l'identifiant dans l'effet de la liste des factures (`syncUrl()`, appelée par cet effet, lit déjà l'identifiant).

**Captures** avant et après, hors du dépôt, données inventées (`kesh-gate-logs/e119/119-3/captures/`). Les réponses des avoirs, de l'envoi et du contact illisible y sont simulées.

**Revue P1.** Capture `5-envoi-change.png`, avant et après, pour le bloc déplacé (L6). Les captures « avant » du filtre, d'abord blanches (prises avant le premier rendu), sont reprises ; la base de démonstration n'a pas de facture, elles montrent le champ « Tous les contacts » sans avis. Vitest entier sur l'arbre réuni au premier lot : 616 fichiers, 11090 tests.

**Compteurs** : `sitesTotal` 5838 → 5844 (+ 4 pour #2137, + 2 pour #2136), confirmé par la garde ; `notice-inventory` : 2 pour chacune des deux pages.

**Tâche 9.** Aucun autre `catch` ne lève un filtre de contact. Listes paginées sans repli, relevées et non touchées : `R/journal-entries`, `R/payment-batches`, `R/users`, `R/audit-log`. Aucune de ces pages ne supprime elle-même une ligne : une page ne s'y vide que par un geste fait ailleurs. `limit: 100` sans total : `GroupSettlementModal.svelte`, une recherche par numéro.

**Recoupement** (`git merge-tree`) : `i18n-keys.test.ts` (compteur) avec la 119-1, qui contient la 119-6, et les Epics 70, 80 et 116. Epic 70 : aussi la ligne *Prix unitaire* de `carnet-d-adresses.tex`, à garder des deux côtés ; `product-helpers` s'y fusionne sans conflit. La branche de l'Epic 115 n'est pas publiée.

**N'a pas tourné** : l'E2E complet, le gate Rust complet, `clippy` et `fmt` (aucun fichier Rust touché).
