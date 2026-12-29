# Story 86-1b : Activités et taux nets — routes, codes d'activité, proposition, audit

Status: done

<!-- 2026-12-17 : `review` pour le **temps 1** seulement (AC-1 à AC-3 ; Dérogation, point 1). Le temps 2 (AC-4 à
     AC-11) ne commence qu'après la revue de code complète close du temps 1.
     2026-12-18 : revue P1 du temps 1 terminée (0/0/0/5) ; temps 2 développé, `review` pour le **temps 2**. -->


<!-- Fiche née le 2026-12-10 du découpage de la fiche 86-1 (arbitrage C-0-16 du registre). Le texte des critères est
     celui de la fiche 86-1 après sa validation P2, renuméroté ; ce qui relève de 86-1a y renvoie.
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : 86 — TDFN et taux forfaitaires (TVA-6 de la conception ; fichier
`_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`). **Branche** : `story/86-1b-activites-taux-nets-routes`,
partie de `epic/tva-6-tdfn`, **après la fusion de 86-1a** dans la branche d'epic. **Issue** : aucune fermée ; une issue
de limite **ouverte** par le développement (tâche 9).
**Migration** : **non** (celle de l'epic est en 86-1a).
**Dépend de** : **86-1a** (schéma, `kesh_vat::droit`, règles pures de l'activité, du taux net et de l'avertissement,
entités, dépôts, sauvegarde), Epic 81 (codes, équivalences, réglages par année — sur la branche). **Bloque** : 86-2 ; et,
pour leurs E2E qui posent activités et taux par l'API, 86-3, 86-4a, 86-5b (et ex-86-6, epic de suite).
**Fiche d'origine** : `86-1-activites-taux-nets-serveur.md` (statut `split`) ; précédente : `86-1a-activites-taux-nets-domaine.md`.

## Story

En tant qu'**Administrateur d'une société au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire**,
je veux **déclarer par l'API les activités de ma société, le taux net que l'AFC applique à chacune pour chaque année, et
des codes TVA d'activité, dont Kesh me propose les noms et les équivalences**,
afin que **les ventes puissent porter l'activité dont le taux s'applique, et que le formulaire et le XML eCH-0217
(`simpleTaxRateMethod`) puissent se calculer par activité dans les stories suivantes**.

## Contexte

86-1a a posé le socle sans route (deux tables, `vat_codes.activity_id`, `kesh_vat::droit`, règles pures `valider_activite`,
`valider_taux_net`, `avertissements_taux_net`, dépôts, sauvegarde). Cette story pose ce qui se voit de l'extérieur :
la **règle du code d'activité** dans `valider_code` et sa **tolérance de l'existant** dans la route, le champ
`activityId` des routes `vat-codes`, les **routes des activités et des taux nets**, la **proposition** des codes
d'activité (règle pure `proposer_codes` et sa lecture) et leur **confirmation** atomique, l'**audit**, les messages
**i18n** (quatre locales), et `docs/api-external.md`. Elle ne calcule **aucun** chiffre du formulaire (86-5a1),
n'avertit ni des parts ni de la caducité (86-3, route `…/shares`), n'avertit pas d'un taux changé après un dépôt
(`VAT_NET_RATE_CHANGED_AFTER_FILING`, 86-5a2 — jamais un refus : décision du décideur TVA du 2026-12-17), et
n'a pas d'écran (86-2).

**Droit retenu** : celui de 86-1a (§ *Contexte*) ; ici, le refus HTTP des deux certitudes (code technique inconnu, taux
technique différent de la norme) et la limite du taux annuel (C-0-7) écrite à `docs/api-external.md` avec le numéro de
l'issue ouverte par cette story.

**Taille** (§ *Règle de splitting préventif*) : **cinq crates ou dossiers de premier niveau** — `kesh-core`
(`proposer_codes`, règle de `valider_code`), `kesh-db` (une fonction de dépôt d'ajout d'équivalence, AC-7, et la lecture
des catégories `CH`, C-1b-2), `kesh-api`, catalogues i18n (`crates/kesh-i18n/locales/`), `docs/` (`api-external.md`,
`MULTI-TENANT-SCOPING-PATTERNS.md`, le compte des routes du manuel d'administration, AC-11) — mais **huit modules
métier** (CLAUDE.md compte les « modules métier de premier niveau » ; décision de l'orchestrateur pour 86-4a et 86-1a,
C-1-19) : `kesh-core/accounting` (`vat_activities`, `vat_codes`), `kesh-db` (dépôts `vat_codes`, `vat_rates`),
`kesh-api/routes/vat_codes`, `kesh-api/routes/vat_activities` (neuf), `kesh-api/routes/vat_settings` (`est_association`
en `pub(crate)`), le socle de `kesh-api` (montage `lib.rs`, mappeur `errors.rs`, `audit_labels.rs`), `kesh-i18n`,
`docs/`. Le `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` est **relu** (tâche 6) : la garde compte des
sites d'appel du frontend, des clés serveur seules ne le changent pas ; s'il change, c'est un module de plus, à déclarer
à l'orchestrateur. **Seuil dépassé : dérogation écrite** (section *Dérogation à la règle de splitting*, C-1b-1), la
story étant déjà née d'un découpage (C-0-16) et la cascade close (C-0-18).

### Correspondance des critères (fiche 86-1 → 86-1b)

| Ancien AC (86-1) | Nouvel AC (86-1b) | Objet |
|---|---|---|
| AC-1 à AC-10 | → 86-1a AC-1 à AC-10 | Migration, droit, règles pures de l'activité, du taux, de l'avertissement |
| AC-11 | AC-1 | Proposition de codes, pure (C-1-17) |
| AC-12 | AC-2 | Code d'activité dans `valider_code` (C-1-17) |
| AC-13 à AC-16 | → 86-1a AC-11 à AC-14 | Entités, dépôts, sauvegarde et export |
| AC-17 | AC-3 | `activityId` sur `vat-codes` |
| AC-18 | AC-4 | Routes des activités |
| AC-19 | AC-5 | Désactivation |
| AC-20 | AC-6 | Proposition de codes (route) |
| AC-21 | AC-7 | Confirmation |
| AC-22 | AC-8 | Audit |
| AC-23 | AC-9 | Multi-société |
| AC-24 | AC-10 | `docs/api-external.md` |
| AC-25 | AC-11 (commun, aussi 86-1a AC-15) | Manuel |

## Acceptance Criteria

### A. Règles pures (`kesh-core`)

**AC-1 — Proposition de codes, pure** (module `crates/kesh-core/src/accounting/vat_activities.rs` de 86-1a) :
`pub fn proposer_codes(activite: &ActiviteExistante, categories: &[String], codes: &[CodeExistant], contexte:
&ContexteProposition<'_>) -> PropositionDeCodes`, où `activite` est un type **neuf** de ce module,
`ActiviteExistante { id: i64, numero: String, libelle: String, active: bool }` (`kesh-core` ne connaît pas l'entité de
`kesh-db` ; la route le remplit depuis `VatActivity` de 86-1a, AC-11), `categories` sont les catégories **canoniques** des
taux `CH` de la société (lecture : C-1b-2), `codes` les codes de la société — type **neuf `CodeExistant`** (`id`, `code`, genre, chiffre, catégorie,
juridiction, `activity_id`, méthodes, actif, équivalences `(méthode, id)`), **distinct** de `CodeLu` de `vat_lines.rs`
(sans identifiant ni nom, lu par la saisie ; **aucune** story de l'epic n'y ajoute `activity_id` : 86-3 a sa fonction
pure à part, C-3-1 de sa fiche) — et `contexte` porte
(a) `flat_rate_admis: bool` (la société est une association : `est_association`, le même contrôle que les réglages
par année, `routes/vat_settings.rs:402-412`, fonction privée aujourd'hui, passée en `pub(crate)` pour être appelée sans
seconde requête écrite (DRY), conception § 1.4 : « le taux forfaitaire n'est proposé qu'aux sociétés de
type `Association` ») et (b) `libelle_du_code: &dyn Fn(&str) -> String` (le libellé proposé pour un libellé d'activité,
fourni par la route depuis le catalogue i18n, ci-dessous). **Activité inactive** (`activite.active` faux) : aucune proposition, `codes: []` (C-1b-4 ; la confirmation d'une activité inactive est refusée, AC-7). Elle rend, sinon, pour chaque catégorie parmi `normal`, `reduced`,
`special` **présente** dans `categories` (C-1-4) :
- un code proposé : code court `ACT<numéro>` + suffixe (`""`, `RED`, `HEB` ; au plus 11 caractères pour 16 admis),
  libellé `libelle_du_code(<libellé de l'activité>)` **tronqué à 128 caractères** (`LABEL_MAX_LEN`, le contrôle de
  `analyser` : un libellé d'activité de 128 caractères précédé de « Ventes — » dépasse la limite, et la proposition
  ne doit jamais être refusée à la confirmation sans que l'utilisateur ait rien changé), genre
  `sale`, chiffre `None`, catégorie, méthodes {`net_tax_rate`, `flat_rate`}, `activity_id`, part déductible 100 ;
  `selected = true` pour `normal`, `false` pour les deux autres ; `codeTaken = true` si le code court existe déjà dans
  la société (comparaison insensible à la casse ASCII et aux espaces de bord, comme `code_exists_in_tx`) ;
- l'équivalence `effective → <code de vente suisse>` sur le code proposé, et les équivalences
  `net_tax_rate → <code proposé>` et — **si `flat_rate_admis`** (C-1-13) — `flat_rate → <code proposé>` sur ce code de vente
  (une société qui n'est pas une association ne se voit proposer aucune équivalence `flat_rate`, comme ex-86-6 AC-16
  (epic de suite) le suppose ; le **code** proposé reste valide pour les deux méthodes, donnée modifiable) — **seulement** s'il existe
  **exactement un** code candidat : actif, genre `sale`, chiffre `None`, même catégorie, juridiction `CH`, sans
  activité, valide pour `effective` et non valide pour la méthode visée ; zéro ou plusieurs candidats → aucune
  équivalence proposée, `equivalenceCandidates` liste les ids (C-1-5 ; « un appariement propose, il ne crée jamais ») ;
- une équivalence inverse déjà portée par le candidat pour la méthode → non proposée, rendue en
  `existingEquivalences[{ method, codeId }]` (jamais remplacée).

La fonction ne lit **aucun nom** de code du jeu suisse : le candidat se trouve par genre, chiffre, catégorie,
juridiction et activité. Les trois noms de catégorie et les trois suffixes sont une table nommée
`CATEGORIES_PROPOSEES: [(&str, &str); 3]` documentée (C-1-4).

**Libellé localisé** (C-1-12) : le préfixe « Ventes — » n'est pas un littéral de la règle pure ; la route le lit au
catalogue (`state.i18n.format(&locale, "vat-activity-proposed-code-label", Some(&args))`, `args` portant `label`) dans la
**langue comptable** de la société (`Locale::from(company.accounting_language.as_str())`, comme
`routes/bank_accounts.rs:1433`), et **retire les marques d'isolation** que Fluent pose autour d'une variable
(`.replace(['\u{2068}', '\u{2069}'], "")`, comme `opening_entry_description`, `bank_accounts.rs:1194-1207`) : le
libellé est stocké à la confirmation, et ces deux caractères invisibles compteraient dans les 128 et se recopieraient
dans les exports. Clé `vat-activity-proposed-code-label` aux **quatre** catalogues (`Ventes — { $label }`,
`Verkäufe — …`, `Vendite — …`, `Sales — …`). Une seule fonction de la route fabrique ce libellé (passée en
`libelle_du_code`, DRY). Le libellé proposé est une donnée que l'utilisateur renomme ; le serveur n'y revient jamais.

**AC-2 — Code d'activité dans `valider_code`** (`crates/kesh-core/src/accounting/vat_codes.rs:345-415`) :
`VatCodeRules` (`:233-249`) reçoit `pub activity: bool` (le code porte une activité). Règles ajoutées, **dans cet ordre,
après toutes** les règles existantes (chiffre, catégorie, méthodes, part déductible, et l'attribut d'autoliquidation
`ReverseChargeNotAllowed` de 85-6b1, `:404-413` : un code qui viole une règle ancienne rend le refus ancien, comme
avant) :
1. `activity` et (genre ≠ `sale` ou chiffre ≠ `None`) → `VatCodeRuleError::ActivityNotTaxableSale` (champ `activityId`) ;
2. `activity` et `methods` contient `effective` → `ActivityMethods` (champ `methods`) — méthodes ⊆ {`net_tax_rate`,
   `flat_rate`}, non vide par la règle existante ;
3. **sans** activité, genre `sale`, chiffre `None` et `methods` contient `net_tax_rate` ou `flat_rate` →
   `ActivityRequired` (champ `activityId`) : une vente imposable valide en TDFN ou au taux forfaitaire ne se calcule
   que par son activité (certitude ; ⚠️ changement de contrat, C-1-7). Cette règle est **pure** : la **tolérance** d'un
   code déjà dans ce cas (`PUT` qui ne l'élargit pas) est celle de la route, AC-3 et C-1-11 ; et la règle ne vaut que
   pour un code de juridiction `CH` (la juridiction n'est pas dans `VatCodeRules` : c'est la route qui l'écarte pour un
   autre code, AC-3 et C-1-16 — sinon un code étranger serait à la fois tenu de porter une activité et empêché d'en
   porter une par `ActivityNotSwiss`) ;
4. la catégorie obligatoire et la part déductible 100 sont **déjà** tenues par `categorie_exigee` (`(Sale, None)` →
   catégorie exigée, `:315`) et `DeductibleNotAllowed` (`:389-397`) : aucune règle neuve, un test chacune pour un code
   d'activité.

La juridiction `CH` d'un code d'activité ne se lit pas dans `VatCodeRules` (pure, sans juridiction) : elle se contrôle
dans `controler_en_base` de la route (AC-3), par une fonction pure neuve
`pub fn activite_admise(juridiction: Juridiction) -> Result<(), VatCodeRuleError>` (`ActivityNotSwiss`, champ
`activityId`). Le refus de ces règles reste le refus existant des règles de code : **`400 VALIDATION_ERROR` qui nomme le
champ** (`champ(e.champ(), e)`, `routes/vat_codes.rs:435`, dans `regle_du_code`) — le code `VAT_CODE_ACTIVITY_RULES` du fichier d'epic
**n'est pas créé** (C-1-2). `JEU_SUISSE` reste valide (`:510-…` : les seuls codes `(sale, None)` sont `TVA`, `TVARED`,
`TVAHEB`, valides en `effective` seulement) ; `CodeDuJeu::rules()` (`:441-450`) pose `activity: false`, et la garde
`jeu_suisse_trente_et_un_codes_valides_et_uniques` (`:1288-1300`, `valider_code(&c.rules())`) reste verte. **Codes de
l'Epic 85** (E86-16) : la règle les vise comme tout code de vente suisse, sans en refuser aucun — `PSETRUE` (85-6b1 :
vente au chiffre 221, toutes méthodes, autoliquidation) a un chiffre, donc n'est pas une vente imposable sans chiffre ;
`SANSIP` (85-7a : achat sans chiffre, toutes méthodes) n'est pas une vente ; tous deux refusent une activité
(`ActivityNotTaxableSale`). Leur création n'est pas touchée : `install_swiss_set_in_tx`
(`repositories/vat_codes.rs:575`, appelé aussi par le jeu de démonstration, `kesh-seed/src/lib.rs:435`) ne passe pas
par `valider_code`, et la migration `20261217000001` n'écrit aucun code. Les **neuf** littéraux de `VatCodeRules` relevés
à la tête `4e93e7a1a` (`grep -rn 'VatCodeRules {' crates`) reçoivent le champ : `routes/vat_codes.rs:427`
(`regle_du_code`), `kesh-core/.../vat_codes.rs:442` (`rules`), `:899` (aide `r` des tests), `:914`,
`tests/textes_coherents.rs:5145, 5299, 5334, 5375, 5467` (tous de méthodes `EFFECTIVE` : aucun verdict ne change).

### B. Routes (`kesh-api`)

**AC-3 — `activityId` sur `vat-codes`** (`crates/kesh-api/src/routes/vat_codes.rs`) :
- **Tolérance de l'existant (C-1-11)** : au `POST`, tout refus de règle est levé (l'API ne crée que des codes `CH`,
  `create_vat_code`). Au `PUT`, un refus **`ActivityRequired` seul** n'est pas levé quand le code lu **est déjà** une
  vente sans chiffre et sans activité valide pour `net_tax_rate` ou `flat_rate`, et que les méthodes du corps parmi
  {`net_tax_rate`, `flat_rate`} sont **incluses** dans celles du code lu (le `PUT` ne rend le code valide pour aucune
  méthode de plus) ; et il n'est **jamais** levé pour un code lu d'une autre juridiction que `CH` (C-1-16 : la règle
  ne vaut que pour la classification suisse, `tva-internationale.md` § 7 ; un tel code ne peut porter d'activité,
  `ActivityNotSwiss`). **Où se décide le refus au `PUT`** (relu à la tête `4e93e7a1a`, après l'Epic 85) : le refus de règle
  est calculé par `regle_du_code` (`:419-436`, seule conversion `.map_err(|e| champ(e.champ(), e))`, `:435`), appelée
  par `analyser` (`:281-417` ; au `POST`, `Regles::Levees`, le refus est levé aussitôt) et, au `PUT`, par
  `attribut_effectif` (`:443-458`, 85-6b1), qui recalcule la règle **sur les attributs effectifs** (valeurs lues pour
  ceux que le corps omet) après la lecture du code lu ; la règle rendue par `analyser` au `PUT` est ignorée
  (`_regle_sans_attribut_lu`, `:904`). Pour décider, `regle_du_code` rend la **variante** `VatCodeRuleError` (et non
  l'`AppError` déjà formée) : `ActivityNotTaxableSale` nomme aussi `activityId`, le champ ne suffit pas à reconnaître
  `ActivityRequired` (`ActivityNotSwiss`, lui, est levé par `controler_en_base`, avant, et n'est jamais toléré) ; la tolérance juge la variante rendue par `attribut_effectif`, et la
  conversion en `400 VALIDATION_ERROR` (`champ(e.champ(), e)`, une seule fonction) se fait au moment de lever — dans
  `analyser` au `POST`, dans `update_vat_code` (`:916-930`) au `PUT`. L'exception existante de désactivation seule
  (`ne_fait_que_desactiver`) reste la seule autre. Sans cette tolérance, un code que 81 a permis de
  valider en TDFN **employé par des lignes** deviendrait ni modifiable (libellé, équivalences) ni corrigeable (ses
  méthodes ne se changent plus : `409 VAT_CODE_IN_USE`) : seul le désactiver resterait. Le corps qui **ajoute** une de ces
  méthodes ou qui pose `activityId` sur un code non conforme reste jugé par les règles.
- `VatCodeBody` (`:199-224`) : `#[serde(default, deserialize_with = "crate::extractors::present_or_null")]
  activity_id: Option<Option<i64>>`, **comme `reverse_charge`** (85-6b1, `:219-223`) ; un nombre non positif → `400
  VALIDATION_ERROR` qui nomme `activityId` ; `VatCodeResponse` (`:122-…`, `build` `:155`) : `activityId` (nombre ou
  `null`, toujours présent) ; sens du champ (**Q-1b-1**, règle C-6b1-3 de l'Epic 85) : **absent** = `null` au `POST`, et
  au `PUT` **la valeur enregistrée gardée** ; **`null`** = aucune activité (au `PUT` : l'activité est retirée) ;
  **nombre** = l'activité posée. `Analyse.fields.activity_id` est lu du corps ; **la valeur d'attente que 86-1a a posée
  dans `attribut_effectif` (`a.fields.activity_id = lu.activity_id;`) n'y reste que pour un corps sans `activityId`**
  (`b.activity_id.is_none()`, comme `b.reverse_charge.is_none()`, `:444-446`) : inconditionnelle, le `PUT` ne
  changerait jamais l'activité et `change_le_sens` comparerait deux valeurs égales (mutation prescrite) ; absente, un
  client qui ignore le champ — l'écran des codes avant 86-2 (`payloadOf`, `vat-codes.api.ts`) — effacerait l'activité
  (refusée par `ActivityRequired` pour un code d'activité valide en TDFN, et par `change_le_sens` pour un code employé :
  l'écran ne pourrait plus renommer un code d'activité) ; `valider_code` reçoit
  `activity: activity_id.is_some()` de la valeur **effective**.
- `controler_en_base` (`:512-559`, qui reçoit déjà la juridiction du code, `Juridiction::CH` au `POST`, celle du code lu
  au `PUT`) : si `activity_id` est posé, l'activité est lue par
  `vat_activities::find_by_id_for_company` (86-1a, AC-12 ; absente ou d'une autre société → `400 VALIDATION_ERROR`
  « l'activité est introuvable », champ `activityId`) ; une activité **inactive** n'est admise que si le code la porte
  déjà (patron des équivalences « neuve », `:543-548`) ; puis `activite_admise(jurisdiction)` (AC-2).
- `change_le_sens` (`:935-938`) inclut `before.activity_id != a.fields.activity_id` : un code **employé** ne change pas
  d'activité (`409 VAT_CODE_IN_USE` ; message des quatre catalogues et de `errors.rs:5576-…` complété : « … ni
  d'activité … » ; `docs/api-external.md:3526` de même).
- `ne_fait_que_desactiver` (`:469-492`) compare aussi `activity_id` (comme `reverse_charge`, `:490`).
- `snapshot` d'audit (`:562-581`) porte `activity_id`.
- `GET /vat-codes` rend `activityId` pour chaque code ; aucun filtre neuf.

**AC-4 — Routes des activités** (fichier neuf `crates/kesh-api/src/routes/vat_activities.rs`, déclaré dans
`routes/mod.rs`) — corps lus par `impl_validation_extractor!` (`400 VALIDATION_ERROR`), mutation = onboarding terminé +
verrou de société (`bank_accounts::acquire_company_sentinel_lock`) + audit dans la transaction (patron de
`create_vat_code`, `:663-700`) ; règles de 86-1a (`valider_activite`, `valider_taux_net`, `avertissements_taux_net`) et
dépôts de 86-1a (AC-12, AC-13) :

| Route | Rôle | Réponse |
|---|---|---|
| `GET /api/v1/vat-activities?includeInactive=` | tout rôle, clés d'API comprises | `200`, activités triées par numéro (octet), chacune avec `inUse` |
| `GET /api/v1/vat-activities/{id}` | idem | `200` ; `404 VAT_ACTIVITY_NOT_FOUND` |
| `POST /api/v1/vat-activities` | Administrateur, fermée aux clés | `201`, `{ activity, codeProposal }` (AC-6) |
| `PUT /api/v1/vat-activities/{id}` | Administrateur | `200` ; corps `{ activityNumber, label, active, version }` |
| `DELETE /api/v1/vat-activities/{id}` | Administrateur | `204` ; corps `{ version }` |
| `GET /api/v1/vat-activities/{id}/net-rates` | tout rôle, clés comprises | `200`, taux par année décroissante, chacun avec `warnings` (86-1a, AC-10) |
| `PUT /api/v1/vat-activities/{id}/net-rates/{year}` | Administrateur | `201` (création, `version` omise) / `200` (remplacement, `version` exigée) ; `{ netRate, warnings }` |
| `DELETE /api/v1/vat-activities/{id}/net-rates/{year}` | Administrateur | `204` ; corps `{ version }` |
| `GET /api/v1/vat-activities/{id}/code-proposal` | tout rôle, clés comprises | `200`, la proposition (AC-6) |
| `POST /api/v1/vat-activities/{id}/codes` | Administrateur | `201`, `{ codes, updatedCodes }` (AC-7, C-1-14) |

**Formes JSON** (camelCase ; `86-2` les consomme, D-1 de sa fiche) :
- `POST /vat-activities` : corps `{ activityNumber, label, active? }` (`active` vrai par défaut) ; réponse `201`
  `{ activity, codeProposal }` ; `activity` = `{ id, activityNumber, label, active, inUse, version, createdAt, updatedAt }`.
  `PUT` : `{ activityNumber, label, active, version }` → `200`, `activity`. `DELETE` : `{ version }` → `204`.
  `activityNumber` et `label` sont rognés ; longueurs : numéro 5, libellé 128 caractères.
- `PUT /vat-activities/{id}/net-rates/{year}` : corps `{ method, rate, ownRate?, grantedOn?, afcReference?, version? }` ;
  `rate` en **chaîne décimale** (`"7.80"`, comme `deductiblePct`), `ownRate` vrai par défaut, `grantedOn` en `AAAA-MM-JJ`
  ou `null`, `afcReference` de 64 caractères au plus ou `null` (vide refusé : `chk_vat_net_rates_afc_reference`) ;
  réponse `{ netRate, warnings }`, `netRate` = `{ id, activityId, year, method, rate, ownRate, grantedOn, afcReference,
  version, createdAt, updatedAt }` et `warnings` = `[{ code, params }]` (`VAT_NET_RATE_METHOD_MISMATCH`, `params`
  `{ year, method, yearMethod }` ; liste ouverte : 86-5a2 y ajoute `VAT_NET_RATE_CHANGED_AFTER_FILING`). `GET …/net-rates` : `[netRate + { warnings }]`, année décroissante. `DELETE` :
  `{ version }` → `204`.
- `GET /vat-activities?includeInactive=` : tableau d'`activity` triées par numéro à l'octet ; sans le paramètre, les
  activités **actives** seulement ; `includeInactive` vaut `true` ou `false`, toute autre valeur →
  `400 VALIDATION_ERROR` qui le nomme (même lecture que `GET /vat-codes`, `routes/vat_codes.rs:66-90` — la méthode
  privée `ListVatCodesQuery::include_inactive` est factorisée en une fonction `pub(crate)` que les deux routes appellent,
  aucune seconde lecture écrite).
  `GET /vat-activities/{id}` : `activity`.
- `GET …/code-proposal` : `codeProposal` = `{ codes: [...] }` (AC-6), la même forme qu'au `POST`.
- `POST …/codes` : réponse `201` `{ codes, updatedCodes }` — `codes` les codes créés et `updatedCodes` les codes de
  vente qui ont reçu une équivalence (leur nouvelle `version`, que l'écran doit reprendre avant un `PUT`), chacun dans la
  forme de `GET /vat-codes` (`VatCodeResponse`, `activityId` compris) (C-1-14) ; un refus d'entrée nomme
  `codes[i].<champ>` dans son message `VALIDATION_ERROR` (AC-7).
- `details.expectedRate` et `details.rate` de `VAT_NET_RATE_TECHNICAL_MISMATCH` : **chaînes décimales en pour-cent** à
  deux décimales (`"3.00"`), comme `rate` — la règle pure rend `attendu` en centièmes (`TaxRate`), la route le convertit.
- Les refus portent le `error.code` et les `details` ci-dessous ; le message est traduit (quatre locales).

**RBAC vérifié au code** (C-1-8) : les mutations des codes et des réglages TVA sont **Administrateur seul**, montées
dans `admin_routes` (`crates/kesh-api/src/lib.rs:326-680`, codes et réglages TVA aux `:364-391`), fermées aux clés d'API ; leurs lectures sont dans
`authenticated_routes` (`:1484-1505`, dont `GET /vat-codes/proposal` de l'Epic 85). Les routes neuves suivent exactement ce partage. Le compteur de constructeurs du
bloc `admin_routes` (`tests/admin_pat_denied_e2e.rs:46-57` — **71** dans le test et dans le commentaire de
`lib.rs:329` à la tête `4e93e7a1a`, à recompter à l'étape 0) monte de **6** (POST, PUT, DELETE activité ; POST codes ; PUT, DELETE taux), soit **77**, et la liste de
couples du test les reçoit ; le commentaire de `lib.rs:329` et celui du test sont réécrits au chiffre recompté.

**Refus** (mappeur `crates/kesh-api/src/errors.rs`, messages i18n quatre locales, `details` stables) :
- `400 VAT_ACTIVITY_INVALID` — `details: { field, reason }` (`champ()` et `raison()` de 86-1a, AC-8) ;
- `409 VAT_ACTIVITY_DUPLICATE` — numéro déjà pris dans la société (contrôle préalable `number_exists_in_tx` et
  traduction de la violation d'unicité) ; `details: { activityNumber }` (C-1-9) ;
- `404 VAT_ACTIVITY_NOT_FOUND` — activité absente ou d'une autre société (C-1-9) ;
- `409 VAT_ACTIVITY_IN_USE` — `DELETE` d'une activité employée par un code, y compris un emploi posé pendant le
  `DELETE` (1451 traduite, patron de `delete_fk_to_in_use`, `vat_codes.rs:853`, avec son test « ne traduit que la
  1451 ») ; et `PUT` qui change le **numéro** d'une activité employée (le numéro est l'`activityID` des lignes déjà
  codées) ; `details: { id }` ;
- `400 VAT_NET_RATE_INVALID` — `details: { field, reason }` (86-1a, AC-9 : `method_invalid`, `rate_out_of_range`,
  `rate_too_precise`) ; l'**année du chemin** hors de 1000–9999 ou non entière se lit par `annee_du_chemin`
  (`routes/vat_settings.rs:321-331`, `pub(crate)`, déjà réemployée par les périodes de TVA et par 86-3) → `400
  VALIDATION_ERROR` qui nomme `year`, comme partout ailleurs (C-1b-3 ; aucune raison `year_invalid`) ;
- `400 VAT_NET_RATE_TECHNICAL_MISMATCH` — `details: { activityNumber, expectedRate, rate }` (taux en chaînes décimales en pour-cent, `"3.00"`) ; levé aussi par un `PUT`
  d'activité qui passe le numéro à un code technique alors qu'un taux existant en diffère. Les deux taux **écrits dans le
  message** s'écrivent en nombre seul par `taux_d_un_message` (`errors.rs:4273-4279`, qui appelle
  `kesh_core::accounting::vat::taux_court` dans la langue des messages), le « % » au gabarit — « 3 % » dans les quatre langues (le « % » au gabarit, précédé d'une
  espace : C-0-30 révisé, `messages.ftl` `error-vat-net-rate-technical-mismatch`), « 2,5 % » en français ; jamais la chaîne de `details`, ni
  `format_vat_rate` (qui écrit « 3% » en italien et en anglais) *(phrase alignée sur le code par 86-9, revue P1 L5 ; révisé par C-0-30 du registre,
  2026-12-21 : forme de 85-9, le nombre seul par `taux_d_un_message` et `taux_court`, le « % » au gabarit)*. Test : le
  message des quatre locales ;
- `409 OPTIMISTIC_LOCK_CONFLICT` existant pour les versions ;
- `404 NOT_FOUND` existant (`DbError::NotFound`, `errors.rs:7215`) pour un `DELETE …/net-rates/{year}` dont l'activité
  existe mais n'a aucun taux pour l'année (aucun code neuf) ;
- aucun refus lié aux décomptes déposés, ni ici ni plus tard : un taux net changé ou supprimé après un dépôt
  **s'écrit** ; 86-5a2 ajoute l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` aux `warnings` du `PUT` et à l'audit
  (décision du décideur TVA sur les périodes déposées, 2026-12-17 ; le refus `409 VAT_NET_RATE_FROZEN` prévu jusque-là
  n'existe pas).

Six codes neufs en tout (`VAT_ACTIVITY_INVALID`, `VAT_ACTIVITY_DUPLICATE`, `VAT_ACTIVITY_NOT_FOUND`,
`VAT_ACTIVITY_IN_USE`, `VAT_NET_RATE_INVALID`, `VAT_NET_RATE_TECHNICAL_MISMATCH`), six variantes d'`AppError`.

**Montage** : les lectures `GET /vat-activities` et `GET /vat-activities/{id}` (et `…/net-rates`, `…/code-proposal`)
dans `authenticated_routes`, à côté des lectures TVA ; le segment statique `shares` que 86-3 y ajoute (`GET
/vat-activities/shares`) l'emporte sur `{id}` dans le même routeur (86-3, AC-11 ; aucun test ici, 86-3 l'exerce).
**Aucun rejeu sur interblocage** : tout écrivain de `vat_activities`, `vat_net_rates` et de `vat_codes.activity_id`
prend la sentinelle de société (l'import d'installation est exclusif) ; le `DELETE` d'une activité garde la traduction
de la 1451 en défense, sans enveloppe `retry_app_on_deadlock` — le compte du point (vi) de `audit_route_registry.rs`
ne bouge pas.

**Valeurs « avant » de l'audit des taux** (reprise 86-1a P4/P5, C-1-20 de 86-1a) : le `PUT …/net-rates/{year}` lit le taux de
l'année par `vat_net_rates::find_for_activity_year` **sous le verrou de société**, dans la transaction, avant
`upsert_in_tx` (qui rend le taux écrit : l'« après ») ; le « avant » de `vat_net_rate.deleted` est le taux que rend
`delete_in_tx` (aucune seconde lecture). L'avertissement de méthode (`avertissements_taux_net`) reçoit la méthode du réglage
de l'année (`vat_settings::find_year_for_company(&mut tx, company_id, year)`, `crates/kesh-db/src/repositories/vat_settings.rs:372-386`,
lecture simple dans la transaction du `PUT` ; année sans réglage → aucun avertissement) ; le `GET …/net-rates` lit toutes
les années en **une** requête (`vat_settings::load_for_company`, `:54-65`, le `Vec<VatYear>` de son retour), non une lecture par taux.

**Ordre des contrôles** (précédence testée) : forme du corps (`400`) → onboarding → verrou → lecture de l'activité
(`404`) → version (`409`) → règles (`400`) → doublon / emploi (`409`).

**AC-5 — Désactivation.** `PUT` avec `active: false` est toujours admis (employée ou non) ; une activité inactive ne
se pose pas sur un code neuf ou sur un code qui ne la portait pas (AC-3) ; ses taux restent lisibles et modifiables
(années passées).

**AC-6 — Proposition de codes.** `GET …/{id}/code-proposal` et la réponse du `POST /vat-activities` rendent la même
proposition (`proposer_codes`, AC-1, alimentée par les codes et les catégories canoniques `CH` de la société, lus dans
la transaction) : `{ codes: [{ code, label, kind, rateCategory, methods, activityId, selected, codeTaken,
equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }], equivalenceCandidates: [id],
existingEquivalences: [{ codeId, method }] }] }`. **Rien n'est créé** (aucune ligne écrite, aucun audit) : test qui
compte `vat_codes` et `vat_code_equivalences` avant et après.

**AC-7 — Confirmation : `POST /api/v1/vat-activities/{id}/codes`.** Corps : `{ codes: [{ code, label, rateCategory,
equivalences: [{ method, equivalentCodeId }], reverseEquivalences: [{ codeId, method }] }] }` (1 à 3 entrées) — ce que
l'utilisateur a confirmé, éventuellement renommé ou réduit ; zéro entrée ou plus de trois → `400 VALIDATION_ERROR` qui
nomme `codes`. L'activité du chemin est lue sous le verrou (`404 VAT_ACTIVITY_NOT_FOUND`) ; **inactive**, la
confirmation est refusée en `400 VALIDATION_ERROR` qui nomme `activityId` (« l'activité est inactive » : AC-5, une
activité inactive ne se pose sur aucun code neuf), avant toute entrée — la proposition, elle, reste lisible et rend `codes: []` (C-1b-4). Chaque refus
qui vient d'une entrée nomme son champ **préfixé de l'entrée** : `codes[i].code`, `codes[i].label`,
`codes[i].rateCategory`, `codes[i].equivalences[k]`, `codes[i].reverseEquivalences[j]` (l'écran, 86-2, affiche le
message du serveur dans le panneau de proposition, C-2-17 de sa fiche et C-0-22) ; `409 VAT_CODE_DUPLICATE` garde son `details.code`. Dans **une**
transaction, sous le verrou :
- chaque code est construit `sale`, chiffre `None`, méthodes {`net_tax_rate`, `flat_rate`}, part 100, actif,
  `activity_id = {id}`, passe `analyser`/`valider_code` et `controler_en_base` (**mêmes fonctions** que `POST
  /vat-codes`, DRY — les factoriser si besoin) ; doublon → `409 VAT_CODE_DUPLICATE` ;
- chaque `reverseEquivalences[j]` ajoute au code `codeId` (de la société, actif, non valide pour `method`, `method` ∈
  {`net_tax_rate`, `flat_rate`}) l'équivalence `method → <code créé>` ; si le code cible porte **déjà** une équivalence
  pour cette méthode → `400 VALIDATION_ERROR` nommant `codes[i].reverseEquivalences[j]` (jamais de remplacement) ;
- le code de vente qui reçoit une équivalence voit sa **`version` incrémentée** et son `updated_at` posé (verrou
  optimiste : un `PUT` qui partirait de la version lue avant la confirmation est refusé en `409 OPTIMISTIC_LOCK_CONFLICT`
  au lieu d'effacer en silence l'équivalence ajoutée) ; l'écriture passe par une fonction de dépôt neuve
  `vat_codes::add_equivalences_in_tx(tx, company_id, code_id, &[(VatMethod, i64)])`
  (`crates/kesh-db/src/repositories/vat_codes.rs`), qui ajoute les équivalences **sans** réécrire les autres champs du
  code ni effacer ses équivalences existantes (contrairement à `replace_equivalences_in_tx`, `:398-423`) et incrémente
  la version **une fois par appel** ; la route regroupe les `reverseEquivalences` par code cible : **un** appel, **une**
  entrée d'audit et **une** ligne de `updatedCodes` par code de vente touché, même s'il reçoit `net_tax_rate` et
  `flat_rate` ;
- audit : `vat_code.created` par code (instantané avec `activity_id`), `vat_code.updated` par code de vente qui reçoit
  une équivalence (avant/après) ; tout ou rien (un refus annule tout : test) ;
- conséquence écrite à `docs/api-external.md` (et transmise au manuel de 86-2) : une équivalence fait de sa cible un code
  **employé** (`EMPLOIS`, `repositories/vat_codes.rs:51-65`, où l'Epic 85 a ajouté les articles et les lignes de document) ; le code d'activité créé (cible de l'équivalence du code de
  vente) et le code de vente (cible de l'équivalence `effective`) le sont donc aussitôt — ni supprimables, ni changeables
  de genre, chiffre, catégorie, méthodes ou activité, tant que l'équivalence existe ;
- réponse `201 { codes, updatedCodes }` (« Formes JSON », AC-4 ; C-1-14).
Motif de cette forme : C-1-5.

**AC-8 — Audit.** `vat_activity.created` (après), `vat_activity.updated` (avant/après), `vat_activity.deleted` (avant,
avec `net_rates` supprimés), `vat_net_rate.set` (avant — le taux lu par `find_for_activity_year` — ou `null`, après — le taux que rend `upsert_in_tx` —, `warnings`), `vat_net_rate.deleted` (avant — le taux que rend `delete_in_tx` ; la clé `warnings` y est ajoutée par 86-5a2) —
`NewAuditLogEntry::for_actor(user_id, api_key_id, …)` (clé d'API attribuée, `audit_acteur_garde.rs`). Entités
`vat_activity` (id de l'activité) et `vat_net_rate` (id du taux). `crates/kesh-api/src/audit_labels.rs` : `ENTITY_TYPES`
(`:24-…`, triées) et `ACTIONS` (`:78-…`, triées) complétées ; libellés `audit-log-entity-vat-activity`,
`audit-log-entity-vat-net-rate`, `audit-log-action-vat-activity-created|updated|deleted`,
`audit-log-action-vat-net-rate-set|deleted` dans les **quatre** `messages.ftl` (près de `fr-CH/messages.ftl:5128-5131`, libellés des codes TVA) ;
gardes `audit_label_registry.rs` et `audit_route_registry.rs` (`LIB_ROUTES`, `:551-…` : six entrées `Traced`,
`SansEcritureAuJournal`) vertes ; l'assertion `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` (`:1500-1501`, **197** à la
tête `4e93e7a1a`, après 84-6a) monte de **6**, soit **203**, avec sa ligne de généalogie « 86-1b (Epic 86) » ; et `le_manuel_dit_le_compte_du_registre`
(`:1512-…`) impose le compte du manuel d'administration (AC-11).

**AC-9 — Multi-société.** Tout identifiant reçu (activité du chemin, `activityId` d'un code, `codeId` et
`equivalentCodeId` de la confirmation) est lu **avec** `company_id` ; test e2e à deux sociétés : chaque route rend `404`
(chemin) ou `400` (corps) pour un identifiant de l'autre société, et rien n'est écrit chez elle. La garantie couvre la
lecture (`GET /vat-activities/{id}`, `…/net-rates`, `…/code-proposal`) et le `PUT` (le refus `404
VAT_ACTIVITY_NOT_FOUND` de l'AC-4, « absente ou d'une autre société ») ; le complément ci-dessous fixe celle du `DELETE`.

**AC-9-bis — Suppression bornée à la société courante (décision du coordinateur, 2026-12-17).** La clé étrangère
`RESTRICT` (`vat_codes.activity_id`, `vat_net_rates.activity_id`) ne porte pas la société : seule la route la garantit.
`DELETE /vat-activities/{id}` **vérifie d'abord**, avant tout autre contrôle (version, emplois), que l'activité
appartient à la société courante ; sinon `404 VAT_ACTIVITY_NOT_FOUND`, sans fuite :
- ce `404` ne dépend **jamais** des références ni des comptes d'une autre société (aucune lecture des emplois ou des
  taux d'un identifiant étranger avant la vérification) ;
- le refus `409 VAT_ACTIVITY_IN_USE` ne compte que les emplois de la **société courante**
  (`vat_activities::references_of_in_tx(tx, company_id, activity_id)` de 86-1a, dont chaque requête filtre
  `company_id = ?`, `vat_activities.rs`, § `references_of_in_tx`) ; la vérification d'appartenance est faite **par
  la route**, sous le verrou de société et **avant** ce décompte, par `vat_activities::find_by_id_for_company(&mut *tx,
  company_id, id)` (86-1a, `pub`, `WHERE id = ? AND company_id = ?`) : `None` → `404 VAT_ACTIVITY_NOT_FOUND`.
  La route compare ensuite la `version` du corps à celle de la ligne lue
  (`409 OPTIMISTIC_LOCK_CONFLICT`), **avant** le décompte, comme l'impose l'ordre des contrôles de l'AC-4 (version, puis
  emploi). `delete_in_tx` refait les deux contrôles en seconde barrière, **après** le décompte : l'appartenance par
  `lock_for_company_in_tx` (`pub(crate)` donc hors d'atteinte de la route, `FOR UPDATE … WHERE id = ? AND company_id = ?`
  → `NotFound`, traduit aussi en `404 VAT_ACTIVITY_NOT_FOUND`), puis la version (`OptimisticLockConflict` → `409
  OPTIMISTIC_LOCK_CONFLICT`) ; tout écrivain prenant la sentinelle de société, ni l'un ni l'autre n'échoue après les
  contrôles de la route : défense en profondeur, comme la traduction de la 1451.
- **Le filtre par société du décompte ne protège que si aucun code ne peut porter l'activité d'une autre société**
  (la clé `vat_codes.activity_id` ne porte pas la société) : c'est la lecture de `activityId` par
  `find_by_id_for_company` dans `controler_en_base` (AC-3 : absente ou d'une autre société → `400 VALIDATION_ERROR`,
  champ `activityId`), au `POST` **et** au `PUT /vat-codes`, et à la confirmation de proposition (AC-7, `codeId`,
  `equivalentCodeId` lus avec la société). Test e2e à deux sociétés : B crée un code (`POST`) puis modifie un code de B
  (`PUT`) avec l'`activityId` d'une activité de A → `400 VALIDATION_ERROR` nommant `activityId`, aucun code écrit ni
  modifié chez B (version inchangée, lue par SQL), aucune entrée d'audit ; puis A supprime cette activité, non employée
  chez A → `204` (aucun emploi croisé n'a été posé).
- **Test e2e à deux sociétés** (A et B, chacune avec ses codes) : (1) B envoie `DELETE` sur l'activité de A (version
  exacte, puis version fausse) → `404 VAT_ACTIVITY_NOT_FOUND` dans les deux cas, l'activité, ses taux et ses codes de A
  intacts (lus par SQL), aucune entrée d'audit chez A ni chez B ; (2) A emploie son activité par un code, B ne
  l'emploie pas : le `404` de (1) ne devient pas `409` ; (3) B supprime sa propre activité employée par un code de B
  → `409 VAT_ACTIVITY_IN_USE`, alors qu'une activité de même numéro de A, employée ou non, n'y change rien ; B supprime
  une activité non employée de B alors que A en emploie une autre → `204` ; (4) B supprime sa propre activité **employée**
  avec une version fausse → `409 OPTIMISTIC_LOCK_CONFLICT` (la version précède l'emploi, AC-4), puis avec la version
  exacte → `409 VAT_ACTIVITY_IN_USE`.
- **Mutations** (chacune tuée par un test nommé au Dev Agent Record) :
  - « la route emploie la société de la ligne lue et non celle de la session » (lire l'activité par `id` seul, puis
    passer son `company_id` au décompte et à `delete_in_tx`) : le test (1) rougit (`204` avec la version exacte sur une
    activité de A non employée, `409 OPTIMISTIC_LOCK_CONFLICT` avec la fausse), le test (2) aussi (`409 VAT_ACTIVITY_IN_USE`). Retirer la seule
    vérification de la route **ne** rougit **pas** : `references_of_in_tx` et `delete_in_tx` filtrent déjà par la
    société de la session (défense en profondeur, `404` maintenu) — à écrire tel quel au Dev Agent Record, sans
    prétendre la tuer ;
  - « la route compte les emplois avant de comparer la version » : le test (4) rougit (`VAT_ACTIVITY_IN_USE` au lieu de
    `OPTIMISTIC_LOCK_CONFLICT`) ;
  - « `controler_en_base` lit l'`activityId` par `id` seul » : le test `POST`/`PUT /vat-codes` ci-dessus rougit (`201`/
    `200` au lieu de `400`, code de B portant l'activité de A).
  « Compter les emplois sans `company_id` » n'est pas observable par l'API tant que la seconde mutation est absente
  (aucun emploi croisé ne s'écrit) : il est tué par le test du dépôt de 86-1a (`references_of_in_tx` à deux sociétés,
  L3 de sa revue P2), non par un test de cette story.

### C. Documentation

**AC-10 — `docs/api-external.md`.** Section neuve « Activités et taux nets — `/api/v1/vat-activities` » (après la note ¹ᶜ
des codes TVA, `:2452-…`) : routes, corps, réponses, ordre des contrôles, proposition et confirmation (« Kesh propose,
vous confirmez »), limite du taux annuel (C-0-7, avec le numéro de l'issue ouverte) ; `activityId` dans la section des
codes et la règle du code d'activité (dont ⚠️ `ActivityRequired`, codes suisses seulement, et la tolérance de l'existant, C-1-11, C-1-16) ; table des ressources (`:231-…`, ligne des codes TVA `:246`) : ligne « Activités
TVA » (lecture ouverte aux clés `read`) ; note ¹ (`:2411-…`) : mutations fermées aux clés ; table des codes d'erreur
(`VAT_CODE_IN_USE`, `:3526`) : les six codes neufs, `VAT_CODE_IN_USE` complété ; un code d'activité ou de vente rattaché par la
confirmation est aussitôt employé (AC-7) ; mention *depuis la release de l'Epic 86*. La liste des routes exposées par le
serveur MCP (`crates/kesh-api/src/mcp/registre.rs`) est relue : aucune route neuve n'y entre (écrit au Dev Agent
Record).
**`docs/MULTI-TENANT-SCOPING-PATTERNS.md`** — table de l'ordre des verrous (`:345-346`, lignes `vat-codes` et
`vat-settings`) : une ligne neuve pour les mutations `vat-activities` — **companies (sentinelle,
`acquire_company_sentinel_lock`) → vat_activities (lecture de l'activité) → vat_net_rates → audit_log** (l'ordre de
86-1a, AC-12 : sentinelle → activité → taux nets ; le `PUT …/net-rates/{year}` y lit aussi `vat_years`, lecture simple, pour
l'avertissement de méthode) ; pour `POST …/{id}/codes` : sentinelle → vat_activities → vat_rates
(catégories, lecture simple) → vat_codes → vat_code_equivalences → audit_log ; et la ligne `vat-codes` reçoit la lecture
simple de l'activité (`controler_en_base`). 86-5a2 y ajoutera la lecture simple (sans verrou) des décomptes déposés de
l'année, pour son avertissement.

**AC-11 — Manuel** (commun avec 86-1a, AC-15). Aucun écran dans cette story : le manuel utilisateur est écrit par 86-2
(dépendance). Le manuel d'administration n'est touché que par le **compte des routes tracées**, que la garde
`le_manuel_dit_le_compte_du_registre` (`audit_route_registry.rs:1483-1517`) relie au registre :
`docs/manual/fr/chapitres/administration/securite.tex:121` dit « 183 des 192 routes à verbe mutant » et
« 183 + 4 + 5 = 192 » à la tête `4e93e7a1a` ; les six routes `Traced` neuves les portent à **189 des 198** et
**189 + 4 + 5 = 198** (valeurs **recomptées** à l'étape 0 depuis `LIB_ROUTES`, d'autres epics repris pouvant les avoir
changées ; `grep -nE '\b(183|192)\b'` sur le chapitre pour les sites). `.tex` seulement : aucun PDF régénéré (fichiers
communs : les PDF se régénèrent à la release).

## Tasks / Subtasks

- [x] **0. Étape 0** — relire au code chaque ligne citée (tête de la branche au moment du développement, après la fusion
  de 86-1a et la reprise des Epics 84 et 85, C-0-1) ; vérifier ce que 86-1a a réellement livré contre la section
  « Dépendances » ; écrire au Change Log les écarts et leur correction ; recompter constructeurs admin, littéraux
  `VatCodeRules`, `LIB_ROUTES`, l'assertion `197` d'`audit_route_registry.rs` et le compte du manuel d'administration
  (AC-8, AC-11).

*(Deux temps ordonnés, C-1b-1 : temps 1 = tâches 1, 2 et la part `vat_codes.rs` de la tâche 4 (AC-1 à AC-3) ; temps 2
= tâches 3 à 9 (AC-4 à AC-11) ; chacun avec son commit et sa revue de code complète.)*
- [x] **1. Tests d'abord** (AC-1, AC-2) : tests purs `kesh-core` rouges sans le code.
- [x] **2. `kesh-core`** : `proposer_codes` (AC-1), règle du code d'activité dans `valider_code` et `activite_admise`
  (AC-2).
- [x] **4 (part du temps 1)** : `vat_codes.rs` (AC-3 : `activityId`, tolérance, `change_le_sens`,
  `ne_fait_que_desactiver`, `snapshot`, `controler_en_base`), message de `VAT_CODE_IN_USE` (`errors.rs`, quatre
  catalogues), `docs/api-external.md` (section des codes et table des erreurs) ; tests e2e de l'AC-3 dans
  `vat_codes_e2e.rs`. Le reste de la tâche 4 (lecture d'`includeInactive` factorisée, `vat_activities.rs`, montage,
  mappeur, compteur admin, `est_association`) est du temps 2.
- [x] **3. `kesh-db`** : `vat_codes::add_equivalences_in_tx` (sans réécriture du code, version incrémentée, AC-7) ;
  `vat_rates::categories_in_tx` neuve (catégories distinctes d'une juridiction, C-1b-2) ; la liste close de `vat_rates_acces_garde.rs` n'est pas touchée.
- [x] **4. Routes** : `vat_codes.rs` (AC-3, valeur lue de C-1-18 gardée pour un corps sans `activityId` seulement (Q-1b-1), lecture d'`includeInactive` factorisée),
  `vat_activities.rs` (AC-4 à AC-7, année du chemin par `annee_du_chemin`), montage `lib.rs`, mappeur `errors.rs`,
  compteur admin ; `est_association` en `pub(crate)`.
- [x] **5. Audit** (AC-8).
- [x] **6. i18n** quatre locales (messages d'erreur `error-vat-activity-*`, `error-vat-net-rate-*`, libellés d'audit,
  `vat-activity-proposed-code-label`, message de `VAT_CODE_IN_USE` complété) ; `sitesTotal` de
  `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** si la garde compte les clés serveur (relire).
- [x] **7. Tests e2e** `crates/kesh-api/tests/vat_activities_e2e.rs` (AC-3 à AC-9) ; inventaire des tests existants de
  `vat_codes_e2e.rs` touchés par `ActivityRequired` (§ *Ce qui doit être préservé*).
- [x] **8. Documentation** (AC-10, AC-11) : `docs/api-external.md`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`, compte
  des routes de `securite.tex`.
- [ ] **9. Issue de limite** (C-0-7) : ouvrir, par le mainteneur ou l'orchestrateur qui a l'accès (`feature_request.yml`,
  libellé `enhancement`, priorité P3) : « TVA TDFN : le taux net est annuel ; un changement de taux décidé par l'AFC en
  cours de période (art. 81 al. 2 OTVA) n'est pas modélisé » ; numéro reporté dans `docs/api-external.md` et transmis
  à 86-2 (manuel) ; commits en `refs #N` seulement. *(Non faite par le développement : aucun accès à GitHub ;
  texte proposé au rapport `done/dev-1b-t2.md`, la limite est écrite à `docs/api-external.md` sans numéro, à
  compléter par l'orchestrateur.)*
- [x] **10. Gates** (§ *Tests prescrits et gates*), Dev Agent Record, Change Log.

## Dev Notes

### État du code lu (2026-12-10, tête `403b05fe3` de `epic/tva-6-tdfn`, partie de `75f6a73c5` ; relu à la validation P1 sur `8c7e02042`, dernier commit de code `5d38cab06`, lignes inchangées sauf celles corrigées en P1)

- `kesh-core/src/accounting/vat_codes.rs` : `VatCodeRules` (`:229-243`), `VatCodeRuleError` et `champ()` (`:245-295`),
  `categorie_exigee` (`:299-310`), `valider_code` (`:326-362`), `CodeDuJeu::rules` (`:385-395`), `JEU_SUISSE` (`:427-…` :
  `TVA`, `TVARED`, `TVAHEB` effective seulement ; `OPTION` 205, toutes méthodes — non touché par AC-2.3).
- `kesh-api/src/routes/vat_codes.rs` : partage des rôles en tête (`:1-21`) ; `analyser` (`:268-394`) ; `controler_en_base`
  (`:445-492`) ; `update_vat_code` et `change_le_sens` (`:711-778`) ; `delete_fk_to_in_use` (`:853`) ; refus de règle =
  `AppError::Validation` → `400 VALIDATION_ERROR` (`errors.rs:3857`).
- `kesh-api/src/routes/vat_settings.rs:321-331` : `annee_du_chemin` (`pub(crate)`).
- `kesh-db/src/repositories/vat_codes.rs` : `EMPLOIS` (`:51-57`, l'équivalent d'un autre code est employé),
  `replace_equivalences_in_tx` (`:389-414`) ; `vat_rates.rs:163-174` : `list_all_by_company` (pool seulement ; ses appelants sont une liste close, `tests/vat_rates_acces_garde.rs:62-73`, assertion 3 : **non employable ici**) ; `vat_rates.rs:519-535` : `canonical_category_in_tx` (patron de la fonction neuve).
- `kesh-api/tests/audit_route_registry.rs` : `LIB_ROUTES` (`:536-…`), assertion `195` (`:1472-1473`),
  `le_manuel_dit_le_compte_du_registre` (`:1483-1517`) ; `docs/manual/fr/chapitres/administration/securite.tex:107`.
- `kesh-api/src/routes/vat_settings.rs:402-412` : `est_association` (privée) ; `bank_accounts.rs:1194-1207, 1433` :
  langue comptable et retrait des marques d'isolation.
- `kesh-api/src/lib.rs` : `admin_routes` borné (`:326-674`, marqueurs `KESH-ADMIN-ROUTES-BEGIN/END`), lectures TVA (`:1457-1473`).
- Les lignes de 86-1a (dépôts, règles, entités) se lisent au code livré par 86-1a, à l'étape 0.
- *Relevé de la reprise de l'Epic 85 (2026-12-17, tête `4e93e7a1a` ; le relevé ci-dessus, du 2026-12-10, est gardé tel
  quel)* : `kesh-core/.../vat_codes.rs` — `VatCodeRules` `:233-249` (porte `reverse_charge`), `VatCodeRuleError` et
  `champ()` `:251-309` (variante `ReverseChargeNotAllowed`), `categorie_exigee` `:312-324`, `valider_code` `:345-415`,
  `CodeDuJeu::rules` `:441-450`, `JEU_SUISSE` `:510-…` (31 codes, dont `PSETRUE` et `SANSIP`) ;
  `kesh-api/src/routes/vat_codes.rs` — `ListVatCodesQuery::include_inactive` `:83-97`, `VatCodeResponse` `:122-…`,
  `VatCodeBody` `:199-224`, `analyser` `:281-417`, `regle_du_code` `:419-436`, `attribut_effectif` `:443-458`,
  `ne_fait_que_desactiver` `:469-492`, `controler_en_base` `:512-559`, `snapshot` `:562-581`, `get_vat_code_proposal`
  `:665` (Epic 85, `GET /vat-codes/proposal`), `create_vat_code` `:849-883`, `update_vat_code` `:898-964`
  (`change_le_sens` `:935-938`), `delete_fk_to_in_use` `:1042` ; `errors.rs` — `AppError::Validation` `:4256`,
  `VatCodeInUse` `:5576`, `DbError::NotFound` `:7215`, `taux_d_un_message` `:3985-3995` ; `crate::helpers::langue_taux`
  (`helpers.rs:141`) ; `kesh-db` — `EMPLOIS` `:51-65`, `replace_equivalences_in_tx` `:398-423`,
  `vat_settings::find_year_for_company` `:372-386`, `load_for_company` `:54-65` ; garde
  `crates/kesh-api/tests/vat_rates_acces_garde.rs` (`APPELANTS_LIST_ALL` `:72-81`, assertion 4 `:557`) ; `lib.rs`
  `admin_routes` `:326-680`, lectures TVA `:1484-1505` ; `admin_pat_denied_e2e.rs` 71 ; `audit_route_registry.rs`
  `LIB_ROUTES` `:551`, assertion 197 `:1500-1501`, `le_manuel_dit_le_compte_du_registre` `:1512` ; `securite.tex:121`
  (183 / 192) ; `fr-CH/messages.ftl:5128-5131` ; `docs/api-external.md` `:246`, `:2411`, `:2452`, `:3526`. Inchangés :
  `annee_du_chemin` (`routes/vat_settings.rs:321-331`), `est_association` (`:402-412`, privée), `canonical_category_in_tx`
  (`vat_rates.rs:519-535`), `bank_accounts.rs:1194-1207, 1433`, `MULTI-TENANT-SCOPING-PATTERNS.md:345-346`.

### Ce qui doit être préservé

- Toutes les règles et refus existants de `valider_code` et des routes `vat-codes`, leur ordre (Story 81-1c, AC-10),
  l'exception de désactivation **et** la tolérance de l'existant ajoutée ici (C-1-11) ; les tests existants de `vat_codes_e2e.rs` restent verts **sauf** ceux qui créent une
  vente `(sale, None)` valide en `net_tax_rate`/`flat_rate` sans activité : les inventorier
  (`grep -rnE 'net_tax_rate|flat_rate' crates/kesh-api/tests/vat_codes_e2e.rs crates/kesh-db/tests/vat_codes_*.rs`) et
  les corriger en code d'activité ou en refus attendu, chacun écrit au Dev Agent Record. L'inventaire s'étend à **tous**
  les tests qui envoient un corps de code (`grep -rln '/api/v1/vat-codes' crates/kesh-api/tests frontend/tests/e2e`) :
  à la tête `4e93e7a1a`, **aucun** n'envoie une vente sans chiffre valide en TDFN (les deux corps TDFN de
  `vat_codes_e2e.rs`, `:632` et `:1300`, portent les chiffres 220 et 200 : non touchés) ; les autres tests (dont ceux de l'Epic 85 : `invoice_vat_codes_e2e`, `supplier_invoice_vat_codes_e2e`,
  `invoice_reverse_charge_e2e`) posent leurs codes TDFN en SQL, hors de `valider_code`, et les specs Playwright n'en
  créent aucun — à relancer à l'étape 0.
- Les valeurs d'attente de 86-1a (C-1-18 de 86-1a : `None` dans `analyser`, valeur du code lu dans `attribut_effectif`)
  sont **remplacées** par celles du corps, et la valeur lue n'est plus gardée que pour un corps sans `activityId`
  (AC-3, Q-1b-1). Le sens de `reverseCharge` (85-6b1, C-6b1-3) n'est pas touché.

### Sites non résolus (inventaire clos — l'activité d'un code), part de 86-1b

AC-2 et AC-3 ferment la classe « un champ de code TVA oublié par un site qui compare ou recopie les champs », avec la
part de 86-1a. Inventaire par `grep -rn 'deductible_pct' crates/kesh-api/src/routes/vat_codes.rs
crates/kesh-db/src/repositories/vat_codes.rs crates/kesh-api/src/exports/csv_tables.rs`. **Résolus ici** :
`VatCodeResponse::build`, `analyser`, `regle_du_code` et `attribut_effectif` (Epic 85, AC-3), `ne_fait_que_desactiver`, `change_le_sens`, `snapshot`, et la fonction neuve
d'ajout d'équivalence (AC-7, qui ne réécrit aucun champ). **Résolus par 86-1a** : `create_in_tx`, `update_in_tx`,
`VAT_CODE_COLS`, `serialize_vat_codes_csv`, constructions de `VatCodeFields`. **Angles morts assumés** :
`install_swiss_set_in_tx` (pose `NULL` : le jeu n'a aucun code d'activité) ; les lectures du formulaire (`vat_form.rs`,
`vat_lines.rs`) qui sélectionnent leurs propres colonnes — l'activité y entre en 86-3 et 86-5a1.

### Chemins d'écriture des deux tables

Inventaire clos à la fiche 86-1a (§ *Chemins d'écriture des deux tables*) : les routes de cette story appellent ces
fonctions de dépôt et n'en ajoutent aucune pour `vat_activities` ni `vat_net_rates`.

### Tests prescrits et gates

**Purs** (`kesh-core`) : un test par règle et par refus d'AC-2 ; `proposer_codes` d'une activité inactive → `codes` vide ; `proposer_codes` : zéro, un, deux candidats ; candidat
déjà équivalent pour `net_tax_rate` ; code court pris ; catégories absentes ; aucun nom de code lu (un jeu où le code de
vente s'appelle `XYZ` donne la même proposition) ; libellé d'activité de 128 caractères → libellé proposé de 128 ;
société non association → aucune équivalence `flat_rate`. Libellé proposé sans `U+2068` ni `U+2069` (e2e, quatre
langues comptables).

**Dépôt** (`kesh-db`, C-1b-2) : `vat_rates::categories_in_tx` rend les catégories distinctes des taux de la société pour la
juridiction demandée, taux échus et inactifs compris ; une autre juridiction et une autre société sont exclues. Le
`GET …/code-proposal` d'une activité inactive rend `200 { codes: [] }` (e2e, C-1b-4).

**Tolérance (e2e, AC-3)** — le code existant se pose par le dépôt ou en SQL (le `POST` le refuse désormais), patron de
`vat_codes_e2e.rs:1051-1059` : code `CH` `(sale, None)` de méthodes {`net_tax_rate`} seulement, sans activité ni
emploi : libellé modifié → `200` ; méthode `flat_rate` ajoutée → `400` `activityId` ; `activityId` posé (activité active
de la société) → `200` ; le même code **employé** : libellé modifié → `200`, `activityId` posé → `409 VAT_CODE_IN_USE`
(`change_le_sens`) ; un code de méthodes {`effective`, `net_tax_rate`} qui reçoit `activityId` → `400` `methods`
(`ActivityMethods`) ; le code `DE` de `vat_codes_e2e.rs:1051-1080` (méthodes des trois) : son `PUT` de libellé reste
`200` ; un second code `DE` `(sale, None)` posé en SQL avec `{effective}` seulement : un `PUT` qui lui ajoute
`net_tax_rate` n'est jamais refusé `activityId` (C-1-16) ; un code d'activité non employé : `PUT` qui change
`activityId` → `200` et l'activité changée en base (la valeur lue de C-1-18 ne s'impose plus) ; le même code, `PUT` de
libellé **sans** `activityId` → `200`, activité gardée (Q-1b-1) ; `PUT` avec `activityId: null` → `400` `activityId`
(`ActivityRequired`, l'activité n'est pas retirée en silence) ; `POST` sans `activityId` → code sans activité.

**E2E serveur** (`kesh-api/tests/vat_activities_e2e.rs`) : chaque route, chaque refus, RBAC (Comptable et Consultation
`403` sur les mutations, clés d'API `403 API_KEY_ADMIN_FORBIDDEN` sur les mutations et `200` en lecture), précédence,
proposition sans écriture, confirmation tout-ou-rien, confirmation d'une activité inactive (`400` `activityId`, rien
d'écrit), refus d'une entrée nommé `codes[i].…` (libellé de 129 caractères en entrée 1 → `codes[1].label`), `codes`
vide ou de quatre entrées, code de vente qui reçoit `net_tax_rate` et `flat_rate` (association) : version + 1, une
entrée d'audit, une ligne de `updatedCodes`, ses équivalences antérieures conservées ; année du chemin `abc` et `999`
→ `400 VALIDATION_ERROR` nommant `year` ; `DELETE` d'un taux absent → `404 NOT_FOUND` ; `activityId` sur `vat-codes`
(création, modification, lecture, code employé, désactivation seule), audit (actions, acteur clé d'API),
multi-société. (Sauvegarde : 86-1a.)

**Mutations prescrites** (chacune tuée par un test nommé au Dev Agent Record) : retirer `ActivityRequired` ; retirer la
tolérance de l'existant (C-1-11) ou la rendre inconditionnelle (un `PUT` qui ajoute `net_tax_rate` doit être refusé) ;
appliquer `ActivityRequired` à un code d'une autre juridiction que `CH` ; reconnaître `ActivityRequired` par son seul
champ `activityId` (un `PUT` d'un code toléré qui pose `activityId` et un chiffre rendrait `ActivityNotTaxableSale`, champ `activityId` : il serait alors toléré, d'où un test qui le refuse) ; retirer `activity_id` de `change_le_sens` ; retirer
`activity_id` de `ne_fait_que_desactiver` ; proposer l'équivalence `flat_rate` à une société qui n'est pas une
association ; ne pas tronquer le libellé proposé à 128 caractères ; ne pas incrémenter la `version` du code de vente qui
reçoit une équivalence ; ne pas retirer les marques d'isolation du libellé proposé ; proposer l'équivalence avec deux
candidats ; remplacer une équivalence inverse existante ; garder la valeur lue `a.fields.activity_id =
lu.activity_id` dans `attribut_effectif` quand le corps porte `activityId` (nombre ou `null`) (C-1-18) ; ne plus la garder
pour un corps sans `activityId` (Q-1b-1) ; écrire le taux du message de `VAT_NET_RATE_TECHNICAL_MISMATCH` sans
`format_vat_rate` (C-0-27) ; ajouter l'équivalence inverse par `replace_equivalences_in_tx`
(les équivalences existantes du code de vente seraient effacées) ; admettre la confirmation d'une activité inactive ; proposer des codes pour une activité inactive ; lire les catégories par `list_all_by_company` (la garde `vat_rates_acces_garde.rs` rougit).

**Gates** (§ *Test Locally First* ; la story touche `crates/kesh-db/` (AC-7) : **nextest complète, sans ciblage**, base
remise à zéro avant) au dernier commit de code : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
-- -D warnings`, `scripts/test-fast.sh --ci` ; frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run
test:unit` (catalogues touchés), `npm run build` ; E2E Playwright : **sans objet** (aucun écran ; la spec
`smoke.spec.ts` suffit au harnais). `gate-ci` et E2E complet : fin d'epic. Captures d'écran : **sans objet** (aucun
contrôle visible).

### Notes de version (à assembler à la release)

- **Ajouté** : les activités TVA de la société et leurs taux nets par année (TDFN, taux forfaitaire), côté API
  (`/api/v1/vat-activities…`) ; les codes TVA d'activité (`activityId`), dont Kesh propose les noms et les équivalences
  à la création d'une activité, que l'Administrateur confirme.
- ⚠️ **Changé (contrat de l'API)** : `POST`/`PUT /vat-codes` refusent une vente imposable (genre `sale`, sans chiffre)
  valide en TDFN ou au taux forfaitaire sans activité (`400 VALIDATION_ERROR`, champ `activityId`) — un code déjà dans ce
  cas reste modifiable tant qu'on n'élargit pas ses méthodes (la règle ne vise que les codes suisses) ; `VAT_CODE_IN_USE` couvre aussi le changement d'activité
  d'un code employé. `activityId` absent d'un `PUT` garde l'activité enregistrée (comme `reverseCharge`), `null` la
  retire.
- **Limite** : le taux net est annuel (changement en cours de période non modélisé, issue #N).
- La migration et l'export CSV : notes de 86-1a.

## Dérogation à la règle de splitting

Huit modules métier (§ *Contexte*, *Taille*) pour un seuil de cinq. **Motif** : C-0-15 (borne de dix stories, solde
compris, fixée au kickoff) et C-0-18 (fin de la cascade : un signal de découpage se déclare, aucune story ne sort plus) —
non un argument sur les modules. **Contreparties** :
1. **Développement en deux temps ordonnés**, chacun avec son commit et sa **revue de code complète** : **temps 1**
   (AC-1 à AC-3 : `proposer_codes`, règle du code d'activité dans `valider_code`, `activite_admise`, `activityId` et
   tolérance sur les routes `vat-codes`, valeur lue de C-1-18 conditionnée à l'absence d'`activityId` (Q-1b-1) ; les tests montent les activités par
   les dépôts de 86-1a), puis **temps 2** (AC-4 à AC-11 : routes des activités et des taux, proposition et confirmation,
   dépôt d'ajout d'équivalence, audit, i18n, documentation, compte du manuel d'administration). Le temps 2 ne commence
   qu'après la revue close du temps 1.
2. Un défaut **recyclé** vu par une passe de validation ou de revue (né d'une remédiation, ou revenu sous une autre
   forme) se **déclare au Project Lead** (C-0-18) ; la séparation des deux temps devient stricte, sans sortie de story.

## Dépendances (ce que la fiche attend, à recontrôler à la validation)

| De | Attendu exactement |
|---|---|
| **86-1a** | Migration et tables ; `VatCode.activity_id`, `VatCodeFields.activity_id` et les valeurs d'attente des routes (C-1-18 : `None` dans `analyser`, valeur lue dans `attribut_effectif`) ; module `vat_activities.rs` de `kesh-core` avec `valider_activite`, `valider_taux_net` (`champ()`, `raison()`, `attendu` en centièmes), `avertissements_taux_net` ; dépôts `vat_activities` (dont `find_by_id_for_company`, `number_exists_in_tx`, `references_of_in_tx`, `delete_in_tx` qui rend les taux supprimés) et `vat_net_rates` (dont `find_for_activity_year`, lu sous le verrou pour le « avant » de `vat_net_rate.set` ; `upsert_in_tx` et `delete_in_tx`, qui rendent le taux écrit ou supprimé ; `list_for_activity`) ; `technical_rate`. |
| Epic 81 (sur la branche) | `valider_code`, `VatCodeRules`, routes `vat-codes`, `EMPLOIS`, `vat_years`, `canonical_category_in_tx` (patron de `categories_in_tx`), `annee_du_chemin`, `est_association` aux lignes citées. |
| Epic 84 (reprise, C-0-1) | Aucune dépendance fonctionnelle ; constructeurs admin, `LIB_ROUTES` recomptés. |
| Epic 85 (reprise, C-0-1, fusionné `4e93e7a1a`) | Aucune route de l'Epic 85 ne crée de code TVA ; il ajoute au jeu `PSETRUE` (vente 221) et `SANSIP` (achat sans chiffre), hors de la règle d'activité (AC-2, E86-16) ; `reverse_charge` sur les codes, `regle_du_code` et `attribut_effectif` (où se branchent la tolérance et la valeur lue, AC-3, Q-1b-1) ; `format_vat_rate` et `langue_taux` pour les taux des messages (AC-4, C-0-27) ; `GET /vat-codes/proposal` (lecture, sans rapport avec la proposition des codes d'activité). |
| 86-2 | Écran sur les routes de l'AC-4, **les formes JSON de l'AC-4** et les formes de l'AC-6/AC-7 (proposition rendue au `POST`, confirmation par `POST …/codes`) ; `activityId` au sélecteur et à l'écran des codes ; **le manuel** (activités, taux, limite du taux annuel avec le numéro de l'issue, codes proposés) ; captures ; E2E. |
| 86-3 | Ses lectures et `avertissements_taux_net` viennent de 86-1a ; de cette story, seulement les routes pour poser activités et taux dans ses tests, et le fichier `routes/vat_activities.rs` où entre sa route `…/shares`. |
| 86-4a, 86-5b, ex-86-6 (epic de suite) | Routes de l'AC-4 pour leurs tests et E2E ; ex-86-6 : équivalence `flat_rate` proposée aux associations seulement (AC-1, C-1-13). |
| 86-5a2 | Ajoute l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` aux routes de taux de cette story — dans les `warnings` du `PUT …/net-rates/{year}` (après `VAT_NET_RATE_METHOD_MISMATCH`) et de l'audit `vat_net_rate.set`, et sous une clé `warnings` de l'audit `vat_net_rate.deleted` (le `DELETE` reste `204`) —, et sa lecture simple à la ligne de l'ordre des verrous (AC-10) ; aucun mappage d'erreur, aucun refus. Cette story garde donc `warnings` ouvert à d'autres codes (le client ne suppose pas un seul code) et écrit `vat_net_rate.deleted` de façon que la clé s'y ajoute sans reprise. 86-5a1 : aucune attente directe (lit les dépôts de 86-1a). |
| 86-4b, epic « Comptabiliser et payer » (ex-86-7), ex-86-8 (transitions, Epic 87) | Aucune attente directe. |

## Choix autonomes et questions produit

Numéros d'origine conservés (fiche 86-1) ; les choix et questions propres à 86-1a sont dans sa fiche.

- **C-1-2** — **`VAT_CODE_ACTIVITY_RULES` non créé** : le refus existant des règles de code (`400 VALIDATION_ERROR` qui
  nomme le champ, `routes/vat_codes.rs:435`) le couvre déjà, comme le fichier d'epic le prévoit (« nom définitif à
  la fiche 86-1 si le refus existant le couvre »). Alternative : un code neuf, qui scinderait les refus de règle en deux
  formes. Réversible : oui.
- **C-1-3** (commun avec 86-1a) — **Code technique inconnu refusé à la création de l'activité** (`VAT_ACTIVITY_INVALID`,
  `unknown_technical_id`) : la règle pure est en 86-1a (AC-8), le refus HTTP ici. Le contrôle du XML le refuse
  (`checks.rs:479-486`), c'est une certitude. Alternative : l'admettre et laisser le XML échouer. Réversible : oui.
- **C-1-4** — **Catégories proposées** : `normal`, `reduced`, `special` (suffixes `""`, `RED`, `HEB`, C-0-9), seulement
  si la société a des taux `CH` de cette catégorie ; `normal` présélectionné, les deux autres proposés non cochés ; une
  catégorie propre à la société n'est pas proposée (code à créer à la main). Les noms de catégorie sont ceux du modèle
  (`rate_category`), non des noms de code. Réversible : oui.
- **C-1-5** — **Forme de la proposition** : lecture (`GET …/code-proposal`, et la même proposition dans la réponse du
  `POST`) puis confirmation explicite (`POST …/codes`) qui crée codes et équivalences **dans une transaction**, avec les
  identifiants confirmés. Motifs : rien n'est créé d'office ; l'équivalence inverse touche un code existant, ce que
  `POST /vat-codes` ne sait pas faire sans un `PUT` complet du code de vente (corps entier + version), en deux requêtes
  non atomiques ; les identifiants explicites évitent une proposition périmée silencieuse. Un candidat ambigu ou une
  équivalence déjà prise ne sont jamais tranchés par Kesh. Alternatives : réponse seule + routes `vat-codes`
  existantes (non atomique) ; création d'office (interdite). Réversible : oui.
- **C-1-6** (commun avec 86-1a) — **`vat_net_rates.activity_id` en `RESTRICT`** : la route `DELETE` d'une activité non
  employée supprime ses taux par `vat_activities::delete_in_tx` (86-1a), inscrits dans `vat_activity.deleted` (AC-8) ;
  aucune suppression muette par `CASCADE`. Réversible : non sans migration (choix de schéma), sans effet sur le
  comportement visible.
- **C-1-7** — **Une vente imposable valide en TDFN ou au taux forfaitaire exige une activité** (AC-2.3) : un tel code
  ne peut se placer dans le formulaire par activité ; c'est une certitude, donc un refus (principe 4). ⚠️ Changement de
  contrat de `POST`/`PUT /vat-codes`, écrit aux notes de version. Les codes existants qui le violeraient restent
  désactivables (exception de désactivation, AC-10 de 81-1c) **et modifiables sans élargir leurs méthodes** (C-1-11). La
  règle n'est **pas** dans la liste des refus de certitude du fichier d'epic (principe 4) : c'est un choix de la fiche,
  motivé par l'impossibilité de placer au formulaire par activité (86-5a1) une vente sans activité ; si le mainteneur
  préfère un signalement, la règle devient un avertissement au `POST`/`PUT` (réversible : oui, avant publication).
- **C-1-8** — **RBAC** : le prompt de la story supposait « Comptable ou Administrateur » ; le code dit
  **Administrateur seul** pour les mutations des codes et des réglages (`lib.rs:364-391`). Les routes neuves suivent le
  code : mutations Administrateur, fermées aux clés ; lectures à tout rôle, clés `read` comprises.
- **C-1-9** — **Deux codes de refus ajoutés aux noms partagés** : `409 VAT_ACTIVITY_DUPLICATE` (symétrique de
  `VAT_CODE_DUPLICATE`) et `404 VAT_ACTIVITY_NOT_FOUND` (symétrique de `VAT_RETURN_NOT_FOUND`) — limités aux routes
  neuves. Réversible : oui, avant publication.
- **C-1-10** (commun avec 86-1a) — **Avertissement `VAT_NET_RATE_METHOD_MISMATCH` posé ici** (règle pure de 86-1a,
  AC-10), au `PUT` et à la lecture des taux, et inscrit à `vat_net_rate.set` ; jamais bloquant ; aucun avertissement
  sans réglage de l'année.
- **C-1-11** — **Tolérance de l'existant pour `ActivityRequired`** (AC-3) : le refus porte sur ce qu'on **crée** ou
  **élargit**, non sur l'état déjà posé. Motif : avant l'Epic 86, rendre un code de vente valide en TDFN était le seul moyen
  de servir une société en TDFN (81-1), et un tel code, une fois employé, ne change plus de méthodes (`VAT_CODE_IN_USE`) :
  refuser tout `PUT` le figerait, libellé compris. Alternative : refuser tout `PUT` d'un code non conforme (piège
  décrit) ; ne rien refuser (C-1-7 abandonnée). Réversible : oui. Sans effet sur les données. Pour un code d'une
  autre juridiction, la règle ne s'applique pas du tout (C-1-16).
- **C-1-12** — **Libellé proposé localisé et borné** : le préfixe vient du catalogue i18n de la société (quatre
  locales), le libellé est tronqué à 128 caractères (AC-1). Alternative : littéral français « Ventes — » dans la règle
  pure (écartée : textes visibles en une seule langue, et libellé pouvant dépasser la limite de `analyser`). Réversible :
  oui.
- **C-1-13** — **Équivalence `flat_rate` proposée aux associations seulement** (conception § 1.4 ; ex-86-6 AC-16, epic de
  suite) : le code
  proposé reste valide pour les deux méthodes (donnée modifiable), mais Kesh ne propose pas de rattacher à `flat_rate` le
  code de vente d'une société qui ne peut pas décompter à ce taux. Alternative : la proposer à toutes (écartée :
  proposition inutilisable). Réversible : oui.
- **C-1-14** — **Réponse de la confirmation** `POST …/codes` : `201 { codes, updatedCodes }`, dans la forme de
  `VatCodeResponse`. Motif : le code de vente qui reçoit une équivalence change de `version` (AC-7) ; le rendre évite
  à l'écran un `409` au `PUT` suivant ou une relecture. Alternative : `201` sans corps (86-2 le tolère, mais doit relire
  la liste). Réversible : oui, avant publication.
- **C-1-16** — **`ActivityRequired` limité aux codes `CH`** (AC-2.3, AC-3) : la TDFN et le taux forfaitaire se
  décomptent au formulaire suisse, que filtre la juridiction `CH` (`tva-internationale.md` § 7) ; un code étranger
  valide pour ces méthodes n'a pas d'activité à porter, et ne peut en porter (`ActivityNotSwiss`). Sans cette limite,
  les deux règles se contrediraient pour lui. Aujourd'hui, seuls les `PUT` sont concernés (l'API ne crée que des codes
  `CH`). Alternative : refuser aussi ces codes (contradiction décrite). Réversible : oui.
- **C-1-17** (découpage, commun avec 86-1a) — **La proposition de codes (ancien AC-11, ici AC-1) et la règle du code
  d'activité (ancien AC-12, ici AC-2) sont dans cette story** : coupe de la fiche 86-1 (temps 2) et arbitrage C-0-16 ;
  motif détaillé à la fiche 86-1a (la règle sans la tolérance de la route figerait les codes TDFN existants entre les
  deux stories). Réversible : oui.
- **C-1b-1** (validation P1) — **Dérogation à la règle de splitting** : la fiche déclarait « cinq modules, seuil tenu »
  en comptant les crates ; au décompte par module métier (CLAUDE.md ; décision de l'orchestrateur pour 86-4a, C-1-19 pour
  86-1a), elle en touche huit. Motif et contreparties : section *Dérogation à la règle de splitting* (C-0-15, C-0-18).
  Alternative : un second découpage, écarté par la borne de dix stories et la fin de la cascade (C-0-18). Réversible :
  oui (l'orchestrateur peut en décider autrement).
- **C-1b-2** (validation P1, **corrigé en P2**) — **Lecture des catégories `CH` de la proposition** : fonction de dépôt neuve
  `vat_rates::categories_in_tx(tx, company_id, jurisdiction) -> Vec<String>` (`SELECT DISTINCT category … WHERE company_id = ?
  AND jurisdiction = ?`, taux échus compris, graphie de la base, canonique ; patron de `canonical_category_in_tx`,
  `vat_rates.rs:519-535`, et porte `jurisdiction = ?` comme l'exige l'assertion 4 de `tests/vat_rates_acces_garde.rs`). La P1
  prescrivait de rendre `list_all_by_company` générique et de l'appeler : or l'assertion 3 de cette garde n'admet que deux
  appelants (`routes/vat.rs`, `exports/global.rs`), si bien que la route neuve l'aurait fait rougir — et le motif de la
  garde (pas de relecture de toute la table refiltrée en Rust) vaut ici. Alternative : ajouter `routes/vat_activities.rs` à
  la liste close (écartée : élargit une garde pour un besoin que le dépôt sert en une requête). Réversible : oui. Sans effet
  visible. Un test du dépôt : catégories d'une société, d'une autre juridiction exclue, d'une autre société exclue.
- **C-1b-3** (validation P1) — **Année du chemin des taux nets par `annee_du_chemin`** (`400 VALIDATION_ERROR` qui nomme
  `year`), non par une raison neuve `year_invalid` de `VAT_NET_RATE_INVALID` : la même erreur de chemin a déjà sa forme
  dans les routes des réglages et des périodes de TVA (DRY, une seule forme pour l'utilisateur de l'API). 86-2 (l. 282)
  est à reprendre. Alternative : la raison neuve (deux formes pour le même défaut). Réversible : oui, avant publication.
- **C-1b-4** (validation P2) — **Une activité inactive n'a pas de proposition de codes** (`codes: []`, `GET …/code-proposal` et
  `POST /vat-activities` avec `active: false`) : la confirmation étant refusée pour elle (AC-7), proposer ce qui ne peut
  être confirmé ferait afficher à l'écran (86-2) une proposition vouée au refus. Alternative : la rendre et laisser le refus
  à la confirmation. Réversible : oui, avant publication.
- **Q-1b-1** (reprise de l'Epic 85, 2026-12-17) — **`activityId` absent d'un `PUT /vat-codes/{id}`** : *réponse
  retenue* — la valeur enregistrée est gardée ; `null` retire l'activité ; un nombre la pose ; au `POST`, absent vaut
  `null`. C'est la règle que l'Epic 85 a fixée pour l'attribut voisin `reverseCharge` (C-6b1-3 de 85-6b1 : « un client
  qui ignore le champ ne l'efface pas en silence »), dans la même fonction (`attribut_effectif`) ; le registre de
  l'Epic 86 ne tranche pas autrement, et le fichier d'epic dit `activityId` « facultatif » sur `vat-codes`. Motif : entre
  86-1b et 86-2, l'écran des codes envoie un `PUT` plein sans `activityId` ; « absent = effacé » rendrait tout code
  d'activité impossible à renommer depuis l'écran (`ActivityRequired`, ou `VAT_CODE_IN_USE` s'il est employé), et ferait
  d'un client API ancien un effaceur. Remplace la phrase « le `PUT` remplace tout, si bien qu'un corps sans `activityId`
  l'efface » de la validation P1. Alternative : absent = effacé (écartée, ci-dessus). Réversible : oui, avant
  publication.
- **Q-1-3** — Le **numéro d'une activité employée** peut-il changer (erreur de saisie) ? *Réponse retenue* — non
  (`409 VAT_ACTIVITY_IN_USE`) : il est l'`activityID` des lignes déjà codées ; on crée une autre activité et on recode.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), 2026-12-17 — **temps 1** (AC-1 à AC-3).

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/epic-86/e861b/` : `rouge-core.log` (tests rouges), `clippy.log`,
`cible-t1b.log`, `mut1.log` à `mut4.log`, `final.log` (nextest complète), `final/front-*.log`, `fmt-check.log`.

### Completion Notes List

**Périmètre : temps 1 seulement** (Dérogation, point 1 ; précédent 86-1a). Livré : AC-1 (`proposer_codes`,
`ActiviteExistante`, `CodeExistant`, `ContexteProposition`, `CodePropose`, `PropositionDeCodes`,
`CATEGORIES_PROPOSEES`, `PREFIXE_CODE_PROPOSE`), AC-2 (`VatCodeRules.activity`, quatre variantes
`ActivityNotTaxableSale`, `ActivityMethods`, `ActivityRequired`, `ActivityNotSwiss`, `activite_admise`), AC-3 (routes
`vat-codes`). Non livré (temps 2) : AC-4 à AC-11, tâches 3, 5 à 9, et le reste de la tâche 4.

**Étape 0 — lignes relues à la tête `91b3821e5` (après fusion de 86-1a, `b285dc1a0`)** :
- `kesh-core/.../vat_codes.rs` : `VatCodeRules` `:233-249`, `valider_code` `:345-415`, `CodeDuJeu::rules` `:441-450`,
  garde `jeu_suisse_trente_et_un_codes_valides_et_uniques` `:1288` — conformes à la fiche.
- `kesh-api/.../vat_codes.rs` : `regle_du_code` `:423` (fiche `:419`), `attribut_effectif` `:447` (fiche `:443`, porte
  bien la ligne d'attente `a.fields.activity_id = lu.activity_id;` de 86-1a), `controler_en_base` `:520`,
  `create_vat_code` / `update_vat_code` (`_regle_sans_attribut_lu`, règle d'`attribut_effectif` levée après
  `controler_en_base`) — décalages de quatre à huit lignes, mécanisme conforme.
- Littéraux `VatCodeRules {` (`grep -rn 'VatCodeRules {' crates`) : **neuf**, aux sites de la fiche (`routes/vat_codes.rs`
  1, `kesh-core` 3, `textes_coherents.rs` 5) — chacun reçoit `activity`.
- Comptes du temps 2, relevés sans changement : constructeurs `admin_routes` **71** (`lib.rs:329`,
  `admin_pat_denied_e2e.rs:46`) ; assertion `LIB_ROUTES.len() + TEST_ENDPOINT_ROUTES.len()` **197**
  (`audit_route_registry.rs:1501`) ; `securite.tex:121` « 183 des 192 », « 183 + 4 + 5 = 192 ».
- 86-1a livré (Dépendances) : `vat_activities::find_by_id_for_company` `pub` (`repositories/vat_activities.rs:66`),
  `VatCode.activity_id` / `VatCodeFields.activity_id`, module `kesh_core::accounting::vat_activities` — conformes.
- Note de l'orchestrateur (« dialogue de trois lignes ») : déjà appliquée à la P4 (AC-7 dit « panneau de
  proposition ») ; rien à faire.
- `REPRISE.md:43` (statut seul), `reprises-croisees.md` (l. 39, 60, 73, 80, 102, 115, 153, 174-192 : tous déjà
  repris par les passes P1-P9 de la fiche), `issues-a-ouvrir.md:5` (issue de limite du taux annuel : tâche 9, temps 2),
  rapport `86-1-reprise-p1.md` (M1-M4 de 86-1b remédiés en P4) : aucun point neuf pour le temps 1.
- Inventaire des tests qui envoient un corps de code (`grep -rln '/api/v1/vat-codes' crates/kesh-api/tests
  frontend/tests/e2e`) : aucun n'envoie une vente sans chiffre valide en TDFN sans activité ; touchés :
  `vat_codes_e2e.rs::un_put_garde_le_code_d_activite_enregistre` (test C-1-18 de 86-1a, C-1a-d10 : un code `effective`
  portant une activité posée en SQL rend désormais `ActivityMethods` — réécrit en test de Q-1b-1 et des règles au
  `POST`) et `le_chiffre_et_le_taux_a_la_date` (liste des clés de la réponse : `activityId` ajouté). Specs Playwright :
  aucune ne crée de vente TDFN (`journal-entry-vat-codes.spec.ts:170` crée un code `effective`).

**Tests d'abord** : tests purs `kesh-core` écrits avant le code, constatés rouges (`rouge-core.log` : 24 erreurs de
compilation, `kesh-core` lib test — types et variantes absents). Les tests e2e et unitaires de la route ont été écrits
avec le code (écart, ci-dessous) ; leur pouvoir de détection est établi par les mutations.

**Tests ajoutés** (périmètre : de `91b3821e5` à `5717b39d0`, recomptés par `grep -c '#\[test\]'` / `sqlx::test`
aux deux bornes : 32 → 40, 19 → 32, 9 → 11, 19 → 22) : `kesh-core` `vat_codes.rs` 8 tests (AC-2),
`vat_activities_tests.rs` 13 tests (module `proposition`, AC-1) ; route `vat_codes.rs` (unitaires) 2 tests neufs
(`put_activite_absente_gardee_nulle_retiree_nombre_posee`, `tolerance_de_l_existant`) et une assertion dans
`ne_fait_que_desactiver_vrai_et_faux` ; `vat_codes_e2e.rs` 3 tests neufs (`l_activite_d_un_code_inactive_introuvable_employe`,
`tolerance_de_l_existant_sans_activite`, `l_activite_d_une_autre_societe_est_introuvable`) et un réécrit
(`un_put_garde_le_code_d_activite_enregistre`).

**Mutations exécutées** (code muté par l'outil d'édition, restauré après, arbre propre vérifié par `git status`) :
- tolérance inconditionnelle → tuée par `tolerance_de_l_existant_sans_activite`, `un_put_garde_le_code_d_activite_enregistre` (`mut1.log`) ;
- `activity_id` retiré de `change_le_sens` → tuée par `l_activite_d_un_code_inactive_introuvable_employe`,
  `tolerance_de_l_existant_sans_activite` (`mut2.log`) ;
- `controler_en_base` lit l'activité par son `id` seul (société de la ligne) → tuée par
  `l_activite_d_une_autre_societe_est_introuvable` (`mut3.log`) ;
- valeur lue gardée même quand le corps porte `activityId` (C-1-18 inconditionnelle) → tuée par
  `put_activite_absente_gardee_nulle_retiree_nombre_posee` et quatre e2e (`mut4.log`).
Non exécutées, tuées par assertion directe d'un test nommé (lecture) : retirer `ActivityRequired`
(`vente_tdfn_sans_activite_refusee`) ; `ActivityRequired` appliqué hors `CH` (e2e `tolerance_…`, code `DEEFF` ;
unitaire `tolerance_de_l_existant`) ; reconnaître `ActivityRequired` par son champ (`tolerance_de_l_existant`,
`ActivityNotTaxableSale` non toléré ; e2e `formBox` 205) ; `activity_id` hors de `ne_fait_que_desactiver`
(`ne_fait_que_desactiver_vrai_et_faux`) ; valeur lue non gardée pour un corps sans `activityId`
(`put_activite_absente_…`, e2e « gardée ») ; équivalence `flat_rate` hors association
(`trois_categories_un_candidat_chacune`) ; libellé non tronqué (`libelle_tronque_a_128_caracteres`) ; deux candidats
(`deux_candidats_aucune_equivalence`) ; équivalence inverse remplacée (`equivalence_inverse_existante_jamais_remplacee`) ;
proposition d'une activité inactive (`activite_inactive_aucune_proposition`). Les autres mutations prescrites
(marques d'isolation, version du code de vente, `replace_equivalences_in_tx`, confirmation d'une activité inactive,
`list_all_by_company`, `format_vat_rate`, AC-9-bis `DELETE`) sont du temps 2.

**Gates réellement exécutés** (au dernier commit de code `5717b39d0`, arbre identique) :
- `cargo fmt --all -- --check` : vert (`fmt-check.log`) ;
- `cargo clippy --workspace --all-targets -- -D warnings` : vert (`clippy.log`) ;
- nextest ciblée (`cible-t1b.log`, place 1) : **1131 passés, 0 échec** (`package(kesh-core)`, `vat_codes_e2e`,
  `textes_coherents`, tests de `routes::vat_codes`) ;
- **nextest complète** (`final.log`, place 1, base remise à zéro, profil ci) : **9188 passés, 0 échec, 31 ignorés** ;
- gate frontend (`front.sh 1b final`) : `check`, `lint-i18n-ownership`, `test:unit` (**9322 tests, 527 fichiers**),
  `build` — tous verts ; `sitesTotal` inchangé (la garde est verte : des clés serveur seules ne la touchent pas) ;
- E2E Playwright : **non exécuté, sans objet** — aucune spec touchée ni neuve, aucun écran (fiche, § Gates) ; captures :
  sans objet (aucun contrôle visible).

**Choix du développement** (sans effet sur le comportement prescrit) :
- **C-1b-d1** — `equivalenceCandidates` liste aussi l'unique candidat quand il y en a exactement un (la fiche ne le dit
  que pour zéro ou plusieurs) : l'écran (86-2) dispose ainsi toujours de la liste. Alternative : vide quand un seul.
  Réversible : oui.
- **C-1b-d2** — « non valide pour la méthode visée » : le candidat est non valide en `net_tax_rate` (méthode visée de
  toute proposition) ; pour `flat_rate`, un candidat déjà valide au taux forfaitaire ne reçoit pas d'équivalence inverse
  `flat_rate` (ni proposée, ni « existante »). Alternative : un ensemble de candidats par méthode (deux listes, une
  équivalence `effective` ambiguë). Réversible : oui.
- **C-1b-d3** — `LABEL_MAX_LEN` (128) passe de la route à `kesh_core::accounting::vat_codes` (`pub`), lu par
  `analyser` et par `proposer_codes` (DRY, une seule valeur). Réversible : oui.
- **C-1b-d4** — `regle_du_code` et `attribut_effectif` rendent la variante ; `analyser` rend la règle différée sous sa
  variante ; une seule conversion `refus_de_regle` (`champ(e.champ(), e)`), levée dans `analyser` au `POST`, dans
  `update_vat_code` au `PUT` ; la tolérance est une fonction pure `regle_toleree`.
- **C-1b-d5** — `docs/api-external.md` reçoit dès le temps 1 la règle du code d'activité et `activityId` (section des
  codes, ligne `VAT_CODE_IN_USE`) : le contrat de `vat-codes` change au temps 1 ; la section des activités, la table des
  ressources et les six codes neufs restent au temps 2 (AC-10).
- **C-1b-d6** — `activityId` non positif : `400 VALIDATION_ERROR` « activityId : l'identifiant d'activité n n'est pas
  admis » (refus de forme, avant toute lecture).
- **C-1b-d7** — les e2e du temps 1 posent activités et codes hors règles en SQL (patron des tests existants), non par
  les dépôts de 86-1a : même effet, sans dépendre d'un dépôt dans un test d'API.

**Écarts** :
- ⚠️ **Méthode** : les premières modifications de `crates/kesh-core/src/accounting/vat_codes.rs` (champ `activity`,
  `LABEL_MAX_LEN`, quatre variantes, `champ()`, règles de `valider_code`, `activite_admise`, `activity: false` aux deux
  littéraux du fichier) ont été appliquées par un **script Python** de remplacements exacts, contre la consigne « code
  édité par l'outil d'édition ». Diff relu ligne à ligne après coup (`git diff`) ; tout le reste a été édité par l'outil.
- Les tests de la route (unitaires, e2e) ont été écrits avec le code, non constatés rouges avant (voir mutations).
- Le texte d'écran `vat-codes-frozen-reason` (« … ne change plus de genre, chiffre, catégorie ni méthodes ») ne dit pas
  encore l'activité : texte de l'écran des codes, transmis à 86-2.

**Questions produit** : aucune.

#### Temps 2 (2026-12-18) — après la revue de code P1 du temps 1 (0/0/0/5)

**LOW L1 à L3 de la revue P1 du temps 1** (commit séparé `8d8cd7cfa`) : (L1) `controler_en_base` ne juge
`activite_admise` que pour une activité **neuve** (différente de celle que porte le code) : un code hors `CH` qui porte
déjà une activité se modifie et se désactive (test au bout de `tolerance_de_l_existant_sans_activite`, code `DEACT`) ;
(L2) test `candidat_deja_valide_au_forfait_sans_equivalence_flat_rate` (C-1b-d2) ; (L3) le refus de l'activité d'une
autre société au `PUT` a son test à part, `l_activite_d_une_autre_societe_est_introuvable_au_put`. Mutations
exécutées (`mut-low.log`) : `activite_admise` sans condition → tuée par `tolerance_de_l_existant_sans_activite` ;
lecture de l'activité sans la société → tuée par les deux tests à deux sociétés, **dont celui du `PUT` seul**. L4
(décision produit) remonté par l'orchestrateur ; L5 : `MULTI-TENANT-SCOPING-PATTERNS.md` fait ici,
`vat-codes-frozen-reason` à 86-2.

**Livré** (AC-4 à AC-9-bis, AC-10, AC-11) :
- `kesh-db` : `vat_codes::add_equivalences_in_tx` (code lu `FOR UPDATE` dans la société, ajout sans réécriture,
  version + 1 et `updated_at` une fois par appel) ; `vat_rates::categories_in_tx` (catégories distinctes d'une
  juridiction, taux échus et inactifs compris ; porte `jurisdiction = ?`, la garde `vat_rates_acces_garde.rs` reste
  verte sans être touchée).
- `kesh-api` : `routes/vat_activities.rs` (dix routes : quatre lectures dans `authenticated_routes`, six mutations dans
  `admin_routes`) ; proposition par `proposer_codes` (catégories `CH`, codes et équivalences de la société lus dans la
  transaction, `est_association` passée en `pub(crate)`, libellé par le catalogue de la langue comptable, marques
  d'isolation retirées) ; confirmation tout ou rien ; `vat_codes.rs` factorisé (`lire_include_inactive`,
  `analyser_creation`, `creer_code_in_tx` — le corps de `POST /vat-codes` et de la confirmation —, `snapshot` et
  `response_in_tx` en `pub(crate)`) ; six variantes d'`AppError` et leur mappage (`errors.rs`, taux du message par
  `taux_d_un_message` → `format_vat_rate`, `details` par `pourcent_deux_decimales`) *(révisé par C-0-30 :
  `taux_d_un_message` → `taux_court`, « % » au gabarit)*.
- Audit : `vat_activity.created|updated|deleted`, `vat_net_rate.set|deleted`, `vat_code.created` par code confirmé,
  `vat_code.updated` par code de vente touché ; `audit_labels.rs` et libellés aux quatre catalogues.
- i18n quatre locales : sept clés d'erreur et de libellé, sept libellés d'audit ; `error-vat-activity-invalid` et
  `error-vat-net-rate-invalid` sont des sélecteurs sur `reason`, inscrits à `SELECTEURS_RESOLUS_COTE_SERVEUR`
  (`kesh-i18n/src/loader.rs`) ; `sitesTotal` inchangé (la garde frontend est verte, aucune clé lue par l'écran).
- Registres : `admin_routes` 71 → **77** (`lib.rs`, `admin_pat_denied_e2e.rs`, répartition couche/portée (15, 56) →
  (15, 62)) ; `LIB_ROUTES` + 6 (assertion 197 → **203**, inventaire 192 → 198, tracées 183 → 189, sans écriture au
  journal 158 → 164, routes relevées 197 → 203) ; manuel `securite.tex` **189 des 198**, **189 + 4 + 5 = 198** ;
  `dates_recues_garde.rs` 88 → 89 (`PutNetRateBody::granted_on`, bornée par `date_opt`) ; garde frontend
  `vat-refusals.test.ts` : les six codes neufs dans `AUTRES_CODES_VAT`.
- Documentation : `docs/api-external.md` (table des ressources, note ¹, section ¹ᶜᵇ « Activités et taux nets », six
  codes au tableau des erreurs, limite du taux annuel **sans numéro d'issue**) ; `MULTI-TENANT-SCOPING-PATTERNS.md`
  (lecture de l'activité par `vat-codes`, deux lignes neuves pour les mutations `vat-activities` et la confirmation).
  Serveur MCP (`mcp/registre.rs`) relu : aucune route TVA n'y est exposée, aucune n'y entre.

**Tests ajoutés au temps 2** (périmètre : `91259f9cb` → `3cb6660ad`, recomptés à la source) : `vat_activities_e2e.rs`
neuf, **12** (11 `sqlx::test`, 1 `#[test]` du message dans les quatre langues) ; `routes/vat_activities.rs` 3 unitaires
(1451, préfixe `codes[i].`, taux à deux décimales) ; `vat_codes_repository.rs` 11 → 13 ; `vat_codes_e2e.rs` 22 → 23
(L3) ; `vat_activities_tests.rs` 32 → 33 (L2). Tests écrits avant le code pour le dépôt (sans exécution rouge préalable)
et avec le code pour les routes : leur détection est établie par les mutations ci-dessous.

**Mutations exécutées au temps 2** (restaurées, `git diff` contrôlé) — `mut-t2a.log` : libellé proposé sans retrait
des marques d'isolation → tuée par `le_libelle_propose_dans_la_langue_comptable` et `la_proposition_n_ecrit_rien` ;
confirmation d'une activité inactive admise → `la_confirmation_refuse_tout_ou_rien` ; emplois comptés avant la version
au `DELETE` → `la_suppression_bornee_a_la_societe` ; version du code de vente non incrémentée →
`ajout_d_equivalences_sans_reecriture` et `la_confirmation_cree_et_rattache`. `mut-t2b.log` : équivalences inverses
écrites par `replace_equivalences_in_tx` → `la_confirmation_cree_et_rattache` ; taux du message sans `format_vat_rate`
→ `code_technique_et_son_taux` *(révisé par C-0-30 : le formateur du message est `taux_court`, gardé par
`errors::tests::message_du_taux_technique_dans_les_quatre_langues`)* ; `DELETE` qui emploie la société de la ligne lue → `la_suppression_bornee_a_la_societe`.
Non exécutées, tuées par assertion directe : proposition d'une activité inactive (`crud_d_une_activite`,
`la_proposition_n_ecrit_rien`) ; lecture des catégories par `list_all_by_company` (garde `vat_rates_acces_garde.rs`,
assertion 3). Retirer la seule vérification d'appartenance de la route au `DELETE` **ne rougit pas** (`delete_in_tx` et
`references_of_in_tx` filtrent déjà par la société de la session) — écrit tel quel, comme l'AC-9-bis le prévoit.

**Gates réellement exécutés au temps 2** :
- au commit `3cb7e9d1f` (dernier commit qui touche le Rust) : `cargo fmt --check` vert ; **nextest complète 9207
  passés, 0 échec, 31 ignorés** (`final-t2b.log`, base remise à zéro). Une première nextest complète au commit
  `e75ed22fb` (`final-t2.log`, 9205/9207) avait rendu deux rouges, les gardes du sélecteur Fluent et des dates reçues,
  corrigées par `3cb7e9d1f` ;
- au dernier commit de code `3cb6660ad` (la garde frontend) : clippy workspace vert (`clippy-t2-final2.log`) ; gate
  frontend (`front.sh 1b final-t2c`) : check, lint-i18n-ownership, **test:unit 9322/9322 (527 fichiers)**, build — verts ;
- E2E Playwright : **non exécuté, sans objet** — aucune spec touchée ni neuve, aucun écran (fiche, § Gates) ;
  captures : sans objet.
- Écart d'outillage : `place.sh` sert désormais la première place libre ; plusieurs runs ont tourné sur dev4 (le
  journal le dit), sans effet sur les verdicts (bases `kesh_e861b_*` remises à zéro).

**Choix du temps 2** :
- **C-1b-d8** — les `details.reason` des refus d'activité et de taux sont rendus en texte par un sélecteur Fluent sur
  `reason` (une clé par code, inscrite aux sélecteurs résolus côté serveur), plutôt qu'une clé par raison.
- **C-1b-d9** — `inUse` d'une activité se calcule par `references_of_in_tx` (la liste close `EMPLOIS` du dépôt), une
  lecture par activité de la liste : correct quand la liste s'étendra (86-3b), au prix de N lectures.
- **C-1b-d10** — un taux non décimal (`"abc"`), une `afcReference` vide ou trop longue sont des refus de **forme**
  (`400 VALIDATION_ERROR` nommant le champ), non des raisons de `VAT_NET_RATE_INVALID` (liste close de l'AC-4).
- **C-1b-d11** — la confirmation construit chaque code comme un corps de `POST /vat-codes` et le passe par
  `analyser_creation` puis `creer_code_in_tx` (DRY) ; les refus `400` d'une entrée sont préfixés `codes[i].` ; les
  équivalences inverses sont validées entrée par entrée (méthode TDFN ou forfait, code de la société, actif, non
  valide pour la méthode, sans équivalence déjà portée ni répétée dans le lot) puis groupées par code de vente.
- **C-1b-d12** — le `PUT` d'activité ne vérifie le taux technique et le doublon que si le numéro change ; un numéro
  inchangé ne relit pas les taux.

**Écarts du temps 2** : aucun script sur un fichier source ; l'issue de limite n'est pas ouverte (aucun accès à
GitHub) — texte au rapport, numéro à reporter à `docs/api-external.md` par l'orchestrateur ; tests de routes écrits
avec le code (mutations à la place du rouge préalable).

### File List

- `crates/kesh-core/src/accounting/vat_codes.rs`
- `crates/kesh-core/src/accounting/vat_activities.rs`
- `crates/kesh-core/src/accounting/vat_activities_tests.rs`
- `crates/kesh-api/src/routes/vat_codes.rs`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/tests/vat_codes_e2e.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/api-external.md`
- `_bmad-output/implementation-artifacts/86-1b-activites-taux-nets-routes.md`
- Temps 2 : `crates/kesh-api/src/routes/vat_activities.rs` (neuf), `crates/kesh-api/src/routes/mod.rs`,
  `crates/kesh-api/src/routes/vat_settings.rs`, `crates/kesh-api/src/lib.rs`, `crates/kesh-api/src/audit_labels.rs`,
  `crates/kesh-api/tests/vat_activities_e2e.rs` (neuf), `crates/kesh-api/tests/admin_pat_denied_e2e.rs`,
  `crates/kesh-api/tests/audit_route_registry.rs`, `crates/kesh-api/tests/dates_recues_garde.rs`,
  `crates/kesh-db/src/repositories/vat_codes.rs`, `crates/kesh-db/src/repositories/vat_rates.rs`,
  `crates/kesh-db/tests/vat_codes_repository.rs`, `crates/kesh-i18n/src/loader.rs`,
  `frontend/src/lib/features/journal-entries/vat-refusals.test.ts`, `docs/MULTI-TENANT-SCOPING-PATTERNS.md`,
  `docs/manual/fr/chapitres/administration/securite.tex` (et, de nouveau, `vat_codes.rs` routes, `errors.rs`, les
  quatre `messages.ftl`, `docs/api-external.md`, `vat_codes_e2e.rs`, `vat_activities_tests.rs`)

## Change Log

- 2026-12-10 — **Découpage (C-0-16)** — fiche née de la fiche 86-1 (`86-1-activites-taux-nets-serveur.md`, désormais
  `split`), dont l'historique reste au Change Log : création le 2026-12-10 ; **validation P1** (complète) 0 CRITICAL,
  0 HIGH, 6 MEDIUM, 9 LOW, tous de la fiche d'origine ; **validation P2** (ciblée sur la P1) 0 CRITICAL, 0 HIGH,
  3 MEDIUM (dont deux **recyclés**, nés de la remédiation P1), 8 LOW, remédiés. Les deux défauts recyclés remplissent la
  contrepartie (2) de C-0-15 ; l'orchestrateur a décidé le découpage (C-0-16). Reprend les anciens AC-11, AC-12 et
  AC-17 à AC-24 (renumérotés, table de correspondance ; AC-11 et AC-12 par C-1-17), l'AC-25 en commun, et ce qui s'y
  rattache ; choix C-1-2 à C-1-14 (C-1-3, C-1-6, C-1-10 en commun avec 86-1a), C-1-16, question Q-1-3 ; choix de
  découpage C-1-17 (commun). Cinq modules : section « Dérogation à la règle de splitting » retirée. Aucune passe de
  validation n'a encore porté sur cette fiche telle que découpée. Statut `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, fiche neuve née du découpage, C-0-20) — **0 CRITICAL, 0 HIGH,
  5 MEDIUM, 15 LOW** ; aucun MEDIUM recyclé (M1 et M3 nés du découpage C-0-16, M2, M4, M5 de la fiche d'origine). Remédié
  dans la fiche : (M1) décompte par module métier — huit modules, section *Dérogation à la règle de splitting* et
  **C-1b-1** (deux temps ordonnés, C-0-15, C-0-18) ; (M2) le manuel d'administration est touché : compte des routes
  tracées de `securite.tex:107` (« 181 des 190 », « 181 + 4 + 5 = 190 » → 187/196, recomptés à l'étape 0) imposé par
  `le_manuel_dit_le_compte_du_registre`, et assertion `195` du registre (+6) — AC-8, AC-11, tâches 0 et 8 ; (M3) retrait
  explicite de la ligne d'attente `a.fields.activity_id = before.activity_id` de C-1-18 (AC-3), test et mutation ;
  (M4) année du chemin par `annee_du_chemin` (`400 VALIDATION_ERROR` nommant `year`) au lieu de la raison neuve
  `year_invalid` — **C-1b-3** ; (M5) confirmation : refus d'entrée préfixés `codes[i].`, activité inactive refusée
  (`400` `activityId`), `codes` hors 1 à 3 refusé — tests et mutation. LOW : `ActiviteExistante` défini ; lecture des
  catégories `CH` (**C-1b-2**, `list_all_by_company` générique) ; fonction `add_equivalences_in_tx` nommée, version + 1 et
  une entrée d'audit par code cible ; six codes neufs (non cinq) ; renvois 86-5a → 86-5a1/86-5a2 et 86-6 → ex-86-6 ; phrase
  « 86-3 y ajoutera `activity_id` » corrigée (C-3-1) ; ordre des verrous à `docs/MULTI-TENANT-SCOPING-PATTERNS.md`
  (AC-10) ; lignes citées recalées (`:301`, `:357-361`, `:78`, `:445`, `:66-90`) ; test de tolérance du code `DE`
  (code `{effective}` posé à part) ; `DELETE` d'un taux absent → `404 NOT_FOUND` ; aucun rejeu sur interblocage
  (point (vi) inchangé) ; montage de `{id}` et coexistence avec `…/shares` ; lecture d'`includeInactive` factorisée ;
  codes rattachés aussitôt employés, écrit. Reprises appliquées : 86-1a P1 (C-1-18, ordre des verrous, modules), 86-3 P2
  (l. 76), découpages de 86-4 et 86-5a. Valeurs grepées dans toute la fiche après chaque patch. Statut `drafted`
  (5 MEDIUM : une passe suit).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée — **0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW** ; le MEDIUM est
  **recyclé** (né de la remédiation P1, C-1b-2). Remédié : (M1) C-1b-2 faisait appeler `vat_rates::list_all_by_company` par
  la route neuve, ce que la garde `tests/vat_rates_acces_garde.rs` (assertion 3, liste close de deux appelants) fait rougir →
  fonction de dépôt neuve `vat_rates::categories_in_tx` (C-1b-2 corrigé, tâche 3, Dev Notes, Dépendances, mutation) ;
  LOW : activité inactive sans proposition (**C-1b-4**, AC-1, mutation) ; plages `lib.rs` recalées (`:326-674`, `:364-389`) ;
  reprise 86-1a P4/P5 appliquée (« avant » de `vat_net_rate.set` par `find_for_activity_year` sous le verrou, « avant » de
  `.deleted` = retour de `delete_in_tx`, Dépendances, AC-8) ; lecture du réglage de l'année pour l'avertissement nommée.
  Valeurs grepées dans toute la fiche après chaque patch. Statut `drafted` (un MEDIUM : une passe de plus).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** — passe ciblée — **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW**, tous nés de la
  remédiation P2. Remédié : (L1) lecture du réglage de l'année pour l'avertissement : `find_year_for_company` est au dépôt
  (`kesh-db/src/repositories/vat_settings.rs:340-353`, prend la transaction), non à `routes/vat_settings.rs` ; le `GET
  …/net-rates` lit toutes les années par `load_for_company` (`:54-65`), une requête ; (L2) plage `lib.rs` des mutations codes
  et réglages : `:364-391` (la route `years/{year}` finit à la l. 391), deux sites ; (L3) test du dépôt `categories_in_tx` et
  e2e `code-proposal` d'une activité inactive inscrits aux tests prescrits ; lecture de `vat_years` ajoutée à la ligne de
  l'ordre des verrous des mutations `vat-activities` ; (L4) AC-7 : la proposition d'une activité inactive « reste lisible et
  rend `codes: []` » (C-1b-4). Remédiations P2 vérifiées justes au code : garde `vat_rates_acces_garde.rs` (assertion 3,
  `APPELANTS_LIST_ALL` l. 62-73 ; assertion 4, `jurisdiction = ?` l. 557), `canonical_category_in_tx` (`vat_rates.rs:519-535`),
  marqueurs `KESH-ADMIN-ROUTES-BEGIN/END` (`lib.rs:326`, `:674`), reprise 86-1a P4/P5 conforme à 86-1a (AC-10, AC-13,
  C-1-20). Valeurs grepées dans toute la fiche après chaque patch. Aucun finding au-dessus de LOW : statut **`ready-for-dev`**.

- 2026-12-17 — **Validation P4 (reprise de l'Epic 85 ; libellé du commit « PP6 pour 86-1a, P4 pour 86-1b » : « PP4 » ou « PP6 » pour cette fiche est une coquille)** — passe de reprise, modèle A,
  contre la tête `4e93e7a1a` (fusion de l'Epic 85, `8a8c82df6`) : **0 CRITICAL, 0 HIGH, 4 MEDIUM, 4 LOW** avant
  remédiation, aucun recyclé (tous nés de l'Epic 85 livré après la validation). **MEDIUM** : (1) AC-3 — le mécanisme
  de la tolérance visait `analyser` et sa conversion `:340-347` ; depuis 85-6b1, la règle au `PUT` est recalculée par
  `attribut_effectif` (`routes/vat_codes.rs:443-458`) via `regle_du_code` (`:419-436`), et celle d'`analyser` est
  ignorée (`:904`) → `regle_du_code` rend la variante, la tolérance juge celle d'`attribut_effectif`, conversion au
  moment de lever ; lignes recalées (`:512-559`, `:543-548`, `:936-939`, `:469-492`, `:562-581`, `:199-224`) ;
  (2) AC-3 — « le `PUT` remplace tout, un corps sans `activityId` l'efface » contredit la règle C-6b1-3 de l'Epic 85
  pour l'attribut voisin `reverseCharge` (absent = gardé, dans la même fonction) et figerait les codes d'activité pour
  l'écran d'avant 86-2 → **Q-1b-1** (absent = gardé, `null` = retiré, `present_or_null`), tests, mutations, notes de
  version, tâches ; (3) refus `VAT_NET_RATE_TECHNICAL_MISMATCH` : les taux écrits dans le message ne nommaient aucun
  formateur → `format_vat_rate` + `langue_taux` (C-0-27, patron `taux_d_un_message`, `errors.rs:3985-3995` ; révisé
  par C-0-30 : `taux_court`, « % » au gabarit), `details`
  inchangés ; (4) comptes recopiés périmés : constructeurs d'`admin_routes` 71 (non 70/69) → 77 ; assertion du registre
  197 (non 195, `:1500-1501`) → 203 ; manuel `securite.tex:121` « 183 des 192 » / « 183 + 4 + 5 = 192 » → 189/198 (non
  181/190 → 187/196). **LOW** : (1) AC-2 — ordre des règles après `ReverseChargeNotAllowed` (`:404-413`), lignes
  (`:345-415`, `:315`, `:389-397`, `:441-450`, `:510-…`), **neuf** littéraux de `VatCodeRules` (non cinq), garde
  `jeu_suisse_trente_et_un_codes_valides_et_uniques` ; E86-16 dit (codes `PSETRUE` et `SANSIP` de l'Epic 85, création
  au jeu et à la démonstration sans `valider_code`, migration `20261217000001` sans code) ; (2) inventaire des tests
  touchés par `ActivityRequired` étendu à tous les tests et specs qui envoient un corps de code (aucun touché à cette
  tête) ; (3) sites non résolus : `VatCodeResponse::build`, `regle_du_code`, `attribut_effectif` ; numéros de ligne de
  `errors.rs`, `lib.rs`, `EMPLOIS` (`:51-65`), `replace_equivalences_in_tx`, `docs/api-external.md`, `messages.ftl` ;
  relevé de la reprise ajouté aux Dev Notes (le relevé du 2026-12-10 gardé) ; ligne Epic 85 des Dépendances ;
  (4) note de l'orchestrateur appliquée : AC-7, « dialogue de trois lignes » → panneau de proposition (C-2-17 de 86-2,
  C-0-22). **Points transmis** : E86-16 traité (AC-2) ; E86-24/E86-28 et E86-26 (formateur serveur, `langue_taux`) :
  faits par l'Epic 85 (`vat_lines_documents.rs:239`, `helpers.rs:141`), employés à l'AC-4 ; aucun autre point `E86-n` ni
  de « À reprendre à l'étape 0 » ne vise 86-1b. **Inchangé et vérifié** : `annee_du_chemin`, `est_association`,
  `canonical_category_in_tx`, garde `vat_rates_acces_garde.rs` (`APPELANTS_LIST_ALL` `:72-81`, deux appelants),
  `find_year_for_company` (`:372-386`, prend la transaction), `MULTI-TENANT-SCOPING-PATTERNS.md:345-346`. Valeurs
  grepées dans la fiche (`195`, `181`, `190`, `70`, `69`, `before.activity_id`, `remplace tout`, `dialogue de trois`,
  `:340-347`). Copie hors lot signalée au rapport (86-2 l. 92-94 et 419-420 : « le `PUT` remplace tout… s'efface », à
  lire avec Q-1b-1). Statut `drafted` (une passe ciblée suit).

- 2026-12-17 — **Validation P5 (passe ciblée, modèle B)**, sur la remédiation `0f077789e` — **0 CRITICAL, 0 HIGH,
  0 MEDIUM, 4 LOW**, remédiés (aucun recyclé de la P4 au sens d'un défaut de mécanisme ; L1 et L2 sont des lignes
  recopiées non suivies). **Vérifié juste au code de la tête** : Q-1b-1 (absent = gardé, `null` = retiré, nombre = posé)
  — `attribut_effectif` précède `controler_en_base` dans `update_vat_code` (`routes/vat_codes.rs:916`, `:924`), donc le
  contrôle d'une activité inactive juge la valeur effective, et la forme `present_or_null` est celle de `reverseCharge`
  (`:219-223`, `extractors.rs:107`) ; la tolérance juge la variante, la règle d'`analyser` au `PUT` est ignorée (`:904`) ;
  `regle_du_code` `:419-436`, `attribut_effectif` `:443-458`, `ne_fait_que_desactiver` `:469-492` (compare déjà
  `reverse_charge`), `controler_en_base` `:512-559` ; C-6b1-3 (`85-6b1…:162`, `:622`) ; comptes 71 (`lib.rs:329`, test
  `admin_pat_denied_e2e.rs`), 197 (`audit_route_registry.rs:1501`, `:1986`), 183/192 (`securite.tex:121`) et leurs
  sommes 77, 203, 189/198 ; `format_vat_rate` (`kesh-core/.../vat_lines_documents.rs:239`), `langue_taux`
  (`helpers.rs:141`), `taux_d_un_message` (`errors.rs:3988`) ; aucun registre C-0-* ni fichier d'epic ne dit autrement
  (le fichier d'epic : `activityId` « facultatif ») ; 86-2 déjà alignée (l. 92). **LOW remédiés** : (L1) AC-4 : le dépôt
  `find_year_for_company` est à `:372-386`, non `:340-353` (valeur recopiée de la P3, que le relevé de la P4 avait
  recalée sans suivre l'AC-4) ; (L2) `change_le_sens` est à `:935-938` (non `:936-939`, deux sites), `update_vat_code`
  `:916-930` ; (L3) AC-3 et mutation prescrite : `ActivityNotSwiss` est levé par `controler_en_base`, avant la
  tolérance, et n'est jamais toléré — l'exemple de la mutation « reconnaître `ActivityRequired` par son seul champ »
  ne la tuait donc pas ; remplacé par `ActivityNotTaxableSale` (champ `activityId`, rendu par `regle_du_code`) ; (L4)
  libellé de l'entrée P4 : « P4 » pour 86-1b (la mention « PP6 » est celle de 86-1a). Valeurs grepées dans la fiche :
  `340-353`, `936-939`, `917-930`, `ActivityNotSwiss`, `195`, `181`, `70`, `69`, `remplace tout`. Aucun finding
  au-dessus de LOW : statut **`ready-for-dev`**.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Le refus
  `409 VAT_NET_RATE_FROZEN` que 86-5a2 devait ajouter à ces routes n'existe plus : un taux net modifié ou supprimé après
  un dépôt s'écrit toujours, et 86-5a2 rend l'avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (`warnings` du `PUT`,
  audit `vat_net_rate.set` et `vat_net_rate.deleted`). Récrits : périmètre (ce que la story ne fait pas), liste des
  refus (« aucun refus lié aux décomptes déposés »), ligne de l'ordre des verrous (lecture simple), dépendance 86-5a2
  (`warnings` ouvert à d'autres codes, clé `warnings` de `vat_net_rate.deleted` à venir). Aucun refus existant des
  Epics 84 et 88 n'est touché par cette story. Valeur grepée : `VAT_NET_RATE_FROZEN` (ne reste que la mention du refus
  abandonné et les entrées passées). Statut `drafted`.
- 2026-12-17 — **Validation P6 (passe ciblée, modèle B)** sur la remédiation `8a376b085`. Lentille : justesse au code et aux
  registres, cohérence interne, valeur périmée. Aucun CRITICAL, HIGH ni MEDIUM ; 2 LOW remédiés : AC-4 (la liste `warnings`
  de la réponse du `PUT` est dite ouverte, avec `VAT_NET_RATE_CHANGED_AFTER_FILING` de 86-5a2) et AC-8 (la clé `warnings` de
  `vat_net_rate.deleted`, ajoutée par 86-5a2). Cohérence relue avec 86-5a2 (AC-10, C-5a2-5, C-5a2-6) et le fichier d'epic
  (noms partagés, routes). Valeurs grepées : `VAT_NET_RATE_FROZEN` (mentions du refus abandonné et entrées passées
  seulement), `gel`, `déposé`. Statut **`ready-for-dev`**.
- 2026-12-17 — **Suppression bornée à la société courante (décision du coordinateur)** — remédiation de la L3 de la
  passe P2 de 86-1a (`references_of_in_tx` filtre désormais par société). AC-9-bis ajouté : `DELETE
  /vat-activities/{id}` vérifie l'appartenance à la société courante avant tout autre contrôle (`404
  VAT_ACTIVITY_NOT_FOUND` sans dépendre des références d'une autre société), et `409 VAT_ACTIVITY_IN_USE` ne compte que
  les emplois de la société courante ; test e2e à deux sociétés et mutation « la route ne filtre pas par société ». La
  lecture et le `PUT` étaient déjà garantis (AC-4 `404 VAT_ACTIVITY_NOT_FOUND`, AC-9) : précisé à l'AC-9. Valeurs
  grepées : `VAT_ACTIVITY_IN_USE`, `VAT_ACTIVITY_NOT_FOUND`, `references_of_in_tx` (aucune autre mention contradictoire).
  Statut **`drafted`** (à revalider).
- 2026-12-17 — **Validation P7 (passe ciblée, modèle A)** sur la remédiation `9079a7070` (AC-9-bis), jugée au code de
  86-1a (`/e86-1a`, tête `36a1725a7` : `find_by_id_for_company` `pub`, `lock_for_company_in_tx` `pub(crate)`,
  `delete_in_tx`, `references_of_in_tx`). Décompte : 0 CRITICAL, 0 HIGH, **2 MEDIUM**, 1 LOW, tous remédiés.
  (M1) La mutation prescrite n'était pas tuée par le test annoncé : retirer la vérification de la route est masqué par
  `delete_in_tx` (`lock_for_company_in_tx` → `NotFound` → `404`) et par le filtre de `references_of_in_tx` ; « compter
  sans `company_id` » n'est pas observable par l'API (aucun emploi croisé ne s'écrit) → mutation réécrite (« la route
  emploie la société de la ligne lue »), le masquage dit, le décompte sans société renvoyé au test du dépôt de 86-1a.
  (M2, axe ajouté par le coordinateur, L2 de la revue P3 de 86-1a) Le filtre du décompte ne protège que si aucun code
  ne porte l'activité d'une autre société : la règle existait (AC-3, `controler_en_base`, `400 VALIDATION_ERROR` champ
  `activityId`) mais sans test nommé au `POST`/`PUT /vat-codes` ni mutation → test à deux sociétés et mutation ajoutés
  à l'AC-9-bis (refus gardé en `400`, celui de la fiche, et non `404`). (L1) L'AC-9-bis attribuait la vérification de la
  route à `delete_in_tx`/`lock_for_company_in_tx` (`pub(crate)`, lue après le décompte) → réécrit : la route vérifie par
  `find_by_id_for_company`, `delete_in_tx` en seconde barrière. Valeurs grepées : `lock_for_company_in_tx` (une mention,
  la nouvelle), `compter les emplois sans` (aucun résidu), `VAT_ACTIVITY_NOT_FOUND`, `activityId` (AC-3, AC-9 cohérents).
  Statut **`drafted`** (deux MEDIUM : une passe de plus suivra).
- 2026-12-17 — **Validation P8 (passe ciblée, modèle B)** sur la remédiation `822ccb361` (P7), jugée au code de 86-1a
  fusionné dans la branche d'epic (`b285dc1a0`, `vat_activities.rs` : `find_by_id_for_company` `pub`,
  `lock_for_company_in_tx` `pub(crate)`, `delete_in_tx` lit sous verrou puis compare la version, `references_of_in_tx`).
  Décompte : 0 CRITICAL, 0 HIGH, **1 MEDIUM**, 1 LOW, tous remédiés. Les trois changements de la P7 sont justes (mutation
  « société de la ligne lue » tuée par (1) et (2) ; masquage de la vérification de la route dit tel quel ; test et mutation
  de `controler_en_base` exacts). (M1) L'AC-9-bis plaçait toute la comparaison de version dans `delete_in_tx`, donc
  **après** le décompte, contre l'ordre des contrôles de l'AC-4 (version avant emploi) : une version fausse sur une
  activité employée rendait `409 VAT_ACTIVITY_IN_USE` au lieu de `409 OPTIMISTIC_LOCK_CONFLICT` → la route compare la
  version à la ligne lue avant le décompte, test (4) et mutation ajoutés. (L1) « ligne 266 de l'AC-4 » (numéro de ligne
  périssable) remplacé par le refus nommé. Valeurs grepées : `ligne 266` (aucun résidu), `OPTIMISTIC_LOCK_CONFLICT`,
  `après le décompte`, `Ordre des contrôles`. Statut **`drafted`** (un MEDIUM : une passe de plus suivra).
- 2026-12-17 — **Validation P9 (passe ciblée, modèle A)** sur la remédiation `03298b87a` (P8), jugée au code de la
  branche d'epic (`vat_activities.rs` : `find_by_id_for_company` `pub`, `WHERE id = ? AND company_id = ?` ;
  `delete_in_tx` → `lock_for_company_in_tx` puis `if existing.version != expected_version` →
  `OptimisticLockConflict`). Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, **1 LOW**, remédié. Justes : l'ordre de la route
  (société par `find_by_id_for_company`, version comparée à la ligne lue, puis décompte des emplois) suit l'ordre des
  contrôles de l'AC-4 (lecture `404` → version `409` → emploi `409`) ; la ligne lue reste valable jusqu'à
  `delete_in_tx`, tout écrivain prenant la sentinelle de société ; le test (4) distingue l'ordre (version fausse sur
  une activité employée → `OPTIMISTIC_LOCK_CONFLICT`, version exacte → `VAT_ACTIVITY_IN_USE`) et tue la mutation
  « compte les emplois avant de comparer la version », comme celle qui retirerait la comparaison de la route ; la
  mutation « société de la ligne lue » reste tuée par (1) et (2) ; le remplacement de « ligne 266 » est juste. (L1)
  La phrase de la seconde barrière, réécrite en P8, laissait « la refait » renvoyer à la comparaison de version alors
  que la parenthèse décrivait le contrôle d'appartenance → réécrite : `delete_in_tx` refait les deux contrôles après le
  décompte (appartenance → `404`, version → `409 OPTIMISTIC_LOCK_CONFLICT`), défense en profondeur. Valeurs grepées :
  `la refait`, `comme sa propre` (aucun résidu), `seconde barrière` (une mention ; 86-1a C-1a-d8 sans contradiction),
  `OPTIMISTIC_LOCK_CONFLICT`. Statut **`ready-for-dev`** (rien au-dessus de LOW).

- 2026-12-17 — **Développement, temps 1** (AC-1 à AC-3 ; Dérogation, point 1). Étape 0 relue au code de la tête
  `91b3821e5` (lignes citées au Dev Agent Record ; décalages de quatre à huit lignes dans `routes/vat_codes.rs`,
  mécanisme conforme ; neuf littéraux `VatCodeRules` ; comptes 71, 197, 183/192 inchangés, pour le temps 2 ; note de
  l'orchestrateur déjà appliquée en P4). Livré : `proposer_codes` et ses types, règles du code d'activité et
  `activite_admise`, `activityId` sur `vat-codes` (Q-1b-1, tolérance C-1-11/C-1-16, `change_le_sens`,
  `ne_fait_que_desactiver`, `snapshot`, lecture de l'activité avec la société), message de `VAT_CODE_IN_USE` (quatre
  catalogues), `docs/api-external.md` (codes). Choix C-1b-d1 à C-1b-d7. Gates : fmt, clippy, nextest complète
  9188/9188, front vert ; quatre mutations exécutées, toutes tuées. Écart de méthode déclaré (script Python sur
  `vat_codes.rs` de `kesh-core`). Statut `review` (temps 1).
- 2026-12-18 — **Développement, temps 2** (AC-4 à AC-11), après la revue de code P1 du temps 1 (0 CRITICAL, 0 HIGH,
  0 MEDIUM, 5 LOW). LOW L1 à L3 corrigés d'abord (`8d8cd7cfa`, deux mutations exécutées et tuées) ; L4 et L5 hors
  périmètre (L5 : l'ordre des verrous fait ici, `vat-codes-frozen-reason` à 86-2). Livré : routes des activités et des
  taux nets, proposition et confirmation des codes, dépôts `add_equivalences_in_tx` et `categories_in_tx`, audit,
  i18n, registres (77, 203, 189/198, 89), documentation. Choix C-1b-d8 à C-1b-d12. Gates : nextest complète
  9207/9207, clippy, front 9322/9322 verts ; sept mutations exécutées, toutes tuées. Issue de limite non ouverte (texte
  au rapport). Statut `review` (temps 2).
- 2026-12-18 — **LOW de la revue de code P2 du temps 2** (0/0/0/5), un lot, commit `f90eb1466`. (L1) deux tests
  de précédence : `onboarding_inacheve` (les six mutations rendent `412 ONBOARDING_NOT_COMPLETE` même avec un corps
  hors règles, la forme passe avant, rien d'écrit, lectures ouvertes) et, dans `une_activite_employee`, un `PUT` qui
  change le numéro d'une activité employée vers un numéro mal formé rend `400 VAT_ACTIVITY_INVALID`, non `409` ;
  (L2) `CONFIRMATION_MAX = CATEGORIES_PROPOSEES.len()` ; (L3) ordre des verrous complété (`PUT` d'activité : emplois et
  taux relus ; `POST` : lectures de la proposition) ; (L5, rangé dans le périmètre par le coordinateur) une équivalence
  **neuve** relie deux codes de **même genre et même juridiction** — fonction unique `equivalence_admise`
  (`routes/vat_codes.rs`), appelée par `controler_en_base` (`POST`/`PUT /vat-codes`) et par la confirmation des codes
  d'activité ; refus `400 VALIDATION_ERROR` nommant l'équivalence (code d'erreur existant, message du refus de champ
  comme les autres règles d'équivalence, aucune clé i18n neuve) ; une équivalence déjà portée se garde, comme celle
  d'une cible inactive ; `docs/api-external.md` complété. Tests : `une_equivalence_relie_deux_codes_de_meme_genre_et_juridiction`
  (genre, juridiction, cas admis, équivalence déjà portée gardée) et deux cas dans `la_confirmation_refuse_tout_ou_rien`.
  Mutation exécutée (`mut-l5.log`) : contrôle retiré → les deux tests rougissent. L4 (numéro d'issue) en attente de
  l'ouverture. Gates : fmt, clippy verts ; **nextest complète 9209 passés, 0 échec, 31 ignorés** (`final-p2.log`) ;
  nextest ciblée L1-L3 16/16 (`low-p2.log`). Front non relancé : aucun fichier frontend touché. Statut **gardé à
  `review`** : la remédiation L5 touche le code de production (une passe ciblée suit, § *Review Iteration Rule*), et la
  tâche 9 (issue de limite) reste à faire par l'orchestrateur.
- 2026-12-18 — **LOW de la revue de code P3 (ciblée, 0/0/0/1)**, commit `e389f8be3`. Une équivalence déjà portée se
  gardait même quand le `PUT` changeait le **genre** du code (vente → achat) : `controler_en_base` reçoit le genre du
  code lu (`genre_lu`, `None` au `POST`) et rejuge par `equivalence_admise` les équivalences déjà portées quand le genre
  change (la juridiction ne change jamais par le corps). Test : au bout de
  `une_equivalence_relie_deux_codes_de_meme_genre_et_juridiction`, une vente équivalente à une vente qui devient un achat
  en gardant son équivalence → `400` nommant `equivalences[0]`. Mutation exécutée (`mut-p3.log`) : le rejugement retiré
  → ce test rougit. Au passage, `docs/api-external.md` : le nombre d'entrées de la confirmation suit les catégories
  proposées (non plus « 1 à 3 ») ; la limite du taux annuel porte « (issue à venir) », le numéro sera ajouté à la PR.
  Gates : fmt, clippy verts ; nextest ciblée `vat_codes_e2e`, `vat_activities_e2e` et `kesh-core` **1067/1067**
  (`low-p3.log`). Statut laissé à `review` : il passera à `done` après la passe ciblée P4, si elle ne rend rien
  au-dessus de LOW.
- 2026-12-18 — **Revue de code P4 (passe ciblée sur `e389f8be3`)** : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 3 LOW, remédiés
  sans toucher au code (commit `af2863a60`) : (L1) `docs/api-external.md` dit le rejugement d'une équivalence déjà
  portée quand le `PUT` change le genre du code ; (L2) la confirmation admet « de 1 à autant d'entrées que de catégories
  proposées » ; (L3) **nextest complète au dernier commit (`af2863a60`, dernier commit de code `e389f8be3`) : 9209
  passés, 0 échec, 31 ignorés** (`final-p4.log` ; demandée sur la place 1, le script l'a servie sur dev4, première place
  libre). **Décompte de toutes les passes de revue de code** : P1 (temps 1, complète) 0/0/0/5 ; P2 (temps 2, complète)
  0/0/0/5 ; P3 (ciblée) 0/0/0/1 ; P4 (ciblée) 0/0/0/3 — aucune au-dessus de LOW, la boucle se clôt sur la P4, dont la
  remédiation est de documentation seule. Restent hors de la story : le numéro de l'issue de limite (« issue à venir »,
  ajouté à la PR). Statut **`done`**.

### Note de l'orchestrateur (après la P3) — LOW de 86-2 P6, renvoyé à l'étape 0

L'AC-7 dit que l'écran affiche le refus de confirmation « dans un dialogue de trois lignes » : depuis C-0-22 et 86-2
(C-2-17, AC-9), c'est **le panneau de proposition**. Texte d'écran seulement, sans effet sur le serveur ; l'étape 0 du
développement corrige la phrase, ligne citée au Change Log.
