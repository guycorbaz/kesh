# Story 71-3 : PDF des rapports et refus du PDF de facture (#1101, #1102, #1103, #1212, #1421, #1424, #1425)

Status: in-progress (validation close le 2026-11-30 sur la P3 ; ses LOW X1 à X4 corrigés à l'étape 0 du développement)

*Fiche rédigée le 2026-11-30 (Sonnet 5.5, en autonomie), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-71-3-pdf-rapports`, branche `story/71-3-pdf-rapports` (clé de `sprint-status.yaml` : `71-3-pdf-rapports-refus-qrbill`), partie de `epic/71-corrections-0204` = `6b05e703b`. Fichier d'epic : `_bmad-output/planning-artifacts/epic-71-corrections-0204.md`. Release visée : vendredi 2026-12-04. **Aucune migration, aucune règle métier changée, aucun changement d'API HTTP** : les codes d'erreur et les statuts du refus de PDF ne bougent pas, seules des phrases de refus se précisent (même arbitrage que la 58-1 : une phrase plus juste n'est pas un changement d'API) ; les montants des PDF ne sont jamais touchés. Sept issues : #1101 et #1102 P3, les cinq autres P4.*

## Story

En tant qu'utilisateur qui imprime ses rapports et ses factures, je veux des PDF dont les titres tiennent dans la page, dont l'en-tête de devise se répète à chaque page, dont les symboles ne disparaissent plus, et un refus de PDF qui dise la vraie cause d'un IBAN refusé, afin de lire un rapport imprimé sans deviner et de corriger la bonne fiche du premier coup.

## Ce qui se lit au code (`6b05e703b`)

Les sept défauts existent ; aucune issue n'est déjà corrigée, aucune ne révèle une migration ni un changement d'API. Les numéros de ligne des issues ont bougé : ceux ci-dessous sont relus. Deux modules de production, `kesh-report` et `kesh-api` (avec `kesh-qrbill` pour #1102 et les catalogues de `kesh-i18n`) : quatre au plus.

### #1212 (P4) — titre trop long des rapports « Dépenses » et « Rendement » par compte analytique

`crates/kesh-report/src/pdf.rs:2126` et `:2269` : `format!("{} — {} {}", labels.title, report.project.code, report.project.name)`, écrit par `write_line(…, 12.0, true, 0.0)` sans troncature, alors que `truncate_with_ellipsis` (`:417`) existe et que le nom d'un compte analytique admet 150 caractères (`routes/projects.rs:121`). Page A4 : `PAGE_WIDTH_MM = 210`, marges de 15 mm (`:49`, `:53-54`).

### #1421 (P4) — l'en-tête « Devise / CHF » n'est écrit qu'en tête du rapport

`draw_currency_columns_header` (`pdf.rs:780`) n'est appelée qu'à `:925` (bilan) et `:1104` (compte de résultat), une seule fois, après `draw_header_with` ; les sauts de page passent par `PdfBuilder::new_page` (`:501`), appelée par `ensure_space_for_row`/`ensure_space_for_rows` (`:515`, `:525`) depuis une vingtaine de sites, qui ne redessinent rien (« le caller est responsable de redessiner le header », `:499-500`). Le grand livre redessine son en-tête de compte à chaque page (`:2553-2554`, `draw_ledger_account_header`). Une reprise **dans `new_page`** couvre tous les sites d'un coup.

### #1424 (P4) — trois symboles hors WinAnsi

`pdf.rs:720` (`→` entre les dates de la ligne de période, tous les rapports), `:2153` et `:2308` (`↳`, sous-projets des deux rapports analytiques), `:2389` (`⚠`, bandeau d'un compte au solde inhabituel). Inventaire clos relu par balayage de tout le code de production de `pdf.rs` (hors commentaires et hors `mod tests`) contre le jeu cp1252 : **ces quatre lignes, et aucune autre** (`≈` du `:69` est un commentaire de fin de ligne ; `𝄞` n'existe que dans des tests). Helvetica intégrée ne sait écrire que WinAnsi (`kesh_qrbill::largeur_mm`, `:397`).

### #1425 (P4) — l'intitulé de compte du PDF des journaux n'est pas tronqué

`pdf.rs:1736` (`render_journal_report_pdf`), `:1795-1801` : `line.account_name` écrit à `MARGIN_LEFT_MM + 30.0` sans troncature ; la colonne du débit se termine à `JR_DEBIT_RIGHT_MM = AMOUNT_RIGHT_MM − 35 = 160 mm` (`:1732`) ; modèle : `TB_NAME_MAX_CHARS = 22` à la balance (`:1451`).

### #1103 (P4) — le code pays refusé n'est pas échappé

`crates/kesh-api/src/routes/invoice_pdf_service.rs:1036-1043` (`pays_iso`) : `code: code.to_string()` ; le caractère refusé d'un autre refus passe par `escape_debug` (`:741`). Même défaut sur `PaysInvalide` (`:624-626`, code taillé d'une glose technique) : l'issue ne nomme que `pays_iso`, mais la cause est la même (le code vient de `kesh-qrbill`), traitée dans la même ligne.

### #1102 (P3) — « IBAN non valable » pour deux causes qui ne le sont pas

`map_qrbill_error` (`invoice_pdf_service.rs:609`) : `InvalidIban(_) => IbanInvalide`. `kesh_qrbill::validate_iban` rend `InvalidIban` pour un pays hors CH/LI (`validation.rs:60-64`) et `validate` rend `InvalidIban("QR-IBAN fourni sans référence QRR…")` (`:440-442`). Le second cas est **atteignable** : `build_qrbill_inputs` pose `Reference::None` dès que la colonne `qr_iban` du compte principal est vide (`invoice_pdf_service.rs:390-412`), donc un QR-IBAN saisi au champ IBAN part sans référence QRR. Le message dit alors « pas valable » d'un IBAN qui l'est, au mauvais champ. Aucune autre voie ne distingue : le texte du détail est en français libre, ne s'y fie pas (D2).

### #1101 (P3) — la table des noms de champ n'est liée à `kesh-qrbill` par aucun test

`refus_pdf` (`invoice_pdf_service.rs:730`) associe des noms de champ littéraux (`creditor.name`, `creditor.postal_code`, `creditor.town`, `debtor.*`, `unstructured_message`) à une clé par raison ; un nom inconnu prend la clé `…-other` (`:813`, `:851`, `:919`). Le test existant (`:1845-1878`) dérive ses cas de ses propres tuples : il ne passe jamais par `kesh_qrbill::validate`. Un renommage dans `validation.rs:373-407` (`field_prefix_*`) laisserait tout vert.

## Décisions

- **D1 (#1424).** `→` devient `–` (U+2013, WinAnsi 0x96, la période se lit « 01.01.2024 – 31.12.2024 » ; le test lit l'octet brut 0x96, car `pdf_text` décode en Latin-1 et rendrait U+0096, V4) ; `↳` devient `>` ; `⚠` devient `!`. La police complète (#943) reste une autre issue : ces trois remplacements ne l'attendent pas.
- **D2 (#1102).** **Ordre des contrôles (P2, W1).** `validate_iban` contrôle aujourd'hui la longueur (`validation.rs:53-58`, `IBAN_LEN = 21`) **avant** le pays (`:60-64`) : un `DE…` (22 caractères) ou un `FR…` (27) n'atteint jamais le contrôle du pays. Le contrôle du **pays passe donc avant celui de la longueur**, après le contrôle ASCII, et **seulement si les deux premiers caractères sont des lettres ASCII** (X2 : sinon `12…` rendrait « IBAN étranger (« 12 ») » au lieu de `InvalidIban` ; pas de tranche hors bornes non plus) ; un `CH…` ou `LI…` de mauvaise longueur garde `InvalidIban("longueur …")`. Le parseur (`parser.rs:113`) en hérite, sans changement de code d'import grâce au bras étendu de `qr_decode.rs:278`. Deux **variantes neuves** de `QrBillError` (`IbanPaysNonAdmis(String)` portant le code pays, et `QrIbanSansReference`), levées par `validate_iban` et `validate` aux endroits cités, **jamais par analyse du texte** d'une variante existante. **Piège levé à la validation P1 (V1)** : `validate_iban` est aussi appelée par le **parseur** de QR-factures reçues (`parser.rs:113`), et `kesh-api/src/qr_decode.rs:278-281` ne range dans `DecodeError::InvalidIban` (code `INVALID_IBAN` de l'import, `inbox_import.rs:925`) que `InvalidIban` et `InvalidQrIban`, tout le reste allant à `InvalidSpcPayload` : sans retouche, une QR-facture reçue portant un IBAN étranger changerait de code d'erreur, soit un **changement d'API** ; le bras de `first_spc` reçoit donc les deux variantes neuves (`Err(InvalidIban(m) | InvalidQrIban(m)) …` inchangé, plus un bras `IbanPaysNonAdmis(p)` qui écrit `format!("pays {p} non supporté (CH/LI uniquement)")`, le texte d'avant mot pour mot, car le `Display` de `DecodeError::InvalidIban` dit « IBAN créancier invalide: {m} » (`qr_decode.rs:92`, X3) ; `QrIbanSansReference`, sans texte, se range avec un motif fixe), avec un test qui garde `DecodeError::InvalidIban` pour un SPC à IBAN étranger. `validate_qr_iban` (`validation.rs:74-77`, W3) convertit aussi `IbanPaysNonAdmis(_)` en `InvalidQrIban(…)` (la phrase du pays désigne le champ IBAN ; un QR-IBAN étranger n'est atteignable que par une donnée ancienne ou posée en SQL). **QR-IBAN sans référence à l'import (W2)** : `parse_spc_payload` n'appelle jamais `validate` ; il lit l'IBAN par `validate_iban` seul (`parser.rs:113`), calcule `is_qr_iban` (`:114-117`) et accepte `NON` sans contrôle croisé (`:158`) : une QR-facture reçue à QR-IBAN sans référence est **acceptée** aujourd'hui, et `QrIbanSansReference` ne peut pas atteindre `first_spc` (le bras la range par défense seulement). Ce comportement ne change pas dans cette story (règle métier) ; s'il est un défaut, une issue distincte est à ouvrir (« import d'une QR-facture à QR-IBAN sans référence accepté »). Conséquence assumée : les assertions `InvalidIban(_)` de `kesh-qrbill` qui visent ces deux cas (`validation.rs:501-505` [IBAN `FR…`, à faire suivre] et `:580` [QR-IBAN sans QRR, à faire suivre] ; `:515` (somme), `:572` (`iban_with_multibyte_input_does_not_panic`, qui échoue au contrôle ASCII `:47`, avant le pays) et `parser.rs:354` visent un IBAN de forme ou de somme invalide et gardent `InvalidIban`) suivent les variantes. `map_qrbill_error` est un `match` exhaustif : le compilateur désigne tout oubli ; `kesh-api` est le seul consommateur (`grep -rn "QrBillError::" crates --include=*.rs`). Deux causes neuves de `CauseRefusPdf`, deux clés `invoice-pdf-error-iban-foreign` (`{ $pays }`) et `invoice-pdf-error-iban-is-qr-iban` dans les quatre catalogues, avec repli égal au catalogue fr-CH (garde G9). Phrase fr proposée : « L'IBAN du compte bancaire principal est un IBAN étranger (« { $pays } ») : la QR-facture n'admet que la Suisse (CH) et le Liechtenstein (LI). Corrigez-le dans Administration → Comptes bancaires. » ; « L'IBAN du compte bancaire principal est un QR-IBAN : saisissez-le dans le champ QR-IBAN du compte, non dans le champ IBAN (Administration → Comptes bancaires). »
- **D3 (#1103).** `escape_debug` appliqué au code dans `pays_iso` et dans le bras `InvalidCountry` ; le message reste le même pour un code ordinaire.
- **D4 (#1421).** `PdfBuilder` porte un champ `en_tete_devises: bool` (ou les libellés) posé là où `multi` est vrai ; `new_page` redessine `draw_currency_columns_header` en tête de chaque page suivante. L'en-tête ne se dessine jamais deux fois sur la première page.
- **D5 (#1212, #1425).** Troncature par `truncate_with_ellipsis` ; bornes : intitulé du journal `JR_NAME_MAX_CHARS` posé après mesure (le pire cas de capitales, `largeur_mm`, doit finir avant le bord gauche de la colonne du débit, montants compris : à vérifier par le test) ; titre analytique : on tronque **le nom seul**, le libellé et le code restent entiers, jusqu'à ce que `largeur_mm(titre, 12.0, true)` tienne dans la largeur utile (210 − 2 × 15 mm).
- **D6. Garde ajoutée.** Un test balaie le code de production de `pdf.rs` (texte entier jusqu'à `#[cfg(test)]`, hors commentaires) et exige que chaque caractère des littéraux soit encodable en cp1252 : l'inventaire clos du #1424 devient une garde. **Angle mort assumé** : les libellés qui viennent des catalogues (`SectionLabels`, `ProjectExpensesPdfLabels`…) ne passent pas par cette garde ; un symbole hors WinAnsi dans un catalogue relève de #943.
- **D7 (#1101).** Le test fait refuser chaque champ **par `kesh_qrbill::validate`** (donnée construite champ par champ : vide, trop long, caractère refusé), passe l'erreur par `map_qrbill_error` puis `refus_pdf`, et exige une clé qui **ne finit pas par `-other`**, sauf pour les noms rangés dans une liste d'exceptions **nommée** (`billing_information`, `address.*`, dont le repli est voulu, `:1848-1851`). La liste des champs se tire de ce que `validate` rend, non de la table de `refus_pdf`.

## Critères d'acceptation

- **AC1 (#1212).** Avec un compte analytique de 150 caractères, le titre des deux PDF tient dans la page ; le nom est abrégé d'un « … », le libellé et le code sont entiers.
- **AC2 (#1421).** Un bilan et un compte de résultat multi-devises de plusieurs pages portent « Devise » et « CHF » en tête de **chaque** page ; mono-devise, rien ne change.
- **AC3 (#1424).** Aucun des trois symboles ne reste dans le code de production de `pdf.rs` ; la ligne de période se lit avec le tiret demi-cadratin, les sous-projets avec `>`, le bandeau de solde inhabituel avec `!`.
- **AC4 (#1425).** Un intitulé de compte démesuré est abrégé ; il ne recouvre pas la colonne du débit ; les montants sont inchangés.
- **AC5 (#1103).** Un code pays `C\u{200B}` se lit `C\u{200b}` dans le refus ; un code ordinaire se lit comme avant.
- **AC6 (#1102).** Un IBAN `DE…` valable de 22 caractères, un `FR…` de 27 (le pays se contrôle avant la longueur, W1) et un QR-IBAN saisi au champ IBAN donnent chacun sa phrase, avec le même code d'erreur HTTP et le même statut qu'avant ; l'IBAN de forme invalide garde « pas valable ».
- **AC7 (#1101).** Renommer un champ dans `validation.rs` fait rougir le test.
- **AC8.** Le décodage d'une QR-facture reçue portant un IBAN étranger garde son code d'erreur d'import (`INVALID_IBAN`) ; celui d'un QR-IBAN sans référence reste accepté, sans changement (le parseur n'appelle pas `validate`, W2) ; aucun montant de PDF ne change (les tests de montants et de PDF figés existants restent verts sans retouche) ; quatre catalogues + replis G9 ; aucun fichier de migration ; aucune route.

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif.

1. `kesh-report` : titre analytique de 150 caractères, `pdf_text_y` + `largeur_mm` de la ligne ≤ largeur utile (rouge : déborde) ; idem pour le rendement.
2. `kesh-report` : bilan et compte de résultat multi-devises de plus d'une page (réutiliser les fixtures de `bilan_et_resultat_disent_la_devise_de_leurs_colonnes_en_multi_devises`, `:4401`, avec assez de comptes) : le libellé « Devise » apparaît autant de fois que de pages ; mono-devise : zéro.
3. `kesh-report` : la garde cp1252 (D6) ; la ligne de période, le titre d'un sous-projet et le bandeau de solde inhabituel contiennent les nouveaux caractères.
4. `kesh-report` : journal avec un intitulé démesuré, tronqué avec « … », abscisse de fin ≤ colonne du débit.
5. `kesh-api` : `pays_iso` avec `C\u{200B}` (D3) ; `map_qrbill_error` : une variante par cause (étendre `map_qrbill_error_rend_la_cause_de_chaque_variante`, `:2064`) ; `refus_pdf` de chaque cause neuve avec ses arguments ; G9 via `textes_coherents.rs`.
6. `kesh-api` (`qr_decode.rs`) : un payload SPC à IBAN `FR…` de 27 caractères donne encore `DecodeError::InvalidIban` (rouge sans la retouche du bras, V1) ; il ne vise que l'IBAN étranger (W2) ; `kesh-qrbill` : `validate_iban` d'un `DE…` de 22 caractères **valable** (mod-97 juste) rend `IbanPaysNonAdmis` (rouge : rend la longueur, W1), le test `validation.rs:501-505` (`FR…`, 27 caractères) suit la variante, un `CH…` de mauvaise longueur garde `InvalidIban`, `validate_qr_iban` d'un `DE…` rend `InvalidQrIban` (W3), `validate` d'un QR-IBAN sans QRR rend `QrIbanSansReference` ; ceux de forme invalide, `InvalidIban` ; un IBAN de 21 caractères aux deux premiers caractères non alphabétiques (`12…`) garde `InvalidIban` (X2) ; le bras de `first_spc` rend le texte « pays DE non supporté (CH/LI uniquement) » (X3).
7. `kesh-api` : test de D7, avec la liste d'exceptions nommée, en échec si un champ rendu par `validate` retombe en `-other` hors exception.

## Tâches

1. [ ] Tests rouges commités avec la preuve du rouge (rapport au Dev Agent Record).
2. [ ] `pdf.rs` : #1212, #1421 (`new_page`), #1424, #1425, garde D6.
3. [ ] `kesh-qrbill` : variantes neuves (D2) ; relire chaque assertion citée ; `qr_decode.rs:278` (V1) ; `grep -rn "parse_spc_payload\|validate_iban\|QrBillError" crates --include=*.rs` et inspecter chaque site (`supplier_invoices.rs`, `inbox_import.rs`).
4. [ ] `invoice_pdf_service.rs` : #1103, causes et clés de #1102 ; quatre `messages.ftl` (bloc de l'Epic 71, en queue) ; repli = fr-CH. Les deux clés entrent dans la table de `crates/kesh-api/tests/textes_coherents.rs:1094` `(clé, 1, arguments)`, par exemple `("invoice-pdf-error-country-invalid", 1, PAYS)` ; `…-iban-foreign` prend `PAYS` ; relire `tests/invoice_pdf_e2e.rs` et l'E2E Rust de rapprochement d'un prestataire de paiement (`grep -ln "IBAN du compte bancaire principal" crates/kesh-api/tests`), qui citent le refus d'IBAN (V3).
5. [ ] Test de D7.
6. [ ] **Manuel contre le code** (PDF aplati : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, puis `grep -F`) : relevé à la fiche, `user-manual.tex:1808` (« Les caractères d'une QR-facture » : refus d'un caractère ; y ajouter les deux nouveaux refus d'IBAN), `:5086-5125` (rapports Dépenses et Rendement : titre abrégé), les rapports multi-devises (en-tête répété) et la section des comptes bancaires (QR-IBAN dans le champ IBAN, IBAN étranger), et la FAQ « Mon QR Bill ne s'affiche pas correctement » (`:5494-5499`, « IBAN suisse valide », QR-IBAN « marqué comme tel » : c'est là que l'utilisateur cherchera les deux refus neufs). Chercher aussi `→`, `⚠`, `↳` dans le manuel : ils n'y décrivent pas le PDF. `.tex` FR seul : DE, IT, EN n'ont pas de source (`docs/manual/{de,en,it}/` ne contiennent que `README.md`, X4) ; aucun PDF commité.
7. [ ] Propagation : `grep -rnF '→' '↳' '⚠' crates/kesh-report/src` hors tests ; `grep -rn "IbanInvalide\|iban-invalid"` sur tout le dépôt (catalogues, repli, tests, manuels).
8. [ ] Gates et recette visuelle.

## Gates

Gate ciblé en cours de boucle : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(<binaire touché>)'` sur `kesh-report`, `kesh-qrbill` et `kesh-api` (`textes_coherents`, binaire de `invoice_pdf_service`). **Gate complet** au dernier commit de code, base remise à zéro ; l'E2E complet à la clôture (aucun écran n'est touché, mais le PDF de facture est visé par des specs). Aucun nom de logiciel ni d'entreprise tiers (G26).

## Recette visuelle

Ces PDF sont des contrôles visibles : captures de chaque état, hors dépôt (`kesh-gate-logs/71-3/captures/`), en rendant les pages en images (`pdftoppm`) — titre d'un rapport analytique avec un nom de 150 caractères, avant et après ; bilan multi-devises de deux pages (en-tête en haut de la page 2) ; ligne de période, sous-projets et bandeau de solde inhabituel ; journal avec un intitulé long ; les deux refus d'IBAN à l'écran de la facture (IBAN étranger, QR-IBAN au champ IBAN).

## Note de version

*PDF des rapports : titres tronqués proprement, en-tête de devise répété à chaque page, symboles lisibles ; le refus du PDF de facture distingue l'IBAN étranger et le QR-IBAN mal placé.*

## Dev Notes

- Aucune migration ni route ; pas de CHANGELOG dans la story ; aucun PDF de manuel commité.
- Dépendances : aucune avec 71-1, 71-2, 71-4. Voisine : #943 (police complète), hors story.
- `kesh-qrbill` n'est pas publiée : ses variantes d'erreur se changent sans préavis ; `kesh-api` en est le seul consommateur.

## Validation P1

Passe P1 (Sonnet 5.5, contexte de rédaction, complète, première passe), 2026-11-30. **Deux findings au-dessus de LOW (0 CRITICAL, 1 HIGH, 1 MEDIUM), un LOW ; tous remédiés dans cette fiche.**

| # | Sév. | Finding | Remédiation |
|---|---|---|---|
| V1 | HIGH | D2 changeait l'API sans le dire : `validate_iban` sert aussi le **parseur** des QR-factures reçues (`parser.rs:113`) ; `qr_decode.rs:278-281` range seulement `InvalidIban` et `InvalidQrIban` dans `DecodeError::InvalidIban` (code d'import `INVALID_IBAN`, `inbox_import.rs:925`), tout autre variante tombant en `InvalidSpcPayload` : un IBAN étranger scanné aurait changé de code. Lu au code (extrait cité en D2). | D2 réécrit : le bras de `first_spc` reçoit les variantes neuves ; AC8, test 6 (rouge sans la retouche), tâche 3 (grep de tous les consommateurs). |
| V2 | MEDIUM | Les clés neuves doivent entrer dans la table de la garde G9 (`textes_coherents.rs:1094`), et deux E2E Rust citent le refus d'IBAN (`invoice_pdf_e2e.rs` et un E2E de rapprochement : même grep). | Tâche 4 complétée. |
| V3 | LOW | `pdf_text` décode en Latin-1 : le test de l'en dash doit lire l'octet 0x96. | D1 complétée. |

**Axes exercés** : réalité de chaque symptôme au code (lignes relues) ; issue déjà corrigée (aucune) ; règle métier, migration, changement d'API caché (c'est ainsi qu'a été trouvé V1 : grep de tous les consommateurs de `QrBillError` et de `validate_iban`) ; inventaire clos des caractères hors WinAnsi par balayage de `pdf.rs` et de `invoice_pdf_service.rs` (quatre sites de PDF, les autres sont des messages d'API) ; exhaustivité du `match` de `map_qrbill_error` ; tests existants touchés (`kesh-qrbill`, `invoice_pdf_service`) ; manuel FR contre le code (PDF aplati, relevés en tâche 6) ; recette visuelle ; interdits (aucun nom tiers). **Axes non exercés** : manuels DE, IT, EN ; rendu réel des PDF (aucun build, par consigne) ; valeur de `JR_NAME_MAX_CHARS` et de la borne du titre (à fixer par mesure au développement : D5) ; `supplier_invoices.rs` et `inbox_import.rs` lus seulement par `grep`, d'où le renvoi de la tâche 3.

## Validation P2

Passe P2 (Opus 5.5, contexte frais, complète, modèle différent de la P1), 2026-11-30, sur `c05dc65ca`. **Deux findings au-dessus de LOW (0 CRITICAL, 1 HIGH, 1 MEDIUM), trois LOW ; non remédiés dans cette passe (consigne : section seule) : à remédier avant la P3.**

| # | Sév. | Finding | Remédiation proposée |
|---|---|---|---|
| W1 | HIGH | **D2 manque le cas principal de #1102.** `validate_iban` contrôle la longueur (`validation.rs:53-58`, `IBAN_LEN = 21`, `:20`) **avant** le pays (`:60-64`). Un IBAN étranger n'atteint le contrôle du pays que s'il compte 21 caractères (en pratique la Lettonie) : un `DE…` (22), un `FR…` (27), un `AT…` (20) rendent `InvalidIban("longueur …")`. Or la saisie admet tout IBAN étranger valide (`bank_accounts.rs:664`, `kesh_core::types::Iban::new`, longueur par pays ; manuel `user-manual.tex:2404`, « Un IBAN étranger valide est accepté »). Avec D2 tel qu'écrit, l'AC6 (« un IBAN `DE…` valable donne sa phrase ») reste rouge, et la variante `IbanPaysNonAdmis` ne se lève presque jamais. Même cause : le test `validation.rs:501-505` (`FR1420041010050500013M02606`, 27 caractères) **passe aujourd'hui par la longueur**, non par le pays ; « à faire suivre » n'est vrai qu'après réordonnancement. | D2 : déplacer le contrôle du pays **avant** celui de la longueur (après le contrôle ASCII et une longueur ≥ 2, pour ne pas trancher hors bornes) ; dire que le parseur (`parser.rs:113`) en hérite, sans changement de code d'import grâce au bras étendu de `qr_decode.rs:278` ; test de `kesh-qrbill` avec un `DE…` de 22 caractères **valable** (mod-97 juste) et un `CH…` de mauvaise longueur (garde `InvalidIban`) ; le test 6 de `qr_decode` avec un `FR…` de 27 caractères. |
| W2 | MEDIUM | **AC8 et D2 affirment un comportement du décodage qui n'existe pas.** « Le décodage d'une QR-facture reçue portant […] un QR-IBAN sans référence garde son code d'erreur d'import (`INVALID_IBAN`) » : faux au code. `parse_spc_payload` n'appelle jamais `validate` ; il lit l'IBAN par `validate_iban` seul (`parser.rs:113`), calcule `is_qr_iban` (`:114-117`) et accepte `NON` sans contrôle croisé (`:158`). Une QR-facture reçue à QR-IBAN sans référence est **acceptée** aujourd'hui ; `QrIbanSansReference` ne peut pas atteindre `first_spc`. Un test écrit d'après l'AC8 serait rouge pour une mauvaise raison, et pourrait pousser à ajouter un refus au parseur (règle métier changée). | AC8 : « le décodage d'un QR-IBAN sans référence reste accepté, sans changement » ; le bras de `first_spc` peut garder `QrIbanSansReference` par défense, déclarée comme telle ; le test 6 ne vise que l'IBAN étranger. |
| W3 | LOW | `validate_qr_iban` (`validation.rs:74-77`) convertit `InvalidIban` en `InvalidQrIban` mais laisse passer toute autre variante (`other => other`) : après D2, un QR-IBAN étranger dans la colonne `qr_iban` rendrait `IbanPaysNonAdmis`, dont la phrase désigne le champ **IBAN**. Inatteignable par la saisie (`QrIban::new`, `bank_accounts.rs:671`, exige CH/LI), atteignable par une donnée ancienne ou posée en SQL. | Ajouter `IbanPaysNonAdmis(_) => InvalidQrIban(…)` au bras, ou l'écrire en angle mort. |
| W4 | LOW | Tâche 4 : la table de `textes_coherents.rs:1094` se lit `(clé, 1, arguments)` (`("invoice-pdf-error-country-invalid", 1, PAYS)`), non « (clé, nombre d'arguments) ». La clé `…-iban-foreign` prend `PAYS`. | Corriger la phrase de la tâche. |
| W5 | LOW | Manuel : la FAQ « Mon QR Bill ne s'affiche pas correctement » (`user-manual.tex:5494-5499`, PDF aplati : même texte) parle d'« IBAN suisse valide » et de QR-IBAN « marqué comme tel » : c'est là que l'utilisateur cherchera les deux refus neufs ; la tâche 6 ne la nomme pas. | L'ajouter à la tâche 6. |

Prémisses de la P1 relues et **confirmées** : bras de `first_spc` (`qr_decode.rs:278-281`) ; `kesh-api` seul consommateur de `QrBillError` hors `kesh-qrbill` (`grep -rn "QrBillError" crates`), `payment_batches.rs:459-463` n'appelant `validate_iban`/`validate_qr_iban` que par `is_err()` (inchangé) ; `map_qrbill_error` exhaustif, sans `_ =>` (`invoice_pdf_service.rs:606-660`) ; QR-IBAN admis au champ IBAN par la saisie (`bank_accounts.rs:664`, `Iban::new` sans contrôle de l'IID), donc le second cas de #1102 est atteignable ; lignes de `pdf.rs` citées (`:417`, `:501`, `:515`, `:525`, `:720`, `:780`, `:925`, `:1104`, `:1451`, `:1732`, `:2126`, `:2153`, `:2269`, `:2308`, `:2389`, `:2553`) ; symboles hors WinAnsi : ces quatre sites seuls dans `crates/kesh-report/src` hors commentaires ; un seul `#[cfg(test)]` dans `pdf.rs` (`:2705`), borne sûre pour la garde D6 ; noms de champ de `validate` (`validation.rs:373-407`, `:473`) et exceptions de `refus_pdf` (`invoice_pdf_service.rs:1848-1851`) ; `pays_iso` (`:1036-1043`). Modules : `kesh-report`, `kesh-api`, `kesh-qrbill`, `kesh-i18n` — quatre.

**Axes exercés** : remédiation de la P1 (bras étendu de `qr_decode`, variantes neuves suivies dans `validate_iban`, `validate_qr_iban`, `validate`, le parseur et leurs tests ; garde D6 et sa borne) ; réalité de chaque issue et absence de migration, de route et de règle métier cachée (W2 en est le seul écart) ; tests et preuve du rouge (W1 : l'AC6 et le test `:501-505` ne prouvent pas ce qu'ils disent) ; recette visuelle (complète) ; modules (quatre) ; manuel FR, `.tex` et PDF aplati (`pdftotext … | tr '\n' ' ' | tr -s ' '`) : aucune phrase « pas valable » au PDF, FAQ `:5494-5499` (W5), `:1805`, `:2404-2421`. **Axes non exercés** : manuels DE, IT, EN ; rendu réel des PDF (aucun build, par consigne) ; mesure de `JR_NAME_MAX_CHARS` et de la borne du titre (D5, au développement) ; dessin de D4 dans `new_page` au-delà de la lecture (le redessin consomme une ligne, ce que `ensure_space_for_rows` tolère sur une page neuve) ; texte des issues autres que #1102.

## Validation P3

Passe P3 (Sonnet 5.5, contexte frais, complète, modèle différent de la P2), 2026-11-30, sur `25e0d4c9f`. **Aucun finding au-dessus de LOW (0 CRITICAL, 0 HIGH, 0 MEDIUM), quatre LOW ; non remédiés dans cette passe (consigne : section seule) : à corriger en un lot avant le développement.**

| # | Sév. | Finding | Remédiation proposée |
|---|---|---|---|
| X1 | LOW | D2 range `validation.rs:572` parmi les assertions « qui visent ces deux cas » : c'est le test `iban_with_multibyte_input_does_not_panic` (`ÀH93…`), qui échoue au contrôle ASCII (`:47`), **avant** le pays et la longueur ; il garde `InvalidIban`, comme `:515` (somme) et `parser.rs:354`. Seuls `:501-505` (`FR…`) et `:580` (QR-IBAN sans QRR) suivent les variantes. | Citer `:572` avec `:515` et `parser.rs:354` (assertions qui gardent). |
| X2 | LOW | Le pays se contrôle après « une longueur ≥ 2 » seulement : un IBAN de 21 caractères dont les deux premiers ne sont pas des lettres (`12…`) rendrait `IbanPaysNonAdmis("12")`, soit « IBAN étranger (« 12 ») », là où AC6 veut « pas valable » pour une forme invalide. Inatteignable par la saisie (`Iban::new` valide la forme), atteignable par SQL ou par un payload scanné. | D2 : n'appliquer le contrôle du pays que si les deux premiers caractères sont des lettres ASCII ; sinon `InvalidIban`. Un cas au test 6. |
| X3 | LOW | Le bras de `first_spc` (`qr_decode.rs:278-281`) place le texte de la variante dans `DecodeError::InvalidIban(m)`, dont le `Display` dit « IBAN créancier invalide: {m} » (`:92`) ; `IbanPaysNonAdmis` ne porte que le code (« DE »), qui donnerait « IBAN créancier invalide: DE ». | Écrire le bras en `format!("pays {m} non supporté (CH/LI uniquement)")` (le texte d\'avant, mot pour mot), et le dire au test 6. |
| X4 | LOW | Tâche 6 : « `.tex` FR et jumeaux DE, IT, EN » ; `docs/manual/{de,en,it}/` ne contiennent que `README.md` (aucun `.tex`). Seul le FR existe. | Écrire « FR seul : DE, IT, EN n'ont pas de source ». |

Remédiation de la P2 relue au code (`25e0d4c9f`), **confirmée** : `validation.rs:53` (longueur) précède bien `:60-61` (pays), d'où W1 ; `:501-505` est le `FR…` de 27 caractères ; `:440-442` lève bien le QR-IBAN sans QRR ; `parser.rs:113` appelle `validate_iban` seul, `is_qr_iban` aux `:114-117`, jamais `validate` (W2 exact) ; `validate_qr_iban` (`:74-77`) a bien `other => other` (W3) ; table G9 en `textes_coherents.rs:1094-1095` au format `(clé, 1, arguments)` ; `invoice_pdf_service.rs:609` exhaustif, `pays_iso` `:1036-1043` ; consommateurs de `QrBillError::InvalidIban` hors `kesh-qrbill` : `qr_decode.rs:278` et `invoice_pdf_service.rs:609`, `:2073` seuls (aucun site oublié par le déplacement du pays) ; `validate` (`:419-425`) calcule `is_qr_iban` sur 21 caractères quel que soit le pays : un IBAN étranger de 21 caractères (LV) ne peut le devenir, ses positions 5-8 étant des lettres. Manuel FR contre le code (`.tex` et PDF aplati) : FAQ `:5494-5499` (« IBAN suisse valide », QR-IBAN « marqué comme tel ») et « Un IBAN étranger valide est accepté » concordent avec la fiche ; aucune phrase du manuel ne cite le refus actuel.

**Axes exercés** : remédiation de la P2 (déplacement du pays, variantes neuves, bras de `first_spc`, `validate_qr_iban`, tests existants cités ligne par ligne) ; recherche de défauts neufs introduits par le réordonnancement (X2, X3) ; tous les sites de `QrBillError` et de `validate_iban` (grep) ; réalité des lignes nommées (`validation.rs:53`, `:60`, `:501-505`, `parser.rs:113`) ; AC6 et AC8 contre le code ; manuel FR, `.tex` et PDF aplati ; absence de migration, de route, de règle métier. **Axes non exercés** : manuels DE, IT, EN (sans source, X4) ; rendu réel des PDF et exécution (aucun build, par consigne) ; sites de `pdf.rs` (relus en P1 et P2, non rouverts : la remédiation P2 n\'y touche pas) ; mesure de `JR_NAME_MAX_CHARS` (D5, au développement).

## Change Log

- 2026-11-30 : validation P3 (Sonnet 5.5) : 0/0/0/4, aucun finding au-dessus de LOW ; les quatre LOW (X1 à X4) restent à corriger en un lot.
- 2026-11-30 : validation P2 (Opus) : remédiée (W1 à W5, 0/1/1/3 ; W1 : pays avant longueur, D2, AC6, test 6 ; W2 : AC8 selon le code, QR-IBAN sans référence à l'import hors story, issue à ouvrir ; W3 à W5 : `validate_qr_iban`, table G9, FAQ du manuel).
- 2026-11-30 : validation P1 (Sonnet 5.5) 0/1/1/1, remédiée (V1 à V3). Fiche créée (Sonnet 5.5). Sept issues retenues, aucune sortie. #1102 retenue avec une décision de conception (D2, variantes de `kesh-qrbill`) ; si le Project Lead préfère ne pas toucher `kesh-qrbill`, elle sort de la story.

## Dev Agent Record

*Développement le 2026-11-30 (Sonnet 5.5), `bmad-dev-story`. Dernier commit de code : `1dca33452` ; les commits suivants ne touchent que le manuel et la fiche.*

**Étape 0.** Branche à jour de `epic/71-corrections-0204` (`6b05e703b`, main v0.22.0). LOW X1 à X4 de la P3 corrigés par Edit (journal des mutations : `kesh-gate-logs/e71/71-3/mutations.md`). Prémisses relues au code : conformes.

**Preuve du rouge** (journaux dans `kesh-gate-logs/e71/71-3/`) : `rouge-report.log` (cinq tests de `kesh-report` rouges avant correctif), `rouge-qrbill.log` (trois rouges : `DE…` de 22 caractères, `FR…` de 27, QR-IBAN sans QRR), `rouge-qr-decode.log` (V1 : sans le bras de `first_spc`, l'IBAN étranger tombe en `InvalidSpcPayload`), `mutation-d7.log` (renommer `creditor.town` en `creditor.ville` dans `validation.rs` fait rougir le test D7, AC7).

**Choix et écarts.**
- `JR_NAME_MAX_CHARS = 27` (27 capitales `W`, 3,33 mm, tiennent avant le plus long débit) ; titre analytique : le nom seul est abrégé, par boucle sur `largeur_mm`.
- D4 : `PdfBuilder.en_tete_devises` ; `new_page` redessine l'en-tête ; mono-devise inchangé.
- **Écart à l'AC8** : les fixtures `tests/fixtures/mono_devise/**` (dix fichiers) sont réenregistrées, car la ligne de période change (`→` devient `–`, D1) ; le diff ne porte que sur cette ligne.
- **D7** : le test a trouvé que `unstructured_message` « trop long » retombe en `-other` ; inatteignable (`build_qrbill_inputs` tronque à 140), donc exception nommée, avec sa raison.
- Argument Fluent `pays` (et non `code`) pour `iban-foreign` ; constante `PAYS_IBAN` dans `textes_coherents.rs`.
- Manuel FR : refus d'IBAN, titre abrégé, en-tête répété, FAQ ; numéro « 0.22.1 » provisoire (à confirmer au tag). DE, IT, EN sans source.
- Recette visuelle : captures avant/après des PDF dans `kesh-gate-logs/e71/71-3/captures/` ; les deux refus d'IBAN ne sont pas capturés à l'écran, ils sont prouvés par deux E2E Rust (`invoice_pdf_e2e.rs`).
- Issue à ouvrir (W2) par l'orchestrateur : import d'une QR-facture à QR-IBAN sans référence accepté.

**Gates.** Ciblés sur la station : `kesh-report` (tous binaires), `kesh-qrbill`, `kesh-api` lib (881 verts), `textes_coherents`, `invoice_pdf_e2e`, `wise_reconciliation_e2e` : verts. Gate complet sur idefix : voir ci-dessous.

**Garde de l'arrondi (gate-ci).** `famille_1_precision_de_format` rougissait (`kesh-report/src/pdf.rs : 5 au lieu de 2`) : les trois précisions neuves (`{fin:.1}` ×2, `{:.1}`) sont des `f32` de géométrie en mm dans des messages de test, pas des montants ; ajoutées à la liste close (2 → 5, total 22 → 25) avec leur justification. Refs #1245.
- Le gate-ci a aussi révélé deux défauts de la story : un `needless_borrows_for_generic_args` clippy (pdf.rs:1838) et six fixtures `rapports-groupes/export-*-202{5,6}.pdf.txt` à réécrire (ligne de période, `→` devenu `–` par D1, comme les fixtures `mono_devise`) ; corrigés, une ligne par fichier.
