# Epic 80 — Baux et loyers

*Refondu le 2026-12-26 d'après les décisions du Project Lead des 25 et 26 décembre 2026 : le module « baux, loyers et
charges » se fait en trois chantiers — **A** baux et loyers (cet epic et sa suite), **B** charges
(`epic-charges-projet.md`), **C** décompte (`epic-decompte-projet.md`) —, sur le modèle de données
`modele-baux-charges.md`. Cette version remplace le recadrage du 2026-12-05 (une fiche de bail, un lot mensuel, les
charges hors de la fiche), dont l'histoire se lit dans `git log`. Branche `epic/80-baux-loyers`. Issue principale :
**#223** (P2), pour son versant « loyers ».*

**Le découpage décrit ici est une proposition.** Tant que le Project Lead ne l'a pas approuvé, aucune fiche ne
s'écrit, et ni `sprint-status.yaml` ni les fiches existantes ne changent.

**Échéance.** La release visée part vers le **7 janvier 2027** (numéro provisoire 0.30.0). Les loyers de **février
2027** se préparent vers le 20 janvier : c'est la date qui compte pour l'usage. **Repli** : si l'epic n'est pas prêt à
la coupure, la release part sans lui, il entre dans la release suivante, et les factures de février se préparent encore
dans Kesh si celle-ci sort avant le 20 janvier ; sinon elles se font à la main.

## Objet

Tenir dans Kesh les **immeubles**, leurs **objets** et les **baux**, et préparer d'un geste, pour un mois donné, les
brouillons des **factures de loyer** de tous les baux dont une période commence ce mois-là, à relire puis à valider en
lot. Le module est une **aide au petit bailleur** : un parcours guidé, une phrase d'explication par choix, des valeurs
par défaut, un aperçu avant toute écriture. Il vaut pour toute la Suisse : rien de cantonal dans le code.

## Le découpage proposé : A1, puis A2

Le chantier A compte neuf stories neuves, en plus des quatre déjà closes. Il dépasse la borne de huit à dix stories et
ne tient pas dans une semaine. Il se coupe donc en deux epics.

| | **A1 — Epic 80** (ce fichier) | **A2 — suite des baux** (numéro à attribuer) |
|---|---|---|
| Release | 0.30.0 provisoire, vers le 7.1.2027 | la release `b` suivante, visée fin janvier 2027 |
| Contenu | immeubles et objets ; fiche de bail reprise (un bail = un objet, périodicité, ordre permanent, régime daté) ; lot par période ; écran et PDF du lot | fenêtre de règlement du 25 au 5 ; paiement partiel par défaut ; prorata à trente jours ; régimes forfait et acompte avec leurs comptes ; changement de locataire assisté ; personnes du bail |
| Stories | quatre closes, six neuves, solde comprise : **dix** | **huit**, solde comprise |
| Migrations | deux : la migration des baux, récrite sur place ; le lien entre facture et bail | une par story qui en demande, toutes des ajouts |

**Le critère de la coupe.** A1 porte ce qu'il faut pour facturer les loyers de février 2027, et ce qui coûterait une
reprise de données s'il manquait à la première publication : l'objet comme donnée propre, le régime des charges daté
avec le loyer, la période de la facture avec ses bornes, le genre de facture et la nature de chaque ligne. A2 porte ce
qui n'est qu'une **addition** : des tables et des colonnes neuves, que rien n'oblige à publier avant le code qui les
éprouve.

**Ce qui est indispensable pour les loyers de février 2027.**

1. Un bail lié à un objet, avec son loyer daté, sa périodicité et son régime.
2. Le lot du mois, pour le mois courant et le mois suivant : un brouillon par bail, validé en lot.
3. La période sur la facture et dans le message de la QR-facture.
4. Le PDF du lot à imprimer, sans les factures des locataires à ordre permanent.

**Ce qui peut attendre A2, et ce qu'on fait d'ici là.**

| En A2 | D'ici là |
|---|---|
| Règlement daté jusqu'à un mois avant une facture de loyer | Les paiements reçus dès le 25 du mois précédent se rapprochent une fois A2 installé, ou passent par un compte « loyers reçus d'avance ». **C'est le manque qui se sentira le premier**, dès la fin de janvier : A2 commence par lui. |
| Paiement partiel proposé par défaut pour un loyer payé en moins | L'utilisateur choisit lui-même le paiement partiel ; il ne solde pas l'écart en perte. |
| Prorata du mois d'entrée et du mois de sortie | Le lot facture le mois entier ; le brouillon se corrige à la main avant la validation. |
| Régimes « forfait » et « acompte » | La fiche n'offre que « charges comprises » et « au décompte, sans acompte », qui suffisent pour commencer. |
| Changement de locataire assisté | Une date de fin sur l'ancien bail, puis un bail neuf, saisis à la main. |
| Personnes du bail (cotitulaires, conjoint, garant) | Le bail a son seul destinataire ; les autres personnes se notent dans la remarque. |

## Décisions en vigueur

Décisions du Project Lead des 5, 24, 25 et 26 décembre 2026 qui commandent cet epic. Celles du 26 priment.

- **Immeuble → objets.** Un immeuble réunit des objets ; un objet a une surface et un volume. **Un bail = un objet**,
  qui peut comprendre une ou plusieurs places de parc, décrites dans l'objet. **Jamais plusieurs objets dans un bail** :
  un locataire qui loue un logement et un dépôt a deux baux. Un ou plusieurs locataires par bail. Un objet peut exister
  sans bail (prêté, vide).
- **La fiche de bail est l'aide-mémoire du bailleur** : parties, objet, dates, loyer et son historique, échéance notée,
  préavis, taux de référence, garantie, remarque, compte du loyer, code TVA. Le loyer n'est pas un article.
- **Quatre régimes de charges** : comprises, forfait, acompte, au décompte sans acompte. Le Project Lead commence sans
  acompte.
- **Périodicité** de 1, 3, 6 ou 12 mois, payable d'avance.
- **Le lot** se prépare pour tout mois passé, le mois courant et au plus le suivant. Il prend les baux en vigueur ce
  mois-là d'après leurs dates, même terminés depuis. Rien n'entre dans les livres sans la validation.
- **Prorata** d'un mois partiel sur un mois de trente jours.
- **Ordre permanent** : la facture existe dans les livres, elle n'est pas envoyée au locataire.
- **Paiements** reçus du 25 du mois précédent au 5. Pas de référence structurée de paiement.
- **Un loyer payé en moins** laisse un reste dû ; il n'est jamais proposé en perte.
- **Chevauchement de deux baux sur un objet** : refus. Le cas d'un accord entre l'ancien et le nouveau locataire n'est
  pas traité ; le manuel le dit en une phrase.
- **On ne change pas le locataire d'un bail** : un changement de locataire est une date de fin et un bail neuf.
- **Une période annulée par un avoir reste « facturée »** ; on la refait à la main.
- **Le code TVA du bail** se juge à la date du loyer, à la préparation du lot (story 80-1c). Aucun bail du Project Lead
  n'est soumis à la TVA par option, mais rien ne l'interdit.
- **Kesh n'écrit aucun courrier** et ne juge pas de la validité d'un acte.
- **Adaptable sans recompiler** : valeurs, listes et textes qui dépendent d'une règle sont datés et modifiables.

## Stories de l'Epic 80 (A1)

### Closes

| Story | Ce qu'elle a livré | Ce qu'il en reste après la refonte |
|---|---|---|
| **80-1a-fiche-de-bail** | la fiche de bail, serveur : tables, règles et refus, protection du compte du loyer, routes, audit, sauvegarde, import, export | **Tout, sauf la forme de deux tables.** Entité, dépôt, routes, gardes du compte du loyer, audit et sites de sauvegarde restent ; la 80-4b y change l'objet (libellé → objet), l'historique (loyer → montants et régime) et la périodicité. |
| **80-1b-fiche-de-bail-ecran** | la liste, la fiche, l'entrée de menu, le chapitre « Factures récurrentes », l'E2E | Liste, menu et chapitre restent ; le formulaire et les sections du chapitre changent avec la 80-4c. |
| **80-1c-code-tva-du-bail** | le code TVA facultatif du bail et son contrôle | **Telle quelle.** Le code du bail vaut pour toutes ses lignes. |
| **80-1d-baux-a-la-charte** | la mise à la charte du formulaire et de la page | **Telle quelle.** Ses composants servent aux écrans neufs. |

### Neuves

| Story | Objet | Modules | Migration |
|---|---|---|---|
| **80-4a-immeubles-objets-serveur** | immeubles et objets, serveur | **3 ou 4** : `kesh-db`, `kesh-api`, `kesh-i18n`, et `kesh-core` si une règle pure s'y écrit | **la migration des baux, récrite sur place** (première fois) |
| **80-4b-bail-repris-serveur** | fiche de bail reprise, serveur | **5** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `kesh-seed` | **la migration des baux, récrite sur place** (seconde fois) |
| **80-4c-immeubles-objets-bail-ecrans** | écrans des immeubles, des objets et de la fiche de bail reprise | **3** : `frontend/…/buildings` (neuf), `frontend/…/leases`, `kesh-i18n` | non |
| **80-5a-lot-par-periode-serveur** | le lot par période, serveur | **4** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `<horodatage>_invoice_lease_link.sql` |
| **80-5b-lot-ecran-pdf** | écran et PDF du lot | **≤ 4** : `frontend/…/leases`, `kesh-api`, `kesh-i18n`, `kesh-qrbill` si l'assemblage du PDF s'y fait | non |
| **80-3-solde** | dette des stories de l'epic, plafonnée à **6 issues** | selon la dette | non |

Les clés 80-2a, 80-2b et 80-2c de l'ancien découpage ne sont pas réemployées : la fiche 80-2a existe, avec ses deux
passes de validation, et une clé neuve évite de confondre l'ancienne fiche et la nouvelle.

#### 80-4a — Immeubles et objets, serveur

- **Objet.** Tables `buildings` et `building_units` (modèle, § 4.1) ; routes de lecture, création, modification,
  archivage et effacement ; audit ; sauvegarde, import d'une sauvegarde antérieure, export ; guide de l'API.
- **Migration.** `20261224000002_leases.sql` reçoit les deux tables neuves, avant `leases` ; `leases` n'y change pas
  encore.
- **Règles visibles à écrire au manuel.** Le nom d'un immeuble est unique dans la société, le libellé d'un objet unique
  dans son immeuble ; surface et volume sont facultatifs et positifs ; un immeuble ou un objet cité par un bail ne
  s'efface pas, il s'archive ; qui peut créer, modifier, archiver ; l'export et la sauvegarde portent les deux tables.
- **Reprend.** Les patrons de la 80-1a : entité et dépôt, audit, sites de sauvegarde et d'export, liste des tests à
  tenir à jour (compte des tables de l'export, registre des routes, absences admises de l'import).
- **Dépend de.** Rien.

#### 80-4b — Fiche de bail reprise, serveur

- **Objet.** `leases` : le libellé et l'adresse de l'objet cèdent la place à `unit_id` ; `billing_months`,
  `billing_anchor_month`, `standing_order`. `lease_rents` devient `lease_amounts`, avec le régime des charges et son
  montant. Routes et contrat de l'API de la fiche adaptés (l'API des baux n'est pas publiée : aucune rupture à
  annoncer). Données de démonstration reprises : un immeuble, des objets, des baux.
- **Migration.** Seconde récriture de `20261224000002_leases.sql`.
- **Règles visibles à écrire au manuel.** Un bail porte un seul objet ; deux baux d'un même objet ne se chevauchent pas
  (**refus**), et le cas d'un accord entre ancien et nouveau locataire n'est pas traité ; l'objet d'un bail doit être
  actif ; périodicités admises et mois d'ancrage ; régimes offerts (voir la question Q2) ; le régime et le loyer
  changent par une ligne datée, jamais en récrivant le passé ; on ne change pas le locataire d'un bail.
- **Reprend.** De la 80-1a : tout le serveur de la fiche, la garde du compte du loyer, l'audit. De la 80-1c : le code
  TVA et son contrôle, inchangés.
- **Dépend de.** 80-4a.
- **Taille.** Cinq modules, à la limite de la règle de splitting : `kesh-seed` n'y entre que pour les données de
  démonstration. Si la validation recycle, la reprise des données de démonstration sort en story à part.

#### 80-4c — Immeubles, objets et fiche de bail : écrans

- **Objet.** Écran des immeubles et de leurs objets, en parcours guidé ; formulaire du bail repris (choix de l'objet,
  périodicité, ordre permanent, régime et montants datés) ; liste des baux par immeuble et par objet ; recette
  visuelle ; E2E.
- **Règles visibles à écrire au manuel.** Le chapitre « Factures récurrentes » se réécrit autour des trois notions
  (immeuble, objet, bail), chacune avec sa phrase d'écran ; « inscrivez aussi les locaux vides ou prêtés » ; les places
  de parc se décrivent dans l'objet ; deux objets, deux baux ; ce que la fiche ne fait pas (garantie hors des livres,
  adaptation du loyer non calculée, aucun courrier).
- **Reprend.** De la 80-1b : la liste, le menu, le chapitre. De la 80-1d : les composants de la charte. Le sélecteur de
  code TVA du formulaire reste celui du contributeur, sans changement.
- **Dépend de.** 80-4a pour les immeubles ; 80-4b pour le formulaire du bail.
- **Taille.** Deux écrans dans une story : candidate à la coupe si sa validation recycle ; la coupe porterait l'epic à
  onze stories et demanderait l'accord du Project Lead.

#### 80-5a — Le lot par période, serveur

- **Objet.** Préparer, pour un mois, le brouillon de la facture de loyer de chaque bail dont une période commence ce
  mois-là ; état du mois ; validation en lot. Colonnes du lien entre facture et bail, genre de facture, bornes de la
  période, nature de la ligne (modèle, § 4.1).
- **Règles visibles à écrire au manuel.** Mois admis (passés, courant, suivant) ; un bail trimestriel, semestriel ou
  annuel n'est facturé que le mois où sa période commence, et le compte rendu le dit les autres mois ; une facture de
  plusieurs mois porte une ligne par mois ; date et échéance au premier jour de la période ; une période déjà facturée
  ne se refait pas, et le compte rendu la range sous « déjà facturés » ; une période annulée par un avoir reste
  facturée ; un changement de périodicité ne prend effet qu'à une limite de période ; un bail terminé depuis est
  encore facturé pour un mois où il était en vigueur ; code TVA refusé à la date : aucun brouillon, le compte rendu dit
  pourquoi ; locataire sans adresse complète : brouillon préparé, avec un avertissement ; mois d'entrée et de sortie
  facturés entiers, à corriger à la main ; ce qu'on peut modifier sur un brouillon né du lot ; exercice à créer avant
  le lot de son premier mois.
- **Reprend de la fiche 80-2a.** Le jugement du code TVA à la date du loyer, par les fonctions existantes ; le compte
  rendu bail par bail ; le patron des lots (`FailedProposal`) ; le message de la QR-facture ; les décisions du Project
  Lead sur ses questions Q1 à Q11. **Tombent** : une seule ligne par facture, la période d'un mois, l'unicité
  `(lease_id, lease_period_start)` seule, les trois colonnes sans genre de facture. Les deux passes de validation de
  la fiche 80-2a ne valent plus : fiche neuve, boucle neuve.
- **À trancher par la fiche.** Ce qu'on peut modifier sur un brouillon né du lot sans qu'il perde la nature de ses
  lignes. Recommandation : montant et désignation modifiables, lignes ni ajoutées ni retirées.
- **Dépend de.** 80-4b. Question au contributeur de la TVA avant le développement (voir plus bas).

#### 80-5b — Le lot, écran et PDF

- **Objet.** Choix du mois, aperçu des baux concernés, compte rendu, validation en lot, PDF du lot en un seul fichier ;
  recette visuelle ; E2E.
- **Règles visibles à écrire au manuel.** Le PDF du lot ne porte pas la facture d'un bail à ordre permanent, ni celle
  d'un locataire sans adresse complète, et le compte rendu le dit ; les brouillons ne suivent pas les changements
  faits ensuite sur la fiche ; la validation en lot ne prend que des factures de loyer.
- **Reprend.** La ligne 80-2b de l'ancien découpage.
- **Dépend de.** 80-5a et 80-4c.

**Ordre.** 80-4a, puis 80-4b, puis 80-5a, puis 80-5b : c'est le chemin critique, quatre stories qui se suivent. La
80-4c avance en parallèle de la 80-5a, qui ne touche pas l'écran. La 80-3 vient en dernier. Les fiches des 80-4a,
80-4b et 80-5a peuvent s'écrire et se valider ensemble, avant le premier développement.

## La migration non publiée, récrite sur place

`20261224000002_leases.sql` n'est dans aucune version publiée : la récrire est permis, comme l'a fait la 80-1c. Elle
garde son nom et sa date, postérieure aux migrations des epics de la TVA et à celle de l'Epic 70.

**Ce qu'elle devient.** Quatre tables au lieu de deux : `buildings`, `building_units`, `leases` (sans le libellé ni
l'adresse de l'objet, avec `unit_id`, la périodicité et l'ordre permanent), `lease_amounts` (à la place de
`lease_rents`). Création seule, aucune donnée écrite, non breaking.

**Ce que cela impose, à chacune des deux récritures.**

- L'empreinte de `migrations.sha384` se recalcule ; le squash du schéma de test se régénère ; la ligne de
  `docs/migrations-idempotence-audit.md` se met à jour.
- **Toute base persistante qui a déjà appliqué cette migration se recrée** : sqlx refuse de démarrer sur une empreinte
  changée. Cela vaut pour la base de développement, les bases propres à chaque agent, la base de l'E2E, les places de
  gate et toute installation de démonstration montée depuis la branche de l'epic. Les bases éphémères des tests ne
  sont pas touchées.
- Les **données de démonstration** et les **jeux de l'E2E** qui créent un bail créent d'abord un immeuble et un objet.
- Une **sauvegarde** produite par la branche avant la récriture porte `lease_rents` : elle ne s'importe plus. Ce ne
  sont que des pièces d'essai, à jeter.
- Les sites qui nomment les tables se reprennent : absences admises de l'import, tables exportées et leur compte
  affiché, registre d'audit.
- La **recette de montée** n'est pas touchée : elle part de la dernière image publiée, qui ne porte pas cette
  migration.
- **À vérifier avant la première récriture** : qu'aucune installation réelle n'a jamais démarré sur la branche de
  l'epic.

## La période dans la QR-facture

Le message non structuré de la QR-facture porte aujourd'hui le préfixe et le numéro (« Facture F-2027-0001 »). La
facture née d'un bail y ajoute la période, en caractères ASCII :

| Facture | Message | Longueur |
|---|---|---|
| loyer d'un mois | `Facture F-2027-0001, loyer du 01.02.2027 au 28.02.2027` | 54 |
| loyer d'un trimestre | `Facture F-2027-0002, loyer du 01.04.2027 au 30.06.2027` | 54 |

- La formule vit dans les quatre catalogues. Le numéro ne se coupe jamais : si le message dépasse 140 caractères,
  c'est la période qui tombe. Un test borne la plus longue des quatre langues.
- Le rappel d'une telle facture garde son message actuel.
- La période figure aussi dans la désignation de chaque ligne : « Loyer du 01.02.2027 au 28.02.2027 — <objet> ».

## Section de lancement

*Forme fixe du `CLAUDE.md`, § Fusions et fichiers communs, sous l'objet « [Kesh synchro] Epic 80 : début ».*

### Périmètre

Immeubles et objets ; fiche de bail reprise ; lot des factures de loyer par période ; validation en lot ; PDF du lot.
Hors périmètre : tout ce que porte A2 ; la grille des charges, les rubriques convenues au bail et les jeux de
paramètres (chantier B) ; le décompte (chantier C) ; abonnements et cotisations, qui restent à #223 ; l'envoi du lot
par e-mail ; le calcul des adaptations de loyer ; tout courrier.

### Modules et fichiers touchés

| Story | Modules | Fichiers principaux |
|---|---|---|
| 80-4a | `kesh-db`, `kesh-api`, `kesh-i18n`, peut-être `kesh-core` | `kesh-db/migrations/20261224000002_leases.sql`, `migrations.sha384`, `test-schema/`, entité et dépôt des immeubles et des objets (neufs), `backup.rs`, `tests/migrations_upgrade_path.rs` ; `kesh-api/src/routes/` (routes neuves), `lib.rs`, `errors.rs`, `audit_labels.rs`, `exports/global.rs`, `exports/csv_tables.rs` ; catalogues ; `docs/api-external.md`, `docs/migrations-idempotence-audit.md` ; manuel d'administration (sauvegarde, export) |
| 80-4b | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n`, `kesh-seed` | la même migration et ses suites ; `kesh-core/src/leases/` ; `entities/lease.rs`, `repositories/leases.rs`, `backup.rs` ; `kesh-api/src/routes/leases.rs`, `exports/` ; catalogues ; `kesh-seed` ; `docs/api-external.md` |
| 80-4c | `frontend/…/buildings`, `frontend/…/leases`, `kesh-i18n` | `frontend/src/lib/features/buildings/` et sa route (neufs), `features/leases/`, `routes/(app)/leases/`, menu, `frontend/tests/e2e/` ; `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` |
| 80-5a | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | `kesh-core/src/leases/` (grille des périodes, libellés) ; migration neuve, `repositories/invoices.rs`, `repositories/leases.rs`, `backup.rs` ; `kesh-api/src/routes/leases.rs` (lot), `routes/invoice_pdf_service.rs` (message de la QR-facture) ; catalogues ; `docs/api-external.md` |
| 80-5b | `frontend/…/leases`, `kesh-api`, `kesh-i18n`, peut-être `kesh-qrbill` | écran du lot, route du PDF du lot ; manuel |

**Recoupements à surveiller.**

- `crates/kesh-db/src/backup.rs`, `tests/migrations_upgrade_path.rs`, le compte des tables de l'export et les compteurs
  de `docs/migrations-idempotence-audit.md` : toute branche qui porte une migration (Epic 70, epics de la TVA du
  contributeur) ; ils se recomptent après la fusion.
- `crates/kesh-api/src/routes/invoice_pdf_service.rs` : aussi touché hors de l'epic par la story de l'issue #2218.
- `repositories/invoices.rs` et la validation des factures : domaine partagé avec les epics de la TVA ; la 80-5a
  appelle leurs fonctions et ne les modifie pas.
- Le menu (`routes/(app)/+layout.svelte`) : l'epic qui réécrit le menu déplacera les entrées.
- Les manuels : l'Epic 77 les réécrit chapitre par chapitre.

### Migrations

- **`20261224000002_leases.sql`**, récrite sur place par les 80-4a et 80-4b : création de quatre tables, aucune donnée
  écrite.
- **`<horodatage>_invoice_lease_link.sql`** (80-5a) : colonnes ajoutées à `invoices` et à `invoice_lines`, unicité
  d'une facture de loyer par bail et par début de période ; ajouts seuls ; SQL de retour à éprouver. Horodatage fixé à
  la première tâche de la story, postérieur à toute migration de `main` et des branches ouvertes.
- Les deux sont **non breaking** : `kesh_version_min_required` ne change pas. La release fait monter **`b`** ; la
  sauvegarde complète d'avant la mise à jour est obligatoire, écrite en tête des notes de version et au manuel
  d'administration.

### Release visée

**0.30.0**, numéro provisoire jusqu'au tag, vers le 7 janvier 2027, commune avec l'Epic 70 et les Epics 86 et 87 de la
TVA. Coupure proposée : le 5 janvier.

### Dépendances

- **Dépend de** : rien pour le code. L'Epic 70 n'est pas une dépendance de A1 : le loyer n'est pas un article.
- **Bloque** : A2, puis les chantiers B et C, qui partent des tables de cet epic.
- **Voisins** :
  - **Epic 70** (prix datés des articles) : même release ; ses prix datés serviront au prix de référence de
    l'électricité, dans le chantier B ; sa migration précède celle des baux.
  - **Epics 86 et 87** (TVA, contributeur) : même release ; leurs trois migrations gardent leur date et précèdent les
    nôtres. La 80-5a appelle leurs fonctions de jugement d'un code TVA.
  - **Epics 81 à 88** (TVA) : toute question de TVA d'une facture de loyer va au contributeur (voir plus bas).
  - **Epic 77** (manuels) et l'epic du menu.

### Issues

- **#223** (P2) : versant loyers. Elle reste ouverte après l'epic (abonnements et cotisations) ; les commits la citent
  en `refs #223`.
- **#877** : acomptes et décompte des charges. Elle appartient aux chantiers B et C ; A1 n'y touche pas.
- Les issues peu coûteuses des modules touchés se relèvent au lancement, par le Project Lead ; aucune commande `gh` en
  écriture n'a été lancée pour ce fichier.

## Epic A2 — suite des baux (numéro à attribuer) : proposition

Même branche de départ que tout epic : `main`, après l'entrée de l'Epic 80. Release `b`, visée fin janvier 2027.

| Story | Objet | Modules | Migration |
|---|---|---|---|
| A2-1 fenêtre de règlement | une facture de loyer validée admet un règlement daté jusqu'à un mois avant elle ; le rapprochement propose ces factures | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` si un texte d'écran change | **oui** : `CHECK` du règlement remplacé |
| A2-2 paiement partiel par défaut | un loyer payé en moins est proposé en paiement partiel, le reste demeure dû ; la perte n'est jamais la proposition par défaut pour une facture de loyer | `kesh-reconciliation`, `kesh-api`, `frontend/…/reconciliation`, `kesh-i18n` | non |
| A2-3 prorata | mois d'entrée et mois de sortie au prorata, sur un mois de trente jours ; arrondi du réglage existant ; les baux terminés signalés au compte rendu du lot | `kesh-core`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | non |
| A2-4a forfait et acompte, serveur | réglages de la société (compte de passif des acomptes, compte de produit des frais refacturés, base du prorata) ; régimes `flat` et `advance` admis ; ligne d'acompte sur un compte de passif, par une exception bornée à la nature `advance` | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `company_lease_settings` |
| A2-4b forfait et acompte, écrans | réglages, régimes offerts sur la fiche, lignes du lot | `frontend/…/leases`, `frontend/…/settings`, `kesh-i18n` | non |
| A2-5 changement de locataire | un geste : date de fin sur l'ancien bail, bail neuf du même objet relié au précédent, sans reprendre le loyer comme acquis | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `leases.previous_lease_id` |
| A2-6 personnes du bail | cotitulaires, conjoint, garant ; deux aide-mémoire (logement de la famille, solidarité) | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `lease_parties`, deux colonnes de `leases` |
| A2-7 solde | dette de l'epic, plafond à fixer au lancement | selon la dette | non |

- **Ordre.** A2-1 d'abord : c'est le manque qui se sent dès la fin de janvier. Puis A2-2 et A2-3, indépendantes.
  A2-4a attend la réponse du contributeur de la TVA sur l'acompte.
- **Risque.** A2-4a lève un refus qui protège toutes les factures : un compte qui n'est pas de produit sur une ligne.
  L'exception est bornée à une nature que seul le serveur pose ; un test de mutation la tient sur une facture
  ordinaire.
- Les règles visibles de chaque story s'écrivent au manuel, dans sa propre tâche.

## Questions au Project Lead

| N° | Question | Recommandation |
|---|---|---|
| Q1 | Le découpage en A1 (Epic 80, dix stories dont quatre closes) et A2 est-il approuvé ? | Oui. A1 est le plus petit ensemble qui facture février sans schéma à reprendre. |
| Q2 | A1 n'offre-t-il que les régimes « comprises » et « au décompte », le forfait et l'acompte arrivant avec A2 ? | Oui. Les deux autres demandent les comptes de la société, la levée d'un refus qui protège toutes les factures, et une réponse du contributeur de la TVA. Les quatre valeurs sont dans le schéma dès A1. *Variante* : les quatre régimes en A1, soit deux stories de plus et la borne dépassée. |
| Q3 | Le prorata attend-il A2 ? | Oui, sauf si un bail commence ou finit en cours de mois avant la fin de février 2027 ; d'ici là, le brouillon se corrige à la main. |
| Q4 | La fenêtre de règlement « du 25 au 5 » attend-elle A2 ? | Oui, en première story de A2. *Variante* : la remonter en A1, soit onze stories et un risque de plus sur la date. |
| Q5 | Les personnes du bail attendent-elles A2 ? | Oui : c'est une addition, et le destinataire de la facture suffit au lot. |
| Q6 | Un brouillon né du lot se modifie-t-il ? | Montant et désignation seulement ; aucune ligne ajoutée ni retirée, pour que la nature des lignes tienne. |
| Q7 | Si l'Epic 80 n'est pas prêt à la coupure de la 0.30.0, la release part-elle sans lui ? | Oui : il entre dans la release suivante, qui doit alors sortir avant le 20 janvier pour le lot de février. |
| Q8 | Quels numéros pour A2 et pour les epics des chantiers B et C ? | L'attribution revient au Project Lead. |

## Questions au contributeur de la TVA

Les passages de TVA lui appartiennent ; cet epic ne les redessine pas.

1. **Facture de plusieurs mois** (A1, 80-5a). Une facture datée du premier jour d'un trimestre porte une ligne par
   mois. Le taux d'une ligne se juge-t-il à la date de la facture, ou au mois de la ligne ? Que se passe-t-il si un
   taux change en cours de trimestre ?
2. **Acompte sur un compte de passif** (A2-4a). Une ligne de facture codée qui crédite un compte de passif
   entre-t-elle dans la base du décompte de TVA tiré du grand livre ? La TVA de l'acompte se déclare-t-elle bien avec
   sa facture, et l'écriture d'imputation du décompte reste-t-elle sans TVA ?
3. **Solde en faveur du locataire d'un bail optionné** (chantier C). Quelle correction de TVA, et par quel document,
   quand les acomptes facturés dépassent la part due ?
4. **Électricité revendue au compteur** (chantiers B et C). Chez un bailleur assujetti, cette électricité serait
   imposable par nature, même facturée au décompte : faut-il un code propre à la rubrique, distinct du code du bail ?

## Risques pour la date

| Risque | Portée | Parade |
|---|---|---|
| Quatre stories se suivent sur le chemin critique, en une dizaine de jours, validations et revues comprises. | La 0.30.0 part sans l'Epic 80. | Fiches écrites et validées ensemble avant le premier développement ; 80-4c en parallèle ; repli de la question Q7. |
| La migration des baux se récrit deux fois. | Bases persistantes à recréer deux fois ; un oubli donne un refus de démarrage. | Les deux récritures se suivent de près ; la liste des bases à recréer est dans ce fichier. |
| La 80-4b est à cinq modules ; la 80-1a, à cinq modules, avait recyclé. | Boucle de validation longue. | Sortir les données de démonstration au premier recyclage. |
| La fiche du lot se récrit, et ses deux passes de validation ne valent plus. | Une boucle neuve sur la story la plus délicate. | Reprendre telles quelles les décisions déjà prises sur ses onze questions. |
| La réponse du contributeur sur la facture de plusieurs mois tarde. | La 80-5a. | Sans réponse, une facture de plusieurs mois n'est préparée que pour un bail sans code TVA ; à écrire au manuel. |
| Les tables neuves oubliées dans la sauvegarde, l'import ou l'export. | Perte de données : P1. | Chaque story de migration porte ces sites dans ses critères, comme la 80-1a. |
| Deux lots lancés ensemble. | Deux factures pour une période. | Verrou du bail et unicité en base ; test de concurrence. |
| La release porte aussi l'Epic 70 et deux epics de la TVA. | Intégration plus longue ; ordre des migrations. | L'ordre se contrôle sur une base peuplée par la dernière version publiée. |

## À l'intégration

- **Nombre de tables de l'export.** L'Epic 70 et cet epic changent tous deux le compte affiché à l'écran de l'export ;
  la garde compte depuis la liste des tables exportées et rougira sur le texte, qui se corrige sur la branche de
  release.
- **Hors de l'epic, même release** : la story de l'issue #2218 (aucune mention de TVA sur la facture d'une société
  hors inscription). Elle ne dépend d'aucune story de l'epic.
