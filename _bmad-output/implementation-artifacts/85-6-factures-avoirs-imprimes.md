# Story 85-6 : Factures et avoirs imprimés — pied et mentions

Status: done

Epic 85 « Les documents codés » (TVA-5). Aucune migration. Le PDF de la facture et de l'avoir montre le pied décidé et
les mentions de TVA que le code de chaque ligne appelle.

## Story

En tant que **comptable**,
je veux **que la facture et l'avoir imprimés montrent le net, la TVA par taux (avec sa base) et le brut, et portent la
mention légale qu'appelle le code d'une ligne (exportation, prestation à l'étranger, exonérée, exclue)**,
afin que **le document remis au client soit conforme (art. 26 LTVA) et prouve l'exonération ou le lieu de la
prestation, sans que je l'écrive à la main**.

## Contexte

- Droit : art. 26 LTVA (mentions de la facture : taux et montant de TVA ; exonération) ; plan des factures, point 3
  (mentions par code), point 2 (numéro TVA du client), point 1 (pays), point 7 (une facture importée garde son PDF
  d'origine : hors périmètre) ; décision du 2026-12-06 (pied : net, TVA par taux, brut).
- PDF : `crates/kesh-qrbill/src/pdf.rs` — récapitulatif `recap_lines` (`pdf.rs:2152` : sous-total HT, une ligne
  « TVA x % » par taux sans sa base, arrondi, total), réserve de hauteur `plancher_des_lignes` (~l. 752) et contrôle
  de capacité (Epic 49), `generate_credit_note_pdf` (`:232`) ; données `InvoicePdfData` (`types.rs:120`, `vat_lines`
  issues de `vat_breakdown_by_rate`, commentaire l. ~149), `InvoiceVatLinePdf` (`types.rs:224`), `QrBillI18n`
  (`:237`). Assemblage : `crates/kesh-api/src/routes/invoice_pdf_service.rs`, `invoice_pdf.rs`,
  `issued_invoice_pdf.rs` (PDF figé, `invoices.pdf_language`, `pdf_frozen_at`).
- Registre : C-0-9 (langue des mentions = langue du document) ; 85-3 (`pied`, et AC-8 : le service d'assemblage est déjà
  branché sur `pied` — montant de la QR = `Pied.total`, récapitulatif tiré de `par_taux` filtré aux taux > 0,
  capacité calculée sur le pied — **sans changer `InvoicePdfData`**) ; 85-4a (codes des lignes, `supply_country`,
  `customer_vat_number`, AC-12) ; `vat_registrations.vat_number` (numéro de l'inscription, conception § 2.1 ; stocké normalisé `CHE` + 9 chiffres, mis en forme à l'impression, AC-11).
- **Ce que le code est, lu pour cette fiche** (worktree de l'epic) :
  - il n'existe **pas de PDF de brouillon** : `render_document` refuse `status != "validated"`
    (`invoice_pdf_service.rs`, `AppError::InvoiceNotValidated`). La facture se rend par `issued_invoice_pdf::get_or_freeze`
    (figée **au premier téléchargement ou envoi**, non à la validation : une facture validée jamais téléchargée n'a pas
    de PDF figé), `refreeze` (fichier figé perdu) la rend de nouveau. **Rappel** : jamais figé, régénéré à chaque envoi
    (`PdfDocument::Reminder`, #502). **Avoir** : jamais figé (`rendu_avant_apres.rs`, en-tête), rendu à chaque demande
    par `credit_notes::get_credit_note_pdf`.
  - **langue** : facture et rappel dans la langue du **client** (`client_language`, repli `instance_language`), non
    dans `pdf_language` — celle-ci n'est que l'estampille de la langue du PDF figé ; l'**avoir** se rend dans
    `state.config.locale`, la langue de l'installation (`credit_notes.rs`, `build_i18n(&state.i18n,
    state.config.locale)`).
  - capacité : 8 lignes imprimées sans récapitulatif (première ligne à 159 mm, pas de 5 mm, plancher
    `SEP_Y` 105 + 15 + `4,5 n + 1` mm pour un récapitulatif de `n` lignes) ; chaque ligne de récapitulatif en plus coûte
    près d'une ligne de tableau. `controler_les_lignes(lignes, vat_lines, rounding)` (public, pur) est appelé à la
    validation par `controler_la_capacite_du_pdf`, **avant** d'attribuer un numéro ; le rendu garde le même plancher
    (`TooManyLines`) ; l'en-tête a sa propre garde (`HeaderOverflow`, colonne gauche seulement, `pdf.rs` l. 682).
  - `InvoicePdfData` est construit en une cinquantaine de sites (`kesh-qrbill` : `pdf.rs` tests, `lignes_du_recap`,
    `tests/{golden_test,specimen,rendu_avant_apres}.rs`, `examples/capture_qr_facture.rs` ; `kesh-api` :
    `invoice_pdf_service.rs`, `credit_notes.rs`, `email_test/specimen.rs`, `qr_decode.rs`).

## Acceptance Criteria

### Le pied

1. **AC-1** — `InvoicePdfData` porte le `Pied` de 85-3 (`kesh_core::accounting::pied`, dont `kesh-qrbill` dépend déjà) à
   la place de `subtotal_ht` et `vat_lines` ; `InvoiceVatLinePdf`, `vat_lines_pdf` (`invoice_pdf_service.rs`) et le
   commentaire de `types.rs` sur la source du récapitulatif sont **retirés** (**borne avec 85-3** : 85-3 retire
   `vat_breakdown_by_rate`, fait de `vat_lines_pdf` une projection de `par_taux` filtré aux taux > 0 et met le
   commentaire à jour **sans changer la forme** de `InvoicePdfData` ; 85-6 change la forme et retire la projection —
   aucune des deux ne recalcule ce que l'autre porte) : plus aucun calcul ni
   agrégation de TVA dans `kesh-qrbill` ni dans l'assemblage, le pied est construit **une fois** par l'appelant (facture,
   rappel, avoir, spécimen de l'e-mail) par `pied(..., règle de la pièce, ArrondiPied::Fige(rounding_amount))` — sauf
   le contrôle de capacité de la validation, qui reçoit le pied **tel que la validation le figera**
   (`ArrondiPied::Calcule`, le même calcul que `validate_invoice`, 85-3 AC-8), jamais un second. La QR porte
   `Pied.total` (inchangé : 85-3 AC-8). `InvoicePdfData` reçoit aussi, résolus par l'appelant : `mentions:
   Vec<MentionTva>` (déjà filtrées par AC-8, ordonnées, autoliquidation comprise), `creditor_vat_number:
   Option<String>` et `debtor_vat_number: Option<String>` (déjà mis en forme, AC-10, AC-11), `supply_country:
   Option<String>` (AC-10). Les 48 sites de construction (`grep -rn "InvoicePdfData {"` rend 49 occurrences, la définition de `types.rs:120` comprise ; relevé de la passe P3) se mettent
   à jour par **un constructeur de test unique** par crate (pas de copie de la structure dans chaque test : DRY) ; il est écrit pour qu'un champ neuf d'une story voisine (88-3b : `affichage_des_prix`, `net` par défaut) s'y ajoute **en un seul endroit**, sans que 85-6 le pose.
2. **AC-2** — Le **pied imprimé**, dans cet ordre : *Net*, une ligne par taux strictement positif — libellé *TVA
   ‹taux› sur CHF ‹base›* (`TauxPied.taux`, `TauxPied.net`), montant `TauxPied.tva` dans la colonne des montants
   (`col_tot`) —, *Brut*, *Arrondi* (si non nul **au centime**, règle actuelle de `recap_lines`), puis le *Total* gras
   existant. **Il ne s'imprime que s'il existe un taux > 0 ou un arrondi non nul** (comportement actuel : société non
   assujettie, document entièrement à 0 % — exportation, prestation à l'étranger —, total rond : le seul *Total*, sans
   *Net* ni *Brut* qui le répéteraient). **Place** (C-6-9) : la colonne des libellés d'aujourd'hui (`col_unit` à
   `col_tot`, 50 mm, 23 caractères au calibrage de `REMINDER_LABEL_MAX_CHARS`, `pdf.rs:2132`) ne loge pas *TVA 8,1 % sur
   CHF 1'234'567.89* (30 caractères, davantage en allemand) : les libellés du pied partent de `col_qty` (70 mm jusqu'à
   `col_tot`), **et seulement quand le pied s'imprime** : le filet au-dessus, les lignes *Net*, *TVA …*, *Brut*, *Arrondi* et le *Total* partent alors de `col_qty` (alignement) ; sans pied (le seul *Total*), filet et *Total* restent à `col_unit` comme aujourd'hui, l'empreinte d'une pièce sans TVA ni arrondi ne bouge pas, à l'écriture des taux de la colonne *TVA* près (AC-16 ; elle change dans les quatre langues, C-6-12) ; le bloc du rappel garde `col_unit`. La borne `PIED_LIBELLE_MAX_CHARS` calibrée comme `IDENTITY_MAX_CHARS` (46
   caractères pour 100 mm, soit 32), et **une base n'est jamais tronquée** : test sur le libellé le plus long (base
   `9'999'999.99`, taux 8,1, quatre locales) qui exige l'égalité avec le libellé non borné. **Écriture des taux**
   (décision du mainteneur du 2026-12-10, alignée sur la release des Epics 81 à 83, C-6-12) : **les quatre langues passent
   par la fonction unique** `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a, C-4a-23), qui rend **les mêmes
   chaînes que l'écran** : nombre sans zéro final, virgule en français et point ailleurs, « % » de la locale — français
   `8,1 %`, allemand `8.1 %` (**espace ordinaire**), italien et anglais `8.1%` ; taux entier `8 %` ou `8%`, nul `0 %`
   ou `0%`. **Le « % » fait partie de la chaîne rendue** : aucun appelant n'en ajoute un (ni `format!("{}%", …)`, ni
   gabarit `{ $rate } %`), et c'est **cette chaîne, et aucune autre**, que les tests des Epics voisins (86-4a, 88-3b) citent
   comme « la forme fixée par 85-6 ». Libellés complets du pied, par locale, pour le taux 8,1 et la base `1'234.00` :
   français `TVA 8,1 % sur CHF 1'234.00`, allemand `MWST 8.1 % auf CHF 1'234.00`, italien `IVA 8.1% su CHF 1'234.00`,
   anglais `VAT 8.1% on CHF 1'234.00` (mots *sur/auf/su/on* : clés positionnelles, AC-13) ; colonne *TVA* du tableau : la
   seule chaîne `8,1 %`, `8.1 %`, `8.1%`, `8.1%` (largeur de la colonne mesurée au rendu, le « % » plus l'espace tenant
   dans `col_vat`). Elle sert le pied (`MWST 8.1 %`, aujourd'hui `8.1%` à une décimale, `pdf.rs:2181`), la colonne *TVA* du
   tableau des lignes (aujourd'hui `8.10%`, deux décimales, `pdf.rs:791`) et le format compact d'AC-5 : le
   `format_ch(taux, 1)` et le `format_ch(taux, 2)` d'aujourd'hui n'écrivent plus de taux (`8.0%` devient `8 %` ou `8%`,
   `0.00%` devient `0 %` ou `0%`). **Seule exception : un PDF figé** (`get_or_freeze`) **garde sa forme**, jamais
   réécrit ; une pièce non encore figée, un rappel et un avoir prennent la nouvelle. Les **montants**
   gardent l'écriture suisse de `format_ch` (point décimal, apostrophe des milliers) dans toutes les langues.
3. **AC-3** — **Aucun montant d'une pièce existante ne change** : sur une pièce `per_line` (toute pièce d'avant
   l'epic), les montants imprimés — total, TVA par taux, arrondi, QR — sont **égaux au centime** à ceux du rendu d'avant
   (la base par taux et le brut sont des lignes ajoutées) ; test avec **pour oracle les nombres extraits du texte du
   rendu d'avant** (références figées de `tests/fixtures/avant-0.20.0/` et totaux d'or), non un recalcul par `pied`. Les **taux**, dont l'écriture change (AC-2, C-6-12), sont **exclus** de l'oracle : seuls les montants s'y comparent.
   Un **PDF figé** n'est jamais réécrit (`get_or_freeze` le sert tel quel) : seuls suivent le format neuf une première
   génération, une régénération `refreeze`, un **rappel** (toujours régénéré) et un **avoir** (jamais figé). Une facture
   validée avant l'epic et jamais téléchargée prend donc le format neuf à son premier téléchargement (manuel, AC-14).

### Capacité

4. **AC-4** — La réserve de hauteur compte **le pied (n lignes) et les lignes de mentions** : `plancher_des_lignes` reçoit
   `lignes_du_pied` et `lignes_de_mentions` ; le dessin et la réserve lisent **les mêmes deux listes** (fonctions pures
   `lignes_du_pied` et `lignes_de_mentions`, motif de `recap_lines`) ; **la même liste commune accueille la ligne de
   note du PDF** (C-6-14) : une troisième fonction pure `lignes_de_note(pièce, i18n)`, que lisent aussi la réserve et le
   dessin, **vide** tant qu'aucune story n'y écrit (la note de conversion d'affichage de 88-3b, « Montants des lignes
   convertis pour l'affichage ; le total fait foi », y entre sans second compte ni seconde réserve) ; le contrôle de la
   validation la calcule **comme si elle s'imprimait** (88-3b la réserve toujours : le réglage d'affichage peut changer
   entre la validation et le premier rendu), et `format_du_pied` (AC-5) décide **sans elle** : une note qui ne tient pas
   sur une pièce ancienne pleine est **omise au rendu, jamais le rendu refusé** (la décision d'omettre est celle de la
   story qui pose la note). `controler_les_lignes` change de signature
   (`pied` et mentions, au lieu de `vat_lines`) et `controler_la_capacite_du_pdf` calcule les mentions **de la même
   fonction** que le rendu, depuis les codes des lignes et le client **tel que la validation le figera** (85-4a AC-12 :
   `address_country` et `vat_number` du contact) ; la validation refuse comme aujourd'hui (`InvoiceLinesDoNotFitPdf`).
   **Réserve prudente** (C-6-11) : le contrôle de la validation compte les mentions **comme si la date était
   assujettie**, quel que soit le statut du moment — une inscription posée plus tard avec effet rétroactif ferait
   apparaître au rendu des mentions que le contrôle n'aurait pas comptées, et une pièce codée ne tombe jamais en compact
   (AC-5) : elle deviendrait inimprimable. Le contrat de 49-4a devient « contrôle accepté ⇒ rendu accepté » (la
   réciproque ne vaut plus à une date non assujettie, écrit au doc-comment de `controler_les_lignes`).
   **Dessin des mentions** : sous le *Total*, **sur toute la largeur** (`col_desc`, comme la note des frais du rappel),
   **coupées** en lignes de texte sans rien tronquer par `couper_ligne_a(texte, COMMENTAIRE_LARGEUR, COMMENTAIRE_TAILLE)`, la coupe de `lignes_de_commentaire`, sans passer par `texte_de_commentaire` (les textes des mentions sont des clés i18n fixes : un test exige qu'ils ne portent que des caractères WinAnsi, faute de quoi la mesure ne serait pas celle de la chaîne dessinée ; une mention
   légale ne se tronque pas) ; `lignes_de_mentions` rend le nombre de lignes **coupées**, que la réserve compte. Ordre
   sous le total : mentions, puis bloc du rappel (réservé), puis conditions de paiement (`payment_terms`, aujourd'hui
   seulement bornées au plancher, `pdf.rs:862-870`) : test à la place exacte, avec mentions et conditions, qu'aucun
   texte ne se superpose (ordonnées relevées par `texte_pdf`).
   Test aux limites : une ligne de plus que la place = refus, à la place exacte = accepté, **avec** et **sans**
   mention, avec un et deux taux, une mention coupée sur deux lignes ; oracle : le rendu lui-même (`TooManyLines`),
   comme `49-4a` ; **avec une ligne de note** (liste de `lignes_de_note` non vide, injectée au test : la liste est
   commune, 85-6 n'en produit aucune) : place exacte = acceptée, une ligne de plus = refusée, et la réserve du contrôle
   égale celle du dessin.
5. **AC-5** — **Aucune facture déjà validée ne devient inimprimable** (C-6-4). Le format du pied est choisi par **une
   fonction pure unique** (`format_du_pied`) : *complet* (AC-2) ; *compact* — le récapitulatif d'avant (*Sous-total*,
   *TVA x %*, *Arrondi*, mêmes montants) — **seulement** pour une pièce dont aucune ligne ne porte de code **et** dont
   le format complet ne tiendrait pas sur la page alors que l'ancien tenait (typiquement une pièce d'avant l'epic, validée sous l'ancien
   contrôle ; la fonction ne connaît pas la date de validation : une pièce neuve non codée à la même limite est aussi rendue en compact, et acceptée à la validation par la même fonction). Une pièce codée est contrôlée à la validation en format complet : elle ne tombe jamais en compact.
   `format_du_pied` reçoit le plancher du document (séparateur QR d'une facture, `CONTENT_FLOOR_NO_QR` d'un avoir) et
   décide sur la mise en page **sans bloc de rappel et sans ligne de note** (AC-4, C-6-14) ; le rappel prend le format de sa facture (une facture et son
   rappel ne montrent pas deux pieds différents). Tests : pièce non codée à la limite de l'ancienne capacité → rendue en
   compact, mêmes montants ; avoir ancien de même ; pièce codée à la limite → refusée à la validation.
6. **AC-6** — Le **rappel** (`PdfDocument::Reminder`) reprend le pied et les mentions de sa facture (même construction) ;
   la limite de capacité du rappel d'une facture qui remplit sa page (manuel, décision du 2026-11-20) reste telle,
   et le manuel la dit à jour avec le pied neuf. L'**avoir** n'a pas de QR : sa capacité est la page entière.

### Les mentions

7. **AC-7** — Les **mentions** se déterminent **par le chiffre (`form_box`) et le genre du code de chaque ligne**, jamais
   par son nom, par **une table unique** de `kesh-core` : `fn mention_du_chiffre(genre: VatCodeKind, chiffre: u16) ->
   Option<MentionTva>` (`MentionTva` : `Exoneree`, `ALetranger`, `Exclue`, `ProcedureDeDeclaration`), **totale** sur les
   chiffres fixes de `VatCodeKind::form_boxes()` des genres `Sale` et `Outside` :
   - 220 → *Exportation ou prestation exonérée de la TVA suisse (art. 23 LTVA)* — ce chiffre porte deux codes du jeu
     (exportation de biens ; autres prestations exonérées, dont l'art. 107 LTVA) : l'article cité est celui de
     l'exonération, le texte reste **marqué « à confirmer » au manuel** (Q-6-2) ;
   - 221 → *Prestation fournie à l'étranger, non soumise à la TVA suisse* ;
   - 225 → *Transfert selon la procédure de déclaration (art. 38 LTVA)* ;
   - 230 → *Prestation exclue du champ de l'impôt (art. 21 LTVA)* ;
   - **205, 235, 280, 900, 910 et l'absence de chiffre** (code imposable, chiffre déduit du taux) → `None`, **écrit
     comme tel** : le test énumère les chiffres de `form_boxes()` et exige pour chacun une entrée ou un `None`
     déclaré (un chiffre neuf, au jeu de l'Epic 86 par exemple, rougit le test au lieu de se taire).
   La table lit le genre et le chiffre du code **quelle que soit sa juridiction** : le chiffre est la classification
   suisse de la ligne (note de TVA internationale § 7 ; addendum : `form_box` est le chiffre du décompte suisse).
   Une **catégorie** n'est imprimée qu'**une fois**, sous le *Total* (C-6-1), dans l'ordre 220, 221, 225, 230 ; le texte
   est tiré de la clé de catalogue de la mention, **présente dans `I18N_KEYS`** (test : toute clé de la table y figure).
   Ligne sans code : aucune mention.
8. **AC-8** — **Quand les mentions s'impriment** (C-6-5) : seulement si la société est **assujettie à la date du
   document** (date lue ci-dessous ; `statut_a_la_date`, 81-1c, lu par `vat_settings::status_at` — l'inscription qui couvre le jour **et** son année réglée), **quelle que soit la
   méthode** (une facture en TDFN ou en forfaitaire garde ses lignes codées, 85-4a C-0-4, et ses mentions). Une date
   non assujettie : ni mention, ni autoliquidation, ni *N° TVA* **de la société** (l'*IDE* comme aujourd'hui, AC-11 :
   la société n'a pas à citer une exonération d'une TVA qu'elle ne perçoit pas) ; le *N° TVA client* figé et le pays
   (AC-10) s'impriment, eux, quel que soit le statut (identification du client, sans effet de TVA). **Date lue**
   (C-6-13) : pour la facture et le rappel, celle de la facture (`invoices.date`) ; pour l'**avoir**, **la sienne**
   (`credit_notes.date`), celle de sa contre-passation, à laquelle 85-5 (AC-1, étape 2) décide aussi de coder ou de
   replier ; pour le spécimen de l'e-mail, sa date fictive. Le statut se lit par **le seul lecteur existant**,
   `kesh_db::repositories::vat_settings::status_at` (inscription **suisse, régime domestique** : `FILTRE_SUISSE`), jamais
   par une seconde requête ni un second filtre.
9. **AC-9** — **Autoliquidation** : en plus de la mention 221 — donc seulement quand celle-ci s'imprime (AC-8) —,
   *Autoliquidation par le destinataire (reverse charge)*
   si le **pays figé** de la facture (`supply_country`) est un État de l'Union européenne **et** que le **numéro TVA
   figé** du client (`customer_vat_number`) existe. Liste des États de l'UE : constante nommée et datée
   `ETATS_DE_L_UE` de `kesh-core`, en **codes ISO 3166-1 alpha-2** (`GR`, non `EL` ; vingt-sept États, hors
   Royaume-Uni), corrigée en un endroit (C-6-3). **Pays inconnu (`NULL`) ou numéro absent : pas d'autoliquidation**
   (on n'affirme que ce dont on est sûr). Le texte est marqué « à confirmer » (Q-6-1). Pays et numéro se lisent sur la
   **facture** (figés, 85-4a AC-12) ; pour un **avoir**, sur **la facture d'origine** (l'avoir ne porte ni pays ni
   numéro : il reprend ceux de sa facture, le client d'un avoir étant celui de la facture).

### Client, société, langue

10. **AC-10** — **Numéro TVA du client** : *N° TVA client* (libellé distinct du *N° TVA* de la société, AC-11 : deux
    lignes « N° TVA » sur la même page seraient ambiguës) — `customer_vat_number` figé de la facture, sinon celui de la
    facture d'origine pour un avoir — dans le **bloc de droite** (`build_meta_lines`, en fin de bloc), et non sous
    l'adresse : la colonne gauche est surveillée par `HeaderOverflow` (`pdf.rs:681`), et une ligne de plus la ferait
    déborder sur des documents qui tenaient. **Mise en forme** : un numéro suisse, stocké normalisé (`CHE` + 9 chiffres,
    85-4a AC-11), s'imprime par `CheNumber::formatted` (`CHE-123.456.789`) suivi du suffixe de la langue
    (la clé existante `invoice-pdf-vat` : TVA, MWST, IVA, VAT — aucune clé de suffixe neuve, DRY) ; un autre numéro tel qu'il est stocké (2 à 20 lettres ou
    chiffres). Le numéro n'est **jamais tronqué** par la borne `META_MAX_CHARS` (32, `pdf.rs:361`) : si *libellé :
    numéro* la dépasse (libellé de 15 caractères et numéro de 20, par exemple), le numéro passe seul à la ligne
    suivante du bloc (un `META_LINE_STEP` de plus ; la colonne de droite a ~90 mm de marge, aucune garde ne la
    surveille) ; test sur un numéro de 20 caractères dans les quatre locales. Le cas **courant** passe déjà la borne : *N° TVA client : CHE-123.456.789 TVA* fait 35 caractères en français, le numéro suisse mis en forme va donc d'ordinaire seul sur la ligne suivante (le test du cas courant le couvre). **Pays** (plan, point 1 ; ligne 85-6 du fichier d'epic) : l'adresse imprimée
    est le texte libre `contacts.address` (`debtor_address_lines`, `invoice_pdf_service.rs`), qui ne porte pas
    forcément le pays ; le pays figé (`supply_country`, sinon celui de la facture d'origine pour un avoir) s'imprime
    donc dans le même bloc (*Pays : DE*, code ISO) **s'il est connu et hors de `TERRITOIRE_SUISSE`** (85-4a) — un
    client suisse ou liechtensteinois n'en a pas besoin, un pays inconnu ne s'invente pas (C-6-10). Il n'existe pas de
    PDF de brouillon : aucun cas « numéro du contact du moment ».
11. **AC-11** — **Numéro TVA de la société** (art. 26 al. 2 let. a LTVA : l'identification de l'assujetti, avec la
    mention TVA) : si la société est assujettie à la date du document (AC-8), elle imprime *N° TVA* avec le numéro de
    l'inscription qui couvre ce jour. Ce numéro est **stocké normalisé** (`CHE` + 9 chiffres,
    `entities/vat_settings.rs:28`) : il s'imprime par `CheNumber::formatted` suivi du suffixe de la langue (même clé
    qu'AC-10, `invoice-pdf-vat`), soit `CHE-123.456.789 TVA` en français, `… MWST` en allemand. **Place** (C-6-6, C-6-8) : si l'émetteur a un
    *IDE* (`companies.ide_number`), la ligne *IDE* **devient** la ligne *N° TVA* — même nombre de lignes d'identité, même
    garde ; **s'il n'en a pas**, la boucle d'identité (`pdf.rs:563-603`) ajouterait une ligne et 6 mm à la colonne
    gauche, surveillée par `HeaderOverflow` : une facture validée avant l'epic et jamais téléchargée deviendrait
    inimprimable (contraire à AC-5) — le *N° TVA* va alors **dans le bloc de droite**, en tête des lignes ajoutées par
    cette story. Non assujettie : l'*IDE* comme aujourd'hui. **Lecture** : `entete_de_la_societe(company)` est pure et
    sans date (`invoice_pdf_service.rs:583`) ; elle reste la seule lecture des champs de la société et reçoit en plus le
    numéro de l'inscription (`Option<&str>`), que l'appelant lit **une fois** à la date du document par le lecteur
    d'AC-8. `status_at` rend une `Inscription` sans numéro (`vat_settings.rs` de `kesh-core`) : le numéro se lit sur la
    ligne `VatRegistration` que `status_at_on` charge déjà (variante qui la rend, même requête, même `FILTRE_SUISSE`),
    jamais par une seconde requête. Vaut pour la facture, le rappel, l'avoir et le spécimen (garde statique
    `entete_lue_dans_la_seule_fonction_partagee` verte).
12. **AC-12** — **Langue** : mentions et libellés du pied dans la langue du document — pour la facture et le rappel, celle
    du client (`client_language`, repli `instance_language`) ; pour l'**avoir**, celle de son rendu actuel,
    `state.config.locale` (la langue de l'installation), **inchangée** par cette story (C-6-7 : le client peut recevoir
    un avoir dans une autre langue que sa facture, défaut existant, à tracer en issue, hors périmètre).

### i18n, manuel, captures, tests

13. **AC-13** — i18n quatre locales : libellés du pied (*Net*, *Brut*, le mot *sur* de *TVA ‹taux› sur CHF ‹base›* —
    `QrBillI18n` n'interpole aucune variable, le libellé s'assemble de clés positionnelles), *N° TVA* (société), *N° TVA
    client*, *Pays*, quatre mentions et l'autoliquidation, dans
    `kesh-i18n/locales/*/messages.ftl` **et** dans `I18N_KEYS`/`DEFAULT_EN`
    (`kesh-qrbill/src/types.rs`) **à la même position** : le test `specimen.rs` exige que `invoice-pdf-specimen` soit
    **la dernière** clé — les clés neuves s'insèrent **avant** elle (ou le test et le spécimen se mettent à jour
    ensemble, ce que la fiche choisit : avant) ; garde de couverture des clés et test d'appariement positionnel
    (`pdf.rs`, AC8) verts ; `sitesTotal` recompté (inchangé attendu : ces clés n'ont aucun site dans le frontend).
    **Écriture des taux** : `QrBillI18n` ne porte que des chaînes, sans locale (`types.rs:237`) ; il reçoit de
    `build_i18n` la langue des taux (`LangueTaux`, rempli depuis le `Locale` par la conversion nommée `langue_taux`, 85-4a AC-6), et **les quatre langues** passent par **la seule fonction de
    formatage des taux** posée par 85-4a (C-4a-23), `kesh_core::accounting::vat_lines::format_vat_rate`, que
    `kesh-qrbill` appelle (`kesh-core` est sa dépendance) — aucune seconde écriture du séparateur ni de l'espace ; le
    `format_ch` d'aujourd'hui ne sert plus aux taux. L'espace est ordinaire (U+0020) : le pied et la colonne ne portent **ni U+00A0 ni aucun caractère hors
    WinAnsi** — la police intégrée (`printpdf` 0.7, `lopdf` 0.31) retire ce qu'elle n'encode pas, dont U+00A0
    (`pdf.rs:535-536` ; `kesh-qrbill/src/largeurs.rs:505`), si bien que la largeur mesurée et le texte imprimé divergeraient
    (C-6-15). Le libellé du pied ne passe donc pas par `texte_imprime` (`texte.rs:47`, repli des champs d'adresse) : ses
    caractères sont déjà ceux de WinAnsi. Aucune substitution n'est codée à l'impression ; une **garde** la remplace (AC-16).
14. **AC-14** — Manuel FR (`.tex`, jamais le PDF), chapitre de la facturation (« Le PDF et sa QR-facture » et PDF figé) :
    le pied et sa lecture, chaque mention et sa condition (chiffre du code, assujettissement à la date),
    autoliquidation « à confirmer », numéro TVA du client et de la société (et sa place sans IDE), pays d'un client
    étranger, écriture des taux de chaque langue (`8,1 %`, `8.1 %`, `8.1%`), date lue pour l'avoir, ce qu'un PDF figé garde et ce que prend le
    format neuf (rappel, avoir, facture non encore téléchargée, régénération), limite de capacité à jour.
15. **AC-15** — Captures (pages rendues en PNG, hors dépôt, `kesh-gate-logs/epic-tva/epic-85/e856/`) : facture à deux
    taux avec pied ; exportation (mention, sans pied) ; prestation à l'étranger à un client UE avec numéro TVA
    (autoliquidation, *N° TVA client*, *Pays*) ; avoir ; pièce ancienne en format compact ; la même facture à deux taux
    en allemand (écriture des taux de la locale, `8.1 %`) ; émetteur assujetti sans *IDE* (*N° TVA* dans le bloc de droite).
16. **AC-16** — Tests (le texte extrait du PDF par la voie des tests existants — `texte_pdf` / `pdftotext` aplati —,
    non une comparaison d'octets) : pied (net, base par taux, brut, total) ; chaque mention selon le chiffre ; mention
    **absente** pour 205, 235, 280, 900, 910 et pour un code imposable ; mention **absente** à une date non assujettie ;
    autoliquidation seulement avec numéro **et** pays UE (pays inconnu, pays hors UE, numéro absent : non) ; avoir (pays et
    numéro de la facture d'origine ; mêmes mentions) ; rappel ; aucune mention sans code ; langue (quatre locales sur
    une mention) ; écriture des taux par locale, au pied, dans la colonne et au format compact, sur la table de cas
    commune d'85-4a (AC-6) — français `8,1 %` et `8 %`, allemand `8.1 %` et `8 %` (espace ordinaire), italien et anglais
    `8.1%` et `8%` ; le texte extrait est comparé aplati (espaces ramenés à une) ; **garde** : la chaîne de `format_vat_rate` pour chaque
    cas de la table commune et chaque locale, le libellé complet du pied et la colonne *TVA* **ne contiennent ni U+00A0
    ni caractère hors WinAnsi** (rouge le jour où l'écriture des taux réintroduit une espace insécable), et ne portent
    qu'**un** « % » ; numéro TVA de la société mis en forme, en place de l'*IDE*
    et, sans *IDE*, dans le bloc de droite ; numéros de 20 caractères non tronqués ; pays imprimé hors territoire suisse
    seulement ; date de l'avoir (assujetti à la facture, non à l'avoir : ni mention ni *N° TVA* de la société) ;
    capacité aux limites (AC-4, AC-5), dont une pièce codée validée à une date non assujettie puis couverte par une
    inscription rétroactive, rendue sans refus ; PDF figé servi tel quel (empreinte inchangée après le
    changement de format). **Tests existants** : `tests/rendu_avant_apres.rs` (empreintes figées) et
    `tests/golden_test.rs` **rougissent** sur le pied d'une pièce à TVA **et sur la colonne *TVA* de toute pièce dont les
    lignes en portent une**, dans les quatre langues (`0.00%` devenant `0 %` ou `0%`, `8.10%` devenant `8,1 %`, `8.1 %` ou
    `8.1%`) : les références se **recapturent** pour ces pièces, motif écrit. **La preuve que le format n'a pas bougé
    ailleurs** : pour une pièce sans TVA ni arrondi, le texte extrait d'avant et de maintenant sont **égaux une fois
    chaque taux remplacé par un même jeton des deux côtés** (écriture ancienne et nouvelle), la comparaison étant
    ajoutée au test ; la décision écrite au Dev Agent Record. **Mutations** : (M1) mention choisie par nom de code → test d'un code renommé rouge ;
    (M2) TVA recalculée dans `kesh-qrbill` → test de parité avec `pied` rouge ; (M3) mention imprimée à une date non
    assujettie → rouge ; (M4) pied compact retiré → test de la pièce ancienne à la limite rouge ; (M5) autoliquidation
    sans le pays → rouge ; (M6) réserve des mentions conditionnée au statut du moment → test de l'inscription
    rétroactive rouge ; (M7) libellé du pied borné à 23 caractères → test de la base non tronquée rouge ; (M8) « % » ajouté à la main après `format_vat_rate`, ou U+00A0 dans l'écriture d'un taux → garde de l'écriture des taux rouge ; (M9) ligne de note non comptée par la réserve du contrôle → test de la note rouge.

## Tâches

- [x] T1 — Tests d'abord (AC-16) ; **inventaire clos** des constructeurs de `InvoicePdfData` (`grep -rn "InvoicePdfData {"`) et
  des lecteurs de `subtotal_ht`/`vat_lines` au Dev Agent Record.
- [x] T2 — `kesh-core` : `mention_du_chiffre`, `ETATS_DE_L_UE`, mentions du document (une fonction pure : codes, pays,
  numéro, statut → liste).
- [x] T3 — `InvoicePdfData` porte le `Pied` ; assemblage (facture, rappel, avoir, spécimen) ; retrait de `vat_lines_pdf`.
- [x] T4 — Rendu : pied (depuis `col_qty`, écriture des taux par locale), mentions (pleine largeur, coupées), format
  compact, réserve (prudente à la validation), `controler_les_lignes`/`controler_la_capacite_du_pdf`, numéro TVA du
  client et de la société (mis en forme, place selon l'IDE), pays ; lecture de l'inscription à la date du document
  (facture, rappel, avoir, spécimen).
- [x] T5 — i18n (clés avant `invoice-pdf-specimen`), manuel, captures, recapture des références.

## Dépendances

- **85-3** (`pied`, `Pied`, `TauxPied`, `ArrondiPied::Fige` ; son AC-8 branche déjà le service sur `pied` **avec les
  champs actuels** de `InvoicePdfData` : cette story les remplace), **85-4a** (codes des lignes, `supply_country`,
  `customer_vat_number`, `vatNumber`, AC-12, `TERRITOIRE_SUISSE`, fonction de formatage des taux de C-4a-23 — à placer
  dans `kesh-core` pour que `kesh-qrbill` l'appelle), **85-5** (avoir codé : codes hérités de la facture, règle de la
  facture, décision de coder à la date de l'avoir).
  Epic 49 (capacité du PDF) ; Epic 81 (`statut_a_la_date`, `vat_registrations`).

## Dev Notes

- Modules : `kesh-qrbill` (rendu, types), `kesh-api` (assemblage ; le PDF figé n'est **pas modifié**), `kesh-core`
  (table chiffre → mention, liste UE), `kesh-i18n`, manuel. Quatre crates et le manuel : sous la borne de cinq
  modules ; pas de dérogation.
- **Aucune écriture** : la story ne touche ni `journal_entries::create_in_tx`, ni migration, ni route d'écriture, ni
  RBAC (lecture du PDF, routes existantes) ; le gel des Epics 84 et 88 n'est pas concerné. Multi-société : les
  lectures (inscription, contact, facture d'origine) sont scopées par `company_id` comme le reste du service.
- Aucun contrôle de l'API externe ni contrat d'API neuf : `docs/api-external.md` n'est pas modifié (le PDF est servi
  par les mêmes routes) ; un mot au manuel suffit.
- Recoupement : #957 (PDF figés, partie paiement) n'est pas traité ici. Importées : le PDF d'origine reste la pièce
  (plan, point 7) — aucune mention n'y est écrite.

## Choix autonomes et questions produit

- **C-6-1** — Une mention par catégorie présente, **sous le Total**, plutôt qu'à chaque ligne : lisible, et l'art. 26
  n'exige pas la répétition. Réversible (rendu seul).
- **C-6-2** — Langue des mentions = langue du document (registre C-0-9) ; voir AC-12 pour l'avoir.
- **C-6-3** — Liste des États de l'UE en constante nommée et datée (`kesh-core`), codes ISO alpha-2, corrigée en un endroit.
- **C-6-4** — *Pied compact pour une pièce ancienne qui ne tiendrait pas en format complet* (AC-5). Contexte : le pied
  complet ajoute au moins une ligne (*Brut*) ; une facture validée avant l'epic et jamais téléchargée n'a pas de PDF
  figé et se rend au format neuf ; sans repli, une pièce validée sous l'ancien contrôle de capacité pourrait ne plus
  se rendre (`TooManyLines`), donc ne plus s'envoyer — un défaut pire que le pied abrégé. Option retenue : repli sur
  l'ancien récapitulatif (mêmes montants, aucun calcul neuf) pour les seules pièces non codées. Alternatives écartées :
  refuser le rendu (inimprimable) ; imposer le format complet en réduisant le pas des lignes (change tous les PDF).
  Réversible (une fonction pure) ; sans effet sur une pièce codée, contrôlée à la validation.
- **C-6-5** — *Mentions seulement à une date assujettie* (AC-8). Contexte : les lignes d'une pièce non assujettie peuvent
  porter un code (85-4a, « posé sans effet ») ; imprimer « art. 21 LTVA » ou une exonération pour une société qui ne perçoit
  pas la TVA serait faux. Retenu : statut TVA à la date de la facture (de l'avoir pour un avoir, C-6-13), quelle que soit la méthode (TDFN et forfaitaire
  comprises : la facture y porte les mentions de l'art. 26). Alternative écartée : toujours imprimer d'après le code.
- **C-6-6** — *Numéro TVA de la société à la place de l'IDE* (AC-11) : l'art. 26 al. 2 let. a LTVA veut l'identification
  de l'assujetti avec la mention TVA ; la ligne existante change de contenu, sans ligne de plus. Retenu : numéro de
  l'inscription qui couvre le jour. Alternative écartée : les deux lignes (un cran de hauteur à l'en-tête, risque de
  `HeaderOverflow` sur des documents existants). Réversible. *(Précisé en validation P2 : « sans ligne de plus » ne vaut
  que si l'émetteur a un IDE ; sinon C-6-8.)*
- **C-6-8** — *Sans IDE, le N° TVA de la société va dans le bloc de droite* (AC-11). Contexte : la boucle d'identité
  n'imprime que les valeurs présentes (`pdf.rs:563-603`) ; ajouter une ligne à gauche coûte 6 mm sous la garde
  `HeaderOverflow`, que la validation ne contrôle pas : une pièce déjà validée deviendrait inimprimable. Retenu : bloc de
  droite (aucune garde, ~90 mm de marge), en tête des lignes de cette story. Alternatives écartées : la ligne à gauche
  quand même (inimprimable possible) ; l'omettre quand l'en-tête est plein (art. 26 al. 2 let. a non respecté, en
  silence) ; toujours à droite (déplace la ligne IDE de toutes les sociétés qui en ont une). Réversible (rendu seul).
- **C-6-9** — *Libellés du pied à partir de `col_qty`* (AC-2). Contexte : *TVA 8,1 % sur CHF 1'234'567.89* fait 30
  caractères et la colonne des libellés d'aujourd'hui en loge 23 ; borner à 23 couperait la base. Retenu : libellés, *Total* et
  filet du pied depuis `col_qty` (32 caractères) **quand le pied s'imprime** ; sans pied, `col_unit` comme aujourd'hui. Base jamais tronquée jusqu'à `9'999'999.99` ; au-delà (dix millions et plus sur un seul taux), le libellé dépasse 32 caractères : angle mort assumé, la base prime sur la borne (le développement mesure le chevauchement du montant). Alternatives écartées : deux lignes par taux
  (base, puis TVA : double le coût en capacité) ; colonne de base séparée (un cinquième alignement à placer).
  Réversible (rendu seul).
- **C-6-10** — *Pays du client imprimé hors territoire suisse seulement* (AC-10). Contexte : l'adresse imprimée est un
  texte libre qui ne porte pas forcément le pays ; le plan (point 1) et la ligne 85-6 du fichier d'epic veulent le pays
  sur la facture. Retenu : *Pays : XX* (code ISO figé) dans le bloc de droite quand il est connu et hors de
  `TERRITOIRE_SUISSE`. Alternatives écartées : toujours (bruit pour un client suisse) ; jamais (la preuve du lieu reste
  invisible au destinataire) ; nom du pays traduit (table de noms absente de `kesh-qrbill`). Réversible.
- **C-6-11** — *Réserve prudente des mentions à la validation* (AC-4). Contexte : une inscription rétroactive peut couvrir
  après coup la date d'une pièce codée validée sans mention ; la pièce codée ne tombe jamais en compact. Retenu : le
  contrôle compte les mentions comme à une date assujettie ; le rendu n'imprime que celles du statut réel (moins ou
  autant de lignes). Coût : une pièce à la limite exacte, à une date non assujettie avec un code d'exportation, est
  refusée alors qu'elle tiendrait. Alternative écartée : refaire le contrôle à chaque modification d'inscription
  (pièces déjà validées, aucun brouillon à corriger). Réversible.
- **C-6-12** — *Écriture des taux sur le PDF* (AC-2, AC-13 ; décision du mainteneur du 2026-12-10, alignée sur la
  release des Epics 81 à 83, fichier d'epic § « Écriture des taux ») : **les quatre langues** par la fonction unique
  `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a C-4a-23), atteignable depuis `kesh-qrbill`, qui rend les
  mêmes chaînes que l'écran — français `8,1 %`, allemand `8.1 %` (espace ordinaire), italien et anglais `8.1%`, zéros de
  fin retirés — au pied, dans la colonne des lignes et au format compact. Contexte : une version d'avant l'alignement
  gardait hors français l'écriture d'aujourd'hui (`8.1%` au pied, `8.10%` en colonne, via `format_ch`), pour ne pas
  changer leurs empreintes ; l'alignement fait primer l'identité des chaînes entre l'écran, le serveur et le PDF.
  Conséquence : les références de `rendu_avant_apres` et `golden_test` se recapturent pour toute pièce qui imprime un
  taux, dans les quatre langues (AC-16, preuve par taux normalisés). Exception : un PDF figé garde sa forme.
  Alternatives écartées : garder `format_ch` hors français (deux écritures du taux pour une même locale, entre l'écran
  et le PDF) ; l'espace insécable en français (non alignée sur la release). Réversible (rendu seul).
- **C-6-13** — *L'avoir lit l'assujettissement à sa propre date* (AC-8). Contexte : l'avoir est un document daté, sa
  contre-passation est datée de lui, et 85-5 décide de la coder à cette date ; un avoir codé porte donc des mentions
  cohérentes avec son écriture. Alternative écartée : la date de la facture (un avoir émis après une radiation citerait
  un numéro TVA qui ne couvre plus le jour). Réversible.
- **C-6-14** — *Une liste commune pour la réserve, avec sa ligne de note* (AC-4 ; note de conversion de 88-3b, C-3b-10 et AC-10 de sa fiche). Contexte : la
  story 88-3b imprime une ligne de note sous le tableau quand une ligne est convertie à l'affichage, et exige qu'elle soit
  comptée par la réserve du contrôle de la validation (une facture validée à la place exacte ne doit pas devenir
  inimprimable, C-6-4). Retenu : 85-6, qui pose les listes pures de la réserve, en tient une troisième, `lignes_de_note`,
  vide jusqu'à 88-3b ; réserve et dessin la lisent, aucun second compte. Alternative écartée : laisser 88-3b ajouter sa
  propre réserve (deux sommes de hauteur à tenir égales). Réversible (rendu seul).
- **C-6-15** — *Aucun U+00A0 sur le PDF, une garde et non une substitution* (AC-13, AC-16 ; points E86-27 et E86-28). Contexte :
  l'affirmation « U+00A0 est dans WinAnsi : il s'encode tel quel » est fausse avec la police intégrée (`lopdf` le retire,
  `largeurs.rs:505`) ; depuis l'alignement sur la release (C-6-12) l'écriture des taux n'en porte plus. Retenu : retirer
  l'affirmation et en garder une **garde de test** (aucun U+00A0 ni hors-WinAnsi dans les chaînes de taux, le pied et la
  colonne). Alternative écartée : substituer U+0020 à U+00A0 à l'impression (code mort tant que rien n'en produit, et il
  masquerait une écriture qui diverge de l'écran). Réversible.
- **C-6-16** (développement) — *`rounding` et `total` retirés de `InvoicePdfData` avec `subtotal_ht` et `vat_lines`*.
  Contexte : dans les quatre sites de production, `rounding` valait `pied.arrondi` et `total` valait `pied.total` ;
  les garder aurait laissé deux sources du même nombre (DRY, AC-1 « le pied est construit une fois »). Retenu : le rendu
  lit `pied.arrondi` et `pied.total`. Alternative écartée : garder les deux champs (une divergence possible, non
  testée). Réversible.
- **C-6-17** (développement) — *Conditions de paiement réservées sous les mentions* (AC-4). Contexte : au rendu
  d'aujourd'hui, les conditions sont seulement bornées à `plancher + 5 mm` ; à la place exacte elles remontent sur ce
  qui précède (le total, relevé sur la référence S2 : total à 108 mm, conditions à 110 mm — défaut **antérieur**, issue
  proposée). AC-4 exige qu'aucun texte ne se superpose avec mentions et conditions. Retenu : quand des mentions
  s'impriment et que la pièce a des conditions, la réserve compte leur descente (8 mm) ; une pièce sans mention garde
  exactement sa réserve d'avant (aucune pièce ancienne ne devient inimprimable). `controler_les_lignes` reçoit donc
  `avec_conditions`. Alternative écartée : réserver les conditions de toute pièce (rendrait inimprimables des pièces
  déjà validées). Réversible.
- **C-6-18** (développement) — *Contrôle de la validation dans les quatre langues* (AC-4). Contexte : le nombre de
  lignes d'une mention coupée dépend de la langue, que la validation ne fige pas (celle du client au premier rendu,
  modifiable entre-temps). Retenu : le contrôle s'exécute pour chaque `Locale` et refuse si l'une refuse — même
  prudence que C-6-11. Coût nul aujourd'hui (chaque mention tient sur une ligne dans les quatre langues, testé).
- **C-6-19** (développement) — *Une pièce non codée qui ne tient pas en complet prend le compact, qu'elle y tienne ou
  non* (AC-5). Contexte : sans cela, le refus d'une pièce non codée trop longue nommait la place du format complet,
  plus petite que celle de l'ancien contrôle (relevé par le test d'accord contrôle/rendu de la 49-4a). Retenu : le
  refus nomme la plus grande place, celle d'avant l'epic. Sans effet sur ce qui est accepté. Réversible.
- **C-6-20** (développement) — *Références de rendu : celles de 0.19.0 gelées, celles de la 85-6 capturées à côté*
  (AC-16). `tests/fixtures/avant-0.20.0/` (kesh-qrbill et kesh-api) reste intact et sert d'oracle des montants
  (`aucun_montant_ne_change`, `aucun_montant_ne_change_par_le_http`) et du texte d'une pièce sans TVA
  (`sans_tva_le_texte_ne_change_qu_aux_taux`, taux normalisés) ; les empreintes neuves vont dans `apres-85-6/`. Les
  scénarios de `rendu_avant_apres.rs` gardent leurs sommes d'origine (`pied_d_avant` : arrondi bancaire de la fonction
  `sommes` gelée, qui diffère de la production d'un centime sur S4) : le rendu ne recalcule rien, l'oracle compare
  donc le même montant d'entrée.
- **C-6-21** (développement) — *Mise en forme par `cargo fmt`*. Le code a été écrit par l'outil d'édition ; la mise en
  forme finale a été appliquée par le formateur du dépôt (`cargo fmt --all`, celui que la CI vérifie), aucune
  substitution `sed`/`perl`. À signaler à l'orchestrateur si la consigne l'interdit.
- **C-6-7** — *L'avoir garde sa langue de rendu actuelle* (la langue de l'installation) : la cohérence avec la langue du
  client est un défaut existant, plus large que les mentions ; **issue à ouvrir** (« on trace toujours »), non traité ici.
- **Q-6-1** — Texte exact de la mention d'autoliquidation (directive, art. 226, point 11a : non relu à la source, cité de
  mémoire dans la note de TVA internationale) : tranché provisoirement par le texte d'AC-9, marqué « à confirmer » au
  manuel ; clé de catalogue corrigeable sans migration.
- **Q-6-2** — Texte du chiffre 220 : il porte l'exportation (art. 23 al. 2 ch. 1) **et** les autres prestations exonérées
  (art. 23, 107 LTVA, d'après la liste des codes) ; l'article 107 n'est pas cité (non relu) : tranché par une formule
  générique « exonérée de la TVA suisse (art. 23 LTVA) », marquée « à confirmer » au manuel.
  *(Revue de code P1, L-4 — accordé par le coordinateur, 2026-12-16 : texte neutre « Prestation exonérée de la TVA
  suisse (art. 23 ou 107 LTVA) », quatre locales.)*
- **Q-6-1, suite (revue de code P1, M-2 — décision du décideur TVA, 2026-12-16)** : le **déclenchement automatique** de
  l'autoliquidation est **retiré** — pays de l'UE et numéro TVA sont un indice, non une certitude (le chiffre 221 couvre
  aussi des livraisons de biens et des services hors du lieu du preneur). La mention reste au catalogue et au rendu ;
  rien ne la déclenche. Le manuel dit de l'ajouter par une ligne de commentaire en attendant. **Q-6-1 reste ouverte**,
  renvoyée à la recherche du coordinateur (déclenchement : proposition confirmée par facture, attribut du code, ou
  code de services).
- **C-6-22** (revue de code P1, M-1 — décision du décideur TVA, 2026-12-16) — *Mise en page compacte*. Les conditions de
  paiement s'impriment **sur la ligne du total, à sa gauche** (coupées à la largeur libre, la première ligne gratuite,
  chaque suivante réservée) ; les mentions en **7,5 pt, pas de 3,5 mm**. Le pied sur deux colonnes, permis « si cela
  suffit », n'a pas été nécessaire : le cas courant (un taux, arrondi, une mention) loge **quatre** lignes, la facture à
  deux taux arrondie avec une mention **trois** (validable). Remplace C-6-17 (conditions réservées sous les mentions) ;
  règle aussi l'axe 2 (les conditions ne chevauchent plus le total, pour toute pièce). Table des places au manuel et à
  `docs/api-external.md`, tenue par le test `la_table_des_places_du_manuel`. **Un rendu ne refuse jamais une pièce déjà
  validée à cause de ses conditions** (revue P2, décision du coordinateur) : si les lignes ne tiennent pas avec les
  conditions sur plusieurs lignes mais tiennent avec une seule, le rendu les réduit à une ligne terminée par « … »
  (`raccourcir_a`) ; la validation garde la réserve complète.
- **C-6-23** (revue de code P2, décision du coordinateur, 2026-12-16) — *« Total » sans taux positif* : le libellé du
  total d'un pied sans taux positif (facture toute à 0 %, société non assujettie) est `invoice-pdf-total` (« Total »),
  « Total TTC » suggérant une taxe comprise ; `invoice-pdf-total-ttc` sinon (`cle_du_total`). Clé existante, quatre
  locales et repli déjà « Total ».

## Notes de version

- La facture et l'avoir imprimés montrent le net, la TVA par taux avec sa base et le brut, la mention d'exonération,
  de prestation à l'étranger, d'exclusion ou de procédure de déclaration qu'appelle le code d'une ligne (pour une société
  assujettie à la date), en petit corps sous le total, le numéro TVA du client (et son pays s'il est étranger) et celui
  de la société ; les taux s'écrivent comme à l'écran (`8,1 %` en français, `8.1 %` en allemand, `8.1%` en italien et
  en anglais). Les conditions de paiement s'impriment sur la ligne du total, à sa gauche ; le total d'une pièce sans
  taux de TVA positif s'intitule « Total » et non plus « Total TTC ». La mention d'**autoliquidation** n'est **pas**
  encore imprimée d'office : à ajouter par une ligne de commentaire de la facture si elle s'applique (manuel ; suite
  prévue par les stories 85-6b1 et 85-6b2). Les PDF figés ne changent pas ; une facture validée mais jamais
  téléchargée, un rappel et un avoir prennent le format neuf ; ⚠️ une pièce ancienne qui ne tiendrait pas se rend avec
  l'ancien récapitulatif, et des conditions de paiement qui ne tiendraient plus s'y réduisent à une ligne terminée par
  « … » : une facture validée se réimprime toujours.

## Change Log

- 2026-12-10 — Fiche créée (orchestrateur de l'epic, au kickoff ; l'agent de fiche n'a pas pu être lancé faute de
  place). Statut `drafted`.
- 2026-12-10 — **Validation P1** : 0 CRITICAL, 3 HIGH, 7 MEDIUM, 3 LOW avant remédiation. Passe complète, modèle A.
  HIGH : (1) la réserve de hauteur et `controler_les_lignes` ne comptaient pas le pied neuf ni les mentions : une
  facture validée avant l'epic et jamais téléchargée (PDF non figé) pouvait devenir inimprimable — AC-4, AC-5, C-6-4 ;
  (2) mentions et *N° TVA* imprimés d'après le seul code, y compris à une date non assujettie — AC-8, C-6-5 ;
  (3) AC-5/AC-2 supposaient un PDF de brouillon, qui n'existe pas (`render_document` refuse un brouillon) — retiré,
  contexte corrigé. MEDIUM : numéro TVA de la société absent (art. 26 al. 2 let. a) — AC-11, C-6-6 ; avoir : pays et
  numéro à lire sur la facture d'origine — AC-9, AC-10 ; langue de l'avoir (`config.locale`, non celle du client) lue
  et déclarée — AC-12, C-6-7 ; numéro du client placé dans le bloc de droite (garde `HeaderOverflow`) — AC-10 ; table
  des mentions totale avec ses `None` déclarés (205, 235, 280, 900, 910), UE en ISO alpha-2 — AC-7, AC-9 ; clés
  i18n : `I18N_KEYS`/`DEFAULT_EN` positionnels et `invoice-pdf-specimen` dernière clé — AC-13 ; tests existants
  (`rendu_avant_apres`, `golden_test`) à recapturer, ~50 constructeurs de `InvoicePdfData`, rappel/avoir/spécimen non
  couverts — AC-1, AC-6, AC-16. LOW : pied d'un document tout à 0 % (rien à répéter) — AC-2 ; décompte des modules ;
  tâches trop grossières. Remédié en totalité, valeurs recherchées dans toute la fiche (`vat_lines`, `subtotal_ht`,
  `brouillon`, `pdf_language`). Des findings au-dessus de LOW : statut laissé `drafted`, passe P2 à suivre.
- 2026-12-10 — **Validation P2** : 0 CRITICAL, 2 HIGH, 7 MEDIUM, 7 LOW avant remédiation. Passe complète, modèle B.
  HIGH : (1) le libellé *TVA x,x % sur CHF base* ne tient pas dans la colonne des libellés (50 mm, 23 caractères,
  `pdf.rs:2132`) et sa borne aurait coupé la base — libellés du pied depuis `col_qty`, base jamais tronquée (AC-2,
  C-6-9) ; (2) « sans ligne de plus » faux sans IDE (boucle d'identité `pdf.rs:563-603`, garde `HeaderOverflow`
  `pdf.rs:681`) : une pièce validée devenait inimprimable — *N° TVA* dans le bloc de droite sans IDE, lecture de
  l'inscription par l'appelant, `entete_de_la_societe` pure et sans date (AC-11, C-6-8). MEDIUM : écriture des taux
  sur le PDF (français `8,1 %`, autres langues inchangées, colonne des lignes comprise, `QrBillI18n` sans locale,
  empreintes françaises sans TVA qui changent — AC-2, AC-13, AC-16, C-6-12) ; numéro TVA stocké normalisé
  (`entities/vat_settings.rs:28`) à mettre en forme avec le suffixe de la langue, `Inscription` sans numéro (AC-10,
  AC-11) ; date lue pour l'avoir (la sienne, C-6-13) ; mentions pleine largeur, coupées, ordre avec le rappel et les
  conditions de paiement (AC-4) ; pays du client absent de l'adresse libre — imprimé hors territoire suisse (AC-10,
  C-6-10) ; inscription rétroactive rendant inimprimable une pièce codée — réserve prudente à la validation (AC-4,
  C-6-11) ; deux « N° TVA » ambigus et « ni N° TVA » d'AC-8 ambigu (*N° TVA client*, AC-8, AC-9). LOW : pied
  `Calcule` pour le contrôle de la validation (AC-1) ; champs neufs de `InvoicePdfData` nommés (AC-1) ; borne avec 85-3
  écrite (AC-1) ; `format_du_pied` et plancher, rappel au format de sa facture (AC-5) ; juridiction du code (AC-7) ;
  `sitesTotal` inchangé attendu (AC-13) ; captures en allemand et sans IDE (AC-15). Remédié en totalité ; valeurs
  recherchées dans toute la fiche (`sans ligne de plus`, `x,x`, `invoice_date`, `CHE-…-TVA`, `déjà dans l'adresse`,
  `date de la facture`, `50`). Des findings au-dessus de LOW : statut laissé `drafted`, passe P3 à suivre.
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW avant remédiation. Passe ciblée, modèle C. MEDIUM : (1) « une seule fonction de formatage des taux » contredisait « autres langues inchangées » : la fonction de 85-4a écrit `8%` et `0%`, le PDF d'aujourd'hui `8.0%` et `0.00%` — le français seul passe par `format_vat_rate`, les autres gardent `format_ch` (AC-2, AC-13, C-6-12) ; (2) le filet et les libellés depuis `col_qty` valaient pour toute pièce et changeaient l'empreinte d'une pièce sans TVA, contre AC-16 — `col_qty` seulement quand le pied s'imprime, *Total* aligné (AC-2, C-6-9). LOW : clé de suffixe neuve doublon de `invoice-pdf-vat` (AC-10, AC-11, AC-13) ; décompte des sites de construction (AC-1) ; coupe des mentions nommée `couper_ligne_a` (AC-4) ; `format_du_pied` ne connaît pas la date de validation (AC-5) ; cas courant du numéro TVA client qui passe la borne de 32, et base au-delà de dix millions (AC-10, C-6-9). Remédié en totalité ; valeurs regrepées (`invoice-pdf-vat-number-suffix`, `une seule fonction`, `col_qty`, `inchangée`). Des findings MEDIUM : statut laissé `drafted`, passe P4 à suivre.
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW avant remédiation. Passe ciblée, modèle B. Remédiations de la P3 vérifiées au code (`pdf.rs:2181`, `:791`, `:809`, `:817`, `:850`, `couper_ligne_a`, `invoice-pdf-vat` des quatre `messages.ftl`, 49 occurrences dont la définition `types.rs:120`, `format_vat_rate` de 85-4a, fichier d'epic l. 163) : justes. LOW : phrase d'AC-2 amputée de ses séparateurs et « empreinte inchangée » sans réserve du français (AC-2) ; point manquant après C-6-12 (AC-2) ; le numéro TVA client du cas courant fait 35 caractères, non 34 (AC-10) ; mentions hors `texte_de_commentaire` : test WinAnsi des textes (AC-4). Remédié en totalité ; valeurs regrepées (`34 caractères`, `ne bouge pas`, `texte_de_commentaire`). Aucun finding au-dessus de LOW : statut `ready-for-dev`.
- 2026-12-10 — **Alignement de l'écriture des taux sur la release (décision du coordinateur)** : AC-2, AC-13, AC-14, AC-15, AC-16, C-6-12, Notes de version : les quatre langues passent par `format_vat_rate` (mêmes chaînes que l'écran) ; l'exception « autres langues inchangées » (`format_ch`, `8.0%`, `0.00%`) et l'espace insécable U+00A0 retirés ; seul un PDF figé garde sa forme ; références `rendu_avant_apres` et `golden_test` recapturées pour toute pièce qui imprime un taux, preuve par taux normalisés ; les taux sortent de l'oracle d'AC-3. Décompte : 9 sites réécrits, 1 MEDIUM (oracle d'AC-3 sur les taux) remédié, 0 finding au-dessus de LOW après remédiation. Statut inchangé (une passe ciblée de contrôle suivra).
- 2026-12-10 — **Validation P5 (intégration de la reprise)** : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW avant remédiation. Passe d'intégration, modèle A ; hors plafond si la fiche a déjà eu huit passes (décision du coordinateur). Points intégrés : (Epic 88, n° 15) la ligne de note du PDF de 88-3b entre dans la liste commune de la réserve et du dessin (`lignes_de_note`, AC-4, AC-5, C-6-14, M9), le formateur de taux du PDF est `format_vat_rate` (déjà en place, AC-2, AC-13, C-6-12, vérifié contre 85-4a AC-6 et C-4a-23) ; (E86-27, E86-28) l'affirmation « U+00A0 est dans WinAnsi » n'est plus écrite (retirée par l'alignement sur la release, motif relu au code : `pdf.rs:54-56`, `largeurs.rs:505`), la fiche porte une garde de test sans U+00A0 ni hors-WinAnsi (AC-13, AC-16, C-6-15, M8) ; (E86-22) forme du taux écrite sans ambiguïté par locale, « % » compris dans la chaîne, libellés complets du pied par locale (AC-2). MEDIUM : réserve sans emplacement pour la note de conversion de 88-3b (une facture validée à la place exacte devenait inimprimable) — AC-4, C-6-14. LOW : phrase d'AC-13 tronquée (« libellé ne passe pas par `texte_imprime` ») ; « % » pouvant être ajouté deux fois par un appelant ; constructeur de test unique à rendre extensible (`affichage_des_prix`, AC-1). Valeurs regrepées dans toute la fiche (`U+00A0`, `insécable`, `WinAnsi`, `texte_imprime`, `lignes_du_pied`, `sans bloc de rappel`). Statut `drafted` (une passe ciblée suivra).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW avant remédiation. Passe ciblée, modèle C. Remédiations de la P5 vérifiées au code et aux fiches : la ligne de note entre dans la réserve et le dessin par la liste commune `lignes_de_note` (AC-4, AC-5, C-6-14, M9) ; la garde WinAnsi et le « % » unique (AC-13, AC-16, C-6-15, M8) ; la forme du taux par locale (AC-2) ; aucune incohérence trouvée avec les fiches 85-4a (`format_vat_rate`, C-4a-23) ni 88-3b (note, C-3b-10, AC-10), ni avec le registre. Aucun texte périmé restant sur les taux (`format_ch`, « français seul », « autres langues », `8.0%`, espace insécable : regrepés, seules des alternatives écartées ou l'historique). LOW : citation `pdf.rs:54-56` fausse, la phrase sur U+00A0 se lit à `pdf.rs:535-536` (remédié) ; C-6-14 citait « point 15 de l'Epic 88 », qui est un point du plan des factures reporté, la source de la note est la fiche 88-3b, C-3b-10 et AC-10 (remédié) ; la conversion nommée `langue_taux` (85-4a AC-6, E86-26) n'était pas nommée ici (remédié). Valeurs regrepées (`pdf.rs:54`, `point 15`, `LangueTaux`, `langue_taux`). Statut `ready-for-dev` : aucun finding au-dessus de LOW après remédiation. Remarque de procédure : cette passe est la sixième ; la remédiation a été faite par l'agent d'exécution sur mandat explicite (passes ciblées, LOW seuls).
- 2026-12-16 — **Étape 0 (développement)** — lignes lues et suites :
  - *Transmission « prémisses 85-3, 85-4a, 85-4b, 85-7a »* : `pied.rs` (`Pied`, `TauxPied`, `CodePied` par (compte,
    code), `taux_positifs`, `avec_arrondi`) ; `vat_lines_documents.rs` l. 247 `format_vat_rate` (« % » dans la chaîne,
    `8,1 %` / `8.1 %` / `8.1%`), l. 262 `TERRITOIRE_SUISSE` ; `helpers.rs` l. 141 `langue_taux` ; SANSIP
    (`est_sans_impot_prealable`, genre `purchase`) : sans effet ici, la table ne lit que `Sale`/`Outside`. Conformes à la
    fiche ; `vat_lines_pdf` existait bien (projection de 85-3), retirée.
  - *Charte d'interface* (`git show origin/main:…/charte-interface.md`, `…-ecarts.md`) : la 85-6 ne touche **aucun
    écran** (PDF seul) ; aucune règle d'écran ne s'applique, aucun écart à reporter.
  - *C-3-16 (registre, tranchée)* : test `la_mention_s_imprime_sans_ligne_de_tva_au_pied` (exportation toute à 0 % :
    ni *Net* ni *Brut*, total à `col_unit`, mention imprimée).
  - *`issues-a-ouvrir.md`, entrée 4 (langue de l'avoir)* : confirmée au code (`credit_notes.rs`,
    `build_i18n(&state.i18n, state.config.locale)`), laissée telle (C-6-7) ; l'issue reste à ouvrir.
  - *Branche `story/85-5-diminutions-codees`* lue sans fusion : elle touche `credit_notes.rs` (champs `vatCodeId`,
    `priceType`, `warnings` de la réponse) mais pas le rendu PDF ; l'avoir imprimé ne dépend que des codes recopiés sur
    ses lignes (85-2), déjà présents ici. Recoupement attendu à l'intégration : imports de `credit_notes.rs`.
  - Registre C-0-9 (langue des mentions = langue du document) et C-0-14 (écriture des taux) : respectés.
- 2026-12-16 — **Développement** (statut `review`). Tests écrits d'abord (inventaire et rouges : compilation des
  tests contre l'ancien `InvoicePdfData`, puis échecs relevés au premier run — voir le Dev Agent Record). Code, i18n,
  manuel FR, captures. Mutations M1 à M9 jouées, toutes rouges. Gates finaux au commit de code `3ca2bef64`.
- 2026-12-16 — **Revue de code P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW. Prémisses lues
  au code avant chaque correctif.
  - **M-1** (capacité) — prémisse confirmée (`plancher_des_lignes` : 105 + 15 + 19 + 9 + 8 = 156 mm, une ligne au cas
    courant) ; **corrigé** par la mise en page compacte décidée (C-6-22) : conditions sur la ligne du total, mentions en
    7,5 pt / 3,5 mm ; cas courant 4 lignes, deux taux arrondis avec mention 3 (validable). Table des places au manuel
    et à `docs/api-external.md`, tenue par `la_table_des_places_du_manuel` ; message
    `error-invoice-lines-do-not-fit-pdf` (quatre locales et repli de `errors.rs`) nomme le pied, les mentions et les
    conditions (L-10). PDF sur plusieurs pages : ligne « hors epic » au fichier d'epic (#1374). Pied sur deux colonnes
    non fait (non nécessaire au but).
  - **M-2** (autoliquidation) — prémisse confirmée (`mentions_du_document` : 221 + UE + numéro) ; **corrigé** :
    déclenchement retiré (`mentions_du_document(codes, assujetti)`), mention gardée au catalogue et au rendu ; test
    `l_autoliquidation_n_est_jamais_declenchee` ; e2e ajusté (aucune facture ni avoir ne l'imprime) ; manuel R480 :
    à ajouter par une ligne de commentaire. Q-6-1 reste ouverte.
  - **M-3** (manuel, compact « avant cette version ») — confirmée ; **corrigé** R473, R486 (« ancienne ou neuve »).
  - **H-8** (manuel qui ne compile plus, `\og`/`\fg` de 85-7b) — **hors périmètre**, renvoyé à l'orchestrateur.
  - **L-4** (texte du 220) — **corrigé** (accordé) : « Prestation exonérée de la TVA suisse (art. 23 ou 107 LTVA) »,
    quatre locales, `DEFAULT_EN`, manuel R476, R479.
  - **L-5 / axe 2** (conditions qui chevauchent le total) — **corrigé pour toute pièce** par la mise en page compacte ;
    test `a_la_place_exacte_aucun_texte_ne_se_superpose` étendu (pièce non codée sans mention au format compact,
    conditions longues, rappel) ; `sans_tva_le_texte_ne_change_qu_aux_taux` vérifie les conditions sur la ligne du
    total.
  - **L-6** (course contrôle / gel du client) — **corrigé** : le contrôle ne lit plus le client (aucune mention n'en
    dépend), `mentions_du_controle(codes)` ; lecture du contact retirée de la validation.
  - **L-7** (typographie « N° TVA : ») — **corrigé** (`\texttt{N° TVA: …}`).
  - **L-9** (« Total TTC » sur une facture tout à 0 %) — **hors périmètre**, texte d'issue au rapport.
  - **L-10** — avec M-1.
  - Références `apres-85-6/` (kesh-qrbill et kesh-api) **recapturées** (motif : mise en page compacte) ; l'oracle des
    montants sur les références gelées de 0.19.0 reste vert.
  - Gates : fmt ; clippy `-D warnings` vert (`clippy-p1b.log`, puis `clippy-p1c.log` après trois commentaires) ;
    nextest complète (dev4) **9008/9008**, 31 ignorés (`review-p1.log`) ; `kesh-qrbill`+`kesh-core` 1129/1129
    (`qrbill-core-p1c.log`) ; `front.sh` : Vitest 9244/9244, check, lint, build verts ; E2E partiel (port 3859)
    35/35 (`e2e-review-p1/`). Captures refaites (`85-6/captures/85-6-*.png`).
- 2026-12-16 — **Revue de code P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW. Prémisses lues
  au code.
  - **M-1** (C-6-22 : une pièce ancienne à la place exacte, conditions longues, refusée au rendu) — confirmée
    (`plancher_des_lignes` comptait `CONDITIONS_PAS × (n − 1)` pour toute pièce, garde `TooManyLines` du dessin) ;
    **corrigé** selon la décision du coordinateur : au rendu seulement, si les lignes ne tiennent pas avec les
    conditions sur plusieurs lignes mais tiennent avec une, elles se réduisent à une ligne terminée par « ... »
    (`raccourcir_a`, généralisation de `raccourcir` à toute taille) ; la validation garde la réserve complète. Test
    `un_rendu_ne_refuse_jamais_une_piece_validee_pour_ses_conditions` (8 lignes sans TVA, conditions de plus de 200
    caractères : rendu Ok, une ligne « ... » sur la ligne du total, sans chevauchement ; contrôle refusé) ; test
    d'accord contrôle/rendu : seul écart admis, ce cas (compté). Mutation (réduction retirée) : les deux tests
    rouges (`mut-p2.log`). Manuel R473 et fiche C-6-22 (« limite connue » retirée).
  - **Décision du coordinateur, absorbée** : « Total » au lieu de « Total TTC » quand le pied n'a aucun taux positif
    (`cle_du_total`, clé existante `invoice-pdf-total`, « Total »/« Totale » dans les quatre locales et le repli) ;
    test `le_libelle_du_total_suit_les_taux_du_pied`, tests de rendu ajustés, oracle des montants (groupe « total »
    lisant les deux libellés), manuel R474, C-6-23.
  - **H-8** : `grep -rnF '\og' docs/manual` rend encore les lignes 658, 660, 694, 704, 722 de
    `rapports-comptables.tex` sur cette branche, **aucune** sur `epic/tva-5-documents` (corrigé là) ; non touché ici,
    la fusion le reprendra.
  - **L-1** — **corrigé** : références `apres-85-6/` (kesh-qrbill, kesh-api) recapturées au code final,
    `sha256sum -c` des deux `sources.sha256` : 18 OK.
  - **L-2** (lignes de conditions au-delà de la première sur toute la largeur) — **non fait** : la coupe changerait le
    nombre de lignes des conditions longues, donc le contrôle (même s'il resterait accordé au rendu) ; la consigne
    réservait le changement au cas où il ne touchait pas le contrôle.
  - **L-3** — **corrigé** : la variable `x_du_pied` devient `x_pied`.
  - `largeur_valeur`, devenue propre aux tests (`raccourcir_a` mesure à toute taille), est rangée dans `mod tests`
    (garde `lexique_sondes` : ensemble clos des items de test hors de ce module).
  - Gates : fmt ; clippy `-D warnings` vert (`clippy-p2b.log`) ; nextest complète (dev4) **9010/9010**, 31 ignorés
    (`review-p2b.log` ; un run précédent, `review-p2.log`, 9009/9010 : la garde `lexique_sondes` sur
    `largeur_valeur`, corrigée) ; `front.sh` (`review-p2/`) : check, lint, Vitest 9244/9244, build verts ; E2E partiel
    (port 3859, `e2e-review-p2/`) 35/35 ; captures refaites.
- 2026-12-16 — **Revue de code P3** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 5 LOW.
  - **M-1** (Notes de version : autoliquidation annoncée, P2 tue) — confirmée (l. 456) ; **corrigé** : autoliquidation
    « pas encore imprimée d'office », renvoi au manuel (ligne de commentaire) et à 85-6b1/85-6b2 ; « Total » sans taux
    positif ; conditions sur la ligne du total, réduites à une ligne « … » au rendu d'une pièce déjà validée.
  - **L-1** — **corrigé** (décision du coordinateur) : « … » (U+2026, WinAnsi 0x85, imprimé : empreinte S7) pour les
    conditions réduites, constante `POINTS_DE_SUSPENSION_DU_CORPS`, suffixe en paramètre de `raccourcir_a` ; « ... »
    reste à la section de paiement (SIX § 3.5.4). Tests ajustés, manuel R473 (`\ldots`).
  - **L-2** — **corrigé** : la réduction part du texte source (`texte_des_conditions`, seule écriture de « libellé:
    texte »), non des lignes recollées ; test `la_reduction_des_conditions_part_du_texte_source`. Constat : à largeur
    égale pour la coupe et la réduction, l'espace qu'un recollage insérait tombait au-delà de la ligne réduite ; le
    test tient la propriété mais ne rougissait pas sur l'ancien code.
  - **L-3** — rien (une ligne, conforme à la décision du coordinateur).
  - **L-4** — **corrigé** : capture et PDF `85-6-conditions-reduites-fr` (8 lignes sans TVA, conditions longues réduites
    à « … » sur la ligne du total) ; `49-1b-temoin-chiffre.png` refaite.
  - **L-5** — **corrigé** : `largeur_valeur` après les `use` de `mod tests`.
  - **Le rappel (demande du coordinateur)** — **non fait ici, renvoyé à 85-8** : un rappel d'une facture pleine à la
    ligne près est refusé faute de place parce que son bloc (déjà réglé, reste à payer, frais, note des frais : jusqu'à
    quatre lignes de 4,5 mm) s'ajoute sous le total. La réduction des conditions (déjà appliquée au rappel, même
    fonction, même réserve) ne libère au plus qu'une ligne ; rien d'autre n'est désigné réductible dans le code (les
    montants du bloc sont exigés ; seule la note des frais serait candidate), et garantir le rendu demande une règle
    de repli propre au bloc du rappel, au-delà de quelques lignes. Limite R059 du manuel inchangée.
  - Références `apres-85-6/` recapturées : seuls les deux `sources.sha256` changent (empreintes identiques) ;
    `sha256sum -c` : 18 OK.
  - Gates : fmt ; clippy `-D warnings` vert (`clippy-p3.log`) ; nextest complète (dev4) **9011/9011**, 31 ignorés
    (`review-p3.log`) ; E2E partiel (port 3859, `e2e-review-p3/`) 35/35 ; `front.sh` non rejoué (frontend non touché).
- 2026-12-16 — **Revue de code P4** (passe ciblée sur `c108eeee5`, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW du
  périmètre, sans portée sur la production (rapport `85-6-review-p4.md`). Corrigés par l'orchestrateur : L-1 (C-6-22
  ci-dessus : « … » au lieu de « ... ») et L-2 (deux commentaires de `pdf.rs`, l. 848 et 7574, même symptôme ; les
  `sources.sha256` des références `apres-85-6/` mis à jour pour `pdf.rs`, `sha256sum -c` vert, empreintes inchangées) ;
  L-3 (test de la réduction depuis le texte source non probant, déjà écrit ci-dessus) : rien. Les entrées P2 datées
  gardent « ... ». **Boucle close.** Tendance : P1 0/0/4/6 (modèle A) → P2 0/0/1/3 (modèle B, complète) → P3 0/0/1/5
  (modèle A, complète) → P4 0/0/0/3 (modèle B, ciblée). Le rappel (C-6-22 appliqué au bloc du rappel) est porté en 85-8.
  Statut `done` après fusion (orchestrateur).

## Dev Agent Record

**Commits** : `3ca2bef64` (code et tests), puis la documentation (manuel, fiche).

**Inventaire clos des constructeurs de `InvoicePdfData`** (`grep -rn "InvoicePdfData {"`, 49 avant) — production :
`invoice_pdf_service.rs` (facture et rappel, `build_qrbill_inputs`), `credit_notes.rs` (`build_credit_note_pdf_data`),
`email_test/specimen.rs` (spécimen) ; `lignes_du_recap` de `pdf.rs` (retiré). Tests et exemple : passés par le
constructeur unique `kesh_qrbill::fixtures::piece_de_test` (feature `test-support`, aussi lu par `kesh-api` :
`qr_decode.rs`), ou par mise à jour de structure d'une pièce de base. **Lecteurs de `subtotal_ht`/`vat_lines`** :
`recap_lines` et `lignes_du_recap` (`pdf.rs`, remplacés par `lignes_du_pied`), `vat_lines_pdf` (retiré), les tests de
`pdf.rs`, `golden_test.rs`, `rendu_avant_apres.rs`, `specimen.rs`, l'exemple, `specimen.rs` et `credit_notes.rs` de
`kesh-api` — tous réécrits ; `grep -rn "subtotal_ht\|vat_lines_pdf\|InvoiceVatLinePdf" crates` ne rend plus rien.

**Fichiers** — `kesh-core` : `accounting/mentions_tva.rs` (neuf : `MentionTva`, `mention_du_chiffre`,
`ETATS_DE_L_UE` au 2026-12-10, `CodeDeMention`, `mentions_du_document`), `accounting/mod.rs`. `kesh-db` :
`repositories/vat_settings.rs` (`status_and_number_at[_on]`, même requête que `status_at_on`, qui la réemploie),
`tests/vat_settings_repository.rs`. `kesh-qrbill` : `types.rs` (champs `pied`, `mentions`, `creditor_vat_number`,
`debtor_vat_number`, `supply_country` ; `rounding`, `total`, `subtotal_ht`, `vat_lines`, `InvoiceVatLinePdf` retirés,
C-6-16 ; `QrBillI18n::langue_taux` et `avec_langue_taux` ; onze clés avant `invoice-pdf-specimen`), `pdf.rs` (pied,
format compact, mentions, notes, réserve, numéros, pays, taux), `fixtures.rs` (neuf, test-support), `lib.rs`,
`examples/capture_qr_facture.rs`, `tests/{golden_test,specimen,rendu_avant_apres}.rs`, `tests/fixtures/apres-85-6/`
(neuf). `kesh-api` : `routes/invoice_pdf_service.rs` (`TvaDuDocument`, `numero_tva_imprime`, `code_de_mention`,
`codes_de_mention`, `mentions_du_controle`, contrôle de capacité dans les quatre langues, `entete_de_la_societe` avec le
numéro, `build_i18n` avec la langue des taux), `routes/invoices.rs` (validation), `routes/credit_notes.rs`,
`routes/email_test.rs`, `routes/email_test/specimen.rs`, `qr_decode.rs`, `tests/pdf_pied_mentions_e2e.rs` (neuf),
`tests/pdf_avant_apres_e2e.rs`, `tests/invoice_vat_codes_e2e.rs` (une pièce codée à la limite passe de 6 à 5 lignes :
le pied complet compte une ligne de plus — effet voulu, motif écrit au test), `tests/fixtures/apres-85-6/` (neuf).
`kesh-i18n` : quatre `messages.ftl` (onze clés). Manuel : `docs/manual/fr/chapitres/utilisateur/facturation.tex`
(règles R470 à R487 ; PDF non commité). `docs/api-external.md` non modifié (aucun contrat neuf, Dev Notes).

**Tests neufs** (attributs `#[test]`/`#[sqlx::test]`, de `3ca2bef64~1` à `3ca2bef64`) : 38 — `mentions_tva.rs` 8,
`pdf.rs` 15, `rendu_avant_apres.rs` 3, `invoice_pdf_service.rs` 4, `credit_notes.rs` 1, `specimen.rs` (kesh-api) 1,
`pdf_avant_apres_e2e.rs` 2, `pdf_pied_mentions_e2e.rs` 4 ; plus le test de `status_and_number_at` ajouté à
`chargeur_trie_et_statut_a_la_date`, et `le_controle_et_le_rendu_s_accordent` étendu aux pièces codées, mentions et
conditions.

**Rouges constatés avant le code final** : premier run `kesh-qrbill`/`kesh-core` (`e856/qrbill-core-1.log`) : 6 rouges
— références `apres-85-6` absentes (2), `aucun_montant_ne_change` (S4 : sommes de la capture en arrondi bancaire, d'où
`pied_d_avant`, C-6-20), place nommée d'une pièce non codée refusée (C-6-19), cas de superposition et de note sans
marge (montages corrigés). Puis 1128/1128.

**Mutations** (jouées puis retirées, journaux `e856/mut-*.log`) — toutes **rouges** : M1 (chiffre lu par le nom du
code) → `la_mention_se_lit_par_le_chiffre_et_non_par_le_nom` ; M2 (TVA recalculée `net × taux`) →
`le_pied_imprime_la_tva_du_pied_sans_la_recalculer` ; M3 (mentions à date non assujettie) →
`aucune_mention_a_une_date_non_assujettie` ; M4 (compact retiré) → `une_piece_ancienne_a_la_limite_se_rend_en_compact` ;
M5 (autoliquidation sans le pays) → `autoliquidation_seulement_avec_pays_ue_et_numero` ; M6 (réserve au statut du
moment) → `le_controle_compte_les_mentions_comme_a_une_date_assujettie` **et**
`une_inscription_retroactive_ne_rend_aucune_facture_inimprimable` (la validation acceptait huit lignes) ; M7 (borne à
23) → `la_base_du_pied_n_est_jamais_tronquee` ; M8 (« % » ajouté au libellé) →
`l_ecriture_des_taux_ne_porte_ni_insecable_ni_hors_winansi` ; M9 (note non comptée par le contrôle) →
`une_ligne_de_note_est_reservee_par_le_controle_et_le_dessin`.

**Gates réellement exécutés** (journaux `kesh-gate-logs/epic-tva/epic-85/e856/`) :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -D warnings` vert (`clippy-3.log`, après
  deux rouges corrigés : import `Currency` inutilisé, type complexe d'un test) ;
- nextest complète (dev4) au commit `3ca2bef64` : **9007/9007**, 31 ignorés (`final.log`) ; un run précédent
  (`complet-1.log`) : 9006/9007, le rouge étant `une_piece_per_line_ecrit_une_base_par_ligne_sans_ecart_averti`
  (pièce codée à six lignes, place devenue cinq), corrigé ;
- gate frontend (`front.sh`, `final/`) : check, lint-i18n-ownership, Vitest **9244/9244** (523 fichiers), build — vert ;
  `sitesTotal` inchangé (aucune clé ni site frontend) ;
- E2E partiel (dev4, port 3859, `e2e-final/`) : `invoice-pied-par-taux`, `invoice-validation-pdf`,
  `invoice-frozen-pdf`, `credit-notes`, `reminder-batch-refus-pdf`, `invoices` (le motif a aussi pris
  `supplier-invoices`) : **35/35**. Aucune spec E2E neuve : la story ne touche aucun écran ; le chemin HTTP est couvert
  par `pdf_pied_mentions_e2e.rs` et `pdf_avant_apres_e2e.rs`.
- Références recapturées : `KESH_REFERENCES=ecrire` sur `capturer_references_apres_85_6` (kesh-qrbill) et
  `capturer_references_http_apres_85_6` (kesh-api), puis relues par les tests T1/T3 (verts dans la nextest finale).

**Captures** (thème clair, PDF et PNG, hors dépôt) : `kesh-gate-logs/epic-tva/epic-85/85-6/captures/85-6-*.png` —
facture à deux taux (fr, de : `8.1 %`, *MWST … auf*), exportation (mention, sans pied), client de l'UE (autoliquidation,
*N° TVA client*, *Pays*), avoir, pièce ancienne au format compact, émetteur sans IDE (*N° TVA* à droite) ; produites
par `cargo run -p kesh-qrbill --example capture_qr_facture`.

**Écarts à la fiche** : C-6-16 (`rounding`, `total` retirés aussi) ; C-6-17 (`controler_les_lignes` reçoit
`avec_conditions`) ; C-6-18 (contrôle dans les quatre langues : `controler_les_lignes` reçoit aussi le `QrBillI18n`) ;
C-6-19 ; C-6-20 ; le rappel n'a pas de test HTTP propre (le service le construit par le même chemin que la facture ;
test de rendu `le_rappel_reprend_le_pied_et_les_mentions`) ; AC-15 : captures sous `85-6/captures/` (chemin du prompt)
et non `e856/`.

**Issues proposées** : (1) conditions de paiement qui chevauchent le total ou le bloc du rappel à la place exacte d'une
pièce sans mention (antérieur, C-6-17) ; (2) langue de l'avoir (déjà listée, entrée 4 de `issues-a-ouvrir.md`).
