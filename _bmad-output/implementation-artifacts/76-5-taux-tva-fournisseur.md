# Story 76-5-taux-tva-fournisseur : Une ligne de facture fournisseur à plus de deux décimales de TVA est refusée, non arrondie en silence (#826)

Status: drafted

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation P1 faite le 2026-12-02 (Sonnet 5.5) : 2 MEDIUM remédiés, passe P2 à faire (Opus). -->

## Story

En tant que **comptable qui saisit ou importe une facture fournisseur par l'API**,
je veux qu'**un taux de TVA à plus de deux décimales soit refusé avec un message qui nomme la ligne**,
afin que **la TVA de ligne, calculée sur le taux reçu, ne diffère jamais de celle que donnerait le taux que la base garde**.

- Issue : [#826](https://github.com/guycorbaz/kesh/issues/826) (P3, fiche v017-3b, finding R12). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Un refus à la saisie : jamais une troncature, jamais un arrondi.** **Aucune migration** (la colonne `DECIMAL(5,2)` ne change pas, `kesh_version_min_required` non plus), **aucune réécriture des factures existantes**, aucune règle de TVA changée : seul un taux **déjà non représentable** est refusé.
- Modules (deux) : `kesh-api` (`routes/limits.rs`, `routes/supplier_invoices.rs`) ; documentation (`docs/manual/fr/user-manual.tex`, `docs/api-external.md`).

## Constats relus au code (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `crates/kesh-db/migrations/20260628000001_supplier_invoices.sql:86` : `vat_rate DECIMAL(5,2) NOT NULL` (`:98` : `CHECK (vat_rate >= 0 AND vat_rate <= 100)`). `crates/kesh-api/src/routes/supplier_invoices.rs:534-565`, `to_new_supplier_invoice` : le contrôle d'échelle ne porte que sur `quantity` et `unit_price` (`scale_within(…, MAX_DECIMAL_SCALE)`, `:542-547`) ; **`vat_rate` n'a aucun contrôle** et passe tel quel à `NewSupplierInvoiceLine` (`:597`).
- **Un seul site à corriger, quatre chemins couverts.** `to_new_supplier_invoice` est **la conversion commune** (AC13, C-30-2-10) : `POST /supplier-invoices` (`:751`), `PUT /supplier-invoices/{id}` (`:854`), et la complétion d'un document importé (`imported_supplier_invoices.rs:326`, dans `new_from_document`, aussi appelée par la modification d'un brouillon né d'un document, `supplier_invoices.rs:840-846`).
- **Le taux reçu entre dans le calcul de la TVA** : `routes/imported_supplier_invoices.rs:349` et le calcul de ligne prennent `l.vat_rate` tel que reçu ; la colonne arrondit à deux décimales : `8.125` donnerait une TVA différente de celle du taux stocké `8.13` (l'issue).
- **La facture client n'a pas ce défaut** : son taux doit exister dans la table `vat_rates` (`vat::verify_vat_rates_against_db`, `routes/vat.rs:79-100`, `rate IN (…)`), donc a au plus deux décimales ; la facture fournisseur **ne passe pas** par ce contrôle (le taux d'un fournisseur étranger ou ancien peut ne pas figurer au catalogue).
- **Le motif existe** : `routes/limits.rs:28-40` (`MAX_DECIMAL_SCALE = 4`, `scale_within`, `line_scale_error` : « Ligne N : {champ} doit avoir au plus 4 décimales », message **câblé à 4**). Il faut un message qui dise **deux**.
- **L'écran n'est pas touché** : le taux se choisit dans une liste (`SupplierInvoiceForm.svelte:1097-1105`, `distinctVatRates(vatRates)`), tous à deux décimales au plus ; le refus ne se voit que par l'API.
- Références documentaires : `docs/api-external.md:1318-1323` (tableau des refus d'une ligne fournisseur, `VALIDATION_ERROR` pour `quantity`/`unitPrice`) ; `docs/manual/fr/user-manual.tex:2430-2448` (§ *Les montants*, *Une ligne se saisit au centime*) ; `:5365-5367` dit déjà que l'export écrit « deux [décimales] pour les taux de TVA ».

## Inventaire clos des écritures du taux (validation P1, relu au code)

Tout chemin qui écrit `supplier_invoice_lines.vat_rate`, **résolu ou écrit comme angle mort** :

| Chemin | Passe par `to_new_supplier_invoice` ? | Résolution |
|---|---|---|
| `POST /supplier-invoices` (`:751`) | oui | refusé (AC1) |
| `PUT /supplier-invoices/{id}`, brouillon saisi (`:854`) | oui | refusé |
| `PUT` d'un brouillon **né d'un document** (`:840-846`, `new_from_document`) | oui, via `imported_supplier_invoices.rs:326` | refusé |
| complétion d'un document importé (`imported_supplier_invoices.rs:189` → `:326`) | oui | refusé |
| **import automatique** (`inbox_import.rs:752-766`) | **non** : il n'insère qu'une ligne de mise en attente (`NewImportedSupplierInvoice::from_scanned` / `without_qr`, `imported_supplier_invoices::create_in_tx`), **sans ligne de facture ni taux** | **ne peut pas rejeter un document pour son taux** ; le taux n'entre qu'à la complétion, par l'humain |
| MCP (`mcp/outils/factures_fournisseur.rs:254`) | non | lecture seule (`taux_tva` relu) ; aucun outil n'écrit une facture fournisseur |
| API publique par clé | oui | mêmes handlers que l'interface : même refus |
| validation du brouillon (`kesh-db` `supplier_invoices.rs:2107`) | non | relit les lignes **déjà stockées** (deux décimales par la colonne) : intacte |
| graine `kesh-seed/src/pieges.rs:627` | non (dépôt direct) | `vat_rate: Decimal::ZERO` : non concernée |
| restauration `.keshbackup` / import d'installation (`backup.rs`, `post_restore.rs`) | non | recopient des valeurs **déjà lues d'une colonne `DECIMAL(5,2)`** : non concernées |

**Angle mort assumé** : un client qui envoie `vatRate` en nombre JSON (`8.125`, non en chaîne) passe par le même `Decimal` (`serde-str`) et le même contrôle ; le développement le constate par un cas de test, sans rien promettre de plus que pour la quantité.

**La relecture ne casse rien** : le contrôle ne vise que le corps reçu. Le formulaire renvoie le taux stocké (`supplier-invoice-form.ts:289-296`, deux décimales au plus) ; un brouillon enregistré à `8.13` se relit et se modifie à l'identique (test de non-régression en § Tests rouges, n° 4).

## Critères d'acceptation

- **AC1 — Le refus.** Une ligne dont `vatRate`, **zéros de fin ignorés** (`normalize()`), porte **plus de deux décimales** est refusée en **`400 VALIDATION_ERROR`**, message `Ligne N : le taux de TVA doit avoir au plus 2 décimales` (N à partir de 1), **rien n'est écrit**. `8.125` est refusé ; `8.1`, `8.10`, `8.100` (zéros de fin) et `0` passent, **à la même valeur stockée** qu'avant.
- **AC2 — Les quatre chemins.** Le refus vaut pour la création, la modification d'un brouillon, la complétion d'un document importé et la modification d'un brouillon né d'un document (un seul site de code, quatre tests de chemin ou trois plus la preuve par lecture que le quatrième passe par le même site).
- **AC3 — L'ordre des refus.** Jugé **dans la boucle des lignes existante**, par ligne : quantité, prix, **puis taux** ; avant l'échéance et les coordonnées de paiement (AC-2 de la v017-3b inchangé).
- **AC4 — Un message, deux bornes.** `limits.rs` porte **un** helper (DRY) qui rend le refus de l'échelle pour une borne donnée : **`line_scale_error_max(index, field, max)`** (choix tranché à la validation : `line_scale_error` garde sa signature et **délègue** à lui avec `MAX_DECIMAL_SCALE`, de sorte que les deux appels de `routes/invoices.rs` ne bougent pas) ; la borne de deux décimales est une **constante nommée** `MAX_VAT_RATE_SCALE: u32 = 2` de `limits.rs`, documentée comme l'échelle de `DECIMAL(5,2)` (aucun `2` en dur dans `supplier_invoices.rs`) ; **le texte « 4 décimales » des refus existants ne change pas d'un caractère** (facture client, produit, quantité, prix).
- **AC5 — Rien de réécrit.** Une facture fournisseur **déjà enregistrée** à un taux à plus de deux décimales (impossible : la colonne a arrondi) se relit **sans changement** ; `git diff --stat` ne montre aucun fichier de `crates/kesh-db/migrations/` ni de `crates/kesh-db/src/`. **Si le développement découvre qu'une migration est nécessaire, il s'arrête et le dit** (consigne de la fiche).
- **AC6 — Documentation.** Voir § Manuel.
- **AC7 — Notes de version.** « Une ligne de facture fournisseur dont le taux de TVA porte plus de deux décimales est refusée (`400 VALIDATION_ERROR`), au lieu d'être arrondie en silence par la base (#826). »

## Tests rouges d'abord

1. **Unitaire** (`mod tests` de `routes/limits.rs`) : le helper rend `Ligne 2 : le taux de TVA doit avoir au plus 2 décimales` pour la borne 2 et `… au plus 4 décimales` (texte actuel) pour la borne 4 ; `scale_within(&dec!(8.100).normalize(), 2)` vrai, `scale_within(&dec!(8.125).normalize(), 2)` faux.
2. **E2E** (`crates/kesh-api/tests/supplier_invoice_draft_e2e.rs`, aides `corps`, `post`, `code`, ou `supplier_invoice_duplicate_e2e.rs` si le gabarit y convient mieux) : `POST /api/v1/supplier-invoices` avec `vatRate: "8.125"` → `400`, `VALIDATION_ERROR`, message de l'AC1, **aucune ligne** en base (`SELECT COUNT(*)` sur `supplier_invoices` inchangé) ; **rouge** sur le code actuel (la facture est créée, taux stocké `8.13`). Avec `vatRate: "8.100"` → `201`, taux relu `8.10`. Même refus sur `PUT` d'un brouillon, et sur la complétion d'un document importé (gabarit `inbox_import_e2e.rs`).
4. **Non-régression (AC5)** : un brouillon créé avec `vatRate: "8.13"` se relit (`GET`, taux `8.13`) et se **modifie** par un `PUT` qui renvoie `8.13` (puis `"8.1300"`, zéros de fin) → `200`, taux stocké `8.13`. Prouve qu'aucune facture existante n'est refusée par le nouveau contrôle. Un cas `vatRate: 8.125` en **nombre JSON** → `400` (angle mort de l'inventaire, constaté).
3. Un test d'**ordre** : une ligne dont le prix **et** le taux sont fautifs rend le refus du **prix** (AC3).

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : retirer le contrôle du taux → l'E2E de l'AC1 rougit.
- **M2** : omettre `.normalize()` pour le taux → `8.100` serait refusé à tort : le cas « zéros de fin » rougit.
- **M3** : borne 3 au lieu de 2 → `8.125` passe, le cas du refus rougit ; borne 1 au lieu de 2 → `8.15` (deux décimales significatives) est refusé à tort, un cas `8.15` accepté rougit.
- **M4** : placer le contrôle du taux **avant** celui du prix → le test d'ordre (AC3) rougit.
- **M5** : retirer le contrôle de la conversion commune pour ne le garder que sur `POST` → les tests `PUT` et de complétion rougissent (AC2).

## Manuel

- `docs/manual/fr/user-manual.tex`, § de la saisie d'une facture fournisseur (`:2430-2448`, *Les montants* et *Une ligne se saisit au centime*) : ajouter qu'**un taux de TVA s'écrit avec deux décimales au plus** (`8.1` ou `8.10`) et qu'**un taux à plus de deux décimales (`8.125`) est refusé**, le message nommant la ligne ; l'écran, y compris celui de la complétion d'un document importé, propose les taux du catalogue : le refus ne se rencontre que par l'**API** (clé d'API comprise), jamais à l'écran. Ajouter aussi que **les factures déjà enregistrées ne changent pas** et que **l'import automatique d'un document n'est jamais refusé pour un taux** (le taux ne se saisit qu'à la complétion). Une phrase de plus, au même niveau que le refus des quatre décimales.
- `docs/api-external.md:1318-1323` : **la phrase d'introduction** (`:1318`, « une quantité ou un prix à plus de quatre décimales ») **et** la ligne `VALIDATION_ERROR` du tableau (`:1323`) gagnent « un `vatRate` à plus de deux décimales significatives (zéros de fin ignorés) » ; la ligne dit aussi que la complétion d'un document et `PUT` sont couverts.
- Pas de manuel DE/IT/EN (README seulement). **Le PDF ne se commite pas** dans la branche. Les passes de revue vérifient le manuel contre le code, **PDF compris** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).

## Recette visuelle

Aucun contrôle visible de l'interface touché (le refus ne se voit que par l'API) : pas de capture. **Preuve de parcours** : `curl` sur l'instance jetable (port 3765, base `kesh_765`) avec `vatRate` `8.125` puis `8.10`, réponses citées au Dev Agent Record.

## Notes de version

Voir AC7.

## Ressources

Worktree `/home/gcorbaz/devel/kesh-76-5`, branche `story/76-5-taux-tva-fournisseur`, port **3765**, base `kesh_765`, base E2E `kesh_e2e_765`. Gate ciblé : fmt, clippy, `cargo nextest run -E 'binary(supplier_invoice_draft_e2e) | binary(inbox_import_e2e)'` et le test d'unité de `kesh-api` ; gate complet au push, E2E Playwright complète au dernier commit de code (un frontend non touché : un smoke des factures fournisseur suffit à la lecture de CLAUDE.md, la suite complète reste exigée avant push).

## Dev Notes

- **Normaliser avant de juger** (`vat_rate.normalize()`), comme la quantité et le prix de la v017-3b : `8.100` est la valeur `8.1`.
- Un taux négatif ou supérieur à 100 est refusé par la contrainte `CHECK` de la base : **hors périmètre** ; si son erreur sort en `500`, le dev le consigne et l'orchestrateur ouvre une issue séparée.
- **Pas d'arrondi, pas de troncature** : le correctif refuse ; aucune valeur reçue n'est modifiée.

## Validation P1

Passe P1, Sonnet 5.5, contexte frais, adversariale, le 2026-12-02. Base `998cbb376` (fiche) sur `60cf50514`.

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW** (recomptés ; périmètre : cette passe).

- **M-1 (MEDIUM, remédié)** : la fiche n'inventoriait pas tous les chemins d'écriture du taux, et la question « un import automatique peut-il rejeter un document ? » restait sans réponse. Relu au code : réponse **non** (`inbox_import.rs:752-766` ne crée aucune ligne ni taux). Tableau ajouté (§ Inventaire clos) ; les quatre chemins de `to_new_supplier_invoice` confirmés (`:751`, `:854`, `:840-846`, `imported_supplier_invoices.rs:326`) ; MCP en lecture seule.
- **M-2 (MEDIUM, remédié)** : le manuel disait que le refus « ne concerne que l'API et l'import » : faux (la complétion d'un document passe par le même formulaire à liste de taux) et muet sur le fait que les factures existantes ne changent pas. Texte du § Manuel réécrit ; `docs/api-external.md` : la phrase d'introduction (`:1318`) n'était pas listée, ajoutée.
- **L-1 (LOW, remédié)** : AC4 laissait deux formes (« paramétré » ou « jumeau ») ; tranché : `line_scale_error_max`, délégation, `invoices.rs` intact.
- **L-2 (LOW, remédié)** : borne `2` en dur ; constante nommée `MAX_VAT_RATE_SCALE`.
- **L-3 (LOW, remédié)** : aucun test ne prouvait que la relecture et la modification d'une facture à taux stocké `8.13` passent (AC5) ; test n° 4 ajouté (avec le cas nombre JSON).
- **L-4 (LOW, remédié)** : cas `PUT` d'un brouillon né d'un document cité sans test propre ; couvert par la preuve de lecture de l'inventaire (même site), non ajouté.

**Vérifié au code, exact** : `vat_rate DECIMAL(5,2)` (`20260628000001_supplier_invoices.sql:86`) ; contrôle d'échelle absent pour le taux (`:540-548`) ; `MAX_DECIMAL_SCALE`, `scale_within`, `line_scale_error` (`limits.rs:28-40`), deux appelants dans `invoices.rs` ; ordre quantité → prix → (taux) → échéance → paiement ; bornes 0-100 jugées plus bas (`purchase_lines_form`, `kesh-db`) donc **après** le refus d'échelle ; aides de test `corps`/`post`/`code` et `complete_body` existent ; références `SupplierInvoiceForm.svelte:1097-1105`, `api-external.md:1318-1323`, `user-manual.tex:2430-2448`. Le test rouge de l'AC1 est bien rouge sur le code actuel (aucun contrôle). Mutations M1 à M5 : chacune a un test qui la tue (M5 : `PUT` et complétion).

**Axes exercés** : constats, AC, inventaire clos des écritures, import automatique, relecture/modification d'une facture existante, ordre des refus, test rouge, mutations, manuel FR (`:2430-2448`, `:5365-5367`), `docs/api-external.md`, DRY de `limits.rs`, front (liste de taux). **Non exercés** : PDF du manuel (non commité, régénéré à la release) ; manuels DE/IT/EN (hors périmètre) ; comportement réel de `serde-str` sur un nombre JSON (laissé au test n° 4) ; i18n (message en dur comme les voisins, aucune clé).

**Verdict** : des MEDIUM ont été rendus (remédiés dans la fiche) : la règle d'itération impose une **passe P2, Opus**. Statut **maintenu à `drafted`**.

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
- 2026-12-02 : validation P1 (Sonnet 5.5) : 0/0/2/4, remédiée, passe P2 à lancer.
