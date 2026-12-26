# Story 86-3 — Saisie en TDFN et parts des activités

Status: review

> *(Annotation du 2026-12-24, Story 86-9 : référence légale relue au texte officiel, RS 641.201, état au 1.1.2025.)*
> L'interdiction d'opter sous la TDFN se lit à l'**art. 77 al. 3 OTVA**, non à l'al. 2 (qui dit qui ne peut pas adopter la
> méthode) ; au taux forfaitaire, elle se lit à l'**art. 97 al. 3 OTVA** : l'extension n'est plus « par décision, à
> confirmer » (C-4c-10). Elle vise l'art. 21 al. 2 LTVA, ch. 1 à 24 et 27 à 31 (TDFN), ch. 1 à 24, 27 et 29 à 31
> (forfait). Le texte ci-dessous et son Change Log restent tels qu'écrits à leur date.

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête 403b05fe3 ; le code de `crates/`, `frontend/` et `docs/` y est celui de 75f6a73c5 : Epics 81, 82, la partie
« gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Fiches sœurs lues : aucune (86-1, 86-2,
86-4, 86-5a, 86-5b, 86-6, 86-7, 86-8 n'existaient pas à l'écriture) ; ce que cette story attend de chacune est à la
section « Dépendances », qui se recontrôle à la validation et à l'étape 0 (T0). Epic 85 lu en lecture seule : fiche
d'epic `epic-85-documents-codes.md` et fiches 85-1 à 85-4a. Lignes citées : ce commit. -->

## Story

En tant qu'**assujetti qui décompte au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire**,
je veux que Kesh me **propose le code d'activité** quand je saisis une vente d'une année réglée dans ces méthodes,
m'**avertisse** quand l'activité de la ligne n'a pas de taux net pour l'année, et me montre, **pour information**, la
**part de chaque activité** dans mon chiffre d'affaires sur trois années civiles avec, en TDFN, un avertissement dans
deux cas seulement — **caducité** d'un taux propre et **dépassement régulier** du seuil par une activité sans taux propre,
afin de saisir mes ventes TVA comprise sans ligne de TVA, sans oublier un taux, et de savoir à temps que je dois annoncer
à l'AFC la caducité d'un taux ou demander dans mon décompte le taux d'une activité (art. 86 al. 1 et 4 OTVA ; Info TVA 12,
ch. 15.1 et 15.4). Le taux reste un **réglage** que je saisis d'après l'autorisation de l'AFC : Kesh n'en ajoute, n'en
retire ni n'en applique jamais un de lui-même (décision Q-3-1 du décideur TVA, 2026-12-17).

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-3** du découpage du kickoff
  (C-0-5). Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, ligne 86-3.
- **Serveur et écran** dans la même story (petite story, découpage du kickoff) ; modules : § « Modules et taille ».
- **Aucune migration** (celles de l'epic sont 86-1a et 86-3b).
- **Le champ « activité » des lignes d'exportation** (décision Q-3-8 du décideur TVA, 2026-12-17) est porté par la story
  à part **86-3b** (`86-3b-activite-des-exportations.md`) : colonne, saisie, geste « attributs de ligne », audit,
  sauvegarde, lecture. Cette story-ci livre **le calcul et l'affichage**, prêts pour une exportation rattachée : avant
  86-3b, toute exportation est lue « non ventilée » (AC-9, AC-10, AC-12).
- **Contrat de l'API** : **ajouts seulement** — une route de lecture (`GET /api/v1/vat-activities/shares?year=`),
  deux codes d'avertissement neufs dans `warnings` / `vatWarnings` des écritures (`VAT_NET_RATE_MISSING`,
  `VAT_NET_RATE_METHOD_MISMATCH`), deux codes d'avertissement neufs dans la réponse de la route neuve
  (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` : dépassement régulier, trois années civiles de suite ; `VAT_NET_RATE_LAPSED` :
  caducité). Aucun refus neuf, aucun refus retiré.
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 1.3** (ordre de proposition) : « d'abord le code saisi, puis le code de l'article (documents), puis
  le défaut du compte. Si ce défaut n'est pas valide pour la méthode en vigueur à la date de la ligne, Kesh propose son
  équivalent pour cette méthode. À défaut, aucun code n'est proposé. » Contrôles qui **refusent** : « un code inactif,
  ou non valide pour la méthode en vigueur ; … en TDFN ou en taux forfaitaire, toute ligne de TVA (§ 1.4) ; … ».
- **Conception § 1.1** : « Au passage de l'effective à la TDFN, “vente au taux normal” a pour équivalent “vente,
  activité 1”. La proposition d'un code (§ 1.3) traverse ainsi un changement de méthode sans dater les défauts des
  comptes. » `activity_id` : « en TDFN et en taux forfaitaire, l'activité dont le taux net s'applique ».
- **Conception § 1.4** : « Un taux propre est exigé pour toute activité qui dépasse 10 % du chiffre d'affaires
  imposable (art. 86 al. 1 OTVA). Un taux devient caduc au début de la quatrième période sous ce seuil (art. 86 al. 4
  OTVA). Kesh calcule la part de chaque activité et **avertit** dans ces deux cas. » *(Précisé par la décision Q-3-1 :
  le premier cas n'avertit qu'au dépassement **régulier**, trois années de suite ; la base comprend les exportations.)* « À la saisie : la ligne de vente
  porte un code d'activité, en rôle `base`, pour le montant **TVA comprise**. Elle n'a **aucune ligne de TVA**. »
- **Conception § 0, principe 5** : « Kesh refuse l'impossible, avertit sur le discutable, et écrit l'avertissement à
  l'audit. » Principe 6 : « Un appariement propose, il ne crée jamais. »
- **Conception § 8, point 2** : le recodage liste les lignes sans code et le code proposé « en tenant compte des
  équivalences de méthode ».
- **Conception § 3.1** (« En TDFN et en taux forfaitaire ») : 200 = chiffre d'affaires **TVA comprise** ; chiffres par
  activité = base TVA comprise × taux net de l'année (calcul de 86-5a1, non de cette story).
- **Addendum du 2026-12-05** : « en TDFN, filtre `CH` ».
- **Droit** (`droit-tva.md` § 1.1) : « un taux propre est exigé pour chaque activité qui dépasse **10 %** du chiffre
  d'affaires imposable (art. 86 al. 1 OTVA) ; un taux reste valable trois périodes sous ce seuil, puis il “devient
  caduque au début de la quatrième période fiscale” (art. 86 al. 4 OTVA). » § 3.1 : la période fiscale est l'année
  civile. § 11 : l'état 2026 de l'OTVA est **à confirmer** — d'où les constantes nommées de `kesh_vat::droit` (C-0-6).
  *(Annoté le 2026-12-17 : pour les deux constantes de l'art. 86, **confirmé** par la décision Q-3-1 ci-dessous — droit
  en vigueur dès le 1.1.2025 ; elles ne sont plus « à confirmer ».)*
- **Décision du décideur TVA sur Q-3-1 (2026-12-17, option (b) resserrée ; droit en vigueur dès le 1.1.2025)** — fait
  foi pour les parts et prime sur ce que la conception § 1.4 et `droit-tva.md` § 1.1 disent des 10 % :
  1. le taux net reste un **réglage manuel** par activité et par année, d'après l'autorisation de l'AFC ; Kesh n'ajoute
     ni ne retire jamais un taux de lui-même, n'applique jamais d'office un second taux ni une caducité ;
  2. un **tableau des parts par activité sur trois années civiles**, pour information, sans alerte ; base : chiffre
     d'affaires des prestations imposables, **exportations et prestations exonérées dont le lieu est en Suisse
     comprises**, prestations **exclues** (art. 21 LTVA) **non comprises**, TVA comprise (art. 77 al. 1 et 86 al. 1
     OTVA ; Info TVA 12, ch. 15.1, 15.3, 1.3.1) ;
  3. un **avertissement dans deux cas seulement** : (a) **caducité** — trois années civiles consécutives sous 10 % pour
     une activité qui a un taux propre, les activités au même taux additionnées (art. 86 al. 3 et 4 OTVA ; gardes de
     prudence de la règle 6, C-3-32) : « vous devez l'annoncer à l'AFC » ; (b) **dépassement
     régulier** — trois années consécutives au-dessus de 10 % pour une activité sans taux propre : « vous devez demander
     ce taux dans votre décompte dès le 1.1.N+1 » (Info TVA 12, ch. 15.4). Rien quand le seuil n'est franchi qu'une ou
     deux années. **Jamais** la formule « vous avez le droit » (inexacte : le texte parle d'obligation) ;
  4. **plus de limite à deux taux, plus de règle des 50 %** (art. 85, 87 et 89 OTVA abrogés depuis 2025) : aucune
     logique de « second taux » plafonné ;
  5. Q-3-3 confirmée (années civiles) ; Q-3-5 : non (la règle lue est celle de la TDFN, pas du taux forfaitaire) ;
  6. `SEUIL_PART_ACTIVITE_PCT` et `PERIODES_AVANT_CADUCITE` (`kesh_vat::droit`, 86-1a) restent et ne sont plus « à
     confirmer » (86-1a les retire du registre `CONSTANTES_A_CONFIRMER` dans son temps 2).
  Recherche à l'appui (hors dépôt) : `recherche-q-3-1.md` du dossier de l'epic, § 2.4, § 3, § 7.
- **Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10 et les points confirmés (2026-12-17 ; toutes les recommandations
  de la fiche acceptées)** — font foi pour les parts et priment sur les réponses provisoires de C-3-29, C-3-30 et Q-3-8 :
  1. **Q-3-8 : oui** — une exportation compte à la part de son activité. Un champ « activité » **facultatif** sur les
     lignes d'exportation (vente au chiffre 220, code exonéré sans activité) — porté par **86-3b**. Tant qu'il n'est pas
     renseigné, le tableau des parts montre une ligne « exportations non ventilées par activité : X CHF », et la garde
     par majorant les compte (AC-9 règles 1 et 6, AC-11, AC-12) ;
  2. **Q-3-9 : oui** — le chiffre **225** (transferts en procédure de déclaration, art. 38 LTVA) entre dans la base des
     parts (au total, sans activité ; le majorant le compte, AC-9 règles 1 et 6) ;
  3. **Q-3-10** — la garde par majorant est **gardée** ; l'avertissement de caducité ne paraît que si la caducité est
     **certaine** ; l'addition des activités au même taux ne s'étend pas au dépassement régulier (rien de plus que
     C-3-32) ;
  4. **confirmés** : activité nouvelle, hausse de plus de 25 % et passage à la TDFN **hors calcul** (rappel au manuel,
     AC-16) ; chiffre **221** et non-contre-prestations (**900**, **910**) hors base ; parts **TVA comprise**.
- **Fichier d'epic, principes 2 à 4** et **noms partagés** : avertissements `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`
  (activité sans taux propre au-delà du seuil trois années civiles de suite — dépassement régulier ; nom gardé, sens
  resserré par la décision Q-3-1), `VAT_NET_RATE_LAPSED` (taux propre sous le seuil trois années civiles de suite), `VAT_NET_RATE_MISSING` (ligne d'activité sans taux net pour son année ; bloquant au formulaire — 86-5a1 —,
  avertissement à la saisie), `VAT_NET_RATE_METHOD_MISMATCH` (taux net d'une autre méthode que celle de l'année) ;
  route `GET /api/v1/vat-activities/shares?year=` ; constantes `SEUIL_PART_ACTIVITE_PCT` (10) et
  `PERIODES_AVANT_CADUCITE` (3). **C-0-8** : `own_rate` dit si le taux de l'année est le taux propre de l'activité.
- **C-0-13** (arbitrage de l'orchestrateur, après les fiches ; ex-86-6 (epic de suite) Q-6-2, AC-17, D-4) : les avertissements des 10 % et
  de la caducité (art. 86 al. 1 et 4 OTVA) sont une règle de la **TDFN** ; ils **ne valent pas pour le taux forfaitaire**
  (art. 97-100 OTVA, non relus sur ce point). Les **parts** se calculent et s'affichent dans les deux méthodes ;
  `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` valent pour les deux.
- **Q-0-2** : une diminution de la contre-prestation en TDFN se code avec le code d'activité de la vente, au débit, et
  réduit le chiffre de l'activité.

## Contexte au code (relevé à 403b05fe3 ; lignes relues à `4e93e7a1a`, après la reprise de l'Epic 85, validation P9)

### État du code lu — ce qui existe déjà et que la story **ne refait pas**

| Besoin de la story | Où c'est déjà fait | Ce que la story fait |
|---|---|---|
| (a) Proposition : saisi → (article) → défaut du compte → équivalent pour la méthode de l'année | `crates/kesh-core/src/accounting/vat_lines.rs:296` `proposer_code` (rang « équivalence » : l. 356-359, après le rang du défaut l. 353-355, par `equivalent_pour_la_methode`, `vat_lines_documents.rs`, filtrée depuis 85-8a2 par `offert_a_la_methode` — un code d'activité, de vente, y est offert ; `SourceProposition::Equivalence`, l. 197) ; lecture `crates/kesh-db/src/repositories/vat_lines.rs:510` `proposer_code_du_defaut` ; route `GET /api/v1/vat-codes/proposal` (`crates/kesh-api/src/routes/vat_codes.rs:665` `get_vat_code_proposal`, montée à `lib.rs:1490`), `source = "equivalence"` ; tests `vat_lines_tests.rs:239-251` (`le_defaut_inactif_ou_non_valide_cede_a_son_equivalent`, équivalent en TDFN) | **rien de neuf au calcul** (DRY) ; un test garde le cas d'un **code d'activité** équivalent (AC-1) |
| (a) Proposition visible à l'écran | `frontend/src/lib/features/vat-codes/vat-code-select.ts:401-405` : « Selon compte, équivalent pour la méthode : <libellé> » (clé `vat-codes-select-by-equivalence`) | un test Vitest et l'E2E gardent le cas d'un code d'activité (AC-2) |
| (b) Aucune ligne de TVA d'un code `CH` en TDFN / forfaitaire | `vat_lines.rs:631-637`, rang 5, `CodeRefusTva::TaxLineNotAllowed` (`VAT_TAX_LINE_NOT_ALLOWED`) | **rien** ; un test e2e le garde avec un code d'activité (AC-3) |
| (b) Code d'activité dans une année en effective | `vat_lines.rs:626-627`, rang 4, `NotValidForMethod` (`VAT_CODE_NOT_VALID_FOR_METHOD`) : un code d'activité n'est valide que pour `net_tax_rate` / `flat_rate` (règle `valider_code` de 86-1b, AC-2) | **rien** ; un test e2e le garde (AC-3) |
| (b) Rôle `base` | rôles différés refusés à la forme (`crates/kesh-api/src/routes/journal_entries.rs:999`, `VatRoleDeferredNotSupported`) jusqu'à TVA-7 ; aucun refus d'une ligne `base` seule | **rien** |
| (b) Montant TVA comprise | non contrôlable (la ligne `base` porte le montant saisi) ; l'assistant le pose déjà : `vat_assistant.rs`, règle 2 ; `planifier_codage` → `BaseSeule` hors effective (`vat_lines.rs:1078`, l. 1097) ; manuel `ecritures-comptables.tex:191-194` | **rien** (C-3-14) |
| (b) Acquisitions et corrections 415 en rôle `base` en TDFN | jeu suisse : `APSETRM*`, `APSETRI*`, `COR`, `CORRED` valides pour les trois méthodes (`crates/kesh-core/src/accounting/vat_codes.rs:644-680`, `757-775`) ; leur ligne `base` seule passe les rangs 1 à 10 (la ligne `tax` est refusée au rang 5) ; aucun avertissement base × taux hors effective sans ligne de TVA (`vat_lines.rs:712-715`) | **rien au contrôle** ; un test e2e garde l'admission (AC-3) ; le comptage est à 86-5a (Q-3-2) |
| (b) Avertissements d'une écriture : forme JSON, audit | `vat_lines.rs:471-509` (`CodeAvertissementTva` : **trois** variantes depuis 85-8a1, dont `PurchaseCodeOnRevenue` ; `AvertissementTva`) ; `kesh-db/src/repositories/vat_lines.rs:560-582` (`avertissement_json`) ; audit `vatWarnings` à la racine (`kesh-db/src/repositories/journal_entries.rs:1136`, `with_vat_warnings`) ; écran `frontend/src/lib/features/journal-entries/vat-entry-warnings.ts:21-27` (trois entrées) | **deux variantes neuves**, partout où les trois existantes passent (AC-4 à AC-7) |
| (d) Recodage en TDFN par l'équivalence | `kesh-db/src/repositories/vat_recoding.rs:286-307` (équivalences lues), `:773`, `:1026` (`core_vat_lines::proposer_code`) ; e2e `crates/kesh-api/tests/vat_recoding_e2e.rs:841` `proposition_par_equivalence_en_tdfn` (code TDFN « ordinaire ») ; une écriture qui porte une ligne sur un compte de TVA en TDFN est retenue (`crates/kesh-core/src/accounting/vat_recoding.rs:188`, `NetRateVatLine`) | **rien de neuf** ; un test e2e garde le cas d'un **code d'activité** (AC-8) |
| (c) Lecture des lignes codées suisses d'un intervalle | `kesh-db/src/repositories/vat_form.rs:59` `lignes_codees_suisses` (rôles `base`, `tax`, filtre `CH`, codes inactifs compris) ; `:179` `codes_des_lignes` | `lignes_codees_suisses` **réemployée** par la lecture des parts (AC-10) ; `codes_des_lignes` **non** : elle rend des `CodeDuFormulaire`, qui n'ont pas d'`activity_id` (`crates/kesh-core/src/accounting/vat_form.rs:461`) — les codes se lisent par `vat_codes::find_by_ids_for_company` (`vat_codes.rs:210`) |
| (c) Période « provisoire » | `crates/kesh-core/src/accounting/vat_form.rs:319` `est_provisoire(fin, aujourd_hui)` ; jour de Zurich par `lecture.aujourd_hui()` (`crates/kesh-api/src/services/formulaire_tva.rs:250`) | **réemployés** (AC-11) |
| (c) Année d'un paramètre | `crates/kesh-api/src/routes/vat_settings.rs:321` `annee_du_chemin` (1000 à 9999, `400 VALIDATION_ERROR` nommant `year`) | **réemployée** pour `?year=` (AC-11) |
| (c) Constantes de droit | module `kesh_vat::droit` : **posé par 86-1a** (AC-6, C-0-6) ; `kesh-core` dépend déjà de `kesh-vat` (`crates/kesh-core/Cargo.toml:16`) | lues, **sans second littéral** (AC-9) |

### Ce qui manque (le travail de la story)

1. Les avertissements de **saisie** `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` (aucun taux net n'est lu
   aujourd'hui à la saisie : `controler_tva_in_tx`, `kesh-db/src/repositories/vat_lines.rs:179-215`, lit le réglage,
   les codes et les taux légaux, rien d'autre).
2. Le **calcul pur des parts** et des deux avertissements annuels (aucun module ne le fait ; `grep -rn "SHARE\|part_activ"
   crates/` ne rend rien).
3. La **route** `GET /api/v1/vat-activities/shares?year=`, et son **panneau** à l'écran des activités (86-2).
4. Les **textes** (quatre locales), le **manuel**, `docs/api-external.md`, et les tests de garde des cas existants.

### Appelants de `controler_lignes` (inventaire, `grep -rn "controler_tva_in_tx\|vat_lines::controler_lignes\|pre_passe_par_positions(" crates`, relu à `4e93e7a1a`)

| Site | Passe par `controler_tva_in_tx` ? | Reçoit les avertissements neufs ? |
|---|---|---|
| `kesh-db/src/repositories/journal_entries.rs:938` (création, via `vat_lines::controler_lignes`) | oui | **oui** (AC-5) |
| `kesh-db/src/repositories/journal_entries.rs:2952` (modification) | oui | **oui** (AC-5) |
| `kesh-db/src/repositories/line_attributes.rs:711` (geste « attributs de ligne ») | oui | **oui** (AC-5) |
| `crates/kesh-api/src/routes/journal_entries.rs:1626` (assistant de TVA, cœur appelé directement ; sa transaction est **déjà annulée** à la ligne 1575) | non | **oui**, par la lecture des taux nets faite **avant** ce `rollback` et la fonction pure après les contrôles (AC-6) |
| `kesh-db/src/repositories/vat_recoding.rs:811`, `:1135` (recodage, `check` et application, cœur appelé directement) | non | **non** (C-3-2 : angle mort assumé, écrit au manuel) |
| `kesh-db/src/repositories/vat_lines.rs:424` `pre_passe_par_positions` (Epic 85, 85-7a : pré-passe des contrôles d'une facture client, `sale_documents_vat.rs:652`, et d'une facture fournisseur, `supplier_documents_vat.rs:539`) | oui (l. 461) | **calculés puis jetés** comme les autres avertissements de la pré-passe (`let _ =`) : la lecture des taux nets s'y fait sans effet ; les avertissements de l'écriture du document arrivent par sa création (`create_in_tx`, ligne suivante). Accepté (une requête par document codé en TDFN), C-3-28 |
| `kesh-db/src/repositories/diminutions_tva.rs:366` `controler_sans_ecrire` (Epic 85, 85-5 : décision de codage d'un avoir ou d'un solde) | oui (par `vat_lines::controler_lignes`, l. 134) | **calculés puis jetés** (`Ok(_avertissements_base_par_taux)`, C-5-8 de 85-5) ; en TDFN la décision est aujourd'hui un repli (`service_documents_codes` → `NonServi`), jusqu'à l'« étape 0 » de 86-4a ; même conduite (C-3-28) |

Les documents (factures, avoirs, soldes, factures fournisseur ; 86-4a) écrivent leurs écritures par la création de
`journal_entries` : ils reçoivent les avertissements neufs dans leur audit sans geste de cette story (86-4a, AC-11, les
relit de l'écriture). De même les acceptations des imports de prestataires et des propositions du rapprochement
(Story 82-5b : `provider_accept.rs:1883-1887` écrit par `journal_entries::create_in_tx` et relaie ses `vat_warnings`).

## Critères d'acceptation

### A. Proposition et contrôles de la ligne d'activité (garde de l'existant)

**AC-1 — La proposition par équivalence rend le code d'activité.** Société assujettie, année réglée en
`net_tax_rate` (puis en `flat_rate`, société `Association`) ; un compte de produit dont le défaut est un code de vente
`effective` seulement (genre `sale`, catégorie `normal`) portant l'équivalence `net_tax_rate` (resp. `flat_rate`) vers
un code d'activité actif : `GET /api/v1/vat-codes/proposal?accountId=…&date=<date de l'année>` rend `200`
`{ vatCodeId: <code d'activité>, source: "equivalence", method: "net_tax_rate" }`. Même compte, date d'une année en
`effective` : `{ vatCodeId: <défaut>, source: "account", method: "effective" }`. Équivalent désactivé : `vatCodeId:
null`. **Aucun changement de code de production** ; test e2e neuf dans `crates/kesh-api/tests/journal_entries_vat_e2e.rs`
(`proposition_code_d_activite_par_equivalence`), qui crée le code d'activité et l'équivalence **par les routes de
86-1b** (AC-3, AC-4).

**AC-2 — La proposition se voit au formulaire d'écriture.** Le champ de code d'une ligne au compte ci-dessus, date
en TDFN, affiche « Selon compte, équivalent pour la méthode : <libellé du code d'activité> » (`texteDeValeur`,
`vat-code-select.ts:385`). Test Vitest neuf dans `vat-code-select.test.ts` (code d'activité, méthode `net_tax_rate`) ;
l'E2E de l'AC-17 le constate à l'écran. Un libellé `fr-CH` figé par ces tests et portant un taux suit la forme des gabarits du sélecteur livrée par 85-4b
(`{ $rate } %`, **espace ordinaire**, `fr-CH/messages.ftl:5257`, `:5258` ; C-0-27) : assertion sur la chaîne exacte. Aucun changement de code de production attendu ; si le code d'activité est
marqué « (hors méthode) » à tort par `etatDuCode`, c'est un défaut à corriger ici.

**AC-3 — Les contrôles existants tiennent avec un code d'activité.** Tests e2e neufs (`journal_entries_vat_e2e.rs`),
chacun avec un code d'activité créé par les routes de 86-1b :

1. année en TDFN, ligne `base` au crédit d'un produit, code d'activité, aucune ligne de TVA : `201` ;
2. même écriture avec une ligne `tax` du même code sur le compte de TVA due : `400 VAT_TAX_LINE_NOT_ALLOWED` ;
3. code d'activité sur une ligne d'une année en `effective` : `400 VAT_CODE_NOT_VALID_FOR_METHOD` ;
4. année en TDFN, ligne `base` d'un code `acquisition` (jeu suisse, valide pour les trois méthodes) au débit d'une
   charge, sans ligne de TVA : `201` ; puis la même avec une ligne `tax` : `400 VAT_TAX_LINE_NOT_ALLOWED` ;
5. année en TDFN, ligne `base` d'un code `correction` à chiffre 415 sans ligne de TVA : `201` ;
6. diminution (Q-0-2) : code d'activité **au débit** d'un compte de produit : `201` (le rang 8 ne vise qu'un compte de
   charge, `vat_lines.rs:671-673`).

**AC-3b — Une vente imposable sans activité, et une vente à option (205), ne sont ni proposées ni offertes en TDFN ou au
taux forfaitaire** (décision de l'orchestrateur sur Q-4c-3 de 86-4c, 2026-12-19 ; C-3-33 ; **art. 77 al. 2 OTVA :
l'interdiction d'opter en TDFN, établie par la recherche Q-3-1, 2026-12-19 — pour le taux forfaitaire, extension du coordinateur, voir la précision P17 ci-dessous —, remplace la
décision Q-4c-1**). À une date **assujettie** dont la méthode est TDFN ou taux
forfaitaire (`VatMethod::impot_au_decompte`, C-3-23 ; à l'écran `methodeTdfn`, AC-14b), un code de **vente imposable**
(genre `sale`, aucun chiffre posé : le prédicat `vente_imposable(kind, form_box)` de 86-4c AC-1, `vat_codes.rs` —
créé par celle des deux stories qui est développée la première, réemployé par l'autre, jamais écrit deux fois) **sans
activité** (`vat_codes.activity_id` NULL) :

1. **n'est pas proposé** (`proposer_code`, `crates/kesh-core/src/accounting/vat_lines.rs:296`) aux rangs « article »,
   « compte » et « équivalence » — il y est traité comme un code non offert à la méthode : au rang « article », son
   équivalent pour la méthode est cherché (`equivalences_article`) ; au rang « compte », l'équivalent du défaut ; un
   équivalent lui-même vente imposable sans activité est sauté (`equivalent_pour_la_methode`,
   `vat_lines_documents.rs:116`). Le code **saisi** reste rendu tel quel (règle de `proposer_code`). La règle vaut pour
   **toute** proposition, avec ou sans genre de document, comme `offert_a_la_methode` (85-8a2) : saisie, assistant,
   contrepartie de rapprochement, ligne de facture, article, recodage (`vat_recoding.rs:894`, `entree_du_compte`) ;
2. **n'est pas offert au sélecteur** (`optionsDuSelecteur`, `frontend/src/lib/features/vat-codes/vat-code-select.ts:214`) :
   la règle s'ajoute à **la** règle de méthode d'écran `codeOffertALaMethode` (`:141`), qui reste la seule (aucun second
   filtre dans `optionsDuSelecteur`, `codesDeVente` ni `codesDAchat`), par un prédicat d'écran
   `venteImposableSansActivite(c)` (`kind === 'sale'`, `formBox === null`, `(c.activityId ?? null) === null` — champ
   `activityId` de `VatCodeResponse` posé par 86-2, Dépendances), miroir du prédicat serveur. Une **valeur gardée**
   (`stored`, `value`) reste affichée en tête des principales, par la règle existante, sans marque neuve
   (`etatDuCode` inchangé, C-3-33).

**Vente à option (205) — art. 77 al. 2 OTVA** : l'**art. 77 al. 2 OTVA interdit d'opter** pour l'imposition des
prestations exclues sous la TDFN (au taux forfaitaire : extension du coordinateur, précision P17 ci-dessous). À une date en TDFN ou au taux forfaitaire (même prédicat de
méthode que ci-dessus), un code de **vente à option** — dont le chiffre posé est le **chiffre 205**
(`vat_form::CHIFFRE_OPTION`, `crates/kesh-core/src/accounting/vat_form.rs:64`, lu **par sa constante**, jamais par un
nom de code) — **n'est ni proposé ni offert**, **au même endroit** que la règle de la vente imposable sans activité :
dans `proposer_code` (rangs « article », « compte », « équivalence », toute proposition, recodage compris) et dans
`codeOffertALaMethode` à l'écran. La règle se fonde sur **le chiffre 205 et la méthode de la date**, **non** sur les
méthodes déclarées par le code (le jeu suisse installé garde des méthodes trop larges ; 86-4c corrige la constante et la
réinstallation). Un code déjà porté (`stored`, `value`) reste affiché. La fonction pure du serveur couvre les deux cas
(sans activité, chiffre 205) ; le prédicat d'écran de même. *(Précision P17 : l'art. 77 al. 2 OTVA vise la TDFN ;
l'extension au taux forfaitaire est la décision du coordinateur — même prédicat `impot_au_decompte` —, sa base légale
(renvoi des art. 97 ss OTVA aux règles de la TDFN) n'est pas établie par la recherche Q-3-1 et reste à confirmer au
décideur TVA [point à confirmer tracé à la revue de code P1, L2 : C-4c-10] ; réversible : retirer `flat_rate` du prédicat de cette seule clause. Le formulaire du forfait n'est pas
servi, ex-86-6.)* **À l'écran**, le chiffre se lit par une constante miroir `CHIFFRE_OPTION = 205` exportée de
`vat-code-select.ts`, sur le patron de `CHIFFRE_DIMINUTIONS` (`vat-code-select.ts:32`, garde d'égalité
`vat-code-select.test.ts:476`), jamais par un littéral dans le prédicat.

**Restent proposés et offerts** (non-régression) : un code d'activité ; une vente à chiffre posé autre que 205 —
exportation (220), prestation exonérée ; la vente à option (205) **en effective** (offerte, règle inchangée) ; tout code d'achat, d'acquisition, hors champ, de correction
(sauf le code sans impôt préalable, règle de 85-7b inchangée) ; toute vente imposable à une date en méthode
**effective** ou **non assujettie** (règles inchangées). La méthode seule décide : convenu ou reçu, la règle est la même
(la proposition ne lit pas la contre-prestation).

**Portée réelle (validation P16, 2026-12-19)** : le sélecteur filtre déjà par `c.methods.includes(p.method)`
(`vat-code-select.ts:226`) et la proposition par `defaut.methods.contains(methode)` (`vat_lines.rs`) ; la règle neuve ne
change donc que le cas d'un code de vente imposable sans activité **resté valide** en TDFN ou au forfait — un code
d'avant 86-1b, toléré (`ActivityRequired`, `regle_toleree`) —, que 86-4c refuse à la validation. Le filtre ne
remplace pas le contrôle des méthodes ; il le complète pour ce cas. *(Précision P17 : cela ne vaut que pour la vente
sans activité. La clause du chiffre 205 change, elle, le cas courant : le code `OPTION` du jeu suisse est valide pour
les trois méthodes (`TOUTES`, `crates/kesh-core/src/accounting/vat_codes.rs:611-618`), si bien que le contrôle des
méthodes le laisse passer en TDFN et au forfait sur toute installation existante, tant que la réinstallation de 86-4c ne
l'a pas corrigé.)*

**Rang « article » (précision P16)** : `offert_a_la_methode` ne s'applique aujourd'hui qu'aux rangs « compte » et
« équivalence » (`vat_lines.rs:347`) ; le rang « article » (`article.methods.contains(methode)` et la fermeture `admis`
passée à `equivalent_pour_la_methode`, `vat_lines.rs:321`, qui ne lit que le genre) n'y est pas soumis. La règle neuve
s'y ajoute donc **explicitement** : condition sur l'article lui-même, et fermeture des équivalences de l'article qui
l'inclut — sans quoi l'article, ou son équivalent, resterait proposé. Les tests « article vente imposable sans activité
→ son équivalent, `Article` » et « équivalent lui-même sans activité → `AUCUNE` » le gardent ; de même pour la clause du
chiffre 205 (précision P17) : « article vente à option en TDFN → son équivalent valide pour la méthode, `Article` ;
sans équivalent → rang suivant (défaut du compte) ».

**Réalisation** (serveur) : une fonction pure neuve dans `vat_lines_documents.rs`, à côté d'`offert_a_la_methode`, par
exemple `vente_offerte_a_la_methode(c: &CodeLu, a_une_activite: bool, methode: VatMethod) -> bool` (`!(methode
.impot_au_decompte() && ((vente_imposable(c.kind, c.form_box) && !a_une_activite) || (c.kind == VatCodeKind::Sale
&& c.form_box == Some(vat_form::CHIFFRE_OPTION))))` — les deux cas, précision P17), appelée par `proposer_code` à côté
d'`offert_a_la_methode`. L'activité se lit sur l'entité `VatCode` **dans la lecture existante** (`lus` de
`proposer_code_du_defaut`, `kesh-db/src/repositories/vat_lines.rs:510` ; `CodesLus` du recodage) ; elle entre dans
`EntreeProposition` par un champ neuf (les identifiants des codes lus qui portent une activité, ou équivalent choisi à
T0 ; au recodage, `CodesLus` (`vat_recoding.rs:284`) ne porte que des `CodeLu` : `lire_codes` lit l'entité `VatCode`
et en tire les identifiants à activité, dans un champ neuf de `CodesLus`). Le prédicat `vente_imposable` : si 86-3 est
développée la première, elle **crée la fonction** (`vat_codes.rs`) et l'appelle ; le remplacement de la variable locale
de `valider_code` (`:459`) et de `regle_toleree` reste l'AC-1 de 86-4c (une seule définition à l'arrivée des deux).
**Aucun champ neuf sur `CodeLu`** (C-3-1, C-4c-1 de 86-4c), aucune seconde lecture par code. La forme exacte
(champ, signature de la fermeture `admis`) se choisit à T0 et s'écrit au Change Log ; les huit constructions
d'`EntreeProposition` (`grep -rn "EntreeProposition {" crates`, deux en production, six en tests, relevé du 2026-12-19)
se recomptent à T0.

**Tests** (écrits avant le code ; chacun rougit sans lui) :
- `kesh-core` (`vat_lines_tests.rs`, `vat_lines_documents_tests.rs`) : la fonction pure (TDFN et forfait × vente
  imposable avec et sans activité × exportation 220 × vente 205 × effective) ; `proposer_code` en TDFN puis au taux
  forfaitaire : **défaut vente à option (chiffre 205) → non proposé** (équivalent valide pour la méthode → l'équivalent ;
  sinon `AUCUNE`), 205 **proposé en effective** ; défaut vente imposable sans activité, sans équivalent → `AUCUNE` ; même défaut, équivalent code
  d'activité → l'équivalent, `Equivalence` ; équivalent lui-même sans activité → `AUCUNE` ; défaut exportation 220
  valide pour la méthode → le défaut, `Compte` ; article vente imposable sans activité → son équivalent, `Article` ;
  saisi sans activité → rendu ; même défaut en effective → `Compte` ; non assujettie → inchangé.
- `kesh-api` (`journal_entries_vat_e2e.rs`, neuf `proposition_vente_imposable_sans_activite_en_tdfn`) : `GET
  /api/v1/vat-codes/proposal` à une date en effective → le code, `source: "account"` ; à une date en TDFN, défaut
  vente imposable valide en TDFN sans activité → `vatCodeId: null` ; puis le même code reçoit une activité →
  `{ vatCodeId: <ce code>, source: "account" }`. **Montage (relevé du 2026-12-19, validation P16)** : depuis 86-1b, la
  route refuse un code de vente imposable sans activité valide en TDFN ou au forfait (`ActivityRequired`,
  `vat_codes.rs:469` ; seule tolérance, `regle_toleree`, `routes/vat_codes.rs:520`, pour un code qui l'était déjà) ; le
  cas visé est donc celui d'un **code d'avant 86-1b**, qu'aucune route ne crée plus. Le test le monte **par le dépôt ou
  le SQL** (patron de C-4c-7 de 86-4c : `vat_codes.methods` posé à effective et TDFN, `activity_id` NULL), non par la
  route. Et un code d'activité exclut la méthode effective (`ActivityMethods`) : la pose de l'activité (`UPDATE
  vat_codes SET activity_id = …, methods` sans effective, ou la route de 86-1b) vient **après** la vérification en
  effective, qu'elle rendrait fausse. La même remarque vaut pour les tests existants à remonter (ci-dessous) : un
  code de test valide en TDFN **avec** activité se pose par le dépôt ou le SQL, jamais par un `POST` de la route.
- Vitest (`vat-code-select.test.ts`) : `codeOffertALaMethode` et `optionsDuSelecteur` en `net_tax_rate` et `flat_rate`
  — vente imposable sans activité absente des offerts, avec `activityId` présente et exportation 220 présentes, **vente
  à option 205 absente des offerts en TDFN et au forfait, présente en `effective`** ; en `effective` et en `null` présente ; garde d'égalité `expect(CHIFFRE_OPTION).toBe(205)` (patron de `CHIFFRE_DIMINUTIONS`, `vat-code-select.test.ts:476`) ; la même valeur en `stored` reste affichée dans le groupe des
  valeurs gardées.
- **Tests existants à remonter** (relevé du 2026-12-19, à recompter à T0) : ceux qui attendent en TDFN la proposition
  d'une vente imposable sans activité rougissent par construction — `vat_lines_tests.rs:239`
  (`le_defaut_inactif_ou_non_valide_cede_a_son_equivalent`, équivalent `Sale`/`normal` en TDFN) et
  `vat_recoding_e2e.rs:841` (`proposition_par_equivalence_en_tdfn`, code « VT » sans activité) au moins ; inventaire à
  T0 par `grep -rln "proposer_code\|vat-codes/proposal\|\"proposal\"" crates/kesh-api/tests crates/kesh-core/src
  crates/kesh-db/src` et, à l'écran, `grep -rn "net_tax_rate\|flat_rate" frontend/src/lib/features/vat-codes/*.test.ts`.
  Chacun se remonte avec un **code d'activité** (patron de l'AC-1, ou `activity_id` posé par la route de 86-1b), jamais
  en affaiblissant l'assertion ; la liste va au Change Log.

### B. Les avertissements de saisie

**AC-4 — Règle pure (`kesh-core`).** Une fonction pure neuve dans `crates/kesh-core/src/accounting/vat_lines.rs`
(après `controler_lignes`) :

```rust
/// Le taux net d'une activité pour une année, tel que la saisie le lit (`vat_net_rates`, 86-1a).
pub struct TauxNetLu { pub method: VatMethod, pub own_rate: bool }

/// Story 86-3 (AC-4) — les avertissements de taux net d'une écriture codée.
pub fn avertissements_taux_net_des_lignes(
    lignes: &[LigneACoder],
    statut: &StatutTva,
    activite_du_code: &HashMap<i64, i64>,           // code_id → activity_id (codes d'activité seulement)
    taux_nets: &HashMap<i64, TauxNetLu>,            // activity_id → taux net de l'année de la date
) -> Vec<AvertissementTva>
```

- Rien si le statut n'est pas `Assujetti` ou si la méthode de l'année n'est ni `NetTaxRate` ni `FlatRate` — test écrit
  par le prédicat `VatMethod::impot_au_decompte` (C-3-23), jamais par un `matches!` de plus. L'année des
  avertissements est `reglage.year` du statut (`StatutTva::Assujetti { reglage, .. }`, `ReglageAnnee.year`,
  `crates/kesh-core/src/accounting/vat_settings.rs:326-328`) : aucun paramètre d'année de plus.
- Sinon, **par groupe** (numéro croissant) dont le code est un code d'activité et qui porte au moins une ligne de rôle
  `base` : si `taux_nets` n'a pas l'activité → `VAT_NET_RATE_MISSING` ; si elle y est avec une `method` différente de
  celle de l'année → `VAT_NET_RATE_METHOD_MISMATCH`. Un avertissement par groupe, rang = **première ligne `base`** du
  groupe (C-3-3).
- Variantes neuves de `CodeAvertissementTva` (après les trois existantes, dont `PurchaseCodeOnRevenue` de 85-8a1) : `NetRateMissing` (`"VAT_NET_RATE_MISSING"`), `NetRateMethodMismatch`
  (`"VAT_NET_RATE_METHOD_MISMATCH"`). Champs neufs de `AvertissementTva` : `activite: Option<i64>` (l'activité),
  `annee: Option<i32>` (l'année de la date), `methode_du_taux: Option<VatMethod>` (pour le second). Les sites qui
  construisent `AvertissementTva` aujourd'hui posent `None` (inventaire au Change Log, par
  `grep -rn "AvertissementTva {" crates`).
- La fonction ne lit **aucun nom de code** : seulement `activite_du_code` et la méthode (règle « générique »).
- `CodeLu` ne reçoit **pas** d'`activity_id` : ni 86-1a ni 86-1b ne l'ajoutent, et cette story non plus (C-3-1) ;
  `activite_du_code` se construit depuis les `VatCode` lus (`VatCode.activity_id`, 86-1a AC-11).
- **Le désaccord de méthode se juge par la fonction de 86-1a** : `vat_activities::avertissements_taux_net(method,
  Some(méthode de l'année))` (86-1a, AC-10 : le taux est d'une autre méthode que l'année) est appelée telle quelle, et la
  fonction de cette story pose `VAT_NET_RATE_METHOD_MISMATCH` quand elle rend un avertissement — aucune seconde
  comparaison de méthodes (C-3-21). **Nom** : `avertissements_taux_net_des_lignes`, distinct de celui de 86-1a (même
  crate, même répertoire `accounting/`, autre signature : un seul nom pour deux fonctions ferait confondre leurs
  appelants).

Tests unitaires (dans `vat_lines_tests.rs`, tests d'abord) : TDFN sans taux → un `MISSING` au rang de la première base ;
taux `flat_rate` en année TDFN → `METHOD_MISMATCH` ; taux présent, bonne méthode → rien ; méthode effective → rien
(même avec un taux absent) ; non assujetti → rien ; code non d'activité → rien ; deux bases du même groupe → un seul
avertissement ; deux groupes de deux activités sans taux → deux avertissements, dans l'ordre des groupes ; groupe de la
seule ligne `tax` d'un code étranger (admise en TDFN, `vat_lines.rs:628-637`) → rien (pas de ligne `base` d'activité).

**AC-5 — Dans la transaction de l'écriture (`kesh-db`).** `controler_tva_in_tx`
(`kesh-db/src/repositories/vat_lines.rs:179`) : après `core_vat_lines::controler_lignes` **réussi**, si le statut est
assujetti en `net_tax_rate` ou `flat_rate` (`impot_au_decompte`, C-3-23), lire l'activité des codes lus (`VatCode.activity_id`, 86-1a AC-11) et, s'il y a
au moins un code d'activité, les taux nets de ces activités pour **l'année civile de la date**, par la fonction de dépôt
`vat_lines::lire_taux_nets_in_tx(conn, company_id, annee, &activites) -> Result<HashMap<i64, TauxNetLu>, DbError>`
(**seule** lecture des taux nets de la saisie : un appel à `vat_net_rates::list_for_company_year`, 86-1a AC-13, une
requête, non verrouillante, dans la transaction, filtrée sur ces activités ; la méthode se lit par `VatNetRate::method()`,
une valeur illisible est un `DbError::Invariant`) ; puis ajouter `avertissements_taux_net_des_lignes(…)` **après**
les avertissements base × taux. **Aucune lecture neuve** hors de ce cas (une écriture d'une année en effective ne lit
rien de plus : test qui le garde par le compte des requêtes n'est pas exigé ; la condition est écrite et une mutation
la vise, § Mutations). Effets, sans autre geste :

- `POST` et `PUT /api/v1/journal-entries` rendent les avertissements neufs dans `warnings` ;
- l'audit de l'écriture porte `vatWarnings` (principe 5 ; `with_vat_warnings` inchangé) ;
- le geste « attributs de ligne » (`line_attributes.rs:711`) les rend de même.

Tests e2e (`journal_entries_vat_e2e.rs`) : écriture TDFN, code d'activité, aucun taux net → `201` avec
`warnings: [{ code: "VAT_NET_RATE_MISSING", line: 1, group: 1, activityId, year }]` et l'entrée d'audit
`journal_entry.created` porte la même clé `vatWarnings` ; après `PUT /vat-activities/{id}/net-rates/{year}` (86-1b, AC-4),
la même écriture modifiée → aucun avertissement ; taux posé en `flat_rate` sur une année TDFN (86-1a et 86-1b l'admettent et l'avertissent : C-1-10) → `VAT_NET_RATE_METHOD_MISMATCH` avec `rateMethod`.

**AC-6 — À l'assistant de TVA.** `POST /api/v1/journal-entries/vat-assistant`
(`crates/kesh-api/src/routes/journal_entries.rs:1626`) : en TDFN ou au taux forfaitaire, les lignes proposées par
l'assistant reçoivent les mêmes avertissements (`warnings`), par **les deux mêmes fonctions** que l'AC-5
(`vat_lines::lire_taux_nets_in_tx`, puis `avertissements_taux_net_des_lignes`) — jamais une seconde lecture des taux
nets écrite à côté.

⚠️ **Le handler a déjà fermé sa transaction** : `tx.rollback()` (`journal_entries.rs:1575`) précède l'appel du cœur
(`:1626`), et `code_lu(&c)` (`:1543`, `:1555`) jette l'`activity_id` du `VatCode`. Une fonction de dépôt prenant `tx`
à ce point est donc inécrivable. Le geste : à l'étape 2 du handler (le code et le taux légal se lisent dans la
transaction ouverte), garder `activity_id` du code retenu à côté de `(id, CodeLu)`, et — si le statut est assujetti en
`NetTaxRate` ou `FlatRate` (`impot_au_decompte`) et que le code porte une activité — appeler `lire_taux_nets_in_tx(&mut *tx, company_id,
année de la date, &[activité])` **avant** le `rollback` ; après `controler_lignes`, appeler la fonction pure avec ce
résultat. Aucune lecture ne se fait hors de ce cas (méthode effective, société non assujettie, code sans activité).
Tests e2e dans `journal_entries_vat_assistant_e2e.rs` : TDFN sans taux → `warnings` porte `VAT_NET_RATE_MISSING` ;
avec taux → aucun ; année en effective → aucun.

**AC-7 — Forme JSON.** `avertissement_json` (`kesh-db/src/repositories/vat_lines.rs:560`, trois bras depuis 85-8a1 ; `PurchaseCodeOnRevenue` rend `{ code, line, group }`) :

- `{ "code": "VAT_NET_RATE_MISSING", "line", "group", "activityId", "year" }` ;
- `{ "code": "VAT_NET_RATE_METHOD_MISMATCH", "line", "group", "activityId", "year", "rateMethod" }`
  (`rateMethod` = `net_tax_rate` ou `flat_rate`).

Le `match` reste **exhaustif** (pas de bras `_`), pour qu'une variante future force sa forme. Test unitaire de la
forme exacte.

### C. Les parts des activités

**AC-8 — Le recodage en TDFN propose le code d'activité.** Test e2e neuf dans `crates/kesh-api/tests/vat_recoding_e2e.rs`
(`recodage_propose_le_code_d_activite_en_tdfn`), sur le modèle de `proposition_par_equivalence_en_tdfn` (`:841`) mais
avec un code d'activité créé par les routes de 86-1b : la liste rend `{ vatCodeId: <code d'activité>, source: "equivalence" }` et
l'application pose le code en rôle `base`, sans ligne de TVA. Aucun changement de code de production.

**AC-9 — Calcul pur (`kesh-core`).** Module neuf `crates/kesh-core/src/accounting/vat_activity_shares.rs` (déclaré dans
`accounting/mod.rs`), sans I/O. *(Récrit le 2026-12-17 par la décision Q-3-1 du décideur TVA : base élargie aux
exportations et prestations exonérées dont le lieu est en Suisse, tableau sur trois années civiles, deux avertissements
sur trois années consécutives seulement, année en cours jamais comptée ; remplace la règle « une année au-delà du
seuil » et la base « activités seules » des rédactions précédentes.)*

```rust
/// La nature d'une ligne de la base des parts (décisions Q-3-1, Q-3-8, Q-3-9).
pub enum NatureDeLigne {
    Activite,                // ligne d'un code d'activité : `activity_id = Some(a)`, toujours
    Exoneree,                // code de vente au chiffre 220 : `Some(a)` = rattachée à `a` (champ de 86-3b), `None` = non ventilée
    ProcedureDeDeclaration,  // code au chiffre 225 : `activity_id = None`, toujours
}
/// Une ligne `base` qui entre au chiffre d'affaires de l'année (base des parts).
pub struct LigneDActivite {
    pub nature: NatureDeLigne,
    pub activity_id: Option<i64>,
    pub annee: i32, pub debit: Decimal, pub credit: Decimal,
}
/// `close` : l'année est terminée au jour de Zurich (31.12 passé) ; posé par l'appelant (AC-10, AC-11).
pub struct AnneeDActivites { pub annee: i32, pub methode: Option<VatMethod>, pub close: bool }   // None = non réglée
pub struct TauxDeLAnnee { pub activity_id: i64, pub method: VatMethod, pub own_rate: bool, pub rate: Decimal } // `rate` : valeur du taux net (règle 6, C-3-32)

pub struct TotalDeLAnnee {
    pub annee: i32,
    pub methode: Option<VatMethod>,
    pub close: bool,
    pub comptee: bool,                 // l'année compte dans la chaîne des trois années (règle 4)
    pub chiffre_activites: Decimal,    // Σ des lignes `Activite`, TVA comprise
    pub chiffre_exonere: Decimal,      // Σ (crédit − débit) de toutes les lignes `Exoneree` (chiffre 220)
    pub chiffre_exonere_non_ventile: Decimal, // Σ des lignes `Exoneree` sans activité
    pub chiffre_procedure_declaration: Decimal, // Σ des lignes `ProcedureDeDeclaration` (chiffre 225)
    pub total: Decimal,                // chiffre_activites + chiffre_exonere + chiffre_procedure_declaration
}
pub struct PartDUneAnnee { pub annee: i32, pub chiffre: Decimal, pub part_pct: Option<Decimal> } // None si total ≤ 0
pub struct PartDActivite {
    pub activity_id: i64,
    pub par_annee: Vec<PartDUneAnnee>, // une entrée par année du tableau, dans l'ordre de `annees_du_tableau`
    pub taux: Option<TauxDeLAnnee>,    // taux net de l'année demandée
}
pub enum AvertissementDePart {
    DepassementRegulier { activity_id: i64, premiere: i32, derniere: i32, des: i32 }, // VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD
    TauxCaduc { activity_id: i64, premiere: i32, derniere: i32, caduc_des: i32 },     // VAT_NET_RATE_LAPSED
}
pub struct PartsDeLAnnee {
    pub annee: i32,
    pub annees_du_tableau: Vec<TotalDeLAnnee>,   // E−N+1 … Y (règle 4), ordre croissant
    pub parts: Vec<PartDActivite>,
    pub avertissements: Vec<AvertissementDePart>,
}

pub fn calculer_parts(
    annee: i32,
    annees: &[AnneeDActivites],        // les années Y−N … Y (N = PERIODES_AVANT_CADUCITE), méthode et `close`
    lignes: &[LigneDActivite],         // lignes `base` de ces années : codes d'activité, codes de vente aux chiffres 220 et 225
    taux: &[TauxDeLAnnee],             // taux nets de l'année demandée
    activites: &[i64],                 // activités à lister même sans chiffre (actives, ou portant un taux de l'année) ; `calculer_parts` liste en plus toute activité qui porte une ligne (`Activite` ou `Exoneree` rattachée), inactive comprise
) -> PartsDeLAnnee
```

Règles (chacune testée) :

1. **Chiffre d'une activité, d'une année** = Σ (crédit − débit) de ses lignes `Activite` **et de ses lignes
   `Exoneree` rattachées** (`activity_id = Some(a)`, décision Q-3-8 ; le champ est posé par 86-3b) de l'année : une
   diminution au débit le réduit (Q-0-2) ; une contre-passation l'annule (ses lignes sont comptées comme les autres).
   **Chiffre exonéré** de l'année = Σ (crédit − débit) des lignes `base` d'un code de **vente au chiffre 220**
   (exportations, prestations exonérées dont le lieu est en Suisse ; Info TVA 12, ch. 1.3.1, 15.1, 15.3), rattachées
   ou non ; **chiffre exonéré non ventilé** = la même somme sur les seules lignes sans activité. **Chiffre de la
   procédure de déclaration** = Σ (crédit − débit) des lignes `base` d'un code au **chiffre 225** (transferts en
   procédure de déclaration, art. 38 LTVA ; décision Q-3-9), jamais rattachées à une activité. Codes lus par le genre
   et le chiffre, **jamais par leur nom**. **Total** = chiffre des activités + chiffre exonéré + chiffre de la procédure
   de déclaration (décisions Q-3-1, point 2, et Q-3-9 ; C-3-4) — ainsi la somme des chiffres des activités, du chiffre
   exonéré non ventilé et du chiffre de la procédure de déclaration égale le total. **N'entrent pas** au total : les
   prestations **exclues** (chiffre 230, art. 21 LTVA), les prestations dont le lieu est à l'étranger (chiffre 221), les
   ventes à option (205, que l'art. 77 al. 2 OTVA interdit en TDFN : non offerte à la saisie, AC-3b ; *annotation du
   2026-12-19 sur Q-4c-1 retirée : l'interdiction d'opter en TDFN est établie par la recherche Q-3-1*), les diminutions (235, codes valides en effective
   seulement : en TDFN une diminution se code au code d'activité, Q-0-2), le chiffre 280 et les non-contre-prestations
   (900, 910) — liste close, C-3-29, confirmée par le décideur TVA. Tout se compte **TVA comprise** (la ligne d'activité
   porte le montant TVA comprise ; une exportation n'a pas de TVA ; confirmé).
2. **Part** = chiffre / total ; **comparaisons sur les valeurs exactes**, jamais sur la part arrondie :
   « au-delà du seuil » ⇔ `chiffre × 100 > seuil × total` (strict, « dépasse », art. 86 al. 1) ; « sous le seuil » ⇔
   la négation (`≤` : une part d'exactement 10 % ne « dépasse » pas et « ne dépasse plus » ; art. 86 al. 4) (C-3-5).
   Total ≤ 0 : `part_pct = None`, l'activité n'est ni au-delà ni sous le seuil cette année-là.
3. **Aucun avertissement sur une ou deux années** (décision Q-3-1, point 3) : la part d'une seule année, au-delà ou
   sous le seuil, est une information du tableau, jamais un avertissement.
4. **La chaîne des trois années** (`N = PERIODES_AVANT_CADUCITE`) : son année de fin est `E = Y` si l'année demandée
   `Y` est **close**, sinon `E = Y − 1` — **l'année en cours n'est jamais comptée** (sa part n'est pas définitive ;
   C-3-6). Les années de la chaîne sont `E−N+1 … E`. Une année de la chaîne **compte** seulement si elle est close,
   réglée en `NetTaxRate` et de total positif ; une année en `FlatRate` ou en `Effective`, non réglée, non close ou
   sans chiffre **rompt** la chaîne : aucun avertissement. Une activité sans ligne dans une année qui compte y est à
   0 %, donc sous le seuil. L'année d'effet est `E + 1` (« dès le 1.1.N+1 », N étant la dernière des trois années).
   `annees_du_tableau` = `E−N+1 … Y` (trois années, ou quatre quand l'année demandée est en cours : elle s'affiche,
   marquée « non comptée »).
5. **`DepassementRegulier`** (Info TVA 12, ch. 15.4 ; art. 86 al. 1 OTVA) : année demandée `Y` en `NetTaxRate`
   **seulement** (C-0-13, Q-3-5), chaîne complète (règle 4), l'activité **au-delà du seuil dans chacune** des `N`
   années, et son taux de l'année `Y` **absent**, **de méthode autre que `net_tax_rate`**, **ou** `own_rate = false`
   (C-0-8, Q-3-4). `premiere = E−N+1`, `derniere = E`, `des = E + 1`.
6. **`TauxCaduc`** (art. 86 al. 4 OTVA ; Info TVA 12, ch. 15.1) : année demandée en `NetTaxRate` seulement, chaîne
   complète, l'activité **sous le seuil dans chacune** des `N` années, et son taux de l'année `Y` **présent**, de
   méthode `net_tax_rate`, avec `own_rate = true`, **et deux gardes de prudence** (C-3-32, Q-3-10) : (a) **même taux**
   — l'art. 86 al. 3 OTVA additionne les activités au même taux : le chiffre retenu pour la comparaison au seuil est,
   chaque année de la chaîne, la **somme des chiffres de toutes les activités dont le taux net de l'année `Y` a la même
   valeur** (`TauxDeLAnnee.rate`, méthode `net_tax_rate`), l'activité comprise ; la caducité exige que cette somme soit
   sous le seuil dans chacune des `N` années (le taux de l'année `Y` est appliqué aux `N` années — limite écrite au
   manuel) ;
   (b) **chiffre non ventilé, par majorant** (décision Q-3-10 : gardée ; l'avertissement ne paraît que si la caducité
   est certaine) — une exportation **non ventilée** et un transfert en procédure de déclaration n'ont pas d'activité
   (C-3-30), le chiffre de l'activité peut donc être sous-évalué : chaque année de la chaîne, la somme de (a)
   **augmentée du chiffre exonéré non ventilé positif** (`max(chiffre_exonere_non_ventile, 0)`), **du chiffre positif
   de la procédure de déclaration** (`max(chiffre_procedure_declaration, 0)`) — bornés à 0 par le bas pour qu'un solde
   négatif ne retire rien au majorant — **et du chiffre des activités dont le taux de l'année `Y` est inconnu** (absent
   ou de méthode autre que `net_tax_rate`, comme à la règle 5 : elles pourraient avoir le même taux) doit rester sous le
   seuil (même comparaison exacte, règle 2 : exactement le seuil ne « dépasse » pas). Une exportation **rattachée** est
   déjà au chiffre de son activité (règle 1) : elle n'entre au majorant que par la somme (a) ou par les activités sans
   taux, jamais une seconde fois. Ainsi la caducité est certaine quelle que soit l'activité à laquelle appartiendrait le
   chiffre non ventilé et quel que soit le taux des activités sans taux, et un chiffre non ventilé trop faible pour
   changer le verdict ne fait pas taire un avertissement dû ; sans chiffre non ventilé, sans chiffre 225 positif et sans activité de taux inconnu, (b) se confond avec (a).
   `premiere`, `derniere` comme ci-dessus, `caduc_des = E + 1`.
   **Kesh n'applique rien** : le taux reste saisi tel quel ; l'avertissement dit que l'utilisateur doit l'annoncer à
   l'AFC (décision Q-3-1, point 1).
7. **Aucun « second taux »** : ni nombre maximal de taux, ni règle des 50 %, ni proposition d'un taux (art. 85, 87 et
   89 OTVA abrogés ; décision Q-3-1, point 4). Le calcul ne lit ni n'écrit aucun taux autre que ceux de `taux`.
8. **Seuil et `N` lus de `kesh_vat::droit`** (`SEUIL_PART_ACTIVITE_PCT`, `PERIODES_AVANT_CADUCITE`), par une
   conversion unique dans le module (`Decimal::from(SEUIL_PART_ACTIVITE_PCT)` : 86-1a, AC-6, les déclare en `u32` — `10`
   pour-cent entiers et `3` années —, sans centièmes) ; **aucun
   littéral `10` ni `3`** de ces sens dans le module ni dans ses appelants. Un test vérifie l'égalité de la
   conversion avec la constante, non avec un littéral. Les chiffres `220` et `225` et la liste close des chiffres exclus
   (règle 1) se lisent des constantes **existantes** de `kesh_core::accounting::vat_form` (`CHIFFRE_EXONEREES` = 220,
   `CHIFFRE_A_L_ETRANGER`, `CHIFFRE_PROCEDURE_DE_DECLARATION`, `CHIFFRE_EXCLUES`, `CHIFFRE_OPTION`, `CHIFFRE_DIMINUTIONS`,
   `CHIFFRE_DIVERS`, `CHIFFRE_SUBVENTIONS`, `CHIFFRE_AUTRES_FONDS` : `vat_form.rs:64-104`) : **aucune constante
   neuve** ni littéral de ces chiffres (DRY) ; le module documente seulement le motif (Info TVA 12, ch. 1.3.1) — chiffre du
   formulaire, non nom de code.
9. **Ordre** : parts par numéro d'activité croissant (l'appelant passe l'ordre ; le calcul le conserve) ;
   avertissements par activité, puis `DepassementRegulier` avant `TauxCaduc` (une activité ne peut avoir les deux).
10. Règle **générique** : ni nom de code, ni numéro d'activité, ni méthode écrits en dur hors de la variante
   `NetTaxRate` (avertissements annuels) et du prédicat `VatMethod::impot_au_decompte` (calcul des parts, C-3-23).

Tests (tests d'abord, fichier `vat_activity_shares_tests.rs` par `#[path]`, comme `vat_lines_tests.rs`) — bornes de la
décision Q-3-1 nommées une à une :

- **parts** : deux activités 95/5 → parts de chaque année, aucun avertissement ; diminution au débit qui réduit le
  chiffre ; contre-passation qui l'annule ; total nul ou négatif → `None`, rien ; activité inactive avec chiffre →
  listée ;
- **base** : une **exportation** (vente au chiffre 220) **entre** au total et fait passer une activité de 10,5 % à
  moins de 10 % (sonde : sans l'exportation, la même activité est au-delà) ; un **transfert en procédure de
  déclaration** (chiffre 225) **entre** au total de même (sonde : sans lui, l'activité est au-delà ; décision Q-3-9) ;
  une prestation **exclue** (chiffre 230) **n'entre pas** au total (sonde : la part de l'activité ne change pas) ;
  chiffres 221, 205, 235, 280, 900, 910 : n'entrent pas ;
- **exportation rattachée** (décision Q-3-8) : une ligne `Exoneree` avec `activity_id = Some(a)` entre au chiffre de
  `a` **et** au total, et non au chiffre exonéré non ventilé (sonde : la même sans activité → au non ventilé, pas au
  chiffre de `a`) ; une activité à 9 % de ses ventes imposables qui passe au-delà du seuil par ses exportations
  rattachées, trois années closes sans taux propre → `DepassementRegulier` (sonde : non rattachées → rien) ; égalité
  `Σ chiffres des activités + non ventilé + procédure de déclaration = total` vérifiée sur chaque année des tests ;
- **seuil** : **9,99 %** → sous le seuil ; **exactement 10,00 %** → sous le seuil, pas au-delà ; **10,01 %** → au-delà ;
  10,004 % (part arrondie 10,00) → au-delà (comparaison exacte) ;
- **durée** : activité sans taux propre au-delà du seuil **deux** années closes de suite → **rien** ; **trois** →
  `DepassementRegulier`, `des = E + 1` ; taux propre sous le seuil **deux** années → rien ; **trois** → `TauxCaduc` ;
  une seule année au-delà ou sous le seuil → rien ;
- **taux propre** : trois années au-delà **avec** taux propre `net_tax_rate` → rien ; **sans** taux (absent) →
  `DepassementRegulier` ; taux non propre → `DepassementRegulier` ; **taux `flat_rate` propre** en année TDFN → `DepassementRegulier`
  (un taux d'une autre méthode n'est pas le taux TDFN) ; trois années sous le seuil **sans** taux propre → jamais `TauxCaduc` ;
  **même taux** : deux activités de même taux net, chacune sous le seuil trois années mais de somme au-dessus →
  **pas** de `TauxCaduc` (sonde : taux différents → `TauxCaduc`) ; somme sous le seuil chaque année → `TauxCaduc` ;
  **exportation** : trois années sous le seuil, et dans l'une un chiffre exonéré **non ventilé** qui, ajouté à
  l'activité, la porte au-delà du seuil → **pas** de `TauxCaduc` ; le même chiffre exonéré **rattaché à une autre
  activité** de taux différent → `TauxCaduc` (sonde : la caducité devient certaine, décision Q-3-8) ; chiffre non
  ventilé non nul mais trop faible (activité + non ventilé sous le seuil chaque année) → `TauxCaduc` (sonde :
  l'avertissement dû n'est pas tu) ; **borne** : activité + non ventilé exactement égaux au seuil → `TauxCaduc` (un
  centime de plus → pas de `TauxCaduc`) ; **solde non ventilé négatif** (activité seule sous le seuil) → `TauxCaduc`, le
  majorant ne retire rien ; **procédure de déclaration** : un chiffre 225 qui, ajouté à l'activité, la porte au-delà du
  seuil → **pas** de `TauxCaduc` (sonde : sans lui → `TauxCaduc`) ; **taux absent** : une activité sans taux de l'année `Y` (ou d'une autre
  méthode), dont le chiffre ajouté à l'activité jugée la porte au-delà du seuil → **pas** de `TauxCaduc` (sonde : même
  chiffre, taux présent et différent → `TauxCaduc`) ;
- **année en cours** : `Y` non close, `Y−3 … Y−1` au-delà sans taux propre → `DepassementRegulier` avec `des = Y`, et
  `annees_du_tableau` = `Y−3 … Y`, `Y` marquée non comptée ; `Y` non close avec `Y−2`, `Y−1` et `Y` au-delà (mais `Y−3`
  sous) → **rien** (l'année en cours ne complète pas la chaîne) ; `Y` close, `Y−2 … Y` au-delà → `des = Y + 1` ;
- **rupture** : une année effective, au taux forfaitaire, non réglée ou sans chiffre au milieu → rien ;
- **méthode** : **année `FlatRate`**, activité à 30 % sans taux propre trois années → parts rendues, **aucun**
  avertissement, et la même en `NetTaxRate` → `DepassementRegulier` (sonde positive) ;
- **constantes** : égalité de la conversion avec `SEUIL_PART_ACTIVITE_PCT` et `PERIODES_AVANT_CADUCITE`.

**AC-10 — Lecture (`kesh-db`).** Une fonction de dépôt neuve, dans le dépôt des activités de 86-1a (AC-12 ; ou, s'il n'y en a
pas, `crates/kesh-db/src/repositories/vat_activity_shares.rs`) : `lire_parts(conn, company_id, annee,
derniere_annee_close)` (le jour de Zurich n'y entre pas : le service passe `derniere_annee_close` = année du jour de
Zurich − 1, et pose `provisional`, AC-11 ; le dépôt marque `close` = `annee ≤ derniere_annee_close`) qui lit **sur une
seule connexion d'instantané** (`kesh_db::snapshot::ReadSnapshot`, comme `formulaire_tva`, `services/formulaire_tva.rs:15-23`) :

- les réglages des années `Y−N … Y` (`vat_settings::load_for_company_on`, `vat_settings.rs:67`) ;
- les lignes par **`vat_form::lignes_codees_suisses`** du 1.1.`Y−N` au 31.12.`Y` (filtre `CH` déjà dans la requête),
  puis leurs codes par **`vat_codes::find_by_ids_for_company`** (`vat_codes.rs:210` ; `VatCode.activity_id`, 86-1a
  AC-11) — **non** par `vat_form::codes_des_lignes`, qui rend des `CodeDuFormulaire` sans `activity_id` ; ne retenir
  que les lignes de rôle `base` dont le code porte une `activity_id` (`NatureDeLigne::Activite`, `activity_id:
  Some(_)`), est un code de vente au chiffre `CHIFFRE_EXONEREES` (`vat_form.rs:66` ; `Exoneree`, `activity_id: None` —
  86-3b y posera l'activité de la ligne, AC-7 de 86-3b) **ou** au chiffre `CHIFFRE_PROCEDURE_DE_DECLARATION`
  (`vat_form.rs:70` ; `ProcedureDeDeclaration`, `activity_id: None`) — **aucune requête neuve sur
  `journal_entry_lines`** ;
- les taux nets de l'année `Y` (`vat_net_rates::list_for_company_year`, 86-1a AC-13) et les activités de la société
  (`vat_activities::list_by_company`, générique en `Executor` — 86-1a AC-12 —, donc lisible sur l'instantané ;
  recontrôlé à T0) ;

puis appelle `calculer_parts`. Test d'intégration `kesh-db` (`crates/kesh-db/tests/vat_activity_shares_repository.rs`)
sur une base éphémère : lignes de deux sociétés (l'autre société n'entre pas), une ligne d'un code non d'activité hors
chiffres 220 et 225 (n'entre pas), une **exportation** (entre au total, non ventilée), un **transfert au chiffre 225**
(entre au total), une prestation **exclue** (n'entre pas), une ligne datée de `Y−N−1` (n'entre pas), une contre-passation (s'annule), `close` posé d'après
`derniere_annee_close`.

**AC-11 — Route `GET /api/v1/vat-activities/shares?year=AAAA`** (`crates/kesh-api/src/routes/vat_activities.rs`, fichier
de 86-1b, où 86-1b attend cette route — 86-1b, Dépendances) :

- **Tout rôle authentifié, clés d'API comprises, lecture seule**, montée avec les lectures de TVA
  (`crates/kesh-api/src/lib.rs:1484-1560` à `4e93e7a1a` : `vat-codes/proposal` l. 1490, `vat-settings` l. 1496, `vat-returns` à partir de l. 1534) ; **aucun outil MCP** (la liste des routes exposées au serveur MCP ne
  change pas ; vérifié à l'étape 0) ; société de l'appelant seulement (`current_user.company_id`).
- **Par le motif des services** (`crates/kesh-api/src/services/mod.rs`, R1 à R8 : la route lit les lignes des livres) :
  service neuf `crates/kesh-api/src/services/parts_activites.rs` — `acces.exiger(EXIGENCE_PARTS_ACTIVITES)?` en
  **première** instruction (constante nommée à côté du service, `Exigence { role_api: Role::Consultation, portee_mcp:
  None }` : le rôle de la route, et « jamais servi au MCP », ce que dit « aucun outil MCP »), lecture par la `Lecture`
  sur un `ReadSnapshot`, jour de Zurich par `lecture.aujourd_hui()` (d'où `derniere_annee_close` et `provisional`),
  aucune écriture (R4) ; le handler de `routes/`
  ne garde que `annee_du_chemin` et la présentation. R7 : un test de refus (canal MCP, avant toute lecture) et un contrôle
  positif exécuté sur une `Lecture` en lecture seule ; `tests/services_motif.rs` relu à T0 (la route ne trace pas :
  hors table des traces) (C-3-17).
- `year` **requis** : absent, vide ou hors 1000 à 9999 → `400 VALIDATION_ERROR` nommant `year`, par
  `annee_du_chemin` (`vat_settings.rs:321`) ; aucun autre paramètre lu.
- **Coexistence avec `/api/v1/vat-activities/{id}`** (86-1b, AC-4) : le segment statique `shares` ne doit jamais être lu
  comme un identifiant ; un test e2e appelle les deux.
- Réponse `200` pour **toute** année (C-3-9) — forme récrite par la décision Q-3-1 (tableau sur trois années) :

```json
{
  "year": 2026,
  "method": "net_tax_rate",          // effective | net_tax_rate | flat_rate | null (année non réglée)
  "provisional": true,                // est_provisoire(31.12.year, jour de Zurich)
  "thresholdPct": "10.00",
  "periodsBeforeLapse": 3,
  "years": [
    { "year": 2023, "method": "net_tax_rate", "provisional": false, "counted": true,
      "activitiesTurnover": "120000.00", "exemptTurnover": "5000.00", "unallocatedExemptTurnover": "5000.00",
      "notificationProcedureTurnover": "0.00", "total": "125000.00" },
    { "year": 2024, "…": "…" }, { "year": 2025, "…": "…" },
    { "year": 2026, "method": "net_tax_rate", "provisional": true, "counted": false, "…": "…" }
  ],
  "activities": [
    { "activityId": 7, "activityNumber": "12345", "label": "…", "active": true,
      "netRate": { "rate": "6.20", "method": "net_tax_rate", "ownRate": true },
      "shares": [ { "year": 2023, "turnover": "112500.00", "sharePct": "90.00" }, { "year": 2024, "…": "…" } ] }
  ],
  "warnings": [
    { "code": "VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD", "activityId": 8, "firstYear": 2023, "lastYear": 2025,
      "rateRequiredFrom": 2026 },
    { "code": "VAT_NET_RATE_LAPSED", "activityId": 9, "firstYear": 2023, "lastYear": 2025, "lapsedFrom": 2026 }
  ]
}
```

  `years` = `annees_du_tableau` de l'AC-9 (ordre croissant ; `counted` = l'année compte dans la chaîne ;
  `activitiesTurnover`, `exemptTurnover`, `unallocatedExemptTurnover`, `notificationProcedureTurnover`, `total` =
  `chiffre_activites`, `chiffre_exonere`, `chiffre_exonere_non_ventile`, `chiffre_procedure_declaration`, `total` de
  `TotalDeLAnnee`) ; **attention** : `activitiesTurnover` = les seules lignes de code d'activité, alors que `turnover` d'une activité = son chiffre de la règle 1 (exportations rattachées comprises) — la somme des `turnover` n'égale donc pas `activitiesTurnover` quand des exportations sont rattachées ; ce qui s'égale au `total` est Σ `turnover` + `unallocatedExemptTurnover` + `notificationProcedureTurnover` ; `shares` d'une
  activité : une entrée par élément de `years`, même ordre. Montants et parts en chaînes à deux décimales
  (`format_two_decimals`), `sharePct: null` quand le total de l'année n'est pas positif, `netRate: null` sans taux de
  l'année demandée. En effective, `activities` ne liste que les activités demandées par le paramètre `activites` de
  l'AC-9 (sans chiffre, un code d'activité y étant refusé) et `warnings` est vide. **En `flat_rate`**, `activities`
  porte les parts et les taux et `warnings` est vide (C-0-13 ; ex-86-6, AC-17). Les champs `total`, `turnover` et
  `sharePct` **à la racine et au niveau de l'activité** des rédactions précédentes n'existent plus (passés dans `years`
  et `shares`, C-3-31).
- **Aucune écriture, aucune entrée d'audit** (lecture ; C-3-12).
- Tests e2e (`crates/kesh-api/tests/vat_activity_shares_e2e.rs`) : forme exacte ; `year` manquant, `abc`, `999`,
  `10000` → `400` nommant `year` ; société B ne voit rien de A ; rôle Consultation → `200` ; clé d'API → `200` ;
  sans authentification → `401` ; année en effective → `200`, `warnings: []` ; année en `flat_rate`, activité à 30 % sans
  taux propre trois années → `200`, parts, `warnings: []` (et la même en `net_tax_rate` → avertissement : sonde
  positive) ; parts 89/11 avec taux non propre **deux** années closes → `warnings: []`, **trois** années →
  `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` ; taux propre sous le seuil trois années closes → `VAT_NET_RATE_LAPSED` avec
  `lapsedFrom` ; une exportation au chiffre 220 comptée dans `exemptTurnover`, `unallocatedExemptTurnover` et `total` ;
  un transfert au chiffre 225 compté dans `notificationProcedureTurnover` et `total` ; une prestation exclue absente ;
  année demandée en cours : `provisional: true`, `counted: false` pour elle, chaîne sur les trois années précédentes.

**AC-12 — Parts à l'écran des activités.** Sur l'écran *Paramètres → TVA → Activités* de 86-2 (page réservée à
l'Administrateur, `frontend/src/routes/(app)/settings/vat/+page.ts`), **dans la zone que 86-2 a réservée** (86-2,
C-2-13 et D-2 : la zone vide `<div data-testid="vat-activities-shares-slot">` de `VatActivitiesSection`, sous la liste,
**sans prop ni `{#snippet}`** ; 86-3 y monte lui-même `<VatActivitySharesPanel {years} />`, `years` étant déjà une prop de
la section) — **aucune cellule ajoutée aux lignes de la liste de 86-2** (C-2-13 : le
panneau est un tableau à lui ; une cellule par ligne serait du balisage mort), aucune mise en page déplacée ; le montage
dans la zone se relit au code à T0 :

- composant `frontend/src/lib/features/vat-activities/VatActivitySharesPanel.svelte` (répertoire de 86-2), monté dans
  la zone : il porte le **sélecteur d'année** (années réglées de la société, reçues de 86-2 par `years` ; par défaut
  l'année de `todayLocal()` — `$lib/shared/utils/local-date`, comme `features/vat-settings/VatSettingsScreen.svelte:93` — si elle est
  réglée, sinon la plus récente), le badge « provisoire » quand `provisional`, le chargement de `GET …/shares` et ses
  états ;
- **son propre tableau**, une ligne par activité de la réponse (`activities`, dans l'ordre de la réponse),
  `data-testid="vat-activity-shares-row-<activityId>"`, et **une colonne par année de `years`** (trois années, ou quatre
  quand l'année demandée est en cours — décision Q-3-1, point 2 ; AC-9 règle 4) : en tête de colonne l'année (en
  chaîne, jamais groupée), et la mention « en cours, non comptée » quand `counted` est faux et `provisional` vrai ;
  dans chaque cellule le chiffre d'affaires TVA comprise de l'activité (`formatSwissAmount(new Big(v))`,
  `$lib/shared/utils/amount-format.ts:25` — réexportée par `journal-entries/balance.ts:231` —, comme
  `vat-recoding.ts:540`, rendue par le composant `Amount` (`$lib/components/ui/amount`), à droite) et sa part (`—` si
  `null`). Colonnes fixes : numéro et libellé (`activityNumber`, `label`, **lus de la réponse**, aucune seconde lecture
  des activités), marque « inactive » si `active: false`, taux net de l'année demandée et « propre » / « autre
  activité » / « aucun taux ». Sous les lignes d'activités, trois lignes de pied, par année : « Exportations et
  prestations exonérées non ventilées par activité » (`unallocatedExemptTurnover` ; décision Q-3-8 — tant que le champ
  de 86-3b n'est pas renseigné, toutes les exportations y sont), « Transferts en procédure de déclaration »
  (`notificationProcedureTurnover` ; décision Q-3-9) et « Total » (`total`) ; la colonne d'une année se somme au total. Part et taux **à la forme des
  taux de l'écran** (C-3-24) : le **nombre** par `formatSwissRate(valeur, locale)` (`frontend/src/lib/shared/utils/amount-format.ts:76`, nombre seul : « 6,2 » en `fr-CH`, « 6.2 » ailleurs), le **« % » par le gabarit** de chaque locale (`{ $x } %` dans les quatre locales, espace ordinaire, C-0-30 révisé ; *corrigé le 2026-12-21, revue d'intégration de 86-3, LOW-3 : la fiche disait `{ $x }%` en `it-CH` et `en-CH`*), règle livrée par 85-4b (AC-18) et gardée par `frontend/src/lib/shared/ecriture-des-taux.test.ts` (aucune espace insécable, l. 83) — le taux net par `libelleTaux(rate, locale)`
  (`features/vat-rates/vat-rates-at-date.svelte.ts:119`, clé `common-vat-rate`), la part par la clé neuve
  `vat-activities-shares-share = { $share } %` (même forme, avec l'espace, en `it-CH` et en `en-CH`, comme le code) qui reçoit `formatSwissRate(sharePct,
  locale)` et entre à l'`INVENTAIRE` de `ecriture-des-taux.test.ts` ; **jamais un « % » écrit dans le code**, ni
  espace insécable, ni seconde mise en forme). Au-dessus du tableau, une phrase d'information (clé
  `vat-activities-shares-info`) : « Parts pour information. Le taux net de chaque activité est celui que l'AFC a
  autorisé : Kesh ne l'ajoute, ne le retire ni ne le modifie jamais de lui-même. » (décision Q-3-1, point 1) ;
- sous le tableau, les avertissements, **un par ligne** — il n'y en a que dans les deux cas de la décision Q-3-1
  (point 3), jamais pour une ou deux années —, texte qui nomme l'activité (numéro et libellé lus de la réponse par
  `activityId` : toute activité d'un avertissement y figure — au-delà du seuil elle a un chiffre, caduque elle a un taux
  de l'année, AC-9), les trois années, la règle et **ce que l'utilisateur doit faire**. Rendu `fr-CH` (exemples) :
  `VAT_NET_RATE_LAPSED` — « L'activité 12345 Conseil n'a pas dépassé 10 % de votre chiffre d'affaires pendant 3 années
  civiles de suite (2023 à 2025) : son taux propre n'est plus autorisé dès le 1.1.2026 (art. 86 al. 4 OTVA). Vous devez
  l'annoncer à l'AFC ; Kesh ne modifie pas vos taux. » ; `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` — « L'activité 12345
  Conseil a dépassé 10 % de votre chiffre d'affaires pendant 3 années civiles de suite (2023 à 2025) sans taux propre :
  vous devez demander ce taux dans votre décompte dès le 1.1.2026 (art. 86 al. 1 OTVA ; Info TVA 12, ch. 15.4). ». **Jamais
  la formule « vous avez le droit »** (décision Q-3-1, point 3). Le seuil, le nombre de périodes et les années **lus de
  la réponse** (`thresholdPct`, `periodsBeforeLapse`, `firstYear`, `lastYear`, `lapsedFrom` / `rateRequiredFrom`),
  jamais écrits en dur — ni dans le code, ni dans les catalogues : les textes portent les variables `{ $threshold }`
  (rendue par `formatSwissRate`, « 10 », le « % » étant écrit dans le texte du catalogue selon la locale : « 10 % » en
  `fr-CH`, « 10% » en `it-CH` ; clés à l'`INVENTAIRE` de `ecriture-des-taux.test.ts`), `{ $periods }`, `{ $first }`,
  `{ $last }` et `{ $from }` (années passées **en chaîne**, jamais groupées : « 2026 », non « 2 026 »), les exemples
  ci-dessus n'étant que le rendu ;
- **le texte d'un avertissement annuel se construit hors du composant** (reprise 86-5b P1) : une fonction pure
  exportée `vatActivityWarningText(w, activite, reponse, locale)` de `vat-activities-labels.ts` (à côté de la table et
  de `warningText` de 86-2), qui prend l'avertissement (`firstYear`, `lastYear`, `lapsedFrom` ou `rateRequiredFrom`),
  l'activité de la réponse (`activityNumber`, `label`), `thresholdPct` et `periodsBeforeLapse` de la réponse, et rend
  la phrase — **une seule variante par code** (« dès le 1.1.<année> » vaut pour une date passée comme à venir : la
  comparaison de `year` et de `lapsedFrom` des rédactions précédentes disparaît) ; le panneau l'appelle sans rien
  écrire de plus, et le formulaire de la période (86-5b, AC-9 (b)) l'appelle avec la même réponse, sans second
  libellé. Test Vitest dans `vat-activities-labels.test.ts` (les deux codes, avec activité résolue, seuil « 10 » et
  « 10,5 » rendus « 10 % » et « 10,5 % » en `fr-CH`, espace ordinaire, « 10.5% » en `it-CH` ; les années rendues
  « 2023 », « 2025 », « 2026 » ; **aucun texte rendu, dans aucune locale, ne contient « avez le droit », « haben das
  Recht », « ha il diritto », « have the right »**) ; `getVatActivityShares` est exporté de `vat-activities.api.ts` pour
  le même réemploi ;
- année en effective ou non réglée : une phrase « Les parts ne se calculent qu'en TDFN ou au taux forfaitaire. »,
  aucun tableau ; année **au taux forfaitaire** : le tableau des parts, avec la phrase « Les avertissements de caducité
  et de dépassement régulier (art. 86 OTVA) ne valent que pour la TDFN. » (C-0-13 ; sans « 10 % » littéral : la rédaction
  précédente en écrivait un, contre l'AC-15) ;
- erreur de chargement : message et bouton *Réessayer* (patron des écrans de TVA ; charte TA7) ;
- **charte d'interface** (C-3-27) : titre du panneau en `<h2>` (AC8), tableau par `ui/table`, montants par `Amount`,
  sélecteur d'année par le `Select` commun (FO8), chargement « Chargement… » (TA6), activité inactive par `StatusBadge`
  (TA12).

**Règle d'interface du 10.12 (C-0-22), classement de ce que la story prescrit à l'écran** (C-3-25) : le panneau des
parts est une **section de la page** *Paramètres → TVA → Activités*, non une fenêtre ; il porte **un seul champ**
(le sélecteur d'année) et n'est pas un formulaire d'écriture ; **aucun dialogue, aucune fenêtre de création ni de
confirmation** n'est prescrit par la story (les avertissements de saisie sont des notifications, AC-14 ; les avertissements
annuels, des lignes de texte du panneau). Aucune fiche à historique : pas de page entière à prévoir. Rien à corriger,
et un dialogue ajouté plus tard à la story se classerait avant d'être écrit.

Client `getVatActivityShares(year)` dans `vat-activities.api.ts` et types dans `vat-activities.types.ts` (fichiers de
86-2, aucun second client). Textes des avertissements annuels : **les deux entrées neuves**
(`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`) s'ajoutent à la table `VAT_ACTIVITIES_WARNING_LABELS` de
86-2 (`vat-activities-labels.ts`, forme G28 : une entrée par ligne, clé littérale, aucun commentaire dans le bloc) —
**pas une seconde table** ; `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH`, avertissements de **saisie**,
vont à `VAT_ENTRY_WARNING_LABELS` (AC-13).

**AC-13 — Avertissements de saisie à l'écran.** `VAT_ENTRY_WARNING_LABELS` (`vat-entry-warnings.ts:21`, trois entrées depuis 85-8a1) reçoit **trois**
entrées (`net-rate-missing`, `net-rate-missing-other` — le gabarit sans chemin de la règle VO7 ci-dessous —, `net-rate-method-mismatch`) ; le texte nomme la ligne du formulaire, l'année et
l'activité **quand elle est connue** (C-3-16). `vatWarningText(w, rangs, parId?)` (aujourd'hui `vatWarningText(w, sentIndexes)`, `vat-entry-warnings.ts:43`) reçoit, en troisième paramètre
facultatif, la résolution d'un `activityId` par le **magasin des activités de 86-2** (`ActivitesDeLaSociete.parId(id)`, rendant `{ activityNumber, label }` ou `undefined`,
`vat-activities/vat-activities-store.svelte.ts`, 86-2 C-2-4 et D-2 ; `GET /vat-activities` est ouvert à tout rôle,
86-1b AC-4) ; la fonction reste pure et ne charge rien. Activité résolue : « Ligne 1 : l'activité 12345 Conseil n'a
pas de taux net pour 2026 (à saisir sous Paramètres → TVA → Activités) » ; « Ligne 1 : le taux net 2026 de l'activité
12345 Conseil est de la méthode Taux forfaitaire, qui n'est pas celle de l'année » (`rateMethod` par
`vatMethodLabel`, `$lib/shared/utils/vat-method-label.ts:31`). Non résolue (magasin non chargé, en erreur, activité
absente, ou site sans résolveur) : « l'activité de ce code » à la place du numéro et du libellé, sans erreur. Type
`VatEntryWarning` (`journal-entries.types.ts:67`) élargi des champs facultatifs `activityId`, `year`, `rateMethod`.
**VO7 (Q-3-7, décision du mainteneur du 2026-12-17)** : le texte de `net-rate-missing` dit le problème et aide à le résoudre. Pour un **Administrateur** il donne le **chemin du menu** « Paramètres → TVA → Activités » ; pour tout **autre rôle** (qui n'a pas accès à l'écran) il dit « demandez à l'administrateur de saisir le taux net de l'activité », sans chemin. Deux gabarits donc (`net-rate-missing`, `net-rate-missing-other`), choisis par un quatrième paramètre facultatif de `vatWarningText`, `peutAllerAuxActivites: boolean` (rôle lu au site d'appel, défaut `false` = la phrase sans chemin). Détails du rendu à l'AC-14.
**Un seul site de texte** : `vatWarningText`, par lequel passent **tous** les affichages
(`grep -rn "vatWarningText" frontend/src`) — avec le résolveur : les notifications de `JournalEntryForm.svelte:1183`
et de `routes/(app)/journal-entries/[id]/+page.svelte:508`, la liste de l'assistant (`journal-entries/vat-assistant.ts:424`,
`journal-entries/VatAssistant.svelte:708`), où le magasin est déjà chargé par `VatCodeSelect` dès qu'un code d'activité figure dans
ses options (86-2 C-2-4 ; aucun chargement neuf) ; sans résolveur (repli) : le compte rendu d'acceptation des
prestataires et du rapprochement (`provider/VatAcceptWarnings.svelte:27`, Story 82-5b, qui reçoit les deux codes
neufs : § Contexte) et le recodage (`vat-recoding.ts:575`, qui ne les reçoit pas : C-3-2). Tests Vitest dans
`vat-entry-warnings.test.ts` (avec et sans résolveur, activité introuvable).

**AC-14 — Les parts ne s'affichent pas au formulaire d'écriture ; l'avertissement du taux manquant dit où aller** (C-3-8,
C-3-16) : seul l'avertissement de ligne de l'AC-13 y paraît, comme les deux existants. **Règle VO7** (Q-3-7,
décision du mainteneur du 2026-12-17 : un rôle ne voit pas ce qu'il ne peut faire) : là où l'écran le permet — **la seule ligne de texte de la saisie est la liste de l'assistant**
(`vat-assistant.ts:424`, `VatAssistant.svelte:708`, rendue par Svelte) ; le formulaire d'écriture et la page de l'écriture
emploient des notifications (`toast.warning`, `JournalEntryForm.svelte:1183`, `[id]/+page.svelte:508`), le compte rendu
d'acceptation et le recodage des lignes de texte sans résolveur (AC-13) —, le chemin « Paramètres → TVA → Activités » s'affiche **avec ses noms cliquables**
(« Paramètres » → `/settings`, « TVA » → `/settings/vat`, « Activités » → la section de cet écran ; ancre fixée à T0 sur la
section de 86-2) ; dans une **notification sans lien** (`toast.warning(texte)`, donc au formulaire d'écriture et à la page de l'écriture) le chemin reste **en texte**, mots du menu. Le rendu cliquable se fait par segments (texte, lien) construits à côté de `vatWarningText`, qui reste la **seule source** des gabarits (pas de second texte) ; la forme exacte est un choix de T0, écrit au Change Log. Pour un
rôle sans accès à l'écran (non Administrateur), ni chemin ni lien : « demandez à l'administrateur de saisir le taux net de
l'activité » (AC-13). Tests Vitest : le texte de `net-rate-missing` nomme « Paramètres → TVA → Activités » pour l'Administrateur, et
`net-rate-missing-other` ne le nomme pas ; la ligne de texte de la liste de l'assistant porte trois liens aux bonnes cibles ; la notification n'en porte aucun.

**AC-14b — Un prédicat de méthode commun à l'écran d'écriture** (reprise 86-4b P1 ; C-3-26, Q-3-6). L'écran écrit deux fois
« TDFN ou taux forfaitaire » : `JournalEntryForm.svelte:561-565` (`flatMethod`, qui commande l'avis
`journal-entries-vat-notice-net-tax-rate`, l. 1877-1878) et `LineAttributesDialog.svelte:178`
(`vatMethod === 'net_tax_rate' || vatMethod === 'flat_rate'`, l. 504). La story pose **une** fonction pure
`methodeTdfn(method: VatMethod | null | undefined): boolean` (`VatMethod` de `./vat-settings.types`, même
répertoire ; `undefined` admis parce que `JournalEntryForm.svelte:564` lit `statusNow.setting?.method`) dans `frontend/src/lib/features/vat-settings/tdfn-method.ts` (fichier
**neuf** à cet instant : 86-4b y ajoute `parTdfn`, qui l'appelle et y joint assujettissement, année réglée et contre-prestation
`agreed`), miroir de `VatMethod::impot_au_decompte` (C-3-23), et les deux sites l'appellent : **aucun comportement ne
change** (ni l'avis ni la condition des cellules ; la condition de contre-prestation de 86-4b n'est **pas** ajoutée à l'écran
d'écriture, Q-3-6). Test Vitest (`tdfn-method.test.ts`, neuf) : les trois méthodes, `null` et `undefined` ; les tests existants des deux
composants passent inchangés (`grep -rn "net_tax_rate\|flat_rate" frontend/src/lib/features/journal-entries` : plus de
comparaison littérale de ces deux méthodes dans `JournalEntryForm.svelte` ni `LineAttributesDialog.svelte` ; le type de
`journal-entries.types.ts:109` reste tel quel).

### D. Textes, documentation, captures

**AC-15 — i18n, quatre locales** (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`), **un bloc
« Story 86-3 »** dans chaque catalogue : trois clés `journal-entries-vat-warning-…` (taux manquant avec chemin, taux manquant sans chemin, méthode du taux), les clés du panneau (titre,
colonnes du tableau, états, avertissements annuels, phrases hors TDFN et taux forfaitaire), sans clé de lien (AC-14) ; les textes des avertissements annuels portent `{ $activity }`, `{ $threshold }`, `{ $periods }`, `{ $first }`, `{ $last }` et `{ $from }` (AC-12), **aucun `10` ni `3` littéral** de ces sens ; le « % » est écrit par le gabarit selon l'usage de chaque locale (`{ $x } %` en `fr-CH` et `de-CH`, espace ordinaire ; `{ $x }%` en `it-CH` et `en-CH` ; C-3-24), dans ces textes comme dans la clé `vat-activities-shares-share` des cellules du tableau (AC-12) ; ces clés entrent à l'`INVENTAIRE` de `frontend/src/lib/shared/ecriture-des-taux.test.ts`, qui interdit l'espace insécable. `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (5340 à `4e93e7a1a`, l. 1718) **recompté** depuis la source après l'ajout, jamais
incrémenté de confiance. Aucun nom de personne, d'entreprise ni de logiciel tiers dans les textes.

**Textes prescrits des deux avertissements annuels** (décision Q-3-1 du décideur TVA ; clés
`vat-activities-warning-share-above-threshold` et `vat-activities-warning-net-rate-lapsed`, entrées de
`VAT_ACTIVITIES_WARNING_LABELS`). `{ $activity }` = numéro et libellé de l'activité, `{ $first }`, `{ $last }`,
`{ $from }` = années en chaîne. **Aucun** ne dit « vous avez le droit » ni son équivalent (test de l'AC-12) :

| Locale | `…-net-rate-lapsed` (caducité) | `…-share-above-threshold` (dépassement régulier) |
|---|---|---|
| `fr-CH` | L'activité { $activity } n'a pas dépassé { $threshold } % de votre chiffre d'affaires pendant { $periods } années civiles de suite ({ $first } à { $last }) : son taux propre n'est plus autorisé dès le 1.1.{ $from } (art. 86 al. 4 OTVA). Vous devez l'annoncer à l'AFC ; Kesh ne modifie pas vos taux. | L'activité { $activity } a dépassé { $threshold } % de votre chiffre d'affaires pendant { $periods } années civiles de suite ({ $first } à { $last }) sans taux propre : vous devez demander ce taux dans votre décompte dès le 1.1.{ $from } (art. 86 al. 1 OTVA ; Info TVA 12, ch. 15.4). |
| `de-CH` | Die Tätigkeit { $activity } hat in { $periods } aufeinanderfolgenden Kalenderjahren ({ $first } bis { $last }) { $threshold } % Ihres Umsatzes nicht überschritten: Ihr eigener Saldosteuersatz ist ab 1.1.{ $from } nicht mehr bewilligt (Art. 86 Abs. 4 MWSTV). Sie müssen dies der ESTV melden; Kesh ändert Ihre Sätze nicht. | Die Tätigkeit { $activity } hat in { $periods } aufeinanderfolgenden Kalenderjahren ({ $first } bis { $last }) { $threshold } % Ihres Umsatzes überschritten, ohne eigenen Saldosteuersatz: Sie müssen diesen Satz ab 1.1.{ $from } in Ihrer Abrechnung beantragen (Art. 86 Abs. 1 MWSTV; MWST-Info 12, Ziff. 15.4). |
| `it-CH` | L'attività { $activity } non ha superato il { $threshold }% della Sua cifra d'affari per { $periods } anni civili consecutivi (dal { $first } al { $last }): la sua aliquota saldo propria non è più autorizzata dal 1.1.{ $from } (art. 86 cpv. 4 OIVA). Deve annunciarlo all'AFC; Kesh non modifica le Sue aliquote. | L'attività { $activity } ha superato il { $threshold }% della Sua cifra d'affari per { $periods } anni civili consecutivi (dal { $first } al { $last }) senza aliquota saldo propria: deve chiedere questa aliquota nel Suo rendiconto dal 1.1.{ $from } (art. 86 cpv. 1 OIVA; Info IVA 12, n. 15.4). |
| `en-CH` | Activity { $activity } did not exceed { $threshold }% of your turnover for { $periods } consecutive calendar years ({ $first } to { $last }): its own net tax rate is no longer authorised from 1 January { $from } (art. 86 para. 4 VAT Ordinance). You must notify the FTA; Kesh does not change your rates. | Activity { $activity } exceeded { $threshold }% of your turnover for { $periods } consecutive calendar years ({ $first } to { $last }) without its own rate: you must request this rate in your VAT return from 1 January { $from } (art. 86 para. 1 VAT Ordinance; VAT Info 12, section 15.4). |

Les autres textes neufs du panneau (phrase d'information `vat-activities-shares-info`, en-têtes « en cours, non
comptée », « Exportations et prestations exonérées non ventilées par activité », « Transferts en procédure de
déclaration », « Total ») suivent le sens donné à l'AC-12 ;
leur rédaction dans les quatre locales est libre, relue en revue.

**AC-16 — Manuel FR** (`.tex` seulement, **aucun PDF** — § *Travailler à plusieurs développeurs*) :

- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`, § « Code TVA des lignes »
  (`sec:code-tva-lignes`, l. 111) et paragraphe TDFN (l. 191-194) : **une phrase** — en TDFN (l'art. 77 al. 2 OTVA y interdit d'opter) et, par prudence, au taux forfaitaire, le
  code de vente à option (chiffre 205) n'est ni proposé ni offert ; le code d'activité proposé par l'équivalent du
  défaut du compte ; l'avertissement « pas de taux net pour l'année » (la saisie passe ; le formulaire de la période ne
  se calculera pas tant que le taux manque — 86-5a1) ; les acquisitions et les corrections en TDFN saisies en ligne de
  base, sans ligne de TVA, la ligne de correction (chiffre 415) portant **le montant de la correction** (86-5a1, C-5a-4, Q-5a-1,
  Q-5a-1) ;
- § « Recoder la TVA » (`sec:recodage-tva`, l. 502) : en TDFN, le code proposé est l'équivalent ; le recodage
  n'avertit pas d'un taux net manquant (C-3-2) ;
- la section des activités écrite par 86-2 (`docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex`,
  § « Paramètres TVA ») : le taux net est un **réglage** saisi d'après l'autorisation de l'AFC, que Kesh n'ajoute, ne
  retire ni n'applique jamais de lui-même ; le tableau des parts sur trois années civiles, **pour information**, dans
  les deux méthodes ; la base (prestations imposables TVA comprise, **exportations et prestations exonérées dont le lieu
  est en Suisse comprises**, **transferts en procédure de déclaration (chiffre 225) compris** — décision Q-3-9 —,
  prestations exclues, prestations à l'étranger (221) et non-contre-prestations non comprises ; art. 77 al. 1 et 86 al. 1
  OTVA ; Info TVA 12, ch. 1.3.1, 15.1, 15.3) ; une exportation **rattachée à son activité** (champ « Activité » de la
  ligne, 86-3b) compte à la part de cette activité, une exportation non rattachée reste à la ligne « non ventilées par
  activité » (décision Q-3-8) ; les deux avertissements **pour la TDFN seulement** et seulement après **trois années civiles
  consécutives** (caducité : à annoncer à l'AFC, art. 86 al. 4 OTVA ; dépassement régulier : taux à demander dans le
  décompte dès le 1.1. de l'année suivante, Info TVA 12, ch. 15.4), rien pour une ou deux années ; l'année en cours
  jamais comptée ; **plus de limite du nombre de taux ni de règle des 50 % depuis 2025** (art. 85, 87 et 89 OTVA
  abrogés) ; un **rappel sans calcul** des cas que Kesh ne voit pas — activité nouvelle (appréciée sur le budget,
  art. 86 al. 2 let. a OTVA ; Info TVA 12, ch. 15.3) et hausse brusque d'au moins 25 % (ch. 15.6) — et du passage de
  la méthode effective à la TDFN (art. 86 al. 2 let. b) ; les taux et les parts écrits à la française (« 8,1 % » ;
  `8,1~\%` au `.tex`, le `~` étant l'espace du manuel, C-0-28 / C-9-12) ; les deux gardes de prudence sur la caducité (activités de même taux additionnées, art. 86 al. 3 ; aucune caducité
  annoncée quand les exportations non ventilées et les transferts en procédure de déclaration d'une des trois années, qui
  n'ont pas d'activité, suffiraient à porter l'activité au-delà du seuil — la caducité n'est annoncée que **certaine**,
  décision Q-3-10 ; une activité sans taux de l'année est comptée au pire, comme une exportation non ventilée : C-3-32) ; les deux constantes (10 %, trois années)
  tirées du droit en vigueur dès le 1.1.2025, **non plus « à confirmer »** (décision Q-3-1) ; « Kesh avertit, il ne bloque
  pas » ; la chaîne rompue par une année en effective ou au taux forfaitaire, la mention « provisoire », les parts
  calculées sur la date des écritures quelle que soit la façon de décompter (contre-prestations reçues : Epic 87,
  C-3-18), l'écran réservé à l'Administrateur alors que la route se lit à tout rôle ;
- **aucune figure neuve** (86-2, C-2-11 : les captures vont aux journaux de la story ; une figure peut s'ajouter à 86-9).

Le prompt de chaque passe de revue de code nomme le manuel et exige la vérification contre le code (§ *Le prompt d'une
passe doit NOMMER le manuel*).

**AC-17 — E2E Playwright** : spec neuve `frontend/tests/e2e/vat-tdfn-saisie.spec.ts`, montage par l'API (année en
TDFN comme `journal-entry-vat-codes.spec.ts:389`, activité, code d'activité et équivalence acceptés par les routes de
86-1b, défaut du compte de produit) :

1. formulaire d'écriture, date de l'année : le champ de code affiche l'équivalent (AC-2) ; enregistrement sans taux net
   → l'avertissement `VAT_NET_RATE_MISSING` s'affiche (une notification : texte nommant l'activité et, pour l'Administrateur, *Paramètres → TVA → Activités* en texte, sans lien ; tout autre rôle : « demandez à l'administrateur… » ; les noms cliquables ne se constatent qu'à la liste de l'assistant, par Vitest),
   l'écriture est enregistrée ;
2. taux net posé (non propre), deux activités 89/11 posées par l'API sur **trois années closes** réglées en TDFN
   (écritures datées des trois années qui précèdent l'année en cours) et une exportation au chiffre 220 **d'un
   montant égal à 5 % du total des deux activités** (11 sur 105, soit 10,48 % : l'activité à 11 reste au-delà du seuil
   malgré l'exportation ; à 10 % ou plus elle passerait sous 10 %, et l'avertissement ne paraîtrait pas) → le panneau
   affiche les parts de chaque année, la ligne « Exportations et prestations exonérées non ventilées par activité »
   (l'exportation y figure : le champ de 86-3b n'est pas posé) et l'avertissement de
   dépassement régulier (texte de l'AC-15, « dès le 1.1.<année en cours> ») ; la même montée sur **deux** années closes
   seulement → aucun avertissement ; le texte de l'avertissement et la colonne du taux portent le **séparateur français** (« 6,2 % »,
   « 10 % », non « 6.20 », « 10.00 »), contrôlé par `textContent()` de l'élément et une assertion sur la chaîne exacte
   (`toContain('6,2 %')`, espace ordinaire, C-0-27) ;
3. année en effective sélectionnée → la phrase « ne se calculent qu'en TDFN… ».

**AC-18 — Captures** (thème clair, base de démonstration, sous `kesh-gate-logs/`, jointes au Dev Agent Record et au
prompt de revue) : le champ de code « équivalent pour la méthode » avec un code d'activité ; l'avertissement de taux
manquant après enregistrement ; le panneau des parts sur trois années (et quatre, année en cours « non comptée ») avec un
avertissement de dépassement régulier ; le panneau avec un avertissement de caducité ; le panneau sans avertissement
(seuil franchi une ou deux années seulement) ; le panneau d'une année en effective ; le panneau « provisoire » ; le panneau d'une année au taux forfaitaire (parts, sans avertissement annuel) ; les captures montrent les taux et les parts en forme française à virgule (C-3-24) ; le panneau des parts au-dessus duquel le menu et l'en-tête de *Paramètres → TVA* restent visibles.

**AC-19 — `docs/api-external.md`** : la route neuve (section « Activités et taux nets » de 86-1b, AC-10), forme (`years[]`, `activities[].shares[]`, `warnings[]` avec `firstYear`, `lastYear`, `lapsedFrom` / `rateRequiredFrom` ; AC-11), rôles, refus, « ajout » au contrat ; la règle des deux avertissements (TDFN seulement, trois années civiles closes consécutives, année en cours jamais comptée, aucun avertissement pour une ou deux années ; base avec les exportations au chiffre 220 et les transferts au chiffre 225, sans les prestations exclues ; décisions Q-3-1, Q-3-9 ; champs `unallocatedExemptTurnover` et `notificationProcedureTurnover` de `years[]` ; une exportation rattachée à son activité compte à son `turnover`, décision Q-3-8, 86-3b) et la phrase « la route informe ; aucun taux n'est ajouté, retiré ni modifié » ; les deux avertissements de saisie au § « Lignes codées TVA »
(à la suite des trois de la l. 547-550 ; la phrase « Deux codes (tableau au § 10) », l. 546, que l'Epic 85 n'a pas relevée après l'ajout de `VAT_PURCHASE_CODE_ON_REVENUE`, devient « Cinq codes ») — chacun avec **les routes qui le rendent** (`POST`/`PUT /journal-entries`, assistant TVA, `PATCH …/line-attributes`, acceptations qui créent l'écriture ; **pas** le recodage ni l'appariement, C-3-2, à la différence de `VAT_PURCHASE_CODE_ON_REVENUE`) — et au tableau des avertissements (l. 3689-3691, deux lignes neuves) ; la phrase du § « Recoder » sur le code d'activité
proposé. Mention « *depuis la release de l'Epic 86* ». Les chaînes décimales de la réponse (`"10.00"`, `"6.20"`) gardent le point : l'API ne formate pas (C-3-24).

## Tâches

- [x] **T0 — Étape 0** : relire chaque ligne citée à la tête de branche du développement (C-0-1 : branche reprise des
  Epics 84 et 85) ; vérifier ce que 86-1a, 86-1b et 86-2 ont réellement livré contre la section « Dépendances » ; écrire les
  écarts au Change Log, ligne lue citée. **Recontrôle de la clôture au plafond** (validation P8) : le montage dans la zone
  `vat-activities-shares-slot` de `VatActivitiesSection.svelte` (sans prop ni snippet, 86-2 C-2-13), cité au Change Log
  par la ligne lue (86-2 n'est pas développée à la validation P9 : la fiche s'accorde avec 86-2 C-2-13 et D-2, le code
  reste à lire). Le second point (l'espace insécable des gabarits `fr-CH` du sélecteur) est **clos par la validation
  P9** : superseded par C-0-27 et par le code de 85-4b (`fr-CH/messages.ftl:5257`, `:5258`, `:5261`, espace ordinaire ;
  garde `ecriture-des-taux.test.ts:83`).
- [x] **T1 — Tests de garde de l'existant** (AC-1, AC-3, AC-8) : écrire les tests ; ils passent sans code neuf
  (sinon : défaut à corriger, écrit au Change Log).
- [x] **T1b — Filtre de la proposition et du sélecteur** (AC-3b, vente sans activité **et vente à option 205**) : tests d'abord (`kesh-core`, e2e, Vitest), puis la
  fonction pure, le champ d'`EntreeProposition`, ses deux constructions de production, le prédicat d'écran dans
  `codeOffertALaMethode` ; tests existants remontés avec un code d'activité (liste au Change Log). Le serveur au temps
  (i), l'écran au temps (ii) (§ Dérogation).
- [x] **T2 — Règle pure de saisie** (AC-4) : tests d'abord, puis `avertissements_taux_net_des_lignes`, variantes et champs.
- [x] **T3 — Dépôt** (AC-5, AC-6, AC-7) : `lire_taux_nets_in_tx` appelée par `controler_tva_in_tx` **et** par l'assistant
  (avant son `rollback`, AC-6), fonction pure après les contrôles, forme JSON ; tests e2e.
- [x] **T4 — Calcul des parts** (AC-9) : tests d'abord, module `vat_activity_shares.rs`.
- [x] **T5 — Lecture des parts, service et route** (AC-10, AC-11) : `lire_parts`, `services/parts_activites.rs` (motif des
  services, R1 à R8), handler ; tests d'intégration, de service (refus MCP, `Lecture`) et e2e.
- [x] **T6 — Écran** (AC-2, AC-12, AC-13, AC-14, AC-14b) ; Vitest.
- [x] **T7 — Textes et documentation** (AC-15, AC-16, AC-19) ; `sitesTotal` recompté.
- [x] **T8 — E2E et captures** (AC-17, AC-18).
- [x] **T9 — Gates** (§ Gates) et Dev Agent Record (décomptes recomptés, périmètre déclaré).

## Dev Notes

### Ce que cette story ne fait pas

- Le **formulaire** TDFN et son blocage `VAT_NET_RATE_MISSING` : 86-5a1 ; l'avertissement du taux net changé après un
  dépôt (`VAT_NET_RATE_CHANGED_AFTER_FILING`, jamais un refus) : 86-5a2.
- Les **documents** en TDFN : 86-4a et 86-4b (ils reçoivent les avertissements de saisie sans geste, § Contexte).
- La création des activités, des taux nets, des codes d'activité et des équivalences proposés : 86-1a, 86-1b, 86-2.
- Tout changement de `proposer_code` (l'Epic 85 y branche l'article et 86-4a, AC-9, étend ce rang à l'équivalence :
  zone partagée, ne pas y toucher). *(Annoté le 2026-12-19 : **sauf** le filtre de l'AC-3b, décision de l'orchestrateur
  sur Q-4c-3 de 86-4c — une condition de plus, à côté d'`offert_a_la_methode`, sans changer l'ordre des rangs.)*
- L'écriture de décompte TDFN (ex-86-7, epic « Comptabiliser et payer ») et les écritures de transition de méthode
  (ex-86-8, Epic 87).
- L'avertissement de taux net au **recodage** (C-3-2).

### Séquence de `controler_tva_in_tx` après la story

1. statut de la date (inchangé) ; 2. codes lus (inchangé ; garder les `VatCode` pour leur `activity_id`) ; 3. taux
légaux (inchangé) ; 4. `core::controler_lignes` → refus ou avertissements (inchangé) ; 5. **neuf** : si
`Assujetti` en `NetTaxRate`/`FlatRate` (`impot_au_decompte`, C-3-23) et au moins un code d'activité, lire les taux nets `(activités, année de la
date)` et ajouter `avertissements_taux_net_des_lignes`. Un refus au point 4 ne lit jamais les taux nets.

### Pièges

- **L'assistant ferme sa transaction avant les contrôles** (`journal_entries.rs:1575`, avant `:1626`) : la lecture des
  taux nets s'y fait avant le `rollback` (AC-6).
- **`codes_des_lignes` n'a pas d'`activity_id`** (`CodeDuFormulaire`) : lire les codes par `find_by_ids_for_company`
  (AC-10).
- **Un seul prédicat de méthode** : « `NetTaxRate` ou `FlatRate` » s'écrit `VatMethod::impot_au_decompte` (C-3-23),
  jamais un `matches!` de plus.
- **Un seul nom par fonction** : `avertissements_taux_net` est déjà celui de 86-1a (AC-10) ; ici
  `avertissements_taux_net_des_lignes`.
- **Les avertissements de saisie sont des notifications** (`toast.warning(texte)`) : pas de lien, le texte dit l'écran
  (AC-14).
- **Ne pas ajouter de champ à `CodeLu`** sans nécessité : 46 constructions (`grep -rn "CodeLu {" crates` à
  `4e93e7a1a` rend 47 lignes, la définition comprise : douze fichiers, dont `vat_defaults.rs`, `vat_form_generateur.rs`, `contrepartie_tva_tests.rs`) changeraient (C-3-1).
- `AvertissementTva` gagne trois champs : chaque construction existante (dix à `4e93e7a1a`, `grep -rn "AvertissementTva {" crates` : `vat_lines.rs`, `vat_concordance.rs`, `vat_lines_tests.rs`) pose `None` ; un `..Default::default()` n'existe pas sur la structure — ne pas en introduire
  un qui masquerait un oubli.
- `avertissement_json` : `match` exhaustif ; la concordance (`vat_concordance.rs`) et le recodage (`check`) réemploient
  peut-être la forme : vérifier (`grep -rn "avertissement_json\|avertissements_json" crates`) qu'aucun consommateur ne
  suppose deux codes seulement (liste close d'un test ?).
- L'**année** d'un taux net est l'année **civile** de la date de l'écriture (`vat_net_rates.year`, comme `vat_years`),
  jamais l'exercice comptable.
- Route `shares` : le paramètre est `?year=` (query), lu en chaîne puis par `annee_du_chemin` ; ne pas utiliser
  `Query<i32>` (le refus ne nommerait pas le champ).
- Comparaison du seuil : produit croisé exact (`chiffre * 100 > seuil * total`), jamais sur la part arrondie.
- **L'année en cours n'est jamais comptée** dans la chaîne des trois années (AC-9 règle 4) : `close` vient de
  `derniere_annee_close`, posé par le service depuis le jour de Zurich, jamais de `Local::now()`.
- **Aucun « second taux »** : ni plafond du nombre de taux, ni règle des 50 %, ni taux proposé ou appliqué par le calcul
  (art. 85, 87, 89 OTVA abrogés ; décision Q-3-1).
- **Base** : le chiffre 220 s'ajoute au total, et au chiffre d'une activité **seulement** quand la ligne lui est
  rattachée (champ de 86-3b ; C-3-30 récrit) ; le chiffre 225 s'ajoute au total, jamais au chiffre d'une activité ; le
  chiffre 230 n'entre jamais (C-3-29).
- Le panneau ne recalcule rien : il affiche la réponse.

### Tests prescrits (récapitulatif)

| Niveau | Fichier | AC |
|---|---|---|
| unitaire `kesh-core` | `vat_lines_tests.rs` (avertissements de taux net) ; `vat_activity_shares_tests.rs` (neuf) ; `impot_au_decompte` (test à côté de `VatMethod`, C-3-23) | 4, 9 |
| unitaire `kesh-db` | `repositories/vat_lines.rs` (forme JSON) | 7 |
| intégration `kesh-db` | `crates/kesh-db/tests/vat_activity_shares_repository.rs` (neuf) | 10 |
| e2e `kesh-api` | `journal_entries_vat_e2e.rs`, `journal_entries_vat_assistant_e2e.rs`, `vat_recoding_e2e.rs`, `vat_activity_shares_e2e.rs` (neuf) | 1, 3, 5, 6, 8, 11 |
| service `kesh-api` | refus du canal MCP avant toute lecture, contrôle positif sur une `Lecture` (R7 ; fichier de tests du service, ou `services_motif.rs` si la garde l'impose, T0) | 11 |
| filtre de la proposition et du sélecteur (Q-4c-3) | `vat_lines_tests.rs`, `vat_lines_documents_tests.rs`, `journal_entries_vat_e2e.rs` (`proposition_vente_imposable_sans_activite_en_tdfn`), `vat-code-select.test.ts` ; tests existants remontés | 3b |
| Vitest | `vat-code-select.test.ts`, `tdfn-method.test.ts` (neuf), `vat-entry-warnings.test.ts`, `VatActivitySharesPanel.test.ts` (neuf), `vat-activities.api.test.ts`, `vat-activities-labels.test.ts` (table de 86-2 complétée, `vatActivityWarningText`) | 2, 12, 13, 14, 14b |
| Playwright | `frontend/tests/e2e/vat-tdfn-saisie.spec.ts` (neuf) | 17 |

Chaque test neuf de règle **rougit sans le code** (écrit avant ; le Change Log nomme le rouge constaté).

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)

1. `>` → `>=` dans la comparaison au seuil (bornes 10,00 % de l'AC-9 : au-delà et caducité ; 9,99 % et 10,01 % restent verts).
2. Comparaison sur la part **arrondie** au lieu du produit exact (cas 10,004 %).
3. Retrait de la condition `own_rate = false` de `DepassementRegulier` (taux propre au-delà du seuil trois années → avertirait).
4. Une année en effective **ne rompt plus** la chaîne de caducité.
5. Le débit n'est plus soustrait (diminution, Q-0-2).
6. `avertissements_taux_net_des_lignes` ne teste plus la méthode (avertirait en effective) — et, au dépôt, les taux nets lus
   hors TDFN (le test « effective → aucun avertissement » doit rougir au niveau e2e aussi).
7. Rang de l'avertissement pris sur la première ligne du groupe au lieu de la première ligne `base`.
8. Seuil écrit en littéral `10` dans `vat_activity_shares.rs` au lieu de la constante : la garde (test d'égalité avec
   `kesh_vat::droit`) ne rougit pas d'elle-même — d'où un `grep` de contrôle au Change Log
   (`grep -nE "\b(10|3)\b" crates/kesh-core/src/accounting/vat_activity_shares.rs`, occurrences triées à la main ; de même
   `\b(220|221|225|230|235|205|280|900|910)\b` : aucune occurrence, ces chiffres se lisent de `vat_form`, règle 8).
9. Le filtre de méthode des avertissements annuels retiré (`FlatRate` avertit comme `NetTaxRate`) : le test
   « année `FlatRate`, 30 % sans taux propre » et l'e2e de l'AC-11 rougissent (C-0-13).
10. Le filtre de méthode du taux retiré de `DepassementRegulier` (un taux `flat_rate` propre en TDFN n'avertirait pas) : le test « taux `flat_rate` propre » de l'AC-9 rougit.
11. **Chaîne de deux années** au lieu de `N` (une boucle sur `N − 1`, ou `E−N+2`) : les tests « deux années → rien » de
    l'AC-9 et de l'AC-11 rougissent (décision Q-3-1, point 3).
12. **L'année en cours comptée** (`E = Y` même quand `Y` n'est pas close) : le test « `Y` non close, `Y−2 … Y` au-delà,
    `Y−3` sous → rien » rougit.
13. **Exportations hors du total** (le chiffre 220 n'est plus ajouté) : le test « une exportation fait passer l'activité
    sous le seuil » et l'e2e `exemptTurnover` rougissent.
14. **Prestation exclue comptée** (le chiffre 230 ajouté au total) : le test « prestation exclue : la part ne change
    pas » rougit.
15. **Condition de taux propre retirée de `TauxCaduc`** (activité sans taux propre sous le seuil trois années → caduque) :
    le test « trois années sous le seuil sans taux propre → jamais `TauxCaduc` » rougit.
16. **Garde « même taux » retirée de `TauxCaduc`** (règle 6 (a) : la somme des activités de même taux n'est plus faite) :
    le test « deux activités de même taux, somme au-dessus du seuil → pas de `TauxCaduc` » rougit.
17. **Garde « exportations » retirée de `TauxCaduc`** (règle 6 (b)) : le test « non ventilé qui porte l'activité au-delà
    du seuil → pas de `TauxCaduc` » rougit ; **majorant pris sur tout le chiffre exonéré** au lieu du non ventilé
    (exportation rattachée comptée deux fois) : le test « exonéré rattaché à une autre activité → `TauxCaduc` » rougit ;
    **chiffre 225 retiré du majorant** : le test « procédure de déclaration qui porte l'activité au-delà → pas de
    `TauxCaduc` » rougit ; **garde élargie à tout chiffre exonéré non nul** (forme de la validation
    P11) : le test « exonéré trop faible → `TauxCaduc` » rougit ; **solde exonéré négatif non borné à 0** : le test « solde
    négatif → `TauxCaduc` » ou la borne exacte rougit ; **activités sans taux retirées du majorant** : le test « taux
    absent → pas de `TauxCaduc` » rougit.
18. **Chiffre 225 hors du total** (décision Q-3-9) : le test « un transfert au chiffre 225 fait passer l'activité sous le
    seuil » et l'e2e `notificationProcedureTurnover` rougissent.
19. **Exportation rattachée hors du chiffre de son activité** (`activity_id` des lignes `Exoneree` ignoré, décision
    Q-3-8) : le test « exportation rattachée → chiffre de `a` » et le `DepassementRegulier` par exportations rattachées
    rougissent.
20. **Filtre « vente imposable sans activité » retiré** (AC-3b, décision Q-4c-3) : au serveur, la condition retirée de
    `proposer_code` (ou `!a_une_activite` retiré de la fonction pure) — les tests `kesh-core` « défaut sans activité →
    `AUCUNE` » et l'e2e `proposition_vente_imposable_sans_activite_en_tdfn` rougissent ; à l'écran, la clause retirée de
    `codeOffertALaMethode` — le Vitest « absente des offerts en `net_tax_rate` » rougit ; **le test du chiffre posé
    retiré** (toute vente sans activité filtrée) — les tests « exportation 220 proposée / offerte » rougissent ; **le test
    de méthode retiré** (filtrée aussi en effective) — les tests « effective → proposée / offerte » rougissent ;
    **la clause du chiffre 205 retirée** (`vat_form::CHIFFRE_OPTION`, serveur et écran) — les tests « 205 non proposé
    ni offert en TDFN et au forfait » rougissent ; **la clause 205 étendue à l'effective** — le test « 205 offert en
    effective » rougit.

### Inventaire des sites non résolus (classe : « où une ligne d'activité est jugée sans lire son taux net »)

| Site | Lit le taux net ? | Statut |
|---|---|---|
| création / modification d'écriture (`journal_entries.rs:938`, `:2952`) | oui (AC-5) | résolu |
| geste « attributs de ligne » (`line_attributes.rs:711`) | oui (AC-5) | résolu |
| assistant de TVA (`routes/journal_entries.rs:1626`) | oui (AC-6) | résolu |
| recodage, `check` et application (`vat_recoding.rs:811`, `:1135`) | non | **angle mort assumé** (C-3-2), écrit au manuel |
| contrepartie de rapprochement (`routes/contrepartie_tva.rs`, Story 82-5a) | n'écrit pas : proposition et plan seulement (`proposer_code_du_defaut`, `:281`) ; l'écriture est créée par `routes/reconciliation.rs` via `journal_entries::create` | résolu (relu à T0) |
| imports de prestataires et propositions du rapprochement (acceptation, 82-5b) | oui : `provider_accept.rs:1883` écrit par `journal_entries::create_in_tx`, `:1887` relaie `vat_warnings` | résolu sans geste |
| pré-passe des documents (`vat_lines.rs:424`, 85-7a) et décision de codage d'une diminution (`diminutions_tva.rs:366`, 85-5) | oui, avertissements jetés (§ Contexte) | voulu : l'écriture créée ensuite porte les avertissements (C-3-28) |
| documents (86-4a) | par la création d'écriture | résolu sans geste |
| contre-passation | non (C-4-10 : recopie sans contrôle) | voulu, inchangé |

### Modules et taille (règle de splitting)

`kesh-core` (deux modules), `kesh-db` (deux dépôts), `kesh-api` (un service, une route, un appel à l'assistant),
`frontend` (un composant, deux tables de textes), `kesh-i18n` (catalogues), documentation — six modules au sens de la
règle.

### Dérogation à la règle de splitting

**Motif : l'arbitrage C-0-15 du registre** (borne de dix stories fixée au kickoff), repris par **C-0-18** (fin de la cascade), non un argument sur les modules :
la story touche six modules au sens de la règle (§ précédent). Deux contreparties, tenues par cette fiche :

1. **Développement en deux temps stricts**, chacun avec son commit et sa revue de code complète : **(i) serveur** — AC-1, AC-3 à
   AC-11 (AC-3b : sa partie serveur ; sa partie écran va au temps (ii)), T0, T1b, T2 à T5 (T1 pour AC-1, AC-3, AC-8 ; tests `kesh-core`, `kesh-db`, `kesh-api`) ; **(ii) écran, textes, documentation, E2E** — AC-2 (test Vitest de la proposition, numéroté tôt mais sans test serveur), AC-12 à
   AC-19, T6 à T8 et les captures. Les gates (T9) valent pour chaque temps : nextest complète au temps (i) (dépôts
   `kesh-db`) ; gate frontend et E2E partiel au temps (ii).
2. **Aucun découpage, quel que soit le signal.** La borne de dix stories est atteinte (C-0-18). Un signal (défaut recyclé ou dispersion) se déclare au Project Lead, sans sortie de story ni renommage en 86-3a ou 86-3b ; la fiche sépare ses deux temps, chacun avec sa revue de code complète. *(Rédaction P3 : remplace le point 2 de la P2, qui prévoyait un découpage en 86-3a et 86-3b, contraire à C-0-18.)*
   *(Annoté le 2026-12-17 : la story **86-3b** qui existe désormais n'est pas un découpage de 86-3 — elle naît de la
   décision du décideur TVA sur Q-3-8, qui demande une story à part pour le champ « activité » des exportations ; 86-3
   garde tout son périmètre, plus le calcul et l'affichage du chiffre non ventilé et du chiffre 225.)*

*(Validation P2 : **trois défauts recyclés relevés** — M1 à M3 de son entrée au Change Log, nés des remédiations M2, M3
et de la réécriture de la dépendance 86-4 de la P1. La contrepartie (2) est remplie ; *(annoté en P3 : C-0-18 a tranché, aucun découpage)* ; le découpage était à décider par
l'orchestrateur, qui ne peut plus retirer 86-7 ni 86-8, déjà sorties de l'epic — C-0-16, C-0-17.)*

### Gates (au dernier commit de code de la story)

- La story touche `crates/kesh-db/` (dépôts) : **nextest complète, sans ciblage** (§ *Test Locally First*,
  exception `kesh-db`), précédée de `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D
  warnings` ; base de gate remise à zéro avant.
- **Gate frontend** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`.
- **E2E partiel** : `vat-tdfn-saisie.spec.ts` (neuf), `journal-entry-vat-codes.spec.ts`, `vat-assistant.spec.ts`,
  `vat-recoding*.spec.ts`, la spec de l'écran des activités de 86-2.
- `scripts/gate-ci.sh` et E2E complet : **fin d'epic** (consignes de l'epic).
- Le Dev Agent Record n'affirme que ce qui a tourné, périmètre de chaque décompte déclaré.

### Références

- Conception : § 0, § 1.1, § 1.3, § 1.4, § 3.1, § 8, addendum du 2026-12-05 ; droit : `droit-tva.md` § 1.1, § 3.1,
  § 11.
- Fichier d'epic : noms partagés, ligne 86-3 ; registre : C-0-5, C-0-6, C-0-8, Q-0-2.
- Code : lignes citées au § Contexte.

## Dépendances (à recontrôler à la validation et à l'étape 0)

**86-1a — Activités et taux nets : droit, règles, migration, dépôts** (fiche `86-1a-activites-taux-nets-domaine.md`,
née du découpage de 86-1, C-0-16 ; recontrôlée à la validation P2 contre ses AC-6, AC-10 à AC-13 et C-1-10, à
recontrôler au code à l'étape 0) — cette story attend :

1. `VatCode.activity_id: Option<i64>` lu par `vat_codes::find_by_id_for_company` et `find_by_ids_for_company`
   (86-1a, AC-11 ; sinon, la story l'ajoute à l'entité et aux deux `SELECT`, et le dit au Change Log) ; `VatNetRate`
   et `fn method() -> Option<VatMethod>` (AC-11). **Aucun `activity_id` dans `CodeLu`** (C-3-1).
2. `vat_net_rates::list_for_company_year(executor, company_id, year)` (86-1a, AC-13, **seule** lecture des taux nets
   de cette story ; `find_for_activity_year` n'y est pas appelée, 86-1a C-1-20 ; générique en `Executor`, non verrouillante ; colonnes `activity_id`, `method`, `rate`, `own_rate`) ; et
   `vat_activities::list_by_company(executor, company_id, include_inactive)` (`id`, `activity_number`, `label`,
   `active`), **générique en `Executor`** (86-1a, AC-12), lisible sur l'instantané.
3. `kesh_vat::droit::SEUIL_PART_ACTIVITE_PCT` (`u32`, `10`, pour-cent entiers) et `PERIODES_AVANT_CADUCITE` (`u32`,
   `3`, années) — 86-1a, AC-6. *(Décision Q-3-1, point 6 : elles ne sont plus « à confirmer » ; 86-1a les retire du
   registre `CONSTANTES_A_CONFIRMER` dans son temps 2 — la doc des constantes cite l'art. 86 OTVA, droit en vigueur dès
   le 1.1.2025. Cette story n'attend plus leur entrée au registre.)*
4. `vat_activities::avertissements_taux_net(method, methode_de_l_annee)` (86-1a, AC-10, publique), appelée par
   `avertissements_taux_net_des_lignes` (AC-4) : le prédicat « le taux est d'une autre méthode que l'année » n'est écrit
   qu'une fois.

**86-1b — Activités et taux nets : routes, codes d'activité, proposition** (fiche `86-1b-activites-taux-nets-routes.md`,
C-0-16 ; dépend de 86-1a) — cette story attend :

1. Les routes `POST /api/v1/vat-activities`, `PUT /api/v1/vat-activities/{id}/net-rates/{year}` (86-1b, AC-4), la
   création d'un code d'activité (`activityId` sur `vat-codes`, AC-3) et de son équivalence (`equivalences` existant) —
   pour les tests et l'E2E.
2. Le fichier `crates/kesh-api/src/routes/vat_activities.rs`, où entre la route `…/shares` (86-1b, Dépendances), et
   `GET /api/v1/vat-activities/{id}` monté de sorte que `/api/v1/vat-activities/shares` reste atteignable (même
   routeur de lecture, segment statique prioritaire).
3. La règle `valider_code` : un code d'activité n'est valide que pour `net_tax_rate` / `flat_rate` (86-1b, AC-2 ;
   fondement de l'AC-3.3) ; un taux d'une autre méthode que l'année est admis et **averti** (C-1-10 ; 86-1a AC-10,
   86-1b AC-4), ce que l'AC-5 exerce.
4. `VAT_NET_RATE_METHOD_MISMATCH` existe déjà à la route des taux nets sous la forme `{ code, params: { year, method,
   yearMethod } }` (86-1b, AC-4) ; la forme des avertissements d'une écriture est celle de l'AC-7 (C-3-22).

**86-2 — Activités et taux nets, l'écran** — cette story attend : l'écran *Paramètres → TVA → Activités*, son
répertoire `frontend/src/lib/features/vat-activities/` (client, types), la **zone réservée** aux parts
(86-2, C-2-13 et D-2 : zone vide `vat-activities-shares-slot` de `VatActivitiesSection`, sans prop ni snippet, où 86-3
monte `VatActivitySharesPanel` avec `years` ; aucune cellule par ligne), la
table `VAT_ACTIVITIES_WARNING_LABELS` (forme G28) que cette story complète, son client et ses types, le **magasin des
activités** (`vat-activities-store.svelte.ts`, C-2-4, chargé par `VatCodeSelect`), réemployé pour nommer l'activité
d'un avertissement **de saisie** (AC-13), et sa spec E2E. Le panneau nomme l'activité d'un avertissement **annuel** par
la réponse de la route (AC-12), sans le magasin.
`VAT_NET_RATE_MISSING`, avertissement de saisie, va à `VAT_ENTRY_WARNING_LABELS` (AC-13), non à la table des
activités : 86-2 (D-2) le dit désormais. Les gabarits du sélecteur qui portent un taux sont ceux de 85-4b (espace
ordinaire avant « % » en `fr-CH`, C-0-27) ; 86-2 (C-2-19, rétabli à sa validation P7) n'y touche pas : le libellé d'un
code d'activité au sélecteur, que l'AC-2 et l'AC-17 constatent, porte une espace ordinaire.
*(Ajouté le 2026-12-19, décision Q-4c-3)* : le champ `activityId` de `VatCodeResponse` (`vat-codes.types.ts`, absent à
`vat-codes.types.ts:33` au 2026-12-19, posé par 86-2), lu par le prédicat d'écran de l'AC-3b ; relu à T0.

**86-4a — Documents en TDFN, serveur** (fiche `86-4a-documents-tdfn-serveur.md`, née du découpage de 86-4, C-0-17) —
attend de 86-3 (86-4a, AC-11 et Dépendances) que `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` soient
calculés **dans** `journal_entries::create_in_tx` (AC-5 : `controler_tva_in_tx` appelle `vat_lines::lire_taux_nets_in_tx`
puis `avertissements_taux_net_des_lignes`) et rendus par `JournalEntryWithLines.vat_warnings`, sous la forme de l'AC-7
(`activityId`, `year`, `group`, et `rateMethod` pour le second) : 86-4a **les relit** de l'écriture écrite, sans
appeler ces fonctions ni relire un taux net. Ce sont des avertissements, aucun refus. 86-4a pose le prédicat
`VatMethod::impot_au_decompte` (AC-1) et le réemploie s'il existe : c'est cette story qui le pose la première (C-3-23).
**86-4b** (écran des documents) affiche ces deux codes comme les avertissements de document de l'Epic 85 (86-4b,
AC-4) ; leurs textes sont ceux de l'AC-13 (`VAT_ENTRY_WARNING_LABELS`, `vatWarningText`), à réemployer sans second
libellé (signalé à 86-4b). 86-3 pose aussi `methodeTdfn` (`vat-settings/tdfn-method.ts`, AC-14b, C-3-26) : 86-4b l'appelle dans `parTdfn` au lieu de créer le fichier.

**86-3b — L'activité des exportations** (fiche `86-3b-activite-des-exportations.md`, née de la décision Q-3-8) —
**développée après cette story** ; elle pose la colonne `journal_entry_lines.vat_activity_id`, la saisie, le geste
« attributs de ligne », l'audit et la sauvegarde, et fait lire l'activité d'une ligne d'exportation à `lire_parts`
(AC-10). **Ce que 86-3 lui laisse** : tout le champ (aucune colonne, aucune saisie ici) ; **ce que 86-3 lui livre** :
`NatureDeLigne`, `LigneDActivite.activity_id` d'une ligne `Exoneree`, le chiffre exonéré non ventilé et le majorant
(AC-9), `unallocatedExemptTurnover` (AC-11), la ligne « non ventilées » du panneau (AC-12), `methodeTdfn` et
`VatMethod::impot_au_decompte`. 86-3 n'attend rien de 86-3b.

**86-5a1 (et 86-5a2) — Formulaire TDFN, calcul** — peut réemployer `avertissements_taux_net_des_lignes` / la lecture des taux nets de l'AC-5
— les parts et leurs avertissements annuels ne sont **pas** au formulaire (C-0-19 : seule source `GET …/vat-activities/shares`,
que 86-5b lit) ; 86-3 n'attend rien de 86-5a1 ni de 86-5a2.

**86-5b** — lit la route des parts (C-0-19) et réemploie `vatActivityWarningText` : la décision Q-3-1 change la forme
de la réponse (`years[]`, `activities[].shares[]`, champs des avertissements `firstYear`, `lastYear`,
`rateRequiredFrom` ; C-3-31) et retire la comparaison de `year` et de `lapsedFrom` ; sa D-9 et son AC-9 (b) sont à
aligner (signalé à l'orchestrateur).

**ex-86-7** (écriture de décompte TDFN, epic « Comptabiliser et payer », C-0-16), **ex-86-8**
(transitions de méthode, Epic 87, C-0-17) — aucune attente. **ex-86-6 (taux forfaitaires, epic de suite, C-0-18)** — la story traite `FlatRate` comme `NetTaxRate`
pour la proposition du code (méthode de l'année, D-4 de ex-86-6), les avertissements de saisie et le calcul des parts, **mais
non** pour les avertissements des 10 % et de la caducité (C-0-13, Q-6-2, AC-17 de ex-86-6) ; ex-86-6 n'a donc rien à
modifier dans `calculer_parts`.

**Epic 85** — touche `vat_lines.rs` (article dans `proposer_code`) : 86-3 n'y modifie pas `proposer_code` ; ses
ajouts (fonction neuve, variantes) se placent après `controler_lignes` pour limiter les conflits. Rien d'autre attendu.
*(Annoté le 2026-12-19 : sauf le filtre de l'AC-3b dans `proposer_code`, décision Q-4c-3 — l'Epic 85 est fusionné dans
la branche, il n'y a plus de conflit à craindre.)*

**86-4c** (décision Q-4c-3, 2026-12-19) — le prédicat `vente_imposable(kind, form_box)` de son AC-1 (`vat_codes.rs`)
est celui de l'AC-3b : la première des deux stories développée le crée, l'autre l'appelle. 86-4c refuse à la
validation d'une facture ce que 86-3 ne propose ni n'offre plus ; les deux règles se complètent (un code saisi, importé
ou gardé reste possible, et la validation le refuse). *(Précision P17, 2026-12-19 : pour la vente à option (205), le
refus à la validation, la constante `OPTION` du jeu suisse ramenée à l'effective et l'exception de réinstallation
viennent de l'intégration de l'art. 77 al. 2 OTVA dans 86-4c, **en cours** à cette date — à recontrôler à T0 ; l'AC-3b
ne dépend pas d'elles : sa règle lit le chiffre et la méthode de la date, non les méthodes du code.)*

**Epic 84** — aucune attente (lecture seule ; aucun gel concerné : la story n'écrit rien).

## Choix autonomes et questions produit

- **C-3-1** — Les avertissements de taux net se calculent par une **fonction pure séparée**
  (`avertissements_taux_net_des_lignes`), qui reçoit `code → activité` et `activité → taux net`, plutôt que par un champ
  `activity_id` ajouté à `CodeLu` et un passage dans `controler_lignes`. Motif : 46 constructions de `CodeLu` dans
  douze fichiers (32 dans dix avant l'Epic 85) ; `controler_lignes` reste inchangé pour l'Epic 85. Alternative : champ sur `CodeLu`. Réversible.
- **C-3-2** — Les avertissements de saisie passent par `controler_tva_in_tx` (création, modification, geste
  « attributs de ligne ») et par l'assistant ; **pas** par le recodage ni l'appariement, qui appellent le cœur
  directement. Motif : le recodage pose des codes en lot sur des écritures passées ; le formulaire (86-5a1) bloquera la
  période et la concordance le montrera. Angle mort écrit au manuel. Alternative : l'ajouter au `check` du recodage
  (une lecture de taux par écriture du lot).
- **C-3-3** — Un avertissement **par groupe**, au rang de sa première ligne `base`, comme `VAT_RATE_MISSING_AT_DATE`
  (un par groupe). Alternative : un par ligne.
- **C-3-4** — Le total de l'année est la somme des chiffres **des activités** (lignes `base` des codes d'activité,
  crédit moins débit, contre-passations et codes inactifs compris, juridiction `CH`) **et du chiffre exonéré** (lignes
  `base` des codes de vente au chiffre 220). Voir Q-3-1. *(Rédaction d'origine : « des activités » seulement ; élargie
  le 2026-12-17 par la décision Q-3-1.)* *(Élargie de nouveau le 2026-12-17 par la décision Q-3-9 : **et du chiffre de
  la procédure de déclaration** (lignes `base` des codes au chiffre 225) ; AC-9 règle 1.)*
- **C-3-5** — « Au-delà du seuil » est strict (`>`, « dépasse », art. 86 al. 1) ; « sous le seuil » en est la
  négation (`≤`, « ne dépasse plus », art. 86 al. 4). Comparaisons sur valeurs exactes. Bornes testées : 9,99 %,
  10,00 %, 10,01 %.
- **C-3-6** — **Une seule chaîne**, pour les deux avertissements : les trois années qui finissent à `E` — `E = Y` si
  l'année demandée est close, `E = Y − 1` sinon —, effet au 1.1.`E + 1` ; **l'année en cours n'est jamais comptée**
  (sa part n'est pas définitive : avertir sur elle ferait demander ou annoncer sur un chiffre partiel). La chaîne se
  rompt sur une année hors TDFN (effective, taux forfaitaire), non réglée, non close ou sans chiffre. *(Récrit le
  2026-12-17, décision Q-3-1 : remplace les deux variantes « caduc depuis `Y` » / « caduc au début de `Y+1`, l'année
  demandée comprise, éventuellement provisoire » ; vue en cours d'année, la chaîne `Y−3 … Y−1` rend le cas qu'elles
  couvraient, « dès le 1.1.`Y` ».)* Alternative : compter l'année en cours (écartée : chiffre partiel). Réversible : oui.
- **C-3-7** — Module neuf `vat_activity_shares.rs` dans `kesh-core`, distinct du module des règles d'activité de 86-1a,
  pour que les deux fiches ne se marchent pas dessus. Réversible.
- **C-3-8** — Les parts ne s'affichent pas au formulaire d'écriture (le tableau des stories de l'epic dit « affichage
  à l'écran des activités et au formulaire d'écriture ») : elles sont annuelles, et une saisie ne les change qu'à la
  marge ; le formulaire montre l'avertissement de ligne, dont le texte dit où saisir le taux (C-3-16). Alternative : un encadré des parts
  au formulaire (une lecture de plus à chaque date saisie).
- **C-3-9** — `GET …/shares` rend `200` pour toute année, avec la méthode ; pas de `409` hors TDFN (rien n'y est
  impossible, il n'y a simplement rien à calculer).
- **C-3-10** — `provisional` par `est_provisoire(31.12.year, jour de Zurich)` (réemploi de 83-1a).
- **C-3-11** — Total nul ou négatif : parts `null`, aucun avertissement pour l'année (et l'année rompt la chaîne des
  trois années, pour les deux avertissements).
- **C-3-12** — Les avertissements des parts **ne s'écrivent pas à l'audit** : la route est une lecture, aucun geste
  n'écrit (principe 5 : l'avertissement s'écrit à l'audit du geste qui écrit ; les avertissements de saisie, eux, y
  vont par `vatWarnings`).
- **C-3-13** — Le recodage (82-3) propose déjà l'équivalence en TDFN (`vat_recoding.rs:773`, `:1026`) : un test le
  garde avec un code d'activité, sans code neuf.
- **C-3-14** — « Montant TVA comprise » ne se contrôle pas (la ligne porte le montant saisi) : il est assuré par
  l'assistant et le formulaire (`planifier_codage` → `BaseSeule`, avis sous le tableau) et dit au manuel ; aucun
  avertissement neuf.
- **C-3-15** — Rôle des routes : lecture pour tout rôle authentifié et clés d'API, comme les autres lectures de TVA
  (`lib.rs:1484-1560`) ; aucun outil MCP.

- **Q-3-1** — **Tranchée par le décideur TVA le 2026-12-17 (option (b) resserrée ; droit en vigueur dès le
  1.1.2025)**. (1) Le taux net est un **réglage manuel** par activité et par année, d'après l'autorisation de l'AFC ;
  Kesh n'ajoute ni ne retire jamais un taux, n'applique jamais d'office un second taux ni une caducité (art. 37 al. 3
  et 4 LTVA ; art. 84 OTVA ; Info TVA 12, ch. 15.1 : « les TDFN ne peuvent pas être supprimés de son propre chef »).
  (2) Les parts se montrent **pour information** sur trois années civiles ; la **base** est le chiffre d'affaires des
  prestations imposables, **exportations et prestations exonérées dont le lieu est en Suisse comprises**, prestations
  **exclues** (art. 21 LTVA) **non comprises**, TVA comprise (art. 77 al. 1 et 86 al. 1 OTVA ; Info TVA 12, ch. 15.1,
  15.3 et 1.3.1 : « y compris les livraisons exonérées, p. ex. les exportations »). Dans Kesh : lignes `base` des codes
  d'activité et des codes de vente au chiffre 220 ; non les chiffres 221, 225, 230, 205, 235, 280, 900, 910 (AC-9 règle 1,
  C-3-29). *(Annoté le 2026-12-17 : le chiffre 225 entre dans la base depuis la décision Q-3-9 ; la liste à jour est
  celle de C-3-29.)* (3) Deux avertissements seulement, sur trois années consécutives (Q-3-3) : caducité (« vous devez
  l'annoncer à l'AFC », art. 86 al. 4 OTVA) et dépassement régulier (« vous devez demander ce taux dans votre
  décompte dès le 1.1.N+1 », Info TVA 12, ch. 15.4) ; rien pour une ou deux années ; jamais « vous avez le droit ».
  (4) Plus de limite à deux taux ni de règle des 50 % (art. 85, 87, 89 OTVA abrogés). *Réponse provisoire remplacée*
  (« total = activités seules ; exportations et prestations exclues hors du total ») : **elle se corrige** — les
  exportations entrent au total. Sources : recherche du dossier de l'epic (`recherche-q-3-1.md`, § 1, § 2.4, § 3, § 7) ;
  LTVA et OTVA état au 1.1.2025 (fedlex) ; page de l'AFC « Taux de la dette fiscale nette à partir du 1er janvier
  2025 » ; Info TVA 12 (lue en allemand).
- **Q-3-2** — **Acquisitions en TDFN** : saisies en ligne `base` d'un code `acquisition`, sans ligne de TVA (les
  contrôles l'admettent, la ligne `tax` est refusée au rang 5) ; l'impôt au taux légal est compté par 86-5a1. *Réponse
  retenue* : oui ; 86-5a1 recontrôle ce comptage.
- **Q-3-3** — **« Trois périodes »** de l'art. 86 al. 4 : trois **années civiles** consécutives en TDFN
  (la période fiscale est l'année civile, art. 34 LTVA, même quand le décompte est semestriel ; `droit-tva.md` § 3.1).
  **Confirmée par le décideur TVA le 2026-12-17** (décision Q-3-1, point 5) : constante `PERIODES_AVANT_CADUCITE`, qui
  n'est plus « à confirmer » ; elle vaut aussi pour le dépassement régulier (Info TVA 12, ch. 15.4 : trois périodes
  consécutives, taux demandé dès la quatrième). Seules des années **closes** comptent (C-3-6).
- **Q-3-4** — Une activité **sans aucun taux** pour l'année demandée et au-delà du seuil **trois années closes de
  suite** : avertie du dépassement régulier (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`), en plus du `VAT_NET_RATE_MISSING`
  de ses lignes à la saisie. *Réponse retenue* : oui — un taux absent n'est pas un taux propre (décision Q-3-1, point 3
  (b) : « activité sans taux propre »). Au-delà du seuil une ou deux années seulement : rien. *(Rédaction d'origine :
  « au-delà du seuil » sur l'année seule ; resserrée le 2026-12-17.)*
- **Q-3-5** — Les 10 % et la caducité (art. 86 OTVA) visent les **taux de la dette fiscale nette** ; s'appliquent-ils
  aux **taux forfaitaires** (art. 97-100 OTVA) ? **Réponse du décideur TVA le 2026-12-17 (décision Q-3-1, point 5) :
  non** — la règle lue (art. 86 OTVA) est celle de la méthode des taux de la dette fiscale nette, pas celle du taux forfaitaire ; les
  parts restent calculées et affichées au taux forfaitaire, sans avertissement de dépassement régulier ni de caducité
  (C-0-13). Réversible par le filtre de méthode de `calculer_parts` (règles 5 et 6 de l'AC-9). *(Réponse d'origine de
  la fiche : « oui, même mécanique », remplacée à la validation P1 par l'arbitrage C-0-13, confirmé ici.)*
- **Q-3-7** — **Décision du mainteneur du 2026-12-17** (charte d'interface, règle VO7 : « un écran ne nomme pas un lieu
  du menu par un chemin ; il donne un lien ») : comment le texte de `VAT_NET_RATE_MISSING` dit-il où saisir le taux ? L'avis
  de l'utilisateur est retenu, avec la restriction **« un rôle ne voit pas ce qu'il ne peut faire »** : l'**Administrateur**
  voit le chemin *Paramètres → TVA → Activités* avec des noms de menu **cliquables** là où l'écran porte des liens (la liste
  de l'assistant seule, AC-14) ; les **autres rôles** voient « Demandez à l'administrateur de saisir le taux net de
  l'activité », sans lien ; la **notification** (formulaire d'écriture, page de l'écriture), sans lien, reprend la phrase qui
  convient au rôle — le chemin en texte pour l'Administrateur, la phrase « Demandez… » pour les autres. Sites : AC-13 (deux
  gabarits, choix par le rôle), AC-14 (rendu et tests), AC-17 1, C-3-16, C-3-27. Réversible : oui.
- **Q-3-6** — La **condition de contre-prestation** (`agreed`) de 86-4b s'applique-t-elle aussi à l'avis de méthode de
  l'écran d'écriture ? *Réponse retenue* : **non** — l'écriture se date et se saisit de la même façon que la
  contre-prestation soit convenue ou reçue (C-3-18), l'avis n'est pas celui des documents ; seul le prédicat de méthode est
  commun (AC-14b, C-3-26). À confirmer avec le décideur ; réversible.

- **C-3-16** *(précisé le 2026-12-17 par la règle VO7 de Q-3-7 — proposition devenue décision du mainteneur le même jour — : le chemin cliquable à la seule liste de l'assistant, texte seul ailleurs ; les phrases ci-dessous sur l'absence de lien décrivent l'état avant cette règle)* — **Aucun lien dans l'avertissement de saisie ; l'activité nommée par le magasin de 86-2 quand il est
  chargé.** Les avertissements d'une écriture s'affichent en notifications (`toast.warning(texte)`,
  `JournalEntryForm.svelte:1183`, `[id]/+page.svelte:508`) et en lignes de texte (assistant, compte rendu
  d'acceptation) : aucun ne porte de lien, et l'écran des activités est réservé à l'Administrateur. Le texte nomme la
  ligne, l'année, l'écran où saisir le taux, et l'activité résolue par le magasin des activités de 86-2 (C-2-4 : chargé
  par `VatCodeSelect`, lecture ouverte à tout rôle), sinon « l'activité de ce code » ; l'API rend `activityId`.
  Alternative : un bouton d'action de la notification ; un chargement des activités par chaque site d'affichage.
  Réversible : oui. *(Rédaction de la validation P1 : « il ne nomme pas l'activité », sur la prémisse fausse que le
  formulaire et l'assistant ne chargent pas la liste des activités, « réservée à l'écran de l'Administrateur » —
  rectifiée en P2 : 86-1b AC-4 ouvre `GET /vat-activities` à tout rôle, 86-2 C-2-4 la charge au sélecteur.)*
- **C-3-17** — **La route des parts suit le motif des services** (`services/mod.rs`, R1 à R8) : elle lit les lignes des
  livres ; `Exigence { Consultation, portee_mcp: None }`. Alternative : handler seul (écartée : le motif est la règle
  des lectures des livres, gardée par `tests/services_motif.rs`). Réversible : oui.
- **C-3-18** — **Contre-prestations reçues** : les parts se calculent sur la date des écritures (le convenu), quelle que
  soit la façon de décompter de l'année ; en reçu, l'année n'est pas servie au formulaire jusqu'à l'Epic 87 (C-0-11) et
  les parts de l'année le seront alors à ses règles. Limite écrite au manuel ; aucun refus. Réversible : oui.
- **C-3-19** — **Aucune figure au manuel** (alignement sur 86-2, C-2-11) : les captures de l'AC-18 vont aux journaux de
  la story ; une figure peut s'ajouter à 86-9. Réversible : oui.
- **C-3-20** — **Coût de la lecture des parts** : la route lit toutes les lignes `base` et `tax` codées `CH` de `N+1`
  années (le dépôt partagé, sans requête neuve) puis filtre en mémoire. Accepté (une société a quelques milliers de
  lignes codées par an ; lecture à l'ouverture du panneau et au changement d'année) ; si elle pèse, une requête de somme
  par code et par année se pose à son tour. Réversible : oui.
- **C-3-21** — **Un seul prédicat de désaccord de méthode** : celui de 86-1a (AC-10) ; la saisie l'appelle et pose son
  avertissement de ligne. La lecture des taux nets de la saisie est **une** fonction (`lire_taux_nets_in_tx`), appelée
  par `controler_tva_in_tx` et par l'assistant. Réversible : oui.
- **C-3-22** — **Deux formes pour `VAT_NET_RATE_METHOD_MISMATCH`** : à la route des taux nets (86-1b, AC-4),
  `{ code, params: { year, method, yearMethod } }` ; dans les avertissements d'une écriture (AC-7), la forme plate de
  `avertissement_json` (`{ code, line, group, activityId, year, rateMethod }`), comme les deux codes existants. Motif :
  chaque surface garde sa forme et sa table de libellés (`VAT_ACTIVITIES_WARNING_LABELS`, `VAT_ENTRY_WARNING_LABELS`) ;
  la méthode de l'année d'une écriture se lit de sa date. Alternative : `params` dans `avertissement_json` (rompt la
  forme des avertissements d'écriture, lue par l'audit et quatre sites d'affichage). Réversible : oui.
- **C-3-23** — **Le prédicat « TDFN ou taux forfaitaire » est `VatMethod::impot_au_decompte`, nom de 86-4a (AC-1)**,
  posé par cette story, développée avant 86-4a (ordre de l'epic) : définition et test à côté de `VatMethod`
  (`crates/kesh-core/src/accounting/vat_codes.rs`), appelé par AC-4, AC-5, AC-6 et `calculer_parts` (parts : les deux
  méthodes) ; les avertissements annuels restent sur `NetTaxRate` seul (C-0-13). Les deux `matches!` existants
  (`crates/kesh-core/src/accounting/vat_lines.rs:634`, `crates/kesh-core/src/accounting/vat_recoding.rs:188`) et le `match`
  de `service_documents_codes` (`crates/kesh-core/src/accounting/vat_lines_documents.rs:203-217`, dont le commentaire
  l. 199-201 attend ce prédicat de 86-3 ; 86-4a récrit la fonction avec `ServiParTdfn`, E86-20) restent à 86-4a, qui les convertit et réemploie le prédicat (86-4a AC-1 :
  « si 86-3 a déjà posé un prédicat équivalent, 86-4a le réemploie »). Alternative : trois `matches!` de plus, que
  86-4a ne connaîtrait pas. Réversible : oui.
- **C-3-24** — **Taux et parts à l'écran à la forme des taux de l'écran** (décision du mainteneur C-0-21, amendée par
  C-0-27 ; récrit à la validation P9 sur la forme livrée par 85-4b) : « 8,1 % » en `fr-CH` et « 8.1 % » en `de-CH`
  (espace ordinaire), « 8.1% » en `it-CH` et `en-CH` *(annoté le 2026-12-21, revue d'intégration de 86-3, LOW-3 :
  révisé par C-0-30, « 8.1 % » avec l'espace dans les quatre locales, forme du code)* ; le **nombre** par `formatSwissRate(valeur, locale)` (`frontend/src/lib/shared/utils/amount-format.ts:76`, nombre seul : « 6,2 » en `fr-CH`, « 6.2 » ailleurs), le **« % » par le gabarit** de chaque locale (`{ $x } %` en `fr-CH` et `de-CH`, espace ordinaire ; `{ $x }%` en `it-CH` et `en-CH`), règle livrée par 85-4b (AC-18) et gardée par `frontend/src/lib/shared/ecriture-des-taux.test.ts` (aucune espace insécable, l. 83) ; le taux net par `libelleTaux`, la part par la clé
  `vat-activities-shares-share`, le seuil par `{ $threshold }` des textes ; `formatSwissAmount` (et `Amount`) pour les
  montants ; aucun second formateur, aucune espace insécable ; l'API garde ses chaînes à point (`"6.20"`). Le seuil et le
  nombre de périodes des textes viennent de la réponse (variables des catalogues, aucun littéral). La clé
  `vat-activities-shares-percent` et `tauxCourt` + « % » des rédactions P4 à P8 sont retirés. Réversible : oui.
- **C-3-25** — **Classement de l'écran selon la règle d'interface du 10.12** (C-0-22) : le panneau des parts est une section
  de page à un champ (sélecteur d'année) ; la story ne prescrit ni formulaire de quatre champs ou plus, ni dialogue, ni fiche
  à historique ; aucun changement de forme. Réversible : oui.
- **C-3-27** — **Charte d'interface** (`charte-interface.md` de `main`, relue à la validation P9). Règles exercées par le
  panneau des parts (écran neuf) : AC8 (`<h2>`), TA1 (`ui/table`), TA2 (`Amount`, montants et parts à droite), TA6, TA7
  (*Réessayer*), TA12 (`StatusBadge`), FO8 (`Select`), CO2 (avertissements en ton « attention ») ; l'écran d'écriture et
  le dialogue des attributs de ligne ne changent pas d'apparence (AC-14b) : aucune règle à y appliquer. **Écarts
  laissés** : VO7 : **conforme** à la décision du mainteneur sur Q-3-7 (chemin à noms cliquables pour l'Administrateur là où l'écran porte des liens, chemin en texte dans ses notifications, « Demandez à l'administrateur… » sans lien pour les autres rôles) ; FO8 — le sélecteur d'année emploie le `Select` existant, la cible de la charte étant `SelectField` (à créer, Epic 100, § 13) ; ME4 — les avertissements annuels sont des lignes de texte du panneau, faute de `Notice` (à
  créer, charte § 13). Réversible : oui.
- **C-3-28** — **Les sites qui jettent les avertissements de `controler_tva_in_tx`** (pré-passe des documents, 85-7a ;
  décision de codage d'une diminution, 85-5) lisent aussi les taux nets, sans effet : aucune exclusion n'est ajoutée
  (une condition de plus dans `controler_tva_in_tx` pour épargner une requête rendrait la fonction dépendante de son
  appelant). Alternative : un paramètre « avertissements voulus ». Réversible : oui.
- **C-3-26** — **Un prédicat de méthode côté écran, posé par 86-3** (reprise 86-4b P1) : `methodeTdfn`
  (`vat-settings/tdfn-method.ts`, AC-14b), appelée par `JournalEntryForm.svelte` et `LineAttributesDialog.svelte`.
  Motif : 86-3 précède 86-4b (ordre de l'epic) et la reprise attribue à 86-3 les fichiers de l'écran d'écriture ; 86-4b
  réemploie la fonction dans `parTdfn`. Alternative : laisser les deux comparaisons littérales et en faire un troisième à
  86-4b (écartée par la reprise). Réversible : oui.
- **C-3-29** — **Liste close de la base** (décision Q-3-1, point 2) : entrent les lignes `base` des codes d'activité et
  des codes de vente au chiffre **220** (exportations, prestations exonérées dont le lieu est en Suisse) ; n'entrent pas
  les chiffres **221** (lieu à l'étranger : *déduit*, a contrario de l'Info TVA 12, ch. 1.3.1), **225** (transferts en
  procédure de déclaration : non établi, Q-3-9), **230** (exclues, art. 21 LTVA), **205** (option, interdite en TDFN par
  l'art. 77 al. 2 OTVA), **235** (diminutions, codes d'une année en effective ; en TDFN la diminution se code à l'activité, Q-0-2), **280** et **900/910** (non-contre-prestations, art. 18 al. 2 LTVA : *déduit*). Lu par le
  genre et le chiffre du code, jamais par son nom (règle générique). Alternative : ajouter 225 (Q-3-9). Réversible : oui.
  *(Récrit le 2026-12-17 par les décisions du décideur TVA sur Q-3-9 et les points confirmés : **entrent** les lignes
  `base` des codes d'activité et des codes de vente aux chiffres **220** et **225** ; **n'entrent pas** 221, 230, 205,
  235, 280, 900, 910 — 221 et les non-contre-prestations confirmés hors base. La phrase « n'entrent pas … 225 »
  ci-dessus est périmée.)*
  *(Annotation du 2026-12-19 sur Q-4c-1 **retirée** le même jour : la recherche Q-3-1 établit que l'art. 77 al. 2 OTVA
  interdit d'opter en TDFN (extension au taux forfaitaire : décision du coordinateur, base légale à confirmer, AC-3b
  précision P17) ; la vente à option (205) n'est donc **ni proposée ni offerte** à la saisie en TDFN et au forfait (AC-3b), et son exclusion de la base des parts reste.)*
- **C-3-30** — **Le numérateur d'une activité ne compte que ses lignes de code d'activité** : une exportation porte un
  code au chiffre 220, sans activité ; elle grossit le total sans être rattachée à une activité. Motif : le modèle
  (conception § 1.1) ne donne pas d'activité à un code exonéré ; l'attribuer demanderait une colonne ou une saisie
  neuves. Conséquence : un exportateur voit les parts de ses activités **réduites** de ses exportations, et un
  dépassement régulier peut lui échapper — **et, à l'inverse, une caducité pourrait lui être annoncée à tort** (activité
  dont l'essentiel est exporté, chiffre d'activité sous le seuil), d'où la garde de prudence de C-3-32 — écrit au manuel
  (AC-16), question au décideur (Q-3-8). Réversible : oui.
  *(Récrit le 2026-12-17 par la décision Q-3-8 du décideur TVA : le numérateur d'une activité compte ses lignes de code
  d'activité **et ses exportations rattachées** (champ facultatif de la ligne, porté par 86-3b) ; une exportation non
  rattachée grossit le total et la ligne « exportations non ventilées par activité », et la garde par majorant la
  compte. Le motif « le modèle ne donne pas d'activité à un code exonéré » reste juste : l'activité est sur la ligne, non
  sur le code.)*
- **C-3-31** — **Codes d'avertissement gardés, sens resserré, forme de la réponse changée** : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`
  et `VAT_NET_RATE_LAPSED` gardent leur nom (fichier d'epic, 86-2, 86-5b, ex-86-6 les citent) ; le premier ne vise plus
  l'année seule mais trois années consécutives. La réponse de `…/shares` passe à `years[]` et `activities[].shares[]`
  (le `total` à la racine, `turnover` et `sharePct` par activité disparaissent) ; les avertissements portent
  `firstYear`, `lastYear` et `lapsedFrom` / `rateRequiredFrom` (champ neuf). La route n'est pas encore livrée : aucun
  client n'en dépend ; les fiches qui citent l'ancienne forme (86-5b D-9) sont signalées. Alternative : renommer le
  premier code (`…_REGULARLY_ABOVE_THRESHOLD`), écartée : un nom de plus à propager pour un sens que la doc porte.
  Réversible : oui.
- **C-3-32** — **Deux gardes de prudence sur la caducité** (validation P11 ; le décideur TVA, Q-3-1 point 3, ne les a pas
  traitées) : (a) l'art. 86 al. 3 OTVA additionne les activités **au même taux**, et la caducité (al. 4) vise « une activité
  (ou des activités au même taux) » : comparer une activité seule au seuil annoncerait une caducité que la somme dément ;
  (b) une exportation n'a pas d'activité (C-3-30) : le chiffre d'une activité très exportatrice est sous-évalué. Dans les
  deux cas l'erreur serait **un « vous devez l'annoncer à l'AFC » faux** — le pire sens, car le taux propre se perdrait.
  Mais l'avertissement manqué a lui aussi un coût : l'obligation d'annoncer la caducité est **toujours** établie
  (recherche § 7.3, tableau, et § 7.4 ; décision Q-3-1 : deux avertissements là où la loi crée une obligation), et l'AFC
  contrôle après coup, avec retrait rétroactif possible (recherche § 1.2). D'où une garde qui ne tait l'avertissement que **là où la caducité n'est pas certaine**.
  Règle : pas de `TauxCaduc` si la somme des activités de même taux net (valeur de l'année `Y`) dépasse le seuil une année
  de la chaîne, ni si cette somme **augmentée du chiffre exonéré de l'année** le dépasse (majorant : le pire
  rattachement possible des exportations, Q-3-8). *(Validation P12 : la forme de la P11 — aucune caducité dès qu'une année
  porte un chiffre exonéré non nul — taisait l'avertissement dû de tout assujetti qui exporte un franc ; remplacée.)* Le
  majorant compte aussi le chiffre des activités sans taux de l'année `Y` (absent ou d'une autre méthode : taux inconnu,
  elles pourraient avoir le même) et borne le solde exonéré à 0 par le bas. *(Validation P13 : la limite « sans taux
  n'entre dans aucune somme » de la P12 laissait paraître un avertissement là où la caducité n'est pas certaine.)* Le `DepassementRegulier` n'est pas gardé de même (une activité sans taux propre se
  juge seule ; Q-3-10). Limites écrites au manuel (AC-16). Alternatives : aucune garde (écartée : avertissement faux
  possible) ; garde sur tout chiffre exonéré non nul (écartée : tait un avertissement dû). Réversible : oui (retirer les
  deux conditions de la règle 6).
  *(Précisé le 2026-12-17 par les décisions du décideur TVA : garde **gardée** (Q-3-10) ; le majorant compte le chiffre
  exonéré **non ventilé** (une exportation rattachée est déjà au chiffre de son activité, Q-3-8) et le chiffre **225**
  (entré dans la base, Q-3-9), chacun borné à 0 par le bas ; le dépassement régulier reste jugé activité par activité.)*
- **C-3-33** — **Filtre « vente imposable sans activité » de la proposition et du sélecteur** (décision de
  l'orchestrateur sur Q-4c-3 de 86-4c, 2026-12-19 ; AC-3b). *Contexte* : 86-4c refuse à la validation d'une facture en
  TDFN ou au taux forfaitaire (convenu) une ligne de vente imposable sans activité ; la proposition et le sélecteur
  offraient encore ce code, et conduisaient au refus. *Retenu* : le filtre vit dans **les** règles de méthode existantes
  (`proposer_code` à côté d'`offert_a_la_methode` ; `codeOffertALaMethode` à l'écran), pour toute proposition et tout
  sélecteur à une date en TDFN ou au forfait, sans lire la contre-prestation ; l'activité entre dans
  `EntreeProposition` (aucun champ sur `CodeLu`) ; une valeur gardée reste affichée sans marque neuve (`etatDuCode`
  inchangé : la marque « hors méthode » dit que le code n'est pas valide pour la méthode, ce qui est faux ici ; le refus
  de 86-4c et le signal du formulaire TDFN disent le reste). *Alternatives* : filtrer à la seule facture (genre `Vente`)
  — laisse la saisie proposer un code que le formulaire TDFN ne sait pas compter ; une marque neuve au sélecteur — une
  clé et un état de plus pour un cas que le filtre rend rare. *Réversible* : oui (retirer la condition des deux règles).
  **La vente à option (205) n'est ni proposée ni offerte en TDFN ni au forfait** (art. 77 al. 2 OTVA, établi par la
  recherche Q-3-1 pour la TDFN ; extension au forfait : décision du coordinateur, à confirmer, AC-3b précision P17 ; elle remplace la décision Q-4c-1) : même endroit, même fonction pure, règle fondée sur le chiffre 205
  (`vat_form::CHIFFRE_OPTION`) et la méthode de la date, non sur les méthodes du code ; un code déjà porté reste affiché ;
  elle reste exclue de la base des parts (C-3-29).
- **Q-3-10** — **Au décideur TVA** : l'addition des activités au même taux (art. 86 al. 3) doit-elle aussi jouer pour
  le dépassement régulier, et la garde « exportations » par majorant (C-3-32 (b)) est-elle voulue ? *Réponse retenue* :
  gardes de C-3-32, rien de plus. **Recommandation** : confirmer ; si une exportation peut être rattachée à une activité
  (Q-3-8), la garde (b) tombe.
  **Tranchée par le décideur TVA le 2026-12-17** : la garde par majorant est **gardée** ; l'avertissement ne paraît que
  si la caducité est **certaine** ; rien de plus (pas d'addition au même taux pour le dépassement régulier). *La phrase
  « la garde (b) tombe » est périmée* : le champ de Q-3-8 est facultatif, la garde reste pour le chiffre non ventilé et
  pour le chiffre 225 (C-3-32 précisé).
- **Q-3-8** — **Une exportation entre-t-elle aussi au chiffre de son activité** (numérateur), et non seulement au total ?
  L'Info TVA 12 (ch. 15.1, 15.3) mesure « la part de chaque activité au chiffre d'affaires total […] y compris les
  prestations exonérées » sans dire si l'exportation d'une activité compte à cette activité. *Réponse retenue* : non
  (C-3-30, le modèle ne le permet pas sans colonne neuve). **Recommandation au décideur TVA** : confirmer, ou décider
  qu'un code exonéré puisse porter une activité (epic de suite). Réversible : oui.
  **Tranchée par le décideur TVA le 2026-12-17 : oui** — une exportation compte à la part de son activité, par un champ
  « activité » **facultatif** sur les lignes d'exportation ; non renseigné, l'exportation figure à la ligne
  « exportations non ventilées par activité » et au majorant. Le champ est porté par une story à part de l'epic,
  **86-3b** (plutôt qu'un report, comme la décision le demande si le champ fait sortir 86-3 de sa taille) ; 86-3 livre le
  calcul et l'affichage (AC-9 règle 1 et 6, AC-11, AC-12). *La réponse retenue « non » est remplacée.*
- **Q-3-9** — **Les transferts en procédure de déclaration (chiffre 225, art. 38 LTVA) entrent-ils dans la base ?** Ce
  sont des prestations imposables déclarées sans paiement d'impôt ; la recherche ne l'établit pas. *Réponse retenue* :
  non (C-3-29). **Recommandation** : les compter (prestations imposables), à confirmer par le décideur TVA ; le
  changement tient en un chiffre dans la liste close.
  **Tranchée par le décideur TVA le 2026-12-17 : oui** — le chiffre 225 entre dans la base (au total, sans activité ; au
  majorant de la règle 6 (b) ; ligne « Transferts en procédure de déclaration » du tableau). *La réponse retenue « non »
  est remplacée.*

### Choix du développement (2026-12-21)

- **C-3-34** — **Champ de l'entrée de la proposition** (AC-3b, choix de T0) : `EntreeProposition.codes_a_activite:
  &[i64]` (les identifiants, parmi les codes lus, qui portent une activité), rempli par `proposer_code_du_defaut`
  depuis `lus` et par le recodage depuis un champ neuf `CodesLus.codes_a_activite` (même lecture). La fermeture
  `admis` d'`equivalent_pour_la_methode` reçoit désormais `(id, &CodeLu)`. Aucun champ sur `CodeLu`. Huit
  constructions d'`EntreeProposition` recomptées (deux en production, six en tests), toutes complétées. Réversible.
- **C-3-35** — **`lire_parts` dans `repositories/vat_activities.rs`** (dépôt des activités de 86-1a, comme le dit
  l'AC-10) ; la règle « l'année en cours n'est jamais comptée » écrite une fois, `fin_de_la_chaine` /
  `debut_du_tableau` de `kesh-core`, appelées par `calculer_parts` et par `lire_parts` (ordre des activités : actives,
  porteuses d'un taux de l'année ou d'une ligne du tableau, par numéro). Réversible.
- **C-3-36** — **Le chemin du menu de l'avertissement** (AC-14, choix de T0) : le gabarit
  `journal-entries-vat-warning-net-rate-missing` porte `{ $path }`, rendu par une clé de texte
  `journal-entries-vat-net-rate-path` (« Paramètres → TVA → Activités » dans chaque locale) — **une clé de plus** que
  les trois de l'AC-15, texte et non lien. `vatWarningSegments` coupe le gabarit à l'endroit du chemin et lie les
  trois noms (`/settings`, `/settings/vat`, `VAT_ACTIVITIES_HREF` de 86-2) ; `vatWarningText` reste la seule source
  des gabarits. Le gabarit « autres rôles » est l'entrée `VAT_NET_RATE_MISSING_OTHER` de `VAT_ENTRY_WARNING_LABELS`
  (aucun code du serveur : choisie par `vatWarningText` quand le rôle n'est pas Administrateur). Activité non résolue :
  clé `journal-entries-vat-net-rate-unknown-activity` (« de ce code »). Réversible.
- **C-3-37** — **Espace avant « % » dans les quatre locales** : la règle livrée par 85-9 (#2053,
  `ecriture-des-taux.test.ts`, « une espace ordinaire avant « % » dans chacune des quatre langues ») prime sur les
  textes it-CH et en-CH de l'AC-15 (« { $threshold }% ») : « { $threshold } % » et « { $share } % » partout. Les deux
  clés de 86-2 qui collaient encore le « % » en it-CH et en-CH (`vat-codes-select-option-activity`,
  `vat-activities-refusal-net-rate-technical-mismatch`) faisaient rougir cette garde depuis la reprise de l'Epic 85 :
  corrigées dans cette branche (commit de l'écran), signalé au coordinateur.
- **C-3-38** — **Erreur de chargement du panneau** : phrase et bouton *Réessayer*, au patron de la section des
  activités de 86-2 (`text-destructive` + `Button`), non `Notice` (son inventaire clos ne grandit que par un
  déploiement voulu). Sélecteur d'année : `NativeSelect` (règle D1 de l'Epic 98, `formulaires-inventory`), non
  `Select`. Réversible.
- **C-3-39** — **E2E, point 2 de l'AC-17** : les trois années closes ne sont pas montées par écritures (exercices
  passés, codes employés que le nettoyage ne retire plus) ; la réponse de la route est substituée par `page.route`
  (trois années, puis deux), l'écran ne recalculant rien. La route et son calcul sont gardés par
  `vat_activity_shares_e2e.rs` (forme exacte, deux et trois années, caducité, base, année en cours). Écart à l'AC-17.
- **Q-3-11** — *Aucune question produit neuve.*

## Notes de version (à assembler à la release)

- **Saisie en TDFN et au taux forfaitaire** : le code d'activité est proposé par l'équivalent du code par défaut du
  compte ; un code de vente imposable sans activité n'est plus proposé ni offert au sélecteur, ni un code de vente à
  option (chiffre 205 ; l'option est interdite en TDFN, art. 77 al. 2 OTVA, et non offerte au forfait par prudence) ; les exportations et les autres ventes à
  chiffre le restent ; une ligne d'activité sans taux net pour son année est **avertie** (`VAT_NET_RATE_MISSING`), ou dont le taux
  est d'une autre méthode (`VAT_NET_RATE_METHOD_MISMATCH`) — l'écriture est enregistrée, l'avertissement va à l'audit.
  Le texte de l'avertissement dit où saisir le taux (*Paramètres → TVA → Activités*) ; les rôles autres que l'Administrateur lisent « Demandez à l'administrateur de saisir le taux net… », sans chemin (Q-3-7).
- **Parts des activités** : *Paramètres → TVA → Activités* montre, pour information, la part de chaque activité dans
  le chiffre d'affaires TVA comprise sur trois années civiles — exportations et prestations exonérées dont le lieu est en
  Suisse et transferts en procédure de déclaration compris, prestations exclues non comprises ; une exportation rattachée
  à son activité (86-3b) compte à sa part, les autres paraissent à la ligne « exportations non ventilées par activité » —
  (TDFN et taux forfaitaire), et, **en TDFN seulement**, avertit
  dans deux cas : un taux propre sous 10 % trois années civiles de suite, les activités au même taux additionnées (à
  annoncer à l'AFC, art. 86 al. 3 et 4 OTVA ; seulement quand la caducité est certaine : rien quand les exportations
  non ventilées ou les transferts en procédure de déclaration pourraient changer le verdict), une
  activité sans taux propre au-dessus de 10 % trois années de suite (taux à demander dans le décompte dès le 1er janvier
  suivant). Rien pour une ou deux années ; l'année en cours n'est pas comptée. Le taux net reste un réglage saisi
  d'après l'autorisation de l'AFC : Kesh ne l'ajoute, ne le retire ni ne le modifie jamais.
- **API** (ajouts) : `GET /api/v1/vat-activities/shares?year=` (parts sur trois années, `years[]`, et deux codes
  d'avertissement annuels) ; deux codes d'avertissement neufs dans `warnings` des écritures et de l'assistant.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), 2026-12-21, reprise du travail partiel `1006c10fd` (relu : module
`vat_activity_shares.rs` gardé et testé, variantes `NetRateMissing` / `NetRateMethodMismatch` et relais
`est_de_taux_net` gardés).

### Debug Log References

Journaux sous `kesh-gate-logs/epic-tva/epic-86/e863/` : `core-3b-2.log`, `clippy.log`, `full-1.log`, `cible-2.log`,
`final.log` (nextest complète au dernier commit de code), `final/` (gate frontend), `e2e-1/`, `e2e-2/`, `vitest-1..3.log`,
`front-check.log`. Captures : `kesh-gate-logs/epic-tva/epic-86/86-3/captures/86-3-0*.png` (thème clair).

### Completion Notes List

- **Gates réellement exécutés** (dernier commit de code `6f67d0861`, périmètre : la branche) :
  `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert ;
  **nextest complète** (place 2, base remise à zéro) : **9746 exécutés, 9745 verts, 1 rouge, 35 ignorés** — le rouge est
  `kesh-db::ecritures_de_documents_closes l_inventaire_des_ecritures_de_documents_est_clos`, portant sur trois sites de
  v0.27.0 seulement (`reconciliation_vat.rs create_in_tx`, `vat_returns.rs create_in_tx` et `reverse_owned_in_tx`) :
  **échec connu de l'epic, hors story** (message du coordinateur, correctif en cours sur l'epic) ; aucun site de 86-3 ;
  gate frontend (`front.sh 3 final`) : check 0 erreur, lint-i18n-ownership vert, build vert, **test:unit 10823 verts,
  4 rouges** — les deux gardes d'inventaire `formulaires-inventory` (`<select>` brut) et `dates-inventory` (date
  native), qui nomment `VatActivitiesSection.svelte` de 86-2 (aucun `<select>` ni date ajouté par 86-3) : défaut de
  l'epic hors story, signalé ; **E2E partiel** : `vat-tdfn-saisie.spec.ts` (neuf, vert après correction de son attendu,
  `e2e-2`), `journal-entry-vat-codes`, `vat-assistant`, `vat-recoding`, `vat-activities` : 13 verts (`e2e-1`).
- **Tests d'abord / rouges constatés** : les tests neufs de `kesh-core` (AC-3b, AC-4, AC-9) écrits avant la compilation
  du code (rouge de compilation constaté au premier passage, `core-3b.log`) ; le filtre de l'AC-3b a fait rougir le test
  existant `le_defaut_inactif_ou_non_valide_cede_a_son_equivalent` (`core-3b-2.log`), puis les e2e
  `la_proposition_d_un_code` et `banque_tdfn_base_seule` (`full-1.log`) — preuve que la règle mord. Les tests de garde
  de l'existant (AC-1, AC-3, AC-8) passent sans code neuf.
- **Tests existants remontés avec un code d'activité** (liste close, recomptée par les rouges) :
  `vat_lines_tests.rs::le_defaut_inactif_ou_non_valide_cede_a_son_equivalent` (plus une sonde « sans activité →
  `AUCUNE` ») ; `vat_recoding_e2e.rs::proposition_par_equivalence_en_tdfn` ; `journal_entries_vat_e2e.rs::
  la_proposition_d_un_code` ; `common/tva_contrepartie.rs::code_vente_trois_methodes` (`banque_tdfn_base_seule`) ;
  `journal_entries_vat_assistant_e2e.rs::code_vente_tdfn` (activité posée par SQL). `documents_tdfn_e2e.rs` : un taux
  net 2025 posé au montage (sinon `VAT_NET_RATE_MISSING` partout), `changer_annee` aligne la méthode du taux.
  Aucune assertion affaiblie. Gardes recomptées : `lexique_sondes` (+1 `mod tests`), `services_motif::ac10_vi` (25 → 26
  fichiers), `i18n-keys` (`sitesTotal` 5790 → **5813**, `sitesGabarit` 35 → 36, familles complétées),
  `i18n-libelle-en-dur` (263 → 264, `conforme` 238), `ecriture-des-taux` (trois clés à l'`INVENTAIRE`).
- **Test 14 de 86-4a** (C-4a-14, reprises croisées) écrit : `documents_tdfn_e2e.rs::facture_tdfn_taux_net_manquant_averti`
  (facture, avoir, solde ; rang de la première ligne du code ; aucun `documentLine`) — vert.
- **Écarts à la fiche** : C-3-36 (une clé de texte de plus pour le chemin, deux pour « autres rôles » et « de ce code ») ;
  C-3-37 (espace avant « % » en it-CH / en-CH, règle de 85-9) ; C-3-38 (`NativeSelect`, erreur sans `Notice`) ; C-3-39
  (E2E, point 2 par réponse substituée) ; le geste « attributs de ligne » n'a pas de test e2e propre (il passe par
  `controler_tva_in_tx`, comme `POST`/`PUT`). **Mutations** de la fiche : non jouées une à une ; les tests nommés aux
  bornes existent (seuil 9,99/10,00/10,01/10,004, deux/trois années, taux propre, même taux, majorant, année en cours,
  rupture, forfait). Greps de contrôle (mutation 8) : `grep -nE "\b(220|221|225|230|235|205|280|900|910)\b"
  crates/kesh-core/src/accounting/vat_activity_shares.rs` → aucune occurrence ; `\b(10|3)\b` → aucune occurrence de
  ces sens (constantes lues de `kesh_vat::droit`).
- **Choix** : C-3-34 à C-3-39 (section « Choix autonomes »). **Questions produit** : aucune neuve.

### File List

Serveur : `crates/kesh-core/src/accounting/{mod.rs, vat_activity_shares.rs, vat_activity_shares_tests.rs (neuf),
vat_lines.rs, vat_lines_documents.rs, vat_lines_tests.rs, vat_lines_documents_tests.rs, vat_recoding_tests.rs}` ;
`crates/kesh-db/src/repositories/{vat_lines.rs, vat_activities.rs, vat_recoding.rs}` ;
`crates/kesh-db/tests/{vat_activity_shares_repository.rs (neuf), lexique_sondes.rs}` ;
`crates/kesh-api/src/{lib.rs, routes/journal_entries.rs, routes/vat_activities.rs, services/mod.rs,
services/parts_activites.rs (neuf)}` ; `crates/kesh-api/tests/{journal_entries_vat_e2e.rs,
journal_entries_vat_assistant_e2e.rs, vat_recoding_e2e.rs, documents_tdfn_e2e.rs, services_motif.rs,
vat_activity_shares_e2e.rs (neuf), common/tva_contrepartie.rs}`.
Écran : `frontend/src/lib/features/vat-codes/{vat-code-select.ts, vat-code-select.test.ts}` ;
`frontend/src/lib/features/vat-settings/{tdfn-method.ts, tdfn-method.test.ts}` (neufs) ;
`frontend/src/lib/features/journal-entries/{JournalEntryForm.svelte, LineAttributesDialog.svelte, VatAssistant.svelte,
vat-assistant.ts, vat-entry-warnings.ts, vat-entry-warnings.test.ts, journal-entries.types.ts}` ;
`frontend/src/routes/(app)/journal-entries/[id]/+page.svelte` ;
`frontend/src/lib/features/vat-activities/{VatActivitySharesPanel.svelte, VatActivitySharesPanel.test.ts (neufs),
VatActivitiesSection.svelte, VatActivitiesSection.test.ts, vat-activities-labels.ts, vat-activities-labels.test.ts,
vat-activities.api.ts, vat-activities.api.test.ts, vat-activities.types.ts}` ;
`frontend/src/lib/shared/{i18n-keys.test.ts, i18n-libelle-en-dur.test.ts, ecriture-des-taux.test.ts}` ;
`frontend/tests/e2e/vat-tdfn-saisie.spec.ts` (neuf) ; `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`.
Documentation : `docs/api-external.md`, `docs/manual/fr/chapitres/utilisateur/{ecritures-comptables.tex,
rapports-comptables.tex}` (aucun PDF).

## Change Log

- 2026-12-10 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète ; 1 HIGH, 6 MEDIUM, 7 LOW avant remédiation ; tous les MEDIUM et plus
  viennent de la fiche d'origine, aucun d'une remédiation). Remédié : (1) HIGH — les avertissements des 10 % et de la
  caducité ne valent plus au taux forfaitaire (C-0-13 ; AC-9 règles 3, 4, 7 et tests, AC-11, AC-12, Q-3-5, mutation 9,
  notes de version) ; (2) MEDIUM — l'assistant ferme sa transaction avant les contrôles : lecture des taux nets scindée
  (`lire_taux_nets_in_tx`) et faite avant le `rollback` (AC-5, AC-6) ; (3) MEDIUM — le lien de l'AC-14 était
  impossible (notifications, page réservée à l'Administrateur) : texte qui nomme l'écran, texte sans activité (AC-13,
  AC-14, AC-17, C-3-16) ; (4) MEDIUM — le panneau remplit les emplacements de 86-2 (C-2-13) et complète sa table de
  libellés au lieu d'un second tableau (AC-12) ; (5) MEDIUM — nom `avertissements_taux_net` déjà pris par 86-1 et
  prédicat de méthode écrit deux fois : renommée `avertissements_taux_net_des_lignes`, prédicat de 86-1 appelé (AC-4,
  C-3-21) ; (6) MEDIUM — `codes_des_lignes` ne porte pas l'`activity_id`, `list_by_company` prend un pool : lecture par
  `find_by_ids_for_company`, `Executor` demandé (AC-10, Dépendances) ; (7) MEDIUM — la route lit les livres : motif des
  services (AC-11, C-3-17, T5). LOW : constantes en `u32` (règle 5), `aujourd_hui` retiré de `lire_parts`, règle 9
  inexistante, `list_for_company_year` nommée, reçu (C-3-18), figure du manuel (C-3-19, AC-16), coût (C-3-20),
  chemin de `i18n-keys.test.ts`, contrepartie de rapprochement résolue, « Deux codes » → « Quatre codes » (AC-19).
  Statut : `drafted` (findings au-dessus de LOW).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW avant
  remédiation). MEDIUM : (M1, **recyclé**, né du M3 de la P1) le panneau remplissait une cellule par ligne de la liste
  de 86-2, que 86-2 C-2-13 a retirée → tableau propre au panneau dans la zone `vat-activities-shares-slot`, activités
  nommées par la réponse (AC-12, Dépendances 86-2 ; reprise 86-2 P1) ; (M2, **recyclé**, né du M2 de la P1) C-3-16
  reposait sur une prémisse fausse (« le formulaire ne charge pas la liste des activités, réservée à
  l'Administrateur ») : `GET /vat-activities` est ouvert à tout rôle (86-1b AC-4) et le magasin de 86-2 (C-2-4) est
  chargé par `VatCodeSelect` → `vatWarningText` reçoit un résolveur facultatif, l'activité est nommée quand elle est
  connue, repli sinon (AC-13, AC-17, C-3-16) ; (M3, **recyclé**, né de la réécriture de la dépendance 86-4 en P1) la
  dépendance 86-4 disait que 86-4 appelle les deux fonctions et parlait des `details` d'un refus : 86-4a AC-11 relit
  `vat_warnings` de l'écriture, sans appel ni refus → réécrite (Dépendances 86-4a, 86-4b) ; (M4, fiche d'origine)
  dérogation de splitting non alignée sur C-0-15 (reprise) → motif C-0-15 et deux contreparties ; (M5, fiche d'origine,
  vue par 86-4a AC-1) le prédicat « TDFN ou taux forfaitaire » aurait été écrit en `matches!` dans trois sites neufs
  avant que 86-4a ne pose `VatMethod::impot_au_decompte` → cette story le pose sous ce nom (C-3-23, AC-4, AC-5, AC-6,
  AC-9 règle 7, Pièges, tests). LOW : renvois « 86-1 », « 86-4 », « 86-7 », « 86-8 » précisés après C-0-16 et C-0-17
  (86-1a, 86-1b, 86-4a, 86-4b, ex-86-7, ex-86-8 ; fichier de route de 86-1b ; `list_by_company` déjà générique en
  86-1a AC-12) ; `CodeLu` sans `activity_id` dit sans condition (AC-4) ; affichages `VatAcceptWarnings.svelte` et
  `vat-recoding.ts` inventoriés, ligne « imports de prestataires » de l'inventaire résolue (`provider_accept.rs:1892-1896`) ;
  année de l'avertissement lue de `reglage.year` (AC-4) ; manuel : la ligne 415 porte le montant de la correction
  (reprise 86-5a D-2) ; deux formes de `VAT_NET_RATE_METHOD_MISMATCH` motivées (C-3-22). Reprises croisées appliquées :
  86-2 P1 (magasin, zone sans cellule), 86-1 P1/P2 (nom `avertissements_taux_net` inchangé ; `CodeLu`), 86-6 P1 (test
  « année `FlatRate`, 30 % » présent : AC-9, AC-11), C-0-15, C-0-16, C-0-17. **Signal de splitting** : trois défauts
  recyclés, contrepartie (2) de C-0-15 remplie — découpage 86-3a / 86-3b à décider par l'orchestrateur (§ Dérogation).
  Statut : `drafted` (findings au-dessus de LOW).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW avant
  remédiation). MEDIUM : (M1, **recyclé**, né de la remédiation P2 du M4) la Dérogation ouvrait un découpage en 86-3a /
  86-3b sur défaut recyclé, contraire à C-0-18 (borne de dix stories atteinte : signal déclaré au Project Lead, aucune
  sortie ni découpage) → point 2 réécrit ; (M2, **recyclé**, même origine) le temps (i) « AC-1 à AC-11 » englobait le
  test Vitest de l'AC-2 → AC-2 au temps (ii), T1 et T6 corrigés ; (M3, fiche d'origine, C-0-18) renvois « 86-6 » non
  passés en « ex-86-6 (epic de suite) » (C-0-13, Dérogation, AC-9, AC-11, Dépendances, Q-3-5) ; (M4, fiche d'origine)
  un taux propre d'une autre méthode (`flat_rate`, `own_rate = true`) en année TDFN faisait taire `AuDelaDuSeuil` et
  `TauxCaduc` → règles 3 et 4 de l'AC-9 exigent la méthode `net_tax_rate`, test et mutation 10 ajoutés ; (M5, fiche
  d'origine, C-0-18) renvois « 86-5a » précisés en 86-5a1 (calcul, blocage du formulaire, 415) et 86-5a2
  (`VAT_NET_RATE_FROZEN`) dans le Contexte, la Séquence, les Dépendances, les Pièges, Q-3-2 et le manuel (AC-16).
  LOW remédiés : `vat-code-select.ts` `:276` → `:283` (`texteDeValeur`) et `:296` → `:297` ; `vat_lines.rs` `:172` →
  `:173` (`SourceProposition::Equivalence`) ; chemins complets de `vat_recoding.rs:186` et `vat_lines.rs:556`
  (`crates/kesh-core/src/accounting/`) ; chemins `journal-entries/` (assistant) et `vat-settings/` (`VatSettingsScreen`) ;
  « Deux codes » est à la l. 544 (AC-19) ; signature `vatWarningText(w, rangs, parId?)` (AC-13) ; Dépendances 86-5a :
  `calculer_parts` réemployé pour les seuls avertissements de la réponse, parts jamais recopiées (C-0-19). Grep de la
  valeur après chaque patch (`86-6`, `86-5a`, `vat-code-select.ts:`, `vat_recoding.rs:186`, `own_rate = true`) ; restent
  l'historique (ligne 8, entrées des passes passées). Reprises croisées de 86-3 : toutes lues ; la reprise « AC-1 à 11,
  puis AC-12 à 19 » est tenue, à une précision près (AC-2 au temps (ii)). Statut : `drafted` (findings MEDIUM remédiés,
  non recontrôlés par une passe suivante).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 3 MEDIUM, 2 LOW avant
  remédiation). MEDIUM : (M1, fiche d'origine, décision C-0-21) l'affichage des taux, des parts et du seuil n'était pas
  dit à la française (« 8,1 % ») ni rattaché au formatage existant (`formatVatRate` rend « 8.10% ») → AC-12 (`tauxCourt`,
  `formatSwissAmount`, variables `$threshold`, `$periods`, `$year` sans littéral), AC-15, AC-16, AC-17, AC-18, AC-19, C-3-24 ;
  (M2, fiche d'origine, décision C-0-22) aucun classement des formulaires et dialogues de l'écran → bloc « Règle d'interface
  du 10.12 » de l'AC-12 et C-3-25 (panneau de page à un champ, aucun dialogue) ; (M3, fiche d'origine, reprise croisée
  « Depuis 86-5b P1 » non appliquée) le texte d'un avertissement annuel n'était pas exporté hors du panneau alors que 86-5b
  l'appelle → fonction pure `vatActivityWarningText` de `vat-activities-labels.ts` et `getVatActivityShares` exporté (AC-12,
  test Vitest). LOW remédiés : année des textes passée en chaîne (jamais groupée) ; chaînes décimales de l'API à point
  dites au `docs/api-external.md`. Les remédiations de la P3 (M1 à M5 et LOW) relues au code : aucune ne porte de défaut,
  aucun recyclage. Grep de la valeur après patch (`10 %`, `8.1`, `formatVatRate`, `thresholdPct`, `texte`). Statut : `drafted`
  (trois MEDIUM remédiés, non recontrôlés par une passe suivante).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW avant
  remédiation). MEDIUM : (M1, **recyclage** : vient de la remédiation M1 de la P4) l'AC-12 prescrivait pour les cellules
  du tableau « `tauxCourt` puis « % » » avec espace insécable, sans dire d'où vient le « % » : écrit dans le code, il
  imposait l'usage français aux quatre locales, contre l'AC-15 (« le « % » suit l'usage de chaque locale ») et contre les
  catalogues existants (`vat-codes-select-option-foreign` : `{ $rate } %` en `fr-CH`/`de-CH`, `{ $rate }%` en
  `it-CH`/`en-CH`) → clé `vat-activities-shares-percent = { $value } %` par locale, aucun « % » ni espace dans le code
  (AC-12, AC-15, C-3-24) ; la part et le taux portent tous deux la forme. LOW remédiés : signature de
  `vatActivityWarningText` (elle lit aussi `year` et `lapsedFrom`, qui choisissent la variante de la caducité ; test des
  deux variantes) ; espace insécable U+00A0 attendue par le Vitest et l'E2E (AC-12, AC-17) ; nom du fichier de test
  `vat-activities-labels.test.ts` au tableau des tests ; C-3-24 et C-3-25 replacées après C-3-23. Remédiations de la P4
  relues au code : `tauxCourt` (`vat-code-select.ts:168`, `maximumFractionDigits: 4`, `useGrouping: false` : « 10.00 » →
  « 10 »), `formatSwissAmount` (`balance.ts:244`), `formatVatRate` (`products/product-helpers.ts:43`), réponse de l'AC-11
  (`thresholdPct`, `periodsBeforeLapse`, `lapsedFrom`), manuel (`8,1~\%` déjà employé au manuel FR), classement C-3-25
  juste. Grep de la valeur après patch (`puis « % »`, `8.10%`, `vat-activities-shares-percent`, `U+00A0`, `C-3-24`).
  Statut : `drafted` (un MEDIUM remédié, non recontrôlé par une passe suivante).
- 2026-12-10 — **Validation P6 (ciblée sur la P5)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant
  remédiation). MEDIUM : (M1, **recyclage** : vient de la remédiation M1 de la P5) l'AC-12 justifiait l'espace insécable
  de `fr-CH` par « comme les catalogues existants ailleurs » : faux, `vat-codes-select-option-foreign` porte une espace
  ordinaire en `fr-CH` (`fr-CH/messages.ftl` l. 5246) et en `de-CH` (l. 5158), `{ $rate }%` en `it-CH` et `en-CH`. Réécrit :
  l'espace insécable (U+00A0) est écrite dans le catalogue de la clé neuve `vat-activities-shares-percent` en `fr-CH`, les
  autres locales suivent leur usage, et les catalogues existants ne servent pas de modèle pour l'espace (AC-12 ; C-3-24
  inchangé). LOW remédié : (L1) l'E2E d'AC-17 contrôle le U+00A0 par `textContent()` et une assertion sur la chaîne exacte,
  non par `toHaveText` ni `toContainText`, qui peuvent normaliser les espaces (AC-17 ; à vérifier au test). Reprises
  croisées visant 86-3 relues : toutes tenues par la fiche (magasin et zone de 86-2, panneau, test de la caducité FlatRate,
  `vatActivityWarningText` lit `year` et `lapsedFrom`, `avertissements_taux_net` appelée sans renommage, `impot_au_decompte`
  C-3-23, renvois « 86-4 » passés en 86-4a/86-4b). Remédiations de la P5 relues au code : `tauxCourt` (`vat-code-select.ts:168`),
  `formatSwissAmount` (`balance.ts:244`), `formatVatRate` (`product-helpers.ts:43`), C-3-24 et C-3-25 après C-3-23 : justes
  hors M1. Grep de la valeur après patch (`espace insécable`, `comme les catalogues`, `U+00A0`, `toHaveText`,
  `vat-activities-shares-percent`, `puis « % »`) : aucune copie restante. Statut : `drafted` (un MEDIUM remédié, non
  recontrôlé par une passe suivante). Signal de découpage : aucun nouveau (C-0-18).
- 2026-12-10 — **Validation P7 (ciblée sur la P6)** (passe ciblée ; 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant
  remédiation). Remédiations de la P6 relues au code, justes : `fr-CH/messages.ftl:5246` et `de-CH/messages.ftl:5158`
  portent une espace ordinaire (`od -c`), `it-CH:5159` et `en-CH:5164` `{ $rate }%` ; aucune clé de `fr-CH` n'a « U+00A0 % »
  pour une clé de taux ; `tauxCourt` (`vat-code-select.ts:168`) ne rend pas de « % » ; la phrase d'AC-12 ne cite plus les
  catalogues comme modèle ; l'E2E par `textContent()` est juste (`toHaveText` normalise les blancs). MEDIUM : (M1, **fiche
  d'origine**, non recyclé ; la P6 l'avait déclarée « tenue » à tort) la reprise « Depuis 86-4b P1 » (86-3) n'était pas
  appliquée : le prédicat « TDFN ou taux forfaitaire » écrit deux fois à l'écran d'écriture (`JournalEntryForm.svelte:553`,
  `LineAttributesDialog.svelte:178`), que 86-4b (AC-1, Contexte) attribue à 86-3 → AC-14b, C-3-26, Q-3-6, T6, tableau des tests
  (fonction `methodeAuTauxNet`, aucun changement de comportement ; 86-4b réemploie). LOW remédié : (L1) `vat-entry-warnings.ts:20`
  est le commentaire, la table est à la l. 21 (AC-13). Grep de la valeur après patch (`vat-entry-warnings.ts:`, `flatMethod`,
  `net-rate-method`, `553`) : aucune copie restante. Reprises croisées visant 86-3 relues : toutes appliquées désormais.
  Statut : `drafted` (un MEDIUM remédié, non recontrôlé par une passe suivante).
- 2026-12-10 — **Validation P8 (ciblée sur la P7)** (passe ciblée, dernière passe permise ; 0 CRITICAL, 0 HIGH, 2 MEDIUM,
  3 LOW avant remédiation). Remédiations de la P7 relues au code, justes : `JournalEntryForm.svelte:553-557` (`flatMethod`,
  méthode lue à la l. 556), avis `journal-entries-vat-notice-net-tax-rate` aux l. 1855-1856, `LineAttributesDialog.svelte:178`
  (`vatMethod === 'net_tax_rate' || vatMethod === 'flat_rate'`), avis à la l. 504 ; `vat-settings/net-rate-method.ts`
  n'existe pas (neuf) ; 86-4b nomme `auTauxNet(status)` dans ce fichier (86-4b AC-1, l. 65) ; `VAT_ENTRY_WARNING_LABELS` à
  `vat-entry-warnings.ts:21`. Q-3-6 s'écarte de la reprise « Depuis 86-4b P1 » (qui joignait la contre-prestation convenue) :
  écart motivé, gardé. MEDIUM, tous deux **de la fiche d'origine** (reprises « Depuis 86-2 P2 » non appliquées, que la P7
  avait déclarées toutes appliquées ; non recyclés d'une remédiation de la P7) : (M1) l'AC-12 et les Dépendances 86-2
  décrivaient encore une prop ou un `{#snippet}` `parts` que 86-2 C-2-13 et D-2 ont retirés → zone vide où 86-3 monte
  `<VatActivitySharesPanel {years} />` ; (M2) l'AC-12 donnait les gabarits `fr-CH` du sélecteur comme à espace ordinaire,
  alors que 86-2 (qui précède) les aligne sur l'espace insécable (C-2-19), et les tests de l'AC-2 et de l'AC-17 figent ce
  libellé → constat daté au commit de la fiche, alignement de 86-2 nommé, assertion sur la chaîne exacte (U+00A0) à l'AC-2,
  Dépendances 86-2 complétées. LOW remédiés : (L1) Dépendances 86-1a citaient `find_for_activity_year` comme attendue
  (reprise « Depuis 86-1a P3 », 86-1a C-1-20) → retirée ; (L2) « écart à reprendre par 86-2 » (`VAT_NET_RATE_MISSING`)
  périmé, 86-2 D-2 le porte → réécrit ; (L3) AC-14b : `VatMethod` existe deux fois (`vat-settings.types.ts:9`,
  `vat-codes.types.ts:12`) et `JournalEntryForm.svelte:556` lit `setting?.method` (`undefined` possible) → import de
  `./vat-settings.types`, paramètre `VatMethod | null | undefined`, test de `undefined` ; mention hors sujet de
  `vat-method-label` retirée. Grep de la valeur après patch (`snippet`, `prop ou`, `espace ordinaire`, `ne fixent pas`,
  `find_for_activity_year`, `écart à reprendre`, `vat-method-label`, `VatMethod | null`) : aucune copie restante hors
  entrées passées du Change Log. Reprises croisées visant 86-3 relues une à une : appliquées. **Clôture au plafond de huit
  passes** (CLAUDE.md, § Review Iteration Rule, décision du 2026-10-24) : les deux MEDIUM, remédiés sans passe de plus, se
  **recontrôlent à l'étape 0 du développement (T0)**, ligne lue citée au Change Log : le montage de la zone
  `vat-activities-shares-slot` dans `VatActivitiesSection.svelte` (livrée par 86-2) et les trois gabarits `fr-CH`
  `vat-codes-select-option`, `…-no-box`, `…-foreign` de `crates/kesh-i18n/locales/fr-CH/messages.ftl` (U+00A0 avant « % »,
  `od -c`). Statut : `ready-for-dev` (clôture au plafond, recontrôle à T0). Signal de découpage : aucun nouveau (C-0-18).

- 2026-12-17 — **Validation P7 pour 86-2, P9 pour 86-3 (reprise de l'Epic 85)** — passe de reprise, modèle A, après la
  fusion de l'Epic 85 dans la branche (`4e93e7a1a`, tête `8a8c82df6`) ; **hors plafond** (la fiche a eu huit passes ;
  décision du coordinateur). Décompte avant remédiation : **0 CRITICAL, 1 HIGH, 3 MEDIUM, 6 LOW**. **HIGH** (remédiation
  P5-P8 rendue fausse par le code livré, et C-0-24 de la note de l'orchestrateur) : l'écriture des taux et des parts
  (AC-2, AC-12, AC-15, AC-16, AC-17, C-3-24, Dépendances 86-2, T0) prescrivait `tauxCourt` + une clé
  `vat-activities-shares-percent` à espace insécable U+00A0 et des assertions sur U+00A0 ; livré par 85-4b :
  `formatSwissRate` (`amount-format.ts:76`, nombre seul), « % » au gabarit de chaque locale, espace ordinaire en `fr-CH`
  (`fr-CH/messages.ftl:5257`), `libelleTaux` (`vat-rates-at-date.svelte.ts:119`), garde `ecriture-des-taux.test.ts`
  qui interdit l'insécable (l. 83) et tient l'inventaire clos des clés à taux → C-3-24 récrit, clé de la part
  `vat-activities-shares-share`, clés à l'`INVENTAIRE`, assertions à espace ordinaire. **MEDIUM** : (1) inventaire des
  appelants de `controler_tva_in_tx` incomplet : `pre_passe_par_positions` (`vat_lines.rs:424`, 85-7a, appelée par
  `sale_documents_vat.rs:652` et `supplier_documents_vat.rs:539`) et `controler_sans_ecrire` (`diminutions_tva.rs:366`,
  85-5) jettent les avertissements → deux lignes, C-3-28 ; (2) AC-19 : « Deux codes » est à la l. 546 et l'Epic 85 a
  ajouté `VAT_PURCHASE_CODE_ON_REVENUE` (l. 550, rendu aussi par le recodage) → « Cinq codes », routes qui rendent les
  deux codes neufs, tableau l. 3689-3691 ; (3) charte d'interface non exercée → C-3-27 (composants de la branche :
  `ui/table`, `Amount`, `Select`, `StatusBadge`) et Q-3-7 (dérogation VO7 du texte qui nomme *Paramètres → TVA →
  Activités*). **LOW** : lignes citées relues (`proposer_code` l. 296, rang « équivalence » l. 353-360 filtré par
  `offert_a_la_methode` de 85-8a2, `Equivalence` l. 197 ; rangs 4, 5, 8 l. 626-627, 631-637, 671-673 ; l. 712-715 ;
  `CodeAvertissementTva` l. 471-509, trois variantes ; `avertissement_json` l. 560 ; `controler_tva_in_tx` l. 179 ;
  `proposer_code_du_defaut` l. 510 ; `with_vat_warnings` l. 1136 ; `journal_entries.rs:2952` ; `vat_recoding.rs:1026`,
  `:1135`, core `:188` ; `vat_codes.rs:210`, `vat_form.rs:179`, `:461` ; `provider_accept.rs:1883-1887` ;
  `contrepartie_tva.rs:281` seul ; `lib.rs:1484-1560` ; `vat-code-select.ts:385`, `:409-410` ; `JournalEntryForm.svelte:561-565`,
  `:1183`, `:1877-1878` ; `vat-assistant.ts:424` ; `formatSwissAmount` à `amount-format.ts:25` ; `sec:recodage-tva` l. 502) ;
  `CodeLu` 47 constructions dans douze fichiers ; `AvertissementTva` dix constructions ; C-3-23 nomme aussi le `match` de
  `service_documents_codes` (`vat_lines_documents.rs:203-217`, commentaire l. 199-201 qui attend le prédicat de 86-3),
  laissé à 86-4a ; Dépendances 86-5a1 alignées sur C-0-19 (reprise « Depuis 86-5a1 P1 ») ; `sitesTotal` 5340.
  **Recontrôle de la clôture au plafond (P8)** : M1 (zone `vat-activities-shares-slot`) — la fiche dit, à l'AC-12 et aux
  Dépendances 86-2, ce que 86-2 C-2-13 et D-2 disent (zone vide, ni prop ni snippet) ; 86-2 n'est pas développée, le
  code se lit à T0 (gardé à T0). M2 (U+00A0 des gabarits `fr-CH`) — **faux désormais** : `fr-CH/messages.ftl:5257`,
  `:5258`, `:5261` portent une espace ordinaire (`cat -A`), C-0-27 l'impose, la garde l'interdit ; retiré (HIGH
  ci-dessus). Points transmis : E86-12 (prédicat `impot_au_decompte` posé par 86-3 : tenu, C-3-23), E86-24/E86-28
  (formateur : appliqué), E86-17 sans objet ; aucun point de « À reprendre à l'étape 0 » ne vise 86-3. Valeurs grepées
  après patch dans la fiche (`U+00A0`, `insécable`, `tauxCourt`, `shares-percent`, `formatVatRate`, `C-2-19`, `1455`,
  `2916`, `:1175`, `balance.ts:244`, `32 constructions`, `Quatre codes`) : restent les entrées passées du Change Log,
  les mentions historiques de C-3-24 et du T0, et les notes de l'orchestrateur (annotées). Statut : **`drafted`** (une
  passe ciblée suivra). Signal de découpage : aucun nouveau (C-0-18).

- 2026-12-17 — **Validation P10 (passe ciblée, modèle B)** sur la remédiation de la P9 (`85c384c5c`, partie 86-3) ; hors
  plafond. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW**, tous remédiés. Relu au code : `formatSwissRate`
  (`amount-format.ts:76`, nombre seul), gabarits `fr-CH` `vat-codes-select-option*` (`messages.ftl:5257`, `:5258`, `:5261`,
  espace ordinaire ; `common-vat-rate` `{ $rate } %` en `fr-CH` et `de-CH`, `{ $rate }%` en `it-CH` et `en-CH`), `libelleTaux`
  (`vat-rates-at-date.svelte.ts:119`), garde `ecriture-des-taux.test.ts:83` et son INVENTAIRE (variables suivies de « % » selon la
  locale : les clés à `{ $threshold }` et `{ $share }` y entrent), C-0-27 tel qu'annoté au registre (`e99f30ae0` : « % » au
  gabarit, nombre seul par le formateur), appelants de `controler_tva_in_tx` (`pre_passe_par_positions` l. 424 et `let _ =`
  l. 461 ; `controler_sans_ecrire` l. 366), `VAT_PURCHASE_CODE_ON_REVENUE` (l. 550 et 3691 d'`api-external.md`, « Deux codes »
  l. 546 : « Cinq codes » juste), `sitesTotal` 5340 (l. 1718), dix constructions d'`AvertissementTva`, règles de la charte citées
  (AC8, TA1, TA2, TA6, TA7, TA12, FO8, CO2, ME4, VO7, NA4, § 14) ; composants `ui/table`, `Amount`, `Select`, `StatusBadge` présents. LOW
  remédiés : (L1) Q-3-7 n'écrivait pas le **repli** annoncé au rapport de la P9 (si le mainteneur refuse la dérogation VO7 : texte
  « demandez à l'administrateur de saisir le taux net de l'activité », sans chemin) → écrit à Q-3-7, la dérogation elle-même
  restant à soumettre au mainteneur ; (L2) lignes citées fausses : `vat-code-select.ts:409-410` → `:401-405` (Contexte),
  `vat_codes.rs:556` → `:665` (`get_vat_code_proposal`, `lib.rs:1490`), rang « équivalence » `vat_lines.rs:353-360` → `:356-359`,
  `balance.ts:230` → `:231`, `vat_recoding.rs:1025` → `:1026` (C-3-13) — les listes de lignes de l'entrée P9 ci-dessus sont un relevé daté et restent ;
  (L3) « 47 constructions » de `CodeLu` : 46 constructions, la 47e ligne du grep est la définition (Pièges, C-3-1) ; (L4)
  C-3-27 sans l'écart FO8 (cible `SelectField` à créer, `Select` existant employé) → écart écrit ; (L5) libellé « PP7 » de
  l'entrée P9 et de la Dépendance 86-2 → « P7 ». Non retenu : une clé `vat-activities-shares-share` de même gabarit que
  `common-vat-rate` — choix assumé de la P9 (la part n'est pas un taux), non un défaut. Grep de la valeur après patch
  (`409-410`, `:556`, `353-360`, `balance.ts:230`, `:1025`, `47 constructions`, `PP7`) : restent l'entrée P9 du Change Log
  (relevé daté) et la phrase de ce paragraphe. Statut : `ready-for-dev`. Signal de découpage : aucun nouveau (C-0-18).

- 2026-12-17 — **Validation P11 (passe ciblée, modèle B)** sur la remédiation de la passe précédente (`6c66b102d`, `8629d0cb8`) ;
  passe complète de la fiche contre la recherche Q-3-1, la décision (registre), `vat_form.rs` (chiffres 205, 220, 221, 225, 230,
  235, 280, 900, 910, `est_provisoire`), `vat_codes.rs` (EXPORT et EXONERE valides pour les trois méthodes ; DIMCP* en effective
  seulement), `lignes_codees_suisses` ; hors plafond. Décompte avant remédiation : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 2 LOW**, tous
  remédiés. MEDIUM : (M1, décision Q-3-1) la caducité comparait une activité seule au seuil alors que l'art. 86 al. 3 OTVA
  additionne les activités au même taux (recherche § 2.2, § 3) : « vous devez l'annoncer à l'AFC » aurait pu être faux →
  règle 6 (a), `TauxDeLAnnee.rate`, tests, mutation 16, C-3-32, Q-3-10 ; (M2, né de l'intégration de la décision) C-3-30 ne
  voyait que le dépassement qui échappe, non la caducité annoncée à tort pour une activité très exportée (chiffre d'activité
  sans ses exportations) → règle 6 (b), tests, mutation 17, C-3-30 complété, manuel ; (M3, fiche d'origine reprise par
  l'intégration) `CHIFFRE_EXONERE_COMPTE` doublait `vat_form::CHIFFRE_EXONEREES` (`vat_form.rs:66`, comme 221, 225, 230,
  205, 235, 280, 900, 910 aux l. 64-104) : aucune constante neuve (règle 8, AC-10, mutation 8) ; (M4, **recyclé** de
  `6c66b102d`, règle VO7) l'AC-14 écrivait des « lignes de texte du formulaire d'écriture » alors que le formulaire et la page
  de l'écriture emploient des notifications (`JournalEntryForm.svelte:1183`, `[id]/+page.svelte:508`) et que seule la liste de
  l'assistant (`vat-assistant.ts:424`) est une ligne de texte ; l'AC-17 1 attendait des noms cliquables au formulaire ; AC-13
  disait « deux entrées » et AC-15 « deux clés » pour trois gabarits (`net-rate-missing`, `-other`, `-method-mismatch`) →
  AC-13, AC-14, AC-15, AC-17, Q-3-7 (lieux seulement, la règle de la proposition **n'est pas tranchée**), C-3-16 annoté. LOW :
  (L1) le chiffre 235 manquait à la liste close (règle 1, tests, C-3-29, Q-3-1) ; (L2) l'E2E de l'AC-17 2 ne donnait pas le
  montant de l'exportation : au-delà de 10 % de l'activité à 11, l'avertissement ne paraîtrait pas → 5 % du total, 11 sur 105.
  Relu au code et juste : `est_provisoire` (`fin >= aujourd_hui` : 31.12 est provisoire, cohérent avec `close = année ≤ année
  du jour − 1`), `lignes_codees_suisses` (`vat_form.rs:59` : rôles `base` et `tax`, juridiction `CH`), AC-9 règles 4 et 5 (chaîne
  `E−N+1 … E`, `annees_du_tableau`), AC-11 (forme), AC-12 (texte), AC-15 (textes prescrits, aucun « avez le droit »), fichier
  d'epic (principe 4, avertissements, route, ligne 86-3, notes, décisions) et registre (entrée datée). Grep de la valeur après
  patch (`CHIFFRE_EXONERE_COMPTE`, `lignes de texte du formulaire`, `deux clés`, `221, 225, 230, 205, 280`, `deux entrées`) :
  restent l'entrée « Intégration de la décision Q-3-1 » du Change Log (relevé daté) et les entrées d'annuel de la table
  `VAT_ACTIVITIES_WARNING_LABELS` (« deux entrées neuves », juste). Copies hors de la fiche : registre `epic-86-choix-autonomes.md`
  (Q-3-7 : « sans lien » dans l'entrée d'origine ; C-3-30 ; Q-3-10 neuve) et fiches 86-5b (même taux : sans objet, elle lit la
  route). Statut : **`drafted`** (une passe de plus suivra : MEDIUM remédiés dans la règle métier de `TauxCaduc`).

- 2026-12-17 — **Validation P12 (passe ciblée, modèle A)** sur la remédiation `e25e43c4d` (P11) ; hors plafond. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous remédiés. Relus justes : M1 de la P11 (règle 6 (a)) contre le texte
  de l'art. 86 al. 3 et 4 OTVA (recherche § 1.1 et § 3 : « le chiffre d'affaires d'une activité (ou des activités au même taux) ») ;
  M3 (`vat_form.rs:64-104` : `CHIFFRE_OPTION` 205, `CHIFFRE_EXONEREES` 220, `CHIFFRE_A_L_ETRANGER` 221,
  `CHIFFRE_PROCEDURE_DE_DECLARATION` 225, `CHIFFRE_EXCLUES` 230, `CHIFFRE_DIMINUTIONS` 235, `CHIFFRE_DIVERS` 280,
  `CHIFFRE_SUBVENTIONS` 900, `CHIFFRE_AUTRES_FONDS` 910, tous présents) ; M4 (`JournalEntryForm.svelte:1183` et
  `[id]/+page.svelte:508` : `toast.warning(vatWarningText(…))` ; `vat-assistant.ts:424`, `VatAssistant.svelte:708` : ligne `<p>`) ;
  L1 (235), L2 (11 sur 105 = 10,48 %). MEDIUM : (M1) la garde (b) de la P11 taisait la caducité dès qu'une année de la chaîne
  portait un chiffre exonéré **non nul** — un franc d'exportation suffisait — alors que l'obligation d'annoncer la caducité est
  toujours établie (recherche § 7.3, § 7.4 ; décision Q-3-1 : deux avertissements là où la loi crée une obligation) et que C-3-32
  motivait la garde par « un avertissement manqué ne coûte rien », que la recherche dément (retrait rétroactif, § 1.2) → garde
  **par majorant** : la somme de (a) augmentée de tout le chiffre exonéré de l'année doit rester sous le seuil ; la caducité n'est
  tue que là où elle n'est pas certaine (règle 6 (b), tests de l'AC-9 avec sonde « exonéré trop faible → `TauxCaduc` », mutation 17,
  C-3-32 récrit, Q-3-10, manuel AC-16). LOW : (L1) une activité **sans taux** de l'année `Y` n'entrait dans aucune somme sans que la
  fiche le dise → limite écrite (règle 6 (a), test, C-3-32, manuel) ; (L2) l'énoncé de la story (point 3 (a)) et les notes de
  version ne disaient pas l'addition des activités au même taux → complétés. Grep de la valeur après patch (`exonéré non nul`,
  `chiffre exonéré nul`, `sous 10 %`, `même taux`, `ne coûte rien`) : restent l'entrée P11 de ce Change Log (relevé daté), la
  mention historique de la forme P11 dans C-3-32 et la mutation 17 (voulues). Copies hors de la fiche, signalées à l'orchestrateur :
  fichier d'epic l. 59 et registre l. 318 (caducité sans l'addition au même taux), registre C-3-32 / Q-3-10 s'il reprend la forme
  P11 de la garde (b). Statut : **`drafted`** (MEDIUM remédié dans la règle métier de `TauxCaduc` : une passe ciblée de plus).
- 2026-12-17 — **Validation P13 (passe ciblée, modèle B)** sur la remédiation `9c9315246` (P12) ; hors plafond. Décompte avant
  remédiation : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW**, tous remédiés. Relu juste : le majorant `somme + exonéré` comparé au
  total (qui contient déjà l'exonéré) borne bien la part maximale d'un groupe de même taux, quel que soit le rattachement des
  exportations (règle 1 : total = activités + exonéré ; règle 2 : comparaison exacte, `≤`) ; l'avertissement n'est tu que si le
  majorant dépasse le seuil, donc jamais là où la caducité est certaine ; copies de la valeur grepées (`sous 10 %`, `même taux`,
  `exonéré non nul`, `aucune somme`) sans résidu périmé hors entrées datées. LOW : (L1) un **solde exonéré négatif** (débit net
  au chiffre 220) aurait retiré au majorant — formulation « somme augmentée » ambiguë sur la persistance de (a) → `max(exonéré, 0)` ;
  (L2) les activités **sans taux** de l'année `Y` (ou d'une autre méthode), laissées hors somme comme « limite » par la P12,
  pouvaient faire paraître un avertissement là où la caducité n'est pas certaine, contre le principe de la P12 → leur chiffre
  entre au majorant (comme la règle 5 traite le taux inconnu) ; (L3) bornes de tests manquantes → borne exacte (égal au seuil
  → `TauxCaduc`), solde exonéré négatif, taux absent avec sonde, mutation 17 complétée. Règle 6, AC-9, mutation 17, C-3-32,
  manuel AC-16 mis à jour ; Q-3-10 inchangée. Copies hors fiche (orchestrateur) : fichier d'epic l. 59, registre l. 318 et
  C-3-32 / Q-3-10 du registre (forme du majorant). Statut : **`ready-for-dev`** (rien au-dessus de LOW).

### Renvoi au développement (orchestrateur, après la P8) — C-0-24

*(Caduc : C-0-24 est amendé par C-0-27 ; appliqué à la forme livrée par 85-4b par la validation P9 du 2026-12-17.)*

Arbitrage postérieur à la clôture au plafond : **un seul formateur de taux**, `formatVatRate(d, locale)` de 85-4b à
l'écran (le « % » et l'espace insécable vivent dans la fonction), le formateur de 85-4a au serveur (registre C-0-24).
Il prime sur ce que cette fiche écrit du format : la clé `vat-activities-shares-percent`, `tauxCourt` suivi d'un « % »,
et l'alignement des gabarits du sélecteur attribué à 86-2 C-2-19 (retiré, fait par 85-4b). Aucune remédiation de
l'orchestrateur après la sixième passe (CLAUDE.md) : **l'étape 0 du développement** applique C-0-24 à l'AC-12, l'AC-15,
l'AC-17, l'AC-2 et à C-3-24, ligne lue citée au Change Log, et ses tests figent la chaîne que rend `formatVatRate`.

- 2026-12-17 — **Ajustement des replis de charte (proposition de l'utilisateur)** — Q-3-7 récrite : *proposition de l'utilisateur au
  mainteneur, en attente de sa réponse*, règle provisoire (VO7) : chemin du menu à noms cliquables là où l'écran le permet, chemin en
  texte dans une notification sans lien, phrase « demandez à l'administrateur… » pour le non-Administrateur ; retour arrière écrit.
  Propagé par la valeur (`VO7`, `Q-3-7`, `dérogation`, `sans lien`, `Paramètres → TVA → Activités`) : AC-13 (deux gabarits, 4e paramètre de
  `vatWarningText`), AC-14 (rendu et tests), AC-17 1, C-3-27 (écart VO7 devenu règle provisoire). Partie « parts, 10 %, caducité » :
  **gelée par le décideur TVA, non touchée**. Notes de version : phrase « le texte dit où saisir le taux » inchangée, juste. Entrées
  passées non réécrites. Copies hors de la fiche : registre (Q-3-7, C-3-27). Statut : **`drafted`** (une passe ciblée suivra).

- 2026-12-17 — **Intégration de la décision Q-3-1 du décideur TVA** (option (b) resserrée ; droit en vigueur dès le
  1.1.2025 ; recherche `recherche-q-3-1.md` du dossier de l'epic). Partie « parts, 10 %, caducité », gelée jusque-là,
  récrite : section « Ce que la conception et le droit demandent » (bloc de la décision, six points ; conception § 1.4
  et `droit-tva.md` § 11 annotés) ; Story ; AC-9 récrit (base élargie au chiffre 220, liste close des chiffres exclus,
  chaîne unique de trois années closes, année en cours jamais comptée, `DepassementRegulier` et `TauxCaduc` sur trois
  années, aucun « second taux », constante `CHIFFRE_EXONERE_COMPTE`, tests aux bornes 2/3 ans, 9,99/10,00/10,01 %,
  avec/sans taux propre, exportation comptée, exclue non comptée, année en cours) ; AC-10 (`derniere_annee_close`,
  lignes au chiffre 220) ; AC-11 (réponse `years[]`, `activities[].shares[]`, avertissements `firstYear`, `lastYear`,
  `lapsedFrom` / `rateRequiredFrom` ; tests e2e) ; AC-12 (tableau par année, lignes « exonérées » et « Total », phrase
  d'information, textes, `vatActivityWarningText` à une variante, test « aucun « avez le droit » ») ; AC-15 (textes
  prescrits dans les quatre locales) ; AC-16 (manuel) ; AC-17, AC-18, AC-19 ; mutations 1, 3, 9, 10 récrites, 11 à 15
  neuves ; Pièges ; Dépendances 86-1a (constantes retirées du registre à confirmer) et 86-5b (forme de la réponse) ;
  C-3-4, C-3-5, C-3-6, C-3-11 récrits ; Q-3-1, Q-3-3, Q-3-4, Q-3-5 récrites avec la décision et les sources ; neufs
  C-3-29 (liste close de la base), C-3-30 (numérateur), C-3-31 (codes gardés, forme changée), Q-3-8 (exportation au
  numérateur), Q-3-9 (chiffre 225) ; notes de version. **Codes d'avertissement gardés** (`VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`,
  `VAT_NET_RATE_LAPSED`) ; **champs de réponse changés** (`total` racine, `turnover`, `sharePct` par activité → `years[]`,
  `shares[]` ; `rateRequiredFrom`, `firstYear`, `lastYear` neufs). Q-3-7 (repli de charte VO7) **non touchée**. Défauts
  trouvés en passant : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW**, remédiés — (L1) la phrase de l'année au taux forfaitaire
  (AC-12) écrivait « 10 % » en littéral, contre l'AC-15 → récrite sans nombre ; (L2) fichier d'epic : la ligne 86-3 du
  tableau des stories annonçait les parts « au formulaire d'écriture », contre C-3-8 → alignée. Valeurs grepées dans la
  fiche après patch (`AuDelaDuSeuil`, `activités seules`, `second taux`, `deux taux`, `50 %`, `à confirmer`, `caduc
  depuis`, `Y+1`, `sharePct`, `turnover`, `lapsedFrom`, `des 10 %`, `avez le droit`, `{ $year }`) : restent les
  entrées passées du Change Log (relevés datés), les mentions historiques annotées et les rappels de la décision.
  Statut : **`drafted`** (une passe de validation suivra).

- 2026-12-17 — **Décision du mainteneur sur Q-3-7 (charte VO7)** — l'avis de l'utilisateur est retenu, avec la restriction
  « un rôle ne voit pas ce qu'il ne peut faire » : Administrateur, chemin *Paramètres → TVA → Activités* à noms cliquables là
  où l'écran porte des liens (liste de l'assistant) et en texte dans ses notifications ; autres rôles, « Demandez à
  l'administrateur de saisir le taux net de l'activité », sans lien, notifications comprises. Q-3-7 récrite (décision
  datée) ; les mentions « règle provisoire », « proposition de l'utilisateur, en attente du mainteneur » retirées d'AC-13,
  AC-14, C-3-16 (annotation) et C-3-27 (VO7 conforme). AC-13, AC-14, AC-15, AC-17 et C-3-27 relus contre la décision : ils
  la disent déjà (deux gabarits choisis par le rôle, liens à la seule liste de l'assistant, aucune clé de lien, notification
  sans lien, autres rôles sans chemin ni lien) ; aucun changement de contenu. Valeurs greppées (`provisoire`, `en attente`,
  `proposition de l'utilisateur`) : ne restent que les entrées passées du Change Log et le sens « période provisoire »
  (sans rapport). Statut : **`ready-for-dev`** (seuls Q-3-7, des libellés de statut de la règle et le Change Log changent).

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.

*(Appliquée par la validation P9 du 2026-12-17 : C-3-24, AC-12, AC-15, AC-17 sur la forme livrée par 85-4b —
nombre par `formatSwissRate`, « % » par le gabarit de la locale, `libelleTaux` pour un taux seul, aucune insécable.)*

- 2026-12-17 — **Correction LOW (validation P13 de 86-2)** — notes de version : le texte de l'avertissement dit où saisir le
  taux pour l'Administrateur ; les autres rôles lisent « Demandez à l'administrateur… » (Q-3-7, décision du mainteneur).
  Aucun autre site. Statut inchangé.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Une seule
  phrase de la fiche nommait le refus `VAT_NET_RATE_FROZEN` (« Ce que cette story ne fait pas ») : elle nomme
  désormais l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` de 86-5a2. Aucun autre site : la story n'écrit rien
  qu'un décompte déposé gèle (« Epic 84 — aucune attente », inchangé) et ne s'appuie sur aucun refus des Epics 84 et 88.
  Valeur grepée : `VAT_NET_RATE_FROZEN` (ne restent que les entrées passées du Change Log). Statut `drafted`.
- 2026-12-17 — **Validation P14 (passe ciblée, modèle B)** — lentille unique : la remédiation `8a376b085` sur cette fiche (une
  phrase de « Ce que cette story ne fait pas », l. 759-760, et l'entrée de Change Log). Contrôlé : le nom
  `VAT_NET_RATE_CHANGED_AFTER_FILING` est celui du fichier d'epic (noms partagés) et de 86-5a2 ; « jamais un refus » est
  conforme à la décision du décideur TVA et à C-0-18 annoté ; « Epic 84 — aucune attente » (l. 988) reste juste, la story
  n'écrit rien qu'un décompte déposé gèle, et ne s'appuie sur aucun refus des Epics 84 et 88 (`VAT_RETURN_FROZEN`,
  `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN` : aucune occurrence). Valeurs grepées : `VAT_NET_RATE_FROZEN` (seules restent les
  entrées passées du Change Log, l. 1283 et 1564-1567, non réécrites), `FROZEN`, `CHANGED_AFTER`, `déposé`, `figé`, `gel`,
  `86-5a2`. Décompte CRITICAL/HIGH/MEDIUM/LOW : **0/0/0/0**. Rien ne change dans la fiche hors le statut. Statut :
  **`ready-for-dev`**.
- 2026-12-17 — **Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10 et les points confirmés** (toutes les
  recommandations de la fiche acceptées). **Q-3-8 (oui)** : une exportation compte à la part de son activité par un
  champ « activité » facultatif de la ligne ; **le champ part dans une story à part, 86-3b** (`86-3b-activite-des-exportations.md`,
  créée le même jour : migration `20261218000002_journal_line_vat_activity.sql`, saisie, geste « attributs de ligne »,
  audit, sauvegarde, emplois d'une activité, lecture par `lire_parts`) ; 86-3 garde le calcul et l'affichage, prêts pour
  une exportation rattachée — AC-9 (`NatureDeLigne`, `LigneDActivite.nature`, `TotalDeLAnnee.chiffre_exonere_non_ventile`
  et `chiffre_procedure_declaration`, règle 1 : exportation rattachée au chiffre de son activité, règle 6 (b) : majorant
  sur le non ventilé), AC-10 (lecture des lignes aux chiffres 220 et 225, activité `None` jusqu'à 86-3b), AC-11
  (`unallocatedExemptTurnover`, `notificationProcedureTurnover` dans `years[]`), AC-12 (trois lignes de pied : non
  ventilées, procédure de déclaration, total). **Q-3-9 (oui)** : chiffre 225 dans la base (règle 1, règle 6 (b), tests,
  mutation 18, AC-10, AC-11, AC-16, AC-19). **Q-3-10** : majorant gardé, avertissement seulement si la caducité est
  certaine (règle 6 (b), AC-16, Q-3-10 annotée). **Confirmés** : activité nouvelle, hausse de plus de 25 %, passage à la
  TDFN hors calcul (déjà au manuel, AC-16) ; 221 et 900/910 hors base ; TVA comprise. Bloc de décision ajouté à la
  section « Ce que la conception et le droit demandent » ; en-tête (86-3b) ; tests de l'AC-9 (base, exportation
  rattachée, exportation non ventilée / rattachée ailleurs, 225) ; mutations 17 complétée, 18 et 19 neuves ; Pièges
  (base) ; Dépendances (86-3b) ; C-3-4, C-3-29, C-3-30, C-3-32, Q-3-1 (base), Q-3-8, Q-3-9, Q-3-10 annotés sans
  réécriture des rédactions passées ; dérogation annotée (86-3b n'est pas un découpage) ; notes de version. Valeurs
  grepées dans la fiche après patch : `225` (restent les mentions datées « n'entrent pas … 225 » de Q-3-1, C-3-29 et des
  entrées passées du Change Log, chacune annotée ou relevé daté), `exemptTurnover` (seul à la mutation 13, où il
  reste juste : le chiffre exonéré total entre toujours au total ; ailleurs accompagné de `unallocatedExemptTurnover`), `Exportations et prestations exonérées (lieu` (aucune occurrence hors Change Log),
  `chiffre exonéré positif` (aucune hors entrées passées), `garde (b) tombe` (annotée périmée). Copies hors fiche :
  fichier d'epic, 86-5b (D-9), 86-9 (AC-12 de l'API), registre. Statut : **`drafted`** (une passe de validation suivra).

- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Sites renommés (hors Change Log) : `ServiParTdfn`, `parTdfn`, `methodeTdfn`, `vat-settings/tdfn-method.ts` (et son test), une prose « en TDFN ». Statut `drafted` inchangé. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).

- 2026-12-17 — **Validation P15 (passe ciblée, modèle B)** sur `dadc5e18a` (Q-3-8, Q-3-9, Q-3-10) et `08af8f06b` (A1). Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, tous remédiés. Base (220, 225 ; sept chiffres exclus : 221, 230, 205, 235, 280, 900, 910), majorant (non ventilé et 225 bornés à 0, rattachée sans double compte), part d'une exportation rattachée et partage avec 86-3b : justes et cohérents avec 86-3b, le fichier d'epic et `vat_form.rs:66`, `:70` (lignes lues). Renommage A1 : les treize sites de la fiche désignent bien la méthode (prédicat sur `VatMethod`, `ServiParTdfn`, « document codé en TDFN ») ; aucun faux renommage. Remédié : (1) règle 6 (b), « sans chiffre non ventilé, (b) se confond avec (a) » oubliait le 225 et les activités de taux inconnu ; (2) AC-11, `activitiesTurnover` (lignes d'activité seules) n'égale pas Σ `turnover` quand des exportations sont rattachées : précisé, avec ce qui égale `total` ; (3) AC-9, `calculer_parts` liste aussi toute activité portant une ligne (une exportation rattachée peut viser une activité inactive, admise par 86-3b). Valeurs grepées : `se confond`, `activitiesTurnover`, `à lister`. Statut : `ready-for-dev`.

- 2026-12-19 — **Décision de l'orchestrateur Q-4c-3** (fiche 86-4c, Q-4c-3) : le filtrage de la proposition et du
  sélecteur, pour un code de vente imposable sans activité à une date en TDFN ou au taux forfaitaire, va dans 86-3.
  Ajouté : **AC-3b** (proposition : rangs article, compte, équivalence de `proposer_code`, toute proposition, recodage
  compris ; sélecteur : la règle d'écran `codeOffertALaMethode` ; une exportation 220 et la vente 205 restent offertes ;
  fonction pure à côté d'`offert_a_la_methode`, activité par `EntreeProposition`, aucun champ sur `CodeLu` ; tests
  `kesh-core`, e2e `proposition_vente_imposable_sans_activite_en_tdfn`, Vitest ; tests existants à remonter avec un code
  d'activité, dont `vat_lines_tests.rs:239` et `vat_recoding_e2e.rs:841`, à recompter à T0), tâche **T1b**, ligne du
  tableau des tests, **mutation 20**, choix **C-3-33**, Dérogation (AC-3b réparti sur les deux temps), « Ce que cette
  story ne fait pas » et Dépendances (Epic 85, 86-2, 86-4c) annotés, notes de version. Décision sur **Q-4c-1** reportée
  par annotation (AC-9, C-3-29) : l'option (205) n'est pas interdite en TDFN, son exclusion de la base des parts suffit.
  Lignes de code citées relues ce jour (`vat_lines.rs:296`, `:347` ; `vat_lines_documents.rs:68`, `:116` ;
  `vat_recoding.rs:894` ; `vat-code-select.ts:141`, `:214` ; `vat-codes.types.ts:33`, sans `activityId`). Statut :
  **`drafted`** (une passe de validation suivra).

- 2026-12-19 — **Art. 77 al. 2 OTVA : l'option non offerte en TDFN (établi par la recherche)** (`recherche-q-3-1.md`,
  qui remplace la décision Q-4c-1 retirée par le coordinateur). Un code de vente à option (chiffre 205, lu par
  `vat_form::CHIFFRE_OPTION`, jamais par un nom de code) n'est ni proposé ni offert à une date en TDFN ou au taux
  forfaitaire, au même endroit que la règle de l'AC-3b (`proposer_code` : rangs article, compte, équivalence, recodage ;
  `codeOffertALaMethode` à l'écran), sur le chiffre et la méthode de la date, non sur les méthodes du code (86-4c corrige
  la constante et la réinstallation) ; un code déjà porté reste affiché. Corrigé : AC-3b (titre, point sur le 205, « Restent
  proposés »), tests `kesh-core` et Vitest (205 non offert en TDFN et au forfait, offert en effective), mutation 20, T1b,
  AC-9 (liste close), C-3-29 (annotation Q-4c-1 retirée), C-3-33, manuel FR (AC-16, une phrase, art. 77 al. 2 OTVA).
  Valeurs grepées : `205`, `option`, `Q-4c-1`. Statut : **`drafted`** (une passe de validation suivra).

- 2026-12-19 — **Validation P16 (passe ciblée, modèle B)** sur `36756562c` (AC-3b, T1b, mutation 20, C-3-33). Décompte :
  0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW, tous remédiés. Lignes lues et justes : `vat_lines.rs:296`, `:347` ;
  `vat_lines_documents.rs:68`, `:116` ; `kesh-db/src/repositories/vat_lines.rs:510`, `:538` ; `vat_recoding.rs:894` ;
  `vat-code-select.ts:141`, `:214`, `:226` ; `vat-codes.types.ts` sans `activityId` ; les huit constructions d'`EntreeProposition`
  (deux en production, six en tests : `vat_lines_tests.rs:191`, `:368`, `vat_lines_documents_tests.rs:145`, `:422`,
  `vat_recoding_tests.rs:233`, `:251`) ; tests existants `vat_lines_tests.rs:239` et `vat_recoding_e2e.rs:841` : bien ceux qui
  rougissent. Remédié : (M1) l'e2e prescrit se montait par la route de 86-1b, qui refuse (`ActivityRequired`,
  `vat_codes.rs:469`) un code de vente imposable sans activité valide en TDFN, et un code d'activité exclut l'effective
  (`ActivityMethods`) : montage par le dépôt ou le SQL, vérification en effective avant la pose de l'activité, même
  consigne pour les tests existants à remonter ; (L1) portée réelle de la règle (code d'avant 86-1b toléré) écrite ;
  (L2) le rang « article » n'est pas soumis à `offert_a_la_methode` (`:347` ne couvre que compte et équivalence) : condition
  explicite sur l'article et sur la fermeture de ses équivalences (`:321`) ; (L3) `CodesLus` ne porte que des `CodeLu` :
  champ neuf pour les identifiants à activité, et création de `vente_imposable` bornée (la fonction seulement ; le
  remplacement des sites reste l'AC-1 de 86-4c). Valeurs grepées : `ActivityRequired`, `offert_a_la_methode`, `CodesLus`,
  `vente_imposable`. Copies signalées : 86-4c C-4c-7 (même montage par SQL, cohérent) ; 86-4b non concernée. Statut :
  **`drafted`** (un MEDIUM : une passe de plus suivra).

- 2026-12-19 — **Validation P17 (passe ciblée, modèle A)** sur `34a33a635` (remédiation P16) et `c5bd3a1b4` (art. 77 al. 2
  OTVA). Décompte : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW, tous remédiés. Lignes lues et justes : `vat_form.rs:64`
  (`CHIFFRE_OPTION = 205`) ; `vat_lines.rs:296`, `:305`, `:317`, `:321`, `:345-356` (`admis` du rang article sans
  `offert_a_la_methode`, chute au défaut sans équivalent) ; `vat_lines_documents.rs:68`, `:116` ; `CodeLu.form_box`
  (`vat_lines.rs:142`) ; `kesh-db/src/repositories/vat_recoding.rs:284` (`CodesLus`), `:885` ; `vat_codes.rs:459`,
  `:469`, `:611-618` (`OPTION`, `TOUTES`) ; `routes/vat_codes.rs:520` ; `vat-code-select.ts:32`, `:141`, `:226` ;
  `vat-code-select.test.ts:476`. Remédié : (M1) **Notes de version** — « les autres ventes à chiffre le restent »
  contredisait l'AC-3b (205 non offert en TDFN) : valeur non propagée par `c5bd3a1b4` ; (L1) exemple de la fonction pure
  de la « Réalisation » sans la clause 205 (contredisait « couvre les deux cas ») ; (L2) « Portée réelle » (P16) disait
  la règle limitée aux codes d'avant 86-1b, faux pour 205 (`OPTION` valide en `TOUTES`) ; (L3) constante miroir
  d'écran `CHIFFRE_OPTION` (patron `CHIFFRE_DIMINUTIONS`) ; (L4) test du rang article pour 205 ; (L5) extension au taux
  forfaitaire attribuée à la décision du coordinateur, base légale (art. 97 ss OTVA) non établie par la recherche, à
  confirmer ; (L6) Dépendances 86-4c : le refus 205, la constante et la réinstallation viennent de l'intégration art. 77
  de 86-4c, en cours. Valeurs grepées : `205`, `option`, `restent`, `le restent`, `CHIFFRE_OPTION`, `ne change donc que`.
  Copies signalées : registre (Q-4c-1, Q-4c-3 « la vente 205 restent offertes ») et 86-4c (AC-3, Q-4c-1) disent encore
  l'option offerte ou non refusée — à l'orchestrateur et à l'intégration art. 77 de 86-4c. Statut : **`drafted`** (un
  MEDIUM : une passe de plus suivra).

- 2026-12-19 — **Validation P18 (passe ciblée, modèle B)** sur `902bf25ef` (remédiation P17). Décompte : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 1 LOW, tous remédiés. Lignes lues et justes : `vat_form.rs:64` ; `vat_lines.rs:142` (`form_box: Option<u16>`),
  `:296`, `:321`, `:345-356` ; `vat_lines_documents.rs:24-25`, `:68`, `:116` ; `vat_codes.rs:152` (`impot_au_decompte`),
  `:570`, `:611-618` (`OPTION`, `TOUTES = MethodSet::ALL`) ; `vat-code-select.ts:32` ; `vat-code-select.test.ts:476`, `:480`
  (`codesDeVente` sans méthode, non touché). Recherche Q-3-1 lue (l. 82, 146-151) : l'art. 77 al. 2 OTVA n'y est établi que
  pour la TDFN, rien pour le forfait. Remédié : (M1) la précision P17 (forfait = extension du coordinateur, non établie)
  n'avait pas été propagée : le titre de l'AC-3b, le paragraphe « Vente à option », l'annotation de C-3-29, C-3-33, le
  manuel FR (AC-16) et les Notes de version disaient encore l'option interdite « au taux forfaitaire » ou « établi par la
  recherche » ; reformulés (TDFN établi, forfait par décision du coordinateur, à confirmer) ; (L1) le Vitest de l'AC-3b sans
  la garde d'égalité de `CHIFFRE_OPTION` promise par P17 (L3) ; ajoutée. Valeurs grepées : `taux forfaitaire`, `établi par`,
  `ni au forfait`, `205`, `CHIFFRE_OPTION`. Copies signalées : entrées passées du Change Log (2026-12-19, « établi par la
  recherche ») laissées, relevés datés ; registre et 86-4c comme en P17. Statut : **`drafted`** (un MEDIUM : une passe de
  plus suivra).

- 2026-12-19 — **Validation P19 (passe ciblée, modèle A)** sur `499919cc7` (remédiation P18). Décompte : 0 CRITICAL, 0 HIGH,
  0 MEDIUM, 1 LOW, remédié. Les six reformulations de P18 (titre de l'AC-3b, paragraphe « Vente à option », annotation de
  C-3-29, C-3-33, manuel FR de l'AC-16, Notes de version) sont justes : la recherche Q-3-1 (l. 82, 151) n'établit l'art. 77
  al. 2 OTVA que pour la TDFN ; l'extension au forfait est dite décision du coordinateur partout. La garde Vitest de P18
  est juste : `CHIFFRE_DIMINUTIONS` en `vat-code-select.ts:32`, garde `vat-code-select.test.ts:476`
  (`expect(CHIFFRE_DIMINUTIONS).toBe(235)`) ; `CHIFFRE_OPTION = 205` en `vat_form.rs:64`, la constante d'écran reste à
  créer (AC-3b). Remédié : (L1) deux phrases où « établi par la recherche » s'accordait mal ou portait sur « l'option n'est
  pas offerte » (fait de Kesh, non du droit) — titre de l'AC-3b et parenthèse de l'AC-9 (base des parts) : récrites
  « l'interdiction d'opter en TDFN, établie par la recherche Q-3-1 ». Valeurs grepées : `établi par`, `77 al. 2`,
  `au forfait`, `par prudence`, `CHIFFRE_OPTION` ; aucune autre copie hors des entrées passées du Change Log (relevés
  datés, laissés). Copies signalées : registre et 86-4c comme en P17. Statut : **`ready-for-dev`** (rien au-dessus de LOW).

- 2026-12-21 — **Développement (étape 0 et deux temps)**. **Étape 0, lignes lues** : fiche entière ; consignes
  communes ; `REPRISE.md` l. 3, 9-10, 47 (86-3 relancée sur `1de9720f0`, montages SQL de 86-4c, aide `common/tva.rs`,
  test 14 de 86-4a) ; `reprises-croisees.md` l. 245-257 (C-4a-14 : `est_de_taux_net` rend `true` pour les deux codes —
  fait ; test 14 — écrit ; aide `common/tva.rs::code` — non employée par les tests neufs de TDFN, qui montent des codes
  d'activité ; trois tests de 86-4c montés par SQL sans activité — remontés, Dev Agent Record), l. 6 (magasin de 86-2,
  zone `vat-activities-shares-slot` — employés), l. 84, 98 (`vatActivityWarningText`, `getVatActivityShares` exportés) ;
  `issues-a-ouvrir.md` l. 30 (Q-3-1 de deux sens : hors story, rien) ; rapport de reprise `done/86-23-reprise-p1.md`
  (forme des taux de 85-4b, C-3-28, AC-19 « Cinq codes » — appliqués) ; ajouts du coordinateur (LOW-1 de
  l'intégration de 86-2 : `activityId` lu à `vat-codes.types.ts`, non à la l. 33 ; noms livrés par 86-2 employés sans
  doublon). **Recontrôle P8** : la zone `<div data-testid="vat-activities-shares-slot">` de `VatActivitiesSection.svelte`
  (l. 737 avant la story) existe, sans prop ni snippet : le panneau y est monté avec `{years}`. **Dépendances 86-1a/86-1b**
  relues au code : `VatCode.activity_id`, `VatNetRate::method()`, `vat_net_rates::list_for_company_year` et
  `vat_activities::list_by_company` génériques en `Executor`, `avertissements_taux_net` publique, constantes de
  `kesh_vat::droit` — conformes. `vente_imposable` (`vat_codes.rs:376`) et `impot_au_decompte` (`:152`) existent déjà
  (86-4c, 86-4a) : réemployés, aucune seconde définition. C-0-27 / 85-9 : nombre par `formatSwissRate`, « % » au
  gabarit avec espace ordinaire **dans les quatre locales** (C-3-37). Huit constructions d'`EntreeProposition` recomptées
  (`grep -rn "EntreeProposition {" crates`). Temps (i) serveur `9b074f23a`, temps (ii) écran `182d7ccbb`, docs
  `84a542fdb`, correctif E2E `6f67d0861`. Gates et écarts : Dev Agent Record. Statut : **`review`**.

- 2026-12-21 — **LOW de la revue de code P1** (0/0/0/5, `86-3-review-p1.md`), un lot. **L1** : `docs/api-external.md`
  (§ parts, « Base ») et le manuel (`rapports-comptables.tex`, « Les parts des activités ») décrivent l'exportation
  « rattachée à son activité (champ Activité de la ligne) », que seule 86-3b rend vraie (`lire_parts` pose toujours
  `activity_id = None` pour une exportation) ; l'epic sort en une release avec 86-3b : texte gardé, renvoi à 86-3b dans
  `reprises-croisees.md` (« Pour 86-3b ») — 86-3b le rend vrai et le vérifie. **L2** : point à confirmer tracé —
  l'exclusion de la vente à option (205) **au taux forfaitaire** (`vente_offerte_a_la_methode`, miroir `venteAOption`)
  repose sur la décision du coordinateur C-4c-10, base légale (renvoi des art. 97 ss OTVA) non établie, à confirmer au
  décideur TVA ; proposition et sélecteur seulement, jamais un refus ; aucun code changé (note à l'AC-3b, précision P17).
  **L3** : `services/mod.rs`, paragraphe « Les parts des activités — Story 86-3 » au commentaire de module. **L4** :
  prédicat `peutAllerAuxActivites(role)` (`vat-entry-warnings.ts`, aucun prédicat « Administrateur » partagé au dépôt),
  employé aux trois sites (formulaire, page de l'écriture, assistant), test Vitest. **L5** : `venteImposableSansActivite`
  tolère un `formBox` absent (`?? null`), test Vitest. Gates ciblés : ci-dessous.
  Gates de ce lot : `cargo fmt --all -- --check` vert ; nextest ciblée `binary(services_motif)` verte ; Vitest ciblé
  (`vat-code-select`, `journal-entries`, `i18n-keys`, `i18n-libelle-en-dur`, page de l'écriture) 50 fichiers, 1243 verts ;
  `npm run check` 0 erreur. Gate complet au gate d'intégration (fusion de l'epic corrigé par le coordinateur).
- 2026-12-21 — **Revue d'intégration de la fusion de 86-3** (`1eaa5804d`, `done/integ-3.md` : 0/0/2/5), correctif
  `fix/86-integ3-avertissements`. **MEDIUM-1** : le compte rendu d'acceptation (`VatAcceptWarnings.svelte`, prestataires
  et rapprochement), quatrième site d'affichage des avertissements de saisie, appelait `vatWarningText(w.warning, [])`
  sans le rôle : un Administrateur lisait « demandez à l'administrateur… », contre l'AC-14 et la règle VO7. Aligné sur
  l'assistant : `peutAllerAuxActivites(authState.currentUser?.role)`, rendu par `vatWarningSegments`, noms du chemin
  liés ; Vitest `VatAcceptWarnings.test.ts` (Administrateur, Comptable, autre code), vu rouge sans le correctif. Sites
  relus : `vatWarningText` et `vatWarningSegments` partout ; `vat-recoding.ts:588` (`avertissementApercu`, recodage et
  appariement) laissé sans le rôle : le serveur n'y rend pas les avertissements de taux net (C-3-2). **MEDIUM-2** :
  fiche 86-4b amendée (AC-4, test). **LOW-3** : forme `{ $x } %` avec l'espace dans les quatre locales (C-0-30 révisé),
  corrigée à l'AC des parts (l. 709, 711) et annotée à C-3-24. LOW-2, LOW-4 : fiche 86-3b ; LOW-5 : registre ; LOW-1 :
  transitoire, traité par 86-4b.
