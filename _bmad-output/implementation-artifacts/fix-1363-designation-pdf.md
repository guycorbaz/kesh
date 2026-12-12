# Correctif : la désignation d'une ligne se coupe sur plusieurs lignes dans le PDF, au lieu d'être tronquée à 44 caractères (#1363)

Status: ready-for-dev

*Fiche rédigée le 2026-12-12, branche `fix/1363-designation-pdf`, partie de `origin/main` (`0ebc8d919`, v0.26.1 et
suites). Correctif hors epic, **P2**, release **v0.27.0** (décision de Guy du 2026-12-12). **Aucune migration** ;
**changement de contrat de l'API annoncé ⚠️** (la validation et le PDF refusent désormais ce qu'ils coupaient :
voir § *Changement de contrat*, aucun champ ni route neufs, un code d'erreur neuf). Issue : [#1363](https://github.com/guycorbaz/kesh/issues/1363). Fait d'usage, signalé le 2026-12-12
en 0.26.1 : deux vraies factures ont perdu une partie de leur désignation (période, numéro de compteur, index, mention
de réserve) ; rien ne le signale à la saisie, un brouillon n'a pas d'aperçu PDF, et on ne le voit qu'après la
validation (dévalider, corriger, revalider). Aucune donnée réelle (client, montant, numéro) ne figure dans cette
fiche, ni ne doit figurer dans ses tests ou ses captures.*

## Intention

Le PDF d'une facture, d'un avoir et d'un rappel garde 44 caractères de la désignation d'une ligne chiffrée et les
suit de « … » ; la base garde le texte entier. **Décision de Guy du 2026-12-12 : le PDF coupe la désignation en
plusieurs lignes, comme il coupe déjà un commentaire** (Story 49-1b), et non un simple avertissement à la saisie.

**Ce qui ne change pas** : les montants, les totaux, le récapitulatif de TVA, l'écriture comptable, la base, l'API,
le contenu du code QR. C'est un défaut de **présentation** seulement ; aucune écriture ne se corrige. **Les factures
déjà figées gardent leur PDF à l'octet** (`issued_invoice_pdf::get_or_freeze` relit le fichier et son SHA-256) : ce
correctif ne touche que les PDF **rendus** après sa livraison : facture validée non encore figée (premier
téléchargement), **regel** d'un fichier absent (`refreeze`, `issued_invoice_pdf.rs:238`), **envoi par courriel**
(qui fige au premier rendu), avoir, rappel.

**Décision de Guy du 2026-12-12 (Q1, tranchée)** : une facture validée qui ne tient plus sur la page est **refusée au
rendu, avec un message** ; elle n'est jamais coupée et ne retombe jamais sur un ancien rendu. Cette décision
**remplace la D2 de la fiche 49-4b** (repli sur le rendu de la 0.19.0) pour les factures et les avoirs ; le rappel
était déjà sans repli (décision de Guy du 2026-11-20).

**Fait établi par l'orchestrateur le 2026-12-12** : en production, aucune ligne chiffrée d'une facture validée n'a de
désignation de plus de 45 caractères ; le refus au rendu n'atteint donc aucune pièce réelle aujourd'hui.

## Prémisses vérifiées au code (`origin/main` `0ebc8d919`)

- **La troncature** : `crates/kesh-qrbill/src/pdf.rs:775-781`, dans `draw_invoice_section` :
  `layer.use_text(truncate_display(&line.description, 45), 9.0, Mm(col_desc), Mm(ty), helv)`. `truncate_display`
  (`pdf.rs:2264`) rend la chaîne si elle compte au plus 45 caractères, sinon ses 44 premiers et `…`. **Mesure : un
  nombre de caractères, non une largeur.** La police est Helvetica (intégrée, `helv`), 9 pt, ligne de base à `ty`.
  Les colonnes sont des abscisses fixes : `col_desc = 20`, `col_qty = 110`, `col_unit = 130`, `col_vat = 160`,
  `col_tot = 180` mm (`pdf.rs:684-688`) ; la désignation dispose donc de 90 mm, moins un écart avec la quantité. Le
  seuil 45/44 est un calibrage en caractères sans mesure (les capitales de 44 `W` déborderaient déjà).
- **La mesure en largeur existe** : `largeur_mm(texte, taille, gras)` (`largeurs.rs`, table AFM d'Helvetica), et la
  coupe en lignes `couper_ligne_a(ligne, largeur, taille)` (`pdf.rs:1466`) : frontières de mots, **un mot plus large
  que la ligne se coupe au dernier caractère qui tient**, espaces multiples réduites à une. Le commentaire s'en sert
  déjà : `texte_de_commentaire` (`pdf.rs:1406`, normalisation), `lignes_de_commentaire` (`pdf.rs:1440`, paragraphes,
  lignes vides de tête et de fin retirées), `COMMENTAIRE_LARGEUR = 170` (`pdf.rs:1392`), `COMMENTAIRE_TAILLE = 9`.
  **À réutiliser** (DRY), pas à réécrire.
- **La page est unique.** `PdfDocument::new` n'est appelé que deux fois (`pdf.rs:188`, facture ; `:245`, avoir),
  aucun `add_page` : **il n'y a pas de saut de page**. Ce qui ne tient pas est refusé par la garde
  `ty < plancher_des_lignes` (`pdf.rs:772`), qui rend `QrBillError::TooManyLines`. Le tableau part de 159 mm
  (`ordonnee_premiere_ligne`, `pdf.rs:902`), pas `LIGNE_PAS = 5` mm, plancher = séparateur QR (105 mm) + 15 mm +
  récapitulatif : **8 lignes imprimées sans récapitulatif**, moins avec (`docs/manual` § « Une facture tient sur
  une page »). Un avoir n'a pas de section QR (plancher `CONTENT_FLOOR_NO_QR = 15`). Les pièces de plusieurs pages
  relèvent de #1374, hors de cette fiche.
- **Le contrôle à la validation** : `controler_les_lignes` (`pdf.rs:982`) compte `lignes_imprimees` (`pdf.rs:930` :
  **1 pour toute ligne chiffrée**, tant que la désignation se tronque) contre `place_des_lignes` ; il est appelé par
  `controler_la_capacite_du_pdf` (`kesh-api/src/routes/invoice_pdf_service.rs:138`), elle-même appelée à la validation
  (`routes/invoices.rs:1005`) et rend `AppError::InvoiceLinesDoNotFitPdf { besoin, place }` **avant** le numéro et
  l'écriture. (Citation corrigée : `controler_la_capacite_du_pdf` est à `invoice_pdf_service.rs:138`.) Le pré-filtre `MAX_LINES_PER_PDF = 9` (`invoice_pdf_service.rs:80`) compte les lignes **de la pièce** et
  ne change pas. **Un avoir n'a aucun contrôle à l'émission** : sa capacité n'est refusée qu'au rendu
  (`credit_notes.rs:316`).
- **La saisie** : `MAX_DESCRIPTION_LEN = 1000` caractères (`routes/invoices.rs:58`, contrôle `:528`), colonne
  `VARCHAR(1000)` (`20260416000001_invoices.sql:45`, avoirs `20260627000001_credit_notes.sql:67`), commentaire
  compris (manuel, règle R025). Rien ne signale à la saisie qu'une désignation sera coupée au PDF aujourd'hui.
- **Le PDF d'une facture est figé** à son premier rendu après validation (`issued_invoice_pdf`), les **rappels** et
  les **avoirs** sont rendus à chaque demande. Une facture validée **non figée** se rend avec le code en fonction.
- **Les tests de référence** : `crates/kesh-qrbill/tests/rendu_avant_apres.rs` compare l'**empreinte** du rendu de
  lignes chiffrées à des références de la 0.19.0 (`tests/fixtures/avant-0.20.0/`). Elles ne changent que pour une
  désignation de plus de 45 caractères : **le seul scénario concerné est S7** (`rendu_avant_apres.rs:293`,
  « Entretien annuel de la chaudière et des radiateurs du bâtiment B », 64 caractères, ≈ 95 mm, qui se coupe en deux
  lignes). `neuf_pieces_chiffrees_se_rendent_comme_en_0_19_0` (`:411`) compare **toutes** les pièces : S7 en sort et
  reçoit un test dédié (AC-2, T1). S1-S6, S8, S9 (« Conseil stratégique », « Déplacement », « Location de salle »,
  « Prestation n », « Travaux de peinture ») et les pièces HTTP a à d de `kesh-api/tests/pdf_avant_apres_e2e.rs` restent
  identiques. Le module interdit de toucher aux scénarios (`:26`) : on **retire** S7 de la comparaison, on ne
  régénère rien.
- **`refreeze` rend de nouveau** : `issued_invoice_pdf.rs:238` rend par `render_document` une facture figée dont le
  fichier manque (410 sinon). L'envoi par courriel fige aussi au premier rendu ; le lot de rappels rend
  `refus_pdf_au_lot(message_trop_de_lignes_pdf(n))` (`invoice_email.rs:1127-1128`). Sous la décision du 2026-12-12,
  ces chemins refusent comme le rendu (AC-6b, AC-10, AC-11, AC-12).
- **Quatre appelants du dessin** : `draw_invoice_section` sert la facture, l'avoir, le rappel **et le spécimen** de
  l'essai d'envoi (`pdf.rs:71`, `generate_specimen_qr_bill_pdf`) ; les lignes i18n du spécimen sont courtes (« Prestation
  d'exemple »…) : sans effet.

### Inventaire clos des sites qui coupent un texte dans un PDF de Kesh

Relevé par `grep -n "truncate_display\|truncate_with_ellipsis\|truncate_keeping_suffix\|raccourcir\|MAX_CHARS"`
sur `crates/*/src` (le seul `truncate_display` hors `kesh-qrbill/src/pdf.rs` : aucun).

| # | Site | Texte | Sort |
|---|---|---|---|
| 1 | `kesh-qrbill/src/pdf.rs:776` | **désignation d'une ligne chiffrée** (facture, avoir, rappel, spécimen : une seule fonction, `draw_invoice_section`, sert les quatre) | **RÉSOLU ici** |
| 2 | `pdf.rs:595` (`IDENTITY_MAX_CHARS` = 46) | coordonnées de l'émetteur (IDE, téléphone, e-mail, site) | **angle mort assumé** : champ décoratif de la société, refuser serait disproportionné (décision écrite au code, Story 16-3a) ; pas une désignation |
| 3 | `pdf.rs:421` (`META_MAX_CHARS` = 32) | bloc des métadonnées de droite (n° client, référence…) | **angle mort assumé**, même motif |
| 4 | `pdf.rs:853`, `:855` (`REMINDER_NOTE_MAX_CHARS` = 78, `REMINDER_LABEL_MAX_CHARS` = 23) | libellés du bloc de rappel, **textes i18n de Kesh**, non saisis | **hors périmètre** : une traduction plus longue se règle en i18n |
| 5 | `pdf.rs:1497` (`raccourcir`, `...`) | lignes de la section de paiement | **hors périmètre** : le raccourci par « ... » est **imposé** par SIX § 3.5.4 (paliers R4 et P3) |
| 6 | `pdf.rs:866` (conditions de paiement), `:649`-`:653` (nom et adresse du destinataire) | **ne coupent pas** : aucune largeur n'est mesurée, une chaîne longue déborde à droite | **angle mort assumé** (ne perd rien, déborde) ; non traité ici |
| 6b | **autres sites qui débordent sans mesure** : nom et adresse de l'émetteur (`pdf.rs:540`, `:549`), lignes du bloc meta autres que le n° client (`:636`, #293), en-têtes de colonnes i18n (`:690-718`), libellés du récapitulatif et du total (`:817`, `:828-835`, textes de Kesh), montants larges (#1399) | **ne coupent pas** : une chaîne trop large déborde, rien ne se perd | **angle mort assumé, hors périmètre**, chacun avec son issue quand elle existe (#293, #1399) |
| 7 | `kesh-report/src/pdf.rs:423` (`truncate_with_ellipsis`) et ses appels `:445`, `:856`, `:1412`, `:1712`, `:1867`, `:2643-2661` | rapports (bilan, balance, journal, grand livre) : noms de compte, **libellé d'écriture à 26 caractères** (`:2655`), projet… | **autre générateur PDF, hors périmètre** : colonnes fixes d'un rapport, pas une pièce émise. Même famille de défaut (libellé d'écriture du grand livre coupé à 26) : **déjà tracé en [#2075](https://github.com/guycorbaz/kesh/issues/2075)** (ouverte) ; rien à ouvrir |

Pas de devis dans Kesh (aucune route ni aucun générateur), pas de PDF propre aux factures récurrentes (elles
produisent des factures qui passent par le site 1). **Aucun autre site ne coupe la désignation d'une ligne.**

## Reprise de la fiche 49-4b

La fiche `49-4b-designation-longue-retour-ligne.md` (Epic 62, `backlog`) traitait déjà #1363 avec #1400. **#1363 en
sort vers cette fiche** (décision de Guy du 2026-12-12) ; **#1400 reste à la 49-4b** (une issue par fiche : elle
n'entre pas ici). Ce que fix-1363 reprend, avec sa section d'origine :

| Reprise | Origine (49-4b) | Traitement ici |
|---|---|---|
| **D1** : la désignation se coupe par la fonction partagée `lignes_de_texte(description, largeur)`, montants à la première ligne, 5 mm par ligne de suite, `lignes_imprimees = max(1, n)` (V1-7) | § *Décisions*, D1 | reprise ; **largeur 87 mm** (`col_qty - col_desc - 3`) au lieu de 88 (`- 2`), parce que la mesure se fait par `largeur_mm` et qu'on garde 3 mm d'écart avec la quantité |
| **D3** : la dérogation à « une facture se réimprime à l'identique » ne vaut que pour les PDF **rendus de nouveau** (facture non figée, regel, avoir, rappel) ; une facture figée garde son PDF à l'octet | § *Décisions*, D3 | reprise ; la liste de D3 « ce qui change / ne change pas » s'écrit au manuel (tâche « manuel ») |
| **Réponses de Guy du 2026-11-20** : rappel rendu avec le nouveau rendu, **sans repli**, refusé s'il ne tient pas ; avoir : même dérogation | § *Réponses de Guy du 2026-11-20*, Q1 (a)(b) et Q3 | reprises telles quelles ; la décision du 2026-12-12 les étend à la facture non figée et au regel |
| **V1-1** (HIGH) : `couper_ligne_a` réduit les espaces doubles, de tête et de fin ; une désignation courte d'une pièce non figée changerait de rendu | § *Points à traiter*, V1-1 | **tranchée ici, remède (b)** : voir D9 et AC-2 ; le cas se teste |
| **V1-7** : une désignation sans rien d'imprimable compte une ligne | § *Points à traiter*, V1-7 | reprise (D4, AC-8) |
| **V1-3** : un repli observable | § *Points à traiter*, V1-3 | **sans objet** : il n'y a plus de repli |

**La D2 de la 49-4b (repli sur le rendu de la 0.19.0 pour une pièce qui ne tiendrait plus) est remplacée par la
décision de Guy du 2026-12-12** : refus au rendu, avec un message ; ni coupe, ni ancien rendu.

**Ce que fix-1363 laisse à la 49-4b (#1400, D4 de la 49-4b : repli et refus des caractères sans glyphe)** :
`lignes_de_texte` se construit **par extraction de la normalisation existante** (`texte_de_commentaire`), sans y
ajouter ni en retirer d'étape, de sorte que la 49-4b pourra y poser le repli des caractères (U+2010, U+2011, U+2012,
U+2212 vers « - », liste des invisibles) et le refus à la validation **en un seul endroit**, sans défaire cette fiche.
fix-1363 n'ajoute aucun refus ni repli de caractère. Elle ne fait pas semblant de traiter #1400 : un caractère sans
glyphe **continue d'être retiré en silence** de la désignation, comme du commentaire (un fait que le manuel dit déjà
pour les noms et adresses). La note en tête de la 49-4b et les lignes `49-4b` et `epic-62` de `sprint-status.yaml` le
disent (même commit).

## Décision (conception du retour à la ligne)

1. **Largeur.** `DESIGNATION_LARGEUR` = `col_qty - col_desc - 3 mm d'écart` = **87 mm** (constante nommée, écart
   documenté), mesurée par `largeur_mm` à 9 pt Helvetica, **non plus en nombre de caractères**.
2. **Une seule coupe.** Extraire de `lignes_de_commentaire` une fonction `lignes_de_texte(description, largeur)`
   (normalisation de `texte_de_commentaire`, paragraphes, coupe de `couper_ligne_a`, lignes vides de tête et de fin
   retirées) ; `lignes_de_commentaire` l'appelle avec `COMMENTAIRE_LARGEUR`, la désignation avec
   `DESIGNATION_LARGEUR`. **Aucune seconde coupe.** `truncate_display` reste pour les sites 2 à 4.
3. **Mots plus longs que la colonne** (un numéro de compteur de 90 caractères, une URL) : coupés au dernier caractère
   qui tient, comme pour un commentaire. Rien n'est jamais perdu.
4. **Hauteur variable.** Chaque ligne de texte prend `LIGNE_PAS` (5 mm), comme un commentaire ; une désignation de
   *n* lignes occupe *n* pas. Le bloc suivant (ligne suivante, récapitulatif, total) descend d'autant. Une
   désignation qui n'imprime rien (que des caractères invisibles) **compte une ligne** : la ligne chiffrée garde sa
   rangée de montants (`max(1, n)`).
5. **Alignement des colonnes de chiffres : sur la première ligne** de la désignation. Quantité, prix, TVA et total se
   posent à l'ordonnée de la **première** ligne ; les lignes suivantes ne portent que la désignation (suite sous la
   première, à `col_desc`). Les montants ne bougent pas d'abscisse.
6. **Pas de saut de page** : la page est unique. **La règle est donc : une désignation ne se coupe jamais entre deux
   pages, parce qu'il n'y a qu'une page ; ce qui ne tient pas est refusé.** La garde `ty < plancher` se pose avant
   **chaque** ligne de texte du bloc (comme le commentaire, `pdf.rs:760`) et rend le refus de rendu (D10). Le QR-bill reste
   sous le plancher : **aucune ligne, jamais, ne descend sous `plancher_des_lignes`** (séparateur QR, 15 mm de total,
   récapitulatif, bloc de rappel), donc la section de paiement n'est jamais chevauchée. La dernière page est la
   seule page.
7. **Le contrôle suit le dessin.** `lignes_imprimees` d'une ligne chiffrée devient `max(1,
   lignes_de_designation(..).len())`, **la fonction même que parcourt le dessin** (une seule source, comme pour le
   commentaire). `controler_les_lignes` refuse donc, **à la validation, avant numéro et écriture**, une facture dont
   les désignations coupées ne tiennent pas (`InvoiceLinesDoNotFitPdf { besoin, place }`, message de D11) : le
   défaut ne se découvre plus après coup.
8. **Borne.** Pas de nouvelle borne de longueur à la saisie : **1000 caractères** (colonne, route, manuel R025) ne
   change pas. **La borne en lignes est la page** : au plus 8 lignes imprimées pour tout le tableau (moins avec
   récapitulatif), à lire au regard de la désignation : ≈ 56 caractères par ligne en minuscules, soit ≈ 400 en 7
   lignes. Une désignation de 1000 caractères est refusée à la validation (« besoin » > « place »), non coupée.
   *Motif : la page décide, le refus nomme les chiffres, et le contournement (désignation courte, détail en
   commentaires) reste ouvert.* Un avertissement à la saisie **n'est pas** livré (décision du 2026-12-12).
9. **Identité pour ce qui tient déjà (V1-1 de la 49-4b, remède (b)).** Une désignation d'au plus 45 caractères,
   d'au plus 87 mm, à espaces simples, sans saut de ligne et de caractères WinAnsi se dessine **au même endroit, avec
   les mêmes opérations de contenu** qu'avant (la normalisation du commentaire laisse un tel texte intact) : les
   références de S1-S6, S8, S9 de `rendu_avant_apres.rs` ne changent pas. **Ce que la normalisation change, écrit et
   testé** (cas unitaire dédié, cible de la mutation M9) : une espace double, de tête ou de fin, une tabulation, un
   U+00A0 (qui devient espace **coupable**) et un U+00AD retiré changent le rendu d'une désignation, même courte. Le
   comportement retenu est de **normaliser**, comme pour le commentaire, et de **l'écrire au manuel** (liste de D3 de
   la 49-4b) ; la normalisation applique aussi **le repli des 125 lettres** (« Č » s'imprime « C ») et retire encore
   les caractères sans glyphe : c'est la part de #1400 que ce correctif touche **de fait** (elle ne se ferme pas ici ;
   écrite au manuel et aux notes).
10. **Le refus au rendu (décision de Guy du 2026-12-12), et son message.** Quand la pièce ne tient pas, le rendu rend
    une erreur **qui porte la demande et l'offre** (lignes imprimées demandées, lignes offertes, les mêmes nombres que
    `controler_les_lignes`, une seule source), non plus `TooManyLines(inv.lines.len())`. Le message nomme **la vraie
    cause** (« désignation longue ») et non « N lignes ». Texte neuf, fr-CH (clé `error-invoice-too-many-lines-for-pdf`
    réécrite, code d'erreur inchangé `INVOICE_TOO_MANY_LINES_FOR_PDF`, `details { besoin, place }`) :
    *« Le PDF de cette facture ne tient pas sur une page : ses lignes demandent { $besoin } lignes imprimées, la page
    en offre { $place }. Le plus souvent, une désignation longue en est la cause : elle s'imprime sur plusieurs lignes.
    Si la facture n'est plus modifiable, établissez un avoir, puis une nouvelle facture aux désignations plus
    courtes. »* Le pré-filtre `MAX_LINES_PER_PDF` (`invoice_pdf_service.rs:306`) garde sa phrase « N lignes », qui
    reste vraie pour lui. **Lien avec #1110** (ouverte : la phrase actuelle propose de modifier une facture validée) :
    le message neuf ne propose plus de « réduire le nombre de lignes » d'une facture validée et nomme l'avoir ; **#1110
    n'est pas traitée** (ses autres sites restent), elle est citée à l'orchestrateur pour qu'il la rattache ou la
    ferme avec la preuve de ce qui est corrigé. Les quatre catalogues, `message_trop_de_lignes_pdf`, le lot de
    rappels (`invoice_email.rs:1127`), `errors.rs:3430` et ses tests suivent.
11. **Le message de refus à la validation** (`error-invoice-lines-do-not-fit-pdf`) devient faux (« raccourcissez les
    commentaires » ; doc-comment « une désignation s'imprime sur une ligne, la raccourcir ne libère rien »). Texte neuf,
    fr-CH : *« Les lignes de cette facture ne tiennent pas sur la page de son PDF : elles demandent { $besoin } lignes
    imprimées, la page en offre { $place }. Une désignation longue s'imprime sur plusieurs lignes. Raccourcissez les
    désignations ou reportez-en le détail dans des lignes de commentaire, retirez des lignes, ou répartissez-les sur
    deux factures. La facture reste un brouillon. »* Il change dans les quatre catalogues (fr-CH `:4674`, de-CH `:4592`,
    it-CH `:4593`, en-CH `:4598`), dans le doc-comment et le `fallback` de `message_lignes_hors_page`
    (`errors.rs:2800-2805`), dans le test `invoice_validation_pdf_e2e.rs:265` (`phrase`) et dans `docs/api-external.md`
    (`:682`). Grep après patch : `raccourcissez les commentaires|shorten the comments|kürzen Sie die Kommentare|accorci
    i commenti`.

## Critères d'acceptation

- **AC-1** — Une désignation de 80 caractères, de 200 caractères (mots ordinaires) s'imprime **entière**, coupée
  entre deux mots, sur 2 puis 4 lignes de 87 mm au plus ; aucun « … » ; le texte extrait du PDF, relu en joignant les
  lignes par une espace, redonne la désignation (espaces simples).
- **AC-2** — Une désignation de 44 ou 45 caractères en minuscules, à espaces simples, sort **à l'identique** (même
  texte, même position, mêmes opérations). `rendu_avant_apres.rs` : **S1-S6, S8, S9 passent sans régénérer leurs
  références** (S7 sort de la comparaison, voir ci-dessous) ; les pièces HTTP a à d de `pdf_avant_apres_e2e.rs`
  restent identiques ; **S7 reçoit un test dédié** (T1) qui borne l'écart : mêmes polices, même `MediaBox`, même page ;
  textes égaux hors la désignation, qui se coupe en deux lignes ; ordonnées de ce qui suit décalées d'exactement
  `(n − 1) × 5` mm ; aucune référence régénérée.
- **AC-3** — Un mot de 120 caractères (sans espace) se coupe au dernier caractère qui tient ; la concaténation des
  lignes redonne le mot.
- **AC-4** — Quantité, prix unitaire, TVA et total sont à l'ordonnée de la **première** ligne de la désignation, aux
  abscisses inchangées ; les lignes suivantes de la désignation n'ont aucun montant ; la ligne suivante de la pièce
  commence *n* pas plus bas.
- **AC-5** — Aucun texte du tableau ne descend sous `plancher_des_lignes` ; sur une facture, aucun texte du tableau
  ne tombe dans la zone de la section de paiement (ordonnée ≥ 105 mm + 15 mm). La section de paiement est inchangée.
- **AC-6** — Une désignation qui ne tient pas dans la page : à la **validation** d'une facture, refus
  `InvoiceLinesDoNotFitPdf` (400) avec les lignes demandées et offertes, **sans numéro ni écriture**, le brouillon
  restant modifiable, message de D11 ; `controler_les_lignes` et le rendu s'accordent
  (`le_controle_et_le_rendu_s_accordent` étendu aux désignations coupées ; son assertion
  `lignes_imprimees(&chiffree(&"x".repeat(200), dec!(1))) == 1` est **fausse après le correctif** : elle devient le
  nombre de lignes coupées d'une chaîne de 200 `x` sans espace, calculé par la même fonction et vérifié à la main
  dans le test).
- **AC-6b** — **Rendu d'une facture validée non figée** : `GET /api/v1/invoices/{id}/pdf` d'une facture validée **par
  le dépôt** (donc sans contrôle) dont la désignation, coupée, ne tient plus rend `400
  INVOICE_TOO_MANY_LINES_FOR_PDF` (message de D10, `details { besoin, place }`), **ne fige rien** (aucune ligne
  `issued_invoice_pdf`) et ne retombe sur aucun ancien rendu. Test HTTP.
- **AC-7** — L'avoir et le rappel de la même facture coupent leurs désignations comme la facture ; le total, le
  récapitulatif et le bloc de rappel se placent sous la dernière ligne imprimée.
- **AC-8** — Une désignation d'un seul caractère invisible compte une ligne et imprime sa rangée de montants.
- **AC-9** — Les montants, totaux, TVA, arrondi et le contenu du code QR d'une pièce de désignations courtes ne
  changent pas ; **aucune écriture comptable** n'est touchée (`git diff` sans `kesh-db`, `kesh-core`).
- **AC-10** — **Regel** : `refreeze` (`issued_invoice_pdf.rs:238`) d'une facture figée dont le fichier manque et dont
  la désignation, coupée, ne tient plus refuse de la même façon que AC-6b (400, message de D10), **sans écrire de
  fichier** et sans toucher à l'empreinte enregistrée. Test HTTP (route du regel, facture validée par le dépôt avec
  PDF figé supprimé).
- **AC-11** — **Envoi par courriel** : l'envoi d'une facture validée non figée dont la désignation ne tient plus
  refuse de même (400, message de D10), **ne fige rien et n'envoie rien** ; dans le lot de rappels,
  `refus_pdf_au_lot` porte le message de D10 avec ses nombres (`details.message`). Test HTTP du refus de l'envoi et
  test du lot.
- **AC-12** — **Rappel** : le PDF de rappel d'une facture dont la désignation, coupée, ne tient plus (avec le bloc de
  rappel) rend le même refus (décision du 2026-11-20 : sans repli). Test HTTP.
- **AC-13** — **Le chemin qui reste à l'utilisateur** est écrit au manuel (règle visible) : voir la tâche « manuel ».
  Test : aucun ; vérifié par la relecture du manuel et par le message de D10, qui nomme l'avoir.

## Tâches

- [ ] **Tests d'abord (rouges)** : unitaires de `lignes_de_designation` / `lignes_de_texte` (AC-1, AC-3, AC-8),
      test d'extraction de texte du PDF (AC-1), position des montants (AC-4), plancher (AC-5), refus (AC-6) ; ils
      échouent sur l'ancien code.
- [ ] `pdf.rs` : extraire `lignes_de_texte(description, largeur)` de `lignes_de_commentaire` ; ajouter
      `DESIGNATION_LARGEUR` et `lignes_de_designation` ; dessiner la désignation par ce découpage dans
      `draw_invoice_section` (montants à la première ligne, garde avant chaque ligne) ; `lignes_imprimees` de la
      ligne chiffrée = `max(1, lignes_de_designation(..).len())`.
- [ ] **Refus au rendu** (D10) : l'erreur du rendu porte `besoin` et `place` (une seule source avec
      `controler_les_lignes`) ; `map_qrbill_error` (`invoice_pdf_service.rs:687`), `message_trop_de_lignes_pdf`,
      `errors.rs:3430`, le lot de rappels (`invoice_email.rs:1127`), quatre catalogues, tests existants
      (`invoice_pdf_service.rs:2254`, `invoice_email.rs:2014`). Le pré-filtre `:306` garde « N lignes ».
- [ ] **Refus à la validation** (D11) : quatre catalogues, `errors.rs:2800-2805`, `invoice_validation_pdf_e2e.rs:265`,
      `docs/api-external.md:682`, contrôle `textes_coherents.rs`.
- [ ] **Tests de référence** : `rendu_avant_apres.rs` : S7 retiré de la comparaison (filtre
      `|nom| nom != "S7-…"` avec commentaire renvoyant à cette fiche) et test dédié (AC-2) ;
      `le_controle_et_le_rendu_s_accordent` corrigé (AC-6) ; aucune référence régénérée.
- [ ] **Tests HTTP** : AC-6b (rendu non figé), AC-10 (regel), AC-11 (envoi et lot), AC-12 (rappel), validation
      (400 sans numéro ni écriture) ; un E2E Playwright du refus d'une désignation trop longue à la validation,
      ajouté à `frontend/tests/e2e/invoice-validation-pdf.spec.ts` (parcours visible : le message nomme la
      désignation).
- [ ] **Greper le symptôme** sur tout le dépôt et traiter tous les sites dans le même patch : `truncate_display`,
      `\b44\b`, `\b45\b`, « réduite à 44 », « au-delà de 45 caractères » (`pdf.rs:503-511`, `:926-929`,
      `types.rs:196`, commentaire de `rendu_avant_apres.rs`, **`crates/kesh-qrbill/README.md:20`** « when longer than
      45 characters, shortened to 44 and "…" »), `docs/testing.md` § recette de montée (les désignations
      de F2 à F8 restent à 44 caractères au plus ; F1, figée, en porte une plus longue : les phrases « le rendu d'une
      désignation de plus de 44 caractères » deviennent fausses et se réécrivent), `scripts/recette-montee.sh:668-769`
      (ses contrôles restent justes ; les commentaires à relire).
- [ ] **Manuel** (voir ci-dessous), français ; DE/IT/EN ne citent pas la règle (traductions à venir).
- [ ] Notes de version (ci-dessous). `CHANGELOG.md` n'est pas écrit dans la story.
- [ ] Mutations (voir ci-dessous). Gate ciblé en cours de boucle ; gate complet (`scripts/test-fast.sh`, E2E
      complet, `scripts/gate-ci.sh`) au dernier commit de code, base remise à zéro avant.
- [ ] **Recette visuelle** (voir ci-dessous), captures hors dépôt (`kesh-gate-logs/`).

## Tests et mutations prévues

**Unitaires** (`pdf.rs`, module `tests`) : désignation vide de contenu imprimable (0 ligne → compte 1) ; 44, 45, 46
caractères ; frontière de mot à 87 mm exacte (un mot qui tient pile, un mot qui déborde de 0,1 mm) ; mot de 120
caractères ; capitales (`W` × 40 : la coupe se fait en largeur, non en caractères) ; espaces multiples et saut de
ligne ; accents ; chaîne de 1000 caractères (nombre de lignes borné, rien de perdu) ; **cas de normalisation (D9)** :
espaces doubles, espace de tête et de fin, tabulation, U+00A0, U+00AD, « Č » : comportement écrit, cible de M9.

**T1 — S7 dédié** (`rendu_avant_apres.rs`, voir AC-2) et équivalence corrigée (AC-6).

**HTTP** (`kesh-api/tests/`) : validation refusée (400, ni numéro ni écriture, message de D11) ; AC-6b, AC-10, AC-11,
AC-12 (message de D10, `details { besoin, place }`, aucun fichier figé, rien d'envoyé).

**Génération PDF** : `generate_qr_bill_pdf_with_date` d'une facture à désignations de 44, 80 et 200 caractères,
`empreinte::textes` : **la désignation entière se retrouve** (lignes jointes), les montants aux ordonnées de la
première ligne, aucun `…` dans le tableau. Même test sur `generate_credit_note_pdf_with_date`.

**Capacité** : désignation longue qui ne tient plus : refus de rendu (D10) au rendu, `controler_les_lignes` en
`LignesHorsPage` avec `besoin`/`place` exacts ; **il n'y a pas de saut de page** (page unique) : le test le **dit** (le
PDF d'une pièce qui tient n'a qu'une page ; celui d'une pièce qui ne tient pas n'existe pas) ; désignation pile à la
limite de capacité (acceptée) et d'une ligne de plus (refusée) ; un avoir, au plancher plus bas, en accepte davantage.
Un test d'API (`kesh-api`) : la validation d'une facture à désignation trop longue rend 400 sans numéro ni écriture.

**Mutations à jouer** (chacune doit rougir ; restaurer puis **toucher le fichier**, cf. binaire périmé) :
M1 retour de `truncate_display(.., 45)` au site 1 ; M2 `DESIGNATION_LARGEUR` à 90 ou 120 (déborde sur la quantité) ;
M3 montants posés à l'ordonnée de la **dernière** ligne ; M4 `ty -= LIGNE_PAS` une fois par ligne chiffrée et non
par ligne de texte (chevauchement) ; M5 `lignes_imprimees` d'une ligne chiffrée rendu à 1 (le contrôle ment) ;
M6 garde `ty < plancher` retirée du bloc de désignation (descend sur le QR) ; M7 coupe du mot long retirée (mot
perdu) ; M8 `max(1, n)` devenu `n` (ligne sans montants) ; M9 normalisation des espaces retirée (cas de normalisation D9
**rouge**, AC-2 reste vert) ; M10 le rendu retombe sur la troncature quand la pièce ne tient pas (AC-6b, AC-10,
AC-11, AC-12 rouges) ; M11 `refreeze` ou l'envoi ne rend plus le refus (AC-10, AC-11 rouges) ; M12 le refus de rendu
ne porte plus `besoin`/`place` (test du message rouge).

## Tâche « manuel » (règles visibles à écrire)

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, **sous-section « Une facture tient sur une page »**
(`:214-231`, concept, mise en œuvre, règles) :

- remplacer R056 (« Une ligne chiffrée occupe une ligne imprimée, un commentaire autant que son texte ») par : « Une
  ligne chiffrée occupe autant de lignes imprimées que sa désignation en demande, un commentaire autant que son
  texte. » ;
- ajouter les règles : la désignation d'une ligne chiffrée **s'imprime en entier**, coupée entre deux mots (un mot
  trop long se coupe où il tient) ; quantité, prix, TVA et total se placent sur sa **première** ligne ; **il n'y a
  pas de saut de page** : une désignation trop longue pour la place restante fait refuser la facture à la validation,
  avec les lignes demandées et offertes ; **le contournement** : une désignation courte, le détail en lignes de
  commentaire (ou une facture de moins de lignes) ; la désignation de 1000 caractères au plus (R025) peut donc
  dépasser ce que la page imprime ;
- dans la mise en œuvre : « Faute de place, **raccourcissez les désignations**, **reportez-en le détail dans des
  lignes de commentaire**, retirez des lignes… » ;
- un rappel ou un avoir rendu avec le code neuf coupe de même ; **une facture déjà figée garde son PDF** ;
- **les chemins qui rendent de nouveau une facture validée, et ce qui reste à l'utilisateur** (règle visible) : le
  premier téléchargement d'une facture non figée, le regel d'un fichier absent, l'envoi par courriel et le rappel
  **refusent** une facture dont la désignation, coupée, ne tient plus, avec le message de D10 ; Kesh ne la coupe pas et
  ne retombe pas sur l'ancien rendu. Chemin de l'utilisateur : **dévalider** si rien ne l'empêche (aucun règlement,
  avoir, rappel, envoi ni rapprochement bancaire), raccourcir, revalider ; sinon **établir un avoir** (qui annule la
  facture) puis une **nouvelle facture** aux désignations plus courtes ; **un avoir, émis sans contrôle de place,
  peut lui aussi être refusé au rendu** (cas rare, écrit en une phrase : son PDF ne se produit pas, l'écriture et le
  total de l'avoir restent justes) ;
- **ce que la normalisation change** dans une désignation (D9) : blancs et U+00A0 remplacés par une espace (qui peut
  se couper), espaces doubles, de tête et de fin réduites, U+00AD retiré, lettres repliées (« Č » s'imprime « C »),
  caractères sans glyphe toujours retirés. **Ne pas promettre** le repli des caractères non repliés (« − », « ‑ »,
  grec, cyrillique) : il relève de #1400 et de la 49-4b ;
- **le paragraphe de mise à jour de la v0.27.0 au manuel d'administration**
  (`docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`), à côté de celui de la 0.20.0 (`:243`, « se
  rendent au même dessin qu'en 0.19.1 pour des désignations de 44 caractères au plus ») : ce que la mise à jour
  change (désignations entières sur plusieurs lignes ; validation et PDF refusent ce qu'ils coupaient ; une facture
  déjà figée ne bouge pas) ; **pas de migration** ; la phrase de la 0.20.0 se relit contre la règle neuve.

**Retrait** : le manuel FR ne contient aucune phrase annonçant la troncature à 44 caractères (greps du 2026-12-12 :
`44 caract`, `tronqu`, `points de suspension`, `réduite`, sur `docs/manual/fr/chapitres`, `user-manual.tex`,
`admin-manual.tex` et le PDF aplati) ; le seul « points de suspension » (`facturation.tex:537`) parle des caractères
refusés. **À recontrôler par grep** au développement, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
Numéros `% R…` : prendre les suivants libres **au moment du développement** (`grep -rhoE "% R[0-9]+"`), sans
supposer ceux de cette fiche. Les PDF des manuels ne se commitent pas dans `story/…` ou `fix/…` ; le `.tex` seul.

## Notes de version

- ⚠️ **Changement de contrat** (en tête des notes de version) — La **validation** d'une facture
  (`POST /api/v1/invoices/{id}/validate`) et le **PDF** d'une facture, d'un avoir ou d'un rappel
  (`GET …/pdf`, regel, envoi par courriel) **refusent désormais ce qu'ils tronquaient** : une désignation qui,
  coupée en lignes, ne tient plus sur la page. Validation : `400 INVOICE_LINES_DO_NOT_FIT_PDF` ; PDF :
  `400 INVOICE_TOO_MANY_LINES_FOR_PDF`, avec `details { besoin, place }`. Aucun champ ni route neufs.
- **Fixed** — Le PDF d'une facture, d'un avoir ou d'un rappel imprime la **désignation entière** d'une ligne,
  coupée sur plusieurs lignes, au lieu de la tronquer à 44 caractères suivis de « … » ; les quantités, prix, TVA et
  totaux restent alignés sur la première ligne. Les montants et les écritures ne changent pas.
  ([#1363](https://github.com/guycorbaz/kesh/issues/1363)).
- **Changed** — Une désignation trop longue pour la place restante sur la page fait **refuser la facture à la
  validation** (« lignes imprimées demandées et offertes »), sans numéro ni écriture, au lieu d'être tronquée ; le
  brouillon se corrige alors (désignation plus courte, détail en lignes de commentaire). Une facture validée qui ne
  tient plus est refusée au rendu, avec un message ; elle se remplace par un avoir et une nouvelle facture si elle ne
  peut plus être dévalidée. Les factures déjà figées gardent leur PDF. Le texte d'une désignation est normalisé comme
  celui d'un commentaire (espaces réduites, lettres repliées : « Č » s'imprime « C »).

## Recette visuelle

Captures **du PDF** (thème sans objet : un PDF), rendues par `mutool draw -r 100` ou `pdftoppm`, sur une **base de
démonstration** et des textes inventés (jamais de donnée réelle), jointes au Dev Agent Record et au prompt de la
revue de code, hors dépôt (`kesh-gate-logs/`) : **facture** à désignation de 44, de 80 et de 200 caractères (montants
alignés sur la première ligne, rien ne touche la colonne de la quantité) ; une désignation à un mot très long ; une
facture dont la désignation **ne tient plus** (capture du **refus** à la validation, message nommant lignes demandées
et offertes) et la même désignation raccourcie, juste acceptée, **le tableau au ras du séparateur QR sans le
toucher** ; l'avoir correspondant ; un rappel. Les captures comparent le **avant** (`origin/main`) et l'**après**.

## Angles morts assumés (cas rares : écrits, non codés — décision de Guy du 2026-12-04)

- **Les sites 2, 3, 4, 6 de l'inventaire** (coordonnées, métadonnées, libellés du rappel, destinataire et conditions
  de paiement) : inchangés ; le 2 et le 3 coupent encore en caractères.
- **Une facture validée non figée (premier téléchargement, regel, envoi), ou un rappel, qui tenait avec une
  désignation tronquée et ne tient plus coupée** : le rendu la **refuse** (D10, 400), comme le manuel le dit déjà
  d'un rappel qui remplit juste la page (R059). **Aucun repli sur la troncature ni sur un ancien rendu** (décision de
  Guy du 2026-12-12). Chemin de l'utilisateur, par cas : facture non figée sans empêchement : dévalider, raccourcir,
  revalider ; facture réglée, créditée, rappelée, envoyée ou rapprochée (empêchements de la dévalidation :
  `UnvalidationBlocker::Settled`, `Credited`, `HasReminders`, `Emailed`, `MatchedBankTransaction`), regel, rappel :
  **un avoir, puis une nouvelle facture** (R059). Rien ne perd de données ni ne fausse les comptes ; le paiement par
  le code QR d'origine reste possible. **Fait établi le 2026-12-12 : en production, aucune ligne chiffrée d'une
  facture validée n'a de désignation de plus de 45 caractères**, le refus n'atteint donc aucune pièce réelle.
- **Un avoir** n'a aucun contrôle de place à l'émission (`credit_notes.rs:316`) : l'avoir d'une facture d'avant à
  désignations longues peut être émis, puis refusé au rendu. Cas rare, **écrit au manuel, non codé** (décision du
  2026-12-04).
- **Les chemins de la mise à jour** : une désignation coupée ne tient plus là où une désignation tronquée tenait ;
  c'est le sens même du correctif, déclaré par ⚠️ aux notes de version.
- **Plusieurs pages** : hors périmètre, #1374.
- **Une désignation de 45 caractères de capitales larges** (`W`) déborde encore sur la quantité si elle est d'au plus
  45 caractères et plus large que 87 mm : le chemin d'identité (AC-2) ne s'applique qu'à ce qui tient ; une telle
  désignation se coupe en largeur (donc **aussi** corrigée) ; l'identité à l'octet ne vaut que pour le texte ordinaire.
- **Le pas des lignes de suite est celui d'une rangée** (5 mm) : une suite de désignation se distingue d'une rangée
  nouvelle par l'absence de montants ; assumé, sans filet ni retrait.

## Questions au Project Lead

Aucune. **Q1** (refus ou repli pour une facture validée qui ne tient plus) est **tranchée par Guy le 2026-12-12** :
refus au rendu, avec un message. **Q3** (libellé d'écriture du grand livre) est tracée en #2075. La borne en lignes
propre à la désignation (ex-Q2) n'est **pas retenue** : la page borne, et le refus nomme les chiffres (D8).

## Changement de contrat (API) — ⚠️

- `POST /api/v1/invoices/{id}/validate` rend `400 INVOICE_LINES_DO_NOT_FIT_PDF` pour un brouillon que la 0.26.1
  validait (désignation longue tronquée) ; `GET /invoices/{id}/pdf`, le regel, l'envoi et le PDF de rappel rendent
  `400 INVOICE_TOO_MANY_LINES_FOR_PDF` pour une pièce qu'ils servaient. **Aucun champ, aucune route, aucun code
  neufs** ; `details { besoin, place }` s'ajoute au second (champs facultatifs). Annoncé ⚠️ en tête des notes de
  version et dans `docs/api-external.md` (`:682`, paragraphe « Valider une facture — des lignes qui ne tiennent pas
  sur la page du PDF » : « une ligne chiffrée s'imprime sur une ligne » devient « sur autant de lignes que sa
  désignation en demande », et la liste des remèdes de D11), avec le cas du rendu d'une facture déjà validée (D10).
  La release v0.27.0 est de toute façon `b`.

## Dev Notes

- **Fichiers touchés du cœur (voir aussi la liste complémentaire ci-dessous)** :
  `crates/kesh-qrbill/src/pdf.rs`, `crates/kesh-qrbill/src/types.rs` (doc de `LinePdfKind::Priced`),
  `crates/kesh-qrbill/tests/rendu_avant_apres.rs` (commentaire seul), un test d'API de validation dans
  `crates/kesh-api/tests/`, `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `docs/testing.md` (phrases de
  la recette de montée). **Un seul générateur PDF** (`draw_invoice_section` sert facture, avoir et rappel) :
  **pas de découpage préventif** (≤ 5 modules, aucune recyclage de défauts).
- **État actuel de `draw_invoice_section`** (lu) : en-tête, bloc identité, métadonnées, destinataire ; tableau (garde
  haute `HeaderOverflow`), boucle des lignes (commentaire : lignes de texte avec garde ; ligne chiffrée : une ligne,
  cinq colonnes), total, récapitulatif, bloc de rappel, conditions. **À préserver** : l'ordre et les pas du reste, la
  garde de capacité avant chaque ligne (oracle du contrôle), l'erreur du refus (D10 : elle porte désormais `besoin` et
  `place`, non plus `inv.lines.len()`), le comportement du
  commentaire et du titre de section (`lignes_de_commentaire` inchangée de résultat).
- **Mesure** : `largeur_mm` mesure la chaîne telle qu'elle se dessine ; le texte coupé doit être celui que dessine
  `use_text` (même normalisation que `texte_de_commentaire`, sans `texte_imprime` ni `texte_code`).
- **Aucune requête SQL**, aucune migration, aucun `kesh-db`. Frontend : aucun changement (le refus existe déjà) ;
  les messages de refus changent (D10, D11) ; le frontend les affiche tels que l'API les rend. **Le message actuel ne
  « reste » pas vrai** : il propose de raccourcir des commentaires et dit « N lignes ».
- **Fichiers touchés en plus** : `crates/kesh-api/src/errors.rs`, `invoice_pdf_service.rs`, `invoice_email.rs`,
  `crates/kesh-i18n/locales/*/messages.ftl` (quatre), `docs/api-external.md`, `crates/kesh-qrbill/README.md`,
  `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`, `frontend/tests/e2e/invoice-validation-pdf.spec.ts`.
  Modules : `kesh-qrbill`, `kesh-api`, `kesh-i18n`, frontend (test seul) : **quatre**, sous le seuil de cinq.
- **Revue** (Review Iteration Rule) : le prompt de chaque passe nomme le manuel (`docs/manual/`, PDF compris, aplati
  avant de greper) et exige la liste des axes exercés / non exercés ; ses axes incluent : la coupe en largeur
  (capitales, mots longs), le refus à la validation, l'identité de `rendu_avant_apres`, les trois documents.
- **Gate** : base remise à zéro avant le gate complet ; E2E complet au dernier commit de code ;
  `KESH_COOKIE_SECURE=false` (docs/testing.md).

## Change Log

- 2026-12-12 : fiche rédigée (`bmad-create-story`), `ready-for-dev`. Validation adversariale à lancer (Review
  Iteration Rule, première passe jamais ciblée ni Haiku).
- 2026-12-12 : **remédiation de la validation P1** (rapport `kesh-gate-logs/fix1363/validation-P1.md`, Opus 5.5,
  bilan 0/2/5/8 ; remédiation par un agent Opus 5.5, aucun code touché). H1 : S7 sort de l'équivalence, test dédié,
  assertion `"x".repeat(200)` corrigée (AC-2, AC-6) ; H2 : § *Reprise de la fiche 49-4b* (D1, D3, réponses de Guy du
  2026-11-20, V1-1 tranchée en (b) et V1-7 reprises ; D2 remplacée par la décision du 2026-12-12 ; #1400 reste à la
  49-4b) ; M1 : message de validation neuf (D11) ; M2 : regel, envoi, rappel (AC-6b, AC-10 à AC-12), chemin de
  l'utilisateur écrit ; M3 : message du refus au rendu qui nomme la désignation, lié à #1110 sans la traiter (D10) ;
  M4 : ⚠️ aux notes de version et à `api-external.md` ; M5 : manuel complété ; LOW L1 à L8 traités ; Q1 tranchée,
  Q3 retirée (#2075), plus aucune question. Décision de Guy du 2026-12-12 intégrée : refus au rendu, sans repli.
  Une passe P2 reste à lancer (modèle Sonnet, contexte frais).
