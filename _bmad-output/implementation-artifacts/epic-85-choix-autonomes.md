# Epic 85 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous suivent la conception de la TVA opposable et les décisions du décideur TVA ; les questions
produit sont tranchées comme le dirait la conception, et le développement suit la décision écrite en attendant une
réponse éventuelle.

## Choix

- **C-0-1** (kickoff, 2026-12-10) — Branche `epic/tva-5-documents` partie de la tête de `epic/tva-4-depots`
  (`75f6a73c5`), Epic 84 en cours ; fiches seulement. La branche reprend la tête de `epic/tva-4-depots` (ou de la
  branche de release qui la contiendra) avant le premier développement, pour s'appuyer sur le gel des décomptes
  déposés (84-2) et la migration `20261211000001`. Motif : une seule charge lourde sur la station.
- **C-0-2** (kickoff) — **Une seule migration** pour tout l'epic (85-2), au lieu de trois (conception § 9.1 : 5.2, 5.3,
  5.5). Motif : principe 7 (toutes les valeurs déclarées dès la première migration) ; un squash, un `sha384`, une ligne
  d'audit ; précédent C-0-2 de l'Epic 84. Réversible avant la fusion de 85-2 seulement (P8).
- **C-0-3** (kickoff) — **Dix stories**, solde compris (85-1, 85-2, 85-3, 85-4a, 85-4b, 85-5, 85-6, 85-7a, 85-7b,
  85-8) : 5.1 → 85-1 ; schéma commun → 85-2 ; pied de document → 85-3 (calcul) et 85-6 (impression) ; 5.2 → 85-4a et
  85-4b ; 5.3 et 5.4 → 85-5 (diminutions codées : avoirs et soldes, mêmes règles d'héritage, mêmes dépôts) ; 5.5 →
  85-7a et 85-7b ; 5.6 → 85-8. Les points 1 à 5, 8 à 10 et 12 à 14 du plan des factures sont répartis dans ces
  stories ; 6, 7, 11 et 15 restent dehors.
- **C-0-4** (kickoff) — **Années non servies** : une facture, un avoir ou un solde daté d'une année en TDFN, en taux
  forfaitaire ou en contre-prestations reçues garde l'écriture actuelle (lignes sans code), avec l'avertissement
  `VAT_DOCUMENT_NOT_CODED` ; une date non assujettie aussi, sans avertissement (aucun code n'y est requis, les codes
  imposables y sont refusés). Motif : la conception confie ces cas aux stories 6.2 (Epic 86) et 7.1 (Epic 87) ; les
  refuser bloquerait des utilisateurs ; les coder en méthode effective écrirait des lignes de TVA que le contrôle de
  l'Epic 81 refuse en TDFN, et compterait la TVA à la date de la facture en reçu. Le formulaire et la concordance
  montrent ce qui reste à coder. Réversible : les Epics 86 et 87 remplacent la branche.
- **C-0-5** (kickoff) — `invoices.prices_include_vat` (conception § 1.6) **n'est pas créée** : la décision du
  2026-12-06 porte le type HT ou TTC sur l'article et sur chaque ligne (`price_type`), et la ligne garde le type
  saisi. `vat_years.prices_include_vat` garde son rôle de convention de saisie de l'année pour l'assistant de
  l'Epic 82 et devient le défaut de `supplier_invoices.prices_include_vat` (une facture fournisseur n'a pas
  d'article). Le type par défaut des articles neufs est un réglage de la société
  (`company_invoice_settings.default_product_price_type`, plan point 13).
- **C-0-6** (kickoff) — **Arrondi par taux, figé sur la pièce** : `invoices.vat_rounding` et `credit_notes.vat_rounding`
  (`per_line`, `per_rate`). Les pièces existantes restent `per_line` (DC7, arrondi par ligne) : leurs totaux sont
  dérivés des lignes à chaque lecture (`INVOICE_TTC_DERIVED_SQL`), et changer la règle pour elles changerait en silence
  le montant de factures émises, leur reste dû et leur QR. Les pièces créées après l'epic prennent `per_rate` (décision
  du 2026-12-06 : centime par taux, puis 5 centimes). Un avoir reprend la règle de sa facture (une contre-passation
  annule exactement).
- **C-0-7** (kickoff) — **Le type `gross` est déclaré, non servi** : il entre dans les contraintes de la migration
  (aucune migration en 8.3), mais l'article et la ligne le refusent (`400 PRICE_TYPE_NOT_SERVED`) et l'écran ne montre
  pas le sélecteur tant que la story 8.3 de l'Epic 88 n'est pas livrée. Motif : l'extraction de la TVA d'un prix TTC et
  sa répartition sur les bases, avec leur arrondi, sont à la story 8.3 (« ne pas dupliquer ») ; accepter `gross` sans
  ce calcul écrirait des montants faux. Précédent : `VAT_XML_SUBMISSION_TYPE_NOT_SERVED` (Epic 83, levé par l'Epic 84).
  Interface au fichier d'epic.
- **C-0-8** (kickoff) — **`VAT_CODE_REQUIRED` à la validation, non au brouillon** : un brouillon accepte une ligne sans
  code et reçoit le code proposé (saisi → article → compte, avec l'équivalence de méthode) ; la validation d'un document
  daté d'une année assujettie en méthode effective refuse toute ligne chiffrée encore sans code (une telle ligne ne
  compterait pas au décompte : certitude). Un taux à 0 % sans code est le cas ambigu de la conception (#394), traité de
  même. Motif : signaler au brouillon, ne refuser que ce qui fausserait le décompte.
- **C-0-9** (kickoff) — **Langue des mentions** : la décision « le PDF est dans la langue de la comptabilité » vise les
  PDF que Kesh établit pour la TVA (décompte, Epic 83, Q-2-1). La facture et l'avoir gardent leur langue de document
  (comportement existant : la facture se rend dans la langue du client, `issued_invoice_pdf.rs:150`, figée dans `pdf_language` ; l'avoir dans la langue de l'installation, issue tracée) et leurs mentions de TVA s'écrivent dans cette langue : une facture mêlant deux
  langues serait illisible pour son destinataire, et la mention est un élément de la facture (art. 26 LTVA). À
  signaler au décideur dans le rapport de l'epic ; réversible par une fiche (85-6).
- **C-0-10** (kickoff) — **#391 n'est pas fermée par l'epic** : le mainteneur l'a fermée par l'Epic 83 (2026-12-06) ;
  85-5 la cite (`refs #391`). **#1198** (correction de TVA d'un escompte ou d'une perte sur le compte de la vente),
  sortie de la 53-2 avec #525, est fermée par 85-1.
- **C-0-11** (kickoff) — **Numéro TVA du contact** : colonne neuve `contacts.vat_number` (numéro d'un autre pays, ou
  numéro TVA suisse écrit en entier), à côté de `ide_number` (IDE suisse, existant). Contrôle de forme seulement pour
  un numéro suisse (`CHE-…` avec suffixe TVA/MWST/IVA), libre sinon (majuscules, sans espaces) ; aucune vérification
  VIES (plan point 2 : plus tard). Recopié sur la facture à la validation (`customer_vat_number`), avec le pays
  (`supply_country`, tiré du pays du contact, ou de l'adresse de livraison si Kesh en porte une — à vérifier à la
  fiche).
- **C-0-12** (kickoff) — **Plafond du solde : 3 issues** ; liste des issues peu coûteuses demandée au mainteneur.

- **C-0-13** (reprise, 2026-12-10) — Points des Epics 86, 87, 88 et TVA-4b intégrés (fichier
  `a-reprendre-epic-85.md` du dossier de travail) : colonne `price_display` posée par 85-2 pour la story 8.3 ; prédicat
  unique « année servie en documents codés » défini par 85-4a ; partage avec l'Epic 86 (TDFN par 86-4a) — **complète
  C-0-4** : la branche « année non servie » de l'Epic 85 cède la place à 86-4a pour la TDFN et le taux forfaitaire, et à
  87-1a pour le reçu, par ce seul prédicat. Décisions du mainteneur du 2026-12-10 : taux écrits « 8,1 % » en français ;
  règle d'interface (panneau de la page pour un formulaire de quatre champs ou plus).

- **C-0-14** (fin de préparation) — Écriture des taux alignée sur la release des Epics 81 à 83 (décision du
  coordinateur) : `formatSwissRate` au frontend, « % » par le gabarit de chaque locale, `format_vat_rate` au serveur et
  au PDF rendant les mêmes chaînes ; un PDF figé n'est jamais réécrit. Remplace Q-4b-2, C-4b-12, C-4a-23, C-6-12 et
  C-7a-18 dans leur forme antérieure. Le message de `VAT_RATE_NOT_VALID_AT_DATE` reste celui de la release (statu quo,
  issue à ouvrir). 85-3 : P9 accordée par dérogation au plafond de huit (HIGH de la P8) ; MEDIUM corrigé, recontrôle à
  l'étape 0.
  *(Annoté le 2026-12-17, story 85-9, refs #2053.)* **Décision du mainteneur sur #2053** : une espace précède « % »
  dans les quatre langues — « 8,1 % » en fr-CH, « 8.1 % » en de-CH, it-CH et en-CH ; la forme ci-dessus, reprise de
  la release, collait le signe en italien et en anglais (« 8.1% »). **Forme retenue par 85-9** : l'espace
  **ordinaire** (U+0020) partout — gabarits des catalogues `{ $rate } %`, `format_vat_rate`, octet 0x20 au flux du PDF.
  Pas d'espace insécable : le PDF de facture ne coupe jamais un texte qui porte un taux (cellule de colonne, libellés
  du pied tronqués, mentions sans taux), un U+00A0 imprimé serait retiré par `lopdf` et collerait le signe ; l'insécable
  n'a de rôle que comme marqueur interne de la coupe des lignes du formulaire de TVA, propre à l'Epic 104. Aucune
  constante `INSECABLE` ni exemption cp1252 de plus dans `kesh-qrbill`. **Alignement sur l'Epic 104** : même caractère
  et même flux que ses catalogues et son PDF ; les clés communes portent le même texte, les trois
  `error-vat-rate-not-valid-*` comprises depuis la revue de code P1 de 85-9 : le gabarit porte `{ $rates } %` et le
  serveur n'écrit que le nombre (`taux_court` dans `vat_rate_not_valid_at_date_response`, `locale_de_l_installation`,
  texte de 104 repris tel quel) — de 85-4b à cette revue, le serveur écrivait « % » par `format_vat_rate` et ces
  gabarits n'en portaient pas, ce qui aurait rendu « 8,1 % % » ou « 8,1 » à une fusion qui mêle les deux côtés. Tests
  qui rougissent sur l'un et l'autre : `les_refus_de_taux_hors_vigueur_portent_un_seul_pourcent`
  (`kesh-api/tests/vat_codes_libelles.rs`, message rendu dans les quatre langues) et
  `taux-hors-date-quatre-langues.test.ts` (écran). Au manuel, l'espace avant `\%` est l'insécable LaTeX `~`, comme chez
  104 (`14ec8fe74`). Les deux sites de `main` qui
  collaient encore le signe (`<option>{v}%</option>` d'`InvoiceForm.svelte`, déjà remplacé par `libelleTaux` en 85-4b ;
  `TVA {p.vatRate}%` de `ProductPicker.svelte`) passent par le formateur unique (complément de 85-9, décision du
  coordinateur). **Règle de fusion** : à la reprise de `main`, pour les clés `product-vat-*-2018`, que l'Epic 104
  garde écrites en dur (« 7.70 % »), le gabarit de 85-4b (`{ $rate } %`) l'emporte ; pour `errors.rs` et les trois
  `error-vat-rate-not-valid-*`, les deux côtés sont identiques (une seule copie) ; pour `vat-rates-at-date.svelte.ts`,
  la version de 85-4b l'emporte (`libelleTauxHorsDate(taux, dateIso, locale)` : le nombre par `formatSwissRate`, pendant
  frontend de `taux_court`, le « % » par le gabarit, commun aux deux branches) — 104 y passe le taux brut du
  formulaire, sans « % » de plus.

- **C-0-15** (orchestrateur, sur instruction du coordinateur, 2026-12-10 ; E86-21) — **L'équivalence de méthode
  s'applique aussi au rang « article »** de `proposer_code` (85-4a C-4a-9 révisé) : un article au code réduit ne doit
  pas tomber, en TDFN ou en taux forfaitaire, sur le défaut du compte au taux normal (taux légal faux sur la facture,
  sans signe). Les entrées E86-12 à E86-28 et 87/88 n° 12 à 18 de `a-reprendre-epic-85.md` sont intégrées par une passe
  par fiche, hors plafond (décision du coordinateur). E86-17 est sans objet (alignement des taux, C-0-14) ; E86-24 se
  lit « `formatSwissRate` à l'écran, `format_vat_rate` au serveur » ; E86-16 est sans effet ici (l'Epic 85 ne crée pas
  de code de vente).
- **C-0-16** (orchestrateur, sur instruction du coordinateur, 2026-12-11 ; constat de l'Epic 104) — **Cible cargo
  partagée : quel gate fait foi.** Une cible commune à plusieurs worktrees peut lier un gate aux crates compilées
  depuis un autre worktree (relevé dans l'Epic 85 par l'agent de 85-2 : clippy et nextest de 85-2 liés aux crates de
  85-1). Depuis ce constat, les scripts de gate de l'epic appellent `cible_propre` sous le verrou lourd : changement de
  worktree ⇒ `cargo clean -p` des crates du workspace, puis sources touchées (fonction `fraicheur` de l'Epic 104,
  reprise le même jour). Gates de story antérieurs au correctif : ceux de 85-1 et de 85-2 joués en parallèle (un vert
  a pu porter sur le code de l'autre ; une mutation rouge, elle, reste probante). Gate qui fait foi : la nextest
  complète jouée **dans le worktree de l'epic** après chaque fusion — `integ-12` (85-1 et 85-2, 8856/8856) et
  `integ-123` (85-3, tête 0f70bb996, 8874/8874, 29 ignorés ; ses onze crates recompilées depuis `e85-epic`, relevé au
  journal) ; la tête actuelle n'en diffère que par `sprint-status.yaml`, d'où aucun rejeu. Les gates de fin d'epic,
  joués dans ce worktree, restent le filet final.
- **C-0-17** (orchestrateur, sur décision du décideur TVA transmise par le coordinateur, 2026-12-13 ; M3 de la revue P1 de
  85-7a) — **Un code d'achat « sans impôt préalable » entre au jeu suisse.** Hors champ : aucune TVA, aucune base
  déclarée, aucun chiffre du formulaire. Toute ligne d'achat d'une année servie reste codée ; **aucune exemption** des
  lignes à taux 0 ; l'utilisateur choisit sciemment entre « sans TVA » et « acquisition », et un fournisseur étranger
  appelle un avertissement qui demande de vérifier l'impôt sur les acquisitions. **Placé dans 85-7a**, au lot de
  remédiation de la revue P2 (serveur : jeu, installation, démonstration, proposition, avertissement, i18n, manuel,
  API) ; l'écran suit en 85-7b. **Voie de schéma** : le jeu vit dans `JEU_SUISSE` (`kesh-core`), installé par le dépôt
  des codes ; aucune version publiée ne porte encore ce jeu (release des Epics 81-83 non publiée). Si une contrainte
  de la base refuse le code, la correction se fait par **une migration de plus**, jamais en modifiant
  `20261216000001_vat_documents` déjà appliquée sur les bases de dev (P8). Le développement relève au code laquelle
  des deux voies vaut et l'écrit ici.
  **Relevé (développement, lot P2 de 85-7a) : aucune migration.** La base admet le code tel quel — genre `purchase`,
  `form_box` et `rate_category` nuls : `chk_vat_codes_kind` admet `purchase`, `chk_vat_codes_form_box CHECK (form_box
  IS NULL OR form_box BETWEEN 100 AND 999)` et `chk_vat_codes_rate_category CHECK (rate_category IS NULL OR …)`
  (`20261203000001_vat_codes.sql`, l. 67-71 ; aucune migration suivante ne les resserre, `20261205000002` n'ajoute
  que la juridiction). Seule la règle du cœur le refusait : `valider_code` rendait `FormBoxRequired(Purchase)` parce
  que `chiffre_facultatif` ne valait que pour `sale` ; elle admet désormais `(purchase, aucun chiffre)` à catégorie
  **interdite** (`categorie_exigee`, `(Purchase, None) => Some(false)`), avec son miroir de l'écran
  (`vat-codes.rules.ts`, garde G31). Le code, `SANSIP`, est reconnu par ses attributs (genre, catégorie et chiffre
  absents, juridiction suisse : `est_sans_impot_prealable`), jamais par son nom ; il n'exige pas l'assujettissement
  (`exige_l_assujettissement` : un achat sans catégorie ne déduit rien).
  **Confirmé par le coordinateur (2026-12-13)** : juste du point de vue comptable — le code ne déduit rien, il n'a pas
  à exiger l'assujettissement. La fixture d'écran `jeu-suisse.test-helper.ts` (29 codes) passe à 85-7b, sans issue.
- **C-6b-12** (développement de 85-6b1, étape 0, 2026-12-16) — **Horodatage de la seconde migration de l'epic :
  `20261217000001_invoice_reverse_charge`, gardé.** Relevé au code : `origin/main` s'arrête à `20261212000001` ; sur
  les branches locales et distantes (`git branch -a`, `git ls-tree` de `crates/kesh-db/migrations/` pour chacune),
  aucune migration postérieure à `20261214000001` sauf `20261215000001_vat_return_payment` (`epic/104-comptabiliser`) ;
  aucun fichier d'epic de `_bmad-output/planning-artifacts/` d'aucune branche ne réserve `20261217`. L'ordre avec
  `20261216000001` (Epic 87) et `20261218000001` (Epic 86) se contrôle à l'intégration.
- **C-5-21** (remédiation de la revue de code P1 de 85-5, H1, sur décision du coordinateur du 2026-12-14 : défaut
  comptable corrigé dans l'epic ; rouvre Q-5-2 de 85-5) — **La part sans TVA d'un solde codé atteint le formulaire.**
  Le solde (escompte, perte) d'une facture et d'une vente codées écrit, pour chaque code sans TVA (code de vente sans
  catégorie de taux ou à taux nul : exportation, prestation à l'étranger, exclue — lu par ses attributs, jamais par son
  nom), une **ligne de base codée au débit du compte de la nature** (code de la vente, rôle `base`, un groupe par code
  propre à l'écriture du solde, montant = base de la part au prorata), prélevée sur le débit de la nature. Le formulaire
  la compte (`vat_form.rs`, chiffres non imposables : 200 et le chiffre du code, signe de la ligne) dans la période du
  solde. **Condition** : le compte de la nature n'est pas une charge (un code de vente au débit d'une charge est refusé,
  `VAT_SALE_CODE_ON_EXPENSE_DEBIT`) ; pour une nature de type charge, la part n'est pas reportée et l'avertissement
  `untaxed_part` reste (texte sans chiffre en dur). Alternative écartée : une paire débit codé / crédit non codé sur le
  compte de produit de la vente (deux lignes de plus, un compte que le solde ne mouvementait pas). Réversible : la forme
  ne change que l'écriture du solde neuf ; les soldes existants restent tels quels.

- **C-8a-10** (coordinateur, 2026-12-16) — **85-8a est découpée en 85-8a1 et 85-8a2.** 85-8a1 : partie C (avertissement
  `VAT_PURCHASE_CODE_ON_REVENUE` sur chaque chemin) **et** le correctif de l'avoir et du solde qui recopient un code
  d'achat (« SANSIP hérité », finding M1 de la validation P1 de 85-8b) — **priorité** (défaut comptable) ; 85-8b ne
  garde que ses tests T-2 et T-3, qui doivent passer verts sans `#[ignore]` avant que l'epic passe `ready-for-release`.
  85-8a2 : parties A (repli du rappel) et B (`offert_a_la_methode` pour tout genre), sans écran. La dérogation à la règle
  de splitting de 85-8a disparaît ; chaque fiche déclare ses modules (au plus cinq) ; si le correctif ou la partie C
  pousse 85-8a1 au-delà, on le dit au rapport sans redécouper. Ordre : 85-8a1, 85-8a2, 85-8b. Fiche mère `split`.
- **Q-8a-3 — tranchée par le coordinateur le 2026-12-16 : avertir, ne pas refuser** (principe 8 de l'epic), reportée
  comme Q-8a1-1. Pour suffire au chiffre 200, l'avertissement (a) s'affiche à la saisie à l'écran, est retenu à l'audit
  et repris dans la liste des avertissements du décompte ; (b) dit l'effet en clair (« cette vente ne sera pas comptée
  au chiffre 200 », quatre locales) ; (c) est signalé par le décompte sur sa période. Chaque condition est un critère
  testable de 85-8a1. **Conséquence (C-8a1-3)** : l'avoir et le solde ne recopient plus un code d'achat, ils replient
  avec un avertissement signalé — le choix C-8a-8 de 85-8a (héritage avec transmission de l'avertissement) est remplacé.
  *Annotation du 2026-12-16 (revue de code P1 de 85-8a1, L1, décision du coordinateur, option b)* : le texte de (b)
  devient neutre, au débit comme au crédit — « ce montant ne sera pas pris en compte au chiffre 200 ; un code
  d'acquisition modifie en outre la base des acquisitions (chiffres 382/383) » (C-8a1-13, annotation du même jour).
- **Q-8a-1 — tranchée par le coordinateur le 2026-12-16 : oui, avec une garde**, reportée comme Q-8a2-1. En dernier
  recours, les conditions de paiement de la facture d'origine peuvent disparaître d'un rappel ; le montant dû, le
  nouveau délai du rappel, les frais et la section de paiement ne disparaissent jamais ; un test le prouve (AC-9 de
  85-8a2).
- **M-2 (décision du décideur TVA relayée par le coordinateur, 2026-12-16)** — la concordance des bases ne relève pas
  une ligne de base codée manquante : issue P2 avec la liste des cas légitimes (déjà au registre des issues), ouverte
  par l'orchestrateur à la PR de l'epic ; rien dans les fiches au-delà du renvoi (AC-12 de 85-8a1, C-8a1-1).
- **Notes périmées corrigées par annotation datée (2026-12-16, validation P1 de 85-8b)** — 85-7a : « trente » codes
  (l. 639 et 808), le jeu en compte trente et un ; 85-3 : en-tête `review` alors que la story est `done`. Aucune
  entrée passée réécrite.
- **C-0-18** (coordinateur, 2026-12-18, avant la reprise de `main` v0.27.0) — **La migration de 85-2 est renommée
  `20261216000001_vat_documents.sql`** (ancien nom `20261214000001_vat_documents.sql`). La v0.27.0 a publié
  `20261215000001_vat_return_payment.sql` (Epic 104) : sous son ancien nom, la migration de 85-2 aurait été appliquée
  hors d'ordre en production. Permis par P8 : aucune version publiée ne la porte, seules les bases de développement de
  l'Epic 85 l'ont appliquée (`kesh_e85*` supprimées le même jour, recréées par les scripts). Contenu gardé à l'octet
  (checksum inchangé) ; le SQL de retour en tête du fichier cite encore l'ancienne version dans son `DELETE`, ce que
  dit la ligne d'audit. L'horodatage `20261216000001` est libre : l'Epic 87, qui l'avait réservé, a pris
  `20261219000001`. Les relevés datés de ce registre (C-6b-12) et des fiches gardent l'ancien nom ; les phrases
  vivantes portent le nouveau. Les Epics 86 et 87 reçoivent le renommage par leur reprise de l'Epic 85 et recréent
  alors leurs bases. Alternatives : garder l'ancien nom (refusé : ordre d'application faux) ; un horodatage plus
  tardif (inutile, `20261216000001` suffit et reste avant `20261217000001` de 85-6b1). Réversible jusqu'à publication.
  *(Annoté le 2026-12-18, même décision P8 : le SQL de retour en tête de la migration cite désormais
  `20261216000001` ; empreinte reportée dans `migrations.sha384`. La phrase « cite encore l'ancienne version » ci-dessus
  est un relevé daté.)*

## Questions produit

*(Aucune au kickoff : les points ouverts sont tranchés ci-dessus ou par les décisions rappelées au fichier d'epic. Les
fiches ajoutent les leurs, numérotées `Q-<story>-<k>`.)*

- **C-3-16 — tranchée par le coordinateur le 2026-12-11 : retenu.** Une ligne « TVA x % : 0.00 » disparaît du pied
  quand toutes les lignes de ce taux valent zéro (comportement livré par 85-3, signalé dans `docs/api-external.md`).
  **Exception** : la mention légale qu'appelle le code d'une ligne (exportation, prestation à l'étranger, exclue)
  reste imprimée, comme le prévoit 85-6 ; elle ne dépend pas de la présence d'une ligne de TVA au pied.

## Choix et questions des fiches (index recompté le 2026-12-10 après l'intégration des Epics 86, 87 et 88 ; la fiche fait foi)

- `85-1-avoir-solde-compte-de-la-vente.md` : C-1-1, C-1-2, C-1-3, C-1-4, C-1-5, C-1-6, C-1-7, C-1-8, C-1-9, C-1-10, C-1-11, C-1-12, C-1-13, Q-1-1
- `85-2-documents-codes-schema.md` : C-2-1, C-2-2, C-2-3, C-2-4, C-2-5, C-2-6, C-2-7, C-2-8, C-2-9, Q-2-1
- `85-3-pied-de-document-calcul.md` : C-3-1, C-3-2, C-3-3, C-3-4, C-3-5, C-3-6, C-3-7, C-3-8, C-3-9, C-3-10, C-3-11, C-3-12, C-3-13, C-3-14
- `85-4a-articles-factures-codes-serveur.md` : C-4a-1, C-4a-2, C-4a-3, C-4a-4, C-4a-5, C-4a-6, C-4a-7, C-4a-8, C-4a-9, C-4a-10, C-4a-11, C-4a-12, C-4a-13, C-4a-14, C-4a-15, C-4a-16, C-4a-17, C-4a-18, C-4a-19, C-4a-20, C-4a-21, C-4a-22, C-4a-23, C-4a-24, C-4a-26, Q-4a-p7-1, C-4a-25, Q-4a-1, Q-4a-2, C-4a-27, C-4a-28, C-4a-29, C-4a-30, Q-4a-3 (tranchée par le coordinateur le 2026-12-12 : un compte de TVA due désigné sans rôle `VatPayable` donne `400 DESIGNATED_ACCOUNT_WRONG_TYPE` en nommant le compte, non un 500 ; corrigé dans la story, avec un test)
- `85-4b-articles-factures-codes-ecran.md` : C-4b-1, C-4b-2, C-4b-3, C-4b-4, C-4b-5, C-4b-6, C-4b-7, C-4b-8, C-4b-9, C-4b-10, C-4b-11, C-4b-12, C-4b-13, C-4b-14, C-4b-15, C-4b-16, C-4b-17, Q-4b-1, Q-4b-2
- `85-5-diminutions-codees.md` : C-5-1, C-5-2, C-5-3, C-5-4, C-5-5, C-5-6, C-5-7, C-5-8, C-5-9, C-5-10, C-5-11, C-5-12, C-5-13, C-5-14, C-5-15, Q-5-1, Q-5-2
- `85-6-factures-avoirs-imprimes.md` : C-6-1, C-6-2, C-6-3, C-6-4, C-6-5, C-6-6, C-6-8, C-6-9, C-6-10, C-6-11, C-6-12, C-6-13, C-6-14, C-6-15, C-6-7, Q-6-1, Q-6-2, C-6-22 (le rendu ne refuse jamais une pièce validée ; rappel porté en 85-8), C-6-23 (« Total » sans taux positif)
- `85-6b1-autoliquidation-serveur.md` : C-6b-1 à C-6b-12 (communs avec 85-6b2 : C-6b-1, C-6b-6, C-6b-8, C-6b-10), C-6b1-1 à C-6b1-3, **C-6b1-4** (comparaison exacte du code pays ISO), **C-6b1-5** (avertissements de la case sans `line`, `details.case` ou `details.lines`), **C-6b1-6** (service `proposition_d_autoliquidation` pour le GET), **C-6b1-7** (règles du manuel R1527 à R1533), Q-6b-1 (oui, art. 196), Q-6b-2, Q-6b-3, Q-6b-4 (issue ViDA au registre), Q-6b1-1 (Monaco inclus, 28 codes)
- `85-6b2-autoliquidation-ecran.md` : C-6b2-1 à C-6b2-11 (voir la fiche)
- `85-7a-factures-fournisseur-codees-serveur.md` : C-7a-1, C-7a-2, C-7a-3, C-7a-4, C-7a-5, C-7a-6, C-7a-7, C-7a-8, C-7a-9, C-7a-10, C-7a-11, C-7a-12, C-7a-13, C-7a-14, C-7a-15, C-7a-16, C-7a-17, C-7a-18, C-7a-19, C-7a-20, C-7a-21, Q-7a-1, Q-7a-2, Q-7a-3, Q-7a-4
- `85-7b-factures-fournisseur-codees-ecran.md` : C-7b-1, C-7b-2, C-7b-3, C-7b-4, C-7b-5, C-7b-6, C-7b-7, C-7b-8, C-7b-9, Q-7b-1, Q-7b-2, C-7b-10, C-7b-11, C-7b-12, C-7b-13
- `85-8-solde.md` : C-8-1, C-8-2, C-8-3, C-8-4, C-8-5, C-8-6, C-8-7, C-8-8
- `85-8a-correctifs-code.md` (`split`, 2026-12-16) : C-8a-1 à C-8a-9, Q-8a-1 à Q-8a-3 — repris dans 85-8a1 et 85-8a2 (concordance en tête de la fiche mère)
- `85-8a1-code-achat-sur-vente.md` : C-8a1-1 à C-8a1-6, Q-8a1-1 (ex-Q-8a-3, tranchée : avertir), Q-8a1-2
- `85-8a2-rappel-et-methode.md` : C-8a2-1 à C-8a2-6, Q-8a2-1 (ex-Q-8a-1, tranchée : oui, avec une garde)

## Report de la revue de code P1 de 85-8b (2026-12-17) — entrées des fiches absentes du registre

Par union : les entrées `C-` et `Q-` déclarées par les fiches (`^- **C-…**`, `^- **Q-…**`) que le registre ne nommait
pas une à une (106, relevées au développement de 85-8b, AC-10 ; une plage « C-x-1 à C-x-n » de l'index ci-dessus ne
compte pas). Chacune sous sa fiche d'origine, qui fait foi pour son texte ; aucune entrée existante réécrite.

- `85-2-documents-codes-schema.md` : C-2-10, C-2-11, C-2-12, C-2-13, C-2-14 (rappelée par 85-4a)
- `85-3-pied-de-document-calcul.md` : C-3-15, C-3-17, C-3-18, C-3-19, C-3-20, C-3-21, C-3-22, C-3-23, C-3-24, C-3-25, C-3-26, C-3-27 (rappelée par 85-4a), C-3-28, C-3-29 (rappelée par 85-4a)
- `85-4b-articles-factures-codes-ecran.md` : C-4b-18, C-4b-19, C-4b-20, C-4b-21, C-4b-22, C-4b-23, C-4b-24, C-4b-25, C-4b-26, C-4b-27, C-4b-28, C-4b-29
- `85-5-diminutions-codees.md` : C-5-16, C-5-17, C-5-18, C-5-19, C-5-20, Q-5-3
- `85-6-factures-avoirs-imprimes.md` : C-6-16, C-6-17, C-6-18, C-6-19, C-6-20, C-6-21
- `85-6b1-autoliquidation-serveur.md` : C-6b-2 (commune avec 85-6b2), C-6b-3, C-6b-4, C-6b-5, C-6b-7, C-6b-9, C-6b-11, C-6b1-2
- `85-6b2-autoliquidation-ecran.md` : C-6b2-2, C-6b2-3, C-6b2-4, C-6b2-5, C-6b2-6, C-6b2-7, C-6b2-8, C-6b2-9, C-6b2-10, C-6b2-15
- `85-7b-factures-fournisseur-codees-ecran.md` : C-7b-14, C-7b-15, C-7b-16, C-7b-17, C-7b-18, C-7b-19, C-7b-20, Q-7b-3
- `85-8a-correctifs-code.md` (`split`) : C-8a-2, C-8a-3, C-8a-4, C-8a-5, C-8a-6, C-8a-7, Q-8a-2
- `85-8a1-code-achat-sur-vente.md` : C-8a1-2, C-8a1-4, C-8a1-5, C-8a1-7, C-8a1-8, C-8a1-9, C-8a1-10, C-8a1-11, C-8a1-12
- `85-8a2-rappel-et-methode.md` : C-8a2-2, C-8a2-3, C-8a2-4, C-8a2-5, C-8a2-7, Q-8a2-2
- `85-8b-solde.md` : C-8b-1, C-8b-2, C-8b-3, C-8b-4, C-8b-5, C-8b-6, C-8b-7, C-8b-8, C-8b-9, C-8b-10, C-8b-11, C-8b-12, Q-8b-1, Q-8b-2, Q-8b-3

Recompte (`LC_ALL=C`, 2026-12-17) : entrées déclarées par les fiches `85-*.md` (`grep -ohE '^- \*\*[CQ]-[0-9a-z]+-[0-9]+'`,
uniques) : 310 ; toutes nommées au registre après report (`comm -12` : 310 ; `comm -23`, fiches moins registre : 0) ;
report : 5 + 14 + 12 + 6 + 6 + 8 + 10 + 8 + 7 + 9 + 6 + 15 = 106 entrées, sans doublon dans cette section.

## Décisions de l'orchestrateur sur le correctif #2167 (2026-12-17) — à appliquer à la reprise de `main`

Le correctif #2167 (0.27.1, sans migration) code l'escompte et la perte d'un solde d'après l'écriture de vente
**recodée**, taux par taux (ligne de TVA au débit, base déclarée, même forme que 85-5). Il entre dans `main` avant
la reprise de l'Epic 85.

- **Q-2167-1 — tranchée (orchestrateur)** : la reprise **garde** le codage de #2167 pour une vente recodée **sans**
  lignes de document codées. **C-5-2 de 85-5 est amendée dans ce sens** (le repli « sans ligne de base codée » de
  85-5 ne reprend pas la main sur une vente recodée par l'Epic 82) : sinon #2167 reviendrait pour toutes les factures
  émises avant les documents codés. Les tests T1, T3, T6 et T8 de #2167 doivent passer dans la suite de l'Epic 85
  après la fusion.
- **Q-2167-2 — tranchée (orchestrateur)** : un solde daté d'une période déposée ne gagne **aucun refus neuf** dans
  85-5 ; il se replie comme #2167 (écriture non codée, solde réussi), en attendant l'Epic 109, où les refus des
  périodes déposées deviennent des avertissements.

Aucun code n'est changé avant la reprise ; la résolution se fait à la fusion avec `main`.

## Décision de l'orchestrateur sur l'espace avant « % » dans les PDF (2026-12-18)

- **C-9-ORCH-1 — option (a) : une seule règle (#2053, espace avant « % »), deux octets selon le PDF.** Le PDF de
  facture de l'Epic 85 (`kesh-qrbill`) écrit une espace ordinaire (0x20, fixée par un test) : il ne coupe jamais un
  texte qui porte un taux, et lopdf retirerait U+00A0 ; 0x20 y est juste. Le formulaire de TVA (`kesh-report`, Epic
  104) garde sa constante `INSECABLE` (U+00A0). L'unification éventuelle est proposée en issue P4.

## Décision du coordinateur à la reprise de `main` v0.27.0 (2026-12-18)

- **C-REPRISE-1 — deux fonctions distinctes, un seul jugement du rôle.** `controler_le_role_de_la_tva_due` (85-4a)
  et `usable_role_account` (Epic 104) restent séparées : la seconde cherche le compte qui porte un rôle, la première
  juge le compte désigné et refuse en le nommant. Le jugement du rôle lui-même reste unique
  (`role_du_compte_de_reglage`). Écart accepté par le coordinateur à la consigne « une seule fonction » (commit
  `77e2fdd33`).

- **C-REPRISE-2 (2026-12-18, décision du coordinateur) — AC-9-bis de 85-8a2 sans objet.** La reprise de `main`
  v0.27.0 a retenu le PDF paginé de `main` (fix-1374, #1374 ; 106-2, #1363) : une facture, un rappel ou un avoir a
  autant de pages qu'il en faut, et le seul refus du rendu est une ligne plus haute qu'une page (phrase de `main`). Le
  repli du bloc du rappel (85-8a2, C-6-22 appliquée au rappel) et le refus de capacité de 85-6 sont retirés par la
  fusion `841825d89` et **ne reviennent pas** ; aucun rappel ne se refuse plus faute de place, ce que l'AC-9-bis
  gardait. Fiche 85-8a2 annotée, historique non réécrit. Le pied codé, les mentions, l'autoliquidation, les numéros
  TVA et le pays de l'en-tête et l'écriture des taux au PDF reviennent dans la pagination par la story 85-11
  (`85-11-pied-code-pagination.md`, C-11-1 à C-11-9).
- **C-REPRISE-3 — le format compact du pied est retiré (décision de l'orchestrateur, 2026-12-18, confirmant C-11-4
  et Q-11-2 de 85-11).** La décision du décideur TVA du 2026-12-16 disait « compact pour l'instant, multipage plus
  tard » : le multipage de `main` (fix-1374, 106-2) existe désormais, donc **toute pièce prend le pied complet**, y
  compris les pièces anciennes non codées (mêmes montants). Les 27 tests de `pdf.rs` supprimés sans marque à la fusion
  sont rétablis, réécrits ou retirés chacun avec un motif écrit (tâche T1 de 85-11) ; un retrait sans motif est un
  finding.
- **C-REPRISE-4 — Q-11-4 tranchée par le coordinateur (2026-12-18) : angle mort accepté.** Un bloc de fin de plus de
  239 mm (plus de 28 taux environ) ne tient sur aucune page : le rendu échoue en `PdfGeneration`. Aucun refus neuf à la
  validation : la Suisse a trois taux en vigueur et quelques anciens, le cas est irréaliste. Les tests des deux côtés
  de la borne restent (fiche 85-11).
  *(Annoté le 2026-12-18, validation P3 de 85-11 : la borne de 239 mm correspond à une trentaine de taux — 33 pour la
  composition la plus haute (cinq mentions, rappel de quatre lignes, conditions de six lignes) — et non « 28 environ ».
  La décision ne change pas.)*
