# Correctif : les factures, les avoirs et les rappels se rendent sur plusieurs pages (#1374)

Status: ready-for-dev

*Fiche rédigée le 2026-12-12 (`bmad-create-story`), branche `fix/1374-factures-plusieurs-pages`, partie de `origin/main`
(`0ebc8d919`, v0.26.1 et suites). Correctif hors epic, demande de changement **#1374** (`enhancement`, P2, milestone
« Plus tard » à la rédaction : son rattachement à une release revient à Guy, Q2). **Aucune migration.** **Aucune
rupture du contrat de l'API** : une limite se lève, deux codes d'erreur gardent leur nom et ne servent plus qu'au cas
extrême, et gagnent un `details` (ajout, `c`). Issue : [#1374](https://github.com/guycorbaz/kesh/issues/1374), liée à
[#1363](https://github.com/guycorbaz/kesh/issues/1363) (fiche `fix-1363-designation-pdf`, qui se reprendra **après**
celle-ci, § *Conséquences pour fix-1363*) et à [#1110](https://github.com/guycorbaz/kesh/issues/1110). Aucune donnée réelle
(client, montant, numéro) ne figure dans cette fiche, ni ne doit figurer dans ses tests ou ses captures.*

**Décision de Guy du 2026-12-12** : « les factures sur plusieurs pages doivent être possibles ». #1374 et #1363 se
planifient ensemble ; **#1374 se fait d'abord** ; #1363 se reprendra sur sa base : la désignation reviendra à la ligne,
et une ligne qui ne tient plus passera à la page suivante au lieu d'être refusée.

**Décisions antérieures reprises** : Guy, 2026-11-20 (commentaire de #1374 ; fiches 49-4a, D2, et 49-4b, § *Réponses
de Guy*) — les factures sur plusieurs pages couvrent aussi le **rappel**, dont le bloc (jusqu'à quatre lignes) fait
aujourd'hui refuser le rappel d'une facture pleine ; ce refus est une limite déclarée au manuel (R059), que cette
story lève. Demande d'origine (corps de #1374, Project Lead, 2026-11-19) : lignes continuées sur les pages suivantes,
section de paiement en bas de la **dernière page** ou sur une page à elle, « page n / N », **report du sous-total** en
bas de page et en tête de la suivante, même mécanique pour avoirs et rappels, factures déjà émises inchangées.

## Story

En tant que Guy, qui émet de vraies factures et les remet sur papier, je veux qu'une facture, un avoir ou un rappel
dont les lignes ne tiennent pas sur une page **continue sur les pages suivantes**, la section de paiement en bas de la
dernière, au lieu d'être refusé à la validation ou au rendu, pour ne plus avoir à couper une facture en deux ni à
raccourcir des commentaires ; une facture qui tient sur une page sort exactement comme aujourd'hui.

## Prémisses vérifiées au code (`origin/main` `0ebc8d919`)

### Le rendu : une seule page, construite d'un trait

- **La page est unique.** `PdfDocument::new` n'est appelé que deux fois : `crates/kesh-qrbill/src/pdf.rs:188`
  (`rendre_qr_facture`, facture, rappel et spécimen) et `:245` (`generate_credit_note_pdf_with_date`, avoir). **Aucun
  `add_page`** dans `crates/kesh-qrbill/src` (le seul du crate, `tests/rendu_avant_apres.rs:502`, fabrique un PDF de
  test). La facture dessine, sur l'unique calque :
  `draw_invoice_section(.., SEP_Y)` (`:218`), `draw_separator` (`:219`), `dessiner_section_de_paiement` (`:220`) ;
  l'avoir, `draw_invoice_section(.., CONTENT_FLOOR_NO_QR)` (`:272-279`, `CONTENT_FLOOR_NO_QR = 15.0`, `:294`).
- **`printpdf` 0.7.0** (`Cargo.lock:2983-2985`, `crates/kesh-qrbill/Cargo.toml:13`) : `PdfDocumentReference::add_page(x_mm,
  y_mm, layer_name)` existe (`printpdf-0.7.0/src/pdf_document.rs:268`) et rend `(PdfPageIndex, PdfLayerIndex)` ; les
  polices sont des **ressources partagées** du document (`pdf_document.rs:618`, « add fonts (shared resources) ») : les
  deux `add_builtin_font` de `:203-208` servent toutes les pages, aucune police neuve.
- **`draw_invoice_section`** (`pdf.rs:524-876`), seul dessinateur du haut de page (facture, avoir, rappel, spécimen),
  dans cet ordre : nom et adresse de l'émetteur (`:540-551`), bloc identité (`:564-607`), titre et métadonnées à droite
  (`:610-637`, titre « Rappel » si `inv.reminder`, `:614-618`), destinataire (`:640-654`), garde haute `HeaderOverflow`
  (`:681-683`), en-têtes de colonnes à `TABLEAU_Y = PAGE_H - 130` (`:658`, `:690-724`), filet (`:725-728`),
  récapitulatif lu par `recap_lines` (`:741`), plancher par `plancher_des_lignes` (`:751-752`), **boucle des lignes**
  (`:753-805`), filet et total (`:808-841`), bloc de rappel (`:847-862`), conditions de paiement **tassées** à
  `ty.max(content_floor + 5.0)` (`:864-873`).
- **La boucle des lignes** : un commentaire ou un titre parcourt `lignes_de_commentaire(&line.description)`
  (`:759`), garde `if ty < plancher_des_lignes` **avant chaque ligne de texte** (`:760-761`) ; une ligne chiffrée prend
  une ligne imprimée, désignation tronquée par `truncate_display(&line.description, 45)` (`:775-781`), garde `:772-773`.
  Les deux gardes rendent `QrBillError::TooManyLines(inv.lines.len())` — le nombre de lignes **de la pièce**, non des
  lignes imprimées. Pas `LIGNE_PAS = 5.0` mm (`:896`).
- **La géométrie partagée** (Story 49-4a, D1) : `TABLEAU_Y` (`:890`), `TABLEAU_EN_TETES_PAS = 5` (`:892`),
  `TABLEAU_FILET_PAS = 3` (`:894`), `LIGNE_PAS` (`:896`), `RESERVE_DU_TOTAL = 15` (`:898`) ; `ordonnee_premiere_ligne()`
  = 159 mm (`:902`) ; `plancher_des_lignes(content_floor, lignes_du_recap, rappel)` = `content_floor + 15 +` réserve du
  récapitulatif (`4.5 × n + 1` si `n > 0`) `+ reminder_block_height` (`:913-924`) ; `lignes_imprimees` (`:930-937` :
  **1** pour une ligne chiffrée, `lignes_de_commentaire(..).len()` sinon, zéro possible) ; `place_des_lignes(plancher)`
  simule la boucle (`:943-953`).
- **`controler_les_lignes(lignes, vat_lines, rounding) -> Result<(), LignesHorsPage>`** (`:982-995`), publique et pure :
  somme des `lignes_imprimees` contre la place au plancher d'une **facture** (`SEP_Y`), récapitulatif compté par
  `lignes_du_recap` (`:1001-1026`, pièce minimale), **sans** bloc de rappel. `LignesHorsPage { besoin, place }`
  (`:958-963`). Réexportée par `lib.rs:31` (`pub use pdf::{…}`).
- **Capacité d'aujourd'hui** (arithmétique de la 49-4a, relue) : **8** lignes imprimées sans récapitulatif, 6 avec deux
  lignes de récapitulatif, 5 avec trois ou quatre, 4 avec cinq ; un avoir, plancher 15 mm, en tient bien davantage
  (S4 de `rendu_avant_apres.rs` : douze lignes, une page).
- **L'erreur** : `QrBillError::TooManyLines(usize)` (`crates/kesh-qrbill/src/types.rs:446-450`, « trop de lignes (…)
  pour un PDF A4 mono-page »).
- **Les métriques** : Helvetica et Helvetica gras **intégrées** (`BuiltinFont`, `pdf.rs:203-208`), non embarquées ;
  largeurs par `largeur_mm(texte, taille, gras)` (`largeurs.rs`, table AFM) ; textes passés par `texte_imprime`
  (`texte.rs`) pour les noms et adresses. Le titre « Facture » est en 18 pt gras à `(120, 277)` (`pdf.rs:610-625`) ;
  rien n'est dessiné au-dessus de 277 mm.
- **Les libellés du PDF** viennent de `QrBillI18n` (`types.rs:237-279`), clés figées dans `I18N_KEYS` (`types.rs:282`)
  avec leur repli anglais `DEFAULT_EN` ; `build_i18n` (`kesh-api/src/routes/invoice_pdf_service.rs:635-642`) les
  formate **sans argument** (`bundle.format(&locale, key, None)`) : un libellé à nombre (« Page 2 / 3 ») se compose dans
  `kesh-qrbill`, non par Fluent.

### Le refus « trop de lignes » : où il naît

| Lieu | Ce qu'il compte | Quand |
|---|---|---|
| `pdf.rs:760-761`, `:772-773` (garde du dessin) → `QrBillError::TooManyLines(n)` → `map_qrbill_error` (`invoice_pdf_service.rs:687`) → `AppError::InvoiceTooManyLinesForPdf(n)` → `400 INVOICE_TOO_MANY_LINES_FOR_PDF` (`errors.rs:3427-3431`, phrase `message_trop_de_lignes_pdf`, `errors.rs:2789-2798`, clé `error-invoice-too-many-lines-for-pdf`, `fr-CH/messages.ftl:885`) | lignes **imprimées** contre le plancher ; rend le nombre de lignes de la pièce | **au rendu** : facture (premier téléchargement, `issued_invoice_pdf::get_or_freeze`, `issued_invoice_pdf.rs:95`), regel (`refreeze`, `:238`), envoi de la facture par courriel (par `get_or_freeze`), rappel unitaire (`invoice_email.rs:606`) et lot de rappels (`invoice_email.rs:1433`), avoir (`credit_notes.rs:390`) |
| `invoice_pdf_service.rs:305-307` (pré-filtre `depasse_le_prefiltre`, `:97-99`, `MAX_LINES_PER_PDF = 9`, `:80`) → `InvoiceTooManyLinesForPdf(lines.len())` | lignes **de la pièce** > 9 | **au rendu** d'une facture ou d'un rappel, avant toute géométrie ; pas pour un avoir (`credit_notes.rs:316-320`) |
| `invoice_pdf_service.rs:138-157` (`controler_la_capacite_du_pdf`) → `AppError::InvoiceLinesDoNotFitPdf { besoin, place }` → `400 INVOICE_LINES_DO_NOT_FIT_PDF` (`errors.rs:3432-3436`, `message_lignes_hors_page`, `errors.rs:2803-2812`, `fr-CH/messages.ftl:4674`) | contrôle géométrique **puis** pré-filtre | **à la validation** : `validate_invoice_handler` (`routes/invoices.rs:990`, appel `:1005`), avant numéro et écriture ; lit `round_to_5_centimes` (`:999-1004`) pour l'arrondi |
| `invoice_email.rs:1127-1129` (`classify_render_error`) | le refus de rendu, rendu au lot sous `INVOICE_NOT_PDF_READY` avec `details.message` | **lot de rappels** |

**Un avoir n'a aucun contrôle à l'émission** : sa capacité n'est refusée qu'au rendu. **L'écran n'a aucun contrôle
propre** : `grep -rn "INVOICE_LINES_DO_NOT_FIT_PDF\|INVOICE_TOO_MANY_LINES_FOR_PDF\|MAX_LINES_PER_PDF" frontend/src`
est vide ; le dialogue de validation affiche le message du serveur pour tout refus
(`frontend/src/routes/(app)/invoices/[id]/+page.svelte:632`, `validateError = err.message` ; fiche 49-4a). La saisie borne une facture à **200 lignes** (`routes/invoices.rs:62`, `MAX_LINES`) et une
description à **1000 caractères** (`:58`).

### Les PDF figés, le rappel, l'avoir, le spécimen

- **PDF figé** : `get_or_freeze` (`issued_invoice_pdf.rs:95`) sert le fichier figé tel quel dès que
  `pdf_storage_path` est posé (`is_frozen`, `:325-327` ; `:104`), relu avec son SHA-256 ; seul un PDF **rendu** passe
  par le code neuf : facture validée non encore figée, **regel** d'un fichier absent (`refreeze`, `:238`, rend par
  `render_document`), envoi par courriel (qui fige au premier rendu), rappel (jamais figé, `render_document` avec
  `PdfDocument::Reminder`), avoir (jamais figé). `pdf_frozen_at` (colonne, exportée en CSV,
  `exports/csv_tables.rs:607`) n'est pas touché.
- **Le rappel** : même `rendre_qr_facture`, même `draw_invoice_section`, avec `inv.reminder = Some(..)` : titre
  « Rappel », bloc de rappel sous le total, hauteur réservée dans le plancher (`reminder_block_height`, `pdf.rs:2256`).
  Aujourd'hui, une facture qui tient juste peut voir son rappel refusé (manuel R059 ; 49-4a, D2).
- **L'avoir** : `draw_invoice_section` sans section de paiement, plancher 15 mm ; titre et référence d'origine par les
  clés surchargées (`invoice-pdf-title` = « Avoir », `origin_reference`).
- **Le spécimen** de l'e-mail d'essai : `generate_specimen_qr_bill_pdf` (`pdf.rs:71`, appelé par
  `kesh-api/src/routes/email_test.rs:205`) passe par `rendre_qr_facture`, filigrane dessiné **avant** le contenu sur le
  seul calque (`:213-216`) ; ses lignes sont fixes et courtes (`email_test/specimen.rs`) : **toujours une page**.

### Les preuves d'identité existantes

- `crates/kesh-qrbill/tests/rendu_avant_apres.rs` compare l'**empreinte** de neuf pièces (S1-S9 : factures, avoir à
  douze lignes S4, rappel S5) à des références capturées en 0.19.0 (`tests/fixtures/avant-0.20.0/`) : condensat des
  opérations de contenu, polices, ressources, `MediaBox`, **nombre de pages**, textes (`empreinte.rs:20`, `:48-52`,
  `:174-189`). T1 `neuf_pieces_chiffrees_se_rendent_comme_en_0_19_0` (`:411`) compare toutes les pièces. **Toutes
  tiennent sur une page** : elles doivent passer **sans régénérer leurs références** ; ⛔ « Les scénarios ne changent
  pas après la capture » (`:26`) : les pièces de plusieurs pages vont dans un fichier de test neuf.
- `crates/kesh-api/tests/pdf_avant_apres_e2e.rs` (pièces HTTP a à d) : une page chacune, identiques.
- `empreinte::textes` (`empreinte.rs:83-100`) lit les `Tj` de **toutes les pages à la suite** (`operations`, `:65-76`,
  `get_pages().values()`) sans dire la page : un test de pagination a besoin d'un `textes_par_page` (ajout dans
  `empreinte.rs`, qui n'est pas dans `SOURCES_DU_RENDU`).

## Ce que dit la norme SIX

Référence du dépôt : `docs/six-references/ig-qr-bill-v2.4-en.pdf` (*Swiss Implementation Guidelines for the QR-bill*,
version 2.4 du 24.02.2026, valable dès le 14.11.2026).

- **§ 2.1 « QR-bill »** (p. 14) : la QR-facture est « an invoice with a payment part and receipt integrated on the
  form, **and** an invoice with a **separately enclosed** payment part and receipt ». **Une section de paiement sur
  une page à part est donc permise**, comme celle qui occupe le bas de la dernière page.
- **§ 2.2** (p. 14) : « The receipt must be on the left of the payment part, regardless of whether it is integrated in
  the invoice or **on a separate sheet of paper** » ; 210 × 105 mm à eux deux.
- **§ 3.1 « The basics »** (p. 17) : « It is mandatory that the payment part must be positioned **on the lower edge of
  the QR-bill** or, alternatively, that there is a perforation in place of the edge » ; « Only the defined headings and
  information or values may be imprinted » dans la section ; « **The reverse side may not be imprinted** ». La norme
  ne parle pas de « dernière page » : elle exige le bord inférieur de la feuille qui porte la section, et un verso
  blanc. Sur un PDF de plusieurs pages imprimé **recto verso**, le verso de la section porterait une autre page :
  **règle visible à écrire au manuel** (imprimer recto seul), Kesh ne peut pas l'imposer (angle mort assumé).
- **§ 3.3** (p. 18) : papier perforé pour une section **physique** ; sans effet sur le PDF.
- **§ 3.5.1** (p. 19) : le titre « Section paiement » (« Payment part », 11 pt gras) est **déjà** dessiné par
  `dessiner_section_de_paiement` ; **aucune mention supplémentaire** n'est demandée sur une page à part.
- **§ 3.7 « Notes about the QR-bill in PDF format »** (p. 27) : dans un PDF, le format A6 de la section et du récépissé
  « must be indicated by lines », chacune portant **les ciseaux** ou la mention « Separate before paying in » —
  **déjà** fait (`draw_separator`, Story 36-12a). **Perforation** : sans objet pour un PDF (§ 3.7 la remplace par les
  lignes et les ciseaux).

**Conséquence** : la section de paiement se dessine, **inchangée**, en bas de la page qui la porte : la dernière page
des lignes si la place y est, sinon une page à part, qui est alors la dernière. Le haut de cette page à part porte
l'en-tête court (ci-dessous) : hors de la section, la norme ne restreint rien.

## Décisions (conception)

1. **D1 — Une facture d'une page sort à l'identique.** Quand tout tient sur la page comme aujourd'hui (même plancher,
   même garde), le rendu suit **exactement** les mêmes opérations : une page, aucun `add_page`, **aucun numéro de
   page**, aucun report. `rendu_avant_apres.rs` (S1-S9) et `pdf_avant_apres_e2e.rs` (a-d) passent **sans régénérer**
   leurs références. *Motif : les PDF réimprimés (regel, rappel, avoir) des pièces d'une page ne bougent pas, et la
   preuve existe déjà.*
2. **D2 — Une ligne de la pièce est un bloc insécable de `lignes_imprimees(ligne)` rangées.** La pagination ne connaît
   que ce nombre (aujourd'hui 1 pour une ligne chiffrée, `lignes_de_commentaire(..).len()` pour un commentaire ou un
   titre) : **une ligne ne se coupe jamais entre deux pages** ; un bloc qui ne tient pas dans la place restante passe
   **entier** à la page suivante. Un bloc de zéro rangée (commentaire sans rien d'imprimable) ne prend aucune place.
   *Motif : fix-1363 n'aura qu'à changer `lignes_imprimees` d'une ligne chiffrée (désignation coupée) pour que la
   pagination la suive.*
3. **D3 — Un plan pur, puis le dessin.** Une fonction **pure** `paginer(..)` (nom au choix du développement) calcule,
   par **la même suite d'opérations `f32`** que le dessin (soustractions successives de `LIGNE_PAS`, comparaison
   `ty < plancher`), la répartition : pour chaque page, la plage des lignes de la pièce, la présence du report en tête
   et de « À reporter » au pied, du bloc de fin (filet, récapitulatif, total, bloc de rappel, conditions de paiement)
   et de la section de paiement ; donc **N**, nécessaire à « page n / N ». `controler_les_lignes` et le dessin lisent
   ce plan (une seule source). **Le dessin garde une garde** avant chaque rangée (`ty < plancher` de la page) qui rend
   `QrBillError::PdfGeneration` (500, panne interne : le plan a menti) : c'est un filet, non plus l'oracle. **L'oracle
   des tests est le PDF produit** (textes et ordonnées extraits par page, § *Tests*), non le plan comparé à lui-même
   (V1-3 de la 49-4a).
4. **D4 — Les planchers.** Page **intermédiaire** (suivie d'une page de lignes) : `CONTENT_FLOOR_NO_QR` (15 mm) **plus**
   la réserve de « À reporter » (`RESERVE_DU_REPORT`, une rangée et un filet : 7 mm, constante nommée). **Page qui
   porte le bloc de fin** : `plancher_des_lignes(content_floor, recap, rappel)` d'aujourd'hui, `content_floor` = `SEP_Y`
   si la section de paiement est sur la page, `CONTENT_FLOOR_NO_QR` sinon (avoir, ou section sur une page à part).
5. **D5 — L'algorithme.** Les blocs se posent dans l'ordre, page après page, au plancher **intermédiaire** ; un bloc qui
   ne tient pas passe à la page suivante. Sur la dernière page des lignes, *P* :
   - **(A)** toutes ses rangées sont au-dessus du plancher **avec** section de paiement (facture, rappel) ou du plancher
     de l'avoir : bloc de fin et section de paiement sur *P* — **c'est le cas d'une page aujourd'hui** (D1) ;
   - **(B)** facture ou rappel seulement : elles sont au-dessus du plancher **sans** section de paiement
     (`CONTENT_FLOOR_NO_QR`) : bloc de fin sur *P*, **section de paiement seule sur une page *P + 1***, sous l'en-tête
     court ;
   - **(C)** sinon : le bloc de fin et, pour une facture ou un rappel, la section de paiement vont sur une page *P + 1*,
     sous l'en-tête court, sans en-têtes de colonnes ni report (il n'y a plus de ligne). Le bloc de fin tient toujours
     sous l'en-tête court au-dessus de `SEP_Y` (cinq rangées de récapitulatif et le bloc de rappel au plus : moins de
     60 mm ; à vérifier par un test au pire cas).
   *Écartée* : reporter la dernière ligne de *P* avec le bloc de fin pour qu'il ne soit jamais seul — une boucle de
   recul dont la terminaison dépend de la hauteur du dernier bloc, pour un cas d'aspect.
6. **D6 — L'en-tête des pages suivantes : court, non entier.** Les pages 2 à N portent : le **nom de l'émetteur**
   (`texte_imprime`, 10 pt gras, à `(20, 277)`), le **titre** du document (même clé que la page 1 : « Facture »,
   « Rappel » ou « Avoir », 12 pt gras, à `(120, 277)`), **le numéro** (« N° facture : … », clé `invoice-pdf-number`,
   9 pt, à `(120, 272)`), **le nom du destinataire** (`texte_imprime`, 9 pt, à `(20, 272)`), puis les **en-têtes de
   colonnes** à `TABLEAU_Y_SUITE = PAGE_H - 40` (257 mm), filet, première rangée à 249 mm. *Motif* : l'en-tête entier
   occupe 130 mm, près de la moitié de la page ; répété, chaque page de suite n'imprimerait que les ~28 rangées de la
   page 1 au lieu de ~45, pour redire adresse, IDE, coordonnées, date et échéance déjà lues. L'en-tête court suffit à
   **identifier chaque feuille** si les pages se séparent (émetteur, pièce, numéro, destinataire, page n / N) ; c'est
   l'usage des factures suisses de plusieurs pages, et celui du PDF du grand livre (`kesh-report`, manuel
   `rapports-comptables.tex:389-391`). Le nom de l'émetteur et du destinataire n'est pas mesuré, comme en page 1
   (débordement à droite : angle mort existant, inventaire 6b de fix-1363). **Pas de garde `HeaderOverflow`** sur ces
   pages : leurs ordonnées sont fixes.
7. **D7 — « Page n / N »**, dès **deux** pages, sur **chaque** page, en haut à droite : 8 pt, ligne de base à
   `PAGE_H - 10` (287 mm), **alignée à droite** sur `PAGE_W - 20` par `largeur_mm` ; au-dessus du titre de la page 1
   (dont le haut des capitales est à ~281,6 mm) et hors de toute section de paiement. Libellé : clé neuve
   `invoice-pdf-page` (« Page », de-CH « Seite », it-CH « Pagina », en-CH « Page »), composée dans `kesh-qrbill` en
   « {libellé} {n} / {N} » (`QrBillI18n` est sans argument). **Une pièce d'une page n'en porte pas** (D1).
8. **D8 — Le report du sous-total** (demande de #1374 ; Q1). Au pied de chaque page **suivie d'une page de lignes** :
   « À reporter » (`col_unit`) et la somme des `line_total` des lignes chiffrées posées jusque-là (`col_tot`,
   `format_ch(.., 2)`, sans devise) ; en tête de la page suivante, première rangée sous le filet : « Report » et la même
   somme. Clés neuves `invoice-pdf-carried-forward` (« À reporter », de-CH « Übertrag », it-CH « Da riportare »,
   en-CH « Carried forward ») et `invoice-pdf-brought-forward` (« Report », de-CH « Übertrag », it-CH « Riporto »,
   en-CH « Brought forward ») ; vocabulaire de `kesh-report` (`pdf.rs:274-275`). La somme est celle de la colonne
   « Total » (montants des lignes, sans TVA ni arrondi) ; elle ne figure ni au QR ni en comptabilité. Pas de report
   vers une page qui ne porte que le bloc de fin (C) ou que la section de paiement (B).
9. **D9 — Le seul refus restant : une ligne plus haute qu'une page.** Un bloc qui ne tient pas sur une page de suite
   **vide** (de la première rangée sous le report jusqu'au plancher intermédiaire ; ~45 rangées, valeur exacte par
   simulation au Dev Agent Record) est refusé. **Atteignable aujourd'hui** par un commentaire fait de lignes vides
   (la description admet 1000 caractères, sauts de ligne compris ; une ligne vide intérieure consomme son pas,
   `pdf.rs:763-767`) ; inatteignable par une ligne chiffrée tant qu'elle prend une rangée. Cas extrême : il **se refuse**,
   il ne se coupe pas (règle « une ligne ne se coupe jamais »). Q3 propose l'autre voie à Guy.
10. **D10 — Le contrôle à la validation se réduit à D9.** `controler_les_lignes(lignes) -> Result<(), LigneHorsPage>`,
    `LigneHorsPage { ligne, besoin, place }` (`ligne` : rang 1 de la ligne dans la pièce, `besoin` : ses rangées,
    `place` : rangées d'une page de suite) ; **elle n'a plus besoin du récapitulatif ni de l'arrondi** (le bloc de fin
    trouve toujours une page, D5 (C)) : `lignes_du_recap` (`pdf.rs:1001`) disparaît, et `controler_la_capacite_du_pdf`
    ne lit plus `round_to_5_centimes` (`invoices.rs:999-1004` se simplifie). **Le pré-filtre `MAX_LINES_PER_PDF`
    disparaît** (`invoice_pdf_service.rs:78-99`, `:150-155`, `:305-307`) : il n'a plus d'objet. La garde du rendu rend
    le même refus, par le même plan : `QrBillError::TooManyLines(usize)` devient
    `QrBillError::LigneHorsPage { ligne, besoin, place }` (nom au choix ; le message `#[error]` ne dit plus
    « mono-page »).
11. **D11 — Les codes d'erreur restent, leur sens se réduit, un `details` s'ajoute.** `INVOICE_LINES_DO_NOT_FIT_PDF`
    (validation) et `INVOICE_TOO_MANY_LINES_FOR_PDF` (rendu) **gardent leur nom** et ne servent plus qu'à D9 ; tous
    deux portent `details { ligne, besoin, place }` (champs neufs, facultatifs pour un client). `AppError` :
    `InvoiceLinesDoNotFitPdf { ligne, besoin, place }` et `InvoiceTooManyLinesForPdf { ligne, besoin, place }`. Phrases
    neuves, fr-CH (quatre catalogues) :
    - `error-invoice-lines-do-not-fit-pdf` : *« La ligne { $ligne } de cette facture ne tient pas sur une page de son
      PDF : elle demande { $besoin } lignes imprimées, une page en offre { $place }. Raccourcissez-la, ou répartissez
      son texte sur plusieurs lignes. La facture reste un brouillon. »*
    - `error-invoice-too-many-lines-for-pdf` : *« La ligne { $ligne } de ce document ne tient pas sur une page de son
      PDF : elle demande { $besoin } lignes imprimées, une page en offre { $place }. Si la facture n'est plus
      modifiable, établissez un avoir, puis une nouvelle facture dont cette ligne est plus courte. »* — elle ne propose
      plus de modifier une facture validée : **#1110 est résolue de fait** (son remède « relever ou supprimer la limite
      si le moteur de PDF sait paginer ») ; Q4.
    *Écartée* : retirer les deux codes. Le cas D9 reste atteignable et un client doit pouvoir le reconnaître ; un code
    qui disparaît ne romprait rien, mais un code neuf pour le même refus serait un renommage sans gain.
12. **D12 — Rappel et avoir suivent le même rendu.** Une seule fonction de dessin paginée sert la facture, le rappel,
    l'avoir et le spécimen ; le rappel porte son bloc dans le bloc de fin (D5), **R059 disparaît** ; l'avoir n'a pas de
    section de paiement (cas (A) et (C) seulement). Le filigrane du spécimen reste sur la page 1 (toujours une page).
13. **D13 — Ni écriture, ni montant, ni QR ne changent.** La section de paiement est dessinée **par la même fonction**,
    aux mêmes coordonnées, sur la page qui la porte ; le contenu du code QR, les montants, totaux, TVA et arrondi ne
    bougent pas. Aucun `kesh-db`, `kesh-core`, aucune requête SQL, aucune migration.

## Critères d'acceptation

- **AC-1 (identité)** — S1 à S9 de `rendu_avant_apres.rs` passent **sans régénérer** leurs références (une page,
  aucune différence d'empreinte) ; les pièces a à d de `pdf_avant_apres_e2e.rs` aussi ; le spécimen
  (`tests/specimen.rs`) aussi. Une facture de huit lignes sans récapitulatif (S3) n'a ni « Page », ni « Report ».
- **AC-2 (trois pages)** — Une facture de N lignes chiffrées (N choisi pour trois pages ; ~80), aux désignations
  numérotées (« Prestation 001 »…), se rend en **3 pages** ; le texte extrait page par page donne **toutes les
  désignations, dans l'ordre, chacune une fois** ; « Page 1 / 3 », « Page 2 / 3 », « Page 3 / 3 » ; les montants de
  chaque ligne sont sur la page de sa désignation, à la même ordonnée.
- **AC-3 (bloc insécable)** — Un commentaire de k rangées qui ne tient pas au pied d'une page passe **entier** à la
  suivante : ses k lignes de texte sont sur la même page, consécutives.
- **AC-4 (section de paiement sur la dernière page)** — Les textes de la section de paiement (« Section paiement »,
  « Récépissé », montant, compte) et les ciseaux ne sont **que** sur la dernière page ; sur les autres pages, aucun
  texte sous `CONTENT_FLOOR_NO_QR` (15 mm), et aucune rangée de lignes sous le plancher intermédiaire (D4), le pied
  « À reporter » compris dans sa réserve ; sur la dernière page, aucun texte du tableau ni du bloc de fin sous `SEP_Y`.
- **AC-5 (section de paiement seule, cas B)** — Une facture dont la dernière page des lignes tient le bloc de fin
  **sans** la section de paiement : N + 1 pages, la dernière ne porte que l'en-tête court, « Page N+1 / N+1 » et la
  section de paiement, inchangée (mêmes textes, mêmes ordonnées qu'une facture d'une page au même montant).
- **AC-6 (bloc de fin seul, cas C)** — Une facture dont la dernière page des lignes ne tient pas même le bloc de fin :
  il passe, avec la section de paiement, sur une page neuve. Au pire cas (trois taux, arrondi, rappel avec règlement
  partiel et frais), le bloc de fin et la section tiennent sur cette page.
- **AC-7 (report)** — Au pied de chaque page suivie d'une page de lignes, « À reporter » et la somme des montants posés
  jusque-là ; en tête de la suivante, « Report » et la même somme ; la somme du dernier report plus les lignes de la
  dernière page égale le sous-total du récapitulatif (ou le total sans récapitulatif).
- **AC-8 (en-tête court)** — Les pages 2 à N portent le nom de l'émetteur, le titre, le numéro et le destinataire, et
  les en-têtes de colonnes (sauf une page sans ligne, B ou C) ; ni l'adresse, ni l'IDE, ni la date ne s'y répètent.
- **AC-9 (rappel)** — Le rappel d'une facture de deux pages se rend sur deux ou trois pages, titre « Rappel » sur
  chacune, bloc de rappel sous le total de la dernière page des lignes, QR au reste dû ; **le rappel d'une facture
  pleine n'est plus refusé** (test du rappel d'une facture qui remplit juste sa page : aujourd'hui refusé, désormais
  rendu).
- **AC-10 (avoir)** — Un avoir de 60 lignes se rend sur plusieurs pages, sans section de paiement, total sur la
  dernière.
- **AC-11 (validation)** — `POST /api/v1/invoices/{id}/validate` d'un brouillon de **neuf** lignes chiffrées (refusé
  aujourd'hui), puis de **150** lignes, **réussit** ; le PDF (`GET …/pdf`) rend `200` et se fige ; un commentaire de
  lignes vides plus haut qu'une page fait refuser la validation : `400 INVOICE_LINES_DO_NOT_FIT_PDF`, `details
  { ligne, besoin, place }` exacts, **sans numéro ni écriture**, le brouillon restant modifiable.
- **AC-12 (rendu d'une pièce validée par le dépôt)** — Une facture de dix lignes validée **par le dépôt** (aujourd'hui
  refusée au rendu par le pré-filtre : `invoice_frozen_pdf_e2e.rs:458`) se rend sur deux pages et se fige ; une pièce
  validée par le dépôt avec une ligne plus haute qu'une page rend `400 INVOICE_TOO_MANY_LINES_FOR_PDF` avec `details`,
  **ne fige rien** ; le lot de rappels porte sa phrase dans `details.message`.
- **AC-13 (accord du contrôle et du rendu)** — `controler_les_lignes(..)` rend `Ok` **si et seulement si**
  `generate_qr_bill_pdf_with_date` ne refuse pas pour `LigneHorsPage`, sur une famille engendrée (nombres de lignes,
  commentaires de 0 à 60 rangées, récapitulatif de 0 à 5 lignes) — successeur de `le_controle_et_le_rendu_s_accordent`
  (`pdf.rs:6238`).
- **AC-14 (PDF figés)** — Une facture figée en v0.26.1 est servie **à l'octet** (test existant de
  `invoice_frozen_pdf_e2e.rs`, inchangé).
- **AC-15 (manuel)** — Toutes les règles de la tâche « manuel » figurent dans `facturation.tex` ; R053, R054, R056,
  R059 et le § « Une facture tient sur une page » ne promettent plus la page unique.

## Tâches

- [ ] **Étape 0** : relire les prémisses à la tête de la branche ; calculer par simulation (même suite `f32`) la
      place de la page 1 intermédiaire, d'une page de suite, de la page de fin selon le récapitulatif ; les écrire
      au Dev Agent Record ; vérifier que la tête n'a pas reçu fix-1363 (sinon, lire § *Conséquences pour fix-1363*
      à l'envers : c'est cette fiche qui s'adapte).
- [ ] **Tests d'abord (rouges)** : `crates/kesh-qrbill/tests/rendu_plusieurs_pages.rs` (neuf, AC-2 à AC-10) avec
      `empreinte::textes_par_page` (ajout) ; tests HTTP (AC-11, AC-12) ; ils échouent sur l'ancien code.
- [ ] **`kesh-qrbill/src/pdf.rs`** : `paginer` (D3-D5, pure, testée seule) ; extraire de `draw_invoice_section`
      l'en-tête de la page 1, l'en-tête court (D6), le tableau d'une page, le bloc de fin, le pied et le report (D8),
      le numéro de page (D7) ; `rendre_qr_facture` et `generate_credit_note_pdf_with_date` créent les pages du plan
      (`add_page` pour 2..N seulement) et dessinent la section de paiement **sur la dernière** ; `controler_les_lignes`
      réduit à D9/D10 ; `lignes_du_recap` retiré ; doc-comments (module `:1-20`, `draw_invoice_section`
      `:495-523`, `:743-750`, `:965-981`) réécrits ; `LIGNE_PAS` et la géométrie restent la seule source.
- [ ] **`types.rs`** : `TooManyLines` remplacé (D10) ; trois clés à `I18N_KEYS` et `DEFAULT_EN` (`invoice-pdf-page`,
      `invoice-pdf-carried-forward`, `invoice-pdf-brought-forward`) ; `lib.rs` : réexport de `LigneHorsPage`.
- [ ] **`kesh-api`** : `invoice_pdf_service.rs` (pré-filtre et `MAX_LINES_PER_PDF` retirés, `map_qrbill_error`,
      `controler_la_capacite_du_pdf` simplifiée, doc du module `:12-15`) ; `routes/invoices.rs:976-1006` (doc et
      lecture de l'arrondi) ; `credit_notes.rs:316-320` (commentaire) ; `errors.rs` (variantes `:488-511`, phrases
      `:2785-2812`, réponses `:3427-3436` avec `details`, tests `:8826-8844`) ; `invoice_email.rs:1127-1129` et tests
      `:1950-2014`.
- [ ] **`kesh-i18n`** : quatre catalogues — trois libellés neufs (D7, D8), deux phrases réécrites (D11) ;
      `crates/kesh-api/tests/textes_coherents.rs:856-904` (arguments `ligne`, `besoin`, `place` des deux clés).
- [ ] **Tests existants qui changent** (refus par le nombre de lignes devenus rendus de plusieurs pages, ou
      rebâtis sur D9) : `pdf.rs` `reminder_block_is_reserved_in_the_capacity_guard` (`:3365`),
      `many_lines_plus_vat_recap_errors_instead_of_overprinting_qr` (`:3418`), `la_capacite_se_garde_par_ligne_de_texte`
      (`:6144`), `le_controle_et_le_rendu_s_accordent` (`:6238`), et tout test qui attend `TooManyLines` ;
      `kesh-api/tests/invoice_pdf_e2e.rs:355-367` et `:1060-1136` (commentaire de mille caractères : désormais deux
      pages) ; `invoice_validation_pdf_e2e.rs` (pièces (a) à (f), `:269-290`, `:415-427`, `:540-562`) ;
      `invoice_frozen_pdf_e2e.rs:458-468` ; `invoice_send_email_e2e.rs:245-252` et `:2660-2720` (la facture de dix
      lignes ne sert plus à provoquer un refus : la provoquer par D9, ou par un autre refus de rendu existant) ;
      `frontend/tests/e2e/invoice-validation-pdf.spec.ts` (neuf lignes refusées → validées, PDF de deux pages ; le
      refus par D9). **Aucun test ne se supprime sans que son intention soit reprise** (écrire laquelle au Dev Agent
      Record).
- [ ] **Greper le symptôme** sur tout le dépôt, code, tests, i18n des quatre locales, manuels (`.tex` et PDF aplatis),
      `docs/` et `website/`, et traiter chaque site : `mono-page`, `MAX_LINES_PER_PDF`, `depasse_le_prefiltre`,
      `TooManyLines`, `tient sur une page`, `une page A4`, `huit lignes`, `\b8 lignes\b`, `\b9 lignes\b`,
      `au-delà de 9`, `R059`, `#1374` (renvois « plusieurs pages : #1374 » devenus faux, ex. `pdf.rs:974`),
      `scindez la facture`, `deux factures`. Sites connus : `docs/api-external.md:682`, `:1787-1789` ;
      `docs/manual/guide-de-redaction.md:30`, `:37` (exemples de style qui énoncent la règle : à remplacer par un
      exemple vrai) ; `docs/manual/fr/chapitres/utilisateur/facturation.tex:214-232`, `:502` ;
      `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex:243` (paragraphe historique de la 0.20.0 : ne
      pas réécrire l'histoire ; ajouter celui de la release) ; `website/` et la brochure (`marketing-brochure.tex`,
      `datasheet.tex`, FR et EN) s'ils annoncent une page.
- [ ] **Manuel** (ci-dessous) ; **Notes de version** (ci-dessous) ; `CHANGELOG.md` n'est pas écrit dans la story.
- [ ] **Mutations** (ci-dessous). Gate ciblé en cours de boucle ; gate complet (`scripts/test-fast.sh`,
      `scripts/gate-ci.sh`, E2E complet) au dernier commit de code, base remise à zéro avant.
- [ ] **Recette visuelle** (ci-dessous), captures hors dépôt (`kesh-gate-logs/fix1374/`).

## Tests et mutations prévues

**Unitaires de `paginer`** (`pdf.rs`, module `tests`) : zéro ligne ; une ligne ; la capacité exacte de la page unique
(8 sans récapitulatif : (A), une page) et une ligne de plus ; capacité de la page 1 intermédiaire et d'une page de suite
(valeurs de l'étape 0), pile et plus un ; bloc qui tient pile au pied et bloc d'une rangée de trop (passe entier) ;
cas (A), (B), (C) chacun à sa frontière exacte (une rangée de part et d'autre) ; bloc de zéro rangée en fin de page
(aucune page vide créée) ; commentaire de la hauteur exacte d'une page de suite (accepté) et d'une rangée de plus
(refusé, D9) ; 200 lignes de commentaires de mille caractères (nombre de pages borné, aucune perte) ; avoir (pas de
(B)) ; rappel au pire bloc (AC-6). Le report : sommes cumulées exactes, négatives comprises (avoir).

**PDF** (`tests/rendu_plusieurs_pages.rs`, `empreinte::textes_par_page`, `nombre_de_pages`) : AC-2 (trois pages, ordre,
ni doublon ni perte : la suite des désignations extraites égale la suite des lignes), AC-3, AC-4 (ordonnées par page ;
ciseaux et « Section paiement » sur la seule dernière page), AC-5, AC-6, AC-7, AC-8, AC-9, AC-10 ; « Page n / N » à
droite, au-dessus de 281 mm. **Oracle** : les textes extraits du PDF, non le plan.

**Identité** : AC-1 par les tests existants, inchangés (aucun fichier de `tests/fixtures/avant-0.20.0/` ne bouge :
`git diff --stat` le montre).

**HTTP** (`kesh-api/tests/`) : AC-11, AC-12 ; le rappel d'une facture pleine (AC-9) ; l'avoir de plusieurs pages
(`GET /credit-notes/{id}/pdf`, `200`, pages comptées).

**Mutations à jouer** (chacune doit rougir ; restaurer puis **toucher le fichier**, cf. binaire périmé) :
M1 un bloc qui ne tient pas se coupe (ses rangées restantes passent à la page suivante) ; M2 le plan ignore le plancher
intermédiaire (rangées sous 22 mm) ; M3 la section de paiement dessinée sur la page 1 au lieu de la dernière ;
M4 « Page n / N » dessiné aussi pour une page (AC-1 rouge) ; M5 `add_page` toujours appelé une fois de plus (page
blanche) ; M6 (B) confondu avec (A) (bloc de fin et section se chevauchent) ; M7 (C) confondu avec (B) (bloc de fin
sous 15 mm) ; M8 report omis en tête de la page suivante ; M9 report qui somme aussi la TVA ; M10 `controler_les_lignes`
compte la somme des rangées au lieu du bloc le plus haut (AC-11, AC-13 rouges) ; M11 pré-filtre de neuf lignes remis
(AC-11 rouge) ; M12 la garde du dessin retirée et le plan faussé d'une rangée (texte sous le plancher : AC-4 rouge) ;
M13 `details` absent du refus (AC-11, AC-12 rouges) ; M14 l'en-tête court omet le numéro (AC-8 rouge).

## Tâche « manuel » (règles visibles à écrire)

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, sous-section `%%── 7 ──` « Une facture tient sur une page »
(`:213-232`) **réécrite** en « Une facture sur plusieurs pages » (concept, mise en œuvre, règles) :

- les lignes passent à la page suivante quand la page est pleine ; **une ligne ne se coupe jamais** entre deux pages :
  un commentaire qui ne tient plus au pied passe entier à la suivante ;
- les pages suivantes répètent un **en-tête court** (émetteur, titre, numéro, destinataire) et les en-têtes de
  colonnes ; « **Page n / N** » en haut à droite dès deux pages ; **une facture d'une page n'en porte pas** et sort
  comme avant ;
- « **À reporter** » au pied d'une page, « **Report** » en tête de la suivante : la somme de la colonne *Total* des
  lignes déjà imprimées, sans TVA ;
- le **récapitulatif de TVA, l'arrondi, le total** (et le bloc d'un rappel) sont sur la dernière page des lignes ;
- la **section de paiement** est en bas de la dernière page ; si la place y manque, elle occupe seule une **page de
  plus**, la dernière ;
- **imprimer recto seul** : la norme veut le verso de la section de paiement blanc (SIX § 3.1) ;
- **le seul refus** : une ligne plus haute qu'une page entière (un commentaire très long, fait surtout de lignes
  vides) ; Kesh la refuse **à la validation**, en nommant la ligne, ses lignes imprimées et celles d'une page ; la
  facture reste un brouillon ;
- un **rappel** et un **avoir** suivent la même règle ; **R059 disparaît** (le rappel d'une facture pleine n'est plus
  refusé) ; R053, R054, R056, R057, R058 se réécrivent selon les règles ci-dessus (prendre les numéros `% R…` libres au
  moment du développement : `grep -rhoE "% R[0-9]+" docs/manual/fr`) ;
- **une facture déjà figée garde son PDF** ; un regel, un rappel ou un avoir rendus après la mise à jour suivent la
  règle neuve (une pièce d'une page ne change pas).

`facturation.tex:502` (§ *Le PDF et sa QR-facture*) : « une page A4 avec une section de paiement détachable » devient
« un PDF A4, la section de paiement détachable en bas de la dernière page ». La légende de capture voisine (`:507`) se
relit.

`docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex` : un paragraphe de la release qui porte la story
(ce qui change : factures, avoirs et rappels sur plusieurs pages ; une pièce d'une page sort au même dessin ; aucune
migration), à côté de celui de la 0.20.0 (`:243`), qui reste tel quel (historique).

**Retrait** : greps de la tâche « symptôme », `.tex` et PDF aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`),
`user-manual.pdf`, `admin-manual.pdf`, brochure et fiche technique. DE/IT/EN ne décrivent pas la règle (traductions à
venir). Les PDF des manuels ne se commitent pas dans `fix/…`.

## Notes de version

- **Added** — Les factures, les avoirs et les rappels s'impriment **sur plusieurs pages** : les lignes continuent sur
  les pages suivantes, sous un en-tête court, avec « Page n / N » et le report du sous-total ; le total et le
  récapitulatif de TVA sont sur la dernière page, la section de paiement en bas de la dernière page, ou seule sur une
  page de plus si la place manque. Une facture qui tient sur une page sort comme avant ; les PDF déjà archivés ne
  changent pas. ([#1374](https://github.com/guycorbaz/kesh/issues/1374))
- **Changed** — La validation ne refuse plus une facture parce que ses lignes dépassent une page, et le PDF d'une
  facture de plus de neuf lignes n'est plus refusé ; le rappel d'une facture qui remplit sa page n'est plus refusé.
  Seule une ligne plus haute qu'une page entière (un commentaire très long) reste refusée ; les codes
  `INVOICE_LINES_DO_NOT_FIT_PDF` et `INVOICE_TOO_MANY_LINES_FOR_PDF` ne servent plus qu'à ce cas et portent désormais
  `details { ligne, besoin, place }`. Aucune migration. (refs [#1110](https://github.com/guycorbaz/kesh/issues/1110))

## Effet sur l'API et sur l'écran

- **Ce qui disparaît** : le refus de validation pour trop de lignes (`invoice_pdf_service.rs:145-155`), le pré-filtre
  de neuf lignes au rendu (`:305-307`), le refus de rendu pour lignes sous le plancher (`pdf.rs:760-761`, `:772-773`)
  — remplacés par le seul refus D9.
- **Codes** : `INVOICE_LINES_DO_NOT_FIT_PDF` et `INVOICE_TOO_MANY_LINES_FOR_PDF` **restent**, sens réduit, `details`
  ajouté : **un ajout** (CLAUDE.md § *Versions de l'API* : « Un ajout (route, champ facultatif, code d'erreur neuf) ne
  change rien pour le client : `c` »). Aucun code ne disparaît ; un client qui traitait ces refus reçoit moins de
  refus, jamais un refus qu'il ne connaît pas. **Pas de ⚠️.** Le `message` est localisé et ne se lit pas par machine
  (déjà écrit dans `docs/api-external.md:1787`).
- **`docs/api-external.md`** : le paragraphe `:682` (*Valider une facture — des lignes qui ne tiennent pas sur la page
  du PDF*) se réécrit (plusieurs pages ; seul refus D9 ; `details`) ; les lignes `:1787` (« les refus que la route
  unitaire nomme `INVOICE_TOO_MANY_LINES_FOR_PDF` »), `:1788` (« toujours au-delà de 9 lignes », « sa page A4 »),
  `:1789` (« huit lignes imprimées au plus ») se réécrivent ; une note *depuis la vX.Y.Z* (numéro de la release, jamais
  l'epic).
- **Capacité** : la notion « huit lignes » disparaît de l'API et du manuel ; la seule borne est `MAX_LINES = 200` lignes
  par facture (inchangée) et une ligne pas plus haute qu'une page.
- **Écran** : **aucun changement de `frontend/src`** : il n'a ni compteur ni contrôle propre ; il affiche le message du
  serveur. Seuls les E2E qui attendent le refus de neuf lignes changent (`invoice-validation-pdf.spec.ts`).
- **Catalogues i18n** : trois libellés neufs du PDF, deux phrases réécrites, quatre locales ; la garde
  `textes_coherents.rs` suit.

## Recette visuelle

Captures **du PDF** (`pdftoppm -r 100` ou `mutool draw -r 100`), sur une **base de démonstration** et des textes
inventés (jamais de donnée réelle), hors dépôt (`kesh-gate-logs/fix1374/`), jointes au Dev Agent Record et au prompt de
la revue de code : facture d'**une** page (avant / après identiques) ; de **deux** et de **trois** pages (chaque page) ;
**section de paiement seule** en dernière page (cas B) ; bloc de fin seul avec la section (cas C) ; **rappel** d'une
facture de deux pages ; **avoir** de plusieurs pages ; et le message de refus D9 dans le dialogue de validation.

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- **Impression recto verso** : le verso de la section de paiement porterait une autre page ; écrit au manuel (imprimer
  recto seul), non imposé.
- **Une ligne plus haute qu'une page** est refusée, non coupée (D9) ; atteignable seulement par un commentaire fait de
  lignes vides, ou, après fix-1363, par une désignation de même forme.
- **Le bloc de fin seul sur sa page (C)** : aspect, non défaut ; pas de recul de la dernière ligne.
- **L'en-tête court ne mesure pas** les noms de l'émetteur et du destinataire (comme la page 1) : un nom très long
  déborde à droite, rien ne se perd.
- **Le report** n'est pas un montant comptable : la somme de la colonne *Total*, sans TVA ni arrondi.
- **Le spécimen** reste d'une page ; son filigrane n'est posé que sur la page 1.
- **Les PDF figés** d'une facture refusée au rendu avant la mise à jour n'existent pas (rien n'était figé) : une telle
  facture se rendra désormais, sur plusieurs pages.

## Taille et règle de splitting

**Modules de production touchés** : `kesh-qrbill` (pdf.rs, types.rs, lib.rs, empreinte.rs), `kesh-api` (routes et
erreurs), `kesh-i18n` (catalogues) — **trois**, sous le seuil de cinq ; docs et un E2E en plus. **Pas de découpage
préventif** ; aucune validation n'a encore tourné, donc aucun recyclage constaté. Charge estimée : **deux jours et demi
à trois jours** (le cœur est la refonte de `draw_invoice_section` en plan et pages ; les tests HTTP existants à rebâtir
sont nombreux). **Découpage de repli**, à proposer à l'orchestrateur et au Project Lead **seulement si** la validation
recycle : (a) story zéro `kesh-qrbill` seule — `paginer`, dessin paginé, tests PDF, `controler_les_lignes` réduite —,
le pré-filtre de neuf lignes de `kesh-api` gardé, donc invisible pour l'utilisateur ; (b) `kesh-api`, i18n, manuel,
API : retrait du pré-filtre et des refus, messages, tests HTTP et E2E. Le rappel et l'avoir ne se séparent pas : même
fonction de dessin.

## Conséquences pour fix-1363

La fiche `fix-1363-designation-pdf.md` (validée une fois, P1 remédiée, branche `fix/1363-designation-pdf`) a été écrite
pour une **page unique**. Une fois cette story dans `main`, fix-1363 reprend `main` et se révise ainsi :

- **D6** (« pas de saut de page », garde avant chaque ligne de texte, refus) : **retirée**. Une ligne chiffrée devient un
  bloc de `max(1, lignes_de_designation(..).len())` rangées (D2 ci-dessus) ; un bloc qui ne tient pas au pied passe
  **entier** à la page suivante. Les montants restent sur la première rangée du bloc (sa D5, inchangée).
- **D7** : `lignes_imprimees` d'une ligne chiffrée change comme prévu, mais `controler_les_lignes` ne compte plus une
  **somme** contre une place : il refuse le seul bloc plus haut qu'une page (D9, D10 ci-dessus). Une désignation de
  1000 caractères de texte ordinaire (~14 rangées à 87 mm) **tient** ; seule une désignation faite de sauts de ligne
  peut atteindre le refus.
- **D8** (« la borne en lignes est la page », refus d'une désignation de 1000 caractères) : **retirée** ; la borne est
  une page **par ligne**.
- **D10 et D11** (phrases neuves des deux refus, nommant la désignation longue et l'avoir) : **remplacées** par les
  phrases de D11 ci-dessus, qui nomment déjà la ligne et l'avoir ; fix-1363 n'y ajoute, au plus, que « une désignation
  longue s'imprime sur plusieurs lignes » si elle le juge utile. Le `details { besoin, place }` qu'elle prévoyait existe
  déjà (avec `ligne`).
- **AC-5** (plancher) : se lit **par page** (plancher intermédiaire, plancher de la page de fin) ; « aucun texte dans la
  zone de paiement » reste.
- **AC-6** : le refus à la validation ne vaut plus que pour une désignation plus haute qu'une page ; le cas de test
  devient une désignation faite de sauts de ligne, ou se retire.
- **AC-6b, AC-10, AC-11, AC-12** (refus au rendu d'une facture validée non figée, au regel, à l'envoi et au rappel,
  quand la désignation coupée ne tient plus) : **retirés** ; ils deviennent « la pièce se rend sur une page de plus »
  (un test suffit, au rendu d'une facture validée par le dépôt). Le chemin de l'utilisateur qu'ils décrivent
  (dévalider, ou avoir et nouvelle facture) **sort du manuel**.
- **Le ⚠️ des notes de version et de son § *Changement de contrat*** : **retiré** — la validation et le rendu ne refusent
  plus ce qu'ils tronquaient (hors le cas extrême, déjà couvert par les codes et `details` de cette story) ; restent
  **Fixed** (désignation entière) et la normalisation du texte (sa D9), qui change un rendu, non un contrat.
- **Angles morts** (« une facture validée non figée qui ne tient plus coupée est refusée ») et **fait établi** (aucune
  désignation de plus de 45 caractères en production) : sans objet.
- **Tâche « manuel »** : les règles « il n'y a pas de saut de page », « refusée à la validation faute de place »,
  « chemins qui refusent » se retirent ; R056 devient « une ligne chiffrée occupe autant de lignes imprimées que sa
  désignation en demande » dans la sous-section réécrite ici.
- **Inchangés** : AC-1 à AC-4, AC-7, AC-8, AC-9, AC-13 (relu), S7 et son test dédié (AC-2 de fix-1363 : S7 reste d'une
  page), la largeur de 87 mm, la reprise de la 49-4b, #1400 laissée à la 49-4b.
- **Conflits de fusion attendus** : `pdf.rs` (boucle des lignes), `errors.rs`, les quatre catalogues, `facturation.tex`,
  `sprint-status.yaml` (clés voisines du même bloc : garder les deux) ; le second arrivé (fix-1363) résout.

## Questions au Project Lead

Aucune ne bloque le développement ; chaque défaut ci-dessous est le choix de la fiche.

- **Q1 — Le report du sous-total** (« À reporter » / « Report ») : demandé dans #1374 et retenu (D8). Le garder, ou le
  retirer pour un rendu plus sobre (le numéro de page et le total final suffisent) ? Retiré, la story perd une
  rangée réservée par page, deux libellés et deux mutations.
- **Q2 — La release** : #1374 est au milestone « Plus tard ». Rattacher #1374 à la **v0.27.0** (échéance 2026-12-18), où
  est déjà #1363, qui la suit ?
- **Q3 — La ligne plus haute qu'une page** : la refuser (D9, choix de la fiche), ou, pour ce seul cas, laisser un
  **commentaire** se couper entre deux pages (aucun refus ne resterait pour un commentaire) ?
- **Q4 — #1110** (la phrase du refus propose de modifier une facture validée) : la phrase est réécrite ici et le refus
  ne vaut plus qu'au cas extrême ; fermer #1110 à la fusion, preuve à l'appui ?

## Dev Notes

- **Ordre du dessin à préserver pour une page** (D1) : filigrane (spécimen), en-tête de la page 1, tableau, bloc de fin,
  séparateur, section de paiement — dans cet ordre, sur le calque de la page 1 ; pour N ≥ 2, le séparateur et la
  section de paiement se dessinent sur le calque de la **dernière** page (`doc.get_page(idx).get_layer(idx)` de
  `add_page`).
- **Une seule géométrie** : `TABLEAU_Y_SUITE`, `RESERVE_DU_REPORT`, l'ordonnée du numéro de page et celles de l'en-tête
  court rejoignent les constantes de `pdf.rs:878-898` ; `paginer` et le dessin les lisent toutes deux.
- **`f32`** : toutes les grandeurs restent des multiples de 0,5 mm (exactes) ; garder la simulation par soustractions
  successives, comme `place_des_lignes`.
- **Tests de `kesh-api`** : `#[sqlx::test(migrations = "../kesh-db/test-schema")]` ; aucun nouveau test n'emprunte le
  chemin des migrations.
- **Revue** (Review Iteration Rule) : le prompt de chaque passe nomme le manuel (`docs/manual/`, PDF compris, aplati
  avant de greper), exige la liste des axes exercés et non exercés, et inscrit parmi ses axes : l'identité d'une page
  (AC-1), les cas (A), (B), (C) à leurs frontières, la norme SIX (§ 2.1, 3.1, 3.7), le contrat de l'API (D11), les
  trois documents (facture, rappel, avoir).
- **Gate** : base remise à zéro avant le gate complet ; E2E complet au dernier commit de code ; montage de
  `docs/testing.md` § *Prérequis Playwright local*.

### References

- `crates/kesh-qrbill/src/pdf.rs` (lignes citées ci-dessus) ; `crates/kesh-qrbill/src/types.rs:237-282`, `:446-450` ;
  `crates/kesh-qrbill/src/empreinte.rs` ; `crates/kesh-qrbill/tests/rendu_avant_apres.rs`.
- `crates/kesh-api/src/routes/invoice_pdf_service.rs`, `routes/invoices.rs:976-1006`, `routes/credit_notes.rs:306-390`,
  `routes/issued_invoice_pdf.rs:95-327`, `routes/invoice_email.rs:1116-1145`, `errors.rs`.
- `docs/six-references/ig-qr-bill-v2.4-en.pdf`, § 2.1, 2.2, 3.1, 3.3, 3.5.1, 3.7.
- Fiches `49-4a-capacite-pdf-avant-validation.md` (D1, D2), `49-4b-designation-longue-retour-ligne.md` (§ *Réponses de
  Guy du 2026-11-20*), `fix-1363-designation-pdf.md` (branche `fix/1363-designation-pdf`) et son rapport de
  validation P1 (`kesh-gate-logs/fix1363/validation-P1.md`).
- Issues #1374 (corps et commentaire du 2026-11-20), #1363, #1364 (fermée), #1110.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-12 : fiche rédigée (`bmad-create-story`, Opus 5.5), `ready-for-dev`. Analyse du code à `0ebc8d919`, de la norme
  SIX (IG v2.4) et des fiches 49-4a, 49-4b et fix-1363. Validation adversariale à lancer (Review Iteration Rule :
  première passe complète, jamais ciblée ni Haiku). Questions Q1 à Q4 au Project Lead, non bloquantes.
