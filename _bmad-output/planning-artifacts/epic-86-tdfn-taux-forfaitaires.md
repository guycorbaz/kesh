# Epic 86 — TDFN et taux forfaitaires

*Kickoff du 2026-12-10.* Ex-TVA-6 de la conception de la TVA opposable. Branche `epic/tva-6-tdfn`, partie de la tête
de `epic/tva-4-depots` (`75f6a73c5` : Epics 81, 82, la partie « gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b et les
stories 84-1 à 84-5 de l'Epic 84). **Préparation seulement** : fiches et validations. Le développement suit la fin
des Epics 84 et 85 ; la branche reprend alors leurs têtes (C-0-1) — *l'Epic 85 est repris depuis le 2026-12-17, fusion
`4e93e7a1a` (tête `8a8c82df6`) ; l'Epic 84 reste à reprendre*. L'epic n'entre dans `main` que terminé.

**Source** : la conception finale de la TVA opposable (document hors dépôt) — § 0 (principes), § 1.1 (codes,
`activity_id`, équivalences), **§ 1.4** (activités et taux nets), § 1.6 (documents), § 2.1 à **§ 2.3** (réglages par
année, contrôles, écritures de transition), § 3.1 (formulaire « en TDFN et en taux forfaitaire »), § 5 (XML,
`simpleTaxRateMethod`), § 6.3 (écriture de décompte en TDFN), § 9, § 11 (risque 3), **§ 12 section *TVA-6***,
l'addendum du 2026-12-05 (codes lisibles, juridiction : filtre `CH` en TDFN) — et ses notes de droit (art. 36, 37
LTVA ; art. 78 à 82, 86, 97 à 100 OTVA ; Info TVA 12). Les fiches recopient ce qu'elles en retiennent : elles font
foi pour le développement.

**Type de release** : `b` — **deux migrations** (86-1a et 86-3b ; DDL seul, non breaking, `kesh_version_min_required` inchangé) et
⚠️ **des changements de contrat de l'API** (§ *Contrat de l'API* ci-dessous). L'epic sort après les Epics 81 à 85, ou
avec eux.

**Taille** : epic de **fonctionnalité nouvelle** (deux méthodes de décompte), **onze stories, solde compris** (après C-0-16 à C-0-18 : 86-1, 86-4 et 86-5a découpées, 86-6, 86-7 et 86-8 sorties ; puis
86-3b, ajoutée le 2026-12-17 par la décision du décideur TVA sur Q-3-8, qui demande une story à part plutôt qu'un
report — la borne de dix cède à cette décision) — au-delà
des six de la règle des epics de correction, comme le permet le § *Travailler à plusieurs développeurs* à condition de
le dire au kickoff ; la borne de dix fixée pour la TVA est dépassée d'une story par la décision Q-3-8 (86-3b). Le découpage serveur, puis écran, est fait au kickoff.
*(Annoté le 2026-12-19 : **douze stories** avec 86-4c, née de la revue d'intégration de 86-4a (LOW-1, LOW-2) sur décision
du coordinateur.)*

## Ce qui existe déjà sur la branche (lu au code, 2026-12-10)

- **Réglages par année** (Epic 81, 81-3) : `vat_years.method` admet `effective`, `net_tax_rate`, `flat_rate` ; les
  contrôles du § 2.2 de la conception sont posés (`crates/kesh-core/src/accounting/vat_settings.rs` : périodicités
  par méthode, `NET_TAX_RATE_TOO_EARLY`, `NET_TAX_RATE_THRESHOLDS`, `FLAT_RATE_TOO_SHORT`,
  `FLAT_RATE_PERIODICITY_UNCONFIRMED`, `NEW_REGISTRANT_NET_TAX_RATE`, taux forfaitaire refusé hors `Association`).
  **L'epic ne refait pas ces contrôles.**
- **Codes** (81-1) : `vat_codes.valid_net_tax_rate`, `valid_flat_rate`, équivalences par méthode
  (`vat_code_equivalences`). Le jeu suisse n'a **aucun code de vente valide en TDFN** (`TVA`, `TVARED`, `TVAHEB`,
  `DIMCP*` sont `effective` seulement ; `codes-tva-final.md` : « Codes TDFN : définis par l'Epic 86 »).
- **Ligne codée** (81-4) : en TDFN et en taux forfaitaire, une ligne `tax` d'un code `CH` est déjà refusée
  (`vat_lines.rs`, rang 5, `TaxLineNotAllowed`).
- **Assistant** (82-1) : en TDFN et en taux forfaitaire, base TVA comprise et aucune ligne de TVA
  (`vat_assistant.rs`, règle 2).
- **Formulaire** (83-1) : refusé hors effective (`409 VAT_FORM_UNAVAILABLE`, motif `method_not_served`,
  `vat_form.rs`).
- **XML** (83-5a) : la crate `kesh-vat` écrit déjà `simpleTaxRateMethod` (`SimpleTaxRateMethod`,
  `ActivityTurnover`, `ActivityId`, variantes `NetTaxRate` et `FlatTaxRate`, codes d'activité techniques
  `T0001`-`T0020`) ; la route `…/xml` (83-5b, `services/vat_xml.rs`) ne construit que `effectiveReportingMethod`.
- **Dépôts** (Epic 84) : `vat_returns.method` admet les trois méthodes (instantané) ; « Comptabiliser et payer »
  (TVA-4.3, #397) est **un epic à part**, accepté par le mainteneur (C-0-3 de l'Epic 84) — `settlement_entry_id`
  déclaré, jamais écrit.

## Principes retenus de la conception

1. **Générique** : les trois méthodes réglées par année ; toutes les périodicités admises par méthode ; convenu et
   reçu (le reçu reste servi par l'Epic 87 : le formulaire garde son refus `consideration_not_served` jusque-là) ;
   aucune règle propre à un utilisateur ; aucun nom de code du jeu suisse en dur dans le code de production.
2. **La ligne de vente porte un code d'activité, en rôle `base`, pour le montant TVA comprise ; aucune ligne de TVA.**
   L'impôt se calcule au décompte (base TVA comprise × taux net de l'année) et s'écrit une fois, à la
   comptabilisation.
3. **Un code n'est pas un taux** : un code d'activité dit l'activité (`activity_id`) et le taux **légal affiché** sur
   la facture (`rate_category`) ; le taux net se lit dans `vat_net_rates` pour l'année de la ligne.
4. **Signaler, jamais bloquer, sauf certitude** : en TDFN, une activité sans taux propre au-delà de 10 % trois années
   civiles de suite (dépassement régulier) et un taux propre sous 10 % trois années de suite (caducité ; jugée sur la **somme des activités de même
   taux net**, art. 86 al. 3 OTVA, avec une garde par majorant pour les exportations non rattachées à une activité, les
   transferts en procédure de déclaration et les activités sans taux — l'avertissement ne paraît que si la caducité est
   certaine, 86-3 C-3-32, décision Q-3-10) avertissent — rien pour une ou deux années ; le taux net reste un réglage que Kesh n'ajoute, ne retire ni n'applique jamais de
   lui-même (décision Q-3-1 du décideur TVA, ci-dessous) ; une ligne d'activité sans taux net pour son année avertit à la saisie et rend le
   formulaire de la période non calculable (avertissement bloquant qui nomme l'activité) ; seul l'impossible se refuse
   (code technique dont le taux ne correspond pas à la norme, ligne de TVA en TDFN, taux forfaitaire hors
   `Association`). Un taux net modifié ou supprimé après un dépôt n'est **jamais refusé** pour ce motif : Kesh
   avertit (`VAT_NET_RATE_CHANGED_AFTER_FILING`), le décompte déposé reste tel que déposé (décision du décideur TVA du
   2026-12-17 sur les périodes déposées, ci-dessous).
5. **Kesh propose, l'utilisateur confirme** : les codes d'activité et leurs équivalences sont proposés à la création
   d'une activité ; les écritures de transition (art. 79 et 81 OTVA) sont proposées, jamais passées d'office.
6. **Les constantes de droit non confirmées** se nomment, se documentent et se testent **dans `kesh-vat`, en un seul
   endroit** (module `kesh_vat::droit`, registre `CONSTANTES_A_CONFIRMER`) ; `kesh-core` les lit, sans second
   littéral (C-0-6).

## Noms partagés (contrat de l'epic — une fiche qui s'en écarte le dit et le motive)

**Vocabulaire de la méthode** (renommage A1, 2026-12-17, décision du coordinateur ; registre) : un nom qui désigne la
**méthode** dit « TDFN » (`ServiParTdfn`, `EcritureTva::Tdfn`, `FormeEcritureAchat::Tdfn`, `FormeVente::Tdfn`,
`RaisonNonServi::Received { tdfn }`, `assembler_vente_tdfn`, `saleForm: "tdfn"`, `methodeTdfn`, `parTdfn`,
`tdfn-method.ts` ; en prose « en TDFN »), jamais « au taux net » : en TDFN, les documents client portent toujours les
taux légaux (art. 37 LTVA). « Taux net » reste pour le **taux** lui-même (`vat_net_rates`, `valider_taux_net`, le
réglage par activité, `VAT_NET_RATE_*`, le calcul du formulaire `base × taux net`).

**Migration** (86-1a ; la seule jusqu'à la décision Q-3-8, voir « Seconde migration ») : `crates/kesh-db/migrations/20261218000001_vat_activities.sql` (horodatage choisi
au-delà des migrations de l'Epic 85, `20261214000001_vat_documents` et `20261217000001_invoice_reverse_charge`, présentes
dans la branche depuis le 2026-12-17 ; l'ordre se recontrôle à l'intégration, et le nom ne change plus après
une première application, P8).
**Seconde migration** (86-3b, décision Q-3-8) : `crates/kesh-db/migrations/20261218000002_journal_line_vat_activity.sql`
— `journal_entry_lines.vat_activity_id` (`BIGINT NULL`, clé étrangère vers `vat_activities`, `ON DELETE RESTRICT`,
index ; `CHECK` : posée seulement sur une ligne codée de rôle `base`) : l'activité **facultative** d'une ligne
d'exportation (vente au chiffre 220) ; `NULL` = non ventilée. Écart à C-0-2 (une seule migration) déclaré par 86-3b
(C-3b-2) ; horodatage avant `20261219*` (Epic 87), ordre recontrôlé à l'intégration.

- **`vat_activities`** — les activités de la société : `id`, `company_id`, `activity_number` (`VARCHAR(5)`, l'élément
  `activityID` d'eCH-0217 : cinq chiffres, ou un code technique `T` suivi de quatre chiffres, contrôlé à l'octet),
  `label`, `active`, `version`, `created_at`, `updated_at` ; unique `(company_id, activity_number)`. Une activité
  employée par un code ne se supprime pas : elle se désactive.
- **`vat_net_rates`** — le taux de l'année tel que l'AFC l'applique : `id`, `company_id`, `activity_id`, `year`
  (année civile, comme `vat_years`), `method` (`net_tax_rate`, `flat_rate` : les deux valeurs déclarées d'emblée),
  `rate` (`DECIMAL(5,2)`, en pour-cent, `> 0` et `≤ 100`), `own_rate` (booléen : taux propre accordé à l'activité,
  ou taux d'une autre activité que l'AFC lui applique — C-0-8), `granted_on` (date de la décision, facultative),
  `afc_reference` (facultative), `version`, `created_at`, `updated_at` ; unique `(activity_id, year)`.
- **`vat_codes.activity_id`** — `BIGINT NULL`, clé étrangère vers `vat_activities` (`ON DELETE RESTRICT`), index.
  Un code qui porte une activité est un **code d'activité** : genre `sale`, chiffre `NULL`, catégorie de taux
  obligatoire (le taux légal affiché), méthodes de validité ⊆ {`net_tax_rate`, `flat_rate`}, juridiction `CH`,
  part déductible 100. Règle dans `kesh-core` (`valider_code`), pas en `CHECK`.

**Codes proposés** : à la création d'une activité, Kesh propose un code d'activité au taux légal normal — code court
`ACT<numéro d'activité>` (par exemple `ACT12345`), suffixes `RED` et `HEB` pour les catégories réduite et spéciale,
libellé « Ventes — <libellé de l'activité> » — et, pour la méthode de l'activité, l'équivalence du code de vente
suisse de même catégorie vers ce code (et l'inverse vers la méthode effective). L'utilisateur confirme, renomme ou
refuse (C-0-9).

**Refus** (codes stables) : `400 VAT_ACTIVITY_INVALID` (numéro, libellé), `409 VAT_ACTIVITY_IN_USE` (suppression
d'une activité employée — par un code, ou par une ligne d'écriture depuis 86-3b), `400 VAT_LINE_ACTIVITY_NOT_ALLOWED`
(activité posée sur une ligne qui n'est pas la ligne `base` d'une vente au chiffre 220 d'une année en TDFN ; 86-3b), `400 VAT_NET_RATE_INVALID` (taux hors bornes, méthode hors liste),
`400 VAT_NET_RATE_TECHNICAL_MISMATCH` (code technique `T…` et taux différent de la norme — certitude, la norme
refuse le XML), `400 VAT_CODE_ACTIVITY_RULES` (code d'activité qui viole
la règle ci-dessus ; nom définitif à la fiche 86-1a si le refus existant des règles de code le couvre déjà).

**Avertissements** (codes stables, jamais bloquants à la saisie) : `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` (dépassement
régulier : activité sans taux propre au-delà du seuil **trois années civiles closes de suite**, taux à demander dans le
décompte dès le 1.1. suivant ; champs `firstYear`, `lastYear`, `rateRequiredFrom` — sens resserré par la décision
Q-3-1, nom gardé, 86-3 C-3-31), `VAT_NET_RATE_LAPSED` (caducité : somme des activités de même taux net sous le seuil trois années civiles closes
de suite, sauf si le majorant — somme augmentée du chiffre exonéré **non ventilé** positif, du chiffre positif de la
procédure de déclaration (225) et du chiffre des activités sans taux — ne la rend pas certaine ; à annoncer à l'AFC ; champs `firstYear`, `lastYear`, `lapsedFrom`) — les deux en TDFN seulement (C-0-13),
`VAT_NET_RATE_MISSING` (ligne d'activité sans taux net pour son année ; **bloquant au formulaire**, avertissement à
la saisie), `VAT_NET_RATE_METHOD_MISMATCH` (taux net d'une autre méthode que celle de l'année),
`VAT_NET_RATE_CHANGED_AFTER_FILING` (taux net dont le `rate` ou la `method` change — création et suppression comprises —
alors qu'un décompte **déposé** de la société pour cette année compte une ligne de l'activité **à un autre taux que le nouveau** (taux déposé ; 86-9, R-16a) ; rendu par le `PUT` du taux
dans `warnings`, `params` `{ year, vatReturnId, periodStart, periodEnd }`, et retenu à l'audit `vat_net_rate.set` ou
`vat_net_rate.deleted` ; le taux s'écrit, le décompte déposé n'est pas recalculé ; 86-5a2). *Il remplace le refus
`409 VAT_NET_RATE_FROZEN` prévu jusqu'au 2026-12-17 (décision du décideur TVA sur les périodes déposées, ci-dessous).*
*(Ajout du solde, 86-9, R-10 :)* `VAT_LINE_NOT_SERVED_BY_METHOD` (ligne `base` d'une année en TDFN ou au taux
forfaitaire que le formulaire ne comptera pas — vente sans activité au chiffre 235, à l'option 205 ou sans chiffre ;
avertissement à la saisie, aux *Attributs de ligne*, aux aperçus de l'assistant et du recodage, `{ code, line, group, year }` ; **bloquant au formulaire** sous
`VAT_FORM_LINE_NOT_SERVED_BY_METHOD` ; jamais un refus).

**Routes** : `GET|POST /api/v1/vat-activities`, `GET|PUT|DELETE /api/v1/vat-activities/{id}`,
`GET /api/v1/vat-activities/{id}/net-rates`, `PUT /api/v1/vat-activities/{id}/net-rates/{year}`,
`DELETE /api/v1/vat-activities/{id}/net-rates/{year}` (jamais refusée parce qu'un décompte déposé compte l'activité :
l'avertissement va à l'audit, 86-5a2), `GET /api/v1/vat-activities/shares?year=`
(parts par activité sur trois années civiles, `years[]` — dont `unallocatedExemptTurnover` et
`notificationProcedureTurnover` — et `activities[].shares[]`, pour information, et les deux
avertissements annuels — 86-3, AC-11) ; `vat-codes` accepte et rend `activityId` ; `GET /api/v1/vat-settings/years/{year}/transitions`
(écritures de transition proposées, ex-86-8, sortie vers l'Epic 87 — C-0-17 ; la route se crée avec elle). Les fiches précisent formes, rôles et refus.

**Audit** : `vat_activity.created`, `vat_activity.updated`, `vat_activity.deleted`, `vat_net_rate.set`,
`vat_net_rate.deleted`.

**Validation d'une facture en TDFN (86-4c)** : refus `400 VAT_CODE_NOT_VALID_FOR_METHOD` (code du rang 4, aucun code
neuf), `details.reason` : `activity_missing` (vente imposable sans activité) ou `option_not_allowed` (vente à option,
chiffre lu par `CHIFFRE_OPTION` ; art. 77 al. 3 OTVA pour la TDFN, art. 97 al. 3 pour le taux forfaitaire ; en
contre-prestations convenues ou reçues, 86-9). Compte rendu de `POST /vat-codes/swiss-set` : `codesRestricted` (audit
`codes_restricted`). Fiche d'une facture émise : `saleVatIncluded` (bool, même présence que `saleForm` ; vrai pour
`FormeVente::Tdfn { tva_comprise: true }`).

**Constantes de droit** (`kesh_vat::droit`, 86-1a ; registre `CONSTANTES_A_CONFIRMER`) : `SEUIL_PART_ACTIVITE_PCT`
(10, art. 86 al. 1 OTVA) et `PERIODES_AVANT_CADUCITE` (3, art. 86 al. 4 OTVA), **confirmées** par la décision Q-3-1
(droit en vigueur dès le 1.1.2025 ; 86-1a les retire du registre des constantes à confirmer dans son temps 2), et les
constantes à confirmer de chaque story qui en ajoute (diminutions au 235 en TDFN — 86-5a1, les chiffres TDFN depuis
2025 étant établis par la recherche du 17.12, constantes confirmées ; périodicités du taux forfaitaire — ex-86-6 ; période et chiffre
des corrections de transition — ex-86-8, Epic 87).

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| 86-1a — Activités et taux nets, le domaine | migration (deux tables, `vat_codes.activity_id`) ; entités et dépôts `kesh-db` ; règles `kesh-core` (activité, taux net) ; module `kesh_vat::droit` et ses constantes ; `.keshbackup` (inventaire, absences admises), P5-P7, squash, `sha384` | — | **oui** | Epic 81, Epic 83 (83-5a : `kesh-vat`) |
| 86-1b — Activités et taux nets, les routes | routes `vat-activities` et taux nets ; `activityId` sur `vat-codes` et règle du code d'activité (`valider_code`, C-1-17) ; codes et équivalences proposés puis confirmés ; audit, RBAC ; `docs/api-external.md` | — | non | 86-1a |
| 86-2 — Activités et taux nets, l'écran | *Paramètres → TVA → Activités* (liste, création, taux par année, désactivation) ; code d'activité au sélecteur de code (Epic 82) et à l'écran des codes ; acceptation des codes proposés ; manuel ; captures ; E2E | — | non | 86-1b |
| 86-3 — Saisie en TDFN et parts des activités | proposition d'un code d'activité à la saisie (code du compte, équivalence de méthode) ; contrôles de la ligne d'activité (TVA comprise, sans ligne de TVA ; acquisitions et corrections en rôle `base`) ; `VAT_NET_RATE_MISSING` averti ; parts des activités sur trois années civiles, pour information (base : activités, exportations au chiffre 220 — rattachées à leur activité ou « non ventilées » —, transferts au chiffre 225 ; décisions Q-3-1, Q-3-8, Q-3-9), et avertissements de dépassement régulier et de caducité (route `…/shares`, affichage à l'écran des activités ; pas au formulaire d'écriture, 86-3 C-3-8) ; recodage (82-3) en TDFN par l'équivalence | — | non | 86-1a, 86-1b, 86-2 |
| 86-3b — L'activité des exportations | champ « activité » facultatif d'une ligne d'exportation (vente au chiffre 220) : colonne `journal_entry_lines.vat_activity_id`, `LineVat.activity_id`, saisie, geste « attributs de ligne », audit, sauvegarde, emploi d'une activité ; lecture par les parts de 86-3 ; sélecteur à l'écran de saisie et au dialogue des attributs de ligne (décision Q-3-8) | — | **oui** (`20261218000002_journal_line_vat_activity`) | 86-1a, 86-1b, 86-2, 86-3 |
| 86-4a — Documents en TDFN, côté serveur | facture client comptabilisée TVA comprise contre le code d'activité, sans ligne de TVA ; avoirs et soldes de même (forme de la vente) ; facture fournisseur sans impôt préalable ; articles proposant le code d'activité ; inventaire clos des chemins qui écrivent un document | — | non | 86-1a, **Epic 85** (5.2 à 5.5) |
| 86-4b — Documents en TDFN, l'écran | taux légal affiché, avis de la méthode aux formulaires de facture, d'avoir, de solde et de facture fournisseur ; i18n ; manuel ; captures ; E2E | — | non | 86-4a, 86-2 |
| 86-4c — Ligne taxée sans activité en TDFN | refus à la validation d'une facture en TDFN d'une ligne de vente imposable sans activité (`400 VAT_CODE_NOT_VALID_FOR_METHOD`, `reason: "activity_missing"`, code nommé) ; avoir et solde d'une vente en TDFN à TVA comprise sans code d'activité : miroir sans code, jamais l'écriture hors taxe ; LOW-2 (`impot_au_decompte`) ; serveur seul, écran renvoyé à 86-4b (née de la revue d'intégration de 86-4a, 2026-12-19) ; second temps (décisions du coordinateur, 2026-12-19) : option (205) refusée en TDFN et au taux forfaitaire (art. 77 al. 3 OTVA pour la TDFN, art. 97 al. 3 OTVA pour le taux forfaitaire ; `reason: "option_not_allowed"`), `OPTION` en méthode effective seule au jeu suisse et corrigé par la réinstallation (`codesRestricted`, sans migration), champ `saleVatIncluded` ; tests et type du compte rendu au frontend, deux phrases au manuel | — | non | 86-1b, 86-4a |
| 86-5a1 — Formulaire et XML TDFN, côté serveur | calcul `kesh-core` par activité, selon les chiffres du formulaire TDFN en ligne de l'AFC (chiffre 200 TVA comprise, chiffre 323 détaillé par activité × taux net, acquisitions 383, total 399, 415 et son total 479, 500/510) ; formulaire servi en TDFN (refus `method_not_served` levé pour `net_tax_rate`) ; concordance de période ; `simpleTaxRateMethod` (variante `NetTaxRate`) à la route `…/xml` ; instantané TDFN et sa conversion | — | non | 86-1a, 86-3, Epic 83, Epic 84 |
| 86-5a2 — Dépôt TDFN, côté serveur | dépôt, brouillon périmé, rectificatif et concordance annuelle de l'Epic 84 en TDFN ; avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` (taux net changé après un dépôt, jamais refusé) | — | non | 86-5a1, Epic 84 |
| 86-5b — Formulaire TDFN, l'écran | écran du formulaire par activité, détail des lignes comptées, PDF et CSV, avertissements (taux manquant, parts) ; dépôt depuis l'écran (Epic 84) sans changement ; manuel ; captures ; E2E | — | non | 86-5a1, 86-5a2, 86-3 |
| 86-9 — Solde | dette des stories de l'epic (plafond ci-dessous) ; manuel et `docs/api-external.md` relus d'un tenant ; notes de version assemblées | — | non | toutes |

**Hors de l'epic** :
- **Les taux forfaitaires** (ex-86-6, associations) : sortis vers un epic de suite par C-0-18 ; le formulaire d'une
  année au taux forfaitaire reste non servi (`method_not_served`) à la sortie de l'Epic 86, et le reste de l'epic
  est écrit pour que la méthode s'y branche sans reprise. Sa fiche reste sur la branche, statut `moved`.
- **Les transitions de méthode** (ex-86-8, conception § 2.3, art. 79 et 81 OTVA) : sorties vers l'Epic 87, qui porte
  la transition convenu ↔ reçu (C-0-17) ; sa fiche reste sur la branche, statut `moved`. *(Annoté le 2026-12-25, à la
  jonction : l'Epic 87 ne les a pas prises — son C-0-19 ; elles vont à un petit epic dédié, après les Epics 86 et 87.)*
- **L'écriture de décompte en TDFN et en taux forfaitaire** (ex-86-7, conception 6.3) : sortie vers l'epic
  « Comptabiliser et payer » (`epic/tva-4b-comptabiliser`) par C-0-16 ; sa fiche reste sur la branche, statut `moved`.
- **Les débiteurs et créanciers au changement de méthode** (art. 79 al. 4, art. 81 OTVA) : en contre-prestations
  convenues, la créance et la dette ont déjà été déclarées au taux de leur période, et rien n'est à corriger
  (*déduit*) ; en contre-prestations reçues, la correction suit l'Epic 87, qui sert le reçu (transition convenu ↔ reçu,
  art. 106-107 OTVA) — C-0-10.
- **Le changement de taux net en cours d'année** (art. 81 al. 2 OTVA) : le taux est annuel (`vat_net_rates.year`,
  conception § 1.4). Limite écrite au manuel ; issue ouverte par 86-1b (« on trace toujours »).
- **Les collectivités publiques et les fondations** au taux forfaitaire (non modélisées par `org_type`) : limite
  écrite, issue ouverte par la fiche ex-86-6 (epic de suite).
- **Les stocks au changement de méthode** (`droit-tva.md` § 11.7) : à confirmer ; la fiche ex-86-8 l'écrit comme limite.

**Ordre de développement** : 86-1a, 86-1b, 86-2, 86-3, 86-3b, puis 86-5a1, 86-5a2, 86-4a et 86-4b (après la fin de
l'Epic 85), 86-5b, 86-9. Les fiches se
valident en parallèle ; le développement va l'un après l'autre (un seul travail lourd sur la station).

## Contrat de l'API

| Changement | Nature |
|---|---|
| Routes neuves `/api/v1/vat-activities…` (activités, taux nets, parts) ; `activityId` facultatif sur `vat-codes` ; avertissements annuels `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD` et `VAT_NET_RATE_LAPSED` de `…/shares` (trois années consécutives, décision Q-3-1) | ajouts |
| ⚠️ `GET …/vat-periods/:year/:period/form`, `…/concordance`, `…/xml`, la concordance annuelle et `vat-returns` servent une année en TDFN (86-5a1, 86-5a2) : `200` au lieu de `409 VAT_FORM_UNAVAILABLE` (`method_not_served`) ; la réponse du formulaire porte la méthode et les chiffres par activité. Le motif `method_not_served` reste rendu pour le taux forfaitaire (ex-86-6, epic de suite) | `b` |
| ⚠️ Une facture, un avoir, un solde ou une facture fournisseur daté d'une année en TDFN ou en taux forfaitaire s'écrit TVA comprise, sans ligne de TVA (86-4a) | `b` |
| ⚠️ Validation d'une facture d'une année en TDFN ou en taux forfaitaire (convenu) : une ligne de vente imposable sans activité est refusée, `400 VAT_CODE_NOT_VALID_FOR_METHOD`, `details { line, vatCodeId, vatCode, reason: "activity_missing" }` ; de même une ligne au code de vente à option (chiffre 205), `reason: "option_not_allowed"` (en contre-prestations convenues ou reçues ; art. 77 al. 3 OTVA pour la TDFN, art. 97 al. 3 OTVA pour le taux forfaitaire) ; l'avoir et le solde d'une vente en TDFN à TVA comprise sans code d'activité s'écrivent sans code, TVA comprise (86-4c) | `b` |
| ⚠️ Jeu suisse : `OPTION` (chiffre 205) installé pour la seule méthode effective ; `POST /vat-codes/swiss-set` retire `net_tax_rate` et `flat_rate` au code resté dans la forme posée par le jeu et le rend dans `codesRestricted` (audit `codes_restricted`) ; sans migration (86-4c) | `b` |
| `PUT …/net-rates/{year}` : avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING` dans `warnings` quand le taux change alors qu'un décompte déposé de l'année compte l'activité à un autre taux que le nouveau (taux déposé, 86-9 R-16a ; revenir au taux déposé n'avertit pas) ; le taux s'écrit (`200`/`201`), aucun refus ; `DELETE` reste `204` (86-5a2) | ajout |
| ⚠️ `vat-codes` : une vente imposable de code suisse valide en TDFN ou en taux forfaitaire sans activité est refusée à la création et à l'élargissement de ses méthodes (`400 VALIDATION_ERROR`, 86-1b, C-1-7, C-1-11) ; un code employé ne change plus d'activité (`409 VAT_CODE_IN_USE` étendu) | `b` |
| ⚠️ Documents d'une année en TDFN : une ligne de vente sans code est refusée (`VAT_CODE_REQUIRED`, créé par l'Epic 85 pour la méthode effective, étendu par 86-4a) ; raisons `sale_method_differs` et `expense_nature_account` neuves de `VAT_DOCUMENT_NOT_CODED`, dont les raisons `net_tax_rate` et `flat_rate` ne se rendent plus en convenu | `b` |
| ⚠️ Méthode effective : une ligne d'un code d'activité devient un avertissement bloquant du formulaire (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, 86-5a1) ; l'affichage des taux suit la règle du mainteneur (« 8,1 % », C-0-27 : déjà celui du PDF du formulaire depuis la release des Epics 81 à 83, à l'écran par 86-5b) ; l'export CSV du formulaire gagne une colonne `Activité` (86-5b) | `b` |
| Fiche d'une facture validée : champs `saleForm` (`"tdfn"` ou `"separate_vat"`, nommé d'après la méthode, jamais d'après un taux : renommage A1, 2026-12-17) et `saleHasActivityCode` ; `saleForm` aussi dans les détails de l'audit de l'avoir et du solde (86-4a AC-22) ; `saleVatIncluded` (l'écriture de vente est TVA comprise, 86-4c AC-20) | ajouts |
| Refus neufs des routes neuves (`VAT_ACTIVITY_*`, `VAT_NET_RATE_*`) | ajouts |
| `activityId` facultatif dans `vat` d'une ligne d'écriture (saisie, réponse, `PATCH …/line-attributes`) ; refus `400 VAT_LINE_ACTIVITY_NOT_ALLOWED` et `404 VAT_ACTIVITY_NOT_FOUND` (`details { line, id }` : activité inconnue ou d'une autre société) sur ce seul champ neuf ; `409 VAT_ACTIVITY_IN_USE` aussi pour une activité employée par une ligne (86-3b, décision Q-3-8) | ajouts |
| `POST`, `PUT /journal-entries`, `PATCH …/line-attributes`, `POST /journal-entries/vat-assistant`, acceptation en réconciliation et acceptations des prestataires (`warnings`), `GET /vat-recoding/lines` et aperçu des paires (`check`) : avertissement `VAT_LINE_NOT_SERVED_BY_METHOD` (`{ code, line, group, year }`) sur une ligne `base` d'une année en TDFN ou au taux forfaitaire que le formulaire ne comptera pas (vente sans activité au chiffre 235, à l'option 205 ou sans chiffre) ; l'écriture s'enregistre, aucun refus (86-9, R-10) | ajout |

`docs/api-external.md` suit chaque story serveur (Kesh n'a pas de description OpenAPI). Le serveur MCP n'expose pas ces
routes (rien à vérifier au-delà de la liste des routes exposées, que 86-1b relit).

## Dépendances envers d'autres epics

- **Epic 85 — Les documents codés** (branche `epic/tva-5-documents`, **repris dans la branche** le 2026-12-17, fiche
  d'epic `epic-85-documents-codes.md`) : 86-4a et 86-4b reposent sur les documents codés (articles et factures client
  — 5.2 ; avoirs — 5.3 ; soldes — 5.4 ; factures fournisseur — 5.5) : `vat_code_id` sur les lignes de document, ordre de
  proposition du code, écriture de lignes codées à la validation, `prices_include_vat` recopiée. **Partage tel que
  l'Epic 85 l'a fait** (C-0-13, C-0-15 de son registre) : une date en TDFN ou en taux forfaitaire n'est **ni refusée
  ni codée** — le prédicat unique `service_documents_codes` (`kesh-core`, `vat_lines_documents.rs:203`) la rend
  `NonServi(NetTaxRate | FlatRate)`, les documents gardent l'écriture d'avant, sans code, et l'avertissement
  `VAT_DOCUMENT_NOT_CODED` porte la raison `net_tax_rate` ou `flat_rate` ; 86-4a lève ce cas (variante `ServiParTdfn`,
  retrait des deux raisons, C-0-3) et réemploie le prédicat, `offert_a_la_methode`, le code `SANSIP`, l'autoliquidation
  (`reverseCharge`), la décision de codage des diminutions (`diminutions_tva.rs`, « étape 0 »), le pied de document et
  le formateur de taux (`formatSwissRate`, `format_vat_rate`).
- **Epic 84** : dépôt, gel, rectificatif, concordance annuelle — 86-5a1 et 86-5a2 y branchent la TDFN sans migration (valeurs
  déclarées par 84-1). Les refus de l'Epic 84 et de l'Epic 88 liés aux périodes déposées (`VAT_RETURN_FROZEN`,
  `VAT_PERIOD_FILED`, `VAT_RATE_FROZEN`) restent tels quels dans l'Epic 86 : il ne les retire pas, ne les élargit pas et
  ne s'appuie sur eux pour aucune garantie neuve ; ils deviendront des avertissements à l'epic de suite des périodes
  déposées (décision du décideur TVA, ci-dessous).
- **Epic « Comptabiliser et payer »** (TVA-4.3, #397, branche `epic/tva-4b-comptabiliser`) : il reçoit l'écriture de
  décompte en TDFN et en taux forfaitaire (ex-86-7, C-0-16), sur l'instantané TDFN de 86-5a1.
- **Epic 87 — Contre-prestations reçues** : TDFN et reçu combinés (art. 82 OTVA) restent non servis jusqu'à lui
  (`consideration_not_served`) ; corrections des débiteurs et créanciers au changement de méthode en reçu.
- **Epic 88 (partie « prix TTC », 8.3)** : sans effet sur la TDFN, qui comptabilise toujours TVA comprise ; une
  facture saisie hors TVA en TDFN se comptabilise à son montant TVA comprise (86-4a).

## Story de solde — plafond

**Plafond : 3 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant l'epic).
Le reste s'ouvre en issue (« on trace toujours »). Les issues de limite ouvertes par 86-1b n'entrent pas dans
ce plafond : ce sont des limites de la conception, non des dettes.

## Issues peu coûteuses des modules touchés

Aucune liste relue au kickoff : pas d'accès à GitHub pour ce travail. Demandée au mainteneur dans le message de
début ; si elle arrive, 86-9 en prend une ou deux parmi les P3 et P4 des écrans de TVA (réglages, codes), du
formulaire d'écriture et de la crate `kesh-vat`.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `test-schema/`, `migrations.sha384`, `docs/migrations-idempotence-audit.md` | 86-1a, 86-3b | tout epic à migration (84, 85, 87, 88) ; compteurs recomptés après fusion ; ordre des horodatages contrôlé à l'intégration |
| `crates/kesh-vat/src/` (module neuf `droit.rs`, `checks.rs`) | 86-1a, 86-5a1 | 83 |
| `crates/kesh-core/src/accounting/vat_codes.rs` (`valider_code`), `vat_settings.rs` (constantes lues de `kesh-vat`) | 86-1a (constantes), 86-1b (`valider_code`) | 81 |
| `crates/kesh-core/src/accounting/vat_lines.rs`, `vat_assistant.rs`, `vat_recoding.rs` | 86-3, 86-3b (`LineVat.activity_id`, 26 fichiers de construction) | 81, 82, 85 |
| `crates/kesh-core/src/accounting/vat_form.rs`, `vat_concordance.rs`, `vat_annual.rs`, `vat_returns.rs` | 86-5a1, 86-5a2 | 83, 84 |
| `crates/kesh-api/src/services/formulaire_tva.rs`, `vat_xml.rs`, `concordance_tva.rs`, `concordance_annuelle.rs`, `depots_tva.rs` | 86-5a1, 86-5a2 | 83, 84, « Comptabiliser et payer » |
| `crates/kesh-api/src/routes/vat_codes.rs`, `vat_settings.rs`, routes neuves `vat_activities.rs` | 86-1b | 81 |
| `crates/kesh-db/src/repositories/{invoices,credit_notes,invoice_settlements_write,supplier_invoices}.rs` | 86-4a | **85**, 87 ; 54, 67, 70, 72 |
| `crates/kesh-api/src/routes/admin_backup*`, `crates/kesh-db/src/backup.rs`, `post_restore.rs` | 86-1a, 86-3b | 84, 85, 87, 88 ; 41, #1609 |
| `crates/kesh-api/src/lib.rs` (registres de routes), `audit_route_registry.rs`, `audit_labels.rs` | 86-1b | 82, 83, 84, 85 |
| `frontend/src/routes/(app)/settings/vat/`, `vat-codes/`, `frontend/src/lib/features/vat-settings/`, `vat-codes/`, sélecteur de code (82) | 86-2 | 81, 82 |
| `frontend/src/lib/features/vat-form/`, `vat-returns/` | 86-5b | 83, 84 |
| formulaire d'écriture (`frontend/…/journal-entries/`), formulaires de facture, d'avoir, de facture fournisseur, articles | 86-3, 86-3b, 86-4a, 86-4b | 82, **85**, 88 ; 70, 72 |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | 81 à 88 : un bloc par story, compteur recompté |
| `docs/manual/fr/user-manual.tex` (chapitre TVA), `admin-manual.tex`, `docs/api-external.md` | toutes | 81 à 88 ; PDF régénérés à la release seulement |
| `sprint-status.yaml`, registre des choix | toutes | un bloc par epic |

## Notes de version

*Assemblées par la story 86-9 depuis les « Notes de version » des douze fiches (86-1a, 86-1b, 86-2, 86-3, 86-3b, 86-4a,
86-4b, 86-4c, 86-5a1, 86-5a2, 86-5b, 86-9), dédoublonnées ; le `CHANGELOG.md` s'en écrit à la release. La formule « la
release de l'Epic 86 » se remplace au tag par son numéro.*

**⚠️ Avant la mise à jour**

- ⚠️ **Sauvegarde complète avant la mise à jour** — la base, un `.keshbackup` et le dossier des documents. La release
  porte **deux migrations** de cet epic, de structure seule, non breaking : `20261218000001_vat_activities` (deux tables,
  `vat_activities` et `vat_net_rates`, et la colonne `activity_id` des codes TVA) et
  `20261218000002_journal_line_vat_activity` (colonne `vat_activity_id` des lignes d'écriture) ; aucune ligne réécrite ;
  `kesh_version_min_required` inchangé par elles. Kesh écrit sa propre sauvegarde dans `backup/pre-upgrade/` avant de
  migrer. L'image précédente ne démarre pas sur une base migrée : le retour passe par la sauvegarde d'avant la mise à
  jour. Une sauvegarde d'avant s'importe, sans activité ni taux net.
- ⚠️ **Factures déjà écrites sans code TVA** — jusqu'à la 0.31.0, une facture client ou fournisseur datée d'une année en
  TDFN s'écrivait sans code TVA. La release sert le décompte de cette
  année, mais ne réécrit aucune facture : celles d'avant n'y sont **pas comptées**. L'écran *Décompte TVA* les liste, période
  par période, sans bloquer le dépôt (`uncodedDocuments` à `GET /vat-periods/{year}/{period}/form`, ajout, omis quand il
  est vide). À corriger avant de déposer : repasser en brouillon et revalider une facture ni réglée ni envoyée ; sinon,
  passer l'écriture de régularisation donnée au manuel d'administration, « Passer à la 0.32.0 ».
- ⚠️ **Relancer *Installer le jeu suisse*** (*Paramètres → Codes TVA*) : le code `OPTION` (chiffre 205), resté tel que le
  jeu l'avait posé, y perd la TDFN et le taux forfaitaire (art. 77 al. 3 et 97 al. 3 OTVA).
- ⚠️ **Changements de contrat de l'API** (sous `/api/v1`, sans nouvelle version ; détail dans `docs/api-external.md`) :
  - *Ruptures* :
    1. `GET /vat-periods/{year}/{period}/form`, `…/form/export`, `…/concordance`, `…/xml`, la concordance annuelle et
       `vat-returns` servent une année en TDFN (`200` au lieu de `409 VAT_FORM_UNAVAILABLE`, `method_not_served`, qui ne
       vaut plus que pour le taux forfaitaire) ; en contre-prestations reçues, la TDFN rend `consideration_not_served`. En TDFN, `totals.taxDue` est le chiffre 399 et `totals.inputTax` le
       chiffre 479 (= −415).
    2. Une facture, un avoir, un solde ou une facture fournisseur daté d'une année en TDFN ou au taux forfaitaire
       (contre-prestations convenues) s'écrit TVA comprise, sans ligne de TVA ; une facture fournisseur n'écrit plus
       d'impôt préalable. Les montants à payer ne changent pas.
    3. À la validation d'une facture de ces années : `400 VAT_CODE_REQUIRED` pour une ligne chiffrée sans code ;
       `400 VAT_CODE_NOT_VALID_FOR_METHOD` pour une vente imposable sans activité (`reason: "activity_missing"`), et pour
       un code de vente à option (`reason: "option_not_allowed"`), en contre-prestations convenues ou reçues.
    4. `VAT_DOCUMENT_NOT_CODED` : raisons neuves `sale_method_differs` et `expense_nature_account` ; les raisons
       `net_tax_rate` et `flat_rate` ne sont plus rendues.
    5. `POST` et `PUT /vat-codes` refusent une vente imposable valide en TDFN ou au taux forfaitaire sans activité
       (`400 VALIDATION_ERROR`, champ `activityId`) ; `409 VAT_CODE_IN_USE` couvre aussi le changement d'activité.
    6. `POST /vat-codes/swiss-set` pose `OPTION` pour la seule méthode effective, et rend `codesRestricted`.
    7. En méthode effective, une ligne d'un code d'activité n'est plus comptée comme une vente au taux légal : elle porte
       un avertissement bloquant (`VAT_FORM_LINE_NOT_SERVED_BY_METHOD`).
    8. Le CSV des lignes comptées du décompte gagne une colonne `Activité`, la dernière, dans les deux méthodes ; l'export
       CSV global porte deux tables et deux colonnes de plus.
    9. `POST /vat-returns/{id}/file` rend `409 VAT_RETURN_LINES_NOT_COUNTED` quand le décompte laisse des lignes hors du
       compte sans que Kesh permette de les corriger en l'état : le client renvoie la demande avec
       `acknowledgeLinesNotCounted`. `GET /vat-periods/{year}/{period}/xml` rend le même refus, levé par le paramètre
       `acknowledgeLinesNotCounted=true`. Ce cas était refusé plus tôt (`409 VAT_XML_FORM_NOT_FILEABLE`), sans issue.
    10. `POST` et `PUT /vat-codes` refusent une équivalence neuve vers un code d'un autre genre ou d'une autre juridiction
        (`400 VALIDATION_ERROR`, qui nomme l'équivalence) ; une équivalence déjà portée n'est rejugée que si le genre du
        code change.
  - *Ajouts* : routes `/vat-activities…` (activités, taux nets, codes proposés, parts sur trois années) ; `activityId` sur
    les codes TVA et dans `vat` d'une ligne d'écriture (`400 VAT_LINE_ACTIVITY_NOT_ALLOWED`, `404
    VAT_ACTIVITY_NOT_FOUND`, `409 VAT_ACTIVITY_IN_USE`) ; `suppliesPerActivity`, `contributions[].activityId` et
    `outsideVatAccounts` au formulaire et aux dépôts, `method` et `computedTotals` à la concordance, `rates[]` de
    `list: "suppliesPerActivity"` à `409 VAT_RETURN_STALE` ; `saleForm`, `saleHasActivityCode`, `saleVatIncluded` d'une
    facture ; avertissements `VAT_NET_RATE_MISSING`, `VAT_NET_RATE_METHOD_MISMATCH`, `VAT_NET_RATE_CHANGED_AFTER_FILING`,
    `VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD`, `VAT_NET_RATE_LAPSED`, `VAT_LINE_NOT_SERVED_BY_METHOD` et
    `VAT_FORM_LINE_NOT_SERVED_BY_METHOD`, avec leur raison et le geste (`reason`, `variant`, `origin`, `remedy`,
    `entryId`, `entryNumber`, `amount`, `confirmationRequired`, `turnoverGap`, `obstacles`) ; `linesNotCounted` et
    `linesNotCountedTotals` d'un décompte.

**Ajouté**

- **Le taux de la dette fiscale nette (TDFN), de la saisie au dépôt.** *Paramètres → TVA → Activités* tient les activités
  de la société (numéro de l'AFC, libellé) et, par année, leur taux net (taux propre ou non, date et référence de la
  décision). À la création d'une activité, Kesh propose ses codes TVA ; rien ne se crée sans confirmation.
- **La saisie et les documents en TDFN et au taux forfaitaire** — le code d'activité est proposé partout où un code se
  choisit ; factures, avoirs, soldes et factures fournisseur s'écrivent TVA comprise, sans ligne de TVA, et les écrans le
  disent. La facture remise au client affiche toujours le taux légal.
- **Le décompte en TDFN** — formulaire par activité (chiffre 323), impôt sur les acquisitions (383), corrections (415),
  totaux 399 et 479, concordance, PDF, CSV et fichier XML de l'AFC dès 2025 ; dépôt, rectificatif, concordance annuelle
  et pièces comme en méthode effective.
- **Les parts des activités**, pour information, sur trois années civiles ; en TDFN, Kesh avertit après trois années de
  suite d'un taux propre devenu caduc ou d'une activité qui en demande un. Il n'ajoute, ne retire ni ne modifie jamais un
  taux net. Une ligne d'exportation peut être rattachée à son activité.
- **Une ligne que le décompte ne compte pas est signalée dès la saisie, dit pourquoi, et dit quoi faire** : modifier
  l'écriture, ou repasser la facture en brouillon. Quand Kesh ne permet pas de la corriger en l'état
  (contre-passation, facture réglée ou envoyée, exercice clos), il nomme ce qui l'empêche et, pour une vente, de combien le
  chiffre d'affaires déclaré sera trop bas ; le décompte se dépose, et le fichier XML se produit, sur une confirmation
  tracée au journal d'audit. Le PDF imprime ces lignes. Une correction de l'impôt préalable non comptée ne reçoit aucun
  conseil de chiffre : celle du passage à la TDFN se déclare dans la dernière période en méthode effective.

**Modifié**

- Un taux net changé après un dépôt s'enregistre, avec un avertissement ; le décompte déposé reste tel que déposé.
- Un taux légal n'est plus figé par une ligne d'activité comptée en TDFN.
- Les taux du décompte s'écrivent dans la forme de la langue, sans zéro final : « 8,1 % » en français, « 8.1 % » en
  allemand, en italien et en anglais ; l'API et le CSV gardent le point.
- Kesh ne conseille plus de retirer le code TVA d'une vente, ni « Aucune » pour une vente au rapprochement bancaire et
  aux prestataires de paiement.

**Corrigé**

- L'avoir ou le solde d'une facture déjà comptabilisée TVA comprise n'est plus refusé (`409 SALE_VAT_NOT_FOUND`) : il
  contre-passe la facture telle qu'elle a été écrite.
- Manuel, fiche technique et brochure : la TDFN, les factures codées, le dépôt et la concordance annuelle ne sont plus
  annoncés « à venir » ; le manuel dit en un seul endroit ce que Kesh ne fait pas en TDFN.

**Sécurité** — rien.

**⚠️ Limites**

- Le taux net est annuel : un changement en cours d'année n'est pas pris en charge (#2264).
- Le taux forfaitaire se règle, se saisit et se facture ; son décompte n'est pas servi (#2264).
- Collectivités publiques et fondations : le taux forfaitaire ne leur est pas offert (#2024).
- Changement de méthode : écritures de transition et stocks à passer à la main (#2254).
- L'écriture du décompte en TDFN et au taux forfaitaire se saisit à la main (`409 VAT_SETTLEMENT_METHOD_NOT_SERVED`) :
  l'impôt sur les ventes au débit d'un compte de produits, l'impôt sur les acquisitions au compte de charge de l'achat,
  le tout au crédit du compte au rôle « Décompte TVA », jamais au compte de TVA due (#2258, P2 ; #397, à
  relire : l'epic « Comptabiliser et payer » est livré sans la TDFN).
- Les exportations facturées s'écrivent sans activité et se rattachent après coup (#2264).
- TDFN en contre-prestations reçues : pas encore de formulaire (`409 VAT_FORM_UNAVAILABLE`, `consideration_not_served` ; #2254).
- Pas de fichier XML avant 2025 ; une correction du chiffre 415 n'est plus comptée si l'année repasse en méthode effective ;
  le numéro des lignes « anciens taux (jusqu'au 31.12.2023) » du formulaire de l'AFC n'est pas établi, et ces prestations
  se comptent au chiffre 323.
- Un impôt préalable d'une année effective corrigé dans une année en TDFN, et l'avoir d'une vente à TVA séparée d'une année
  effective, n'entrent à aucun chiffre du décompte TDFN : Kesh ne les compte pas et ne prescrit aucun chiffre. La
  correction due au passage à la TDFN se déclare dans la dernière période en méthode effective (art. 79 al. 3 OTVA) ;
  les autres cas sont à faire vérifier, au besoin par l'AFC (#2254, P2).

## Décisions du mainteneur

- Conception (2026-12-03) et décisions transmises au kickoff : conception générique pour toutes les méthodes, réglées
  par année (effective, TDFN, taux forfaitaires pour les associations), convenu ou reçu, périodicités ; le code TVA est
  copié sur la ligne ; codes et taux distincts ; les décomptes déposés gèlent leurs écritures (Epic 84) ; le XML suit
  eCH-0217 (Epic 83, `simpleTaxRateMethod` pour la TDFN) ; signaler, jamais bloquer, sauf certitude (avertir des 10 %
  et de la caducité, sans bloquer).
- **Décision du décideur TVA sur Q-3-1 (2026-12-17, option (b) resserrée ; droit en vigueur dès le 1.1.2025)** : taux
  net = réglage manuel par activité et par année, d'après l'autorisation de l'AFC (Kesh n'ajoute, ne retire ni
  n'applique jamais un taux de lui-même) ; tableau des parts sur trois années civiles, pour information (base :
  prestations imposables TVA comprise, exportations et prestations exonérées dont le lieu est en Suisse comprises,
  prestations exclues non comprises) ; deux avertissements seulement, sur trois années consécutives (caducité, jugée sur la somme des activités de
  même taux avec garde par majorant, 86-3 C-3-32 ; dépassement régulier), jamais « vous avez le droit » ; plus de limite à deux taux ni de règle des 50 % ; Q-3-3
  confirmée, Q-3-5 : non ; constantes de l'art. 86 confirmées. Détail : 86-3 (section de la décision, Q-3-1) et registre.
- **Décision du décideur TVA sur les périodes déposées (2026-12-17, pour un epic de suite après la release)** :
  `VAT_RETURN_FROZEN`, `VAT_PERIOD_FILED` et `VAT_RATE_FROZEN` deviendront des avertissements informatifs, non
  bloquants ; les écarts d'une période déposée se reprendront au rectificatif, au décompte suivant de la même année
  (option par défaut) ou à la concordance annuelle. **Pour l'Epic 86** : aucune dépendance neuve à ces refus ; un taux
  net modifié après un dépôt n'est jamais refusé pour ce motif — avertissement `VAT_NET_RATE_CHANGED_AFTER_FILING`
  (86-5a2), qui remplace le refus `VAT_NET_RATE_FROZEN` prévu jusque-là ; les refus existants des Epics 84 et 88 restent
  tels quels jusqu'à l'epic de suite. Détail : 86-5a2 et registre (entrée du 2026-12-17).

- **Décisions du décideur TVA sur Q-3-8, Q-3-9, Q-3-10 et les points confirmés (2026-12-17 ; toutes les
  recommandations acceptées)** : une exportation compte à la part de son activité, par un champ « activité » facultatif
  de la ligne d'exportation — **story à part 86-3b**, seconde migration de l'epic ; non renseigné, l'exportation paraît
  à la ligne « exportations non ventilées par activité » et la garde par majorant la compte (Q-3-8) ; le chiffre 225
  entre dans la base (Q-3-9) ; la garde par majorant est gardée, l'avertissement de caducité ne paraît que si elle est
  certaine (Q-3-10) ; confirmés : activité nouvelle, hausse de plus de 25 % et passage à la TDFN hors calcul (rappel au
  manuel), 221 et non-contre-prestations hors base, parts TVA comprise. Détail : 86-3, 86-3b et registre.

- **Formulaire TDFN établi par la recherche du 2026-12-17** (formulaire en ligne de l'AFC, eCH-0217 v2.0.0, XSD ;
  `recherche-formulaire-tdfn.md` hors dépôt) : chiffres 200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 323, 379,
  383, 399, 415, 479, 500, 510, 900, 910 ; une seule ligne 323, détaillée par activité dans Kesh ; le 415 est un
  montant d'impôt qui augmente le montant à payer (500 = 399 − 479), libellé du formulaire (art. 38) ; le 399 existe,
  non transmis au XML ; le numéro des lignes « anciens taux » reste non établi (limite). Détail : 86-5a1 (Q-5a-1,
  Q-5a-2), 86-5b (Q-5b-5, C-5b-3, C-5b-14) et registre.

## Choix du kickoff (orchestrateur)

Reportés au registre `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` : C-0-1 (branche et reprise
des Epics 84 et 85), C-0-2 (une seule migration), C-0-3 (partage avec l'Epic 85), C-0-4 (écriture de décompte et
l'epic « Comptabiliser et payer »), C-0-5 (dix stories), C-0-6 (constantes de droit dans `kesh-vat`), C-0-7 (taux
annuel), C-0-8 (`own_rate`), C-0-9 (codes d'activité proposés), C-0-10 (débiteurs et créanciers), C-0-11 (formulaire
en reçu) ; après les fiches : C-0-12 à C-0-17 (découpage de 86-1 et de 86-4, sortie de 86-7 et de 86-8).
