# Story 85-8a1 : Un code d'achat sur une vente ne passe plus inaperçu, et ne se recopie plus

Status: done

*Epic 85 « Les documents codés » (TVA-5). Story **née du découpage de 85-8a** (décision du coordinateur du
2026-12-16 : 85-8a → 85-8a1 + 85-8a2). Elle reprend la **partie C** de 85-8a (avertissement `VAT_PURCHASE_CODE_ON_REVENUE`
sur chaque chemin) et y ajoute le **correctif de l'avoir et du solde qui recopient un code d'achat** (« SANSIP hérité »,
relevé par la validation P1 de 85-8b, finding M1). **Priorité de l'epic** : défaut comptable, avant 85-8a2 (rappel et
règle de méthode, sans écran) et 85-8b (solde, qui ne garde que les tests de l'avoir et du solde). La dérogation à la
règle de splitting de 85-8a disparaît.*

## Story

En tant que **comptable qui tient les livres d'une société assujettie et dépose son décompte**,
je veux **être averti, à la saisie et au décompte, quand une vente est codée d'un code d'achat — elle ne serait pas
comptée au chiffre 200 —, et que ni un avoir ni un solde ne recopient jamais un code d'achat**,
afin que **le chiffre d'affaires déclaré ne perde pas une vente sans que je le sache, et qu'une diminution ne propage
pas l'erreur**.

## Contexte

Un point de départ vérifié au code (relevé de 85-8a, partie C, tête `669a40528`), et un défaut ajouté :

1. **« Un achat déclaré au chiffre d'une vente » n'est pas avéré pour un code `purchase`.** Une ligne de base codée
   d'un code `purchase` (ou `correction`) n'a **aucune** contribution au formulaire (`SANS_CONTRIBUTION_ADMISE`,
   `crates/kesh-core/src/accounting/vat_form.rs:726-729` ; branche `VatCodeKind::Purchase | VatCodeKind::Correction`,
   `est_base` → `Vec::new()`, l. 1754-1757). **Il l'est pour un code `acquisition`** (relu à la validation P1) : la
   ligne de base d'un code d'acquisition contribue à la base du chiffre d'acquisition de sa date (382 ou 383,
   `vat_form.rs:1778-1802`, `par_taux(chiffre, rate, Base, l.debit - l.credit)`), **quel que soit le compte** : une
   vente au crédit d'un produit ainsi codée **réduit** la base des acquisitions de son montant, et sort du chiffre 200.
2. **Ce qui est avéré** : aucun des contrôles de fond (`controler_lignes`, `kesh-core/src/accounting/vat_lines.rs:856`,
   rangs 1 à 10 — énumération `CodeRefusTva` l. 371-397, rangs de ligne `refus_de_ligne` l. 590-650) ne regarde un code
   d'achat ou d'acquisition sur une ligne de **base d'un compte de produit** (le seul contrôle de genre par compte est
   le rang 8, code de **vente** au débit d'une **charge**, l. 646-648) ; une vente ainsi codée **sort du chiffre 200 sans
   aucun signal**. Chemins qui l'écrivent (inventaire complet à l'AC-9) : l'écriture manuelle
   (`POST`/`PUT /journal-entries`), l'assistant (code saisi), le **geste « attributs de ligne »** de l'Epic 82
   (`PATCH /api/v1/journal-entries/{id}/line-attributes`, `kesh-api/src/lib.rs:823`, contrôlé par
   `controler_tva_in_tx`, `repositories/line_attributes.rs:711`), qui **recode aussi une écriture de pièce**
   (`line_attributes.rs:37-38` : « une écriture de pièce, une contre-passée ou une contre-passation se recodent »), le
   **recodage** et l'appariement de l'Epic 82 (code choisi par ligne, `routes/vat_recoding.rs:380`, `:412`, vérifiés à
   blanc par `controler_lignes`, `repositories/vat_recoding.rs:811`, `:1135`, appliqués par le même geste,
   `vat_recoding.rs:1574`), et l'acceptation d'un rapprochement ou d'un fournisseur de paiement (ligne de contrepartie
   codée par `contrepartie_tva`, écrite par `create_in_tx`). La facture validée par Kesh ne peut pas porter un tel code
   (`VAT_SALE_CODE_EXPECTED`, 85-4a ; `code_de_vente_admis`, `kesh-core/src/accounting/vat_lines_documents.rs:114`) ;
   le recodage en lot ne touche que les lignes **sans** code (`vat_recoding.rs:765`) ; mais **le geste « attributs de
   ligne » peut retoucher la ligne de base d'une écriture de facture** : c'est le chemin, avec la retouche en base des
   tests, qui expose l'avoir (point 3).
3. **Le défaut ajouté (SANSIP hérité) — l'avoir seul y est exposé** (relu au code à la validation P1) : l'**avoir**
   d'une facture dont l'écriture de vente a été retouchée d'un code d'achat **recopie** ce code — sa version codée est
   le **miroir de l'écriture de vente** (`repositories/credit_notes.rs:950-962`, `miroir`) ; `controler_sans_ecrire`
   (`crates/kesh-db/src/repositories/diminutions_tva.rs:303-330`) ne connaît que les rangs de l'Epic 81, aucun rang
   n'écarte un code de genre `purchase` sur une ligne de base d'un produit (au crédit à la vente, au débit dans le
   miroir), le code sans impôt préalable est valide pour toutes les méthodes (`vat_codes.rs:738-745`) : il rend `None`
   et `decider_codage_diminution` rend `Coder(lignes)` (l. 287-296). **Le solde, lui, n'est pas exposé** : sa version
   codée prend ses codes **dans les lignes de la facture** (pied par code, `invoice_settlements_write.rs:779-781`,
   `vat::entrees_par_code(&pied.par_taux)` ; chaque part porte `part.vat_code_id`, `apparier_par_code`, l. 1296-1319),
   jamais dans l'écriture de vente, dont il ne lit que le caractère codé (`etape_origine`) et les lignes de TVA **du
   code de la facture** (l. 1297-1300) : une ligne de base de vente retouchée laisse au solde le code de vente de la
   facture ; une ligne de TVA retouchée fait échouer le recoupement (`SALE_VAT_NOT_FOUND`), jamais une recopie. Le
   correctif est posé dans la décision **commune** (AC-1) et couvre donc le solde **par construction** ; aucun chemin
   de l'API ne l'y expose aujourd'hui (la ligne de facture refuse un code d'achat, `VAT_SALE_CODE_EXPECTED`) : seule
   une retouche **en base** de `invoice_lines` — le montage de T-3 de 85-8b — y conduit. Constaté par la validation P1 de 85-8b (finding M1) ; décision du
   coordinateur du 2026-12-16 : **correctif en priorité, ici**, quelle que soit sa taille ; 85-8b ne garde que ses tests
   (T-2, T-3), qui doivent passer **verts, sans `#[ignore]`** : 85-8b n'en pose aucun (AC-2).

**Décision Q-8a-3 (coordinateur, 2026-12-16), reportée ici comme Q-8a1-1 : avertir, ne pas refuser** (principe 8 de
l'epic : signaler, ne bloquer que sur une certitude). Pour **suffire au chiffre 200**, l'avertissement doit : (a)
s'afficher **à la saisie, à l'écran**, être retenu à l'audit et repris dans la **liste des avertissements du décompte**
(AC-4 à AC-7) ; (b) **dire l'effet en clair** — « cette vente ne sera pas comptée au chiffre 200 » *(devenu, revue
de code P1, décision du coordinateur : « Ce montant ne sera pas pris en compte au chiffre 200 … », neutre au débit
comme au crédit)* —, en quatre
locales (AC-8) ; (c) le **décompte** en signale la présence sur sa période, pour qu'on le voie avant de déposer
(AC-6). Chaque condition est un critère testable ci-dessous.

**Ce que la story ne fait pas** : aucune migration ; aucun refus (jamais un rang de plus : Q-8a1-1) ; la concordance
des bases (M-2) — renvoi seulement (AC-12) ; aucun changement de la règle de proposition (85-8a2) ; rien de ce que
porte 85-8b hors ses tests de l'avoir et du solde.

## Critères d'acceptation

### Partie 1 — l'avoir et le solde ne recopient jamais un code d'achat (priorité)

1. **AC-1 — Le repli de l'avoir et du solde.** La décision de codage d'une diminution (`decider_codage_diminution`,
   `repositories/diminutions_tva.rs`, point unique de l'avoir et du solde) **ne rend jamais `Coder`** pour une version
   codée dont une ligne porte un code de genre `purchase` ou `acquisition` (lu par le **genre**, jamais par un nom) :
   elle **replie** (écriture non codée, comme pour un code devenu inutilisable) avec un **avertissement signalé**
   (`ReplierSignale`) de **forme fixée** (C-8a1-7) : `{ "code": "VAT_DOCUMENT_NOT_CODED", "details": { "reason":
   "purchase_code_on_sale" } }`, par un constructeur `avertissement_code_d_achat()` à côté des autres
   (`diminutions_tva.rs:66-95`) — **jamais** `code_unusable`, dont `details.refusal` exige un `CodeRefusTva`
   (`avertissement_code_inutilisable`, l. 87) qui n'existe pas ici. Le prédicat est **partagé** avec l'avertissement de
   l'AC-4 (une seule fonction pure dans `kesh-core`, `est_code_d_achat` ou équivalent, sur `CodeLu` : DRY). **Le genre
   se lit sur les codes**, jamais sur l'avertissement de l'AC-4 ni sur le type du compte : la version codée ne porte que
   des `code_id` ; `decider_codage_diminution` (ou `controler_sans_ecrire`, au choix du développement) lit les codes de
   la version codée dans la transaction et la société de l'appelant par `vat_lines::code_lu_de_la_societe`
   (`repositories/vat_lines.rs:395`, déjà publique, qui rend le `CodeLu` ou `None` pour un code inconnu — un `None`
   ne replie pas : le rang 1 le refusera plus loin) — **pas** une seconde lecture écrite à la main (DRY) —, **avant**
   les contrôles de rang, **puis juge le gel** (`juger_gel_version_codee`, sur la version codée, comme l'étape 4 et
   comme l'issue `Replier { juger_le_gel }`) **avant de rendre le repli** : le repli d'un code d'achat ne contourne
   jamais `VAT_PERIOD_FILED` (C-8a1-11) ;
   une ligne d'un tel genre replie **quel que soit le compte** (une ligne de vente sur un compte d'actif — cession —
   retouchée d'un code d'achat replie aussi). Sans nouveau rang de refus (`refus_repliable` reste exhaustif ; si le
   développement ajoute une variante de `CodeRefusTva`, tous ses `match` exhaustifs sont relevés à l'étape 0 et listés
   au Change Log). Le correctif vaut pour l'**avoir** (miroir de la vente, seul exposé, Contexte point 3) et, par la
   décision commune, pour le **solde** (escompte, perte, `vatShares` de `write_off_vat` comprises), dont les codes
   viennent de la facture : aucune ligne d'écriture, de miroir, de ligne d'avoir ou de part ne porte un code d'achat.
   Une vente **non** retouchée (codes de vente) garde le comportement actuel, octet pour octet (empreintes de 85-5
   inchangées).
2. **AC-2 — Les tests de l'avoir et du solde de 85-8b passent verts, sans `#[ignore]`.** Les tests T-2
   (`sansip_jamais_herite_par_un_avoir`) et T-3 (`sansip_jamais_herite_par_un_solde`) de 85-8b (`diminutions_codees_e2e.rs`,
   montage de 85-8b AC-1 b et c) sont **la preuve de bout en bout** ; 85-8a1 ne les duplique pas. Elle écrit les tests
   qui lui sont propres : (a) **purs** dans `kesh-core` (le prédicat partagé : table genre {`sale`, `outside`,
   `purchase`, `acquisition`, `correction`} : vrai pour `purchase` et `acquisition` seulement) ; (b) **du dépôt**
   (`crates/kesh-db/tests/diminutions_tva.rs`, qui appelle déjà `decider_codage_diminution`, l. 126-250) :
   `decider_codage_diminution` rend `ReplierSignale(avertissement_code_d_achat())` pour une version codée portant un
   code d'achat (sur un compte de produit, **et** sur un compte d'actif), `Coder` pour la même version codée d'un code
   de vente, **et `VAT_PERIOD_FILED` (gel jugé) pour la même version codée d'un code d'achat datée d'une période
   déposée** ; (c) **un test HTTP minimal** sur l'avoir, **montage de 85-8b (validation P2, `67d2fabdc`)** : facture
   codée `VN` + `EX` (exportation à taux 0, sans ligne de TVA), **seule la ligne de base `EX`** de l'écriture de vente
   retouchée en base à un code d'achat (jamais une base d'un groupe qui en garde une autre : groupe mixte, rang 9
   `GroupMixedCodes`, `vat_lines.rs:888`, non repliable → `500` sur la tête — le test ne prouverait que l'ordre des
   gardes) ; garde « ni `SALE_VAT_NOT_FOUND` ni `500` » ; l'avoir créé n'a aucune ligne d'un code d'achat, `warnings`
   et l'audit (`vatWarnings`) portent exactement la forme de l'AC-1 (`VAT_DOCUMENT_NOT_CODED`,
   `reason = "purchase_code_on_sale"` — **nom et motif que 85-8b relit**) ; **rouge sans le correctif** — si 85-8b est
   déjà fusionnée, il est inutile : le Change Log écrit alors la commande qui rejoue T-2 et T-3 et leur résultat.
   **T-3 (solde)** retouche la ligne `EX` **dans la facture comme dans l'écriture** (la version codée du solde se bâtit
   sur `invoice_lines`, `invoice_settlements_write.rs:768-810`) : il est rouge sans le correctif (la base de la part
   sans TVA porterait le code d'achat, `bases_codees`) et vert avec ; sans retouche de la facture, il passerait déjà
   sur la tête (Contexte point 3). **85-8b ne pose aucun
   `#[ignore]`** : ses T-2 et T-3 sont verts dès leur écriture, 85-8a1 étant développée avant. **T-3 exige un solde sur
   un compte de produit** (`nature_de_produit`, compte 3800) : sur une charge (4000), `bases_codees` rend un vecteur vide
   (`invoice_settlements_write.rs:1183-1185`) et le test passerait à vide ; 85-8b retient deux factures (escompte, perte)
   et asserte l'absence de `untaxed_part` (C-8b-12).
3. **AC-3 — Ce que la décision ne change pas.** Les autres replis (date non assujettie, année non servie, vente non
   codée), l'ordre des étapes, le jugement du gel (`juger_gel_version_codee`, appelé comme avant sur la version codée,
   comme pour `code_unusable`, **et appelé aussi dans le nouveau repli** (AC-1, C-8a1-11) : une version codée d'un
   code d'achat datée d'une période déposée est refusée `409 VAT_PERIOD_FILED`, comme aujourd'hui ; test de dépôt,
   AC-2 b) et les audits de l'avoir et du solde sont inchangés ; la ligne d'audit
   (`vatWarnings`) porte l'avertissement du repli comme elle porte `code_unusable` aujourd'hui.

### Partie 2 — l'avertissement d'un code d'achat sur un compte de produit (kesh-core, kesh-db, kesh-api, écran)

4. **AC-4 — Avertissement neuf, au seul contrôle commun** (C-8a1-2). `CodeAvertissementTva`
   (`kesh-core/src/accounting/vat_lines.rs:452-466`, liste fermée) reçoit une troisième valeur,
   `PurchaseCodeOnRevenue` → `"VAT_PURCHASE_CODE_ON_REVENUE"`, émise par **`controler_lignes`** (le contrôle de fond
   unique, que lisent l'écriture manuelle, l'assistant, le recodage, l'appariement, la validation des documents et
   les diminutions) pour toute ligne codée de rôle **non `tax`** (base ou base différée) passée sur un compte de type
   `Revenue`, dont le code est de genre `purchase` ou `acquisition` (prédicat de l'AC-1, lu par le genre, jamais par un
   nom), **au débit comme au crédit** ; forme JSON `{ code, line, group }` par `avertissement_json`
   (`repositories/vat_lines.rs:559`, même fonction). **Émis dans le corps de `controler_lignes`**, par une boucle sur les lignes codées après les
   refus de groupe et avant/avec les avertissements de groupe (`AvertissementTva { ligne: rang, groupe: v.group, … }`),
   **non** dans `avertissements_du_groupe` (que la concordance de `vat_concordance.rs:567-592` rejoue et filtre sur
   `AmountDeviation` : aucun effet là, mais un seul lieu d'émission). **Jamais un refus** : l'écriture se passe, la
   réponse le porte dans `warnings` et l'audit dans `vatWarnings`, comme `VAT_AMOUNT_DEVIATION`. Toute juridiction (le genre suffit ; C-8a1-9).
   `avertissement_json` (`vat_lines.rs:559-578`, `match` exhaustif sur `CodeAvertissementTva`) reçoit le bras neuf,
   sans champ de plus.
5. **AC-5 — À la saisie, à l'écran** (condition (a) de Q-8a1-1). L'avertissement est **visible sans quitter l'écran de
   saisie**, par les mécanismes existants relus à la validation P1 : l'**assistant TVA** est l'aperçu pendant la saisie
   (`routes/journal_entries.rs:1626`, textes par `assistantWarningTexts` → `vatWarningText`, `vat-assistant.ts:417-424`) ;
   l'**écriture manuelle** l'affiche à l'enregistrement (`JournalEntryForm.svelte:1183`, `toast.warning(vatWarningText…)`) ;
   le **geste « attributs de ligne »** sur la fiche de l'écriture de même (`journal-entries/[id]/+page.svelte:508`) ;
   l'acceptation d'un rapprochement ou d'un prestataire par `VatAcceptWarnings.svelte` (même table) ; le **recodage**
   par sa vérification à blanc (`check`) et son application. **Une seule table de ligne** reçoit la valeur neuve :
   `frontend/src/lib/features/journal-entries/vat-entry-warnings.ts` (`VAT_ENTRY_WARNING_LABELS`, clé
   `journal-entries-vat-warning-purchase-code-on-revenue`), qui sert **tous** les écrans ci-dessus, recodage compris
   (relevé à la validation P2 : `avertissementApercu`, `vat-recoding.ts:575`, rend tout avertissement autre que la note
   neutre de `VAT_AMOUNT_DEVIATION` par `vatWarningText`, et `VatPairingEntry.svelte`/`vat-recoding-envoi.ts` de même ;
   `vat-recoding.ts` ne reçoit donc **aucune** entrée). **`invoice-warnings.ts` ne
   reçoit pas l'avertissement de ligne** (C-8a1-8 : aucune pièce ne peut le produire — facture et article par
   `code_de_vente_admis`, facture fournisseur par ses comptes de charge seuls, `supplier_invoices.rs:985-993`, avoir et
   solde par le repli) ; il reçoit la **raison du repli** de l'AC-1 (`purchase_code_on_sale`, table
   `NOT_CODED_REASON_LABELS`, clé `invoices-not-coded-purchase-code-on-sale`). Une clé par table (la table de ligne, la raison du repli), quatre locales de
   `crates/kesh-i18n/locales/*/messages.ftl`. Vitest des tables (libellé de la valeur neuve, raison du repli) ; E2E
   partiel (saisie d'une écriture dont une ligne de produit porte un code d'achat : l'avertissement paraît à
   l'enregistrement) ; captures (AC-10).
6. **AC-6 — Le décompte en signale la présence sur sa période** (condition (c) de Q-8a1-1). La liste des
   avertissements du formulaire (`warnings` de `VatForm`, `kesh-core/src/accounting/vat_form.rs:826`, construite l.
   966-1131 par `AvertissementFormulaire::de_ligne`, codes de `CodeAvertissementFormulaire`, l. 557-585 ; miroirs
   `vat-form-labels.ts`, garde G33 de `textes_coherents.rs`, `docs/api-external.md`) reçoit
   `CodeAvertissementFormulaire::PurchaseCodeOnRevenue` → `"VAT_FORM_PURCHASE_CODE_ON_REVENUE"` : une **ligne de base**
   de la période, d'un code de genre `purchase` ou `acquisition` (prédicat de l'AC-1) sur un compte de type `Revenue`,
   en porte un, **par ligne** (`de_ligne`), non bloquant — seulement pour une ligne que le formulaire suisse lit (une
   ligne d'un code étranger reçoit déjà `ForeignLineIgnored`, sans doublon, et la requête de lecture ne rend que la
   juridiction du formulaire, `repositories/vat_form.rs:80`). **Point d'émission** (`vat_form.rs`, boucle des lignes,
   l. 972-1031) : **après** le contrôle d'inscription (une ligne d'un jour non inscrit est déjà écartée sans signal de
   ligne de base, elle ne se déclare pas) et **avant** `contributions_de_ligne`, donc émis aussi quand la contribution
   échoue (`Err(w)`) ; la condition porte sur le rôle `Base` (les rôles différés sont sautés en tête de boucle, l. 974 :
   une base différée n'est jamais signalée au décompte ; une ligne `Tax` passe la boucle mais n'est pas visée). La lecture des lignes du formulaire est
   `LigneCodeeLue` (`vat_form.rs:421`, qui porte `account_role`, **pas** le type du compte) : elle reçoit
   `account_type`, lu par la requête existante qui joint déjà `accounts` (`repositories/vat_form.rs:71`, même filtre de
   société) ; ses **deux** sites de construction (relevé à la validation P2 : `grep -rn "LigneCodeeLue {" crates` ;
   `vat_form_generateur.rs:236`, `ligne_de_fixture`, que tous les tests du formulaire, de la concordance et de
   l'annuel appellent, et `repositories/vat_form.rs:145`) suivent ; **la fixture pose `account_type` à un type qui
   n'est pas `Revenue`** (`Liability`, comme `du_grand_livre` de `vat_concordance_tests.rs:170`), sans quoi tout test
   existant dont un code d'achat ou d'acquisition porte un compte de fixture signalerait à tort (C-8a1-12). `CodeAvertissementFormulaire::ALL` passe de `[…; 9]` à dix (doc « Les neuf codes », l. 607),
   `as_str` et `est_bloquant` (l. 621-650, **seul endroit** du caractère bloquant : `false`) reçoivent le bras neuf, et
   la doc de `est_bloquant` (« laisse une ligne non comptée : le XML est alors refusé ») dit l'exception — comme
   `DeclaredBaseIgnored`, ce code laisse la base d'un achat non comptée **sans** bloquer (C-8a1-6) ;
   les autres consommateurs itèrent `ALL` sans `match` (PDF `kesh-report/src/pdf/vat_form.rs:397`, CSV `csv.rs:1319`,
   titres `routes/vat_periods.rs:443`, clé `cle_du_titre_d_avertissement`, `services/formulaire_tva.rs:316` →
   `vat-form-warning-purchase-code-on-revenue`, instantané déposé `vat_returns.rs:495` lu par texte) — relevé recompté à
   l'étape 0. **Effet au formulaire, inchangé par la story** : la base d'un code `purchase` ne compte à aucun chiffre
   (`SANS_CONTRIBUTION_ADMISE`) — elle figure à la section « Lignes codées non comptées », désormais **avec cet
   avertissement** au lieu de la mention « base d'un achat » ; la base d'un code `acquisition` **compte** à la base du
   chiffre d'acquisition de sa date, de signe débit − crédit (Contexte point 1) : l'avertissement le signale sans
   changer la contribution (C-8a1-10). Tests : **pur** (`vat_form_tests.rs` : la ligne `purchase` signalée et non
   comptée ; la ligne `acquisition` signalée **et** comptée au 38x, contribution épinglée ; la même ligne sur un compte
   de charge non signalée ; un code de vente non signalé ; une ligne étrangère non signalée), **HTTP**
   (`vat_form_e2e.rs` : le formulaire d'une période portant une telle ligne la signale ; l'export et le PDF en portent
   le titre), **Vitest** (`vat-form-labels.test.ts`, `VatFormWarnings.test.ts`). Le décompte **n'est pas bloqué**
   (`blocking` faux) ; le XML n'est pas refusé.
7. **AC-7 — Un test par chemin** (rouge sans le correctif ; codes retrouvés par genre ; compte de produit de type
   `Revenue`) :
   - (a) **écriture manuelle** `POST /journal-entries` : vente au crédit d'un produit, ligne de base codée d'un code
     d'impôt préalable → `201`, `warnings` porte `VAT_PURCHASE_CODE_ON_REVENUE` avec `line` ; même écriture codée d'un
     code de vente → aucun avertissement ; `PUT` idem (une ligne) ; **l'audit** de l'écriture porte `vatWarnings`
     (`journal_entries_vat_e2e.rs`) ;
   - (b) **assistant** `POST /journal-entries/vat-assistant` avec `vatCodeId` d'achat sur un compte de produit :
     `warnings` le porte (`journal_entries_vat_assistant_e2e.rs`) ;
   - (c) **recodage** (application d'un code d'achat choisi sur une ligne de produit sans code) : l'avertissement est
     rendu par la vérification à blanc et par l'application, et retenu à l'audit (`vat_recoding_e2e.rs`, à côté du test
     du rang 8, l. 1263 / 1436) ;
   - (d) **avoir et solde** : **aucun** avertissement n'est hérité, aucun code d'achat n'est recopié — la preuve est
     celle de l'AC-1 et de 85-8b (T-2, T-3) ; le repli est signalé dans la réponse et à l'audit ;
   - (e) **pur** (`vat_lines_tests.rs`) : table genre {`sale`, `outside`, `purchase`, `acquisition`, `correction`} ×
     type de compte {`Revenue`, `Expense`, `Asset`} × côté {débit, crédit} × rôle {`Base`, `Tax`, `BaseDeferred`,
     `TaxDeferred`} : l'avertissement seulement pour (`purchase` | `acquisition`, `Revenue`, `Base` | `BaseDeferred`, les
     deux côtés) ; `correction` exclu (C-8a1-4) ;
   - (f) **geste « attributs de ligne »** `PATCH /journal-entries/{id}/line-attributes` sur la ligne de base d'une
     écriture de produit (dont **une écriture de facture**, le chemin qui expose l'avoir) : `warnings` porte la valeur
     neuve, l'audit `journal_entry.line_attributes_changed` la retient (`journal_entry_line_attributes_e2e.rs`).
8. **AC-8 — Le texte dit l'effet, en clair** (condition (b) de Q-8a1-1), **pour les deux genres** (C-8a1-13). Texte
   (fr) de la ligne d'écran : « Ligne { $line } : un code d'achat ou d'acquisition sur un compte de produit — cette vente
   ne sera pas comptée au chiffre 200 du décompte (un code d'acquisition réduit en plus la base des acquisitions).
   Vérifiez le code. » ; texte du décompte (fr) : « Une ligne de produit porte un code d'achat ou d'acquisition : cette
   vente n'est pas comptée au chiffre 200 (un code d'acquisition réduit en plus la base des acquisitions). Vérifiez le
   code avant de déposer. » ; texte du repli de l'avoir et du solde (fr) : « Une ligne de la vente porte un code d'achat
   ou d'acquisition : la diminution s'écrit sans code TVA et n'entre pas au chiffre 235 du décompte. Recodez la vente
   avec un code de vente, puis refaites la diminution. » ; équivalents en de-CH, it-CH, en-CH (**trois clés par
   locale** : la table de ligne de l'AC-5, `journal-entries-vat-warning-purchase-code-on-revenue` ; le titre du
   formulaire, `vat-form-warning-purchase-code-on-revenue` ; la raison du repli, `invoices-not-coded-purchase-code-on-sale`).
   **Numéros de chiffre écrits en dur dans le texte** (« 200 », « 235 »), sans variable : le titre d'un avertissement du formulaire ne
   porte **aucune variable** (garde G33 (c), `textes_coherents.rs:39`), et les textes voisins le font déjà
   (`invoices-not-coded-origin-not-coded`, « chiffre 235 », `invoices-not-coded-untaxed-part`, « chiffre 200 », fr-CH
   l. 6366, 6370) ; une garde qui l'interdirait se relève à l'étape 0 et le Change Log le dit. `sitesTotal` recompté par
   la garde ; parité des quatre catalogues contrôlée ; G33 (c), (d), (f) vertes avec la clé neuve.
   *Annotation du 2026-12-16 (revue de code P1, L1, décision du coordinateur, option b)* : l'avertissement vise la
   ligne de produit **au débit comme au crédit** (`vat_lines.rs`, filtre de `controler_lignes`), et au débit ce n'est
   pas une vente (diminution d'achat rangée en produit) et un code d'acquisition y augmente la base des acquisitions.
   Les textes de la ligne et du décompte deviennent neutres ; texte de référence (fr) : « Ce montant ne sera pas pris
   en compte au chiffre 200 (code d'achat ou d'acquisition sur un compte de produit). Un code d'acquisition modifie en
   outre la base des acquisitions (chiffres 382/383). » Ligne : « Ligne { $line } : un code d'achat ou d'acquisition
   sur un compte de produit — ce montant ne sera pas pris en compte au chiffre 200 du décompte ; un code d'acquisition
   modifie en outre la base des acquisitions (chiffres 382/383). Vérifiez le code. » ; décompte : « Une ligne de
   produit porte un code d'achat ou d'acquisition : ce montant ne sera pas pris en compte au chiffre 200 ; un code
   d'acquisition modifie en outre la base des acquisitions (chiffres 382/383). Vérifiez le code avant de déposer. »
   Numéros « 382/383 » écrits en dur, sans variable (G33 (c)). Le texte du repli (une vraie vente) ne change pas.
   Les citations ci-dessus restent comme relevé de la validation.
9. **AC-9 — Les chemins d'écriture : inventaire des sites non résolus** (classe « une ligne de base d'un compte de
   produit codée d'un code d'achat, sans signal »). Le seul point de passage est le cœur `controler_lignes`
   (`kesh-core/src/accounting/vat_lines.rs:856`) : au développement, **les deux** greps
   `grep -rn "controler_lignes(\|controler_tva_in_tx(" crates --include=*.rs` (hors tests) sont **recomptés** — le
   premier seul manque les appelants de `controler_tva_in_tx` —, chaque appelant listé au Change Log avec ce qu'il fait
   des avertissements (rendus, audités, jetés). Relevé à la validation P1 (tête `a3995dd87`) :

   | Appelant | Chemin | Avertissements |
   |---|---|---|
   | `repositories/vat_lines.rs:213` (`controler_tva_in_tx`) ← `vat_lines.rs:157` (`controler_lignes` du dépôt) ← `journal_entries.rs:938`, `:2952` | `POST`/`PUT` d'écriture et tout `create_in_tx` codé : rapprochement, prestataires et Wise (`contrepartie_tva`), règles, factures (vente admise seule), factures fournisseur (charges seules), avoir, solde, règlements groupés | rendus (`warnings`) et audités (`vatWarnings`) ; AC-7 (a) |
   | ← `diminutions_tva.rs:321` (`controler_sans_ecrire`) | avoir, solde (version codée, à blanc) | **jetés**, motif écrit ci-dessous |
   | `line_attributes.rs:711` (`controler_tva_in_tx`) | geste « attributs de ligne », application du recodage (`vat_recoding.rs:1574`) | rendus et audités ; AC-7 (c), (f) |
   | `vat_lines.rs:461` (`pre_passe_par_positions`) ← `sale_documents_vat.rs:652`, `supplier_documents_vat.rs:539` | pré-passe des pièces | **jetés** (doc l. 420-423) : la pièce repasse par `create_in_tx` ; non exposé (vente : `code_de_vente_admis` ; achat : comptes de charge) |
   | `repositories/vat_recoding.rs:811`, `:1135` (cœur) | vérification à blanc du recodage et de l'appariement | rendus (`check`) ; AC-7 (c) |
   | `kesh-api/src/routes/journal_entries.rs:1626` (cœur) | assistant TVA (aperçu) | rendus ; AC-7 (b) |
   | `journal_entries.rs` étape 2-ter, `controle_tva_requis(…, reverses_entry_id.is_some())` (l. 933-936) | contre-passation | **non contrôlée** (C-4-10 : elle recopie les attributs de l'écriture annulée, qui a déjà été avertie) |

   `journal_entry_fx::controler_lignes` (`journal_entries.rs:910`, `:2877`) est un homonyme des écritures en devise,
   hors TVA. Le type du compte est déjà un champ de `LigneACoder` (`vat_lines.rs:447`, posé par chaque appelant, par
   exemple `vat_concordance.rs:567-573`) : aucun appelant n'a de lecture neuve à faire. Un appelant qui **jette** les
   avertissements est un site non résolu, sauf motif écrit : `controler_sans_ecrire` (diminutions) jette ceux de base ×
   taux (C-5-8) **et** ce nouvel avertissement, **parce que** la version codée d'une diminution qui atteint les
   contrôles n'est jamais codée d'achat (AC-1, lu avant) — motif écrit, test (AC-2 b) ; `pre_passe_par_positions`,
   motif ci-dessus.

### Documentation, contrat

10. **AC-10 — Captures d'écran** (thème clair, base de démonstration) : l'avertissement sur l'écriture manuelle, sur le
    recodage, et l'avertissement du décompte ; images sous `kesh-gate-logs/epic-tva/epic-85/e858a1/captures/`, jointes
    au Change Log et au prompt de revue.
11. **AC-11 — Documentation.** `docs/api-external.md` : la liste des avertissements des écritures (près de la table
    des rangs, l. 540, et la table des codes d'avertissement, l. 3667), celle des avertissements du formulaire, et la section des changements de l'Epic 85
    (« ⚠️ avertissement neuf »), et la liste des raisons du repli de l'avoir **et** du solde (`details.reason`, l. 1230 pour le solde, l. 1277 pour
    l'avoir : `purchase_code_on_sale`) ; manuel FR : `ecritures-comptables.tex` (saisie codée, à côté de la règle du rang 8,
    l. 220) une phrase sur l'avertissement et son effet au chiffre 200 ; `rapports-comptables.tex` (formulaire, l. 544)
    l'avertissement non bloquant ajouté à la liste — **et la phrase « Un avertissement non bloquant (…) laisse la ligne
    comptée » corrigée** : celui-ci laisse la base d'un achat non comptée sans bloquer —, et la section « Lignes codées non comptées » (la base d'un achat sur
    un compte de produit y paraît avec l'avertissement) ; `facturation.tex` (avoir et solde) une phrase (« Kesh ne
    recopie jamais un code d'achat sur une diminution : la diminution s'écrit sans code, et le repli est signalé »).
    Pas de PDF.
12. **AC-12 — M-2 : renvoi seulement** (décision du coordinateur du 2026-12-16 ; C-8a1-1). La concordance des bases
    (`kesh-core/src/accounting/vat_concordance.rs:607`, `concorder`) ne relève pas une ligne de base codée manquante :
    elle ne tient pas dans cette story. **Issue P2 `bug` avec la liste des cas légitimes** (texte de
    `issues-a-ouvrir.md` l. 85, avec l'exemple de l'exportation 1000.00 / escompte 20.00 et la liste des mouvements non
    codés légitimes d'un compte de produit : reclassement entre comptes de produit, ligne en devise jamais codée
    (C-82-5-9), écriture d'une année non servie (C-0-4), écriture de clôture, mode reçu), déjà au registre des issues,
    ouverte **par l'orchestrateur** à la PR de l'epic. **Rien d'autre dans la fiche** : la story n'ouvre rien, ses
    commits ne portent aucun `refs`.
13. **AC-13 — Ni audit neuf, ni RBAC, ni multi-société neufs.** Aucune route ni action d'audit ajoutée ; l'avertissement
    neuf entre dans `vatWarnings` des entrées d'audit existantes (écriture, recodage), testé sur une au moins ; les
    routes touchées gardent leur RBAC et leur filtre de société. Lectures neuves, toutes filtrées par la société de
    l'appelant : le type de compte du décompte (AC-6, colonne ajoutée à la requête existante) et les codes de la
    version codée d'une diminution (AC-1, `vat_lines::code_lu_de_la_societe`).

## Tâches

- [x] **T0 — Étape 0** : relire au code chaque ligne citée (`vat_lines.rs` l. 371-397, 452-466, 559-578, 590-650, 856-913 ;
  `diminutions_tva.rs` l. 87, 197-210, 258-330 ; `vat_form.rs` l. 421-445, 557-650, 726-729, 826, 966-1131, 1754-1757, 1778-1802 ; `credit_notes.rs` l. 950-962 ;
  `invoice_settlements_write.rs` l. 768-810, 1279-1323 ; `line_attributes.rs` l. 37-38, 711 ;
  `vat_lines_documents.rs` l. 114 ; `vat-entry-warnings.ts`, `vat-recoding.ts`, `invoice-warnings.ts`,
  `vat-form-labels.ts`) ; recompter l'AC-9 ; relever le **moment** où l'écran de saisie affiche ses avertissements
  (AC-5) ; recompter les constructions de `LigneCodeeLue` (AC-6) et **tous** les consommateurs de
  `CodeAvertissementFormulaire` ; relever une éventuelle garde sur un chiffre en dur (AC-8) ; relever où vit le
  test du recodage (sa table d'avertissements est celle de `vat-entry-warnings.ts`, AC-5) ; relever si 85-8b est fusionnée (AC-2 c) ; relever la liste des `match` exhaustifs sur
  `CodeAvertissementTva`, `CodeAvertissementFormulaire` (et `CodeRefusTva` si une variante s'ajoute).
- [x] **T1 — Tests d'abord, partie 1** (AC-1, AC-2) : tests purs, du dépôt et HTTP minimal, rouges sur la tête.
- [x] **T2 — Le prédicat partagé et le repli** (AC-1, AC-3) : `kesh-core` (prédicat), `diminutions_tva.rs`
  (repli signalé), audit.
- [x] **T3 — Tests d'abord, partie 2** (AC-4, AC-6, AC-7) : (a) à (f), tests du décompte, rouges.
- [x] **T4 — L'avertissement** : valeur neuve de `CodeAvertissementTva` et émission dans `controler_lignes` ;
  `CodeAvertissementFormulaire` et sa lecture au décompte (`account_type` de `LigneCodeeLue`) ; table de ligne,
  raison du repli d'`invoice-warnings.ts`, formulaire, trois clés par locale, Vitest ; inventaire de l'AC-9 au Change Log.
- [x] **T5 — Mutations** (section *Mutations*), journal sous `e858a1/`.
- [x] **T6 — Documentation** : `docs/api-external.md`, manuel (AC-11) ; M-2 renvoyé (AC-12, rien d'autre).
- [x] **T7 — Captures** (AC-10).
- [x] **T8 — Gates** (consignes communes) : `cargo fmt --check` ; clippy par `lourd.sh` ; nextest complète par
  `place.sh` + `nextest.sh 8a1 …` ; `front.sh 8a1 …` ; E2E partiel (`e2e.sh`, specs de la saisie codée, du recodage et
  du décompte : `journal-entry-vat*`, `vat-recoding*`, `vat-form*` — noms relevés à l'étape 0) au dernier commit de
  code.
- [x] **T9 — Notes de version** (section ci-dessous) et Change Log.

## Tests prescrits (écrits avant le code ; chacun rouge sans lui)

- **kesh-core** (`vat_lines_tests.rs`, `vat_lines_documents_tests.rs`, `vat_form_tests.rs`) : AC-7 (e), le prédicat
  partagé (AC-2 a), la ligne du décompte (AC-6) ; fixtures fictives (`CodeLu` construits par attributs), aucun nom du
  jeu suisse.
- **kesh-db** : AC-2 (b), `decider_codage_diminution` (repli pour un code d'achat, `Coder` pour un code de vente).
- **kesh-api** (par HTTP, montage `common::tva_contrepartie` ou celui des fichiers cités) : AC-7 (a), (b), (c), (f), AC-2
  (c), le formulaire (AC-6) ; les tests de 85-8b T-2 et T-3 sont **rejoués** après le correctif (AC-2).
- **frontend** (Vitest) : la table de ligne, la raison du repli (`invoice-warnings`), `vat-form-labels` ; E2E
  partiel d'une saisie (AC-5).

## Mutations (jouées au développement, rouges puis rétablies, journal `e858a1/mut-*.log`)

- **M-S1** (= M3 de 85-8b) : `decider_codage_diminution` rend de nouveau `Coder` pour une version codée d'un code
  d'achat (le repli de l'AC-1 retiré) → les tests de dépôt (AC-2 b), le test HTTP minimal (AC-2 c) et T-2, T-3 de 85-8b
  rouges (T-3 parce que son montage retouche aussi la ligne de facture, et à condition que le solde soit sur un compte de produit, AC-2 c).
- **M-S3** : le repli d'un code d'achat rendu sans appeler `juger_gel_version_codee` (C-8a1-11) → le test de dépôt
  « période déposée » (AC-2 b, `VAT_PERIOD_FILED`) rouge.
- **M-S2** : le genre lu sur l'avertissement de l'AC-4 (donc sur le type du compte) au lieu des codes → le test de
  dépôt « compte d'actif » (AC-2 b) rouge.
- **M-C1** : l'avertissement restreint au crédit → la ligne « débit » de AC-7 (e) rouge.
- **M-C2** : l'avertissement étendu au genre `correction` → la ligne `correction` de AC-7 (e) rouge.
- **M-C3** : le prédicat partagé rendu faux pour `acquisition` → AC-7 (e) et le test pur du prédicat rouges.
- **M-C4** : l'avertissement du décompte retiré (la ligne signalée n'entre plus dans `warnings`) → AC-6 (pur et HTTP)
  rouge.
- **M-C5** : la clé d'écran d'une table retirée → le Vitest de cette table rouge (parité des catalogues rouge).
- **M-C6** : `est_bloquant` rend `true` pour le code neuf → le test HTTP du formulaire (`blocking` faux, XML non
  refusé) rouge.

## Dev Notes

- **Un seul prédicat** (`est_code_d_achat`, nom au choix) dans `kesh-core`, lu par `controler_lignes` (avertissement),
  le décompte (avertissement du formulaire) et `decider_codage_diminution` (repli) : trois sites, une définition,
  aucun nom de code (genre `purchase` ou `acquisition`). `correction` exclu (C-8a1-4).
- **Pourquoi replier plutôt qu'hériter, pour l'avoir et le solde** (C-8a1-3, qui remplace le choix de 85-8a « l'avoir
  hérite et transmet l'avertissement ») : la règle « une diminution hérite du code de la ligne diminuée » vaut pour un
  code de vente ; recopier un code d'achat reproduirait la vente hors du chiffre 200 dans l'avoir, à un moment où
  l'utilisateur n'a rien saisi du code. Le repli (écriture non codée, signalée) est le geste déjà employé pour un code
  devenu inutilisable ; il est réversible (une ligne : le prédicat de l'étape 4).
- **Ordre dans `decider_codage_diminution`** : le prédicat se lit sur la version codée, **avant**
  `controler_sans_ecrire` (qui ne voit que des rangs) et le gel est jugé sur la version codée d'abord construite,
  **dans le repli comme à l'étape 4** (C-8a1-11 ; l'api-external l. 1230 dit déjà que le gel juge la version codée
  « même si un code devenu inutilisable la replie ensuite »). Les codes de la version codée se lisent avant les
  contrôles (AC-1) : une version codée d'un code d'achat en groupe mixte replie donc au lieu de rendre l'`Invariant`
  du rang 9 — comportement voulu, mais les tests HTTP prennent le montage `VN` + `EX` (AC-2 c) pour ne pas en dépendre.
- **Où se lit le type de compte** : `LigneACoder` le porte déjà (champ, `vat_lines.rs:447`) ; le décompte lit les
  lignes par `LigneCodeeLue` (`vat_form.rs:421`), qui reçoit `account_type` (AC-6).
- **Le texte du décompte** est celui d'un avertissement non bloquant : il ne change aucun chiffre.

### Fichiers touchés (prévision)

| Fichier | Nature |
|---|---|
| `crates/kesh-core/src/accounting/vat_lines.rs` (`CodeAvertissementTva`, `controler_lignes`, prédicat) + tests | code + tests |
| `crates/kesh-core/src/accounting/vat_form.rs` (`CodeAvertissementFormulaire`, construction des avertissements) + `vat_form_tests.rs` | code + tests |
| `crates/kesh-db/src/repositories/diminutions_tva.rs` (repli, lecture des codes) ; `repositories/vat_form.rs` (type de compte) ; `crates/kesh-db/tests/diminutions_tva.rs` | code + tests |
| `crates/kesh-db/src/repositories/vat_lines.rs` (`avertissement_json`) | code |
| `crates/kesh-api/tests/journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`, `journal_entry_line_attributes_e2e.rs`, `diminutions_codees_e2e.rs` (rejeu), `vat_form_e2e.rs` | tests |
| `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` | textes |
| `frontend/src/lib/features/{journal-entries/vat-entry-warnings.ts,invoices/invoice-warnings.ts,vat-form/vat-form-labels.ts}` + tests, `i18n-keys.test.ts` (`sitesTotal`) | écran |
| `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables,rapports-comptables,facturation}.tex` | contrat, manuel |

**Modules** (règle des cinq au plus) : `kesh-core`, `kesh-db`, `kesh-api` (tests), `kesh-i18n`, `frontend` — **cinq**.
Relevé à la validation P1 : `kesh-report` (PDF `pdf/vat_form.rs:397`, CSV `csv.rs:1319`) itère `ALL` sans `match` :
aucun sixième module attendu. Si l'étape 0 trouve un `match` exhaustif ou une table à compléter hors de ces cinq,
**le Change Log l'écrit** ; la fiche ne se redécoupe pas (décision du coordinateur : le dire au rapport).

### Recoupements

- **85-8a2** (sœur, passe après) : touche `proposer_code` dans le même `kesh-core/src/accounting/vat_lines.rs` (fonction
  distincte), `docs/api-external.md` et `rapports-comptables.tex` (passages distincts) ; le second arrivé garde les
  deux intentions.
- **85-8b** : ses tests T-2 et T-3 (AC-2) ; ses notes de version reprennent celles de cette fiche.
- **Epic 88 (gels)** : le gel est jugé comme avant (AC-3) ; aucun chemin d'écriture contourné.

### Références

- `REPRISE.md` (§ « Découpage de 85-8 ») ; `issues-a-ouvrir.md` l. 85 (M-2) ; fiche mère `85-8a-correctifs-code.md`
  (statut `split`, partie C, C-8a-6 à C-8a-9, Q-8a-2, Q-8a-3) ; rapport de validation P1 de 85-8b (M1) ; fiche
  `85-8b-solde.md` (AC-1, T-2, T-3, M3).
- Fiche 85-5 : C-5-8 (avertissements base × taux jetés), C-5-21 ; fiche 85-4a : `code_de_vente_admis`, `VAT_SALE_CODE_EXPECTED`.
- Conception : principe 3 (une diminution hérite du code d'un code de vente), principe 8 (signaler ce dont on est sûr).

## Dépendances (à recontrôler par la validation)

- **85-4a, 85-5** (fusionnées) : `code_de_vente_admis`, `decider_codage_diminution`, `controler_sans_ecrire`, forme des
  avertissements de l'avoir et du solde ; **85-7a** : `est_sans_impot_prealable` (le code qui motive le défaut).
- **Epic 82** (recodage, assistant), **Epic 83** (formulaire `vat_form.rs`, miroirs de l'écran) : fusionnés.
- **85-8b** : ses tests T-2, T-3 (AC-2) ; elle n'écrit rien de ce qui est à cette fiche.
- **85-8a2** : aucune attente.

## i18n, audit, RBAC, multi-société, écran

- **i18n** : trois clés par locale (la table de ligne, le titre du formulaire, la raison du repli), `sitesTotal`
  recompté par la garde (AC-8).
- **Audit** : aucune action neuve ; l'avertissement neuf entre dans `vatWarnings` des entrées d'audit existantes
  (écriture, geste « attributs de ligne », recodage) ; le repli de l'avoir et du solde porte son avertissement
  (`purchase_code_on_sale`) à l'audit comme `code_unusable` aujourd'hui (AC-3).
- **RBAC, multi-société** : aucune route neuve ; voir AC-13.
- **Écran** : la table de ligne, la raison du repli d'`invoice-warnings.ts` et le formulaire ; charte d'interface : aucun composant neuf
  (avertissements déjà rendus par leurs composants) ; captures (AC-10).

## Notes de version (à assembler par 85-8b)

- **TVA, avoir et solde** : un avoir ou un solde ne recopie plus un code d'achat ou d'acquisition porté par la vente :
  l'écriture est alors non codée, et le repli est signalé (il s'agissait d'une vente retouchée d'un tel code). ⚠️ API :
  raison neuve `purchase_code_on_sale` de `VAT_DOCUMENT_NOT_CODED`.
- **TVA, code d'achat sur un compte de produit** : une écriture (saisie, assistant, attributs de ligne, recodage,
  rapprochement) dont une ligne de produit
  porte un code d'achat ou d'acquisition est désormais **signalée** à la saisie, à l'audit et au décompte : ce montant
  n'est pas pris en compte au chiffre 200, et un code d'acquisition modifie en outre la base des acquisitions
  (chiffres 382/383). Jamais refusée. ⚠️ API : avertissement neuf `VAT_PURCHASE_CODE_ON_REVENUE` dans
  `warnings` (et `vatWarnings` à l'audit) ; avertissement neuf `VAT_FORM_PURCHASE_CODE_ON_REVENUE` dans la liste des
  avertissements du formulaire.

## Choix autonomes et questions produit

- **C-8a1-1** — *M-2 (la concordance des bases) ne tient pas dans la story.* Décision du coordinateur du 2026-12-16 :
  issue P2 avec la liste des cas légitimes (déjà au registre des issues), ouverte par l'orchestrateur ; rien dans les
  fiches au-delà du renvoi (AC-12). (Ex-C-8a-6.)
- **C-8a1-2** — *Code d'achat sur un compte de produit : avertir, non refuser.* Contexte : vérification demandée par
  le coordinateur ; « achat au chiffre d'une vente » non avéré pour un code `purchase` (aucune contribution d'une base
  d'achat), avéré pour un code `acquisition` (la vente réduit la base du chiffre d'acquisition, relu à la validation
  P1, C-8a1-10), « vente absente du chiffre 200 sans signal » avéré dans les deux cas. Retenu : avertissement émis par le contrôle commun, sur tous les chemins.
  Alternative écartée : un rang de refus symétrique du rang 8 — il bloquerait des écritures légitimes dont Kesh n'est
  pas sûr qu'elles soient fautives (une diminution d'achat — escompte ou rabais obtenu — que le plan comptable d'une
  société range dans un compte de type produit) ; principe 8. Réversible : passer de l'avertissement au refus est un
  rang de plus (Q-8a1-1). (Ex-C-8a-7.)
- **C-8a1-3** — *L'avoir et le solde ne recopient pas un code d'achat : repli signalé* (décision du coordinateur du
  2026-12-16 ; correctif SANSIP, priorité). **Remplace** C-8a-8 de 85-8a (« l'avoir et le solde héritent du code et
  transmettent l'avertissement »), jamais livré : la propagation d'un code d'achat dans une diminution reproduisait le
  défaut. Alternatives écartées : héritage avec avertissement (C-8a-8 : le défaut comptable demeurait) ; refus de
  l'avoir (bloquerait une opération légitime sur une vente déjà passée). Réversible : une ligne (le prédicat de
  l'étape 4). Prédicat : `purchase` ou `acquisition` (C-8a1-4), non la négation de `code_de_vente_admis` qu'indiquait
  85-8b sans la prescrire — celle-ci replierait aussi un code de correction et un code de vente étranger, que rien ne
  dit fautifs.
- **C-8a1-4** — *Genre `correction` exclu de l'avertissement et du repli* : un code de correction de l'impôt préalable
  (chiffres 410, 415, 420, `vat_codes.rs:89`) peut légitimement s'appuyer sur un produit (réduction de la déduction
  liée à des fonds reçus et comptabilisés en produit) ; sa ligne de base n'a, comme celle d'un achat, aucune
  contribution (`SANS_CONTRIBUTION_ADMISE`). Seuls `purchase` et `acquisition`. À revoir avec Q-8a1-1. (Ex-C-8a-9.)
- **C-8a1-5** — *Découpage de 85-8a* (décision du coordinateur, 2026-12-16) : cette fiche (C et SANSIP, priorité),
  85-8a2 (rappel et règle de méthode, sans écran), puis 85-8b ; la dérogation à la règle de splitting disparaît ; si le
  correctif ou la partie C pousse la fiche au-delà de cinq modules, on le dit au rapport sans redécouper.
- **C-8a1-6** — *Le décompte signale, par ligne, sans bloquer* : même niveau que les avertissements existants du
  formulaire (`blocking` faux) ; la contribution de la ligne ne change pas (C-8a1-10). Alternative écartée : un total d'écart
  (il supposerait la règle de concordance, M-2). Réversible.
- **Q-8a1-1** (ex-Q-8a-3) — *Refuser plutôt qu'avertir un code d'achat sur une ligne de base d'un compte de produit ?*
  **Tranchée par le coordinateur (2026-12-16) : avertir, ne pas refuser** (principe 8 : signaler, ne bloquer que sur
  une certitude), à trois conditions, chacune un critère de cette fiche : (a) affichage à la saisie à l'écran, retenue à
  l'audit, reprise dans la liste des avertissements du décompte (AC-4, AC-5, AC-6, AC-7) ; (b) effet dit en clair
  « cette vente ne sera pas comptée au chiffre 200 » (texte devenu neutre à la revue de code P1 : « Ce montant ne
  sera pas pris en compte au chiffre 200 … »), quatre locales (AC-8) ; (c) le décompte en signale la présence
  sur sa période (AC-6). Si un refus était un jour voulu : rang 8 bis `VAT_PURCHASE_CODE_ON_REVENUE` repliable par les
  diminutions, sans changer les tests de chemin.
- **Q-8a1-2** (ex-Q-8a-2) — *Faut-il, dans l'issue M-2, trancher la liste des mouvements légitimes d'un compte de
  produit codé ?* **Tranchée** : non dans cette story — la liste est jointe à l'issue comme question au décideur TVA
  (AC-12).

- **C-8a1-7** — *La forme du repli signalé* (validation P1) : `VAT_DOCUMENT_NOT_CODED`, `details.reason =
  "purchase_code_on_sale"`, sans autre champ, constructeur `avertissement_code_d_achat()`. Contexte : `code_unusable`
  exige `details.refusal`, un `CodeRefusTva`, et l'écran choisit son texte par refus (`invoices-not-coded-code-unusable-
  code|expense|account`) ; un faux refus mentirait. Alternatives : `code_unusable` avec un refus inventé (écarté) ; un
  code d'avertissement neuf hors de `VAT_DOCUMENT_NOT_CODED` (écarté : l'écran et le contrat lisent déjà le repli par
  sa raison). Réversible (une raison de plus).
- **C-8a1-8** — *`invoice-warnings.ts` sans l'avertissement de ligne* (validation P1) : aucune pièce ne peut le
  produire (facture et article : `code_de_vente_admis` ; facture fournisseur : comptes de charge seuls,
  `supplier_invoices.rs:985-993` ; avoir et solde : repli) ; une clé morte serait une dette. Un code inconnu
  s'affiche d'ailleurs par son code (`invoice-warnings.ts`, en-tête). Réversible.
- **C-8a1-9** — *L'avertissement d'écran vaut pour toute juridiction ; celui du décompte pour les seules lignes que le
  formulaire suisse lit* (validation P1) : le genre suffit à dire la ligne fautive ; le formulaire signale déjà une
  ligne étrangère par `ForeignLineIgnored`, sans doublon. Les textes parlent du décompte suisse (chiffres 200 et 235),
  comme leurs voisins (`invoices-not-coded-origin-not-coded`), la seule juridiction servie ; un texte d'une autre
  juridiction viendra avec elle. Réversible.
- **C-8a1-10** — *La contribution d'une base d'acquisition sur un produit ne change pas* (validation P1) : elle
  compte à la base du 38x, de signe débit − crédit (`vat_form.rs:1778-1802`) ; la story signale, elle ne recalcule
  pas (principe 8 ; changer la contribution serait une règle du formulaire à décider par le décideur TVA, hors
  story). Le texte « cette vente ne sera pas comptée au chiffre 200 » reste vrai. Réversible. *(Annoté le 2026-12-16,
  revue de code P2 : ce texte a été remplacé à la revue de code P1, décision du coordinateur (option b), par « Ce
  montant ne sera pas pris en compte au chiffre 200 … », qui vaut au débit comme au crédit.)*

- **C-8a1-11** — *Le repli d'un code d'achat juge le gel* (validation P2) : l'AC-1 replie avant les contrôles de rang,
  donc avant le point où l'étape 4 juge le gel ; sans appel explicite, une version codée d'un code d'achat datée d'une
  période déposée s'écrirait non codée dans une période déposée (chemin d'écriture contournant le gel, et contraire à
  l'AC-3 et à `docs/api-external.md:1230`). Retenu : lire les codes, et si l'un est de genre `purchase` ou
  `acquisition`, appeler `juger_gel_version_codee` puis rendre `ReplierSignale`. Alternative écartée : replier sans
  gel (écartée par l'AC-3). Réversible.
- **C-8a1-12** — *`account_type` de `LigneCodeeLue`* (validation P2) : champ de type `AccountType` (kesh-core), lu
  par la requête existante (`a.account_type`), fixture à `Liability` (jamais `Revenue`) ; alternative écartée : `Option` (une
  ligne sans type n'existe pas). Réversible.

- **C-8a1-13** — *Le texte dit l'effet d'un code d'acquisition aussi* (validation P3) : la base d'un code
  `acquisition` sur un produit compte à la base du chiffre d'acquisition de sa date et la réduit (C-8a1-10,
  `vat_form.rs:1778-1802`) ; un texte qui ne dirait que « non comptée au chiffre 200 » tairait la moitié de l'effet
  (condition (b) de Q-8a1-1). Retenu : les trois textes nomment « code d'achat ou d'acquisition », et ceux de la ligne
  et du décompte ajoutent « un code d'acquisition réduit en plus la base des acquisitions », sans numéro de chiffre
  (382 ou 383 dépend de la date : pas de variable dans un titre du formulaire, G33 (c)). Alternatives écartées : deux
  avertissements par genre (une valeur de plus dans deux listes fermées, pour une même conduite : recoder) ; le texte
  d'origine (effet incomplet). Réversible (textes).
  *Annotation du 2026-12-16 (revue de code P1, L1, décision du coordinateur, option b)* : « cette vente » et
  « réduit » ne valent qu'au crédit ; l'avertissement vise aussi le débit, où un code d'acquisition augmente la base.
  Les textes de la ligne et du décompte deviennent neutres : « ce montant ne sera pas pris en compte au chiffre 200 ;
  un code d'acquisition modifie en outre la base des acquisitions (chiffres 382/383) », quatre locales, replis TS,
  manuel FR, `docs/api-external.md` (texte exact à l'AC-8, annotation du même jour). Les numéros 382/383 s'écrivent
  désormais en dur, les deux ensemble (382 jusqu'en 2023, 383 depuis 2024, `vat_chiffres.rs:36`, `:46`), ce qui lève
  l'objection « dépend de la date » sans variable. Le repli de l'avoir et du solde garde « la vente » (c'en est une).
  Q-8a1-1 (b) se lit avec ce texte.

*Questions restantes : aucune.* (Q-8a-1, le rappel, est dans 85-8a2.)

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), mode non interactif.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-85/e858a1/` : `rouge-1.log` (tests rouges sur la tête), `core-1.log`,
`complet-1.log`, `clippy-1.log`, `clippy-2.log`, `cible-2.log`, `vitest-1..4.log`, `mut-*.log` (mutations),
`e2e-1/`, `final.log` et `final/` (gates du dernier commit de code). Captures : `kesh-gate-logs/epic-tva/epic-85/85-8a1/captures/`
(`01-saisie-avertissement.png`, `02-recodage-avertissement.png`, `03-decompte-avertissement.png`).

### Completion Notes List

**Ce qui est livré** (tête de départ `510cedcf3`) :
- **Prédicat partagé** `est_code_d_achat(&CodeLu)` (`kesh-core/src/accounting/vat_lines.rs`) : genre `purchase` ou
  `acquisition`, `correction` exclu ; lu par trois sites (avertissement d'écriture, avertissement du formulaire, repli
  d'une diminution).
- **Repli de l'avoir et du solde** (AC-1, AC-3) : `decider_codage_diminution`, étape 4, lit d'abord les codes de la version
  codée par `vat_lines::code_lu_de_la_societe` (fonction `porte_un_code_d_achat`, un code inconnu ne replie pas), **juge le
  gel** puis rend `ReplierSignale(avertissement_code_d_achat())` = `{ code: VAT_DOCUMENT_NOT_CODED, details: { reason:
  "purchase_code_on_sale" } }`. Aucune variante de `CodeRefusTva` ajoutée (`refus_repliable` inchangé). L'audit
  (`vatWarnings`) porte le repli comme `code_unusable` (aucun changement des appelants : ils lisent déjà
  `ReplierSignale`).
- **Avertissement d'écriture** `CodeAvertissementTva::PurchaseCodeOnRevenue` → `VAT_PURCHASE_CODE_ON_REVENUE`, émis dans
  le corps de `controler_lignes` (boucle des groupes, avec les avertissements du groupe, rangé par ligne), pour toute
  ligne non `tax` d'un compte `Revenue` dont le code est un code d'achat, débit comme crédit ; `avertissement_json` :
  bras neuf `{ code, line, group }`.
- **Avertissement du décompte** `CodeAvertissementFormulaire::PurchaseCodeOnRevenue` →
  `VAT_FORM_PURCHASE_CODE_ON_REVENUE`, non bloquant, `ALL` à dix, doc de `est_bloquant` complétée ; émis dans la boucle
  des lignes après le contrôle d'inscription et avant les contributions, rôle `Base` ; `LigneCodeeLue.account_type`
  (`AccountType`) lu par la requête existante (`a.account_type`), fixture `ligne_de_fixture` à `Liability`.
- **Écran** : `VAT_ENTRY_WARNING_LABELS` (une entrée, sert saisie, assistant, fiche, recodage, appariement,
  acceptations), `NOT_CODED_REASON_LABELS.purchase_code_on_sale`, `VAT_FORM_WARNING_LABELS` (dixième code) ; trois clés
  par locale (fr-CH, de-CH, it-CH, en-CH) ; cardinalités de `i18n-keys.test.ts` relevées (`sitesTotal` inchangé : 5330,
  recompté par la garde, verte).
- **Docs** : `docs/api-external.md` (liste et table des avertissements d'écriture, avertissement du formulaire, raison
  `purchase_code_on_sale` de l'avoir et du solde, phrases du gel), manuel FR (`ecritures-comptables.tex`,
  `rapports-comptables.tex` — phrase « laisse la ligne comptée » corrigée et section des lignes non comptées —,
  `facturation.tex`, avoir et solde). Pas de PDF.

**Tests ajoutés** (périmètre `510cedcf3..HEAD`, recomptés par `grep -cE '#\[(sqlx::)?test'` aux deux bornes) :
13 tests Rust — kesh-core 4 (`vat_lines_tests.rs` +3 : prédicat, table genre × type × côté × rôle, rang dans le groupe ;
`vat_form_tests.rs` +1), kesh-db 2 (`diminutions_tva.rs` : repli produit/actif et `Coder` d'un code de vente ; gel jugé au
repli), kesh-api 7 (un par fichier : `diminutions_codees_e2e`, `journal_entries_vat_e2e`,
`journal_entries_vat_assistant_e2e`, `vat_recoding_e2e`, `journal_entry_line_attributes_e2e`, `vat_form_export_e2e`,
`vat_xml_e2e`) ; deux tests existants recomptés à dix codes (`codes_d_avertissement_dans_les_deux_sens_et_bloquants`,
`tous_les_codes_d_avertissement_font_l_aller_retour`, renommé de `les_neuf_…`) ; Vitest : 3 cas neufs, 2 cas modifiés
(`vat-entry-warnings`, `invoice-warnings`, `vat-form-labels`, `VatFormWarnings`) et 3 tables de cardinalité de
`i18n-keys.test.ts` ; E2E : une spec neuve, `journal-entry-purchase-code-on-revenue.spec.ts`.

**Gates réellement exécutés** :
- Rouge : `rouge-1` (place 1, `test(/s8a1_/)`) sur la tête + tests : **9 exécutés, 0 passé, 9 échecs**, chacun pour la
  raison attendue (avertissement absent, `Coder` au lieu du repli). Les tests purs de `kesh-core` (symboles neufs) :
  rouges par compilation, avant le code.
- `cargo fmt --all -- --check` : vert (à chaque commit).
- `lourd.sh … cargo clippy --workspace --all-targets -- -D warnings` : `clippy-1` rouge (`collapsible_if` dans
  `porte_un_code_d_achat`), corrigé ; `clippy-2` **vert**.
- nextest complète `complet-1` : 9097 exécutés, 9096 passés, 1 échec (mon test `journal_entries_vat_e2e`, doublon
  probable : deux écritures de même date — corrigé, autre date) ; `cible-2` (`s8a1` + binaire) : 30/30.
- **Au dernier commit de code `e0a5fefd6`** : nextest complète `final` (place 1, profil ci) **9097 exécutés, 9097
  passés, 31 ignorés** ; `front.sh 8a1 final` : check, lint-i18n-ownership, test:unit (**525 fichiers, 9262 tests**),
  build — **tous verts** ; E2E partiel `e2e-1` (place 1, port 3858) : `journal-entry-purchase-code-on-revenue`,
  `journal-entry-vat-codes`, `vat-recoding`, `vat-form` — **4 passés sur 4** (exécuté sur `e0a5fefd6`, dont le commit
  suivant ne touche que la documentation).

**Mutations** (journaux `e858a1/mut-*.log`, chacune rétablie, `git status` propre après) :
M-C1 (avertissement au crédit seul) → `s8a1_l_avertissement_du_code_d_achat_sur_un_produit` rouge ; M-C2 (`correction`
ajouté) → prédicat et table rouges ; M-C3 (`acquisition` retiré) → prédicat, table et test pur du décompte rouges ;
M-C4 (avertissement du décompte retiré) → test pur du décompte rouge ; M-C6 (`est_bloquant` vrai) → pur, export (JSON,
`blocking`) et XML rouges ; M-S1 (repli retiré) → les deux tests de dépôt et le test HTTP de l'avoir rouges ; M-S3
(repli sans gel) → test de dépôt du gel rouge ; M-S2 (code d'achat lu par l'avertissement d'écriture, donc par le type
du compte) → test de dépôt rouge sur le cas « compte d'actif » ; M-C5 (entrée de `VAT_FORM_WARNING_LABELS` retirée) →
`vat-form-labels.test.ts`, `VatFormWarnings.test.ts` et la cardinalité de `i18n-keys.test.ts` rouges. Témoin non muté :
`mut-temoin-core.log` (4/4 verts).

**Écarts à la fiche** (écrits, motivés) :
1. **AC-2 (c) et AC-7 (f) dans un seul test** : la ligne de base `EX` de l'écriture de facture est recodée par le
   **geste « attributs de ligne »** (`PATCH …/line-attributes`), non par une retouche SQL : c'est le chemin de l'API qui
   expose l'avoir (Contexte point 3). Le test asserte l'avertissement du geste (AC-7 f, écriture de facture) et son audit,
   puis le repli de l'avoir (réponse, audit, aucune ligne codée, aucune ligne d'avoir au code d'achat). Le cas
   « écriture ordinaire » de l'AC-7 (f) est dans `journal_entry_line_attributes_e2e.rs`. 85-8b n'est pas fusionnée :
   le test HTTP minimal est donc écrit ici (AC-2 c).
2. **AC-6 HTTP** : le formulaire, le PDF et le CSV dans `vat_form_export_e2e.rs` (qui porte l'outillage d'export), le XML
   non refusé dans `vat_xml_e2e.rs` (qui porte celui du XML) ; `vat_form_e2e.rs` n'est pas touché.
3. **AC-7 (b)** : l'assistant refuse un code d'achat sur une **vente** (`VAT_ASSISTANT_CODE_KIND_MISMATCH`, règle 0) ;
   le test prend donc un **achat** dont le compte est un produit — le seul chemin de l'assistant qui écrit une base de
   produit codée d'achat.
4. Les remplacements de texte multi-lignes de plusieurs fichiers (`diminutions_tva.rs`, `vat_form.rs`,
   `vat_form_generateur.rs`, `repositories/vat_form.rs`, catalogues `.ftl`, `api-external.md`, `.tex`,
   `i18n-keys.test.ts`) ont été faits par un petit script Python à remplacements exacts et comptés (chaque motif
   présent une fois, sinon arrêt), non par l'outil d'édition ; aucun `sed -i` ni `perl -pi`. Le diff a été relu.

**AC-9 — inventaire recompté** (`grep -rn "controler_lignes(\|controler_tva_in_tx(" crates --include=*.rs`, hors tests
et définitions) : 12 sites, dont 2 homonymes `journal_entry_fx::controler_lignes` (`journal_entries.rs:910`, `:2877`,
hors TVA) → **10 appels TVA**, identiques au tableau de l'AC-9 ; seul déplacement : `diminutions_tva.rs:321` → `:366`
(la fonction a grandi). Avertissements : rendus et audités pour `journal_entries.rs:938`, `:2952` (via
`vat_lines.rs:157` → `:213`), `line_attributes.rs:711`, `vat_recoding.rs:811`, `:1135` (vérification à blanc),
`routes/journal_entries.rs:1626` (assistant) ; **jetés** avec motif écrit pour `diminutions_tva.rs:366` (la version
codée qui l'atteint n'a plus de code d'achat : repli avant, doc de `controler_sans_ecrire` complétée) et
`vat_lines.rs:461` (pré-passe des pièces, motif de la fiche). Contre-passation : non contrôlée (C-4-10).

**`match` exhaustifs relevés** : `CodeAvertissementTva` — `as_str` (kesh-core) et `avertissement_json` (kesh-db), deux
bras ajoutés ; la concordance (`vat_concordance.rs:589`) filtre `!= AmountDeviation` sur `avertissements_du_groupe`, que
la story ne touche pas. `CodeAvertissementFormulaire` — `as_str`, `est_bloquant` ; les autres consommateurs itèrent `ALL`
sans `match` (PDF `pdf/vat_form.rs:397`, CSV `csv.rs:1320`, titres `routes/vat_periods.rs:443`,
`services/formulaire_tva.rs:385`, instantané déposé) : aucun sixième module touché. `CodeRefusTva` : aucune variante.

**Garde des chiffres en dur** (AC-8) : aucune garde n'interdit « 200 » ou « 235 » dans un texte ; G33 (c), (d), (f) vertes
(nextest complète).

### File List

- `crates/kesh-core/src/accounting/vat_lines.rs`
- `crates/kesh-core/src/accounting/vat_lines_tests.rs`
- `crates/kesh-core/src/accounting/vat_form.rs`
- `crates/kesh-core/src/accounting/vat_form_generateur.rs`
- `crates/kesh-core/src/accounting/vat_form_tests.rs`
- `crates/kesh-core/src/accounting/vat_returns_tests.rs`
- `crates/kesh-db/src/repositories/diminutions_tva.rs`
- `crates/kesh-db/src/repositories/vat_form.rs`
- `crates/kesh-db/src/repositories/vat_lines.rs`
- `crates/kesh-db/tests/diminutions_tva.rs`
- `crates/kesh-api/tests/diminutions_codees_e2e.rs`
- `crates/kesh-api/tests/journal_entries_vat_e2e.rs`
- `crates/kesh-api/tests/journal_entries_vat_assistant_e2e.rs`
- `crates/kesh-api/tests/journal_entry_line_attributes_e2e.rs`
- `crates/kesh-api/tests/vat_recoding_e2e.rs`
- `crates/kesh-api/tests/vat_form_export_e2e.rs`
- `crates/kesh-api/tests/vat_xml_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `frontend/src/lib/features/journal-entries/vat-entry-warnings.ts` (+ `.test.ts`)
- `frontend/src/lib/features/invoices/invoice-warnings.ts` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/vat-form-labels.ts` (+ `.test.ts`)
- `frontend/src/lib/features/vat-form/VatFormWarnings.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/journal-entry-purchase-code-on-revenue.spec.ts` (neuf)
- `docs/api-external.md`
- `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables,rapports-comptables,facturation}.tex`
- `_bmad-output/implementation-artifacts/85-8a1-code-achat-sur-vente.md`

## Change Log

- 2026-12-16 — Création par découpage de 85-8a (partie C et correctif SANSIP de l'avoir et du solde ; décisions du
  coordinateur : Q-8a-3 tranchée « avertir » avec trois conditions, SANSIP en priorité, M-2 renvoyé à l'issue).
  Concordance avec la fiche mère : AC-13 → AC-4, AC-14 → AC-7, AC-15 → remplacé par AC-1 et AC-3 (l'avoir et le solde
  ne transmettent plus, ils replient), AC-16 → AC-5 et AC-8, AC-17 → AC-11, AC-18 → AC-9, AC-9 → AC-12 ; neufs : AC-1 à
  AC-3, AC-6, AC-10, AC-13. Statut `drafted`.
- 2026-12-16 — **Validation P1** (passe complète, modèle A) : **0 C / 1 H / 4 M / 5 L** avant remédiation. H1 — le
  solde n'est pas exposé (ses codes viennent de la facture, `invoice_settlements_write.rs:779-781`, 1296-1319) :
  Contexte 3, AC-1, AC-2, M-S1 corrigés (T-3 rouge seulement par la retouche de la ligne de facture, montage de
  85-8b P2). M1 — un code `acquisition` sur un produit compte à la base du 38x (`vat_form.rs:1778-1802`) : Contexte 1,
  AC-6, C-8a1-2, C-8a1-10. M2 — inventaire des chemins incomplet (geste « attributs de ligne », `line_attributes.rs:711`,
  manqué par le grep prescrit ; acceptations ; pré-passe ; contre-passation) : Contexte 2, AC-9 (table, deux greps),
  AC-7 (f). M3 — forme du repli indéfinie (`code_unusable` exige un `CodeRefusTva`) et genre à lire sur les codes,
  non sur l'avertissement ; clé de ligne d'`invoice-warnings.ts` inatteignable : AC-1, AC-5, AC-8, C-8a1-7, C-8a1-8,
  M-S2. M4 — formulaire : `LigneLue` inexistante (`LigneCodeeLue`, sans type de compte), `ALL` à neuf, et le repli
  `{ $box }` contraire à G33 (c) : AC-6, AC-8, M-C6. LOW remédiés : citations (`vat_lines.rs` l. 375-420 → 856,
  `vat_concordance.rs:582-589` → `vat_lines.rs:447`, règle du rang 8 au manuel dans `ecritures-comptables.tex:220`),
  rôles différés dans AC-7 (e), moments d'affichage relevés (AC-5), juridiction (C-8a1-9), fichier de test du dépôt
  nommé, prédicat expliqué contre `code_de_vente_admis`. Montage de l'AC-2 c aligné sur la validation P2 de 85-8b
  (`VN` + `EX`, groupe mixte écarté). Statut `drafted` (des MEDIUM et un HIGH remédiés : passe suivante requise).
- 2026-12-16 — **Validation P2** (passe complète, modèle B) : **0 C / 0 H / 3 M / 6 L** avant remédiation. M1 — le
  recodage rend ses avertissements par `vatWarningText` (`vat-recoding.ts:575`) : **une** table de ligne, **trois**
  clés par locale, non deux et quatre (AC-5, AC-8, T0, T4, tests, i18n, écran, fichiers touchés). M2 — le repli de
  l'AC-1, placé avant les contrôles, ne jugeait pas le gel : une version codée d'un code d'achat datée d'une période
  déposée aurait été écrite non codée sans `VAT_PERIOD_FILED` (AC-1, AC-3, test de dépôt AC-2 b, Dev Notes, C-8a1-11).
  M3 — `LigneCodeeLue` a **deux** sites de construction (`vat_form_generateur.rs:236`, `repositories/vat_form.rs:145`),
  non neuf ; la fixture doit poser un type de compte autre que `Revenue` (AC-6, C-8a1-12). LOW remédiés : lecture des
  codes par `code_lu_de_la_societe` existante (DRY) ; lieu d'émission de l'avertissement dans le corps de
  `controler_lignes` (AC-4) ; point d'émission du formulaire dans la boucle (AC-6) ; doc de `est_bloquant` et phrase du
  manuel « non bloquant laisse la ligne comptée » (AC-6, AC-11) ; `api-external.md` l. 1277 (avoir) et l. 3667
  (table des codes) (AC-11) ; textes en vocabulaire du décompte suisse (C-8a1-9). Statut `drafted` (des MEDIUM
  remédiés : passe suivante requise).
- 2026-12-16 — Suite de la validation P2, sur relevé de la validation P3 de 85-8b : ligne 64 corrigée (T-3 n'est pas vert sur la tête), AC-2 et M-S1 précisent que T-3 exige un solde sur un compte de produit (compte 3800, non une charge), phrase « 85-8b retire tout `#[ignore]` » remplacée (85-8b n'en pose aucun).
- 2026-12-16 — **Validation P3** (passe complète, modèle A) : **0 C / 0 H / 1 M / 4 L** avant remédiation. Points (a),
  (b), (c) relevés par la validation P3 de 85-8b vérifiés justes après `4b581fa0b` (Contexte l. 64, AC-2 et M-S1 :
  T-3 sur `nature_de_produit`, `bases_codees` vide sur une charge, `invoice_settlements_write.rs:1183-1185` relu ;
  aucun `#[ignore]`). M1 — les textes de l'AC-8 ne disaient l'effet que pour un code `purchase` : un code `acquisition`
  sur un produit réduit en plus la base du chiffre d'acquisition (`vat_form.rs:1778-1802`, C-8a1-10) ; textes de la
  ligne, du décompte et du repli réécrits (C-8a1-13). LOW remédiés : « chiffres en toutes lettres » → numéros écrits
  en dur (AC-8) ; rôle `Base` du point d'émission du formulaire précisé (AC-6, la ligne `Tax` passe la boucle) ;
  mutation M-S3 (repli sans jugement du gel) ajoutée ; renvoi de la condition (a) de Q-8a1-1 à AC-4 à AC-7 ; retrait
  d'indentation de l'AC-8. Citations du code relues au `grep -nF`/`sed -n` (inventaire de l'AC-9 recompté : dix
  appels hors tests, identiques au tableau ; deux sites de `LigneCodeeLue` ; `ALL` à neuf ; consommateurs de `ALL`
  sans `match`). Statut `drafted` (un MEDIUM remédié : passe suivante requise).
- 2026-12-16 — **Validation P4 (ciblée sur la P3)** : **0 C / 0 H / 0 M / 0 L**. Remédiation de la P3 relue au code : AC-8 (« code d'achat ou d'acquisition », effet sur la base des acquisitions) exact (`vat_form.rs:1778-1802`, signe débit − crédit ; 382 et 383 au `vat_form.rs:206`), sans variable (G33 (c)), phrase « cette vente ne sera pas comptée au chiffre 200 » conservée, trois clés par locale en quatre locales ; C-8a1-13 cohérent avec C-8a1-10 ; M-S3 (gel) cohérente avec C-8a1-11 et l'AC-3 ; rôle `Base` du point d'émission juste (`vat_form.rs:974`, une ligne `Tax` passe la boucle) ; inventaire de l'AC-9 recompté : dix appels hors tests, identiques au tableau ; aucun nom de personne ni de modèle. Passe ciblée, modèle B. Statut `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-16 — **Développement** (modèle A). **Étape 0** — lus : le Change Log (aucun point renvoyé « à l'étape 0 »
  au-delà de la T0) ; la T0, relue au code (`vat_lines.rs` : `CodeRefusTva` l. 383-410, `CodeAvertissementTva` l. 463-482,
  `refus_de_ligne` l. 600-660, `controler_lignes` l. 880-945 ; `diminutions_tva.rs` l. 66-95, 197-330 ; `vat_form.rs`
  `LigneCodeeLue` l. 421, `CodeAvertissementFormulaire` l. 557-650, `SANS_CONTRIBUTION_ADMISE` l. 726, boucle l. 966-1050 ;
  `vat-entry-warnings.ts`, `vat-recoding.ts:567-576` (`avertissementApercu` → `vatWarningText`), `invoice-warnings.ts`,
  `vat-form-labels.ts`) — numéros de ligne décalés de quelques unités, contenu conforme ; deux sites de `LigneCodeeLue`
  (`vat_form_generateur.rs:236`, `repositories/vat_form.rs:145`) ; 85-8b **non fusionnée** (grep `sansip_jamais` vide) →
  test HTTP minimal écrit ici ; `issues-a-ouvrir.md`, entrées qui touchent la story : « Intégration 85-7a, L2 » et
  « 85-5 (4) » (test SANSIP non hérité) → couverts ici par `s8a1_l_avoir_ne_recopie_pas_un_code_d_achat` et par les tests
  de dépôt, T-2 et T-3 restant à 85-8b ; « 85-8a, M-2 » → renvoi seul (AC-12), rien dans la story ; fichier d'epic
  (ligne 85-8a1, noms partagés) et registre (C-8a-10, C-0-*) : aucune contradiction avec la fiche. **Code** : voir le Dev
  Agent Record (prédicat, repli, deux avertissements, écran, textes). **Tests** : 13 Rust, 3 Vitest neufs, 1 E2E ;
  rouges avant le code (`rouge-1` : 9/9 rouges). **Gates au dernier commit de code `e0a5fefd6`** : nextest complète
  9097/9097, `front.sh` vert (9262 Vitest), E2E partiel 4/4, clippy et fmt verts. **Mutations** M-C1 à M-C6, M-S1 à
  M-S3 : toutes rouges, rétablies. Écarts à la fiche : 4, au Dev Agent Record. Aucune issue ouverte par la story (AC-12).
  Statut `review`.

- 2026-12-16 — **Revue de code P1** (passe complète, modèle B) : **0 C / 0 H / 0 M / 2 L**. **L1 corrigé** (dans le
  périmètre ; décision du coordinateur, option b) — prémisse relue au code : le filtre de `controler_lignes`
  (`!v.role.is_tax() && l.account_type == AccountType::Revenue`) vise le débit comme le crédit, où « cette vente » et
  « réduit » sont faux. Textes rendus neutres : « ce montant ne sera pas pris en compte au chiffre 200 ; un code
  d'acquisition modifie en outre la base des acquisitions (chiffres 382/383) » — deux clés par locale en quatre
  locales (ligne, décompte), replis TS (`vat-entry-warnings.ts`, `vat-form-labels.ts`), doc-comments
  (`vat_lines.rs`, `vat_form.rs`), manuel FR (`ecritures-comptables.tex`, `rapports-comptables.tex`),
  `docs/api-external.md` (trois sites), AC-8 et C-8a1-13 annotés, fichier d'epic et registre annotés ; le texte du
  repli de l'avoir et du solde (une vraie vente) inchangé. Anciennes valeurs grepées (« cette vente ne sera pas »,
  « réduit en plus la base », « réduit la base », « vente n'est pas comptée », équivalents en, de, it) : il ne reste
  que des relevés passés de la fiche, du registre et du fichier d'epic. Tests : deux Vitest assertent le texte neutre
  et l'absence de « vente »/« réduit » (rouges sur l'ancien texte), l'E2E suit. **L2 non traité** (hors périmètre,
  déjà inscrit au registre des issues). **Gates** : fmt vert ; clippy `--workspace --all-targets -D warnings` vert ;
  nextest ciblé `binary(textes_coherents) | package(kesh-i18n)` 110/110 (G33 comprise) ; Vitest ciblé 3 fichiers
  31/31 ; `front.sh` vert (check, lint-i18n-ownership, 9262 Vitest en 525 fichiers, build) ; E2E partiel
  `journal-entry-purchase-code-on-revenue` 1/1 (place 1, port 3858).
- 2026-12-16 — **Revue de code P2** (passe ciblée sur `2acaa7399`, modèle C) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW**, remédiés par l'orchestrateur, hors production : M1 — les notes de version disaient encore « cette vente n'est pas comptée au chiffre 200 » (le Change Log P1 affirmait à tort qu'il ne restait que des relevés passés) : phrase neutre. L1 — C-8a1-10 annoté (texte remplacé). L2 — la fiche `split` 85-8a annotée (textes périmés). L3 — « rouges sur l'ancien texte » (Change Log P1) n'est appuyé par aucun journal de mutation : c'est vrai par construction (les assertions comparent le texte exact), non mesuré. Valeur grepée (`cette vente n`) : ne reste que dans des entrées passées du Change Log et dans C-8a1-10 annoté. Une passe ciblée P3 suit.
- 2026-12-16 — **Revue de code P3** (passe ciblée sur `97860f296` et `b172cba8e`, modèle B) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, laissés (documentaires, hors production) : l. 16 phrase d'histoire non annotée ; renvoi `vat_form.rs:1778-1802` périmé (arme `Acquisition` à 1808-1845, antérieur à la remédiation) ; Change Log P2 incomplet sur les sites annotés (AC-8, Q-8a1-1, C-8a1-13 le sont aussi). **Boucle close** : P1 0/0/0/2 (L1 texte neutre, option (b) ; L2 issue P3) → P2c 0/0/1/3 → P3c 0/0/0/3. Statut `done`.
