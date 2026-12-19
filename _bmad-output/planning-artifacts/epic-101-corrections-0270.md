# Epic 101 — Corrections v0.27.0

*Kickoff rédigé le 2026-12-09 (Sonnet 5.5), planification seulement : aucun code, aucune écriture sur GitHub, aucun courriel.* Branche `epic/101-corrections-0270` (partie de `origin/main`, v0.26.0). Release visée : celle du **18 décembre 2026** (milestone v0.27.0, numéro **provisoire** jusqu'au tag). L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

**Une migration** depuis le 2026-12-11 : `20261212000002_difference_rounding_threshold.sql` (101-9a, une colonne sur `company_invoice_settings`). La release qui porte l'epic est donc une `b`, et la sauvegarde complète d'avant la mise à jour s'écrit en tête de ses notes. Q1 (101-1) est réglée sans colonne.

**Décision de Guy du 2026-12-15** : la 101-7 (solde, #1989 et #1966) part en v0.27.1, avec les 101-5 et 101-6 : sa fiche attend l'entrée de la PR #1997 dans `main`, qui n'a lieu qu'à la coupure. L'epic se clôt pour la v0.27.0 sans story de solde.

**Stories ajoutées le 2026-12-11** (décision de Guy, #2050, P1) : 101-9a (le seuil du compte d'arrondi réglable), 101-9b (l'écart sur une facture seule) et 101-9c (la liste des propositions à écart). La 9a ne part pas sans la 9b ; toutes deux sont closes et fusionnées dans cette branche le 2026-12-14 (gate complet vert de la 9b sur `7aaf2435c`). L'epic compte ainsi onze stories, au-dessus de la borne de huit à dix : c'est déclaré au Project Lead le 2026-12-13. **Décision de Guy du 2026-12-13** : les 101-2 à 101-6 restent dans l'epic pour l'instant ; on réévalue mercredi 16 ou jeudi 17 décembre, avant la coupure.

## But

Dépiler six défauts P2 de comportement, décidés par le Project Lead le 2026-12-09, **par ordre d'impact** : un fichier de paiement que la norme ne valide pas (101-1), trois défauts de l'écran des factures (101-2 à 101-4), puis deux défauts de piste de contrôle (101-5 : journal doublé après une restauration ; 101-6 : action par clé d'API journalisée sans la clé). **Une issue de comportement par story** (§ *Cadence*). Aucun P1 ouvert au tag v0.26.0.

## Stories et issues

| Story | Issue | Nature | Décision | Modules (production) |
|---|---|---|---|---|
| **101-1-pain001-schema-six** | **#1843** (bug, P2) | l'agent du débiteur s'écrit `DbtrAgt/FinInstnId/Othr = NOTPROVIDED`, que le schéma SIX n'admet pas (BICFI, ClrSysMmbId ou LEI) ; le champ est **obligatoire** au schéma. Aucune banque n'est stockée : la piste est le **numéro de clearing lu dans l'IBAN suisse** (`Iban::bank_clearing_number`, `kesh-core`), écrit en `ClrSysMmbId/MmbId`. Une validation XSD (`xmllint`, schéma de `docs/six-references/`) entre aux tests | Project Lead, 2026-12-09 | `kesh-payment` (`pain001/mod.rs`, fixtures de référence, tests), `kesh-db` (lecture du lot : l'IBAN y est déjà, `payment_batches.rs`), `kesh-i18n` si un refus neuf apparaît |
| **101-2-nouvelle-facture-role-consultation** | **#1986** (bug, P2) | bouton *Nouvelle facture* visible au rôle Consultation ; `invoices/new` ouverte à tous ; création réservée côté serveur au Comptable et à l'Administrateur. Attendu : bouton absent, page renvoyée comme les autres pages réservées (voisines #1883, #1884, #1886, #1887, hors story) | idem | `routes/(app)/invoices` (liste, `new`), `kesh-i18n` |
| **101-3-factures-erreur-de-chargement** | **#1987** (bug, P2) | le `catch` de `load()` pose `items = []` : « Aucune facture. » après une panne. Attendu : état d'erreur distinct avec *Réessayer* ; contrôler aussi la liste des factures fournisseurs | idem | `routes/(app)/invoices` (liste), `routes/(app)/supplier-invoices` (liste, contrôle), `kesh-i18n` |
| **101-4-facture-dialogues-ancien-message** | **#1990** (bug, P2) | quatre dialogues de la fiche (*Valider*, *Supprimer*, *Dévalider*, *Refaire le PDF*) gardent l'ancien message d'erreur à la réouverture ; remède : l'effacer **à l'ouverture** de chacun (le dialogue *Créer un avoir* relève de #1878, livrée) | idem | `routes/(app)/invoices/[id]` (fiche, 2339 lignes) |
| **101-5-restauration-journal-audit-doublons** | **#1964** (bug, P2) | restaurer une sauvegarde sur la même installation réinsère les entrées de `audit_log` déjà présentes (l'import garde les locales, puis insère toutes celles de l'archive sans leur `id`). À décider à la fiche : ne pas réinsérer une entrée **strictement identique** (toutes colonnes hors `id`), ou l'écrire seulement au manuel ; la règle de la #376 reste : un import n'efface jamais une entrée. **Touche une sauvegarde : P1 par nature si une entrée se perdait** | Project Lead (la variante) | `kesh-db` (`backup.rs`), manuel d'administration (sauvegarde) |
| **101-6-cle-api-journal-attribution** | **#431** (bug, `technical-debt`, P2) | une action faite par une clé d'API sur une route comptable est journalisée comme celle de son créateur : `actor_type = User`, sans `actor_api_key_id`. Depuis la 35-8a, l'état est inventorié : la garde `audit_acteur_garde.rs` compte **47 sites** de raison `AConvertir` dans **14 dépôts** de `kesh-db` (`invoices`, `supplier_invoices`, `payment_batches`, `accounts`, `contacts`, `products`, `companies::lock_books`…) ; le reste est attribué ou justifié | Project Lead | `kesh-db` (dépôts, `entities/audit_log.rs`), `kesh-api` (routes comptables, `audit.rs`, garde `tests/audit_acteur_garde.rs`, `tests/audit_label_registry.rs`), manuel (traçabilité) |
| *(reprise)* **96-2-versement-prestataire-ecrit-deux-fois** | #1850 (P2) | un versement de prestataire écrit deux fois ; PR #1997 jointe. **Reprise de l'Epic 96** | — | voir sa fiche ; **attend l'Epic 82 de Beat** |
| *(reprise)* **96-3-facture-modification-reponse-perdue** | #1828 (P2) | modification d'une facture dont la réponse se perd. **Reprise de l'Epic 96** | — | voir sa fiche ; **attend l'entrée de l'Epic 70** |
| *(reprise)* **94-3b-frontend-textes-et-avis** | #1202, #1531, #1776, #1778, #1779, #1790, #1829, #1928 | textes et avis du frontend (formulaires). **Reprise de l'Epic 94** | — | voir sa fiche ; **attend les Epics 81 à 83 de Beat** |
| **101-8-recette-montee-ports** | **#1499** (`technical-debt`, P3) | le test de la recette de montée choisit ses ports sans les réserver : deux exécutions simultanées prennent les mêmes. Remède : un verrou `flock` par port, pris dans le shell principal (conception de `49-5-lot-c-reporte-1499.md`) | Project Lead, 2026-12-10 (story dédiée) | outillage : `scripts/tests/recette-montee.test.sh`, `crates/kesh-db/tests/recette_montee_script.rs` (fichier de test), `docs/testing.md`, `docs/ci.md` ; aucun module de production |
| **101-7-solde-dette-epic** | — | story de solde : la dette des Epics 94 et 96 (leurs stories de solde 94-9 et 96-5 sont **retirées**) et celle de l'Epic 101. **Plafond : quatre issues** (décision de Guy, 2026-12-09) | Project Lead | selon la dette |

**En réserve, sans story** (décision de Guy du 2026-12-09) : #465 (l'export de souveraineté lit ses trente tables sans instantané commun), #957 (PDF figés : partie paiement sans texte visible ; la demande est un geste explicite de régénération, à arbitrer), #1450 (réimputation analytique : une trace d'audit par écriture modifiée).

**Passages d'une story à l'autre** : la **94-2-ecran-rapports** passe à l'Epic 92 (rapports) ; les **94-9** et **96-5** sont retirées (`retired`).

**Taille** : sept stories de correction (dont la 101-8, outillage, ajoutée le 2026-12-10), trois reprises conditionnelles et une solde ; huit stories hors reprises. Les trois reprises **ne comptent dans la borne de huit à dix que si leur dépendance est dans `main` à temps** ; sinon elles partent avec la release suivante, et l'epic se clôt sans elles. **La 101-6 est la story à risque de taille** : 47 sites dans 14 dépôts, plus la garde et le manuel. Le signal de la règle de splitting préventif (plus de cinq modules : `kesh-db`, `kesh-api`, tests, manuel, `kesh-i18n`) est **déclaré ici** ; la fiche commence par l'inventaire des sites réellement atteints par une route comptable (la table de la garde dit aussi lesquels sont des dépôts jamais appelés avec une clé) et propose, si le lot dépasse une journée et demie, une story zéro (motif sur deux dépôts pilotes) suivie de stories de déploiement. À arbitrer par le Project Lead (Q2).

## P3/P4 proposés (règle « Tout epic intègre quelques issues peu coûteuses »)

Recherche en lecture seule (`gh issue list --search`, une requête toutes les 2 s) sur les fichiers des stories, les plus anciens d'abord ; ni réservés à un autre epic, ni retenus : #1845, #1830 n'apparaissent dans aucun fichier d'epic ; #1001 est retenue par la 91-3 (sortie de l'Epic 91) ; #1835 figure au fichier de l'Epic 94 (à reconfirmer avant toute reprise).

| Issue | Priorité | Pour la story | Pourquoi | Réserve |
|---|---|---|---|---|
| **#1845** (dévalidation d'une facture d'exercice clos : le message ne propose pas l'avoir) | P4 | **101-4** (même fiche de facture, même `confirmUnvalidate`) | texte seulement, quatre locales ; le manuel le dit déjà | un message propre à la facture : fait toucher `errors.rs` et `kesh-i18n` (deux modules de plus) ; à la fiche |
| **#1830** (pain.001 : une facture sous le demi-centime s'écrit en virement de 0.00) | P4 | **101-1** (même générateur) | exclure la facture du lot avec un motif plutôt qu'écrire un virement nul | **règle métier** (exclure ou refuser) : la règle « sans règle métier changée » l'écarte ; à proposer au Project Lead plutôt qu'à reprendre d'office |

## Ordre

1. **101-1**, première (impact : paiement) ; aucune dépendance, rédigeable et développable dès maintenant.
2. **101-5** et **101-6** : indépendantes des écrans de factures, rédigeables dès maintenant ; **elles recoupent la PR #1997 et l'Epic 70** (voir ci-dessous), donc leur **développement** attend l'entrée de ces deux ensembles dans `main` pour ne pas résoudre deux fois (règle : une fiche dont le code change dans un epic non encore dans `main` se valide après son entrée). La 101-5 d'abord (courte), la 101-6 ensuite.
3. **101-2, 101-3, 101-4** : **après l'entrée de l'Epic 99** (`origin/epic/99-listes-et-contacts`, prête), qui touche `invoices/+page.svelte` et `supplier-invoices/+page.svelte`. La 101-2 et la 101-3 touchent le **même fichier** (la liste) : l'une après l'autre. La 101-4 touche la fiche, fichier distinct, mais recoupe la PR #1997.
4. Reprises (96-2, 96-3, 94-3b) : dès que leur dépendance est dans `main` ; **la dernière** : 101-7.

**Si le 18 décembre ne tient pas**, l'epic se réduit : sortent d'abord les **reprises** (déjà conditionnelles), puis la **101-6** (la plus large, issue ancienne), puis la 101-5, puis les 101-2 à 101-4 (par ordre inverse d'impact : 101-4, 101-3, 101-2). La 101-1 reste jusqu'au bout.

## Fichiers et modules touchés

- `crates/kesh-payment/src/pain001/mod.rs`, `crates/kesh-payment/tests/` (fixtures de référence `pain001_sample.xml`, `pain001_special_chars.xml`, test de validation XSD), `crates/kesh-payment/examples/gen_golden.rs`, `crates/kesh-db/src/repositories/payment_batches.rs` (lecture du lot, si l'agent du débiteur doit s'y lire), `docs/api-external.md` si le fichier change de contenu ;
- `frontend/src/routes/(app)/invoices/+page.svelte` (101-2, 101-3), `invoices/new/+page.svelte` (101-2), `invoices/[id]/+page.svelte` (101-4), `routes/(app)/supplier-invoices/+page.svelte` (101-3, contrôle), `features/invoices/`, `features/supplier-invoices/` ;
- `crates/kesh-db/src/backup.rs` (101-5) ; `crates/kesh-db/src/repositories/*` (101-6), `crates/kesh-db/src/entities/audit_log.rs`, `crates/kesh-api/src/routes/*` (101-6), `crates/kesh-api/tests/audit_acteur_garde.rs`, `audit_label_registry.rs` ;
- catalogues i18n des quatre langues, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`) ;
- manuel utilisateur : `facturation.tex` (101-2 à 101-4), `factures-fournisseurs-et-paiements.tex` (101-1, 101-3), `tracabilite-journal-d-audit.tex` (101-6) ; manuel d'administration : `sauvegarde-et-restauration.tex` (101-5) ; recette visuelle des 101-2 à 101-4 (captures hors dépôt, `kesh-gate-logs/e101/`).

## Migration et contrat de l'API

- **Migration** : `20261212000002_difference_rounding_threshold.sql` (101-9a), non breaking (`ADD COLUMN` avec défaut). La 101-9b et la 101-9c n'en ajoutent pas, d'après leurs fiches.
- **Contrat de l'API** : inchangé a priori. La 101-1 change le **contenu du fichier** pain.001 téléchargé (agent du débiteur) : à dire aux notes de version, non une rupture de l'API. La 101-6 corrige un comportement contraire au contrat documenté (l'attribution par clé) : **annoncée ⚠️ en tête des notes de version, et `b`** si le contrat documenté l'exige, sinon `c` (à lire au guide de l'API à la fiche ; pas de nouvelle version de l'API avant la 1.0).
- **Version** : la migration de la 101-9a fait de la release une `b`.

## Dépendances

- **Dépend de** : l'**Epic 99** pour les 101-2 à 101-4 ; l'entrée dans `main` de la **PR #1997** (Epics 81 à 83 et gels de l'Epic 88, cinq migrations) et de l'**Epic 70** pour le développement des 101-5 et 101-6 ; l'Epic 82 pour la 96-2, l'Epic 70 pour la 96-3, les Epics 81 à 83 pour la 94-3b.
- **Bloque** : rien. La 94-2 passe à l'Epic 92.
- Les fiches des 101-2 à 101-4 se rédigent et se valident **après l'entrée de l'Epic 99** dans la branche de release.

## Recoupements avec les epics ouverts

Méthode : `git diff --name-only origin/main...origin/epic/<N>` pour les Epics 70, 77, 80, 91, 92, 99 et 100 ; pour les Epics 81 à 88 de Beat, la PR #1997 : `gh pr view 1997 --json files` est **plafonné à cent fichiers** (tous sous `_bmad-output/`, donc aveugle sur le code), et la liste complète est lue sur la tête de la PR (`git fetch` de `refs/pull/1997/head`, 641 fichiers hors `_bmad-output/`). **Aucune conduite n'est tranchée ici** : signalé pour l'arbitrage du Project Lead.

| Epic | Fichier commun | Story concernée | Observation |
|---|---|---|---|
| **99** | `invoices/+page.svelte`, `supplier-invoices/+page.svelte`, `i18n-keys.test.ts`, `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `routes/invoices.rs`, `docs/api-external.md` | 101-2, 101-3 | **décision de Guy** : les 101-2 à 101-4 viennent après l'entrée de l'Epic 99 |
| **100** (socle de l'interface, suite) | `invoices/+page.svelte`, `supplier-invoices/+page.svelte`, `i18n-keys.test.ts`, `facturation.tex`, `factures-fournisseurs-et-paiements.tex` | 101-2, 101-3 | la 98-4 (tableau commun) remanie la **même liste** : 101-3 en particulier (état d'erreur d'un tableau commun) peut se **faire absorber** par la 98-4 ; à voir à la fiche, après l'entrée de l'Epic 100 |
| **PR #1997** (Epics 81 à 83, gels de l'Epic 88) | `invoices/[id]/+page.svelte` (+5 lignes), `backup.rs` (+49), `audit_acteur_garde.rs`, `repositories/invoices.rs` (+36), `companies.rs` (+14), `supplier_invoices.rs` (+5), `routes/invoices.rs`, `tracabilite-journal-d-audit.tex`, `facturation.tex`, `factures-fournisseurs-et-paiements.tex`, `i18n-keys.test.ts` ; aussi `lib.rs` et `audit_labels.rs` | 101-4, 101-5, 101-6 | la PR **ne touche pas** `kesh-payment` ni la liste des factures ; elle touche la fiche de la facture, le journal et la sauvegarde. À reconfirmer à l'agent du contributeur (liste ci-dessous) |
| **70** (factures récurrentes) | `backup.rs` (+22 : liste des tables à vider, ajout de `product_prices`), `audit_acteur_garde.rs` (+11), `repositories/products.rs` (+1631), `docs/api-external.md` | 101-5, 101-6 | `backup.rs` : zone distincte (liste des tables, non la fusion de `audit_log`) ; `products.rs` est un dépôt de la 101-6 (sites `AConvertir`) ; la 96-3 en dépend |
| **91** (menus, paramètres) | aucun dans les fichiers de cet epic | — | rien relevé ; la 91-3 retient #1001 (restauration et version de la société) : **même fonction de restauration** que la 101-5, autre aspect |
| **77** (manuels) | aucun | — | rien relevé dans le diff ; **à rejouer à la fiche** : les chapitres `tracabilite-journal-d-audit.tex` et `sauvegarde-et-restauration.tex` sont les cibles de la réécriture en langage clair (la 77 livre au fil des releases) |
| **80** (baux) | aucun | — | rien relevé |
| **92** (rapports) | aucun | — | rien relevé ; reçoit la 94-2 |
| tous | catalogues i18n, manuels, `sprint-status.yaml`, `sitesTotal` | toutes | un bloc chacun ; compteurs à recompter après chaque fusion |

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 101 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #1843, #1986, #1987, #1990, #1964, #431 ; reprises : #1850, #1828, #1202, #1531, #1776, #1778, #1779, #1790, #1829, #1928 ; en réserve : #465, #957, #1450. **Fichiers et modules** : ci-dessus. **Migration** : aucune. **Release visée** : 18 décembre 2026 (v0.27.0, provisoire). **Dépendances** : Epic 99 ; PR #1997 et Epic 70 pour les 101-5 et 101-6 ; reprises suspendues à leurs epics. **À annoncer** à l'agent du contributeur : le contenu du fichier pain.001 change (101-1) ; la 101-6 touche tout dépôt écrivant au journal, la garde `audit_acteur_garde.rs` et ses lignes `AConvertir` ; les fichiers communs de la PR #1997 (fiche de facture, `backup.rs`, `tracabilite-journal-d-audit.tex`, catalogues).

## Liste soumise à l'agent du contributeur

*Texte prêt à envoyer (règle « Le tri d'un epic de corrections lit d'abord les kickoffs des epics réservés et soumet sa liste à l'agent du contributeur »). Objet suggéré : « [Kesh synchro] Epic 101 : début — liste à contrôler ». Rien n'est envoyé par ce fichier.*

> Bonjour,
>
> Kesh ouvre l'Epic 101, « Corrections v0.27.0 » (release visée du 18 décembre 2026, aucune migration prévue). Avant de rédiger les fiches, voici la liste de ses issues et des fichiers qu'elles touchent. Peux-tu nous dire si l'une d'elles recoupe tes Epics 81 à 88, et laquelle devrait attendre ou passer après ton entrée dans `main` ?
>
> **Les six issues, une par story**
>
> 1. #1843 : le fichier de paiement pain.001 ne valide pas contre le schéma SIX (l'agent du débiteur est écrit en « NOTPROVIDED »). Fichiers : `crates/kesh-payment/src/pain001/mod.rs`, ses fixtures et ses tests ; éventuellement la lecture du lot dans `crates/kesh-db/src/repositories/payment_batches.rs`.
> 2. #1986 : le bouton « Nouvelle facture » s'affiche au rôle Consultation. Fichiers : `frontend/src/routes/(app)/invoices/+page.svelte` et `invoices/new/+page.svelte`.
> 3. #1987 : une erreur de chargement des factures s'affiche comme une liste vide. Fichiers : la même page de liste, et le contrôle de la liste des factures fournisseurs.
> 4. #1990 : quatre dialogues de la page d'une facture (Valider, Supprimer, Dévalider, Refaire le PDF) gardent l'ancien message d'erreur à la réouverture. Fichier : `frontend/src/routes/(app)/invoices/[id]/+page.svelte`.
> 5. #1964 : restaurer une sauvegarde sur la même installation répète les entrées du journal d'audit. Fichier : `crates/kesh-db/src/backup.rs`, et le chapitre du manuel sur la sauvegarde.
> 6. #431 : une action faite par une clé d'API est journalisée comme celle de son créateur, sans la clé. Fichiers : les dépôts de `crates/kesh-db/src/repositories/` qui écrivent au journal (une quarantaine de sites inventoriés par `crates/kesh-api/tests/audit_acteur_garde.rs`), `crates/kesh-api/src/routes/`, ce même test de garde, et `tracabilite-journal-d-audit.tex`.
>
> **Repris d'epics livrés, conditionnels à ton entrée dans `main`** : #1850 (versement de prestataire écrit deux fois, ta PR #1997), #1828 (modification d'une facture dont la réponse se perd) et le lot « textes et avis » de l'Epic 94 (#1202, #1531, #1776, #1778, #1779, #1790, #1829, #1928), qui touche les formulaires de facture que tes Epics 81 à 83 modifient. Chacun n'entre dans la v0.27.0 que si ce dont il dépend est dans `main` à temps.
>
> **Ce que nous avons relevé dans ta PR #1997 (Epics 81 à 83 et gels de l'Epic 88)**, lue sur sa tête : elle touche `invoices/[id]/+page.svelte`, `crates/kesh-db/src/backup.rs`, `crates/kesh-api/tests/audit_acteur_garde.rs`, les dépôts `invoices.rs`, `companies.rs` et `supplier_invoices.rs`, `tracabilite-journal-d-audit.tex`, les chapitres `facturation.tex` et `factures-fournisseurs-et-paiements.tex`, les catalogues i18n et `i18n-keys.test.ts`. Elle ne touche ni `kesh-payment` ni la page de liste des factures. Nos stories 4, 5 et 6 se développeront après l'entrée de ta PR, pour ne pas résoudre deux fois.
>
> **Trois questions** : (a) l'une de ces issues recoupe-t-elle un de tes epics en cours ou à venir (82 à 88) au-delà des fichiers cités ? (b) Prévois-tu, dans les Epics 84 à 88, de nouveaux sites écrivant au journal d'audit ou une modification de la fonction de restauration (`backup.rs`) ? (c) Quand ta PR #1997 entre-t-elle dans `main`, d'après ce que tu sais aujourd'hui ?
>
> Merci. Nous ne tranchons rien à ta place : si l'une de ces issues te gêne, dis-le et le Project Lead arbitrera.

## Décompte des issues

- **Issues ouvertes au tag v0.26.0** : **791**, dont **296 bugs** (`bug` ou `known-failure`), **0 P1**. **Objectif de l'epic : six bugs de moins** (#1843, #1986, #1987, #1990, #1964, #431) ; les reprises (#1850, #1828 et les huit issues de la 94-3b) comptent en plus si elles entrent. Un objectif, non une barrière.
- Comptes à refaire à la clôture et à la rétrospective, depuis `gh`, avec leur périmètre (de l'ouverture du tag v0.26.0 au tag de la v0.27.0).

## Questions au Project Lead

- **Q1. Identifiant de la banque du débiteur (101-1).** Aucun BIC n'est stocké ; le schéma exige un des trois. *Option recommandée à la fiche* : le numéro de clearing suisse lu dans l'IBAN (positions 5 à 9), sans migration ; pour un IBAN **non suisse**, il n'existe pas : refuser le lot avec un message, ou écrire l'IBAN sans banque n'est pas permis par le schéma. À trancher : refus du lot pour un débiteur étranger, ou saisie d'un BIC (colonne, donc migration, donc release `b`).
- **Q2. Scission de la 101-6.** Déclarée ci-dessus (plus de cinq modules ; 47 sites). Veux-tu la scission d'office en story zéro et déploiement, ou l'inventaire d'abord à la fiche ?
- **Q3. #1830** (virement de 0.00, P4) : règle métier (exclure la facture du lot, ou refuser le lot). La reprendre dans la 101-1 ?
- **Q4. La 101-5.** La variante est à ta décision : ne pas réinsérer une entrée strictement identique, ou l'écrire au manuel. La règle « les cas rares s'écrivent » ne s'applique pas telle quelle : une restauration sur la même installation est le **cas d'usage normal** d'un retour arrière.

## Change Log

- 2026-12-09 — Kickoff rédigé (Sonnet 5.5) ; sprint-status : bloc `epic-101`, reprises des 96-2, 96-3 et 94-3b déplacées dans le bloc, 94-2 annotée vers l'Epic 92, 94-9 et 96-5 `retired`.

## Décisions du Project Lead (2026-12-10)

- **Q1 (#1843, identifiant de la banque du payeur)** : en discussion — l'orchestrateur a recommandé de corriger #1843 par le numéro de clearing lu dans l'IBAN suisse, et de proposer un BIC facultatif dans une story à part (migration additive). Réponse attendue.
- **Q2 (#431)** : **pas de scission** — « fais tout d'un coup ». La 101-6 garde tous les sites, ceux des Epics 81 à 88 compris une fois la PR #1997 dans `main`. La fiche portera une section « Dérogation règle de splitting » qui cite cette décision.
- **Q3 (#1830)** : non retenue dans la 101-1 ; reste en réserve.
- **Q4 (#1964)** : se corrige dans le code — une entrée du journal d'audit strictement identique n'est pas réinsérée à la restauration.
- **Profils d'import CSV nommant une banque à l'écran** : aucune issue (recommandation acceptée).
