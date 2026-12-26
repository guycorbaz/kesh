# Modèle de données — baux, loyers et charges

*Version du 2026-12-26, alignée sur les décisions du Project Lead des 25 et 26 décembre 2026. Document de
planification : aucun code, aucune migration. Il sert de référence commune aux trois chantiers du module — baux et
loyers (Epic 80 et sa suite), charges, décompte — dont les fichiers d'epic sont
`epic-80-baux-loyers.md`, `epic-charges-projet.md` et `epic-decompte-projet.md`. Tous les exemples sont inventés.*

Deux étiquettes : **[Lu]** — constaté au code du dépôt (fichier ou fonction cités) ; **[Proposé]** — proposition de ce
document, à confirmer par la fiche de la story qui la porte.

## 0. Écarts au document d'origine

Ce document reprend un premier modèle, écrit hors du dépôt avant les dernières décisions. Il s'en écarte sur les points
suivants, chacun avec sa raison.

| N° | Point | Document d'origine | Ici | Raison |
|---|---|---|---|---|
| E1 | Distinguer les charges de chaque bâtiment | Lien facultatif de l'immeuble vers un **projet**, pour proposer les écritures à rattacher | **Un compte de charges par bâtiment** (`buildings.charges_account_id`) ; aucun lien vers les projets | Décision du Project Lead : les projets ne sont qu'indicatifs et peuvent ne pas être employés ; le décompte ne doit jamais en dépendre. |
| E2 | Prix de référence de l'électricité | Une colonne saisie sur chaque coût de la période | Un **article** désigné par la rubrique, dont les **prix datés** (table `product_prices` de l'Epic 70) portent le prix et sa date d'entrée en vigueur ; le coût n'en garde qu'une copie gelée à la remise | Décision du Project Lead : le prix se configure dans Kesh avec une date d'entrée en vigueur, en réemployant les prix datés des articles. |
| E3 | Plafond de 80 % de la part produite sur place | Conditionnel (« si une production sur place existe ») | **Posé** : taux daté dans le jeu de paramètres, case sur la rubrique ; avis, jamais refus | Décision du Project Lead : la production sur place est un cas à couvrir. |
| E4 | Solde en faveur du locataire | « Paiement ordinaire passé sur le compte de passif » | Remboursement **par virement**, suivi sur le récapitulatif du bail (« à rembourser », puis lien vers l'écriture du virement) | Décision du Project Lead. La forme du suivi est proposée (§ 5.3). |
| E5 | Date d'effet d'une rubrique convenue | Obligatoire, sans règle de valeur | **Par défaut le début du bail** ; une date antérieure au jour de la saisie est admise | Décision du Project Lead. |
| E6 | Compte de produits propre à une rubrique (électricité au compteur) | Colonne facultative sur la rubrique, « dès maintenant » | **Retirée** ; les frais refacturés vont tous au compte du réglage de la société | Décision du Project Lead : pas de compte à part pour l'instant. L'ajouter plus tard est une addition. La valeur `statement_consumption` de la nature de ligne reste dans la liste, qui est publiée dès le premier epic. |
| E7 | Délais de remise et de paiement | Dans le jeu de paramètres seul, gelés à la remise | **Aussi sur l'immeuble** : le jeu propose, l'immeuble porte la valeur | Décision : période et délais vivent sur l'immeuble, le canton propose. |
| E8 | Source et date de vérification | Une par version d'un jeu | **Une par valeur** (colonne `sources`, en JSON) | Décision : chaque valeur porte sa source et sa date de vérification. |
| E9 | Rubriques proposées à un immeuble neuf | Non décrites | Liste portée par le jeu de paramètres (`proposed_items`) | Exigence « adaptable sans recompiler » : les listes sont des données. |
| E10 | Places de parc et dépendances d'un objet | Non décrites | Champ libre `description` sur l'objet | Décision : un bail = un objet, qui peut comprendre une ou plusieurs places de parc, décrites dans l'objet. |
| E11 | Schéma de l'epic des baux | Six tables et deux tables complétées, en un epic | **Deux temps** : ce que le lot des loyers exerce (premier epic), puis les additions (personnes du bail, fiche précédente, réglages des comptes, fenêtre de règlement) | Borne de huit à dix stories et d'une semaine par epic ; une table ne se publie qu'avec le code qui l'éprouve. Découpage **proposé**, à approuver. |
| E12 | Canton de l'immeuble | Colonne dès le premier epic | Colonne ajoutée avec l'epic des charges | Elle ne sert qu'à proposer un jeu de paramètres, qui n'existe pas avant. |
| E13 | L'épreuve sur un parc | Tableaux tirés d'un parc réel, valeurs changées | Un exemple **entièrement inventé** (§ 6) | Dépôt public. |

Les huit questions que le document d'origine posait sont tranchées : coûts en charges, solde au passif sans avoir, un
bail pour un objet, comptes en réglages de la société, rubriques convenues avec l'epic des charges, jeux livrés comme
fichiers d'import, refus du chevauchement, acompte compté pour la période où sa facture commence.

## 1. L'essentiel

1. **Six notions à l'écran, pas davantage** : l'immeuble, l'objet, le bail, la rubrique de charges, la période de
   décompte, le jeu de paramètres. Chacune tient en une phrase (§ 2).
2. **Un bail = un objet.** Jamais plusieurs objets dans un bail : un locataire qui loue un logement et un dépôt a deux
   baux. Un objet peut comprendre des places de parc, décrites dans l'objet. Un objet peut exister sans bail (prêté,
   vide, occupé par le bailleur) : sa part de charges reste au bailleur.
3. **Quatre régimes de charges** : comprises, forfait, acompte, au décompte sans acompte. Le régime est daté avec le
   loyer.
4. **Les coûts restent en charges** ; le décompte crée un produit « frais refacturés ». Seul l'acompte va au bilan, au
   passif. Un solde en faveur du locataire y reste jusqu'à son remboursement par virement ; il n'y a pas d'avoir.
5. **Un compte de charges par bâtiment** distingue les coûts de chaque immeuble. Les projets n'entrent dans aucun
   calcul.
6. **Rien de cantonal dans le code** : délais, période, clé proposée, coefficients mensuels, plafond, mention imprimée
   et rubriques proposées sont des valeurs datées d'un jeu de paramètres, modifiable, exportable et importable.
7. **La migration non publiée `20261224000002_leases.sql` se récrit sur place** (§ 8).

## 2. Les notions, une phrase chacune

Ces phrases sont celles de l'écran : chaque choix du parcours guidé en porte une.

| Notion | Phrase d'écran |
|---|---|
| Immeuble | « Un immeuble réunit les objets qui partagent les mêmes factures de charges. » |
| Objet | « Un objet est ce que vous louez, prêtez ou occupez : appartement, garage, cave, local. Inscrivez aussi les locaux vides ou prêtés. » |
| Bail | « Un bail lie un objet et un locataire entre deux dates. Deux objets, deux baux. » |
| Personnes du bail | « Notez ici les cotitulaires, le conjoint et le garant ; la facture va au seul destinataire. » |
| Montants | « Dès cette date, le locataire paie ce loyer et, en plus, cet acompte ou ce forfait. » |
| Régime « comprises » | « Rien n'est facturé à part : les charges sont dans le loyer. » |
| Régime « forfait » | « Un montant fixe s'ajoute au loyer ; il n'y a pas de décompte. » |
| Régime « acompte » | « Une avance s'ajoute au loyer ; elle est déduite au décompte. » |
| Régime « au décompte » | « Rien ne s'ajoute au loyer ; le locataire paie sa part une fois les frais connus. » |
| Périodicité | « Le loyer se facture d'avance, par mois, trimestre, semestre ou année. » |
| Ordre permanent | « Le locataire paie par ordre permanent : la facture est préparée pour vos livres, elle n'est pas imprimée. » |
| Rubrique | « Une rubrique est une charge que vous partagez entre des objets : chauffage, eau, électricité. » |
| Coche | « Cochez les objets qui profitent de cette charge, même vides ou prêtés. » |
| Clé | « La clé dit comment la charge se partage ; elle doit être celle de vos baux. » |
| Rubrique convenue | « Seules les rubriques que le bail nomme sont facturées au locataire ; le reste demeure à votre charge. » |
| Période de décompte | « Une période réunit les coûts d'un immeuble entre deux dates ; à sa remise, elle devient le décompte. » |
| Jeu de paramètres | « Un jeu propose les délais et les coefficients d'un canton ; vous pouvez tout changer. » |

## 3. Ce que Kesh a déjà, et ce qui en est réemployé

| Existant | État | Emploi |
|---|---|---|
| Contacts | **[Lu]** `contacts`, adresse structurée, langue | Le destinataire de la facture reste `leases.contact_id` ; les autres personnes du bail sont aussi des contacts. |
| Factures et lignes | **[Lu]** `invoices`, `invoice_lines` ; prix unitaire et total de ligne jamais négatifs | Factures de loyer et de décompte ; colonnes de lien sur `invoices`, une nature sur `invoice_lines`. |
| Avoirs | **[Lu]** un avoir annule une facture entière, un seul par facture | Annulation d'une facture de loyer ou de décompte. Pas d'avoir sans facture : le solde en faveur du locataire ne passe pas par là (§ 5.3). |
| Comptes | **[Lu]** `accounts.account_type` (`Asset`, `Liability`, `Revenue`, `Expense`) | Compte du loyer (produit), des acomptes (passif), des frais refacturés (produit), compte de charges du bâtiment (charge). |
| Compte d'une ligne de facture | **[Lu]** refus de tout compte qui n'est pas de produit : fonction commune `revenue_account_rejection` (`kesh-db/src/errors.rs`), appelée par le dépôt des factures et par la fiche de bail | À assouplir pour la seule ligne d'acompte (§ 5.2). |
| Garde d'un compte désigné | **[Lu]** `designation_refusal_in_tx` (`repositories/accounts.rs`) protège le compte du loyer d'un bail | Même garde pour les comptes des réglages et pour le compte de charges d'un bâtiment. |
| Prix datés des articles (Epic 70) | **[Lu]** `product_prices` (`product_id`, `valid_from`, `unit_price DECIMAL(19,4)`, unicité article et date) ; le premier prix vaut aussi avant sa date ; un prix à date passée est réservé à l'administrateur. La table n'existe que sur la branche de l'Epic 70. | **Prix de référence de l'électricité** : un article ordinaire, jamais facturé, dont l'historique des prix porte le prix du produit standard du distributeur et sa date d'entrée en vigueur (§ 4.3). Le loyer, lui, n'est pas un article. |
| Projets | **[Lu]** `projects` ; `project_id` sur les factures et les lignes d'écriture | **Aucun emploi.** Les projets restent indicatifs. |
| Pièces justificatives | Aucune table dans `main` ; l'epic qui les apporte est réservé à un contributeur | Un coût pointe une ligne d'écriture ; la pièce suivra sans changement du modèle. |
| Codes TVA | **[Lu]** `invoice_lines.vat_code_id`, `leases.vat_code_id` | Toute ligne née d'un bail copie le code du bail. Le reste appartient au contributeur de la TVA (§ 5.5). |
| Règlements | **[Lu]** plusieurs par facture ; trop-perçu refusé ; règlement refusé s'il précède la facture de plus d'un jour (code et `CHECK chk_invoices_paid_at_after_date`) | Paiement partiel d'un loyer : rien à ajouter. La fenêtre « du 25 au 5 » demande d'assouplir ce `CHECK` et ce contrôle (§ 4.2). |
| Fichier de paiement (pain.001) | **[Lu]** `payment_batch_items` ne porte que des factures fournisseur | Le remboursement d'un solde n'y entre pas dans la première version (§ 5.3). |
| Journal d'audit | **[Lu]** `audit_log` | Actions neuves : `building.*`, `building_unit.*`, `charge_item.*`, `charge_statement.issued`, `charge_statement.cancelled`, `charge_param_set.imported`. |
| Valeurs datées par société | **[Lu]** `vat_rates` (`valid_from`, `valid_to`) | Précédent pour les jeux de paramètres. |
| Colonne engendrée pour une unicité partielle | **[Lu]** `accounts.singleton_role`, `contacts.client_number_uniq` | « Une facture de loyer par bail et par période » ; « un décompte vivant par immeuble et par période ». |
| Arrondi à cinq centimes | **[Lu]** `company_invoice_settings.round_to_5_centimes` | Vaut pour le loyer au prorata et pour les parts du décompte ; aucune colonne neuve. |

## 4. Les tables

Conventions : `id BIGINT NOT NULL AUTO_INCREMENT` en clé primaire sauf mention, `ENGINE=InnoDB`,
`utf8mb4_unicode_ci`, `created_at DATETIME(3)`, et pour les tables modifiables `updated_at` et `version INT` (verrou
optimiste). Les listes de valeurs sont des `VARCHAR` sous `CHECK`, jamais des `ENUM`.

### 4.1 Premier temps — ce que le lot des loyers exerce (Epic 80)

#### `buildings` — neuve

| Colonne | Type | Règle |
|---|---|---|
| `company_id` | `BIGINT NOT NULL` | clé vers `companies`, `RESTRICT` |
| `name` | `VARCHAR(150) NOT NULL` | non vide ; unique `(company_id, name)` |
| `address` | `VARCHAR(500) NULL` | reprend l'adresse de l'objet de l'ancienne fiche |
| `active` | `BOOLEAN NOT NULL DEFAULT TRUE` | archivage |

#### `building_units` — neuve (l'objet)

| Colonne | Type | Règle |
|---|---|---|
| `building_id` | `BIGINT NOT NULL` | clé vers `buildings`, `RESTRICT` |
| `label` | `VARCHAR(150) NOT NULL` | non vide ; unique `(building_id, label)` ; reprend le libellé de l'objet de l'ancienne fiche |
| `usage` | `VARCHAR(16) NOT NULL DEFAULT 'dwelling'` | `dwelling`, `commercial`, `annex`, `other` ; ne choisit que les textes d'aide |
| `description` | `VARCHAR(500) NULL` | ce que l'objet comprend : places de parc, cave, galetas |
| `floor_area` | `DECIMAL(9,2) NULL` | m², `> 0` |
| `volume` | `DECIMAL(10,2) NULL` | m³, `> 0` ; l'écran aide par « surface × hauteur », sans colonne de hauteur |
| `active` | `BOOLEAN NOT NULL DEFAULT TRUE` | archivage |

Pas de case « chauffé » : la coche de la rubrique « chauffage » dit la même chose.

#### `leases` — table de la story 80-1a, modifiée dans la migration non publiée

| Changement | Colonne | Type et règle |
|---|---|---|
| retirées | `object_label`, `object_address` | passent à l'objet et à l'immeuble |
| ajoutée | `unit_id` | `BIGINT NOT NULL`, clé vers `building_units`, `RESTRICT` |
| ajoutée | `billing_months` | `TINYINT NOT NULL DEFAULT 1`, `CHECK IN (1, 3, 6, 12)` |
| ajoutée | `billing_anchor_month` | `TINYINT NOT NULL DEFAULT 1`, `CHECK BETWEEN 1 AND 12` ; premier mois d'une période |
| ajoutée | `standing_order` | `BOOLEAN NOT NULL DEFAULT FALSE` ; le lot n'imprime pas la facture de ce bail |
| gardées | `contact_id` (destinataire), dates, `fixed_term`, échéance notée, préavis, taux de référence, IPC, garantie, remarque, `rent_account_id`, `vat_code_id`, `active`, `version` | contraintes inchangées |

#### `lease_amounts` — remplace `lease_rents`

| Colonne | Type | Règle |
|---|---|---|
| `lease_id` | `BIGINT NOT NULL` | clé vers `leases`, `RESTRICT` |
| `valid_from` | `DATE NOT NULL` | unique `(lease_id, valid_from)` |
| `rent_amount` | `DECIMAL(19,2) NOT NULL` | `> 0` et `<= 1 000 000 000` |
| `charges_regime` | `VARCHAR(16) NOT NULL DEFAULT 'included'` | `included`, `flat`, `advance`, `statement` |
| `charges_amount` | `DECIMAL(19,2) NULL` | `CHECK` : présent et `> 0` si et seulement si le régime est `flat` ou `advance` |

Le régime est daté avec le loyer : on commence « au décompte, sans acompte » et l'on passe à l'acompte par une ligne
neuve, sans toucher au passé. Les quatre valeurs sont dans la liste dès la première migration ; le serveur n'admet
`flat` et `advance` qu'avec le code qui les facture (§ 4.2).

#### `invoices` — table publiée, colonnes ajoutées

| Colonne | Type | Règle |
|---|---|---|
| `lease_id` | `BIGINT NULL` | clé vers `leases`, `RESTRICT` |
| `lease_kind` | `VARCHAR(16) NULL` | `rent` (facture de période) ou `statement` (facture de décompte) |
| `lease_period_start`, `lease_period_end` | `DATE NULL` | période couverte |
| `lease_rent_key` | `DATE`, engendrée, virtuelle | `lease_period_start` si `lease_kind = 'rent'`, sinon `NULL` ; unique `(lease_id, lease_rent_key)` |
| — | `CHECK` | les quatre colonnes toutes nulles ou toutes posées ; `lease_period_end >= lease_period_start` |

La fiche 80-2a, écrite avant ces décisions, prévoyait trois colonnes et l'unicité `(lease_id, lease_period_start)` : le
modèle y ajoute le genre de facture, sans lequel la facture de décompte heurterait la garde du loyer, et des bornes de
période libres, que demandent le trimestre et le prorata.

#### `invoice_lines` — table publiée, une colonne ajoutée

| Colonne | Type | Règle |
|---|---|---|
| `lease_nature` | `VARCHAR(24) NULL` | `rent`, `advance`, `flat`, `statement_charges`, `statement_balance`, `statement_consumption` ; `CHECK` : nulle si la ligne n'est pas une ligne de prix |

La nature n'est posée que par le serveur (lot, décompte), jamais par la saisie d'une facture. La liste est complète dès
le premier epic, parce qu'elle est publiée avec lui : c'est le point le plus cher à rattraper sur des factures déjà
validées.

### 4.2 Second temps — les additions de la suite de l'epic des baux

Toutes sont des ajouts à des tables publiées par le premier temps, ou des tables neuves : aucune reprise de données.

| Table | Colonnes | Règle |
|---|---|---|
| `lease_parties` — neuve | `lease_id` (`RESTRICT`), `contact_id` (`RESTRICT`), `role` (`tenant`, `spouse`, `guarantor`, `occupant`) | unique `(lease_id, contact_id)` ; aucune répartition du loyer entre personnes : le bailleur n'a qu'une créance |
| `leases` — colonnes ajoutées | `previous_lease_id BIGINT NULL` (clé vers `leases`, `SET NULL`, unique) ; `family_home BOOLEAN NOT NULL DEFAULT FALSE` ; `joint_liability BOOLEAN NULL` | lien à la fiche précédente du même objet ; deux aide-mémoire |
| `company_lease_settings` — neuve, une ligne par société | `company_id` (clé primaire) ; `charges_advance_account_id` (compte de **passif**, contrôle au code) ; `charges_revenue_account_id` (compte de **produit** : forfaits et frais refacturés) ; `prorata_day_basis VARCHAR(8) NOT NULL DEFAULT '30'` (`30` ou `actual`) | clés vers `accounts`, `RESTRICT` ; le mois de trente jours est la valeur par défaut décidée |
| `invoices` — `CHECK` remplacé | `chk_invoices_paid_at_after_date` | un mois de tolérance quand `lease_kind <=> 'rent'`, un jour sinon. `<=>` et non `=` : pour une facture ordinaire, `lease_kind` est vide, `=` rend `NULL`, et un `CHECK` nul **laisse passer** (éprouvé sur MariaDB) |

### 4.3 Tables de l'epic des charges

#### `charge_param_sets` et `charge_param_versions` — neuves

| Table | Colonne | Type | Règle |
|---|---|---|---|
| sets | `company_id` | `BIGINT NOT NULL` | clé vers `companies` |
| sets | `code` | `VARCHAR(16) NOT NULL` | unique `(company_id, code)` |
| sets | `name` | `VARCHAR(100) NOT NULL` | « Fédéral », « Vaud », ou le nom que l'utilisateur donne |
| sets | `canton` | `CHAR(2) NULL` | pour proposer le jeu à un immeuble |
| versions | `set_id` | `BIGINT NOT NULL` | clé vers `charge_param_sets`, `CASCADE` |
| versions | `valid_from` | `DATE NOT NULL` | unique `(set_id, valid_from)` |
| versions | `statement_start_month` | `TINYINT NOT NULL` | 1 à 12 ; proposé à l'immeuble |
| versions | `statement_months` | `TINYINT NOT NULL DEFAULT 12` | 1 à 12 ; proposé à l'immeuble |
| versions | `delivery_months` | `TINYINT NULL` | délai de remise ; vide dans le jeu fédéral |
| versions | `payment_days` | `SMALLINT NULL` | délai de paiement du solde |
| versions | `default_key` | `VARCHAR(16) NOT NULL` | `area` ou `volume` ; proposé à une rubrique neuve |
| versions | `coef_01` … `coef_12` | `DECIMAL(5,2) NULL` | `CHECK` : douze valeurs nulles, ou douze valeurs de somme 100 |
| versions | `local_power_cap_pct` | `DECIMAL(5,2) NULL` | plafond de l'électricité produite sur place, en pour-cent du prix de référence |
| versions | `statement_notice` | `TEXT NULL` | mention imprimée au décompte, modifiable |
| versions | `proposed_items` | `JSON NULL` | rubriques proposées à un immeuble neuf : nom, clé, répartition dans le temps |
| versions | `sources` | `JSON NULL` | par valeur : d'où elle vient, vérifiée quand |

- Les jeux « fédéral » et « Vaud » sont livrés comme **fichiers d'import** embarqués, chargés par le geste « Importer
  un jeu ». Aucune migration n'écrit de données ; l'export et l'import passent par le même chemin ; une release ne
  récrit jamais un jeu que l'utilisateur a modifié. Le jeu « Vaud » est livré **sans ses douze coefficients** tant que
  le tableau officiel n'a pas été lu à la source : l'utilisateur les saisit.
- L'écran dit « proposé », jamais « exigé », et montre pour chaque valeur sa source et sa date de vérification.
- Les colonnes sont typées et non en clé-valeur : un paramètre neuf demande de toute façon du code qui le lise. Le
  format du fichier d'export porte un numéro de version, pour qu'un jeu diffusé se relise après une évolution du
  schéma.
- Pour tout autre canton, l'utilisateur part du jeu fédéral, l'ajuste à ses baux, puis peut l'exporter pour le
  diffuser.

#### `buildings` — colonnes ajoutées par l'epic des charges

| Colonne | Type | Règle |
|---|---|---|
| `canton` | `CHAR(2) NULL` | deux majuscules ; ne sert qu'à proposer un jeu |
| `param_set_id` | `BIGINT NULL` | clé vers `charge_param_sets`, `RESTRICT` |
| `statement_start_month` | `TINYINT NOT NULL DEFAULT 1` | 1 à 12 ; propre à l'immeuble, car la période est contractuelle |
| `statement_months` | `TINYINT NOT NULL DEFAULT 12` | `CHECK BETWEEN 1 AND 12` ; 6 pour le semestriel |
| `delivery_months` | `TINYINT NULL` | délai de remise du décompte, proposé par le jeu |
| `payment_days` | `SMALLINT NULL` | délai de paiement du solde, proposé par le jeu |
| `charges_account_id` | `BIGINT NULL` | clé vers `accounts`, `RESTRICT` ; un compte de **charge** ; unique : un compte ne désigne qu'un bâtiment |

**Le compte de charges du bâtiment.** L'utilisateur passe les factures de chauffage, d'eau et d'électricité d'un
bâtiment sur le compte de ce bâtiment. Quand il réunit les coûts d'une période, Kesh lui **propose** les lignes
d'écriture de ce compte dont la date tombe dans la période et qui ne sont pas encore rattachées ; il choisit la
rubrique de chacune. C'est une proposition, jamais un rattachement d'office, et un coût se saisit aussi sans écriture.
Le décompte ne lit ni les projets ni aucune autre étiquette.

#### `building_charge_items` — neuve (la ligne de la grille)

| Colonne | Type | Règle |
|---|---|---|
| `building_id` | `BIGINT NOT NULL` | clé vers `buildings`, `RESTRICT` |
| `name` | `VARCHAR(100) NOT NULL` | unique `(building_id, name)` |
| `allocation_key` | `VARCHAR(16) NOT NULL` | `area`, `volume`, `weights` (parts fixes saisies), `readings` (relevés de la période) |
| `time_method` | `VARCHAR(24) NOT NULL DEFAULT 'daily'` | `daily` ou `monthly_coefficients` ; sans effet pour `readings` |
| `unit_label` | `VARCHAR(16) NULL` | « kWh », « m³ » pour les relevés |
| `consumption` | `BOOLEAN NOT NULL DEFAULT FALSE` | la rubrique est une consommation propre à l'objet ; sa ligne de facture prend la nature `statement_consumption` |
| `local_production` | `BOOLEAN NOT NULL DEFAULT FALSE` | électricité produite sur place : l'avis de prix se calcule sur le plafond du jeu |
| `reference_product_id` | `BIGINT NULL` | clé vers `products`, `RESTRICT` ; l'article dont les prix datés sont le prix de référence |
| `position`, `active` | `INT`, `BOOLEAN` | ordre, archivage |

Une ligne par rubrique. Les rubriques livrées par les jeux sont le chauffage, l'eau et l'électricité ; l'utilisateur
ajoute les siennes, **frais de gestion du décompte compris**, qui sont une ligne ordinaire au montant saisi.

**Le prix de référence.** L'utilisateur crée un article ordinaire — par exemple « Électricité, produit standard du
distributeur » — et y saisit, à chaque changement de tarif, le prix tout compris du kWh avec sa date d'entrée en
vigueur. La rubrique désigne cet article. Kesh compare le prix du coût saisi au prix en vigueur au premier jour de la
période : au prix de référence lui-même pour une rubrique ordinaire, au prix de référence multiplié par le plafond du
jeu pour une rubrique « produite sur place ». Un dépassement donne un **avis, jamais un refus**. Si un autre prix entre
en vigueur pendant la période, l'aperçu le signale et montre les deux prix ; Kesh ne découpe pas le coût. L'article
n'est jamais facturé. Les droits sur ses prix sont ceux de tout article : un prix à date passée se saisit par
l'administrateur.

#### `charge_item_units` — neuve (la coche)

| Colonne | Type | Règle |
|---|---|---|
| `charge_item_id` | `BIGINT NOT NULL` | clé vers `building_charge_items`, `CASCADE` |
| `unit_id` | `BIGINT NOT NULL` | clé vers `building_units`, `RESTRICT` ; clé primaire `(charge_item_id, unit_id)` |
| `weight` | `DECIMAL(12,4) NULL` | `> 0` ; exigé au code pour la clé `weights` |
| `meter_label` | `VARCHAR(64) NULL` | numéro du compteur de l'objet, imprimé au décompte |
| `meter_check_due` | `DATE NULL` | « vérification du compteur à refaire avant le… » ; avis à l'aperçu quand la date est passée |

#### `lease_charge_items` — neuve (la rubrique convenue)

| Colonne | Type | Règle |
|---|---|---|
| `lease_id` | `BIGINT NOT NULL` | clé vers `leases`, `RESTRICT` |
| `charge_item_id` | `BIGINT NOT NULL` | clé vers `building_charge_items`, `RESTRICT` ; clé primaire `(lease_id, charge_item_id)` |
| `valid_from` | `DATE NOT NULL` | date d'effet de l'accord ; **proposée au début du bail** ; une date antérieure au jour de la saisie est admise ; avant elle, la part reste au bailleur |

Pas de date de fin : retirer une rubrique d'un bail est un cas rare, qui s'écrit au manuel.

#### `charge_statements` — neuve (la période, puis l'en-tête gelé du décompte)

| Colonne | Type | Règle |
|---|---|---|
| `company_id`, `building_id` | `BIGINT NOT NULL` | clés, `RESTRICT` |
| `period_start`, `period_end` | `DATE NOT NULL` | `CHECK` : `period_end >= period_start` et douze mois au plus |
| `status` | `VARCHAR(16) NOT NULL DEFAULT 'draft'` | `draft`, `issued`, `cancelled` |
| `live_key` | `DATE`, engendrée | `period_start` si le statut n'est pas `cancelled` ; unique `(building_id, live_key)` |
| `replaces_statement_id` | `BIGINT NULL` | clé vers `charge_statements`, `SET NULL` |
| `issued_on` | `DATE NULL` | date de remise ; `CHECK` : présente dès que le statut n'est plus `draft` |
| `delivery_deadline`, `payment_days` | `DATE NULL`, `SMALLINT NULL` | gelés à la remise, depuis l'immeuble |
| `notice_text` | `TEXT NULL` | mention gelée |
| `monthly_coefficients` | `JSON NULL` | les douze coefficients employés, gelés |

#### `charge_costs` — neuve (le coût d'une rubrique dans une période)

| Colonne | Type | Règle |
|---|---|---|
| `statement_id` | `BIGINT NOT NULL` | clé vers `charge_statements`, `CASCADE` (un brouillon s'efface avec ses coûts) |
| `charge_item_id` | `BIGINT NOT NULL` | clé vers `building_charge_items`, `RESTRICT` |
| `kind` | `VARCHAR(16) NOT NULL` | `amount` (pièce ou montant saisi) ou `metered` (quantité × prix) |
| `label` | `VARCHAR(255) NOT NULL` | texte imprimé |
| `supplier_name`, `doc_date`, `doc_reference` | `VARCHAR(255)`, `DATE`, `VARCHAR(64)`, `NULL` | copie de ce que le décompte doit montrer |
| `quantity`, `unit_label`, `unit_price` | `DECIMAL(19,4)`, `VARCHAR(16)`, `DECIMAL(19,6)`, `NULL` | exigés pour `metered` (`CHECK`) |
| `index_start`, `index_end` | `DECIMAL(19,4) NULL` | index d'un sous-compteur qui alimente la rubrique |
| `basis_amount`, `basis_quantity` | `DECIMAL(19,2)`, `DECIMAL(19,4)`, `NULL` | la facture d'où vient le prix moyen ; `basis_quantity` est le relevé du compteur d'entrée |
| `reference_price`, `reference_cap_pct` | `DECIMAL(19,6) NULL`, `DECIMAL(5,2) NULL` | **copies gelées à la remise** du prix de référence et du plafond employés ; jamais saisies |
| `amount` | `DECIMAL(19,2) NOT NULL` | `<> 0` ; négatif admis (stock final d'un combustible) |
| `journal_entry_line_id` | `BIGINT NULL` | clé vers `journal_entry_lines`, `SET NULL` ; lien d'information |

Le coût porte sa propre copie du fournisseur, de la date et du montant : effacer l'écriture ne défait pas le décompte,
et une facture annuelle à cheval sur deux périodes se partage en deux coûts.

### 4.4 Tables de l'epic du décompte (le décompte calculé, puis gelé)

| Table | Colonnes | Règle |
|---|---|---|
| `charge_statement_items` — une ligne par rubrique | `statement_id` (`CASCADE`), `charge_item_id` (`RESTRICT`), copies gelées `name`, `allocation_key`, `time_method`, `unit_label` ; `total_cost DECIMAL(19,2)`, `base_total DECIMAL(19,4)`, `unit_value DECIMAL(19,6)`, `landlord_amount DECIMAL(19,2)` | unique `(statement_id, charge_item_id)` |
| `charge_statement_units` — la base de chaque objet coché | `statement_item_id` (`CASCADE`), `unit_id` (`RESTRICT`), `unit_label` et `meter_label` gelés, `base DECIMAL(19,4)`, `unit_amount DECIMAL(19,4)` | unique `(statement_item_id, unit_id)` |
| `charge_statement_shares` — la part de chaque occupant | `statement_unit_id` (`CASCADE`), `lease_id NULL` (`RESTRICT`), `bearer` (`tenant`, `landlord`), `landlord_reason NULL` (`vacant`, `not_agreed`, `regime`), `from_date`, `to_date`, `time_weight DECIMAL(9,4)`, `base DECIMAL(19,4) NULL`, `index_start`, `index_end` (relevé de l'occupant), `amount DECIMAL(19,2)`, `manual BOOLEAN` | `CHECK` : `bearer = 'tenant'` exige un bail ; `manual` = montant saisi, le repli |
| `charge_statement_leases` — le récapitulatif par bail | `statement_id` (`CASCADE`), `lease_id` (`RESTRICT`), `total_share`, `advances_invoiced`, `balance` (`DECIMAL(19,2)`), `invoice_id NULL` (clé vers `invoices`, `RESTRICT`, unique), `allocation_entry_id NULL` (clé vers `journal_entries`, `RESTRICT`), `refund_entry_id NULL` (clé vers `journal_entries`, `SET NULL`) | unique `(statement_id, lease_id)` ; `CHECK balance = total_share - advances_invoiced` |

- **Les relevés se saisissent par occupant de la période** : index de début, index de fin, quantité, dans
  `charge_statement_shares`. La base de l'objet en est la somme. Le relevé de sortie d'un locataire est la ligne de
  l'occupant sortant. Kesh ne lit aucun compteur.
- Le lien **facture ↔ bail ↔ période ↔ décompte** : la facture porte le bail, le genre et la période ; la ligne
  `charge_statement_leases` porte la facture du décompte. Aucune colonne de décompte sur `invoices`.

## 5. Les règles

### 5.1 Les invariants

| N° | Invariant | Tenu par |
|---|---|---|
| I1 | Deux baux d'un même objet ne se chevauchent pas dans le temps. | Le dépôt, sous verrou de l'objet. **Refus**, non simple avis : le calcul des occupants en dépend. Un bail archivé compte encore dès qu'il a une facture de loyer non annulée, brouillon compris (décision du 2026-12-26). Le cas d'un accord entre l'ancien et le nouveau locataire n'est pas traité : une phrase au manuel. |
| I2 | Deux factures de loyer d'un même bail ne couvrent jamais le même jour. | Unicité `(lease_id, lease_rent_key)` en base, et contrôle de chevauchement au dépôt sous verrou du bail. |
| I3 | Une facture de loyer par bail et par période ; une facture de décompte par bail et par décompte. | I2 ; unicité de `charge_statement_leases.invoice_id` et de `(statement_id, lease_id)`. |
| I4 | Une période annulée par un avoir reste « facturée ». | La ligne `invoices` demeure, au statut annulé. |
| I5 | Un changement de périodicité ne prend effet qu'à une limite de la grille. | Le dépôt. |
| I6 | Deux périodes vivantes d'un immeuble ne se chevauchent pas ; une période dure douze mois au plus. | Unicité `(building_id, live_key)`, `CHECK`, contrôle au dépôt. Un trou entre deux périodes est un avis. |
| I7 | La part d'un objet sans bail, d'un bail au forfait ou « charges comprises », ou d'une rubrique non convenue est **calculée, puis laissée au bailleur**. Elle n'est jamais reportée sur les autres. | Le calcul : l'objet reste au dénominateur ; `bearer = 'landlord'` et sa raison. |
| I8 | Somme des parts = coût de la rubrique. | Par construction : les parts des locataires sont arrondies, la part du bailleur est le coût moins leur somme. L'écart d'arrondi va au bailleur. |
| I9 | Un décompte remis est gelé : coûts, bases, clés, coefficients, prix de référence, mention et parts ne changent plus. | Le dépôt refuse toute écriture sur un décompte remis ou annulé. Correction : annulation, puis décompte neuf. |
| I10 | Les acomptes repris sont les acomptes **facturés** : lignes de nature `advance` des factures validées du bail dont la période **commence** dans la période du décompte. | Le calcul. |
| I11 | Une nature de ligne n'existe que sur une facture liée à un bail. | Le dépôt. |
| I12 | La somme des quantités des coûts `metered` tirés d'une même facture ne dépasse pas la quantité de cette facture ; la différence est le reste au bailleur, affiché à l'aperçu. La somme des coûts liés à une ligne d'écriture ne dépasse pas son montant. Un prix ne dépasse pas son prix de référence ou son plafond. | **Avis, jamais refus.** |
| I13 | Une rubrique n'est due par un bail qu'à partir de sa date d'effet. | Le calcul découpe l'occupation à cette date ; la tranche antérieure va au bailleur, raison `not_agreed`. Pour une rubrique aux relevés, elle demande un relevé à cette date. |
| I14 | Le décompte ne dépend d'aucun projet. | Aucune table du module ne porte de `project_id`. |

### 5.2 Le lot des loyers

- Le loyer se facture d'avance, par période de 1, 3, 6 ou 12 mois comptée depuis le mois d'ancrage du bail.
- Le lot se prépare pour tout mois passé, pour le mois courant et au plus pour le mois suivant. Il prend les baux en
  vigueur ce mois-là d'après leurs dates, même terminés depuis. Un bail n'est facturé que le mois où sa période
  commence.
- Une facture de plusieurs mois porte **une ligne par mois** : un changement de loyer en cours de période se règle de
  lui-même.
- La facture est datée du premier jour de la période ; son échéance est ce même jour.
- Le mois d'entrée et le mois de sortie se facturent au prorata, sur un mois de **trente jours**.
- Un bail à **ordre permanent** a sa facture dans les livres ; elle n'est pas imprimée dans le lot.
- Kesh n'emploie pas de référence structurée de paiement. Un paiement reçu **du 25 du mois précédent au 5** se rattache
  à la facture du mois : la tolérance d'un règlement antérieur à la facture passe à un mois pour une facture de loyer.
- Un loyer payé en moins est un paiement partiel : **le reste demeure dû** et n'est jamais proposé en perte.
- Kesh n'écrit aucun courrier : ni lettre de nouvel acompte, ni avis au locataire.

### 5.3 La comptabilité

Comptes : D = débiteurs ; L = loyers (compte du bail) ; P = acomptes de frais accessoires reçus (passif, réglage de
la société) ; R = frais accessoires refacturés (produit, réglage de la société) ; C = compte de charges du bâtiment.

| Régime | Événement | Débit | Crédit |
|---|---|---|---|
| Comprises | Facture du mois, 1 500.– | D 1 500 | L 1 500 |
| Forfait | Facture du mois, 1 650.– | D 1 650 | L 1 500 ; R 150 |
| Acompte | Facture du mois, 1 700.– | D 1 700 | L 1 500 ; **P 200** |
| Acompte | Remise du décompte : part 2 620.–, acomptes facturés 2 400.– | P 2 400 (écriture d'imputation) | R 2 400 |
| Acompte | Facture du solde, 220.– | D 220 | R 220 |
| Acompte | Solde inverse : part 2 220.–, acomptes 2 400.– | P 2 220 | R 2 220 ; 180.– restent en P, dus au locataire |
| Acompte | Remboursement des 180.– **par virement** | P 180 | Banque 180 |
| Au décompte, sans acompte | Facture du décompte, 2 008.50 | D 2 008.50 | R 2 008.50 |
| Tous | Facture du fournisseur | C | Créanciers ou banque — **inchangé** |
| Tous | Part du bailleur | aucune écriture : elle reste en C | |

- Kesh ne touche pas aux écritures de coût. Le produit R compense en fin de période les charges C payées pour les
  locataires. Une période à cheval sur deux exercices demande, si l'on veut un résultat exact, une écriture de fin
  d'année à la main : une phrase au manuel.
- **Le refus à lever.** **[Lu]** Une ligne de facture n'admet qu'un compte de produit (`revenue_account_rejection`),
  alors que l'écriture de vente crédite le compte de chaque ligne sans autre contrôle de nature. **[Proposé]** La
  fonction reçoit la nature attendue : produit partout, passif pour la seule ligne de nature `advance`, que le serveur
  seul peut poser.
- **Une seule ligne de solde.** **[Lu]** Une ligne négative est impossible. La facture de décompte ne montre donc pas
  « part, moins acomptes » : elle porte le solde, et le détail vit sur le décompte imprimé. D'où l'écriture
  d'imputation séparée. Pour une rubrique marquée `consumption`, la facture porte une seconde ligne ; les acomptes
  s'imputent d'abord sur les frais accessoires.
- **Le solde en faveur du locataire.** Ni facture ni avoir : l'écriture d'imputation ne prend au passif que la part
  due, le reste y demeure comme dette envers le locataire, et le décompte imprimé l'annonce. **[Proposé]** Le
  récapitulatif du bail montre « à rembourser : 180.– » ; l'utilisateur fait le virement depuis sa banque, puis
  rattache la sortie bancaire, passée sur le compte P, au récapitulatif (`refund_entry_id`), qui passe à
  « remboursé ». Le fichier de paiement de Kesh ne porte aujourd'hui que des factures fournisseur ; y faire entrer un
  remboursement est une suite possible, non la première version.
- **Variante à étudier avant l'epic du décompte, non vérifiée.** **[Lu]** Un règlement de facture peut passer par un
  compte interne. La facture de décompte pourrait porter les parts entières et les acomptes la régler en partie depuis
  le compte de passif : plus d'écriture d'imputation propre. Il reste à vérifier que le PDF et la QR-facture d'une
  telle facture annoncent le reste dû et non le total.

### 5.4 Les effacements

| Donnée | Règle |
|---|---|
| Bail | Jamais effacé : archivé. |
| Ligne de `lease_amounts` | **Rien n'est figé** (décision du Project Lead du 2026-12-26) : elle se modifie, s'ajoute ou se retire même après facturation. Les montants sont copiés sur la facture, et l'audit garde l'avant et l'après. À revoir avec l'epic du décompte, qui lira le régime daté. |
| Immeuble, objet, rubrique | Effacés s'ils ne sont cités nulle part ; sinon archivés. |
| Coche, rubrique convenue | Libres : un décompte remis a ses propres copies. |
| Brouillon de décompte | Effaçable, avec ses coûts. |
| Décompte remis | Jamais effacé. L'annulation contre-passe l'écriture d'imputation et annule les factures par avoir ; elle suit les refus existants de l'exercice clos et de la période verrouillée. |
| Jeu de paramètres | Librement modifiable : les décomptes remis ont gelé leurs valeurs. |
| Article du prix de référence | Règles ordinaires des articles ; un décompte remis a sa copie du prix. |

### 5.5 La TVA

Les passages de TVA appartiennent au contributeur qui en a la charge : ce modèle ne les dessine pas. Il se borne à ne
rien interdire — toute ligne née d'un bail copie le code du bail, et rien n'empêche un bail soumis à la TVA par
option. Les questions à lui poser sont dans le fichier de chaque epic : la base d'un acompte porté sur un compte de
passif dans le décompte de TVA ; le solde en faveur du locataire d'un bail optionné ; la date qui commande le taux
d'une ligne de mois dans une facture de trimestre ; l'électricité revendue au compteur par un bailleur assujetti.

## 6. Un exemple chiffré (inventé)

Un immeuble, quatre objets, l'année civile 2027. Coefficients mensuels inventés, de somme 100 :
17, 15, 13, 9, 4, 0, 0, 0, 2, 9, 14, 17.

| Objet | m² | m³ | Occupation | Régime |
|---|---|---|---|---|
| Appartement 1 | 80 | 200 | locataire A, toute l'année | au décompte |
| Appartement 2 | 60 | 150 | locataire B jusqu'au 31.3 ; vide en avril ; locataire C dès le 1.5 | B au décompte ; C à l'acompte de 140.– par mois |
| Appartement 3 | 100 | 250 | occupé par le bailleur, sans bail | — |
| Atelier | 50 | — | prêté, sans bail | — |

| Rubrique | Clé | Dans le temps | Objets cochés | Coûts de la période | Total |
|---|---|---|---|---|---|
| Chauffage | volume | coefficients mensuels | appartements 1, 2 et 3 | `amount` : combustible 4 800.00 ; entretien 600.00 | 5 400.00 |
| Électricité du réseau | relevés (kWh) | — | appartements 1 et 2 | `metered` : 4 040 kWh × 0.28 (facture du distributeur : 5 600.00 pour 20 000 kWh) | 1 131.20 |
| Électricité produite sur place | relevés (kWh) | — | appartements 1 et 2 | `metered` : 1 610 kWh × 0.22 | 354.20 |

- L'atelier n'est coché nulle part : il est hors calcul. L'appartement 3 est coché pour le chauffage : sa part reste
  au bailleur.
- Prix de référence : l'article « Électricité, produit standard » porte 0.30 dès le 1.1.2027. Plafond du jeu : 80 %,
  soit 0.24. Le prix de 0.22 passe sans avis ; un prix de 0.25 donnerait l'avis « prix supérieur au plafond ».
- Reste au compteur d'entrée : 20 000 − 4 040 = 15 960 kWh, rattachés à aucune rubrique ; l'aperçu les affiche comme
  reste au bailleur.
- Le locataire A n'a convenu de l'électricité produite sur place qu'au 1.7 : un relevé à cette date sépare 400 kWh
  (au bailleur) de 500 kWh (au locataire).

| Rubrique | Objet | Base | Part de l'objet | Occupant | Poids ou relevé | Part | À la charge de |
|---|---|---|---|---|---|---|---|
| Chauffage, 9.00 par m³ | 1 | 200 m³ | 1 800.00 | locataire A | 100 | 1 800.00 | locataire A |
| | 2 | 150 m³ | 1 350.00 | locataire B, janvier à mars | 45 | 607.50 | locataire B |
| | | | | vide, avril | 9 | 121.50 | bailleur |
| | | | | locataire C, mai à décembre | 46 | 621.00 | locataire C |
| | 3 | 250 m³ | 2 250.00 | sans bail | 100 | 2 250.00 | bailleur |
| Électricité du réseau, 0.28 | 1 | 2 400 kWh | 672.00 | locataire A | 2 400 kWh | 672.00 | locataire A |
| | 2 | 1 640 kWh | 459.20 | locataire B | 500 kWh | 140.00 | locataire B |
| | | | | vide | 40 kWh | 11.20 | bailleur |
| | | | | locataire C | 1 100 kWh | 308.00 | locataire C |
| Électricité produite sur place, 0.22 | 1 | 900 kWh | 198.00 | locataire A, avant le 1.7 | 400 kWh | 88.00 | bailleur (non convenue) |
| | | | | locataire A, dès le 1.7 | 500 kWh | 110.00 | locataire A |
| | 2 | 710 kWh | 156.20 | locataire B | 200 kWh | 44.00 | locataire B |
| | | | | vide | 10 kWh | 2.20 | bailleur |
| | | | | locataire C | 500 kWh | 110.00 | locataire C |

| Bail | Part | Acomptes facturés | Solde | Suite |
|---|---|---|---|---|
| Locataire A | 2 582.00 | 0.00 | 2 582.00 | facture de décompte |
| Locataire B (bail terminé) | 791.50 | 0.00 | 791.50 | facture de décompte, à l'adresse à jour de son contact |
| Locataire C | 1 039.00 | 1 120.00 (8 × 140.–) | −81.00 | écriture d'imputation de 1 039.00 ; 81.00 restent au passif, à rembourser par virement |

Contrôles : chauffage 1 800.00 + 607.50 + 121.50 + 621.00 + 2 250.00 = 5 400.00 ; réseau 672.00 + 140.00 + 11.20 +
308.00 = 1 131.20 ; production 88.00 + 110.00 + 44.00 + 2.20 + 110.00 = 354.20. Part du bailleur : 2 371.50, 11.20 et
90.20. Ces chiffres ont été calculés à la main, non par un programme.

**Ce que l'exemple montre.** La clé « relevés » se distingue de la clé « parts saisies » par un seul point : la base
se saisit par occupant de la période, parce que le locataire sortant a son relevé de sortie et qu'aucun partage dans
le temps ne le retrouve. Pour un décompte semestriel, le poids d'un occupant se rapporte à la somme des coefficients
des mois de la période, non à 100 ; un semestre aux coefficients tous nuls retombe au partage par jour.

## 7. Ce qui est laissé hors du modèle

| Laissé dehors | Pourquoi |
|---|---|
| Plusieurs objets par bail | Décision : deux objets, deux baux. |
| Case « chauffé », hauteur sous plafond | La coche et le volume disent la même chose. |
| Lien de l'immeuble à un projet | Décision : le décompte ne dépend d'aucun projet. |
| Compte de produits propre à l'électricité, compte propre à chaque bail | Décision : pas pour l'instant ; deux réglages de société suffisent. |
| Part fixe et part variable du chauffage, compteurs de chaleur, degrés-jours, coefficients d'étage | N'ont de sens qu'avec des compteurs individuels de chaleur. |
| Séparation calculée du chauffage et de l'eau chaude ; règles d'étalement propres à un canton | Mécanismes cantonaux ; se saisissent à la main comme montant du coût. |
| Méthode des « coûts effectifs » de l'électricité produite sur place | Calcul d'investissement, rare chez un petit bailleur ; le plafond et un prix saisi suffisent, le manuel le dit. |
| Barème des frais de gestion du décompte | Une ligne de coût ordinaire au montant saisi. |
| Lecture automatique des compteurs, registre des index, intervalle de vérification calculé | Les index se saisissent ; la date de vérification est une date saisie. |
| Rythme de facturation propre à une rubrique | Un décompte commun par immeuble ; le semestriel vaut pour l'immeuble entier. |
| Historique daté de la périodicité, des coches et des rubriques convenues | Le décompte remis gèle ce qu'il a employé. |
| Lettres types, intérêt moratoire, calcul des hausses, formule officielle | Kesh n'écrit aucun courrier et ne juge pas de la validité d'un acte. |
| Mention du décompte en plusieurs langues | Un texte par jeu ; cas rare. |
| Avoir sans facture | Le passif couvre le cas (§ 5.3). |
| Chevauchement convenu entre ancien et nouveau locataire | Décision : non traité ; une phrase au manuel. |
| Solde courant par bail, table des taux de référence | Se calculent ou se lisent ailleurs ; aucune table. |

## 8. Les migrations

| Chantier | Migration | Contenu | Nature |
|---|---|---|---|
| Baux, premier temps (Epic 80) | `20261224000002_leases.sql`, **récrite sur place** | `buildings`, `building_units`, `leases`, `lease_amounts` | Création seule. Permis parce qu'elle n'est pas publiée : aucune installation réelle ne la porte. |
| Baux, premier temps (Epic 80) | `<horodatage>_invoice_lease_link.sql` | Colonnes de `invoices` et de `invoice_lines` | Ajouts à des tables publiées ; non breaking. |
| Baux, second temps | une migration par story qui en demande | `lease_parties` et colonnes de `leases` ; `company_lease_settings` ; `CHECK` du règlement remplacé | Ajouts ; le remplacement d'un `CHECK` n'est pas une opération breaking ; SQL de retour à éprouver. |
| Charges | une par story serveur, même release | Tables du § 4.3, colonnes ajoutées à `buildings` | Ajouts seuls ; aucune donnée écrite (jeux livrés par import). |
| Décompte | `<horodatage>_charge_statement_results.sql` | Les quatre tables du § 4.4 | Ajouts seuls. |

- Chaque migration porte sa ligne à `docs/migrations-idempotence-audit.md`, son contrôle des couplages positionnels,
  et l'inscription de ses tables aux absences admises de l'import d'une sauvegarde. Chaque release qui en porte une
  fait monter `b` et exige la sauvegarde complète d'avant la mise à jour.
- **Tout le schéma n'est pas posé d'avance.** Le premier temps pose ce qui coûterait cher à rattraper sur des factures
  déjà validées : le second montant et son régime, la nature de la ligne, le genre de facture, la période avec ses
  bornes, l'objet comme donnée propre. Le reste arrive avec le code qui l'éprouve : une erreur de ce document sur les
  charges ou le décompte se corrige alors avant publication, et non par une migration de plus.
- Ce que la récriture sur place impose aux bases de test et de démonstration est dit dans `epic-80-baux-loyers.md`.

## 9. Ce que ce document n'a pas vérifié

- Le comportement du décompte de TVA devant une base sur un compte de passif (question au contributeur).
- Que MariaDB, dans la version du dépôt, admet une addition de mois dans un `CHECK` de table : à éprouver à la
  première tâche de la story qui pose `charge_statements`.
- Les règles de modification d'un brouillon de facture né du lot, et ce qu'y devient la nature des lignes.
- Le chemin de suppression d'une écriture devant une clé `SET NULL` venue d'une autre table.
- Que le prix d'un article, tel que l'Epic 70 le tient (quatre décimales, sans notion de « tout compris »), convient
  tel quel à un prix du kWh ; et que rien n'oblige un article à pouvoir être facturé.
- Le contenu exact des jeux « fédéral » et « Vaud » : chaque valeur se vérifie à sa source avant d'être livrée.
