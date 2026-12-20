# Story 111-1 : la facture fournisseur refuse une ligne hors plafonds, sans jamais paniquer

Status: drafted

*Fiche rédigée le 2026-12-20, `bmad-create-story`. Epic 111, **sans migration**. Issue **#825** (P2 : erreur 500 / arrêt de la requête ; usage réel : factures fournisseur et pain.001). Code lu sur `kesh-rel0280` (branche de la 0.28.0). Commits : `refs #825`, aucun mot-clé de fermeture.*

## Décision de Guy (2026-12-20)

La facture fournisseur prend **les mêmes plafonds que la facture client** : `MAX_QUANTITY` (10^6), `MAX_UNIT_PRICE` (10^9), `MAX_LINE_TOTAL` (10^12), `crates/kesh-api/src/routes/limits.rs:13-24`. Refus **400** au-delà, jamais de panique. Les bornes se **partagent** entre les deux chemins : une seule définition des tests, pas de recopie.

## Story

En tant qu'utilisateur qui saisit ou complète une facture fournisseur, je veux qu'une quantité, un prix ou un total de ligne démesuré soit refusé par un message clair, afin que Kesh ne plante pas et n'enregistre jamais un montant tronqué.

## Preuve au code (la prémisse est vraie)

- `grep -nE "MAX_QUANTITY|MAX_UNIT_PRICE|MAX_LINE_TOTAL|checked_mul"` ne rend, côté API, que `routes/invoices.rs:578-604` (facture client) et `routes/products.rs:238` ; **aucun site fournisseur**. `routes/supplier_invoices.rs` n'importe que `MAX_DECIMAL_SCALE`, `MAX_VAT_RATE_SCALE` (`:36-38`).
- Les multiplications `quantité × prix` du chemin fournisseur ont **changé de lieu** depuis l'issue (lignes 400/426 périmées). Sites actuels, tous non contrôlés : `kesh-core/src/accounting/purchase.rs:60` (`purchase_line_total`, dont le doc `:45` renvoie à #825) et `kesh-db/src/repositories/supplier_invoices.rs:413` (`line.quantity * line.unit_price <= 0` dans `purchase_lines_form`, **avant** `purchase_line_total` : c'est ce site qui panique le premier). `Decimal * Decimal` panique au dépassement (~7,9·10^28).
- **Un seul point d'entrée en production** : `to_new_supplier_invoice` (`routes/supplier_invoices.rs:573`), commun à `POST /supplier-invoices`, `PUT` du brouillon (`:902`) et `POST /imported-supplier-invoices/{id}/complete` (`imported_supplier_invoices.rs:~352`, qui appelle ensuite `purchase_lines_form` `:356`). Les imports bancaires/QR ne produisent pas de ligne : `staging.amount` est borné par `amount_max()` (`kesh-db/src/entities/imported_supplier_invoice.rs:253-254`). Un document sans QR a `amount = None` : seules les lignes saisies comptent, donc le plafond suffit.
- Les sommes en aval (TVA : `line_vat_amount` `kesh-core/src/accounting/vat.rs:56`, `purchase_invoice_totals` `purchase.rs:~90`, `generate_purchase_journal_lines` `supplier_invoices.rs:~152`) multiplient `line_total × taux` : sûres tant que `line_total ≤ 10^12`.
- **Aucun plafond du nombre de lignes** côté fournisseur (la facture client : `MAX_LINES = 200`, `invoices.rs:62`, refus `:753`). `Σ line_total` doit tenir dans `DECIMAL(19,4)` (~10^15) : voir Q1.
- Le frontend (`supplier-invoice-form.ts`) calcule en `Big` (pas de dépassement) et ne porte aucun plafond : il affichera le 400 du serveur (voir T5).

## Questions pour Guy

- **Q1 — nombre de lignes : tranché par Guy le 2026-12-20, pas de limite.** Motif : une commande peut, dans des cas rares, compter plus de 200 lignes (reconstitution de stock). Ce qui reste à protéger est le **total de la facture**, qui doit tenir dans `DECIMAL(19,4)` : **accepté par Guy le 2026-12-20** (garde technique contre l'erreur de base, non limite métier : aucune facture réelle n'en approche) : refuser par un 400 clair (« total de la facture trop élevé ») une facture dont la somme des lignes dépasse un plafond de total, calculée par `checked_add`, au lieu de l'erreur de base (500). La taille du corps de la requête borne de toute façon le nombre de lignes.
- **Q2 — pièce déjà enregistrée au-delà d'un plafond.** Un brouillon ou une pièce importée dont une ligne dépasse déjà un plafond (possible entre 10^12 et 10^15) serait refusé à sa prochaine sauvegarde. Recommandation : **ne pas coder** (cas rare, ne fausse pas les comptes) ; une phrase au manuel.

## Coordination avec l'Epic 85 (contributeur)

L'Epic 85 modifie `routes/supplier_invoices.rs` (code TVA par ligne) et `imported_supplier_invoices.rs`. La forme de T2 et T3 lui a été envoyée le 2026-12-20. **Prévenir l'agent du contributeur avant le premier commit de code, et si la forme change à la validation** ; si l'Epic 85 est déjà dans `main`, partir de son code, sinon le second arrivé résout.

## Critères d'acceptation

- **AC1** — `POST /supplier-invoices` avec une quantité > 10^6, un prix > 10^9, ou `quantité × prix` > 10^12 rend **400 `VALIDATION_ERROR`** : « Ligne N : quantité trop élevée », « prix unitaire trop élevé », « total de ligne trop élevé » (mêmes textes que la facture client), rien d'écrit. Valeurs limites **acceptées** : exactement 10^6, 10^9, 10^12.
- **AC2** — mêmes refus par `PUT` du brouillon et par `POST …/complete` d'une pièce importée (même fonction, un seul test d'unité sur la fonction + un test de route par chemin).
- **AC3** — aucune panique : quantité et prix valant `79228162514264337593543950335` (max `Decimal`) → 400, pas d'arrêt du processus. Même résultat par appel direct à `purchase_lines_form` / `purchase_line_total` (défense en profondeur, T3).
- **AC4** — l'ordre des refus d'une ligne fournisseur est : échelle quantité, échelle prix, échelle TVA (existant, `:581-596`), **puis bornes** (quantité, prix, total), puis le reste (échéance, coordonnées). La ligne et le champ sont nommés.
- **AC5** — la facture client ne change pas : ses tests existants restent verts sans modification d'assertion (la logique de bornes est extraite, non réécrite).
- **AC6** — le manuel dit les plafonds et le refus (§ Manuel).

## Tâches (tests d'abord)

- [ ] **T0** — Recompter à l'étape 0 : `grep -rnE "quantity \* |unit_price \*" crates --include=*.rs` hors tests ; confirmer que seuls `purchase.rs:60`, `supplier_invoices.rs:413` et `invoices.rs:603` multiplient. Relever les appelants de `purchase_lines_form`/`purchase_line_total` (seed, tests) et les écrire au Change Log.
- [ ] **T1 — Tests rouges** : `kesh-api/tests/supplier_invoice_draft_e2e.rs` (montage `corps`, `envoyer` existants) : un test par plafond (3), un par valeur limite acceptée, `PUT`, `complete` ; unité sur la fonction partagée ; `kesh-core` : `purchase_line_total(MAX, MAX)` rend une erreur, ne panique pas (doctest compris) ; `kesh-db` : `purchase_lines_form` avec `Decimal::MAX` rend une erreur.
- [ ] **T2 — Bornes partagées** : extraire de `invoices.rs:578-610` une fonction de `routes/limits.rs` (p. ex. `check_line_bounds(index, quantity, unit_price) -> Result<(), AppError>`), qui porte les trois comparaisons, **le produit par `checked_mul`** et les trois messages ; `invoices.rs::validate_line` l'appelle (comportement identique, positivité et échelle restent en place) ; `to_new_supplier_invoice` l'appelle après la boucle d'échelle (`:581-596`), dans la même boucle. Si Q1 retenue : `MAX_LINES` passe aussi à `limits.rs` et est contrôlé en tête de `to_new_supplier_invoice`.
- [ ] **T3 — Défense en profondeur** : `purchase_line_total` (`kesh-core`) utilise `checked_mul` ; son erreur devient une énumération (`NotInCentimes { line_total }`, `OutOfRange`) ; `purchase_lines_form` (`:413`) remplace le `*` par `checked_mul` et rend un refus 400 pour `OutOfRange` (variante `DbError` dédiée mappée dans `kesh-api/src/errors.rs`, code stable, message dans les quatre locales) — **seul chemin non couvert par les bornes de route** (appel direct). Mettre à jour le doc-comment de `purchase.rs:45` (retirer « c'est #825 »).
- [ ] **T4** — Passer les tests au vert ; gate complet (touche `kesh-db`).
- [ ] **T5 — Écran** : le formulaire fournisseur affiche déjà l'erreur serveur de la ligne ; vérifier à la recette qu'un total démesuré saisi montre le message, sans plafond écrit dans le formulaire (le serveur fait foi).
- [ ] **T6 — Manuel** (§ Manuel), grep du symptôme (`\b10\^?12\b`, « trop élevé »).

## Mutations (production)

- **M1** — retirer la comparaison du total de ligne dans la fonction partagée → rouge : test du total (AC1) côté client **et** fournisseur.
- **M2** — retirer l'appel dans `to_new_supplier_invoice` → rouges AC1/AC2 (saisie, `PUT`, `complete`).
- **M3** — remplacer `checked_mul` par `*` dans `purchase_line_total` → rouge AC3 (panique).
- **M4** — comparer `>=` au lieu de `>` → rouge de la valeur limite acceptée.

## Manuel

`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` (près du § « Une ligne se saisit au centime », `:104`), `.tex` seulement, une fois ; `facturation.tex` renvoie s'il décrit déjà les plafonds de la facture client (relever) :
- les trois plafonds (10^6, 10^9, 10^12), identiques à la facture client, et le refus nommant ligne et champ ;
- le nombre de lignes (si Q1) ;
- une pièce déjà enregistrée au-delà d'un plafond est refusée à sa prochaine sauvegarde (Q2).
Guide de l'API (`docs/api-external.md`) : les trois messages du 400 de `POST /supplier-invoices`.

## Modules touchés (4, sous la borne de cinq)

`kesh-core` (purchase.rs), `kesh-db` (supplier_invoices.rs, errors.rs), `kesh-api` (routes/limits.rs, invoices.rs, supplier_invoices.rs, errors.rs), `kesh-i18n` (message de T3). Frontend : aucun code, recette seulement.

## Notes de version

Facture fournisseur : une quantité, un prix ou un total de ligne au-delà des plafonds de la facture client est refusé par un message clair (jusqu'ici, un montant démesuré pouvait faire échouer la requête). Ajout de refus à des valeurs absurdes : `c`.

## Recette visuelle

Captures (hors dépôt, `kesh-gate-logs/e111/`) : saisie d'une ligne à total démesuré, message du serveur sous la ligne.
