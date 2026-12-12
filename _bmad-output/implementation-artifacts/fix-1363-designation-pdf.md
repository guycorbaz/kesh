# Correctif : la désignation d'une ligne se coupe sur plusieurs lignes dans le PDF, au lieu d'être tronquée à 44 caractères (#1363)

Status: ready-for-dev

*Fiche rédigée le 2026-12-12, branche `fix/1363-designation-pdf`, partie de `origin/main` (`0ebc8d919`, v0.26.1 et
suites). Correctif hors epic, **P2**, release **v0.27.0** (décision de Guy du 2026-12-12). **Aucune migration**, aucun
changement d'API. Issue : [#1363](https://github.com/guycorbaz/kesh/issues/1363). Fait d'usage, signalé le 2026-12-12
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
correctif ne touche que les PDF rendus **après** sa livraison (facture validée non encore figée, avoir, rappel).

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
  `controler_la_capacite_du_pdf` (`kesh-api/src/routes/invoice_pdf_service.rs:136`), elle-même appelée à la validation
  (`routes/invoices.rs:1005`) et rend `AppError::InvoiceLinesDoNotFitPdf { besoin, place }` **avant** le numéro et
  l'écriture. Le pré-filtre `MAX_LINES_PER_PDF = 9` (`invoice_pdf_service.rs:80`) compte les lignes **de la pièce** et
  ne change pas. **Un avoir n'a aucun contrôle à l'émission** : sa capacité n'est refusée qu'au rendu
  (`credit_notes.rs:316`).
- **La saisie** : `MAX_DESCRIPTION_LEN = 1000` caractères (`routes/invoices.rs:58`, contrôle `:528`), colonne
  `VARCHAR(1000)` (`20260416000001_invoices.sql:45`, avoirs `20260627000001_credit_notes.sql:67`), commentaire
  compris (manuel, règle R025). Rien ne signale à la saisie qu'une désignation sera coupée au PDF aujourd'hui.
- **Le PDF d'une facture est figé** à son premier rendu après validation (`issued_invoice_pdf`), les **rappels** et
  les **avoirs** sont rendus à chaque demande. Une facture validée **non figée** se rend avec le code en fonction.
- **Les tests de référence** : `crates/kesh-qrbill/tests/rendu_avant_apres.rs` compare l'**empreinte** du rendu de
  lignes chiffrées à des références de la 0.19.0 (`tests/fixtures/avant-0.20.0/`). Elles ne doivent changer que pour
  une désignation de plus de 45 caractères (voir AC-2).

### Inventaire clos des sites qui coupent un texte dans un PDF de Kesh

Relevé par `grep -n "truncate_display\|truncate_with_ellipsis\|truncate_keeping_suffix\|raccourcir\|MAX_CHARS"`
sur `crates/*/src` (le seul `truncate_display` hors `kesh-qrbill/src/pdf.rs` : aucun).

| # | Site | Texte | Sort |
|---|---|---|---|
| 1 | `kesh-qrbill/src/pdf.rs:776` | **désignation d'une ligne chiffrée** (facture, avoir, rappel : une seule fonction, `draw_invoice_section`, sert les trois) | **RÉSOLU ici** |
| 2 | `pdf.rs:595` (`IDENTITY_MAX_CHARS` = 46) | coordonnées de l'émetteur (IDE, téléphone, e-mail, site) | **angle mort assumé** : champ décoratif de la société, refuser serait disproportionné (décision écrite au code, Story 16-3a) ; pas une désignation |
| 3 | `pdf.rs:421` (`META_MAX_CHARS` = 32) | bloc des métadonnées de droite (n° client, référence…) | **angle mort assumé**, même motif |
| 4 | `pdf.rs:853`, `:855` (`REMINDER_NOTE_MAX_CHARS` = 78, `REMINDER_LABEL_MAX_CHARS` = 23) | libellés du bloc de rappel, **textes i18n de Kesh**, non saisis | **hors périmètre** : une traduction plus longue se règle en i18n |
| 5 | `pdf.rs:1497` (`raccourcir`, `...`) | lignes de la section de paiement | **hors périmètre** : le raccourci par « ... » est **imposé** par SIX § 3.5.4 (paliers R4 et P3) |
| 6 | `pdf.rs:866` (conditions de paiement), `:649`-`:653` (nom et adresse du destinataire) | **ne coupent pas** : aucune largeur n'est mesurée, une chaîne longue déborde à droite | **angle mort assumé** (ne perd rien, déborde) ; non traité ici |
| 7 | `kesh-report/src/pdf.rs:423` (`truncate_with_ellipsis`) et ses appels `:445`, `:856`, `:1412`, `:1712`, `:1867`, `:2643-2661` | rapports (bilan, balance, journal, grand livre) : noms de compte, **libellé d'écriture à 26 caractères** (`:2655`), projet… | **autre générateur PDF, hors périmètre** : colonnes fixes d'un rapport, pas une pièce émise. Même famille de défaut (libellé d'écriture du grand livre coupé à 26) : **à tracer en issue** par l'orchestrateur (recherche `--state all` « tronqu » faite le 2026-12-12 : aucune ouverte) |

Pas de devis dans Kesh (aucune route ni aucun générateur), pas de PDF propre aux factures récurrentes (elles
produisent des factures qui passent par le site 1). **Aucun autre site ne coupe la désignation d'une ligne.**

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
   **chaque** ligne de texte du bloc (comme le commentaire, `pdf.rs:760`) et rend `TooManyLines`. Le QR-bill reste
   sous le plancher : **aucune ligne, jamais, ne descend sous `plancher_des_lignes`** (séparateur QR, 15 mm de total,
   récapitulatif, bloc de rappel), donc la section de paiement n'est jamais chevauchée. La dernière page est la
   seule page.
7. **Le contrôle suit le dessin.** `lignes_imprimees` d'une ligne chiffrée devient `max(1,
   lignes_de_designation(..).len())`, **la fonction même que parcourt le dessin** (une seule source, comme pour le
   commentaire). `controler_les_lignes` refuse donc, **à la validation, avant numéro et écriture**, une facture dont
   les désignations coupées ne tiennent pas (`InvoiceLinesDoNotFitPdf { besoin, place }`, message existant) : le
   défaut ne se découvre plus après coup.
8. **Borne.** Pas de nouvelle borne de longueur à la saisie : **1000 caractères** (colonne, route, manuel R025) ne
   change pas. **La borne en lignes est la page** : au plus 8 lignes imprimées pour tout le tableau (moins avec
   récapitulatif), à lire au regard de la désignation : ≈ 56 caractères par ligne en minuscules, soit ≈ 400 en 7
   lignes. Une désignation de 1000 caractères est refusée à la validation (« besoin » > « place »), non coupée.
   *Motif : la page décide, le refus nomme les chiffres, et le contournement (désignation courte, détail en
   commentaires) reste ouvert.* Un avertissement à la saisie **n'est pas** livré (décision du 2026-12-12).
9. **Identité pour ce qui tient déjà.** Une désignation d'au plus 45 caractères, d'au plus 87 mm, à espaces simples,
   sans saut de ligne et de caractères WinAnsi se dessine **au même endroit, avec les mêmes opérations de contenu**
   qu'avant (la normalisation du commentaire laisse un tel texte intact) : les références de
   `rendu_avant_apres.rs` ne changent pas.

## Critères d'acceptation

- **AC-1** — Une désignation de 80 caractères, de 200 caractères (mots ordinaires) s'imprime **entière**, coupée
  entre deux mots, sur 2 puis 4 lignes de 87 mm au plus ; aucun « … » ; le texte extrait du PDF, relu en joignant les
  lignes par une espace, redonne la désignation (espaces simples).
- **AC-2** — Une désignation de 44 ou 45 caractères en minuscules, à espaces simples, sort **à l'identique** (même
  texte, même position, mêmes opérations) ; `rendu_avant_apres.rs` passe **sans** régénérer ses références.
- **AC-3** — Un mot de 120 caractères (sans espace) se coupe au dernier caractère qui tient ; la concaténation des
  lignes redonne le mot.
- **AC-4** — Quantité, prix unitaire, TVA et total sont à l'ordonnée de la **première** ligne de la désignation, aux
  abscisses inchangées ; les lignes suivantes de la désignation n'ont aucun montant ; la ligne suivante de la pièce
  commence *n* pas plus bas.
- **AC-5** — Aucun texte du tableau ne descend sous `plancher_des_lignes` ; sur une facture, aucun texte du tableau
  ne tombe dans la zone de la section de paiement (ordonnée ≥ 105 mm + 15 mm). La section de paiement est inchangée.
- **AC-6** — Une désignation qui ne tient pas dans la page : à la **validation** d'une facture, refus
  `InvoiceLinesDoNotFitPdf` (400) avec les lignes demandées et offertes, **sans numéro ni écriture**, le brouillon
  restant modifiable ; au **rendu**, `TooManyLines` (400) ; `controler_les_lignes` et le rendu s'accordent
  (`le_controle_et_le_rendu_s_accordent` étendu aux désignations coupées).
- **AC-7** — L'avoir et le rappel de la même facture coupent leurs désignations comme la facture ; le total, le
  récapitulatif et le bloc de rappel se placent sous la dernière ligne imprimée.
- **AC-8** — Une désignation d'un seul caractère invisible compte une ligne et imprime sa rangée de montants.
- **AC-9** — Les montants, totaux, TVA, arrondi et le contenu du code QR d'une pièce de désignations courtes ne
  changent pas ; **aucune écriture comptable** n'est touchée (`git diff` sans `kesh-db`, `kesh-core`).

## Tâches

- [ ] **Tests d'abord (rouges)** : unitaires de `lignes_de_designation` / `lignes_de_texte` (AC-1, AC-3, AC-8),
      test d'extraction de texte du PDF (AC-1), position des montants (AC-4), plancher (AC-5), refus (AC-6) ; ils
      échouent sur l'ancien code.
- [ ] `pdf.rs` : extraire `lignes_de_texte(description, largeur)` de `lignes_de_commentaire` ; ajouter
      `DESIGNATION_LARGEUR` et `lignes_de_designation` ; dessiner la désignation par ce découpage dans
      `draw_invoice_section` (montants à la première ligne, garde avant chaque ligne) ; `lignes_imprimees` de la
      ligne chiffrée = `max(1, lignes_de_designation(..).len())`.
- [ ] **Greper le symptôme** sur tout le dépôt et traiter tous les sites dans le même patch : `truncate_display`,
      `\b44\b`, `\b45\b`, « réduite à 44 », « au-delà de 45 caractères » (`pdf.rs:503-511`, `:926-929`,
      `types.rs:196`, commentaire de `rendu_avant_apres.rs`), `docs/testing.md` § recette de montée (les désignations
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
ligne ; accents ; chaîne de 1000 caractères (nombre de lignes borné, rien de perdu).

**Génération PDF** : `generate_qr_bill_pdf_with_date` d'une facture à désignations de 44, 80 et 200 caractères,
`empreinte::textes` : **la désignation entière se retrouve** (lignes jointes), les montants aux ordonnées de la
première ligne, aucun `…` dans le tableau. Même test sur `generate_credit_note_pdf_with_date`.

**Capacité** : désignation longue qui ne tient plus : `TooManyLines` au rendu, `controler_les_lignes` en
`LignesHorsPage` avec `besoin`/`place` exacts ; **il n'y a pas de saut de page** (page unique) : le test le **dit** (le
PDF d'une pièce qui tient n'a qu'une page ; celui d'une pièce qui ne tient pas n'existe pas) ; désignation pile à la
limite de capacité (acceptée) et d'une ligne de plus (refusée) ; un avoir, au plancher plus bas, en accepte davantage.
Un test d'API (`kesh-api`) : la validation d'une facture à désignation trop longue rend 400 sans numéro ni écriture.

**Mutations à jouer** (chacune doit rougir ; restaurer puis **toucher le fichier**, cf. binaire périmé) :
M1 retour de `truncate_display(.., 45)` au site 1 ; M2 `DESIGNATION_LARGEUR` à 90 ou 120 (déborde sur la quantité) ;
M3 montants posés à l'ordonnée de la **dernière** ligne ; M4 `ty -= LIGNE_PAS` une fois par ligne chiffrée et non
par ligne de texte (chevauchement) ; M5 `lignes_imprimees` d'une ligne chiffrée rendu à 1 (le contrôle ment) ;
M6 garde `ty < plancher` retirée du bloc de désignation (descend sur le QR) ; M7 coupe du mot long retirée (mot
perdu) ; M8 `max(1, n)` devenu `n` (ligne sans montants) ; M9 normalisation des espaces retirée (AC-2 rouge).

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
- dans la mise en œuvre : « Faute de place, **raccourcissez les désignations**, retirez des lignes… » ;
- un rappel ou un avoir rendu avec le code neuf coupe de même ; **une facture déjà figée garde son PDF**.

**Retrait** : le manuel FR ne contient aucune phrase annonçant la troncature à 44 caractères (greps du 2026-12-12 :
`44 caract`, `tronqu`, `points de suspension`, `réduite`, sur `docs/manual/fr/chapitres`, `user-manual.tex`,
`admin-manual.tex` et le PDF aplati) ; le seul « points de suspension » (`facturation.tex:537`) parle des caractères
refusés. **À recontrôler par grep** au développement, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
Numéros `% R…` : prendre les suivants libres **au moment du développement** (`grep -rhoE "% R[0-9]+"`), sans
supposer ceux de cette fiche. Les PDF des manuels ne se commitent pas dans `story/…` ou `fix/…` ; le `.tex` seul.

## Notes de version

- **Fixed** — Le PDF d'une facture, d'un avoir ou d'un rappel imprime la **désignation entière** d'une ligne,
  coupée sur plusieurs lignes, au lieu de la tronquer à 44 caractères suivis de « … » ; les quantités, prix, TVA et
  totaux restent alignés sur la première ligne. Les montants et les écritures ne changent pas.
  ([#1363](https://github.com/guycorbaz/kesh/issues/1363)).
- **Changed** — Une désignation trop longue pour la place restante sur la page fait **refuser la facture à la
  validation** (« trop de lignes », avec les lignes demandées et offertes), sans numéro ni écriture, au lieu d'être
  coupée en silence ; le brouillon se corrige alors (désignation plus courte, détail en lignes de commentaire). Les
  factures déjà émises gardent leur PDF.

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
- **Une facture validée non figée, ou un rappel, qui tenait avec une désignation tronquée et ne tient plus coupée** :
  le rendu la **refuse** (`TooManyLines`, 400), comme le manuel le dit déjà d'un rappel qui remplit juste la page
  (R059). Le contournement est le même (dévalider, raccourcir, revalider ; ou la défaire par un avoir et la refaire).
  **Aucun repli sur la troncature**, qui rétablirait la perte silencieuse. Voir Q1.
- **Plusieurs pages** : hors périmètre, #1374.
- **Une désignation de 45 caractères de capitales larges** (`W`) déborde encore sur la quantité si elle est d'au plus
  45 caractères et plus large que 87 mm : le chemin d'identité (AC-2) ne s'applique qu'à ce qui tient ; une telle
  désignation se coupe en largeur (donc **aussi** corrigée) ; l'identité à l'octet ne vaut que pour le texte ordinaire.
- **Le pas des lignes de suite est celui d'une rangée** (5 mm) : une suite de désignation se distingue d'une rangée
  nouvelle par l'absence de montants ; assumé, sans filet ni retrait.

## Questions au Project Lead

- **Q1 — Une facture déjà validée mais jamais téléchargée (donc non figée), ou son rappel, que la coupe fait déborder
  de la page.** Recommandé : **refus** au rendu (comme R059), sans repli ; l'alternative est de retomber sur la
  troncature pour cette seule pièce, ce qui redonne la perte silencieuse. Je recommande le refus.
- **Q2 — Borne en lignes propre à la désignation** (par ex. six lignes au plus, au lieu de la seule page). Non
  retenue : la page borne, et le refus nomme les chiffres. À confirmer.
- **Q3 — Libellé d'écriture du grand livre coupé à 26 caractères** (`kesh-report/src/pdf.rs:2655`) et noms de compte
  des rapports : même défaut dans un **autre générateur**. Ouvrir une issue (P3, rapports), non traitée ici.

## Dev Notes

- **Fichiers touchés (modules : 1, `kesh-qrbill`, plus tests d'API de `kesh-api` et le manuel)** :
  `crates/kesh-qrbill/src/pdf.rs`, `crates/kesh-qrbill/src/types.rs` (doc de `LinePdfKind::Priced`),
  `crates/kesh-qrbill/tests/rendu_avant_apres.rs` (commentaire seul), un test d'API de validation dans
  `crates/kesh-api/tests/`, `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `docs/testing.md` (phrases de
  la recette de montée). **Un seul générateur PDF** (`draw_invoice_section` sert facture, avoir et rappel) :
  **pas de découpage préventif** (≤ 5 modules, aucune recyclage de défauts).
- **État actuel de `draw_invoice_section`** (lu) : en-tête, bloc identité, métadonnées, destinataire ; tableau (garde
  haute `HeaderOverflow`), boucle des lignes (commentaire : lignes de texte avec garde ; ligne chiffrée : une ligne,
  cinq colonnes), total, récapitulatif, bloc de rappel, conditions. **À préserver** : l'ordre et les pas du reste, la
  garde de capacité avant chaque ligne (oracle du contrôle), `TooManyLines(inv.lines.len())`, le comportement du
  commentaire et du titre de section (`lignes_de_commentaire` inchangée de résultat).
- **Mesure** : `largeur_mm` mesure la chaîne telle qu'elle se dessine ; le texte coupé doit être celui que dessine
  `use_text` (même normalisation que `texte_de_commentaire`, sans `texte_imprime` ni `texte_code`).
- **Aucune requête SQL**, aucune migration, aucun `kesh-db`. Frontend : aucun changement (le refus existe déjà) ;
  à vérifier au développement : le message de `InvoiceLinesDoNotFitPdf` parle de « lignes », il reste vrai.
- **Revue** (Review Iteration Rule) : le prompt de chaque passe nomme le manuel (`docs/manual/`, PDF compris, aplati
  avant de greper) et exige la liste des axes exercés / non exercés ; ses axes incluent : la coupe en largeur
  (capitales, mots longs), le refus à la validation, l'identité de `rendu_avant_apres`, les trois documents.
- **Gate** : base remise à zéro avant le gate complet ; E2E complet au dernier commit de code ;
  `KESH_COOKIE_SECURE=false` (docs/testing.md).

## Change Log

- 2026-12-12 : fiche rédigée (`bmad-create-story`), `ready-for-dev`. Validation adversariale à lancer (Review
  Iteration Rule, première passe jamais ciblée ni Haiku).
