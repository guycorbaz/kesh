# Correctif : réactiver un contact archivé (#2304)

Status: review

*Fiche rédigée le 2026-12-27, branche `story/fix-reactiver-un-contact`, partie de `main` à `007283108`. Issue : #2304. Sans migration ; un ajout au contrat de l'API, aucune rupture. La fiche a été établie par lecture ; ce qui a tourné est au Dev Agent Record.*

Abréviations : **RC** = `crates/kesh-db/src/repositories/contacts.rs` ; **RT** = `crates/kesh-api/src/routes/contacts.rs` ; **PG** = `frontend/src/routes/(app)/contacts/+page.svelte` ; **CA** = `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`.

## Story

En tant que comptable, je veux remettre en service un contact archivé, pour lui envoyer une facture ou reprendre nos affaires sans créer un doublon.

**Décision de Guy du 2026-12-27** : un bouton *Réactiver* sur les contacts archivés, réservé au Comptable et à l'Administrateur, comme pour les comptes, les comptes analytiques, les immeubles et les baux. Il part avec la prochaine release, sans attendre les loyers.

## Constat (lu au code)

1. La seule route est `PUT /contacts/{id}/archive` (`crates/kesh-api/src/lib.rs:958`). `contacts::update` refuse un contact archivé (RC:559). Archiver est donc définitif.
2. Kesh conseille pourtant le geste : `error-contact-archived` dit « Réactivez-le avant d'envoyer la facture par e-mail. » (quatre langues ; `errors.rs:4915` ; refus posé par `invoice_email.rs:98`).
3. Un IDE archivé reste pris. Le manuel conseille alors de créer le contact **sans IDE** (R016, CA:54).
4. L'écran montre les archivés avec *Inclure archivés*, sans aucune action (PG:1233).

### Ce qui peut avoir changé depuis l'archivage

| Donnée | Contrainte | Peut gêner la réactivation ? |
|---|---|---|
| Numéro de client | unique parmi les **actifs** : colonne générée `client_number_uniq`, `NULL` si archivé (`20260814000001`) | **oui** : un autre contact actif a pu le prendre |
| Forme normalisée du numéro | 50 caractères ; un archivé trop long est **sauté** par la réconciliation (`backfill.rs:196`, `:287`) : sa colonne peut être vide ou périmée | **oui** : la recopier telle quelle ferait échapper la fiche à l'unicité ; l'écrire trop longue est refusé par la base (*Angles morts*) |
| IDE | unique, **archivés compris** : `uq_contacts_company_ide` (`20260414000001:23`) | non : personne n'a pu le prendre |
| Nom, e-mail, numéro TVA | aucune unicité | non |
| Personnes de contact | table à part ; `contacts::archive` n'y touche pas (RC:750-822) | non : elles reviennent telles quelles |
| Rôle *Client* | valider une facture peut le poser sur un archivé, et hausse `version` (RC:695) | non ; un écran ancien reçoit le conflit de version |
| Contact fusionné ou anonymisé | n'existe pas (la fusion est la demande #300) | sans objet |

## Décision

### D1 — La route

`PUT /api/v1/contacts/{id}/reactivate`, corps `{ "version": n }`, réponse : le contact, comme `archive`.

| Point | Choix | Modèle |
|---|---|---|
| Verbe et nom | `PUT … /reactivate` | `accounts/{id}/reactivate` (`lib.rs:766`), et les baux et immeubles à venir. `POST projects/{id}/unarchive` est l'exception |
| Droits | groupe de routes de l'archivage (`lib.rs:958`) : Comptable et Administrateur | `archive_contact` |
| Clé d'API | `read-write` admise, `read` refusée en `403` | idem |
| MCP | aucun outil : aucun outil n'écrit. La matrice du manuel ne change pas | `services_motif.rs`, `routes/contacts.rs` : 6 → 7 fonctions |
| Audit | `contact.reactivated`, même contenu que `contact.archived`, dans la même transaction | `account.reactivated` |

### D2 — L'ordre des contrôles

1. Contact absent ou d'une autre société : `404 NOT_FOUND`.
2. Version périmée : `409 OPTIMISTIC_LOCK_CONFLICT`. Il passe **avant** le point 3, comme pour les comptes (`accounts.rs`, `reactivate`).
3. Déjà actif : `200`, le contact tel quel, ni version ni audit.
4. Numéro de client pris par un contact actif : `409 CLIENT_NUMBER_ALREADY_EXISTS`, `details: { contactId, contactName, clientNumber }` du contact **qui le porte**. Rien n'est écrit.
5. Écriture : `active = TRUE`, `version + 1`, et **les deux colonnes du numéro recalculées** par `client_number_columns` (RC:240).

Le dépôt lit le contact `FOR UPDATE`, filtré par société (motif d'`ensure_client_in_tx`), en première lecture de la transaction. Il cherche ensuite le porteur par `client_number_uniq = <forme recalculée>`, dans la société, par une lecture simple. Un verrou sur une clé absente poserait un verrou d'intervalle pour rien : la contrainte d'unicité garde la course. Dans ce cas rare, la violation passe par `map_contact_error` (RT:608) : `409` du même code, sans `details` ; jamais de `500`.

Une variante neuve, `DbError::ContactClientNumberTaken { contact_id, contact_name, client_number }`, porte le refus du point 4. La compilation impose son bras partout où `DbError` se traite sans repli, dont `vat_recoding.rs:1331` (`kesh-db`).

### D3 — Refuser, sans retirer le numéro d'office

Le refus nomme le contact en conflit et dit quoi faire. Kesh ne propose pas « réactiver sans son numéro » (Q1).

### D4 — L'écran

- Un contact archivé porte, dans la colonne *Actions*, un **bouton texte** *Réactiver*. Charte BO5 : l'icône sert à voir et modifier, le texte aux gestes rares ; les baux et immeubles à venir font de même. Nom accessible : « Réactiver { $name } ».
- **Pas de confirmation** : le geste se défait en archivant (charte ME5 ; comptes et comptes analytiques n'en ont pas).
- Pendant l'envoi, tous les boutons *Réactiver* sont inactifs ; un second clic n'envoie rien.
- **Réussite** : message bref qui nomme le contact, puis la liste se relit. La relecture recrée les lignes (PG:1186) et le focus se perdrait : il va au bouton *Modifier* de la même ligne, ou à *Nouveau contact* si la ligne n'est plus affichée. Le focus ne se déplace que s'il est **perdu** (`document.activeElement` est `body` ou nul) une fois la liste relue ; si l'utilisateur est entre-temps dans un champ, il y reste. Sinon, une frappe activerait *Modifier* ou *Nouveau contact*, qui remplacent la saisie sans demander (PG:493, :523).
- **Formulaire ouvert au-dessus de la liste** : l'avertissement IDE n'est recalculé qu'à la frappe (PG:463, :488). Après une réactivation réussie, ou après *Recharger*, si `formOpen`, `runIdeProbe()` est rejouée une fois : l'avis dit alors « déjà porté par { $name } », sans « archivé ». Ni le formulaire ni la saisie ne changent.
- **Conflit de version** : le dialogue de l'archivage, *Recharger* (PG:1788). Son commentaire « archivage seulement » se corrige. Après *Recharger*, le focus n'est pas restitué, comme pour l'archivage.
- **Autre refus** : message du serveur par `notifyError` ; le focus revient au bouton, à la même condition.
- **Consultation** : la colonne *Actions* reste absente (`canWrite`, PG:65).

### D5 — Textes (quatre langues)

Cinq clés neuves :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `contact-list-reactivate` | Réactiver | Reaktivieren | Riattivare | Reactivate |
| `contact-list-reactivate-aria` | Réactiver { $name } | { $name } reaktivieren | Riattivare { $name } | Reactivate { $name } |
| `contact-reactivated-success` | Contact « { $name } » réactivé | Kontakt „{ $name }“ reaktiviert | Contatto « { $name } » riattivato | Contact “{ $name }” reactivated |
| `audit-log-action-contact-reactivated` | Contact réactivé | Kontakt reaktiviert | Contatto riattivato | Contact reactivated |
| `error-contact-reactivate-client-number-taken` | Ce contact ne peut pas être réactivé : le contact actif « { $name } » porte le même numéro de client ({ $number }). Utilisez « { $name } », ou changez d’abord son numéro. | Dieser Kontakt kann nicht reaktiviert werden: Der aktive Kontakt „{ $name }“ hat dieselbe Kundennummer ({ $number }). Verwenden Sie „{ $name }“, oder ändern Sie zuerst dessen Nummer. | Questo contatto non può essere riattivato: il contatto attivo « { $name } » ha lo stesso numero cliente ({ $number }). Utilizzate « { $name } », o modificate prima il suo numero. | This contact cannot be reactivated: the active contact “{ $name }” has the same client number ({ $number }). Use “{ $name }”, or change its number first. |

Deux clés à corriger, avec leur repli dans PG :
- `contact-duplicate-ide-archived`, qui ne donne aucune issue. fr : « Ce numéro IDE est déjà porté par { $name }, qui est archivé : l’enregistrement sera refusé. Réactivez plutôt ce contact depuis la liste, avec « Inclure archivés ». » ; de : « Diese UID-Nummer gehört bereits { $name }, archiviert: die Erfassung wird abgelehnt. Reaktivieren Sie stattdessen diesen Kontakt in der Liste, mit „Archivierte einschliessen“. » ; it : « Questo numero IDI appartiene già a { $name }, che è archiviato: la registrazione sarà rifiutata. Riattivate piuttosto questo contatto dall’elenco, con « Includi archiviati ». » ; en : « This UID number already belongs to { $name }, which is archived: saving will be refused. Reactivate that contact from the list instead, with “Include archived”. »
- `contact-archive-confirm-body` : « le consulter » devient « le consulter ou le réactiver » (de : « einsehen oder reaktivieren » ; it : « consultarlo o riattivarlo » ; en : « view or reactivate it »).

**Inchangés, et désormais vrais** : `error-contact-archived` ; dans les branches à venir, `error-lease-tenant-archived`, `leases-party-archived`, R526, R2052.

## Critères d'acceptation

1. **AC-1** — Un contact archivé se réactive : `200`, `active: true`, `version + 1`, une seule ligne d'audit `contact.reactivated`, au nom de l'utilisateur ou de la clé. Ses données, son IDE et ses personnes de contact sont ceux d'avant.
2. **AC-2** — Après la réactivation, une nouvelle facture l'accepte, et l'envoi par e-mail ne rend plus `CONTACT_ARCHIVED`.
3. **AC-3** — Numéro de client pris : `409 CLIENT_NUMBER_ALREADY_EXISTS`, message et `details` nomment le porteur ; ni version ni audit. Deux graphies du même numéro se heurtent aussi. Le même numéro dans une autre société ne gêne pas.
4. **AC-4** — Une forme normalisée vide ou périmée dans la base est recalculée : le contact réactivé participe à l'unicité.
5. **AC-5** — *Retiré à la validation P1 (L1).*
6. **AC-6** — Version périmée : `409 OPTIMISTIC_LOCK_CONFLICT`, même si le contact est déjà actif. Déjà actif à la bonne version : `200`, ni version ni audit.
7. **AC-7** — Contact absent ou d'une autre société : `404`. Rôle Consultation et clé `read` : `403`.
8. **AC-8** — *Réactiver* paraît sur les seuls contacts archivés, pour le Comptable et l'Administrateur ; jamais pour Consultation.
9. **AC-9** — Un clic réactive sans confirmation ; un double clic n'envoie qu'une requête ; message, relecture et focus suivent D4. L'avertissement IDE d'un formulaire ouvert ne dit plus « archivé ». Le focus n'est jamais pris à un champ en cours de saisie.
10. **AC-10** — Refus et conflit de version suivent D4 ; la liste reste affichée.
11. **AC-11** — Les textes existent dans les quatre langues. Le manuel et le guide de l'API disent la règle ; plus aucun texte ne dit qu'un contact archivé ne se rétablit pas.

## Tests (rouges d'abord)

**`kesh-db`**, module de tests de RC :
- `reactivate_restores_the_contact_and_writes_the_audit` (AC-1) ;
- `reactivate_names_the_holder_of_the_client_number` : rien d'écrit, deux graphies (AC-3) ;
- `reactivate_ignores_the_same_number_in_another_company` (AC-3) ;
- `reactivate_recomputes_the_canonical_client_number` : colonne mise à `NULL` par SQL, puis un second contact au même numéro est refusé (AC-4) ;
- `reactivate_checks_the_version_before_the_no_op` (AC-6).

**`kesh-api`**, fichier neuf `tests/contact_reactivate_e2e.rs` :
- `reactivated_contact_accepts_an_invoice_again` : refusée avant, acceptée après (AC-1, AC-2) ; personnes de contact et IDE relus ; la réponse porte `clientInvoiceCount`, sur un contact qui a une facture émise ;
- `reactivate_conflict_carries_the_holder_in_details` (AC-3) ;
- `reactivate_requires_accountant_and_write_key`, `reactivate_is_scoped_to_the_company` (AC-7).

**`invoice_send_email_e2e.rs`** (montage du courrier déjà en place, vers la ligne 973) : `reactivated_contact_is_no_longer_refused_by_email` (AC-2).

**`kesh-i18n`**, `src/loader.rs` : `contact_reactivate_labels_are_translated_in_all_four_locales` (AC-11). Les quatre clés neuves hors audit existent en de, it et en, et diffèrent du français ; les deux clés corrigées contiennent, sans tenir compte de la casse, « réactiv » (fr), « reaktiv » (de), « riattiv » (it), « reactivate » (en) ; sans ce test, une clé oubliée retombe en silence sur le français. La clé d'audit est tenue par le registre des libellés.

**Registres et gardes** : `cle_reactive_un_contact` (`acteur_cle_e2e.rs`) ; `audit_route_registry.rs` (`Traced`, `SansEcritureAuJournal`) ; `audit_labels.rs` ; `services_motif.rs` ; `errors.rs` : code, statut et `details` de la variante neuve ; `mcp_matrice_manuel` et `textes_coherents` relancés.

**Vitest**, fichier neuf `contacts-reactivate-page.test.ts` : boutons par état ; un seul envoi au double clic ; message et focus sur *Modifier*, puis sur *Nouveau contact* si la ligne a disparu ; dialogue de conflit et *Recharger* ; refus affiché, focus rendu (le test retire le focus, `blur()`, avant de rejeter l'envoi : sous jsdom, un bouton désactivé le garde) ; formulaire ouvert sur l'IDE d'un archivé, réactivation, l'avis passe d'« archivé » à « déjà porté », saisie gardée, de même après *Recharger* ; formulaire ouvert, focus remis dans un champ avant la fin de la relecture, ou avant un refus : il y reste. `contacts-page-role.test.ts` : *Réactiver* par rôle. Seuls les fichiers de test de la page `contacts/` qui rendent un archivé et cliquent *Réactiver* simulent `reactivateContact`.

**Playwright**, `contacts.spec.ts` : *archiver, inclure les archivés, réactiver, modifier* ; et le refus du numéro pris, porteur nommé.

**Mutations à jouer** : retirer le recalcul de la forme normalisée ; chercher le porteur sans la société ; mettre le no-op avant la version ; retirer l'audit ; retirer `canWrite` ; montrer *Réactiver* sur un actif ; retirer la relance de la sonde IDE ; déplacer le focus sans condition ; retirer une clé de de-CH.

## Tâches

- [x] **T1** — Tests rouges de `kesh-db` et `kesh-api`, sortie gardée, commit.
- [x] **T2** — RC `reactivate(pool, company_id, id, version, acteur)` ; variante `DbError` et son code ; doc de `backfill_client_number_canonical` et des tests qui disent « aucune route ne réactive » (`backfill.rs`, `client_number_canonical_backfill.rs:176`, RC:2512, `kesh-i18n/src/loader.rs:315`).
- [x] **T3** — RT, `lib.rs`, `errors.rs`, `audit_labels.rs`, registres.
- [x] **T4** — Clés des quatre langues (D5).
- [x] **T5** — Tests Vitest rouges, puis `contacts.api.ts` et PG.
- [x] **T6** — Manuel et `docs/api-external.md` (ci-dessous). Pas de PDF commité.
- [x] **T7** — E2E, mutations, captures (liste avec un archivé, réussite, refus, conflit, Consultation).
- [x] **T8** — Grep du symptôme : `rétablit`, `définitif`, `aucune route`, `désarchiv`, `ne réactive`, `à vie`, dans le code, les tests, les quatre langues, le manuel et le guide. ⚠️ Les commentaires des migrations `20260810000001` et `20260814000001` disent aussi « aucune route » : **ne pas y toucher** (P8).

Gate complet avant le push de clôture : un repository de `kesh-db` change.

## Manuel (texte prêt)

Une règle s'écrit une fois, dans CA § *Archiver un contact*, dont le titre devient *Archiver et réactiver un contact* (étiquette `sec:archiver-contact` gardée) ; ailleurs, un renvoi. Numéros neufs : premier libre, relevé juste avant d'écrire sur toutes les branches (R2197 au plus haut le 2026-12-27).

**CA § Archiver et réactiver un contact**
- *Mise en œuvre*, à ajouter : « Pour le remettre en service, cochez \emph{Inclure archivés}, puis cliquez sur \emph{Réactiver} dans sa ligne. »
- R049 : « Un contact archivé se réactive, sans confirmation. Il revient tel qu'il était, avec ses personnes de contact. »
- R050 : « \emph{Inclure archivés} montre le contact dans la liste, sans les icônes \emph{Modifier} et \emph{Archiver}. Un contact archivé ne se modifie pas. »
- R051 et R052 : inchangées.
- Neuf : « Le journal d'audit inscrit l'archivage et la réactivation. »
- Neuf : « Kesh ne signale pas, à la réactivation, un contact au nom proche. Cherchez d'abord dans le carnet (\S\ref{sec:recherche-contacts}). »
- Refus, neuf :
  - « de réactiver un contact dont un contact actif porte le numéro de client & un numéro ne désigne qu'un contact actif & utilisez le contact que le message nomme, ou changez d'abord son numéro »

**Autres phrases de CA**
- R016 : « utilisez le contact qui le porte. S'il est archivé, réactivez-le (\S\ref{sec:archiver-contact}) ».
- R1749 : « Le Comptable et l'Administrateur créent, modifient, archivent et réactivent un contact. » ; Consultation ne voit pas non plus \emph{Réactiver}.
- R484, remède : « cliquez sur \emph{Annuler}. Pour le modifier, réactivez-le d'abord (\S\ref{sec:archiver-contact}) ».
- R485 : « d'archiver ou de réactiver un contact modifié entre-temps », « vous agiriez sur une fiche que vous n'avez pas vue ».

**Autres chapitres**
- `facturation.tex`, R140/R141, à ajouter : « Si le numéro a été repris, l'ancien contact ne se réactive pas (\S\ref{sec:archiver-contact}). » R229/R230, à ajouter : « Un contact archivé se réactive d'abord (\S\ref{sec:archiver-contact}). »
- `administration/sauvegarde-et-restauration.tex:911` : « il ne se corrige pas dans Kesh, qui ne modifie ni ne supprime un contact archivé, et refuse de réactiver celui-ci ».
- **Relus, sans changement** : `depannage.tex` (R772, renvoi de la ligne 259) ; `le-serveur-mcp.tex` ; FAQ (rien sur l'archivage d'un contact) ; `tracabilite-journal-d-audit.tex` ; README ; site. R075 (articles) et l'archivage d'un compte bancaire restent définitifs, et le disent.

**`docs/api-external.md`** : ligne *Contacts* du tableau des ressources ; `clientInvoiceCount`, ajouter la route ; et une section, après « Modifier un contact » :

> ### Archiver et réactiver un contact — `PUT /api/v1/contacts/{id}/archive` et `…/reactivate`
> Corps `{ "version": n }` ; réponse : le contact. `reactivate` *(depuis la v0.30.0)* remet en service un contact archivé, tel qu'il était. Un contact déjà actif est rendu tel quel (`200`). Refus : `409 OPTIMISTIC_LOCK_CONFLICT` (version périmée) ; `409 CLIENT_NUMBER_ALREADY_EXISTS` quand un contact actif porte son numéro de client, avec `details: { contactId, contactName, clientNumber }` de ce contact (sans `details` si le numéro est pris au même instant) ; `404` ; `400 DATA_LENGTH_OR_RANGE` (numéro de client de plus de 50 caractères une fois normalisé, sur une fiche ancienne). Comptable ou Administrateur ; une clé `read` reçoit `403`.

## Recoupements

Relevé du 2026-12-27, par `git diff` de chaque branche contre sa base. Le second arrivé résout, en gardant les deux côtés.

| Branche | Fichiers communs | Attention |
|---|---|---|
| `story/118-3-contact-en-double` | PG, `contacts.api.ts`, CA | refond `submitForm` et la fermeture du formulaire ; réactivation à écrire **à côté**, sans y toucher |
| `story/119-3`, `119-2` | PG (`loadContacts`), CA | repli sur la dernière page : le focus attend la fin de la relecture ; CA y part d'une version ancienne, garder la réécriture de `main` |
| `story/119-1`, `119-6`, `118-1`, `118-7` | CA ou `facturation.tex` | texte seulement |
| `story/116-3`, `story/80-lot-loyers` | RC, `services_motif.rs`, `errors.rs`, `audit_labels.rs`, catalogues | ajouts voisins, compteurs à recompter. La question « Réactiver un contact » de la fiche 116-3 est tranchée par cette fiche. R2170 pourra dire « réactivez-le, ou choisissez un contact actif » |
| `integration/tva-86-87` (contributeur) | registres, `errors.rs`, `contacts-page.test.ts`, `facturation.tex` | ajouts voisins ; aucun code ni texte de TVA ici |

## Angles morts assumés

- **Réponse perdue** : un second clic rend le conflit de version ; *Recharger* montre le contact actif.
- **Porteur dont la forme normalisée est vide ou périmée** (fiche déjà signalée à l'administrateur) : il n'est pas vu, la réactivation passe, et le bandeau « Numéros de client à corriger » nomme les deux fiches.
- **Numéro trop long une fois normalisé** (plus de 50 caractères ; fiche d'avant la v0.10.0, que Kesh n'accepte plus à la saisie) : le recalcul est refusé par la base (1406, mode strict, `pool.rs:43`), rendu en `400 DATA_LENGTH_OR_RANGE`, « Une valeur fournie est trop longue ou hors plage. » (`kesh-db/src/errors.rs:3893`, `kesh-api/src/errors.rs:9772`). La transaction s'annule : rien n'est écrit. La phrase de `sauvegarde-et-restauration.tex` le dit.
- **Numéro pris au même instant** : `409` sans le nom du porteur.
- **Contact créé sans IDE**, sur l'ancien conseil du manuel : réactiver l'ancien laisse deux contacts. La fusion est la demande #300.
- **Pastille « Archivé »** (charte TA12) : hors de ce lot.
- **Articles et comptes bancaires** : leur archivage reste définitif, sans texte qui promette le contraire.

## Questions au Project Lead

Aucune n'est bloquante.

- **Q1** — Numéro de client repris par un autre contact. **Retenu : le refus seul**, sauf avis contraire du Project Lead, qui en est informé. « Réactiver sans son numéro » pourrait s'ajouter plus tard sans rupture.
- **Q2** — Release. **Retenu : la v0.30.0** (29 décembre), si la story est close à la coupure ; sinon la suivante, et le « depuis la v0.30.0 » du guide de l'API se corrige.

## Notes de version

- **Un contact archivé se réactive.** Dans le carnet d'adresses, cochez *Inclure archivés*, puis cliquez sur *Réactiver*. Le contact revient tel qu'il était. Kesh refuse si un contact actif porte son numéro de client, et nomme ce contact.
- API : `PUT /api/v1/contacts/{id}/reactivate`, un ajout.

## Change Log

- **2026-12-27** — Fiche rédigée.
- **2026-12-27** — Validation P1 : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW ; tous remédiés, aucun réfuté sur le fond. M1 : sonde IDE rejouée après la réactivation. M2 : test des quatre langues. L1 : contrôle du numéro trop long retiré, écrit en angle mort (AC-5 retiré, numéros gardés) ; L2 tombe avec lui. L3, L4 : R049, R050. L5 : `clientInvoiceCount` testé. L6 : simulacres réduits aux fichiers utiles. Q1 et Q2 : choix retenus. Release renommée v0.30.0.
- **2026-12-27** — Validation P2, ciblée : 0/0/1/4, tous remédiés. M1 : focus déplacé seulement s'il est perdu. L1 : mots attendus par langue. L2 : sonde rejouée aussi après *Recharger*. L3 : R050 sans répétition. L4 : `DATA_LENGTH_OR_RANGE` au guide. Passe P3 à lancer.
- **2026-12-27** — Validation P3, ciblée : 0/0/0/2, les deux portés (test du focus après un refus ; focus après *Recharger*). Validation terminée ; statut `ready-for-dev`.

- **2026-12-27** — Développement. Revue de code P1 (Sonnet, sur `54ccdb923`) : 0/0/1/4. M1 (contrôles non rejoués, captures absentes) : levé, voir le Dev Agent Record. L1 à L3 : manuel et guide de l'API ; L4 : cas de la forme périmée ajouté au test. Défaut vu aux captures : *Réactiver*, estompé avec la ligne, paraissait inactif ; corrigé dans `0ab251548`, **après** la revue. Statut `review` ; passe ciblée à lancer sur `54ccdb923..0ab251548`.

## Dev Agent Record

**Développé le 2026-12-27.** Commits : `2ac79efab` (tests rouges, Rust), `41200a42a` (dépôt, route, langues), `cbf4dcfcb` (tests rouges, écran), `7cb098de2` (écran), `ea9944c61` (manuel, guide), `54ccdb923` (registre, numéro d'issue), `7fa25dc95` (revue P1), `0ab251548` (bouton non estompé).

**Rouge**
- Rust, sur `2ac79efab` : 14 tests sur 14 en échec. Deux d'entre eux (`reactivate_requires_accountant_and_write_key`, `reactivate_is_scoped_to_the_company`) échouaient alors sur leur montage (mot de passe factice trop court) : corrigés, puis rejoués route retirée, les cinq tests de `contact_reactivate_e2e` échouent.
- Vitest, tests à jour sur l'écran d'avant : 12 échecs, 4 réussites.

**Vert**
- Sur `7fa25dc95` (aucun Rust changé ensuite) : `fmt`, `clippy --workspace --all-targets`, nextest ciblé 1619 sur 1619 (`kesh-i18n` ; bibliothèque de `kesh-api` ; `kesh-db` : contacts, reprise, erreurs, `le_manuel`, lexique ; binaires contacts, numéro de client, `acteur_cle_e2e`, `invoice_send_email_e2e`, `audit_route_registry`, `audit_label_registry`, `services_motif`, `mcp_matrice_manuel`, `textes_coherents`, `configuration_transmise`).
- Sur `0ab251548` : `check`, `lint-i18n-ownership`, Vitest entier 11038 sur 11038 (614 fichiers), `build` ; Playwright ciblé (quatre fichiers) : 20 réussis, 2 ignorés par le fichier lui-même ; manuels compilés hors du dépôt, sans référence manquante.

**Mutations** : 14 jouées, 14 tuées. Rust : recalcul retiré, porteur sans la société, no-op avant la version, audit retiré, clé de de-CH retirée, route retirée. Écran (sur `7fa25dc95`) : `canWrite` retiré, bouton sur un actif, sonde non relancée après la réussite, puis après *Recharger*, focus sans condition, focus jamais rendu, focus non rendu après un refus, garde du double clic retirée.

**Captures**, hors du dépôt : avant (liste, avertissement IDE) et après (les mêmes, réussite, refus, conflit, après *Recharger*, confirmation d'archivage, Consultation).

**Non joué** : gate complet, `gate-ci.sh`, E2E complet ; course réelle sur le numéro (la contrainte et `map_contact_error` la couvrent, sans test concurrent) ; relecture de l'allemand et de l'italien par un locuteur.

**Écarts à la fiche**
- `audit_route_registry` compte les routes et contrôle le manuel : `securite.tex` passe de « 187 des 195 » à « 188 des 196 ». La fiche ne le prévoyait pas.
- `data-testid="contact-filter-archived"` ajouté à la case *Inclure archivés* : la garde des sélecteurs traduits l'exige.
- Test du refus : sous jsdom, `blur()` est sans effet sur un bouton désactivé ; le focus passe par un champ.
- `reactivate_refuses_a_stale_version_and_accepts_the_no_op` ajouté à l'API (AC-6).
- La cellule des actions d'un archivé n'est plus estompée.
- `facturation.tex` et R049 : un renvoi (revue P1, L1 et L2). Règles neuves : R2198 à R2200.
- `sitesTotal` : 5838 → 5842.
