# Story 85-8a : Correctifs de code décidés en cours d'epic

Status: split

> **Fiche découpée le 2026-12-16 (décision du coordinateur) : elle ne se développe plus.** Son contenu vit dans
> **`85-8a1-code-achat-sur-vente.md`** (partie C, avertissement `VAT_PURCHASE_CODE_ON_REVENUE`, et correctif de l'avoir
> et du solde qui recopient un code d'achat ; priorité) et **`85-8a2-rappel-et-methode.md`** (parties A et B, repli du
> rappel et règle de méthode ; sans écran). Concordance : AC-1 à AC-8 et AC-10 à AC-12 → 85-8a2 (mêmes numéros, AC-9
> neuf = garde de Q-8a-1) ; AC-13 à AC-18 → 85-8a1 (AC-4, AC-7, AC-5/AC-8, AC-11, AC-9) ; AC-9 (M-2) → 85-8a1 AC-12 ;
> C-8a-1 à C-8a-5 → C-8a2-1 à C-8a2-5 ; C-8a-6, -7, -9 → C-8a1-1, -2, -4 ; C-8a-8 remplacé par C-8a1-3 ; Q-8a-1 →
> Q-8a2-1 ; Q-8a-2, Q-8a-3 → Q-8a1-2, Q-8a1-1. La dérogation au découpage ci-dessous est caduque. Le texte qui suit est
> laissé tel quel (historique).

*Epic 85 « Les documents codés » (TVA-5). Story **découpée de 85-8** le 2026-12-16 (règle de splitting ; décision du
coordinateur) : elle porte les **trois correctifs de code** que le coordinateur a décidés pendant l'epic et renvoyés au
solde, et un quatrième ajouté le 2026-12-16 (code d'achat sur une ligne de base de vente, partie C), **hors du plafond de dette** de 85-8 (3 issues). Le solde proprement dit (dette plafonnée, manuels et contrat
de l'API relus d'un tenant, notes de version assemblées) est la story sœur **85-8b**. La story est déjà découpée :
elle ne se découpe pas davantage.*

## Story

En tant que **comptable qui tient les livres d'une société assujettie (toutes méthodes) et envoie des rappels**,
je veux **que le rappel d'une facture validée se rende toujours, et que Kesh ne propose jamais le code « sans impôt
préalable » là où il ne distingue rien (dette fiscale nette, taux forfaitaire)**,
afin que **ni un rappel ni une proposition ne me mettent devant un refus ou un code inutile, qu'une vente codée d'un
code d'achat ne sorte pas du décompte sans que je le sache, et que le décompte ne dépende pas d'un chemin de saisie
plutôt que d'un autre**.

## Contexte

Trois correctifs (plus un ajout, point 4), dans l'ordre de la décision du coordinateur (`REPRISE.md`, § « Découpage de 85-8 » et lignes « Pour
85-8 » ; `issues-a-ouvrir.md`, l. 85-89) :

1. **Le rappel n'est jamais refusé au rendu** (C-6-22 appliqué au bloc du rappel). La 85-6 a posé C-6-22 : *un rendu
   ne refuse jamais une pièce déjà validée* ; elle l'a appliqué aux conditions de paiement (réduites à une ligne
   « … »), et a renvoyé le rappel ici (Change Log de 85-6, revue de code P3, commit `c108eeee5` :
   « réduction des conditions déjà appliquée au rappel, même fonction ; ne suffit pas : il faut une règle de repli
   propre au bloc du rappel, au-delà de quelques lignes. Limite R059 du manuel inchangée. »). Le bloc du rappel ajoute
   **jusqu'à quatre lignes** de 4,5 mm sous le total (déjà réglé, reste à payer, frais de rappel, note des frais —
   `reminder_lines`, `crates/kesh-qrbill/src/pdf.rs:2593-2634`) ; la validation d'une facture **ne réserve pas** ce
   bloc (`controler_les_lignes`, `pdf.rs:1232`, doc l. 1218-1221 : « sans bloc de rappel : un rappel d'une facture
   qui remplit juste sa page peut être refusé au rendu ») ; la réduction des conditions ne libère au mieux que les
   lignes de conditions au-delà de la première. Le test `reminder_block_is_reserved_in_the_capacity_guard`
   (`pdf.rs:3753`) **exige aujourd'hui** qu'un rappel soit refusé là où sa facture tient. Le manuel le dit comme une
   limite (`facturation.tex:332`, marque `% R059`).
2. **`offert_a_la_methode` sur les chemins sans genre de document.** La règle de méthode du code d'achat « sans impôt
   préalable » (`offert_a_la_methode`, `crates/kesh-core/src/accounting/vat_lines_documents.rs:76-78` ; prédicat
   `est_sans_impot_prealable`, l. 315-320, lu par ses attributs : genre `purchase`, ni catégorie ni chiffre, suisse)
   n'est appliquée par la proposition **que pour le genre `Achat`** (`GenreDeDocument::admet_a_la_methode`,
   l. 59-65, appelée par `proposer_code`, `crates/kesh-core/src/accounting/vat_lines.rs:320-327`). Les chemins qui
   proposent **sans genre** (`genre_de_document: None`) proposent donc ce code à une date en TDFN ou au forfait, où
   aucun impôt préalable ne se déduit et où il ne distingue rien. Relevés : intégration de 85-7b, L1 (« proposition
   sans genre de SANSIP en TDFN, affichée comme valeur gardée » par le sélecteur, qui ne l'offre pas,
   `vat-code-select.ts:221-228`) ; 85-7b P4 LOW-2 ; décision du coordinateur : un test par chemin, **seule exception**
   le fournisseur de paiement d'une société **non inscrite**, qui garde ce code (85-7a, C-0-17 : il n'exige pas
   l'assujettissement).
3. **M-2, la concordance TVA et la base codée manquante** — *si la règle tient dans la story*. **Jugé ici : elle ne
   tient pas** (C-8a-6, motif à l'AC-9). Le constat part en issue P2 `bug` (texte déjà rédigé,
   `issues-a-ouvrir.md` l. 85), ouverte par l'orchestrateur à la PR de l'epic.
4. **Code d'achat sur une ligne de base de vente** (ajout du coordinateur du 2026-12-16, risque relevé par la fiche
   85-8b ; **priorité** de la story s'il est avéré). Vérifié au code (partie C) : **« un achat déclaré au chiffre d'une
   vente » n'est pas avéré** — une ligne de base codée d'un code `purchase` (ou `correction`) n'a **aucune**
   contribution au formulaire (`SANS_CONTRIBUTION_ADMISE`, `crates/kesh-core/src/accounting/vat_form.rs:726-729` ;
   branche `VatCodeKind::Purchase | VatCodeKind::Correction`, `est_base` → `Vec::new()`, l. 1754-1757). **Ce qui est
   avéré** : aucun des contrôles de fond (`controler_lignes`, rangs 1 à 10, `vat_lines.rs:375-420` et l. 600-648) ne
   regarde un code d'achat ou d'acquisition sur une ligne de **base d'un compte de produit** (le seul contrôle de genre
   par compte est le rang 8, code de **vente** au débit d'une **charge**, l. 646-648) ; une vente ainsi codée **sort du
   chiffre 200 sans aucun signal**. Chemins qui l'écrivent : l'écriture manuelle (`POST`/`PUT /journal-entries`),
   l'assistant (code saisi), le **recodage** de l'Epic 82 (code choisi par ligne, `routes/vat_recoding.rs:380`, `:412`,
   contrôlé par `controler_lignes`, `repositories/vat_recoding.rs:811`, `:1135`) ; puis, par héritage, l'**avoir et le
   solde** d'une facture dont l'écriture de vente a été recodée ainsi (miroir de la vente, contrôlé par
   `diminutions_tva::controler_sans_ecrire`, `repositories/diminutions_tva.rs:303-330`, qui ne connaît que les rangs).
   La facture validée par Kesh, elle, ne peut pas porter un tel code (`VAT_SALE_CODE_EXPECTED`, 85-4a ;
   `code_de_vente_admis`, `sale_documents_vat.rs:626`), et le recodage ne touche que les lignes **sans** code
   (`vat_recoding.rs:765`) : une écriture de facture codée par Kesh n'y est pas exposée. Correctif retenu : un
   **avertissement**, non un refus (partie C, C-8a-7).

**Ce que la story ne fait pas** : aucune migration ; aucun changement de règle du sélecteur (il filtre déjà le code
sans impôt préalable, `codeOffertALaMethode`) ; aucune clé i18n neuve pour le rappel (C-8a-4) — les seules clés neuves
sont celles de l'avertissement de la partie C ; aucun changement du contrat de l'API au sens d'un champ
(la proposition rend `null` là où elle rendait le code : changement de comportement documenté, AC-7) ; rien de ce que
porte 85-8b (test « SANSIP jamais hérité par avoir et solde », « type » → « rôle », guillemets du manuel, manuel
d'administration, notes assemblées).

## Critères d'acceptation

### Partie A — le rappel ne se refuse jamais (kesh-qrbill)

1. **AC-1 — Invariant.** Pour toute pièce dont le rendu de la **facture** réussit (`generate_qr_bill_pdf*` sans
   `reminder`), le rendu du **rappel** de la même pièce (mêmes lignes, même pied, mêmes mentions, mêmes notes, mêmes
   conditions, `reminder` quelconque) réussit aussi : **jamais** `QrBillError::TooManyLines` pour un rappel dont la
   facture se rend. La garde `ty < plancher` reste en place comme défense et oracle (elle ne doit plus jamais
   déclencher pour un rappel).
2. **AC-2 — Règle de repli du rappel, ordonnée et cumulative** (C-8a-1). Le rendu d'un rappel cherche la **première**
   disposition qui loge les lignes de la pièce, dans cet ordre ; chaque étape garde les précédentes :
   - **Étape 0** — rien ne change : le bloc complet sous le total, comme aujourd'hui (l'empreinte `S5-rappel` de
     `tests/fixtures/apres-85-6/` ne bouge pas).
   - **Étape 1** — *« déjà réglé » à gauche* (seulement s'il y a eu un règlement) : le libellé et le montant de
     « déjà réglé » passent **sur la ligne « reste à payer »**, à gauche, partant de `col_desc` ; le bloc perd une
     ligne ; aucune information perdue.
   - **Étape 2** — *la note des frais à gauche* (seulement s'il y a des frais) : la note
     (`invoice-pdf-reminder-fees-note`) passe **sur la ligne « frais de rappel »**, à gauche, partant de `col_desc`,
     en une ligne réduite par `raccourcir_a(…, POINTS_DE_SUSPENSION_DU_CORPS)` à la largeur libre (de `col_desc` à
     `col_unit − CONDITIONS_ECART`), au corps des mentions (`MENTION_TAILLE`) ; le bloc perd une ligne.
   - **Étape 3** — *les conditions de paiement à une ligne « … »* : la réduction existante de C-6-22 (`pdf.rs:845-877`),
     désormais une étape de la même fonction (DRY, AC-4).
   - **Étape 4** — *le bloc condensé sur la ligne du total* : plus aucune ligne sous le total pour le rappel ; à
     gauche du total, **à la place des conditions de paiement** (qui ne s'impriment pas sur ce rappel), une ligne de
     segments entiers séparés par « · » : « ‹reste à payer› ‹montant› » (toujours ; le total dû si aucun règlement,
     soit `amount_due`), puis « ‹frais de rappel› ‹montant› » (si frais), puis « ‹déjà réglé› ‹montant› » (si
     règlement), chaque segment **ajouté entier ou omis** (jamais coupé au milieu d'un montant), à la largeur
     `largeur_des_conditions(x_du_pied)`, au corps `CONDITIONS_TAILLE`. La note des frais n'est pas imprimée à cette
     étape (le montant de la QR comprend les frais).
   L'étape 4 ne consomme **aucune** hauteur au-delà de celle de la facture (conditions comprises à une ligne) : elle
   tient toujours dès que la facture tient — c'est ce qui rend l'AC-1 vraie **par construction**.
3. **AC-3 — Lisibilité garantie de l'étape 4.** Le premier segment (« reste à payer » et son montant) tient **toujours**
   à la largeur la plus étroite (`x_du_pied` au pied complet), dans les quatre langues (`fr`, `de`, `it`, `en` :
   libellés de `crates/kesh-i18n/locales/*/messages.ftl` l. 903 / 846), pour un montant de `99'999'999.99` : test sur
   les quatre locales. Aucun segment ne chevauche le libellé du total (`x + largeur < x_total`).
4. **AC-4 — Une seule fonction de repli** (DRY). La réduction des conditions de C-6-22 (aujourd'hui en ligne dans
   `draw_invoice_section`, `pdf.rs:845-877`) et la règle du rappel ne font **qu'une** fonction pure, appelée par le
   dessin, qui rend la disposition retenue (étape, lignes du bloc sous le total, textes à gauche, conditions) ; la
   facture sans rappel n'a que l'étape 3. `Reserve.rappel` compte des **lignes** (le bloc retenu), non plus un
   `Option<&ReminderPdf>` ; `reminder_block_height` (l. 2637) suit ou disparaît. `controler_les_lignes` reste sans
   rappel (la validation ne réserve pas le bloc : inutile désormais) ; sa doc (l. 1218-1221) est réécrite (le rappel
   ne peut plus être refusé).
5. **AC-5 — Manuel R059.** `docs/manual/fr/chapitres/utilisateur/facturation.tex:332` : la limite disparaît ; la règle
   dit ce qui se réduit et dans quel ordre (une phrase par étape au plus, marque `% R059` gardée), et que le rappel
   d'une facture validée se rend toujours. Pas de PDF commité.

### Partie B — `offert_a_la_methode` sur les chemins sans genre (kesh-core, kesh-api)

6. **AC-6 — La règle de méthode vaut pour toute proposition à une date assujettie** (C-8a-2). Dans
   `core_vat_lines::proposer_code`, branche `StatutTva::Assujetti`, le prédicat des rangs « compte » et « équivalence »
   applique `offert_a_la_methode(c, methode)` **quel que soit** `genre_de_document` (`None`, `Vente`, `Achat`). La
   branche `NonAssujetti` ne change pas : hors assujettissement, le code reste proposé (exception du fournisseur de
   paiement d'une société non inscrite, 85-7a, C-0-17) — et cela vaut pour tout chemin, ce que la fiche assume
   (C-8a-3). `GenreDeDocument::admet_a_la_methode` devient sans objet : retirée (ses quatre assertions de
   `vat_lines_documents_tests.rs:843-846` passent sur `offert_a_la_methode` ou sur `proposer_code`), ou gardée comme
   simple `admet` si un appelant subsiste au grep. Le code **saisi** et le rang **article** restent tels quels (le
   saisi n'est jamais filtré ; l'article est un rang de vente, où ce code n'est jamais admis).
7. **AC-7 — Un test par chemin**, chacun **rouge sans le correctif** (société en TDFN — et au forfait pour au moins le
   premier —, compte de charge dont le défaut est le code sans impôt préalable, retrouvé **par ses attributs**, jamais
   par son nom) :
   - (a) **route** `GET /api/v1/vat-codes/proposal?accountId=…&date=…` **sans contexte** : `vatCodeId: null`
     (dans `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, près de `la_proposition_d_un_code`, l. 1194) ;
   - (b) **écriture manuelle** : le même appel est celui de la saisie (`proposeVatCode(accountId, date)`,
     `frontend/src/lib/features/vat-codes/vat-codes.api.ts:46-64`, appelé par `JournalEntryForm.svelte:630-642`) ; le
     test (a) le couvre côté serveur ; côté écran, aucune règle locale (aucun code proposé hors serveur : relevé
     `grep defaultVatCodeId frontend/src/lib/features`) — **pas de test d'écran**, écrit au Change Log ;
   - (c) **assistant TVA de l'écriture** (Epic 82, `POST /api/v1/journal-entries/vat-assistant`,
     `routes/journal_entries.rs:1545-1560`, qui appelle `vat_lines::proposer_code`) : sans `vatCodeId`, la réponse ne
     porte pas le code (source et code nuls) — `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs` ;
   - (d) **fournisseur de paiement / rapprochement** (`contrepartie_tva::resoudre_codage_in_tx`,
     `routes/contrepartie_tva.rs:281`, appelé par `provider_accept.rs:1522` et `reconciliation.rs:4964`) : la ligne de
     contrepartie n'est pas codée de ce code en TDFN — `crates/kesh-api/tests/contrepartie_tva_e2e.rs`, à côté de
     `banque_tdfn_base_seule` (l. 594) et des frais PayPal (`paypal_frais_chf_et_frais_en_devise`, l. 1253) : un test
     banque **et** un test frais de prestataire ;
   - (e) **exception** : même montage, société **non inscrite** à la date (à côté de `banque_non_assujettie`,
     l. 635) : le code **reste** proposé et la ligne s'écrit comme avant le correctif (le test relit le comportement
     actuel à l'étape 0 et le fige) ;
   - (f) **recodage et appariement** (Epic 82, `crates/kesh-db/src/repositories/vat_recoding.rs:773` et `:1026`,
     `entree_du_compte` l. 885-908 : `genre_de_document: None`) : une ligne de charge d'une année en TDFN dont le
     compte a ce défaut n'est plus proposée à ce code ; raison `DefaultNotValid` (`classer_candidate`,
     `kesh-core/src/accounting/vat_recoding.rs:207-221`) — test dans le fichier qui teste déjà le recodage
     (`crates/kesh-api/tests/vat_pairing_e2e.rs`, ou le test du dépôt s'il existe ; relevé à l'étape 0) ;
   - (g) **cœur** : tests purs dans `crates/kesh-core/src/accounting/vat_lines_tests.rs` (ou
     `vat_lines_documents_tests.rs`, près de `l_achat_sans_impot_prealable`, l. 821) : `proposer_code` avec
     `genre_de_document: None` en `Effective` (proposé), `NetTaxRate` et `FlatRate` (non proposé, et l'équivalent pour
     la méthode est proposé s'il existe), `NonAssujetti` (proposé) ; même table pour `Some(Achat)` (inchangé) et
     `Some(Vente)` (jamais proposé).
8. **AC-8 — Inventaire des sites non résolus** (classe fermée « une proposition qui pose ce code hors méthode
   effective »). Au développement, `grep -rn "proposer_code(\|proposer_code_du_defaut(" crates --include=*.rs` (hors
   tests) est **recompté** et chaque appelant est écrit au Change Log avec son genre et le test qui le couvre. Relevé
   à la rédaction (`epic/tva-5-documents`, tête `669a40528`) :

   | Appelant | Genre | Couvert par |
   |---|---|---|
   | `kesh-db/src/repositories/vat_lines.rs:231` (`proposer_code`, route sans contexte, assistant) | `None` | AC-7 (a), (c) |
   | `kesh-api/src/routes/vat_codes.rs:716` (route, sans contexte) | `None` | AC-7 (a) |
   | `kesh-api/src/routes/journal_entries.rs:1546` (assistant TVA) | `None` | AC-7 (c) |
   | `kesh-api/src/routes/contrepartie_tva.rs:281` (rapprochement, prestataires) | `None` | AC-7 (d), (e) |
   | `kesh-db/src/repositories/vat_recoding.rs:773`, `:1026` (recodage, appariement) | `None` | AC-7 (f) |
   | `kesh-db/src/repositories/sale_documents_vat.rs:82` | `Some(Vente)` | AC-7 (g) (jamais admis) |
   | `kesh-db/src/repositories/supplier_documents_vat.rs:60` | `Some(Achat)` | inchangé (85-7b) |

   Le correctif étant dans `proposer_code` (cœur), **aucun appelant ne le contourne** ; un appelant neuf qui écrirait
   sa propre proposition hors de `proposer_code` serait le seul site non résolu — aucun au relevé. Côté écran, le
   miroir `codeOffertALaMethode` (`vat-code-select.ts:140`) reste la règle du sélecteur, inchangée.

### Partie C — code d'achat sur une ligne de base d'un compte de produit (kesh-core, kesh-api, écran)

13. **AC-13 — Avertissement neuf, au seul contrôle commun** (C-8a-7). `CodeAvertissementTva`
   (`kesh-core/src/accounting/vat_lines.rs:452-466`, liste fermée) reçoit une troisième valeur,
   `PurchaseCodeOnRevenue` → `"VAT_PURCHASE_CODE_ON_REVENUE"`, émise par **`controler_lignes`** (le contrôle de fond
   unique, que lisent l'écriture manuelle, l'assistant, le recodage, l'appariement, la validation des documents et
   les diminutions) pour toute ligne codée de rôle **non `tax`** (base ou base différée) passée sur un compte de type
   `Revenue`, dont le code est de genre `purchase` ou `acquisition` (lu par le genre, jamais par un nom), **au débit
   comme au crédit** ; forme JSON `{ code, line, group }` par `avertissement_json` (`repositories/vat_lines.rs`, même
   fonction). **Jamais un refus** : l'écriture se passe, la réponse le porte dans `warnings` et l'audit dans
   `vatWarnings`, comme `VAT_AMOUNT_DEVIATION`.
14. **AC-14 — Un test par chemin** (rouge sans le correctif ; codes retrouvés par genre ; compte de produit de type
   `Revenue`) :
   - (a) **écriture manuelle** `POST /journal-entries` : vente au crédit d'un produit, ligne de base codée d'un code
     d'impôt préalable → `201`, `warnings` porte `VAT_PURCHASE_CODE_ON_REVENUE` avec `line` ; même écriture codée d'un
     code de vente → aucun avertissement (`journal_entries_vat_e2e.rs`) ; `PUT` idem (une ligne) ;
   - (b) **assistant** `POST /journal-entries/vat-assistant` avec `vatCodeId` d'achat sur un compte de produit :
     `warnings` le porte (`journal_entries_vat_assistant_e2e.rs`) ;
   - (c) **recodage** (application d'un code d'achat choisi sur une ligne de produit sans code) : l'avertissement est
     rendu par la vérification à blanc et par l'application (`vat_recoding_e2e.rs`, à côté du test du rang 8,
     l. 1263 / 1436) ;
   - (d) **avoir et solde** d'une facture dont l'écriture de vente a été recodée ainsi : le miroir **hérite** du code
     (règle de l'epic, principe 3) et l'écriture se passe ; la réponse de l'avoir et du règlement porte l'avertissement
     neuf dans `warnings` (au lieu d'être jeté avec les avertissements base × taux, C-5-8 : voir AC-15)
     (`diminutions_codees_e2e.rs`) ;
   - (e) **pur** (`vat_lines_tests.rs`) : table genre {`sale`, `outside`, `purchase`, `acquisition`, `correction`} ×
     type de compte {`Revenue`, `Expense`, `Asset`} × côté {débit, crédit} × rôle {base, tax} : l'avertissement
     seulement pour (`purchase` | `acquisition`, `Revenue`, base, les deux côtés) ; `correction` exclu (C-8a-9).
15. **AC-15 — Les diminutions transmettent cet avertissement.** `diminutions_tva::controler_sans_ecrire` jette les
   avertissements (C-5-8) ; il **garde** `VAT_PURCHASE_CODE_ON_REVENUE` et l'ajoute aux `warnings` de l'avoir et du
   règlement (forme de 85-5, `invoice-warnings` côté écran) ; les avertissements base × taux restent jetés. La
   décision de codage (coder ou replier) **ne change pas** : l'avertissement n'est pas un refus repliable
   (`refus_repliable`, l. 197-210, inchangé).
16. **AC-16 — Écran et textes.** Les trois tables d'avertissements de l'écran qui nomment `VAT_AMOUNT_DEVIATION`
   (`frontend/src/lib/features/journal-entries/vat-entry-warnings.ts`, `vat-recoding/vat-recoding.ts`,
   `invoices/invoice-warnings.ts`) reçoivent la valeur neuve, avec une clé par table dans les quatre locales de
   `crates/kesh-i18n/locales/*/messages.ftl` ; texte (fr) : « Ligne { $line } : un code d'achat sur un compte de
   produit — cette vente n'entre pas au chiffre 200 du décompte. Vérifiez le code. » — **sans** chiffre en dur si une
   garde l'interdit (LOW de l'intégration 85-5, « chiffre 200 » écrit en dur : suivre la convention relevée à l'étape 0
   et, à défaut, « n'entre pas au chiffre d'affaires du décompte ») ; `sitesTotal` recompté par la garde ;
   capture d'écran de l'avertissement sur l'écriture manuelle et sur le recodage (thème clair). Tests Vitest des trois
   tables (libellé de la valeur neuve).
17. **AC-17 — Documentation.** `docs/api-external.md` : la liste des avertissements des écritures (près de la table
   des rangs, l. 540) et la section des changements de l'Epic 85 (« ⚠️ avertissement neuf ») ; manuel FR (chapitre de
   la saisie codée, `rapports-comptables.tex`, à côté de la règle du rang 8) : une phrase.
18. **AC-18 — Inventaire des sites non résolus** (classe « une ligne de base d'un compte de produit codée d'un code
   d'achat, sans signal »). Le seul point de passage est `controler_lignes` : au développement, `grep -rn
   "controler_lignes(" crates --include=*.rs` (hors tests) est recompté, chaque appelant listé au Change Log avec ce
   qu'il fait des avertissements (rendus, audités, jetés). Relevé à la rédaction (tête `669a40528`) : cœur
   `core_vat_lines::controler_lignes` appelé par `kesh-db/src/repositories/vat_lines.rs:213` (lui-même appelé par
   `journal_entries.rs:938` et `:2952` — création et modification d'écriture, donc tout document passant par
   `create_in_tx` — et par `diminutions_tva.rs:321`), `vat_recoding.rs:811` et `:1135` (recodage, appariement),
   `kesh-api/src/routes/journal_entries.rs:1626` (assistant). `journal_entry_fx::controler_lignes`
   (`journal_entries.rs:910`, `:2877`) est un homonyme des écritures en devise, hors TVA : à confirmer à l'étape 0.
   Comme la ligne de type `LigneACoder` porte déjà `account_type` (`vat_concordance.rs:582-589` le pose), aucun
   appelant n'a de lecture neuve à faire. Un appelant qui **jette** les avertissements est un site non résolu, sauf
   motif écrit (C-5-8 pour base × taux seulement).

### Documentation, contrat

9. **AC-9 — M-2 ne tient pas ici : écrit, et routé en issue** (C-8a-6). La fiche ne livre pas la règle de
   concordance des bases. Motif (relu au code) : la concordance (`kesh-core/src/accounting/vat_concordance.rs:607`,
   `concorder`) ne lit des comptes de produit que les lignes **codées** (clause (ii) de
   `kesh-db/src/repositories/vat_concordance.rs:48-87`) ; rapprocher les bases déclarées des chiffres 200 à 230 du
   chiffre d'affaires des comptes de produit exige (1) une **troisième clause** de lecture (les lignes non codées des
   comptes portant une base codée dans la période), (2) un **genre d'écart neuf** dans une liste fermée tenue en
   miroir par l'écran (`frontend/src/lib/features/vat-form/vat-concordance-labels.ts`, garde G33 (g) de
   `textes_coherents.rs`, quatre locales, `docs/api-external.md`, manuel), et surtout (3) une **décision produit**
   sur ce qu'est un mouvement non codé légitime d'un compte de produit codé — reclassement entre comptes de produit,
   ligne en devise jamais codée (C-82-5-9), écriture d'une année non servie (C-0-4), écriture de clôture, mode
   reçu — sans laquelle l'écart signalerait ce dont Kesh n'est pas sûr (principe 8 de l'epic). Le risque immédiat est
   borné : l'écriture fautive d'origine (H1 de 85-5) n'a jamais été publiée (85-5 la corrige dans le même epic) ; il
   reste l'écriture manuelle ou retouchée par le recodage. **Action** : l'issue P2 `bug` « La concordance TVA ne
   relève pas une ligne de base codée manquante » (texte de `issues-a-ouvrir.md` l. 85, avec l'exemple de
   l'exportation 1000.00 / escompte 20.00 et, ajoutée, la liste des mouvements légitimes à trancher ci-dessus) est
   ouverte **par l'orchestrateur** à la PR de l'epic ; la story n'ouvre rien, ses commits ne portent aucun `refs`.
10. **AC-10 — `docs/api-external.md`** : le paragraphe « Achat sans impôt préalable » (l. 1024-1033) généralise la
   règle : à une date en TDFN ou au forfait, le code n'est **proposé par aucun chemin** — `GET /vat-codes/proposal`
   avec ou sans contexte (`vatCodeId: null`), `POST /journal-entries/vat-assistant`, l'acceptation d'un rapprochement
   et des frais de prestataire (PayPal, Wise, Stripe), le recodage ; hors assujettissement, il reste proposé. Phrase
   « ⚠️ comportement » dans la section des changements de l'Epic 85, sans numéro de version (convention de l'epic :
   « depuis la release de l'Epic 85 », remplacée au tag par 85-8b / la liste de contrôle de la release).
11. **AC-11 — Manuel FR** : `rapports-comptables.tex:944-953` (« Posé comme code par défaut d'un compte de charge, il
   est proposé à la saisie comme tout autre code… Une facture fournisseur ne le propose pas dans une année au taux de
   la dette fiscale nette… ») → « Kesh ne le propose nulle part dans une année au taux de la dette fiscale nette ou au
   taux forfaitaire (saisie, assistant, rapprochement, frais de prestataire, recodage, facture fournisseur) ; hors
   inscription, il reste proposé. » ; `factures-fournisseurs-et-paiements.tex:198-199` relu (déjà juste pour la
   facture fournisseur) ; aucun autre site (grep `sans impôt préalable` sur `docs/manual/fr`, relevé : six sites,
   AC-7 du Change Log). Pas de PDF.
12. **AC-12 — Ni audit, ni RBAC, ni multi-société neufs.** Aucune route ni action d'audit ajoutée ; les routes
   touchées par les tests (proposition, assistant, acceptations) gardent leur RBAC et leur filtre de société
   (aucune ligne de leur garde ne change). Les traces d'audit existantes de l'acceptation (`override_none`, la
   proposition écartée, `contrepartie_tva.rs:302-321`) suivent la proposition : en TDFN, plus de proposition
   écartée pour ce code — écrit au Change Log, testé par (d).

## Tâches

- [ ] **T0 — Étape 0** : relire au code chaque ligne citée (pdf.rs l. 845-877, 1094-1113, 1218-1221, 2593-2642,
  3753 ; vat_lines.rs l. 276-340 ; vat_lines_documents.rs l. 55-78 ; contrepartie_tva.rs l. 270-330) ; recompter
  l'AC-8 ; lire comment `sources.sha256` de `tests/fixtures/apres-85-6/` est contrôlé (`pdf_avant_apres_e2e.rs:421`,
  `rendu_avant_apres.rs`) et s'il faut le recapturer après le changement de `pdf.rs` (REPRISE : « à recapturer
  seulement si une story change le rendu des références » — l'étape 0 du rappel ne change pas `S5`) ; relever le
  comportement actuel de `banque_non_assujettie` (AC-7 (e)).
- [ ] **T1 — Tests d'abord, partie A** (AC-1 à AC-3) : écrire les tests rouges (section *Tests prescrits*) ; inverser
  `reminder_block_is_reserved_in_the_capacity_guard`.
- [ ] **T2 — Repli du rappel** (AC-2, AC-4) : fonction pure de disposition, `Reserve.rappel` en lignes, dessin des
  textes à gauche (étapes 1, 2) et de la ligne condensée (étape 4), conditions de C-6-22 rebranchées ; doc de
  `controler_les_lignes`.
- [ ] **T3 — Tests d'abord, partie B** (AC-7) : (a) à (g), rouges sur la tête.
- [ ] **T4 — Règle de méthode dans `proposer_code`** (AC-6) ; sort d'`admet_a_la_methode` ; docs des fonctions
  (`offert_a_la_methode` : « toute proposition à une date assujettie », plus « ligne de facture fournisseur »
  seulement ; `EntreeProposition::genre_de_document`).
- [ ] **T4b — Partie C, tests d'abord puis code** (AC-13 à AC-18) : tests (a) à (e) rouges ; valeur neuve de
  `CodeAvertissementTva` et son émission dans `controler_lignes` ; `controler_sans_ecrire` qui la garde ; trois tables
  d'écran, clés quatre locales, Vitest ; inventaire de l'AC-18 au Change Log.
- [ ] **T5 — Mutations** (section *Mutations*), journal sous `e858a/`.
- [ ] **T6 — Documentation** : manuel (AC-5, AC-11), `docs/api-external.md` (AC-10) ; M-2 écrit (AC-9, rien d'autre).
- [ ] **T7 — Captures** : PDF des étapes 0 à 4 d'un rappel (exemple `crates/kesh-qrbill/examples/capture_qr_facture.rs`,
  étendu de cinq cas de rappel), images sous `kesh-gate-logs/epic-tva/epic-85/e858a/captures/`, jointes au Change Log
  et au prompt de revue.
- [ ] **T8 — Gates** (consignes communes) : `cargo fmt --check` ; clippy par `lourd.sh` ; nextest complète par
  `place.sh` + `nextest.sh 8a …` ; `front.sh 8a …` (partie C) ; E2E partiel (`e2e.sh`, specs des rappels, du
  rapprochement, de la saisie codée et du recodage : `reminders`, `dunning-roundtrip`, `provider-vat-review`,
  `journal-entry-vat*`, `vat-recoding*` — noms relevés à l'étape 0) au dernier commit de code.
- [ ] **T9 — Notes de version** (section ci-dessous) et Change Log.

## Tests prescrits (écrits avant le code ; chacun rouge sans lui)

**kesh-qrbill (`src/pdf.rs`, module `tests`)** — helpers existants : `invoice_fixture`, `piece`, `chiffrees`,
`controle_de`, `textes_du_pdf`, `reminder`, `facture_deux_taux`, `coder`, `largeur_mm`.

- `un_rappel_se_rend_des_que_sa_facture_se_rend` (AC-1) — remplace `reminder_block_is_reserved_in_the_capacity_guard`
  (qui affirme l'inverse) : pour `n` de 1 à 12, et pour chacune des configurations {sans pied ; pied codé à deux taux
  avec mention ; conditions courtes ; conditions de 200 caractères ; avec et sans notes}, et chacun des quatre blocs
  {réglé + frais ; réglé seul ; frais seuls ; rien}, `facture_ok ⇒ rappel_ok`, et il existe au moins un `n` où la
  facture est **pleine à la ligne près** (`controle_de` accepte `n`, refuse `n + 1`).
- `rappel_complet_sur_une_facture_pleine_a_la_ligne_pres` (AC-1, AC-2 étape 4) : facture codée (pied complet, une
  mention), lignes = place exacte du contrôle, conditions longues, bloc complet (réglé 1000.00, reste 286.20,
  frais 20.00) → rendu accepté ; aucun texte de rappel sous le total ; à gauche du total, une ligne qui commence par
  « Amount due CHF 286.20 » (fixture en anglais : libellés de `QrBillI18n::default()`), segments entiers, sans
  chevaucher « Total » ; aucune ligne de conditions.
- `le_repli_s_arrete_a_la_premiere_etape_qui_suffit` (AC-2) : quatre pièces construites pour que l'étape 1, 2, 3, puis
  4 soit la première qui loge (lignes = place à l'étape k, pas à k − 1) ; pour chacune, les textes attendus et
  seulement eux : étape 1 → « Already paid » sur l'ordonnée de « Amount due », à `col_desc` ; étape 2 → note réduite
  terminée par « … » (U+2026) sur l'ordonnée de « Reminder fees », largeur < `col_unit − col_desc` ; étape 3 →
  conditions à une ligne « … » et bloc à deux lignes ; étape 4 → ligne condensée. Et une pièce à l'étape 0 : rendu
  identique à aujourd'hui (l'empreinte `S5-rappel` de `tests/fixtures/apres-85-6/` passe, test existant).
- `la_ligne_condensee_garde_le_reste_a_payer_dans_les_quatre_langues` (AC-3) : `i18n_de(l)` pour `fr`, `de`, `it`,
  `en`, montants `99'999'999.99`, `x_du_pied` au pied complet : le premier segment tient entier ; un segment qui ne
  tient pas est omis, jamais coupé (aucun texte ne se termine par un chiffre suivi de « … »).
- `une_facture_sans_rappel_ne_change_pas` : le test existant `un_rendu_ne_refuse_jamais_une_piece_validee_pour_ses_conditions`
  (l. 7577) et `la_reduction_des_conditions_part_du_texte_source` (l. 7630) restent verts sans modification (DRY de
  l'AC-4).

**kesh-core** : AC-7 (g) — table `proposer_code` × {genre `None`, `Vente`, `Achat`} × {`Effective`, `NetTaxRate`,
`FlatRate`, non assujetti} × {défaut = code sans impôt préalable, défaut = impôt préalable ordinaire} ; en TDFN avec
une équivalence active pour la méthode, l'équivalent est proposé (source `equivalence`). Fixtures fictives
(`CodeLu` construits par attributs), aucun nom du jeu suisse.

**kesh-api** : AC-7 (a), (c), (d), (e), (f), par HTTP, montage `common::tva_contrepartie` (codes retrouvés par genre,
catégorie et méthodes : `code_du_jeu`, ou un code propre `code_propre` aux attributs du code sans impôt préalable).

## Mutations (jouées au développement, rouges puis rétablies, journal `e858a/mut-*.log`)

- **M-A1** : l'étape 4 retirée (le repli s'arrête à l'étape 3) → `rappel_complet_sur_une_facture_pleine…` et
  `un_rappel_se_rend_des_que_sa_facture_se_rend` rouges (`TooManyLines`).
- **M-A2** : étapes 1 et 3 échangées → `le_repli_s_arrete_a_la_premiere_etape_qui_suffit` rouge (conditions réduites
  alors que l'étape 1 suffisait).
- **M-A3** : segment coupé au lieu d'être omis (`raccourcir_a` sur la ligne condensée) →
  `la_ligne_condensee_garde_le_reste_a_payer…` rouge.
- **M-B1** : `offert_a_la_methode` rendu à la seule branche `Achat` (état d'avant) → AC-7 (a), (c), (d), (f), (g) rouges.
- **M-B2** : `offert_a_la_methode` appliqué aussi hors assujettissement → AC-7 (e) et la ligne « non assujetti » de (g)
  rouges.
- **M-C1** : l'avertissement restreint au crédit → AC-14 (d) (avoir, au débit du produit) et la ligne « débit » de (e)
  rouges.
- **M-C2** : l'avertissement étendu au genre `correction` → ligne `correction` de (e) rouge.
- **M-C3** : `controler_sans_ecrire` jette de nouveau tous les avertissements → AC-14 (d) rouge.

## Dev Notes

### Partie A — où et comment

- **Géométrie** (`pdf.rs`) : `col_desc = left`, `col_qty = left + 90`, `col_unit = left + 110`, `col_tot = left + 160`
  (l. 774-778) ; pas du rappel `REMINDER_LINE_STEP = 4.5` (l. 2551) ; `LIGNE_PAS = 5.0` ; `plancher_des_lignes`
  (l. 1100-1113) ajoute `reminder_block_height` (l. 2637-2642, nombre de lignes × 4,5 mm). Les libellés du bloc sont
  à `col_unit` (étiquettes courtes, `REMINDER_LABEL_MAX_CHARS = 23`), la note à `col_desc` en pleine largeur
  (`REMINDER_NOTE_MAX_CHARS = 78`) — dessin l. 1013-1030. L'espace **à gauche de `col_unit`** sur les lignes « reste à
  payer » et « frais » est libre : c'est là que vont « déjà réglé » (étape 1) et la note (étape 2).
- **Réduction existante** (C-6-22, l. 845-877) : `place(lignes_de_conditions)` calcule la place par
  `place_des_lignes(plancher_des_lignes(content_floor, &Reserve{…, rappel}))`. Elle devient l'étape 3 de la fonction
  pure unique (AC-4) — nom au choix du développement, par exemple `disposition_sous_le_total(besoin, &base, rappel,
  conditions, i18n, largeurs) -> Disposition` ; elle essaie les étapes dans l'ordre et rend la première qui loge,
  ou l'étape 4 (qui loge toujours si la facture loge). Le dessin lit la disposition ; il ne recalcule rien.
- **Pourquoi la facture ne réserve toujours pas le bloc** : avec l'étape 4, réserver serait refuser à la validation
  une facture que son rappel saurait rendre ; la validation reste celle de 85-6 (C-6-11, C-6-14).
- **Étape 4 et conditions** : le rappel est dû maintenant ; les conditions de la facture d'origine (délai de paiement)
  y ont moins de sens que le reste à payer. Elles ne sont omises qu'à l'étape 4, la dernière (C-8a-1).
- **Libellés** : ceux du bloc (`invoice-pdf-settled`, `invoice-pdf-amount-due`, `invoice-pdf-reminder-fees`,
  `invoice-pdf-reminder-fees-note`, `types.rs:351-355`) ; séparateur « · » écrit dans le code (invariant de langue,
  déjà employé par les libellés des codes TVA de l'écran) ; aucune clé neuve (C-8a-4). Montants par la même
  closure `money` que `reminder_lines` (l. 2594-2603) — à extraire en fonction si deux sites l'emploient (DRY).
- **WinAnsi** : « · » (U+00B7) et « … » (U+2026) sont dans WinAnsi (le second est déjà imprimé par 85-6,
  `POINTS_DE_SUSPENSION_DU_CORPS`) ; vérifier au code la garde « sans hors-WinAnsi » de 85-6 (AC-13 de 85-6) et
  l'y faire passer.
- **Ce qui reste hors de la story** : la facture sur plusieurs pages (#1374, epic séparé) ; l'avoir sans contrôle de
  capacité à la création (registre, issue P3 au-delà du plafond de 85-8).

### Partie B — où et comment

- Correctif d'une ligne dans `proposer_code` (`vat_lines.rs:322-327`) : le prédicat `admis` de la branche
  `Assujetti` devient `genre.is_none_or(|g| g.admet(c)) && offert_a_la_methode(c, methode)`. Le prédicat de la
  branche `NonAssujetti` (l. 307-313) et le rang article (l. 287-305) ne bougent pas.
- **Équivalence** : `equivalent_pour_la_methode(entree.equivalences, methode, admis)` reçoit le même `admis` : un
  équivalent pour la méthode qui serait lui-même « sans impôt préalable » est sauté aussi (cohérent).
- **Effet aval** : `contrepartie_tva::resoudre_codage_in_tx` (l. 270-330) : `lue.code` devient `None` en TDFN pour ce
  défaut → `Codage::sans_lecture` (ligne non codée, comme pour un défaut absent) ; `ChoixTva::SansCode` ne crée plus
  d'ombre (`proposition_ecartee`) pour ce code. Le choix explicite (`ChoixTva::Code(id)`) n'est pas filtré (la règle
  porte sur la proposition, non sur le refus — C-8a-2).
- **Assistant** : `vat_assistant` (`journal_entries.rs:1545-1560`) reçoit `proposition.code_id = None` → code `None`,
  source `None` ; l'écran masque déjà l'assistant d'un achat hors méthode effective (`vat-assistant.ts:237-252`).
- **Recodage** : `classer_candidate` rend `DefaultNotValid` (défaut présent, société assujettie, rien de proposé) —
  libellé existant de l'écran du recodage, aucune clé neuve.
- Jamais de nom de code en dur : tests et code passent par `est_sans_impot_prealable` (attributs).

### Fichiers touchés (prévision)

| Fichier | Partie | Nature |
|---|---|---|
| `crates/kesh-qrbill/src/pdf.rs` | A | code + tests |
| `crates/kesh-qrbill/examples/capture_qr_facture.rs` | A | captures |
| `crates/kesh-core/src/accounting/vat_lines.rs`, `vat_lines_documents.rs`, leurs tests | B | code + tests |
| `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `contrepartie_tva_e2e.rs`, `vat_pairing_e2e.rs` (ou test du recodage relevé à T0) | B | tests |
| `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `rapports-comptables.tex` | A, B | manuel |
| `docs/api-external.md` | B, C | contrat |
| `crates/kesh-core/src/accounting/vat_lines.rs` (`CodeAvertissementTva`, `controler_lignes`) + tests | C | code + tests |
| `crates/kesh-db/src/repositories/diminutions_tva.rs` (`controler_sans_ecrire`) | C | code |
| `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`, `diminutions_codees_e2e.rs` | C | tests |
| `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` | C | textes |
| `frontend/src/lib/features/{journal-entries/vat-entry-warnings.ts,vat-recoding/vat-recoding.ts,invoices/invoice-warnings.ts}` + tests, `i18n-keys.test.ts` (`sitesTotal`) | C | écran |
| `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` | B, C | manuel |

## Dérogation à la règle de splitting

Avec la partie C (ajoutée par le coordinateur après la rédaction des parties A et B), la story touche **six modules** :
`kesh-qrbill`, `kesh-core`, `kesh-db`, `kesh-api` (tests), `kesh-i18n`, `frontend`. Dérogation motivée : (1) la story
est **déjà issue d'un découpage** (85-8 → 85-8a / 85-8b) et le fichier d'epic interdit de redécouper sans accord de
l'orchestrateur ; (2) les trois parties sont **indépendantes** (aucun fichier de code commun hors
`vat_lines.rs`, où B et C touchent deux fonctions distinctes) et chacune est **petite** : A est une fonction pure de
`pdf.rs`, B une ligne de `proposer_code`, C une valeur de liste fermée et ses miroirs mécaniques ; (3) la revue peut
se faire partie par partie (lentilles braquées). Risque accepté : une boucle de revue plus longue. **Découpage
proposé à l'orchestrateur, non appliqué** : 85-8a1 (A + B, sans écran) et 85-8a2 (C, avertissement et écran), C en
premier si la priorité du coordinateur l'exige. M-2, qui aurait ajouté une lecture de concordance et une décision
produit, est routé en issue (AC-9).

### Recoupements

- **85-8b** (écrite en parallèle) touche aussi `facturation.tex` (guillemets `«~…~»`) : le second arrivé garde les deux
  intentions ; 85-8a ne touche que la règle R059 (l. 332) et rien d'autre de ce fichier.
- **Epic 106 du mainteneur** (106-2 désignation sur plusieurs lignes, 106-8 métadonnées) passe par
  `kesh-qrbill/src/pdf.rs` avant l'Epic 85 (REPRISE, note du 2026-12-16) : si `lignes_imprimees` compte plusieurs
  lignes par désignation, la règle de repli n'en dépend pas (elle compare `besoin` à `place`) ; le second arrivé
  résout, tests de l'AC-1 rejoués.
- `sources.sha256` de `apres-85-6/` : voir T0.

### Références

- `REPRISE.md` (§ « Découpage de 85-8 », « Pour 85-8 (rappel, C-6-22…) », intégration 85-7b L1/L2) ;
  `issues-a-ouvrir.md` l. 85-89.
- Fiche 85-6 : AC-4, AC-5, AC-6, C-6-14, C-6-22, Change Log revue P3 (`c108eeee5`).
- Fiche 85-7a : C-0-17 (registre), MEDIUM-1 de la revue P4 (`proposable_avec_la_tva`) ; fiche 85-7b : revue P3
  MEDIUM-1 (`admet_a_la_methode`, `codeOffertALaMethode`).
- Conception : § 1.3 (ordre de proposition), principe 8 de l'epic (signaler ce dont on est sûr).

## Dépendances (à recontrôler par la validation)

- **85-6** (fusionnée) : `controler_les_lignes` sans rappel, `format_du_pied` sans rappel (C-6-14 : le rappel prend le
  format de sa facture), réduction des conditions `pdf.rs:845-877`, `raccourcir_a` et `POINTS_DE_SUSPENSION_DU_CORPS`,
  `CONDITIONS_TAILLE`, `MENTION_TAILLE`, `largeur_des_conditions`, `x_du_pied`. La story les **réemploie** ; elle ne
  change ni la validation ni le format du pied.
- **85-6b1** (fusionnée) : la mention d'autoliquidation compte comme une mention ; aucune incidence sur le bloc du
  rappel.
- **85-7a / 85-7b** (fusionnées) : `est_sans_impot_prealable`, `offert_a_la_methode`, `forme_admise_achat`,
  `GenreDeDocument::Achat`, `proposable_avec_la_tva` ; le sélecteur `codeOffertALaMethode`. La story attend d'elles
  que le genre `Achat` filtre déjà la méthode (inchangé ici, la règle devient générale).
- **85-4a** (fusionnée) : `GenreDeDocument::Vente`, `code_de_vente_admis` (le code sans impôt préalable n'y passe
  jamais).
- **85-5** (fusionnée) : H1 corrigé (C-5-21) — prémisse du motif de l'AC-9 (« l'écriture fautive d'origine n'a jamais
  été publiée »).
- **85-1, 85-2, 85-3, 85-4b** : aucune attente.
- **85-8b** (sœur) : elle porte le test « SANSIP jamais hérité par avoir et solde », le refus « type » → « rôle », les
  guillemets, le manuel d'administration, les notes assemblées et l'ouverture des issues au-delà du plafond ; elle
  **reprend les notes de version** de cette fiche. 85-8a n'écrit rien de ce qui est à elle.
- **85-8** (fiche cadre) : sa ligne « Pour 85-8 » des trois correctifs est portée ici ; le cadre est remplacé par
  85-8a + 85-8b (registre, orchestrateur).

## i18n, audit, RBAC, multi-société, écran

- **i18n** : aucune clé neuve pour le rappel (C-8a-4) ; partie C : une clé par table d'avertissements, quatre
  locales (AC-16), `sitesTotal` recompté par la garde.
- **Audit** : aucune action neuve ; effet sur `override_none` écrit (AC-12) ; partie C : l'avertissement neuf entre
  dans `vatWarnings` des entrées d'audit existantes (écriture, recodage, avoir, règlement), testé sur une au moins.
- **RBAC, multi-société** : aucune route neuve ni modifiée ; les tests HTTP passent par les rôles existants et une
  seconde société n'est pas requise (aucune lecture neuve : le type de compte est déjà lu).
- **Écran** : partie C seulement (trois tables d'avertissements) ; charte d'interface : aucun composant neuf
  (avertissements déjà rendus par leurs composants) ; captures : PDF du rappel (T7) et avertissement neuf (AC-16).

## Notes de version (à assembler par 85-8b)

- **Rappels** : le rappel d'une facture validée se rend toujours, même quand la facture remplit sa page. Faute de
  place, Kesh resserre le bloc du rappel dans cet ordre : « déjà réglé » sur la ligne du reste à payer, la note des
  frais sur la ligne des frais (réduite par « … »), les conditions de paiement à une ligne, puis, en dernier, le
  reste à payer, les frais et le déjà-réglé sur la ligne du total, à la place des conditions. La limite « le rappel
  d'une facture qui remplit sa page peut être refusé » disparaît.
- **TVA, code « sans impôt préalable »** : dans une année au taux de la dette fiscale nette ou au taux forfaitaire, il
  n'est plus proposé nulle part — saisie d'une écriture, assistant TVA, rapprochement bancaire, frais de prestataire
  de paiement, recodage (il ne l'était déjà plus pour la facture fournisseur). Hors inscription, il reste proposé.
  ⚠️ API : `GET /vat-codes/proposal` (sans contexte) et `POST /journal-entries/vat-assistant` rendent `null` au lieu
  de ce code à ces dates.
- **TVA, code d'achat sur un compte de produit** : une écriture (saisie, assistant, recodage, avoir ou solde qui en
  hérite) dont une ligne de produit porte un code d'achat ou d'acquisition est désormais **signalée** : cette vente
  n'entre pas au chiffre d'affaires du décompte. Jamais refusée. ⚠️ API : avertissement neuf
  `VAT_PURCHASE_CODE_ON_REVENUE` dans `warnings` (et `vatWarnings` à l'audit) ; l'avoir et le règlement le
  transmettent.

## Choix autonomes et questions produit

- **C-8a-1** — *Ordre du repli du rappel.* Contexte : il faut libérer jusqu'à 18 mm sans refuser. Retenu : d'abord ce
  qui ne perd rien (déjà réglé à gauche), puis la note (réduite), puis les conditions (réduite, comme C-6-22), enfin
  le bloc condensé sur la ligne du total à la place des conditions — seule étape qui garantit l'AC-1. Alternatives :
  conditions d'abord (ordre de 85-6 : perd du texte de la facture avant le texte du rappel) ; refuser au-delà
  (contraire à C-6-22) ; réserver le bloc à la validation (refuserait des factures que le rappel saurait rendre) ;
  plusieurs pages (#1374, hors epic). Réversible : fonction pure unique, ordre en un endroit.
- **C-8a-2** — *La règle de méthode porte sur la proposition, pas sur le refus.* Un code choisi explicitement n'est
  pas refusé en TDFN (il est valable en toutes méthodes, C-0-17) ; seule la proposition change, partout. Alternative :
  refuser le code hors effective (ferait échouer des saisies existantes). Réversible.
- **C-8a-3** — *Exception hors assujettissement, pour tout chemin.* La décision du coordinateur nomme le fournisseur
  de paiement d'une société non inscrite ; la règle étant celle de `offert_a_la_methode` (« hors assujettissement,
  la règle ne s'applique pas »), elle vaut pour tous les chemins à une date non assujettie. Testé sur le chemin
  nommé (AC-7 (e)) et en pur (AC-7 (g)).
- **C-8a-4** — *Aucune clé i18n neuve pour le rappel condensé* : segments composés des libellés existants et du
  séparateur « · » invariant. Alternative : une clé gabarit par locale (quatre clés, garde i18n) — sans gain de sens.
- **C-8a-5** — *Le recodage suit la règle* (non nommé par le coordinateur, même classe : proposition sans genre).
  Alternative : l'exempter (laisserait un chemin proposer ce que les autres ne proposent plus — incohérent).
- **C-8a-6** — *M-2 ne tient pas dans la story* (AC-9) : issue P2 `bug` ouverte par l'orchestrateur à la PR.
- **C-8a-7** — *Code d'achat sur un compte de produit : avertir, non refuser.* Contexte : vérification demandée par
  le coordinateur ; « achat au chiffre d'une vente » non avéré (aucune contribution d'une base d'achat), « vente
  absente du chiffre 200 sans signal » avéré. Retenu : avertissement émis par le contrôle commun, sur tous les
  chemins. Alternative écartée : un rang de refus symétrique du rang 8 — il bloquerait des écritures légitimes dont
  Kesh n'est pas sûr qu'elles soient fautives (une diminution d'achat — escompte ou rabais obtenu — que le plan
  comptable d'une société range dans un compte de type produit hérite du code d'achat, principe 3) ; principe 8
  (« signaler, jamais bloquer, sauf certitude »). Réversible : passer de l'avertissement au refus est un rang de plus
  (Q-8a-3).
- **C-8a-8** — *L'avoir et le solde héritent du code et transmettent l'avertissement* (AC-15) : la règle « une
  diminution hérite du code de la ligne diminuée » n'est pas reposée ; la diminution est cohérente avec sa vente
  (toutes deux hors du chiffre 200), et l'utilisateur est averti au moment où il diminue.
- **C-8a-9** — *Genre `correction` exclu de l'avertissement* : un code de correction de l'impôt préalable (chiffres
  410, 415, 420, `vat_codes.rs:89`) peut légitimement s'appuyer sur un produit (réduction de la déduction liée à des
  fonds reçus et comptabilisés en produit) ; sa ligne de base n'a, comme celle d'un achat, aucune contribution
  (`SANS_CONTRIBUTION_ADMISE`) et ne retire donc rien que Kesh puisse dire faux. Seuls `purchase` et `acquisition`
  — un code d'impôt préalable ou d'acquisition sur un produit n'a pas d'usage que la fiche connaisse hors de la
  diminution d'achat de C-8a-7, qui est signalée sans être refusée. À revoir avec Q-8a-3.
- **Q-8a-3** — *Refuser plutôt qu'avertir un code d'achat sur une ligne de base d'un compte de produit ?* Tranchée
  comme la conception (signaler, jamais bloquer, sauf certitude) : avertir. À confirmer par le décideur TVA ; si
  refus, rang 8 bis `VAT_PURCHASE_CODE_ON_REVENUE` repliable par les diminutions, sans changer les tests de chemin.
- **Q-8a-1** — *Les conditions de paiement peuvent-elles manquer sur un rappel (étape 4) ?* Tranchée comme la
  conception (signaler plutôt que refuser ; le montant dû est l'information du rappel) : oui, en dernier recours ;
  le manuel le dit. À confirmer par le mainteneur à la revue.
- **Q-8a-2** — *Faut-il, dans l'issue M-2, trancher la liste des mouvements légitimes d'un compte de produit codé ?*
  Tranchée : non dans cette story — la liste est jointe à l'issue comme question au décideur TVA.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-16 — Fiche créée (découpage de 85-8, décision du coordinateur) ; partie C ajoutée à la demande du
  coordinateur (risque relevé par la fiche 85-8b), vérifiée au code : « achat au chiffre d'une vente » non avéré,
  « vente hors du chiffre 200 sans signal » avéré → avertissement (C-8a-7). Statut `drafted`.
- 2026-12-16 — **Découpée** en 85-8a1 (partie C et correctif SANSIP de l'avoir et du solde, priorité) et 85-8a2 (parties
  A et B), sur décision du coordinateur : Q-8a-3 tranchée (avertir, ne pas refuser, trois conditions), Q-8a-1 tranchée
  (oui, avec une garde), M-2 renvoyé à l'issue P2, dérogation au découpage supprimée. Statut `split`.
- 2026-12-16 — Annotation (revue de code P2 de 85-8a1) : les textes d'avertissement cités ici (« cette vente n'entre pas / n'est pas comptée au chiffre 200 ») sont périmés ; le texte retenu, neutre au débit comme au crédit, est celui de 85-8a1 (« Ce montant ne sera pas pris en compte au chiffre 200 … », décision du coordinateur). Fiche `split`, non réécrite.
