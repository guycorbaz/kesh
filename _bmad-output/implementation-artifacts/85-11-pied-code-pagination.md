# Story 85-11 : Le pied codé dans la pagination de `main`

Status: done

*Epic 85 « Les documents codés » (TVA-5). Story née de la reprise de `main` v0.27.0 (fusion `841825d89`, décisions du
coordinateur du 2026-12-18) : le modèle **paginé** de `main` (fix-1374, #1374 ; 106-2, #1363) l'a emporté sur le PDF
d'une page de la 85-6. La fusion a résolu `crates/kesh-qrbill/src/pdf.rs` côté `main` ; cette story y reporte ce que
l'Epic 85 imprimait et que la fusion a laissé de côté. Exigence du décideur TVA : le bloc de fin ne chevauche jamais
la section de paiement.*

## Story

En tant que **comptable d'une société assujettie qui émet des factures et des rappels avec QR-facture**,
je veux **que le PDF paginé imprime de nouveau le pied codé (net, TVA par taux avec sa base, brut, arrondi), les
mentions légales, la ligne d'autoliquidation, les numéros TVA et le pays, sur la dernière page, au-dessus de la
section de paiement et jamais sur elle**,
afin que **chaque pièce porte ses indications de l'art. 26 LTVA, quel que soit son nombre de pages, et que la
section de paiement reste lisible et détachable**.

## Contexte

### Ce que la fusion a retiré, et qui ne revient pas

- le **refus de capacité** de la 85-6 (pied, mentions, conditions comptés dans une page unique) : la phrase du refus
  est celle de `main` — une ligne plus haute qu'une page (`pdf.rs:1286`, `controler_les_lignes`) ;
- la **réserve de l'autoliquidation** de 85-6b1 dans ce contrôle (`le_controle_reserve_l_autoliquidation_sur_demande`,
  `le_controle_de_capacite_reserve_l_autoliquidation`, supprimés) ;
- le **repli du bloc du rappel** de 85-8a2 (C-6-22, AC-1 à AC-4, AC-9-bis) : **AC-9-bis est sans objet** (registre,
  C-REPRISE-2 ; fiche 85-8a2 annotée) ;
- le **format compact** du pied (C-6-4, AC-5 de 85-6) : il n'existait que pour loger sur une page une pièce non codée
  que le format complet ne logeait pas. La pagination loge toute pièce (C-11-4).

### Ce que la fusion a laissé de côté, et que cette story porte

- le pied **complet** (`lignes_du_pied`, `09946573c:crates/kesh-qrbill/src/pdf.rs:1387-1450`) ; aujourd'hui
  `recap_lines` imprime l'ancien récapitulatif lu sur le pied (`pdf.rs:3052-3092` : « Sous-total », « TVA 8.1% »,
  arrondi) ;
- le libellé du total selon les taux (`cle_du_total`, C-6-23 ; `09946573c:…/pdf.rs:1131-1137`) ; aujourd'hui toujours
  `invoice-pdf-total-ttc` (`pdf.rs:1078`) ;
- les **mentions** (`lignes_de_mentions`, `09946573c:…/pdf.rs:1452-1462`), dont l'**autoliquidation**
  (`MentionTva::Autoliquidation`, `kesh-core/src/accounting/mentions_tva.rs:42`) ; les données arrivent toujours
  (`InvoicePdfData::mentions`, `types.rs:160`, rempli par `invoice_pdf_service.rs:149`), rien ne les dessine ;
- les **lignes de note** (`lignes_de_note`, C-6-14, vides tant qu'aucune story n'y écrit ; la note de conversion d'affichage de
  88-3b, C-6-14 de la 85-6 ; le fichier d'epic écrit « story 8.3 de l'Epic 88 », sans la nommer 88-3b — à reprendre ailleurs, rapport P3 — y entrera) ;
- les **conditions de paiement** à gauche du total, coupées sans rien tronquer (85-6, revue P1, M-1 ;
  `09946573c:…/pdf.rs:984-1000`) ; aujourd'hui une ligne non coupée sous le total (`pdf.rs:1111-1121`) ;
- l'**en-tête** : le N° TVA de la société à la place de la ligne IDE, ou à droite sans IDE (C-6-6, C-6-8 ;
  `09946573c:…/pdf.rs:646-654`), le N° TVA du client et le pays hors Suisse dans le bloc de droite (AC-10 ;
  `09946573c:…/pdf.rs:525-560`) ; les champs existent (`types.rs:161-171`), rien ne les dessine ;
- l'**écriture des taux** par `format_vat_rate` (C-6-12, 85-9, C-9-ORCH-1 : espace 0x20 avant « % ») : aujourd'hui
  `format!("{}%", format_ch(line.vat_rate, 2))` en colonne (`pdf.rs:1018`) et `format!("{} {}%", …, format_ch(v.taux,
  1))` au récapitulatif (`pdf.rs:3082`) ;
- le seul test marqué 85-11 : `neuf_pieces_chiffrees_se_rendent_comme_a_la_85_6`
  (`tests/rendu_avant_apres.rs:483`, `#[ignore = "85-11 : …"]`), et trois commentaires annonçant la story :
  `pdf.rs:3056-3058`, `tests/rendu_avant_apres.rs:456` (doc-comment de `neuf_pieces_chiffrees_se_rendent_comme_en_0_19_0`)
  et `kesh-core/src/accounting/vat_lines_documents.rs:241` (« le PDF des factures la reprendra avec la story 85-11 »).
  `git grep -n '85-11' crates/ frontend/` ne rend rien d'autre (relu en validation P2) ; aucun `test.skip` au frontend ;
- les **tests de référence exacte** que le pied complet fait rougir, et dont la fusion n'a rien dit :
  `neuf_pieces_chiffrees_se_rendent_comme_en_0_19_0` (`tests/rendu_avant_apres.rs:459`, égalité à `avant-0.20.0/`
  hors S7), `sans_tva_le_texte_ne_change_qu_aux_taux` (l. 539 : le total d'une pièce sans taux positif devient
  *Total*, C-6-23) et les comparaisons de `tests/rendu_une_page.rs` à `une-page-avant-1374/` (sort : T5, C-11-11) ;
- les **27 tests de `pdf.rs`** supprimés par la fusion (liste par `comm` des noms de tests entre `09946573c` et la
  tête ; tableau de la tâche T1) ;
- au frontend, `CONTACT_CONFLICT_FIELDS` (99-1, #1370) ignore le numéro TVA de 85-4b
  (`frontend/src/lib/features/contacts/contact-conflict.ts:34-53`).

### Comment `main` pagine et place la QR-facture (lu au code, tête `d1d5a0cfe`)

- **Découpage** : `dessiner_pages` (`pdf.rs:527-637`) suit le plan de `plan_des_pages` (`pdf.rs:1239-1245`) →
  `paginer` (`pdf.rs:1406-1497`). Les lignes sont des blocs insécables de `lignes_imprimees` rangées (`pdf.rs:1252`) ;
  elles se posent au plancher intermédiaire `CONTENT_FLOOR_NO_QR + RESERVE_DU_REPORT` = 27 mm ; un bloc qui ne tient
  pas passe entier à une page de suite, qui reçoit « Report » (en-tête court, `TABLEAU_Y_SUITE`), la page quittée « À
  reporter ».
- **La QR-facture est une réserve en bas de la dernière page** : la section de paiement occupe la bande de 0 à
  `SEP_Y` = `PAYMENT_H` = 105 mm (`pdf.rs:40-42`) ; elle est dessinée par la fermeture `section`
  (`pdf.rs:217-222` : `draw_separator` puis `dessiner_section_de_paiement`), sur la page dont le plan porte
  `section = true`, après le bloc de fin (`pdf.rs:629-633`). Le plan choisit (`pdf.rs:1457-1478`) :
  - **(A)** la dernière rangée `y ≥ SEP_Y + fin_tassee` : bloc de fin et section sur la dernière page des lignes ;
  - **(B)** sinon `y ≥ CONTENT_FLOOR_NO_QR + fin_reservee` : bloc de fin sur cette page, **section seule sur une page
    de plus** (`page_neuve(section, None, true)`, `pdf.rs:1470`) ;
  - **(C)** sinon : bloc de fin **et** section sur une page de plus, le bloc à 249 mm (`ordonnee_rangee_report`).
  La section n'est donc jamais « ailleurs » qu'en bas de la dernière page ; elle peut occuper seule cette page (B).
- **Total et conditions aujourd'hui** : `dessiner_bloc_de_fin` (`pdf.rs:1042-1122`) : filet, récapitulatif, total
  en gras, bloc du rappel, conditions à `ty − 8` ; en (A), les conditions sont **tassées** à `ty.max(plancher + 5.0)`
  (`pdf.rs:1115`), « chevauchement préexistant compris » (doc-comment `pdf.rs:1038-1040`) — elles peuvent recouvrir le
  total, jamais la section (110 mm > 105 mm). La hauteur du bloc a **une seule source**,
  `hauteurs_du_bloc_de_fin` (`pdf.rs:1203-1218`), dont le doc-comment annonce déjà que la 85-6 « n'aura que cette
  fonction à changer » (`pdf.rs:1200-1202`).
- **Garde du bloc en (C)** : `depart + LIGNE_PAS < page.plancher` rend `PdfGeneration` (`pdf.rs:618-626`) — un bloc de
  fin dont la hauteur réservée dépasse **149 mm** serait une panne interne : la garde compare `depart + LIGNE_PAS` (249 + 5 = 254) à `plancher` = `SEP_Y + fin_reservee`, d'où `fin_reservee ≤ 254 − 105 = 149`.
- **S7 de 106-2** (`tests/rendu_avant_apres.rs:712-790`, `s7_la_designation_longue_se_coupe_en_deux_rangees`) :
  la désignation de 64 caractères (≈ 90,7 mm) se coupe en deux rangées ; tout le reste égale la référence de la
  0.19.0, décalé de 5 mm sous la désignation et au-dessus de 105 mm ; une seule page, mêmes polices, ressources et
  `MediaBox`. C'est la règle de forme qui **fait foi** (C-11-8).

## Critères d'acceptation

### Le bloc de fin dans la pagination

1. **AC-1 — Sur la dernière page.** Le pied (format complet, AC-4), le total, les conditions de paiement, les
   mentions (autoliquidation comprise), les lignes de note et le bloc du rappel forment **le bloc de fin**, insécable,
   sur la dernière page qui porte des lignes ou sur une page de plus. Aucune partie ne passe sur une autre page que
   les autres.
2. **AC-2 — Jamais sur la section de paiement** (exigence du décideur TVA). Sur une facture, un spécimen ou un rappel
   qui porte une QR-facture, **aucun rectangle de texte ou de filet du bloc de fin ne recoupe le rectangle de la
   section de paiement** (de x = 0 à 210 mm, de y = 0 à `SEP_Y` = 105 mm, séparateur compris) de la même page. Le
   bloc se place **au-dessus** d'elle, dans la place que le plan de `main` laisse ; s'il ne tient pas, il passe sur
   une page de plus (cas (B) ou (C) de `paginer`, ou (C′), AC-3).
3. **AC-3 — La section de paiement reste où `main` la met.** Elle se dessine en bas de la dernière page, par la même
   fermeture et aux mêmes coordonnées (`pdf.rs:217-222`, `dessiner_section_de_paiement`) ; cette story ne change ni
   `SEP_Y`, ni la section, ni le séparateur. Seule la **hauteur** du bloc de fin, entrée de `paginer`, change. Cas
   neuf (C′), C-11-5 : un bloc de fin dont la hauteur réservée dépasse **149 mm** (`fin_reservee > depart_fin_page_neuve + LIGNE_PAS − SEP_Y`, la garde de `pdf.rs:620`) se pose sur une page
   neuve **sans** section (plancher `CONTENT_FLOOR_NO_QR`), et la section occupe seule une page de plus, la dernière.
4. **AC-4 — Le pied complet pour toute pièce** : *Net*, une ligne *TVA ‹taux› sur ‹devise› ‹base›* par taux positif
   (libellé borné à `PIED_LIBELLE_MAX_CHARS`, base jamais tronquée jusqu'à dix millions), *Brut*, *Arrondi* s'il est
   non nul au centime, puis le total en gras, intitulé *Total* sans taux positif, *Total TTC* sinon (C-6-23).
   Libellés du pied, filet et total à `COL_QTY` (110 mm) quand le pied est imprimé, à `COL_UNIT` (130 mm) sinon
   (C-6-9). Montants lus sur `inv.pied`, aucun recalcul. Le format compact disparaît (C-11-4).
5. **AC-5 — Les mentions** sous le total, sur toute la largeur, à 7,5 pt, pas de 3,5 mm, coupées sans rien tronquer
   (`couper_ligne_a`, `COMMENTAIRE_LARGEUR`), dans l'ordre de `MentionTva::ALL`, dans la langue de `i18n`.
   L'autoliquidation s'imprime si et seulement si `inv.mentions` la porte (85-6b1, case seule).
6. **AC-6 — Les conditions** à gauche du total, sur sa ligne, coupées à `largeur_des_conditions(x_du_pied)` à 9 pt
   sans rien tronquer ; seules leurs lignes au-delà de la première coûtent de la hauteur (4,5 mm chacune). Aucune
   ordonnée n'est plus « tassée » (`ty.max(plancher + 5.0)` retiré, C-11-3).
7. **AC-7 — Les lignes de note** sous la dernière rangée, avant le filet du total, à la taille d'un commentaire, pas de
   4,5 mm ; comptées dans la hauteur ; vides en production (C-6-14 inchangé).
8. **AC-8 — Une seule source de hauteur.** `hauteurs_du_bloc_de_fin` compte, depuis les **mêmes listes** que le
   dessin (`lignes_du_pied`, `lignes_de_mentions`, `lignes_de_note`, `lignes_des_conditions`, `reminder_lines`), la
   hauteur exacte du bloc ; le test `la_hauteur_du_bloc_de_fin_est_celle_que_le_dessin_occupe` (`pdf.rs:7322`) est
   étendu aux mentions, aux notes, aux conditions sur plusieurs lignes et au cas (C′), et reste vert.
   **Dans la langue de la pièce** (C-11-12) : les lignes des mentions et des conditions se coupent selon la longueur
   des textes **traduits** ; `hauteurs_du_bloc_de_fin` et `plan_des_pages` reçoivent donc le `QrBillI18n` du rendu
   (aujourd'hui `QrBillI18n::default()`, `pdf.rs:1205`, « seul le NOMBRE de lignes compte » : faux dès que la coupe
   dépend du texte — ce commentaire se retire). **Les notes sont une entrée** (C-11-13) : `lignes_de_note` reste vide
   en production, et les listes de notes passent en paramètre, calculées **une fois** au point d'entrée du rendu
   (`lignes_de_note(&inv.lines, i18n)`, comme `rendre_qr_facture(…, notes)` à la 85-6), puis données au plan et au
   dessin ; les tests injectent une note par ce paramètre (forme de
   `09946573c:…/pdf.rs`, `une_ligne_de_note_est_reservee_par_le_controle_et_le_dessin`).

### L'en-tête et les taux

9. **AC-9 — Numéros TVA et pays** (85-6, AC-10, AC-11, C-6-6, C-6-8) rétablis sur la **page 1** : à une date
   assujettie, la ligne IDE devient *N° TVA* (même nombre de lignes, même garde `HeaderOverflow`) ; sans IDE, le
   numéro va dans le bloc de droite ; *N° TVA client* et *Pays* (hors `TERRITOIRE_SUISSE`) dans le bloc de droite,
   par `build_meta_lines` (`pdf.rs:403`), avec `push_entier` (identifiant jamais tronqué ; la coupe au « : » de 108-6
   viendra à la reprise d'après la 0.27.1, REPRISE.md). L'en-tête court des pages 2 à N ne change pas (Q-11-1).
10. **AC-10 — Les taux** de la colonne *TVA* des lignes et du pied s'écrivent par `format_vat_rate(…,
    i18n.langue_taux)` : « 8,1 % » en fr-CH, « 8.1 % » ailleurs, l'espace étant l'**octet 0x20** dans le flux du PDF
    (C-9-ORCH-1) ; aucun U+00A0 ni caractère hors WinAnsi.

### Non-régression et références

11. **AC-11 — Aucun refus neuf.** Le seul refus du rendu et de la validation reste celui de `main` : une ligne plus
    haute qu'une page (`LigneHorsPage`, `INVOICE_LINES_DO_NOT_FIT_PDF`, `INVOICE_TOO_MANY_LINES_FOR_PDF`), phrase de
    `main`. Ni le pied, ni les mentions, ni les conditions, ni le rappel ne font refuser une pièce **à la validation**. Le refus de
    capacité de 85-6 et le repli de 85-8a2 ne reviennent pas. **Exception assumée (C-11-5, Q-11-4 tranchée par le coordinateur, registre C-REPRISE-4)** : un bloc de fin plus haut que la borne de 239 mm (plus d'une trentaine de taux positifs, cas irréaliste : trois taux en vigueur et quelques anciens ; chiffre recalculé à la borne, Dev Notes) rend à l'*impression* la panne interne nommée de `main` (`PdfGeneration`), non un refus de validation ; angle mort assumé, testé des deux côtés de la borne.
12. **AC-12 — Aucun montant ne change** : `aucun_montant_ne_change` (`tests/rendu_avant_apres.rs`) reste vert sur les
    neuf scénarios ; la section de paiement (montant de la QR comprise) est identique à la référence de la 0.19.0.
13. **AC-13 — Références recapturées, écart justifié ligne à ligne** (C-11-8). Un nouveau jeu `apres-85-11/`
    (S1-S9) et un jeu `une-page-apres-85-11/` (P01-P10) sont capturés **une fois**, au commit de code qui rend AC-1 à
    AC-10 verts. Leur écart aux jeux d'avant (`apres-85-6/`, `une-page-avant-1374/`, `avant-0.20.0/`) est classé par
    un test : chaque texte qui diffère relève d'une catégorie de la liste fermée de C-11-8 ; un texte non classé fait
    rougir. **S7 fait foi** : son test garde la règle de 106-2 (désignation en deux rangées, + 5 mm) **par le même classement**, contre `apres-85-6/S7` (et non contre une égalité exacte, que le pied complet rend impossible : le test actuel, `rendu_avant_apres.rs:720-790`, exige `pages == 1`, des textes égaux à la référence de la 0.19.0 et un décalage de 5 mm pour tout ce qui est entre 105 mm et la désignation) : la désignation en deux rangées (9), les écarts des catégories 1 à 8 selon le calcul ci-dessus, le total des décalages sous la désignation = 5 mm + les hauteurs ajoutées. Si S7 passe sur deux pages (catégorie 8), le test le dit et le motive ; il n'impose plus `pages == 1`. `neuf_pieces_chiffrees_se_rendent_comme_apres_85_11` ne compare que `apres-85-11/` (S7 comprise, capturée avec ses deux rangées).
14. **AC-14 — Tests 85-11** : `neuf_pieces_chiffrees_se_rendent_comme_a_la_85_6` est **réécrit et renommé**
    `neuf_pieces_chiffrees_se_rendent_comme_apres_85_11` (comparaison à `apres-85-11/`, sans `#[ignore]`) ; les tests
    de référence exacte d'avant ont le sort de C-11-11 ; plus aucun `#[ignore = "85-11 …"]` ni `test.skip` ne reste
    (`git grep -n '85-11' crates/ frontend/` ne rend que des commentaires de provenance). Les 27 tests de `pdf.rs`
    supprimés par la fusion sont rétablis, réécrits ou retirés selon le tableau de T1, chaque retrait motivé.

### Contact

15. **AC-15 — `CONTACT_CONFLICT_FIELDS` reçoit `vatNumber`** (85-4b, #1370 / 99-1) : après un 409 de version, un
    numéro TVA changé ailleurs est **signalé** dans le panneau de conflit et **n'est pas écrasé** par la saisie ;
    comparé normalisé comme le serveur le range (`normaliser_numero_tva_contact`, `vat_settings.rs:955` : vide ⇔ `null`, espaces, points et tirets retirés, majuscules ; pour un numéro `CHE…`, suffixe `TVA`/`MWST`/`IVA`/`VAT` retiré, sans contrôle de la clé). **Aucune normalisation de ce genre n'existe au frontend** (`formatVatNumber`, `contact-helpers.ts:35`, ne fait qu'afficher ; `normalizeIde`, `company-conflict.ts:80`, laisse un numéro étranger tel quel, alors que le serveur le met en majuscules et lui retire espaces, points et tirets) : T7 en écrit **une**, `normalizeVatNumber` dans `contact-conflict.ts`, réemployant `normalizeCompanyValue` et sans recopier la règle du serveur au-delà de ce nettoyage (C-11-10). Les sites de
    `contacts/+page.svelte` suivent : le `case 'vatNumber'` de `adoptStoredField` (fonction l. 770, `case 'ideNumber'` l. 811, garde d'exhaustivité `never` l. 830) pose `formVatNumber = formatVatNumber(src.vatNumber, i18nLocale())` ; `conflictDisplayValues` (l. 837) affiche `formatVatNumber` (mise en forme suisse pour un numéro `CHE…`, tel quel sinon) ; `formSource()` porte la saisie `formVatNumber` ; `contactEditSourceOf` lit `c.vatNumber ?? ''` ; et `{@render conflictLine('vatNumber')}` est ajouté sous le champ (l. 1419 ; sans lui la notice du conflit ne s'afficherait pas).

### Documentation

16. **AC-16 — Manuel FR** (`facturation.tex`) : § *Le pied et les mentions de TVA du PDF* (l. 707) et § *Une facture
    sur plusieurs pages* (l. 320) disent : bloc de fin sur la dernière page, au-dessus de la section de paiement,
    jamais sur elle ; une page de plus s'il ne tient pas ; plus de format compact ; les nombres de R1213 (l. 339)
    recalculés depuis le code (lignes imprimées d'une page unique selon le pied) ; `carnet-d-adresses.tex` § *Si le
    contact a changé entre-temps* (l. 76) nomme le numéro TVA. `docs/api-external.md` : le paragraphe de la l. 1162 et
    la ligne `INVOICE_TOO_MANY_LINES_FOR_PDF` (l. 3965) restent justes (aucun refus neuf) ; une phrase dit où le PDF
    imprime le pied, les mentions et la section. Aucun PDF de manuel commité.
17. **AC-17 — Captures** (thème clair) : PDF d'une facture avec QR-facture et pied long (cas (A) ou (B) et cas (C)) ;
    PDF d'un rappel avec QR-facture ; panneau de conflit d'un contact montrant le numéro TVA. Sous
    `kesh-gate-logs/epic-tva/epic-85/e85-11/captures/`, jointes au Dev Agent Record et au prompt de la revue.

## Tâches

- [x] **T0 — Étape 0** : relire au code les lignes citées (pagination, section, bloc de fin, S7) et noter au Change Log
  tout écart ; lister les 27 tests supprimés (`LC_ALL=C comm -23` des noms entre `09946573c` et la tête) et vérifier
  le tableau de T1 ; relire `fixtures.rs` (`pied_du_recapitulatif`) et `examples/capture_qr_facture.rs`.
- [x] **T1 — Tests d'abord** (section *Tests prescrits*), rouges, commit séparé. Sort des 27 tests :

  | Test supprimé | Sort |
  |---|---|
  | `le_pied_complet_imprime_net_base_par_taux_et_brut`, `le_pied_imprime_la_tva_du_pied_sans_la_recalculer`, `la_base_du_pied_n_est_jamais_tronquee`, `le_libelle_du_total_suit_les_taux_du_pied`, `la_mention_s_imprime_sans_ligne_de_tva_au_pied`, `les_mentions_s_impriment_sous_le_total_dans_la_langue`, `les_textes_des_mentions_sont_des_cles_en_winansi`, `une_mention_coupee_compte_ses_deux_lignes`, `le_numero_tva_de_la_societe_prend_la_place_de_l_ide_ou_va_a_droite`, `numero_tva_du_client_et_pays_dans_le_bloc_de_droite`, `l_ecriture_des_taux_ne_porte_ni_insecable_ni_hors_winansi`, `l_espace_avant_le_signe_est_l_octet_0x20_dans_les_quatre_langues`, `le_rappel_reprend_le_pied_et_les_mentions`, `a_la_place_exacte_aucun_texte_ne_se_superpose` | **rétablis**, réécrits sur la pagination (la « place exacte » devient la frontière (A)/(B) de `paginer`) |
  | `une_ligne_de_note_est_reservee_par_le_controle_et_le_dessin` | **réécrit** : la note est comptée par `hauteurs_du_bloc_de_fin` et dessinée (plus de contrôle de capacité) |
  | `les_taux_s_ecrivent_par_locale_au_pied_au_compact_et_en_colonne` | **réécrit** sans le compact |
  | `un_rappel_garde_ce_qui_ne_disparait_jamais` | **réécrit** : sans étapes de repli ; le rappel garde tout (montant dû, échéance, frais, section) |
  | `un_rendu_ne_refuse_jamais_une_piece_validee_pour_ses_conditions`, `un_rappel_se_rend_des_que_sa_facture_se_rend` | **réécrits** : conditions de 255 caractères et rappel complet sur une pièce pleine → PDF rendu, plusieurs pages |
  | `la_table_des_places_du_manuel` | **réécrit** (non retiré : il épingle les nombres de R1213 du manuel, AC-16) : même table (taux, arrondi, mentions), mais la « place » est lue sur `plan_des_pages` en **deux nombres**, ceux que la phrase R1213 du manuel recopie : le nombre maximal de lignes imprimées que loge **une seule page avec section** (cas (A) ; « huit … six » aujourd'hui) et celui que loge la page des lignes quand la section passe seule sur une feuille de plus (cas (B) ; « 26 » aujourd'hui) |
  | `une_piece_ancienne_a_la_limite_se_rend_en_compact` | **retiré** : le format compact n'existe plus (C-11-4) ; une pièce ancienne au pied complet est couverte par le test de Q-11-2 (mêmes montants) |
  | `le_repli_s_arrete_a_la_premiere_etape_qui_suffit`, `la_ligne_condensee_garde_le_reste_a_payer_dans_les_quatre_langues`, `la_reduction_des_conditions_part_du_texte_source` | **retirés** : trois étapes du repli de 85-8a2, supprimé (C-REPRISE-2) ; le reste à payer au rappel reste vu par `un_rappel_qr_au_pied_long_garde_la_section_entiere` (quatre langues) |
  | `rappel_complet_sur_une_facture_pleine_a_la_ligne_pres` | **retiré** : l'« à la ligne près » était la frontière du refus de capacité, supprimé ; la frontière devient celle de `paginer`, testée par `le_bloc_de_fin_ne_recoupe_jamais_la_section_de_paiement` et la frontière (C)/(C′) |
  | `le_rappel_d_une_piece_d_avant_l_epic_se_rend` | **retiré** : il gardait l'AC-9-bis, sans objet (C-REPRISE-2) ; `un_rappel_se_rend_des_que_sa_facture_se_rend` couvre le rendu |
  | `many_lines_plus_vat_recap_errors_instead_of_overprinting_qr` | **retiré** : il attendait le refus de capacité ; le non-recouvrement est prouvé par AC-2 |
- [x] **T2 — `kesh-qrbill/src/pdf.rs`, bloc de fin** : `lignes_du_pied` (format complet seul), `cle_du_total`,
  `x_du_pied`, `largeur_des_conditions`, `lignes_des_conditions`, `texte_des_conditions`, `lignes_de_mentions`,
  `lignes_de_note`, `PIED_LIBELLE_MAX_CHARS` (absente de la tête) repris de `09946573c` sans le compact ni le repli
  (`FormatDuPied` disparaît, `x_du_pied` ne prend plus que `pied_imprime`) ; les notes en paramètre du rendu (C-11-13) ; `recap_lines` remplacée par `lignes_du_pied` (une seule écriture du pied ;
  greper `recap_lines` sur tout le dépôt) ; `dessiner_bloc_de_fin` dans l'ordre : notes, filet, pied, total,
  conditions à gauche, mentions, bloc du rappel ; paramètre `plancher_des_conditions` et `Fin::Tasse` réduits (C-11-3) ; `RESERVE_DES_CONDITIONS` (`pdf.rs:1156`, la ligne de conditions sous le rappel) devient sans emploi et se retire, ses doc-comments avec (greper le jeton).
- [x] **T3 — Hauteur et plan** (les assertions chiffrées de `la_hauteur_du_bloc_de_fin_est_celle_que_le_dessin_occupe`, `pdf.rs:7275-7310`, dont `(15.0, 23.0)` avec conditions, changent avec C-11-3 : les recalculer, chaque valeur motivée ; `recap_lines_show_the_rounding_line`, `pdf.rs:4155`, et les deux appels des l. 7284 et 7294 passent à `lignes_du_pied`) : `hauteurs_du_bloc_de_fin(inv, i18n, notes)` compte tout (AC-8, C-11-12, C-11-13) avec `tassee == reservee`, et
  `plan_des_pages` reçoit la même langue et les mêmes notes ;
  `paginer` reçoit le cas (C′) (C-11-5) et ses tests de frontière (`pdf.rs:1581-1700`) en gagnent un ; la garde
  `pdf.rs:618-626` reste, plus un filet pour un bloc plus haut qu'une page sans section (C-11-5).
- [x] **T4 — En-tête et taux** (AC-9, AC-10) : `ligne_d_identite` et les trois lignes de `build_meta_lines`
  rétablies ; `format_vat_rate` en colonne et au pied ; doc-comments `pdf.rs:1200-1202`, `3056-3058`,
  `tests/rendu_avant_apres.rs:456` et `kesh-core/src/accounting/vat_lines_documents.rs:241` mis à jour (le dernier
  au passé : le PDF reprend désormais la fonction).
- [x] **T5 — Références** (AC-13) : capture `apres-85-11/` et `une-page-apres-85-11/` par **deux tests `#[ignore]` neufs**
  (`capturer_references_apres_85_11`, `capturer_references_une_page_apres_85_11` ; `KESH_REFERENCES=ecrire`), et non par
  les existants (C-11-14) ; `sources.sha256` régénéré ; test de classement des écarts ; S7 réécrit
  sur `apres-85-6/S7` ; sort des tests de référence exacte selon C-11-11 (`neuf_pieces_chiffrees_se_rendent_comme_en_0_19_0`,
  `sans_tva_le_texte_ne_change_qu_aux_taux`, comparaisons de `rendu_une_page.rs`) ; `rendu_une_page.rs`, `rendu_plusieurs_pages.rs`, `golden_test.rs`, `specimen.rs` rejoués,
  chaque assertion modifiée motivée au Change Log. **Relevé en validation P3** : dans `rendu_plusieurs_pages.rs`,
  les libellés « Subtotal » et « Total (incl. VAT) » (l. 393, 439-443, 608-612, 648) et surtout `rangees_de_designation`
  (l. 719-735), qui cherche le total **à `COL_UNIT`** : il passe à `COL_QTY` quand le pied est imprimé (C-6-9), et
  `designation_*` (l. 749-964) en dépendent ; les libellés admis de `fixtures.rs:89-99` (`sous_total: ["Subtotal", "Net"]`,
  `total: ["Total (incl. VAT)", "Total"]`) couvrent déjà les deux formes. `pied_du_recapitulatif` (`fixtures.rs:33`) pose la base de chaque taux à zéro :
  le pied complet l'imprime (« TVA 8,1 % sur CHF 0.00 »), et `une-page-apres-85-11/` figerait cette base ; le fixture
  prend la base de chaque taux (`tva ÷ taux` au centime, ou paramètre) quand une référence neuve l'exige — choix écrit
  au Change Log, sans changer les références d'avant.
- [x] **T6 — `kesh-api`** : rejouer `pdf_pied_mentions_e2e`, `invoice_pdf_e2e`, `invoice_validation_pdf_e2e`,
  `invoice_frozen_pdf_e2e`, `invoice_send_email_e2e`, `pdf_avant_apres_e2e` ; ajouter un test HTTP (AC-2) : facture
  validée avec deux taux, autoliquidation cochée et client UE, PDF lu, aucun texte du bloc de fin sous 105 mm sur la
  page de la section. Aucune route, aucun contrat changé.
- [x] **T7 — Frontend** (AC-15) : `contact-conflict.ts` (`vatNumber` dans `CONTACT_CONFLICT_FIELDS` après `ideNumber`, dans
  `ContactEditSource`, `contactEditSourceOf` et `contactConflictValues`, **nouveau** `normalizeVatNumber` dans `CONTACT_CONFLICT_NORMALIZERS`), `+page.svelte` (`case`, `conflictDisplayValues`, `formSource()`, `conflictLine('vatNumber')`), `contact-conflict.test.ts` (qui épingle la liste des champs, l. 48).
  Les gardes i18n (`sitesTotal`, libellés en dur) se relèvent par elles-mêmes, recomptées.
- [x] **T8 — Captures** (AC-17), par `examples/capture_qr_facture.rs` (pièces neuves : pied long avec QR, rappel avec
  QR) et Playwright pour le panneau de contact.
- [x] **T9 — Documentation** (AC-16) ; i18n : greper les clés du compact et du repli (`invoice-pdf-subtotal` reste
  si `main` l'emploie ailleurs ; clés de la ligne condensée de 85-8a2) ; une clé orpheline se retire des quatre
  locales.
- [x] **T10 — Gates** (consignes de l'epic) : fmt, clippy, nextest `-p kesh-qrbill` puis complet, `front.sh`, E2E
  partiel (contacts, validation et PDF de facture), sous `place.sh`. Gate complet et E2E complet au dernier commit de
  code.

## Tests prescrits (écrits avant le code ; chacun rouge sans lui)

`kesh-qrbill` (`pdf.rs`, module de test, ou `tests/rendu_plusieurs_pages.rs`) :

- `le_bloc_de_fin_ne_recoupe_jamais_la_section_de_paiement` (AC-2) : matrice {1, 2, 3, 20 taux positifs} ×
  {autoliquidation et deux autres mentions, aucune} × {conditions de 0, 1, 4 lignes, **mesurées** par `lignes_des_conditions` dans la langue du cas : le texte s'ajuste jusqu'au nombre voulu} × {sans rappel, rappel complet} × {facture, spécimen} ×
  {note injectée (C-11-13), aucune} × {fr-CH, de-CH, it-CH, en-CH} (la coupe des conditions suit la langue, C-11-12 ;
  l'axe ne s'applique qu'aux cas à conditions non vides, la hauteur sans conditions ne dépendant pas de la langue,
  voir le test des mentions plus bas) × nombre de lignes chiffrées de 0 à 75 (toutes les frontières (A)/(B)/(C)/(C′)). Le point à **vingt taux**
  est le seul qui atteigne (C′) : avec trois taux au plus, le bloc le plus haut de la matrice reste sous 100 mm, loin
  des 149 mm (relu en validation P2 : `RESERVE_DU_TOTAL` 15 + pied (3 + 3) × 4,5 + 1 + trois mentions d'une ligne
  3 × 3,5 + trois lignes de conditions de plus 3 × 4,5 + rappel de quatre lignes 4 × 4,5 + une note 4,5 = 89,5 mm) ; pour chaque PDF, sur la page qui
  porte la section (repérée par le texte de la section, non par le plan), **les textes du bloc de fin se définissent par soustraction** : le PDF de référence d'une facture d'une ligne au même montant de QR donne le multiset des textes (x, y, texte) de la section ; ce multiset est retiré de la page, et tout ce qui reste (hors texte du filigrane d'un spécimen, repéré par sa clé) est du contenu au-dessus de la section. La boîte de chacun de ces textes
  (`TexteMesure::boite`, `pdf.rs:5092-5101`, lue par `textes_mesures` découpé par page, `pdf.rs:5104` : de `y − 0,228 em` à `y + 0,962 em`,
  largeur de `largeur_mm` + 0,5 mm ; C-11-6) et de chaque filet du bloc (chemin de `chemins_du_pdf` découpé par page, `pdf.rs:4962`, absent
  de la section de référence, séparateur exclu) est entièrement au-dessus de `SEP_Y` (le filigrane du spécimen, texte tourné repéré par sa clé, est hors bloc ; le spécimen n'ajoute que ce filigrane au même plan : il se rend aux seules pièces des frontières) ; le multiset de la section est retrouvé **entier et inchangé** ; et le bloc de fin est sur une seule page. **Coût borné** : la matrice se classe par `plan_des_pages` (pur, instantané) ; seules sont rendues les pièces dont le nombre de lignes est 0, 75 et les deux côtés de chaque frontière du plan (A)/(B)/(C)/(C′), soit quelques centaines de PDF au plus, non les 5 000 du produit complet. Au moins 20 pièces en
  (A), 20 en (B), 20 en (C), une en (C′) (compteurs assertés).
- `une_facture_qr_au_pied_long_garde_la_section_entiere` : la pièce de capture (trois taux, arrondi, autoliquidation,
  deux mentions, conditions de trois lignes, une note) ; aucun rectangle du bloc ne recoupe celui de la section ; la
  section est identique, texte et ordonnées, à celle d'une facture d'une ligne au même montant de QR.
- `un_rappel_qr_au_pied_long_garde_la_section_entiere` : même chose pour un rappel (bloc complet : réglé, reste, frais),
  dans les quatre langues.
- `les_mentions_tiennent_sur_une_ligne_dans_les_quatre_langues` (C-11-12, validation P3) : chacune des cinq mentions
  (`MentionTva::ALL`) rend **une** ligne de `lignes_de_mentions` dans fr-CH, de-CH, it-CH et en-CH (au plus 67
  caractères aux `messages.ftl` d'aujourd'hui, à 7,5 pt sur 170 mm). C'est ce qui permet à la matrice de ne faire varier la langue
  que sur les conditions ; si un catalogue ajoute une mention qui se coupe, ce test rougit et la matrice compte alors ses
  lignes par langue. Et `la_hauteur_du_bloc_de_fin_est_celle_que_le_dessin_occupe` (AC-8) tourne dans les quatre langues.
- `le_cas_c_prime_pose_la_section_seule_sur_une_derniere_page` (AC-3) : bloc de fin de hauteur réservée entre 149 et
  239 mm, **assertée en tête du test** par `hauteurs_du_bloc_de_fin` (vingt taux positifs, les cinq mentions —
  chacune tient sur une ligne en fr-CH, d'où 17,5 mm et non le double —, rappel complet, conditions de
  255 caractères : ≈ 155 mm et plus ; neuf taux n'y suffisaient pas, ≈ 128 mm) : le bloc sur une page sans section, la
  section seule sur la dernière page, « Page n / N » juste.
- `paginer` : un test de frontière (C)/(C′) au mm, dans le style de `frontiere_b_c` (`pdf.rs:1616`) : `fin_reservee` = 149,0 reste en (C), 149,5 passe en (C′) ; et, sans section, 239,0 passe, 239,5 rend la panne nommée (les valeurs exactes se recalculent par la suite `f32` de la garde).
- `un_bloc_de_fin_au_dela_de_la_borne_rend_une_panne_nommee` : au-delà de 239 mm réservés, `PdfGeneration` au message de la garde, ni panique ni PDF tronqué ; un bloc juste en deçà se rend (C-11-5, Q-11-4).
- les tests rétablis ou réécrits du tableau de T1 ; `la_hauteur_du_bloc_de_fin_est_celle_que_le_dessin_occupe`
  étendu (AC-8).
- `tests/rendu_avant_apres.rs` : `neuf_pieces_chiffrees_se_rendent_comme_apres_85_11` (remplace le test ignoré),
  `les_ecarts_aux_references_sont_ceux_de_l_epic_85` (AC-13), `s7_la_designation_longue_se_coupe_en_deux_rangees`
  sur `apres-85-6/S7`, `aucun_montant_ne_change` inchangé.

`kesh-api` : le test HTTP de T6.

Frontend (`contact-conflict.test.ts`), par `companyEditConflict(base, relu, saisie, …)` dont la sémantique est lue
au code (`company-conflict.ts:102-135` : `merged` = changé ailleurs seulement, la saisie adopte le relu et la notice le
signale ; `changed` = changé des deux côtés autrement) : la liste des champs contient `vatNumber` à sa place
d'affichage (après `ideNumber`) ; base `null`, relu `DE123456789`, saisie `null` → `merged: ['vatNumber']`,
`changed: []` (changé ailleurs, repris et signalé, rien d'écrasé) ; base `null`, relu `DE111111111`, saisie
`DE222222222` → `changed: ['vatNumber']`, `kind: 'changed'` (la saisie n'écrase pas en silence) ; base et relu
`CHE123456789`, saisie `CHE-123.456.789 TVA` → ni `merged` ni `changed` (normalisation, suffixe retiré) ; de même
avec la saisie `CHE-123.456.789 MWST` et `CHE 123 456 789 VAT` ; base et relu `DE123456789`, saisie
`de 123.456-789` → ni `merged` ni `changed` (numéro étranger rangé comme le serveur) ; champ inchangé partout : rien.

## Mutations (jouées au développement, rouges puis rétablies, journal `e85-11/mut-*.log`)

- **M1 — la réserve supprimée** : `hauteurs_du_bloc_de_fin` ne compte plus les mentions (ou rend `RESERVE_DU_TOTAL`
  seul) → `le_bloc_de_fin_ne_recoupe_jamais_la_section_de_paiement` et `la_hauteur_du_bloc_…` rouges.
- **M2** : le pied compté comme l'ancien récapitulatif (sans *Brut*) → rouge (une ligne sous 105 mm à la frontière).
- **M3** : les conditions comptées sur une ligne quelles que soient leurs lignes → rouge.
- **M4** : (C′) supprimé (retour à (C)) → `le_cas_c_prime_…` rouge (panne interne au lieu d'un PDF).
- **M5** : le rappel non compté → `un_rappel_qr_…` rouge.
- **M6** : `format!("{}%", …)` remis en colonne → tests des taux et de l'octet 0x20 rouges.
- **M7** : `vatNumber` retiré de `CONTACT_CONFLICT_FIELDS` → test du conflit rouge (la garde `never` le signale aussi à
  la compilation de l'écran).
- **M8** : un texte de l'en-tête modifié hors Epic 85 (ex. un pas de métadonnée) → `les_ecarts_aux_references_…`
  rouge (texte non classé).

## Dev Notes

- **Ne pas déplacer la section.** `SEP_Y`, `draw_separator`, `dessiner_section_de_paiement` et la fermeture
  `section` (`pdf.rs:217-232`) ne changent pas. Tout passe par la hauteur du bloc (`pdf.rs:1203-1218`) et par le plan.
- **`paginer` reste générique** (`pdf.rs:1385-1405`) : il reçoit des hauteurs, ne connaît ni mention ni pied. Le cas
  (C′) s'écrit dans sa branche `Some(section)` (`pdf.rs:1458-1479`) : si `g.fin_reservee > g.depart_fin_page_neuve +
  g.pas − section` (ou par la même suite d'opérations `f32` que la garde de `pdf.rs:620`), page neuve sans section (plancher
  `plancher_sans_section + fin_reservee`), puis `page_neuve(section, None, true)`.
- **Ordre du dessin** (85-6, `09946573c:…/pdf.rs:934-1032`) : notes, filet à `x_pied`, pied à `x_pied`/`COL_TOT`,
  total, conditions à `COL_DESC` sur la ligne du total puis vers le bas, mentions (`ty -= MENTION_PAS` avant chaque),
  bloc du rappel (`ty -= REMINDER_LINE_STEP`). Constantes `PIED_PAS`, `MENTION_TAILLE`, `MENTION_PAS`, `NOTE_PAS`,
  `CONDITIONS_TAILLE`, `CONDITIONS_PAS`, `CONDITIONS_ECART` (`09946573c:…/pdf.rs:1077-1090`) reprises, **sans**
  doublon avec `LIGNE_PAS`/`RESERVE_DU_TOTAL` de `main` (greper avant d'ajouter).
- **Hauteur** : `RESERVE_DU_TOTAL` (15) + pied (`PIED_PAS × n + 1` si `n > 0`) + `NOTE_PAS × notes` +
  `MENTION_PAS × lignes de mentions` + `CONDITIONS_PAS × (lignes de conditions − 1)` + `reminder_block_height`. Le
  bloc est **une seule pile** : dans le dessin de 85-6 les lignes de conditions au-delà de la première font descendre
  le curseur `ty` lui-même, les mentions puis le rappel viennent dessous (`09946573c:…/pdf.rs:934-1032`) ; la somme est
  donc exacte et le bas du bloc est la ligne du rappel (relu en validation P3 : à la frontière, le dernier texte est à
  3 mm au-dessus du plancher, la boîte à 2,3 mm) — le test AC-8 le mesure dans le PDF.
- **Borne du bloc** : sur une page sans section, la hauteur réservée ne peut dépasser `depart + LIGNE_PAS − plancher_sans_section` = 249 + 5 − 15 = **239 mm** (même garde, `pdf.rs:620`). Avec les cinq mentions, un rappel de quatre lignes et des
  conditions de six lignes, il reste la place de 33 taux positifs ((239 − 73 − 1) mm ÷ 4,5 mm = 36 lignes de pied, avec 73 = 15 + 5 × 3,5 + 4 × 4,5 + 5 × 4,5 ; dont *Net*, *Brut* et *Arrondi* ; recalculé en validation P3, le registre C-REPRISE-4 dit « 28 environ » : ordre de grandeur, à recalculer à
  l'étape 0 depuis `hauteurs_du_bloc_de_fin`, non reprendre ce chiffre) ; au-delà, panne
  interne (`PdfGeneration`), angle mort assumé (C-11-5, Q-11-4 tranchée par le coordinateur), écrit au manuel
  d'administration s'il y figure une liste des limites.
- **Rectangles** (C-11-6) : les textes se lisent par `textes_mesures` et se mesurent par `TexteMesure::boite`
  (`pdf.rs:5092-5104`) ; les filets par `chemins_du_pdf` (`pdf.rs:4962`). **Ces deux lecteurs aplatissent toutes les
  pages** (`operations_du_pdf` = `empreinte::operations`, `empreinte.rs:65-76`, `flat_map` des pages, et `TexteMesure`
  n'a pas de champ de page) : sur une pièce de plusieurs pages, les rangées de la page 1 descendent sous 105 mm et
  feraient rougir le test à tort. Ils se découpent donc par page (C-11-6) : `textes_mesures_par_page` et
  `chemins_du_pdf_par_page` sur `empreinte::operations_par_page` (`empreinte.rs:181`), état `Tf`/`Td`/`RG` porté d'une
  page à la suivante comme aujourd'hui, et les deux fonctions actuelles deviennent l'aplatissement de leur version par
  page (leurs appelants, `pdf.rs:5000, 5391, 5507, 5579`, inchangés). `textes_par_page` (employé par `pdf.rs:7351`)
  ne rend pas la taille. Le séparateur est à 105 mm exactement : la borne est stricte (`y0 > SEP_Y`).
- **En-tête** : `non_vide`, `TERRITOIRE_SUISSE`, `push_entier`, `ligne_d_identite` de `09946573c:…/pdf.rs:525-570`
  et `646-654`. La garde `HeaderOverflow` compte la ligne IDE devenue N° TVA (même nombre de lignes).
- **Taux** : `format_vat_rate` (`kesh-core/src/accounting/vat_lines_documents.rs:247`) ; `i18n.langue_taux`
  (`types.rs:243-252`). Le test de l'octet lit le flux décompressé (forme de 85-9).
- **Références** : capturer après que tous les tests de forme sont verts ; jamais régénérer `avant-0.20.0/` ni
  `une-page-avant-1374/`. Le classement des écarts compare chaque référence neuve à l'ancienne de même nom ; catégories
  fermées de C-11-8. Le tableau ligne à ligne (pièce, texte avant, texte après, catégorie, AC) va au Dev Agent Record.
- **Contact** : la normalisation du numéro TVA vit dans les fichiers de 85-4b (`contacts.types.ts:63-125` pour le
  type ; chercher la fonction de mise en forme et de normalisation de 85-4b par `git grep -n 'vatNumber'
  frontend/src/lib`) ; l'ajouter à `CONTACT_CONFLICT_NORMALIZERS` (`contact-conflict.ts:155`).
- **i18n** : aucune clé neuve attendue (`invoice-pdf-net`, `-gross`, `-vat-on`, `-total`, `-company-vat-number`,
  `-customer-vat-number`, `-country`, mentions : présentes dans les quatre locales et `I18N_KEYS`, `types.rs:365-367`).
- **Gel, audit, RBAC, multi-société** : aucune route ni écriture touchée ; le PDF figé d'une pièce reste servi tel
  quel (`un_pdf_fige_est_servi_tel_quel`). Un PDF figé avant cette story garde son rendu d'origine.

## Modules touchés (quatre, cinq au plus)

1. `crates/kesh-qrbill` — `src/pdf.rs`, `src/fixtures.rs`, `tests/rendu_avant_apres.rs`, `tests/rendu_une_page.rs`,
   `tests/rendu_plusieurs_pages.rs`, `tests/fixtures/`, `examples/capture_qr_facture.rs` ;
2. `crates/kesh-api` — tests seulement (`tests/pdf_pied_mentions_e2e.rs` ou `invoice_pdf_e2e.rs`), plus les clés
   orphelines éventuelles de `kesh-i18n` (T9 ; si une clé se retire, c'est le cinquième module) ;
3. `frontend` — `src/lib/features/contacts/contact-conflict.ts` et son test, `src/routes/(app)/contacts/+page.svelte` ;
4. `crates/kesh-core` — le seul doc-comment de `src/accounting/vat_lines_documents.rs:241` (T4), aucun code ;

et la documentation (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, `carnet-d-adresses.tex`,
`docs/api-external.md`), qui n'est pas un module au sens de la règle de splitting (crates, paquets, modules métier).

Pas de découpage : au plus cinq modules (quatre, cinq si une clé de `kesh-i18n` se retire).

## Choix autonomes et questions produit

- **C-11-1 — La section reste où `main` la met.** Contexte : exigence du décideur TVA. Retenu : la hauteur du bloc de
  fin est la seule entrée qui change ; la section se dessine sur la page que `paginer` désigne, en bas. Alternatives
  écartées : agrandir la réserve de la section, la poser sur une page à part toujours. Réversible.
- **C-11-2 — Une seule source de hauteur**, `hauteurs_du_bloc_de_fin`, comme le prévoit son doc-comment
  (`pdf.rs:1200-1202`) ; `paginer` reste générique. Réversible.
- **C-11-3 — Plus de conditions tassées.** Les conditions vont à gauche du total (85-6, M-1) ; `tassee == reservee`.
  Le cas (A) n'admet plus un bloc qui ne tient qu'en recouvrant le total ; une pièce qui le faisait passe en (B).
  Alternative écartée : garder le tassement de `main` (chevauchement du total, contraire à la lisibilité ; il recouvrirait
  désormais les mentions). Effet : changement de forme sur les pièces à conditions, classé en catégorie 5 (C-11-8).
- **C-11-4 — Le format compact disparaît.** Il servait à loger une pièce ancienne sur une page ; la pagination loge
  toute pièce. **Ce n'est pas une question produit ouverte** : la décision du décideur TVA du 2026-12-16 (mise en page compacte) disait « pour l'instant, multipage plus tard » ; le multipage de `main` existe, et le registre la confirme (C-REPRISE-3, 2026-12-18). Toute pièce prend le pied complet (montants inchangés, AC-12). Réversible (fonction à rétablir).
- **C-11-5 — Cas (C′) et borne.** Un bloc plus haut qu'une page à section se pose sur une page sans section, la section
  seule après ; au-delà de 239 mm réservés (plus d'une trentaine de taux positifs), panne interne nommée, **hors de l'AC-11** : angle mort assumé (Q-11-4, tranchée par le coordinateur ; registre C-REPRISE-4). Le bloc reste insécable.
- **C-11-6 — Rectangles du test : on réemploie ceux de `pdf.rs`** (validation P3). Contexte : la fiche prescrivait
  `[y − 0,25 × taille, y + 0,75 × taille]` et la lecture par `textes_par_page`, qui ne rend ni la taille ni la graisse
  (`empreinte.rs:196-216` : `(x, y, texte)`) ; le module de test de `pdf.rs` porte déjà `Boite`, `TexteMesure::boite`
  (`pdf.rs:4888, 5092-5101`, `FontBBox` de la police : −0,228 à +0,962 em, largeur + 0,5 mm), `textes_mesures`
  (`pdf.rs:5104`, taille et graisse lues aux opérateurs `Tf` et à `BaseFont`) et `chemins_du_pdf` (`pdf.rs:4962`, pour
  les filets). Retenu : le test d'AC-2 vit dans le module `tests` de `pdf.rs` (ces aides y sont privées) et les
  emploie, sans seconde définition de boîte ni second lecteur de tailles ; **lus page par page** (validation P4 :
  `textes_mesures` et `chemins_du_pdf` aplatissent les pages, `empreinte::operations`, `empreinte.rs:65-76` ; ils se
  découpent en `textes_mesures_par_page` / `chemins_du_pdf_par_page` sur `empreinte::operations_par_page`,
  `empreinte.rs:181`, les fonctions actuelles devenant leur aplatissement ; même lecture, pas de second lecteur) et
  appliqués à la seule page qui porte la section ; section : `[0, 210] × [0, 105]`, si bien que
  **seule l'étendue verticale compte** (`y0 > SEP_Y`, stricte : le séparateur est la frontière). Le filet par colonnes de
  `verifier_les_planchers` et de `section()` (`tests/rendu_plusieurs_pages.rs:190, 226`) reste, second filet moins fin
  (il ne voit que les textes des cinq colonnes), rejoué sur les pièces du pied long. Alternative écartée : étendre
  `textes_par_page` d'une taille (ajout au comparateur gelé de fix-1374, sans besoin). Réversible.
- **C-11-7 — En-tête court inchangé.** Les numéros TVA et le pays ne s'impriment que sur la page 1.
- **C-11-8 — Catégories fermées des écarts admis** aux références d'avant : (1) libellés du pied (Sous-total → Net,
  « TVA x » → « TVA x sur CHF base », *Brut*) et leur abscisse (130 → 110 mm) ; (2) écriture des taux (« 8.10% » →
  « 8,1 % ») ; (3) libellé du total (« Total TTC » → « Total » sans taux positif) ; (4) mentions et lignes de note
  ajoutées ; (5) conditions déplacées à gauche du total et coupées ; (6) lignes d'en-tête N° TVA, N° TVA client,
  Pays ; (7) décalage vertical de ce qui suit un élément ajouté dans le bloc de fin ; (8) page de plus et numéros de
  page qui en découlent ; (9) S7 : désignation en deux rangées (106-2). Tout autre écart est un défaut. *(Validation P3 : les pièces S1-S9 et P01-P10 ne portent ni mention, ni note, ni N° TVA, ni pays — relu aux références `apres-85-6/` : aucun libellé de mention ni de N° TVA — ; les catégories 4 et 6 ne trouvent donc aucune entrée dans ce classement, elles restent pour qu'un écart de cette espèce soit classé s'il apparaît ; AC-5, AC-7 et AC-9 se prouvent par les tests unitaires de T1 et le test HTTP de T6, non par les références.)* **Le classement est un calcul, non un jugement** (AC-13) : le test apparie chaque texte de la référence neuve à un texte de l'ancienne, un à un, et n'admet que (a) un texte au libellé ou à l'abscisse changés selon les catégories 1, 2, 3 (le libellé du total passe aussi de 130 à 110 mm, catégorie 1) ; (a′) catégorie 5 : les lignes des conditions, dont la concaténation, jointe par une espace, égale l'ancien texte, la première à l'**ordonnée du total neuf** et les suivantes à 4,5 mm l'une de l'autre (dans `main` elles sont déjà à `COL_DESC`, mais 8 mm sous le rappel : c'est leur ordonnée qui change, non leur abscisse) ; (b) un texte ajouté, des catégories 1 (*Brut*), 4 et 6 ; (c) le **même texte décalé** d'un Δy égal à la somme des hauteurs que le test connaît des éléments ajoutés, allongés **ou retirés** au-dessus de lui (pas du pied 4,5 mm, des mentions 3,5 mm, des notes 4,5 mm, rangée de désignation 5 mm, lignes de conditions au-delà de la première 4,5 mm ; la ligne des conditions de `main`, 8 mm, sortie de sous le rappel), jamais un Δy libre : la catégorie 7 n'est pas un passe-partout ; (d) catégorie 8 : un texte de pagination (« Page n / N », « À reporter », « Report », en-têtes de colonnes d'une page de suite), et, quand le cas du plan change ((A) → (B), (B) → (C)), le **bloc de fin déplacé entier** — tous ses textes d'un même Δy, celui du total, et sur la page que dit `plan_des_pages` — et la **section** sur une autre page, à coordonnées identiques. **Aucun texte de la section de paiement ne bouge** dans sa page (Δ = 0, AC-12). Un texte sans appariement, ou décalé d'un Δy hors somme, fait rougir. La mutation M8 vise (c).
- **C-11-14 — Les captures des références neuves ont leurs tests, et le mode d'écriture ne rejoue pas les assertions
  d'avant** (validation P3). Contexte : `rendu_une_page.rs::verifier` écrit toujours dans `une-page-avant-1374/`
  (`rendu_une_page.rs:46, 446`), dossier que la story interdit de régénérer, et, en mode `Ecrire`, **asserte** `pages == 1`
  et qu'une rangée de plus soit refusée (`rendu_une_page.rs:432-441`) : deux assertions fausses dès que le pied complet
  fait passer une pièce sur deux pages et que la pagination ne refuse plus rien. `rendu_avant_apres.rs::capturer` prend
  déjà le dossier en paramètre (l. 404, 425). Retenu : `verifier` de `rendu_une_page.rs` prend le dossier, et les deux
  assertions d'écriture ne valent que pour `une-page-avant-1374/` (la stabilité de deux rendus reste pour tous) ; le
  dossier neuf est écrit par `capturer_references_une_page_apres_85_11`, `ecrire_sans_ecraser` gardant les anciens.
  Alternative écartée : retirer les deux assertions (elles protègent la référence d'avant). Réversible.
- **C-11-9 — Le test ignoré est réécrit, non réactivé** : il comparait à `apres-85-6/`, rendu d'une page ; il compare
  à `apres-85-11/`. `apres-85-6/` reste comme base du classement et de S7.
- **C-11-10 — Un normaliseur de numéro TVA de contact au frontend.** Contexte : AC-15 supposait une fonction de 85-4b ; il n'y en a pas (affichage seul). Retenu : `normalizeVatNumber` (nettoyage seul, sans clé ni forme : rogné, espaces, points et tirets retirés, majuscules, et pour une forme commençant par `CHE` le suffixe `TVA`/`MWST`/`IVA`/`VAT` retiré — ce que fait le serveur avant tout contrôle), dans `contact-conflict.ts`, à côté de `normalizePaymentCondition` ; la règle de forme et la clé restent au serveur (qui valide). Alternatives écartées : réutiliser `normalizeIde` (laisse un numéro étranger non rangé, faux conflit) ; exposer la règle du serveur par une route (surdimensionné). Réversible.
- **C-11-11 — Les tests de référence exacte d'avant passent par le classement** (validation P2). Contexte : le pied
  complet rend fausse toute égalité exacte à `avant-0.20.0/` et `une-page-avant-1374/`. Retenu :
  `neuf_pieces_chiffrees_se_rendent_comme_en_0_19_0` devient le volet `avant-0.20.0/` de
  `les_ecarts_aux_references_sont_ceux_de_l_epic_85` (même filtre hors S7) ; `sans_tva_le_texte_ne_change_qu_aux_taux`
  admet en plus la catégorie 3 (*Total* sans taux positif) et rien d'autre ; les comparaisons de `rendu_une_page.rs`
  passent au classement contre `une-page-avant-1374/`, chaque assertion changée motivée au Change Log. Aucune
  référence d'avant n'est régénérée. Alternative écartée : recapturer les jeux d'avant (on perdrait la preuve de ce
  qui a changé). Réversible.
- **C-11-12 — La hauteur se compte dans la langue de la pièce** (validation P2). Contexte : `hauteurs_du_bloc_de_fin`
  lit aujourd'hui `QrBillI18n::default()` (le nombre de lignes du récapitulatif ne dépend pas de la langue) ; les
  mentions et les conditions se **coupent** selon la longueur du texte traduit, et une hauteur comptée dans une autre
  langue que celle du dessin ferait descendre le bloc sous la réserve, sur la section. Mesuré aux catalogues (validation P3) : les cinq mentions tiennent sur une ligne dans les
  quatre langues (14 à 67 caractères, recomptés en validation P4 — la P3 écrivait « 52 à 100 » —, `COMMENTAIRE_LARGEUR` 170 mm à 7,5 pt) ; seul le libellé des conditions varie
  (« Conditions de paiement » 22 caractères, « Zahlungsbedingungen » 19, « Condizioni di pagamento » 23, « Payment
  terms » 13) et décale la coupe d'un texte de l'utilisateur. Retenu : le `QrBillI18n` du rendu entre dans
  `plan_des_pages` et `hauteurs_du_bloc_de_fin` ; la matrice de l'AC-2 tourne dans les quatre langues sur les cas à
  conditions, et le test du rappel en quatre. Alternative écartée : compter dans la langue la plus longue (une hauteur qui n'est plus
  celle du dessin, contraire à l'AC-8). Réversible.
- **C-11-13 — Les notes entrent par paramètre** (validation P2). Contexte : `lignes_de_note` rend toujours une liste
  vide, et `main` n'a plus le paramètre `notes` que la 85-6 passait à `rendre_qr_facture` ; sans lui, aucun test ne
  peut poser une note. Retenu : le point d'entrée du rendu calcule `lignes_de_note(&inv.lines, i18n)` une fois et le
  passe au plan et au dessin ; les tests appellent la fonction interne avec leurs notes (forme de la 85-6). C'est
  aussi l'interface qu'attend la note de conversion d'affichage de l'Epic 88 (88-3b, C-6-14 de la 85-6 ; « story 8.3 » au fichier d'epic) : elle entre par `lignes_de_note`, comptée
  sans second compte. **Périmètre (validation P3)** : aucune API publique ne change — `generate_qr_bill_pdf*`,
  `generate_specimen_qr_bill_pdf*` et `generate_credit_note_pdf*` gardent leur signature ; le paramètre `notes` est
  celui, privé, de `dessiner_pages` (`pdf.rs:527`, appelé `pdf.rs:223` et `282` ; **la story l'y ajoute** : la signature de `main` n'en a pas). **Point d'injection (validation P4)** :
  pour qu'un test pose une note sur une pièce **à section** (matrice d'AC-2), `rendre_qr_facture` (`pdf.rs:156`, privée)
  reçoit `notes` en paramètre et le transmet au plan et au dessin ; les points d'entrée publics
  (`generate_qr_bill_pdf_with_date`, `generate_specimen_qr_bill_pdf_with_date`, et l'avoir
  `generate_credit_note_pdf_with_date`, `pdf.rs:251`) calculent `lignes_de_note(&inv.lines, i18n)` et le passent ; les
  tests appellent `rendre_qr_facture` avec leurs notes. **L'avoir** (validation P5) : le corps de `generate_credit_note_pdf_with_date` passe dans une fonction privée `rendre_avoir(invoice, i18n, creation_date, notes)` (forme de la 85-6, `09946573c:…/pdf.rs:271`), que le point d'entrée public appelle avec `lignes_de_note` et que le test de l'avoir à note (`09946573c:…/pdf.rs:7798`, à reporter) appelle avec la sienne. La liste reste vide en production, la note de conversion
  n'est pas une fonctionnalité de cette story. Réversible.
- **Q-11-1 — Les numéros TVA sur les pages 2 à N ?** Tranché non : l'art. 26 LTVA vise la facture, la page 1 les porte ;
  l'en-tête court de `main` (fix-1374, D6) ne change pas.
- **Q-11-2 — Une facture ancienne non codée imprimée au format complet ?** Tranché oui : mêmes montants, base par taux
  en plus ; la 85-6 l'imprimait déjà ainsi quand il logeait. Un PDF figé garde son rendu.
- **Q-11-4 — Faut-il refuser à la validation un bloc de fin au-delà de la borne (plus d'une trentaine de taux) ?** **Tranchée par le coordinateur le 2026-12-18 (registre C-REPRISE-4) : non, angle mort accepté.** La Suisse a trois taux en vigueur et quelques anciens : le cas est irréaliste. La panne de `main` en (C) existe déjà (`pdf.rs:620`), la borne se lit au code ; aucun contrôle de plus dans `controler_les_lignes` (AC-11). Les tests des deux côtés de la borne restent. Réversible.
- **Q-11-3 — Le bloc de fin peut-il se couper entre deux pages ?** Tranché non : le pied, le total, les mentions et les
  conditions se lisent ensemble ; une page de plus vaut mieux qu'un total séparé de sa TVA.

## Notes de version (à assembler à la release)

- Le PDF paginé d'une facture, d'un rappel et d'un avoir imprime de nouveau le pied de TVA complet, les mentions
  (autoliquidation comprise), les numéros TVA et le pays du client, sur la dernière page, toujours au-dessus de la
  section de paiement ; une page de plus s'il le faut.
- Un contact modifié ailleurs pendant la saisie signale aussi un numéro TVA changé.

## Dev Agent Record

### Fichiers

- `crates/kesh-qrbill/src/pdf.rs` — bloc de fin (`BlocDeFin`, `bloc_de_fin`, `BlocDeFin::hauteur`,
  `dessiner_bloc_de_fin` réécrit, `garder_le_bloc_de_fin`), `lignes_du_pied` (remplace `recap_lines`),
  `cle_du_total`, `x_du_pied`, `largeur_des_conditions`, `lignes_des_conditions`, `texte_des_conditions`,
  `lignes_de_mentions`, `lignes_de_note`, `PIED_LIBELLE_MAX_CHARS` et constantes de la 85-6 ;
  `RESERVE_DES_CONDITIONS` et `reminder_block_height` retirés ; cas (C′) dans `paginer` ; notes en paramètre
  (`rendre_qr_facture`, `rendre_avoir`, `dessiner_pages`) ; N° TVA, N° TVA client et pays (`ligne_d_identite`,
  `push_entier`, `non_vide`) ; `format_vat_rate` en colonne ; tests (27 rétablis, réécrits ou retirés, 7
  neufs, lecteurs par page `textes_mesures_par_page`, `chemins_du_pdf_par_page`, `lire_le_pdf`).
- `crates/kesh-qrbill/src/fixtures.rs` — `pied_du_recapitulatif` porte la base de chaque taux (`tva ÷ taux`
  au centime) ; `textes_empiles` ; le classement des écarts `classer_les_ecarts` (C-11-8).
- `crates/kesh-qrbill/src/types.rs`, `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` — clé
  `invoice-pdf-subtotal` retirée (sans emploi).
- `crates/kesh-qrbill/tests/rendu_avant_apres.rs`, `rendu_une_page.rs`, `rendu_plusieurs_pages.rs`,
  `tests/fixtures/apres-85-11/` (9 + `sources.sha256`), `tests/fixtures/une-page-apres-85-11/` (10 +
  `sources.sha256`) ; `examples/capture_qr_facture.rs` (pièces `85-11-*`).
- `crates/kesh-api/tests/pdf_pied_mentions_e2e.rs` (7 tests rétablis, 1 test HTTP neuf),
  `crates/kesh-api/tests/pdf_avant_apres_e2e.rs` (1 test rétabli ; montants lus page par page).
- `crates/kesh-core/src/accounting/vat_lines_documents.rs` — doc-comment seul.
- `frontend/src/lib/features/contacts/contact-conflict.ts` (+ `normalizeVatNumber`), son test,
  `frontend/src/routes/(app)/contacts/+page.svelte`, `contacts-conflict-page.test.ts`,
  `frontend/tests/e2e/contact-form-layout.spec.ts`, `frontend/tests/e2e/contacts.spec.ts`.
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `carnet-d-adresses.tex`, `docs/api-external.md`
  (aucun PDF).

### Gates réellement exécutés (journaux `kesh-gate-logs/epic-tva/epic-85/e8511/`)

- `cargo fmt --all -- --check` : vert à chaque commit.
- `qrbill-lib-1` (lib seule, avant corrections) : 182 tests, 179 verts, 3 rouges (table des places, (C′),
  hauteur — défauts des tests, corrigés) ; la matrice de l'AC-2 y prenait 2727 s (4000 PDF) : réduite (C-11-D1).
- `qrbill-4` : `cargo nextest run -p kesh-qrbill` complet, **215/215**, 6 ignorés (captures), après la
  capture des références.
- AC-2 seule (`qrbill-2b`) : 190 s, **1637 PDF rendus**, cas A 459, B 460, C 408, C′ 24.
- Mutations (`mut-M*.log`) : M1, M2, M3, M4, M6, M8 rouges ; M5 restée verte au premier jeu (le rappel à
  pied long ne tient jamais en (A)) : test renforcé (pied court, 1 à 40 lignes), M5 rejouée **rouge**
  (`mut-M5-ter.log`) ; M7 (frontend) rouge, 6 tests. Toutes rétablies (`pdf.rs` comparé à sa copie).
- `final-1` : nextest complète **9555/9555**, 35 ignorés — les 5 `pain001_xsd` verts (`xmllint` installé).
- `clippy` : rouge (4 lints), corrigé ; `clippy-3` vert ; `final-2` : 9554/9555, rouge
  `lexique_sondes::chaque_item_de_test_des_sources_se_range_dans_une_forme_connue` (deux fonctions
  `#[cfg(test)]` hors `mod tests`) : déplacées dans `mod tests`.
- `front.sh 11 final-1` : check 0 erreur, lint-i18n-ownership, test:unit **591 fichiers, 10647 tests**, build :
  verts (aucune clé i18n de l'écran ajoutée : `sitesTotal` inchangé).
- Vitest ciblé contacts : 6 fichiers, 163 tests ; puis 2 fichiers, 58 tests (verts).
- `clippy-4` : rouge (`gabarit_de_la_piece` emporté par erreur dans `mod tests`), corrigé ; **`clippy-5` vert**.
- **`final-4`** (nextest complète, au dernier état du code Rust, commit `afee793bf`) : **9555/9555**, 35 ignorés,
  1982 s ; les 5 `pain001_xsd` verts.
- **`front.sh 11 final-2`** (dernier commit) : check 0 erreur, lint-i18n-ownership, test:unit 591 fichiers,
  10647 tests, build : verts.
- **E2E partiel** (port 3860, fr_CH) : `e2e-final` sur dix specs (contact-form-layout, contacts,
  invoice-validation-pdf, invoice-pied-par-taux, invoice-reverse-charge, invoice-frozen-pdf,
  reminder-batch-refus-pdf, invoice-comment-lines, credit-notes, reminders) : 43 passés, 2 ignorés, 3 rouges —
  tous trois de la fiche de contact (AC1 à 700 px, AC3 à 600 px, et le conflit de 99-1 qui fermait une
  fenêtre disparue) ; diagnostic (`e2e-diag`, spec temporaire non versionnée) : la mise en page de
  l'application a `min-w-[1280px]`, et l'ouverture du panneau défile en douceur, si bien que deux lectures de
  boîtes successives comparaient deux instants ; corrigé (C-11-D5) ; `e2e-final-3` sur les deux specs de
  contact : **20 passés, 2 ignorés**. Les huit autres specs ont tourné avant les derniers changements Rust
  (`afee793bf` : lints, déplacement de deux fonctions de test, aucun changement du rendu ni des routes).
- Captures (thème clair) : `kesh-gate-logs/epic-tva/epic-85/e8511/captures/` — `85-11-pied-long-cas-a-1.png`
  (A), `cas-b-1/2.png` (B : bloc en page 1, section seule en page 2), `cas-c-1/2.png` (C), `85-11-rappel-pied-long-*.png`
  (rappel à QR-facture), `85-11-contact-conflit-numero-tva.png` (panneau de conflit, numéro TVA ; la barre de
  recherche collante de la page apparaît en surimpression dans la capture d'élément, artefact de la capture).
  Le cas (C′) n'a pas de capture de production (une vingtaine de taux) : prouvé par
  `le_cas_c_prime_pose_la_section_seule_sur_une_derniere_page`.

### Écarts à la fiche et choix

- **Ordre « tests d'abord »** : les tests de `pdf.rs` ont été écrits avec le code, la constatation du rouge
  se fait par les mutations M1 à M8 (rouges, journaux) et par les tests rétablis de `kesh-api`, qui
  rougissaient sur la tête (`#[ignore = "85-11 …"]`).
- **C-11-D1 — coût de la matrice de l'AC-2.** Toutes les langues sur tous les cas, spécimen à chaque point :
  4000 PDF, 45 min (contre les « quelques centaines » de la fiche). Retenu : produit complet en français ;
  les trois autres langues sur le cas le plus haut de chaque nombre de taux (conditions de 4 lignes ajustées
  dans la langue : la langue ne change pas la hauteur) ; spécimen aux deux côtés de la frontière (A)/(B), la
  seule où la section partage la page des lignes ; lecture du PDF en une passe (`lire_le_pdf`), section de
  référence lue une fois. Réversible.
- **C-11-D2 — `invoice-pdf-subtotal` retirée** (T9) : plus imprimée depuis le pied complet ; le classement
  lit le libellé d'avant (« Subtotal ») en clair.
- **C-11-D3 — `hauteurs_du_bloc_de_fin` et `plan_des_pages` vivent dans `mod tests`** : le rendu passe par
  `plan_avec_bloc(inv, &fin, …)` sur le bloc qu'il dessine (une construction), les tests par ces deux
  fonctions, qui construisent le même bloc (même code, `bloc_de_fin`).
- **C-11-D4 — `pied_du_recapitulatif` porte la base** (`tva ÷ taux` au centime), pour que
  `une-page-apres-85-11/` ne fige pas « CHF 0.00 » ; les références d'avant ne lisaient pas la base.
- **C-11-D5 — E2E `contact-form-layout.spec.ts`** : la fiche se mesure sur `contact-form-panel` ; même
  largeur et mêmes marges, aucune fenêtre (`dialog-content` absent), aucun défilement horizontal de la page,
  `form-vat-number` ajouté à l'ordre de tabulation (8 Tab pour une personne au lieu de 7, l'e-mail
  toujours vérifié), M7 : « Enregistrer » atteignable et le panneau ne cache rien sous un défilement
  interne (la contrainte « hauteur ≤ 500 » ne tient plus pour un panneau de page, qui défile avec elle).
- **C-11-D6 — un test E2E neuf** (`contacts.spec.ts`, conflit sur le numéro TVA) prouve AC-15 de bout en
  bout et fait la capture du panneau (`KESH_CAPTURES`).
- **kesh-api, `quatre_pieces_chiffrees_se_rendent_comme_a_la_85_6`** : rétabli tel quel ; les quatre pièces
  (une page, cas (A)) se rendent comme à la 85-6 (vert à `final-1`).
- **Classement (AC-13)** : tableau ligne à ligne dans `e8511/classement-ecarts.txt` (188 lignes, catégories
  1, 2, 3, 5, 7, 8, 9 ; 4 et 6 sans entrée, comme prévu). `apres-85-6/` : seules S2 (passée en (B), section
  page 2, catégorie 8, et pied compact → complet) et S7 (catégorie 9) diffèrent ; les sept autres pièces
  sont identiques au rendu de la 85-6. Pièces passées sur deux pages : S2, P03, P07, P08, P09.
- **Borne du bloc** : relevée au test (`un_bloc_de_fin_au_dela_de_la_borne…`) à 34 taux pour la composition
  la plus haute (5 mentions, rappel, conditions de 255 caractères) ; le manuel dit « une trentaine ».

### Questions produit

Aucune neuve.

## Change Log

- 2026-12-18 — Création (fiche, statut `drafted`), sur les décisions du coordinateur du 2026-12-18 (REPRISE.md) et
  l'exigence du décideur TVA. Lu au code de la tête `d1d5a0cfe` : pagination (`pdf.rs:527-637`, `1406-1497`), place
  de la section (`pdf.rs:40-42`, `217-232`, `1457-1478` : réserve de 105 mm en bas de la dernière page, seule sur une
  page de plus en (B)), bloc de fin (`pdf.rs:1042-1122`, tassement `1115`), hauteur (`1203-1218`), S7
  (`tests/rendu_avant_apres.rs:712-790`). Registre : C-REPRISE-2 (AC-9-bis de 85-8a2 sans objet) ; fiche 85-8a2
  annotée.
- 2026-12-18 — **Validation P1** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 3 LOW avant remédiation. Remédié
  dans la fiche : seuils de (C′) et borne sans section recalculés au code (149 et 239 mm, non 144 et 234 : le pas de
  5 mm de la garde `pdf.rs:620`) ; AC-11 et Q-11-4 (panne au-delà de la borne, assumée) ; AC-15, T7 et C-11-10 (aucun
  normaliseur de numéro TVA au frontend, câblage de la notice) ; C-11-8 et AC-13 (classement par calcul, S7) ;
  tableau de T1 (sort motivé par test, `la_table_des_places_du_manuel` réécrit) et assertions de hauteur de T3 ;
  AC-2 (textes du bloc définis par soustraction du multiset de la section, matrice bornée) ; C-11-4 relié à C-REPRISE-3 ;
  `RESERVE_DES_CONDITIONS` retirée. Statut laissé à `drafted`.
- 2026-12-18 — **Validation P2** (passe complète, modèle A) : 0 CRITICAL, 1 HIGH, 5 MEDIUM, 7 LOW avant remédiation.
  Remédié dans la fiche : la hauteur comptée dans la langue de la pièce (H, C-11-12 : mentions et conditions coupées
  selon le texte traduit, `QrBillI18n::default()` de `pdf.rs:1205` retiré) ; le cas (C′) inatteignable par les données
  prescrites (matrice à trois taux au plus ≈ 89,5 mm, « neuf taux » ≈ 128 mm, mentions d'une ligne chacune) : point à
  vingt taux, hauteur assertée en tête ; les notes passées en paramètre (C-11-13, `lignes_de_note` toujours vide) ; le
  classement de C-11-8 (conditions déplacées en ordonnée, *Brut* ajouté, bloc et section changeant de page) ; le sort
  des tests de référence exacte d'avant (C-11-11) et trois commentaires annonçant la story ; les tests du frontend
  réécrits sur la sémantique `merged`/`changed` de `companyEditConflict`, cas du conflit réel ajouté ; LOW : lignes
  citées (`1286`, `7351`, l. 770), deux nombres de R1213 pour `la_table_des_places_du_manuel`, suffixe de
  `normalizeVatNumber`, `PIED_LIBELLE_MAX_CHARS` et `largeur_des_conditions` à reprendre, test renommé à l'AC-14,
  modules recomptés (doc-comment de `kesh-core`). Q-11-4 marquée tranchée par le coordinateur (registre
  C-REPRISE-4, non dupliqué), angle mort assumé, tests des deux côtés gardés. Statut laissé à `drafted`.
- 2026-12-18 — **Validation P3** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW avant remédiation.
  Remédié dans la fiche : AC-2 et C-11-6 — la boîte d'un texte se lit par `TexteMesure::boite` / `textes_mesures` /
  `chemins_du_pdf` du module de test de `pdf.rs` (`textes_par_page` ne rend pas la taille ; seconde définition de boîte
  retirée, le filet par colonnes de `verifier_les_planchers` gardé) ; C-11-12 et matrice d'AC-2 — quatre langues (le libellé
  des conditions varie de 13 à 23 caractères, les cinq mentions tiennent sur une ligne dans les quatre catalogues, test
  neuf qui l'épingle), conditions de « 4 lignes » mesurées, spécimen ajouté ; T5 et C-11-14 — captures par deux tests
  neufs (le mode d'écriture de `rendu_une_page.rs` asserte `pages == 1` et le refus d'une rangée de plus, et vise le
  dossier interdit) ; LOW : borne de 239 mm recalculée (33 taux, non 28, composition donnée), Dev Notes « une seule pile »,
  note de conversion citée comme 88-3b / C-6-14 et périmètre de C-11-13 (aucune API publique changée), tests de
  `rendu_plusieurs_pages.rs` et fixture à base nulle nommés en T5, catégories 4 et 6 de C-11-8 sans entrée dans les
  références, concaténation des conditions jointe par une espace. Valeurs regrepées dans toute la fiche (« 28 taux »,
  « deux langues », « 0,25 », `4963`) : aucun résidu. Statut laissé à `drafted` (trois MEDIUM : une passe de plus).
- 2026-12-18 — **Validation P4 (ciblée sur la P3)** (passe ciblée, modèle A) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW avant
  remédiation. MEDIUM : les lecteurs que C-11-6 réemploie, `textes_mesures` (`pdf.rs:5104`) et `chemins_du_pdf`
  (`pdf.rs:4962`), aplatissent toutes les pages (`empreinte::operations`, `empreinte.rs:65-76`, `flat_map` ;
  `TexteMesure` sans champ de page) : appliqués à une pièce de plusieurs pages, ils mêlent les rangées de la page 1
  (sous 105 mm) au contenu de la page à section, et l'AC-2 rougirait à tort ou ne pourrait se restreindre à « la même
  page ». Remédié : C-11-6, AC-2 (tests prescrits) et Dev Notes prescrivent `textes_mesures_par_page` /
  `chemins_du_pdf_par_page` sur `empreinte::operations_par_page` (`empreinte.rs:181`), les fonctions actuelles devenant
  leur aplatissement. LOW : longueur des mentions recomptée aux catalogues (14 à 67 caractères, non « 52 à 100 ») ;
  C-11-13, point d'injection des notes précisé (`rendre_qr_facture`, privée, reçoit `notes` des points d'entrée
  publics ; les tests l'appellent), le texte de la P3 le plaçant dans `rendre_qr_facture` même, ce qui empêchait la
  matrice d'injecter une note sur une pièce à section. Vérifié sans finding : `Boite`, `TexteMesure::boite`
  (−0,228/+0,962 em, + 0,5 mm), symboles de `rendu_une_page.rs` (l. 47, 426-441), `rendu_avant_apres.rs` (`verifier`
  l. 404, `capturer` l. 426), `rendu_plusieurs_pages.rs` (l. 393-648, 719-735, 749-964), `fixtures.rs:33, 89-99`,
  `lignes_des_conditions` et `lignes_de_mentions` à `09946573c`, `MentionTva::ALL` (cinq), libellés des conditions
  (22/19/23/13), borne « une trentaine » / 33 cohérente, aucune API publique changée, aucun nom de personne ni de
  modèle. Valeurs regrepées (« 52 à 100 », « calculé par ses deux appelants ») : aucun résidu hors de cette entrée et de l'annotation datée de C-11-12.
  Statut laissé à `drafted` (un MEDIUM : une passe de plus).
- 2026-12-18 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle B) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW avant
  remédiation. Vérifié au code : `empreinte::operations_par_page` existe (`empreinte.rs:181`, une liste par page, même
  ordre que `textes_par_page`) ; `operations` aplatit (`empreinte.rs:65-76`) ; les lecteurs actuels n'ont que
  `operations_du_pdf` (`pdf.rs:3328`), `chemins_du_pdf` (`pdf.rs:4962`, appelé `pdf.rs:5000`) et `textes_mesures`
  (`pdf.rs:5104`, appelé `pdf.rs:5391, 5507, 5579`) : appelants inchangés par l'aplatissement ; mentions recomptées aux
  quatre `messages.ftl` : fr 15-60, de 45-67, it 20-61, en 14-59, soit 14 à 67 ; `rendre_qr_facture` (`pdf.rs:156`) est
  privée, les trois points d'entrée publics gardent leur signature. LOW : `dessiner_pages` n'a pas de `notes` à la tête
  (l'ajout est de la story, la formulation le laissait lire comme existant) et l'avoir n'avait pas de point d'injection
  (le test de l'avoir à note de `09946573c` appelle `rendre_avoir`) ; précisé en C-11-13 (`rendre_avoir` privée).
  Valeurs regrepées (« 14 à 67 », « 52 à 100 », `5000, 5391, 5507, 5579`) : aucun résidu. Statut `ready-for-dev`.
- 2026-12-19 — **Étape 0 (développement)**. Lu au code de la tête `e8aebd6f2` : `pdf.rs` `dessiner_pages`
  (l. 527-637), `dessiner_bloc_de_fin` (l. 1042-1122, tassement `ty.max(plancher + 5.0)`), `hauteurs_du_bloc_de_fin`
  (l. 1203-1218, `QrBillI18n::default()`), `paginer` (l. 1406-1497, branche `Some(section)` l. 1457-1478), garde
  `depart + LIGNE_PAS < page.plancher` (l. 618-626) ; `09946573c:…/pdf.rs` (`lignes_du_pied` l. 1387-1450,
  `lignes_de_mentions` l. 1459, `cle_du_total` l. 1131, `build_meta_lines` l. 525-560, `ligne_d_identite`
  l. 646-654) : conformes à la fiche, aucun écart. Les 27 tests supprimés recomptés par `LC_ALL=C comm -23`
  des noms entre `09946573c` et la tête : 27, ceux du tableau de T1. `fixtures.rs` (`pied_du_recapitulatif`,
  base nulle : C-11-D4) et `examples/capture_qr_facture.rs` relus. Registre : C-REPRISE-2 (AC-9-bis sans
  objet), C-REPRISE-3 (compact retiré), C-REPRISE-4 (borne, angle mort) appliqués ; aucune contradiction avec
  la fiche. `issues-a-ouvrir.md` § « À transmettre » : aucune entrée ne vise 85-11. Fichier d'epic : ligne
  85-11 (l. 126) et 85-6 (l. 117, compact remplacé) conformes. REPRISE.md : décisions du 2026-12-18 (modèle
  paginé, exigence du décideur TVA, 108-6 et `push_entier` à la reprise d'après la 0.27.1 — `push_entier`
  rétabli tel quel, la coupe au « : » de 108-6 n'est pas dans cette branche).
- 2026-12-19 — **Ajouts du coordinateur.** (1) `git grep -n '85-11' crates/ frontend/` rendait **dix**
  `#[ignore = "85-11 : …"]` (7 dans `pdf_pied_mentions_e2e.rs`, 1 dans `pdf_avant_apres_e2e.rs`, 2 dans
  `rendu_avant_apres.rs`), non un seul : tous retirés — les 8 de `kesh-api` rétablis tels quels, les 2 de
  `kesh-qrbill` réécrits (C-11-9, C-11-11). La pièce **S4**, écartée de `neuf_pieces…_0_19_0`, revient : ce test
  devient le volet `avant-0.20.0/` de `les_ecarts_aux_references_sont_ceux_de_l_epic_85`, qui classe S4 avec les
  autres (lignes de TVA appariées en ensemble, l'ordre des taux de la 0.19.0 suivant les lignes). Plus aucun
  `#[ignore = "85-11`. (2) `contact-form-layout.spec.ts` aligné sur le panneau (C-11-D5). (3) **Script appliqué à
  `csv_tables.rs`** : la fusion `841825d89` rejouée à trois voies (`git merge-file` des deux parents sur la base
  de fusion) donne 8 conflits ; le fichier fusionné les résout **tous par l'union des deux côtés**, sans ligne
  perdue ni doublée : `reverse_charge` des codes TVA (85-6b1), `payment_entry_id` des décomptes (main, au milieu
  de la ligne, en-tête et valeur au même rang), `serialize_vat_return_settlement_cancellations_csv` et son entrée
  au test des en-têtes (main), `default_product_price_type`/`price_display` (85-2) avec
  `difference_rounding_threshold` (101-9a). En-tête et valeurs alignés dans chaque table. Puis `bef7130c0` place
  `difference_rounding_threshold` juste après `updated_at` (sa place publiée en v0.27.0), en-tête **et** valeur,
  test des colonnes en fin de ligne mis à jour. Aucun défaut relevé ; `exports_global_e2e` et
  `documents_codes_colonnes_en_fin_de_ligne` verts à `final-1`.
- 2026-12-19 — **Développement** (commits `5d82d64a0`, `cd52a3ae2` et suivants) : voir le Dev Agent Record.
  Le test du rappel au pied long ne tuait pas M5 (son bloc ne tient jamais en (A)) : cas au pied court ajouté,
  M5 rouge. Lint `lexique_sondes` : deux fonctions de test sorties de `mod tests` y rentrent (C-11-D3).
- 2026-12-19 — **Gates finaux et statut `review`.** Commits : `5d82d64a0` (code et tests), `cd52a3ae2`
  (documentation), `afee793bf` (lints, E2E ; dernier commit de code). Gates au Dev Agent Record : nextest
  complète 9555/9555 (`final-4`), clippy vert (`clippy-5`), front vert (`final-2`), E2E partiel vert après
  correction (`e2e-final-3`), mutations M1 à M8 rouges. `git grep -n '85-11' crates/ frontend/` ne rend plus
  que des commentaires de provenance ; aucun `#[ignore = "85-11` ni `test.skip`.
- 2026-12-19 — **Revue de code P1** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW (décompte 0/0/0/3). L-2 corrigé :
  `lignes_de_mentions` et `PIED_LIBELLE_MAX_CHARS` (`kesh_qrbill::pdf`) passés de `pub` à `pub(crate)` ; `git grep`
  des deux noms sur `crates/` : seul `pdf.rs` les emploie, ni autre crate ni `crates/*/tests/`. Les autres `pub`
  ajoutés par la story (`TexteRendu`, `textes_empiles`, `Classement`, `classer_les_ecarts`) sont dans le module
  `fixtures` de `kesh-qrbill`, public à dessein et employé par les tests d'intégration : laissés tels quels.
  L-1 déjà motivé (C-11-D5), L-3 déjà proposé en issue : aucune action. Gates : `cargo fmt --check` vert ;
  clippy `-D warnings` vert (`clippy-r1`) ; nextest `package(kesh-qrbill) | package(kesh-api)` 5132/5132 passés,
  27 ignorés (`r1`). Une passe ciblée suit sur ce seul correctif.
- 2026-12-19 — **Revue de code P2** (passe ciblée sur `4a68c9783`, modèle C) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** (l'angle mort de la borne du bloc de fin est proposé en issue P4 au registre de l'orchestrateur ; son numéro sera connu à l'ouverture). **Boucle close** : P1 0/0/0/3 (L-1 relâchement de l'E2E 99-2 accepté par le coordinateur, C-11-D5 ; L-2 corrigé ; L-3 en issue) → P2c 0/0/0/1. Statut `done`.
