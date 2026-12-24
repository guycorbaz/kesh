# Story 83-1 — Le formulaire effectif : calcul côté serveur

Status: split

> **Fiche découpée le 2026-12-06** (décision de l'orchestrateur sur le signal de la validation P2, registre C-0-6) en
> **83-1a** — `83-1a-formulaire-effectif-calcul-pur.md` (le calcul pur, `kesh-core`) et **83-1b** —
> `83-1b-formulaire-effectif-lecture-routes.md` (la lecture, les routes, la trace, la documentation ; dépend de 83-1a,
> porte les `closes` et les notes de version). Le tableau de correspondance est à la fin de la fiche 83-1b. Cette
> fiche reste comme historique ; elle ne se développe plus.

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (Epic 81 fusionné, tête
9af776002). Contexte relu au code de cette tête ; les numéros de ligne cités sont ceux de ce commit. Validation à
lancer. -->

## Story

En tant qu'**assujetti à la TVA en méthode effective qui tient ses livres dans Kesh**,
je veux **que Kesh calcule le formulaire de décompte de l'AFC d'une période depuis les lignes codées de mon grand
livre, et me montre, chiffre par chiffre, les lignes qu'il a comptées**,
afin que **le décompte se reproduise depuis les livres (art. 70 al. 1 LTVA), quels que soient les documents, le
journal ou la provenance des écritures, et qu'un avoir compte dans la période où il est passé**.

- Epic **83** (« Le décompte tiré du grand livre, et son XML », TVA-3 de la conception), story **3.1** de la
  conception, adaptée à ce qu'a construit l'Epic 81. Fichier d'epic : `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Issues** : la PR de l'epic portera `closes #390`, `closes #391`, `closes #1605` ; les commits de la story portent
  `refs #390 #391 #1605` seulement.
- **Aucune migration.** Aucun écran, aucune clé i18n d'écran (l'écran, le PDF et le CSV sont la story 83-2).
- **Contrat de l'API** : deux routes **neuves** en lecture. L'ancienne route `GET /api/v1/reports/vat` et son export
  **restent servis** dans cette story ; leur retrait (⚠️ de tête des notes de version) est la story 83-2.

## Ce que la conception demande (recopié, fait foi pour le développement)

Conception finale de la TVA opposable (hors dépôt), § 0, § 3.1, § 4, § 9.2, § 12 (TVA-3, ligne 3.1), addendum du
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

4. **Rapports intermédiaires** : une période en cours affiche « provisoire » (§ 3.1).
5. **Corrections** (§ 4) : un avoir, un rabais, un escompte, une perte est une écriture codée datée de la période où
   elle est passée ; elle entre dans le décompte de **cette** période, sans geste particulier (art. 41 LTVA ; #391).
6. **Juridiction** (note § 5.2, TVA-3.1 ; § 7) : le calcul filtre **explicitement** `vat_codes.jurisdiction = 'CH'` ;
   « le code de la ligne reste la classification suisse ; c'est ce que lit le décompte suisse » ; le lien entre une
   ligne de base et ses lignes de TVA ne doit pas supposer une seule ligne de TVA par base.
7. **Chiffres datés** (addendum) : le chiffre se tient par version du formulaire (`vat_chiffres.rs`) ; les points à
   confirmer restent des constantes nommées.
8. **API** (§ 9.2) : `GET /api/v1/vat-periods/:year/:period/form`.

## Exigences de l'orchestrateur (consignes de l'epic), traduites en AC ci-dessous

Filtre `CH` explicite pour tous les chiffres et test d'un code `DE` (AC-5) ; bases et impôts sommés séparément,
sans jointure base ↔ TVA (AC-6) ; chiffres de la table datée et de `form_box`, taux par `(juridiction, catégorie,
date)`, aucun 3xx en dur (AC-7) ; 383 compatible avec `kesh_vat::tax::merge_acquisitions` (AC-9) ; rôles différés
jamais comptés, `vat_base_amount` d'une ligne `tax` sans base (AC-6, AC-8) ; décimal exact, CHF (AC-12) ; années non
servies (AC-3) ; période en cours provisoire (AC-2) ; un seul calcul, pur, dans `kesh-core`, sur des lignes lues par
`kesh-db` (AC-4, AC-14).

## Critères d'acceptation

### Périodes

**AC-1 — Les périodes de l'année (fonction pure).** `kesh-core` porte
`periodes_de_l_annee(year: i32, periodicity: VatPeriodicity) -> Vec<PeriodeCalendaire>` (`numero` 1-based, `du`,
`au`, bornes incluses) : `monthly` → 12 mois, `quarterly` → 4 trimestres (1.1–31.3, 1.4–30.6, 1.7–30.9,
1.10–31.12), `half_yearly` → 2 semestres, `yearly` → l'année. Les périodes couvrent l'année sans trou ni
chevauchement (test sur les quatre périodicités, année bissextile 2024 comprise : février 29 jours).
`periode(year, periodicity, numero) -> Option<PeriodeCalendaire>` rend `None` hors de `1..=n`.
**Bornes assujetties** : `bornes_assujetties(&PeriodeCalendaire, &[Inscription]) -> Option<(NaiveDate, NaiveDate)>`
rend le premier et le dernier jour de la période couverts par la réunion des inscriptions suisses (même règle de
jointure que `couverture`, `vat_settings.rs:411`), `None` si aucun jour n'est couvert (C-1-2). Tests : inscription
commencée le 15 avril → T2 du 15.4 au 30.6 ; radiation au 31 août → T3 du 1.7 au 31.8 ; deux inscriptions jointives
→ période entière ; aucune → `None`.

**AC-2 — Provisoire.** Une période est **provisoire** si son dernier jour (borne assujettie) est **postérieur ou égal
à aujourd'hui** (jour de Zurich lu par l'horloge injectable : `state.horloge.aujourd_hui()` /
`Lecture::aujourd_hui()`, `services/poignees.rs:62` — jamais `Utc::now()`, garde `date_du_jour_garde.rs`). Une
période entièrement future est servie, provisoire et vide (C-1-11). Test e2e sous `KESH_TEST_INSTANT`
(patron `horloge_routes_e2e.rs`) : la veille du dernier jour → `provisional: true` ; le lendemain → `false`.

**AC-3 — Ce que les routes servent, et le refus nommé.** Le formulaire n'est servi que pour une période d'une année
**réglée** (`vat_years`) en méthode `effective` et en contre-prestations `agreed`, dont au moins un jour est couvert
par une inscription suisse (`CH`/`domestic`, lue par `vat_settings::load_for_company`, `repositories/vat_settings.rs:54`).
Sinon : **`409 VAT_FORM_UNAVAILABLE`**, `details: { reason, year, period }` avec `reason` ∈
`year_not_set` (aucune ligne `vat_years`), `not_registered` (aucun jour couvert), `method_not_served`
(`net_tax_rate`, `flat_rate` : Epic 86 ; `details.method` en plus), `consideration_not_served` (`received` :
Epic 87). Les quatre `reason` sont une liste fermée de `kesh-core` (`MotifFormulaireIndisponible::ALL`), testée dans
les deux sens avec le message ; `year_not_set` et `not_registered` sont déjà les chaînes de `MotifNonAssujetti::as_str`
(`vat_settings.rs:520`) : le motif neuf les reprend de là (conversion `From<MotifNonAssujetti>` ou test d'égalité des
chaînes), sans troisième graphie. **Pas de formulaire vide** : un formulaire vide se lirait comme « rien à déclarer »
(C-1-3). Refus de forme : `year` hors de 1000 à 9999 ou non entier → `400 VALIDATION_ERROR` qui nomme `year`
(réemploi de `annee_du_chemin`, `routes/vat_settings.rs:320`, rendu `pub(crate)` et déplacé si besoin) ; `period`
non entier ou hors de `1..=n` pour la périodicité de l'année → `404 VAT_PERIOD_NOT_FOUND`, `details: { year, period,
periodicity, count }` (`period` rendu tel qu'écrit dans le chemin, en chaîne). Ordre des contrôles : forme de `year`
(`400`), réglage de l'année (`year_not_set`), numéro de période (`404`, un `period` non entier compris : il ne se juge
qu'avec la périodicité de l'année, d'où le `409 year_not_set` d'abord), méthode, mode, couverture. *(Validation P1 :
l'ordre citait une « forme de `period` » qui aurait été un second `400`, en contradiction avec le `404` ci-dessus.)*

**AC-4 — La liste des périodes : `GET /api/v1/vat-periods/{year}`.** Pour une année réglée (sinon `409
VAT_FORM_UNAVAILABLE`, `reason: year_not_set`, `period: null`) : `{ year, method, periodicity, consideration,
roundPayableTo5ct, periods: [{ number, calendarFrom, calendarTill, from, till, provisional, available,
unavailableReason }] }` — `from`/`till` sont les bornes assujetties (`null` si aucune), `available` faux avec
`unavailableReason` (`not_registered`, `method_not_served`, `consideration_not_served`) dans les cas de l'AC-3 ;
`provisional` se juge sur `till`, et sur `calendarTill` quand `till` est `null`.
La liste est calculée par les seules fonctions de l'AC-1 et de l'AC-3 (aucun calcul de période ailleurs : 83-2 lira
cette route). Pas de trace d'audit (lecture de réglage, comme `GET /vat-settings`).

### Le calcul

**AC-5 — Juridiction suisse seulement, explicitement.** La lecture `kesh-db` (AC-14) porte la clause
`vat_codes.jurisdiction = ?` liée à `Juridiction::CH` (constante, jamais un littéral dans le SQL — patron de
`FILTRE_SUISSE`, `repositories/vat_settings.rs:40`) ; la lecture **ne filtre pas `vat_codes.active`** (un code
désactivé après coup garde ses lignes passées dans le décompte) et lie `vat_codes.company_id` à celui de l'écriture
(défense en profondeur, test : un code désactivé compte toujours) ; la fonction pure **ignore en plus** toute ligne dont le code
n'est pas `CH` (défense en profondeur, avertissement `VAT_FORM_FOREIGN_LINE_IGNORED` qui ne peut naître que d'un
appelant fautif). **Test e2e** : un code de fixture `DE` (genre `sale`, catégorie `normal`, taux `DE` posé) et un
code `DE` d'achat ; une écriture de vente `DE` (base au crédit d'un produit, TVA au crédit d'un compte
`ForeignVatPayable`) et une d'achat (TVA au débit d'un compte `ForeignVatRecoverable`), dans la période, à côté
d'écritures `CH` ; le formulaire est **identique, chiffre par chiffre, ligne par ligne**, à celui de la même période
sans les écritures `DE` (comparaison du JSON entier, hors `lines` des écritures `DE` qui n'y figurent pas). Test pur :
les mêmes lignes `DE` passées directement à la fonction ne changent aucun chiffre et rendent l'avertissement.

**AC-6 — Bases et impôts sommés séparément ; aucune hypothèse d'une ligne de TVA par base.** Le calcul parcourt
les lignes **une à une** ; chaque ligne apporte sa propre contribution (base ou impôt), sans jointure à une autre
ligne ni regroupement par `vat_group` (le groupe n'est lu que pour le détail). Une ligne `tax` qui porte
`vat_base_amount` apporte **en plus** une base égale à ce montant, signée par le côté de la ligne (crédit → +,
débit → −, sens naturel du chiffre ; C-1-6), **si son groupe `(entry_id, vat_group)` ne porte aucune ligne `base`** —
**pour les seuls codes dont la base se compte** : vente (AC-8) et acquisition côté TVA due (AC-9). Si le groupe porte
une ligne `base` (81-4b l'admet et compare alors la ligne à sa seule base déclarée, `vat_lines.rs:612`), la base
déclarée **n'est pas comptée** : la conception la définit comme la « base déclarée pour une ligne de TVA qui n'a pas
de base dans l'écriture » (§ 1.3), et la compter en plus doublerait la base (une acquisition saisie avec sa charge
codée et sa TVA due à base déclarée rendrait 38x base = 2 × la charge) ; la ligne garde sa contribution d'impôt et
porte l'avertissement **non bloquant** `VAT_FORM_DECLARED_BASE_IGNORED` (`lineId`) (C-1-20). Savoir si un groupe porte
une ligne `base` est un test d'appartenance à un ensemble de groupes, non une jointure : il ne multiplie rien.
*(Validation P2 : la fiche comptait la base déclarée « qu'il y ait ou non une ligne de base dans le groupe ».)* La base déclarée d'une ligne `tax` d'un code d'achat, de correction ou hors champ ne compte à aucun chiffre
(AC-10 bis). *(Validation P1 : la phrase générale contredisait AC-10, qui ne compte aucune base d'achat.)* Les rôles `base_deferred` et `tax_deferred` ne sont **jamais** comptés : exclus par la
lecture (`vat_role IN ('base','tax')`) et ignorés par la fonction pure (test pur : une ligne différée ne change
rien). Tests (purs et un e2e) :
- un groupe de vente à **une base et deux lignes `tax`** du même code (deux lignes de TVA due pour une même base ; un
  groupe ne porte qu'un code, et la scission de 81-4b n'écrit pas de seconde ligne `tax` : sa part non déductible est
  une ligne ordinaire sans code, C-4-18) → base comptée une fois, impôt = somme des deux ;
- une ligne `tax` à base déclarée dans un groupe qui porte une ligne `base` (vente, et acquisition côté TVA due) → base
  comptée une fois (celle de la ligne `base`), avertissement non bloquant `VAT_FORM_DECLARED_BASE_IGNORED` ;
- un groupe à **deux bases et une ligne `tax`** → base = somme des deux, impôt compté une fois ;
- une ligne `tax` sans base, avec `vat_base_amount` (importation codée `IPM*`, acquisition) ;
- une acquisition à deux lignes `tax` de sens opposés (TVA due au crédit, impôt préalable au débit) : chacune à son
  chiffre (AC-9), aucune annulation.

**AC-7 — Chiffres datés, taux à la date, aucun 3xx en dur.** Le chiffre d'une ligne est
`vat_chiffres::chiffre_du_code(kind, form_box, rate_category, date_de_l_écriture)` (`vat_chiffres.rs:147`) ; pour un
code de diminution (`form_box = 235`) ou de vente par option (`205`), le chiffre 3xx dont il réduit ou augmente la
base est `version_a_la_date(date)?.chiffre_de_vente(catégorie)` (`vat_chiffres.rs:84`, `:133`). Le taux d'une ligne
de catégorie `c` à la date `d` est lu **tel qu'il était à `d`, taux désactivé compris** : `find_for_category_at_date`
(`repositories/vat_rates.rs:255`, prédicat `active = TRUE`, `:77`) sert la validation d'un document, non le
décompte — `deactivate_for_company` (`:486`) est un soft-delete « jamais de hard-delete (un taux a pu servir à des
écritures) » : avec lui, désactiver après coup le taux de 2024 retirerait du formulaire toutes les lignes de 2024
(`VAT_RATE_MISSING_AT_DATE`, comptées nulle part). La story ajoute donc, **dans `vat_rates.rs`** (seul fichier qui
lit la table, garde `crates/kesh-api/tests/vat_rates_acces_garde.rs`, `jurisdiction = ?` lié),
`find_for_category_at_date_historique(executor, company, juridiction, catégorie, date)`, **sans second prédicat écrit à
la main** : le module dit que le prédicat daté est « écrit une seule fois, ici ([`PorteeTaux`]) » (`vat_rates.rs:15-24`,
constantes `:78`, `:82`). La story ajoute donc à `PorteeTaux` une variante `Historique(NaiveDate)` dont le fragment est
le **même fragment de dates** que `ALaDate` sans `active = TRUE` (le fragment n'est écrit qu'une fois : `PREDICAT_A_LA_DATE`
se compose de `active = TRUE AND ` et de lui, par `concat!` d'une macro ou équivalent ; un test pur vérifie que
`ALaDate` = `active = TRUE AND ` + `Historique`), et les deux fonctions partagent un seul corps privé (requête, liaisons,
`jurisdiction = ?`) qui ne diffère que par la portée et l'ordre : `ORDER BY active DESC, id DESC LIMIT 1` en historique
(un taux actif l'emporte sur un désactivé qui le chevauche — le non-chevauchement ne se contrôle qu'entre taux actifs,
`has_overlap_in_category`, `vat_rates.rs:387` —, déterministe). Le commentaire de module (« [`find_for_category_at_date`]
(le seul accès à un taux de catégorie, #395) », `vat_rates.rs:41`) est réécrit : deux accès datés, le document (actif)
et le décompte (historique), un seul prédicat. Mémoïsé par `(c, d)` (C-1-9, C-1-17). *(Validation P2 : la remédiation
P1 écrivait « même prédicat de dates sans `active` », un second prédicat à la main, contre le motif de 81-2a.)* Test
`kesh-db` : taux désactivé relu ; deux taux chevauchants dont un désactivé → l'actif. Les lignes 3xx et 38x se
regroupent par **(chiffre, taux)** : deux taux d'une même catégorie dans une période (changement de taux en cours
d'année, posé en fixture par deux taux `normal` jointifs) donnent deux lignes du même chiffre. Aucun numéro 302, 303,
312, 313, 342, 343, 382, 383 n'est écrit dans le code de production de la story (garde : `grep -nE
"\b3[0-9]{2}\b"` sur les fichiers neufs, hors tests et commentaires, au Dev Agent Record). Tests : pur — des lignes
datées du 31.12.2023 et du 1.1.2024 rendent 302 à 7,70 et 303 à 8,10 (la fonction pure n'impose pas qu'une période
tienne dans une année) ; e2e — une année trimestrielle 2023 rend 302/312, une année 2025 rend 303/313, et le
changement de taux en cours d'année rend deux lignes 303. Une ligne dont le chiffre ne se résout pas (date avant 2018,
catégorie absente de la table) ou dont la catégorie n'a pas de taux à la date n'est comptée **nulle part** :
avertissement `VAT_FORM_BOX_UNRESOLVED` ou `VAT_RATE_MISSING_AT_DATE` avec `lineId`, ligne listée sans contribution
(C-1-8). **Le taux n'est requis que là où il sert** — les contributions par taux : lignes `base` et `tax` d'un code
`sale` imposable, 205 ou 235 (3xx), lignes `base` et `tax` côté TVA due d'un code `acquisition` (38x). Les lignes des
codes `purchase` (400, 405), `correction` (410, 415, 420), `outside`, `sale` non imposables (220 à 280) et la ligne
`tax` d'acquisition côté impôt préalable (constante de l'AC-9) ne lisent **aucun** taux et ne rendent jamais
`VAT_RATE_MISSING_AT_DATE`, même si leur code porte une catégorie (`IPM`, `COR` en portent une) : un taux absent ne
retire pas l'impôt préalable du formulaire. Test pur : une ligne `tax` d'un code `purchase` de catégorie sans taux à la
date compte à son chiffre. *(Validation P2 : la phrase visait toute ligne dont « la catégorie » n'a pas de taux.)*

**AC-8 — Les chiffres de vente et le chiffre 235, et l'invariant de TVA-0005.** Pour chaque ligne de base d'un code
`CH` de genre `sale`, `s = crédit − débit` (base déclarée signée comprise, AC-6) :
- chiffre **imposable** (dérivé, 3xx) ou **205** : `s > 0` → 200 += `s` ; `s < 0` → 235 += `−s` ; 3xx(taux) base
  += `s` ; pour 205, en plus, 205 += `s` (205 est un « dont » du 200, hors 289) ;
- chiffre **220, 221, 225, 230 ou 280** : 200 += `s` et le chiffre += `s` (le débit réduit le chiffre où la vente a
  été déclarée ; C-1-4, Q-1-3) ;
- chiffre **235** (codes de diminution) : 235 += `−s` ; 3xx de sa catégorie, base += `s` ; rien au 200.
Les lignes `tax` d'un code `sale` à catégorie (imposable, 205, 235) : 3xx(taux) impôt += `crédit − débit`. Une ligne
`tax` sur tout **autre** code `sale` (sans catégorie, ou de chiffre 220, 221, 225, 230 ou 280 même avec une catégorie)
ou sur un code `outside` → avertissement `VAT_TAX_ON_UNTAXED_CODE`, non comptée (sa base déclarée non plus). Le
tableau complet « genre, chiffre, rôle → contribution » est l'AC-10 bis.
289 = 220 + 221 + 225 + 230 + 235 + 280 ; 299 = 200 − 289. **Invariant** (contrôle TVA-0005 de
`kesh-vat`, `checks.rs:363`) : **299 = Σ des bases 3xx**, vérifié par un test de propriété sur des lignes tirées au
hasard (codes de chaque chiffre, deux côtés, bases déclarées, deux versions) et par chaque test e2e. Les codes
`outside` ne comptent **pas** au 200 (C-1-5) : 900 += `s`, 910 += `s` selon leur `form_box`. Tests #391 : une vente
codée en mars et sa diminution (code de chiffre 235, ou contre-passation de l'écriture de mars datée d'août, qui
recopie les codes, `journal_entries.rs:3307`) → le formulaire du T1 garde la vente entière, celui du T3 porte la
diminution au 235 et réduit le 3xx du T3 ; le T1 ne change pas après la passation de l'avoir.

**AC-9 — Acquisitions (38x) et chiffre 383.** Pour un code `CH` de genre `acquisition` : une ligne `tax` sur un compte
du côté de la TVA due (tout rôle autre que `VatRecoverable`, différé et étranger exclus par AC-5 et AC-6) → 38x(taux)
impôt += `crédit − débit`, et sa base déclarée → 38x base (si le groupe n'a pas de ligne `base`, AC-6) ; une ligne
`tax` du côté de l'impôt préalable
(`VatRecoverable`) → chiffre `CHIFFRE_PREALABLE_DES_ACQUISITIONS` (constante nommée, **400, à confirmer**, Q-1-4) +=
`débit − crédit`, sa base déclarée ignorée (pas de double base) ; une ligne de base → 38x base += `débit − crédit`.
Le classement du côté réemploie `est_cote_impot_prealable` (`vat_lines.rs:437`, rendue `pub`). **Ce que rend la
route** : `acquisitions: [{ box, category, rate, base, tax }]`, **une ligne par (chiffre, taux), non agrégée** ; le
total du chiffre (somme des bases et des impôts) figure dans `totals` (`acquisitionBase`, `acquisitionTax`).
L'agrégation en une ligne 383 et son avertissement de taux mêlés restent à la story 83-5b, qui passe ces lignes
(taux en centièmes, base en centimes) à `kesh_vat::tax::merge_acquisitions` (`tax.rs:264`) ; test : deux lignes
d'acquisition de catégories `normal` et `reduced` rendent deux lignes 383 de taux distincts, et la conversion de ces
lignes en `RatedTurnover` (fonction de test de la story) passée à `merge_acquisitions` rend `rates` de longueur 2.

**AC-10 — Impôt préalable et corrections.** Lignes `tax` des codes `CH` de genre `purchase` : chiffre `form_box`
(400 ou 405) += `débit − crédit` (la part non déductible n'est pas une ligne `tax`, 81-4b C-4-18 : rien à
retrancher). Codes `correction` : 410 += `débit − crédit` ; 415 et 420 += `crédit − débit` (constantes de sens
nommées, à confirmer ; le motif et la part déductible au formulaire sont la story 83-4 — C-1-15). Les lignes de base
des codes `purchase` et `correction` ne comptent à aucun chiffre (listées sans contribution, sans avertissement).

**AC-10 bis — Aucune ligne perdue en silence (inventaire des non-résolus).** *(Ajouté à la validation P1, règle
« inventorier les sites non résolus » de `CLAUDE.md`.)* Pour toute ligne `CH` de rôle `base` ou `tax` dont l'écriture est
datée de la période **et** d'un jour inscrit (AC-13 bis), la fonction pure rend **exactement une** des trois issues :
(a) au moins une contribution ; (b) « sans contribution admise », liste **close** `SANS_CONTRIBUTION_ADMISE` de
`kesh-core`, de deux cas — ligne `base` d'un code `purchase`, ligne `base` d'un code `correction` ; (c) un
avertissement qui la nomme (`lineId`) : `VAT_FORM_BOX_UNRESOLVED`, `VAT_RATE_MISSING_AT_DATE`,
`VAT_TAX_ON_UNTAXED_CODE`. Tableau de référence (genre du code, chiffre, rôle → contribution) :

| Genre | Chiffre du code | `base` | `tax` (et sa base déclarée) |
|---|---|---|---|
| `sale` | imposable (dérivé) ou 205 ou 235, catégorie résolue | 200, 235, 205, 3xx base (AC-8) | 3xx impôt ; base déclarée comme une base si le groupe n'a pas de ligne `base`, sinon ignorée (avertissement non bloquant, AC-6) |
| `sale` | 220, 221, 225, 230, 280 | 200 et le chiffre | avertissement `VAT_TAX_ON_UNTAXED_CODE` |
| `sale` | aucun chiffre résolu | avertissement `VAT_FORM_BOX_UNRESOLVED` | idem |
| `outside` | 900, 910 | 900 ou 910 | avertissement `VAT_TAX_ON_UNTAXED_CODE` |
| `acquisition` | 38x | 38x base | côté TVA due : 38x impôt (+ base déclarée si le groupe n'a pas de ligne `base`, AC-6) ; côté préalable : constante AC-9, sans taux (AC-7) |
| `purchase` | 400, 405 | sans contribution admise | 400 ou 405 ; base déclarée ignorée |
| `correction` | 410, 415, 420 | sans contribution admise | 410, 415 ou 420 ; base déclarée ignorée |

Test de propriété (même générateur que l'AC-8, lignes tirées au hasard parmi tous les genres et tous les chiffres) :
chaque ligne tombe dans une et une seule des trois issues ; un test pur nomme le cas « sale 220 avec ligne de TVA ».
Chaque avertissement porte `blocking: true` s'il laisse une ligne non comptée (les trois ci-dessus et
`VAT_FORM_LINE_OUTSIDE_REGISTRATION`, AC-13 bis), `false` sinon (`VAT_FORM_FOREIGN_LINE_IGNORED`,
`VAT_FORM_DECLARED_BASE_IGNORED` — la ligne garde sa contribution d'impôt, AC-6) : 83-5b refuse de
produire le XML d'un formulaire qui porte un avertissement bloquant, et 83-2 l'affiche en tête.

**AC-11 — 500 et 510.** `impot_du = Σ impôts 3xx + Σ impôts 38x` ; `impot_prealable = 400 + 405 + 410 − 415 − 420`
(acquisitions côté impôt préalable comprises par la constante de l'AC-9) ; `solde = impot_du − impot_prealable` ;
`solde ≥ 0` → 500 = `solde`, 510 = 0 ; sinon 500 = 0, 510 = `−solde`. Le solde est **exact** (somme des lignes, quatre
décimales) ; `payableRounded` est l'arrondi de `kesh_vat::tax::round` (`tax.rs:92`) : `Rounding::FiveCentsInFavour`
si `round_payable_to_5ct` de l'année, sinon `Rounding::Cent` — un seul calcul, en `kesh-core`, qui dépend alors de
`kesh-vat` (crate pure, sans dépendance ; C-1-10). Tests : 950,54 → 950,50 en 5 centimes, −950,51 → −950,55 ;
arrondi au centime d'un solde à quatre décimales.

**AC-12 — Montants.** Toute somme est un `rust_decimal::Decimal` exact (aucun flottant, aucun arrondi intermédiaire) ;
seule `payableRounded` est arrondie. Une ligne en devise compte par ses `debit`/`credit` (CHF, devise principale) ;
`amount_currency` n'est pas lu ; `vat_base_amount` est en CHF (colonne, `20261204000001_journal_lines_vat.sql`).
Test : une ligne en devise codée (patron `journal_lines_vat_repository.rs:299`) compte pour son montant CHF.

**AC-13 — Le détail des lignes comptées.** Le résultat porte `lines` : **chaque** ligne codée `CH` (rôle `base` ou
`tax`) d'une écriture datée de la **période calendaire** (AC-13 bis), dans l'ordre (date, numéro d'écriture, `entry_id`,
`line_order` : le numéro d'écriture est propre à l'exercice, deux exercices peuvent partager une période), avec `lineId`,
`entryId`, `entryNumber`, `entryDate`, `journal`, `description`, `accountId`, `accountNumber`, `accountName`,
`vatCodeId`, `vatCode`, `vatRole`, `vatGroup`, `debit`, `credit`, `declaredBase`, et `contributions: [{ box, rate,
part: "base"|"tax", amount }]` (`rate` pour 3xx et 38x seulement). Pour tout chiffre `b` (hors totaux 289, 299, 500,
510), **la somme des contributions de `b` sur toutes les lignes égale le chiffre** (et pour 3xx/38x, par taux et par
partie) : test de propriété (même générateur que l'AC-8) et assertion dans chaque test e2e. Le formulaire ne dépend
ni du journal, ni des documents, ni de la provenance : test #1605 — une écriture du journal Banque, sans document,
codée (vente au taux normal sur un produit, TVA due), compte au 200 et au 3xx ; test #390 — une facture validée dont
l'écriture **n'est pas codée** ne compte à aucun chiffre, et changer le statut d'une facture ne change pas le
formulaire.

**AC-13 bis — Les jours inscrits.** *(Ajouté à la validation P1.)* La lecture (AC-14) porte sur la **période
calendaire** entière ; c'est la fonction pure qui ne compte une ligne que si la date de son écriture est **couverte
par une inscription suisse** (`EntreeFormulaire.inscriptions`) — le prédicat « une inscription couvre ce jour »
existe déjà dans `statut_a_la_date` (`kesh-core/.../vat_settings.rs:541`, `:548`, `i.du <= date && i.au.is_none_or(…)`) :
il s'en extrait une fonction `pub` (`inscription_a_la_date`) que `statut_a_la_date`, AC-13 bis et `bornes_assujetties`
(AC-1) appellent, sans seconde écriture *(validation P2, DRY)* — non seulement comprise entre les bornes assujetties : deux inscriptions
séparées d'un trou dans la période n'en font pas une seule plage. Une ligne hors des jours inscrits figure à `lines`
sans contribution ; si c'est une ligne `tax`, avertissement bloquant `VAT_FORM_LINE_OUTSIDE_REGISTRATION` (une TVA
codée avant l'inscription ou après la radiation ne se déclare pas, mais ne disparaît pas sans le dire). Pourquoi : un
code sans catégorie (exportation, 220…) s'emploie aussi à une date non assujettie (rang 3, `api-external.md`) : sans
cette règle, le chiffre d'affaires d'avant l'inscription gonflerait le 200 du trimestre où elle commence. Tests purs et
e2e : inscription du 15 avril, une exportation du 10 avril → absente du 200 du T2, listée sans contribution ; une ligne
`tax` du 10 avril → avertissement ; deux inscriptions avec un trou de quelques jours → les lignes du trou ne comptent
pas.

### Structure et routes

**AC-14 — Un seul calcul, pur, sur des lignes lues par `kesh-db`.**
- `kesh-core/src/accounting/vat_form.rs` (neuf) : types `PeriodeCalendaire`, `LigneCodeeLue`, `CodeDuFormulaire`,
  `EntreeFormulaire` (réglage de l'année, période, **inscriptions**, lignes, codes, taux, aujourd'hui), `FormulaireTva`
  (sérialisable, `camelCase`, montants en chaînes comme les rapports, feature `serde-str`), et
  `calculer_formulaire(&EntreeFormulaire) -> FormulaireTva`, **sans I/O**. `CodeDuFormulaire` ajoute à `CodeLu`
  (`vat_lines.rs:119`) ce que le décompte lit en plus (`id`, code court, `form_box`) : le dépôt le construit par
  `code_lu` (`repositories/vat_lines.rs:44`) puis complète, ou `form_box` s'ajoute à `CodeLu` — au choix du
  développement, **une seule** construction d'un code lu. Les fonctions de
  l'AC-1 vivent dans ce module (ou `vat_settings.rs`, au choix du développement, une seule définition).
- `kesh-db/src/repositories/vat_form.rs` (neuf) : `lignes_codees_suisses(executor, company_id, du, au) ->
  Vec<LigneCodeeLue>` (une requête **sur la période calendaire** — AC-13 bis ; tri date, numéro, `entry_id`,
  `line_order` ; `vat_codes.company_id` lié et aucun filtre `active`, AC-5 ; jointures `journal_entries` — `company_id`, `entry_date BETWEEN` —, `vat_codes`
  — `jurisdiction` lié —, `accounts` — numéro, nom, rôle) et `taux_des_lignes(executor, company_id, &lignes) ->
  TauxParDate` (`HashMap<(String, NaiveDate), Option<Decimal>>`, mémoïsé, lu par
  `find_for_category_at_date_historique`, AC-7 ; **nom neuf** : `TauxALaDate`, `vat_lines.rs:652`, existe déjà, clé
  `(Juridiction, catégorie)` sans date, pour un autre usage).
- `kesh-api` : une fonction de service **non tracée** `formulaire_tva(acces, lecture, year, period) ->
  Result<FormulaireTva, AppError>` dans `services/` (le pool de `Lecture` n'y est visible que de la couche de
  services, `poignees.rs:51`) — elle **exige elle-même** `EXIGENCES_FORMULAIRE_TVA.affichage` (un appelant plus strict,
  l'export XML de 83-5b, exige le sien avant), puis contrôles de l'AC-3, lecture, calcul —, que 83-3 (concordance),
  83-4 et 83-5b (XML) appellent **telle quelle** (lecture sans trace qui rend directement : règle R5, patron
  `rapports.rs:1119`), et le service tracé de la route (AC-15). 83-2 (écran, PDF, CSV) lit le `FormulaireTva` rendu ;
  aucune de ces stories ne recalcule un chiffre.
- Le résultat porte : `period` (année, numéro, périodicité, bornes calendaires et assujetties, `provisional`),
  `method`, `consideration`, `roundPayableTo5ct`, `figures` (liste ordonnée **fixe** de 200, 205, 220, 221, 225, 230,
  235, 280, 289, 299, 400, 405, 410, 415, 420, 500, 510, 900, 910, zéros compris), `suppliesPerRate` (`[{ box,
  category, rate, base, tax }]`, par chiffre puis taux décroissant), `acquisitions` (AC-9), `totals` (`taxDue`,
  `inputTax`, `payable` exact signé, `payableRounded`, `acquisitionBase`, `acquisitionTax` ; `taxDue` est le total du
  formulaire au chiffre 399 et `inputTax` celui du chiffre 479, que 83-2 imprime sous ces numéros), `lines` (AC-13),
  `warnings` (`[{ code, lineId, category?, date?, blocking }]`, AC-10 bis). **Ce que 83-5b y trouve pour le XML** : les
  bases et impôts par (chiffre, taux) et le 205 ; le texte facultatif du 280 se compose des libellés de code et des
  descriptions d'écriture des `lines` de contribution 280 ; l'UID et la période viennent de `period` et des
  inscriptions (`vat_settings`), non du formulaire ; l'arrondi des bases à deux décimales est l'affaire de 83-5b (Q-1-6).

**AC-15 — La route du formulaire : `GET /api/v1/vat-periods/{year}/{period}/form`.** Montée dans les routes
authentifiées (tous rôles, clés d'API comprises), comme `GET /vat-settings` (`lib.rs:1366`) ; société de
`current_user.company_id` (aucun identifiant de société dans la requête) ; exigence du service = celle du rapport de
TVA (`EXIGENCES_TVA`, `services/rapports.rs:170`) sous un nom neuf `EXIGENCES_FORMULAIRE_TVA`. Elle écrit la trace
`report.generated` par le motif `Rapport::afficher` (`rapports.rs:564`) : variante neuve de `DetailsTrace` et fonction
d'audit neuve, `details_json` en snake_case `{ "report_type": "vat-form", "year", "period", "period_start",
"period_end" }` (pas de `fiscal_year_id` : la période de TVA n'est pas un exercice ; C-1-12). Test : une consultation
écrit une trace `report.generated` de ces détails ; une clé d'API écrit `actor_type = 'api_key'`. Aucun serveur MCP
(C-1-13). La route de liste (AC-4) a les mêmes exigences, sans trace.

**AC-16 — Documentation.** `docs/api-external.md` : une ligne neuve au tableau des routes lisibles (à côté de
« Paramètres TVA », `:243` : `GET /vat-periods/{year}`, `GET /vat-periods/{year}/{period}/form`, tous rôles, sans
route d'écriture), et la section des deux routes (paramètres, forme du résultat,
refus `409 VAT_FORM_UNAVAILABLE` et ses `reason`, `404 VAT_PERIOD_NOT_FOUND`, `400 VALIDATION_ERROR`), avec la phrase
« l'ancien rapport `GET /reports/vat` reste servi jusqu'à la story qui le remplace » **retirée par 83-2** (repère
pour elle). Aucun manuel utilisateur dans cette story (l'écran est 83-2) ; aucune garde de textes ne doit rougir
(`textes_coherents.rs` G25, G26 : ni « projet », ni nom tiers dans le texte ajouté).

## Tâches

- [ ] T1 — `kesh-core` : module `vat_form.rs`, périodes (AC-1), motifs (AC-3), calcul (AC-5 à AC-13), arrondi par
  `kesh-vat` (AC-11) ; `est_cote_impot_prealable` rendue `pub` ; `inscription_a_la_date` extraite de
  `statut_a_la_date` (AC-13 bis) ; tests purs et tests de propriété.
- [ ] T2 — `kesh-db` : `PorteeTaux::Historique` et `vat_rates::find_for_category_at_date_historique` sur le corps
  partagé de `find_for_category_at_date`, commentaire de module réécrit (AC-7, C-1-21) ; `repositories/vat_form.rs` (AC-14), tests d'intégration `tests/vat_form_repository.rs`
  (filtre `CH`, rôles différés insérés par SQL direct si l'API les refuse, ordre, bornes de dates).
- [ ] T3 — `kesh-api` : erreurs `VatFormUnavailable`, `VatPeriodNotFound` (`errors.rs`, patron `VatCodeInUse`
  `:1047`/`:4382`) ; service `formulaire_tva` et service tracé ; routes et handlers (`routes/vat_periods.rs` neuf) ;
  montage dans `lib.rs` (routes authentifiées) ; audit (AC-15).
- [ ] T4 — Tests e2e `crates/kesh-api/tests/vat_form_e2e.rs` (AC-2 à AC-15).
- [ ] T5 — `docs/api-external.md` (AC-16).
- [ ] T6 — Gates : nextest complète (touche `kesh-db`), gate frontend (inchangé, pour la forme), pas d'E2E
  Playwright (aucun écran) ; recompte des compteurs (aucune migration : `sitesTotal`, audit des migrations inchangés,
  à vérifier).

## Dev Notes

### L'existant, lu au code (tête `9af776002`)

- **Ancien rapport** : `crates/kesh-report/src/vat_report.rs` lit `invoice_lines` des factures `validated`
  (`:130-137`) et le solde du compte d'impôt préalable (`:373-395`) — c'est #390, #391, #1605. Service
  `services/rapports.rs:928-941` (`tva`, trace `details_periode("vat", …)`), routes `routes/reports.rs:1017-1080`,
  montage `lib.rs:1625-1628`. **Inchangés ici** (83-2 les retire). Les tests `tests/vat_report_e2e.rs` restent verts.
- **Patron de service de rapport** : `Rapport<T, U>` (`rapports.rs:470`), `afficher` (`:564`), `tracer` (`:586`,
  match exhaustif sur `DetailsTrace` : la variante neuve y entre), `emit_report_audit` (`:1347`, clés snake_case).
  `DetailsTrace::Periode` porte un `ReportPeriod` d'exercice (`kesh-report/src/period.rs:16`) : ne pas le
  détourner, ajouter une variante.
- **Codes** : `VatCodeKind` (`kesh-core/src/accounting/vat_codes.rs:31`), `form_boxes()` (`:80` : `sale` 205, 220,
  221, 225, 230, 235, 280 ; `purchase` 400, 405 ; `acquisition` aucun ; `outside` 900, 910 ; `correction` 410, 415,
  420), jeu suisse `JEU_SUISSE` (`:436`) — `DIMCP*` portent 235 **et** une catégorie, `OPTION` 205 et une catégorie.
  Entité `VatCode` (`kesh-db/src/entities/vat_code.rs:28`, `form_box: Option<i16>`, `jurisdiction: String`,
  `kind()`, `juridiction()`).
- **Chiffres datés** : `vat_chiffres.rs` (`chiffre_du_code` `:147`, `version_a_la_date` `:133`,
  `chiffre_de_vente` `:84`, versions 2018 et 2024).
- **Taux** : `vat_rates::find_for_category_at_date` (`repositories/vat_rates.rs:255`, prédicat `active = TRUE AND
  valid_from <= d AND (valid_to IS NULL OR d < valid_to)`, `:77` — **pas pour le décompte** : AC-7 ajoute la lecture
  historique sans `active`) ; mémoïsation comme `repositories/vat_lines.rs:104` (clé `(juridiction, catégorie)` à une
  seule date : le décompte a sa propre table `TauxParDate`, par catégorie **et** date).
- **Réglages** : `ReglageAnnee` (`kesh-core/.../vat_settings.rs:326`, `periodicity`, `method`, `consideration`,
  `round_payable_to_5ct`), `VatPeriodicity` (`:46`), `couverture` (`:411`), `Inscription` (`:313`) ;
  `vat_settings::load_for_company` (`kesh-db/.../vat_settings.rs:54`, inscriptions `CH`/`domestic` seulement) ;
  `year_has_filed_period` (`:161`, rend `false` jusqu'à l'Epic 84 : non lu ici).
- **Lignes codées** : colonnes `vat_code_id`, `vat_role`, `vat_group`, `vat_base_amount` (positive, `tax`
  seulement) — `20261204000001_journal_lines_vat.sql` ; index `idx_jel_vat_code (vat_code_id, entry_id)`.
  `VatLineRole` (`kesh-core/.../vat_lines.rs:46`), contrôles (`controler_lignes` `:666` ; une ligne `tax` d'un code
  `CH` ne va que sur `VatPayable`/`VatRecoverable`, rang 6 `:499`), scission (part non déductible : ligne ordinaire
  sans code, 81-4b C-4-18). Les contre-passations recopient les attributs sans contrôle (C-4-10) : elles comptent,
  au signe près, dans leur période — c'est ce qui ferme #391 au grand livre. Les rôles différés sont refusés par
  l'API (`VAT_ROLE_DEFERRED_NOT_SUPPORTED`, `errors.rs:1054`).
- **`kesh-vat`** (83-5a) : `TurnoverComputation::taxable_turnover_cents` (`model.rs`), TVA-0005 (`checks.rs:363`),
  `round` / `Rounding` (`tax.rs:78-118`, `UNITS_PER_CENT = 10¹⁰` : un `Decimal` d'échelle ≤ 4 se convertit en unités
  par `mantisse × 10^(12 − échelle)`), `merge_acquisitions` (`tax.rs:264`), `EffectiveMethod.acquisition_tax`.
- **Année du chemin** : `annee_du_chemin` (`routes/vat_settings.rs:320`).
- **Horloge** : `Lecture::aujourd_hui` (`services/poignees.rs:62`), `state.horloge.aujourd_hui()`.

### Choix propres à la story (registre `epic-83-choix-autonomes.md`, C-1-1 à C-1-16 ; C-1-17 à C-1-19 ajoutés par la validation P1, C-1-20 à C-1-24 par la validation P2, ci-dessous)

Voir le registre ; les plus structurants : périodes numérotées dans la périodicité de l'année (C-1-1), bornes
ramenées aux jours assujettis (C-1-2), refus nommé plutôt qu'un formulaire vide (C-1-3), règle du 235 et des
chiffres non imposables tenue par l'invariant de TVA-0005 (C-1-4), 200 sans les codes hors champ (C-1-5), lignes
non résolues avertie et non comptées (C-1-8).

**Choix ajoutés à la validation P1** (à reporter au registre par union) :

- **C-1-17** — Le taux d'une ligne se lit **sans filtre `active`** (`find_for_category_at_date_historique`, AC-7) : le décompte
  reproduit les livres tels qu'ils étaient à la date, un taux désactivé depuis ne les efface pas. Alternative écartée :
  réemployer `find_for_category_at_date` (prédicat de validation d'un document, `active = TRUE`). Réversible : une
  fonction et son test.
- **C-1-18** — Une ligne ne compte que si la date de son écriture est couverte par une inscription suisse (AC-13 bis) ; la
  lecture porte sur la période calendaire, la fonction pure juge. Alternative écartée : lire entre les bornes assujetties
  (perd les trous entre deux inscriptions et fait taire une TVA codée hors inscription).
- **C-1-19** — Inventaire des non-résolus (AC-10 bis) : toute ligne `CH` en période a une contribution, une exemption de
  liste close ou un avertissement ; les avertissements qui laissent une ligne non comptée sont `blocking`.

**Choix ajoutés à la validation P2** (à reporter au registre par union) :

- **C-1-20** — La base déclarée d'une ligne `tax` ne compte que si son groupe `(entry_id, vat_group)` ne porte aucune
  ligne `base` ; sinon elle est ignorée, avertissement non bloquant `VAT_FORM_DECLARED_BASE_IGNORED` (AC-6). Fondement :
  conception § 1.3 (« base déclarée pour une ligne de TVA qui n'a pas de base dans l'écriture »). Alternative écartée :
  la compter toujours (double base) ou rendre l'avertissement bloquant (la base de la ligne `base` est juste). Réversible :
  une condition et son test.
- **C-1-21** — La lecture historique d'un taux est une variante de `PorteeTaux` (`Historique`) qui partage le fragment de
  dates de `ALaDate` et le corps de `find_for_category_at_date` (AC-7) : le prédicat daté reste écrit une seule fois.
  Complète C-1-17. Alternative écartée : une seconde requête écrite à la main.
- **C-1-22** — Seul le taux des contributions par taux (3xx, 38x) est lu ; impôt préalable, corrections, hors champ et
  ventes non imposables ne rendent jamais `VAT_RATE_MISSING_AT_DATE` (AC-7).
- **C-1-23** — Les « rapports intermédiaires » de la conception (§ 3.1, « tout intervalle à l'intérieur d'une année »)
  sont servis par période de la périodicité seulement : la route ne prend pas d'intervalle libre. La fonction pure prend
  une `PeriodeCalendaire` quelconque d'une année ; une route d'intervalle libre pourra s'ajouter sans toucher au calcul.
  Réversible.
- **C-1-24** — « Une inscription couvre ce jour » s'extrait de `statut_a_la_date` en une fonction partagée ; les motifs
  `year_not_set` et `not_registered` reprennent les chaînes de `MotifNonAssujetti` (AC-3, AC-13 bis).

### Pièges

- **Le 235 et TVA-0005.** Mettre au 235 le débit d'un code **non imposable** (exportation) ferait 299 ≠ Σ 3xx : le
  test de propriété de l'AC-8 le rougit. La règle de la conception (« bases au débit des codes de vente ») ne vaut
  que pour les codes imposables (C-1-4).
- **Double base d'une acquisition** : la base déclarée ne se compte que sur la ligne du côté de la TVA due (AC-9), et
  seulement si le groupe ne porte pas de ligne `base` (AC-6, C-1-20).
- **Un taux absent n'efface pas l'impôt préalable** : seules les contributions par taux (3xx, 38x) lisent un taux
  (AC-7).
- **Aucune jointure base ↔ TVA** : `SUM` par code sur une jointure des lignes d'un groupe multiplierait (AC-6).
- **Codes par nom** : aucun `"TVA"`, `"IPM"`, `"DIMCP"` dans le code de production ; les tests créent leurs codes
  ou les retrouvent par genre, chiffre, catégorie, juridiction (consignes de l'epic).
- **Date du jour** : seulement par l'horloge (garde `date_du_jour_garde.rs` : aucun site neuf hors liste).
- **Factures non codées** : jusqu'à l'Epic 85, la validation d'une facture n'écrit **pas** de lignes codées
  (`kesh-db/tests/invoices_validate_vat.rs`) : une vente facturée ne compte au formulaire qu'une fois son écriture
  recodée (Epic 82). C'est voulu (le formulaire ne lit que le grand livre codé) ; Q-1-2.
- **Le 500 du formulaire et celui du XML** : le formulaire somme les lignes de TVA passées ; `kesh-vat` recalcule
  base × taux. L'écart d'arrondi est l'affaire de 83-5b (Q-1-6) ; 83-1 ne recalcule pas l'impôt.
- **`tracer` est exhaustif** : la variante neuve de `DetailsTrace` impose ses deux bras (affichage ; l'export viendra
  avec 83-2) — le bras export peut rendre une trace `report.exported` des mêmes détails dès maintenant.

### Splitting préventif

Modules touchés : `kesh-core`, `kesh-db`, `kesh-api` (trois crates) et `docs/` — **sous le seuil de cinq** ; pas de
découpage. *(Validation P1 : la fiche est longue — dix-huit AC, la fonction pure et ses propriétés, une lecture, deux
routes, une trace. Signal de taille, non de découpage : si le développement ou la revue la jugent trop lourde, la
coupure naturelle est 83-1a (`kesh-core` : périodes, calcul, propriétés — AC-1, AC-5 à AC-13 bis) et 83-1b (`kesh-db`,
routes, trace, documentation — AC-2 à AC-4, AC-14 à AC-16), sans changer aucun AC.)* *(Validation P2 : **signal de
découpage déclaré, découpage recommandé avant le développement**, décision à l'orchestrateur et au mainteneur. Motifs :
(1) recyclage — un MEDIUM de la P2 naît de la remédiation de la P1 (lecture historique des taux écrite à côté du
prédicat unique) ; (2) taille — dix-huit AC, plus de cinq cents lignes, une fonction pure de neuf AC avec trois
propriétés, deux routes, une trace : une passe complète ne couvre plus tout (axes non exercés de la P2) ; (3) la coupure
est nette et sans cycle : 83-1a (`kesh-core` : AC-1, AC-5 à AC-13 bis, tests purs et propriétés ; dépend de `kesh-vat`)
puis 83-1b (`kesh-db`, `kesh-api`, `docs/` : AC-2 à AC-4, AC-14 à AC-16, et la part e2e des tests des AC-5 à AC-13 bis).
Les cinq modules ne sont pas franchis : le signal vient du recyclage et de la taille, non de la dispersion.)* `kesh-vat` n'est pas modifiée (seulement ajoutée aux dépendances de `kesh-core`). Aucun paquet npm.

### Tests prescrits (récapitulatif)

| Lieu | Tests |
|---|---|
| `kesh-core` (`vat_form.rs`, `#[cfg(test)]`) | périodes ×4 et bissextile ; bornes assujetties ×4 ; motifs ↔ messages ; contributions par genre et côté ; 235 (imposable, non imposable, code 235) ; 205 ; base déclarée signée ; groupe 1 base / 2 tax ; groupe 2 bases / 1 tax ; acquisition deux côtés ; différés ignorés ; `DE` ignoré + avertissement ; versions 2023/2024 ; taux absent ; chiffre non résolu ; 500/510 et arrondis ; jours inscrits (AC-13 bis : avant l'inscription, trou entre deux inscriptions) ; `sale` 220 avec ligne de TVA (AC-10 bis) ; base déclarée dans un groupe qui a une ligne `base` (AC-6) ; ligne d'achat de catégorie sans taux comptée (AC-7) ; `inscription_a_la_date` partagée ; **propriétés** : 299 = Σ 3xx, Σ contributions = chiffre, et chaque ligne dans une seule des trois issues de l'AC-10 bis |
| `kesh-db/tests/vat_form_repository.rs` | filtre `CH` (ligne `DE` non lue) ; différés non lus ; code désactivé lu ; bornes `BETWEEN` incluses ; autre société non lue ; ordre (deux exercices, même période) ; taux désactivé relu, chevauchement actif/désactivé, `ALaDate` = `active = TRUE AND ` + `Historique` (`vat_rates`) ; taux mémoïsés (deux catégories, deux dates) |
| `kesh-api/tests/vat_form_e2e.rs` | liste des périodes ×4 périodicités ; 409 ×4 `reason` ; 404 ; 400 `year` ; provisoire sous `KESH_TEST_INSTANT` ; `DE` sans effet (JSON comparé) ; #391 (T1/T3, contre-passation) ; #1605 (journal Banque) ; #390 (facture non codée) ; deux taux dans l'année ; acquisitions deux taux → 2 lignes 383 et `merge_acquisitions` ; trace `report.generated` (session et clé d'API) ; rôle Consultation admis |

## Dépendances

| Story | Ce que la fiche en attend | État |
|---|---|---|
| 81-1a | `vat_codes` (`kind`, `form_box`, `rate_category`, `active`), jeu suisse, routes des codes | done, fusionnée |
| 81-1c | juridiction des codes, taux et inscriptions ; table datée `vat_chiffres.rs` ; rôles `ForeignVat*` ; codes lisibles (235, 205 à catégorie) | done, fusionnée |
| 81-2a | `find_for_category_at_date(juridiction, catégorie, date)` (prédicat `active`, validation d'un document) : le décompte y **ajoute** sa lecture historique dans le même fichier, variante `PorteeTaux::Historique` sur le même fragment de dates et le même corps (AC-7, C-1-17, C-1-21) ; garde `vat_rates_acces_garde.rs` | done, fusionnée |
| 81-3 | `vat_years` (méthode, périodicité, mode, arrondi), `vat_registrations`, `statut_a_la_date`, `couverture`, `year_has_filed_period` (non lu) | done, fusionnée |
| 81-4a | colonnes de ligne codée, `VatLineRole`, contre-passation qui recopie | done, fusionnée |
| 81-4b | contrôles (rang 6 : côté des comptes de TVA), scission (part non déductible sans code), `est_cote_impot_prealable` | done, fusionnée |
| 81-5a, 81-5b, 81-1b, 81-1d, 81-2b, 81-6 | écrans : aucune attente | done |
| 82 (épic parallèle, 2.5 et recodage) | lignes codées des prestataires et des écritures existantes : le formulaire les compte sans rien attendre de leur code | en développement ; aucune dépendance de code |
| 83-5a | `kesh_vat::tax::{round, Rounding, merge_acquisitions}`, TVA-0005 | done |
| 83-2 | lira `FormulaireTva` et la liste des périodes ; retire l'ancien rapport | backlog, dépend de 83-1 |
| 83-3 | appellera `formulaire_tva` (impôt du formulaire contre le mouvement des comptes) | backlog |
| 83-4 | ajoutera motifs et part déductible aux 410/415/420 sur cette structure | backlog |
| 83-5b | convertira `FormulaireTva` en `kesh_vat::VatReturn` (383 agrégé par `merge_acquisitions`, 280 avec description tirée des `lines`, UID lu aux inscriptions) ; **refuse** un formulaire qui porte un avertissement `blocking` (AC-10 bis) | backlog |

## Notes de version

*(à assembler à la release ; la rupture de l'ancienne route est écrite par 83-2)*

- **Ajouté** — Le formulaire de décompte de TVA (méthode effective) se calcule depuis les lignes codées du grand
  livre : `GET /api/v1/vat-periods/{year}` (périodes de l'année selon sa périodicité) et
  `GET /api/v1/vat-periods/{year}/{period}/form` (chiffres 200 à 910, ventes et acquisitions par taux, impôt dû ou
  avoir, et, pour chaque chiffre, les lignes comptées). Une diminution de contre-prestation compte dans la période de
  son écriture ; une écriture compte quelle que soit sa provenance (#390, #391, #1605).
- **À savoir** — Seules les lignes **codées** comptent. Jusqu'aux documents codés, une vente facturée n'entre au
  formulaire qu'une fois son écriture recodée. Le formulaire n'est servi qu'en méthode effective et en
  contre-prestations convenues ; une année non réglée, non assujettie, en TDFN, en taux forfaitaire ou en
  contre-prestations reçues est refusée par `409 VAT_FORM_UNAVAILABLE`, qui en dit la raison.

## Questions produit (registre, Q-1-1 à Q-1-8)

- **Q-1-1** — Codes étrangers au 200/220/221 : la note sur la TVA étrangère (§ 5.2) compte toute base codée au 200
  et au `form_box` ; les consignes de l'epic et le § 7 excluent toute ligne non `CH`. Suivi : filtre `CH` partout.
- **Q-1-2 (tranchée par le mainteneur)** — Choix acté : l'ancien rapport (`GET /reports/vat`) est **remplacé dans cette
  release** (83-2), commune aux Epics 81, 82 et 83, sans période de dépréciation ni note de « limite provisoire » ;
  jusqu'à l'Epic 85, la validation d'une facture n'écrit pas de lignes codées, et une vente facturée n'entre au
  formulaire qu'une fois son écriture recodée (Epic 82). Rien à décider ici ; l'« À savoir » des notes de version le dit.
- **Q-1-3** — Diminution d'une vente non imposable (exportation) : nette au 220 (choix) ou au 235 ?
- **Q-1-4** — Impôt préalable des acquisitions : au 400 (constante, choix) ou au 405 selon la nature ?
- **Q-1-5** — Contre-prestations reçues refusées jusqu'à l'Epic 87, même pour une année sans ligne différée.
- **Q-1-7** — Une écriture contre-passée **dans la même période** (correction d'une erreur de saisie avant dépôt) montre
  la vente au 200 et sa contre-passation au 235, sans netting : c'est la règle de la conception (§ 3.1, « bases au
  débit des codes de vente », AC-8, C-1-4), mais l'erreur de saisie n'est pas une diminution de contre-prestation
  (art. 41 LTVA). Suivi : conception ; le chiffre net (299) est juste dans les deux cas. À trancher avant 83-2 si le
  mainteneur veut que l'écran netter une paire contre-passée de la même période.
- **Q-1-8** *(validation P2)* — Une diminution datée de 2024 ou après sur une vente de 2023 (taux 7,7 %) : le chiffre et
  le taux se lisent à la date de l'**écriture** (conception § 0, principe 2 ; addendum, chiffres datés), donc 303 à
  8,1 %, alors que la ligne de TVA porte l'impôt à 7,7 %. Le 500 reste juste (somme des lignes `tax`) ; la ligne 303 mêle
  deux taux, et le XML (base × taux) s'en écarte. Le formulaire de l'AFC depuis 2024 porte-t-il encore les chiffres
  302/312/342 pour les opérations d'avant 2024, et la diminution doit-elle suivre le taux de l'opération d'origine ?
  Suivi : conception (date de l'écriture) ; à trancher avant 83-5b.
- **Q-1-6** — Le 500 du XML (base × taux) peut différer de quelques centimes de celui du formulaire (lignes de TVA
  passées) : 83-5b passe-t-il le 500 du grand livre (contrôlé par TVA-0006) ou laisse-t-il la crate le calculer ?

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche créée (`drafted`) : 16 AC, choix C-1-1 à C-1-16, questions Q-1-1 à Q-1-6 ; trois crates, pas de
  découpage.
- 2026-12-06 — **Validation P1** (passe complète, modèle A) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 9 LOW avant remédiation ; aucun
  MEDIUM ne vient d'une remédiation (première passe : conception d'origine de la fiche). MEDIUM remédiés : (1) le taux
  d'une ligne lu par `find_for_category_at_date` (`active = TRUE`) aurait fait disparaître du formulaire les lignes d'un
  taux désactivé après coup → lecture historique `find_for_category_at_date_historique` (AC-7, C-1-17) ; (2) routage des
  lignes `tax` incomplet (code de vente de chiffre 220 à 280 portant une ligne de TVA, code hors champ) et phrase de
  l'AC-6 contredisant l'AC-10 sur la base déclarée → AC-10 bis (tableau genre × chiffre × rôle, inventaire des non-résolus,
  `blocking`, C-1-19) ; (3) lignes d'avant l'inscription ou d'un trou entre inscriptions comptées au 200 (un code sans
  catégorie s'emploie hors assujettissement) ou perdues sans signal → AC-13 bis, C-1-18. LOW remédiés : ordre des contrôles
  de l'AC-3 ; nom `TauxALaDate` déjà pris (`TauxParDate`) et construction unique d'un code lu ; `formulaire_tva` en
  `services/`, exigence propre ; tri `entry_id`, `vat_codes.company_id`, code désactivé lu ; ligne du tableau de
  `api-external.md`, totaux 399 et 479 ; 83-5b (280, UID, avertissements bloquants) ; Q-1-2 reformulée en choix acté ;
  Q-1-7 (contre-passation dans la période) ; signal de taille, sans découpage. Statut inchangé : `drafted` (MEDIUM
  rendus, passe P2 à lancer).
- 2026-12-06 — **Validation P2** (passe complète, modèle B) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW avant remédiation.
  MEDIUM remédiés : (1) **recyclage de la P1** — la lecture historique des taux (C-1-17) était un second prédicat daté
  écrit à la main, contre le prédicat unique de `PorteeTaux` (`vat_rates.rs:19`, `:78`) et le commentaire de module
  (`:41`, « le seul accès ») → variante `PorteeTaux::Historique`, fragment de dates et corps partagés, commentaire
  réécrit (AC-7, C-1-21) ; (2) conception d'origine — `VAT_RATE_MISSING_AT_DATE` visait toute ligne dont la catégorie
  n'a pas de taux, y compris l'impôt préalable (`IPM`, `COR` portent une catégorie, `vat_codes.rs:578`, `:642`), qui aurait
  disparu du formulaire, contre l'AC-10 bis (400 sans condition) → taux lu pour les seules contributions 3xx et 38x
  (AC-7, C-1-22) ; (3) conception d'origine — la base déclarée d'une ligne `tax` comptait « qu'il y ait ou non une ligne
  de base dans le groupe » : double base (38x = 2 × la charge pour une acquisition saisie avec les deux), contre la
  conception § 1.3 → comptée seulement sans ligne `base` dans le groupe, sinon avertissement non bloquant
  `VAT_FORM_DECLARED_BASE_IGNORED` (AC-6, AC-9, AC-10 bis, C-1-20). LOW remédiés : exemple de test de l'AC-6 (« scission
  de 81-4b » ne produit pas de seconde ligne `tax`) ; DRY du prédicat « inscription qui couvre un jour »
  (`statut_a_la_date`, `vat_settings.rs:548`) et des chaînes `year_not_set`/`not_registered` (`:520`) (C-1-24) ;
  rapports intermédiaires sur intervalle libre non servis, consigné (C-1-23) ; `provisional` d'une période sans bornes
  assujetties (AC-4) ; Q-1-8 (diminution en 2024 d'une vente de 2023 : chiffre et taux à la date de l'écriture) ; C-1-9
  périmé au registre, annoté. **Signal de découpage déclaré** (recyclage et taille ; moins de cinq modules) : découpage
  recommandé en 83-1a / 83-1b, décision à l'orchestrateur. Statut inchangé : `drafted` (MEDIUM rendus, passe P3 à
  lancer).
- 2026-12-06 — **Découpage** (décision de l'orchestrateur, registre C-0-6 ; motif : signal de la validation P2 — un
  MEDIUM recyclé de la P1 et la taille, dix-huit AC). Coupure par crate, sans cycle, selon la proposition des Dev
  Notes : **83-1a** (`kesh-core` : l'AC-1, les AC-5 à AC-13 bis dans leur partie pure, la partie pure des AC-2, AC-3
  et AC-14 ; `kesh-vat` en dépendance sans modification) et **83-1b** (`kesh-db`, `kesh-api`, `docs/` : AC-2 à AC-4,
  AC-14 à AC-16, la lecture historique des taux de l'AC-7, les tests `kesh-db` et e2e ; dépend de 83-1a ; `closes
  #390, #391, #1605` au niveau de la PR, notes de version). Aucun AC, tâche, test ni choix n'est modifié ni perdu :
  correspondance à la fin de 83-1b. Statut `split` ; les filles sont `drafted`, validation à lancer.
