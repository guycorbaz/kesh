# Story 83-4a — Corrections de l'impôt préalable et part déductible : le calcul et l'API

Status: done

<!-- Fiche fille de 83-4 (`83-4-corrections-impot-prealable.md`, `split`), écrite par bmad-create-story le
2026-12-06, en autonomie, sur `epic/tva-3-xml` (tête 7e80b426e ; 83-1 rédigée, en validation, non développée).
Les numéros de ligne cités sont ceux de ce commit. Depuis, 83-1 a été découpée (C-0-6) en **83-1a** (calcul pur,
`kesh-core` : `83-1a-formulaire-effectif-calcul-pur.md`) et **83-1b** (lecture, service, routes, documentation :
`83-1b-formulaire-effectif-lecture-routes.md`) ; la validation P1 de cette fiche (2026-12-06) a reporté toutes les
références vers les filles, avec leurs numéros d'AC (les numéros de la mère ne valent plus). La section Dépendances
dit ce que cette story en attend, à recontrôler à l'étape 0 du développement. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective**,
je veux **que le formulaire calculé par Kesh liste mes corrections de l'impôt préalable avec leur motif, me dise, code
par code, la part d'impôt préalable non déductible attendue et ce que j'ai déduit, et m'avertisse d'une déduction
au-delà de la part déductible**,
afin de **justifier mes corrections et de ne pas sur-déduire sans le voir** (art. 29 à 33 LTVA, #393).

- Fille **serveur** de 83-4 (fiche mère : contexte établi au code, choix C-4-1 à C-4-6, questions Q-4-1 à Q-4-4,
  limites, ce qui reste ouvert de #393). Écran et PDF : 83-3b (`83-3b-concordance-corrections-ecran.md`, ex-83-4b
  regroupée avec l'écran de la concordance, C-0-7).
- **Issue** : commits `refs #393` ; aucune fermeture (#393 reste ouverte, mère § « Ce qui reste ouvert »).
- **Aucune migration**, aucune route neuve. La partie A (AC-1 à AC-10) ne change **aucun chiffre** : elle ajoute des
  champs d'information et deux avertissements non bloquants au `FormulaireTva` de 83-1a. La partie B (AC-11 à AC-17,
  décision du décideur TVA du 2026-12-06, Q-1-4) remplace les deux codes d'acquisition du jeu suisse par **deux
  familles** et route le côté impôt préalable d'une acquisition au **400 ou au 405 selon le code** : seul ce chiffre
  change (une acquisition de la famille « investissements » passe du 400 au 405).
- ⚠️ **Splitting** : avec la partie B, la story touche **six** modules (§ *Splitting préventif*) ; elle reste **une
  seule story**, par **dérogation écrite** (section « Dérogation règle de splitting », décision C-0-12 de
  l'orchestrateur) ; ordre des tâches : T0, T8 à T12 (partie B), puis T1 à T7 (partie A).
- **Méthodes et modes** : le formulaire n'est servi qu'en méthode effective, contre-prestations convenues, sur une
  période couverte par une inscription (83-1a AC-2, 83-1b AC-2 : `409 VAT_FORM_UNAVAILABLE`, motifs
  `method_not_served` pour la TDFN et le taux forfaitaire, `consideration_not_served` pour le mode reçu,
  `not_registered`, `year_not_set`). Les champs et avertissements de cette story n'existent donc qu'en effective
  convenue ; en TDFN, le 415 relève de l'Epic 86 (conception § 3.1, « Viennent ensuite 415 ») ; les rôles différés ne
  sont jamais lus (83-1a AC-4).

## Ce que la conception demande (recopié, fait foi pour le développement)

- § 3.1, déductibilité : « la part non déductible d'un code d'achat (`deductible_pct` < 100) ne va pas sur le compte
  d'impôt préalable. À la saisie, Kesh scinde la ligne de TVA en une part déductible (compte de TVA) et une part non
  déductible, portée au compte de la charge. Les corrections globales (double affectation, art. 30 ; part privée,
  art. 31 ; subventions, art. 33 al. 2) passent par des écritures codées 410, 415 ou 420. »
- § 3.1, tableau : « 410, 415, 420 — lignes des codes `correction` (dégrèvement ultérieur, corrections,
  réductions), **avec le motif de l'écriture** ».
- § 0, principe 5 : « Kesh refuse l'impossible, avertit sur le discutable ».
- § 1.3 : « Kesh ne recalcule pas : la TVA déductible est celle qui a été facturée » — d'où : la part non déductible
  est une **information attendue**, jamais un chiffre recalculé (C-4-3).
- **Décision du décideur TVA (2026-12-06, Q-1-4)** : deux familles explicites pour l'impôt sur les acquisitions,
  construites comme IPM et IPI — **APSETRM et APSETRMRED** (dette au 38x, déduction au 400) ; **APSETRI et
  APSETRIRED** (dette au 38x, déduction au 405). Elles **remplacent APSETR et APSETRRED** du jeu suisse. Commodité :
  Kesh propose APSETRM sur un compte dont le code par défaut est IPM, APSETRI sur un compte en IPI.

## Critères d'acceptation

**AC-1 — La liste des corrections et leur motif.** `FormulaireTva` gagne `corrections: [{ box, entryId,
entryNumber, entryDate, vatCodeId, vatCode, reason, amount }]` : une entrée par **(écriture, chiffre, code)** dont au
moins une ligne porte une contribution (`contributions` de `lines`, 83-1a AC-12) au chiffre
`CHIFFRE_DEGREVEMENT_ULTERIEUR`, `CHIFFRE_CORRECTION_PREALABLE` ou `CHIFFRE_REDUCTION_DEDUCTION` (constantes publiques
de `vat_form.rs`, 83-1a AC-8 : **aucun littéral 410, 415 ou 420** dans le code de production de la story ; la garde
mécanique de 83-1a AC-5 ne vise que les 3xx, celle-ci se vérifie à la revue et au `grep -nE "\b4(10|15|20)\b"` du
code ajouté, sortie au Dev Agent Record) ; `amount` = somme des contributions de ces lignes à ce chiffre (signée
comme le chiffre) ; `reason` = le **libellé de l'écriture** (`description` de la ligne de détail, 83-1a AC-12),
jamais vide (C-4-2 ; contrainte `chk_journal_entries_description_nonempty`,
`20260412000001_journal_entries.sql:31`). Ordre : chiffre, date, numéro d'écriture, `entryId`, code. La liste est
**dérivée des `lines` contributives** par une fonction pure unique de `kesh-core` (aucune seconde lecture, aucun
second calcul des chiffres). **Invariant** : pour chacun des trois chiffres, la somme des `amount` égale le chiffre —
test de propriété (générateur de 83-1a AC-6) et assertion dans chaque test e2e de la story. Un chiffre sans ligne
contributive n'a aucune entrée ; une ligne hors des jours inscrits ou non résolue n'a pas de contribution, donc pas
d'entrée. `corrections` et `nonDeductible` (AC-3) sont **toujours sérialisés**, listes vides comprises.

**AC-2 — Unités de comparaison : une seule règle, celle de la saisie, extraite.** La formation des unités de 81-4b
s'**extrait** de `avertissements_du_groupe` (`vat_lines.rs:534-647`) en **une** fonction publique de `vat_lines.rs`
(`unites_de_comparaison`, nom au choix du développement), qu'appellent `avertissements_du_groupe` — **sans
changement de comportement** : les tests de 81-4b, et ceux de 83-3a qui la réemploie, restent verts sans
modification — **et** le formulaire ; aucune seconde écriture de la règle dans `vat_form` (C-4-14). Ses entrées sont,
par ligne du groupe, le débit, le crédit, le rôle du compte, le rôle de ligne et la base déclarée (vue minimale que
chaque appelant construit, depuis `LigneACoder` ou `LigneCodeeLue`) ; elle rend chaque unité avec son **côté**
(`est_cote_impot_prealable`, `vat_lines.rs:437`, rendue `pub` par 83-1a AC-7), ses lignes `tax`, sa **base**, et sa
**tolérance** (`tolerance_de_comparaison`, AC-4). La règle, inchangée :
- chaque ligne `tax` qui porte `vat_base_amount` forme sa propre unité, de base = la base déclarée ;
- les autres lignes `tax` forment **une unité par côté** avec les lignes `base`, de base = `|Σ (débit − crédit)|`
  des lignes `base` (fonction `montant`, `vat_lines.rs:392`).

Le formulaire l'applique **dans `calculer_formulaire`**, sur `EntreeFormulaire.lignes` et `.codes` (le `lines` du
résultat ne porte ni le rôle du compte ni la part déductible), aux lignes `CH` de rôle `base` ou `tax`, datées d'un
jour inscrit (`inscription_a_la_date`, 83-1a AC-13 : **le même prédicat**, aucune copie), d'un code présent dans
`codes`, de genre `purchase` ou `acquisition` et de `deductible_pct` < 100, regroupées par **(écriture, `vat_group`)**
— lecture du groupe pour l'information seulement, jamais pour un chiffre (consignes de l'epic). Il **ne garde que les
unités du côté de l'impôt préalable** : une unité du côté de la TVA due (acquisition) n'entre ni à la base, ni à
l'attendu, ni au déduit — sans quoi une acquisition saisie avec sa ligne de base, sa ligne de TVA due à base déclarée
et sa ligne d'impôt préalable compterait deux fois sa base (cas admis par 83-1a AC-4, `VAT_FORM_DECLARED_BASE_IGNORED`).
Un groupe **sans unité du côté de l'impôt préalable** (aucune ligne `tax` : code à 0 % ou TVA oubliée ; acquisition
sans ligne d'impôt préalable) forme **une** unité de **déduit nul**, de base `montant` des lignes `base`, ou, si le
groupe n'en a pas, la somme des bases déclarées de ses lignes `tax` du côté de la TVA due.
**Signe** : chaque montant d'une unité est signé dans le sens d'un achat — le signe est celui de `Σ (débit − crédit)`
des lignes `base` du groupe ; à défaut, celui des lignes `tax` de l'unité (côté de l'impôt préalable, débit positif) ;
à défaut (unité de déduit nul d'une acquisition sans base), celui de `Σ (crédit − débit)` des lignes de TVA due. Une
unité dont les bases sont au crédit (avoir fournisseur, contre-passation) est négative. Tests purs : un groupe 1 base /
1 `tax` ; 2 bases / 1 `tax` ; 1 `tax` à base déclarée sans base ; groupe sans `tax` ; contre-passation (négatif) ;
acquisition à deux lignes `tax` sans ligne de base (seul le côté de l'impôt préalable est « déduit ») ; acquisition à
ligne de base, ligne due à base déclarée et ligne d'impôt préalable (base comptée **une** fois) ; acquisition sans
ligne d'impôt préalable (unité de déduit nul, base déclarée de la ligne due) ; `avertissements_du_groupe` rend les
mêmes avertissements avant et après l'extraction (tests de 81-4b inchangés).

**AC-3 — La part non déductible par code (information).** `FormulaireTva` gagne `nonDeductible: [{ vatCodeId,
vatCode, kind, box, category, rate, deductiblePct, base, expectedTax, expectedDeductible, expectedNonDeductible,
deductedTax }]`, une entrée par **(code, taux)**, triées par code court (`vatCode`), puis `vatCodeId`, puis taux
décroissant, l'entrée de taux `null` en dernier, pour les seuls codes de l'AC-2 ayant au moins une unité dans la
période. Par unité : `taux` = taux de la catégorie du code à la date de l'écriture, lu dans `EntreeFormulaire.taux`
(`TauxParDate`, 83-1a AC-14), que la lecture historique de 83-1b remplit **pour toute ligne dont le code porte
une catégorie, tous genres** (83-1b AC-5, AC-6, D-1b-4 : les codes d'achat y sont déjà ; la **partie A** ne touche pas
`kesh-db`, C-4-15 annoté — seule la partie B le touche, T10) ; `attendu = tva_attendue(|base|, taux, None)` (`vat_lines.rs:732`) ;
`(déductible, non déductible) = scinder_tva(attendu, pct)` (`:724`) ; `déduit = Σ (débit − crédit)` des lignes `tax` de
l'unité (côté de l'impôt préalable) ; base et attendus signés par l'unité (AC-2). L'entrée somme ses unités. `box` = le
`form_box` du code (`purchase` : toujours posé, `categorie_exigee`, `vat_codes.rs:302-310`) ou, pour une acquisition,
son **chiffre de déduction** (AC-11 : 400 ou 405 selon le code, la constante `CHIFFRE_PREALABLE_DES_ACQUISITIONS` pour
un code antérieur sans chiffre) ; montants, taux et parts sérialisés en **chaînes** comme le reste du
résultat (83-1a AC-14), et tout champ `box` s'appelle `chiffre` en Rust avec `#[serde(rename = "box")]` (83-1a, C-1a-10),
dans `corrections` comme dans `nonDeductible` ; `deductiblePct`
= la part du code **aujourd'hui** (`CodeDuFormulaire.deductible_pct`, C-4-13). Taux absent à la date → `rate`,
`expectedTax`, `expectedDeductible`, `expectedNonDeductible` à `null` pour l'unité, et l'entrée de ce taux porte ces
champs à `null` ; aucun avertissement neuf : l'entrée à `null` est elle-même le signal, que l'écran affiche (83-3b)
(C-4-9, annoté). **Aucun chiffre ne dépend de cette section** : test de propriété — le même jeu de lignes, avec
`deductible_pct` tiré au hasard dans 0 à 100 pour chaque code d'achat, rend des `figures`, `suppliesPerRate`,
`acquisitions` et `totals` identiques. Test de parité avec la saisie : une écriture construite comme le plan du bouton
(`taxLineOffer`, `frontend/src/lib/features/journal-entries/vat-lines.ts:435-496` : part déductible `scinder_tva(line_vat_amount(base, taux), pct).0` sur
`VatRecoverable`, reste sans code sur la charge), sur les vecteurs de `scinder_tva_suit_les_vecteurs`
(`vat_lines_tests.rs:347`), rend `deductedTax = expectedDeductible` exactement, et `expectedNonDeductible` égal au
montant de la ligne non codée.

**AC-4 — Avertissement : la part non déductible n'a pas été scindée.** Pour une unité gardée par l'AC-2 dont le taux
est connu, si `|déduit| > |attendu déductible| + tolérance de l'unité`, le formulaire porte l'avertissement
`VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT`, **non bloquant**, avec `lineId` (première ligne `tax` de l'unité), `expected`
(part déductible attendue) et `found` (déduit), en chaînes. Une unité de déduit nul ne l'émet jamais.
**Tolérance** : celle de 81-4b, extraite dans `vat_lines.rs` en une fonction publique
`tolerance_de_comparaison(nombre_de_bases: usize) -> Decimal` (`0,01 × max(1, n)` ; une unité à base déclarée
l'appelle avec 1) — **sauf si 83-1a l'a déjà extraite** : son développement (branche `e83-1a`, `vat_lines.rs`) écrit
`tolerance_base_par_taux(lignes_de_base: usize)`, de même valeur, et la déclare « seule écriture de la tolérance » ; le
T0 la retrouve, et c'est **elle** que cette story réemploie, sous son nom (aucune seconde fonction ; `tolerance_de_comparaison`
désigne alors cette fonction dans le reste de la fiche). Elle est appelée par `avertissements_du_groupe` (`:598`, `:641`, sans changement de comportement : les tests
de 81-4b restent verts) et rendue par `unites_de_comparaison` (AC-2) au formulaire. Un défaut de déduction (déduit
inférieur) n'est pas averti ici (C-4-4 : c'est un écart de la concordance). Tests purs : 50 % non scindé (déduit =
attendu entier) → averti ; scindé → rien ; écart d'un centime sur une base → rien, de deux centimes → averti ; 0 % avec
une ligne `tax` → averti ; contre-passation d'un achat non scindé → averti (valeurs absolues) ; 100 % → jamais (code
hors de l'AC-2).

**AC-5 — Avertissement : chiffre de correction négatif.** Si l'un des trois chiffres de correction (constantes de
l'AC-1) est **négatif** sur la période, le formulaire porte `VAT_FORM_CORRECTION_NEGATIVE`, **non bloquant**, avec
`box` et `lineId` (première ligne, dans l'ordre des `lines`, dont la contribution à ce chiffre est négative). Le
chiffre est rendu tel quel (C-4-6, Q-4-3). Tests : une correction 415 de mars contre-passée en août → le 3e trimestre
porte 415 négatif et l'avertissement, le 1er non ; correction et contre-passation dans la même période → 415 = 0, aucun
avertissement.

**AC-6 — Ni l'un ni l'autre ne bloque, et rien d'autre ne change.** Les deux codes neufs s'ajoutent à la liste fermée
de 83-1a AC-9 — `CodeAvertissementFormulaire` (`ALL`, `as_str`, réciproque) —, et `est_bloquant()`, **le seul endroit
où le caractère bloquant s'écrit**, rend `false` pour eux (aucune seconde liste, aucun `blocking: false` écrit
ailleurs). 83-5b ne refuse donc pas le XML pour eux (Q-4-2). Le test de 83-1a qui énumère les valeurs de
`est_bloquant()` passe de six à huit codes : c'est, avec l'ajout des champs neufs aux comparaisons de JSON entier, la
**seule** attente de 83-1a ou de 83-1b que la **partie A** change (la partie B en change d'autres, écrites à l'AC-11 et à
l'AC-15) ; tous les autres tests de 83-1a et 83-1b restent verts sans
modification (les constructions littérales de `FormulaireTva` des tests reçoivent seulement les deux champs neufs,
listes vides). Aucune ligne hors des jours inscrits n'entre en `corrections` ni en `nonDeductible` : tests purs — une
correction 415 et un achat à 50 % datés avant l'inscription (le prédicat de 83-1a AC-13) → aucune entrée, aucun
avertissement de cette story (celui de 83-1a, `VAT_FORM_LINE_OUTSIDE_REGISTRATION`, reste émis seul, une fois par ligne `tax`). La comparaison avec et sans lignes `DE` (83-1b AC-4) reste identique, les champs neufs compris — un code
`DE` partiellement déductible n'apparaît pas dans `nonDeductible` : test.

**AC-7 — La concordance ne voit pas d'écart dans une scission juste.** 83-3a (AC-6) juge l'écart base × taux par
`avertissements_du_groupe` elle-même, rendue publique, qui applique déjà la part déductible du côté de l'impôt
préalable (`tva_attendue(…, Some(pct))`, `vat_lines.rs:583`) ; cette story n'y ajoute aucune règle (C-4-5), et
l'extraction des AC-2 et AC-4 ne change pas son comportement. À l'étape 0 : si 83-3a, au développement, a écrit son
attendu autrement, la correction se fait **dans** `avertissements_du_groupe`, sans seconde règle. La part non déductible
portée **sans code** au compte de la charge n'est ni sur un compte de TVA ni codée : elle n'entre pas au mouvement
comparé et n'est pas un écart (83-3a teste déjà la scission juste à 60 %). Test e2e neuf, dans
`crates/kesh-api/tests/vat_concordance_e2e.rs` (83-3a) : code d'achat à 50 %, base 1000.00 au taux normal de la date,
TVA **non scindée** (TVA entière sur `VatRecoverable`) → **un** écart `TAX_AMOUNT_DEVIATION`, d'`expected` la part
déductible ; la même écriture scindée → aucun écart ; et le formulaire de la même période porte l'avertissement de
l'AC-4 pour la première seulement.

**AC-8 — Tests e2e du formulaire.** Fichier neuf `crates/kesh-api/tests/vat_form_deductibilite_e2e.rs` (montage de
`vat_form_e2e.rs` de 83-1b réemployé, aucun helper recopié — le mettre en commun dans le module d'aide des tests,
`crates/kesh-api/tests/common/`, s'il n'y est pas) :
- codes créés par l'API ou retrouvés **par genre, chiffre, catégorie et juridiction** (jamais par nom : consignes
  de l'epic) ; un code d'achat 400 au taux normal à `deductiblePct` « 50 » créé par `POST /vat-codes` (genre `purchase`,
  catégorie `normal`, `deductiblePct` en chaîne), dont le taux de la date figure à `nonDeductible[].rate` (le taux d'un
  code d'achat est lu, D-1b-4) ;
- une correction de part privée : écriture de libellé « Part privée du véhicule, art. 31 LTVA », ligne `tax` d'un
  code de genre `correction` et de chiffre 415 au crédit de `VatRecoverable`, base déclarée, contrepartie sans code
  → 415 au formulaire, `corrections` porte l'écriture avec ce `reason` ;
- un dégrèvement ultérieur (genre `correction`, 410, au débit de `VatRecoverable`) et une réduction pour subventions
  (420, au crédit) → une entrée chacun, invariant de l'AC-1 ;
- l'achat à 50 % scindé et non scindé (AC-3, AC-4) ; la contre-passation de la correction (AC-5) ;
- un code d'achat `DE` à 50 %, posé en fixture par SQL direct (l'API ne pose pas la juridiction ; patron de
  `vat_codes_e2e.rs:1005` et de 83-1b AC-4) : absent de `nonDeductible` et de tout avertissement ;
- la part déductible du code passée de 50 à 80 % par `PUT /vat-codes/{id}` après la passation : `nonDeductible` de la
  période suit la part d'aujourd'hui, aucun chiffre ne change (limite C-4-13, test qui la fixe) ;
- la clé d'API et le rôle Consultation lisent les champs neufs (route inchangée).

**AC-9 — Documentation de l'API.** `docs/api-external.md`, section de `GET /vat-periods/{year}/{period}/form` (écrite
par 83-1b, AC-8) : les champs `corrections` et `nonDeductible` (sens, signe, « information sans effet sur les
chiffres », taux `null` quand aucun taux n'existe à la date, part déductible **du code aujourd'hui**), les deux codes
d'avertissement et leurs champs, la phrase « le motif d'une correction est le libellé de l'écriture ». Gardes de
textes (`textes_coherents.rs`) vertes.

**AC-10 — Les titres des deux avertissements.** 83-2a (AC-7, C-2-21) veut, pour **chaque** code de
`CodeAvertissementFormulaire::ALL`, un **titre sans variable** `vat-form-warning-<suffixe>` dans les quatre
catalogues de `kesh-i18n` (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`), où le suffixe est le code sans
son préfixe `VAT_FORM_`, en minuscules, `_` → `-`, rendu par `cle_du_titre_d_avertissement` (écrite par 83-2a, AC-7, dans `services/formulaire_tva.rs` de 83-1b) ; sa garde
G33 (c) et (d) l'exige dans les deux sens, et dit que **83-4a** ajoute ses deux codes à `ALL` et leurs titres. L'ordre
de l'epic (83-2 avant 83-4) fait que 83-2a est fusionnée quand cette story se développe ; cette story pose donc, dans
un bloc `# Story 83-4a` des quatre catalogues, **deux** clés exactes : `vat-form-warning-non-deductible-not-split` et
`vat-form-warning-correction-negative`, **sans variable**. Texte français : « Impôt préalable déduit au-delà de la part
déductible » et « Chiffre de correction de l'impôt préalable négatif » ; les trois autres langues au glossaire
(`docs/i18n-glossaire.md`). Les messages détaillés à variables (`{found}`, `{expected}`, `{box}`) de 83-3b AC-9 sont
d'**autres** clés, que 83-3b pose (C-2-21) : cette story ne les pose pas. Test : G33 (c) et (d) verts ; si 83-2a n'est
pas fusionnée (ordre rompu), les deux clés se posent quand même ici et 83-2a les trouve (C-4-16).

### Partie B — Deux familles d'acquisitions (décision du décideur TVA du 2026-12-06, Q-1-4)

*Partie développée **en premier** (T8 à T12, après T0) : la partie A lit le chiffre de déduction (AC-3 → AC-11).
Pas de fille 83-4c (C-0-12 ; § « Dérogation règle de splitting »).*

**Établi au code (tête `ef9b6a1b9`), ce qui fixe la conception de la partie B :**
- un code `acquisition` n'a aujourd'hui **aucun** chiffre fixe : `VatCodeKind::form_boxes()` le rend vide
  (`vat_codes.rs:80-88`), `valider_code` refuse un chiffre posé (`FormBoxDerived`, `:333-335`), et
  `chiffre_du_code` rend le `form_box` **avant** toute dérivation (`vat_chiffres.rs:153-155`) ; le chiffre 38x de la
  dette se déduit de la date (382, puis 383) ;
- la base ne contraint `form_box` que par `chk_vat_codes_form_box` (100 à 999, `20261203000001_vat_codes.sql:69`) : la
  règle genre → chiffre vit dans `kesh-core` seul, donc **aucune migration** n'est nécessaire pour qu'un code
  d'acquisition porte un chiffre ;
- 83-1a (AC-7) envoie le côté impôt préalable d'une acquisition au chiffre `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (400,
  constante, C-1-7) ;
- le jeu s'installe par `install_swiss_set_in_tx` (`kesh-db/src/repositories/vat_codes.rs:457`), seul installateur,
  appelé par `POST /vat-codes/swiss-set` (`routes/vat_codes.rs:862`), par la finalisation de l'onboarding
  (`routes/onboarding.rs:1216`) et par la démo (`kesh-seed/src/lib.rs:435`) ; il parcourt `JEU_SUISSE`, insère les codes
  absents et **ne modifie aucun code existant** (81-1c AC-11) ; la démo ne code aucune ligne en `APSETR*` (aucune
  occurrence dans `kesh-seed`).

**AC-11 — Le chiffre de déduction d'une acquisition vient du code.** Pour un code d'acquisition, `form_box` porte
désormais le **chiffre de la déduction** (400 ou 405) ; le chiffre de la dette reste **déduit de la date** (38x). Une
fonction pure publique de `vat_chiffres.rs`, `chiffre_de_deduction(kind, form_box) -> Option<u16>` (nom au choix du
développement), rend, pour `acquisition`, le `form_box` posé **s'il appartient à `VatCodeKind::Acquisition.form_boxes()`**
(400 ou 405, AC-12), et sinon la constante `CHIFFRE_PREALABLE_DES_ACQUISITIONS` de 83-1a — pour un code **antérieur**
sans chiffre (bases de développement ou de démonstration nées avant cette story : comportement de 83-1a inchangé,
C-4a-1) **comme** pour un code antérieur à chiffre hors règle (l'ancien jeu de 81-1a portait des acquisitions à
`form_box = 383`, encore posées par SQL dans `vat_codes_e2e.rs:1056` et `vat_codes_repository.rs:386` : sans ce
filtre, leur impôt préalable irait au chiffre 383 de la dette) —, et `None` pour les autres genres. Test pur :
`chiffre_de_deduction(Acquisition, Some(383))` → la constante ; `Some(405)` → 405 ; `None` → la constante. `chiffre_du_code` **ignore** le `form_box`
d'une acquisition et rend toujours le 38x de la version (le test `acquisition_quelle_que_soit_la_categorie` gagne un
cas `form_box = Some(400)` et `Some(405)` → 382 / 383 ; `atDate.formBox` de `GET /vat-codes` reste le 38x). Le calcul
(`vat_form.rs`, 83-1a AC-7) route la ligne `tax` du côté de l'impôt préalable (`est_cote_impot_prealable`) au chiffre
`chiffre_de_deduction` du code de la ligne, **au lieu** de la constante : le 400 ou le 405 du formulaire, la
contribution de la ligne (`contributions`), `nonDeductible[].box` (AC-3) et la concordance (83-3a, qui lit les
contributions) suivent. **Aucun littéral 400 ni 405** dans le code ajouté (le chiffre vient du code ou de la
constante). **Côté de la dette et ligne de base** : le calcul de 83-1a ne lit pas le `form_box` d'une acquisition
pour le 38x — il appelle déjà `chiffre_du_code(Acquisition, None, …)`, et ce chiffre est de toute façon celui de
`chiffre_du_code`, qui l'ignore désormais ; le développement de 83-1a (relu à
la tête de sa branche, `vat_form.rs:1328-1331` au commit `9adfd620a`, en développement) rend aujourd'hui une acquisition à chiffre posé
**non résolue** (`if fixe.is_some() { return Err(non_resolu()) }`, « refusé à la saisie ») : ce refus part (sans
quoi toute acquisition du jeu neuf serait non résolue au 38x), et le catalogue du générateur des propriétés
(`vat_form_generateur.rs`, `catalogue_de_codes`, acquisitions sans chiffre seulement) gagne des acquisitions à 400 et
à 405, en gardant celles sans chiffre (codes antérieurs). Ce sont, avec celle de l'AC-6, les **seules** attentes de
83-1a qui changent (à relire au T0 sur le code fusionné) : ses tests d'acquisition qui
construisent un code sans chiffre restent verts (constante) ; un test neuf, pur, pose une acquisition de chiffre de
déduction 405 → son côté impôt préalable au 405, rien au 400, le 38x inchangé ; une acquisition de chiffre 400 → au
400 ; une acquisition antérieure sans chiffre → au 400 ; une acquisition antérieure à `form_box = 383` → impôt
préalable au 400, dette au 38x de la date (jamais une contribution d'impôt préalable au 383). Test e2e (dans `vat_form_deductibilite_e2e.rs`) : une
acquisition saisie avec le code de la famille « investissements » (retrouvé par genre `acquisition`, chiffre de
déduction 405, catégorie `normal`, juridiction `CH`) porte son impôt préalable au 405 du formulaire et sa dette au 383.

**AC-12 — La règle d'un code d'acquisition.** `VatCodeKind::Acquisition.form_boxes()` rend `[400, 405]` ;
`chiffre_facultatif(Acquisition)` devient **faux** : le chiffre de déduction est **obligatoire** à la création et à la
modification d'un code d'acquisition (`FormBoxRequired`), comme pour `purchase` ; la catégorie reste exigée
(`categorie_exigee` : `(Acquisition, Some(_)) => Some(true)`, inchangé ; la ligne `(Acquisition, None)` part). Un
chiffre autre que 400 ou 405 (383 compris) est refusé par `FormBoxNotAllowed`. La variante `FormBoxDerived` ne
s'atteint plus (plus aucun genre sans chiffre fixe) : elle est **retirée** avec ses usages (`vat_codes.rs:74` (doc), `:259`, `:288`,
`:333-335`, test `:904`, commentaire `:962`, `vat_codes_e2e.rs:1052`, `:1103` ; son message est l'`#[error]` de la
variante, aucune clé de catalogue — **et les tests qui lisent ce message** : `routes/vat_codes.rs:1018-1025`
(`analyse_leve_ou_differe_la_regle`, `m.contains("se déduit du taux")`) et `vat_codes_e2e.rs:1113` (même assertion) lisent
désormais le message de `FormBoxNotAllowed`, sans citer le motif du taux ; `routes/vat_codes.rs:1078`, qui pose
une acquisition à 383, reste un cas « hors règle » valide pour `ne_fait_que_desactiver`) ; les tests purs qui tiennent une acquisition **sans** chiffre pour valide se
réécrivent (`acquisition_383_exige_une_categorie` `:879`, `acquisition_sans_chiffre_admise` `:891-893`,
`genres_a_chiffre_facultatif` `:942-947`, `chiffre_absent_hors_vente_et_acquisition_refuse` `:988`, part déductible
d'une acquisition `:1044`) ; un `POST` d'acquisition à 383 rend désormais `FormBoxNotAllowed`, champ
`formBox`. Les tables de doc de `valider_code` (`:315-330`) et de `form_boxes()` (`:63-79`) sont réécrites. La part déductible d'une acquisition reste
admise de 0 à 100 (règle inchangée). Le miroir de l'écran (`frontend/src/lib/features/vat-codes/vat-codes.rules.ts`,
garde **G31** de `textes_coherents.rs`) remplace `{ kind: 'acquisition', formBox: null, … }` par deux lignes
`{ kind: 'acquisition', formBox: 400, category: 'required' }` et `… 405 …` ; G31 et G32 vertes sans modification de
leur code (les libellés de 400 et 405 existent déjà, `vat-codes-box-400`, `vat-codes-box-405`). Tests purs : 400 et 405
admis, 383 et 410 refusés, absence refusée, `chiffre_facultatif` rend `[Sale]` seul. Limite écrite (bases de
développement seulement) : un code d'acquisition **antérieur** sans chiffre ou à 383, créé par l'utilisateur hors de
`CODES_RETIRES_DU_JEU` (AC-14), ne se modifie plus que par la désactivation (`ne_fait_que_desactiver`) : tout autre
`PUT` exige un chiffre (`FormBoxRequired` / `FormBoxNotAllowed`), et le poser sur un code employé rend
`409 VAT_CODE_IN_USE` ; il reste lisible et déduit au 400 (AC-11).

**AC-13 — Le jeu suisse passe à vingt-neuf codes.** Dans `JEU_SUISSE` (`kesh-core/src/accounting/vat_codes.rs:436`),
les entrées `APSETR` et `APSETRRED` sont **remplacées**, à leur place (section « Impôt sur les acquisitions »), par
quatre entrées, genre `acquisition`, méthodes « les trois » (celles d'`APSETR` aujourd'hui) :

| Code | Clé du libellé | Chiffre de déduction (`form_box`) | Catégorie |
|---|---|---|---|
| `APSETRM` | `vat-code-std-apsetrm` | 400 | `normal` |
| `APSETRMRED` | `vat-code-std-apsetrmred` | 400 | `reduced` |
| `APSETRI` | `vat-code-std-apsetri` | 405 | `normal` |
| `APSETRIRED` | `vat-code-std-apsetrired` | 405 | `reduced` |

Les quatre codes respectent `jeu_suisse_aucun_code_ne_porte_de_chiffre` (lettres majuscules) et la longueur (≤ 16).
**Libellés et descriptions** dans les quatre catalogues (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`) :
les quatre clés `vat-code-std-apsetr`, `-apsetr-description`, `-apsetrred`, `-apsetrred-description` (fr-CH
`:4942-4945`) **partent**, huit clés neuves entrent (libellé et description de chacun des quatre codes) ; texte
français : « Impôt sur les acquisitions, charges, taux normal » / « Acquisition de prestations à l'étranger (art. 45
LTVA), taux normal ; impôt préalable déduit sur charges (chiffre 400) », et de même pour le taux réduit et pour les
investissements (« investissements et autres charges d'exploitation », chiffre 405) ; les trois autres langues au
glossaire (`docs/i18n-glossaire.md`). La garde `vat_codes_libelles.rs:64-79` (les clés `vat-code-std-…` sont
exactement celles du jeu) l'exige — son décompte de clés `vat_codes_libelles.rs:72` passe de **54 à 58** (deux clés
par code : ce nombre échappe au grep de `27`). **Toute garde ou tout test qui compte ou énumère le jeu se recompte**
(27 → 29, 54 → 58 ; inventaire au T0 par `grep -rnE "\b(27|54)\b|vingt-sept|APSETR" crates frontend docs`, sortie au
Dev Agent Record), connus à la tête : `vat_codes.rs:1064-1110` (nombre et ordre), `vat_chiffres.rs:4` (doc),
`vat_codes.rs:430-433` (doc), `kesh-db/tests/vat_codes_repository.rs:236-405` (six assertions ; `:376-405` — l'ancien
jeu de 81-1a à côté du jeu définitif — compte aussi 31 = 4 + 27 → 33), `kesh-api/tests/vat_codes_e2e.rs:259-342`,
`:944-954`, `onboarding_path_b_e2e.rs:455`, `onboarding_audit_e2e.rs:444-447`, `:1418-1420`, `:1805-1807`,
`admin_full_import_e2e.rs:6508`, `:6580`, `kesh-db/src/repositories/vat_codes.rs:437-439` (doc), commentaire du bloc
`fr-CH/messages.ftl:4915` (et ses pareils des trois autres catalogues) ; côté écran (AC-16) ; documentation (AC-17).
`jeu_suisse_couvre_les_chiffres_du_formulaire` et `CHIFFRES_COUVERTS` restent justes (400 et 405 déjà couverts par
`purchase` ; l'ensemble des `form_box` du jeu ne change pas). **`jeu_suisse_couvre_les_chiffres_derives`
(`vat_codes.rs:1149-1166`) ne reste PAS juste tel quel** : il ne retient que les codes `form_box.is_none()`, et les
quatre acquisitions portent désormais un chiffre — 382 et 383 n'y seraient plus rendus et le test rougirait. Son
filtre devient « code dont le chiffre se déduit du taux » (vente sans `form_box`, ou acquisition quel que soit son
`form_box`), sans affaiblir l'égalité : il garde 382 / 383 par les quatre codes (AC-11). Le compteur `sitesTotal` de
`i18n-keys.test.ts` se **recompte** de toute façon : l'AC-16 ajoute un site `i18nMsg` à l'écran (relevé au T0 et après
T12).

**AC-14 — Installation, et ce qu'il advient d'une base qui porte l'ancien jeu.** Aucune base de production ne porte
`APSETR` ni `APSETRRED` (l'Epic 81 n'est pas publié) : **aucune migration** (ni de schéma, AC-11 établi, ni de données).
Une société neuve (onboarding, démo, `POST /vat-codes/swiss-set`) reçoit les vingt-neuf codes par la mise à jour du
catalogue seule. Une base de développement ou de démonstration née avant cette story peut porter les deux anciens
codes, éventuellement employés par des lignes : **l'action « Installer le jeu suisse »** (`install_swiss_set_in_tx`,
donc aussi l'onboarding et la démo) les **retire**, par une liste de données du catalogue placée à côté de
`JEU_SUISSE`, `CODES_RETIRES_DU_JEU: &[(&str, &str)]` = `[("APSETR", "APSETRM"), ("APSETRRED", "APSETRMRED")]`
(ancien, remplaçant — des noms de code dans le catalogue, comme `JEU_SUISSE` lui-même, jamais dans la logique) :
pour chaque ancien code **présent dans la société avec la forme que 81-1c installait** (genre `acquisition`, aucun
chiffre posé), l'installation pose son `form_box` au chiffre de déduction de son remplaçant (400 — l'effet qu'il avait
déjà, C-1-7 : aucun chiffre des périodes passées ne bouge ; écriture de l'installation, hors de la règle du chiffre
figé d'un code employé, `routes/vat_codes.rs:741-744`, qui vise les modifications par `PUT`) et le **désactive** (`active = false` : il n'est plus
proposé à la saisie, les lignes qui le portent le gardent et restent lisibles ; la `version` du code s'incrémente,
pour qu'un dialogue d'édition ouvert avant rende `409 OPTIMISTIC_LOCK_CONFLICT`). Limite écrite (bases de
développement seulement) : un compte dont c'était le code par défaut, ou une équivalence qui le vise, le garde ; la
proposition l'écarte alors comme tout code inactif (`proposer_code` : `defaut.active`), et l'utilisateur repose le
défaut du compte. Un code de même nom d'une autre forme
(créé par l'utilisateur) n'est pas touché. Le compte rendu (`SwissSetReport`) gagne `codes_retired` / `codesRetired`
(liste des anciens codes retirés, vide d'ordinaire), dans le détail d'audit et la réponse de la route ;
`installed_anything()` est vrai aussi quand un code est retiré (l'action s'inscrit alors au journal). Exception
écrite à la règle « ne modifie aucun code existant » de 81-1c AC-11, bornée à cette liste (doc du `install_swiss_set_in_tx`
réécrite). Tests (`kesh-db/tests/vat_codes_repository.rs`) : société neuve → 29 installés, `codesRetired` vide ; société
qui porte `APSETR` (forme de 81-1c) employé par une ligne → `APSETRM` installé, `APSETR` inactif, `form_box` 400, ligne
intacte ; seconde installation → rien d'installé ni de retiré ; `APSETR` créé par l'utilisateur avec un chiffre ou un
autre genre → intact. Test e2e (`vat_codes_e2e.rs`) : la route rend `codesRetired` ; l'audit porte `codes_retired`.

**AC-15 — La proposition : APSETRM sur un compte en IPM, APSETRI sur un compte en IPI.** Lieu tranché au code
(C-4a-2) : **`proposer_code` de 81-4b** (`kesh-core/src/accounting/vat_lines.rs:224`), non l'équivalence (une
équivalence substitue un code à un autre **pour une méthode** quand le défaut n'y est pas valide,
`vat_lines.rs:248-256` : elle remplacerait l'IPM du compte par une acquisition sur **tout** achat) ni le défaut du
compte (il coderait chaque achat comme une acquisition). `Proposition` gagne `acquisition: Option<i64>` : quand le
code proposé (rang « compte » ou « équivalence ») est un code `purchase` de juridiction `CH`, le code d'acquisition
**actif**, `CH`, valide pour la méthode en vigueur, dont le **chiffre de déduction** (`chiffre_de_deduction`, AC-11 :
un code antérieur sans chiffre vaut la constante) égale le `form_box` du code proposé, et de
**même catégorie** (IPMRED → APSETRMRED), le plus petit par code s'il y en a plusieurs ; `None` sinon, et toujours
`None` pour une société non assujettie à la date. **Le chiffre n'est pas lu aujourd'hui par la proposition** :
`CodeLu` (`vat_lines.rs:119-133`, construit par `code_lu`, `kesh-db/src/repositories/vat_lines.rs:44-61`) ne porte
pas `form_box`, et 83-1a l'a mis dans `CodeDuFormulaire` (choix de son développement, `vat_form.rs:435` de sa
branche). Cette story ajoute `form_box: Option<u16>` à **`CodeLu`** (conversion `VatCode::form_box_u16`, la seule ;
une seule construction d'un code lu), et `CodeDuFormulaire` le lit de là au lieu de le porter en double (sans
changement de comportement de 83-1a ; si 83-1a fusionnée garde son champ, le T0 le dit et l'un des deux part, DRY) ;
les constructions littérales de `CodeLu` reçoivent le champ — **quatre** au relevé de la validation P5 (`vat_lines_tests.rs:55`
et `:73`, `code_lu` du dépôt `:54`, et `code_de_fixture` du générateur de 83-1a, `vat_form_generateur.rs:96`), à recompter
au T0 (`grep -rnE "CodeLu \{" crates`, hors `impl` et signatures) ; les constructions de `Proposition` reçoivent le
champ `acquisition` — `Proposition::AUCUNE` (`vat_lines.rs:191`), la fermeture `propose` de `proposer_code` (`:225`) et
`propose` des tests (`vat_lines_tests.rs:199`) —, et celles d'`EntreeProposition` son entrée neuve (`kesh-db`, `:172` ;
aide des tests, `vat_lines_tests.rs:189`) ; toutes dès T8 (§ Dérogation : chaque commit compile). Le repository (`kesh-db/src/repositories/vat_lines.rs`, `proposer_code`, vers `:141`) lit les
codes d'acquisition actifs de la société et les passe (entrée neuve d'`EntreeProposition`) ; `GET /vat-codes/proposal`
rend `acquisitionCodeId` (`null` sinon), champ additif. Le sélecteur de code de l'écran (`vat-code-select.ts`,
`optionsDuSelecteur`) place ce code **en tête du groupe des acquisitions** (aucune sélection d'office : la valeur
proposée reste le code du compte) : le type `VatCodeProposal` (`vat-codes.types.ts:102`) gagne `acquisitionCodeId`,
`ParametresDuSelecteur` un paramètre neuf, et la saisie qui lit la proposition (`journal-entries/vat-entry.svelte.ts:94`)
le transmet au sélecteur. Limite écrite : en TDFN et au taux forfaitaire, un code d'impôt préalable n'est valide qu'en
effective (jeu suisse) ; le rang « compte » ne propose alors pas de code `purchase`, donc aucune acquisition n'est
proposée — l'utilisateur la choisit dans le groupe des acquisitions, comme aujourd'hui. Robustesse aux noms : la règle ne lit que genre, chiffre, catégorie, juridiction et
méthode. Tests purs (`vat_lines_tests.rs`) : compte en IPM → APSETRM ; en IPMRED → APSETRMRED ; en IPI → APSETRI ;
APSETRI inactif → `None` ; compte en TVA (vente) → `None` ; non assujetti → `None` ; deux candidats → le plus petit par
code. Test e2e de la route : `acquisitionCodeId` d'un compte en IPI. Vitest : ordre du groupe.

**AC-16 — L'écran des codes et ses tests.** `vat-codes.rules.ts` (AC-12). L'affichage du chiffre
(`formBoxDisplay`, `vat-codes-labels.ts:99`) montre, pour une acquisition, le chiffre de la dette à la date **et** le
chiffre de déduction (clé neuve `vat-codes-form-box-acquisition` à variables `$box` et `$deduction`, quatre
catalogues : « { $box } aujourd'hui, déduction au { $deduction } ») au lieu du seul « 400 — … » ; sans `atDate`, ou avec un `atDate` dont `formBox` est nul (aucun taux à la date), une
seconde clé neuve `vat-codes-form-box-acquisition-by-rate` à variable `$deduction` (« chiffre déduit du taux à la
date, déduction au { $deduction } ») ; `formBoxDisplay` reçoit pour cela le genre (`kind`) du code, qu'il ne lit pas
aujourd'hui (signature `{ formBox, atDate }`, `:99-102`). Le libellé d'option du sélecteur (`libelleOption`,
`vat-code-select.ts:182`) prend déjà `atDate.formBox` (le 38x) quand la date est connue ; sans date, il afficherait le
`form_box` (400 ou 405) comme chiffre du code : il n'affiche alors aucun chiffre pour une acquisition. Une acquisition **antérieure** dont le chiffre est absent ou hors de
400 et 405 (AC-12, limite écrite) s'affiche comme une acquisition sans chiffre aujourd'hui : « déduit du taux (… aujourd'hui) »
ou « chiffre déduit du taux à la date », sans déduction nommée — son `formBox` posé (383 par exemple, posé par SQL) n'est
**pas** affiché comme chiffre du code, alors que `formBoxDisplay` le ferait aujourd'hui (`c.formBox !== null`,
`vat-codes-labels.ts:103`) : son chiffre de dette est celui du taux (AC-11) ; tests de `formBoxDisplay` (sans chiffre, et à 383). Le dialogue d'édition
(`VatCodeDialog.svelte`) offre 400 et 405 pour une acquisition (lu des règles), sans « chiffre déduit du taux » ; `vat-codes.validate.ts` suit les règles (chiffre exigé). Le type
`SwissSetReport` gagne `codesRetired`. Fixtures et tests mis à jour par **critère** quand ils ne vérifient pas le jeu
lui-même : `jeu-suisse.test-helper.ts:31-32` (quatre lignes, 29 codes ; doc `:2`, `:65` ; les identifiants suivent
l'ordre du jeu, ceux des codes après les acquisitions se décalent de deux — les tests qui en écrivent un en dur se
relisent ; et `aLaDate`, `:90`, ne pose le 38x d'une acquisition que si `formBox` est nul : il le pose désormais pour
toute acquisition), `vat-code-select.test.ts:113`, `vat-codes-labels.test.ts` (`formBoxDisplay` d'une acquisition),
`vat-lines.test.ts:5`, `:506`, `:605-611`, `VatCodeDialog.test.ts` et `vat-codes.rules.test.ts` s'ils énumèrent les
règles ; E2E `vat-codes.spec.ts:18`, `:95`, `:103` (vingt-sept), `:115`, **`:122-130`** (« une acquisition : aucun chiffre proposé » : le
dialogue offre désormais 400 et 405 et exige l'un des deux ; le test et son commentaire `:21` se réécrivent), et
`account-vat-default-reports.spec.ts:196` ; commentaire de `i18n-keys.test.ts:1631` (« le chiffre de l'acquisition se
déduit du taux » : vrai de la dette seulement). Capture de l'écran des codes
(liste et dialogue d'une acquisition), thème clair, hors dépôt.

**AC-17 — Documentation.** `docs/api-external.md` : règles des codes (`:1782-1787` : « `acquisition` n'a **aucun** chiffre
fixe … un chiffre posé est refusé » et `acquisition aucun` dans la liste des chiffres admis par genre — à réécrire :
400 ou 405 obligatoire, 383 refusé) ; liste du jeu (`:1800-1803` : vingt-neuf codes, les quatre neufs ;
et la phrase « ne modifie, ne renomme ni ne supprime rien » de `:1806-1807`, qui reçoit l'exception du retrait des
anciens codes, AC-14), règle
d'une acquisition (`formBox` = chiffre de déduction, obligatoire, 400 ou 405 ; `atDate.formBox` = chiffre de la dette),
`codesRetired` de `POST /vat-codes/swiss-set`, `acquisitionCodeId` de `GET /vat-codes/proposal`, et, à la section du
formulaire (AC-9), le côté impôt préalable d'une acquisition au chiffre de déduction du code. Manuel utilisateur
(`.tex` seul) : `rapports-comptables.tex:596-597`, `:631` (« Une acquisition n'a aucun chiffre à choisir : le sien est déduit
du taux » : elle en choisit un, 400 ou 405, celui de sa déduction), `:685` (« vingt-sept codes » → vingt-neuf) et `:695-696` (codes d'acquisition, chiffre déduit du taux pour la
dette, déduction au 400 ou au 405 selon la famille), `ecritures-comptables.tex:116` (`APSETR` → les familles) et le
passage de la saisie d'une acquisition, avec la proposition (AC-15). Gardes de textes vertes ; aucun PDF commité.

## Tâches

- [x] T0 — Étape 0 : relire au code de la tête (83-1a, 83-1b, 83-2a, 83-3a développées) chaque attente
  de la section Dépendances ; écrire au Dev Agent Record les écarts et leur traitement, lignes lues citées.
- [x] T1 — `kesh-core/src/accounting/vat_lines.rs` : `tolerance_de_comparaison` (AC-4) et `unites_de_comparaison`
  (AC-2) extraites, appelées par `avertissements_du_groupe` ; tests de 81-4b et de 83-3a verts sans modification.
- [x] T2 — `kesh-core/src/accounting/vat_form.rs` (ou sous-module `vat_form_deductibilite.rs` si le fichier dépasse
  une taille lisible, au choix du développement ; tests dans `vat_form_tests.rs`, patron de 83-1a) : `corrections`
  (AC-1), unités du formulaire (AC-2), `nonDeductible` (AC-3), avertissements et liste fermée (AC-4, AC-5, AC-6), tests
  purs et de propriété.
- [ ] T3 — Concordance (AC-7) : test e2e ; correction dans `avertissements_du_groupe` seulement si l'étape 0 en
  montre le besoin. *(Non fait : `vat_concordance_e2e.rs` naît avec 83-3a, développée après — reporté à 83-3a, Q-4a-2 ;
  aucune correction de `avertissements_du_groupe` nécessaire, extraction sans changement de comportement.)*
- [x] T4 — *(Sans objet, validation P2.)* Aucun code `kesh-db` : `taux_des_lignes` de 83-1b lit déjà le taux de toute
  ligne à catégorie, tous genres (83-1b AC-6, D-1b-4). À l'étape 0 (T0), relire cette lecture ; si elle ne rend pas le
  taux d'un code d'achat (contrat de 83-1b rompu), le dire au Dev Agent Record et corriger **dans** 83-1b, sans seconde
  lecture ici ; l'e2e de l'AC-8 (`nonDeductible[].rate` non nul) en est la sonde.
- [x] T5 — Tests e2e (AC-8). *(Dans `vat_form_e2e.rs`, C-4a-6.)*
- [x] T6 — `docs/api-external.md` (AC-9) ; catalogues `kesh-i18n`, deux titres (AC-10).
- [x] T7 — Gates au dernier commit de code (et nextest complète déjà jouée à la fin de T12, § Dérogation) : `cargo fmt`,
  clippy du workspace, nextest **complète** (`kesh-core`, dont dépend tout le workspace ; et `kesh-db`, que T8 (constructions) et T10 touchent), gate frontend (`front.sh` : les tests du frontend
  lisent les catalogues de `kesh-i18n`, que T6 touche, et T12 touche l'écran des codes), E2E partiel des specs
  touchées par T12 (`vat-codes.spec.ts`, `account-vat-default-reports.spec.ts`, `e2e.sh`) ;
  `grep -nE "\b4(00|05|10|15|20)\b"` du code de production ajouté au Dev Agent Record (AC-1, AC-11).

Partie B (décision du décideur TVA, 2026-12-06 ; T8 à T12, **après T0 et avant T1** — ordre imposé par la dérogation,
C-0-12 : la partie A lit le chiffre de déduction) :

- [x] T8 — `kesh-core` : règle d'une acquisition (AC-12 : `form_boxes`, `chiffre_facultatif`, retrait de
  `FormBoxDerived`), `chiffre_de_deduction` et `chiffre_du_code` (AC-11), catalogue à vingt-neuf codes et
  `CODES_RETIRES_DU_JEU` (AC-13, AC-14), `form_box` dans `CodeLu` et proposition (AC-15), filtre de
  `jeu_suisse_couvre_les_chiffres_derives` (AC-13) ; constructions de `CodeLu`, `Proposition` et `EntreeProposition`
  mises à jour jusque dans `kesh-db` (le workspace compile, § Dérogation) ; tests purs ; inventaire `(27|54)|vingt-sept|APSETR` au Dev Agent
  Record.
- [x] T9 — `vat_form.rs` (83-1a) : côté impôt préalable d'une acquisition au chiffre de déduction, refus d'une
  acquisition à chiffre posé retiré du côté de la dette, `CodeDuFormulaire` lu de `CodeLu`, générateur des propriétés
  (AC-11, AC-15) ; tests.
- [x] T10 — `kesh-db` : retrait des anciens codes à l'installation, `codes_retired` (AC-14) ; lecture des codes
  d'acquisition pour la proposition (AC-15) ; tests du dépôt recomptés.
- [x] T11 — `kesh-api` : `acquisitionCodeId` de `GET /vat-codes/proposal`, `codesRetired` de `POST /vat-codes/swiss-set`
  (AC-14, AC-15) ; tests e2e recomptés (AC-13) et neufs (AC-11, AC-14, AC-15) ; catalogues `kesh-i18n` (AC-13, clés
  de l'AC-16 ; gardes rouges jusqu'à T12, § « Dérogation règle de splitting ») ; `docs/api-external.md` et manuel `.tex` (AC-17).
- [x] T12 — Frontend (AC-16) : règles, affichage, dialogue, validation, type du compte rendu, ordre du sélecteur
  (AC-15), fixtures et specs ; captures.

## Dev Notes

### L'existant à réemployer (tête 7e80b426e)

- `scinder_tva` (`vat_lines.rs:724`), `tva_attendue` (`:732`), `montant` (`:392`, privée : employée par
  `unites_de_comparaison`, qui vit dans le même fichier), `est_cote_impot_prealable` (`:437`, `pub` par 83-1a AC-7),
  `avertissements_du_groupe` (`:534`, règle des unités : base déclarée seule, autres lignes contre la somme des bases,
  côté par côté, groupe sans `tax` en effective ; rendue publique par 83-3a AC-6).
- `CodeLu.deductible_pct` (`vat_lines.rs:132`) : 83-1a construit `CodeDuFormulaire` depuis `CodeLu` (83-1a AC-14,
  contrat : « `deductible_pct`, lu par 83-4a »), donc la part déductible est déjà dans l'entrée du calcul.
- Règle de la part déductible : 0 à 100, différente de 100 seulement pour `purchase` et `acquisition`
  (`vat_codes.rs:362-368`) — un code de vente, hors champ ou de correction est toujours à 100 : aucune entrée
  `nonDeductible` possible pour eux. Un code `purchase` porte toujours une catégorie (`categorie_exigee`,
  `vat_codes.rs:302`).
- La part déductible d'un code **employé** se modifie (`update_vat_code`, `routes/vat_codes.rs:741-744` : seuls le
  genre, le chiffre, la catégorie et les méthodes sont figés) : d'où C-4-13 et Q-4-6.
- Codes de correction du jeu suisse (`vat_codes.rs:631-668`) : ne pas les nommer dans le code de production ; les
  tests les retrouvent par genre et chiffre.

### Pièges

- **Aucune jointure qui multiplie** : les unités se forment par groupe pour l'**information**, chaque ligne `tax`
  n'appartient qu'à une unité ; les chiffres restent ceux de 83-1a, ligne par ligne.
- **Ne pas recalculer la TVA d'un chiffre** : `nonDeductible` n'alimente ni 400/405, ni 500/510, ni le XML.
- **Double base d'une acquisition** : seules les unités du côté de l'impôt préalable comptent (AC-2) ; l'unité de la
  ligne due à base déclarée n'en est pas une, comme 83-1a AC-7 ne compte qu'une base.
- **Taux** : la lecture historique de 83-1b (`find_for_category_at_date_historique`, 83-1b AC-5), jamais
  `find_for_category_at_date` (prédicat `active`).
- **Libellé** : `reason` est le libellé tel qu'en base (déjà épuré à la saisie, `routes/journal_entries.rs:743`) ;
  ne pas le tronquer côté serveur (500 caractères au plus, `:568`).
- **Côté lu au rôle du compte** : le côté d'une ligne `tax` (impôt préalable ou TVA due) se lit au rôle de son compte,
  comme à la saisie (AC-2). Un compte dont le rôle de TVA a été retiré après la passation range la ligne du côté de la
  TVA due : elle n'entre pas dans le « déduit » alors que 83-1a la compte au 400 par le genre de son code ; limite
  assumée de l'information (aucun chiffre n'en dépend), l'unité est alors de déduit nul.
- **Part déductible d'aujourd'hui** : la changer après coup change `nonDeductible` et l'AC-4 des périodes passées
  (C-4-13) ; ne pas la dater par un autre moyen (aucune migration dans l'epic).

- **Partie B, robustesse aux noms** : la logique (formulaire, proposition, installation) ne lit que genre, chiffre,
  catégorie, juridiction et méthode ; les noms `APSETRM`, `APSETRI`… n'apparaissent que dans les données du catalogue
  (`JEU_SUISSE`, `CODES_RETIRES_DU_JEU`) et dans les tests qui vérifient le jeu lui-même ; les autres tests retrouvent
  les codes par critère.
- **Partie B, chiffre de la dette** : le `form_box` d'une acquisition ne dit **jamais** le 38x ; tout lecteur qui
  prenait « `form_box` posé = chiffre du code » (`chiffre_du_code`, le calcul de 83-1a, `formBoxDisplay`,
  `libelleOption` et `correspond` du sélecteur, `aLaDate` des fixtures, export CSV des codes) se relit (T0) :
  `chiffre_du_code`, le calcul et l'affichage changent (AC-11, AC-16) ; la recherche par chiffre du sélecteur
  (`correspond`, `vat-code-select.ts:227`) trouve une acquisition par son 38x ou son chiffre de déduction, sans
  changement ; l'export CSV de la sauvegarde
  (`exports/csv_tables.rs:1016-1038`) recopie la colonne telle quelle et ne change pas.

### Splitting préventif

*(Avant la décision du décideur TVA :)* Modules : `kesh-core`, `kesh-api` (tests seulement), `kesh-i18n` (catalogues,
AC-10), `docs/` — quatre, sous le seuil de la règle (« plus de cinq ») depuis que T4 (`kesh-db`) est sans objet
(validation P2, D-1b-4). Pas de découpage.

**Recompté après la décision du décideur TVA (2026-12-06)** : la partie B ajoute `kesh-db` (installation, lecture de
la proposition, tests du dépôt) et le **frontend** (règles miroir de G31, affichage, dialogue, sélecteur, fixtures,
specs E2E), et fait passer `kesh-api` des tests seuls à du code de production (deux champs de réponse) : **six
modules** — `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend`, `docs/` —, **au-delà** du seuil. Le découpage
d'abord proposé (partie B en fille 83-4c, C-4a-3) n'est **pas** retenu : décision C-0-12 de l'orchestrateur, ci-dessous.

### Dérogation règle de splitting

*(Écrite en validation P4, sur la décision C-0-12 de l'orchestrateur, 2026-12-06.)*

- **Règle** : § *Règle de splitting préventif* du `CLAUDE.md` — une story qui touche plus de cinq modules se découpe
  avant le développement. Celle-ci en touche **six** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend`,
  `docs/`.
- **Dérogation** : la story reste **une seule** (pas de fille 83-4c).
- **Justification** : (1) le changement du jeu suisse se fait **d'un seul tenant** — la garde G31 (règles miroir de
  l'écran, dans les deux sens), `vat_codes_libelles.rs` (clés exactes du jeu, 54 → 58), les décomptes du jeu dans
  `kesh-core`, `kesh-db` et `kesh-api`, et les fixtures de l'écran rougissent entre deux stories qui se le
  partageraient : aucune frontière de découpage ne laisse un état vert intermédiaire entre la règle d'acquisition
  (`kesh-core`), son miroir (`frontend`) et le catalogue (`kesh-i18n`) ; (2) l'epic est à sa borne de dix stories : une
  onzième la dépasserait. La partie A et la partie B se séparent par l'**ordre des tâches**, non par deux fiches.
- **Ordre des tâches imposé** : T0, puis **T8 à T12** (partie B), puis **T1 à T7** (partie A), un commit au moins par
  tâche ; gate ciblé du module touché à la fin de chaque tâche. **Les gardes du jeu ne sont vertes qu'à la fin de T12** :
  la règle d'acquisition et le catalogue (T8) font rougir `vat_codes_libelles.rs` tant que les catalogues `kesh-i18n` (T11)
  n'ont pas suivi, la garde **G31** (`textes_coherents.rs`) tant que le miroir de l'écran (T12) n'a pas suivi, et les décomptes
  e2e, d'onboarding et d'import (T11) ; c'est la justification (1), et les commits intermédiaires de T8 à T11 peuvent donc
  rougir ces seules gardes (à nommer au Dev Agent Record). **Chaque commit compile le workspace**
  (`cargo build --workspace --all-targets`, clippy du workspace) : un type de `kesh-core` qui gagne ou perd un champ
  (`CodeLu.form_box` et `EntreeProposition`/`Proposition` à T8, `CodeDuFormulaire` à T9) met à jour **dans la même tâche**
  toutes ses constructions, y compris hors du paquet de la tâche — `code_lu` (`kesh-db/src/repositories/vat_lines.rs:54`) et
  l'appel de `proposer_code` (`:172`, liste d'acquisitions vide jusqu'à T10, qui la lit) dès T8, et toute construction de
  `CodeDuFormulaire` hors de `kesh-core` (83-1b) dès T9 ; le Dev Agent Record nomme ces sites. En conséquence : à la fin de
  T8, T9, T10 et T11, **nextest ciblée par paquet** (`-p kesh-core` à T8 et T9 ; `-p kesh-db` à T10, dont
  `binary(vat_codes_repository)` ; `-p kesh-api` à T11, hors gardes du jeu nommées) — un filtre `binary(…)` sans `-p`
  compile et lance tout le workspace ; la nextest **complète** — imposée par
  `kesh-db`, que T8 touche déjà (`code_lu`, appel de `proposer_code` : constructions seules, sans comportement) comme T10 —
  et le gate frontend se jouent à la fin de **T12** (premier état où tout le jeu est cohérent), puis au dernier
  commit de code (T7). Rien n'est exigé vert avant que les quatre moitiés du changement du jeu (règle, catalogue, catalogues
  de textes, miroir) soient posées.
- **Risque accepté** : une revue de code plus large ; elle se mène par partie (B, puis A), chacune avec ses AC, et la
  passe ciblée de fin de boucle vise la dernière remédiation. Réversible : si la revue de code ne converge pas
  (sévérité qui stagne ou remonte), la partie B se sort en fille au développement, sur décision de l'orchestrateur.

C-0-9 (« 83-4a ne touche pas le frontend ») ne vaut plus pour la partie B : elle touche l'écran des codes,
non l'écran du décompte (83-2b) ; aucune garde de 83-2b ne la lit.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_lines.rs`) | `tolerance_de_comparaison` (1, 2, 0 base) ; `unites_de_comparaison` (cas de l'AC-2) ; tests de 81-4b inchangés |
| `kesh-core` (`vat_form_tests.rs`) | corrections : ordre, montant, invariant ; unités du formulaire (AC-2, dont les trois cas d'acquisition) ; part non déductible : 50 %, 0 %, deux taux, taux absent, contre-passation, acquisition ; parité avec le plan du bouton (vecteurs) ; avertissements AC-4 ×6, AC-5 ×2 ; lignes hors des jours inscrits (AC-6) ; liste fermée (huit codes, `est_bloquant`) ; **propriétés** : Σ corrections = 410/415/420, chiffres indépendants de `deductible_pct` |
| `kesh-api/tests/vat_form_deductibilite_e2e.rs` | AC-8 entier |
| `kesh-api/tests/vat_concordance_e2e.rs` (83-3a) | AC-7 (non scindé : un écart ; scindé : aucun) |
| `kesh-core` (`vat_codes.rs`, `vat_chiffres.rs`) | règle d'acquisition (400, 405 admis ; 383, 410, absence refusés) ; `chiffre_facultatif` ; jeu à 29 codes, ordre, clés ; `jeu_suisse_couvre_les_chiffres_derives` au filtre réécrit (382 / 383 par les acquisitions) ; `chiffre_de_deduction` (405, 400, absent, 383 hors règle → constante) ; `chiffre_du_code` d'une acquisition à chiffre posé → 38x |
| `kesh-core` (`vat_form_tests.rs`) | acquisition 405 → 405 ; 400 → 400 ; antérieure sans chiffre → 400 ; antérieure à 383 → 400 ; 38x inchangé, jamais « non résolu » pour une acquisition à chiffre posé (AC-11) ; générateur des propriétés avec acquisitions à 400 et 405 |
| `kesh-core` (`vat_lines_tests.rs`) | proposition d'acquisition (AC-15, sept cas) |
| `kesh-db/tests/vat_codes_repository.rs` | 29 codes ; retrait des anciens codes (quatre cas, AC-14) |
| `kesh-api/tests/vat_codes_e2e.rs`, onboarding, import complet | décomptes 27 → 29 ; `FormBoxNotAllowed` à 383 ; `codesRetired` ; `acquisitionCodeId` |
| `kesh-api/tests/vat_form_deductibilite_e2e.rs` | acquisition de la famille « investissements » → 405 (AC-11) |
| frontend (Vitest, E2E) | AC-16 ; ordre du sélecteur (AC-15) |

## Dépendances

| Story | Ce que la fiche en attend exactement | État |
|---|---|---|
| 83-1a | `kesh-core/src/accounting/vat_form.rs` : `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva`, pur (AC-14) ; `EntreeFormulaire` (`lignes: Vec<LigneCodeeLue>` avec `account_role`, `codes: HashMap<i64, CodeDuFormulaire>` portant `deductible_pct`, `taux: TauxParDate`, `inscriptions`) ; `FormulaireTva` sérialisable en `camelCase`, montants en chaînes, avec `figures`, `lines` (AC-12 : `lineId`, `entryId`, `entryNumber`, `entryDate`, `description`, `vatCodeId`, `vatCode`, `vatRole`, `vatGroup`, `debit`, `credit`, `declaredBase`, `contributions`), `warnings` (`AvertissementFormulaire` à `lineId?`, `box?`, `expected?`, `found?` facultatifs, AC-14) ; sens 410 = débit − crédit, 415 et 420 = crédit − débit (AC-8, C-1-15) ; constantes `CHIFFRE_DEGREVEMENT_ULTERIEUR`, `CHIFFRE_CORRECTION_PREALABLE`, `CHIFFRE_REDUCTION_DEDUCTION`, `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (AC-7, AC-8) ; `CodeAvertissementFormulaire::ALL` et `est_bloquant()` (AC-9) ; `inscription_a_la_date` (AC-13) ; `est_cote_impot_prealable` `pub` (AC-7) ; générateur des propriétés (AC-6) | drafted, en validation |
| 83-1b | `taux_des_lignes(executor, company_id, &lignes, &codes) -> TauxParDate` par `find_for_category_at_date_historique` (AC-5, AC-6), lu pour toute ligne à catégorie, tous genres (D-1b-4), sans que cette story y touche ; le service `formulaire_tva` et la route `GET /api/v1/vat-periods/{year}/{period}/form` rendent le `FormulaireTva` tel quel (les champs neufs passent sans code de route) ; montage de `vat_form_e2e.rs` ; section de `docs/api-external.md` (AC-8) | drafted, en validation |
| 83-3a | `avertissements_du_groupe` publique, réemployée par la concordance (AC-6), dont la part déductible est celle de la saisie ; `vat_concordance_e2e.rs` et l'écart `TAX_AMOUNT_DEVIATION` | drafted |
| 83-2a | la garde G33 (c) et (d) : un titre sans variable `vat-form-warning-<suffixe>` par code de `ALL`, quatre catalogues `kesh-i18n` (AC-7, C-2-21) ; elle compte « six codes » dans son texte, huit après cette story : AC-10 | drafted |
| 83-5b | lit `figures` pour 410, 415, 420 ; **ignore** `corrections` et `nonDeductible` (information, absente du XML eCH-0217) ; ne refuse pas le XML pour les deux avertissements neufs (non bloquants) | backlog |
| 83-3b (ex-83-4b, C-0-7) | affiche `corrections`, `nonDeductible` (taux `null` compris) et les deux avertissements (écran, PDF) ; ne pose pas les deux titres sans variable (posés ici, AC-10) ; pose elle-même les messages détaillés à variables, sous d'autres clés (C-2-21, C-3b-4) | drafted |
| 81-4b, 81-5a | `scinder_tva`, `tva_attendue`, règle des unités et tolérance (`avertissements_du_groupe`) ; plan du bouton de scission | done, fusionnées |
| 81-1a, 81-1c | `deductible_pct` et sa règle ; codes de correction du jeu suisse ; **partie B** : `JEU_SUISSE`, `valider_code`, `form_boxes`, `chiffre_facultatif`, `chiffre_du_code`, `install_swiss_set_in_tx` (modifiés ici, AC-11 à AC-14) | done, fusionnées |
| 81-1d, 81-4b | **partie B** : écran et règles miroir des codes, `formBoxDisplay`, sélecteur ; `proposer_code` et `GET /vat-codes/proposal` (modifiés ici, AC-15, AC-16) | done, fusionnées |
| 83-1a, 83-1b (partie B) | `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (gardée, repli d'un code antérieur) ; routage de l'AC-7 de 83-1a remplacé par le chiffre de déduction (AC-11) ; refus d'une acquisition à chiffre posé du côté de la dette retiré, générateur complété, `CodeDuFormulaire` qui lit `form_box` de `CodeLu` (AC-11, AC-15, C-4a-5) ; les tests e2e de 83-1b qui créent une acquisition par l'API lui donnent un `formBox` (400), devenu obligatoire (AC-12) — à l'étape 0 ; **relevé de la validation P5 sur le développement de 83-1a** (branche `e83-1a`, non fusionnée, à relire au T0) : `CodeDuFormulaire { id, code, label, form_box, lu }` (AC-15 : `form_box` en part), `tolerance_base_par_taux` déjà extraite (AC-4), refus `if fixe.is_some()` côté dette (AC-11), `(Acquisition, None, …)` seuls au générateur | ready-for-dev |

## Notes de version

- **Ajouté** — Le formulaire de décompte de TVA liste les corrections de l'impôt préalable (chiffres 410, 415, 420)
  écriture par écriture, avec leur motif, le libellé de l'écriture (#393, en partie).
- **Ajouté** — Pour chaque code d'achat partiellement déductible, le formulaire montre, à titre d'information, la
  base, la part déductible et la part non déductible attendues, et l'impôt préalable effectivement déduit ; il
  avertit quand l'impôt préalable déduit dépasse la part déductible (part non déductible non scindée), et quand un
  chiffre de correction est négatif sur la période. Aucun chiffre du formulaire ne change.
- **À savoir** — La part déductible lue est celle du code aujourd'hui : la changer modifie cette information pour les
  périodes passées, jamais leurs chiffres. Les factures fournisseur déduisent encore la TVA en entier jusqu'aux
  documents codés ; Kesh ne calcule pas les corrections de la double affectation, de la part privée ou des
  subventions : l'écriture codée 410, 415 ou 420 se passe à la main, avec son motif en libellé.
- **Modifié** — L'impôt sur les acquisitions a deux familles de codes dans le jeu suisse, comme l'impôt préalable :
  `APSETRM` et `APSETRMRED` (impôt préalable déduit sur charges, chiffre 400), `APSETRI` et `APSETRIRED` (déduit sur
  investissements, chiffre 405) ; elles remplacent `APSETR` et `APSETRRED`. La dette reste au chiffre 382 ou 383 selon
  la date. Le formulaire porte la déduction au 400 ou au 405 selon le code. Kesh propose la famille qui correspond au
  code par défaut du compte (charges ou investissements). Le jeu compte vingt-neuf codes.
- **Modifié (API)** — Un code d'acquisition porte désormais un chiffre (`formBox`), **obligatoire** : 400 ou 405, le
  chiffre de sa déduction (un `formBox` 383 est refusé, `FormBoxNotAllowed`) ; `atDate.formBox` reste le chiffre de
  la dette. `GET /api/v1/vat-codes/proposal` rend `acquisitionCodeId` ; `POST /api/v1/vat-codes/swiss-set` rend
  `codesRetired`.
- **Modifié** — Au formulaire de TVA, une vente dont la TVA correspond à un **ancien taux** va au chiffre de l'ancien
  taux (302, 312, 342), qu'elle soit au crédit (vente) ou au débit (diminution), et non au chiffre du taux de la date.
- **Ajouté** — Le formulaire de TVA **signale, sans bloquer**, une vente datée d'après un changement de taux mais
  saisie à l'ancien taux, et une ligne datée d'avant un changement mais saisie au nouveau taux
  (`VAT_FORM_RATE_OF_OTHER_PERIOD`). Une contre-passation n'est jamais signalée : elle reprend à dessein le taux de
  l'écriture qu'elle annule ; la diminution d'une vente ancienne à son taux non plus.
- **À savoir** — Une installation qui portait les anciens codes `APSETR` ou `APSETRRED` (versions de développement)
  les voit désactivés par *Installer le jeu suisse*, leurs écritures intactes et déduites au 400 comme avant.

## Choix autonomes et questions produit

Ceux de la mère (C-4-1 à C-4-6, Q-4-1 à Q-4-4), et :

- **C-4-7** — La liste des corrections est une entrée par (écriture, chiffre, code), dérivée des `lines`
  contributives, et non une ligne par ligne d'écriture : le motif est celui de l'écriture. Réversible.
- **C-4-8** — Les unités de comparaison reprennent la règle de 81-4b (base déclarée seule ; autres lignes contre la
  somme des bases ; groupe sans `tax`), pour que la saisie, le formulaire et la concordance disent la même chose ;
  la tolérance est **extraite** en une fonction publique unique (`tolerance_de_comparaison`), sans changer le
  comportement de 81-4b. *(Annoté en validation P1 : la formation des unités elle-même s'extrait aussi, C-4-14.)*
- **C-4-9** — Taux absent à la date : champs attendus à `null`, sans avertissement neuf. *(Annoté en validation P1 :
  le motif d'origine, « 83-1 et la saisie le signalent déjà », était faux pour les codes d'achat — 83-1a AC-5 ne lit
  aucun taux pour eux et n'émet jamais `VAT_RATE_MISSING_AT_DATE`, et l'avertissement de la saisie n'est pas conservé ;
  le choix reste, sur un autre motif : l'entrée à `null` est elle-même le signal, documenté et affiché par 83-3b.)*
- **C-4-10** — Les deux avertissements neufs sont non bloquants (`est_bloquant() == false`).
- **C-4-13** (validation P1) — La part déductible lue par le formulaire est celle **du code aujourd'hui**
  (`vat_codes.deductible_pct`), comme à la saisie et à la concordance (Q-3-2, renvoyée à 83-4 par 83-3a) : la dater
  exigerait une colonne, donc une migration, exclue de l'epic. Effet : changer la part d'un code employé change
  `nonDeductible` et l'avertissement de l'AC-4 des périodes passées, jamais un chiffre. Documenté (AC-9, notes de
  version) et fixé par un test (AC-8). Réversible (Q-4-6).
- **C-4-14** (validation P1) — La formation des unités s'extrait de `avertissements_du_groupe` en une fonction
  publique unique de `vat_lines.rs`, appelée par la saisie, la concordance (par `avertissements_du_groupe`) et le
  formulaire ; le formulaire n'en garde que les unités du côté de l'impôt préalable et ajoute une unité de déduit nul
  pour un groupe qui n'en a pas. Alternative écartée : une seconde écriture de la règle dans `vat_form` (dérive
  possible, et double comptage de la base d'une acquisition). Sans effet sur le comportement de la saisie.
- **C-4-15** (validation P1) — `taux_des_lignes` (83-1b) lit aussi le taux des codes `purchase` de `deductible_pct` <
  100 (seuls à en avoir besoin pour l'AC-3) ; la fonction pure ne le consulte que pour `nonDeductible` et l'AC-4,
  jamais pour un chiffre (83-1a AC-5 inchangé : un taux absent ne retire pas l'impôt préalable). Alternative :
  demander à 83-1b de lire tous les codes `purchase` (lectures inutiles à 100 %). Réversible. *(Annoté en validation P2 :
  **sans objet** — 83-1b, validation P4, D-1b-4, lit déjà le taux de toute ligne dont le code porte une catégorie, tous
  genres ; T4 et le module `kesh-db` sont retirés, la fiche ne touche plus `kesh-db`.)*
- **C-4-16** (validation P1) — Les messages des deux avertissements vont aux catalogues de `kesh-i18n` avec les codes,
  par la story qui fusionne la seconde (83-4a si 83-2a est déjà là, sinon 83-2a), pour que le test de parité de 83-2a
  ne rougisse jamais ; 83-3b ne les repose pas. *(Annoté en validation P2 : ce que 83-2a exige est un **titre sans
  variable** par code (`vat-form-warning-<suffixe>`, C-2-21), non le message détaillé ; l'ordre de l'epic mettant
  83-2a avant 83-4a, c'est 83-4a qui pose les deux titres (AC-10) ; les messages à variables de 83-3b sont d'autres
  clés, posées par 83-3b.)*
- **C-4a-1** (décision du décideur TVA, 2026-12-06) — Le chiffre de déduction d'une acquisition se porte dans
  `form_box`, et non dans un champ neuf : la colonne existe, la base n'y lie aucun genre (`chk_vat_codes_form_box`,
  100 à 999), un champ neuf exigerait une migration, exclue de l'epic. Effet : `form_box` d'une acquisition change de
  sens (chiffre de la déduction, non chiffre du code) ; `chiffre_du_code` et l'affichage s'y adaptent (AC-11, AC-16).
  Un code antérieur sans chiffre (bases de développement) garde la déduction au 400 par la constante de 83-1a.
  Réversible avant la release.
- **C-4a-2** (décision du décideur TVA, 2026-12-06) — La proposition de la famille se loge dans `proposer_code`
  (81-4b), comme second résultat (`acquisition`), non dans l'équivalence (substitution par méthode, qui changerait le
  code de tout achat) ni dans le défaut du compte (qui coderait tout achat en acquisition). Appariement par chiffre
  de déduction et catégorie, jamais par nom. Réversible.
- **C-4a-3** (décision du décideur TVA, 2026-12-06) — Les anciens codes ne se migrent pas : aucune base de production
  ne les porte. L'installation du jeu les retire (chiffre 400 posé, désactivés) sur une base qui les porte encore ;
  exception bornée à `CODES_RETIRES_DU_JEU`. Découpage proposé : partie B en 83-4c (six modules, dérogation), 83-4a
  ramenée à quatre. Alternative : remplacement silencieux (renommage) des anciens codes — écarté, il changerait le
  nom affiché d'écritures passées. *(Annoté en validation P4 : le découpage proposé n'est pas retenu — C-0-12 de
  l'orchestrateur, une seule story à six modules sous dérogation écrite, § « Dérogation règle de splitting ».)*
- **C-4a-4** (validation P4) — Le chiffre de déduction d'une acquisition n'est pris du `form_box` que s'il appartient
  à `Acquisition.form_boxes()` (400, 405) ; tout autre chiffre posé (l'ancien 383 de 81-1a, bases de développement)
  retombe sur la constante de 83-1a, comme l'absence. Alternative écartée : rendre le `form_box` tel quel (l'impôt
  préalable irait au 383 de la dette). Réversible.
- **C-4a-5** (validation P4) — `form_box` s'ajoute à `CodeLu` (une seule construction d'un code lu, lue par la
  proposition et par `CodeDuFormulaire`) plutôt qu'une entrée parallèle d'`EntreeProposition` portant les chiffres :
  DRY avec 83-1a, qui avait laissé ce choix ouvert (`form_box` « dans `CodeLu` ou dans `CodeDuFormulaire` »).
  Réversible.
- **Q-4-5** — `nonDeductible` doit-il aussi porter un total général (somme des parts non déductibles attendues) ?
  Suivi : non, l'écran peut le sommer (83-3b, ex-83-4b).
- **Q-4-6** (validation P1) — Faut-il dater la part déductible d'un code (colonne datée, Epic 84 au plus tôt) ou
  refuser son changement sur un code employé, comme le genre ou le chiffre (`409 VAT_CODE_IN_USE`) ? Suivi : part du
  code aujourd'hui (C-4-13).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 83 (modèle A), mode non interactif, 2026-12-07.

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-83/e834a/` (hors dépôt) : `t8-rouge`, `t8-vert`, `t8-clippy`, `t9-core`,
`t12-vitest`, `t12-check`, `t12-clippy`, `t2-rouge`, `t2-vert`, `t7-clippy` (rouge : `collapsible_if`, corrigé),
`t7-clippy-core`, `final-*`, `e2e-final/`, inventaire `t0-inventaire-jeu.txt`, grep des littéraux
`t7-grep-litteraux.txt`.

### Completion Notes List

**Étape 0 (T0)** — relu au code fusionné (tête `0d03f1348`, puis l'epic après la fusion de 83-2a, `22091f74a`) :

- `tolerance_base_par_taux(lignes_de_base)` existe (`vat_lines.rs:746` à la tête : « **Seule** écriture de la
  tolérance ») : réemployée sous son nom, aucune `tolerance_de_comparaison` (AC-4).
- `CodeDuFormulaire { id, code, label, form_box, lu }` (`vat_form.rs:432-443` à la tête) : `form_box` déplacé dans
  `CodeLu` (C-4a-5), le champ en double retiré ; la conversion et son invariant vivent dans `code_lu`
  (`kesh-db/src/repositories/vat_lines.rs`).
- Refus d'une acquisition à chiffre posé du côté de la dette (`vat_form.rs:1345-1348` à la tête, `if fixe.is_some() {
  return Err(non_resolu()) }`) : retiré ; la dette appelait déjà `chiffre_du_code(Acquisition, None, …)`.
- Côté impôt préalable d'une acquisition à la constante `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (`vat_form.rs:1338-1343`) :
  remplacé par `chiffre_de_deduction` (AC-11).
- Générateur (`vat_form_generateur.rs:119`, 31 entrées, acquisitions sans chiffre seulement) : trois acquisitions
  ajoutées en fin de liste (400, 405, et 383 antérieure) ; l'entrée C-1a-20 `(Acquisition, Some(400), None)` reste,
  devenue « acquisition sans catégorie » (sa dette sans taux).
- `taux_des_lignes` de 83-1b lit le taux de toute ligne à catégorie (D-1b-4) : constaté par l'e2e
  (`nonDeductible[].rate` = 8.1 pour un code d'achat).
- **83-3a n'est pas développée** (ordre C-0-9) : `vat_concordance_e2e.rs` n'existe pas, `avertissements_du_groupe` est
  privée ; T3/AC-7 : voir écarts.
- Constructions de `CodeLu` : quatre (`vat_lines_tests.rs` `code`, `code_de` par `..`, `code_lu` du dépôt,
  `code_de_fixture`) ; de `Proposition` : `AUCUNE`, la fermeture `propose`, `propose` des tests ; d'`EntreeProposition` :
  dépôt et aide des tests — toutes mises à jour dès T8.
- Inventaire `(27|54)|vingt-sept|APSETR` : 68 lignes (`t0-inventaire-jeu.txt`), toutes traitées (décomptes 27 → 29,
  54 → 58, 31 → 33 et 29 → 31 de l'import complet, noms par critère ou par `APSETRM`/`APSETRI` là où le test vérifie le
  jeu).

**Reprises croisées appliquées** (`reprises-croisees.md`) :

- « 83-4a : codes ajoutés à `VAT_FORM_WARNING_LABELS` de 83-2b » — sans objet ici (83-2b vient après, C-0-9 : elle
  écrit d'emblée les huit codes ; cette story ne touche pas l'écran du décompte).
- « Q-1-4 : familles APSETRM/APSETRMRED → 400, APSETRI/APSETRIRED → 405, proposées par le défaut IPM/IPI » — partie B
  entière (AC-11 à AC-17).
- « 83-4a (P4) : retirer le refus "acquisition à chiffre posé" de 83-1a, `form_box` dans `CodeLu` » — fait (T9).
- « P2-L2 générateur qui tire les codes neufs ; P2-L3 test de l'impôt préalable d'une acquisition à chiffre fixe » —
  fait (`acquisition_au_chiffre_de_deduction_du_code`, générateur à 34 entrées).
- « L9 : le générateur vit dans `vat_form_generateur.rs` » — respecté.
- « Décision L5 : contre-passation au taux réellement appliqué » — `ventes_anciennes_des_groupes` juge les deux sens
  (C-4a-12), test `contre_passation_d_une_diminution_ancienne_au_chiffre_ancien` ; TVA-0005 tenue (propriétés vertes,
  299 = Σ 3xx) ; l'attente de 83-1a `diminution_au_chiffre_de_la_date_sinon` (« au crédit : pas une diminution »)
  changée par la décision ; Q-L5 tranchée.

**Fait** :

- Partie B (T8 à T12) : règle d'une acquisition (`form_boxes` [400, 405], chiffre obligatoire, `FormBoxDerived`
  retiré), `chiffre_de_deduction`, `chiffre_du_code` qui ignore le `form_box` d'une acquisition, jeu à 29 codes et
  `CODES_RETIRES_DU_JEU`, retrait à l'installation (`codes_retired`), proposition de la famille (`acquisitionCodeId`),
  écran (règles miroir, affichage dette/déduction, libellé sans chiffre sans date, famille en tête du sélecteur),
  catalogues, guide d'API, manuel `.tex`.
- Partie A (T1, T2, T5, T6) : `unites_de_comparaison` (règle de 81-4b extraite, tests de 81-4b verts sans
  modification), `corrections`, `nonDeductible`, avertissements `VAT_FORM_NON_DEDUCTIBLE_NOT_SPLIT` et
  `VAT_FORM_CORRECTION_NEGATIVE` (non bloquants, `ALL` à huit), titres sans variable dans les quatre catalogues, guide
  d'API.
- `grep` des littéraux 400/405/410/415/420 du code de production ajouté de `vat_form.rs`, `vat_lines.rs`, `kesh-db/src`,
  `kesh-api/src` (commentaires exclus) : **aucun** (`t7-grep-litteraux.txt` vide). Restent, voulus : la table de règle
  `VatCodeKind::Acquisition.form_boxes()` (`&[400, 405]`, comme celle de `Purchase`) et les données du catalogue
  `JEU_SUISSE`.

**Écarts à la fiche** :

- **AC-7 / T3** : le test e2e de la concordance (`vat_concordance_e2e.rs`) n'est pas écrit — le fichier et
  `avertissements_du_groupe` publique naissent avec 83-3a, développée après (C-0-9). Reporté à 83-3a (Q-4a-2). La moitié
  « formulaire » (avertissement pour l'écriture non scindée seule) est dans l'e2e de l'AC-8.
- **AC-8** : tests dans `vat_form_e2e.rs` (section « Story 83-4a »), non dans un fichier neuf (C-4a-6) ; la
  contre-passation de la correction est une écriture opposée datée d'août (la route `/reverse` date du jour réel).
- **Parité avec le bouton (AC-3)** : vecteurs propres au test (cinq couples base/part), construits comme le plan du
  bouton (`scinder_tva(line_vat_amount(base, taux), pct)`), la constante `VECTEURS_SCISSION` de `vat_lines_tests.rs`
  étant privée à son module.
- **Gates intermédiaires** : la file du verrou partagé (Epic 82 en intégration) n'a pas permis la nextest ciblée par
  paquet à la fin de T8, T10, T11 ; ont tourné : `cargo test -p kesh-core --lib` à T8 et T9, clippy du workspace à T8
  et T12 (vert), Vitest ciblé et `npm run check` à T12 ; la nextest complète et le gate frontend au dernier commit de
  code (ci-dessous).
- Une édition de `vat_lines_tests.rs` (deux insertions de champ, T8) a été faite par un court script Python au lieu
  de l'outil d'édition — contenu identique à ce que l'outil aurait produit ; toutes les autres éditions par l'outil.
- `codesRetired` n'est pas affiché à l'écran (C-4a-9) ; `acquisitionCodeId` facultatif dans le type TS (C-4a-10).
- **Décision L5 (C-4a-12, Q-4a-1) : écart à l'AC-11, hors des attentes qu'elle liste** — la règle des ventes à l'ancien
  taux (`ventes_anciennes_des_groupes`) compare désormais la TVA à la base **dans le sens de la base** : une vente au
  crédit dont la TVA correspond à un ancien taux va au chiffre de l'ancien taux (302, 312, 342), comme une diminution, et
  non au chiffre du taux de la date. L'attente de 83-1a `diminution_au_chiffre_de_la_date_sinon` en est changée. Écrit
  ici à la revue de code P1 (M1). Q-4a-1, remontée au décideur TVA sous le principe 5 de la conception (« avertir sur
  le discutable »), est tranchée le 2026-12-07 : le formulaire **signale sans bloquer**
  (`VAT_FORM_RATE_OF_OTHER_PERIOD`, contre-passation exemptée, C-4a-14), appliqué à la revue de code P1.
- **Q-4a-1 appliquée à la revue de code P1, hors des AC écrites** : neuvième code d'avertissement
  `VAT_FORM_RATE_OF_OTHER_PERIOD` (non bloquant), lu par `ventes_anciennes_des_groupes` sans rien changer aux
  chiffres ; `LigneCodeeLue.est_contre_passation` (de `journal_entries.reverses_entry_id`, lu par
  `lignes_codees_suisses`) ; titre `vat-form-warning-rate-of-other-period` aux quatre catalogues. 83-2b (écran du
  formulaire, non développée) doit compter **neuf** entrées à `VAT_FORM_WARNING_LABELS`, non huit (reprise croisée).

**Gates réellement exécutés** (serveur dev2, place 1) :

- Intermédiaires : `cargo test -p kesh-core --lib` rouge à la compilation avant T8 (23 erreurs), vert après (647),
  vert après T9 (648) ; rouge avant T2 (33 erreurs de compilation), puis 664 passés après T1-T2 (deux attentes
  corrigées : `diminution_au_chiffre_de_la_date_sinon`, décision L5 ; sérialisation d'un attendu). Clippy du workspace
  vert à T8 et à T12 (partie B). Vitest ciblé à T12 : 264 puis 940 tests (dont `i18n-keys` : `sitesTotal` 4447 →
  4449 relevé par la garde, deux sites épinglés `:72` → `:73`, `:90` → `:91`). `npm run check` : 0 erreur.
- Dernier commit de code Rust, `19a767c8e` : `cargo fmt --check` vert ; clippy du workspace vert
  (`final-clippy.log`, après un rouge `needless_lifetimes` corrigé dans ce commit) ; **nextest complète** (profil ci) :
  **7939 tests, 7938 passés, 1 échec, 24 ignorés** — l'échec, `vat_codes_e2e::deux_societes_ne_se_voient_pas` (décompte
  du jeu 28 manqué par l'inventaire), corrigé au commit `53f5e8c48` (test seul) puis `binary(vat_codes_e2e)` : **18/18**.
- Gate frontend (`front.sh`, au commit `53f5e8c48`) : check 0, lint-i18n-ownership 0, **Vitest 7415/7415 (417
  fichiers)**, build 0.
- E2E partiel au dernier commit de code `72be8ed66` (`vat-codes.spec.ts`, `account-vat-default-reports.spec.ts`) :
  **10/10** — après deux rouges propres à cette story corrigés dans les specs (recherche « 405 » qui trouve aussi les
  APSETRI* ; 28 codes ignorés à la réinstallation). Captures (thème clair) : `e834a/captures/`, dont
  `01-liste-des-codes.png`, `02-dialogue-acquisition.png`, `03-compte-rendu-installation.png`.
- Validation XSD : sans objet (aucun XML touché).

### File List

- `crates/kesh-core/src/accounting/` : `vat_codes.rs`, `vat_chiffres.rs`, `vat_lines.rs`, `vat_lines_tests.rs`,
  `vat_form.rs`, `vat_form_tests.rs`, `vat_form_generateur.rs`
- `crates/kesh-db/src/repositories/` : `vat_codes.rs`, `vat_lines.rs` ; `crates/kesh-db/tests/` :
  `vat_codes_repository.rs`, `vat_form_repository.rs`
- `crates/kesh-api/src/routes/` : `vat_codes.rs`, `vat_periods.rs` (construction de test) ; `crates/kesh-api/tests/` :
  `vat_codes_e2e.rs`, `journal_entries_vat_e2e.rs`, `vat_form_e2e.rs`, `vat_codes_libelles.rs`, `textes_coherents.rs`
  (commentaire de G31), `onboarding_path_b_e2e.rs`, `onboarding_audit_e2e.rs`, `admin_full_import_e2e.rs`
- `crates/kesh-report/src/vat_form_fixture.rs` (construction littérale, deux champs vides)
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/vat-codes/` : `vat-codes.rules.ts`, `vat-codes-labels.ts`, `vat-code-select.ts`,
  `VatCodeSelect.svelte`, `vat-codes.types.ts`, `jeu-suisse.test-helper.ts`, et les tests `vat-codes.rules.test.ts`,
  `vat-codes.validate.test.ts`, `vat-codes-labels.test.ts`, `vat-code-select.test.ts`, `VatCodeSelect.test.ts`,
  `VatCodeDialog.test.ts` ; `frontend/src/lib/features/journal-entries/JournalEntryForm.svelte`, `vat-lines.test.ts` ;
  `frontend/src/lib/shared/i18n-keys.test.ts` ; `frontend/src/routes/(app)/settings/vat-codes/vat-codes-page.test.ts` ;
  `frontend/tests/e2e/vat-codes.spec.ts`, `account-vat-default-reports.spec.ts`
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`, `ecritures-comptables.tex`
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-4a-6 à C-4a-13, Q-4a-1, Q-4a-2), cette fiche

## Change Log

- 2026-12-06 — Fiche créée (`drafted`), fille serveur de 83-4 : 9 AC, choix C-4-7 à C-4-10, question Q-4-5.
- 2026-12-06 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW, tous de la
  rédaction d'origine (première passe, aucun recyclage). Remédiés dans la fiche : références à la mère 83-1 (`split`)
  reportées vers 83-1a et 83-1b avec leurs numéros d'AC (M1) ; taux des codes d'achat absent de `taux_des_lignes` de
  83-1b → T4 rendu inconditionnel, C-4-15 (M2) ; motif faux de C-4-9 annoté (M3) ; règle des unités : extraction
  unique `unites_de_comparaison` et côté de l'impôt préalable seul, double base d'une acquisition fermée, unité de
  déduit nul précisée, signe défini, C-4-14 (M4) ; part déductible d'aujourd'hui (Q-3-2 renvoyée à 83-4) traitée :
  C-4-13, Q-4-6, test et documentation (M5) ; liste fermée par `CodeAvertissementFormulaire`/`est_bloquant()`, test des
  valeurs `blocking` de 83-1a qui passe à huit, messages aux catalogues `kesh-i18n` (AC-10 neuf, C-4-16) au lieu de
  l'« écran de 83-2 » et de `sitesTotal` (M6) ; constantes `CHIFFRE_*` de 83-1a au lieu des littéraux 410, 415, 420
  (M7). LOW remédiés : AC-7 aligné sur 83-3a AC-6 (fichier, code d'écart, cas neuf seul) ; méthodes et modes non servis
  écrits ; fixture `DE` par SQL ; entrée du calcul (`EntreeFormulaire`, non `lines`) ; ordre de `nonDeductible` et
  listes toujours sérialisées ; champs facultatifs des avertissements déjà livrés par 83-1a ; splitting recompté (cinq
  modules, au seuil). Choix neufs C-4-13 à C-4-16, question Q-4-6 (à reporter au registre par l'orchestrateur).
  10 AC. Statut `drafted` (passe suivante requise : MEDIUM rendus).
- 2026-12-06 — **Validation P2** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW avant remédiation.
  Les deux MEDIUM viennent de remédiations de la P1 devenues fausses ou inexactes (recyclage, et non de la conception
  d'origine) ; les LOW de la rédaction. Remédiés : (M1) T4 et C-4-15 sans objet — 83-1b (P4, D-1b-4) lit déjà le taux de
  toute ligne à catégorie, tous genres : T4, le module `kesh-db` et la nextest « imposée par `kesh-db` » retirés, quatre
  modules ; (M2) AC-10 : le titre exigé par 83-2a est sans variable (`vat-form-warning-<suffixe>`, C-2-21), non le message
  de 83-3b ; les deux clés nommées (`…-non-deductible-not-split`, `…-correction-negative`), posées ici dans l'ordre de
  l'epic (83-2a avant 83-4a), branche « sinon 83-2a les pose » retirée ; (L) lignes hors des jours inscrits : test
  prescrit ; `box`→`chiffre` serde et montants en chaînes dans `corrections` et `nonDeductible` ; « T3/T1 » de l'AC-5
  en trimestres ; constructions littérales de `FormulaireTva` des tests ; compte de rôle de compte retiré (Pièges) ;
  citations (`categorie_exigee` `:302`, chemin de `taxLineOffer`). Aucun nouveau choix ni question. Statut `drafted`
  (MEDIUM rendus : passe suivante requise).
- 2026-12-06 — **Validation P3 (ciblée sur la P2)** (passe ciblée, modèle A ; une seule lentille : les remédiations du
  commit de la validation P2, relues au code de la tête et contre 83-1a, 83-1b — `ready-for-dev` —, 83-2a et 83-3b) :
  **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** avant remédiation, tous remédiés. Justes au code et cohérentes : T4 sans objet
  (83-1b AC-6 « de tout genre », D-1b-4) ; titres sans variable `vat-form-warning-non-deductible-not-split` et
  `-correction-negative` (83-2a AC-7, AC-8 G33 (c)/(d), C-2-21 ; suffixe des deux codes `VAT_FORM_…`) ; `form_box` toujours
  posé d'un code `purchase` (`categorie_exigee`, `vat_codes.rs:302-310`, `(_, None) => None`) ; `deductiblePct` reçu en
  chaîne (`routes/vat_codes.rs:205`) ; `chiffre`/`serde(rename = "box")` (83-1a C-1a-10) ; côté lu au rôle du compte
  (`est_cote_impot_prealable`, `vat_lines.rs:437-446`, rôle absent → TVA due). LOW (résidus du symptôme de la P2, valeur
  grepée) : ligne 83-3b des Dépendances qui disait encore « ne repose pas les messages si cette story les a posés »
  (titres posés ici, messages détaillés par 83-3b) ; T7 « si T6 touche les catalogues », condition toujours vraie
  (le frontend lit les catalogues de `kesh-i18n`, `i18n-keys.test.ts:51`) ; AC-6 : `VAT_FORM_LINE_OUTSIDE_REGISTRATION`
  émis une fois par ligne `tax` ; AC-10 : `cle_du_titre_d_avertissement` écrite par 83-2a dans le fichier de 83-1b.
  Aucun choix neuf. À reporter hors de cette fiche : 83-3b dit encore « posés par 83-4a ou 83-2a » / « sinon 83-2a »
  (l. 159, 210, 335, 352, 360) ; 83-2a « six codes » (l. 238). Statut `ready-for-dev` (aucun finding au-dessus de LOW ;
  remédiation sans code de production).
- 2026-12-06 — **Décisions du décideur TVA (2026-12-06)** appliquées (Q-1-4 tranchée) : deux familles d'impôt sur les
  acquisitions, `APSETRM`/`APSETRMRED` (déduction au 400) et `APSETRI`/`APSETRIRED` (déduction au 405), qui remplacent
  `APSETR`/`APSETRRED`. Établi au code (tête `ef9b6a1b9`) : une acquisition n'a aujourd'hui aucun chiffre fixe
  (`form_boxes()` vide, `FormBoxDerived`), la base ne lie `form_box` à aucun genre, le jeu s'installe par
  `install_swiss_set_in_tx` seul, qui n'insère que les codes absents. Partie B ajoutée : **AC-11** (chiffre de
  déduction porté par `form_box`, `chiffre_de_deduction`, `chiffre_du_code` qui ignore le `form_box` d'une
  acquisition, routage du formulaire au 400 ou au 405, constante de 83-1a gardée en repli), **AC-12** (règle :
  400/405 obligatoire, `FormBoxDerived` retiré, miroir G31), **AC-13** (jeu à vingt-neuf codes, huit clés neuves et
  quatre retirées dans les quatre catalogues, inventaire des décomptes), **AC-14** (aucune migration ; retrait des
  anciens codes par l'installation : chiffre 400 posé, désactivés, `codesRetired`), **AC-15** (proposition logée dans
  `proposer_code`, `acquisitionCodeId`), **AC-16** (écran des codes), **AC-17** (documentation) ; AC-3 modifié
  (`box` d'une acquisition = son chiffre de déduction) ; T7 modifié (nextest complète pour `kesh-db`, E2E partiel),
  T8 à T12 neuves ; Dev Notes, tests, Dépendances (81-1a, 81-1c, 81-1d, 81-4b, 83-1a, 83-1b), notes de version,
  choix C-4a-1 à C-4a-3. **Splitting** : six modules après la partie B, au-delà du seuil ; découpage proposé à
  l'orchestrateur (partie B en 83-4c, avant 83-4a, sous dérogation ; 83-4a revient à quatre modules). Statut laissé
  `ready-for-dev` pour la partie A ; la partie B, neuve, n'a passé aucune validation : une passe de validation est
  nécessaire avant son développement.
- 2026-12-06 — **Validation P4** (passe complète, modèle A ; partie B entière et sa cohérence avec la partie A, au code
  de la tête `c8b3c444b` et au développement de 83-1a) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW** avant remédiation, tous
  de la rédaction de la partie B (aucun recyclage d'une remédiation de passe). Remédiés : (M1) `chiffre_de_deduction`
  ne retient le `form_box` que s'il est dans `Acquisition.form_boxes()` — un ancien code à 383 (81-1a, posé par SQL,
  `vat_codes_e2e.rs:1056`, `vat_codes_repository.rs:386`) aurait porté son impôt préalable au 383 —, C-4a-4 ; (M2) le
  refus d'une acquisition à chiffre posé du côté de la dette dans le développement de 83-1a (`vat_form.rs:1327-1330` de
  sa branche) et son générateur sans acquisition chiffrée : AC-11, T9, Dépendances, AC-6 bornée à la partie A ; (M3)
  `CodeLu` sans `form_box` (`vat_lines.rs:119-133`, `code_lu` `:44-61`) : champ ajouté, lu par `CodeDuFormulaire`
  (C-4a-5), appariement par `chiffre_de_deduction` (AC-15) ; (M4) `jeu_suisse_couvre_les_chiffres_derives` filtre
  `form_box.is_none()` (`vat_codes.rs:1159-1161`) et rougirait : filtre réécrit (AC-13) ; (M5) dérogation écrite
  (§ « Dérogation règle de splitting », C-0-12 : six modules, ordre T0, T8 à T12, T1 à T7), proposition 83-4c retirée,
  C-4a-3 annoté, statut `drafted` (l'en-tête disait `ready-for-dev`, le registre `drafted`). LOW : inventaire du jeu
  complété (`vat_codes_libelles.rs:72` 54 → 58, `vat_codes_repository.rs` 31 → 33, `onboarding_audit_e2e.rs:1420`,
  `:1805-1807`, spec `:18`/`:95`/`:103`, fixture et `aLaDate`, tests purs `:879` à `:1044`) ; `formBoxDisplay` (genre,
  texte sans date) et `sitesTotal` recompté de toute façon ; câblage du sélecteur (`VatCodeProposal`,
  `ParametresDuSelecteur`, `vat-entry.svelte.ts`) et `libelleOption` sans date ; retrait : `version` incrémentée,
  défauts de compte et équivalences (limite) ; TDFN sans proposition d'acquisition (limite) ; code antérieur de
  l'utilisateur seulement désactivable (limite) ; `api-external.md:1806-1807` et `rapports-comptables.tex:685`. Valeurs
  grepées dans la fiche (`83-4c`, `seule attente`, `27 → 29`, `form_box.is_none`, `y entrent`) : seules restent les
  entrées historiques et la mention de l'alternative écartée. Choix neufs C-4a-4, C-4a-5 (à reporter au registre).
  Signal de splitting : six modules, sous dérogation écrite. Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-4a-validate-p4.md`. Statut `drafted` (MEDIUM rendus : passe suivante requise).
- 2026-12-06 — **Validation P5 (ciblée sur la P4)** (passe ciblée, modèle A ; une seule lentille : les remédiations du commit
  `6b057ce20`, relues au code de la tête `c8b3c444b` et au développement de 83-1a, `e83-1a`, non fusionné) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 8 LOW** avant remédiation, tous remédiés. Justes au code : `chiffre_de_deduction` filtré par
  `form_boxes()` (C-4a-4 ; un ancien code à 383 retombe sur la constante), retrait du refus
  `if fixe.is_some() { return Err(non_resolu()) }` (`vat_form.rs:1328-1331` de 83-1a : la ligne de dette appelle déjà
  `chiffre_du_code(Acquisition, None, …)`), `form_box` dans `CodeLu` (C-4a-5, une seule construction en production,
  `code_lu` `:54`), `jeu_suisse_couvre_les_chiffres_derives` réécrit (le filtre `form_box.is_none()` y rougirait), G31 et
  G32 inchangées, dérogation C-0-12 conforme au registre. MEDIUM : (1) la dérogation exigeait la nextest **complète** à la fin
  de T10, impossible au vert — la règle (T8), le catalogue de textes (T11 : `vat_codes_libelles.rs`), le miroir de l'écran
  (T12 : G31) et les décomptes e2e (T11) se répondent, et la fiche le disait elle-même à sa justification (1) : gate ciblé de
  T8 à T11, nextest complète et gate frontend à la fin de T12 (remédiation de la P4, recyclage). LOW : « dix constructions de
  `CodeLu` » faux (quatre, `grep` cité) ; `Proposition::AUCUNE` et `propose` des tests ; `tolerance_base_par_taux` déjà
  extraite par 83-1a (AC-4 : la réemployer, aucune seconde fonction) ; tests qui lisent le message `FormBoxDerived`
  (`routes/vat_codes.rs:1018-1025`, `vat_codes_e2e.rs:1113`) ; E2E `vat-codes.spec.ts:122-130` et commentaire de
  `i18n-keys.test.ts:1631` ; `api-external.md:1782-1787` et `rapports-comptables.tex:631` (« n'a aucun chiffre à choisir »)
  hors AC-17 ; `formBoxDisplay` d'une acquisition antérieure (repli) ; « cette story ne touche pas `kesh-db` » (AC-3), faux
  pour la partie B ; AC-11 (« ne lit plus » : elle passe déjà `None`). Valeurs grepées (`dix constructions`, `fin de T10`,
  `ne touche pas`, `se déduit du taux`, `aucun chiffre`) : seules restent les entrées historiques du Change Log. À reprendre
  par d'autres fiches : 83-1a (l. 423 « `acquisition` aucun », AC-7 constante 400 à remplacer par le chiffre de déduction,
  refus de l'acquisition à chiffre posé, générateur). Choix : aucun neuf (C-4a-4 et C-4a-5 reportés au registre). Rapport :
  `kesh-gate-logs/epic-tva/epic-83/83-4a-validate-p5.md`. Statut `drafted` (un MEDIUM rendu : passe suivante requise).
- 2026-12-06 — **Validation P6 (ciblée sur la P5)** (passe ciblée, modèle A ; une seule lentille : les remédiations du commit
  `ba6e1e221`, relues au code de la tête et au développement de 83-1a, `e83-1a` au commit `9adfd620a`) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Justes au code : `tolerance_base_par_taux(lignes_de_base)`
  (`vat_lines.rs:735` de 83-1a, « seule écriture », appelée à `:620`, `:629` et `vat_form.rs:1173`) réemployée sous son nom ;
  quatre constructions littérales de `CodeLu` (`vat_lines_tests.rs:55`, `:73`, `code_lu` `:54`, `vat_form_generateur.rs:96`) ;
  inventaire de `FormBoxDerived` (`routes/vat_codes.rs:1024`, `vat_codes_e2e.rs:1052`, `:1103`, `:1113` ; `:1078` reste hors
  règle à 383) ; `vat-codes.spec.ts:18`, `:21`, `:95`, `:103`, `:115`, `:122-130` ; `i18n-keys.test.ts:1631` ;
  `api-external.md:1782` ; aucune tâche intermédiaire n'exige plus la nextest complète. MEDIUM : (1) la dérogation déclarait que
  les commits de T8 à T11 ne rougissent « que les gardes du jeu » et prescrivait `binary(<binaire touché>)` — or T8 ajoute un
  champ à `CodeLu` et à `EntreeProposition`/`Proposition` (`kesh-core`), construits dans `kesh-db` (`code_lu` `:54`,
  `proposer_code` `:172`) que la fiche ne touchait qu'à T10 : le workspace ne compilait plus de T8 à T10, et un filtre
  `binary(…)` sans `-p` compile tout le workspace (remédiation de la P5, recyclage). Remédié : chaque commit compile le
  workspace, les constructions hors paquet suivent dès T8 (T9 pour `CodeDuFormulaire`), nextest ciblée **par paquet**. LOW :
  `Proposition::AUCUNE` est en production (`vat_lines.rs:191`, avec la fermeture `:225`) et l'aide `vat_lines_tests.rs:189`
  manquait ; `vat_form.rs:1327-1330` → `:1328-1331` (AC-11) ; repli de `formBoxDisplay` « comme avant » faux pour une
  acquisition antérieure à 383 posé (`c.formBox !== null` l'afficherait). Valeurs grepées (`binary(`, `ces seules gardes`,
  `comme avant`, `1327`) : seules restent les entrées historiques du Change Log et une phrase sans rapport (`:628`). À
  reprendre par d'autres fiches : 83-1b — toute construction de `CodeDuFormulaire` hors de `kesh-core` lira `form_box` de
  `CodeLu` (déjà signalé en P5). Choix : aucun neuf. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-4a-validate-p6.md`.
  Statut `drafted` (un MEDIUM rendu : passe suivante requise).
- 2026-12-06 — **Validation P7 (ciblée sur la P6)** (passe ciblée, modèle A ; une seule lentille : les remédiations du commit
  `890188df5`, relues au code de la tête et au développement de 83-1a, `e83-1a` au commit `9adfd620a`) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW** avant remédiation, tous remédiés. Justes au code : sites de construction de `CodeLu`
  (`vat_lines_tests.rs:55`, `:73`, `kesh-db … vat_lines.rs:54`, `vat_form_generateur.rs:96`), de `Proposition`
  (`vat_lines.rs:191`, `:225`, `vat_lines_tests.rs:199`) et d'`EntreeProposition` (`kesh-db … vat_lines.rs:172`,
  `vat_lines_tests.rs:189`) — aucun autre dans `kesh-api`, `kesh-seed` ni les tests d'intégration, et rattachés à T8 ;
  `CodeDuFormulaire` (`vat_form_generateur.rs:91`, `vat_form_tests.rs:45`, lectures `vat_form.rs:1130`, `:1216`), tous dans
  `kesh-core` et rattachés à T9 ; catalogue du générateur statique (acquisitions sans chiffre : T8 ne rougit pas ses
  propriétés avant T9) ; `FormBoxDerived` sans usage de compilation hors `kesh-core` (`routes/vat_codes.rs:1024` est un test
  qui lit le message, inventorié à l'AC-12) ; `vat_form.rs:1328-1331` ; `vat-codes-labels.ts:103`. LOW : (1) T8 touche
  désormais `kesh-db` (`code_lu`, `proposer_code`), ce que T7 et la dérogation ne disaient que de T10 : la nextest complète
  de `kesh-db` reste reportée à T12 (elle ne peut être verte avant), le texte le dit ; (2) AC-16 : l'affichage d'une
  acquisition dans les cas `atDate` présent à `formBox` nul n'était pas nommé : il prend la seconde clé. Valeurs grepées
  (`que T10 touche`, `imposée par`, `binary(`, `1327`, `comme avant`) : seules restent les entrées historiques du Change Log.
  À reprendre par d'autres fiches : rien de neuf (83-1b, `CodeDuFormulaire` lu de `CodeLu`, déjà signalé). Choix : aucun
  neuf. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-4a-validate-p7.md`. Aucun finding au-dessus de LOW : validation
  terminée, statut `ready-for-dev`.
- 2026-12-07 — **Développement** (modèle A, `bmad-dev-story`, non interactif), ordre de la dérogation : T0, T8 à T12
  (partie B), puis T1, T2, T5, T6 (partie A), T7. Fusion de `epic/tva-3-xml` (83-2a terminée) dans la branche en cours de
  route (`22091f74a`). Tests écrits d'abord, constatés rouges (compilation) avant le code. Décision L5 intégrée
  (C-4a-12). Écarts : AC-7/T3 reporté à 83-3a (Q-4a-2) ; tests de l'AC-8 dans `vat_form_e2e.rs` (C-4a-6) ; nextest
  ciblée par paquet de T8 à T11 non jouée (file du verrou partagé), remplacée par les runs `kesh-core` et clippy ;
  détail au Dev Agent Record. Choix C-4a-6 à C-4a-13, questions Q-4a-1, Q-4a-2. Gates : nextest complète 7938/7939
  (l'échec, un décompte du jeu, corrigé ; binaire rejoué 18/18), Vitest 7415/7415, E2E partiel 10/10. Statut `review`.
- 2026-12-07 — **Revue de code P1** (passe complète, modèle B, lecture seule ; rapport
  `kesh-gate-logs/epic-tva/epic-83/83-4a-review-p1.md`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 7 LOW**. Prémisses relues au
  code, toutes justes. Corrigés : **M1** (décision L5 hors des AC sans texte pour le lecteur) — écart au Dev Agent
  Record, note de version, phrase au guide d'API (section du formulaire) et ligne des limites du contrôle des factures
  (`api-external.md:737`) ; **M2** (famille en tête du sélecteur sans test) — trois tests Vitest du formulaire
  d'écriture (`JournalEntryForm.vat.test.ts` : APSETRM en tête sans sélection ; ordre reçu sans proposition ; famille
  oubliée au changement de compte) et une étape de `journal-entry-vat-codes.spec.ts` avec la capture
  `05b-famille-d-acquisition-en-tete` ; **L1** (famille de l'ancien compte gardée) — remise à `null` en tête
  d'`afterAccountChange` ; **L2** — `le_retrait_ne_touche_pas_une_autre_societe` ; **L4** — `montant_des_cotes`, seule
  écriture de `|Σ (débit − crédit)|`, réemployée par `montant` et `unites_de_comparaison` (`parts_non_deductibles`
  garde son `net` signé, qui n'est pas un montant absolu) ; **L5** — « ou à un chiffre hors règle » au guide ;
  **L6** — ligne `tax` `DE` non scindée dans l'e2e de l'AC-8 (vraie sonde) et `invariant_des_corrections` dans l'e2e de
  l'AC-11. **L7** (édition par script) : noté ; même écart à cette remédiation, déclaré : le test de dépôt
  `la_lecture_marque_les_lignes_d_une_contre_passation` a été ajouté en fin de `vat_form_repository.rs` par une
  redirection du shell (ajout pur, aucun remplacement), toutes les autres éditions par l'outil. **L3** (ancien code
  383 de 81-1a proposé comme famille) : hors périmètre, déjà en issue. Rejeté : aucun.
  **Décision Q-4a-1 du décideur TVA (2026-12-07), appliquée ici** (C-4a-14) : neuvième code non bloquant
  `VAT_FORM_RATE_OF_OTHER_PERIOD` (vente au crédit datée d'après un changement à l'ancien taux, ou ligne datée d'avant
  un changement au nouveau taux), sans effet sur les chiffres ; contre-passation exemptée par
  `LigneCodeeLue.est_contre_passation` (de `journal_entries.reverses_entry_id`, une colonne lue de plus par
  `lignes_codees_suisses`, aucune migration) ; diminution à l'ancien taux non avertie (Q-1-8). Tests :
  `vente_a_l_ancien_taux_signalee_sans_bloquer` (TVA-0005 tenue), `taux_d_une_autre_periode_ni_diminution_ni_taux_du_jour`,
  `vente_au_nouveau_taux_avant_le_changement_signalee`, contre-passation marquée dans
  `contre_passation_d_une_diminution_ancienne_au_chiffre_ancien`, codes à neuf, e2e HTTP
  `la_vente_a_l_ancien_taux_signalee_la_contre_passation_non`, dépôt `la_lecture_marque_les_lignes_d_une_contre_passation` ;
  titres aux quatre catalogues (G33 (c)), guide d'API, note de version ; reprise croisée pour 83-2b (neuf entrées).
  Gates : voir l'entrée suivante.
- 2026-12-07 — **Revue de code P1, gates réellement exécutés** (serveur dev2, place 1) : `cargo nextest run -p kesh-core`
  sans verrou **673/673** (`core-q4a1.log`, avant le commit) ; clippy du workspace rouge une fois
  (`clone_on_copy` dans un test neuf, corrigé), puis **vert** (`clippy-p1b.log`) ; `cargo fmt --check` vert ; au commit
  `49d784e08` : **nextest complète** (profil ci) **7945/7945 passés, 24 ignorés** (`final2.log`) ; gate frontend
  (`front.sh 4a final2`) : check 0, lint-i18n-ownership 0, **Vitest 7418/7418 (417 fichiers)**, build 0. Au commit
  suivant (spec E2E seule : défilement jusqu'au groupe des acquisitions avant la capture) : E2E partiel
  `journal-entry-vat-codes.spec.ts` **1/1** (`e2e-p1b`, port 3834 ; premier passage `e2e-p1` 1/1 au commit
  `49d784e08`, capture sans le groupe visible) ; capture `e834a/captures/05b-famille-d-acquisition-en-tete.png` (thème
  clair : APSETRM en tête du groupe *Acquisitions*, champ « Selon compte », rien de choisi). Validation XSD : sans objet.

- **Revue de code P2** (2026-12-07, passe ciblée sur la remédiation `b126f52d9..ee37e3737`, modèle A) : 0 CRITICAL,
  0 HIGH, 0 MEDIUM, 4 LOW — boucle de revue terminée. Lot des LOW par l'orchestrateur : L1 (manuel : le chiffre suit
  le taux réellement appliqué, avertissement sans blocage, contre-passation non signalée) et L2 (guide d'API : « tant
  que la version du formulaire porte ce chiffre ») corrigés en texte ; L3 (test de la branche « taux postérieur, base
  au débit ») renvoyé au solde 83-6 ; L4 sans objet. Gates : `textes_coherents` 51/51 après le lot ; nextest complète
  7945/7945 et front.sh vert à `49d784e08` (dernier commit de code), E2E partiel 1/1. Trend : P1 complète 0/0/2/7 →
  P2 ciblée 0/0/0/4. Statut : done.
