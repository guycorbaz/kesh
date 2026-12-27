# Story 77-7 : chapitres « Exercices comptables » et « Comptabilité multi-devises » en langage clair (#1507)

Status: done

*Fiche courte du 2026-12-27, branche `docs/77-7-exercices-multi-devises`, partie de la tête de la 77-15 (`0bf5a221d`), remédiation de la
77-15 (`187943dd0`) fusionnée. Aucun code de production, aucune migration, aucune clé i18n, aucun E2E. Seuls les `.tex` se commitent.*

## Motif

Les deux chapitres empilaient les règles dans des paragraphes de plus de cent mots. Le premier décrivait un champ et des gestes qui
n'existent pas ; le second annonçait encore la réévaluation « avec la version qui la livre » et donnait des codes d'API.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/exercices-comptables.tex` | réécrit : dix sections en trois parties |
| `docs/manual/fr/chapitres/utilisateur/comptabilite-multi-devises.tex` | réécrit : dix-sept sections en trois parties |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` | deux lignes de plus à la note des chapitres réécrits |
| `crates/kesh-api/tests/textes_coherents.rs` | G18 : l'exemption de la route du réglage multi-devises sort (elle n'est plus au manuel) ; total 18 → 17 |

Toutes les étiquettes de l'ancien texte sont gardées. Neuves : `sec:creer-exercice`, `sec:controle-releves`, `sec:cloturer-exercice`,
`sec:completer-ouverture`, `sec:corriger-ouverture`, `sec:ouverture-devise`, `sec:multi-devises-sauvegardes`. Marqueurs par chapitre depuis
R001 (R1734 garde son numéro).

## Recoupements

- **`epic/80-baux-loyers`** et **`story/116-6-nom-du-payeur`** ajoutent au chapitre multi-devises le compte du loyer d'un bail
  (`LEASE_ACCOUNT_INVALID`). Ce code n'est pas dans la base : rien n'en est écrit. À la fusion : garder la présente rédaction, et ajouter
  une ligne à la liste « Les comptes que Kesh emploie en CHF », après R036.
- **`essai/0300-tva-41`** ajoute aux exercices un contrôle « pièces à rattacher » et la contre-passation d'une écriture de transition de TVA.
  À la fusion : une ligne de tableau après R022, « neuf contrôles » et « sept autres » à recompter (section *Préparer la clôture*, R013).
- La note de `bienvenue-dans-kesh.tex` entre en conflit avec les deux premières branches : garder les lignes des deux côtés.
- G18 : le total se recompte à toute fusion qui touche `MULTI_SOCIETE_TOTAL`.

## Relevé des règles

Chaque règle a été lue au code de cette base. « api » : `crates/kesh-api/src/`. « dépôt » : `crates/kesh-db/src/repositories/`.
« ftl » : `crates/kesh-i18n/locales/fr-CH/messages.ftl`. « app » : `frontend/src/routes/(app)/`. « feat » : `frontend/src/lib/features/`.

### Exercices comptables

| Règle | Contenu | Preuve |
|---|---|---|
| R001, R002 | Seul le nom change ; pas de suppression | dépôt `fiscal_years.rs:626` (`update_name`) ; aucune route ni requête de suppression : api `lib.rs:1182-1190` |
| R003 | Lecture par tous ; mutations par le Comptable et l'Administrateur | api `lib.rs:1486, 1764` (lecture, routes de tout rôle) ; `lib.rs:736, 1181-1191, 1482` (création, nom, clôture : `require_comptable_role`) ; app `settings/fiscal-years/+page.svelte:106, 451, 554, 567` |
| R012 | Panneau ouvert à tous | api `lib.rs:1774` (routes de tout rôle) ; app `settings/fiscal-years/+page.svelte:528` (sans condition de rôle) |
| R050 | Avertissement vu de tous | app `settings/fiscal-years/+page.svelte:476` (sans condition de rôle) |
| R041 | Rapports et exports d'un exercice clôturé | api `routes/reports.rs`, `routes/exports.rs` : aucun ne lit le statut de l'exercice pour refuser |
| R049 | Écriture de nouveau modifiable | dépôt `fiscal_years.rs:1686-1688` (statut remis à `Open`) ; `journal_entries.rs:1855, 1939` : la garde lit le statut du moment |
| R005, R006 | Durée libre, trous admis | dépôt `fiscal_years.rs:347-470` : ni borne de durée ni contrôle de suite |
| R007 à R009 | Nom, dates, chevauchement | dépôt `fiscal_years.rs:356, 387, 396` ; feat `fiscal-years/fiscal-years.helpers.ts:16, 27` |
| R010, R011 | Exercice clôturé ou mono-devise postérieur | dépôt `fiscal_years.rs:412, 433` |
| R013 à R022 | Neuf contrôles, deux bloquants | dépôt `closing_checks.rs:12-27` (tableau K1 à K9) ; clôture : `fiscal_years.rs:1538, 1570` |
| R023 | Vingt noms au plus, décompte complet | dépôt `closing_checks.rs:96-98, 467, 984` |
| R024 | Pièces importées sans borne d'exercice | dépôt `closing_checks.rs:84` |
| R029 à R038 | Relevés de fin d'exercice | dépôt `closing_checks.rs:110, 174` ; textes : ftl:1281-1431 |
| R043 | Contrôles illisibles : clôture possible | ftl:1421 ; feat `fiscal-years/FiscalYearChecks.svelte` |
| R044, R045 | Refus de clôture | dépôt `fiscal_years.rs:1538, 1570` |
| R046 à R048 | Réouverture : Administrateur, jamais une clé, motif ≤ 500, du plus récent au plus ancien | api `routes/fiscal_years.rs:541-548` ; dépôt `fiscal_years.rs:257, 1673, 1683` |
| R080 | Icônes d'une ligne | app `settings/fiscal-years/+page.svelte:528-611` (infobulle fixe sur deux icônes seulement) |
| R081, R082 | Reprise antérieure, dates du premier exercice | api `routes/opening_balances.rs:392-457` (date du premier exercice) ; dépôt `fiscal_years.rs:347-470` |
| R083 | Aperçu de la réévaluation dans le panneau | feat `fiscal-years/FiscalYearChecks.svelte:198, 370, 395-398` (contrôle en attention), `fiscal-years/RevaluationPanel.svelte:191-197, 523-533` (écrit au premier clic) ; app `settings/fiscal-years/+page.svelte:834` |
| R051 à R053 | Exercice clôturé postérieur : refus, boutons refusés au clic, date d'une annulation | dépôt `journal_entries.rs:58-65`, `settlement_cancellation.rs:51-59` (`OriginDate`), `:75-94` (refus au clic), `supplier_invoices.rs:3621-3629` ; feat `journal-entries/next-year-reversal.ts:38-50`, `fiscal-years/fiscal-years.helpers.ts:86` ; app `journal-entries/[id]/+page.svelte:737, 796` |
| R055 à R060 | Grille, montants, report | feat `opening-balances/opening-balances-totals.ts:46, 54, 93` |
| R062 à R065 | Refus de la génération | api `routes/opening_balances.rs:392-457, 569` |
| R066 à R073 | Complément : comptes, date, contrepartie, refus | dépôt `opening_complement.rs:73-117, 263-292, 298, 565-588` |
| R074 à R079 | Corriger l'ouverture | dépôt `opening_complement.rs:364, 565` ; api `routes/opening_balances.rs:276, 448` |

### Comptabilité multi-devises

| Règle | Contenu | Preuve |
|---|---|---|
| R001, R003 à R005 | Définitif ; trois comptes ; exercices ouverts ; audit | dépôt `companies.rs:1026-1140` (`:1053` irréversible, `:1137` audit) ; feat `settings/CurrencySettingsSection.svelte:143-145` |
| R002, R008 | Administrateur, jamais une clé | api `lib.rs:577, 723` ; `docs/api-external.md:2161` |
| R006 | Réinitialisation | dépôt `companies.rs:236-248` |
| R007 | Garde de départ | app `settings/+page.svelte:921` ; feat `settings/CurrencySettingsSection.svelte:125` |
| R009 et conseils | Aucun compte prêt | `crates/kesh-core/assets/charts/pme.json:3, 63, 75-78` ; de même pour les deux autres plans |
| R010 à R012, R016 | Comptes admis | dépôt `accounts.rs:3077-3118` (`fx_account_rejection`) |
| R014 | Seul le compte changé est contrôlé | dépôt `companies.rs:1026-1230` |
| R017, R018 | Compte désigné protégé | dépôt `accounts.rs:1099-1112, 2407, 2650, 3449, 3522, 3583` ; ftl:1470-1472 |
| R019 à R022 | Mode des exercices | dépôt `fiscal_years.rs:347-470` (`:433`) ; `journal_entry_fx.rs:91` |
| R023, R028 | Verrou de la devise | dépôt `accounts.rs:1121` ; ftl:4670 |
| R025 | Monnaies retirées | `crates/kesh-core/src/currency.rs:15-19, 95-119` |
| R027, R031 | Rôle et devise | dépôt `accounts.rs:1147-1172` ; `refuse_foreign_currency_accounts_in_tx`, `:3650` |
| R029 | Compte lié à un prestataire | dépôt `accounts.rs:1131-1138, 3907` ; ftl:1468 |
| R030, R033 à R038 | Comptes employés en CHF | dépôt `accounts.rs:3929` (`currency_use_site_in_tx`) |
| R032 | Sous-compte d'un compte de bilan en devise | dépôt `accounts.rs:3859-3880` ; ftl:1466 |
| R039 à R045 | Comptes propres | dépôt `accounts.rs:3982` ; feat `accounts/fx-accounts.ts`, `accounts/AccountCurrencyFields.svelte` ; ftl:4671-4678 |
| R046, R048 à R054 | Tableau des cours | feat `exchange-rates/ExchangeRatesScreen.svelte:118-121, 192, 434, 595` ; `exchange-rates-grid.ts:225-280` ; ftl:4761-4802 |
| R047 | Droits | api `lib.rs:778-796` ; feat `exchange-rates/exchange-rates-access.ts` |
| R055 à R060, R064, R065 | Mentions et flèche | feat `exchange-rates/exchange-rates-grid.ts:87-170` |
| R061, R062, R067 | Copie automatique | dépôt `exchange_rates.rs:548-590, 959-1025` ; audit de la saisie : api `routes/exchange_rates.rs:863, 871, 941` |
| R068 à R070 | Bornes, conflit, avant 2000 | feat `exchange-rates-grid.ts:71` ; ftl:4798, 4799 ; api `routes/exchange_rates.rs:316-345` (`lire_jour_borne`) |
| R071 à R079 | Genres | `crates/kesh-core/src/exchange_rates/mod.rs:219-236` ; dépôt `fiscal_years.rs:712-842` ; ftl:4827-4831 |
| R080 à R084, R090 | Récupération automatique | api `exchange_rates/mod.rs:59-72, 99-127, 212, 373-420` |
| R086 à R088 | Limites, quart d'heure | feat `exchange-rates-grid.ts:287-294` ; api `exchange_rates/recuperation.rs:48, 185, 222` |
| R091 à R095 | Correction de l'AFC | feat `exchange-rates/ExchangeRateNoticesBanner.svelte:6-24` ; api `routes/exchange_rates.rs:1141-1168` ; ftl:4833 |
| R096 à R098 | Écriture à l'ancien cours | dépôt `journal_entry_fx.rs:191-204, 239-250` ; feat `journal-entries/JournalEntryForm.svelte:1822-1831` |
| R099, R100, R104 | Cours proposé | feat `journal-entries/rate-lookup.ts:48-113` ; `fx-lines.ts:302` |
| R101, R110 à R113 | Calcul et bornes | feat `journal-entries/fx.ts:24-37, 86, 110, 153` |
| R102, R103 | Source, flèche | feat `journal-entries/fx-lines.ts:327-352` |
| R106 à R108 | Changement de compte | feat `journal-entries/fx-lines.ts:270` |
| R109, R114 | Une devise, sauf ouverture | dépôt `journal_entry_fx.rs:48-54, 115` ; `journal_entries.rs:578` |
| R115 à R119 | Différence de change | feat `journal-entries/JournalEntryForm.svelte:909, 1026, 1977-1985` ; ftl:4896-4903 |
| R120 à R125 | Assistant TVA en devise | feat `journal-entries/VatAssistant.svelte:349, 599, 676` ; `vat-assistant.ts:342` ; `JournalEntryForm.svelte:1988` |
| R126 | Droits du bouton | app `journal-entries/+page.svelte:455` |
| R132 | Aucun lien gardé | `crates/kesh-db/test-schema/0001_schema_squash.sql`, table `journal_entries` : aucune colonne ne relie les deux écritures ; dépôt `journal_entry_conversions.rs:315-400` |
| R142 | Conversions d'un prestataire non comparées | dépôt `journal_entry_conversions.rs:404-407, 790-799` (`guard` à `None`) |
| R128 à R131, R133 à R137 | Conversion | feat `journal-entries/conversion.ts:72-80, 161-214` ; dépôt `journal_entry_conversions.rs:315, 349` ; ftl:4857-4890 |
| R139 à R141, R143 | Doublon, réponse perdue | dépôt `journal_entry_conversions.rs:107-118, 338-378` ; ftl:5033-5046 |
| R147 | Liste illisible : aucun cours proposé | app `settings/opening-balances/+page.svelte:290-302, 1095` |
| R144 à R146, R148 | Ouverture en devise | feat `opening-balances/opening-fx.ts:51-93` ; ftl:4919-4934 |
| R149 à R153, R155, R156 | Réévaluation | dépôt `fx_revaluation.rs:20, 84, 109, 357, 552, 735-842` |
| R154, R165, R169 | Ce qui bloque la clôture | dépôt `fx_revaluation.rs:100-108, 462-515` ; `fiscal_years.rs:1570` |
| R157 | Garde de départ | feat `fiscal-years/RevaluationPanel.svelte:233` |
| R158 à R164 | Cours de clôture | dépôt `fx_revaluation.rs:149, 872` ; feat `fiscal-years/revaluation.helpers.ts:119-160, 265-277` ; ftl:1381-1396 |
| R167 | Réévaluation non modifiable, mais supprimable | dépôt `journal_entries.rs:2844-2849` (hors de la garde que la suppression partage) ; ftl:1497 |
| R171 | Contenu de la sauvegarde | `crates/kesh-db/src/backup.rs:110-144` (`exchange_rates`, `accounts`, `fiscal_years`, `companies`), tables entières ; api `admin_backup/import.rs:176-182` |
| R172 | Valeurs de l'AFC non sauvegardées | `crates/kesh-db/src/backup.rs:1407-1412` ; mention : feat `exchange-rates/exchange-rates-grid.ts:119-120` |
| R173 | Sauvegarde d'avant le multi-devises | `crates/kesh-db/src/backup.rs:181-242` ; colonnes à défaut mono-devise : `crates/kesh-db/migrations/20261114000001_multi_currency_settings.sql` |
| R174 | Export | api `exports/csv_tables.rs:222-225, 283-300, 328-330, 446-448, 998-1002` ; `exports/global.rs:189, 596` |
| R013, R168, R170 | Conséquences des règles précédentes | — |

## Retiré ou corrigé

- **Inexistant** : le champ « Type Standard/Court/Long/Décalé » d'un exercice ; le champ se nomme *Nom*, non « Libellé ».
- **Faux** : « sélectionner l'exercice, puis Clôturer » ; c'est une icône de la ligne.
- **Faux** : « ce manuel décrira la réévaluation avec la version qui la livre » ; elle est livrée, et décrite dans le chapitre.
- Codes d'erreur et procédure d'API : retirés. Les codes et la route sont au guide de l'API. Seule la recette de la connexion par session
  (reprendre `accessToken`, l'envoyer en `Bearer`) n'y est pas en toutes lettres : voir le compte rendu.
- Répétitions de l'exercice mono-devise, de la réévaluation non modifiable et des doublons d'écriture.

## Ajouté

- R029 : la devise d'un compte lié au solde d'un prestataire ne change pas, même sans écriture (absent de l'ancien texte).
- Deux exemples chiffrés, aux données inventées : une dépense en dollars, une réévaluation en euros.

## Constat hors périmètre

L'écran des cours dit d'une case antérieure à 2000 : « Il reste saisissable » (ftl:4814). Le serveur refuse cette saisie
(api `routes/exchange_rates.rs:316-345`). Le manuel dit ce que fait le serveur (R070) ; le texte d'écran reste à corriger.

## Notes de version

Manuel utilisateur : « Exercices comptables » et « Comptabilité multi-devises » réécrits en langage clair ; descriptions fausses corrigées.

## Dev Agent Record

Mesures de `scripts/langage-clair.py`, sur `0bf5a221d` puis sur la branche :

| Chapitre | Phrases trop longues | Mots par phrase | Plus longue |
|---|---|---|---|
| Exercices | 62 → 0 | 24.4 → 9.5 | 98 → 25 |
| Multi-devises | 97 → 0 | 24.3 → 9.8 | 105 → 25 |

Contrôles : `glossaire` et `structure` à 0 erreur sur les deux chapitres ; compilation sans référence indéfinie ; pages des deux chapitres
relues dans le PDF. `textes_coherents` : 81 passed; 0 failed avant la revue (`kesh-gate-logs/77-7-textes.log`) ; repassée après la remédiation, voir
le Change Log.

## Change Log

- 2026-12-27 : relevé au code, réécriture, contrôles.
- 2026-12-27, passe 1 de revue (Sonnet, complète) : 0/0/2/7. Les neuf prémisses ont été relues au code et sont exactes. M1 : les icônes
  n'ont pas toutes une infobulle, elles sont décrites (R080). M2 : la reprise antérieure au premier exercice est rétablie (R081, R082).
  L1 à L6 corrigés, L6 avec R083 ; L7 : la capture absente est retirée. Preuves complétées pour R003, R012, R041, R049, R050, R132, R142,
  R147, R167 et R171 à R174 : toutes se prouvent, aucune affirmation retirée. `textes_coherents` : 81 passed; 0 failed (`kesh-gate-logs/77-7-textes-p1.log`).
- 2026-12-27, passe 2 de revue (Opus, ciblée sur `f696c6c4b`) : 0/0/1/5. Les six prémisses ont été relues au code et sont exactes. M1 :
  « Le panneau ne fait que lire » était faux, *Réévaluer* y passe des écritures sans confirmation (concept, R022, R083). L1 à L5 corrigés
  (R096, R081, R080, R052, preuves). Aucune promesse voisine sur ce panneau dans les autres chapitres, l'aide, le guide de l'API ni le
  site (`grep`). `textes_coherents` : 81 passed; 0 failed (`kesh-gate-logs/77-7-textes-p2.log`).
- 2026-12-27, passe 3 courte (Sonnet, `675ea4033`) : 0/0/0/1, corrigé (R081 : « la veille du premier exercice », sans trou entre les deux).
  Revue terminée : 0/0/2/7, 0/0/1/5, 0/0/0/1 ; Sonnet, Opus, Sonnet.
