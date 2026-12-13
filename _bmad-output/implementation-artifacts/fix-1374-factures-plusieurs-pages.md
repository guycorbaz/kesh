# Correctif : les factures, les avoirs et les rappels se rendent sur plusieurs pages (#1374)

Status: review

*Fiche rédigée le 2026-12-12 (`bmad-create-story`), branche `fix/1374-factures-plusieurs-pages`, partie de `origin/main`
(`0ebc8d919`, v0.26.1 et suites). Correctif hors epic, demande de changement **#1374** (`enhancement`, P2, milestone
« Plus tard » à la rédaction : son rattachement à une release reste à trancher par Guy, au point de mardi, hors de cette
fiche). **Aucune migration.** **Aucune rupture du contrat de l'API** : une limite se lève, deux codes d'erreur gardent
leur nom et ne servent plus qu'au cas extrême, et gagnent un `details` (ajout, `c`). Issue : [#1374](https://github.com/guycorbaz/kesh/issues/1374), liée à
[#1363](https://github.com/guycorbaz/kesh/issues/1363) (fiche `fix-1363-designation-pdf`, qui se reprendra **après**
celle-ci, § *Conséquences pour fix-1363*) et à [#1110](https://github.com/guycorbaz/kesh/issues/1110). Aucune donnée réelle
(client, montant, numéro) ne figure dans cette fiche, ni ne doit figurer dans ses tests ou ses captures.*

**Décision de Guy du 2026-12-12** : « les factures sur plusieurs pages doivent être possibles ». #1374 et #1363 se
planifient ensemble ; **#1374 se fait d'abord** ; #1363 se reprendra sur sa base : la désignation reviendra à la ligne,
et une ligne qui ne tient plus passera à la page suivante au lieu d'être refusée.

**Décision de Guy du 2026-12-12 (Epic 72)** : le **relevé de compte** de l'Epic 72 (comptes clients) **réutilisera
cette pagination**. Elle se conçoit donc pour être réutilisée : `paginer` ne reçoit que des **hauteurs** (D3) et ne
contient **rien de propre à la facture** ; un test le montre (§ *Tests*, pagination de blocs génériques). Pas de module
générique : seulement la signature.

**Cette PR est une fonctionnalité** (#1374 est un `enhancement`) : elle n'entre pas dans la fusion autonome de
l'orchestrateur ; **sa fusion attend l'accord de Guy**.

**Décisions antérieures reprises** : Guy, 2026-11-20 (commentaire de #1374 ; fiches 49-4a, D2, et 49-4b, § *Réponses
de Guy*) — les factures sur plusieurs pages couvrent aussi le **rappel**, dont le bloc (jusqu'à quatre lignes) fait
aujourd'hui refuser le rappel d'une facture pleine ; ce refus est une limite déclarée au manuel
(`facturation.tex`, la puce « Limite : le rappel d'une facture qui remplit juste sa page peut être refusé faute de
place »), que cette story lève. Demande d'origine (corps de #1374, Project Lead, 2026-11-19) : lignes continuées sur les pages suivantes,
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
propre de capacité** : le dialogue de validation affiche le message du serveur pour tout refus
(`frontend/src/routes/(app)/invoices/[id]/+page.svelte:632`, `validateError = err.message` ; fiche 49-4a). **Mais
`frontend/src` nomme le code du rendu** (le grep `INVOICE_LINES_DO_NOT_FIT_PDF\|INVOICE_TOO_MANY_LINES_FOR_PDF\|MAX_LINES_PER_PDF`
n'y est **pas** vide, validation P1 M1) : `frontend/src/lib/shared/utils/pdf-error.ts:36`
(`SERVER_RESOLVED_CODES`, dont le doc-comment `:29-35` cite `{ $count }`) et `pdf-error.test.ts:27` (gabarit « La
facture contient 12 lignes. »). Le **comportement** tient (le message reste résolu par le serveur) ;
le **commentaire** et le **gabarit** deviennent faux et se corrigent (le message du rendu n'a plus aucun argument ; ce
module ne traite que les refus de téléchargement, jamais le message de validation) : **un
module de plus, `frontend/src/lib/shared`**, sans logique neuve. La saisie borne une facture à **200 lignes** (`routes/invoices.rs:62`, `MAX_LINES`) et une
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
  Aujourd'hui, une facture qui tient juste peut voir son rappel refusé (manuel, `facturation.tex:231`, puce « Limite : le rappel d'une facture qui remplit juste sa page… » ; 49-4a, D2).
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
  pas après la capture » (`:26`) : les pièces de plusieurs pages vont dans un fichier de test neuf. **Mais S1 à S9 sont
  « faites de lignes chiffrées »** (`:1-2`, Story 49-1b) : aucune ne fige un commentaire, un titre, une facture à la
  capacité exacte avec récapitulatif, un rappel à la limite ni des conditions de paiement (`payment_terms`, tassées à
  `content_floor + 5`, `pdf.rs:870`) ; or c'est là que la refonte de `draw_invoice_section` en morceaux peut déplacer
  une opération sans qu'un test le voie. Les références neuves de l'étape 0 comblent ce trou (D1, AC-1b).
  `sources.sha256` n'est qu'écrit à la capture (`:395-398`), jamais comparé : changer `pdf.rs` ne rougit pas T1.
- `crates/kesh-api/tests/pdf_avant_apres_e2e.rs` (pièces HTTP a à d) : une page chacune, identiques.
- `empreinte::textes` (`empreinte.rs:83-100`) lit les `Tj` de **toutes les pages à la suite** (`operations`, `:65-76`,
  `get_pages().values()`) sans dire la page : un test de pagination a besoin d'un `textes_par_page` (ajout dans
  `empreinte.rs`, qui n'est pas dans `SOURCES_DU_RENDU`). **`empreinte.rs` est gelé** (« ⛔ Le comparateur est gelé »,
  `:25-26`) : `textes_par_page` est un **ajout pur** (une fonction neuve), **sans toucher** aux fonctions existantes ni
  à leur sortie.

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
   leurs références. *Motif : les PDF réimprimés (regel, rappel, avoir) des pièces d'une page ne bougent pas.* **La
   preuve existante ne suffit pas** (§ *Les preuves d'identité*) : des **références neuves** se capturent à l'**étape
   0, avant tout changement de code**, dans un fichier de test neuf (`rendu_avant_apres.rs` est gelé), et l'identité
   d'une page se prouve **contre elles** (AC-1b).
2. **D2 — Une ligne de la pièce est un bloc insécable de `lignes_imprimees(ligne)` rangées.** La pagination ne connaît
   que ce nombre (aujourd'hui 1 pour une ligne chiffrée, `lignes_de_commentaire(..).len()` pour un commentaire ou un
   titre) : **une ligne ne se coupe jamais entre deux pages** ; un bloc qui ne tient pas dans la place restante passe
   **entier** à la page suivante. Un bloc de zéro rangée (commentaire sans rien d'imprimable) ne prend aucune place.
   *Motif : fix-1363 n'aura qu'à changer `lignes_imprimees` d'une ligne chiffrée (désignation coupée) pour que la
   pagination la suive.*
3. **D3 — Un plan pur, puis le dessin ; `paginer` ne connaît que des hauteurs** (décision de Guy du 2026-12-12 : le
   relevé de compte de l'Epic 72 réutilisera cette pagination). Une fonction **pure** `paginer(..)` (nom au choix du
   développement) **ne reçoit que des hauteurs et des ordonnées** ; **elle n'en lit aucune dans une constante**
   (`TABLEAU_Y`, `TABLEAU_Y_SUITE`, `RESERVE_DU_REPORT`, `SEP_Y`, `CONTENT_FLOOR_NO_QR`, `LIGNE_PAS` restent à
   l'appelant, qui les lui passe) : un relevé de compte a un autre en-tête, donc d'autres ordonnées, et une fonction
   qui lirait une constante de la facture serait propre à la facture sans que le test le voie (validation P2, M2).
   **Toutes les entrées** :
   - la suite des **rangées** de chaque bloc (`Vec<usize>`, une entrée par bloc insécable, zéro permis) ;
   - le **pas** d'une rangée (`LIGNE_PAS`, 5 mm) ;
   - **l'ordonnée de la première rangée** de chaque type de page : page 1 (**159** mm pour la facture, fixée par un
     en-tête de 130 mm) et page de suite (**244** mm, sous l'en-tête court de 40 mm et la rangée « Report », posée
     à 249) ;
   - **la hauteur de la rangée « Report »** de tête de page de suite (5 mm) ;
   - **les planchers** : page intermédiaire (D4), et, pour la page de fin, **`content_floor` seul** (105 avec
     section de paiement, 15 sans), **sans le bloc de fin** : `paginer` y **ajoute elle-même** la hauteur du bloc de fin
     (ci-dessous), de sorte que le bloc ne se compte jamais deux fois ; l'appelant ne passe donc pas
     `plancher_des_lignes(content_floor, …)` ;
   - **la hauteur de la réserve du pied** (« À reporter », 12 mm, D4) ;
   - **les deux hauteurs du bloc de fin** : **sans** les conditions de paiement (elle décide du cas (A), où D1 impose
     le dessin d'aujourd'hui) et **avec** les conditions de paiement (elle décide de (B) et de (C), D5). **Elles sont
     la sortie d'une seule fonction**, `hauteurs_du_bloc_de_fin(&InvoicePdfData)` (récapitulatif, total, bloc de
     rappel, conditions de paiement), calculée depuis les données de la pièce et non de constantes choisies à
     l'appel ; un test unitaire la couvre avec et sans conditions de paiement, avec un récapitulatif d'une et de
     plusieurs lignes (demande de l'agent de Beat, retenue par l'orchestrateur le 2026-12-12 : la story 85-6 y
     ajoutera ses mentions) ;
   - la **présence** de la **section de paiement** (sa hauteur n'est **pas** une entrée distincte : elle vaut
     `SEP_Y` et est déjà dans le `content_floor` de fin avec section ; une seule source fait foi) ;
   - **l'ordonnée de départ du bloc de fin** sur une page neuve (249 mm, cas (C), D5).

   Elle ne lit **ni `InvoiceLinePdf`, ni TVA, ni rappel, ni avoir, ni numéro** : **rien de propre à la facture**. Le
   calcul des hauteurs (`lignes_imprimees`, `reminder_block_height`, réserve du
   récapitulatif) reste **à l'appelant**, qui traduit une pièce en hauteurs. Elle calcule, par **la même suite
   d'opérations `f32`** que le dessin (soustractions successives de `LIGNE_PAS`, comparaison `ty < plancher`), la
   répartition : pour chaque page, la plage des **blocs**, la présence du report en tête et de « À reporter » au pied,
   du bloc de fin et de la section de paiement ; donc **N**, nécessaire à « page n / N ». `controler_les_lignes` et le
   dessin lisent ce plan (une seule source). *Le test qui le montre* : une pagination de **blocs génériques** (des
   hauteurs et des ordonnées seules, sans facture) qui rend le plan attendu, avec des valeurs **différentes** de
   celles de la facture (par exemple 200 et 150 pour les ordonnées de première rangée, un pas de 4) : si `paginer` lisait
   une constante de la facture, le plan sortirait faux et le test rougirait ; c'est ce qui prouve que l'Epic 72 peut
   l'appeler avec l'en-tête d'un relevé (§ *Tests*, mutation M19). **Le dessin garde une garde** avant chaque rangée (`ty < plancher` de la page) qui rend
   `QrBillError::PdfGeneration` (500, panne interne : le plan a menti) : c'est un filet, non plus l'oracle. **L'oracle
   des tests est le PDF produit** (textes et ordonnées extraits par page, § *Tests*), non le plan comparé à lui-même
   (V1-3 de la 49-4a).
4. **D4 — Les planchers.** Page **intermédiaire** (suivie d'une page de lignes) : `CONTENT_FLOOR_NO_QR` (15 mm) **plus**
   la réserve de « À reporter » (`RESERVE_DU_REPORT`, **12 mm**, constante nommée). **Calcul, par la même suite
   d'opérations que le dessin du total (`pdf.rs:810-812`)** : la garde `ty < plancher` porte sur la ligne de base de la
   rangée à poser ; après une rangée posée en `y`, le curseur vaut `y − 5` (`LIGNE_PAS`) ; le filet prend `− 2`
   (`y − 7`), le texte « À reporter » `− 5` (**ligne de base à `y − 12`**). Pour qu'aucun texte ne passe sous 15 mm
   (AC-4) : `y − 12 ≥ 15`, soit `y ≥ 27` : **plancher intermédiaire = 15 + 12 = 27 mm**. Contrôle aux bornes **sur la grille réelle** : les
   rangées tombent sur `y ≡ 4 (mod 5)` (159, 154 … ; 244, 239 …), donc la **dernière rangée admise est à 29**, non à 27
   (`pdf.rs:808-841` : filet à 22, « À reporter » à **17**), avec **2 mm de marge** sur le plancher de 15 mm ; une rangée
   à 24 est refusée (24 < 27). Une rangée « pile à 27 » **ne se construit pas** avec des rangées de 5 mm : le test de
   frontière de 27 mm se fait sur `paginer` seule, avec un plancher de 29,0 puis de 29,5 (une rangée de part et d'autre),
   non sur un PDF. (La réserve de 7 mm d'une première lecture oubliait le pas de la dernière rangée : une rangée à 24 mm
   aurait fait tomber le texte à 12 mm.) Capacité : page 1, rangées de 159 à 27 : `⌊(159 − 27) / 5⌋ + 1 =` **27**
   rangées ; page de suite, la rangée « Report » à 249 puis les lignes de 244 à 27 : `⌊(244 − 27) / 5⌋ + 1 =` **44**
   rangées de lignes (« ~44 », non « ~45 » : valeurs exactes par simulation à l'étape 0). **Un test le vérifie** :
   sur toute pièce paginée, aucun texte sous 15 mm hors section de paiement, et la ligne de base de « À reporter » ≥ 15
   (AC-4). **Page qui
   porte le bloc de fin** : `plancher_des_lignes(content_floor, recap, rappel)` d'aujourd'hui, `content_floor` = `SEP_Y`
   si la section de paiement est sur la page, `CONTENT_FLOOR_NO_QR` sinon (avoir, ou section sur une page à part).
   **Ce plancher est celui que `paginer` calcule** : elle reçoit `content_floor` et la hauteur du bloc de fin (D3) et
   les additionne une seule fois ; l'appelant ne lui passe jamais le résultat de `plancher_des_lignes`.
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
     60 mm ; à vérifier par un test au pire cas). **Garde du bloc de fin** : cette borne repose sur l'ensemble des taux
     actifs (`verify_vat_rates_against_db`, `invoices.rs:805`), non sur le code ; le dessin du bloc de fin garde donc
     une garde `QrBillError::PdfGeneration` (comme celle des rangées, D3) si sa hauteur dépasse la place de la page
     qui le porte.
   **Les conditions de paiement** (`payment_terms`, tassées à `ty.max(content_floor + 5.0)`, `pdf.rs:870`) **entrent
   dans la hauteur du bloc de fin** pour (B) et (C) : leur ligne est réservée, non tassée sur les rangées. En (A), **sur
   toute page de fin, la première comme une page P ≥ 2**, le dessin est celui d'aujourd'hui (une seule règle, pas de
   variante par rang de page) : D1 oblige à garder, **y compris** le chevauchement préexistant des conditions et du
   bloc de rappel d'une facture pleine, que la facture tienne sur une page ou que (A) tombe sur une page P ≥ 2 ; défaut
   **préexistant**, écrit tel quel, hors de cette story ; à tracer en issue (contrôle de doublon d'abord,
   `--state all`) par l'orchestrateur. **Ordonnées** : le bloc de fin démarre **immédiatement sous la dernière rangée**
   de la page P en (A) et (B), comme le total d'aujourd'hui ; en (C) il démarre à **249 mm** (le curseur de la rangée
   « Report », absente de cette page) sous l'en-tête court, sans en-têtes de colonnes. **« À reporter »** se dessine
   **immédiatement sous la dernière rangée posée** de la page, comme le total, à la suite d'opérations de D4 (filet à
   `y − 7`, texte à `y − 12`).
   **Le report d'une page sans ligne chiffrée** : « À reporter » s'imprime au pied de **toute** page suivie d'une page
   de lignes, **même à 0,00** (page 1 portant seulement un bloc de commentaire déplacé, ou premier bloc trop haut pour
   elle) : pas de cas particulier à coder, sans perte.
   *Écartée* : reporter la dernière ligne de *P* avec le bloc de fin pour qu'il ne soit jamais seul — une boucle de
   recul dont la terminaison dépend de la hauteur du dernier bloc, pour un cas d'aspect. **Le cas (B) d'une facture de
   9 à 25 lignes environ sans récapitulatif de TVA, de 7 à 24 lignes avec un récapitulatif de deux lignes, de 5 à 22
   avec cinq lignes et l'arrondi (la plus fréquente après la mise à jour) est tranché** (décision de Guy du 2026-12-12, Q5) :
   **variante (a)**, la section de paiement seule en page 2, le corps de la facture restant sur la page 1 ; la
   variante (b) est écartée (§ *Décisions de Guy du 2026-12-12*).
6. **D6 — L'en-tête des pages suivantes : court, non entier.** Les pages 2 à N portent : le **nom de l'émetteur**
   (`texte_imprime`, 10 pt gras, à `(20, 277)`), le **titre** du document (même clé que la page 1 : « Facture »,
   « Rappel » ou « Avoir », 12 pt gras, à `(120, 277)`), **le numéro** (« N° facture : … », clé `invoice-pdf-number`,
   9 pt, à `(120, 272)`), **le nom du destinataire** (`texte_imprime`, 9 pt, à `(20, 272)`), puis les **en-têtes de
   colonnes** à `TABLEAU_Y_SUITE = PAGE_H - 40` (257 mm), filet, première rangée (« Report ») à 249 mm, lignes dès 244 mm. *Motif* :
   l'en-tête entier occupe 130 mm, près de la moitié de la page ; répété, chaque page de suite n'imprimerait que les
   ~27 rangées de la page 1 au lieu de ~44 (D4), pour redire adresse, IDE, coordonnées, date et échéance déjà lues. L'en-tête court suffit à
   **identifier chaque feuille** si les pages se séparent (émetteur, pièce, numéro, destinataire, page n / N) ; c'est
   l'usage des factures suisses de plusieurs pages, et celui du PDF du grand livre (`kesh-report`, manuel
   `rapports-comptables.tex:389-391`). Le nom de l'émetteur et du destinataire n'est pas mesuré, comme en page 1
   (débordement à droite : angle mort existant, inventaire 6b de fix-1363). **Un nom d'émetteur très long peut
   recouvrir le titre** (nom à x = 20 en 10 pt, titre à x = 120, même ordonnée 277) : préexistant à la page 1, **écrit
   tel quel, sans coder**. **Pas de garde `HeaderOverflow`** sur ces
   pages : leurs ordonnées sont fixes.
7. **D7 — « Page n / N »**, dès **deux** pages, sur **chaque** page, en haut à droite : 8 pt, ligne de base à
   `PAGE_H - 10` (287 mm), **alignée à droite** sur `PAGE_W - 20` par `largeur_mm` ; au-dessus du titre de la page 1
   (dont le haut des capitales est à ~281,6 mm) et hors de toute section de paiement. Libellé : clé neuve
   `invoice-pdf-page` (« Page », de-CH « Seite », it-CH « Pagina », en-CH « Page »), composée dans `kesh-qrbill` en
   « {libellé} {n} / {N} » (`QrBillI18n` est sans argument). **Une pièce d'une page n'en porte pas** (D1).
8. **D8 — Le report du sous-total.** **Décision de l'orchestrateur (ex-Q1)** : le report « À reporter » / « Report »
   est **gardé**. *Motif* : #1374 le demande (Project Lead, 2026-11-19), et le grand livre de Kesh fait déjà ainsi
   (`rapports-comptables.tex:389-391`) ; le retirer ne simplifierait que d'une rangée et de deux libellés. Au pied de chaque page **suivie d'une page de lignes** :
   « À reporter » (`col_unit`, **immédiatement sous la dernière rangée posée**, D4 et D5) et la somme des `line_total` des lignes chiffrées posées jusque-là (`col_tot`,
   `format_ch(.., 2)`, sans devise) ; en tête de la page suivante, première rangée sous le filet : « Report » (libellé en `col_unit`, **comme « À reporter »**) et la même
   somme (en `col_tot`, **présente même à 0,00**, D5). Clés neuves `invoice-pdf-carried-forward` (« À reporter », de-CH « Übertrag », it-CH « Da riportare »,
   en-CH « Carried forward ») et `invoice-pdf-brought-forward` (« Report », de-CH « Übertrag », it-CH « Riporto »,
   en-CH « Brought forward ») ; vocabulaire de `kesh-report` (`pdf.rs:274-275`). La somme est celle de la colonne
   « Total » (montants des lignes, sans TVA ni arrondi) ; elle ne figure ni au QR ni en comptabilité. **Arrondi** :
   `line_total` est en `DECIMAL(19,4)` ; le report **additionne les valeurs exactes** et n'arrondit qu'à
   l'affichage (`format_ch(.., 2)`, **le même arrondi que le sous-total du récapitulatif**) : l'égalité de l'AC-7 vaut
   sur les valeurs exactes, et les chiffres imprimés se comparent après le même `format_ch` de la somme exacte, non
   par addition de chiffres imprimés. Pas de report
   vers une page qui ne porte que le bloc de fin (C) ou que la section de paiement (B).
9. **D9 — Le seul refus restant : une ligne plus haute qu'une page.** Un bloc qui ne tient pas sur une page de suite
   **vide** (de la première rangée sous le report jusqu'au plancher intermédiaire de 27 mm ; ~44 rangées, valeur exacte par
   simulation au Dev Agent Record) est refusé. **Atteignable aujourd'hui** par un commentaire fait de lignes vides
   (la description admet 1000 caractères, sauts de ligne compris ; une ligne vide intérieure consomme son pas,
   `pdf.rs:763-767`) ; inatteignable par une ligne chiffrée tant qu'elle prend une rangée. Cas extrême : il **se refuse**,
   il ne se coupe pas (règle « une ligne ne se coupe jamais »). **Décision de l'orchestrateur (ex-Q3)** : le refus est
   gardé, **écrit au manuel**. *Motif* : le cas n'est atteignable qu'en accumulant des sauts de ligne ; le refus a lieu
   à la validation, sur un brouillon ; la règle « une ligne ne se coupe jamais » reste unique pour les commentaires et
   les désignations, alors que couper un commentaire créerait un second chemin pour un cas rare (décision de Guy du
   2026-12-04 : les cas rares s'écrivent, ils ne se codent pas).
10. **D10 — Le contrôle à la validation se réduit à D9.** `controler_les_lignes(lignes) -> Result<(), LigneHorsPage>`,
    `LigneHorsPage { ligne, besoin, place }` (`ligne` : rang 1 de la ligne dans la pièce, `besoin` : ses rangées,
    `place` : rangées d'une page de suite ; **si plusieurs lignes sont trop hautes, elle rend la première**, en précisant son
    rang dans `ligne` ; champs Rust, noms au choix du développement : seuls comptent les noms de
    l'API, D11) ; **elle n'a plus besoin du récapitulatif ni de l'arrondi** (le bloc de fin
    trouve toujours une page, D5 (C)) : `lignes_du_recap` (`pdf.rs:1001`) disparaît, et `controler_la_capacite_du_pdf`
    ne lit plus `round_to_5_centimes` (`invoices.rs:999-1004` se simplifie). **Le pré-filtre `MAX_LINES_PER_PDF`
    disparaît** (`invoice_pdf_service.rs:78-99`, `:150-155`, `:305-307`) : il n'a plus d'objet. La garde du rendu rend
    le même refus, par le même plan : `QrBillError::TooManyLines(usize)` devient
    `QrBillError::LigneHorsPage { ligne, besoin, place }` (nom au choix ; le message `#[error]` ne dit plus
    « mono-page »).
11. **D11 — Les codes d'erreur restent, leur sens se réduit, un `details` s'ajoute.** `INVOICE_LINES_DO_NOT_FIT_PDF`
    (validation) et `INVOICE_TOO_MANY_LINES_FOR_PDF` (rendu) **gardent leur nom** et ne servent plus qu'à D9 ; tous
    deux portent `details { line, rowsNeeded, rowsAvailable }` : **clés en anglais, en camelCase**, comme le reste des
    `details` de l'API (`errors.rs:1900`, `{ "line", "expected", "provided" }` ; `accountId`, `invoiceDate`…,
    `docs/api-external.md:1786`) ; un champ public mal nommé ne se renomme plus sans ⚠️ et `b`. `line` : rang de la
    ligne dans la pièce (1 = la première) ; `rowsNeeded` : ses rangées ; `rowsAvailable` : rangées d'une page de suite.
    Champs neufs, facultatifs pour un client. **Le lot de rappels** (`refus_pdf_au_lot`, `invoice_email.rs:1137-1145`)
    **garde `details = { message }` seul** (contrat inchangé, `message` seul champ) : il n'y ajoute ni `line`, ni
    `rowsNeeded`, ni `rowsAvailable` ; `docs/api-external.md:1787` le dit. `AppError` : `InvoiceLinesDoNotFitPdf { ligne, extrait, besoin, place }`
    (validation) et `InvoiceTooManyLinesForPdf { ligne, besoin, place }` (rendu) (champs Rust ; seules les clés de
    `details` sont publiques). Phrases neuves, fr-CH (quatre catalogues) ; **leurs arguments Fluent** ne font pas partie
    du contrat. **Variante simple, décidée par Guy le 2026-12-12 (elle clôt le premier recyclage de la validation P2,
    M1)** : le message se précise **à la validation seulement**, où les lignes du brouillon sont connues ; au rendu,
    une phrase neutre.
    - **À la validation** — `error-invoice-lines-do-not-fit-pdf`, arguments `$ligne`, `$extrait`, `$besoin`, `$place` :
      *« La ligne { $ligne } de cette facture (« { $extrait } ») ne tient pas sur une page de son PDF : elle demande
      { $besoin } lignes imprimées, une page en offre { $place }. Raccourcissez-la, ou répartissez son texte sur
      plusieurs lignes de commentaire. La facture reste un brouillon. »* **`$extrait`** : le début du texte de la ligne
      (30 `char` au plus ; **première ligne non vide** du texte, rognée, `\r\n` et séparateurs Unicode traités comme
      un saut de ligne, comme le fait le PDF : `lignes_de_commentaire` et `texte_de_commentaire`, `pdf.rs:1406-1459`), car l'éditeur de facture **ne numérote pas** ses lignes (aucun
      `index + 1` dans `frontend/src/lib/features/invoices` ni `routes/(app)/invoices`). Il est **calculé par l'appelant
      de la validation** (`controler_la_capacite_du_pdf`, qui lit les lignes du brouillon) à partir du rang `ligne` que
      rend `controler_les_lignes` : ni `LigneHorsPage` ni `QrBillError` ne portent de texte.
    - **Au rendu** (regel, envoi, rappel, avoir, pièce validée avant la version) —
      `error-invoice-too-many-lines-for-pdf`, **sans argument Fluent** : *« Une ligne de ce document est trop longue
      pour tenir sur une page ; le PDF ne peut pas être produit. »* Ni sélecteur facture ou avoir, ni extrait, ni remède
      (la clé sert aussi à `GET /credit-notes/{id}/pdf`, `credit_notes.rs:390`). `map_qrbill_error` garde sa signature
      (il ne reçoit que l'erreur) ; `details { line, rowsNeeded, rowsAvailable }` reste porté par la réponse.
    - La phrase du rendu ne propose plus de modifier une facture validée : **#1110 est résolue de fait** (son remède
      « relever ou supprimer la limite si le moteur de PDF sait paginer ») ; **décision de l'orchestrateur (ex-Q4)** :
      #1110 se ferme à la fusion, preuve à l'appui (la phrase neuve, son test, le refus réduit à D9), par le **corps de
      la PR** (jamais un commit) ; le Change Log déclare que la story résout une seconde issue.
    *Écartée* : retirer les deux codes. Le cas D9 reste atteignable et un client doit pouvoir le reconnaître ; un code
    qui disparaît ne romprait rien, mais un code neuf pour le même refus serait un renommage sans gain.
12. **D12 — Rappel et avoir suivent le même rendu.** Une seule fonction de dessin paginée sert la facture, le rappel,
    l'avoir et le spécimen ; le rappel porte son bloc dans le bloc de fin (D5), **la limite du rappel d'une facture pleine disparaît** ; l'avoir n'a pas de
    section de paiement (cas (A) et (C) seulement). Le filigrane du spécimen reste sur la page 1 (toujours une page).
13. **D13 — Ni écriture, ni montant, ni QR ne changent.** La section de paiement est dessinée **par la même fonction**,
    aux mêmes coordonnées, sur la page qui la porte ; le contenu du code QR, les montants, totaux, TVA et arrondi ne
    bougent pas. Aucun `kesh-db`, `kesh-core`, aucune requête SQL, aucune migration.

## Critères d'acceptation

- **AC-1 (identité)** — S1 à S9 de `rendu_avant_apres.rs` passent **sans régénérer** leurs références (une page,
  aucune différence d'empreinte) ; les pièces a à d de `pdf_avant_apres_e2e.rs` aussi ; le spécimen
  (`tests/specimen.rs`) aussi. Une facture de huit lignes sans récapitulatif (S3) n'a ni « Page », ni « Report ».
- **AC-1b (identité, références neuves)** — Les références capturées à l'**étape 0, avant tout changement de code**,
  dans un fichier de test neuf (`crates/kesh-qrbill/tests/` et un dossier de fixtures neuf sous `tests/fixtures/`, noms au
  choix du développement ; ni `rendu_avant_apres.rs` ni `tests/fixtures/avant-0.20.0/` ne se touchent) passent **sans
  régénération** après le développement : un **commentaire** de plusieurs rangées ; un **titre** ; une facture **pleine
  à la capacité exacte avec deux lignes de récapitulatif** ; un **rappel à la limite** (celui qui tient aujourd'hui) ;
  une facture avec **conditions de paiement** ; **et, pour que « une pièce d'une page sort à l'identique » vaille aussi
  pour les pièces réimprimées sans figement** : un **avoir** avec commentaire, titre et lignes vides intérieures
  (chemin `content_floor = 15`, sans section) ; un **rappel de quatre lignes de bloc** (frais et règlement partiel) à la
  capacité exacte ; un **récapitulatif de cinq lignes avec arrondi** à la capacité exacte ; un **commentaire** dont la
  dernière rangée tombe pile au plancher ; et le **cas préexistant des conditions de paiement avec rappel** (le
  chevauchement que D1 fige : c'est lui que la refonte pourrait « réparer » sans que rien ne rougisse). `git diff --stat` ne montre aucun fichier de ce répertoire modifié
  après sa capture ; le commit de capture précède tout commit de code.
- **AC-2 (trois pages)** — Une facture de N lignes chiffrées (N choisi pour trois pages ; ~80 ; capacité d'une page de suite : 44 rangées), aux désignations
  numérotées (« Prestation 001 »…), se rend en **3 pages** ; le texte extrait page par page donne **toutes les
  désignations, dans l'ordre, chacune une fois** ; « Page 1 / 3 », « Page 2 / 3 », « Page 3 / 3 » ; les montants de
  chaque ligne sont sur la page de sa désignation, à la même ordonnée.
- **AC-3 (bloc insécable)** — Un commentaire de k rangées qui ne tient pas au pied d'une page passe **entier** à la
  suivante : ses k lignes de texte sont sur la même page, consécutives.
- **AC-4 (section de paiement sur la dernière page)** — Les textes de la section de paiement (« Section paiement »,
  « Récépissé », montant, compte) et les ciseaux ne sont **que** sur la dernière page ; sur les autres pages, aucun
  texte sous `CONTENT_FLOOR_NO_QR` (15 mm), **la ligne de base de « À reporter » comprise (≥ 15 mm)**, et aucune
  rangée de lignes sous le plancher intermédiaire de 27 mm (D4), le pied « À reporter » compris dans sa réserve de
  12 mm ; sur la dernière page, aucun texte du tableau ni du bloc de fin sous `SEP_Y`.
- **AC-5 (section de paiement seule, cas B)** — Une facture dont la dernière page des lignes tient le bloc de fin
  **sans** la section de paiement : N + 1 pages, la dernière ne porte que l'en-tête court, « Page N+1 / N+1 » et la
  section de paiement, inchangée (mêmes textes, mêmes ordonnées qu'une facture d'une page au même montant).
- **AC-6 (bloc de fin seul, cas C)** — Une facture dont la dernière page des lignes ne tient pas même le bloc de fin :
  il passe, avec la section de paiement, sur une page neuve. Au pire cas (trois taux, arrondi, rappel avec règlement
  partiel et frais), le bloc de fin et la section tiennent sur cette page.
- **AC-7 (report)** — Au pied de chaque page suivie d'une page de lignes, « À reporter » et la somme des montants posés
  jusque-là ; en tête de la suivante, « Report » et la même somme ; la somme du dernier report plus les lignes de la
  dernière page égale le sous-total du récapitulatif (ou le total sans récapitulatif) **sur les valeurs exactes**
  (D8, *Arrondi*) ; les chiffres imprimés se comparent au `format_ch(.., 2)` de la somme exacte cumulée. **Zone
  commune avec les epics TVA** : cette égalité suppose `subtotal_ht = Σ line_total` ; si les questions HT/TTC ou
  d'arrondi par taux du contributeur changent l'identité, le test compare à `Σ line_total` plutôt qu'au récapitulatif
  (à signaler au contrôle des zones communes).
- **AC-8 (en-tête court)** — Les pages 2 à N portent le nom de l'émetteur, le titre, le numéro et le destinataire, et
  les en-têtes de colonnes (sauf une page sans ligne, B ou C) ; ni l'adresse, ni l'IDE, ni la date ne s'y répètent.
- **AC-9 (rappel)** — Le rappel d'une facture de deux pages se rend sur deux ou trois pages, titre « Rappel » sur
  chacune, bloc de rappel sous le total, **sur la page du bloc de fin** (la dernière page des lignes, ou la page
  neuve du cas (C)), QR au reste dû ; **le rappel d'une facture
  pleine n'est plus refusé** (test du rappel d'une facture qui remplit juste sa page : aujourd'hui refusé, désormais
  rendu).
- **AC-10 (avoir)** — Un avoir de 60 lignes se rend sur plusieurs pages, sans section de paiement, total sur la
  dernière.
- **AC-11 (validation)** — `POST /api/v1/invoices/{id}/validate` d'un brouillon de **neuf** lignes chiffrées (refusé
  aujourd'hui), puis de **150** lignes, **réussit** ; le PDF (`GET …/pdf`) rend `200` et se fige ; un commentaire de
  lignes vides plus haut qu'une page fait refuser la validation : `400 INVOICE_LINES_DO_NOT_FIT_PDF`, `details
  { line, rowsNeeded, rowsAvailable }` exacts, **sans numéro ni écriture**, le brouillon restant modifiable ; le
  `message` nomme le **numéro de la ligne** et le **début de son texte** (`$extrait` : première ligne non vide, 30
  `char` au plus) et invite à raccourcir la ligne ou à répartir le texte sur plusieurs lignes de commentaire.
  **Dans ce test, la ligne fautive est au rang 2 ou plus**, entre deux lignes aux textes distincts, et le `message`
  contient le rang et l'extrait de celle-là seule (sinon la mutation M20, extrait ou rang pris sur une autre ligne,
  survivrait) ; un cas porte un commentaire dont la première ligne brute est vide.
- **AC-12 (rendu d'une pièce validée par le dépôt)** — Une facture de dix lignes validée **par le dépôt** (aujourd'hui
  refusée au rendu par le pré-filtre : `invoice_frozen_pdf_e2e.rs:458`) se rend sur deux pages et se fige ; une pièce
  validée par le dépôt avec une ligne plus haute qu'une page rend `400 INVOICE_TOO_MANY_LINES_FOR_PDF` avec `details`,
  **ne fige rien** ; le lot de rappels porte sa phrase dans `details.message`. **Le message du rendu est la phrase
  neutre** (« Une ligne de ce document est trop longue pour tenir sur une page ; le PDF ne peut pas être produit. »),
  identique pour le regel, l'envoi, le rappel et l'avoir, **sans extrait, sans numéro de ligne, sans mention de
  facture ni d'avoir**.
- **AC-13 (accord du contrôle et du rendu)** — `controler_les_lignes(..)` rend `Ok` **si et seulement si**
  `generate_qr_bill_pdf_with_date` ne refuse pas pour `LigneHorsPage`, sur une famille engendrée (nombres de lignes,
  commentaires de 0 à 60 rangées, récapitulatif de 0 à 5 lignes) — successeur de `le_controle_et_le_rendu_s_accordent`
  (`pdf.rs:6238`).
- **AC-14 (PDF figés)** — Une facture figée en v0.26.1 est servie **à l'octet** (test existant de
  `invoice_frozen_pdf_e2e.rs`, inchangé).
- **AC-15 (manuel)** — Toutes les règles de la tâche « manuel » figurent dans `facturation.tex` ; les marqueurs `% R053`,
  `% R054`, `% R055`, `% R056`, `% R057`, `% R058` **de `facturation.tex`** (R057, « Kesh contrôle la place à la
  validation. Le message donne les lignes demandées et offertes », change de sens : une ligne, ses rangées, une page ;
  le message de validation nomme le numéro de la ligne et le début de son texte) (les jetons `% R0…` d'autres chapitres, dont les `% R059` d'
  `import-bancaire.tex:278`, `installation.tex:235` et `presentation-de-kesh.tex:62`, sont **sans rapport** et ne se
  touchent pas), la puce « Limite : le rappel d'une facture qui remplit juste sa page… » (`facturation.tex:231`) et le
  § « Une facture tient sur une page » ne promettent plus la page unique ; `facturation.tex:574`, `:502`, l'annexe des
  versions et `docs/testing.md:726` sont corrigés (§ *Greper le symptôme*).
- **AC-16 (frontend)** — `pdf-error.ts` (doc-comment) et `pdf-error.test.ts` (gabarit) décrivent **le seul message du
  rendu, sans argument** (ce module ne voit jamais celui de la validation) ; le gabarit devient la phrase neutre ;
  `INVOICE_TOO_MANY_LINES_FOR_PDF` **reste dans `SERVER_RESOLVED_CODES`** et le commentaire dit pourquoi (« le message
  du serveur est repris tel quel » : c'est la règle ; qu'il n'ait plus de variable n'en est que la conséquence) ; `npm run test:unit` vert ; aucun changement de
  comportement.

## Tâches

- [x] **Étape 0** : relire les prémisses à la tête de la branche ; calculer par simulation (même suite `f32`) la
      place de la page 1 intermédiaire (27 rangées attendues), d'une page de suite (44), de la page de fin selon le
      récapitulatif ; les écrire au Dev Agent Record ; vérifier que la tête n'a pas reçu fix-1363 (sinon, lire
      § *Conséquences pour fix-1363* à l'envers : c'est cette fiche qui s'adapte). **Avant tout changement de code**,
      **capturer les références neuves** (AC-1b) dans un fichier de test neuf et un dossier de fixtures neuf, **dans un
      commit à part** : **les dix pièces de l'AC-1b**, nommées une à une (commentaire de plusieurs rangées ; titre ;
      facture pleine à la capacité exacte avec deux lignes de récapitulatif ; rappel à la limite ; facture avec
      conditions de paiement ; avoir avec commentaire, titre et lignes vides ; rappel de quatre lignes de bloc ;
      récapitulatif de cinq lignes avec arrondi ; commentaire au plancher ; conditions de paiement avec rappel) ;
      données inventées. L'identité d'une page se prouve contre elles. **Contrôle de l'orchestrateur** : aucun commit de
      `crates/*/src/*` avant ce commit, **et le dossier de fixtures neuf compte 10 fichiers** (un par pièce) à ce
      commit.
- [x] **Contrôle des zones communes avec les epics TVA du contributeur** (81 à 88) : `pdf.rs` (dessin du
      récapitulatif, `recap_lines`, l'arrondi par taux, le bloc de fin) est dans leur zone. **À contrôler avant le
      développement** : l'orchestrateur leur demande par le canal convenu les fichiers que leurs kickoffs déclarent ;
      la dépendance s'écrit au Dev Agent Record (CLAUDE.md § *Fusions et fichiers communs*). Cette fiche ne la
      présume ni résolue ni absente. **L'étape 0 (relire, simuler, capturer les références) n'attend pas la réponse du
      contributeur** (une attente ne bloque pas le travail) ; seul le **premier commit de code** l'attend.
- [x] **Tests d'abord (rouges)** : `crates/kesh-qrbill/tests/rendu_plusieurs_pages.rs` (neuf, AC-2 à AC-10) avec
      `empreinte::textes_par_page` (**ajout pur** : `empreinte.rs` est gelé, aucune fonction existante ne change) ; tests HTTP (AC-11, AC-12) ; ils échouent sur l'ancien code.
- [x] **`kesh-qrbill/src/pdf.rs`** : `paginer` (D3-D5, pure, testée seule) ; extraire de `draw_invoice_section`
      l'en-tête de la page 1, l'en-tête court (D6), le tableau d'une page, le bloc de fin, le pied et le report (D8),
      le numéro de page (D7) ; `rendre_qr_facture` et `generate_credit_note_pdf_with_date` créent les pages du plan
      (`add_page` pour 2..N seulement) et dessinent la section de paiement **sur la dernière** ; `controler_les_lignes`
      réduit à D9/D10 ; `lignes_du_recap` retiré ; doc-comments (module `:1-20`, `draw_invoice_section`
      `:495-523`, `:743-750`, `:965-981`) réécrits ; `LIGNE_PAS` et la géométrie restent la seule source.
- [x] **`types.rs`** : `TooManyLines` remplacé (D10) ; trois clés à `I18N_KEYS` et `DEFAULT_EN` (`invoice-pdf-page`,
      `invoice-pdf-carried-forward`, `invoice-pdf-brought-forward`) ; `lib.rs` : réexport de `LigneHorsPage`.
- [x] **`kesh-api`** : `invoice_pdf_service.rs` (pré-filtre et `MAX_LINES_PER_PDF` retirés, `map_qrbill_error` sans
      changement de signature, `controler_la_capacite_du_pdf` simplifiée et calculant `$extrait` pour la validation,
      doc du module `:12-15`) ; `routes/invoices.rs:976-1006` (doc et
      lecture de l'arrondi) ; `credit_notes.rs:316-320` (commentaire) ; `errors.rs` (variantes `:488-511`, phrases
      `:2785-2812`, réponses `:3427-3436` avec `details`, tests `:8826-8844`) ; `invoice_email.rs:1127-1129` et tests
      `:1950-2014`.
- [x] **`kesh-i18n`** : quatre catalogues — trois libellés neufs (D7, D8), deux phrases réécrites selon D11 (décision
      de Guy du 2026-12-12) : celle de la validation (`$ligne`, `$extrait`, `$besoin`, `$place`), celle du rendu (phrase
      neutre, **sans argument**) ; `crates/kesh-api/tests/textes_coherents.rs:856-904` (arguments `ligne`, `extrait`,
      `besoin`, `place` de la clé de validation ; aucun argument pour la clé du rendu) **et la garde T4,
      `le_refus_de_capacite_a_ses_deux_nombres_en_quatre_langues` (`:3434-3452`)**, qui n'exige aujourd'hui que
      `{ $besoin }` et `{ $place }` : elle exige aussi `{ $ligne }` et `{ $extrait }` sur la clé de validation et
      aucun argument sur celle du rendu, ou le test de catalogue neuf de § *Tests* la remplace (le dire au Dev Agent
      Record). **Présence des libellés neufs** : `invoice-pdf-page` vaut « Page »
      en fr-CH comme en en-CH, et « Übertrag » sert aux deux clés de report en de-CH : le contrôle
      `assert_ne!(msg, fr)` de `kesh-i18n` (`loader.rs:341-345`) ne détecte pas un repli silencieux pour ces clés ; leur
      présence se vérifie **sur le catalogue** de chaque locale (clé présente, valeur attendue), non par différence.
- [x] **`frontend/src/lib/shared`** (module de plus, sans logique) : `utils/pdf-error.ts:29-36` (doc-comment qui cite
      `{ $count }`) et `utils/pdf-error.test.ts:26-27` (titre du test, qui cite « avec le nombre » et `{ $count }`, et gabarit « La facture contient 12 lignes. ») : décrire le seul
      message du rendu, **sans argument**, le code restant dans `SERVER_RESOLVED_CODES` (AC-16).
- [x] **Tests existants qui changent** (refus par le nombre de lignes devenus rendus de plusieurs pages, ou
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
- [x] **Greper le symptôme** sur tout le dépôt, code, tests, i18n des quatre locales, manuels (`.tex` et PDF aplatis),
      `docs/` et `website/`, et traiter chaque site : `mono-page`, `MAX_LINES_PER_PDF`, `depasse_le_prefiltre`,
      `TooManyLines`, `tient sur une page`, `une page A4`, `huit lignes`, `\b8 lignes\b`, `\b9 lignes\b`,
      `au-delà de 9`, `neuf lignes`, `dix lignes`, `page unique`, `une seule page`, `sur sa page`, `remplit juste sa page` (la puce de `facturation.tex:231`, **non** `R059` : ce jeton est
      **homonyme** de trois autres marqueurs d'autres chapitres, `import-bancaire.tex:278`, `installation.tex:235` et
      `presentation-de-kesh.tex:62`, qu'un `grep R059` toucherait à tort), `#1374` (renvois « plusieurs pages : #1374 »
      devenus faux, ex. `pdf.rs:974`), `scindez la facture`, `deux factures`, `INVOICE_TOO_MANY_LINES_FOR_PDF` et
      `INVOICE_LINES_DO_NOT_FIT_PDF` **dans `frontend/src` aussi**. Sites connus : `docs/api-external.md:682`,
      `:1787-1789` ; `frontend/src/lib/shared/utils/pdf-error.ts:29-36` et `pdf-error.test.ts:27` (corrigés, AC-16) ;
      `docs/testing.md:726` (« toutes les pièces peuplées tiennent sur une page (une facture de 40 lignes est refusée
      au PDF) » : **devient fausse**, à réécrire ; la comparaison page à page reste éprouvée par le factice S6h,
      `scripts/tests/recette-montee.test.sh:814`) ; `docs/manual/guide-de-redaction.md:30`, `:37` (exemples de style
      qui énoncent la règle : à remplacer par un exemple vrai) ;
      `docs/manual/fr/chapitres/utilisateur/facturation.tex:214-232`, `:502`, **`:574`** (§ *La section de
      paiement* : « La section de paiement occupe le bas de la page » → « de la dernière page » ; même phrase au PDF
      aplati, § 11.19) ; **l'annexe « Ce qui a changé, version par version »** du manuel de l'utilisateur
      (`annexes.tex`, `\label{sec:evolutions-par-version}` : une entrée à la release qui portera la story, à
      l'intégration, la fenêtre des quinze versions tenue) ;
      `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex:243` (paragraphe historique de la 0.20.0 : ne
      pas réécrire l'histoire ; le paragraphe de la release va dans la sous-section `\subsubsection{Passer à la
      X.Y.Z}` de **la release qui portera la story** (`:79`, `:88`… : une par release), choisie à l'intégration) ; `website/` et la brochure (`marketing-brochure.tex`,
      `datasheet.tex`, FR et EN) s'ils annoncent une page.
- [x] **Manuel** (ci-dessous) ; **Notes de version** (ci-dessous) ; `CHANGELOG.md` n'est pas écrit dans la story.
- [x] **Mutations** (ci-dessous) ; le gate complet et l'E2E complet restent à l'orchestrateur (idefix). Gate ciblé en cours de boucle ; gate complet (`scripts/test-fast.sh`,
      `scripts/gate-ci.sh`, E2E complet) au dernier commit de code, base remise à zéro avant.
- [x] **Recette visuelle** — captures du PDF faites ; celles de l'écran (dialogue de validation, message neutre) restent à faire (Dev Agent Record) — (ci-dessous), captures hors dépôt (`kesh-gate-logs/fix1374/`).

## Tests et mutations prévues

**Unitaires de `paginer`** (`pdf.rs`, module `tests`) : zéro ligne ; une ligne ; la capacité exacte de la page unique
(8 sans récapitulatif : (A), une page) et une ligne de plus ; capacité de la page 1 intermédiaire et d'une page de suite
(valeurs de l'étape 0), pile et plus un ; bloc qui tient pile au pied et bloc d'une rangée de trop (passe entier) ;
cas (A), (B), (C) chacun à sa frontière exacte (une rangée de part et d'autre) ; frontière du plancher intermédiaire
sur `paginer` seule (plancher de 29,0 puis de 29,5, D4) ; **une pagination de blocs génériques, sans facture** (rangées
de blocs, **toutes les entrées de D3** : ordonnées de première rangée, pas, planchers, réserve du pied, les deux
hauteurs du bloc de fin, présence de la section) avec des valeurs **différentes de celles de la facture** (par
exemple ordonnées 200 et 150, pas 4, réserve 8) et un plan attendu qui se lit à la main : si `paginer` lisait une
constante interne de la facture, le plan sortirait faux et le test rougirait. C'est ce qui **prouve** la réutilisation
par le relevé de compte de l'Epic 72 (D3) ; un test qui passerait les valeurs de la facture ne prouverait rien ; bloc de zéro rangée en fin de page
(aucune page vide créée) ; commentaire de la hauteur exacte d'une page de suite (accepté) et d'une rangée de plus
(refusé, D9) ; 200 lignes de commentaires de mille caractères (nombre de pages borné, aucune perte) ; avoir (pas de
(B)) ; rappel au pire bloc (AC-6). Le report : sommes cumulées exactes, négatives comprises (avoir).

**PDF** (`tests/rendu_plusieurs_pages.rs`, `empreinte::textes_par_page`, `nombre_de_pages`) : AC-2 (trois pages, ordre,
ni doublon ni perte : la suite des désignations extraites égale la suite des lignes), AC-3, AC-4 (ordonnées par page ;
ciseaux et « Section paiement » sur la seule dernière page), AC-5, AC-6, AC-7, AC-8, AC-9, AC-10 ; « Page n / N » à
droite, au-dessus de 281 mm. **Oracle** : les textes extraits du PDF, non le plan. **Aucun texte sous 15 mm** hors
section de paiement, sur chaque page de chaque pièce engendrée, « À reporter » compris (D4, AC-4) ; le test de
cumul du report (AC-7) compare la somme exacte, non l'addition des chiffres imprimés.

**Identité** : AC-1 par les tests existants, inchangés (aucun fichier de `tests/fixtures/avant-0.20.0/` ne bouge :
`git diff --stat` le montre) **et** AC-1b par les références neuves de l'étape 0 (aucun fichier du dossier neuf ne
bouge après sa capture).

**HTTP** (`kesh-api/tests/`) : AC-11, AC-12 ; le rappel d'une facture pleine (AC-9) ; l'avoir de plusieurs pages
(`GET /credit-notes/{id}/pdf`, `200`, pages comptées) ; **messages (D11)** : à la validation, le `message` contient le
numéro de la ligne et son `$extrait` ; au rendu (regel, envoi, rappel, `GET /credit-notes/{id}/pdf` d'un avoir), le
`message` est la phrase neutre, identique, sans extrait ni numéro. Un test de catalogue vérifie, dans les quatre
locales, les arguments de la clé de validation et l'absence d'argument de la clé du rendu.

**Mutations à jouer** (chacune doit rougir ; restaurer puis **toucher le fichier**, cf. binaire périmé) :
M1 un bloc qui ne tient pas se coupe (ses rangées restantes passent à la page suivante) ; M2 le plan ignore le plancher
intermédiaire (rangées sous 27 mm) ou la réserve de « À reporter » redescend à 7 mm (la dernière rangée tomberait à 24,
« À reporter » à 12 mm, sous 15 mm : AC-4 rouge) ; M3 la section de paiement dessinée sur la page 1 au lieu de la dernière ;
M4 « Page n / N » dessiné aussi pour une page (AC-1 rouge) ; M5 `add_page` toujours appelé une fois de plus (page
blanche) ; M6 (B) confondu avec (A) (bloc de fin et section se chevauchent) ; M7 (C) confondu avec (B) (bloc de fin
sous 15 mm) ; M8 report omis en tête de la page suivante ; M9 report qui somme aussi la TVA ; M10 `controler_les_lignes`
compte la somme des rangées au lieu du bloc le plus haut (AC-11, AC-13 rouges) ; M11 pré-filtre de neuf lignes remis
(AC-11 rouge) ; M12 la garde du dessin retirée et le plan faussé d'une rangée (texte sous le plancher : AC-4 rouge) ;
M13 `details` absent du refus (AC-11, AC-12 rouges) ; M14 l'en-tête court omet le numéro (AC-8 rouge) ;
M15 un N faux qui ne compte pas la page (B) ou (C) (« Page 2 / 2 » sur trois pages : AC-5, AC-6 rouges) ; M16 un report
qui ne cumule pas (somme de la page seule : AC-7 rouge) ; M17 `paginer` qui lit un champ de la facture (le test des
blocs génériques ne compile plus ou rougit : D3) ; M18 une capture de l'étape 0 régénérée après un changement de code
(AC-1b : `git diff --stat` non vide, contrôle de l'orchestrateur) ; **M19 `paginer` qui lit une constante interne de la
facture** (`TABLEAU_Y`, `TABLEAU_Y_SUITE` ou `RESERVE_DU_REPORT` au lieu de l'entrée : le test de blocs génériques, aux
valeurs différentes, rougit, alors que les tests de la facture, aux mêmes valeurs, restent verts) ;
**M20 le message de validation sans `$extrait`** (ou l'extrait pris sur une autre ligne que `ligne` : AC-11 rouge) ;
**M21 le message du rendu qui porte un extrait, un numéro de ligne ou une mention facture/avoir** (AC-12 rouge).

## Tâche « manuel » (règles visibles à écrire)

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, sous-section `%%── 7 ──` « Une facture tient sur une page »
(`:213-232`) **réécrite** en « Une facture sur plusieurs pages » (concept, mise en œuvre, règles) :

- les lignes passent à la page suivante quand la page est pleine ; **une ligne ne se coupe jamais** entre deux pages :
  un commentaire qui ne tient plus au pied passe entier à la suivante ;
- les pages suivantes répètent un **en-tête court** (émetteur, titre, numéro, destinataire) et les en-têtes de
  colonnes ; « **Page n / N** » en haut à droite dès deux pages ; **une facture d'une page n'en porte pas** et sort
  comme avant ;
- « **À reporter** » au pied de chaque page **suivie d'une page de lignes** (même à 0,00), « **Report** » en tête de la
  suivante : la somme de la colonne *Total* des lignes déjà imprimées, sans TVA ; une page qui ne porte que la
  section de paiement, ou que les totaux, n'en reçoit pas ; libellé dans la colonne du prix unitaire, somme dans la
  colonne *Total* (D8) ;
- le **récapitulatif de TVA, l'arrondi, le total** (et le bloc d'un rappel) sont sur la dernière page des lignes ;
- la **section de paiement** est en bas de la dernière page ; si la place y manque, elle occupe seule une **page de
  plus**, la dernière ;
- **imprimer recto seul** : la norme veut le verso de la section de paiement blanc (SIX § 3.1) ;
- **le seul refus** : une ligne plus haute qu'une page entière (un commentaire très long, fait surtout de lignes
  vides) ; Kesh la refuse **à la validation**, en nommant le numéro de la ligne et le début de son texte, ses lignes
  imprimées et celles d'une page, et en invitant à la raccourcir ou à répartir le texte sur plusieurs lignes de
  commentaire ; la facture reste un brouillon ; **au rendu** (regel, envoi, rappel, avoir, pièce validée avant la
  version), une phrase neutre dit qu'une ligne du document est trop longue pour tenir sur une page et que le PDF ne
  peut pas être produit ;
- **exemple** : une facture un peu plus longue qu'une page (au-delà de 8 lignes sans TVA, de 6 avec le récapitulatif
  de deux lignes ; jusqu'à une vingtaine de lignes) tient en une feuille pour ses lignes et ses totaux, et la section de
  paiement forme une **seconde feuille** à elle seule (variante (a), décision de Guy du 2026-12-12) ; le manuel ne
  chiffre pas plus finement, la borne dépendant du récapitulatif ;
- **le nombre de pages** : jusqu'à 200 lignes par facture (borne de la saisie), donc au plus de l'ordre de 200 pages ; un
  autre Kesh qui reçoit le PDF par la boîte d'entrée lit au plus 20 pages par PDF (`KESH_INBOX_MAX_PDF_PAGES`, défaut
  20, `config.rs:308`) et le QR est sur la dernière page : angle mort écrit en une phrase, non codé ;
- un **rappel** et un **avoir** suivent la même règle ; **la puce « Limite : le rappel d'une facture qui remplit juste
  sa page peut être refusé faute de place »** de `facturation.tex:231` (marqueur `% R059` **de ce fichier seulement** :
  trois autres chapitres portent un `% R059` sans rapport, qu'on ne touche pas) **disparaît** (le rappel d'une facture
  pleine n'est plus refusé) ; les marqueurs `% R053`, `% R054`, `% R056`, `% R057`, `% R058` **de `facturation.tex`**
  se réécrivent selon les règles ci-dessus (prendre les numéros `% R…` libres au moment du développement :
  `grep -rhoE "% R[0-9]+" docs/manual/fr`, puis **un grep du fichier visé seul**) ;
- **la section de paiement** (§ *La section de paiement*, `:574`) : « occupe le bas de la **dernière** page » ;
- **une facture déjà figée garde son PDF** ; un regel, un rappel ou un avoir rendus après la mise à jour suivent la
  règle neuve (une pièce d'une page ne change pas).

`facturation.tex:502` (§ *Le PDF et sa QR-facture*) : « une page A4 avec une section de paiement détachable » devient
« un PDF A4, la section de paiement détachable en bas de la dernière page ». La légende de capture voisine (`:507`) se
relit.

`docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex` : un paragraphe (ce qui change : factures, avoirs et
rappels sur plusieurs pages ; une pièce d'une page sort au même dessin ; aucune migration) dans la sous-section
`\subsubsection{Passer à la X.Y.Z}` de **la release qui portera la story**, à l'intégration ; celui de la 0.20.0
(`:243`) reste tel quel (historique).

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
  `details { line, rowsNeeded, rowsAvailable }` ; le message de validation nomme la ligne et le début de son texte.
  Aucune migration. (refs [#1110](https://github.com/guycorbaz/kesh/issues/1110))

## Effet sur l'API et sur l'écran

- **Ce qui disparaît** : le refus de validation pour trop de lignes (`invoice_pdf_service.rs:145-155`), le pré-filtre
  de neuf lignes au rendu (`:305-307`), le refus de rendu pour lignes sous le plancher (`pdf.rs:760-761`, `:772-773`)
  — remplacés par le seul refus D9.
- **Codes** : `INVOICE_LINES_DO_NOT_FIT_PDF` et `INVOICE_TOO_MANY_LINES_FOR_PDF` **restent**, sens réduit, `details`
  ajouté : **un ajout** (CLAUDE.md § *Versions de l'API* : « Un ajout (route, champ facultatif, code d'erreur neuf) ne
  change rien pour le client : `c` »). Aucun code ne disparaît ; un client qui traitait ces refus reçoit moins de
  refus, jamais un refus qu'il ne connaît pas. **Pas de ⚠️.** Le `message` est localisé et ne se lit pas par machine
  (déjà écrit dans `docs/api-external.md:1787`) ; celui de la validation nomme le numéro de la ligne et le début de son
  texte, celui du rendu est une phrase neutre (D11), ce que `api-external.md` dit en une phrase.
- **`docs/api-external.md`** : le paragraphe `:682` (*Valider une facture — des lignes qui ne tiennent pas sur la page
  du PDF*) se réécrit (plusieurs pages ; seul refus D9 ; `details`) ; les lignes `:1787` (« les refus que la route
  unitaire nomme `INVOICE_TOO_MANY_LINES_FOR_PDF` »), `:1788` (« toujours au-delà de 9 lignes », « sa page A4 »),
  `:1789` (« huit lignes imprimées au plus ») se réécrivent ; une note *depuis la vX.Y.Z* (numéro de la release, jamais
  l'epic). **Il dit aussi** que le PDF peut avoir **plusieurs pages** et que **la section de paiement (le QR) est sur la
  dernière page** : un intégrateur qui ne lit que la page 1 ne la trouverait plus. Les clés de `details` s'y écrivent
  `line`, `rowsNeeded`, `rowsAvailable`.
- **Capacité** : la notion « huit lignes » disparaît de l'API et du manuel ; la seule borne est `MAX_LINES = 200` lignes
  par facture (inchangée) et une ligne pas plus haute qu'une page.
- **Écran** : **aucun changement de comportement** : il n'a ni compteur ni contrôle propre ; il affiche le message du
  serveur. **Deux sites de `frontend/src/lib/shared/utils/` se corrigent pourtant** : `pdf-error.ts:29-36` (doc-comment
  qui cite `{ $count }`) et `pdf-error.test.ts:27` (gabarit, devenu la phrase neutre du rendu) — AC-16. Les E2E qui attendent le refus de neuf lignes
  changent aussi (`invoice-validation-pdf.spec.ts`).
- **Catalogues i18n** : trois libellés neufs du PDF, deux phrases réécrites, quatre locales ; la garde
  `textes_coherents.rs` suit.

## Recette visuelle

Captures **du PDF** (`pdftoppm -r 100` ou `mutool draw -r 100`), sur une **base de démonstration** et des textes
inventés (jamais de donnée réelle), hors dépôt (`kesh-gate-logs/fix1374/`), jointes au Dev Agent Record et au prompt de
la revue de code : facture d'**une** page (avant / après identiques) ; de **deux** et de **trois** pages (chaque page) ;
**section de paiement seule** en dernière page (cas B), en exemple une facture de **9 à 25 lignes sans TVA** et une avec TVA de
**8 lignes** — le cas (B) étant le plus fréquent après la mise à jour ; bloc de fin seul avec la section (cas C) ; **rappel** d'une
facture de deux pages ; **avoir** de plusieurs pages ; **un commentaire déplacé entier** à la page suivante (AC-3) ;
**une page 1 portant « À reporter 0,00 »** (premier bloc trop haut pour elle) ; le message de refus D9 dans le dialogue de validation ; **et le message neutre du rendu** affiché au téléchargement
(`pdfErrorMessage`), sur la fiche de la facture et sur celle de l'avoir, sur une pièce validée par le dépôt.

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- **Impression recto verso** : le verso de la section de paiement porterait une autre page ; écrit au manuel (imprimer
  recto seul), non imposé.
- **Une ligne plus haute qu'une page** est refusée, non coupée (D9) ; atteignable seulement par un commentaire fait de
  lignes vides, ou, après fix-1363, par une désignation de même forme.
- **Le bloc de fin seul sur sa page (C)** : aspect, non défaut ; pas de recul de la dernière ligne.
- **L'en-tête court ne mesure pas** les noms de l'émetteur et du destinataire (comme la page 1) : un nom très long
  déborde à droite, et le nom de l'émetteur (10 pt, x = 20) peut recouvrir le titre (x = 120, même ordonnée 277) ;
  préexistant à la page 1, non codé.
- **Le report** n'est pas un montant comptable : la somme de la colonne *Total*, sans TVA ni arrondi.
- **Le spécimen** reste d'une page ; son filigrane n'est posé que sur la page 1.
- **Le nombre de pages** est borné à environ 200 (200 lignes d'une page de suite chacune, soit 44 rangées) ; un autre Kesh ne lit que 20 pages par PDF
  entrant (`KESH_INBOX_MAX_PDF_PAGES`, `config.rs:308`), le QR étant sur la dernière : écrit au manuel, non codé.
- **Les conditions de paiement d'une page unique** chevauchent le bloc de rappel d'une facture pleine (défaut
  préexistant, D5) : gardé tel quel par D1 ; tracé par #2094 (P3, « Plus tard »), ouverte après contrôle de doublon.
- **L'impression d'une section de paiement seule sur sa feuille** est conforme (SIX § 2.1) ; son aspect (une feuille
  presque vide) est le choix de Guy (variante (a), 2026-12-12).
- **Les PDF figés** d'une facture refusée au rendu avant la mise à jour n'existent pas (rien n'était figé) : une telle
  facture se rendra désormais, sur plusieurs pages.

## Taille et règle de splitting

**Modules de production touchés** : `kesh-qrbill` (pdf.rs, types.rs, lib.rs, empreinte.rs), `kesh-api` (routes et
erreurs), `kesh-i18n` (catalogues), `frontend/src/lib/shared` (un commentaire et un gabarit de test, sans logique) —
**quatre**, sous le seuil de cinq ; docs et un E2E en plus. **Pas de découpage
préventif** ; la validation P1 (0/0/5/17) n'a pas recyclé ; la P2 (0/0/2/12) a trouvé un MEDIUM né de la remédiation de
P1 (D11, `$extrait` et remède selon le document) : **premier recyclage, déclaré au Change Log et clos par la variante
simple, décidée par Guy le 2026-12-12** (D11). Charge estimée : **quatre jours à quatre jours et demi, revues et gates compris**
(refonte de `draw_invoice_section`, ~350 lignes, en cinq dessinateurs et un plan ; une douzaine de fichiers de test à
rebâtir ; quatre catalogues ; un manuel ; la Review Iteration Rule, au moins deux passes dont une en contexte frais ;
`gate-ci.sh`, 1 h 30 à 3 h ; E2E complet). La coupure du 2026-12-18 se tient à peine : à ajouter à la décision de
release de Guy, et fix-1363 ne peut pas partir avant. **Découpage de repli**, à proposer à l'orchestrateur et au Project Lead **seulement si** la validation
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
  1000 caractères de texte ordinaire (**≈ 18 rangées**, à ≈ 56 caractères par rangée, D8 de fix-1363 ; non 14) **tient**
  (page de suite : ~44 rangées) ; seule une désignation faite de sauts de ligne peut atteindre le refus.
- **D8** (« la borne en lignes est la page », refus d'une désignation de 1000 caractères) : **retirée** ; la borne est
  une page **par ligne**.
- **D10 et D11** (phrases neuves des deux refus, nommant la désignation longue et l'avoir) : **remplacées** par les
  phrases de D11 ci-dessus : celle de la validation nomme déjà la ligne et le début de son texte, celle du rendu est
  neutre et sans argument ; fix-1363 n'y ajoute, au plus, que « une désignation longue s'imprime sur plusieurs
  lignes » si elle le juge utile, et ne rétablit ni extrait ni sélecteur facture ou avoir au rendu. Le `details { besoin, place }` qu'elle prévoyait existe
  déjà (avec `line`) : **ses clés `besoin` et `place` se renomment `rowsNeeded` et `rowsAvailable`** (anglais,
  camelCase, D11) partout dans sa fiche, ses AC, ses tests et ses notes de version.
- **Ses mutations M10 et M11** (liées aux AC retirés ci-dessus : le refus au rendu d'une facture validée non
  figée, au regel, à l'envoi et au rappel) **se retirent** ; **M6 se reformule** (elle vise la garde du dessin
  « descend sur le QR », que D3 garde comme filet `PdfGeneration` : devient « garde de la page retirée, le texte passe
  sous le plancher de la page ») ; **M12 se reformule** sur `details` (clés renommées) ; la
  normalisation de sa D9 et l'identité de S7 restent inchangées, mais **s'éprouvent sur le dessin paginé**.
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
- **Deux restes** : sa D10 dit que le pré-filtre `MAX_LINES_PER_PDF` « garde sa phrase » : il **disparaît** ici
  (D10), à retirer ; elle cite #1110 « à rattacher » : #1110 est **résolue ici** (D11), à retirer.
- **Conflits de fusion attendus** : `pdf.rs` (boucle des lignes), `errors.rs`, les quatre catalogues, `facturation.tex`,
  `sprint-status.yaml` (clés voisines du même bloc : garder les deux) ; le second arrivé (fix-1363) résout.

## Décisions de l'orchestrateur et de Guy

**Décisions de l'orchestrateur** (écrites avec leur motif aux endroits où elles s'appliquent ; la release visée, ex-Q2,
n'est pas dans cette fiche : Guy la tranchera au point de mardi) :

- **Report « À reporter » / « Report » gardé** (ex-Q1, D8). *Motif* : #1374 le demande, et le grand livre fait déjà
  ainsi.
- **Une ligne plus haute qu'une page est refusée**, écrit au manuel (ex-Q3, D9). *Motif* : cas extrême, une seule règle
  « une ligne ne se coupe jamais », pas de second chemin pour un cas rare.
- **#1110 se ferme à la fusion**, preuve à l'appui, par le **corps de la PR** (ex-Q4, D11) ; le Change Log déclare la
  seconde issue résolue.

**Décisions de Guy du 2026-12-12.**

- **Q5 : variante (a), la facture de 9 à environ 25 lignes** (*annotation du 2026-12-12 : bornes sans récapitulatif de TVA ; avec lui, le cas (B) commence plus tôt, D5*). Toutes les lignes et les totaux tiennent en page 1, mais
  la section de paiement, non (cas (B), D5) : elle part seule en page 2. Le corps de la facture (lignes, totaux,
  conditions) reste sur la page 1, **sans « À reporter » ni « Report »** ; la page 2 ne porte que l'en-tête court,
  « Page 2 / 2 » et la section de paiement, à imprimer recto seul (norme SIX § 2.1, « separately enclosed payment
  part »). Le plan garde la règle de D5 telle quelle, sans boucle de recul ; AC-5 telle qu'écrite, mutations M6 et M15.
  - *Variante écartée (b)* : reporter en page 2, avec les totaux et au-dessus du QR, les dernières lignes. Motif : le
    **recul** que D5 écarte (boucle dont la terminaison dépend de la hauteur du dernier bloc), le **reliquat** qui peut
    ne pas tenir lui-même (de 25 rangées sans récapitulatif à 14 avec récapitulatif complet et rappel), et des
    **reports sur les factures courantes** (une facture de dix lignes aurait un « À reporter »), pour environ un demi-jour
    à un jour de plus.
- **D11 : variante simple**, qui **clôt le premier recyclage** (validation P2, M1). À la validation, le message nomme
  le numéro de la ligne et le début de son texte (`$extrait`) et invite à raccourcir la ligne ou à répartir le texte
  sur plusieurs lignes de commentaire ; au rendu, une phrase neutre, sans sélecteur facture ou avoir et sans extrait
  (D11). Sont retirés : l'extrait et le remède selon le document au rendu, un champ texte de `LigneHorsPage`, le passage
  du type de document à `map_qrbill_error`.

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
- **Zones communes avec les epics TVA du contributeur** (81 à 88) : `recap_lines` et le dessin du récapitulatif de
  `pdf.rs` sont dans leur zone (questions HT/TTC et arrondi par taux en attente). **À contrôler avant le
  développement** : l'orchestrateur demande à l'agent du contributeur les fichiers que leurs kickoffs déclarent, et la
  dépendance (ordre d'intégration, arbitrage du Project Lead) s'écrit ici ; **aucun code de production ne s'écrit tant
  que ce contrôle n'est pas fait** (l'étape 0 n'attend pas : elle ne touche aucun code). Le second arrivé résout dans sa branche.
- **Fusion** : cette PR est une **fonctionnalité** : elle attend l'**accord de Guy** (CLAUDE.md § *Fusions et fichiers
  communs* : la fusion autonome ne couvre que les chapitres de manuel et les corrections sans migration).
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

Claude Opus 5.5 (`bmad-dev-story`), 2026-12-12.

### Debug Log References

- Étape 0 : tête de départ `4ac43ba54` ; `origin/fix/1363-designation-pdf` **n'est pas** ancêtre de la tête
  (`git merge-base --is-ancestor` : absent) — la fiche ne s'adapte pas à fix-1363.
- Simulations (même suite `f32` que le dessin, par `paginer` et ses tests `pagination::*`) : page 1 intermédiaire
  **27** rangées (159 → 29) ; page de suite **44** rangées de lignes (« Report » à 249, lignes de 244 → 29) ; page de
  fin = capacités d'avant la story : **8** rangées sans récapitulatif (plancher 120), **6** avec deux lignes (130),
  **5** avec quatre (139), **4** avec cinq (143,5) ; un rappel retranche 4,5 mm par ligne de bloc (rappel « frais
  seuls », 9 mm : plancher 129, 7 rangées).
- Références de l'AC-1b capturées **avant tout code** (`5e251ab30`) : dix fichiers `.empreinte` dans
  `crates/kesh-qrbill/tests/fixtures/une-page-avant-1374/`, contrôlés une page, stables, et, pour les pièces à la
  capacité, refusées avec une rangée de plus.
- Recoupement avec les epics TVA du contributeur (réponse de son agent, relayée par l'orchestrateur le 2026-12-12) :
  aucune branche ne touche `pdf.rs` ; la story 85-6, non commencée, réécrira après celle-ci `recap_lines`, des mentions
  sous le pied, `plancher_des_lignes`, `controler_les_lignes`, `controler_la_capacite_du_pdf` et la forme
  d'`InvoicePdfData` ; elle s'adaptera. Pas d'arrêt : ni le contenu ni la hauteur du récapitulatif ne changent.

### Completion Notes List

- **Ordre suivi** : étape 0 (`5e251ab30`) ; `paginer` rouge (`1dedc3bab`) puis verte (`ffec4bf11`) ; tests PDF
  rouges sur l'ancien code (`6e658e24c` : 10 échecs sur 11, seul AC-1 passe ; journal
  `kesh-gate-logs/fix1374/rouge-rendu-plusieurs-pages.log`) ; puis le dessin paginé et le reste de la story.
- **`paginer`** (`pdf.rs`, D3-D5) : pure, ne reçoit que des rangées et un `Gabarit` (pas, ordonnées de première
  rangée et de la rangée « Report », planchers, réserve du pied, deux hauteurs du bloc de fin, ordonnée du bloc de fin
  en page neuve, présence de la section) ; rend un plan par page (plage des blocs, report en tête, « À reporter » au
  pied, `Fin::Tasse` (A), `Fin::Reserve` (B), `Fin::PageNeuve` (C), section) ou `BlocTropHaut`. Testée seule
  (`pagination::*`, 14 tests, dont les blocs génériques aux valeurs différentes de la facture).
- **`hauteurs_du_bloc_de_fin(&InvoicePdfData) -> HauteursDuBlocDeFin { tassee, reservee }`** (consigne de
  l'orchestrateur, motif 85-6) : **la seule source** de la hauteur du bloc de fin. `tassee` = 15 mm (filet et total)
  + `4,5 × n + 1` mm si le récapitulatif (`recap_lines`, la liste même du dessin) a `n > 0` lignes + le bloc de rappel
  (`reminder_block_height`) ; `reservee` = `tassee` + 8 mm si la pièce porte des conditions de paiement. `paginer` la
  reçoit par `gabarit_de_la_piece` ; `controler_les_lignes` passe un bloc de fin nul (le refus D9 n'en dépend pas).
  Test unitaire `la_hauteur_du_bloc_de_fin_se_lit_sur_la_piece` : avec et sans conditions, récapitulatif de deux et
  de cinq lignes, avec rappel. **Un récapitulatif d'une seule ligne n'existe pas** (le sous-total HT accompagne
  toujours un taux ou un arrondi : `recap_lines` rend 0 ou au moins 2 lignes) ; le test le dit et vérifie les deux
  tailles réelles extrêmes.
- **Dessin** : `draw_invoice_section` scindée en `dessiner_pages` (boucle des pages du plan), `dessiner_en_tete`
  (inchangé), `dessiner_en_tete_court` (D6), `dessiner_numero_de_page` (D7, dès deux pages), `dessiner_report` (D8),
  `dessiner_ligne`, `dessiner_bloc_de_fin` (le dessin d'avant pour (A) ; sans clamp pour (B) et (C)). La section de
  paiement passe par une fermeture `DessinDeLaSection`, absente de l'avoir. Garde `ty < plancher` avant chaque rangée
  → `PdfGeneration` (filet, D3). `TooManyLines` → `QrBillError::LigneHorsPage { ligne, besoin, place }` (D10).
- **Tests existants rebâtis, intention reprise** (`pdf.rs`) : `reminder_block_is_reserved_in_the_capacity_guard`
  (le rappel n'a jamais moins de pages que la facture, et un nombre de lignes les sépare : la réserve sert) ;
  `many_lines_plus_vat_recap_errors_instead_of_overprinting_qr` → `…_never_overprints_qr` (la même pièce se rend,
  aucun texte d'une colonne du tableau sous le séparateur de la dernière page, section entière) ;
  `the_rounding_line_counts_in_the_recap_reserve` (la ligne d'arrondi fait passer une page à deux, au lieu d'un refus) ;
  `la_capacite_se_garde_par_ligne_de_texte` (9 lignes rendues ; 44 rendues sans coupure, au-dessus des planchers ;
  45 refusées en `LigneHorsPage { 1, 45, 44 }`, rang 2 derrière une ligne chiffrée, avoir idem) ;
  `le_controle_et_le_rendu_s_accordent` (AC-13 : seuil 44/45 sous huit tailles de récapitulatif, 600 pièces engendrées
  de 0 à 80 lignes et commentaires de 0 à 60 lignes ; le refus du contrôle égale celui du rendu, champ par champ).
  `tests/specimen.rs` `la_cle_du_specimen_est_appariee_a_son_repli` : les trois clés neuves sont en fin de
  `I18N_KEYS` (règle « en fin ») ; le test garde l'appariement du spécimen (rang après `invoice-pdf-rounding`) et
  vérifie les replis des trois clés neuves. Tests HTTP : voir la tâche (`invoice_pdf_e2e`, `invoice_validation_pdf_e2e`
  — 9, 12, 40 et 150 lignes acceptées —, `invoice_frozen_pdf_e2e`, `invoice_send_email_e2e`, `textes_coherents`).
- **Corrections de tests neufs après le vert du dessin** (jamais du code pour faire passer un test) : AC-7 bis, une
  facture au total négatif est refusée par la section QR → une ligne positive ajoutée ; AC-8, l'adresse de l'émetteur
  figure dans la section de paiement de la dernière page → contrôle limité à l'en-tête (au-dessus de `SEP_Y`) ;
  planchers : le plancher intermédiaire de 27 mm ne vaut que sur une page qui reporte (pied « À reporter ») ; une page
  sans pied (cas (B)) n'a que la marge de 15 mm, comme D4 le dit.
- **Recette visuelle** : `examples/capture_qr_facture.rs` rend aussi les pièces `1374-*.pdf` (données inventées ou
  exemples de la directive SIX).
- **Ce qui a tourné** (station, base jetable `kesh_fix1374`, journaux dans `kesh-gate-logs/fix1374/`) :
  `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ;
  nextest `-p kesh-qrbill` : 171 tests, 171 verts (3 ignorés d'avant la story) — dont 11 de
  `rendu_plusieurs_pages`, 2 de `rendu_une_page` (AC-1b, les dix références intactes : `git diff --stat 5e251ab30
  HEAD -- crates/kesh-qrbill/tests/fixtures/` vide), 14 de `pagination::*`, `rendu_avant_apres` (AC-1) inchangé ;
  nextest `-p kesh-api` `--lib` et les binaires `invoice_pdf_e2e`, `invoice_validation_pdf_e2e`,
  `invoice_frozen_pdf_e2e`, `invoice_send_email_e2e`, `textes_coherents`, `pdf_avant_apres_e2e`,
  `dunning_reminders_e2e`, `email_test_e2e` : 1104 tests, 1100 verts et 4 rouges au premier passage (tests de la story :
  facture faite d'un seul commentaire refusée « total nul », pièce à arrondi sans compte d'arrondi) ; corrigés dans les
  tests (`a6b80159b`), les deux binaires rejoués verts (34 puis 4 tests) ; vitest `pdf-error.test.ts` 10/10 ;
  `npm run check` 0 erreur ; `lint-i18n-ownership` vert. **Gate complet et E2E complet non lancés** (consigne :
  l'orchestrateur, sur idefix) ; la spec Playwright `invoice-validation-pdf.spec.ts` n'a pas tourné.
  Un premier essai du gate ciblé de `kesh-api` (tous les binaires du paquet) a été tué par oomd sous la pression
  d'autres places ; rejoué en ne construisant que les binaires touchés (`--build-jobs 2`).
- **Mutations** (chacune jouée seule, fichier restauré par `git checkout` puis `touch`, journaux
  `kesh-gate-logs/fix1374/mutation-M*.log`) — toutes tuées : M1 (bloc coupé, 17 rouges), M2 (plancher sans réserve du
  pied, 16), M3 (section sur la page 1, 7), M4 (« Page n / N » sur une page, 4, dont AC-1 et AC-1b), M5 (page blanche,
  13), M6 (B pris pour A, 11), M7 (C pris pour B, 8), M8 (report de tête omis, 1 : AC-7), **M9 (report TTC) : survivante
  au premier jeu** — l'AC-7 n'avait que des lignes sans TVA ; test renforcé au taux de 8,1 % (`f12d9accc`), puis tuée
  (1 : AC-7) ; M10 (somme des rangées, 1 : AC-13), M11 (pré-filtre de neuf lignes, 1 : AC-11), M12 (garde retirée et plan
  faussé d'une rangée, 9), M13 (`details` absent, 4), M14 (numéro absent de l'en-tête court, 1 : AC-8), M15 (N sans la
  page B ou C, 3), M16 (report non cumulé, 1 : AC-7), M19 (`RESERVE_DU_REPORT` lue au lieu de l'entrée, 1 :
  `blocs_generiques` seul, comme prévu), M20 (extrait d'une autre ligne, 3), M21 (rang et « facture » dans la phrase du
  rendu, 3). **M17** non jouable : `paginer` ne reçoit aucune donnée de la pièce (signature `&[usize], &Gabarit`), un
  champ de la facture n'y compile pas ; M19 couvre la lecture d'une constante. **M18** : contrôle de l'orchestrateur
  (`git diff --stat` des fixtures, vide ci-dessus).
- **Recette visuelle** : `kesh-gate-logs/fix1374/captures/` — PDF (`pdf/`) et PNG à 100 dpi de chaque page : deux
  pages, trois pages, cas (B) sans TVA (15 lignes) et avec TVA (8 lignes), cas (C) (rappel, trois taux, arrondi),
  rappel de deux pages, avoir de deux pages, commentaire déplacé entier, page 1 qui reporte 0.00, et le témoin d'une
  page (`49-1b-temoin-chiffre-1.png`). Données de démonstration : les exemples de la directive SIX et des prestations
  inventées. **Non faites** : les captures de l'écran (dialogue du refus D9 à la validation, message neutre au
  téléchargement sur la fiche d'une facture et d'un avoir) — elles demandent l'application lancée ; à prendre avec
  l'E2E complet. Le manuel a été construit (`make fr`, 0 erreur), le PDF aplati relu (« Une facture sur plusieurs
  pages », « À reporter », « recto seul », « 200 lignes au plus »), puis les PDF restaurés.
- **Captures de l'écran** (reprise du 2026-12-13, tête `3bc8e4575`, backend et frontend reconstruits depuis le worktree, base jetable `kesh_cap1374` peuplée par `seed-demo`, thème clair, base supprimée ensuite) : `kesh-gate-logs/fix1374/captures-ecran/0-dialogue-de-validation.png` (dialogue avant refus) et `kesh-gate-logs/fix1374/captures-ecran/1-refus-d9-a-la-validation.png` (refus D9 : « La ligne 2 de cette facture (« Début ») ne tient pas sur une page de son PDF… », ligne et début du texte nommés) ; script : `kesh-gate-logs/fix1374/recette/capture-d9.mjs`. **Message neutre du rendu (D11) non capturé** : la validation refuse d'abord toute ligne plus haute qu'une page, si bien qu'une pièce validée ne déclenche jamais le refus du rendu avec des données réalistes ; l'obtenir demanderait de modifier une ligne en base après validation (base incohérente), ce qui n'a pas été fait.
- **Outils qui ont écrit à ma place** : `cargo fmt` (reformatage de `pdf.rs`, `rendu_plusieurs_pages.rs`,
  `capture_qr_facture.rs`, `specimen.rs`) ; `git stash` / `git stash pop` (remisage de `pdf.rs`, `types.rs`, `lib.rs`
  pour prouver le rouge sur l'ancien code, restaurés à l'identique) ; `npm ci` (dépendances du frontend dans le
  worktree, hors suivi) ; `make fr` (PDF régénérés pour vérifier, puis restaurés par `git checkout`).
- **Revue P2, constats assumés** (P2-L5 à L7) : le message du refus au **rappel** et à l'**envoi par e-mail** est couvert
  par des tests HTTP et **non capturé**. Le test `la_hauteur_du_bloc_de_fin_est_celle_que_le_dessin_occupe` dure environ
  22 s (640 pièces) et ne couvre pas le cas sans section de paiement (`avec_section = false`). Le journal
  `mutation-M1.log` de l'ancienne M1 (bloc coupé, 17 rouges) a été **écrasé** par la M1 de la passe P1 (en-tête court,
  2 rouges) ; rien n'est rejoué, et la preuve des 17 rouges n'existe plus.
- **Écarts aux règles** : les mutations sont des modifications par `Edit`, restaurées par `git checkout -- <fichier>`
  (et non par `Edit`), puis `touch`. Les captures de l'écran manquent (ci-dessus).

### File List

Production :
- `crates/kesh-qrbill/src/pdf.rs` — `paginer`, `Gabarit`, `Fin`, `PagePlan`, `BlocTropHaut`, `hauteurs_du_bloc_de_fin`,
  `gabarit_de_la_piece`, `plan_des_pages`, `LigneHorsPage`, `controler_les_lignes` (réduite à D9), dessin paginé ;
  tests unitaires (`pagination::*`, tests rebâtis, hauteur du bloc de fin).
- `crates/kesh-qrbill/src/types.rs` — `QrBillError::LigneHorsPage` (remplace `TooManyLines`), trois clés i18n en fin.
- `crates/kesh-qrbill/src/lib.rs` — réexport de `LigneHorsPage`.
- `crates/kesh-qrbill/src/empreinte.rs` — ajout pur : `operations_par_page`, `textes_par_page` (feature `test-support`).
- `crates/kesh-api/src/errors.rs` — `InvoiceTooManyLinesForPdf { ligne, besoin, place }`,
  `InvoiceLinesDoNotFitPdf { ligne, extrait, besoin, place }`, `details`, phrases D11.
- `crates/kesh-api/src/routes/invoice_pdf_service.rs` — pré-filtre et `MAX_LINES_PER_PDF` retirés,
  `controler_la_capacite_du_pdf`, `extrait_de_ligne`, `map_qrbill_error`.
- `crates/kesh-api/src/routes/invoices.rs`, `credit_notes.rs`, `invoice_email.rs` — appel du contrôle, commentaires,
  lot de rappels (`details = { message }`).
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` — trois libellés, deux phrases.
- `frontend/src/lib/shared/utils/pdf-error.ts` — doc-comment.

Tests :
- `crates/kesh-qrbill/tests/rendu_une_page.rs` et `tests/fixtures/une-page-avant-1374/` (dix `.empreinte`, étape 0).
- `crates/kesh-qrbill/tests/rendu_plusieurs_pages.rs` (neuf), `tests/specimen.rs`.
- `crates/kesh-api/tests/invoice_pdf_e2e.rs`, `invoice_validation_pdf_e2e.rs`, `invoice_frozen_pdf_e2e.rs`,
  `invoice_send_email_e2e.rs`, `textes_coherents.rs`.
- `frontend/src/lib/shared/utils/pdf-error.test.ts`, `frontend/tests/e2e/invoice-validation-pdf.spec.ts`.

Outillage et documentation :
- `crates/kesh-qrbill/examples/capture_qr_facture.rs` — pièces `1374-*.pdf` de la recette.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `docs/manual/guide-de-redaction.md`, `docs/api-external.md`,
  `docs/testing.md`.
- `_bmad-output/implementation-artifacts/fix-1374-factures-plusieurs-pages.md`,
  `_bmad-output/implementation-artifacts/sprint-status.yaml`.

## Change Log

- 2026-12-12 : fiche rédigée (`bmad-create-story`, Opus 5.5), `ready-for-dev`. Analyse du code à `0ebc8d919`, de la norme
  SIX (IG v2.4) et des fiches 49-4a, 49-4b et fix-1363. Validation adversariale à lancer (Review Iteration Rule :
  première passe complète, jamais ciblée ni Haiku). Questions Q1 à Q4 au Project Lead, non bloquantes.
- 2026-12-12 : remédiation de la **passe de validation P1** (Opus 5.5 ; 0 CRITICAL, 0 HIGH, 5 MEDIUM, 17 LOW ;
  rapport `kesh-gate-logs/fix1374/validation-P1.md`), **un lot, aucun code**. MEDIUM : M1 inventaire clos (frontend
  `pdf-error.ts:36` et `.test.ts:27`, `facturation.tex:574`, `docs/testing.md:726`, annexe des versions ; prémisse
  fausse corrigée ; `R059` remplacé par la citation exacte de la puce, jeton homonyme ailleurs) ; M2 réserve de
  « À reporter » = 12 mm, plancher intermédiaire 27 mm, calcul écrit, vérifié par test (≥ 15 mm) ; M3 références
  neuves à l'étape 0, avant tout code (AC-1b) ; M4 `details { line, rowsNeeded, rowsAvailable }` ; M5 décision de
  Guy sur l'Epic 72 consignée, `paginer` ne reçoit que des hauteurs, test de blocs génériques. LOW L1 à L17 tous
  traités (report à 0,00 imprimé ; arrondi du report ; conditions de paiement dans le bloc de fin ; garde du bloc de
  fin ; `empreinte.rs` ajout pur ; phrase de l'avoir ; `$extrait` ; placement au manuel d'administration ; exemple
  9 à 25 lignes ; mutations M15 à M18 ; présence des libellés sur le catalogue ; `api-external.md` ; accord de Guy
  pour la fusion ; **#1110 résolue de fait, seconde issue déclarée** ; zones TVA à contrôler avant le
  développement ; borne de 20 pages à l'entrée ; ≈ 18 rangées, non 14, et AC-9). Q1, Q3, Q4 deviennent des
  décisions de l'orchestrateur ; Q2 (release) retirée, à Guy au point de mardi ; Q5 ouverte pour Guy. Quatre
  modules de production (borne de cinq tenue). Tendance : 0/0/5/17 à la passe 1 ; une passe de plus est due (Review
  Iteration Rule).
- 2026-12-12 : remédiation de la **passe de validation P2** (Opus 5.5 ; 0 CRITICAL, 0 HIGH, 2 MEDIUM, 12 LOW ; rapport
  `kesh-gate-logs/fix1374/validation-P2.md`), **un lot, aucun code**. **MEDIUM 1 non traité : premier recyclage**
  (défaut né de la remédiation de P1 : `$extrait` et le remède selon le document sans canal jusqu'au message du rendu) ;
  **la variante simple est soumise à Guy** (`$extrait` à la validation seulement, une phrase neutre au rendu, sans
  sélecteur facture ou avoir) ; en attente de sa décision (2026-12-12), la fiche garde la variante riche, non tranchée
  (D11, Q ouverte). **MEDIUM 2** : D3 énumère toutes les entrées de `paginer` (hauteurs et ordonnées : 159 et 244, pas,
  planchers, réserve du pied, deux hauteurs du bloc de fin, section, 249) ; aucune constante lue en interne ; test de
  blocs génériques aux valeurs différentes ; mutation M19. **LOW (12)** : L1 compléments de l'AC-1b (avoir, rappel de
  quatre lignes, récapitulatif de cinq lignes, commentaire au plancher, conditions de paiement avec rappel) ; L2 M6 de
  fix-1363 reformulée et deux restes ; L3 AC-15 aligné sur R053 à R058 ; L4 (A) identique sur toute page ; L5
  ordonnées de « À reporter » et du bloc de fin ; L6 dernière rangée à 29, frontière testée sur `paginer` seule ; L7
  Q5 (b) corrigée (recul, reliquat, report sur factures courantes, AC, mutations, manuel, note de version, recette) ;
  L8 AC-7 et zone TVA ; L9 estimation à quatre jours à quatre jours et demi ; L10 greps, première ligne refusée,
  en-tête court qui peut recouvrir le titre ; L11 l'étape 0 n'attend pas le contributeur ; L12 captures ajoutées.
  Tendance : 0/0/5/17 puis 0/0/2/12 ; une passe de plus est due (Review Iteration Rule), après décision de Guy sur D11.
- 2026-12-12 : **décisions de Guy**, inscrites sans code. **Q5 : variante (a)** (la section de paiement part seule en
  page 2, le corps de la facture reste sur la page 1) ; la variante (b) est écartée et réduite à un paragraphe. **D11 :
  variante simple** (message de validation avec numéro de ligne et `$extrait`, phrase neutre au rendu) ; **le premier
  recyclage est clos par la variante simple**. Alignés : D5, D10, D11, AC-11, AC-12, AC-15, AC-16, tâches (`kesh-api`,
  `kesh-i18n`), tests HTTP, mutations M20 et M21, manuel, `api-external.md`, notes de version, taille, fix-1363. Les
  encarts « en attente » sont retirés. Une passe de validation de plus est due (Review Iteration Rule).
- 2026-12-12 : remédiation de la **passe de validation P3** (Opus 5.5 ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 9 LOW ; rapport
  `kesh-gate-logs/fix1374/validation-P3.md`), **un lot, aucun code**. **MEDIUM-1** : la tâche de l'étape 0 renvoie aux
  dix pièces de l'AC-1b et les nomme ; le contrôle de l'orchestrateur compte 10 fichiers de fixtures avant tout code.
  **LOW** : L1 AC-16 et `pdf-error` décrivent le seul message du rendu, sans argument, le code restant dans
  `SERVER_RESOLVED_CODES` ; L2 `$extrait` = première ligne non vide, ligne fautive de l'AC-11 au rang 2 ou plus ; L3
  garde T4 (`textes_coherents.rs:3434-3452`) inventoriée ; L4 44 rangées, non 45 ; L5 bornes de l'exemple du cas (B)
  corrigées (9 à 25 sans récapitulatif, 7 à 24 avec deux lignes, 5 à 22 avec cinq lignes et arrondi ; manuel sans
  chiffre fin) ; L6 `paginer` reçoit `content_floor` et ajoute seule le bloc de fin, la hauteur de la section n'est plus
  une entrée ; L7 le lot de rappels garde `details { message }` seul ; L8 manuel : « À reporter » au pied de chaque page
  suivie d'une page de lignes, colonnes précisées ; L9 recette : capture du message neutre du rendu. Tendance : 0/0/5/17,
  0/0/2/12, puis 0/0/1/9 ; une passe de plus est due, ciblée possible (la remédiation ne touche que la fiche).
- **2026-12-12 — clôture de la validation (P4, ciblée).** P4 (Haiku, passe ciblée sur le seul commit `cdf0e2d3c`) :
  0/0/0/3, les dix constats de P3 fermés. Ses trois LOW et le résidu, tous de texte, corrigés par l'orchestrateur et
  vérifiés par `grep -nF`, sans passe de plus : N1 la parenthèse « cas le plus fréquent » rattachée au cas (B) ; N2
  annotation datée au résumé de Q5 (bornes sans récapitulatif de TVA) ; N3 la règle de `SERVER_RESOLVED_CODES` dite
  comme règle ; résidu : le titre du test `pdf-error.test.ts:26` entre dans la tâche du frontend. **Boucle de
  validation terminée** : 0/0/5/17 (P1 Opus), 0/0/2/12 (P2 Sonnet), 0/0/1/9 (P3 Opus), 0/0/0/3 (P4 Haiku, ciblée).
  Premier recyclage (D11) soumis à Guy et clos par la variante simple ; décisions de Guy : Q5 (a) et D11. Fiche
  `ready-for-dev`.
- 2026-12-12 — **développement, consigne de l'orchestrateur** (après la réponse de l'agent de Beat sur le recoupement de
  `pdf.rs`) : les deux hauteurs du bloc de fin de D3 sont la sortie d'**une seule fonction**,
  `hauteurs_du_bloc_de_fin(&InvoicePdfData)`, calculée depuis les données de la pièce ; `paginer` la reçoit comme une
  entrée et reste générique. *Motif* : la story 85-6 de Beat ajoutera ses mentions au bloc de fin. Le contenu et la
  hauteur du récapitulatif ne changent pas.
- 2026-12-12 — **développement terminé** (`bmad-dev-story`, Opus 5.5), statut `review`. Commits `5e251ab30` (étape 0),
  `1dedc3bab` / `ffec4bf11` (`paginer` rouge puis verte), `6e658e24c` (tests PDF rouges), `47b9ba9c0` (dessin paginé,
  refus D9, API, i18n, frontend, manuel), `a6b80159b` (tests HTTP verts), `f12d9accc` (AC-7 au taux de 8,1 % après la
  mutation M9 survivante). Gate ciblé vert ; 19 mutations jouées et tuées (M17 non jouable, M18 au contrôle de
  l'orchestrateur) ; captures du PDF faites, captures de l'écran à prendre avec l'E2E. Gate complet et E2E complet à
  l'orchestrateur. Aucune décision de Guy ni de l'orchestrateur rouverte.
- 2026-12-12 — **remédiation de la revue de code P1** (Opus 5.5 ; 0/0/4/7). Commits `1c3c275fa` (tests : M1, M4, L1),
  `414746fee` (L2, L5, L6, L7), `ce0158394` (documentation : M2, L3). **M1** : `ac5` et `ac6` exigent sur la page 2 le
  titre, le numéro et les deux noms au-dessus du séparateur ; la mutation « en-tête court seulement si `page.tableau` »
  les fait rougir (2 rouges, journal `mutation-M1.log`), restaurée. **M2** : le ⚠️ de `api-external.md` est retiré,
  l'extension est un ajout (« prochaine release planifiée »), l'historique de la v0.20.0 est rétabli. **M3** : captures
  de l'écran et spec `invoice-validation-pdf.spec.ts` rejouée seule (verte), sur une base jetable, dans
  `kesh-gate-logs/fix1374/captures/ecran-*.png` (refus D9 à la validation, message neutre au téléchargement d'une
  facture et d'un avoir) ; l'E2E complet reste à l'orchestrateur. **M4** : trois tests HTTP (dix lignes figées sur deux
  pages ; avoir de soixante lignes ; refus D9 de l'avoir). **L1** plancher de la dernière page d'un avoir ; **L2**
  `kesh_qrbill::premiere_ligne_imprimee` ; **L3** « une page en offre 44 » au manuel ; **L4** journaux sans diff,
  retenu pour l'avenir ; **L5** limite écrite au doc-comment ; **L6** `fin_tassee` / `fin_reservee` ; **L7** test de la
  hauteur mesurée au PDF en (B) et (C). Gate ciblé : fmt, clippy `-D warnings` (qrbill, api), nextest `kesh-qrbill` 172
  verts, binaires `invoice_pdf_e2e`, `invoice_frozen_pdf_e2e`, `invoice_validation_pdf_e2e` 69 verts, test de
  l'extrait vert ; manuel construit hors dépôt, phrase vérifiée au PDF aplati. **D5** (chevauchement préexistant des
  conditions et du bloc de rappel) : la fiche ne cite aucune issue ; à ouvrir par l'orchestrateur après contrôle de
  doublon.
- 2026-12-12 — **revue de code P2** (Sonnet 5.5 ; 0/0/0/8) : P2 Sonnet : 0/0/0/8, corrigés en un lot. L1 borne de
  l'exemple (22 à 25 lignes environ, selon le récapitulatif) ; L2 deux mentions de version retirées du corps du manuel ;
  L3 et L4 `api-external.md` (historique de la v0.20.0 avec « aucun `details` », `details` de
  `INVOICE_TOO_MANY_LINES_FOR_PDF` marqué ajout, `INVOICE_NOT_PDF_READY` précisé à « ce code ») ; L5, L6, L7 écrits
  au Dev Agent Record ; L8 une phrase au manuel (R1219). Une passe ciblée sur le texte (`grep`) clôt la boucle.
- 2026-12-12 — **revue de code P3** (Haiku 5.5, ciblée sur `26f5ce92f` ; 0/0/1/2). M1 : l'exemple de R1219 était
  faux, le code rend « Łódź » en « Lódz » (le ó est en WinAnsi ; `texte.rs:297`, `pdf.rs:6958`) ; corrigé.
  L1 : la borne de R1213 devient « 20 à 25 lignes environ » (récapitulatif de cinq lignes : 20). L2 : l'historique de
  la v0.20.0 de `api-external.md` est rétabli en substance, sans le conseil d'action d'origine ; laissé tel quel.
  Correctif de texte seul, remédié par l'orchestrateur ; passe ciblée P4 à suivre (règle : un MEDIUM appelle une passe).
- 2026-12-12 — **revue de code P4** (Sonnet 5.5, ciblée sur `0489c6ae1` ; 0/0/0/3). R1219 juste. L1 et L3 : la borne de
  R1213 devient « jusqu'à 26 lignes au plus, moins quand le récapitulatif est long » (calcul de la passe : 26 sans
  récapitulatif ni conditions, 20 pour cinq lignes de récapitulatif avec conditions) ; corrigé par `grep`, texte seul,
  sans passe de plus. L2 : un récapitulatif de plus de cinq lignes reste possible (taux non bornés) ; la nouvelle
  formule le couvre. **Boucle de revue terminée en 4 passes** : P1 Opus 0/0/4/7, P2 Sonnet 0/0/0/8, P3 Haiku ciblée
  0/0/1/2, P4 Sonnet ciblée 0/0/0/3.
- 2026-12-13 — **Gate complet sur `93522a9cc`** (idefix, run 20261212-231159) : frontend vert ; E2E 689 passés, 7 échecs
  = les sept de la KF-029 ; gate-ci 6021 passés, **1 échec** : le garde `lexique_sondes`
  (`chaque_item_de_test_des_sources_se_range_dans_une_forme_connue`) ne connaissait pas le module de tests
  `mod pagination` de `pdf.rs`, ajouté par la story. Corrigé par l'orchestrateur (fichier de test seul : l'entrée
  rejoint l'ensemble clos, tableau porté de 36 à 37) ; garde vert en local (4/4). gate-ci rejoué au serveur d'exécution.
- 2026-12-13 — **gate-ci sur `66dba7c7a`** (idefix, run 20261213-020247) : 7618 passés, 0 échec ; c'est le garde `lexique_sondes` corrigé. **Reprise de `main`** (987ee0309) par l'orchestrateur : seul conflit, `sprint-status.yaml`, gardé des deux côtés. Sept marqueurs de `facturation.tex` entraient en collision avec des marqueurs entrés dans `main` depuis le départ de la story. Ils sont renumérotés : R1209→R1562, R1210→R1563, R1211→R1564, R1215→R1565, R1216→R1566, R1217→R1567, R1218→R1568, au manuel et dans cette fiche. Après la renumérotation, aucun doublon ne s'ajoute à ceux de `main`.
- 2026-12-13 — **Gate complet sur `b7a45cb63`** (idefix, run 20261213-104451, tête après reprise de `main` et captures) :
  - gate-ci : 7638 passés, 0 échec ;
  - frontend : vert ;
  - E2E : 688 passés, 8 échecs, soit les sept de la KF-029 plus `bank-import.spec.ts:130`.

  L'échec `bank-import.spec.ts:130` est classé en pollution, pour trois raisons :
  - la spec est étrangère à la story, et le diff ne touche pas l'import bancaire ;
  - l'assertion porte sur le nombre de lignes de la liste des imports, compté avant et après ; un autre test qui importe en parallèle le fausse (attendu 0, reçu 1) ;
  - le même échec est apparu sur une branche sans rapport (story 58-3, run 20261127-040449).
