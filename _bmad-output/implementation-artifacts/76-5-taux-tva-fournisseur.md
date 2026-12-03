# Story 76-5-taux-tva-fournisseur : Une ligne de facture fournisseur à plus de deux décimales de TVA est refusée, non arrondie en silence (#826)

Status: done

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation P1 faite le 2026-12-02 (Sonnet 5.5) : 2 MEDIUM remédiés, passe P2 à faire (Opus). Validation P2 faite le 2026-12-02 (Opus 5.5) : 2 MEDIUM remédiés, passe P3 à faire (Sonnet). Validation P3 ciblée faite le 2026-12-02 (Sonnet 5.5) : 1 LOW corrigé, `ready-for-dev`. -->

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

**Un nombre JSON n'atteint pas le contrôle** (corrigé à la validation P2, relu au code) : la feature `serde-str` de `rust_decimal` (`crates/kesh-api/Cargo.toml:47`, sans `serde-float` dans aucun crate du workspace) fait désérialiser `Decimal` par `deserialize_str` (`rust_decimal-1.43.0/src/serde.rs:289-295`) ; un `vatRate` envoyé en **nombre** (`8.125`, non `"8.125"`) est donc refusé **par l'extracteur `axum::Json`** des trois routes (`supplier_invoices.rs:747`, `:797`, `imported_supplier_invoices.rs:135`), en **`422` natif d'Axum, corps en texte**, avant toute conversion, et rien n'est écrit — comme une quantité ou un prix en nombre aujourd'hui (même remarque au code, `routes/journal_entries.rs:98-100`). Le nouveau contrôle ne le voit jamais ; ce n'est **pas** un `400 VALIDATION_ERROR`, et la story ne le change pas (ces routes n'emploient pas `impl_validation_extractor`). `docs/api-external.md` **ne le dit pas pour ces routes** : les lignes « Corps illisible … rejet de l'extracteur `400` / `422` » (`:444`, `:695`) sont celles des écritures et des règlements, non de la facture fournisseur ; le § Manuel ajoute donc une phrase à `:1318-1323` (validation P3).

**La relecture ne casse rien** : le contrôle ne vise que le corps reçu. Le formulaire renvoie le taux stocké (`supplier-invoice-form.ts:289-296`, deux décimales au plus) ; un brouillon enregistré à `8.13` se relit et se modifie à l'identique (test de non-régression en § Tests rouges, n° 4).

## Critères d'acceptation

- **AC1 — Le refus.** Une ligne dont `vatRate` (envoyé en chaîne ; un nombre JSON est refusé en `422` avant ce contrôle, § Inventaire), **zéros de fin ignorés** (`normalize()`), porte **plus de deux décimales** est refusée en **`400 VALIDATION_ERROR`**, message `Ligne N : le taux de TVA doit avoir au plus 2 décimales` (N à partir de 1), **rien n'est écrit**. `8.125` est refusé ; `8.1`, `8.10`, `8.100` (zéros de fin) et `0` passent, **à la même valeur stockée** qu'avant.
- **AC2 — Les quatre chemins.** Le refus vaut pour la création, la modification d'un brouillon, la complétion d'un document importé et la modification d'un brouillon né d'un document (un seul site de code, quatre tests de chemin ou trois plus la preuve par lecture que le quatrième passe par le même site).
- **AC3 — L'ordre des refus.** Jugé **dans la boucle des lignes existante**, par ligne : quantité, prix, **puis taux** ; avant l'échéance et les coordonnées de paiement (AC-2 de la v017-3b inchangé). Ce qui précède la conversion ne bouge pas : sur `PUT`, le verrou du brouillon (`404`, `409` de version, `supplier_invoices.rs:832-839`) ; à la complétion, le statut du document et le contrôle IBAN/référence tiré du document (`imported_supplier_invoices.rs` avant `:326`) ; les tests de chemin envoient donc une version et un document valides.
- **AC4 — Un message, deux bornes.** `limits.rs` porte **un** helper (DRY) qui rend le refus de l'échelle pour une borne donnée : **`line_scale_error_max(index, field, max)`** (choix tranché à la validation : `line_scale_error` garde sa signature et **délègue** à lui avec `MAX_DECIMAL_SCALE`, de sorte que les deux appels de `routes/invoices.rs` ne bougent pas) ; la borne de deux décimales est une **constante nommée** `MAX_VAT_RATE_SCALE: u32 = 2` de `limits.rs`, documentée comme l'échelle de `DECIMAL(5,2)` (aucun `2` en dur dans `supplier_invoices.rs`) ; **le texte « 4 décimales » des refus existants ne change pas d'un caractère** (facture client, produit, quantité, prix).
- **AC5 — Rien de réécrit.** Une facture fournisseur **déjà enregistrée** à un taux à plus de deux décimales (impossible : la colonne a arrondi) se relit **sans changement** ; `git diff --stat` ne montre aucun fichier de `crates/kesh-db/migrations/` ni de `crates/kesh-db/src/`. **Si le développement découvre qu'une migration est nécessaire, il s'arrête et le dit** (consigne de la fiche).
- **AC6 — Documentation.** Voir § Manuel.
- **AC7 — Notes de version.** « ⚠️ Une ligne de facture fournisseur dont le taux de TVA porte plus de deux décimales est refusée (`400 VALIDATION_ERROR`), au lieu d'être arrondie en silence par la base (#826). Changement de contrat de l'API, sous `/api/v1`, sans nouvelle version de l'API : un client qui envoyait un tel taux, accepté jusqu'ici en `201`, reçoit le refus. »

## Changement de contrat : question au Project Lead (validation P2)

Une requête acceptée jusqu'ici (`201`, taux arrondi) sera refusée (`400`). Les précédents de la v0.21.0 et de la v0.22.0 (CHANGELOG, « Aucune migration, mais le numéro mineur monte : la 0.2x.0 change le contrat de l'API (refus neufs, annoncés ⚠️) ») et CLAUDE.md § *Versions de l'API* classent un tel refus neuf en **`b`**, annoncé ⚠️ en tête des notes. **Décision du Project Lead du 2026-12-02** : la 76-5 part dans la **0.24.0**, une release `b`, avec #401. Le code est le même ; le marqueur `*(depuis la v0.24.0)*` de `docs/api-external.md` et du manuel (le manuel n'en porte plus) en découle. Hors périmètre : le code `409 ILLEGAL_STATE_TRANSITION` d'un taux hors bornes (0-100) relève de #396 ; l'arrondi silencieux d'une mantisse de plus de 28 chiffres significatifs est tracé en #1846.

## Tests rouges d'abord

1. **Unitaire** (`mod tests` de `routes/limits.rs`) : le helper rend `Ligne 2 : le taux de TVA doit avoir au plus 2 décimales` pour la borne 2 et `… au plus 4 décimales` (texte actuel) pour la borne 4 ; `scale_within(&dec!(8.100).normalize(), 2)` vrai, `scale_within(&dec!(8.125).normalize(), 2)` faux.
2. **E2E** (`crates/kesh-api/tests/supplier_invoice_draft_e2e.rs`, aides `corps`, `post`, `code`, ou `supplier_invoice_duplicate_e2e.rs` si le gabarit y convient mieux) : `POST /api/v1/supplier-invoices` avec `vatRate: "8.125"` → `400`, `VALIDATION_ERROR`, message de l'AC1, **aucune ligne** en base (`SELECT COUNT(*)` sur `supplier_invoices` inchangé) ; **rouge** sur le code actuel (la facture est créée, taux stocké `8.13`). Avec `vatRate: "8.100"` → `201`, taux relu `8.10`. Même refus sur `PUT` d'un brouillon, et sur la complétion d'un document importé (gabarit `inbox_import_e2e.rs`).
3. Un test d'**ordre** : une ligne dont le prix **et** le taux sont fautifs rend le refus du **prix** (AC3).
4. **Non-régression (AC5)** : un brouillon créé avec `vatRate: "8.13"` se relit (`GET`, taux `8.13`) et se **modifie** par un `PUT` qui renvoie `"8.13"`, puis `"8.1300"` (zéros de fin, chemin `#[serde(flatten)]` de `UpdateSupplierInvoiceRequest`) → `200`, taux stocké `8.13`. Prouve qu'aucune facture existante n'est refusée par le nouveau contrôle. Un cas `vatRate: 8.125` en **nombre JSON** → **`422`** de l'extracteur, **aucune facture écrite** (constat du § Inventaire, non un `400` : le test fige le comportement actuel, il ne le change pas).

## Mutations (au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration)

- **M1** : retirer le contrôle du taux → l'E2E de l'AC1 rougit.
- **M2** : omettre `.normalize()` pour le taux → `8.100` serait refusé à tort : le cas « zéros de fin » rougit.
- **M3** : borne 3 au lieu de 2 → `8.125` passe, le cas du refus rougit ; borne 1 au lieu de 2 → `8.13` (deux décimales significatives) est refusé à tort, le test de non-régression n° 4 rougit.
- **M4** : placer le contrôle du taux **avant** celui du prix → le test d'ordre (AC3) rougit.
- **M5** : retirer le contrôle de la conversion commune pour ne le garder que sur `POST` → les tests `PUT` et de complétion rougissent (AC2).

## Manuel

- `docs/manual/fr/user-manual.tex`, § de la saisie d'une facture fournisseur (`:2430-2448`, *Les montants* et *Une ligne se saisit au centime*) : ajouter qu'**un taux de TVA s'écrit avec deux décimales au plus** (`8.1` ou `8.10`) et qu'**un taux à plus de deux décimales (`8.125`) est refusé**, le message nommant la ligne ; l'écran, y compris celui de la complétion d'un document importé, propose les taux du catalogue : le refus ne se rencontre que par l'**API** (clé d'API comprise), jamais à l'écran. Ajouter aussi que **les factures déjà enregistrées ne changent pas** et que **l'import automatique d'un document n'est jamais refusé pour un taux** (le taux ne se saisit qu'à la complétion). Une phrase de plus, au même niveau que le refus des quatre décimales.
- `docs/api-external.md:1318-1323` : le nouveau refus porte le marqueur ⚠️ *(depuis la vX.Y.Z)* de la release (numéro provisoire, § *Changement de contrat*) ; **la phrase d'introduction** (`:1318`, « une quantité ou un prix à plus de quatre décimales ») **et** la ligne `VALIDATION_ERROR` du tableau (`:1323`) gagnent « un `vatRate` à plus de deux décimales significatives (zéros de fin ignorés) » ; la ligne dit aussi que la complétion d'un document et `PUT` sont couverts. **Une phrase de plus** : un `vatRate` envoyé en **nombre** JSON (`8.125`, non `"8.125"`) n'est pas jugé par ce contrôle : l'extracteur le refuse en **`422`** (corps en texte), rien n'est écrit, comme une quantité ou un prix en nombre.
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
- **Doc-comments à tenir à jour** (règle *Documentation*) : celui de `to_new_supplier_invoice` (`supplier_invoices.rs:517-533`, qui ne nomme que la quantité et le prix) et celui de `line_scale_error` (`limits.rs:35-38`, « à plus de [`MAX_DECIMAL_SCALE`] décimales ») disent la borne du taux et la délégation ; l'import de `supplier_invoices.rs:36` gagne `MAX_VAT_RATE_SCALE` et le nouveau helper.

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

## Validation P2

Passe P2, Opus 5.5, contexte frais, complète, le 2026-12-02. Base `bb5a7b3de` (fiche, worktree à jour par `git pull --ff-only`). Reprise des axes non exercés de la P1.

**Décompte : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW** (recomptés ; périmètre : cette passe).

- **M-P2-1 (MEDIUM, remédié)** : l'« angle mort assumé » et le test n° 4 affirmaient qu'un `vatRate` en nombre JSON passe par le même contrôle et rend `400`. Faux au code : `serde-str` désérialise `Decimal` par `deserialize_str` (`rust_decimal-1.43.0/src/serde.rs:289-295`, aucune feature `serde-float` dans `crates/*/Cargo.toml`), et les trois routes prennent `axum::Json` (`supplier_invoices.rs:20`, `:747`, `:797` ; `imported_supplier_invoices.rs:135`) : le nombre est refusé par l'extracteur en **`422`**, avant la conversion. Le test tel qu'écrit aurait été rouge sans défaut, et aurait poussé le développement à changer l'extracteur hors périmètre. Paragraphe de l'inventaire réécrit ; test n° 4 : `422`, rien d'écrit, comportement figé.
- **M-P2-2 (MEDIUM, remédié par signalement)** : la fiche ne déclarait pas le **changement de contrat** (un `201` devient un `400`) ni sa conséquence sur le numéro de version (`b` selon CLAUDE.md § *Versions de l'API* et les précédents 0.21.0 et 0.22.0). Section *Changement de contrat : question au Project Lead* ajoutée, AC7 annoncée ⚠️, marqueur de version à `docs/api-external.md`. **La décision reste au Project Lead** ; le développement n'en dépend pas.
- **L-P2-1 (LOW, remédié)** : AC3 ne disait pas ce qui précède la conversion sur `PUT` (verrou, `404`/`409`) et à la complétion (statut, IBAN/référence du document) ; précisé.
- **L-P2-2 (LOW, remédié)** : tests numérotés 1, 2, 4, 3 ; M3 citait un cas `8.15` qu'aucun test ne porte. Renumérotés ; M3 renvoie au cas `8.13` du test n° 4.
- **L-P2-3 (LOW, remédié)** : les doc-comments de `to_new_supplier_invoice` et de `line_scale_error` n'étaient pas listés à mettre à jour ; Dev Note ajoutée.
- **L-P2-4 (LOW, remédié)** : `docs/api-external.md` n'avait pas de marqueur de version pour le refus neuf ; ajouté au § Manuel.

**Vérifié au code, exact** : `MAX_DECIMAL_SCALE`, `scale_within`, `line_scale_error` (`limits.rs:28-44`) ; la boucle d'échelle (`supplier_invoices.rs:541-548`) sans le taux ; `vat_rate: l.vat_rate` passé tel quel (`:597`) ; **inventaire clos** recontrôlé par `grep -rn "INSERT INTO supplier_invoice_lines" crates/` (un seul site, `kesh-db` `supplier_invoices.rs:841`, nourri par `insert_lines` aux appels `:965` et `:1186`) et par les constructeurs de `NewSupplierInvoiceLine` (`supplier_invoices.rs:593` de l'API, `kesh-db` `:2107` relecture, `kesh-seed` `pieges.rs:627`) : aucun chemin hors du tableau ; `purchase_lines_form` (bornes 0-100, `kesh-db` `:412-416`) jugé après la conversion ; le montant TTC de la complétion calculé sur `l.vat_rate` reçu (`imported_supplier_invoices.rs:349`) ; `vat_rates.rate` en `DECIMAL(5,2)` (`20260428000001_vat_rates.sql:17`) et le formulaire qui renvoie le taux du catalogue (`supplier-invoice-form.ts:289-296`) ; `MAX_VAT_RATE_SCALE` nommé, aucun `2` en dur prescrit ; `8.1300` passe par `normalize()` (y compris sous `#[serde(flatten)]` du `PUT`, chaîne) ; `docs/api-external.md:1318` (intro sans `PUT`) et `:1323` ; manuel `user-manual.tex:2430-2448` ; **PDF** `docs/manual/fr/user-manual.pdf` aplati (`pdftotext … | tr -s ' '`) : il porte le texte actuel (« quatre décimales au plus »), rien sur le taux — attendu, le PDF se régénère à la release.

**Axes exercés** : constats et références de ligne ; inventaire clos des écritures du taux (grep des `INSERT` et des constructeurs) ; `MAX_VAT_RATE_SCALE` et DRY du helper ; `8.13` puis `8.1300` (normalisation, chemin `flatten`) ; nombre JSON contre chaîne (`serde-str`, lu à la source de la dépendance) ; ordre des refus, y compris ce qui précède la conversion ; mutations M1-M5 contre les tests ; changement de contrat et numérotation ; manuel FR (`.tex` et PDF), règle « toute règle visible au manuel » (le refus est écrit au manuel, avec son canal API) ; `docs/api-external.md:1318-1323` ; front (liste de taux, renvoi du taux stocké). **Non exercés** : manuels DE/IT/EN (hors périmètre, README seulement) ; i18n (message en dur comme les voisins, aucune clé) ; exécution d'un test (aucun code, consigne de la passe) — le `422` du nombre JSON est établi par lecture de la source, non par une exécution.

**Verdict** : deux MEDIUM rendus (remédiés dans la fiche, M-P2-2 par signalement au Project Lead) : la règle d'itération impose une **passe P3, Sonnet**. Statut **maintenu à `drafted`**.

## Validation P3

Passe P3, Sonnet 5.5, contexte frais, **ciblée** (une lentille : le nombre JSON refusé en `422` par l'extracteur, non en `400`, dit pareil partout), sur le seul commit de remédiation de la P2 (`57fd4469c`), le 2026-12-02.

**Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** (recomptés ; périmètre : cette passe).

- **L-P3-1 (LOW, remédié)** : l'inventaire affirmait que `docs/api-external.md` couvre déjà le `422` « par la ligne *Corps illisible … `400` / `422`* ». Faux au guide : les deux lignes de ce nom (`:444`, `:695`) sont celles de la modification d'une écriture et des règlements ; la section de la facture fournisseur (`:1312-1323`) n'en porte aucune. L'inventaire le dit désormais, et le § Manuel prescrit une phrase au guide (nombre JSON : `422`, rien d'écrit). AC1 précise que le `400` vaut pour un `vatRate` en chaîne.

**Vérifié au code, concordant** : `serde-str` seul (`kesh-api/Cargo.toml:47`) ; `axum::Json` aux trois routes (`supplier_invoices.rs:747`, `:797` ; `imported_supplier_invoices.rs:135`) ; aucun `impl_validation_extractor` dans ces routes (`grep -rnF` : macro employée ailleurs, `auth.rs:768`) ; le commentaire de `journal_entries.rs:96-100` dit le même `422`. Inventaire, test n° 4 (`422`, rien d'écrit), AC1, AC7 (⚠️, `400` pour le taux à plus de deux décimales, sans promesse sur le nombre), § Changement de contrat (`201` devenu `400`, classification laissée au Project Lead) et § Manuel disent la même chose après la remédiation.

**Axes exercés** : cohérence du `422` entre inventaire, test n° 4, AC1, AC7, § Changement de contrat, § Manuel ; manuel FR (`.tex` : le nombre JSON n'a pas à y figurer, canal API seul) ; `docs/api-external.md` (lignes `:444`, `:695`, `:1312-1323`) ; extracteurs des routes. **Non exercés** : classification `b` ou `c` (réservée au Project Lead, non tranchée) ; PDF (relu en P2, inchangé) ; exécution d'un test (aucun code) ; manuels DE/IT/EN (hors périmètre).

**Verdict** : aucun finding au-dessus de LOW ; LOW de texte corrigé par vérification au `grep` ; boucle close. Statut **`ready-for-dev`**.

## Change Log

- 2026-12-02 : fiche créée, statut `drafted`.
- 2026-12-02 : validation P1 (Sonnet 5.5) : 0/0/2/4, remédiée, passe P2 à lancer.
- 2026-12-02 : validation P2 (Opus 5.5) : 0/0/2/4, remédiée (nombre JSON en `422` ; changement de contrat signalé au Project Lead), passe P3 à lancer.
- 2026-12-02 : validation P3 (Sonnet 5.5, ciblée) : 0/0/0/1, LOW corrigé (le guide de l'API ne couvrait pas le `422`), boucle close, statut `ready-for-dev`.
- Tendance des passes : P1 0/0/2/4, P2 0/0/2/4, P3 0/0/0/1 ; modèles Sonnet, Opus, Sonnet.

## Dev Agent Record

Développement par Sonnet 5.5, le 2026-12-02, worktree `kesh-76-5`, branche `story/76-5-taux-tva-fournisseur`. **Aucune migration** (`git diff --stat` : ni `crates/kesh-db/migrations/` ni `crates/kesh-db/src/`).

### Commits

- `417a38a40` : tests rouges (E2E, `supplier_invoice_draft_e2e.rs`).
- `9f042f4db` : correctif (`limits.rs`, `supplier_invoices.rs`), manuel FR, `docs/api-external.md`.

### Ce qui a été fait

- `limits.rs` : `MAX_VAT_RATE_SCALE = 2` (échelle de `DECIMAL(5,2)`), `line_scale_error_max(index, field, max)` ; `line_scale_error` y délègue avec `MAX_DECIMAL_SCALE` (les deux appels de `routes/invoices.rs` et le texte « 4 décimales » ne bougent pas). Test d'unité `line_scale_error_max_names_its_bound`.
- `supplier_invoices.rs`, `to_new_supplier_invoice` (seul site) : après quantité et prix, `scale_within(&line.vat_rate.normalize(), MAX_VAT_RATE_SCALE)`, sinon `400 VALIDATION_ERROR` « Ligne N : le taux de TVA doit avoir au plus 2 décimales ». Doc-comment mis à jour.
- Tests E2E : `a_vat_rate_with_more_than_two_decimals_is_refused_on_post` (8.125 refusé, rien d'écrit ; 8.1, 8.10, 8.100, 0 acceptés ; 8.100 stocké à 8.10 ; ordre prix avant taux), `..._on_put` (8.13 puis 8.1300 passent, 8.125 refusé, brouillon intact), `..._on_completion` (complétion puis `PUT` du brouillon né d'un document), `a_json_number_vat_rate_is_refused_by_the_extractor` (`422`, rien d'écrit, comportement figé).
- Documentation : manuel FR (paragraphe *Le taux de TVA d'une ligne*), `docs/api-external.md` (introduction, ligne `VALIDATION_ERROR`, phrase sur le nombre JSON et le changement de contrat). Marqueur *depuis la v0.24.0* (décision du Project Lead du 2026-12-02, release `b`). Borne 0-100 (`409`) ajoutée au guide et au manuel. Aucun PDF commité.

### Rouge puis vert

- Rouge sur le code d'avant (journal `765-rouge.log`) : 3 échecs (POST, PUT, complétion), le test du nombre JSON passe (comportement figé). Le test d'unité ne compile pas avant le correctif (helper et constante absents), il a donc été livré avec lui.
- Vert : 93 tests (`supplier_invoice_draft_e2e`, `inbox_import_e2e`, `invoice_line_types_e2e`, unité `limits`) ; gate ciblé final sur le code restauré : `cargo fmt --check` OK, `clippy --workspace --all-targets -D warnings` OK, nextest 133 tests (ajout de `textes_coherents`), 133 passés. **Gate complet et E2E Playwright complète : à faire au push de la PR** (gate ciblé seulement ici).

### Mutations (Edit ; restauration par `git checkout --` puis `touch`)

| | Mutation | Résultat |
|---|---|---|
| M1 | contrôle du taux désactivé (`false &&`) | rouge : POST, PUT, complétion |
| M2 | sans `.normalize()` | rouge : POST et PUT (`8.100` refusé à tort) |
| M3a | borne 3 | rouge : POST, PUT, complétion (`8.125` accepté) |
| M3b | borne 1 | rouge : PUT (`8.13`) et POST, complétion |
| M4 | taux jugé avant le prix | rouge : POST (test d'ordre) seul |
| M5 | contrôle retiré de la conversion, gardé au seul `POST` | rouge : PUT (`200` au lieu de `400`) et complétion ; POST rouge aussi, par l'ordre (le contrôle du handler précède le prix) |

### Écarts et points à relever

- **Preuve de parcours `curl`** (port 3765, base `kesh_765`) **non faite** : les E2E en processus par HTTP (`axum::serve`) couvrent les mêmes réponses ; à faire à l'intégration si le Project Lead y tient.
- M5 : le contrôle ne se laisse pas distinguer par `PaymentSource` (le corps sert aussi à la complétion sans QR) ; la mutation a donc déplacé le contrôle au handler `POST`.
- Un premier run de M3a a été tué par `mem-guard` au plafond de 10 Go (pression d'autres agents) et rejoué à l'identique.
- Un lancement de M2 sur code non muté (Edit refusé : fichier relu requis) a été arrêté avant la fin, sans résultat retenu ; M2 rejoué proprement.
- Aucun défaut voisin à tracer. Un taux négatif ou supérieur à 100 (hors périmètre, Dev Notes) n'a pas été essayé.

### Note de version (AC7)

⚠️ Une ligne de facture fournisseur dont le taux de TVA porte plus de deux décimales est refusée (`400 VALIDATION_ERROR`), au lieu d'être arrondie en silence par la base (#826). Changement de contrat de l'API, sous `/api/v1`, sans nouvelle version de l'API : un client qui envoyait un tel taux, accepté jusqu'ici en `201`, reçoit le refus. Classement de la release (`b` ou `c`) : au Project Lead.

## Change Log (développement)

- 2026-12-02 : développement (Sonnet 5.5), statut `review`.
- 2026-12-02 : revue de code P1 : 0/0/2/5, remédiée en un lot (texte seul, aucun code). M-1 : manuel, « Depuis la version 0.23.0 » retiré. M-2 : guide, marqueurs en v0.24.0, « jusqu'à la v0.23.x ». L-1 : décision du Project Lead inscrite. L-2 : `PUT` nommé dans l'introduction du guide. L-3 : borne 0-100 (`409`) au guide et au manuel (code 409 : #396). L-4 : arrondi de mantisse tracé en #1846. L-5 : le `422` d'un nombre JSON n'est testé que sur `POST`.
- 2026-12-03 : story close. Gate complet sur idefix vert sur `d486352eb` (run 20261202-204640 : gate-ci 7290 passés, 0 échoué ; E2E 622 passés, 7 échecs, tous de la KF-029). Sortie vers l'Epic 67 (release b, 0.24.0, avec #401) sur décision du Project Lead du 2026-12-03.
