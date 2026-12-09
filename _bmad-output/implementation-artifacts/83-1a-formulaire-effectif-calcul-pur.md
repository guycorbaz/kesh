# Story 83-1a — Le formulaire effectif : le calcul pur

Status: done

<!-- Fiche fille, née le 2026-12-06 du découpage de la fiche 83-1 (`83-1-formulaire-effectif-calcul.md`, statut
`split`), validée en P1 et P2 avant découpage ; décision de l'orchestrateur au registre (C-0-6). Contexte relu au code
de la tête `9af776002` de `epic/tva-3-xml` (aucun changement de `crates/` ni de `docs/` depuis : les numéros de ligne
cités valent toujours). Sœur : 83-1b (`83-1b-formulaire-effectif-lecture-routes.md`), qui consomme ce que livre
celle-ci. Les AC sont renumérotés ; le numéro de la mère est donné en regard. Le tableau de correspondance complet
(mère → filles) est à la fin de la fiche 83-1b. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui tient ses livres dans Kesh**,
je veux **que le calcul du formulaire de décompte de l'AFC soit une fonction pure, sans I/O, qui prend les lignes
codées d'une période et rend chaque chiffre avec les lignes qui le composent**,
afin que **le décompte se reproduise depuis les livres (art. 70 al. 1 LTVA), soit testé ligne à ligne et par
propriétés, et que la lecture et les routes (83-1b), l'écran (83-2), la concordance (83-3), les corrections (83-4) et
le XML (83-5b) lisent un seul calcul**.

- Epic **83** (« Le décompte tiré du grand livre, et son XML », TVA-3 de la conception), première moitié de la
  story **3.1** de la conception. Fichier d'epic : `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Crates** : `kesh-core` seulement ; `kesh-vat` y entre en **dépendance**, sans modification ; une feature
  `test-support` sans dépendance y naît pour le générateur des propriétés (AC-6). Aucune lecture de
  base, aucune route, aucun écran, aucune clé i18n.
- **Issues** : les commits portent `refs #390 #391 #1605` ; les `closes` sont portés par 83-1b (au niveau de la PR).
- **Aucune migration.** Aucun contrat d'API touché (les routes sont 83-1b).

## Ce que la conception demande (recopié de la mère, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 0, § 3.1, § 4, § 12 (TVA-3, ligne 3.1), addendum du
2026-12-05 ; note sur la TVA étrangère § 5.2 (ligne TVA-3.1) et § 7 ; liste arrêtée des codes suisses.

1. **Le décompte se reproduit depuis le grand livre.** Chaque chiffre est une somme de lignes d'écriture **datées de
   la période**. Kesh ne lit plus ni le statut ni le type des documents (§ 0, principe 1 ; #390).
2. **Les périodes se calculent depuis la périodicité de l'année** (`vat_years.periodicity`) : douze mois, quatre
   trimestres, deux semestres ou l'année (§ 3.1). La période fiscale est l'année civile (art. 34 al. 2 LTVA, § 2.1).
3. **En méthode effective**, le formulaire (§ 3.1) :

   | Chiffre | Somme de |
   |---|---|
   | 200 | bases au crédit des codes comptés au chiffre d'affaires (imposables, 205, 220, 221, 225, 230, 280) |
   | 205, 220, 221, 225, 230, 280 | bases des codes portant ce chiffre |
   | 235 | bases au **débit** des codes de vente : diminutions de contre-prestation, comptées dans leur période (art. 41 LTVA) |
   | 289, 299 | 289 = 220 + 221 + 225 + 230 + 235 + 280 ; 299 = 200 − 289 |
   | 3xx | par taux à la date, base nette (crédit moins débit) et impôt (lignes `tax`) ; le numéro suit le formulaire en vigueur (table datée de l'Epic 81) ; le XML ne porte que le taux et le montant |
   | 38x | impôt sur les acquisitions (codes `acquisition`, base `vat_base_amount` ou ligne de base) |
   | 400, 405 | lignes `tax` des codes d'achat, matériel ou investissements |
   | 410, 415, 420 | lignes des codes `correction` |
   | 500 / 510 | impôt dû ou avoir ; arrondi aux 5 centimes en faveur de l'assujetti si `round_payable_to_5ct` |
   | 900, 910 | bases des codes hors champ portant ces chiffres |

4. **Rapports intermédiaires** : une période en cours affiche « provisoire » (§ 3.1) — la règle se calcule ici
   (AC-14), l'horloge et la route sont 83-1b.
5. **Corrections** (§ 4) : un avoir, un rabais, un escompte, une perte est une écriture codée datée de la période où
   elle est passée ; elle entre dans le décompte de **cette** période, sans geste particulier (art. 41 LTVA ; #391).
6. **Juridiction** (note § 5.2, TVA-3.1 ; § 7) : le calcul ne compte que `jurisdiction = 'CH'` ; « le code de la
   ligne reste la classification suisse ; c'est ce que lit le décompte suisse » ; le lien entre une ligne de base et
   ses lignes de TVA ne doit pas supposer une seule ligne de TVA par base.
7. **Chiffres datés** (addendum) : le chiffre se tient par version du formulaire (`vat_chiffres.rs`) ; les points à
   confirmer restent des constantes nommées.

## Exigences de l'orchestrateur (consignes de l'epic) tenues par cette fille

Filtre `CH` dans la fonction pure, défense en profondeur (AC-3) ; bases et impôts sommés séparément, sans jointure
base ↔ TVA (AC-4) ; chiffres de la table datée et de `form_box`, taux par `(catégorie, date)` reçus en entrée, aucun
3xx en dur (AC-5) ; 383 compatible avec `kesh_vat::tax::merge_acquisitions` (AC-7) ; rôles différés jamais comptés,
`vat_base_amount` d'une ligne `tax` sans base (AC-4, AC-6) ; décimal exact, CHF (AC-11) ; un seul calcul, pur, dans
`kesh-core` (AC-14). Le filtre `CH` de la requête, les années non servies, la période provisoire à l'horloge et les
routes sont 83-1b.

## Critères d'acceptation

### Périodes et motifs

**AC-1 (mère AC-1) — Les périodes de l'année (fonction pure).** `kesh-core` porte
`periodes_de_l_annee(year: i32, periodicity: VatPeriodicity) -> Vec<PeriodeCalendaire>` (`numero` 1-based, `du`,
`au`, bornes incluses) : `monthly` → 12 mois, `quarterly` → 4 trimestres (1.1–31.3, 1.4–30.6, 1.7–30.9,
1.10–31.12), `half_yearly` → 2 semestres, `yearly` → l'année. Les périodes couvrent l'année sans trou ni
chevauchement (test sur les quatre périodicités, année bissextile 2024 comprise : février 29 jours).
`periode(year, periodicity, numero) -> Option<PeriodeCalendaire>` rend `None` hors de `1..=n`.
**Bornes assujetties** : `bornes_assujetties(&PeriodeCalendaire, &[Inscription]) -> Option<(NaiveDate, NaiveDate)>`
rend le premier et le dernier jour de la période couverts par la réunion des inscriptions suisses (même règle de
jointure que `couverture`, `vat_settings.rs:411`), `None` si aucun jour n'est couvert (C-1-2). Elle juge « un jour
couvert » par `inscription_a_la_date` (AC-13), appelée **jour par jour** sur les 31 à 366 jours de la période (borne
haute connue, coût négligeable) : le premier et le dernier jour couverts sont les bornes, un trou intérieur n'y change
rien (la fonction ne rend pas de plages). Le découpage d'une inscription à une période n'a pas de seconde écriture :
`plage_dans(i, year)` (`vat_settings.rs:377`, privée, restreint une inscription à une année) se généralise en
`plage_dans(i, du, au)` et `couverture` l'appelle avec les bornes de l'année — si le développement choisit un calcul
par plages plutôt que par jours, c'est **cette** fonction, **une seule** définition (C-1a-5). Tests : inscription
commencée le 15 avril → T2 du 15.4 au 30.6 ; radiation au 31 août → T3 du 1.7 au 31.8 ; deux inscriptions jointives →
période entière ; deux inscriptions séparées d'un trou intérieur → premier et dernier jour couverts, trou compris ;
aucune → `None`.

**AC-2 (mère AC-3, partie pure) — La liste fermée des motifs d'indisponibilité.** `kesh-core` porte
`MotifFormulaireIndisponible` : `year_not_set`, `not_registered`, `method_not_served`, `consideration_not_served`,
avec `ALL` (liste fermée), `as_str()` et la réciproque (`from_str` ou `TryFrom<&str>`), testés dans les deux sens.
`year_not_set` et `not_registered` sont déjà les chaînes de `MotifNonAssujetti::as_str`
(`kesh-core/src/accounting/vat_settings.rs:518`) : le motif neuf les reprend de là (conversion
`From<MotifNonAssujetti>` ou test d'égalité des chaînes), **sans troisième graphie** (C-1-24). Le refus HTTP qui
porte ces motifs (`409 VAT_FORM_UNAVAILABLE`), l'ordre des contrôles et le test « dans les deux sens avec le
message » sont 83-1b (son AC-2).
**Les trois contrôles de service, en fonction pure** (C-1a-1) : `motif_d_indisponibilite(&ReglageAnnee, &PeriodeCalendaire,
&[Inscription]) -> Option<MotifFormulaireIndisponible>` rend, **dans cet ordre**, `method_not_served` si
`reglage.method != VatMethod::Effective`, `consideration_not_served` si `reglage.consideration !=
VatConsideration::Agreed`, `not_registered` si `bornes_assujetties` rend `None`, sinon `None` (`year_not_set` n'y est
pas : il suppose l'absence de réglage, que 83-1b juge avant d'avoir un `ReglageAnnee`). C'est la fonction « écrite
une fois » que 83-1b appelle pour la route du formulaire **et** pour chaque période de la liste (son AC-2), et que
`calculer_formulaire` suppose satisfaite (AC-14, précondition). Tests purs : un cas par motif et par valeur refusée
(`net_tax_rate`, `flat_rate`, `received`) ; l'ordre quand deux motifs coexistent (TDFN **et** non inscrit →
`method_not_served`) ; effective, convenues, une inscription couvrant un jour → `None` ; année en cours de couverture
partielle → `None`.

### Le calcul

**AC-3 (mère AC-5, partie pure) — Juridiction suisse seulement, dans la fonction pure.** La fonction pure **ignore**
toute ligne dont le code n'est pas `CH` (défense en profondeur derrière le filtre de la lecture, 83-1b) :
avertissement `VAT_FORM_FOREIGN_LINE_IGNORED`, non bloquant, qui ne peut naître que d'un appelant fautif. Test pur :
des lignes `DE` (code de genre `sale` catégorie `normal`, code d'achat ; base au crédit d'un produit, TVA au crédit
d'un compte `ForeignVatPayable`, TVA au débit d'un compte `ForeignVatRecoverable`) passées directement à la fonction
à côté de lignes `CH` ne changent aucun chiffre et rendent l'avertissement ; la ligne `DE` **ne figure pas** à `lines`
(AC-12 : `lines` ne liste que les lignes `CH`), seul l'avertissement la nomme (`lineId`). Une ligne dont le
`vat_code_id` est **absent** de `EntreeFormulaire.codes` (invariant de lecture rompu : sa juridiction est inconnue)
n'est ni ignorée ni comptée : avertissement bloquant `VAT_FORM_BOX_UNRESOLVED` avec `lineId`, ligne listée à `lines`
sans contribution (`vatCode` vide) — elle ne se perd pas en silence (C-1a-2).

**AC-4 (mère AC-6) — Bases et impôts sommés séparément ; aucune hypothèse d'une ligne de TVA par base.** Le calcul
parcourt les lignes **une à une** ; chaque ligne apporte sa propre contribution (base ou impôt), sans jointure à une
autre ligne ni regroupement par `vat_group` (le groupe n'est lu que pour le détail). Une ligne `tax` qui porte
`vat_base_amount` apporte **en plus** une base égale à ce montant, signée par le côté de la ligne (crédit → +,
débit → −, sens naturel du chiffre ; C-1-6), **si son groupe `(entry_id, vat_group)` ne porte aucune ligne `base`** —
**pour les seuls codes dont la base se compte** : vente (AC-6) et acquisition côté TVA due (AC-7). Si le groupe porte
une ligne `base` (81-4b l'admet et compare alors la ligne à sa seule base déclarée, `vat_lines.rs:612`), la base
déclarée **n'est pas comptée** : la conception la définit comme la « base déclarée pour une ligne de TVA qui n'a pas
de base dans l'écriture » (§ 1.3), et la compter en plus doublerait la base (une acquisition saisie avec sa charge
codée et sa TVA due à base déclarée rendrait 38x base = 2 × la charge) ; la ligne garde sa contribution d'impôt et
porte l'avertissement **non bloquant** `VAT_FORM_DECLARED_BASE_IGNORED` (`lineId`) (C-1-20). Savoir si un groupe porte
une ligne `base` est un test d'appartenance à un ensemble de groupes, non une jointure : il ne multiplie rien.
La base déclarée d'une ligne `tax` d'un code d'achat, de correction ou hors champ ne compte à aucun chiffre (AC-9).
Les rôles `base_deferred` et `tax_deferred` ne sont **jamais** comptés : la fonction pure les ignore (la lecture les
exclut aussi, 83-1b) ; test pur : une ligne différée ne change rien. Tests purs :
- un groupe de vente à **une base et deux lignes `tax`** du même code (deux lignes de TVA due pour une même base ; un
  groupe ne porte qu'un code, et la scission de 81-4b n'écrit pas de seconde ligne `tax` : sa part non déductible est
  une ligne ordinaire sans code, C-4-18) → base comptée une fois, impôt = somme des deux ;
- une ligne `tax` à base déclarée dans un groupe qui porte une ligne `base` (vente, et acquisition côté TVA due) → base
  comptée une fois (celle de la ligne `base`), avertissement non bloquant `VAT_FORM_DECLARED_BASE_IGNORED` ;
- un groupe à **deux bases et une ligne `tax`** → base = somme des deux, impôt compté une fois ;
- une ligne `tax` sans base, avec `vat_base_amount` (importation codée, acquisition) ;
- une acquisition à deux lignes `tax` de sens opposés (TVA due au crédit, impôt préalable au débit) : chacune à son
  chiffre (AC-7), aucune annulation.
Le test e2e de cette règle (groupe à plusieurs lignes `tax` passé par la lecture et la route) est 83-1b (son AC-9).

**AC-5 (mère AC-7, partie pure) — Chiffres datés, taux à la date reçus en entrée, aucun 3xx en dur.** Le chiffre
d'une ligne est `vat_chiffres::chiffre_du_code(kind, form_box, rate_category, date_de_l_écriture)`
(`kesh-core/src/accounting/vat_chiffres.rs:147`) ; pour un code de diminution (`form_box = 235`) ou de vente par
option (`205`), le chiffre 3xx dont il réduit ou augmente la base est `version_a_la_date(date)?.chiffre_de_vente(catégorie)`
(`vat_chiffres.rs:84`, `:133`). Le taux d'une ligne de catégorie `c` à la date `d` est lu dans
`EntreeFormulaire.taux` (`TauxParDate`, clé `(catégorie, date)`, valeur `Option<Decimal>`), que la lecture de 83-1b
remplit **tel qu'il était à `d`, taux désactivé compris** (C-1-17, C-1-21, côté 83-1b) ; la fonction pure ne lit
aucune base. Les lignes 3xx et 38x se regroupent par **(chiffre, taux)** : deux taux d'une même catégorie dans une
période donnent deux lignes du même chiffre. Aucun numéro 302, 303, 312, 313, 342, 343, 382, 383 n'est écrit dans le
code de production de la story (garde **mécanique**, C-1a-8 : les tests vivent dans `crates/kesh-core/src/accounting/vat_form_tests.rs` — patron
`vat_lines_tests.rs` —, si bien que `vat_form.rs` ne porte aucun test et que `grep -nE "\b3[0-9]{2}\b"` s'y lit sans
exclure de bloc `#[cfg(test)]` ; un test de `vat_form_tests.rs` lit `include_str!("vat_form.rs")`, retire les
commentaires `//` et rend rouge toute occurrence d'un nombre de 300 à 399 ; le résultat de la commande, hors
commentaires, figure aussi au Dev Agent Record). Tests purs : des lignes datées du 31.12.2023 et du 1.1.2024 rendent 302 à 7,70 et
303 à 8,10 (la fonction pure n'impose pas qu'une période tienne dans une année) ; deux taux `normal` dans la même
période (entrée `taux` à deux dates) → deux lignes 303. Une ligne dont le chiffre ne se résout pas (date avant 2018,
catégorie absente de la table) ou dont la catégorie n'a pas de taux à la date (`None` ou clé absente) n'est comptée
**nulle part** : avertissement `VAT_FORM_BOX_UNRESOLVED` ou `VAT_RATE_MISSING_AT_DATE` avec `lineId`, ligne listée sans
contribution (C-1-8). **Un chiffre fixe n'épargne pas le 3xx dérivé** (C-1a-3) : pour un code `sale` de chiffre 205
ou 235, la ligne n'est comptée que si **les deux** se résolvent — le chiffre fixe **et** le 3xx de sa catégorie
(`version_a_la_date(date)?.chiffre_de_vente(catégorie)`, `None` pour une date avant 2018 ou une catégorie hors de la
table, par exemple une catégorie propre à la société) ; sinon `VAT_FORM_BOX_UNRESOLVED`, la ligne n'est comptée
**nulle part** (ni 200, ni 205, ni 235) : compter le 235 sans son 3xx romprait l'invariant de TVA-0005 (299 ≠ Σ 3xx).
Test pur : un code 235 d'une catégorie absente de la table, et un code 205 daté du 31.12.2017 → avertissement, aucun
chiffre ne bouge. **Le taux n'est requis que là où il sert** — les contributions par taux : lignes `base` et `tax`
d'un code `sale` imposable, 205 ou 235 (3xx), lignes `base` et `tax` côté TVA due d'un code `acquisition` (38x). Les
lignes des codes `purchase` (400, 405), `correction` (410, 415, 420), `outside`, `sale` non imposables (220 à 280) et
la ligne `tax` d'acquisition côté impôt préalable (constante de l'AC-7) ne lisent **aucun** taux et ne rendent jamais
`VAT_RATE_MISSING_AT_DATE`, même si leur code porte une catégorie (`IPM`, `COR` en portent une) : un taux absent ne
retire pas l'impôt préalable du formulaire (C-1-22). Test pur : une ligne `tax` d'un code `purchase` de catégorie sans
taux à la date compte à son chiffre. Les tests e2e des années 2023 et 2025 et du changement de taux en cours d'année
sont 83-1b (son AC-5).

**AC-6 (mère AC-8) — Les chiffres de vente et le chiffre 235, et l'invariant de TVA-0005.** Pour chaque ligne de base
d'un code `CH` de genre `sale`, `s = crédit − débit` (base déclarée signée comprise, AC-4) :
- chiffre **imposable** (dérivé, 3xx) ou **205** : `s > 0` → 200 += `s` ; `s < 0` → 235 += `−s` ; 3xx(taux) base
  += `s` ; pour 205, en plus, 205 += `s` (205 est un « dont » du 200, hors 289) ;
- chiffre **220, 221, 225, 230 ou 280** : 200 += `s` et le chiffre += `s` (le débit réduit le chiffre où la vente a
  été déclarée ; C-1-4, Q-1-3) ;
- chiffre **235** (codes de diminution) : 235 += `−s` ; 3xx de sa catégorie, base += `s` ; rien au 200.
Les lignes `tax` d'un code `sale` à catégorie (imposable, 205, 235) : 3xx(taux) impôt += `crédit − débit`. Une ligne
`tax` sur un code `sale` de chiffre 220, 221, 225, 230 ou 280 (même avec une catégorie) ou sur un code `outside` →
avertissement `VAT_TAX_ON_UNTAXED_CODE`, non comptée (sa base déclarée non plus) ; sur un code `sale` **sans catégorie
et sans chiffre résolu** (ou 205 sans catégorie) → `VAT_FORM_BOX_UNRESOLVED`, comme au tableau de l'AC-9 (aucun
chiffre résolu), les deux étant bloquants (précisé à la revue P1, L2). Le
tableau complet « genre, chiffre, rôle → contribution » est l'AC-9.
289 = 220 + 221 + 225 + 230 + 235 + 280 ; 299 = 200 − 289. Les codes `outside` ne comptent **pas** au 200 (C-1-5) :
900 += `s`, 910 += `s` selon leur `form_box`. **Invariant** (contrôle TVA-0005 de `kesh-vat`,
`crates/kesh-vat/src/checks.rs:363`) : **299 = Σ des bases 3xx**, vérifié par un test de propriété sur des lignes
tirées au hasard (codes de chaque chiffre, deux côtés, bases déclarées, deux versions). **Le générateur** (commun aux
propriétés des AC-6, AC-9 et AC-12, **une seule définition**, réemployée par 83-3a, 83-4a et 83-5b) vit dans un
module à lui, `crates/kesh-core/src/accounting/vat_form_generateur.rs`, déclaré `#[cfg(any(test, feature =
"test-support"))] pub mod vat_form_generateur;` dans `accounting/mod.rs` — feature neuve `test-support` de
`kesh-core`, **sans dépendance** (`[features] test-support = []` à `crates/kesh-core/Cargo.toml`, qui n'a pas encore
de section `[features]` ; patron de `kesh-qrbill`, `crates/kesh-qrbill/Cargo.toml:27` : absente de toute construction
de production ; les tests de `kesh-core` lui-même la voient par `cfg(test)`, sans auto-dépendance de développement,
qui ne servirait qu'à un test d'intégration de la crate, que cette story n'en a pas) —, si bien que les tests de
`vat_concordance.rs` (même crate, 83-3a) et ceux de `kesh-api` (83-5b, en activant la feature dans ses
`[dev-dependencies]`, patron `crates/kesh-api/Cargo.toml:157`) l'appellent sans le recopier ; il expose le tirage d'une `EntreeFormulaire`
par graine et ses briques (tirage d'un code, d'une ligne, d'un groupe) en fonctions publiques, pour qu'un appelant
l'**étende** de ses propres lignes (83-3a : lignes du grand livre) sans le réécrire (C-1a-9). Il est **déterministe
et maison** — le dépôt n'a ni `proptest` ni `quickcheck`, et la story n'ajoute aucune dépendance de test (C-1a-4) : un générateur
congruentiel à graine fixe, **au moins 2000 jeux** de 1 à 12 lignes, tirés parmi tous les genres, tous les chiffres
de `form_boxes()` (jeux de codes construits **par genre, chiffre et catégorie**, jamais par nom), les deux côtés, les
bases déclarées avec et sans ligne `base` dans le groupe, plusieurs lignes `tax` par groupe, plusieurs bases par
groupe, lignes `DE` et différées, dates des deux versions du formulaire, taux présents et absents, inscriptions
couvrantes ou non ; **la graine et le jeu fautif s'impriment à l'échec** (message d'`assert!`), et un test de contrôle
vérifie que le générateur produit au moins une ligne de **chaque** cas du tableau de l'AC-9 (sans quoi la propriété
passerait à vide). Tests purs : 235 (code imposable au
débit, code non imposable au débit, code de chiffre 235) ; 205. Les tests #391 (vente de mars et sa diminution d'août,
contre-passation comprise, deux trimestres lus par la route) et l'assertion de l'invariant dans chaque test e2e sont
83-1b (son AC-9).

**AC-7 (mère AC-9) — Acquisitions (38x) et chiffre 383.** Pour un code `CH` de genre `acquisition` : une ligne `tax`
sur un compte du côté de la TVA due (tout rôle autre que `VatRecoverable`, différé et étranger exclus par AC-3 et
AC-4) → 38x(taux) impôt += `crédit − débit`, et sa base déclarée → 38x base (si le groupe n'a pas de ligne `base`,
AC-4) ; une ligne `tax` du côté de l'impôt préalable (`VatRecoverable`) → chiffre `CHIFFRE_PREALABLE_DES_ACQUISITIONS`
(constante nommée, **400, à confirmer**, Q-1-4) += `débit − crédit`, sa base déclarée ignorée (pas de double base) ;
une ligne de base → 38x base += `débit − crédit`. Le classement du côté réemploie `est_cote_impot_prealable`
(`kesh-core/src/accounting/vat_lines.rs:437`, rendue `pub`). **Ce que rend le calcul** : `acquisitions: [{ box,
category, rate, base, tax }]`, **une ligne par (chiffre, taux), non agrégée** ; le total du chiffre (somme des bases
et des impôts) figure dans `totals` (`acquisitionBase`, `acquisitionTax`). L'agrégation en une ligne 383 et son
avertissement de taux mêlés restent à `kesh-vat` : la story 83-5b passe ces lignes, non agrégées (taux en
centièmes, base en centimes), à la génération de la crate, qui les agrège par
`kesh_vat::tax::merge_acquisitions` (`crates/kesh-vat/src/tax.rs:264`, appelée par `crates/kesh-vat/src/lib.rs:185`)
(C-1-7). Test pur : deux lignes d'acquisition
de catégories `normal` et `reduced` rendent deux lignes 38x de taux distincts. Le test e2e qui passe ces lignes,
converties en `RatedTurnover`, à `merge_acquisitions` est 83-1b (son AC-9).

**AC-8 (mère AC-10) — Impôt préalable et corrections.** Lignes `tax` des codes `CH` de genre `purchase` : chiffre
`form_box` (400 ou 405) += `débit − crédit` (la part non déductible n'est pas une ligne `tax`, 81-4b C-4-18 : rien à
retrancher). Codes `correction` : 410 += `débit − crédit` ; 415 et 420 += `crédit − débit` (constantes de sens
nommées, à confirmer ; le motif et la part déductible au formulaire sont la story 83-4 — C-1-15). **Les chiffres que
le calcul doit connaître par leur numéro sont des constantes publiques de `vat_form.rs`** (aucune autre graphie, C-1a-6) :
`CHIFFRE_PREALABLE_CHARGES` (400, aussi `CHIFFRE_PREALABLE_DES_ACQUISITIONS`, AC-7), `CHIFFRE_PREALABLE_INVESTISSEMENTS`
(405), `CHIFFRE_DEGREVEMENT_ULTERIEUR` (410), `CHIFFRE_CORRECTION_PREALABLE` (415), `CHIFFRE_REDUCTION_DEDUCTION` (420) ;
le calcul lit aussi 200, 205, 235, 289, 299, 500, 510, 900 et 910 par des constantes `CHIFFRE_*` du même module qui
composent la liste `CHIFFRES_DU_FORMULAIRE` (AC-14), jamais par un littéral répété ; 83-3a, 83-4a et 83-5b les
importent, aucune ne récrit un numéro (noms exacts au Dev Agent Record si le développement en choisit d'autres). Les lignes de base
des codes `purchase` et `correction` ne comptent à aucun chiffre (listées sans contribution, sans avertissement).
Tests purs : contributions par genre et par côté.

**AC-9 (mère AC-10 bis) — Aucune ligne perdue en silence (inventaire des non-résolus).** Pour toute ligne `CH` de rôle
`base` ou `tax` dont l'écriture est datée de la période **et** d'un jour inscrit (AC-13), la fonction pure rend
**exactement une** des trois issues : (a) au moins une contribution ; (b) « sans contribution admise », liste **close**
`SANS_CONTRIBUTION_ADMISE` de `kesh-core`, de deux cas — ligne `base` d'un code `purchase`, ligne `base` d'un code
`correction` ; (c) un avertissement qui la nomme (`lineId`) : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`,
`VAT_TAX_ON_UNTAXED_CODE`. Tableau de référence (genre du code, chiffre, rôle → contribution) :

| Genre | Chiffre du code | `base` | `tax` (et sa base déclarée) |
|---|---|---|---|
| `sale` | imposable (dérivé) ou 205 ou 235, catégorie résolue | 200, 235, 205, 3xx base (AC-6) | 3xx impôt ; base déclarée comme une base si le groupe n'a pas de ligne `base`, sinon ignorée (avertissement non bloquant, AC-4) |
| `sale` | 220, 221, 225, 230, 280 | 200 et le chiffre | avertissement `VAT_TAX_ON_UNTAXED_CODE` |
| `sale` | aucun chiffre résolu | avertissement `VAT_FORM_BOX_UNRESOLVED` | idem |
| `outside` | 900, 910 | 900 ou 910 | avertissement `VAT_TAX_ON_UNTAXED_CODE` |
| `acquisition` | 38x | 38x base | côté TVA due : 38x impôt (+ base déclarée si le groupe n'a pas de ligne `base`, AC-4) ; côté préalable : constante AC-7, sans taux (AC-5) |
| `purchase` | 400, 405 | sans contribution admise | 400 ou 405 ; base déclarée ignorée |
| `correction` | 410, 415, 420 | sans contribution admise | 410, 415 ou 420 ; base déclarée ignorée |

Test de propriété (même générateur que l'AC-6, lignes tirées au hasard parmi tous les genres et tous les chiffres) :
chaque ligne tombe dans une et une seule des trois issues ; un test pur nomme le cas « sale 220 avec ligne de TVA ».
Chaque avertissement porte `blocking: true` s'il laisse une ligne non comptée (les trois ci-dessus et
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`, AC-13), `false` sinon (`VAT_FORM_FOREIGN_LINE_IGNORED`,
`VAT_FORM_DECLARED_BASE_IGNORED` — la ligne garde sa contribution d'impôt, AC-4) : 83-5b refuse de produire le XML
d'un formulaire qui porte un avertissement bloquant, et 83-2 l'affiche en tête (C-1-19). **Liste fermée publique** :
les six codes sont des constantes `&'static str` de `vat_form.rs` et figurent dans `CodeAvertissementFormulaire::ALL`
(avec `as_str()`, la réciproque, et `est_bloquant()` — **le seul endroit où le caractère bloquant d'un code s'écrit**,
test : les six valeurs `blocking` du tableau ci-dessus), `VAT_FORM_FOREIGN_LINE_IGNORED`,
`VAT_FORM_DECLARED_BASE_IGNORED`, `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`,
`VAT_FORM_LINE_OUTSIDE_REGISTRATION` ; les stories aval (83-2a : parité avec les messages, 83-4a : deux codes de plus)
ajoutent leurs codes à cette liste sans en écrire une seconde (C-1a-6). Test : chaque variante de `ALL` se sérialise
en sa constante et la réciproque la rend (deux sens) ; un code absent de `ALL` ne peut être émis par le calcul (le
calcul ne construit un avertissement que par le type).

**AC-10 (mère AC-11) — 500 et 510.** `impot_du = Σ impôts 3xx + Σ impôts 38x` ; `impot_prealable = 400 + 405 + 410 −
415 − 420` (acquisitions côté impôt préalable comprises par la constante de l'AC-7) ; `solde = impot_du −
impot_prealable` ; `solde ≥ 0` → 500 = `solde`, 510 = 0 ; sinon 500 = 0, 510 = `−solde`. Le solde est **exact**
(somme des lignes, quatre décimales) ; `payableRounded` est l'arrondi de `kesh_vat::tax::round`
(`crates/kesh-vat/src/tax.rs:92`) : `Rounding::FiveCentsInFavour` si `round_payable_to_5ct` de l'année, sinon
`Rounding::Cent` — un seul calcul, en `kesh-core`, qui dépend alors de `kesh-vat` (crate pure, sans dépendance ;
C-1-10). **La conversion** : `round` prend un `ExactAmount` (`ExactAmount::from_units`, unités de 10⁻¹² franc,
`tax.rs:35`) et rend un `Amount` en centimes (`Amount::cents()`, `amount.rs:35`) : le solde `Decimal` se convertit en
unités par `mantisse × 10^(12 − échelle)` (`checked_mul`, échelle ≤ 12 vérifiée), et le résultat se reconvertit en
`Decimal` d'échelle 2 (`Decimal::new(cents, 2)`). Aucun `unwrap`/`expect` en production : si la conversion ou
`round` rend `Overflow` (solde de l'ordre de 10¹⁵ francs ou plus, hors de portée des colonnes `DECIMAL(19,4)` d'une
période réaliste), `payableRounded` rend le solde **exact** et le formulaire porte `VAT_FORM_BOX_UNRESOLVED` bloquant
sans `lineId` (`lineId` facultatif dans l'avertissement, AC-14) — le XML est alors refusé, jamais faux (C-1a-7).
**L'effet d'une contribution sur les totaux** est **une** fonction pure publique, `effet_sur_les_totaux(&Contribution)
-> (Decimal, Decimal)` (effet sur `taxDue`, effet sur `inputTax`), dont le calcul de `taxDue` et `inputTax` ci-dessus
se sert lui-même — **aucune seconde écriture** du « quels chiffres vont dans quel total » (C-1a-6) : impôt d'un 3xx
ou d'un 38x (contribution `part: tax` portant un taux) → `taxDue` += montant ; 400, 405, 410 → `inputTax` += montant ;
415, 420 → `inputTax` −= montant ; une base → aucun effet ; le côté se lit à `part`, à la présence du taux et aux
constantes de l'AC-8, jamais à un littéral ; une contribution `part: tax` sans taux d'un autre chiffre n'est jamais
construite par le calcul (test de propriété : toute contribution d'impôt sans taux porte l'un des cinq chiffres de
l'AC-8) et rend `(0, 0)`, sans panique. 83-3a la réemploie sans la réécrire. Tests : 950,54 → 950,50 en 5
centimes, −950,51 → −950,55 ; arrondi au centime d'un solde à quatre décimales ; échelle > 12 et valeur énorme →
bras `Overflow` sans panique ; `taxDue` = Σ `effet_sur_les_totaux` sur toutes les contributions (propriété,
générateur de l'AC-6) ; une contribution par chiffre → son effet.

**AC-11 (mère AC-12, partie pure) — Montants.** Toute somme est un `rust_decimal::Decimal` exact (aucun flottant,
aucun arrondi intermédiaire) ; seule `payableRounded` est arrondie. Une ligne compte par ses `debit`/`credit` (CHF,
devise principale) : `LigneCodeeLue` ne porte **pas** `amount_currency`, qui n'est pas lu ; `vat_base_amount` est en
CHF (colonne, `20261204000001_journal_lines_vat.sql`). Le test d'une ligne en devise lue par le dépôt est 83-1b (son
AC-9).

**AC-12 (mère AC-13, partie pure) — Le détail des lignes comptées.** Le résultat porte `lines` : **chaque** ligne
codée `CH` (rôle `base` ou `tax`) reçue en entrée d'une écriture datée de la **période calendaire** (AC-13), dans
l'ordre reçu de la lecture (date, numéro d'écriture, `entry_id`, `line_order` — l'ordre est posé par 83-1b ; la
fonction pure ne réordonne pas), avec `lineId`, `entryId`, `entryNumber`, `entryDate`, `journal`, `description`,
`accountId`, `accountNumber`, `accountName`, `vatCodeId`, `vatCode`, `vatRole`, `vatGroup`, `debit`, `credit`,
`declaredBase`, et `contributions: [{ box, rate, part: "base"|"tax", amount }]` (`rate` pour 3xx et 38x seulement).
Pour tout chiffre `b` (hors totaux 289, 299, 500, 510), **la somme des contributions de `b` sur toutes les lignes
égale le chiffre** (et pour 3xx/38x, par taux et par partie) : test de propriété (même générateur que l'AC-6). Le
calcul ne lit ni journal, ni document, ni provenance (aucun de ces champs n'entre dans le calcul ; `journal` n'est
qu'affiché). Les tests #1605 (écriture du journal Banque sans document) et #390 (facture validée non codée, statut
changé) et l'assertion « Σ contributions = chiffre » dans chaque test e2e sont 83-1b (son AC-9).

**AC-13 (mère AC-13 bis) — Les jours inscrits.** La lecture (83-1b) porte sur la **période calendaire** entière ;
c'est la fonction pure qui ne compte une ligne que si la date de son écriture est **couverte par une inscription
suisse** (`EntreeFormulaire.inscriptions`) — le prédicat « une inscription couvre ce jour » existe déjà dans
`statut_a_la_date` (`kesh-core/src/accounting/vat_settings.rs:541`, `:548`, `i.du <= date && i.au.is_none_or(…)`) : il
s'en extrait une fonction `pub` (`inscription_a_la_date(&[Inscription], NaiveDate) -> Option<&Inscription>` : elle
rend l'inscription, dont `statut_a_la_date` a besoin) que `statut_a_la_date`, cet AC et `bornes_assujetties`
(AC-1) appellent, sans seconde écriture (C-1-24) — non seulement comprise entre les bornes assujetties : deux
inscriptions séparées d'un trou dans la période n'en font pas une seule plage. Une ligne hors des jours inscrits
figure à `lines` sans contribution ; si c'est une ligne `tax`, avertissement bloquant
`VAT_FORM_LINE_OUTSIDE_REGISTRATION` (une TVA codée avant l'inscription ou après la radiation ne se déclare pas, mais
ne disparaît pas sans le dire) (C-1-18). Pourquoi : un code sans catégorie (exportation, 220…) s'emploie aussi à une
date non assujettie (rang 3, `api-external.md`) : sans cette règle, le chiffre d'affaires d'avant l'inscription
gonflerait le 200 du trimestre où elle commence. Tests purs : inscription du 15 avril, une exportation du 10 avril →
absente du 200 du T2, listée sans contribution ; une ligne `tax` du 10 avril → avertissement ; deux inscriptions avec
un trou de quelques jours → les lignes du trou ne comptent pas ; `statut_a_la_date` inchangé (ses tests restent
verts). Le test e2e est 83-1b (son AC-9).

### Structure

**AC-14 (mère AC-14, puces 1 et 4 ; mère AC-2, règle pure) — Un seul calcul, pur, et la forme de son résultat.**
- `kesh-core/src/accounting/vat_form.rs` (neuf, déclaré dans `accounting/mod.rs`) : types `PeriodeCalendaire`,
  `LigneCodeeLue`, `CodeDuFormulaire`, `TauxParDate`, `EntreeFormulaire` (réglage de l'année, période, **inscriptions**,
  lignes, codes, taux, aujourd'hui), `FormulaireTva` (sérialisable, `camelCase`, montants en chaînes comme les
  rapports, feature `serde-str`), `Contribution` (`{ chiffre: u16, rate: Option<Decimal>, part: PartContribution,
  amount: Decimal }`, `chiffre` sérialisé `box`, C-1a-10 ; `PartContribution` = `base` | `tax`), `AvertissementFormulaire` (AC-9),
  `MotifFormulaireIndisponible` (AC-2), et `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva`, **sans I/O**,
  qui **suppose** `motif_d_indisponibilite(…) == None` (précondition documentée, AC-2 ; jamais de panique si elle est
  violée : le calcul n'applique alors que les règles de la méthode effective, et c'est l'appelant — le service de
  83-1b — qui a refusé avant, C-1a-1). Types des champs de l'entrée : `lignes: Vec<LigneCodeeLue>`, `codes:
  HashMap<i64, CodeDuFormulaire>` (clé `vat_code_id`), `taux: TauxParDate`, `inscriptions: Vec<Inscription>`,
  `aujourd_hui: NaiveDate` ; `LigneCodeeLue` porte des identifiants `i64` et `CodeDuFormulaire.form_box: Option<u16>`
  (la colonne est `i16`, bornée de 100 à 999 par `chk_vat_codes_form_box` : la conversion est celle de
  `VatCode::form_box_u16`, `kesh-db/src/entities/vat_code.rs:72`, que 83-1b emploie sans en écrire une seconde ;
  C-1a-12). `CodeDuFormulaire` ajoute à `CodeLu`
  (`vat_lines.rs:119`) ce que le décompte lit en plus (`id`, code court, libellé `label` — non lu par le calcul,
  porté pour le texte du 280 de 83-5b, C-1a-11 —, `form_box`) : le dépôt (83-1b) le construit
  par `code_lu` (`kesh-db/src/repositories/vat_lines.rs:44`) puis complète, ou `form_box` s'ajoute à `CodeLu` — au
  choix du développement de **cette** fille, **une seule** construction d'un code lu ; le choix s'écrit au Dev Agent
  Record, 83-1b le suit. Les fonctions de l'AC-1 vivent dans ce module (ou `vat_settings.rs`, au choix du
  développement, une seule définition). `TauxParDate` est **nommé neuf** : `TauxALaDate` (`vat_lines.rs:652`) existe
  déjà, clé `(Juridiction, catégorie)` sans date, pour un autre usage.
- **Provisoire** (règle de la mère AC-2, C-1-11) : une période est provisoire si son dernier jour (borne assujettie,
  ou borne calendaire quand il n'y en a pas) est **postérieur ou égal** à `EntreeFormulaire.aujourd_hui`. La règle
  s'écrit **une fois**, dans une fonction pure publique (`est_provisoire(fin, aujourd_hui) -> bool`, nom au choix du
  développement), que `calculer_formulaire` appelle et que la liste des périodes de 83-1b appellera. Une période
  entièrement future est calculée, provisoire et vide. Tests purs : la veille du dernier jour → provisoire ; le jour
  même → provisoire ; le lendemain → non.
- Le résultat porte : `period` — **noms exacts** `{ year, number, periodicity, calendarFrom, calendarTill, from,
  till, provisional }`, les mêmes que la liste des périodes de 83-1b (son AC-3) : `calendarFrom`/`calendarTill` les
  bornes calendaires, `from`/`till` les bornes assujetties (`Option<NaiveDate>`, `null` en JSON quand
  `bornes_assujetties` rend `None`, ce que la précondition de `calculer_formulaire` exclut ; aucun autre nom, pas de
  `registeredFrom`) —,
  `method`, `consideration`, `roundPayableTo5ct`, `figures` (`[{ box, amount }]`, liste ordonnée **fixe** de 200, 205,
  220, 221, 225, 230, 235, 280, 289, 299, 400, 405, 410, 415, 420, 500, 510, 900, 910, zéros compris — **cet ordre est
  la constante publique `CHIFFRES_DU_FORMULAIRE: [u16; 19]`**, que 83-2a lit pour sa parité de libellés et que le
  calcul parcourt pour construire `figures` : une seule écriture, C-1a-6), `suppliesPerRate` (`[{ box,
  category, rate, base, tax }]`, par chiffre puis taux décroissant), `acquisitions` (AC-7), `totals` (`taxDue`,
  `inputTax`, `payable` exact signé, `payableRounded`, `acquisitionBase`, `acquisitionTax` ; `taxDue` est le total du
  formulaire au chiffre 399 et `inputTax` celui du chiffre 479, que 83-2 imprime sous ces numéros), `lines` (AC-12),
  `warnings` (`[{ code, lineId?, category?, date?, box?, expected?, found?, blocking }]`, AC-9 ; `lineId` est
  facultatif — C-1a-7 —, et `box`, `expected`, `found` (chaînes) sont **facultatifs et jamais renseignés par cette
  story** : ils sont là pour que 83-3a et 83-4a n'aient pas à remodeler la structure ; absents du JSON quand ils sont
  `None`, test de sérialisation). En Rust, tout champ sérialisé `box` (`figures`, `suppliesPerRate`,
  `acquisitions`, `Contribution`, `AvertissementFormulaire`) s'appelle `chiffre` avec `#[serde(rename = "box")]`
  (`box` est un mot réservé), et `code` est typé `CodeAvertissementFormulaire`, sérialisé par `as_str()` (C-1a-10).
  **Ce que 83-5b y trouve pour le XML** : les
  bases et impôts par (chiffre, taux) et le 205 ; le texte facultatif du 280 se compose des **libellés** des codes
  des `lines` de contribution 280 (choix de 83-5b, C-5b-11 : sans les descriptions d'écriture, qui peuvent nommer des
  clients) — le formulaire porte le code court (`vatCode`) et `vatCodeId`, le libellé est dans `CodeDuFormulaire`
  (`label`, C-1a-11) de l'entrée que rend `formulaire_tva_et_entree` (83-1b) ; l'UID et la période viennent de `period` et des
  inscriptions (`vat_settings`), non du formulaire ; 83-5b **n'arrondit pas** une base à plus de deux décimales :
  elle refuse de produire le XML (`KESH_AMOUNT_NOT_IN_CENTS`) — l'écart du 500 reste Q-1-6. La conversion d'un
  montant `Decimal` vers `kesh-vat` est **publique et nommée** ici (`decimal_en_exact`, `centimes_en_decimal`,
  C-1a-13) : 83-5b la réemploie sans en écrire une seconde. *(Annoté au développement, 2026-12-06, sur note de
  l'orchestrateur : cette phrase disait « l'arrondi des bases à deux décimales est l'affaire de 83-5b ».)*
- Test de sérialisation : un `FormulaireTva` construit sérialise en `camelCase`, montants en chaînes, liste `figures`
  dans l'ordre fixe.

## Tâches

- [x] T1 (mère T1) — `kesh-core` : `kesh-vat` ajoutée aux dépendances de `crates/kesh-core/Cargo.toml` (sans
  modification de `kesh-vat` ; feature `test-support = []` déclarée ; `Cargo.lock` régénéré) ; module `vat_form.rs` : périodes (AC-1), motifs (AC-2), calcul
  (AC-3 à AC-13), arrondi par `kesh-vat` (AC-10), types et résultat (AC-14), `est_provisoire` ;
  `est_cote_impot_prealable` rendue `pub` ; `inscription_a_la_date` extraite de `statut_a_la_date` (AC-13) ;
  `plage_dans` généralisée (AC-1) ; `motif_d_indisponibilite`, `effet_sur_les_totaux`, constantes `CHIFFRE_*`,
  `CHIFFRES_DU_FORMULAIRE`, `CodeAvertissementFormulaire::ALL` (AC-2, AC-8, AC-9, AC-10, AC-14) ; tests purs et de
  propriété dans `vat_form_tests.rs`, générateur déterministe dans `vat_form_generateur.rs` sous la feature
  `test-support` (AC-6, C-1a-9) ; garde des numéros 3xx en test (AC-5).
- [x] T2 (mère T6, partie 1a) — Gates au dernier commit de code : `cargo fmt`, clippy du workspace, nextest complète
  (une crate de base change : tout le workspace en dépend), gate frontend (inchangé, pour la forme), pas d'E2E
  Playwright (aucun écran) ; garde `grep -nE "\b3[0-9]{2}\b"` sur `vat_form.rs` (test mécanique, AC-5) et sa sortie au Dev
  Agent Record ; aucun compteur à recompter (aucune migration, aucune clé i18n).

## Dev Notes

### L'existant, lu au code (tête `9af776002`, inchangée dans `crates/` à la tête de découpage)

- **Codes** : `VatCodeKind` (`kesh-core/src/accounting/vat_codes.rs:31`), `form_boxes()` (`:80` : `sale` 205, 220,
  221, 225, 230, 235, 280 ; `purchase` 400, 405 ; `acquisition` aucun ; `outside` 900, 910 ; `correction` 410, 415,
  420), jeu suisse `JEU_SUISSE` (`:436`) — `DIMCP*` portent 235 **et** une catégorie, `OPTION` 205 et une catégorie ;
  `IPM`, `COR` portent une catégorie (`:578`, `:642`). `CodeLu` (`vat_lines.rs:119` : `kind`, `jurisdiction`,
  `rate_category`, `methods`, `active`, `deductible_pct`).
- **Chiffres datés** : `vat_chiffres.rs` (`chiffre_du_code` `:147`, `version_a_la_date` `:133`,
  `chiffre_de_vente` `:84`, versions 2018 et 2024).
- **Réglages** : `ReglageAnnee` (`kesh-core/src/accounting/vat_settings.rs:326`, `periodicity`, `method`,
  `consideration`, `round_payable_to_5ct`), `VatPeriodicity` (`:46`), `couverture` (`:411`), `Inscription` (`:313`),
  `MotifNonAssujetti` (`:509`, `as_str` `:518`), `statut_a_la_date` (`:541`, prédicat de couverture `:548`).
- **Lignes codées** : `VatLineRole` (`kesh-core/src/accounting/vat_lines.rs:46`), contrôles (`controler_lignes` `:666`
  ; une ligne `tax` d'un code `CH` ne va que sur `VatPayable`/`VatRecoverable`, rang 6 `:499`), base déclarée comparée
  à la seule ligne `base` du groupe (`:612`), `est_cote_impot_prealable` (`:437`, privée aujourd'hui), scission (part
  non déductible : ligne ordinaire sans code, 81-4b C-4-18). Les contre-passations recopient les attributs sans
  contrôle (C-4-10) : elles comptent, au signe près, dans leur période — c'est ce qui ferme #391 au grand livre.
- **`kesh-vat`** (83-5a) : `TurnoverComputation::taxable_turnover_cents` (`model.rs`), TVA-0005 (`checks.rs:363`),
  `round` / `Rounding` (`tax.rs:78-118`, `UNITS_PER_CENT = 10¹⁰` : un `Decimal` d'échelle ≤ 4 se convertit en unités
  par `mantisse × 10^(12 − échelle)`), `merge_acquisitions` (`tax.rs:264`), `EffectiveMethod.acquisition_tax`.
  `kesh-vat` n'est pas modifiée ; elle n'a aucune dépendance (pas de cycle).

### Choix propres à cette fille (registre `epic-83-choix-autonomes.md`, numéros inchangés)

C-1-2 (bornes assujetties), C-1-4 (règle du 235 et des chiffres non imposables, tenue par l'invariant de TVA-0005),
C-1-5 (200 sans les codes hors champ), C-1-6 (base déclarée signée ; annotée, remplacée sur « avec ou sans ligne de
base » par C-1-20), C-1-7 (acquisitions, non agrégées), C-1-8 (lignes non résolues averties, non comptées), C-1-10
(arrondi par `kesh-vat`), C-1-15 (sens des corrections), C-1-18 (jours inscrits), C-1-19 (inventaire des
non-résolus, `blocking`), C-1-20 (base déclarée seulement sans ligne `base`), C-1-22 (taux lu pour les seules
contributions 3xx et 38x), C-1-24 (`inscription_a_la_date` partagée ; chaînes de `MotifNonAssujetti`). Le découpage :
C-0-6.

**Choix nés de la validation P3** (à reporter au registre par l'orchestrateur ; réversibles tant que 83-1a n'est pas
développée ; effet : forme du calcul pur, aucun effet sur le comportement visible) :

- **C-1a-1** — Les contrôles de méthode, de mode et de couverture sont une fonction pure de `kesh-core`
  (`motif_d_indisponibilite`), appelée par 83-1b ; `calculer_formulaire` garde sa signature infaillible et en suppose
  la précondition. Alternative écartée : `Result<FormulaireTva, MotifFormulaireIndisponible>`, qui change la signature
  citée par 83-1b, 83-2, 83-3a, 83-4a.
- **C-1a-2** — Une ligne dont le code est absent de `codes` rend `VAT_FORM_BOX_UNRESOLVED` bloquant et reste listée.
- **C-1a-3** — Un code `sale` de chiffre 205 ou 235 dont le 3xx dérivé ne se résout pas n'est compté nulle part.
- **C-1a-4** — Propriétés par générateur déterministe maison, graine fixe, au moins 2000 jeux ; aucune dépendance de
  test.
- **C-1a-5** — `plage_dans` se généralise de l'année à une période ; une seule définition du découpage.
- **C-1a-6** — Une seule écriture des listes et des effets : `CHIFFRES_DU_FORMULAIRE`, constantes `CHIFFRE_*`,
  `CodeAvertissementFormulaire::ALL` (et son `est_bloquant`), `effet_sur_les_totaux`, que 83-2a, 83-3a, 83-4a et
  83-5b importent.
- **C-1a-7** — `lineId` facultatif dans l'avertissement ; un `Overflow` de l'arrondi rend le solde exact et
  `VAT_FORM_BOX_UNRESOLVED` bloquant (le XML est refusé).
- **C-1a-8** — Les tests de `vat_form.rs` vivent dans `vat_form_tests.rs` ; la garde des numéros 3xx est un test.

**Choix nés de la validation P4** (commune à 83-1a et 83-1b) :

- **C-1a-9** — Le générateur des propriétés vit dans `vat_form_generateur.rs`, public sous `#[cfg(any(test, feature =
  "test-support"))]` (feature sans dépendance, patron `kesh-qrbill`), extensible par ses briques : 83-3a (même
  crate) et 83-5b (`kesh-api`) le réemploient. Alternative écartée : module de test privé (`vat_form_tests.rs`), que
  ni `vat_concordance.rs` ni une autre crate ne voient — chacune l'aurait recopié. Réversible (déplacement de code de
  test). ⚠️ La fiche 83-3a (AC-13, dépendances) place encore le générateur dans `vat_form_tests.rs` en `pub(crate)` :
  c'est ce module-ci qui fait foi (même crate : visible par `cfg(test)`), texte de 83-3a à aligner (validation P6).
- **C-1a-10** — Les champs nommés `box` en JSON s'écrivent `chiffre` en Rust avec `#[serde(rename = "box")]` (`box`
  est un mot réservé de Rust) ; le code d'un avertissement est typé `CodeAvertissementFormulaire` et se sérialise
  par `as_str()`, qui rend la constante du code (une seule graphie). Sans effet sur le JSON.
- **C-1a-11** — `CodeDuFormulaire` porte le libellé du code (`label`), que le calcul ne lit pas : 83-5b compose le
  texte du 280 depuis l'entrée rendue par `formulaire_tva_et_entree`, sans lecture de plus. Alternative : 83-5b relit
  les codes par `vatCodeId` (une seconde lecture). Réversible.

**Choix né de la validation P5** (ciblée sur la P4) :

- **C-1a-12** — Le chiffre fixe `i16` d'un code se convertit par `VatCode::form_box_u16` (`vat_code.rs:72`, déjà
  employée par `routes/vat_codes.rs:419`, `:645`, `:742`), non par une seconde conversion `u16::try_from` : la
  colonne est bornée de 100 à 999 par `chk_vat_codes_form_box`. Alternative écartée : conversion neuve de 83-1b
  (deux écritures de la même conversion, et un test « chiffre négatif » inatteignable par insertion). Sans effet sur
  le comportement.

### Pièges

- **Le 235 et TVA-0005.** Mettre au 235 le débit d'un code **non imposable** (exportation) ferait 299 ≠ Σ 3xx : le
  test de propriété de l'AC-6 le rougit. La règle de la conception (« bases au débit des codes de vente ») ne vaut
  que pour les codes imposables (C-1-4).
- **Double base d'une acquisition** : la base déclarée ne se compte que sur la ligne du côté de la TVA due (AC-7), et
  seulement si le groupe ne porte pas de ligne `base` (AC-4, C-1-20).
- **Un taux absent n'efface pas l'impôt préalable** : seules les contributions par taux (3xx, 38x) lisent un taux
  (AC-5).
- **Codes par nom** : aucun `"TVA"`, `"IPM"`, `"DIMCP"` dans le code de production ; les tests créent leurs codes
  par genre, chiffre, catégorie, juridiction (consignes de l'epic). Vaut aussi pour 83-1b.
- **Le 500 du formulaire et celui du XML** : le formulaire somme les lignes de TVA passées ; `kesh-vat` recalcule
  base × taux. L'écart d'arrondi est l'affaire de 83-5b (Q-1-6) ; 83-1a ne recalcule pas l'impôt.
- **Aucune horloge ici** : `aujourd_hui` est une entrée ; `kesh-core` ne lit pas la date du jour.

### Splitting préventif

Une crate (`kesh-core`) et une dépendance ajoutée : sous le seuil. Fille née du découpage de 83-1 (C-0-6).

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_form_tests.rs`, déclaré `#[cfg(test)] mod` de `vat_form.rs` ; générateur dans `vat_form_generateur.rs`, C-1a-9) | périodes ×4 et bissextile ; bornes assujetties ×4 + trou intérieur ; `motif_d_indisponibilite` (trois motifs, ordre, effective/convenues → `None`) ; `effet_sur_les_totaux` par chiffre ; `CodeAvertissementFormulaire::ALL` (deux sens, `est_bloquant`) ; `CHIFFRES_DU_FORMULAIRE` = ordre de `figures` ; garde des numéros 3xx ; code absent de `codes` ; 235/205 à catégorie hors table ou date avant 2018 ; débordement de l'arrondi ; générateur couvrant chaque cas de l'AC-9 ; motifs ↔ chaînes (deux sens, égalité avec `MotifNonAssujetti`) ; provisoire (veille, jour, lendemain) ; contributions par genre et côté ; 235 (imposable, non imposable, code 235) ; 205 ; base déclarée signée ; groupe 1 base / 2 tax ; groupe 2 bases / 1 tax ; ligne `tax` sans base à base déclarée ; acquisition deux côtés ; acquisitions `normal` et `reduced` → deux lignes 38x ; différés ignorés ; `DE` ignoré + avertissement ; versions 2023/2024 ; deux taux `normal` dans la période → deux lignes 303 ; taux absent ; chiffre non résolu ; 500/510 et arrondis ; jours inscrits (avant l'inscription, trou entre deux inscriptions) ; `sale` 220 avec ligne de TVA ; base déclarée dans un groupe qui a une ligne `base` ; ligne d'achat de catégorie sans taux comptée ; `inscription_a_la_date` partagée ; sérialisation du résultat ; **propriétés** : 299 = Σ 3xx, Σ contributions = chiffre, et chaque ligne dans une seule des trois issues de l'AC-9 |

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| 81-1a | `VatCodeKind`, `form_boxes()`, jeu suisse | done, fusionnée |
| 81-1c | `Juridiction`, table datée `vat_chiffres.rs`, rôles `ForeignVat*`, codes lisibles (235, 205 à catégorie) | done, fusionnée |
| 81-3 | `ReglageAnnee`, `VatPeriodicity`, `Inscription`, `couverture`, `statut_a_la_date`, `MotifNonAssujetti` | done, fusionnée |
| 81-4a, 81-4b | `VatLineRole`, `CodeLu`, contrôles, scission, `est_cote_impot_prealable` | done, fusionnée |
| 83-5a | `kesh_vat::tax::{round, Rounding, merge_acquisitions}`, TVA-0005 | done |
| **83-1b** | consomme le contrat ci-dessous ; dépend de cette fille | drafted |

### Le contrat livré à 83-1b (types et fonctions publics de `kesh-core`)

Ce que 83-1b lit et construit, sans rien recalculer ; un écart à ce contrat pendant le développement de 83-1a se
déclare au Dev Agent Record et se reporte dans la fiche 83-1b avant son développement.

| Élément | Forme | Usage par 83-1b |
|---|---|---|
| `PeriodeCalendaire` | `{ numero, du: NaiveDate, au: NaiveDate }` (`numero` entier 1-based) | liste des périodes, bornes de la lecture |
| `periodes_de_l_annee(year, VatPeriodicity) -> Vec<PeriodeCalendaire>` | AC-1 | route de liste |
| `periode(year, VatPeriodicity, numero) -> Option<PeriodeCalendaire>` | AC-1 | `404 VAT_PERIOD_NOT_FOUND` sur `None` |
| `bornes_assujetties(&PeriodeCalendaire, &[Inscription]) -> Option<(NaiveDate, NaiveDate)>` | AC-1 | `from`/`till` de la liste ; `None` → `not_registered` |
| `inscription_a_la_date` | AC-13 (dans `vat_settings.rs`) | — (interne au calcul ; publique) |
| `motif_d_indisponibilite(&ReglageAnnee, &PeriodeCalendaire, &[Inscription]) -> Option<MotifFormulaireIndisponible>` | AC-2 (méthode, mode, couverture, dans cet ordre) | contrôle de la route du formulaire **et** de chaque période de la liste ; `year_not_set` reste à 83-1b |
| `est_provisoire(fin, aujourd_hui) -> bool` (nom final au Dev Agent Record) | AC-14 | `provisional` de la liste |
| `MotifFormulaireIndisponible` (`ALL`, `as_str`, réciproque, `From<MotifNonAssujetti>`) | AC-2 | `reason` du `409 VAT_FORM_UNAVAILABLE` |
| `LigneCodeeLue` | une ligne codée lue : `line_id`, `entry_id`, `entry_number`, `entry_date`, `journal`, `description`, `line_order`, `account_id`, `account_number`, `account_name`, `account_role: Option<AccountRole>`, `vat_code_id`, `vat_role: VatLineRole`, `vat_group`, `debit`, `credit`, `vat_base_amount: Option<Decimal>` (CHF) — sans `amount_currency` | construite par `lignes_codees_suisses` |
| `CodeDuFormulaire` | `CodeLu` (dont `deductible_pct`, lu par 83-4a) + `id: i64`, code court, `label` (C-1a-11), `form_box: Option<u16>` (ou `form_box` dans `CodeLu`, choix déclaré) | construit par le dépôt depuis `VatCode`, une seule construction |
| `TauxParDate` | `HashMap<(String, NaiveDate), Option<Decimal>>` — (catégorie, date d'écriture) → taux, `None` si aucun | rempli par `taux_des_lignes` pour **toute** ligne dont le code porte une catégorie, tous genres (sur-ensemble : le calcul n'en lit que les contributions 3xx et 38x, AC-5 ; 83-3a et 83-4a en lisent aussi les codes d'achat) |
| `EntreeFormulaire` | `{ reglage: ReglageAnnee, periode: PeriodeCalendaire, inscriptions: Vec<Inscription>, lignes: Vec<LigneCodeeLue>, codes, taux: TauxParDate, aujourd_hui: NaiveDate }` (`codes: HashMap<i64, CodeDuFormulaire>` indexés par `vat_code_id`) | assemblée par le service `formulaire_tva_et_entree` de 83-1b, qui la rend avec le formulaire (83-3a la lit) ; `formulaire_tva` en est l'enveloppe |
| `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva` | AC-3 à AC-14 ; suppose `motif_d_indisponibilite == None` | seul calcul ; le service le rend tel quel |
| `Contribution`, `effet_sur_les_totaux(&Contribution) -> (Decimal, Decimal)` | AC-10 | 83-3a (concordance) la réemploie ; aucune seconde écriture |
| `CHIFFRES_DU_FORMULAIRE`, constantes `CHIFFRE_*` (400, 405, 410, 415, 420, `CHIFFRE_PREALABLE_DES_ACQUISITIONS`) | AC-8, AC-14 | 83-2a (parité de libellés), 83-3a, 83-4a, 83-5b : aucun numéro récrit |
| `AvertissementFormulaire` (`lineId?`, `box?`, `expected?`, `found?`), `CodeAvertissementFormulaire::ALL`, `est_bloquant()` | AC-9, AC-14 | assertions e2e ; 83-2a (parité de messages) ; 83-4a ajoute ses codes à la liste |
| `FormulaireTva` (`Serialize`, `camelCase` ; `period { year, number, periodicity, calendarFrom, calendarTill, from, till, provisional }`, mêmes noms que la liste des périodes) | AC-14 | corps de `GET …/form` |
| `vat_form_generateur` (`#[cfg(any(test, feature = "test-support"))]`, tirage d'une `EntreeFormulaire` par graine, briques publiques) | AC-6, C-1a-9 | — (83-3a, 83-4a dans `kesh-core` ; 83-5b par la feature) |
| constantes des codes d'avertissement (`VAT_FORM_*`, `VAT_RATE_MISSING_AT_DATE`, `VAT_TAX_ON_UNTAXED_CODE`) | AC-9 | assertions e2e |

## Notes de version

Aucune : cette fille ne change rien de visible ; les notes de version de la story sont portées par 83-1b.

## Questions produit (registre, numéros inchangés)

Suivies ici : **Q-1-1** (codes étrangers au 200 : filtre `CH` partout, AC-3), **Q-1-3** (diminution d'une vente non
imposable : nette au 220, AC-6), **Q-1-4** (impôt préalable des acquisitions : constante 400, AC-7), **Q-1-6** (500 du
XML contre 500 du formulaire : 83-5b), **Q-1-7** (contre-passation dans la même période : 200 et 235 sans netting,
AC-6), **Q-1-8** (diminution d'après 2024 sur une vente de 2023 : chiffre et taux à la date de l'écriture, AC-5).
Q-1-2 et Q-1-5 sont suivies par 83-1b.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (modèle A), skill `bmad-dev-story`, mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-83/e831a/` : `rouge.log` (phase rouge), `vert1.log` à `vert3.log`
(nextest de `kesh-core`), `clippy.log`, `clippy2.log`, `clippy-feature.log`, `final.log` (nextest complète).

**Étape 0.** Le Change Log de la fiche ne renvoie aucun point « au T0 » ni « à l'étape 0 » : `grep -nE "T0|étape 0"`
sur la fiche rend zéro ligne (lu avant le développement). Rien à recontrôler.

**Gates réellement exécutés** (périmètres et chiffres relevés aux journaux) :

| Gate | Commit | Résultat |
|---|---|---|
| Phase rouge : `cargo nextest run -p kesh-core -E 'test(vat_form) \| test(vat_settings) \| test(vat_lines)'` | non commité (ébauches `todo!`) | 158 exécutés, **122 passés, 36 échecs** (les fonctions en ébauche) |
| `cargo nextest run -p kesh-core` | `9adfd620a` (avant commit, arbre identique) | 636 / 636 (après correction de deux attendus faux du 289 dans les tests) |
| `cargo nextest run -p kesh-core` | `a0d1c2472` (Q-1-8, Q-1-3) | **640 / 640** |
| `cargo fmt --all -- --check` | `a19fd1898` | vert |
| `cargo clippy --workspace --all-targets -- -D warnings` | `a0d1c2472` | rouge : 2 remarques dans `vat_form_tests.rs` (durée de vie superflue, assertion sur constante) |
| `cargo clippy --workspace --all-targets -- -D warnings` | `a19fd1898` | **vert** |
| `cargo clippy -p kesh-core --features test-support -- -D warnings` | `a19fd1898` | **vert** (le générateur compile hors `cfg(test)`) |
| nextest complète, place 1 (`place.sh 1 nextest.sh 1a final`, profil ci) | `a19fd1898` | 7834 exécutés, **7833 passés, 1 échec**, 23 ignorés : `kesh-api::configuration_transmise la_feature_de_test_n_entre_pas_en_production` (deux essais) — la garde des features de test ne connaissait pas `test-support` de `kesh-core` ; corrigé en `4f5a608fb` |
| `cargo clippy --workspace --all-targets -- -D warnings` | `4f5a608fb` | **vert** |
| nextest complète, place 1 (`place.sh 1 nextest.sh 1a final2`, profil ci) | `4f5a608fb` (dernier commit de code) | **7834 exécutés, 7834 passés**, 23 ignorés (journal `final2.log`, serveur dev2) |

**Sans objet** (prompt de l'orchestrateur et fiche) : aucun fichier du frontend n'a changé (seuls `crates/kesh-core/`,
`Cargo.lock`, `_bmad-output/` et deux fichiers de test de `kesh-api` : `Cargo.toml`, dev-dépendance, et
`tests/configuration_transmise.rs`, garde) — **gate frontend non lancé, E2E non lancé** (aucun écran, aucune route, aucune clé
i18n, `sitesTotal` inchangé) ; aucune migration, aucun compteur ; ni manuel, ni `docs/api-external.md`, ni registre
de routes ou d'audit, ni garde de `textes_coherents.rs` (aucun texte visible) ; aucune capture (aucun contrôle
visible).

**Garde des numéros 3xx (AC-5)** : `grep -nE "\b3[0-9]{2}\b" crates/kesh-core/src/accounting/vat_form.rs` rend deux
lignes, **toutes deux des commentaires** (`:280` « 31 à 366 jours », `:707` « chiffre 399 ») ; hors commentaires :
aucune. Le test `aucun_chiffre_trois_cents_ecrit_dans_le_calcul` le vérifie mécaniquement.

### Completion Notes List

**Ce qui est livré** (`kesh-core` seulement) :

- `accounting/vat_form.rs` (neuf) — périodes (`periodes_de_l_annee`, `periode`, `bornes_assujetties` jour par jour
  par `inscription_a_la_date`), `est_provisoire(fin, aujourd_hui)` (nom final), `MotifFormulaireIndisponible`
  (`ALL`, `as_str`, `FromStr`, `From<MotifNonAssujetti>` — les deux chaînes communes sont lues de
  `MotifNonAssujetti::as_str`), `motif_d_indisponibilite` (méthode, mode, couverture, dans cet ordre), types
  d'entrée (`LigneCodeeLue`, `CodeDuFormulaire`, `TauxParDate`, `TauxHistorique`, `EntreeFormulaire`), résultat
  (`FormulaireTva` et ses parties, `Contribution`, `AvertissementFormulaire`, `CodeAvertissementFormulaire::ALL`
  et `est_bloquant`), `SANS_CONTRIBUTION_ADMISE`, constantes `CHIFFRE_*` et `CHIFFRES_DU_FORMULAIRE`,
  `effet_sur_les_totaux`, conversion vers `kesh-vat` (`decimal_en_exact`, `centimes_en_decimal`, C-1a-13),
  `arrondir_solde`, `calculer_formulaire`.
- `accounting/vat_form_generateur.rs` (neuf, `cfg(any(test, feature = "test-support"))`) — LCG à graine,
  `catalogue_de_codes` (par genre, chiffre, catégorie, juridiction), `historique_suisse`, `taux_suisse`,
  `taux_des_lignes`, `ligne_de_fixture`, `tirer_groupe`, `groupe_de_diminution_ancienne`, `tirer_inscriptions`,
  `tirer_entree`, `JEUX_DES_PROPRIETES = 2500`.
- `accounting/vat_form_tests.rs` (neuf) — 46 tests : un ou plusieurs par AC, garde 3xx, trois propriétés (299 = Σ
  3xx, Σ contributions = chiffre par chiffre et par (chiffre, taux, partie), une seule issue de l'AC-9 par ligne ;
  plus totaux = Σ `effet_sur_les_totaux`, impôt sans taux dans les cinq chiffres) sur 2500 jeux, contrôle de
  couverture du générateur (15 cas du tableau de l'AC-9 et 15 cas transverses), déterminisme.
- `vat_settings.rs` — `inscription_a_la_date` extraite (pub, `statut_a_la_date` l'appelle) ; `plage_dans(i, du,
  au)` généralisée et publique, `couverture` et `annees_touchees` l'appellent aux bornes de l'année (C-1a-5).
- `vat_lines.rs` — `est_cote_impot_prealable` publique ; `tolerance_base_par_taux(n)` extraite (un centime par
  ligne de base), seule écriture de la tolérance, appelée par l'avertissement base × taux et par le formulaire.
- `vat_chiffres.rs` — `VENTES_ANCIENNES_PORTEES` (« à confirmer » : la version 2024 porte 302, 312, 342) et
  `VersionDesChiffres::porte_la_vente_ancienne`, testés.
- `Cargo.toml` de `kesh-core` — dépendance `kesh-vat` (sans modification de la crate), feature `test-support = []` ;
  `Cargo.lock` régénéré (une ligne).

**Décisions reçues en cours de développement** (transmises par l'orchestrateur, au registre) :

- **Q-1-8 tranchée → C-1a-14** : la diminution d'une vente d'une période ancienne compte au chiffre et au taux
  anciens tant que le formulaire en vigueur les porte. Décision par groupe (`ventes_anciennes_des_groupes`), sur
  ses sommes, sans jointure ligne à ligne ; tests `diminution_d_une_vente_ancienne_au_chiffre_et_au_taux_anciens`
  (code imposable, code 235, groupe à base déclarée → 302 à 7,7 %), `diminution_au_chiffre_de_la_date_sinon` (TVA
  au taux de la date, sans TVA, hors tolérance, au crédit, sans historique → 303 ; dans la tolérance → 302) ; le
  générateur tire de tels groupes et la propriété TVA-0005 les couvre.
- **Q-1-3 tranchée → C-1a-15** : la remise sur une exportation hérite de son code, réduit le 200 et le 220, jamais
  le 235 ; c'était déjà la règle C-1-4 du calcul, test nommé
  `remise_sur_une_exportation_reduit_200_et_220_jamais_235`.
- **C-1a-13** (note de l'orchestrateur) : conversion publique et nommée vers `kesh-vat` ; la phrase de l'AC-14 sur
  « l'arrondi des bases par 83-5b » est annotée (83-5b refuse, `KESH_AMOUNT_NOT_IN_CENTS`).

**Choix du développement** (registre, C-1a-16 à C-1a-20) : `CodeDuFormulaire` enveloppe `CodeLu` (champ `lu`) ;
lignes par taux regroupées par (chiffre, taux, catégorie) ; ligne hors de la période calendaire ignorée sans
avertissement ; 500/510 exacts, arrondi au seul `payableRounded` (question Q-1a-1) ; cas sans règle écrite
(acquisition sans catégorie → taux manquant, acquisition à chiffre fixe et achat ou correction à chiffre étranger à
son genre → chiffre non résolu).

**Écarts à la fiche et au contrat livré à 83-1b** (à reporter dans la fiche 83-1b avant son développement) :

1. `EntreeFormulaire` porte un champ de plus, **`historique_des_taux: Vec<TauxHistorique>`** (catégorie, `du`, `au`
   inclus ou `None`, taux) : tous les taux `CH`, que la lecture remplit depuis `vat_rates` (Q-1-8, C-1a-14).
2. `CodeDuFormulaire = { id, code, label, form_box: Option<u16>, lu: CodeLu }` (C-1a-16).
3. `PeriodeCalendaire.numero: u32` ; `est_provisoire` est le nom final.
4. Noms Rust du résultat : `PeriodeDuFormulaire`, `MontantDuChiffre`, `LigneParTaux` (avec `category`),
   `TotauxDuFormulaire`, `LigneDuFormulaire` ; constantes `CHIFFRE_CONTRE_PRESTATIONS` (200), `CHIFFRE_OPTION`
   (205), `CHIFFRE_EXONEREES` (220), `CHIFFRE_A_L_ETRANGER` (221), `CHIFFRE_PROCEDURE_DE_DECLARATION` (225),
   `CHIFFRE_EXCLUES` (230), `CHIFFRE_DIMINUTIONS` (235), `CHIFFRE_DIVERS` (280), `CHIFFRE_DEDUCTIONS` (289),
   `CHIFFRE_CHIFFRE_D_AFFAIRES_IMPOSABLE` (299), `CHIFFRE_IMPOT_DU` (500), `CHIFFRE_AVOIR` (510),
   `CHIFFRE_SUBVENTIONS` (900), `CHIFFRE_AUTRES_FONDS` (910), et ceux de l'AC-8 sous les noms de la fiche.
5. **Hors de `kesh-core`** (non prévu par la fiche, exigé par une garde du dépôt) : la feature `test-support` de
   `kesh-core` est inscrite au registre `FEATURES_DE_TEST` de `kesh-api/tests/configuration_transmise.rs`, dont le
   contrôle par ligne supposait un nom unique (il se juge désormais contre l'ensemble des définitions ; sondes
   ajoutées) ; et `kesh-api` l'active en **dev-dépendance** (patron `kesh-qrbill`) — la sonde positive du graphe
   l'exige, et 83-5b en aura besoin : 83-5b n'a plus à l'ajouter.
6. Le sens des corrections est porté par `SENS_PREALABLE` et `SENS_CORRECTION_REDUCTRICE` (constantes « à
   confirmer »), et la table chiffre → (sens, signe au total) par une seule fonction privée, `prealable`.

**Test d'abord** : les tests des AC-1 à AC-14 ont été écrits avant le code et constatés rouges (36 échecs sur les
ébauches) ; les tests de Q-1-8 et de Q-1-3, arrivés après le vert, ont été écrits **avec** leur code, sans phase
rouge séparée (celui de Q-1-3 passait d'emblée : la règle existait).

### File List

- `crates/kesh-core/Cargo.toml` (modifié)
- `Cargo.lock` (modifié)
- `crates/kesh-core/src/accounting/mod.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_form.rs` (neuf)
- `crates/kesh-core/src/accounting/vat_form_generateur.rs` (neuf)
- `crates/kesh-core/src/accounting/vat_form_tests.rs` (neuf)
- `crates/kesh-core/src/accounting/vat_settings.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_lines.rs` (modifié)
- `crates/kesh-core/src/accounting/vat_chiffres.rs` (modifié)
- `crates/kesh-api/Cargo.toml` (modifié : `kesh-core` en dev-dépendance avec `test-support`)
- `crates/kesh-api/tests/configuration_transmise.rs` (modifié : registre `FEATURES_DE_TEST`, contrôle par ligne
  contre l'ensemble des définitions, sondes)
- `_bmad-output/implementation-artifacts/83-1a-formulaire-effectif-calcul-pur.md` (cette fiche)
- `_bmad-output/implementation-artifacts/epic-83-choix-autonomes.md` (C-1a-13 à C-1a-20, Q-1-3 et Q-1-8 tranchées,
  Q-1a-1)

## Change Log

- 2026-12-06 — Fiche née du **découpage** de 83-1 (validée en P1 et P2 ; signal de la P2 : un MEDIUM recyclé de la P1
  et la taille, dix-huit AC) ; décision de l'orchestrateur, registre C-0-6. Coupure par crate, sans cycle : cette
  fille porte `kesh-core` : l'AC-1 de la mère, les AC-5 à AC-13 bis dans leur partie pure (leur lecture et leurs
  tests e2e vont à 83-1b), et la partie pure des AC-2, AC-3 et AC-14 ; 83-1b porte la lecture, les routes, la trace
  et la documentation. Statut `drafted` ; validation à lancer.
- 2026-12-06 — **Validation P3** (passe complète, modèle A ; première passe sur la fille) : **0 CRITICAL, 0 HIGH,
  6 MEDIUM, 5 LOW** avant remédiation, tous issus de la conception d'origine de la mère (aucun recyclage d'une
  remédiation). MEDIUM : (1) le contrat attendu par 83-2 absent (forme `[{ box, amount }]` de `figures`, constante
  `CHIFFRES_DU_FORMULAIRE`, liste fermée des six codes d'avertissement — 83-2 n'en comptait que cinq) ; (2) la
  fonction `effet_sur_les_totaux` et les constantes nommées 400, 405, 410, 415, 420 attendues par 83-3a, 83-4a et
  83-5b, à écrire une fois ; (3) méthode, mode et couverture non bornés au niveau pur (un réglage TDFN ou en mode
  reçu se serait calculé en effective) : `motif_d_indisponibilite` ; (4) une ligne au code absent de l'entrée
  échappait à la propriété « une seule des trois issues » ; (5) un code 205 ou 235 à catégorie ou date sans 3xx
  dérivé aurait rompu TVA-0005 ; (6) propriétés « tirées au hasard » sans générateur reproductible (ni `proptest`
  ni `quickcheck` au dépôt). LOW remédiés : `plage_dans` généralisée et jours juges par `inscription_a_la_date`,
  conversion `Decimal` ↔ `ExactAmount` et bras `Overflow`, ligne `DE` absente de `lines`, champs facultatifs
  `box`/`expected`/`found` et `lineId` de l'avertissement, garde des numéros 3xx rendue mécanique (tests dans
  `vat_form_tests.rs`). Choix C-1a-1 à C-1a-8 écrits dans la fiche (section *Choix*), à reporter au registre par
  l'orchestrateur. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1a-validate-p3.md`. Statut laissé à `drafted` :
  des MEDIUM ont été rendus, une passe de plus est nécessaire (les remédiations de cette passe touchent le contrat
  public et n'ont pas été relues).
- 2026-12-06 — **Validation P4 (commune à 83-1a et 83-1b)** (passe complète, modèle B ; les deux fiches relues ensemble
  contre leurs P3 faites séparément, le code de la tête et les fiches 83-2/83-2a, 83-3a, 83-4a, 83-5b) : **0 CRITICAL,
  0 HIGH, 4 MEDIUM, 8 LOW** avant remédiation, tous remédiés. MEDIUM : (1) 83-1b restreignait en P3 la lecture des
  taux aux genres `sale` et `acquisition`, alors que 83-3a (base × taux d'un achat, `avertissements_du_groupe`,
  `vat_lines.rs:534`, `:567`) et 83-4a (TVA attendue d'un achat partiellement déductible) lisent le `TauxParDate` de
  l'entrée — recyclage de la P3 de 83-1b ; 83-1b AC-6 (tous genres, test `kesh-db`), D-1b-4, et le contrat de 83-1a ;
  (2) 83-1b AC-2 et AC-3 laissaient « une fonction du service, ou une fonction pure ajoutée par 83-1a si son
  développement l'a fait » alors que 83-1a livre `motif_d_indisponibilite` (C-1a-1) et que 83-1b doit l'appeler ; le
  contrat consommé de 83-1b l'omettait, avec `CodeAvertissementFormulaire::ALL`, `est_bloquant` et
  `CHIFFRES_DU_FORMULAIRE` — recyclage (remédiations simultanées des deux P3, non croisées) ; (3) le générateur des
  propriétés, privé à `vat_form_tests.rs`, n'était visible ni de `vat_concordance.rs` (83-3a) ni de `kesh-api`
  (83-5b), qui le réemploient — recyclage de la P3 de 83-1a (C-1a-4, C-1a-8) ; module `vat_form_generateur.rs` sous
  feature `test-support` sans dépendance, extensible (AC-6, T1, C-1a-9) ; (4) les noms des champs de `period` du
  formulaire n'étaient pas écrits (83-2 et la liste de 83-1b disent `calendarFrom`/`from`, 83-5b `registeredFrom`) —
  conception d'origine ; AC-14 et contrat. LOW : champs `box` (mot réservé de Rust) nommés `chiffre` avec
  `serde(rename)` et code d'avertissement typé (C-1a-10) ; contribution d'impôt sans taux hors des cinq chiffres
  (`(0, 0)`, propriété) ; agrégation du 383 par la génération de `kesh-vat` (`lib.rs:185`), non par 83-5b ; texte du
  280 fait des libellés (choix C-5b-11), `label` porté par `CodeDuFormulaire` (C-1a-11) ; types des paramètres des
  services (`year: i32`, `period: &str`, D-1b-5) ; conversion `form_box` `i16` → `u16` ; ligne citée `:40` restée
  dans les Dev Notes de 83-1b. Valeurs grepées dans les deux fiches après patch. Choix C-1a-1 à C-1a-11 et D-1b-1 à
  D-1b-5 reportés au registre. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p4.md`. Statut laissé à
  `drafted` : des MEDIUM ont été rendus, une passe de plus est nécessaire (remédiations du contrat non relues).
- 2026-12-06 — **Validation P5 (ciblée sur la P4, commune à 83-1a et 83-1b)** (passe ciblée, modèle A ; une seule lentille : les remédiations du commit `6aba1972f`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW** avant remédiation, tous remédiés. Les remédiations M1 à M4 de la P4 et les LOW 1 à 8 sont justes au code et cohérentes entre les deux fiches (taux de tout genre, `motif_d_indisponibilite` appelé par 83-1b, générateur sous `test-support`, noms des champs de `period`, `chiffre`/`serde(rename = "box")`, effet `(0, 0)`, 383 agrégé par `kesh-vat`, `label`, types des paramètres), valeurs grepées dans les deux fiches : seules restent les entrées historiques des Change Logs. MEDIUM : (1) la remédiation du LOW 6 de la P4 (conversion `form_box` `i16` → `u16`) écrivait une conversion neuve (`u16::try_from`, valeur négative en `DbError::Invariant`) alors que `VatCode::form_box_u16` existe (`vat_code.rs:72`, employée par `routes/vat_codes.rs:419`, `:645`, `:742`) et qu'elle avale une valeur hors `u16` en `None` (le code retomberait au chiffre dérivé, sans le dire) ; et le test « `form_box` négatif » était inatteignable par insertion (`chk_vat_codes_form_box`, 100 à 999) — recyclage de la P4 ; 83-1b AC-6, contrat consommé, tests ; 83-1a AC-14 ; C-1a-12. LOW : feature `test-support` absente de la tâche T1 (pas de section `[features]` à `kesh-core/Cargo.toml` ; l'auto-dépendance de développement du patron `kesh-qrbill` y est sans objet, `cfg(test)` suffit) ; fonction de lecture des codes sans nom (`codes_des_lignes`) ; signature de `inscription_a_la_date` (rend l'inscription, dont `statut_a_la_date` a besoin) ; règle des codes `outside` détachée de son paragraphe par la P4 (remise avant l'invariant) ; commande de recompte `grep -c 'num:'` de `services_motif.rs` qui rend 21 pour 19 lignes (remplacée) ; écriture mixte `CH`/`DE` à poser en deux groupes (rang 9, un groupe ne porte qu'un code). Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p5.md`. Statut laissé à `drafted` : un MEDIUM a été rendu (une passe de plus est nécessaire ; sa remédiation ne touche que des textes de fiche).
- 2026-12-06 — **Validation P6 (ciblée sur la P5, commune à 83-1a et 83-1b)** (passe ciblée, modèle B ; une seule lentille : les remédiations du commit `8b9957951`, relues au code de la tête) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW** avant remédiation, tous remédiés. Remédiations de la P5 justes au code : `VatCode::form_box_u16` (`vat_code.rs:72`, `self.form_box.and_then(|b| u16::try_from(b).ok())`), `chk_vat_codes_form_box` (`20261203000001_vat_codes.sql:69`), `code_lu(c: &VatCode)` (`repositories/vat_lines.rs:44`, la conversion s'y applique) ; `kesh-core/Cargo.toml` sans `[features]`, patron `kesh-qrbill/Cargo.toml:27`, `kesh-api/Cargo.toml:157`, `resolver = "3"` ; générateur sous `cfg(any(test, feature = "test-support"))` réemployable par 83-3a (même crate) et 83-5b (dev-dépendance à feature) ; `statut_a_la_date` (`vat_settings.rs:541-548`) clone l'inscription trouvée, d'où `-> Option<&Inscription>` ; `grep -cE '^        num: [0-9]+,'` rend 19, `grep -c 'num:'` 21 (`:364`, `:1755`), assertion `:795`, commentaire `:4` ; rang 9 `vat_lines.rs:698`. LOW : (1) la construction qui lève `DbError::Invariant` n'avait pas de nom, si bien que le test « en mémoire » n'avait rien d'appelable sans base : `code_du_formulaire(&VatCode)` pure et publique (ou `code_lu`), 83-1b AC-6 et tableau des tests ; (2) écriture mixte en deux groupes : la ligne `DE` seule de son groupe tombe au rang 10 (`vat_lines.rs:700-706`) sans base déclarée — écrit en 83-1b AC-4, et le rang 10 ajouté au repli ; (3) 83-3a (AC-13, dépendances) place encore le générateur dans `vat_form_tests.rs` en `pub(crate)`, contre C-1a-9 (réemploi possible, texte de 83-3a à aligner à sa prochaine passe ; note ajoutée à C-1a-9). Valeurs grepées dans les deux fiches (`try_from`, `négatif`, `grep -c 'num:'`, `Cargo.toml:32`) : seules restent C-1a-12 (alternative écartée) et les entrées historiques. Rapport : `kesh-gate-logs/epic-tva/epic-83/83-1ab-validate-p6.md`. Aucun finding au-dessus de LOW : validation terminée, statut `ready-for-dev`.
- 2026-12-06 — **Développement** (`bmad-dev-story`, agent de développement, modèle A). Tests des AC-1 à AC-14 écrits
  d'abord et constatés rouges (36 échecs sur les ébauches), puis le calcul pur de `kesh-core` (`vat_form.rs`, générateur
  `vat_form_generateur.rs` sous `test-support`, 46 tests dans `vat_form_tests.rs`, un test de `vat_chiffres.rs`).
  Intégrés en cours de route, sur transmission de l'orchestrateur : la conversion publique vers `kesh-vat` et
  l'annotation de l'AC-14 (C-1a-13) ; les décisions Q-1-8 (diminution d'une vente ancienne au chiffre et au taux
  anciens, C-1a-14 ; écart au contrat : `historique_des_taux` en entrée) et Q-1-3 (C-1a-15). Choix C-1a-16 à C-1a-20
  et question Q-1a-1 au registre. Hors de `kesh-core`, exigé par une garde : la feature de test de `kesh-core` au
  registre `FEATURES_DE_TEST` et en dev-dépendance de `kesh-api`. Gates au dernier commit de code `4f5a608fb` :
  fmt et clippy du workspace verts, nextest complète **7834/7834** (23 ignorés) ; gate frontend et E2E sans objet
  (aucun fichier du frontend). Statut `review`.
- 2026-12-06 — **Revue de code P1** (passe complète, modèle A ; rapport `kesh-gate-logs/epic-tva/epic-83/83-1a-review-p1.md`) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 9 LOW** ; remédiation (modèle B, prémisses relues au code, `vat_form.rs` aux lignes citées
  par le rapport). **Corrigés** : M1 (branches C-1a-18 et C-1a-20 sans test : `ligne_hors_de_la_periode_ignoree_sans_avertissement`,
  `chiffre_fixe_etranger_au_genre_non_resolu`, et quatre codes ajoutés au catalogue du générateur — acquisition à chiffre
  fixe, achat à 410, correction à 400, hors champ sans chiffre — que la propriété d'exclusivité exerce désormais) ; L1
  (garde des numéros 3xx : compare la valeur d'un littéral, suffixe de type et `_` compris, `valeur_litterale`, avec un
  test des formes contournantes) ; L2 (phrase de l'AC-6 alignée sur l'AC-9, texte seul) ; L3 (la propriété asserte
  qu'une ligne qui contribue ne porte aucun avertissement de non-résolu) ; L4 (limite de Q-1-8 à petite base écrite au
  doc-comment de `ventes_anciennes_des_groupes` et à C-1a-14, test `diminution_a_petite_base_le_taux_du_jour_l_emporte`) ;
  L9 (limites écrites : débordement des sommes de `Decimal` hors de portée de `DECIMAL(19,4)`, routage de
  `est_chiffre_d_acquisition` par numéro ; C-1a-21). **Choix** : L8 `arrondir_solde(Decimal, bool)` gardé (C-1a-21).
  **Hors périmètre** : L5 et L6 (note au décideur et à 83-5b, dans le rapport de remédiation) ; L7 relève de 83-1b.
  **Aucune ligne de production modifiée hors doc-comments** (`vat_form.rs` : trois commentaires). Gates : voir la ligne
  suivante.
- 2026-12-06 — **Gates de la remédiation P1** (seuls `kesh-core` et des textes touchés ; aucun fichier de `kesh-db`) : fmt
  vert ; clippy du workspace `-D warnings` vert ; nextest `-p kesh-core` complète **644/644** (dont les 50 tests
  `vat_form`, 4 neufs : trois tests de M1 et L4, un de la garde L1) ; nextest du workspace non rejouée (aucun fichier
  hors `kesh-core`, dont seul le générateur sous `test-support` est lu ailleurs : par les tests de `kesh-core`
  uniquement, grep) ; gate frontend et E2E sans objet.

- **Revue de code P2** (2026-12-06, passe ciblée sur `beb6c520f`, modèle A) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW —
  boucle de revue terminée. Lot des LOW par l'orchestrateur : P2-L1 (suffixes `u128`, `i8`, `i128`, `f32`, `f64`
  admis par `valeur_litterale`, test étendu) et P2-L4 (commentaire du test de C-1a-18) corrigés ; P2-L2 (couverture du
  générateur pour les quatre codes neufs) et P2-L3 (impôt préalable d'une acquisition à chiffre fixe) renvoyés à 83-4a,
  qui remodèle cette décision (T9 de sa fiche : test dédié et générateur à acquisitions chiffrées). Gates : fmt vert ;
  `nextest -p kesh-core -E 'test(/vat_form/)'` 50/50 (sans verrou, `leger.sh`). Trend de la revue : P1 complète
  0/0/1/9 → P2 ciblée 0/0/0/4. Statut : done.
