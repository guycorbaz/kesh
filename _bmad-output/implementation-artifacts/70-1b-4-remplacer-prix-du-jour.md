# Story 70-1b-4 : remplacer le prix daté d'aujourd'hui

Status: done

> **Q1 et Q2 tranchées par Guy le 2026-12-30.** **Q1 : oui**, une clé d'API `read-write` peut remplacer le prix du jour, comme
> un Comptable. **Q2 : oui**, la limite de #1855 est acceptée et écrite au manuel ; l'issue se fermera avec la PR qui porte la
> story.

Epic : `_bmad-output/planning-artifacts/epic-70-factures-recurrentes.md`. Issue : **#1832** ; elle touche aussi **#1855** (Q2).
Commits : `refs #1832`, aucun mot-clé de fermeture. Branche : `story/70-1b-4-remplacer-prix`, sur `integration/loyers-0340`
(`402748aff`), qui porte les 70-1a à 70-1c. **Aucune migration.** Release : celle des prix datés (v0.34.0, numéro provisoire),
qui **ne l'attend pas** ; à défaut, la suivante.

## But, en langage simple

Aujourd'hui, un comptable qui s'est trompé de prix ne peut pas le corriger : un administrateur doit retirer le prix, puis en
ajouter un autre. Cette story ajoute un bouton **« Remplacer »** sur le prix **daté d'aujourd'hui** : on saisit le bon montant, on
confirme, c'est corrigé.

## Récit

En tant qu'administrateur ou comptable,
je veux remplacer le montant du prix daté d'aujourd'hui,
afin de corriger une erreur de saisie le jour même.

## Ce qui est décidé

- **G1 (Guy, 2026-12-10)** : bouton « Remplacer » sur le prix daté **du jour**, administrateur et comptable, **jamais un prix
  passé**. Source : l'esquisse de cette fiche et le fichier d'epic du même jour (`62ed77061`). La Q2 de la 70-1b-1, d'où vient la
  question, ne visait que le jour de la création de l'article ; G1 vaut pour tout jour.
- **DP18 à DP22 (Project Lead, 2026-12-03, fiche 70-1c)** : le comptable allonge l'historique, l'administrateur seul le réécrit ;
  une clé agit comme un comptable, même créée par un administrateur. **G1 assouplit DP18 sur ce seul geste.** Critère M6 : un refus
  de rôle rend 403, un refus que l'administrateur subit aussi rend 409.

## Le code d'aujourd'hui (relu à `402748aff`)

- **Dépôt**, `crates/kesh-db/src/repositories/products.rs` : `add_price` et `remove_price` verrouillent l'article
  (`lock_product_for_price_in_tx` : 404, archivé, `version`), écrivent, puis `bump_version_in_tx`, `write_mirror_in_tx`,
  `priced_in_tx` et l'audit, dans une transaction.
- **Routes**, `crates/kesh-api/src/lib.rs` : `POST …/prices` dans `comptable_routes` ; `DELETE …/prices/{price_id}` dans
  `admin_routes`, avec un commentaire qui dit ce chemin « propre au `DELETE` ».
- **Écran**, `ProductPricesDialog.svelte` : colonne d'actions pour l'administrateur seul ; « Retirer » ouvre un panneau de
  confirmation ; « aujourd'hui » est la `priceDate` du serveur.
- **Base** : `product_prices.unit_price` est modifiable, bornée ; l'audit gardera l'ancien montant. D'où : aucune migration.

**Le piège : ne pas ouvrir le `PUT` de l'article.** `403 PRODUCT_PRICE_TODAY_LOCKED` ne vient que de `PUT /products/{id}`. La fiche
« Modifier », sans champ prix, y renvoie un prix que personne n'a saisi : si un prix annoncé entre en vigueur à minuit, ce refus
empêche de l'écraser en silence. La condition de `update` ne change donc pas ; seul le texte du refus change, parce qu'il réserve le
remplacement à l'administrateur.

## Décisions de la fiche

- **F1** — `PUT /api/v1/products/{id}/prices/{price_id}`, corps `{ "unitPrice", "version" }`, dans `comptable_routes` ; 200 et
  l'article relu au jour. Le `DELETE` du même chemin garde ses gardes d'administration (précédent : `/api/v1/invoices/{id}`).
- **F2** — L'entrée se nomme par son identifiant : une fenêtre ouverte avant minuit ne vise pas une autre entrée que celle qu'elle
  montre.
- **F3** — Une entrée passée ou future rend **409** `PRODUCT_PRICE_NOT_TODAY` (`DbError::ProductPriceNotToday`).
- **F4** — Une action d'audit propre, `product.price_replaced` : `{ validFrom, previousUnitPrice, unitPrice }`, écrite par
  `NewAuditLogEntry::par(acteur, …)`.

## Critères d'acceptation

### Serveur

- **AC-1 — remplacer.** Administrateur ou comptable, connecté ou par une clé `read-write` (Q1, décision de Guy), sur l'entrée datée du jour de
  Zurich : 200. Seul le montant change ; l'entrée garde `id`, date et `created_at`, les autres entrées ne bougent pas, la `version`
  monte d'un cran. Un montant identique ne fait pas exception : `version` et audit compris. Le miroir `products.unit_price` se recalcule : il reste au prix futur s'il y en a un.
- **AC-2 — refus**, sans rien écrire, dans cet ordre : `401` ; `403 API_KEY_READ_ONLY` ; `403 FORBIDDEN` (Consultation) ; corps
  refusé par l'extracteur (`400` JSON illisible, `422` champ absent ou mal typé) ; `400 VALIDATION_ERROR`
  (`validate_unit_price`) ; `404` article ; `409 ILLEGAL_STATE_TRANSITION` ; `409 OPTIMISTIC_LOCK_CONFLICT` ; `404` entrée
  inexistante ou d'un autre article ; `409 PRODUCT_PRICE_NOT_TODAY`.
- **AC-3 — le jour** est `state.horloge.aujourd_hui()`.
- **AC-4 — concurrence.** L'entrée se lit après le verrou de l'article. Deux remplacements de même `version` : un seul passe,
  l'autre reçoit 409, une seule ligne d'audit.
- **AC-5 — audit** dans la même transaction, avec l'ancien et le nouveau montant et l'auteur (la clé, s'il y en a une). Un échec
  d'audit annule le remplacement.
- **AC-6 — factures.** Une facture émise et un brouillon qui portent l'article gardent leur prix.
- **AC-7 — le `PUT` de l'article ne change pas** : la matrice de la 70-1c reste verte, aucune case modifiée.

### Écran

- **AC-8 — le bouton** paraît sur la seule ligne dont `validFrom` égale la `priceDate`, pour l'administrateur et le comptable. Pas
  sur une autre ligne, même « En vigueur ». La colonne d'actions existe pour qui peut ajouter (`peutAjouter`) ; « Retirer » reste à
  l'administrateur. Bouton éteint si l'article est archivé ou pendant un envoi.
- **AC-9 — le panneau**, dans la fenêtre, nomme l'ancien montant et la date ; un champ vide « Nouveau prix », « Annuler » puis
  « Remplacer » ; Entrée vaut « Remplacer ». Un seul panneau à la fois, retrait compris. Lecture et messages du montant : ceux de
  l'ajout, par une fonction partagée.
- **AC-10 — focus.** Au champ à l'ouverture. À la fermeture, une fois l'envoi fini, au bouton « Remplacer » de la ligne ; s'il a
  disparu, au champ de date de l'ajout ; article archivé, au bouton « Fermer ». Ouvrir « Retirer » ne déplace pas le focus.
- **AC-11 — réussite** : un seul appel, même au double clic ; « Prix remplacé » ; panneau fermé, historique relu, liste à jour
  (`onChanged`).
- **AC-12 — refus.** `VALIDATION_ERROR` : message sous le champ du panneau, saisie gardée. Conflit et `PRODUCT_PRICE_NOT_TODAY` :
  panneau fermé, **article et historique relus**, message ; jamais de réussite annoncée. Le reste : comme le retrait.
- **AC-13 — accessibilité** : champ étiqueté, erreur liée par `aria-describedby`, axe sans violation, panneau ouvert.

### Textes et documents

- **AC-14** — les textes ci-dessous, dans les quatre langues et aux replis.
- **AC-15** — le manuel et le guide de l'API, comme dit plus bas ; aucune phrase du dépôt ne réserve encore à l'administrateur le
  remplacement du prix du jour, sauf pour le `PUT` de l'article.

## Textes

Préfixe `products-prices-` pour l'écran ; « Annuler » réemploie `products-prices-remove-cancel`. Les boutons cités portent le
libellé du catalogue de leur langue.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `…-replace` | Remplacer | Ersetzen | Sostituisci | Replace |
| `…-replace-title` | Remplacer le prix de { $amount }, valable à partir du { $date } | Den Preis von { $amount }, gültig ab { $date }, ersetzen | Sostituire il prezzo di { $amount }, valido dal { $date } | Replace the price of { $amount }, valid from { $date } |
| `…-replace-amount` | Nouveau prix | Neuer Preis | Nuovo prezzo | New price |
| `…-replaced` | Prix remplacé | Preis ersetzt | Prezzo sostituito | Price replaced |
| `…-error-modified-replace` | Le produit a été modifié entre-temps ; le prix n'a pas été remplacé. Vérifiez le tableau, puis recommencez. | Das Produkt wurde inzwischen geändert; der Preis wurde nicht ersetzt. Prüfen Sie die Tabelle und versuchen Sie es erneut. | Il prodotto è stato modificato nel frattempo; il prezzo non è stato sostituito. Verificate la tabella, poi riprovate. | The product was modified in the meantime; the price was not replaced. Check the table, then try again. |
| `audit-log-action-…-replaced` | Prix daté remplacé | Datierter Preis ersetzt | Prezzo datato sostituito | Dated price replaced |
| `error-product-price-not-today` | Seul le prix daté d'aujourd'hui se remplace ; rien n'a été enregistré. Pour changer le prix, ajoutez-en un à une date libre. | Nur der Preis mit dem heutigen Datum kann ersetzt werden; es wurde nichts gespeichert. Um den Preis zu ändern, fügen Sie einen Preis für ein freies Datum hinzu. | Si sostituisce solo il prezzo con la data di oggi; non è stato registrato nulla. Per cambiare il prezzo, aggiungetene uno a una data libera. | Only the price dated today can be replaced; nothing was saved. To change the price, add one on a free date. |
| `error-product-price-today-locked` | Un prix est déjà fixé pour aujourd'hui ; rien n'a été enregistré. Remplacez-le par le bouton « Prix » de l'article, ou ajoutez un prix à une date future. | Für heute ist bereits ein Preis festgelegt; es wurde nichts gespeichert. Ersetzen Sie ihn über die Schaltfläche «Preise» des Artikels, oder fügen Sie einen Preis für ein zukünftiges Datum hinzu. | Per oggi è già fissato un prezzo; non è stato registrato nulla. Sostituitelo con il pulsante «Prezzi» dell'articolo, oppure aggiungete un prezzo a una data futura. | A price is already set for today; nothing was saved. Replace it with the product's "Prices" button, or add a price for a future date. |
| `error-product-price-date-taken` | Cet article a déjà un prix à cette date. Choisissez une autre date. Le prix d'aujourd'hui se corrige par « Remplacer », un autre par un administrateur connecté. | Dieser Artikel hat an diesem Datum bereits einen Preis. Wählen Sie ein anderes Datum. Der heutige Preis wird mit «Ersetzen» korrigiert, ein anderer durch einen angemeldeten Administrator. | Questo articolo ha già un prezzo a questa data. Scegliete un'altra data. Il prezzo di oggi si corregge con «Sostituisci», un altro da un amministratore connesso. | This product already has a price on this date. Choose another date. Today's price is corrected with "Replace", any other by a signed-in administrator. |

## Manuel

`carnet-d-adresses.tex`, section `sec:prix-dates-article` :

- **Marche à suivre** (« Pour corriger un prix faux… ») : *Pour corriger le prix daté d'aujourd'hui, cliquez sur Remplacer,
  saisissez le nouveau prix, puis confirmez. Un autre prix se corrige par un administrateur : il le retire par Retirer, puis ajoute
  le bon à la même date. Si c'est le seul prix, il en ajoute d'abord un à une autre date.*
- **R3490**, qui dit le droit : *Le Comptable ajoute un prix à partir d'aujourd'hui ou d'une date future, et remplace le prix daté
  d'aujourd'hui.* R3491 (l'Administrateur) et R3493 (la clé) ne changent pas. **R3492 se retire** : fausse, et redite.
- **R3496** : *Le journal d'audit inscrit chaque prix ajouté, remplacé ou retiré.* **Règle neuve** : *L'historique ne garde pas le
  prix remplacé : son montant se lit au journal d'audit.* R3495 couvre déjà les factures.
- **Refus** : R3499 finit par *« ou corrigez l'ancien prix »* ; ligne neuve : *de remplacer un prix resté affiché après minuit / il
  n'est plus daté d'aujourd'hui / ajoutez un prix à une date libre*.
- **Numéros** : règle neuve et ligne de refus neuve prennent ceux qui suivent le plus grand du dépôt (R3507 aujourd'hui, à
  recompter) ; R3492 ne se réemploie pas.

`securite.tex` :

- « Les prix datés des articles » : *Elle ajoute un prix pour aujourd'hui ou pour une date future, et remplace celui d'aujourd'hui.
  Elle ne peut ni saisir un prix à une date passée, ni retirer un prix*. Le cas du `PUT` reste au guide de l'API.
- R1512 (Comptable) : *… des prix datés, à partir d'aujourd'hui, et remplace celui du jour.*
- **Compte des routes du journal d'audit**, dans le même commit que la route, sinon `le_manuel_dit_le_compte_du_registre` rougit :
  222 des 230, et 222 + 3 + 5 = 230 (aujourd'hui 221, 229).

`mise-a-jour-de-kesh.tex`, section 0.34.0 (ou celle de la release qui porte la story), « L'API change pour les articles » : le refus
vaut pour le `PUT` de l'article ; la route neuve remplace le prix du jour. Les PDF ne se commitent pas dans la story.

## Guide de l'API

`docs/api-external.md` : § *Articles — prix datés et type* (la route, une ligne au tableau des droits, celui des refus, la trace ;
l'avertissement de tête, « l'historique ne fait que s'allonger », « des deux routes de prix » et la correction d'une entrée) ; la
phrase des clés près de la table de § 4 (« ni remplacement du prix du jour ») ; la route à la table des ressources ; les codes
`PRODUCT_PRICE_NOT_TODAY` (neuf), `PRODUCT_PRICE_TODAY_LOCKED` et `PRODUCT_PRICE_DATE_TAKEN`. Aucun contrat rompu.

## Tests

Rouge d'abord.

- **`products.rs` (kesh-db, `mod tests`)** : `replace_price_change_le_seul_montant_du_jour` (puis le même montant : `version` encore montée d'un cran, seconde
  ligne d'audit) ;
  `replace_price_recalcule_le_miroir` (sans puis avec prix futur) ;
  `replace_price_ordre_des_refus` (archivé, `version`, entrée du jour d'un autre article de la société, date) ; `replace_price_concurrent_un_seul_passe`. Ce dernier prouve l'issue, **non le verrou** : la
  `version` de `bump_version_in_tx` suffirait à le tenir vert.
- **`products_price_rights_e2e.rs`**, un `Gesture::Replace` : `matrice_replace_entree_du_jour`,
  `matrice_replace_entree_passee_ou_future` ; `cle_read_refusee_sur_les_trois_gestes` s'étend et se renomme ;
  `audit_du_remplacement_porte_les_deux_montants` (session et clé) ;
  `remplacement_annule_si_l_audit_echoue` (déclencheur `BEFORE INSERT ON audit_log`, patron de `vat_annual_e2e.rs`).
- **`products_dated_prices_e2e.rs`** : `remplacer_ne_change_ni_facture_emise_ni_brouillon`, `remplacer_corps_ou_montant_refuse`.
  **`idor_multi_tenant_e2e.rs`** : un `PUT` de l'autre société, 404.
- **Gardes à recompter** : `audit_route_registry.rs` (route `Traced`, `SansEcritureAuJournal` ;
  221 → 222, 229 → 230, 191 → 192, et 234 → 235 à deux endroits),
  `audit_labels.rs`, `textes_coherents.rs` (clé neuve à un seul site), `i18n-keys.test.ts` (`sitesTotal`, 7240 aujourd'hui).
- **`ProductPricesDialog.test.ts`** : bouton par rôle et par ligne (prix en vigueur mais ancien compris) ; un seul panneau ; focus ;
  montant vide, ambigu, négatif ; envoi unique et charge ; chaque refus de l'AC-12. `products.api.test.ts` : la fonction neuve.
- **E2E**, `product-dated-prices.spec.ts` : `comptable : remplace le prix du jour, l'historique et la liste suivent` (prix futur
  gardé, axe) ; Consultation : aucun « Remplacer ».

**Mutations, chacune rouge** : M1 retirer le contrôle de la date ; M2 oublier `write_mirror_in_tx` ; M3 oublier la `version` ;
M4 intervertir les deux montants à l'audit ; M5 retirer `product_id` de la lecture de l'entrée ; M6 bouton sur la ligne « En
vigueur » ; M7 `NOT_TODAY` sans relire l'article. Leur test : M1 et M5, `…ordre_des_refus` ; M2, `…recalcule_le_miroir` ; M3,
`…change_le_seul_montant_du_jour` ; M4, `audit_du_remplacement…` ; M6 et M7, `ProductPricesDialog.test.ts`.

## Recette visuelle

Base de démonstration, thème clair, `kesh-gate-logs/`, jointes au Dev Agent Record et au prompt de revue : (1) comptable, prix
passé, du jour et futur ; (2) administrateur, mêmes prix ; (3) panneau ouvert, puis en allemand, italien et anglais ; (4) montant
ambigu ; (5) réussite ; (6) conflit ; (7) refus « pas daté d'aujourd'hui ».

## Modules et taille

**Quatre modules**, pas de découpage : `kesh-db` (`errors.rs`, `repositories/products.rs`,
`repositories/vat_recoding.rs` : `match` sans joker sur `DbError`), `kesh-api` (`errors.rs`, `lib.rs`,
`audit_labels.rs`, `routes/products.rs`), `kesh-i18n` (quatre catalogues), frontend `features/products`
(`ProductPricesDialog.svelte`, `products.api.ts`, `products.types.ts`). Petite story : environ 200 lignes de production.

## Tâches

- [x] **T0** Reporter les réponses à Q1 et Q2 ; relire les prémisses ; recompter les totaux.
- [x] **T1** Dépôt : erreur, `replace_price`, tests (AC-1, 2, 4). Liste des mutations en tête du module ; doc-comment de
  `ProductPriceTodayLocked`.
- [x] **T2** API : corps, handler, route, erreur, audit, gardes, compte de `securite.tex`, commentaires de `lib.rs`, d'`errors.rs`
  et de `may_rewrite_prices` (AC-1 à AC-7).
- [x] **T3** Textes (AC-14), puis écran et en-tête « Droits » du composant (AC-8 à AC-13).
- [x] **T4** Manuels et guide (AC-15) ; chercher les restes : `corrige un prix`, `le remplace`, `TODAY_LOCKED`, `s'allonger`.
- [x] **T5** E2E, mutations, recette, contrôles ciblés. Gate complet et E2E complet à l'orchestrateur (dépôt de `kesh-db`).

**Notes.** Modèle : `remove_price`, avec l'acteur d'`add_price`. Un `UPDATE` de la ligne, non un `DELETE` suivi d'un `INSERT` :
l'`id` changerait. Pas de `may_rewrite` : la route borne le rôle, le dépôt juge la date. `refuser()` met aujourd'hui
`VALIDATION_ERROR` sous le champ de l'ajout : le geste neuf a son propre champ ; `relire` et `reinitialiser` ferment les deux
panneaux.

## Hors périmètre et angles morts assumés

- Remplacer un prix futur : l'administrateur le retire puis l'ajoute. Changer une date, saisir un motif : non.
- **Facture établie le jour même avant le remplacement** : elle garde l'ancien prix, que l'historique ne montre plus ; le journal
  d'audit a les deux montants. C'est la limite de #1855, étendue par G1 à tout jour (Q2).
- **Minuit pendant l'attente du verrou** : le jour se lit avant la transaction ; un remplacement parti à 23:59:59 peut s'appliquer au
  prix de la veille. Tracé, sans effet sur une facture : non codé.
- **`product_prices.csv`** : `created_at` d'une entrée remplacée reste la date de sa saisie.
- **Offres et commandes** (remarque de Guy, 2026-12-10) : si Kesh en gère un jour, chacune devra figer son prix.

- **Minuit pendant un remplacement ouvert** (revue P2, N1) : si le jour change et qu'un ajout est refusé, le panneau reste sur l'entrée
  de la veille. Le serveur refuse alors le remplacement (`PRODUCT_PRICE_NOT_TODAY`) : rien n'est écrit. Assumé.
- **Montant montré avant la relecture** (revue P2, N2) : c'est la saisie envoyée et acceptée, non la réponse du serveur. La relecture,
  aussitôt après, montre le montant enregistré. Assumé.

## Décisions du Project Lead (2026-12-30)

- **Q1** — une clé d'API `read-write` peut remplacer le prix du jour : **oui**.
- **Q2** — #1855 : un comptable peut remplacer un prix déjà repris sur une facture validée du jour ; la limite est **acceptée**,
  écrite au manuel, et l'issue se ferme avec la PR qui porte la story.

## Notes de version

- Le prix d'un article daté d'aujourd'hui se corrige par le bouton **Remplacer** de la fenêtre *Prix*, pour l'administrateur et le
  comptable. Les factures déjà établies gardent leur prix ; le journal d'audit inscrit l'ancien et le nouveau montant.
- Pour les intégrations : `PUT /api/v1/products/{id}/prices/{priceId}` remplace le prix du jour ; code d'erreur neuf,
  `409 PRODUCT_PRICE_NOT_TODAY`.

## Dev Agent Record

**Modèle** : Opus. **Base** : `be5f3a805`. **Commits** : T0 `e260ca4b1`, T1 `2f084bc4c`, T2 `18da11aaf`, T3 `85c5f4791`,
T4 `4e38cd811`, T5 `0e1ddf230`, puis celui de cette fiche. Rien n'est poussé.

**Rouges d'abord** : T1, 4 tests sur 4 ; T2, 8 sur 9 (le neuvième, `cle_read_refusee_sur_les_quatre_gestes`, passe déjà : le
middleware refuse avant la route) ; T3, 16.

**Contrôles joués au dernier commit de code (`0e1ddf230`)** :

- `cargo fmt --check` et `cargo clippy --workspace --all-targets -D warnings` : verts ;
- `kesh-db --lib` et `kesh-i18n` : 704 passés ; `kesh-api --lib` et dix binaires (`products_price_rights_e2e`,
  `products_dated_prices_e2e`, `idor_multi_tenant_e2e`, `audit_route_registry`, `audit_acteur_garde`, `textes_coherents`,
  `mcp_matrice_manuel`, `configuration_transmise`, `dates_bornes_e2e`, `kf004_no_op_e2e`) : 1535 passés, 6 ignorés ;
- frontend : `check` 0 erreur, `lint-i18n-ownership` vert, `test:unit` 13961 passés (733 fichiers), `build` vert ;
- E2E ciblé, `product-dated-prices.spec.ts` et `products.spec.ts` : 15 passés, axe compris.

**Mutations** M1 à M7, chacune rouge, l'arbre rétabli après chacune : M1 et M5 `…ordre_des_refus` ; M2 `…recalcule_le_miroir` ;
M3 `…change_le_seul_montant_du_jour` et `…concurrent_un_seul_passe` ; M4 `audit_du_remplacement_porte_les_deux_montants` ; M6 et
M7, deux tests chacune de `ProductPricesDialog.test.ts`.

**Non joués ici** : le gate complet et l'E2E complet, à l'orchestrateur. Les PDF ne sont pas régénérés ; les deux manuels
compilent (`xelatex`, hors de l'arbre).

**Recette visuelle** : dix captures, `kesh-gate-logs/e70/70-1b-4/captures/`, prises en développement sur données inventées. Le
refus « pas daté d'aujourd'hui » vient du serveur ; seul le jour lu par la page a été reculé d'un jour. La recette a corrigé un
défaut : l'étiquette « Nouveau prix » touchait le champ, elle passe au-dessus.

**Écarts à la fiche** :

- `sitesTotal` : 7265 → 7272 ; règles du manuel neuves R4741 et R4742, R3492 retirée (numéro non réemployé) ;
- `NOT_TODAY` suivi d'une relecture en échec : l'écran dit le motif du refus **et** « réessayez » ;
- le montage commun de deux tests de `products_dated_prices_e2e.rs` a été déplacé par un script, puis le diff relu en entier.

**Revue P1 (0/0/0/5), remédiée à `a609f81c1`**, cinq constats confirmés au code, aucun réfuté :

- **L1** : le montant remplacé se pose au tableau avant la relecture ; si elle échoue, l'ancien ne reste pas affiché en vigueur.
- **L2** : un geste, réussi ou refusé, ne vide que sa zone. Deux exceptions : l'article archivé ferme le panneau, et la date
  d'ajout proposée d'office suit le jour relu.
- **L3** : `PRODUCT_PRICE_TODAY_LOCKED` ne vient que du `PUT` de l'article, et l'écran écrit son propre message. Le texte ne nomme
  plus de bouton, dans les quatre langues : **écart au tableau § Textes**. Le guide ne le cite pas.
- **L4** : le conflit sans relecture exige un message vide.
- **L5** : les captures dataient d'après la première correction, qui ne suffisait pas : l'anneau de focus mordait encore
  l'étiquette. Marge ajoutée, aux deux champs de l'ajout aussi ; ceux-ci et leur bouton tiennent maintenant sur une ligne.

Six tests rouges avant le correctif ; six mutations (L1, L4, quatre pour L2), chacune rouge. Contrôles à `a609f81c1` : fmt et
clippy workspace verts ; `kesh-i18n`, `kesh-api --lib` et six binaires 1456 passés, 6 ignorés ; frontend `check` 0 erreur,
`lint-i18n-ownership` et `build` verts, `test:unit` 13968 passés ; E2E ciblé 15 passés ; les dix captures refaites.

**Défaut voisin, corrigé à `d5b8f03e2`** (antérieur à la story, entré à la demande de l'orchestrateur) : après un retrait réussi dont
la relecture échoue, la ligne retirée restait affichée ; elle s'ôte maintenant avant la relecture. Test rouge avant, vert après.
Contrôles à ce commit : `check` 0 erreur, `lint-i18n-ownership` et `build` verts, `test:unit` 13969 passés, E2E ciblé 15 passés.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-10 | Esquisse (`62ed77061`, branche `story/70-1b-4-remplacer-prix-du-jour`), statut `drafted`. |
| 2026-12-29 | Fiche complétée et relue au code à `112003d48` ; clés d'API refusées dans cette version. |
| 2026-12-29 | **Validation P1 (Sonnet) 0/0/1/9, remédiée**, aucun constat réfuté. M1 : compte des routes de `securite.tex` prévu. L1, L2 : ordre des refus. L3, L4 : phrases du manuel nommées, chacune dite une fois. L5 : test de l'échec d'audit. L6 : portée du test concurrent. L7 : focus. L8 : texte de `NOT_TODAY`. L9 : source de G1, **citée autrement que proposé** : la ligne 78 du fichier d'epic avait été écrite avec cette fiche ; l'esquisse du 2026-12-10 est la source datée. S2 à S5 adoptées ; S1 suivie **comme proposition**, Q1 reste ouverte. Fiche reposée sur `402748aff`, qui a déjà corrigé la version fausse de `securite.tex`. Décisions F, AC et mutations renumérotés. |
| 2026-12-29 | **Validation P2 (Opus) 0/0/1/9, remédiée**, aucun constat réfuté. M1 : la marche à suivre dit de nouveau que l'administrateur corrige un autre prix. L1 : règle du montant identique retirée, avec son test. L2 à L9 : focus, comptes de la garde, `vat_recoding.rs`, tests et mutations nommés, paragraphe « Si Guy refuse », commentaires à corriger, allemand, numéros de règle. Retirés aussi : `zurich_replace_ete`, capture de Consultation. Q1 et Q2 restent ouvertes. |
| 2026-12-29 | **Validation P3 ciblée (Sonnet) 0/0/0/2, corrigée, validation terminée.** L1 : le montant identique a son test. L2 : « Si Guy refuse » nomme le chapitre de mise à jour. Texte seul, vérifié par `grep`, sans passe de plus. Tendance au-dessus de LOW : 1, 1, 0. Q1 et Q2 attendent Guy. |
| 2026-12-30 | **Développement ouvert.** Q1 et Q2 : oui (Guy). Prémisses relues à `be5f3a805`, qui porte les loyers et la 0.33.0 : aucune ne change le périmètre. Écarts : `sitesTotal` part de 7265 (non 7240) ; les numéros de règle neufs partent de R4741 (non R3508) ; `securite.tex` n'a plus de paragraphe « Les prix datés des articles », sa règle est la ligne R4730 du tableau « Ce qui est fermé à toute clé », qui se corrige à sa place. Comptes de la garde des routes confirmés (221, 229, 191, 234). |
| 2026-12-30 | **Développement terminé, statut `review`.** T1 à T5 faits, sept mutations rouges, contrôles ciblés verts (Dev Agent Record). Gate complet et E2E complet à l'orchestrateur. |
| 2026-12-30 | **Revue P1, complète : 0/0/0/5, remédiée en un lot (`a609f81c1`)**, aucun constat réfuté. Écart neuf : le texte de `error-product-price-today-locked` (L3). Reste la passe ciblée sur ce commit. |
| 2026-12-30 | **Retrait dont la relecture échoue** : la ligne retirée ne reste plus affichée (`d5b8f03e2`). La passe ciblée porte sur `a609f81c1` et ce commit. |
| 2026-12-30 | **Revue P2, ciblée (Haiku) : 0/0/0/2, revue terminée.** Les deux sont des cas rares sans écriture fausse, déclarés angles morts. Au-dessus de LOW : 0, 0. Gate complet et E2E complet en cours sur `2776f1a1d` ; depuis, seule la fiche change. |
| 2026-12-31 | **Gate complet et E2E complet, story `done`.** `gate-ci` 12022 verts, 0 échec ; frontend vert ; E2E 1061 verts, 28 sautés, 8 échecs : les sept de la KF-029, et `invoice-vat-codes.spec.ts:266`, `page.goto('/login')` interrompu par `?reason=session_expired`, message de la KF-077 (#2225) dans un autre fichier que les siens. Le test ne touche pas le prix des articles ; il se rejoue au gate de la ligne réunie. |
