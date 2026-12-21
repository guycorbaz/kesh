# Story 111-1 : la facture fournisseur refuse une ligne hors plafonds, sans jamais paniquer

Status: drafted

*Fiche rédigée le 2026-12-20, `bmad-create-story`. Epic 111, **sans migration**. Issue **#825** (P2 : erreur 500 / arrêt de la requête ; usage réel : factures fournisseur et pain.001). Code lu sur `kesh-rel0280` (branche de la 0.28.0). Commits : `refs #825`, aucun mot-clé de fermeture.*

## Décision de Guy (2026-12-20)

La facture fournisseur prend **les mêmes plafonds que la facture client** : `MAX_QUANTITY` (10^6), `MAX_UNIT_PRICE` (10^9), `MAX_LINE_TOTAL` (10^12), `crates/kesh-api/src/routes/limits.rs:13-24`. Refus **400** au-delà, jamais de panique. Les bornes se **partagent** entre les deux chemins : une seule définition des tests, pas de recopie. **Aucune limite du nombre de lignes** (une commande peut compter plus de 200 lignes, par exemple pour reconstituer un stock). **Refus 400 clair quand le total de la facture dépasse ce que la base enregistre**, par addition contrôlée (`checked_add`) : garde technique, non limite métier (Q1).

## Story

En tant qu'utilisateur qui saisit ou complète une facture fournisseur, je veux qu'une quantité, un prix ou un total de ligne démesuré soit refusé par un message clair, afin que Kesh ne plante pas et n'enregistre jamais un montant tronqué.

## Preuve au code (la prémisse est vraie)

- `grep -nE "MAX_QUANTITY|MAX_UNIT_PRICE|MAX_LINE_TOTAL|checked_mul"` ne rend, côté API, que `routes/invoices.rs:578-604` (facture client) et `routes/products.rs:238` ; **aucun site fournisseur**. `routes/supplier_invoices.rs` n'importe que `MAX_DECIMAL_SCALE`, `MAX_VAT_RATE_SCALE` (`:36-38`).
- Les multiplications `quantité × prix` du chemin fournisseur ont **changé de lieu** depuis l'issue (lignes 400/426 périmées). Sites actuels, tous non contrôlés : `kesh-core/src/accounting/purchase.rs:60` (`purchase_line_total`, dont le doc `:45` renvoie à #825) et `kesh-db/src/repositories/supplier_invoices.rs:413` (`line.quantity * line.unit_price <= 0` dans `purchase_lines_form`, **avant** `purchase_line_total` : c'est ce site qui panique le premier). `Decimal * Decimal` panique au dépassement (~7,9·10^28).
- **Un seul point d'entrée en production** : `to_new_supplier_invoice` (`routes/supplier_invoices.rs:573`), commun à `POST /supplier-invoices`, `PUT` du brouillon (`:902`) et `POST /imported-supplier-invoices/{id}/complete` (`imported_supplier_invoices.rs:~352`, qui appelle ensuite `purchase_lines_form` `:356`). Les imports bancaires/QR ne produisent pas de ligne : `staging.amount` est borné par `amount_max()` (`kesh-db/src/entities/imported_supplier_invoice.rs:253-254`). Un document sans QR a `amount = None` : seules les lignes saisies comptent, donc le plafond suffit.
- Les sommes en aval (TVA : `line_vat_amount` `kesh-core/src/accounting/vat.rs:56`, `purchase_invoice_totals` `purchase.rs:~90`, `generate_purchase_journal_lines` `supplier_invoices.rs:~152`) multiplient `line_total × taux` : sûres tant que `line_total ≤ 10^12`.
- **Aucun plafond du nombre de lignes** côté fournisseur, et **il n'en vient pas** (décision de Guy, Q1 ; la facture client garde `MAX_LINES = 200`, `invoices.rs:62`, refus `:753`, **inchangée**). Conséquence : le raisonnement du doc-comment de `limits.rs:20-22` (« Σ `line_total` sur N ≤ `MAX_LINES` lignes tient dans `DECIMAL(19,4)` ») ne vaut **que pour la facture client** ; côté fournisseur, la somme n'est plus bornée par construction et se contrôle (Q1, AC7). Ce qui se stocke est le **TTC** : `supplier_invoices.total_amount DECIMAL(19,4)` « = TTC (Σ HT + Σ TVA) » (`migrations/20260628000001_supplier_invoices.sql:17` et `:35`), calculé par `purchase_invoice_totals` (`kesh-db/src/repositories/supplier_invoices.rs:165`) ; le taux de TVA va jusqu'à 100 (`taux de TVA hors bornes (0-100)`), donc **TTC ≤ 2 × HT**. `purchase_invoice_totals` somme par `.sum()` (`purchase.rs:96-107`), qui panique au dépassement de `Decimal`.
- Le frontend (`supplier-invoice-form.ts`) calcule en `Big` (pas de dépassement) et ne porte aucun plafond : il affichera le 400 du serveur (voir T5).

## Questions pour Guy

- **Q1 — nombre de lignes : tranché par Guy le 2026-12-20, pas de limite.** Motif : une commande peut, dans des cas rares, compter plus de 200 lignes (reconstitution de stock). Ce qui reste à protéger est le **total de la facture**, qui doit tenir dans la colonne : **accepté par Guy le 2026-12-20** (garde technique contre l'erreur de base, non limite métier : aucune facture réelle n'en approche) : refuser par un 400 clair (« total de la facture trop élevé ») une facture dont le total dépasse le plafond de total, calculé par `checked_add`, au lieu de l'erreur de base (500). La taille du corps de la requête borne de toute façon le nombre de lignes.
- **Q3 — valeur du plafond de total : choix de l'orchestrateur, à confirmer par Guy.** `MAX_SUPPLIER_INVOICE_TOTAL` = **10^14** (100 000 milliards), porté sur le **TTC** calculé par `purchase_invoice_totals`. Dérivation : la colonne `DECIMAL(19,4)` s'arrête à 10^15 (exclu) ; la TVA peut doubler le HT (taux jusqu'à 100 %), donc un plafond posé sur le HT à 10^15 laisserait un TTC hors colonne ; 10^14 sur le TTC garde **un facteur dix** sous la colonne, pour les agrégats (soldes, `SUM` des rapports) qui additionnent des factures, et reste **cent fois** le plafond d'une ligne (10^12 : cent lignes au maximum tiennent encore). Recommandation : 10^14. Variante : 10^15 sur le TTC (limite de la colonne, sans marge pour les agrégats). Question n° 7 de `questions-guy.md`.
- **Q2 — pièce déjà enregistrée au-delà d'un plafond.** Un brouillon ou une pièce importée dont une ligne dépasse déjà un plafond (possible entre 10^12 et 10^15) serait refusé à sa prochaine sauvegarde. Recommandation : **ne pas coder** (cas rare, ne fausse pas les comptes) ; une phrase au manuel. (Question n° 3 de `questions-guy.md`, encore ouverte.)

## Coordination avec l'Epic 85 (contributeur)

L'Epic 85 modifie `routes/supplier_invoices.rs` (code TVA par ligne) et `imported_supplier_invoices.rs`. La forme de T2 et T3 lui a été envoyée le 2026-12-20. **Prévenir l'agent du contributeur avant le premier commit de code, et si la forme change à la validation** ; si l'Epic 85 est déjà dans `main`, partir de son code, sinon le second arrivé résout.

## Critères d'acceptation

- **AC1** — `POST /supplier-invoices` avec une quantité > 10^6, un prix > 10^9, ou `quantité × prix` > 10^12 rend **400 `VALIDATION_ERROR`** : « Ligne N : quantité trop élevée », « prix unitaire trop élevé », « total de ligne trop élevé » (mêmes textes que la facture client), rien d'écrit. Valeurs limites **acceptées** : exactement 10^6, 10^9, 10^12.
- **AC2** — mêmes refus par `PUT` du brouillon et par `POST …/complete` d'une pièce importée (même fonction, un seul test d'unité sur la fonction + un test de route par chemin).
- **AC3** — aucune panique : quantité et prix valant `79228162514264337593543950335` (max `Decimal`) → 400, pas d'arrêt du processus. Même résultat par appel direct à `purchase_lines_form` / `purchase_line_total` (défense en profondeur, T3).
- **AC4** — l'ordre des refus d'une ligne fournisseur est : échelle quantité, échelle prix, échelle TVA (existant, `:581-596`), **puis bornes** (quantité, prix, total de ligne), puis le total de la facture (AC7), puis le reste (échéance, coordonnées). La ligne et le champ sont nommés.
- **AC5** — la facture client ne change pas : ses tests existants restent verts sans modification d'assertion, **y compris l'ordre de ses refus** (positivité, échelle, plafond, dans l'ordre actuel de `invoices.rs:566-610` : voir T2, une fonction par borne, appelées au même endroit qu'aujourd'hui). Un test combine deux défauts (quantité au-delà du plafond **et** prix négatif ; refus attendu « quantité trop élevée ») pour figer l'ordre.
- **AC6** — le manuel dit les plafonds, l'absence de limite du nombre de lignes et le refus d'un total trop élevé (§ Manuel).
- **AC7 — total de la facture (Q1, Q3).** Sur les **trois chemins** (`POST /supplier-invoices`, `PUT` du brouillon, `POST …/complete`), une facture dont le **TTC** (Σ HT + Σ TVA par ligne, calculé par la seule définition `purchase_invoice_totals`, additions par `checked_add`) dépasse **10^14** rend **400 `VALIDATION_ERROR`** « total de la facture trop élevé », **avant toute écriture** (ni brouillon, ni écriture, ni modification de l'existant) ; une addition qui déborde `Decimal` rend le même refus (jamais une panique). Valeur limite **acceptée** : TTC exactement 10^14 (cent lignes à 10^12, TVA nulle). Valeur limite refusée : 10^14 + 0,01. **Aucune limite du nombre de lignes** : une facture de 201 lignes (et de 1001) à petits montants est **acceptée**, ce qui prouve l'absence de `MAX_LINES` fournisseur. Le plafond porte sur le TTC : un HT de 6·10^13 à TVA 100 % (TTC 1,2·10^14) est refusé.

## Tâches (tests d'abord)

- [ ] **T0** — Recompter à l'étape 0 : `grep -rnE "quantity \* |unit_price \*" crates --include=*.rs` hors tests ; confirmer que seuls `purchase.rs:60`, `supplier_invoices.rs:413` et `invoices.rs:603` multiplient. Relever les appelants de `purchase_lines_form`/`purchase_line_total` (seed, tests) **et de `purchase_invoice_totals`** (`.sum()` à rendre contrôlé, AC7) et les écrire au Change Log.
- [ ] **T1 — Tests rouges** : `kesh-api/tests/supplier_invoice_draft_e2e.rs` (montage `corps`, `envoyer` existants) : un test par plafond de ligne (3), un par valeur limite acceptée, `PUT`, `complete` ; **total de la facture (AC7)** : refus à 10^14 + 0,01, valeur limite 10^14 acceptée, TTC avec TVA (6·10^13 à 100 %) refusé, sur `POST`, `PUT` et `complete`, rien d'écrit après le refus ; **absence de limite** : 201 lignes (et 1001) à petits montants acceptées ; unité sur les fonctions partagées (une par borne) ; test d'ordre de la facture client (AC5) ; `kesh-core` : `purchase_line_total(MAX, MAX)` rend une erreur, ne panique pas (doctest compris), et le calcul des totaux rend une erreur (non une panique) quand `Σ` déborde `Decimal` ; `kesh-db` : `purchase_lines_form` avec `Decimal::MAX` rend une erreur.
- [ ] **T2 — Bornes partagées** : extraire de `invoices.rs:578-610` **une fonction par borne** dans `routes/limits.rs` (p. ex. `check_quantity_max(index, quantity)`, `check_unit_price_max(index, unit_price)`, `check_line_total_max(index, quantity, unit_price)`, cette dernière faisant le produit par `checked_mul`), qui portent les comparaisons et les trois messages. `invoices.rs::validate_line` les appelle **chacune au même endroit qu'aujourd'hui** (le plafond de quantité après l'échelle de la quantité, celui du prix après l'échelle du prix, le total en dernier : l'ordre de ses refus ne change pas, AC5) ; `to_new_supplier_invoice` les appelle après la boucle d'échelle (`:581-596`), dans l'ordre quantité, prix, total. **Aucun `MAX_LINES` fournisseur** : ni constante, ni contrôle du nombre de lignes. **Plafond de total** : constante `MAX_SUPPLIER_INVOICE_TOTAL` (10^14, Q3) dans `limits.rs` ; le contrôle (AC7) appelle la seule définition `purchase_invoice_totals` (rendue **contrôlée** : `checked_add` pour HT, TVA et TTC, `Result`/`Option` au lieu de `.sum()` ; les appelants `create_draft_in_tx`, `update_draft_in_tx`, `generate_purchase_journal_lines` et le contrôle `AMOUNT_MISMATCH` de la complétion en sont relevés au T0 et traitent l'erreur en refus 400), puis compare le TTC au plafond, **dans `to_new_supplier_invoice`** (donc sur les trois chemins, avant toute écriture). Mettre à jour le doc-comment de `limits.rs:20-22` (le raisonnement `N ≤ MAX_LINES` ne vaut que pour la facture client).
- [ ] **T3 — Défense en profondeur** : `purchase_line_total` (`kesh-core`) utilise `checked_mul` ; son erreur devient une énumération (`NotInCentimes { line_total }`, `OutOfRange`) ; `purchase_lines_form` (`:413`) remplace le `*` par `checked_mul` et rend un refus 400 pour `OutOfRange` (variante `DbError` dédiée mappée dans `kesh-api/src/errors.rs`, code stable, message dans les quatre locales) — **seul chemin non couvert par les bornes de route** (appel direct). Mettre à jour le doc-comment de `purchase.rs:45` (retirer « c'est #825 »).
- [ ] **T4** — Passer les tests au vert ; gate complet (touche `kesh-db`).
- [ ] **T5 — Écran** : le formulaire fournisseur affiche déjà l'erreur serveur de la ligne ; vérifier à la recette qu'un total démesuré saisi montre le message, sans plafond écrit dans le formulaire (le serveur fait foi).
- [ ] **T6 — Manuel** (§ Manuel), grep du symptôme (`\b10\^?12\b`, « trop élevé », `MAX_LINES`, « 200 lignes » : **aucune trace d'un plafond du nombre de lignes fournisseur** ne doit rester dans les fiches, le code, le manuel ni le guide de l'API).

## Mutations (production)

- **M1** — retirer la comparaison du total de ligne dans la fonction partagée → rouge : test du total (AC1) côté client **et** fournisseur.
- **M2** — retirer l'appel dans `to_new_supplier_invoice` → rouges AC1/AC2 (saisie, `PUT`, `complete`).
- **M3** — remplacer `checked_mul` par `*` dans `purchase_line_total` → rouge AC3 (panique).
- **M4** — comparer `>=` au lieu de `>` → rouge de la valeur limite acceptée.
- **M5** — retirer le contrôle du total de la facture (AC7) dans `to_new_supplier_invoice` → rouges du refus à 10^14 + 0,01, sur `POST`, `PUT` et `complete`.
- **M6** — comparer le **HT** au lieu du TTC → rouge du cas « 6·10^13 à TVA 100 % ».
- **M7** — ajouter un plafond du nombre de lignes (par exemple 200) → rouge du test des 201 lignes acceptées.
- **M8** — remettre `.sum()` à la place de `checked_add` dans `purchase_invoice_totals` → rouge du test de débordement (panique au lieu d'un refus).
- **M9** — regrouper les bornes de ligne en un seul appel placé après le contrôle du prix côté facture client → rouge du test d'ordre (AC5).

## Manuel

**Les plafonds de la facture client ne figurent nulle part au manuel** (relevé : `git grep -nE "trop élev|1 000 000|million|lignes au plus" -- docs/manual/fr docs/api-external.md` ne rend, côté facture, que `facturation.tex:108` « de 1 à 200 lignes » et `:268`). C'est une règle visible partagée, qui **s'écrit une fois**, `.tex` seulement :
- **`facturation.tex`, « Règles et limites »** (près de `:108`), avec marqueur `% R<n>` (relever le plus haut sur toutes les refs) : les trois plafonds d'une ligne (quantité 10^6, prix unitaire 10^9, total de ligne 10^12), communs aux deux factures, et le refus (« quantité trop élevée », « prix unitaire trop élevé », « total de ligne trop élevé », ligne et champ nommés) ;
- **`factures-fournisseurs-et-paiements.tex`** (près du § « Une ligne se saisit au centime », `:104`) : renvoi par `\ref` aux plafonds ci-dessus, sans les redire ; puis, propres à la facture fournisseur : **pas de limite du nombre de lignes** (à la différence de la facture client, 200 lignes) ; une facture dont le **total TTC** dépasse 10^14 est refusée (« total de la facture trop élevé ») ; une pièce ou un brouillon déjà enregistré au-delà d'un plafond de ligne est refusé à sa prochaine sauvegarde (Q2).
Guide de l'API (`docs/api-external.md`) : les quatre messages du 400 de `POST /supplier-invoices` (trois plafonds de ligne, total de la facture) ; l'absence de limite du nombre de lignes. Contrôle : PDF aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), « trop élevé ».

## Modules touchés (4, sous la borne de cinq)

`kesh-core` (purchase.rs ; totaux contrôlés), `kesh-db` (supplier_invoices.rs, errors.rs), `kesh-api` (routes/limits.rs, invoices.rs, supplier_invoices.rs, errors.rs), `kesh-i18n` (message de T3). Frontend : aucun code, recette seulement.

## Notes de version

Facture fournisseur : une quantité, un prix ou un total de ligne au-delà des plafonds de la facture client est refusé par un message clair (jusqu'ici, un montant démesuré pouvait faire échouer la requête) ; une facture dont le total dépasse 10^14 est refusée de même (« total de la facture trop élevé »). Le nombre de lignes d'une facture fournisseur n'est pas limité. Les plafonds de ligne et de total sont décrits au manuel d'utilisation. Ajout de refus à des valeurs absurdes : `c`.

## Recette visuelle

Captures (hors dépôt, `kesh-gate-logs/e111/`) : saisie d'une ligne à total démesuré, message du serveur sous la ligne.

## Change Log

- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 2 LOW (V1-111-1-1 à V1-111-1-5) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `limits.rs:20-22` (raisonnement `N ≤ MAX_LINES`), migration `20260628000001_supplier_invoices.sql:17` et `:35` (`total_amount` = TTC, `DECIMAL(19,4)`), `purchase.rs:96-107` (`.sum()`, qui panique), `invoices.rs:566-610` (refus entrelacés). Corrigé : AC7 (total de la facture, trois chemins, 201 lignes acceptées), T1/T2/T6, mutations M5 à M9, plafond de total sur le **TTC** à 10^14 (**choix de l'orchestrateur, à confirmer par Guy**, Q3 ; question n° 7 de `questions-guy.md`), `MAX_LINES` retiré de T2, une fonction par borne pour garder l'ordre des refus de la facture client (AC5), manuel (plafonds écrits une fois à `facturation.tex`, renvoi côté fournisseur), note de version, `questions-guy.md` Q2 marquée tranchée.
