# Epic 83 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-1** (ébauche) — La story 3.5 de la conception (« XML eCH-0217 2.0.0 ») est découpée en **83-5a** (la crate
  pure `kesh-vat`) et **83-5b** (la route `…/xml`). Motif : la route lit le formulaire calculé par la 3.1, qui
  dépend du modèle de TVA-1 ; la crate n'en dépend pas et peut partir tôt. Alternative : attendre TVA-1 pour toute la
  story ; écartée, la crate est indépendante. Réversible : la 3.5b reste au registre.
- **C-0-2** (ébauche) — Les commits de la 3.5a ne citent aucune issue : la conception n'en rattache aucune à la 3.5
  (colonne *Issues* : « — »). Le mainteneur pourra en ouvrir une ; les commits suivants la citeront en `refs`.
- **C-5a-1** (fiche) — `kesh-vat` n'est pas publiable (`publish = false`) : la conception la dit « comme
  `kesh-core` », non publié. Pas de `cargo publish --dry-run`, `ci.yml` inchangé. Alternative : la rendre publiable
  comme `kesh-import` ; écartée faute de demande. Réversible : la crate n'a aucune dépendance.
- **C-5a-2** (fiche) — Le « contact » demandé n'a pas d'élément dans eCH-0217 2.0.0 : seul `organisationName` (nom du
  registre IDE) entre dans le fichier ; le contact reste dans Kesh. Réversible si une version future de la norme
  l'ajoute.
- **C-5a-3** (fiche) — Licence des XSD non tranchée : ni les XSD ni l'exemple officiel ne sont versionnés ; les tests
  qui les lisent sont `#[ignore]` et prennent leur répertoire dans `KESH_ECH0217_DIR` ; ils se jouent au gate local
  et se consignent au journal. Réversible dès la réponse du mainteneur (copier les fichiers, retirer `#[ignore]`,
  ajouter le pas à la CI).
- **C-5a-4** (fiche) — Plusieurs lignes 383 de taux différents s'agrègent en une ligne au taux le plus élevé, base
  recalculée depuis l'impôt exact (écart inférieur au centime), avec un avertissement ; le prototype refusait. La
  conception demande l'agrégation sans dire comment. Réversible : une fonction.
- **C-5a-5** (validation P2, revue P1) — TVA-0006 sur un 500 fourni se contrôle sur les **seules lignes écrites**
  (ligne 383 agrégée), arrondi commercial au centime ou aux 5 centimes inférieurs ; un montant juste seulement sur
  les lignes d'origine est refusé. Hypothèse : c'est ce que l'AFC recalcule (norme § 6.2.2, § 7.5), non constaté
  au portail. Alternative écartée : admettre les deux calculs (plus lâche que l'AFC). Réversible : une ligne.
- **C-5a-6** (validation P1, P2) — TVA-0005 ne compte pas les acquisitions (texte du contrôle § 7.5, contre le
  tableau 27) : constante `TVA_0005_COUNTS_ACQUISITIONS = false`, point non confirmé.
- **C-5a-7** (revue P1, P2) — Les valeurs de l'exemple officiel ne vivent que dans les tests ignorés
  (`tests/xsd.rs`) ; les tests de CI emploient des valeurs inventées. Réversible dès la réponse sur la licence.
- **C-5a-8** (revue P3) — Limite acceptée : une ligne 383 d'entrée hors borne, agrégée avec une autre au même taux,
  est refusée deux fois (en entrée et en ligne écrite) ; sans effet sur l'acceptation.

- **C-0-3** (kickoff, 2026-12-06) — Stories restantes reprises de la conception (§ 12, TVA-3) et adaptées à ce
  qu'a construit l'Epic 81 : 83-1 (calcul et route `…/form`), 83-2 (écran, PDF, CSV, ancien rapport remplacé),
  83-3 (concordance), 83-4 (corrections 410/415/420 et part déductible), 83-5b (route `…/xml`), 83-6 (manuel et
  solde). La conception n'avait pas de story « manuel » : elle est jointe au solde, chaque story tenant son propre
  passage du manuel. Plafond de la story de solde : 3 issues. Réversible : le découpage préventif peut encore
  scinder une fiche (borne de l'epic : dix stories).
- **C-0-4** (kickoff) — Rattachement des issues selon la décision du mainteneur du 2026-12-06 : 83-1 ferme #390,
  #391 et #1605 (le formulaire lu au grand livre retire toute lecture du statut des documents ; la diminution de
  contre-prestation compte dans la période de son écriture) ; 83-3 ferme #392 ; 83-4 cite #393 (fermeture
  partielle : la scission à la saisie et les corrections au formulaire ; les factures fournisseur codées restent à
  l'Epic 85). Les commits portent `refs` ; la PR portera les `closes`.
- **C-0-5** (kickoff) — Les commentaires de code de `kesh-vat` gardent « fiche tva3-5a » (comme l'Epic 81 a gardé
  « tva1-… » dans son code) : la fiche renommée le dit en tête. Réversible : renvois textuels.
- **C-0-6** (découpage de 83-1, 2026-12-06) — La story 83-1 est découpée en **83-1a** (formulaire effectif, calcul
  pur : `kesh-core`, `kesh-vat` en dépendance sans modification ; périodes, motifs, fonction pure et types, tests purs
  et de propriété) et **83-1b** (lecture et routes : `kesh-db` — lignes codées, lecture historique des taux
  `PorteeTaux::Historique` —, `kesh-api` — service `formulaire_tva`, routes `…/vat-periods/{year}` et `…/form`, trace —
  et `docs/api-external.md` ; tests `kesh-db` et e2e). Motif : signal de la validation P2 (un MEDIUM recyclé de la
  remédiation P1, et la taille : dix-huit AC, une passe complète ne couvrait plus tout). Coupure par crate, sans cycle :
  83-1b dépend de 83-1a, dont la fiche fixe le contrat (types et fonctions publics). Rattachement : 83-1b porte les
  `closes #390, #391, #1605` de la PR et les notes de version ; 83-1a les cite en `refs`. Les choix C-1-1 à C-1-24 et
  les questions Q-1-* gardent leurs numéros, répartis entre les filles. Alternative écartée : garder une seule story
  (passe P3 sur une fiche que les passes ne couvrent plus en entier). Réversible : les filles se refondent tant
  qu'aucune n'est développée. Remplace C-1-14 (annoté).

- **C-1-1** (fiche 83-1) — Le `:period` de la route est un **entier 1-based dans la périodicité de l'année** (1-12,
  1-4, 1-2, 1) ; une route de liste `GET /api/v1/vat-periods/{year}` rend les périodes, leurs bornes et leur état,
  pour que 83-2 ne recalcule rien. Alternatives : jetons `Q1`/`M03` (redondants avec la périodicité réglée) ; pas
  de liste (l'écran recalculerait). Réversible : forme d'URL, avant toute publication.
- **C-1-2** (fiche 83-1) — Les bornes d'une période se ramènent au premier et au dernier jour couverts par les
  inscriptions suisses (début ou fin d'assujettissement en cours de période) ; aucune couverture → période non
  disponible. Alternative : bornes calendaires toujours ; écartée (le XML porte les bornes de l'assujettissement).
  Réversible : une fonction.
- **C-1-3** (fiche 83-1) — Année non réglée, non assujettie, en TDFN, en taux forfaitaire ou en contre-prestations
  reçues : **refus nommé** `409 VAT_FORM_UNAVAILABLE` avec `reason`, non un formulaire vide (qui se lirait « rien à
  déclarer »). Réversible.
- **C-1-4** (fiche 83-1) — Règle des bases de vente : chiffres imposables (3xx) et 205 : crédit → 200, débit → 235,
  net → 3xx ; chiffres 220, 221, 225, 230, 280 : net au 200 et au chiffre ; codes de chiffre 235 : (débit − crédit)
  au 235, net au 3xx de leur catégorie, rien au 200. Motif : l'invariant de TVA-0005 (299 = Σ bases 3xx), testé en
  propriété ; la règle de la conception (« 235 = bases au débit des codes de vente ») le romprait pour une
  diminution d'exportation. Question Q-1-3.
- **C-1-5** (fiche 83-1) — Le 200 ne compte pas les codes `outside` (900, 910) : la conception écrit « codes `sale`
  et `outside` » mais n'énumère que des chiffres de vente, et le formulaire de l'AFC tient 900/910 à part.
- **C-1-6** (fiche 83-1) — `vat_base_amount` (positive) se signe par le côté de sa ligne de TVA et compte comme une
  base de cette ligne, avec ou sans ligne de base dans le groupe (81-4b admet les deux). *(Annoté le 2026-12-06,
  validation P2 de la fiche : « avec ou sans ligne de base » est remplacé par C-1-20 — seulement sans.)*
- **C-1-7** (fiche 83-1) — Acquisitions : ligne `tax` côté TVA due → 38x (impôt, base déclarée) ; côté impôt
  préalable → constante `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (400, à confirmer, Q-1-4), base déclarée ignorée ; la
  route rend une ligne par (chiffre, taux), **non agrégée** ; l'agrégation 383 et son avertissement restent à 83-5b
  (`merge_acquisitions`).
- **C-1-8** (fiche 83-1) — Une ligne dont le chiffre ne se résout pas, dont la catégorie n'a pas de taux à la date,
  ou qui porte une TVA sur un code sans taux n'est comptée nulle part : avertissement nommé, ligne listée sans
  contribution. Alternative : refus du formulaire ; écartée (la concordance 83-3 relève l'écart).
- **C-1-9** (fiche 83-1) — Taux par `find_for_category_at_date` (seul accès, #395), mémoïsé par (catégorie, date) ;
  pas de lecture groupée. Coût borné par le nombre de dates distinctes ; optimisable sans changer le résultat.
  *(Annoté le 2026-12-06 : la lecture se fait par `find_for_category_at_date_historique`, sans filtre `active` —
  C-1-17 (validation P1), C-1-21 (validation P2).)*
- **C-1-10** (fiche 83-1) — L'arrondi de 500/510 (`payableRounded`) se calcule une fois, dans `kesh-core`, par
  `kesh_vat::tax::round` : `kesh-core` dépend de `kesh-vat` (crate pure, sans dépendance). Alternative : arrondi
  recopié ; écartée (DRY).
- **C-1-11** (fiche 83-1) — « Provisoire » : période dont le dernier jour est postérieur ou égal à aujourd'hui
  (Zurich, horloge injectable) ; une période future est servie, provisoire et vide.
- **C-1-12** (fiche 83-1) — Trace `report.generated`, `report_type` `vat-form`, détails `year`, `period`,
  `period_start`, `period_end`, sans `fiscal_year_id` (variante neuve de `DetailsTrace`) ; la liste des périodes
  n'est pas tracée (lecture de réglage).
- **C-1-13** (fiche 83-1) — Exigences = celles du rapport de TVA (tous rôles, clés d'API) ; pas d'outil MCP
  (question 11 de la conception, non tranchée).
- **C-1-14** (fiche 83-1) — Pas de découpage : trois crates (`kesh-core`, `kesh-db`, `kesh-api`) et `docs/`.
  *(Annoté le 2026-12-06, validation P2 : signal de découpage déclaré — recyclage d'une remédiation P1 et taille ;
  découpage recommandé en 83-1a (`kesh-core`) / 83-1b (`kesh-db`, routes, documentation), décision à l'orchestrateur.)*
- **C-1-15** (fiche 83-1) — 410 = débit − crédit ; 415 et 420 = crédit − débit, des lignes `tax` des codes
  `correction` (sens en constantes nommées, à confirmer) ; motif et part déductible au formulaire : 83-4.
- **C-1-16** (fiche 83-1) — L'ancienne route `GET /api/v1/reports/vat` et son export restent servis dans 83-1 ;
  leur retrait et le ⚠️ des notes de version sont dans 83-2.
- **C-1-17** (fiche 83-1, validation P1) — Le taux d'une ligne se lit **sans filtre `active`**
  (`find_for_category_at_date_historique`) : un taux désactivé depuis n'efface pas les lignes passées du décompte.
  Alternative écartée : `find_for_category_at_date` (prédicat de validation d'un document). Réversible.
- **C-1-18** (fiche 83-1, validation P1) — Une ligne ne compte que si la date de son écriture est couverte par une
  inscription suisse ; la lecture porte sur la période calendaire, la fonction pure juge ; une ligne `tax` hors
  inscription → avertissement bloquant. Alternative écartée : lire entre les bornes assujetties.
- **C-1-19** (fiche 83-1, validation P1) — Inventaire des non-résolus : toute ligne `CH` en période a une
  contribution, une exemption de liste close ou un avertissement ; ceux qui laissent une ligne non comptée sont
  `blocking`, et 83-5b refuse le XML d'un formulaire qui en porte.
- **C-1-20** (fiche 83-1, validation P2) — La base déclarée d'une ligne `tax` ne compte que si son groupe
  `(entry_id, vat_group)` ne porte aucune ligne `base` ; sinon ignorée, avertissement non bloquant
  `VAT_FORM_DECLARED_BASE_IGNORED` (conception § 1.3). Alternative écartée : la compter toujours (double base).
- **C-1-21** (fiche 83-1, validation P2) — La lecture historique est une variante `PorteeTaux::Historique` qui
  partage le fragment de dates et le corps de `find_for_category_at_date` : le prédicat daté reste écrit une fois.
- **C-1-22** (fiche 83-1, validation P2) — Seules les contributions par taux (3xx, 38x) lisent un taux ; impôt
  préalable, corrections, hors champ et ventes non imposables ne rendent jamais `VAT_RATE_MISSING_AT_DATE`.
- **C-1-23** (fiche 83-1, validation P2) — Les rapports intermédiaires sont servis par période de la périodicité ;
  pas de route d'intervalle libre (conception § 3.1 : « tout intervalle ») ; la fonction pure en admet un. Réversible.
- **C-1-24** (fiche 83-1, validation P2) — « Une inscription couvre ce jour » s'extrait de `statut_a_la_date` en une
  fonction partagée ; `year_not_set` et `not_registered` reprennent les chaînes de `MotifNonAssujetti`.
- **C-1a-1** (fiche 83-1a, validation P3) — Les contrôles de méthode, de mode et de couverture sont une fonction pure
  de `kesh-core` (`motif_d_indisponibilite`), appelée par 83-1b pour la route et la liste ; `calculer_formulaire`
  garde sa signature infaillible et en suppose la précondition. Alternative : `Result<FormulaireTva, Motif…>`
  (signature citée par quatre fiches changée). Réversible.
- **C-1a-2** (fiche 83-1a, validation P3) — Une ligne dont le code est absent de `codes` rend
  `VAT_FORM_BOX_UNRESOLVED` bloquant et reste listée sans contribution.
- **C-1a-3** (fiche 83-1a, validation P3) — Un code `sale` de chiffre 205 ou 235 dont le 3xx dérivé ne se résout pas
  n'est compté nulle part (sinon 299 ≠ Σ 3xx).
- **C-1a-4** (fiche 83-1a, validation P3) — Propriétés par générateur déterministe maison, graine fixe, au moins
  2000 jeux ; aucune dépendance de test.
- **C-1a-5** (fiche 83-1a, validation P3) — `plage_dans` se généralise de l'année à une période ; une seule
  définition du découpage d'une inscription.
- **C-1a-6** (fiche 83-1a, validation P3) — Une seule écriture des listes et des effets : `CHIFFRES_DU_FORMULAIRE`,
  constantes `CHIFFRE_*`, `CodeAvertissementFormulaire::ALL` et `est_bloquant`, `effet_sur_les_totaux`, importés par
  83-2a, 83-3a, 83-4a et 83-5b.
- **C-1a-7** (fiche 83-1a, validation P3) — `lineId` facultatif dans l'avertissement ; un `Overflow` de l'arrondi rend
  le solde exact et `VAT_FORM_BOX_UNRESOLVED` bloquant sans `lineId` (le XML est refusé).
- **C-1a-8** (fiche 83-1a, validation P3) — Les tests de `vat_form.rs` vivent dans `vat_form_tests.rs` ; la garde
  des numéros 3xx est un test.
- **C-1a-9** (fiches 83-1a et 83-1b, validation P4) — Le générateur des propriétés vit dans
  `vat_form_generateur.rs`, public sous `#[cfg(any(test, feature = "test-support"))]` (feature sans dépendance,
  patron `kesh-qrbill`), extensible ; 83-3a et 83-5b le réemploient. Alternative : module de test privé (recopié par
  chaque story aval). Réversible.
- **C-1a-10** (fiches 83-1a et 83-1b, validation P4) — Champs JSON `box` nommés `chiffre` en Rust
  (`serde(rename)`) ; code d'avertissement typé `CodeAvertissementFormulaire`, sérialisé par `as_str()`. Sans effet
  sur le JSON.
- **C-1a-11** (fiches 83-1a et 83-1b, validation P4) — `CodeDuFormulaire` porte le libellé du code (non lu par le
  calcul) pour le texte du 280 de 83-5b. Alternative : seconde lecture des codes par 83-5b. Réversible.
- **D-1b-1** (fiche 83-1b, validation P3) — 83-1b livre `formulaire_tva_et_entree`, son enveloppe `formulaire_tva`
  et le service tracé générique sur l'usage (deux bras de trace, `report_type` porté par la variante) ; aucune story
  aval ne les recrée. Réversible (refactor).
- **D-1b-2** (fiche 83-1b, validation P3) — Messages de `409 VAT_FORM_UNAVAILABLE` et `404 VAT_PERIOD_NOT_FOUND` en
  Fluent, quatre locales, un par `reason`. Alternative : texte français en dur. Réversible.
- **D-1b-3** (fiche 83-1b, validation P3) — Le numéro d'IDE n'entre pas dans `Inscription` ; 83-5b le lit à
  `load_for_company`. Sans effet sur 83-1b.
- **D-1b-4** (fiches 83-1a et 83-1b, validation P4) — Les taux du `TauxParDate` sont lus pour toute ligne dont le
  code porte une catégorie, tous genres (revient sur la restriction `sale`/`acquisition` de la P3) : 83-3a et 83-4a
  en lisent les codes d'achat. Sans effet sur les chiffres. Réversible.
- **D-1b-5** (fiche 83-1b, validation P4) — Paramètres des services : `year: i32` (contrôlé au handler), `period:
  &str` (segment brut, jugé par le service après `year_not_set`).
- **C-1a-12** (fiches 83-1a et 83-1b, validation P5) — Le chiffre fixe `i16` d'un code se convertit par
  `VatCode::form_box_u16` (déjà employée par `routes/vat_codes.rs`), non par une seconde conversion de 83-1b ; un
  `form_box` `Some` qui ne convertit pas est un `DbError::Invariant`. Alternative : `u16::try_from` neuf (refusée :
  deux écritures de la même conversion). Sans effet sur le comportement.
- **C-1a-13** (développement de 83-1a, sur note de l'orchestrateur à la validation de 83-5b) — La conversion d'un
  montant `Decimal` vers `kesh-vat` est **publique et nommée** dans `vat_form.rs` : `decimal_en_exact` (unités de
  10⁻¹² franc, `Err(Overflow)` au-delà de l'échelle 12 ou d'un `i128`) et `centimes_en_decimal` (centimes → `Decimal`
  d'échelle 2) ; `arrondir_solde` les compose avec `kesh_vat::tax::round`. 83-5b la réemploie sans en écrire une
  seconde. Et 83-5b **n'arrondit pas** une base à plus de deux décimales : elle refuse le XML
  (`KESH_AMOUNT_NOT_IN_CENTS`) ; la phrase contraire de la fiche 83-1a (AC-14) est annotée. Alternative : conversion
  privée à l'arrondi (deux écritures). Réversible (déplacement de code). Sans effet sur le comportement.
- **C-1a-14** (développement de 83-1a, décision du décideur TVA sur Q-1-8, transmise par l'orchestrateur) — La
  **diminution d'une vente d'une période ancienne** va au chiffre et au taux **anciens** tant que le formulaire en
  vigueur porte ce chiffre. Mise en œuvre : un groupe `(entry_id, vat_group)` d'un code de vente `CH` à catégorie
  (chiffre déduit, 205 ou 235) dont la base nette est au débit (lignes de base, ou bases déclarées s'il n'en a pas)
  et qui porte une TVA ; si cette TVA ne correspond pas au taux de la date et correspond, à la tolérance de 81-4b
  (un centime par ligne de base, `tolerance_base_par_taux`, extraite de `vat_lines.rs`, seule écriture), à un taux
  antérieur de la catégorie dont le chiffre de vente est encore porté par la version à la date de l'écriture
  (`VENTES_ANCIENNES_PORTEES`, constante « à confirmer » de `vat_chiffres.rs` : la version 2024 porte 302, 312, 342),
  toutes les lignes du groupe comptent à ce chiffre et à ce taux (ex. 302 à 7,7 % en 2024). Sinon, chiffre et taux
  de la date. Décision prise **par groupe** sur ses sommes, sans jointure ligne à ligne. **Écart au contrat de
  83-1b** : `EntreeFormulaire` reçoit `historique_des_taux: Vec<TauxHistorique>` (tous les taux `CH`, catégorie,
  `du`, `au` inclus ou `None`, taux), que la lecture de 83-1b remplit depuis `vat_rates` — à reporter dans la fiche
  83-1b avant son développement. Alternative écartée : un taux ancien lu dans `TauxParDate` (indexé par la date de
  la ligne, il ne connaît pas les taux passés). Réversible (règle isolée dans `ventes_anciennes_des_groupes`). **Limite connue** (revue P1, L4) : sur une base minuscule la tolérance d'un centime ne départage pas l'ancien taux du taux du jour (diminution de 10 CHF au taux réduit, TVA 0,25 : lue à 2,6 %, 313) ; le taux de la date est testé d'abord et l'emporte, effet de quelques centimes ; test qui la fixe.
- **C-1a-15** (développement de 83-1a, décision du décideur TVA sur Q-1-3) — Une diminution **hérite du code de la
  ligne diminuée** : une remise sur une exportation est codée comme l'exportation, au débit, et réduit le 200 et le
  220, jamais le 235 ; le code de diminution (235) est réservé aux ventes imposables. C'est la règle C-1-4 telle que
  le calcul la tient (AC-6) ; test `remise_sur_une_exportation_reduit_200_et_220_jamais_235`.
- **C-1a-16** (développement de 83-1a ; numéroté C-1a-14 dans une version non commitée du registre) —
  `CodeDuFormulaire` **enveloppe** `CodeLu`, inchangé, dans un champ `lu`
  (plus `id`, `code`, `label`, `form_box: Option<u16>`) ; `form_box` n'est pas ajouté à `CodeLu`. 83-1b construit
  `lu` par `code_lu` et le reste depuis `VatCode` (une seule construction, `code_du_formulaire`). Alternative :
  `form_box` dans `CodeLu` (touche les contrôles de 81-4b et leurs fixtures). Réversible.
- **C-1a-17** (développement de 83-1a) — `suppliesPerRate` et `acquisitions` se regroupent par **(chiffre, taux,
  catégorie)** — triés par chiffre, taux décroissant, catégorie —, non par (chiffre, taux) seuls : deux catégories au
  même taux à la même date (une catégorie propre à la société) gardent chacune leur ligne, et `category` n'est jamais
  ambiguë. Les sommes par (chiffre, taux) que lit 83-5b s'en déduisent (propriété testée). Réversible.
- **C-1a-18** (développement de 83-1a) — Une ligne datée **hors de la période calendaire** de l'entrée est ignorée
  sans avertissement (la lecture de 83-1b ne la rend pas : c'est un appelant fautif, comme une ligne différée) ;
  l'inventaire de l'AC-9 porte sur les lignes de la période. Alternative : la lister avec un avertissement (aucun code
  de la liste fermée ne la décrit). Réversible.
- **C-1a-19** (développement de 83-1a) — Les chiffres **500 et 510 de `figures` portent le solde exact** (quatre
  décimales au plus), comme l'écrit l'AC-10 ; seul `totals.payableRounded` est arrondi. L'écran (83-2) et le XML
  (83-5b) lisent l'arrondi à `payableRounded`. Question produit Q-1a-1.
- **C-1a-20** (développement de 83-1a) — Cas sans règle écrite dans la fiche, tranchés par l'inventaire de l'AC-9 :
  une acquisition **sans catégorie** (base ou TVA due) rend `VAT_RATE_MISSING_AT_DATE` (sans `category`) ; une
  acquisition portant un chiffre fixe (refusé à la saisie) rend `VAT_FORM_BOX_UNRESOLVED` ; une ligne de TVA d'achat
  ou de correction dont le chiffre fixe n'est pas l'un de ceux de son genre (`form_boxes()`) rend
  `VAT_FORM_BOX_UNRESOLVED` ; l'impôt préalable d'une acquisition se compte sans chiffre résolu ni taux. Sans effet
  sur une base saisie par l'API (ces cas y sont refusés).
- **C-1a-21** (remédiation de la revue P1 de 83-1a) — (a) `arrondir_solde(solde, cinq_centimes: bool)` est gardé : `Rounding`
  n'a que deux variantes, la conversion est sans perte, et 83-5b suit le nom livré ; alternative écartée : passer
  `kesh_vat::Rounding` (réversible, un appel). (b) Débordement des sommes `Decimal` : limite écrite, non gardée
  (±7,9·10^28, hors de portée de `DECIMAL(19,4)`) ; garder chaque `+=` exigerait un type de somme fautif pour aucun cas
  atteignable. (c) `est_chiffre_d_acquisition` route par numéro, toutes versions confondues : limite écrite.
  (d) La garde des numéros 3xx compare la valeur d'un littéral entier (suffixe, `_`) et non la longueur du jeton.
- **C-1b-1** (développement de 83-1b) — Le corps de la lecture est public sur une connexion reçue :
  `formulaire_tva_et_entree_sur(conn, acces, aujourd_hui, year, period)` ; `formulaire_tva_et_entree` (connexion prise
  une fois au pool, jour de l'horloge de la `Lecture`) et `formulaire_tva` en sont les enveloppes. 83-3a y passe la
  connexion de son instantané sans extraire le corps (ce que son AC-10 prévoyait). Toutes exigent
  `EXIGENCES_FORMULAIRE_TVA.affichage`. Alternative : laisser 83-3a l'extraire. Réversible.
- **C-1b-2** (développement de 83-1b) — Lectures du dépôt `vat_form` génériques sur l'exécuteur, sauf
  `taux_des_lignes`, qui fait plusieurs requêtes et prend `&mut MySqlConnection` ; la liste des périodes s'appelle
  `periodes_de_l_annee_tva` (service) et rend `PeriodesDeLAnnee` / `PeriodeDeLaListe`. Sans effet sur le
  comportement. Réversible.
- **C-1b-3** (développement de 83-1b, décision Q-1-8) — `historique_des_taux` lit **tous** les taux `CH` de la
  société, actifs et désactivés (`vat_rates::historique_du_decompte`, `jurisdiction = ?` lié), `au` = veille de
  `valid_to` (exclue en base, incluse dans `TauxHistorique`). Cohérent avec la lecture historique des taux (un taux
  désactivé après coup a servi à des écritures). Alternative : actifs seuls (une diminution d'une vente passée à un
  taux depuis désactivé serait comptée au taux du jour). Réversible.
- **C-1b-4** (développement de 83-1b) — `code_du_formulaire(&VatCode)` vit dans `repositories/vat_lines.rs`, à côté de
  `code_lu` ; les codes se lisent par `vat_codes::find_by_ids_for_company` (neuve, sans filtre `active`), le SQL des
  codes restant dans `vat_codes.rs`. Réversible.
- **C-1b-5** (développement de 83-1b) — La trace d'une période de TVA a **deux** fonctions d'audit neuves
  (`emit_vat_period_report_audit`, `emit_vat_period_report_export_audit`), non une seule : l'action reste un littéral
  à chaque `NewAuditLogEntry::for_actor(` (garde `audit_label_registry.rs`). Variante `DetailsTrace::PeriodeTva {
  report_type, year, period, period_start, period_end }` (83-3a y met `vat-concordance`). Les phrases de dénombrement
  (« dix fonctions d'audit », « dix services ») suivent.
- **C-1b-6** (développement de 83-1b, reprise 83-3a AC-10 / C-3a-10) — `services_motif.rs` : `Svc::FormulaireTva` entre
  dans `SERVICES` (dix éléments), bras explicites (`dem_defaut` → `Dem::PeriodeTva`, `portee_exigee`, `jouer`, cas
  (c)) ; `usage_export` rend `Option<Usg>`, `Some(Usg::Pdf)` pour le formulaire (son export se joue au service, sans
  route) ; les boucles d'export sautent un `None` ; cas (c-val) sans objet (`continue`), cas (c-lec) période `9`
  (champ `Params::periode_inexistante`) ; ligne 20 de la table (affichage seul, la route d'export n'existe pas) ; les
  deux handlers de `routes/vat_periods.rs` entrent dans `HANDLERS_MIGRES`. 83-3a n'ajoute que la concordance.
- **C-1b-7** (développement de 83-1b) — `kesh-vat` en dev-dépendance de `kesh-api` (crate du dépôt, déjà au
  `Cargo.lock`) pour le test `merge_acquisitions` de l'AC-9.
- **C-1b-8** (développement de 83-1b) — Le `409 year_not_set` de la route du formulaire porte `period` tel qu'écrit
  (chaîne), celui de la liste `null` ; `method` n'est présent que pour `method_not_served`.
- **C-1b-9** (développement de 83-1b) — Les tests e2e créent leurs acquisitions **sans** `form_box` : 83-1a refuse
  aujourd'hui une acquisition à chiffre posé (C-1a-20) ; 83-4a, qui retire ce refus et rend `formBox` obligatoire, les
  adapte à son étape 0 (reprise 83-4a P4). Les écritures que les contrôles de fond refusent (jour non inscrit) sont
  posées par SQL direct, comme le prévoit l'AC-4.

- **C-2a-1** (développement de 83-2a) — Le PDF du formulaire vit dans un module **enfant** `kesh-report/src/pdf/vat_form.rs`
  (tests dans `pdf/vat_form/tests.rs`) : il voit `PdfBuilder` sans changement de visibilité. La garde cp1252 lit les deux
  fichiers ; G25 l'ajoute à ses sources Rust avec un plancher de littéraux par fichier (3 pour ce module, qui n'écrit que
  des gabarits de format ; 10 pour les deux autres, inchangés). Alternative : tout dans `pdf.rs` (5800 lignes). Réversible.
- **C-2a-2** (développement de 83-2a) — **Écart à l'AC-4** : les lignes de total (299, 399, 479, 500 ou 510) sont
  rendues par l'aide de ligne du module, en gras, et non par `draw_totals_footer` : celle-ci écrit le libellé dans la
  colonne du chiffre (pas de colonne pour le numéro) et ne renvoie pas à la ligne, contraire à « l'aide de retour à la
  ligne est la seule du rendu ». Sans effet sur les montants. Réversible.
- **C-2a-3** (développement de 83-2a) — La ligne unique d'un chiffre d'acquisition s'imprime dès que le chiffre porte
  **deux lignes ou plus** (deux catégories au même taux comprises : le portail ne reçoit qu'une ligne) ; la mention
  « taux différents réunis » seulement si les taux diffèrent (`MergedAcquisition::rates`). Alternative : n'imprimer le
  total qu'à deux taux (une ligne de plus à recopier à la main). Réversible.
- **C-2a-4** (développement de 83-2a) — `build_filename` et `build_export_response_with_locale` prennent
  `impl Into<BornesDuFichier>` (`du`, `au`, `suffixe` facultatif, slugifié) ; `From<&ReportPeriod>` garde les cinq
  appelants des rapports inchangés au caractère près. Le suffixe sert `-provisoire` ici et `-rectificatif` à 83-5b
  (C-5b-22). Sans effet sur le comportement des exports existants.
- **C-2a-5** (développement de 83-2a) — Numéro TVA imprimé `CHE-xxx.xxx.xxx` (`CheNumber::formatted`) s'il est un IDE
  valide, sinon tel qu'enregistré ; sans le suffixe « TVA » (le libellé le dit). Réversible.
- **C-2a-6** (développement de 83-2a) — Remplissage de `VatFormPdfLabels`, nom de fichier et nom de période dans
  `routes/vat_periods.rs` (présentation, fonctions pures) ; `inscriptions_suisses`, `numero_tva_a_la_date` et
  `cle_du_titre_d_avertissement` dans `services/formulaire_tva.rs` comme le prévoit la fiche. Noms de période : « Trimestre
  2 de 2025 », « 2. Quartal 2025 », « Trimestre 2 del 2025 », « Quarter 2 of 2025 » (nombres passés en texte à Fluent,
  sans séparateur de milliers). Réversible.
- **C-2a-7** (développement de 83-2a) — CSV : sur une ligne, un code d'avertissement répété n'est écrit qu'une fois ;
  `Partie` écrite `base`/`tax` (forme JSON de `PartContribution`). Réversible.
- **C-2a-8** (développement de 83-2a) — Tests : formulaires de test de `kesh-report` partagés (`vat_form_fixture.rs`,
  `#[cfg(test)]`, agrégats calculés depuis les contributions) ; `vat_form_export_e2e.rs` porte son propre montage (patron
  des e2e du dépôt), horloge arrêtée pour tout ce qui dépend de « provisoire ». G33 écrit sa règle de clé de chiffre
  indépendamment de celle du remplissage (miroir, non réemploi). Sans effet sur le comportement.

- **C-0-7** (regroupement, 2026-12-06) — Les filles d'écran **83-3b** (section « Concordance » de l'écran du décompte,
  E2E, captures, manuel) et **83-4b** (corrections et part non déductible à l'écran, au PDF, au manuel) sont réunies
  en une story, **83-3b — Concordance et corrections à l'écran** (`83-3b-concordance-corrections-ecran.md`), qui
  dépend de 83-2, 83-3a et 83-4a ; les deux anciens fichiers sont retirés. Motif : la borne de dix stories de l'epic
  (les découpages préventifs de 83-1, 83-3 et 83-4 la portaient à onze) et les fichiers communs aux deux (vue du
  décompte, catalogues, section du manuel). Cinq modules, au seuil de la règle de splitting. Réversible tant que rien
  n'est développé.
- **C-3-1** (fiche 83-3) — Découpage en 83-3a (serveur) et 83-3b (écran) ; la section d'écran de la concordance est à
  83-3b, non à 83-2 ; un seul point de contact avec la page de 83-2 (import et balise). Alternative : section
  dessinée par 83-2 (attente de la route, composant écrit à deux). Réversible.
- **C-3-2** (fiche 83-3) — Le membre « grand livre » se lit par une requête propre, indépendante du formulaire (aucun
  filtre partagé, défaut de #392) : toutes les lignes des comptes de rôle `VatPayable` et `VatRecoverable` (archivés
  compris), plus les lignes de code `CH` hors de ces comptes, des écritures de la période calendaire.
- **C-3-3** (fiche 83-3) — La concordance s'explique ligne par ligne : différence (grand livre − formulaire) = Σ des
  effets des écarts, au centime, sur chaque côté (invariant testé en propriété) ; un résidu est un invariant rompu
  (`500`, journalisé), non un écart. Réversible : fonction pure.
- **C-3-4** (fiche 83-3) — Liste fermée de cinq genres d'écart (`GenreEcartConcordance::ALL`) ; les deux genres du
  milieu (TVA codée du mauvais côté, ligne codée non comptée) ne sont pas nommés par la conception, mais l'invariant
  de C-3-3 les exige.
- **C-3-5** (fiche 83-3) — Écriture de décompte d'une autre période : prévue sans être inventée ; en 83-3 elle se
  liste comme ligne sans code sur un compte de TVA ; l'Epic 84 ajoutera un sixième genre.
- **C-3-6** (fiche 83-3) — Comptes différés non lus (mode reçu refusé par le formulaire ; rapprochement à l'Epic 87) ;
  une ligne de rôle différé sur un compte de TVA suisse est « codée non comptée ».
- **C-3-7** (fiche 83-3) — Comptes étrangers jamais lus ; une ligne de code étranger sur un compte de TVA suisse est
  « codée non comptée », motif `foreign_code`.
- **C-3-8** (fiche 83-3) — Bornée aux années assujetties réglées : la concordance hérite des refus du formulaire de
  83-1, sans code d'erreur neuf ; mouvement lu sur la période calendaire, une ligne d'un jour non inscrit est un
  écart.
- **C-3-9** (fiche 83-3) — L'écart base × taux réemploie `avertissements_du_groupe` (rendue publique) ; effets nuls ;
  statut `amount_deviations_only` s'il n'y a que de tels écarts. Alternative : recoder la comparaison (DRY, écartée).
- **C-3-10** (fiche 83-3) — Comptes désignés : la concordance ne lit que les comptes de rôle et signale
  (`designatedAccountMismatches`) un compte désigné qui n'est pas celui du rôle, sans changer ses chiffres.
- **C-3-11** (fiche 83-3) — Trace `report.generated`, `report_type` `vat-concordance`, exigences du formulaire ; pas
  d'outil MCP.
- **C-3a-1** (fiche 83-3a) — Écarts rangés dans l'ordre de la lecture (date, numéro, `entry_id`, `line_order`), l'écart
  de mouvement d'une ligne avant son écart base × taux. Réversible : un tri.
- **C-3a-2** (fiche 83-3a) — Le test réécrit s'appelle `credit_note_vat_seen_by_concordance` (l'ancien nom décrit le
  défaut) ; son commentaire de tête cite l'ancien nom et #392.
- **C-3a-3** (fiche 83-3a) — Les e2e posent par SQL direct les états que l'API refuse (rôle de compte changé après
  coup, code `DE` sur un compte de TVA suisse) : chemins réels qu'aucun geste de l'API ne fabrique.
- **C-3b-1** (fiche 83-3b) — La section de concordance se charge après le formulaire, par sa propre requête (second
  rapport tracé). Alternative : un seul appel (contrat plus lourd, trace confondue). Réversible.
- **C-3b-2** (fiche 83-3b) — Les écarts ne se regroupent pas par document à l'écran : une ligne par ligne d'écriture.
  Réversible : regroupement d'affichage.
- **C-3b-3** (fiche 83-3b, regroupement) — Clés neuves préfixées `vat-form-` (`vat-form-concordance-*`, et non
  `vat-concordance-*`) : la section vit dans `lib/features/vat-form/`, dont la règle de propriété des clés
  (`lint-i18n-ownership.js`, dossier à tiret) n'admet que `vat-form-*`. Alternative : un dossier à part. Réversible.
- **C-4-1** (fiche 83-4) — Découpage 83-4a (serveur) / 83-4b (écran, PDF, manuel), par les dépendances (83-5b n'attend
  que le serveur) ; 83-4b regroupée depuis dans 83-3b (C-0-7). Réversible.
- **C-4-2** (fiche 83-4) — Le motif d'une correction est le libellé de l'écriture, obligatoire partout ; ni champ neuf
  (migration exclue), ni refus neuf, ni avertissement « sans motif » (impossible).
- **C-4-3** (fiche 83-4) — La part non déductible au formulaire est une information attendue (`tva_attendue`,
  `scinder_tva`), à côté de l'impôt préalable déduit ; aucun chiffre ne change.
- **C-4-4** (fiche 83-4) — L'avertissement « non scindé » ne vise que l'excès de déduction (au-delà de la tolérance de
  81-4b) ; non bloquant ; un défaut de déduction relève de la concordance.
- **C-4-5** (fiche 83-4) — À la concordance, l'attendu côté impôt préalable d'un code partiellement déductible est sa
  part déductible, comme à la saisie.
- **C-4-6** (fiche 83-4) — Sens 410 = débit − crédit, 415 et 420 = crédit − débit, confirmés par la formule du
  formulaire ; un chiffre de correction négatif est averti, non refusé.
- **C-4-7** (fiche 83-4a) — La liste des corrections est une entrée par (écriture, chiffre, code), dérivée des `lines`
  contributives : le motif est celui de l'écriture. Réversible.
- **C-4-8** (fiche 83-4a) — Unités de comparaison de 81-4b reprises ; tolérance extraite en une fonction publique
  unique (`tolerance_de_comparaison`), sans changer le comportement de 81-4b.
- **C-4-9** (fiche 83-4a) — Taux absent à la date : champs attendus à `null`, sans avertissement neuf.
- **C-4-10** (fiche 83-4a) — Les deux avertissements neufs sont non bloquants (`blocking: false`).
- **C-4-11** (fiche 83-4b, reprise par 83-3b) — La section part non déductible ne s'affiche que si elle a du contenu,
  au PDF comme à l'écran.
- **C-4-12** (fiche 83-4b, reprise par 83-3b) — Le motif s'affiche en entier, à la ligne, jamais tronqué.

- **C-0-8** (regroupement, 2026-12-06) — La fille **83-2c** (retrait de l'ancien rapport sur une liste close) est
  réunie à **83-6**, devenue **83-6 — Ancien rapport retiré, manuel et solde** (`83-6-retrait-manuel-solde.md` :
  partie A le retrait, AC-1 à AC-9 sous leurs numéros ; partie B le manuel et `docs/api-external.md` ; partie C le
  solde), qui passe après 83-2b, 83-3b, 83-4a et 83-5b ; `83-2c-retrait-ancien-rapport.md` retiré. Motif : la borne de
  dix stories de l'epic (les découpages préventifs la portaient à onze avec 83-5a, 83-5b et 83-6) et les fichiers
  communs aux deux (manuel, `api-external.md`, catalogues, specs E2E), toutes deux de fin d'epic. Effet : l'onglet
  *Rapports* → *TVA* et l'ancienne route restent servis dans la branche jusqu'à 83-6 (aucune release entre-temps).
  Dérogation de modules de l'ex-83-2c reprise (six modules, retrait seul sur liste close). Réversible tant que rien
  n'est développé.
- **C-2-1** (fiche 83-2) — Découpage en trois filles (83-2a exports serveur, 83-2b écran, 83-2c retrait), le retrait en
  dernier pour que chaque fille laisse la branche entière et verte. Alternative : deux filles (serveur avec retrait,
  puis écran) — branche cassée entre les deux. 83-2c réunie depuis à 83-6 (C-0-8).
- **C-2-2** (fiche 83-2a) — Route d'export `…/form/export?format=pdf|csv`, au patron de `/reports/{type}/export`.
  Alternatives : `…/form.pdf` et `…/form.csv` (deux routes) ; négociation par `Accept`. Réversible avant la release.
- **C-2-3** (fiche 83-2a) — PDF dans la langue de la société (premier PDF de rapport traduit). Alternative : français
  seul, comme les autres rapports. Q-2-1.
- **C-2-4** (fiche 83-2a) — CSV : un enregistrement par contribution, lignes sans contribution à la fin avec leur
  avertissement, en-têtes français fixes (patron de tous les CSV). Alternative : un enregistrement par ligne et une
  colonne par chiffre (illisible à 20 chiffres).
- **C-2-5** (fiche 83-2a) — Nom de fichier aux bornes **calendaires**, suffixe `-provisoire` traduit ; c'est aussi la
  seule mention « provisoire » du CSV.
- **C-2-6** (fiche 83-2a) — L'export n'est jamais refusé pour un avertissement, même bloquant : le PDF le dit en tête ;
  seul le XML (83-5b) refuse.
- **C-2-7** (fiche 83-2a) — Numéro TVA au PDF : celui de l'inscription suisse qui couvre le dernier jour assujetti de
  la période.
- **C-2-8** (fiche 83-2b) — Page à part `/vat`, *Mensuel* → *Décompte TVA*, et non un onglet des *Rapports* : la
  période d'un décompte se choisit par année de TVA et numéro de période, non par exercice et dates ; l'Epic 84
  (décomptes déposés) y trouvera sa place. Alternative : onglet *TVA* refait dans les Rapports.
- **C-2-9** (fiche 83-2b) — Période par défaut : la dernière close disponible ; sinon la dernière disponible.
  Alternative : la période du jour (toujours provisoire, rarement celle qu'on déclare).
- **C-2-10** (fiche 83-2c, reprise par 83-6) — `/reports?tab=vat` mène au décompte (`/vat`), sans traduire les dates.
  Alternative : onglet inconnu, donc onglet par défaut (silencieux). Q-2-4.
- **C-2-11** (fiche 83-2c, reprise par 83-6) — Les trois fichiers `vat_report_*.rs` sont supprimés entiers ; le test
  #392 réécrit est écrit à neuf par 83-3a (`vat_concordance_e2e.rs`, C-3-1). Alternative : laisser le fichier à 83-3
  (il ne compilerait plus sans `vat_report.rs`).
- **C-2-12** (fiche 83-2c, reprise par 83-6) — Recette de montée : sonde TVA retirée des deux côtés, sonde à sens
  unique sur la route neuve. Alternative : comparer l'ancien rapport d'avant au formulaire d'après (écart permanent).
  Q-2-5.
- **C-2-13** (fiche 83-2, 83-2b) — Libellés : `vat-codes-box-*` réemployées pour les chiffres d'un code,
  `vat-form-box-*` pour les totaux, catégorie et taux pour 3xx/38x ; le PDF et l'écran lisent les mêmes clés ; garde
  G33 dans les deux sens.
- **C-2-14** (fiche 83-2c, reprise par 83-6) — Les douze clés `reports-vat*` et `reports-filename-vat` sont retirées
  des quatre catalogues (aucune n'est réemployée).
- **C-2-15** (fiche 83-2b) — Détail d'un chiffre sous le formulaire, état dans l'adresse (`box`, `rate`) ; lignes non
  comptées dans une section à part, repliée.
- **C-2-16** (fiche 83-2b) — Le § `sec:decompte-tva` du manuel est réécrit dès 83-2b pour l'écran neuf ; 83-6
  l'achève.
- **C-2-17** (fiche 83-2a) — Trace d'export `report.exported`, mêmes détails que l'affichage plus `format`.
- **C-6-1** (fiche 83-6) — Trois parties dans une story, dans l'ordre retrait, manuel, solde ; une seule dérogation de
  modules (les six de l'ex-83-2c). Alternative : garder 83-2c à part (onze stories). Réversible.
- **C-6-2** (fiche 83-6) — La liste de la dette se fixe au T0 du développement par une règle de tri écrite (AC-15 :
  source, exclusions, ordre, plafond de trois, liste écrite avant tout correctif), non à la fiche.
- **C-6-3** (fiche 83-6) — Les issues peu coûteuses des modules touchés comptent à part du plafond de dette et ne
  s'ajoutent que sur liste du mainteneur ; l'issue de dette ouverte par le retrait (AC-3) ne compte pas au plafond.
- **C-6-4** (fiche 83-6) — Les phrases du manuel disent « depuis la release des Epics 81 à 83 », non un numéro
  (acquis au tag seulement). Réversible à la release.

- **C-0-9** (orchestrateur, 2026-12-06) — Ordre de développement : 83-1a, 83-1b, 83-2a, 83-4a, 83-2b, 83-3a, 83-3b, 83-5b, 83-6. 83-4a passe avant 83-2b pour que ses deux codes d'avertissement existent quand l'écran écrit sa table (garde G33 (f) dans les deux sens, jamais rouge entre deux stories) ; 83-4a ne touche pas le frontend. Les reprises entre fiches, relevées par les validations, s'appliquent à l'étape 0 de chaque développement (liste tenue hors dépôt par l'orchestrateur, recopiée au Dev Agent Record). Réversible : ordre seulement.

### Entrées consolidées à la validation (2026-12-06, mise à jour par union)

Les entrées ci-dessous figurent dans les fiches et n'étaient pas au registre ; chacune renvoie à sa fiche (« mis à jour
à la validation Pn » = passe où la fiche l'a posée ou changée).

**83-2a (exports serveur)**
- **C-2-18** (83-2a, validation P1, précisé par C-2-23) — PDF : un chiffre d'acquisition à plusieurs taux porte, après
  ses lignes par taux, une ligne de total « taux différents réunis » (le portail ne garde qu'une ligne 383).
- **C-2-19** (83-2a, validation P1) — Numéro TVA lu par des fonctions de service partagées (`inscriptions_suisses`,
  `numero_tva_a_la_date`), réemployées par 83-5b pour l'UID ; aucun accesseur neuf sur `Rapport`.
- **C-2-20** (83-2a, validation P1) — Montants du CSV exacts (deux à quatre décimales), non arrondis au centime : le CSV
  est l'instrument de contrôle « Σ des lignes = chiffre ».
- **C-2-21** (83-2a, validation P1) — Titres d'avertissement `vat-form-warning-<suffixe>` en kebab, préfixe retiré
  (patron G28), sans variable ; un message détaillé à variables prend une autre clé (83-3b, C-3b-4).
- **C-2-22** (83-2a, validation P1) — Pied « page X / Y » et libellés communs du `PdfContext` hors période inchangés
  (communs à tous les PDF de rapport).
- **C-2-23** (83-2a, validation P2) — La ligne de total d'une acquisition à plusieurs taux est celle que
  `kesh_vat::tax::merge_acquisitions` écrit (taux le plus élevé, base = impôt ÷ taux), non la somme des bases : `kesh-report`
  dépend de `kesh-vat` ; remplace la somme de C-2-18. Tranche Q-2-6.

**83-2b (écran)**
- **C-2-30** (83-2b, validation P1) — L'écran en cinq composants (vue, avertissements, détail, lignes non comptées,
  tableau de lignes) : 83-3b ajoute sans réécrire la vue.
- **C-2-31** (83-2b, validation P1) — Une ligne sans contribution qu'aucun avertissement ne nomme porte une seule
  mention générique : la réponse ne porte pas le genre du code, l'écran ne recalcule rien.
- **C-2-32** (83-2b, validation P1) — Pas de capture en allemand (langue d'interface = celle de l'installation) ; le
  rendu allemand se vérifie en Vitest.
- **C-2-33** (83-2b, validation P1) — Acquisition à plusieurs taux : l'écran garde les lignes par taux et dit que la
  ligne unique du portail est au PDF et au XML ; aucun calcul en TypeScript.
- **C-2-34** (83-2b, validation P2) — Nombres de structure de l'écran en constantes d'une ligne de `vat-form-labels.ts`,
  lues par G33 (e) ; somme du pied `sumAmounts` (`vat-form-sum.ts`), exportée pour 83-3b.
- **C-2-35** (83-2b, validation P2, précisé en P3 et P4) — Le formulaire se relit au changement du couple (année,
  période) seulement ; toute réponse tardive dont le couple n'est plus l'état courant est ignorée ; la recherche du
  défaut se garde par un jeton invalidé par tout choix.
- **C-2-36** (83-2b, validation P2) — Figures du manuel : PNG versionnés sous `docs/manual/fr/screenshots/`, tirés des
  captures de l'AC-15 (la règle « aucun PDF commité » ne vise pas les PNG).

**83-3a (concordance serveur)**
- **C-3a-4** (83-3a, validation P1) — Le motif `outside_registration` (C-3-8) devient `reason = form_warning` avec
  `VAT_FORM_LINE_OUTSIDE_REGISTRATION` : seul un avertissement bloquant fait un motif.
- **C-3a-5** (83-3a, validation P1) — La concordance lit les taux de tout code `CH` à catégorie ; *mis à jour à la
  validation P2 : élargissement fait par 83-1b (D-1b-4), 83-3a ne le réécrit pas.*
- **C-3a-6** (83-3a, validation P1) — Toutes les lectures de la concordance dans une seule transaction de lecture ;
  *remplacée à la validation P2 par `ReadSnapshot` (C-3a-7).*
- **C-3a-7** (83-3a, validation P2) — Instantané = `kesh_db::snapshot::ReadSnapshot` (Story 28-3), non un `begin` nu.
- **C-3a-8** (83-3a, validation P2) — `ledger.accounts` : une entrée par (côté, compte de rôle) lu par la clause (i),
  ordre côté, numéro, `accountId`.
- **C-3a-9** (83-3a, validation P2) — Mouvement des comptes de TVA lu sur la période calendaire entière, jours non
  inscrits compris.
- **C-3a-10** (83-3a, validation P3) — `services_motif.rs` : la concordance entre dans `SERVICES` avec un
  `usage_export: Option<Usg>` (`None`) ; bras explicites, aucun `_` ; nombre d'éléments fixé par le choix de 83-1b.

**83-3b (concordance et corrections à l'écran)**
- **C-3b-4** (83-3b, validation P1) — Titres des deux avertissements de 83-4a sans variable ; leur message détaillé
  prend une clé neuve hors du préfixe `vat-form-warning-`.
- **C-3b-5** (83-3b, validation P1) — Numéros des comptes désignés résolus à l'écran par la liste des comptes (lue
  seulement si l'avis s'affiche) ; à défaut, phrase sans numéro.
- **C-3b-6** (83-3b, validation P2) — Pas de tableau à colonnes au PDF pour corrections et part non déductible :
  libellé à la ligne, montant à droite.
- **C-3b-7** (83-3b, validation P2) — Liste des écarts ni paginée ni plafonnée à l'écran ; une lenteur constatée
  s'ouvre en issue.
- **C-3b-8** (83-3b, validation P2) — Table des écarts = composant de la section, fichiers propres
  (`vat-concordance-labels.ts`, `.types.ts`, `.api.ts`) ; `VatFormLinesTable` non réemployé.
- **C-3b-9** (83-3b, développement) — Pluriel de « N écarts » : la clé du statut `discrepancies`
  (`vat-form-concordance-status-discrepancies`, `{ $count }`) porte le pluriel, le singulier une clé hors de la famille
  gardée par G33 (g) (`vat-form-concordance-discrepancies-one`), choisie dans `concordanceStatusLabel` (règle du dépôt :
  deux clés, aucun sélecteur Fluent côté écran). Alternative : `…-status-discrepancies-one` (orpheline pour G33 (g)).
  Réversible.
- **C-3b-10** (83-3b, développement, reprise croisée Q-4a-1) — Le message détaillé de `VAT_FORM_RATE_OF_OTHER_PERIOD`
  (`vat-form-rate-of-other-period-detail`, `{ $expected }`, `{ $found }`) ne répète ni la date ni la catégorie, déjà
  écrites à l'entrée de 83-2b. Réversible.
- **C-3b-11** (83-3b, développement) — PDF de la part non déductible : l'en-tête d'une entrée se compose dans
  `kesh-report` (« code — taux — part déductible du code : n % ») depuis des libellés sans variable ; un attendu sans
  taux s'imprime « libellé : taux inconnu à la date », sans colonne de montant (la mention n'a pas à tenir dans la
  colonne des montants). Alternative : clé Fluent à variables par entrée. Réversible.
- **C-3b-12** (83-3b, développement) — Avis des comptes désignés : huit clés (deux côtés × rôle présent ou absent ×
  avec ou sans numéros) ; la phrase est sans numéro dès qu'un des deux identifiants ne se résout pas. Réversible.
- **C-3b-13** (83-3b, développement) — AC-6 sans lien : l'écran de recodage de l'Epic 82 n'est pas dans la branche
  (`epic/tva-3-xml`) ; à relire à l'intégration des Epics 81 à 83. Réversible.

**83-4a (corrections et impôt préalable, serveur)**
- **C-4-13** (83-4a, validation P1) — Part déductible = celle du code aujourd'hui (`deductible_pct`), aucune
  migration ; changer la part d'un code employé change `nonDeductible` des périodes passées, jamais un chiffre. Q-4-6.
- **C-4-14** (83-4a, validation P1) — Formation des unités extraite de `avertissements_du_groupe` en une fonction
  publique unique de `vat_lines.rs`, réemployée par saisie, concordance et formulaire.
- **C-4-15** (83-4a, validation P1) — Lecture du taux des codes `purchase` partiellement déductibles ; *mis à jour à la
  validation P2 : sans objet, 83-1b lit déjà tous les genres (D-1b-4).*
- **C-4-16** (83-4a, validation P1) — Messages des deux avertissements aux catalogues par la story qui fusionne la
  seconde ; *mis à jour à la validation P2 : 83-4a pose les deux titres (AC-10), 83-3b les messages à variables.*

**83-5b (route XML)**
- **C-5b-1** (83-5b) — Ni `kesh-vat`, ni `kesh-core`, ni `kesh-db` ne changent ; conversion en `VatReturn` = fonction
  pure de `kesh-api` (`services/vat_xml.rs`).
- **C-5b-2** (83-5b) — L'écran est dans la story, au minimum : bouton *XML*, case *Décompte rectificatif*, compte rendu.
- **C-5b-3** (83-5b) — **Tranche Q-1-6** : 500/510 du XML calculés par la crate (`payable_tax: None`) ; l'écart avec le
  grand livre est rendu en avertissement non bloquant `VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER`.
- **C-5b-4** (83-5b) — Types 1 et 2 servis ; type 3 refusé (`409 VAT_XML_SUBMISSION_TYPE_NOT_SERVED`) jusqu'à l'Epic 84.
- **C-5b-5** (83-5b) — Période du fichier = bornes assujetties de 83-1a ; un `None` est un invariant rompu (500).
- **C-5b-6** (83-5b) — Période provisoire servie, avertissement `VAT_XML_PERIOD_PROVISIONAL`, suffixe `-provisoire`.
- **C-5b-7** (83-5b, validation P2) — UID = numéro de l'inscription suisse couvrant `period.till`, par les fonctions
  partagées de 83-2a ; limites assumées (deux numéros en cours de période ; lecture sur une autre connexion).
- **C-5b-8** (83-5b) — `sendingApplication` : constantes `Kesh`, version = `CARGO_PKG_VERSION` de `kesh-api`.
- **C-5b-9** (83-5b) — `businessReferenceId` déterministe `kesh-<from>_<till>-<type>`.
- **C-5b-10** (83-5b) — Chiffres facultatifs nuls omis ; 200 toujours écrit.
- **C-5b-11** (83-5b) — Texte du 280 = libellés distincts des codes contributifs, triés, joints, bornés à 50 caractères,
  caractères XML invalides retirés.
- **C-5b-12** (83-5b) — Lignes 3xx de même taux cumulées avant la crate ; acquisitions passées non agrégées.
- **C-5b-13** (83-5b) — Compte rendu d'un téléchargement réussi dans l'en-tête `Kesh-Vat-Xml-Report` ; corps = fichier nu.
- **C-5b-14** (83-5b) — Messages traduits côté serveur (`kesh-i18n`), une clé par code ; repli français de la crate.
- **C-5b-15** (83-5b) — Trace `report.exported` (`report_type` `vat-form`, `format` `xml`, bornes calendaires), après
  une génération réussie ; aucun refus tracé.
- **C-5b-16** (83-5b) — `FormatExport` reste `Pdf | Csv` ; fonction d'audit dédiée dans `services/rapports.rs`.
- **C-5b-17** (83-5b) — Exigences de l'export du formulaire (tous rôles, clés d'API admises, jamais au MCP).
- **C-5b-18** (83-5b, validation P1) — Nom du fichier XML aux bornes assujetties ; PDF et CSV de 83-2a gardent les bornes
  calendaires (C-2-5).
- **C-5b-19** (83-5b, validation P1) — Clé de message par (code, règle) : `vat-xml-finding-<code>[-<rule>]`, repli par code.
- **C-5b-20** (83-5b, validation P1, bornes revues en P2) — En-tête borné à 3 072 octets, réponse entière à 4 096 ;
  au-delà, les `message` des avertissements sont omis, le fichier jamais refusé.
- **C-5b-21** (83-5b, validation P2) — Une seule table chiffre ↔ élément XML dans `vat_xml.rs`, inventaire clos contre
  `CHIFFRES_DU_FORMULAIRE` (hors table : 289, 299, 500, 510).
- **C-5b-22** (83-5b, validation P2) — Le suffixe `-rectificatif` passe par la fonction de nom de 83-2a, élargie d'une
  liste de suffixes.

**83-6 (retrait, manuel, solde)**
- **C-6-5** (83-6, validation P1) — Scénario `S3g` de la recette reporté sur une facture client de l'empreinte `api` ;
  `S10` retiré avec le contrôle de non-vacuité du rapport.
- **C-6-6** (83-6, validation P1) — Règle de tri du solde : `P1` en tête ; un `P1` au-delà du plafond est nommé, non
  soldé d'office.
- **C-6-7** (83-6, validation P2, précisé en P3) — « Route absente » ne vaut pas `404` sur une installation qui sert le
  frontend (repli du routeur en `200`) : routeur inchangé, test aux deux montages, sonde de recette sur le corps JSON ;
  le point non traité s'ouvre en issue au développement.

**Annotations d'entrées existantes (mis à jour à la validation)**
- **C-2-5** — *(mis à jour à la validation P1 de 83-5b : écart voulu avec le XML, nommé aux bornes assujetties, C-5b-18.)*
- **C-2-7** — *(mis à jour à la validation P1 de 83-2a : lecture par fonctions partagées, C-2-19.)*
- **C-6-2** — *(mis à jour à la validation P1 de 83-6 : la règle de tri passe `P1` en tête, C-6-6.)*
- **C-4-10** — *(note : 83-1a cite aussi « C-4-10 » pour la recopie des attributs par les contre-passations, choix de
  l'Epic 81 (81-4b), sans rapport avec cette entrée ; de même « C-4-18 », choix de 81-4b. Aucune collision au registre.)*

*Collisions de numéros entre fiches 83 : aucune (les fiches se sont réparti les numéros ; les C-2-24 à C-2-29 sont
inutilisés).*

- **C-0-10** (orchestrateur, étape 0, 2026-12-06) — **Reprises entre fiches appliquées à l'étape 0** (relevées par les
  validations, recopiées au Dev Agent Record de chaque story) :
  - 83-1a : conversion du solde de l'AC-10 publique et nommée (réemployée par 83-5b) ; « l'arrondi des bases est
    l'affaire de 83-5b » corrigé : 83-5b refuse.
  - 83-1b : notes de version, « rupture écrite par 83-2 » → 83-6 ; « 83-2c » → « 83-6, partie A » ; AC-7 et cas (c) de
    `services_motif.rs` repris de 83-3a AC-10 / C-3a-10 (variante `Svc`, cinq `match`, boucles `SERVICES`,
    `usage_export` en `Option<Usg>`) ; la garde `ac10_vi` passe de 16 à 17 services (entrée `Svc::FormulaireTva`).
  - 83-2a : huit codes d'avertissement (après 83-4a) ; commande de l'AC-3 prise de 83-1b ; nom de fichier aux bornes
    calendaires contre bornes assujetties du XML (C-5b-18) ; base 383 du XML = ligne du PDF (Q-2-6 / C-2-23) ; fonction de
    nom de fichier à paramètre de suffixes (`-rectificatif`) ; `acquisition_fusionnee` publique ; retour à la ligne du
    PDF qui coupe dans le mot en dernier recours.
  - 83-2b (ordre C-0-9) : 83-4a développée avant ; huit codes d'emblée dans `VAT_FORM_WARNING_LABELS` et
    `MOTIFS_DYNAMIQUES['vat-form-warning-']` ; garde contre la réponse tardive de `…/form` et `…/vat-periods`, avec test.
  - 83-3a : `taux_des_lignes` déjà élargi par 83-1b (D-1b-4) ; générateur `vat_form_generateur.rs` (C-1a-9) ; numéros
    des comptes désignés à 83-3b (C-3b-5) ; liste fermée des statuts de concordance (type, `ALL`, forme JSON) à côté de
    `GenreEcartConcordance::ALL`.
  - 83-3b : titres d'avertissement toujours posés par 83-4a ; noms des composants de 83-2b, `sumAmounts`,
    `vatFormWarningTitle`, type `VatFormPeriod` ; balise d'entrée de `VatFormWarnings.svelte` pour les messages
    détaillés ; garde de réponse tardive sans le piège du jeton de 83-2b.
  - 83-4a : AC-10 renvoie aux titres seulement ; ses deux codes s'ajoutent à `VAT_FORM_WARNING_LABELS`.
  - 83-5b : manuel dans `rapports-comptables.tex`, repère `<!-- 83-5b : bouton XML -->` ; « et les autres langues »
    sans objet ; « total des acquisitions du PDF » → « ligne du taux au PDF » pour un seul taux, conversion de
    `acquisition_fusionnee` réemployée.
  - 83-6 AC-5 : ajouter les trois codes `KESH_*` et les douze `FindingCode` de 83-5b.
  - Registre : Q-1-6 tranchée par C-5b-3 ; Q-1-8 non bloquante pour 83-5b (Q-5b-7).

- **C-0-11** (orchestrateur, décisions du décideur TVA du 2026-12-06) — **Où chaque décision est appliquée** (entrée
  datée « Décisions du décideur TVA (2026-12-06) » au Change Log de chaque fiche touchée ; fiches `ready-for-dev`) :
  - **Q-1-4** (deux familles d'acquisitions `APSETRM`/`APSETRMRED`, déduction au 400, et `APSETRI`/`APSETRIRED`,
    déduction au 405, à la place d'`APSETR`/`APSETRRED` ; proposition de la famille selon le défaut du compte) →
    **83-4a, partie B** (AC-11 à AC-17, AC-3 modifié, T8 à T12, choix C-4a-1 à C-4a-3) : chiffre de déduction porté par
    `form_box` (aucune migration : la base ne lie pas `form_box` au genre), règle 400/405 obligatoire, jeu à vingt-neuf
    codes, retrait des anciens codes par *Installer le jeu suisse* sur une base de développement ou de démonstration
    (aucune base de production ne les porte), proposition logée dans `proposer_code`. Six modules : découpage proposé
    (partie B en **83-4c**, avant 83-4a, sous dérogation). Dépendance 83-4a de 83-5b complétée (le 405 lu tel quel).
    83-1a (en développement) n'est pas touchée : son routage au 400 par constante est remplacé par 83-4a, la constante
    reste en repli d'un code antérieur sans chiffre.
  - **Q-1-3, Q-1-8** (diminution au code de la ligne diminuée, exportation négative au 200 et au 220 et jamais au 235,
    235 réservé aux ventes imposables ; vente ancienne au chiffre et au taux anciens tant que le formulaire les porte)
    → calcul confié au développement de 83-1a ; mentions mises à jour dans **83-1b** (questions, Pièges), **83-2a** et
    **83-2b** (Dev Notes : toute ligne de `suppliesPerRate` rendue, chiffre ancien compris), **83-5b** (AC-8 : le cas
    Q-1-8 ne produit plus l'avertissement d'écart quand la diminution est au taux ancien ; Q-5b-7 sans objet).
  - **Q-2-1** (PDF dans la langue de la comptabilité) → **83-2a** (AC-5, C-2-3 : la « langue de la société » est
    `companies.accounting_language`, déjà lue par `identite_societe` — la même chose, rien à corriger) ; **83-6**
    (AC-10, mot repris).
  - **Q-5b-1, Q-5b-2** (écart XML / grand livre signalé ; type 3 refusé jusqu'à l'Epic 84) → **83-5b** (C-5b-3, C-5b-4,
    notes de version « limites acceptées »).
  - **Q-3-3, Q-3-4** (écarts de concordance de l'écriture d'ouverture et de la TVA non codée des factures et avoirs,
    jusqu'à l'Epic 85) → **83-3a** (notes de version « limites acceptées », questions).
  - **83-6** (AC-17) reprend ces limites et les notes de la partie B de 83-4a dans les notes assemblées.
- **C-4a-1** (fiche 83-4a, décision du décideur TVA, 2026-12-06) — Le chiffre de déduction d'une acquisition se porte
  dans `form_box` (400 ou 405), non dans un champ neuf (migration exclue de l'epic) ; `chiffre_du_code` ignore le
  `form_box` d'une acquisition (le 38x reste déduit de la date) ; un code antérieur sans chiffre garde la déduction au
  400 (constante de 83-1a). Réversible avant la release.
- **C-4a-2** (fiche 83-4a) — La proposition de la famille d'acquisition se loge dans `proposer_code` (81-4b), second
  résultat `acquisition` (`acquisitionCodeId` de `GET /vat-codes/proposal`), appariée par chiffre de déduction et
  catégorie ; ni l'équivalence (substitution par méthode) ni le défaut du compte. Réversible.
- **C-4a-3** (fiche 83-4a) — Aucune migration de données pour les anciens codes : l'installation du jeu les retire (chiffre
  400 posé, désactivés, `codesRetired`) ; découpage proposé de la partie B en 83-4c (six modules, dérogation : changement
  de jeu atomique sous les gardes G31 et des clés exactes). Alternative écartée : renommer les anciens codes.
- **C-4a-4** (fiche 83-4a, validation P4) — Le chiffre de déduction d'une acquisition n'est pris du `form_box` que s'il
  appartient à `VatCodeKind::Acquisition.form_boxes()` (400, 405) ; tout autre chiffre posé (l'ancien 383 de 81-1a, bases
  de développement) retombe sur la constante de 83-1a, comme l'absence. Alternative écartée : rendre le `form_box` tel quel
  (l'impôt préalable irait au 383 de la dette). Réversible.
- **C-4a-5** (fiche 83-4a, validation P4) — `form_box` s'ajoute à `CodeLu` (une seule construction d'un code lu, lue par la
  proposition et par `CodeDuFormulaire`) plutôt qu'une entrée parallèle de `EntreeProposition` : DRY avec 83-1a, qui avait
  laissé ce choix ouvert. Réversible.
- **C-4a-6** (développement de 83-4a) — Les tests e2e de l'AC-8 et de l'AC-11 vont dans `vat_form_e2e.rs` (section
  « Story 83-4a »), non dans un fichier neuf `vat_form_deductibilite_e2e.rs` : le montage de 83-1b (≈ 500 lignes : `Ctx`,
  `setup`, `code`, `inscrire`, `saisir`, `poser_sql`, `formulaire`, `invariants`…) sert tel quel, sans copie ni
  déplacement vers `tests/common/`. Alternative écartée : déplacer ce montage en `common/` (refonte d'un fichier d'une
  autre story pour un seul appelant de plus). Sans effet sur le produit. Réversible (déplacement mécanique).
- **C-4a-7** (développement de 83-4a) — `EntreeProposition.acquisitions: &[(i64, String, CodeLu)]` (identifiant, code
  court, code lu) ; « le plus petit par code » se départage par l'ordre octet du code court. Alternative : par
  identifiant (moins stable d'une installation à l'autre). Réversible.
- **C-4a-8** (développement de 83-4a) — Le retrait des anciens codes (AC-14) est un `UPDATE` conditionnel à la forme de
  81-1c (genre `acquisition`, juridiction `CH`, `form_box` nul), joué après l'insertion des codes du jeu : un ancien code
  déjà désactivé mais sans chiffre reçoit aussi son chiffre (400) et compte comme retiré ; une seconde installation n'y
  touche plus (`form_box` posé). Réversible.
- **C-4a-9** (développement de 83-4a) — L'écran ne montre pas `codesRetired` dans le compte rendu de l'installation (le
  type le porte, la route le rend) : il ne concerne que des bases de développement ; le manuel ne le promet pas.
  Alternative : une ligne « codes retirés » (une clé de plus, quatre catalogues). Réversible.
- **C-4a-10** (développement de 83-4a) — `acquisitionCodeId` est **facultatif** dans le type `VatCodeProposal` du
  frontend (absent = `null`) : les réponses simulées des tests antérieurs restent valides ; le serveur le rend toujours.
  La famille proposée est gardée par ligne (`uid`) dans `JournalEntryForm.svelte` et passée au sélecteur
  (`acquisitionEnTete`), sans sélection d'office. Réversible.
- **C-4a-11** (développement de 83-4a) — Les montants `expected`/`found` de `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` sont écrits
  par `format_two_decimals` (deux décimales, signe de l'unité pour `expected`). Les montants de `nonDeductible` et de
  `corrections` restent des `Decimal` sérialisés tels quels, comme le reste du résultat. Réversible.
- **C-4a-12** (développement de 83-4a, décision L5 du décideur TVA) — `ventes_anciennes_des_groupes` juge aussi un groupe
  de base nette **au crédit** : l'impôt est comparé dans le sens de la base (`|attendu(|base|) − impôt × signe(base)|` ≤
  tolérance). Effet : une contre-passation en 2024 d'une diminution de 2023 (TVA à 7,7 %) va au 302 à 7,7 % ; **et** une
  vente au crédit de 2024 dont la TVA est à 7,7 % (erreur de taux) va aussi au 302 — l'attente « une vente au crédit à
  l'ancien taux n'est pas une diminution » du test de 83-1a `diminution_au_chiffre_de_la_date_sinon` est changée en
  conséquence. Q-L5 tranchée par le décideur TVA (« le chiffre suit le taux réellement appliqué »). Réversible.
- **C-4a-13** (développement de 83-4a) — La part non déductible groupe les lignes par (écriture, groupe, **code**) et non
  par (écriture, groupe) seul : un groupe à deux codes (refusé à la saisie, rang 9, possible par SQL) ne mélange pas deux
  parts déductibles. Réversible.
- **C-4a-14** (revue de code P1 de 83-4a, décision du décideur TVA sur Q-4a-1, 2026-12-07) — Le formulaire **signale
  sans bloquer** une TVA au taux d'une autre période : neuvième code `VAT_FORM_RATE_OF_OTHER_PERIOD`
  (`est_bloquant() == false`), rendu par `ventes_anciennes_des_groupes` sans rien changer aux chiffres (décision L5
  inchangée), avec `lineId` (première ligne `tax` du groupe), `category`, `date`, `expected` (taux de la date) et
  `found` (taux trouvé). Déclencheurs, sur un groupe de vente `CH` d'une ligne de la période et d'un jour inscrit, dont
  la TVA ne correspond pas au taux de la date (même tolérance que L5) : base **au crédit** et TVA à un **taux
  antérieur** de la catégorie (porté ou non par la version du formulaire) ; ou, quel que soit le sens, TVA au **taux
  qui suit** la date (« ou l'inverse »). La **contre-passation** est exemptée : `LigneCodeeLue.est_contre_passation`,
  lu de `journal_entries.reverses_entry_id IS NOT NULL` par `lignes_codees_suisses` (une colonne de plus, aucune
  migration). **Interprétation** : la diminution, au débit, d'une vente ancienne à son taux n'est pas avertie (Q-1-8 :
  c'est le taux juste) ; seule la vente au crédit l'est pour l'ancien taux. Alternatives écartées : avertir aussi la
  diminution (bruit sur une écriture juste) ; reconnaître la contre-passation par le libellé ou par
  `lettering_origin = 'reversal'` (fragile, ou propre au lettrage). Réversible (un code de la liste fermée, sans effet
  sur les chiffres ni le XML).
- **C-3a-11** (développement de 83-3a) — Le service de la concordance vit dans un **fichier neuf**
  `services/concordance_tva.rs` (non à côté du formulaire dans `services/formulaire_tva.rs`) : les gardes de source de la
  concordance (documents, noms de codes, un seul instantané) lisent un fichier qui ne porte qu'elle. La garde de comptage
  `ac10_vi` passe de 17 à 18 fichiers. Le service ne résout pas la société par une lecture (la société est celle du
  contexte, comme le formulaire) : la seule lecture du pool est l'ouverture du `ReadSnapshot`. Le service tracé prend
  l'usage `Affichage` en type concret (pas d'export). Réversible.
- **C-3a-12** (développement de 83-3a) — Une cinquième variante d'`InvariantConcordance`, `LigneInclassable { line_id }`,
  porte le cas (4) de l'AC-4 (ligne dont le mouvement diffère de l'effet, ni sans code, ni non comptée, ni de l'autre
  côté, ni hors compte de TVA) et la ligne `tax` suisse sans contribution ni avertissement bloquant (AC-5) ; les quatre
  variantes de l'AC-2 ne nomment pas ces cas. Alternative : les ranger sous `ResiduNonNul` (faux : aucun résidu).
  Réversible.
- **C-3a-13** (développement de 83-3a) — La comparaison base × taux de la concordance groupe les lignes par (écriture,
  groupe, **code**) et non par (écriture, groupe) seul (patron C-4a-13) : un groupe aux codes mêlés (refusé par la
  saisie, rang 9 ; possible par SQL ou contre-passation d'un état ancien) se compare code par code, chacun à son taux,
  au lieu d'être comparé au taux d'un seul code. Réversible.
- **C-3a-14** (développement de 83-3a) — Le côté où tombe une contribution d'impôt se lit en appliquant
  `effet_sur_les_totaux` à la contribution **ramenée à un montant unité** : le côté reste défini pour un montant nul et
  aucun numéro de chiffre n'est relu. Réversible.
- **C-3a-15** (développement de 83-3a) — Le montage commun des tests par HTTP du décompte (`Ctx`, `setup`, `setup_a` à
  horloge arrêtée, `inscrire`, `code`, `saisir`, `poser_sql`, `get`, `envoyer`, traces…) est extrait de
  `vat_form_e2e.rs` vers `tests/common/tva.rs` (AC-12) ; `vat_form_export_e2e.rs`, qui en recopie une partie (issue
  proposée par 83-4a), n'est pas touché ici. Réversible.
- **C-3a-16** (développement de 83-3a) — Dans `vat_concordance_e2e.rs`, la TVA d'un code d'achat au crédit de la TVA due
  (`TAX_LINE_ON_OTHER_SIDE`) est posée par SQL direct et non saisie par l'API, pour ne pas dépendre de l'ordre des refus
  de fond de la saisie ; l'état est celui qu'admet le rang 6. Réversible.

- **C-2b-1** (développement de 83-2b) — Les deux clés d'écran du bloc des avertissements s'écrivent
  `vat-form-warnings-no-line` et `vat-form-warnings-show-uncounted` (pluriel, comme `vat-form-warnings-count` de 83-2a)
  et non `vat-form-warning-…` comme les nommait la fiche : la famille `vat-form-warning-` est celle des **titres**,
  et G33 (d) refuse toute clé de ce préfixe qui n'est pas le titre d'un code (`cle_du_titre_d_avertissement`) ; un code
  futur `VAT_FORM_NO_LINE` y entrerait aussi en collision. Alternative : une exception nommée dans G33 (d). Sans effet
  sur le comportement. Réversible.
- **C-2b-2** (développement de 83-2b) — Période par défaut (AC-3, C-2-9) : « la plus récente des périodes disponibles
  (provisoire) » se lit **la plus récente déjà commencée** au jour de Zurich. Une période future est provisoire et
  disponible (inscription ouverte) ; la lire à la lettre choisirait le dernier trimestre de l'année, encore à venir.
  Même règle dans la période par défaut d'une année et dans le calcul de l'E2E. Alternative : la lettre (trimestre
  futur). Réversible.
- **C-2b-3** (développement de 83-2b) — Une période d'adresse absente de la liste de son année, ou rendue
  `404 VAT_PERIOD_NOT_FOUND`, se normalise vers la période par défaut **de cette année** (règle de l'AC-3 restreinte à
  elle, comme au changement d'année) et non par la recherche sur toutes les années : l'année est valide et choisie.
  Alternative : relancer la recherche globale. Réversible.
- **C-2b-4** (développement de 83-2b) — Clés ajoutées à la liste de l'AC-12, faute de texte existant :
  `vat-form-detail-close` (bouton *Fermer le détail*), `vat-form-no-year-link` (texte du lien vers *Paramètres → TVA*)
  et `vat-form-column-note` (colonne de la mention des lignes non comptées) ; la colonne du libellé d'un chiffre réemploie
  `vat-form-column-description`. Sans effet sur le comportement. Réversible.
- **C-2b-5** (développement de 83-2b) — Sur une ligne 3xx/38x, le bouton du détail est le montant de l'**impôt** (nom
  accessible : chiffre, libellé, taux) ; la base reste un texte. Un seul bouton par ligne. Alternative : la base, ou les
  deux. Réversible.
- **C-2b-6** (développement de 83-2b) — L'E2E règle l'année TDFN sur l'année **suivante** (permis par l'AC-14) : l'année
  antérieure ne serait pas couverte par l'inscription de la recette (ouverte au 1er janvier de l'année précédente), et
  son motif serait `not_registered` au lieu de `method_not_served`. Réversible.
- **C-2b-7** (développement de 83-2b) — Les listes de périodes sont gardées par l'écran pour sa durée de vie (leur
  lecture n'écrit aucune trace) ; le formulaire ne l'est jamais (C-2-35). Les en-têtes (méthode, périodicité, mode,
  jours inscrits) se lisent de la liste, qui porte les mêmes valeurs que le formulaire, si bien qu'une période
  indisponible a aussi son en-tête. Réversible.
- **C-2b-8** (développement de 83-2b) — Fermer le détail **pousse** une entrée d'historique, comme l'ouvrir (Retour
  rouvre le détail fermé). Alternative : remplacer l'entrée. Réversible.
- **C-2b-9** (développement de 83-2b) — La rangée des exports se montre pour toute période choisie, boutons désactivés
  tant que le formulaire n'est pas affiché (chargement, période indisponible, erreur) ; le repère `<!-- 83-5b : bouton
  XML -->` y est posé. `VatFormScreen` reçoit `isAdmin` (lu de la session par la page) et `today` (jour de Zurich par
  défaut, donné par les tests). Réversible.
- **C-5b-23** (développement de 83-5b) — `XmlTva` porte les **éléments** du nom du fichier (bornes assujetties, provisoire,
  rectificatif, nom et langue de la société) ; le handler compose le nom par la fonction unique de 83-2a
  (`nom_du_fichier_aux_bornes` puis `build_filename`), la couche de services ne dépendant d'aucun module `routes`.
  Alternative : composer le nom dans le service (dépendance services → routes). Réversible.
- **C-5b-24** (développement de 83-5b) — La société se lit par `rapports::identite_societe` (nom et langue de la
  comptabilité, la même lecture que l'export PDF) plutôt que `companies::find_by_id`. Réversible.
- **C-5b-25** (développement de 83-5b, mécanisme de C-5b-22) — `BornesDuFichier.suffixe: Option<String>` devient
  `suffixes: Vec<String>` (chacun slugifié à part, dans l'ordre) ; les noms du PDF et du CSV ne changent pas (tests de
  83-2a inchangés et verts). Réversible.
- **C-5b-26** (développement de 83-5b) — Encodage de l'en-tête `Kesh-Vat-Xml-Report` : pourcent-encodage UTF-8 des seuls
  caractères de contrôle, de l'espace, de `%` et de tout octet non ASCII ; la ponctuation du JSON reste telle quelle
  (ASCII visible, admis dans un en-tête). Motif mesuré : avec l'ensemble d'`encodeURI` (guillemets et accolades encodés),
  le pire cas de l'AC-4 dépassait 3 072 octets et perdait ses messages. Décodé par `decodeURIComponent`. Réversible.
- **C-5b-27** (développement de 83-5b) — Les constatations de la crate sont provoquées dans `tests/common/constats_xml.rs`
  (appels directs à `generate`), lu par la garde G34 de `textes_coherents.rs` (qui en a besoin pour comparer variables
  et valeurs), et non dans le module de test de `vat_xml.rs` comme l'écrit l'AC-9 : une seule écriture des
  provocations. Réversible.
- **C-5b-28** (développement de 83-5b) — L'écran passe par un composant `VatFormXmlExport.svelte` monté au repère
  `<!-- 83-5b : bouton XML -->` dans un `{#key}` sur (année, période) ; `VatFormScreen.svelte` ne reçoit que ce montage
  et une ligne d'import (hors repère, inévitable). Ses tests Vitest vivent dans `VatFormXmlExport.test.ts` et
  `vat-xml.api.test.ts`, deux cas d'intégration dans `VatFormScreen.test.ts`. Réversible.
- **C-5b-29** (développement de 83-5b) — `CodeKesh::params` est la seule écriture des noms de valeurs d'une constatation
  de Kesh (constructeurs et garde G34). Clé neuve `vat-form-xml-warning-generic` pour un message omis par la borne de
  l'en-tête (C-5b-20). Réversible.
- **C-5b-30** (développement de 83-5b, reprise L6) — Scénario « exportation négative » (220 et 200 négatifs) ajouté aux
  scénarios de l'AC-11 (onze), validé contre le XSD comme les autres. Le numéro TVA de la fixture de `services_motif.rs`
  devient un UID fictif valide (`CHE100000012`) : la ligne 24 (XML) l'exige. Réversible.

- **C-0-12** (orchestrateur, 2026-12-06) — La partie B de 83-4a (familles d'acquisition de la décision Q-1-4) reste dans 83-4a, à six modules, par dérogation écrite à la règle de splitting : l'epic est à sa borne de dix stories, et le changement du jeu suisse se fait d'un seul tenant (gardes qui compteraient un jeu à moitié changé entre deux stories). Alternative écartée : une fille 83-4c (onzième story). Réversible : découpage possible au développement si la revue le demande.
- **C-0-13** (intégration de fin d'epic, 2026-12-08, après la fusion de l'Epic 82) — **#1849 (P4) traitée** : le
  dialogue « Remplacer le brouillon ? » de l'assistant TVA, désormais monté par `JournalEntryForm.svelte` pour
  `VatAssistant` (82-1b), disait encore « Continuer écrasera le brouillon actuel » (`vat-purchase-replace-message`, les
  quatre locales et le repli), alors que `applyAssistant` remplace les lignes et le journal et garde un libellé déjà
  saisi (`if (description.trim() === '') { description = result.description; }`, ligne lue). Phrase corrigée dans
  les quatre locales et le repli : « Continuer remplacera les lignes et le journal ; un libellé déjà saisi est
  gardé. » Le manuel (`ecritures-comptables.tex`, § « Remplacer le brouillon ») le disait déjà juste (« remplace les
  lignes, passe le journal … et garde un libellé déjà saisi ») : inchangé. Test :
  `JournalEntryForm.assistant.test.ts` (phrase lue dans le dialogue, libellé « Vente 1 » gardé après *Remplacer*). La
  clé garde son nom `vat-purchase-*` (renommer toucherait les gardes i18n sans effet visible). Réversible.
- **C-0-14** (intégration de fin d'epic, 2026-12-08) — Deux interactions sans conflit de texte entre les Epics 82 et
  83, résolues à la fusion : (1) **deux fonctions de tolérance identiques** — `tolerance_base_par_taux` (83-1a) et
  `tolerance_tva` (82-4a), toutes deux « seule écriture » de `0,01 × max(1, n)` — fondues en `tolerance_tva` (la
  83-1a l'appelait aussi depuis `vat_form.rs`) ; (2) **la phrase d'annulation d'un rapprochement**
  (`reconciliation-cancel-confirm-vat`), réécrite par les deux epics (82-5b : « une ligne de TVA ou un code TVA, la TVA
  de sa période » ; 83-6 : « des lignes codées de TVA, le décompte de sa période ») : la forme de l'Epic 83 est
  gardée, elle dit la même chose depuis que le décompte lit les lignes codées, et l'explication de la 82-5b (une
  règle codée écrit une ligne de TVA due ou une base codée) passe au commentaire et au manuel. Journal :
  `fusions.md` de l'epic. Réversible.
- **C-0-15** (intégration de fin d'epic, 2026-12-08) — Le lien de la phrase des documents non codés de la concordance
  (83-3b, AC-6, L7) vers l'écran du recodage de l'Epic 82 (`/journal-entries/vat-recoding`) n'est montré qu'à
  l'Administrateur et au Comptable, les seuls rôles que cet écran admet (sa garde de route renvoie la Consultation à
  la liste des écritures). Clé neuve `vat-form-concordance-uncoded-link` (quatre locales), manuel complété, tests
  `VatConcordanceSection.test.ts`. Alternative : le lien pour tous — écartée, il mènerait la Consultation à une
  redirection muette. Réversible.

- **C-6-8** (développement de 83-6, solde ; revue P2 de 83-3b, L1) — **Règle du PDF du décompte : le deux-points
  s'écrit collé au mot qui le précède (« Numéro TVA: CHE-… », « Établi le: 10.07.2025 »), en dur dans le code, jamais
  dans une locale** — comme les sections de la 83-3b. Les deux lignes d'en-tête de la 83-2a (`pdf/vat_form.rs`, numéro
  TVA et date d'établissement) s'y alignent. Hors de la règle : l'en-tête commun des rapports (`draw_header_with`,
  « Période : … »), partagé par tous les PDF, non touché. Alternative : l'espace insécable avant « : » partout (usage
  français) — écartée, la 83-3b ayant fixé l'autre forme. Sans effet sur les livres. Réversible. *(Annoté le
  2026-12-08 : le correctif, d'abord fait, a été retiré par un commit de retour — le mainteneur avait fait entrer
  #1692 et #1849 dans le plafond de trois du solde (C-6-15) —, puis **rétabli** (`eaa3d6079`, C-6-16) : la règle est
  appliquée. Revue P1 : la ligne « Période » de l'en-tête du seul PDF du décompte s'y aligne aussi ; l'en-tête des autres rapports garde « Période : » (exports figés par la NFR-46-1).)*
- **C-6-9** (développement de 83-6, AC-15) — Le solde retient, par la règle de tri de l'AC-15 (bug avant test ou dette,
  puis priorité, puis coût ; modules hors des six exclus) : (1) l'export en vol qui grise les boutons de la période
  suivante (83-2b P3-L2, P4, `bug`), (2) le deux-points du PDF (83-3b L1, P4, `bug` cosmétique), (3) le test de la
  branche « taux postérieur, base au débit » (83-4a P2 L3, P3, test manquant), écrit **dans `kesh-api`** (par HTTP)
  et non dans `kesh-core`, hors des six modules. Écartés : le CSV sans catégorie (#1 de `issues-a-ouvrir.md`, exige
  `kesh-core`), la concordance en 500 sur donnée corrompue (#6, `kesh-core` et `kesh-db`), le code d'acquisition de
  développement (#5, `kesh-db`), le test `VatRecoverableDeferred` (83-3a LOW-3, test pur de `kesh-core`), les libellés
  cp1252 (#2, issue antérieure #943), `span.enter()` (#3) et le montage e2e commun (#4) (dette, au-delà du plafond).
  Réversible (le mainteneur peut échanger un retenu contre un écarté). *(Annoté le 2026-12-08 : remplacé par
  C-6-15.)*
- **C-6-15** (développement de 83-6, AC-15, décision du mainteneur transmise par l'orchestrateur le 2026-12-08) — Le
  mainteneur fait entrer **#1692** (P3, le manuel ne dit pas ce que le décompte ne lit pas) et **#1849** (P4, texte
  du dialogue de l'assistant TVA, traitée par l'orchestrateur après la fusion de l'Epic 82) **dans** le plafond de
  trois. Le solde de 83-6 garde donc #1692 (paragraphe « Ce que le décompte ne lit pas » du § du décompte, partie B)
  et le premier de son propre tri, l'export en vol (83-2b P3-L2) ; le deux-points du PDF (83-3b L1) et le test de la
  branche « taux postérieur, base au débit » (83-4a L3), déjà commités, sont retirés par deux commits de retour
  (jamais de `reset`) et restent en issues à ouvrir. Réversible.
- **C-6-10** (développement de 83-6, AC-4) — La redirection de `/reports?tab=vat…` se fait dans l'effet qui applique
  l'adresse, **avant** `parseReportUrl` (qui ignorerait l'onglet inconnu et ouvrirait le Bilan), par
  `goto('/vat', { replaceState: true })` ; un E2E la joue de plus (`reports.spec.ts`). Réversible.
- **C-6-11** (développement de 83-6, AC-5) — Les scénarios neufs du test de la recette s'appellent `S19a` à `S19d`
  (`S18` était déjà pris par « identite.txt ») ; la sonde lit `.year` sur un `200` et `.error.code` sur un `409`, et
  son échec est un code 12 (phase 2). Le contrôle « aucun exercice ne couvre le jour », qui ne servait qu'à la requête
  de l'ancien rapport, part avec elle. Réversible.
- **C-6-12** (développement de 83-6, solde) — L'export en vol de l'écran du décompte porte la période qu'il exporte
  (`$state.raw`, identité d'objet) : il ne grise que les boutons de sa période, et sa fin ne libère que lui. Réversible.
- **C-6-13** (développement de 83-6, AC-1) — Le test de l'AC-1 vit dans un fichier dédié court,
  `crates/kesh-api/tests/ancienne_route_tva_e2e.rs`, et non dans `vat_form_export_e2e.rs` (montage différent : deux
  serveurs, dont un sur un dossier statique réel). Réversible.
- **C-6-14** (développement de 83-6, AC-2) — Le commentaire d'en-tête du groupe des clés `reports-vat*` existait dans les
  **quatre** catalogues (traduit : « MWST-Bericht », « Rapporto IVA », « VAT report »), non dans le seul fr-CH : retiré
  des quatre, avec le commentaire de `reports-nav-vat-accounts` (« Story 55-2 (AC-6) … »). Sans effet. Réversible.

- **C-6-16** (orchestrateur, 2026-12-08) — Plafond du solde de 83-6 (trois issues) dépassé de deux : le deux-points du PDF (83-3b L1) et le test « taux postérieur, base au débit » (83-4a L3) sont des LOW du périmètre de l'epic, corrigés dans la story selon la règle du mainteneur du 27.11 (un LOW du périmètre se corrige dans la story ou la PR ; seuls les LOW hors périmètre vont en issue). Rétablis par `6239495cd` et `eaa3d6079` après leur retrait. *(Annoté le 2026-12-08 : avec le LOW-3 de la 83-3a, corrigé à la même règle, le plafond est dépassé de **trois**.)*
  *(Annoté le 2026-12-08, revue de code P1 : même règle, le LOW-3 de la 83-3a — test pur de la concordance rendu vrai
  d'avance par le filtre de son montage, cas `VatRecoverableDeferred` absent — est corrigé dans la story
  (`vat_concordance_tests.rs`, `kesh-core`, hors des six modules : un test seul, aucune ligne de production), et sort de
  la liste des issues à ouvrir ; le plafond du solde est dépassé de trois en tout. Mutations jouées, consignées au
  Change Log.)*

## Questions produit

- **Q-4a-1** (développement de 83-4a, C-4a-12) — Avec la décision L5, une **vente** de 2024 au crédit dont la TVA est
  saisie à l'ancien taux (erreur de taux, non une contre-passation) va au 302 à 7,7 % au lieu du 303 : le formulaire ne
  distingue pas une contre-passation d'une vente fausse (il ne lit pas la provenance d'une écriture). Faut-il un
  avertissement non bloquant pour un groupe au crédit routé au chiffre ancien ? Suivi : non (la concordance, 83-3a, ne
  voit pas d'écart puisque la TVA correspond à un taux ; l'écran montre le chiffre). Non bloquante.
  **Tranchée le 2026-12-07 par le décideur TVA** : signaler sans bloquer, contre-passation exemptée ; appliquée à la
  revue de code P1 de 83-4a (C-4a-14).
- **Q-4a-2** (développement de 83-4a) — Le test e2e de la concordance de l'AC-7 (`vat_concordance_e2e.rs`) ne peut s'écrire
  ici : le fichier naît avec 83-3a, développée après 83-4a (ordre C-0-9). Suivi : reporté à 83-3a (à ajouter aux reprises
  croisées) ; l'extraction des unités ne change pas `avertissements_du_groupe` (tests de 81-4b inchangés et verts), et
  la moitié « formulaire » de l'AC-7 (avertissement pour l'écriture non scindée seule) est couverte par l'e2e de l'AC-8.

- **Q-5a-1** — Licence des XSD eCH-0217 et de l'exemple officiel : peut-on les versionner (test XSD en CI) ? En
  attendant, tests ignorés et `KESH_ECH0217_DIR` (C-5a-3).
- **Q-5a-2** — Les points non confirmés de la crate (constantes nommées) : périodicité du taux forfaitaire
  ({3, 12} mois), TVA-0005 sans les acquisitions, et le comportement du portail (TVA-0006 sur la ligne 383
  agrégée, import des types 2 et 3).
- **Q-1-1** (fiche 83-1) — Codes étrangers au 200/220/221 : la note sur la TVA étrangère (§ 5.2, ligne TVA-3.1)
  compte toute base codée au 200 et au `form_box` ; les consignes de l'epic et son § 7 excluent toute ligne non
  `CH`. Suivi : filtre `CH` pour tous les chiffres.
- **Q-1-2** (fiche 83-1) — Jusqu'à l'Epic 85, la validation d'une facture n'écrit pas de lignes codées : une vente
  facturée n'entre au formulaire qu'une fois recodée (Epic 82). Remplacer l'ancien rapport (83-2) dès cette
  release reste-t-il le choix du mainteneur ?
- **Q-1-3** (fiche 83-1) — Diminution d'une vente non imposable (exportation) : nette au 220 (choix C-1-4) ou au
  235 ? — *Tranchée par le décideur TVA le 2026-12-06 : une diminution hérite du code de la ligne diminuée ; une exportation diminuée (code
  d'exportation négatif) réduit le 200 et le 220, jamais le 235 ; le code de chiffre 235 est réservé aux ventes
  imposables (calcul confié au développement de 83-1a ; C-0-11).*
  *(Version de la branche de 83-1a :)* 235 ? **Tranchée** (décideur TVA, transmise au développement de 83-1a le 2026-12-06) : la diminution hérite du code de la ligne diminuée ; une remise sur une exportation réduit le 200 et le 220, jamais le 235 ; le code de diminution est réservé aux ventes imposables (C-1a-15).
- **Q-1-4** (fiche 83-1) — Impôt préalable des acquisitions : au 400 (constante, choix C-1-7) ou au 405 selon la
  nature de l'acquisition ? — *Tranchée par le décideur TVA le 2026-12-06 : deux familles, `APSETRM`/`APSETRMRED` (dette au 38x, déduction au 400) et
  `APSETRI`/`APSETRIRED` (dette au 38x, déduction au 405), qui remplacent `APSETR`/`APSETRRED` ; Kesh propose la famille
  qui correspond au défaut du compte (IPM ou IPI). Appliquée par 83-4a, partie B (C-4a-1 à C-4a-3, C-0-11).*
- **Q-1-5** (fiche 83-1) — Contre-prestations reçues : refusées jusqu'à l'Epic 87, même pour une année sans ligne
  différée (choix C-1-3).
- **Q-1-6** (fiche 83-1) — Le 500 du XML (base × taux, `kesh-vat`) peut différer de quelques centimes de celui du
  formulaire (lignes de TVA passées) : 83-5b passe-t-il le 500 du grand livre (contrôlé par TVA-0006) ou laisse-t-il
  la crate le calculer ?
- **Q-1-2, annotation** (fiche 83-1, validation P1) — Tranchée par le mainteneur : l'ancien rapport est remplacé dans
  cette release (83-2), sans dépréciation ni note de « limite provisoire » ; rien à décider.
- **Q-1-7** (fiche 83-1, validation P1) — Une écriture contre-passée dans la même période (erreur de saisie) montre la
  vente au 200 et sa contre-passation au 235, sans netting (règle de la conception) ; le 299 est juste. L'écran (83-2)
  doit-il netter une telle paire ?
- **Q-1-8** (fiche 83-1, validation P2) — Une diminution datée de 2024 ou après sur une vente de 2023 (7,7 %) prend le
  chiffre et le taux de la date de l'écriture (303, 8,1 %) alors que sa TVA est à 7,7 % : le 500 reste juste, la ligne
  303 et le XML (base × taux) non. Le formulaire depuis 2024 porte-t-il encore 302/312/342, et la diminution doit-elle
  suivre le taux de l'opération d'origine ? À trancher avant 83-5b. — *Tranchée par le décideur TVA le 2026-12-06 : une diminution d'une vente ancienne va au chiffre et au
  taux anciens tant que le formulaire les porte (calcul de 83-1a) ; une diminution hérite du code de la ligne
  diminuée. Q-5b-7 sans objet (C-0-11).*
  *(Version de la branche de 83-1a :)* suivre le taux de l'opération d'origine ? À trancher avant 83-5b. **Tranchée** (décideur TVA, transmise au développement de 83-1a le 2026-12-06) : la diminution va au chiffre de l'ancien taux, tant que le formulaire en vigueur le porte ; mise en œuvre C-1a-14.
- **Q-3-1** (fiche 83-3) — Écriture de décompte de la même période (Epic 84) : l'exclure du membre grand livre ou la
  lister ? Suivi en 83-3 : rien (elle n'existe pas) ; à trancher au kickoff de l'Epic 84.
- **Q-3-2** (fiche 83-3) — La part déductible lue est celle du code aujourd'hui : un changement après coup fait
  apparaître des écarts base × taux sur les écritures passées. Dater la part ? Suivi : part du code.
- **Q-3-3** (fiche 83-3) — L'écriture du bilan d'ouverture porte, sans code, le solde reporté de la TVA due : écart
  « sans code » dans la première période assujettie. L'écarter ? Suivi : listée. — *Tranchée par le décideur TVA le 2026-12-06 : limite acceptée jusqu'à l'Epic 85, écrite aux notes de version (83-3a, 83-6).*
- **Q-3-4** (fiche 83-3) — Jusqu'à l'Epic 85, toute facture et tout avoir écrivent une TVA sans code : écarts « sans
  code » tant que non recodés (Epic 82) ; l'écran le dit en une phrase. Regroupement par document voulu ? Suivi :
  non (C-3b-2). — *Tranchée par le décideur TVA le 2026-12-06 : limite acceptée jusqu'à l'Epic 85, écrite aux notes de version (83-3a, 83-6).*
- **Q-4-1** (fiche 83-4) — Un champ « motif » distinct du libellé ? Suivi : le libellé suffit.
- **Q-4-2** (fiche 83-4) — L'excès de déduction doit-il bloquer le XML (83-5b) ? Suivi : non bloquant.
- **Q-4-3** (fiche 83-4) — Un chiffre 410, 415 ou 420 négatif : déclaré négatif, ou reporté en sens inverse ? Suivi :
  montré tel quel, averti.
- **Q-4-4** (fiche 83-4) — Scission des acquisitions partiellement déductibles à la saisie : dans quel epic ?
- **Q-4-5** (fiche 83-4a) — `nonDeductible` doit-il porter un total général ? Suivi : non, l'écran peut le sommer
  (83-3b).
- **Q-2-1** (fiche 83-2a) — Langue du PDF : la société (choix C-2-3) ou l'utilisateur, ou le français comme les
  autres PDF ? — *Tranchée par le décideur TVA le 2026-12-06 : la langue de la comptabilité (`companies.accounting_language`, ce que C-2-3 appelle
  « langue de la société ») ; 83-2a AC-5.*
- **Q-2-2** (fiche 83-2a) — Le PDF doit-il porter en annexe les lignes comptées (aujourd'hui : CSV seulement) ?
- **Q-2-3** (fiche 83-2b) — Une écriture contre-passée **dans la même période** apparaît au 200 et au 235 (Q-1-7) :
  faut-il la « netter » à l'écran ? Suivi : non (le formulaire de 83-1 fait foi).
- **Q-2-4** (fiche 83-2c, reprise par 83-6) — Faut-il garder la redirection de `/reports?tab=vat` au-delà de cette
  release ?
- **Q-2-5** (fiche 83-2c, reprise par 83-6) — La recette de montée perd sa seule sonde « lecteur filtré par type de
  ligne de facture » : acceptable, puisque plus aucun rapport ne filtre ainsi ?
- **Q-6-1** (fiche 83-6) — Le mainteneur veut-il donner une liste d'issues peu coûteuses des modules touchés ? Suivi :
  aucune.
- **Q-2-6** (fiche 83-2a, validation P1) — Valeur de la ligne de total d'une acquisition à plusieurs taux au PDF.
  **Tranchée par C-2-23** : celle du XML (même fonction de la crate, test de comparaison en 83-5b).
- **Q-4-6** (fiche 83-4a, validation P1) — Dater la part déductible d'un code (colonne datée, Epic 84 au plus tôt) ou
  refuser son changement sur un code employé ? Suivi : part du code aujourd'hui (C-4-13). **Réponse de Q-3-2.**
- **Q-5b-1** (fiche 83-5b) — Seuil de refus ou écriture d'ajustement quand le 500 du XML diffère de celui du grand livre ?
  Suivi : avertissement (C-5b-3). — *Tranchée par le décideur TVA le 2026-12-06 : écart signalé (avertissement), ni seuil ni écriture ; limite acceptée aux notes de
  version (83-5b, 83-6).*
- **Q-5b-2** (fiche 83-5b) — Type 2 sans contrôle d'un premier dépôt : convient-il ? Suivi : oui, type 3 refusé (C-5b-4). — *Tranchée par le décideur TVA le 2026-12-06 : type 3 refusé jusqu'à l'Epic 84 ; limite acceptée aux notes de version (83-5b, 83-6).*
- **Q-5b-3** (fiche 83-5b) — Bornes du fichier : assujetties (C-5b-5) ou calendaires ? Suivi : assujetties.
- **Q-5b-4** (fiche 83-5b) — Période en cours : servie avec avertissement (C-5b-6) ou refusée ? Suivi : servie.
- **Q-5b-5** (fiche 83-5b) — Avertir quand l'UID de l'inscription et `companies.ide_number` diffèrent ? Suivi : non.
- **Q-5b-6** (fiche 83-5b) — Restreindre le XML au Comptable ? Suivi : tous rôles (C-5b-17).
- **Q-5b-7** (fiche 83-5b, validation P2) — Q-1-8 reste ouverte, **non bloquante** pour 83-5b : la route sert le formulaire
  de 83-1a quelle que soit la réponse.
- **Q-5b-8** (fiche 83-5b, validation P3) — Si le XSD refuse un décompte sans ligne de taux ou une base négative :
  contrôle `KESH_` neuf ou autre écriture ? Non bloquante.

**Mises à jour de questions existantes (validation P-n, 2026-12-06)**
- **Q-1-6** — *Tranchée par C-5b-3 (83-5b) : 500/510 calculés par la crate, écart avec le grand livre avertie.*
- **Q-1-8** — *Non bloquante pour 83-5b (Q-5b-7) : la route sert le formulaire de 83-1a quelle que soit la réponse ;
  « à trancher avant 83-5b » ne vaut plus.* *(Annoté le 2026-12-06 : tranchée par le décideur TVA le 2026-12-06, C-0-11.)*
- **Q-2-6** — *Tranchée par C-2-23.*
- **Q-3-2** — *Réponse : C-4-13 / Q-4-6 (83-4a) : part du code aujourd'hui, documentée et fixée par un test.*
- **Q-1a-1** (développement de 83-1a, C-1a-19) — Les chiffres 500 et 510 du formulaire portent le solde exact (quatre
  décimales au plus) et `payableRounded` l'arrondi (5 centimes ou centime). Le formulaire imprimé (83-2) doit-il
  montrer l'arrondi au 500/510 ? Suivi : la fiche (AC-10) — exact au chiffre, arrondi à `payableRounded`.
