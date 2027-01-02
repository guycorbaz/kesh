# Epic 80 — Baux et loyers

> **Release des loyers : la 0.34.0** (décision du Project Lead du 2026-12-29). La 0.33.0 est une autre version, sans migration. Cette ligne remplace, pour les loyers, tout numéro cité plus bas ; les textes destinés à l'utilisateur annoncent la 0.34.0.

> **Numéros de version décalés le 2026-12-27** (décision du Project Lead). La release du 29 décembre devient la **0.30.0** (un comportement de l'API y change, #2302), la TVA et l'Epic 41 la **0.31.0**, les loyers la **0.32.0**, la release consacrée aux bugs la **0.33.0**, les Epics 72 et 62 et la file d'envoi (#1815) la **0.34.0**. Ce fichier, le registre et les fiches citent les anciens numéros : lire chacun avec cette correspondance. À l'intégration, tout texte destiné à l'utilisateur (manuels, guide de l'API, notes) qui annonce les loyers prend la 0.32.0.

*Refondu le 2026-12-26 d'après les décisions du Project Lead des 25 et 26 décembre 2026 : le module « baux, loyers et
charges » se fait en trois chantiers — **A** baux et loyers (cet epic et sa suite), **B** charges
(`epic-charges-projet.md`), **C** décompte (`epic-decompte-projet.md`) —, sur le modèle de données
`modele-baux-charges.md`. Cette version remplace le recadrage du 2026-12-05 (une fiche de bail, un lot mensuel, les
charges hors de la fiche), dont l'histoire se lit dans `git log`. Branche `epic/80-baux-loyers`. Issue principale :
**#223** (P2), pour son versant « loyers ».*

**Le découpage est approuvé** par le Project Lead le 2026-12-26, avec deux changements : les baux se livrent **d'un seul
coup**, Epics 80 et 116 ensemble, dans **une seule release**. Les fiches peuvent s'écrire.

**Échéance.** Release **0.31.0** (numéro provisoire). Décision du Project Lead du 2026-12-26, qui remplace celle d'une
release commune : la **0.30.0** devient une release de **TVA seule** (Epics 86 et 87) ; les baux
partent dans la suivante. L'estimation du 15 au 18 janvier valait pour la release commune : la date de la 0.31.0 est à
fixer. **La coupure se repousse si les baux ne sont pas prêts** : la release ne part pas sans eux. Le lot sait préparer un
mois passé : les loyers de janvier se facturent après la mise à jour.

**Conséquence.** Le code des Epics 86 et 87 sera dans `main` **avant la fin des baux** : la branche d'epic le reprend dès la
publication de la 0.30.0 (§ *À l'intégration*).

## Objet

Tenir dans Kesh les **immeubles**, leurs **objets** et les **baux**, et préparer d'un geste, pour un mois donné, les
brouillons des **factures de loyer** de tous les baux dont une période commence ce mois-là, à relire puis à valider en
lot. Le module est une **aide au petit bailleur** : un parcours guidé, une phrase d'explication par choix, des valeurs
par défaut, un aperçu avant toute écriture. Il vaut pour toute la Suisse : rien de cantonal dans le code.

## Le découpage : deux epics, une release, puis la suite

| | **Epic 80** (ce fichier) | **Epic 116** (numéro provisoire) | **Epic 117** (numéro provisoire) |
|---|---|---|---|
| Release | 0.31.0 | 0.31.0, la même | la release `b` suivante, sans tarder |
| Contenu | immeubles et objets ; fiche de bail reprise (un bail = un objet, périodicité, ordre permanent, régime daté) ; lot par période ; écran et PDF du lot ; menu « Loyers et baux » | règlement admis dès le 25 du mois précédent ; paiement partiel par défaut ; personnes du bail (plusieurs locataires) | acompte et forfait d'abord ; puis prorata et changement de locataire assisté ; historique des loyers et suivi des envois |
| Stories | quatre closes, dix neuves, solde comprise : **quatorze** | **sept**, solde comprise | **cinq** au tableau, solde comprise, plus les ajouts décidés le 2026-12-26 : dix à douze, à découper au lancement |

**Quatorze stories** : la borne de dix est dépassée par décision du Project Lead du 2026-12-26, qui a accepté la coupe de la
80-5a, puis celle de la 80-4c, puis a demandé le menu « Loyers et baux » (80-6), et a partagé la 80-5b en deux (80-5b
et 80-5c).

Les deux premiers epics ne se livrent pas l'un sans l'autre. Ils restent séparés pour que chacun garde sa taille et sa
boucle de revue.

**D'ici à l'Epic 117.**

| En Epic 117 | D'ici là |
|---|---|
| Régimes « forfait » et « acompte » | La fiche n'offre que « charges comprises » et « au décompte, sans acompte ». |
| Prorata du mois d'entrée et du mois de sortie | Le lot facture le mois entier ; le brouillon se corrige à la main avant la validation. |
| Changement de locataire assisté | Une date de fin sur l'ancien bail, puis un bail neuf, saisis à la main. |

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
- **Paiement qui convient à plusieurs loyers ouverts du même montant, payeur non reconnu** : Kesh le signale et montre le
  locataire et la période de chacun, sans en mettre un en avant (story 116-2b).
- **Un loyer payé en moins** laisse un reste dû ; il n'est jamais proposé en perte.
- **Chevauchement de deux baux sur un objet** : refus. Un bail archivé y compte encore dès qu'il a une facture de loyer
  non annulée, brouillon compris. Le cas d'un accord entre l'ancien et le nouveau locataire n'est
  pas traité ; le manuel le dit en une phrase.
- **On ne change pas le locataire d'un bail** : un changement de locataire est une date de fin et un bail neuf.
  **Son objet ne se change pas** non plus.
- **Un immeuble ou un objet encore loué peut s'archiver** ; son bail reste facturé. Comptable et Administrateur effacent
  un immeuble ou un objet, si aucun bail ne le cite.
- **Première période écourtée** : un bail trimestriel entré en cours de trimestre reçoit une facture du mois d'entrée à
  la fin du trimestre ; de même à la sortie.
- **Rien n'est figé dans les montants datés** : l'audit garde l'avant et l'après. À revoir avec l'epic du décompte, qui
  lira le régime daté.
- **Un code TVA manquant peut s'ajouter** sur un brouillon né du lot.
- **Un loyer déjà facturé à la main** donne un avertissement au compte rendu, jamais un refus.
- **Une période annulée par un avoir reste « facturée »** ; on la refait à la main.
- **Le code TVA du bail** se juge à la date du loyer, à la préparation du lot (story 80-1c). Aucun bail du Project Lead
  n'est soumis à la TVA par option, mais rien ne l'interdit.
- **L'aperçu du lot affiche les montants** : celui de chaque facture à préparer et de chaque brouillon, et le total du
  mois, « afin de savoir ce que l'on valide et d'avoir un contrôle » ; une adresse incomplète y est signalée. **Le montant
  annoncé vient des mêmes fonctions que la préparation.** Le lot s'ouvre sur le **mois courant**.
- **Le PDF du lot** porte toutes les factures imprimables ; les autres sont écartées et nommées à l'écran, avec leur
  cause. Un fichier incomplet se dit incomplet, un fichier vide ne se produit pas.
- **Une facture de loyer appartient au seul mois où sa période commence** : ce mois la compte, la valide et l'imprime, et lui
  seul ; les autres mois qu'elle couvre la montrent pour information. Une facture trimestrielle imprimée trois fois pourrait
  être payée trois fois.
- **On ne valide en lot que ce que l'on a vu** : la validation porte la version affichée de chaque brouillon ; un brouillon
  changé depuis est refusé, lui seul. La validation d'une facture depuis sa fiche ne change pas.
- **Chaque échec du lot se dit** : code, message traduit et détails ; l'écran emploie son propre libellé pour les codes du lot,
  le message du serveur pour les autres.
- **Un local en partie soumis à la TVA** se saisit en deux objets, avec un bail chacun.
- **La désignation d'une ligne de loyer** nomme l'immeuble, puis l'objet : « immeuble, objet ».
- **Aucun bail dans les données de démonstration** pour l'instant.
- **Un groupe du menu, « Loyers et baux »**, réunit, dans cet ordre, *Baux*, *Loyers du mois* et *Immeubles*, plus tard les acomptes et le
  décompte ; l'entrée « Factures récurrentes » du groupe « Quotidien » disparaît. **Chaque entrée arrive avec la story qui
  livre son écran.**
- **Un réglage de la société, « Gérer des loyers et des baux »**, réservé à l'administrateur, décoché au départ, affiche ce
  groupe. Le décocher **cache le menu, et rien d'autre** : rien n'est effacé, les factures restent dans *Factures*, le
  rapprochement ne change pas. S'il retarde la release, le menu sort sans lui.
- **Kesh n'écrit aucun courrier** et ne juge pas de la validité d'un acte.
- **Adaptable sans recompiler** : valeurs, listes et textes qui dépendent d'une règle sont datés et modifiables.

## Stories de l'Epic 80

### Closes

| Story | Ce qu'elle a livré | Ce qu'il en reste après la refonte |
|---|---|---|
| **80-1a-fiche-de-bail** | la fiche de bail, serveur : tables, règles et refus, protection du compte du loyer, routes, audit, sauvegarde, import, export | **Tout, sauf la forme de deux tables.** Entité, dépôt, routes, gardes du compte du loyer, audit et sites de sauvegarde restent ; la 80-4b y change l'objet (libellé → objet), l'historique (loyer → montants et régime) et la périodicité. |
| **80-1b-fiche-de-bail-ecran** | la liste, la fiche, l'entrée de menu, le chapitre « Factures récurrentes », l'E2E | Liste, menu et chapitre restent ; le formulaire, la liste et les sections du chapitre changent avec la 80-4c-bis. |
| **80-1c-code-tva-du-bail** | le code TVA facultatif du bail et son contrôle | **Telle quelle.** Le code du bail vaut pour toutes ses lignes. |
| **80-1d-baux-a-la-charte** | la mise à la charte du formulaire et de la page | **Telle quelle.** Ses composants servent aux écrans neufs. |

### Neuves

| Story | Objet | Modules | Migration |
|---|---|---|---|
| **80-4a-immeubles-objets-serveur** | immeubles et objets, serveur | **3 ou 4** : `kesh-db`, `kesh-api`, `kesh-i18n`, et `kesh-core` si une règle pure s'y écrit | **la migration des baux, récrite sur place** (première fois) |
| **80-4b-bail-repris-serveur** | fiche de bail reprise, serveur | **4** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **la migration des baux, récrite sur place** (seconde fois) |
| **80-4c-immeubles-objets-bail-ecrans** | écrans des immeubles et des objets | **2** : `frontend/…/buildings` (neuf), `kesh-i18n` ; plus une entrée dans le cadre de l'application | non |
| **80-4c-bis-fiche-liste-bail-ecrans** | écrans de la fiche et de la liste de bail | **3** : `frontend/…/leases`, `frontend/…/buildings` (liens), `kesh-i18n` | non |
| **80-5a-lot-par-periode-serveur** | le lot par période, serveur | **4** : `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `<horodatage>_invoice_lease_link.sql` |
| **80-5a-bis-etat-validation-en-lot-serveur** | état du mois et ses montants, validation en lot, changement de périodicité, QR-facture | **3** : `kesh-db`, `kesh-api`, `kesh-i18n` | non |
| **80-5b-pdf-du-mois-serveur** | le PDF réuni du mois, serveur | **3** : `kesh-api`, `kesh-qrbill`, `kesh-i18n` | non |
| **80-5c-loyers-du-mois-ecran** | l'écran « Loyers du mois », ses gestes, le brouillon né du lot | **3** : `frontend/…/leases`, `frontend/…/invoices`, `kesh-i18n` ; plus une entrée dans le cadre de l'application | non |
| **80-6-menu-loyers-et-baux** | le menu « Loyers et baux » (lot A) et le réglage qui l'affiche (lot B) | lot A, **2** : `frontend/…/leases` (un titre), `kesh-i18n` ; lot B, **5** : `kesh-db`, `kesh-api`, `kesh-seed`, `kesh-i18n`, `frontend/…/settings` ; plus le cadre de l'application | lot B, **oui** : `<horodatage>_company_manages_leases.sql` |
| **80-7-recto-verso-des-loyers** | ajoutée le 2026-12-27 (Project Lead) : case « Recto verso » au PDF des loyers du mois, chaque facture sur ses feuilles, bulletin toujours au recto avec le dos blanc | **4** : `kesh-qrbill`, `kesh-api`, `frontend/…/leases`, `kesh-i18n` | non |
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
  se supprime pas, il s'archive ; qui peut créer, modifier, archiver ; l'export et la sauvegarde portent les deux tables.
- **Reprend.** Les patrons de la 80-1a : entité et dépôt, audit, sites de sauvegarde et d'export, liste des tests à
  tenir à jour (liste des 41 tables exportées, compte des 55 tables de la sauvegarde, registre des routes, absences
  admises de l'import).
- **Dépend de.** Rien.

#### 80-4b — Fiche de bail reprise, serveur

- **Objet.** `leases` : le libellé et l'adresse de l'objet cèdent la place à `unit_id` ; `billing_months`,
  `billing_anchor_month`, `standing_order`. `lease_rents` devient `lease_amounts`, avec le régime des charges et son
  montant. Routes et contrat de l'API de la fiche adaptés (l'API des baux n'est pas publiée : aucune rupture à
  annoncer). Les données de démonstration ne portent aucun bail, et n'en reçoivent pas pour l'instant.
- **Migration.** Seconde récriture de `20261224000002_leases.sql`.
- **Règles visibles à écrire au manuel.** Un bail porte un seul objet ; deux baux d'un même objet ne se chevauchent pas
  (**refus**), et le cas d'un accord entre ancien et nouveau locataire n'est pas traité ; l'objet d'un bail doit être
  actif ; périodicités admises et mois d'ancrage ; régimes offerts (« comprises » et « au décompte, sans acompte ») ; le
  régime et le loyer changent par une ligne datée, et une ligne corrigée ne change aucune facture ; on ne change pas le
  locataire d'un bail.
- **Reprend.** De la 80-1a : tout le serveur de la fiche, la garde du compte du loyer, l'audit. De la 80-1c : le code
  TVA et son contrôle, inchangés.
- **Dépend de.** 80-4a.
- **Taille.** Quatre modules.

#### 80-4c — Immeubles et objets : écrans

- **Objet.** Écran des immeubles et de leurs objets, en parcours guidé, ouvert par l'entrée *Immeubles* du menu « Loyers
  et baux », qu'elle pose. L'écran offre exactement ce que le serveur admet ; recette visuelle ; E2E. Née de la coupe acceptée par le Project Lead le 2026-12-26 ; sa clé
  garde son nom d'avant.
- **Règles visibles à écrire au manuel.** Les deux premières notions du chapitre « Loyers et baux » (immeuble,
  objet), chacune avec sa phrase d'écran ; « inscrivez aussi les locaux vides ou prêtés » ; les places de parc se
  décrivent dans l'objet.
- **Reprend.** De la 80-1d : les composants de la charte.
- **Dépend de.** 80-4a, et 80-6 (lot A) pour le menu. Elle peut se mener en même temps que la 80-4b.

#### 80-4c-bis — Fiche et liste de bail : écrans

- **Objet.** Formulaire du bail repris (choix de l'objet, périodicité, ordre permanent, régime et montants datés) ; liste
  des baux par immeuble et par objet ; liens d'un objet vers ses baux ; recette visuelle ; E2E.
- **Règles visibles à écrire au manuel.** Le chapitre « Loyers et baux » se réécrit autour des trois notions
  (immeuble, objet, bail) ; deux objets, deux baux ; ce que la fiche ne fait pas (garantie hors des livres, adaptation du
  loyer non calculée, aucun courrier).
- **Reprend.** De la 80-1b : la liste, le menu, le chapitre. De la 80-1d : les composants de la charte. Le sélecteur de
  code TVA du formulaire reste celui du contributeur, sans changement.
- **À rétablir.** `frontend/tests/e2e/leases.spec.ts`, que la 80-4b suspend en entier parce que l'écran parle encore
  l'ancien contrat : la 80-4c-bis le reprend et retire la suspension, c'est un de ses critères. La branche d'epic n'est
  pas livrable avant.
- **Dépend de.** 80-4b pour le contrat du bail, 80-4c pour l'écran des immeubles.

#### 80-5a — Le lot par période, serveur

- **Objet.** Préparer, pour un mois, le brouillon de la facture de loyer de chaque bail dont une période commence ce
  mois-là ; verrou du brouillon ; bail archivé et facturé au contrôle de chevauchement. Colonnes du lien entre facture
  et bail, genre de facture, bornes de la période, nature de la ligne (modèle, § 4.1).
- **Règles visibles à écrire au manuel.** Mois admis (passés, courant, suivant) ; un bail trimestriel, semestriel ou
  annuel n'est facturé que le mois où sa période commence, et le compte rendu le dit les autres mois ; une facture de
  plusieurs mois porte une ligne par mois ; date et échéance au premier jour de la période ; une période déjà facturée
  ne se refait pas, et le compte rendu la range sous « déjà facturés » ; une période annulée par un avoir reste
  facturée ; comment refaire une fiche fausse déjà facturée ; un bail terminé depuis est
  encore facturé pour un mois où il était en vigueur ; code TVA refusé à la date : aucun brouillon, le compte rendu dit
  pourquoi ; locataire sans adresse complète : brouillon préparé, avec un avertissement ; mois d'entrée et de sortie
  facturés entiers, à corriger à la main ; ce qu'on peut modifier sur un brouillon né du lot.
- **Reprend de la fiche 80-2a.** Le jugement du code TVA à la date du loyer, par les fonctions existantes ; le compte
  rendu bail par bail ; le patron des lots (`FailedProposal`) ; les décisions du Project
  Lead sur ses questions Q1 à Q11 ; le message de la QR-facture va à la 80-5a-bis. **Tombent** : une seule ligne par
  facture, la période d'un mois, l'unicité `(lease_id, lease_period_start)` seule, les trois colonnes sans genre de
  facture. Les deux passes de validation de la fiche 80-2a ne valent plus : fiche neuve, boucle neuve.
- **Tranché** (Project Lead, 2026-12-26). Sur un brouillon né du lot, le montant et la désignation se modifient ; aucune
  ligne ne s'ajoute ni ne se retire.
- **Ne se publie pas sans la 80-5a-bis.** Elle se fusionne seule dans la branche d'epic.
- **Dépend de.** 80-4b. Question au contributeur de la TVA avant le développement (voir plus bas).

#### 80-5a-bis — État du mois, validation en lot, QR-facture, serveur

- **Objet.** État du mois, **avec le montant à facturer, celui de chaque facture faite et l'adresse incomplète** ;
  validation en lot, qui porte la version vue de chaque brouillon et rend le message de chaque échec ; changement de
  périodicité à une limite de période ; un loyer qui semble déjà facturé à la main reste signalé dans l'état du mois, et la
  validation en lot le laisse de côté ; période dans le message de la QR-facture. Née de la coupe de la
  80-5a, acceptée par le Project Lead le 2026-12-26.
- **Règles visibles à écrire au manuel.** La validation en lot ne prend que des factures de loyer, chacune acceptée ou
  refusée seule ; un brouillon changé depuis l'affichage est refusé ; un mois dont les écritures sont verrouillées se
  prépare, mais ne se valide pas ; ce que Kesh reconnaît comme un loyer déjà facturé à la main, ce qu'il ne reconnaît pas,
  et que faire du brouillon en trop ; valider les loyers du mois suivant avant le 25 ; un changement de périodicité ne
  prend effet qu'à une limite de période ; exercice à créer avant le lot
  de son premier mois ; ce que disent les montants de l'état du mois, et ce que cet état n'annonce pas ; la période dans la QR-facture, non dans le rappel.
- **Dépend de.** 80-5a.

#### 80-5b — Le PDF réuni des loyers du mois, serveur

- **Objet.** Sommaire et fichier du PDF du mois, assemblage dans `kesh-qrbill`, refus, guide de l'API, part du manuel
  d'administration. Elle écrit seule le contrat que la 80-5c emploie.
- **Taille.** Trois modules. Née de la coupe de la fiche à cinq modules, décidée par le Project Lead le 2026-12-26 ; aucune
  règle ne change.
- **Dépend de.** 80-5a-bis (donc 80-5a). Elle avance sans attendre la 80-4c-bis ni la 80-6.

#### 80-5c — Les loyers du mois, écran

- **Objet.** Entrée *Loyers du mois* du menu « Loyers et baux » ; choix du mois, ouvert sur le mois courant ; aperçu des
  baux concernés, avec leurs montants et le total du mois ; compte rendu, validation en lot, brouillons laissés de côté et nommés, téléchargement du
  PDF et ses absentes ; recette visuelle ; E2E.
- **Règles visibles à écrire au manuel.** Ce que compte le total du mois ; une facture de plusieurs mois se
  compte, se valide et s'imprime au seul mois où sa période commence ; le PDF du lot ne porte ni la facture d'un bail à
  ordre permanent, ni celle qui ne peut pas s'imprimer (adresse incomplète, par exemple), et l'écran les nomme avec leur
  cause ; un fichier incomplet porte ce mot dans son nom ; aucun fichier vide ; les brouillons ne suivent pas les changements
  faits ensuite sur la fiche ; la validation en lot ne prend que des factures de loyer.
- **Écran des factures.** Sur un brouillon né du lot, le formulaire de facture (`InvoiceForm.svelte`) offre encore la
  date, l'ajout et le retrait de ligne, que le serveur refuse (`LEASE_INVOICE_FIELD_LOCKED`) : la 80-5c éteint ces
  contrôles et dit pourquoi.
- **Reprend.** La ligne 80-2b de l'ancien découpage.
- **Taille.** Trois modules.
- **Dépend de.** 80-5b (donc 80-5a-bis et 80-5a), 80-4c-bis (donc 80-4c), et 80-6 (lot A) pour le menu.

#### 80-6 — Le menu « Loyers et baux » et son réglage

- **Objet.** Une seule story, en deux lots fusionnés séparément : A avant la 80-4c, B dès la 80-4c fusionnée. **Lot A** : le groupe du menu, avec l'entrée *Baux* ; retrait de « Factures
  récurrentes » ; le titre de la liste et du chapitre suivent. **Lot B** : la case « Gérer des loyers et des baux », qui
  affiche ou cache le groupe.
- **Migration** (lot B). Un fichier neuf, une colonne de `companies` : la migration des baux ne se récrit pas une troisième
  fois, et la case peut sortir de la release sans y toucher.
- **Règles visibles à écrire au manuel.** Où est le menu ; case décochée au départ, donc aussi après la mise à jour ; qui la
  change ; ce que la décocher cache, et ce qu'elle ne touche pas ; Kesh ne prépare aucune facture sans une demande.
- **Repli.** Si le lot B ne part pas avec les baux, il devient la **80-6b**, et la 80-6 se clôt sur le lot A. Livré dans une
  release suivante, il devrait cocher la case des sociétés qui ont déjà un bail ou un immeuble.
- **Dépend de.** Lot A : rien. Lot B : lot A et 80-4c, sans attendre la 80-4c-bis ; la fiche d'un bail, menu caché, se prouve à la
  80-4c-bis, et sa facture, restée dans *Factures*, à la 80-5c.

**Ordre.** 80-4a, puis 80-4b, puis 80-5a, puis 80-5a-bis, puis 80-5b, puis 80-5c : c'est le chemin critique, six stories qui
se suivent. La 80-4c peut partir dès la 80-4a, en parallèle de la 80-4b ; la 80-4c-bis attend la 80-4b et la 80-4c, et
avance en parallèle des 80-5a et 80-5a-bis, qui ne touchent pas l'écran. Le lot A de la 80-6 part tout de suite, et
**précède la 80-4c** ; son lot B suit la 80-4c, sans attendre la 80-4c-bis, et peut avancer en parallèle des 80-5a et 80-5a-bis. L'Epic 116 peut partir dès la 80-5a fusionnée. La
80-3 vient en dernier. La 80-5b peut partir dès la 80-5a-bis, sans attendre la 80-4c-bis ; la 80-5c attend les deux. Les fiches des 80-4a, 80-4b, 80-5a et 80-5a-bis peuvent s'écrire et se valider ensemble, avant le
premier développement.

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
- Les **jeux de l'E2E** qui créent un bail créent d'abord un immeuble et un objet.
- Une **sauvegarde** produite par la branche avant la récriture porte `lease_rents` : elle ne s'importe plus. Ce ne
  sont que des pièces d'essai, à jeter.
- Les sites qui nomment les tables se reprennent : absences admises de l'import, tables exportées (41 avant la
  80-4a, 43 après) et tables de la sauvegarde (55, puis 57), registre d'audit.
- La **recette de montée** n'est pas touchée : elle part de la dernière image publiée, qui ne porte pas cette
  migration.
- **Vérifié le 2026-12-26** : la migration n'est ni dans `main` ni dans aucun tag, et la production tourne en 0.29.0 ;
  aucune installation réelle ne la porte. Restent à recréer les bases persistantes de développement.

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
- La période figure aussi dans la désignation de chaque ligne : « Loyer du 01.02.2027 au 28.02.2027 —
  <immeuble>, <objet> ».

## Section de lancement

*Forme fixe du `CLAUDE.md`, § Fusions et fichiers communs, sous l'objet « [Kesh synchro] Epic 80 : début ».*

### Périmètre

Immeubles et objets ; fiche de bail reprise ; lot des factures de loyer par période ; validation en lot ; PDF du lot.
Hors périmètre : ce que portent les Epics 116 et 117 ; la grille des charges, les rubriques convenues au bail et les
jeux de paramètres (chantier B) ; le décompte (chantier C) ; abonnements et cotisations, qui restent à #223 ; l'envoi du
lot par e-mail ; le calcul des adaptations de loyer ; tout courrier.

### Modules et fichiers touchés

| Story | Modules | Fichiers principaux |
|---|---|---|
| 80-4a | `kesh-db`, `kesh-api`, `kesh-i18n`, peut-être `kesh-core` | `kesh-db/migrations/20261224000002_leases.sql`, `migrations.sha384`, `test-schema/`, entité et dépôt des immeubles et des objets (neufs), `backup.rs`, `tests/migrations_upgrade_path.rs` ; `kesh-api/src/routes/` (routes neuves), `lib.rs`, `errors.rs`, `audit_labels.rs`, `exports/global.rs`, `exports/csv_tables.rs` ; catalogues ; `docs/api-external.md`, `docs/migrations-idempotence-audit.md` ; manuel d'administration (sauvegarde, export) |
| 80-4b | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | la même migration et ses suites ; `kesh-core/src/leases/` ; `entities/lease.rs`, `repositories/leases.rs`, `backup.rs` ; `kesh-api/src/routes/leases.rs`, `exports/` ; catalogues ; `docs/api-external.md` |
| 80-4c | `frontend/…/buildings`, `kesh-i18n`, cadre | `frontend/src/lib/features/buildings/` et sa route (neufs), entrée du menu (`routes/(app)/+layout.svelte`), `frontend/tests/e2e/buildings.spec.ts` ; `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` |
| 80-4c-bis | `frontend/…/leases`, `frontend/…/buildings`, `kesh-i18n` | `features/leases/`, `routes/(app)/leases/`, fiche d'un immeuble (liens), `frontend/tests/e2e/leases.spec.ts` ; même chapitre du manuel |
| 80-5a | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | `kesh-core/src/leases/` (grille des périodes, libellés) ; migration neuve, `repositories/invoices.rs`, `repositories/leases.rs`, `backup.rs` ; `kesh-api/src/routes/leases.rs` (préparation) ; catalogues ; `docs/api-external.md` |
| 80-5a-bis | `kesh-db`, `kesh-api`, `kesh-i18n` | `repositories/leases.rs` (périodicité), `repositories/invoices.rs` (`compute_total` publique) ; `kesh-api/src/routes/leases.rs` (état, validation en lot), `routes/invoices.rs`, `routes/invoice_pdf_service.rs` (message de la QR-facture) ; catalogues ; `docs/api-external.md` |
| 80-5b | `kesh-api`, `kesh-qrbill`, `kesh-i18n` | sommaire et fichier du PDF du lot, `routes/issued_invoice_pdf.rs` ; assemblage des PDF dans `kesh-qrbill` ; catalogues ; `docs/api-external.md` ; manuel d'administration |
| 80-5c | `frontend/…/leases`, `frontend/…/invoices`, `kesh-i18n`, cadre | écran du lot ; `lib/components/invoices/InvoiceForm.svelte` ; entrée du menu ; catalogues ; manuel de l'utilisateur |
| 80-6, lot A | `frontend/…/leases`, `kesh-i18n`, cadre | `routes/(app)/+layout.svelte`, titre de `routes/(app)/leases/`, `frontend/tests/e2e/sidebar-navigation.spec.ts`, `leases.spec.ts` ; catalogues ; `factures-recurrentes.tex`, `premiers-pas.tex`, `bienvenue-dans-kesh.tex` |
| 80-6, lot B | `kesh-db`, `kesh-api`, `kesh-seed`, `kesh-i18n`, `frontend/…/settings`, cadre | migration neuve, `repositories/companies.rs`, `backup.rs` ; `routes/companies.rs`, `routes/onboarding.rs`, `exports/csv_tables.rs` ; `kesh-seed/src/lib.rs` ; `features/settings/`, `lib/app/stores/company-identity.svelte.ts` ; catalogues ; `docs/api-external.md` ; manuels |

**Recoupements à surveiller.**

- `crates/kesh-db/src/backup.rs`, `tests/migrations_upgrade_path.rs`, la liste des tables exportées, le compte des
  tables de la sauvegarde et les compteurs
  de `docs/migrations-idempotence-audit.md` : toute branche qui porte une migration (Epic 70, epics de la TVA du
  contributeur) ; ils se recomptent après la fusion.
- `crates/kesh-api/src/routes/invoice_pdf_service.rs` : aussi touché hors de l'epic par la story de l'issue #2218.
- `repositories/invoices.rs` et la validation des factures : domaine partagé avec les epics de la TVA ; la 80-5a
  appelle leurs fonctions de TVA sans les modifier, mais change la création et la modification des factures, et la
  80-5a-bis factorise leur validation : à annoncer au contributeur avant le développement.
- Le menu (`routes/(app)/+layout.svelte`) : l'epic qui réécrit le menu déplacera les entrées.
- Les manuels : l'Epic 77 les réécrit chapitre par chapitre.

### Migrations

- **`20261224000002_leases.sql`**, récrite sur place par les 80-4a et 80-4b : création de quatre tables, aucune donnée
  écrite.
- **`<horodatage>_invoice_lease_link.sql`** (80-5a) : colonnes ajoutées à `invoices` et à `invoice_lines`, unicité
  d'une facture de loyer par bail et par début de période ; ajouts seuls ; SQL de retour à éprouver. Horodatage fixé à
  la première tâche de la story, postérieur à toute migration de `main` et des branches ouvertes.
- **`<horodatage>_company_manages_leases.sql`** (80-6, lot B) : une colonne de `companies`, avec son défaut ; aucune donnée
  écrite. Horodatage fixé à la première tâche du lot, **postérieur à celui de la 80-5a**.
- **Décompte.** 113 aujourd'hui sur la branche ; celle des 80-5a et 80-6 (lot B) qui se fusionne la première trouve 114, la
  seconde 115. La reprise de `main` après la 0.30.0 y ajoute les migrations des Epics 86 et 87 : tout total se recompte
  depuis la source, jamais depuis une fiche.
- Les trois sont **non breaking** : `kesh_version_min_required` ne change pas. La release fait monter **`b`** ; la
  sauvegarde complète d'avant la mise à jour est obligatoire, écrite en tête des notes de version et au manuel
  d'administration.

### Release visée

**0.31.0**, numéro provisoire jusqu'au tag, date à fixer, commune avec l'Epic 116 et l'Epic 70. Les Epics 86 et 87 de la TVA
sortent avant, dans la 0.30.0 (décision du Project Lead du 2026-12-26). La coupure se fixe quand les Epics 80 et 116 sont
prêts.

### Dépendances

- **Dépend de** : rien pour le code. L'Epic 70 n'est pas une dépendance de cet epic : le loyer n'est pas un article.
- **Bloque** : les Epics 116 et 117, puis les chantiers B et C, qui partent des tables de cet epic.
- **Voisins** :
  - **Epic 70** (prix datés des articles) : même release ; ses prix datés serviront au prix de référence de
    l'électricité, dans le chantier B ; sa migration précède celle des baux.
  - **Epics 86 et 87** (TVA, contributeur) : release précédente, la 0.30.0 ; leurs trois migrations gardent leur date et
    seront appliquées avant les nôtres. Leur code entre dans `main` avant la fin des baux. La 80-5a appelle leurs fonctions de jugement d'un code TVA.
  - **Epics 81 à 88** (TVA) : toute question de TVA d'une facture de loyer va au contributeur (voir plus bas).
  - **Epic 77** (manuels) et l'epic du menu.

### Issues

- **#223** (P2) : versant loyers. Elle reste ouverte après l'epic (abonnements et cotisations) ; les commits la citent
  en `refs #223`.
- **#877** : acomptes et décompte des charges. Elle appartient aux chantiers B et C ; cet epic n'y touche pas.
- Les issues peu coûteuses des modules touchés se relèvent au lancement, par le Project Lead ; aucune commande `gh` en
  écriture n'a été lancée pour ce fichier.

## Epic 116 — règlement des loyers et personnes du bail (numéro provisoire)

Même release que l'Epic 80. **Son fichier fait foi** : `epic-116-reglement-loyers.md`, rédigé sur `story/116-fiches`. Ce
tableau n'en est que le résumé.

| Story | Objet | Modules | Migration |
|---|---|---|---|
| 116-1 règlement anticipé | un loyer validé admet un règlement daté jusqu'à un mois avant sa facture | **5** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/invoices`, `frontend/…/reconciliation` | **oui** : `<horodatage>_rent_early_settlement.sql`, `CHECK` remplacé |
| 116-2a loyer payé en moins | proposé en paiement partiel, le reste demeure dû ; la perte n'est jamais la proposition par défaut ; locataire et période affichés | **4** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| 116-2b loyers ambigus | payeur non reconnu et loyer disputé : choix obligatoire ; mois réglé et mois restant dus affichés | **4**, les mêmes | non |
| 116-5 numéro dans la communication | le numéro complet d'une facture désigne celle-ci ; un fragment ne suffit plus | **4** : `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| 116-6 nom du payeur | nom comparé mot à mot ; un nom douteux attend une confirmation | **4**, ceux de la 116-5 | non |
| 116-3 personnes du bail | cotitulaires, conjoint, garant, occupant ; deux aide-mémoire (logement de la famille, solidarité) | **4** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `<horodatage>_lease_parties.sql` |
| 116-4 solde | dette de l'epic, plafond à fixer au lancement | selon la dette | non |

- **Coupe.** La 116-2 est coupée en 116-2a et 116-2b : deux règles, deux raisons de retenir *Accepter*, dans le même
  composant. Les 116-5 et 116-6 s'y ajoutent. **Sept stories**, solde comprise.
- **Ordre.** 116-1 et 116-5 d'abord ; puis 116-6, 116-2a et 116-2b, l'une après l'autre ; 116-3 en parallèle, dès la 80-4c
  fusionnée, sur la fiche reprise par la 80-4b ; 116-4 en dernier. Les 116-1, 116-2a et 116-2b demandent le genre de
  facture posé par la 80-5a. Le développement part d'une branche issue de `epic/80-baux-loyers`.
- **Ce que l'Epic 116 demande à la 80-5a-bis.** Le rapprochement ne propose qu'une facture **validée** : le manuel dit de
  valider les loyers du mois suivant avant le 25.
- **Loyers ambigus** (décision du Project Lead du 2026-12-26), portés par la 116-2b : plusieurs loyers ouverts du même
  montant et un payeur que rien ne désigne sont signalés, chacun avec son locataire et sa période, sans qu'aucun soit mis
  en avant. *Cas à couvrir* : un locataire part en laissant un loyer impayé, le nouveau entre au même loyer, et son premier
  paiement arrive sous un nom inconnu.

## Epic 117 — acomptes, puis suite des baux (numéro provisoire) : proposition

Release `b` suivante. Les acomptes passent en tête : le Project Lead les veut sans tarder.

| Story | Objet | Modules | Migration |
|---|---|---|---|
| 117-1a forfait et acompte, serveur | réglages de la société (compte de passif des acomptes, compte de produit des frais refacturés, base du prorata) ; régimes `flat` et `advance` admis ; ligne d'acompte sur un compte de passif, par une exception bornée à la nature `advance` | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `company_lease_settings` |
| 117-1b forfait et acompte, écrans | réglages, régimes offerts sur la fiche, lignes du lot | `frontend/…/leases`, `frontend/…/settings`, `kesh-i18n` | non |
| 117-2 prorata | mois d'entrée et mois de sortie au prorata, sur un mois de trente jours ; arrondi du réglage existant ; les baux terminés signalés au compte rendu du lot | `kesh-core`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | non |
| 117-3 changement de locataire | un geste : date de fin sur l'ancien bail, bail neuf du même objet relié au précédent, sans reprendre le loyer comme acquis | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `leases.previous_lease_id` |
| 117-4 solde | dette de l'epic, plafond à fixer au lancement | selon la dette | non |

- **À étudier avant la 117-1a** : ce que les acomptes partagent avec l'Epic 72 (comptes clients) ; le remboursement d'un
  solde au locataire comme facture fournisseur à son nom, qui demande d'y admettre un compte de passif.
- **Ajouts décidés par le Project Lead le 2026-12-26**, sans conception ni fiche ; stories à placer au lancement :
  1. **Historique des loyers sur la fiche du bail**, une ligne par période : loyer, date d'envoi, date ou dates de paiement,
     reste dû, état (payé, payé en moins, en retard, non facturé). Il **remplace** le suivi séparé des loyers payés en
     moins, renvoyé ici par l'Epic 116 : leur nombre et le total manquant sur douze mois, différences abandonnées
     comprises, y figurent.
     - **Un seul historique, à deux endroits, par le même calcul** : d'abord sur la fiche du client, avec toutes ses
       factures (Epic 72, story 72-2, v0.32.0), puis réemployé ici sur la fiche du bail.
     - **Au bail, seuls les loyers et les charges de ce bail** (acomptes et décompte annuel), les charges **sur leurs
       propres lignes** : un locataire peut aussi être client pour autre chose. Le tri se fait sur le lien entre la
       facture et le bail (`invoices.lease_id`, 80-5a), **jamais sur le contact**.
     - **Ce que ce lien ne voit pas.** Les deux gestes qui suivent répondent à trois cas : un loyer facturé à la main avant
       l'arrivée des baux, un mois manquant facturé à la main, un loyer noté par une simple écriture. Le complément de
       loyer a sa règle, ci-dessous ; la facture refaite après un avoir reste la seule question ouverte.
     - **Deux gestes sur une période « non facturée »** (décidés par le Project Lead le 2026-12-26) :
       - **« Facturé à la main »** : choisir la facture parmi celles du locataire. L'envoi, le paiement et le reste dû
         viennent de cette facture, jamais d'une saisie.
       - **« Réglé autrement »**, quand Kesh n'a pas de facture : date, montant, remarque. **Aucune écriture comptable**, et
         l'écran le dit ; la période s'affiche « réglé autrement (noté à la main) ». La note se corrige et se retire ; le
         journal d'audit en garde la trace.

       Dans les deux cas, l'avertissement du point 2 tombe et Kesh ne prépare plus de facture pour cette période. Ces gestes
       demandent une **migration**. La 80-5a ne change pas.
     - **Ouvert, à trancher au lancement** : une facture refaite après un avoir reprend-elle la période de la facture
       annulée ? Cela précise la règle « une période annulée par un avoir reste « facturée » », que l'unicité de la 80-5a
       applique : la période s'y montre annulée, et non « non facturée ».
     - **Le complément de loyer** (décidé par le Project Lead le 2026-12-26) :
       - une facture faite à la main se rattache aussi à une période **déjà facturée**, comme complément, en ligne de plus
         dans l'historique du bail. Il sert à atteindre le **loyer convenu** inscrit au bail pour cette période (oubli,
         erreur de facturation) ;
       - si le total de la période **dépasse le loyer convenu**, Kesh avertit, **sans bloquer**, qu'une augmentation ne
         s'applique pas après coup, et renvoie au manuel ;
       - le solde des charges passe par le **décompte annuel**, jamais par un complément de loyer.

       *Base, à relire au texte officiel lors de la rédaction de la fiche* : art. 269d CO (hausse sur formule officielle du
       canton, motivée, dix jours avant le début du délai de résiliation ; sinon nulle) ; art. 128 ch. 1 CO (cinq ans) ;
       art. 257a al. 2 CO (charges convenues spécialement). Le manuel n'offre pas de conseil juridique.
     - **À savoir pour la conception.** Chaque ligne nomme son locataire : une fiche peut en changer, et le lien réunit les
       factures de l'ancien et du nouveau. Le reste dû se calcule **par facture**, sans partage entre le loyer et l'acompte
       d'une même facture : leurs lignes distinctes ne peuvent pas porter chacune un reste dû. La lecture du compte client
       (72-1, `customer_accounts.rs`) se fait par contact ; il faudra pouvoir la filtrer par bail.
     - **Un nom à l'écran distinct** de l'historique des montants du loyer, que la fiche du bail montre déjà.
  2. **Avertissement en haut de l'écran « Loyers du mois »** : les loyers des mois passés restés non facturés. Il est gardé
     en plus de l'historique. D'ici là, cet écran (80-5c) ne rappelle un loyer manqué que pendant les mois de sa période ;
     ensuite, il faut rouvrir le mois où elle commence.
  3. **PDF de cet historique.**
  4. **Bouton « Marquer comme envoyées »** pour les factures du mois imprimées et postées. Aujourd'hui, Kesh ne connaît que
     le dernier envoi par e-mail (`invoices.emailed_at`, posé par `mark_emailed` seul) ; aucune route ne marque un envoi
     par la poste. Lien avec **#1236** (état « envoyée »), qui prévoit ce bouton facture par facture et une migration : à
     accorder au lancement, pour qu'il n'y ait qu'une source des dates d'envoi. *Proposition de l'orchestrateur, à
     confirmer au lancement* : garder aussi la date du **premier** envoi, qu'un renvoi écrase aujourd'hui.
- **Taille, à trancher au lancement.** Les cinq stories du tableau, ces ajouts et les renvois de l'Epic 116 (un virement
  pour plusieurs loyers, nom d'un cotitulaire reconnu) font dix à douze stories, par estimation : la borne de huit à dix
  est atteinte ou dépassée. *Proposition de l'orchestrateur, à confirmer au lancement* : couper l'epic en deux, les acomptes
  d'un côté, le suivi des loyers de l'autre.
- 117-1a attend la réponse du contributeur de la TVA sur l'acompte.
- **Risque.** 117-1a lève un refus qui protège toutes les factures : un compte qui n'est pas de produit sur une ligne.
  L'exception est bornée à une nature que seul le serveur pose ; un test de mutation la tient sur une facture
  ordinaire.

## Réponses du Project Lead (2026-12-26)

| Question | Réponse |
|---|---|
| Livrer les baux en deux temps ? | **Non** : d'un seul coup. Deux epics (80 et 116), une release. |
| Deux régimes de charges d'abord ? | Oui ; les acomptes sans tarder ensuite. |
| Prorata plus tard ? | Oui. |
| Fenêtre de règlement, paiement partiel, plusieurs locataires par bail | Dans la livraison unique. |
| Modifier un brouillon né du lot ? | Montant et désignation seulement. |
| Epic pas prêt à la coupure ? | La coupure se repousse. |
| Première période écourtée ; objet d'un bail immuable ; immeuble ou objet loué archivable ; effacement par Comptable et Administrateur ; code TVA ajouté sur un brouillon ; rien de figé dans les montants ; avertissement pour un loyer facturé à la main ? | **Oui** à chaque recommandation. |
| Cet avertissement reste-t-il jusqu'à la validation, et le brouillon se valide-t-il avec les autres ? | Il **reste affiché** ; la validation du mois **laisse ce brouillon de côté** et le nomme. Il se valide depuis sa facture. Jamais un refus. |
| Plusieurs loyers ouverts du même montant, payeur non reconnu ? | Kesh le signale et montre le locataire et la période de chacun, sans en mettre un en avant (116-2b). |
| Un bail archivé libère-t-il son objet ? | Non, dès qu'il a une facture de loyer non annulée, brouillon compris. |
| Couper la 80-5a ? | **Oui** ; onze stories, dépassement accepté. |
| Couper la 80-4c ? | **Oui** : 80-4c et 80-4c-bis ; douze stories. |
| Couper la 80-5b ? | **Oui** (remplace « la fiche reste entière ») : le serveur du PDF en 80-5b, l'écran en 80-5c ; même release ; quatorze stories. |
| Des montants dans l'aperçu du lot ? | **Oui**, « afin de savoir ce que l'on valide et d'avoir un contrôle ». |
| PDF du lot quand une facture ne s'imprime pas ? | Toutes les factures imprimables ; les autres écartées et nommées, avec leur cause. |
| Mois sur lequel le lot s'ouvre ? | Le mois courant. |
| Désignation d'une ligne de loyer ? | « immeuble, objet ». |
| Des baux dans les données de démonstration ? | Pas pour l'instant. |
| Où trouver les immeubles et les loyers du mois ? | Dans un menu « Loyers et baux », qui remplace « Factures récurrentes ». |
| Cacher ce menu à qui ne loue rien ? | **Oui** : une case de la société, décochée au départ ; elle ne cache que le menu. Le menu peut sortir sans elle. |
| Un local en partie soumis à la TVA ? | Deux objets, un bail chacun ; le refus de chevauchement n'a aucune exception. |
| La 80-6 en une ou deux stories ? | Une seule, en deux lots : A avant la 80-4c, B après la 80-4c (réglé le 2026-12-27 ; d'abord après la 80-4b). |
| Premier mois proposé quand un bail quitte « Mensuelle » ? | Janvier, modifiable. |
| Loyer montré par la liste pour un bail trimestriel ou annuel ? | Celui d'un mois, sous « Loyer mensuel en vigueur ». |
| Place du groupe « Loyers et baux » dans le menu ? | Entre « Mensuel » et « Administration » : recommandation appliquée, sans objection. |
| Nom de l'écran des loyers d'un mois ? | « Loyers du mois », comme son entrée du menu. |
| Ordre des entrées du menu ? | *Baux*, *Loyers du mois*, *Immeubles*. |
| Release commune avec la TVA (Epics 86 et 87) ? | **Non** (cette réponse remplace « une seule release ») : la TVA seule en 0.30.0, les baux en 0.31.0. |

**Aucune question ouverte** au 2026-12-26.

## Questions au contributeur de la TVA

Les passages de TVA lui appartiennent ; cet epic ne les redessine pas.

1. **Facture de plusieurs mois** (80-5a). Une facture datée du premier jour d'un trimestre porte une ligne par
   mois. Le taux d'une ligne se juge-t-il à la date de la facture, ou au mois de la ligne ? Que se passe-t-il si un
   taux change en cours de trimestre ? Et si l'utilisateur pose lui-même un code imposable sur les lignes d'un tel
   brouillon : l'admettre, au taux de la date de la facture, ou le refuser ?
2. **Acompte sur un compte de passif** (117-1a). Une ligne de facture codée qui crédite un compte de passif
   entre-t-elle dans la base du décompte de TVA tiré du grand livre ? La TVA de l'acompte se déclare-t-elle bien avec
   sa facture, et l'écriture d'imputation du décompte reste-t-elle sans TVA ?
3. **Solde en faveur du locataire d'un bail optionné** (chantier C). Quelle correction de TVA, et par quel document,
   quand les acomptes facturés dépassent la part due ?
4. **Électricité revendue au compteur** (chantiers B et C). Chez un bailleur assujetti, cette électricité serait
   imposable par nature, même facturée au décompte : faut-il un code propre à la rubrique, distinct du code du bail ?

## Risques pour la date

| Risque | Portée | Parade |
|---|---|---|
| Six stories se suivent sur le chemin critique, puis l'Epic 116. | La 0.31.0 entière se repousse ; la TVA, sortie en 0.30.0, n'en dépend plus. | Fiches écrites et validées ensemble avant le premier développement ; 80-4c en parallèle de la 80-4b, puis 80-4c-bis en parallèle des 80-5a et 80-5a-bis ; fiches de l'Epic 116 écrites pendant ce temps. |
| La migration des baux se récrit deux fois. | Bases persistantes à recréer deux fois ; un oubli donne un refus de démarrage. | Les deux récritures se suivent de près ; la liste des bases à recréer est dans ce fichier. |
| La 80-5b était à cinq modules. | Boucle de validation longue. | Levé : coupée en 80-5b et 80-5c, trois modules chacune. |
| La fiche du lot se récrit, et ses deux passes de validation ne valent plus. | Une boucle neuve sur la story la plus délicate. | Reprendre telles quelles les décisions déjà prises sur ses onze questions. |
| La réponse du contributeur sur la facture de plusieurs mois tarde. | La 80-5a. | Sans réponse, une facture de plusieurs mois n'est préparée que pour un bail sans code TVA ; à écrire au manuel. |
| Les tables neuves oubliées dans la sauvegarde, l'import ou l'export. | Perte de données : P1. | Chaque story de migration porte ces sites dans ses critères, comme la 80-1a. |
| Deux lots lancés ensemble. | Deux factures pour une période. | Verrou du bail et unicité en base ; test de concurrence. |
| La release porte aussi les Epics 70 et 116. | Intégration plus longue ; ordre des migrations. | L'ordre se contrôle sur une base peuplée par la dernière version publiée, la 0.30.0. |
| Le code des Epics 86 et 87 entre dans `main` pendant le développement des baux. | Conflits sur la validation et le formulaire des factures, les catalogues, les compteurs de migrations. | Reprendre `main` dans la branche d'epic dès la 0.30.0 publiée, avant la 80-5a si l'ordre le permet ; revue indépendante de la fusion. |

## À l'intégration

- **Reprise de `main` après la 0.30.0** (Epics 86 et 87 fusionnés). Dans la branche d'epic, et non à la release :
  - la 80-5a modifie la création et la modification des factures, la 80-5a-bis factorise leur validation, la 80-5c reprend
    `InvoiceForm.svelte` : elles se développent, ou se revoient, **sur le code des Epics 86 et 87**, et leurs fiches se
    recontrôlent à leur T0 ;
  - les compteurs de migrations, le squash, l'audit d'idempotence, `sitesTotal` et le registre des routes se recomptent ;
  - la recette de montée part de la 0.30.0 ;
  - le manuel et le guide de l'API qui annoncent les baux pour la 0.30.0 passent à la 0.31.0 : le titre « Passer à la 0.30.0 »
    appartient désormais à la release de la TVA (80-4b, T8).
- **Tables de l'export.** L'écran de l'export n'affiche plus de nombre de tables. L'Epic 70 et cet epic touchent tous deux
  la liste des tables exportées, la phrase qui en décrit le contenu et les tests qui les comptent : ils se recomptent sur
  la branche de release.
- **Hors de l'epic, même release** : la story de l'issue #2218 (aucune mention de TVA sur la facture d'une société
  hors inscription). Elle ne dépend d'aucune story de l'epic.
