# Epic des charges (numéro à attribuer) — projet

*Projet du 2026-12-26. Chantier **B** du module « baux, loyers et charges » ; il suit l'Epic 80 et sa suite
(`epic-80-baux-loyers.md`) et précède le décompte (`epic-decompte-projet.md`). Modèle de données :
`modele-baux-charges.md`, § 4.3. Ce fichier est un projet : les fiches viendront plus tard, le numéro de l'epic et sa
release sont à attribuer par le Project Lead. Issue : **#877**.*

**Échéance.** Printemps 2027. Le décompte d'une période close au 31 décembre 2026 se remet avant le 30 juin 2027 :
les chantiers B et C doivent être installés assez tôt pour que la saisie des coûts et des relevés, puis l'aperçu,
se fassent avant cette date. Cible proposée : B dans `main` en mars 2027, C en avril.

## Objet

Décrire, pour chaque immeuble, **comment ses charges se partagent**, et réunir **les coûts d'une période**. L'epic ne
calcule pas encore les parts et ne produit aucune facture : il prépare ce que le décompte emploiera.

- **La grille des charges de l'immeuble** : une ligne par rubrique, une coche par objet, une clé par ligne, une
  répartition dans le temps par ligne.
- **Les rubriques convenues au bail**, avec leur date d'effet.
- **La période de décompte** de l'immeuble, et **ses coûts**.
- **Les jeux de paramètres par canton**, datés, modifiables, exportables et importables.

## Décisions en vigueur

Décisions du Project Lead du 26 décembre 2026.

- **Rubriques.** Les rubriques livrées sont le chauffage, l'eau et l'électricité ; l'utilisateur en ajoute, **frais de
  gestion du décompte compris**, qui sont une ligne ordinaire.
- **Coche.** Un objet vide, prêté ou occupé par le bailleur reste coché : sa part reste au bailleur, elle n'est jamais
  reportée sur les autres.
- **Clé**, par ligne : surface, volume, parts saisies, relevés.
- **Répartition dans le temps**, par ligne : au jour, ou par douze coefficients mensuels.
- **Relevés.** Kesh ne lit aucun compteur. Les index se saisissent, avec le numéro du compteur.
- **Production d'électricité sur place** : deux rubriques aux relevés, l'une pour l'électricité du réseau, l'autre pour
  l'électricité produite sur place. Le prix de la seconde est plafonné à 80 % du prix de référence : **un avis, jamais
  un refus**.
- **Le prix de référence est un prix daté**, avec sa date d'entrée en vigueur : il réemploie les prix datés des
  articles (Epic 70).
- **Rubriques convenues au bail**, avec une date d'effet : par défaut le début du bail ; une date antérieure au jour de
  la saisie est admise. Une rubrique non convenue est calculée, mais reste au bailleur.
- **Période de décompte** : douze mois au plus ; annuelle par défaut ; semestrielle possible par configuration. La
  période et les délais vivent **sur l'immeuble** ; le canton propose.
- **Un compte de charges par bâtiment.** Les projets ne sont qu'indicatifs : rien dans cet epic ne les lit.
- **Jeux de paramètres** : livrés, « fédéral » et « Vaud » — ce dernier sans ses douze coefficients tant qu'ils ne
  sont pas lus à la source. Chaque valeur porte sa source et sa date de vérification ; l'écran dit « proposé ». Un jeu
  saisi dans Kesh s'exporte pour être diffusé.
- **Pas de compte de produits à part pour l'électricité** pour l'instant.
- **Rien de cantonal dans le code** ; valeurs, listes et textes datés et modifiables.
- **Aide au petit bailleur** : parcours guidé, une phrase par choix, valeurs par défaut.

## Stories (projet)

| Story | Objet | Modules (≤ 5) | Migration |
|---|---|---|---|
| B-1a grille, serveur | rubriques de l'immeuble, coches, poids, numéro et date de vérification du compteur ; rubriques convenues d'un bail et leur date d'effet ; période, délais et compte de charges de l'immeuble | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `building_charge_items`, `charge_item_units`, `lease_charge_items`, colonnes de `buildings` |
| B-1b grille, écrans | la grille en parcours guidé ; les rubriques convenues sur la fiche de bail | `frontend/…/buildings`, `frontend/…/leases`, `kesh-i18n` | non |
| B-2a période et coûts, serveur | période de décompte en brouillon ; coûts au montant saisi ou « quantité × prix » ; proposition des lignes d'écriture du compte de charges du bâtiment ; avis de prix contre le prix de référence et le plafond ; reste au compteur d'entrée | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `charge_statements`, `charge_costs` |
| B-2b période et coûts, écran | saisie des coûts, rattachement des écritures proposées, avis | `frontend/…/buildings` ou un domaine neuf, `kesh-i18n` | non |
| B-3a jeux de paramètres, serveur | jeux datés par société ; import et export d'un jeu ; fichiers livrés « fédéral » et « Vaud » ; proposition d'un jeu à un immeuble selon son canton | `kesh-core`, `kesh-db`, `kesh-api`, `kesh-i18n` | **oui** : `charge_param_sets`, `charge_param_versions` |
| B-3b jeux de paramètres, écran | lecture, modification, version datée neuve, import, export ; source et date de vérification de chaque valeur | `frontend/…/settings` ou un domaine neuf, `kesh-i18n` | non |
| B-4 solde | dette de l'epic, plafond à fixer au lancement | selon la dette | non |

Sept stories. Chaque paire serveur et écran tient dans la borne de cinq modules.

### Règles visibles à écrire au manuel, par story

- **B-1a et B-1b.** Les quatre clés et ce que chacune demande (une surface, un volume, un poids, des relevés) ; un
  objet coché sans base pour la clé choisie : avis ; un objet vide ou prêté reste coché ; la rubrique convenue et sa
  date d'effet, proposée au début du bail ; une rubrique cochée pour un objet dont le bail ne la nomme pas : avis « sa
  part restera à votre charge » ; un bail au forfait ou « charges comprises » dans un immeuble à décompte : même avis ;
  la période de l'immeuble et ses délais, proposés par le jeu ; le compte de charges du bâtiment, un compte ne
  désignant qu'un bâtiment ; « seuls les frais que votre bail nomme peuvent être facturés au locataire ».
- **B-2a et B-2b.** Une période dure douze mois au plus ; deux périodes d'un immeuble ne se chevauchent pas ; un trou
  entre deux périodes : avis ; un coût négatif est admis (stock final d'un combustible) ; une facture à cheval sur deux
  périodes se partage en deux coûts ; Kesh **propose** les écritures du compte de charges du bâtiment, il ne les
  rattache jamais d'office ; une écriture déjà reprise ailleurs : avis ; des quantités de sous-compteurs supérieures à
  celle de la facture : avis ; un prix supérieur au prix de référence ou au plafond : avis ; « une réparation ou un
  remplacement n'est pas une charge du locataire » ; comment tenir le prix de référence dans un article et qui peut y
  saisir un prix à date passée.
- **B-3a et B-3b.** Un jeu **propose** ; l'immeuble porte la valeur ; modifier un jeu ne change ni un immeuble déjà
  réglé ni un décompte remis ; une version datée neuve plutôt qu'une valeur récrite ; ce que contient un fichier de
  jeu ; pour un autre canton, partir du jeu fédéral ; les douze coefficients, de somme 100, se saisissent depuis le
  tableau officiel du canton.

## Section de lancement (projet)

### Périmètre

La grille, les rubriques convenues, la période et ses coûts, les jeux de paramètres. Hors périmètre : le calcul des
parts, l'aperçu, le décompte imprimé, les factures et l'écriture d'imputation (chantier C) ; la lecture de compteurs ;
tout courrier ; un compte de produits propre à une rubrique ; un rythme de facturation propre à une rubrique.

### Modules et fichiers touchés

`kesh-core` (règles pures de la grille et des coûts), `kesh-db` (migrations, entités, dépôts, sauvegarde),
`kesh-api` (routes, export, audit), `kesh-i18n`, et le frontend (domaines des immeubles, des baux et des réglages).
Mêmes sites communs que tout epic à migration : sauvegarde et import, compte des tables de l'export, registre d'audit,
`docs/migrations-idempotence-audit.md`, guide de l'API, manuels.

### Migrations

Trois, une par story serveur, dans la même release : les tables arrivent avec le code qui les éprouve. Ajouts seuls ;
**aucune donnée écrite** : les jeux sont livrés comme fichiers d'import, rien à trier au registre des reprises de
données. Non breaking. La release fait monter `b` ; sauvegarde complète d'avant la mise à jour.

### Release visée

À fixer par le Project Lead ; cible proposée : mars 2027.

### Dépendances

- **Dépend de** : l'Epic 80 (immeubles, objets, baux) dans `main` ; l'**Epic 70** (prix datés des articles) dans
  `main`, pour le prix de référence. L'Epic 117 (acomptes, numéro provisoire) n'est pas une dépendance.
- **Bloque** : le chantier C.
- **Voisins** : les epics de la TVA du contributeur (question de l'électricité revendue au compteur) ; l'epic des
  pièces justificatives, réservé au contributeur : un coût pointe une ligne d'écriture, la pièce suivra sans
  changement du modèle.

### Issues

**#877**, qui reste ouverte jusqu'au chantier C. Les issues peu coûteuses des modules touchés se relèvent au
lancement.

## Questions au Project Lead

| N° | Question | Recommandation |
|---|---|---|
| B-Q1 | Un seul compte de charges par bâtiment, ou plusieurs (chauffage, eau, électricité) ? | **Un seul**, comme décidé : une colonne sur l'immeuble. Plusieurs comptes par bâtiment seraient une addition, le jour où le besoin vient. À faire dès maintenant, hors de Kesh : passer les coûts de 2027 sur un compte propre à chaque bâtiment. |
| B-Q2 | Un compte peut-il désigner deux bâtiments ? | **Non : refus.** Sinon Kesh proposerait les mêmes écritures à deux immeubles. |
| B-Q3 | Le prix de référence change en cours de période : Kesh découpe-t-il le coût ? | **Non.** Il compare au prix en vigueur au premier jour de la période et signale le changement ; l'utilisateur saisit deux coûts s'il veut deux prix. Cas rare pour une période d'année civile. |
| B-Q4 | L'article du prix de référence est-il un article ordinaire ? | **Oui**, sans type nouveau ni table neuve : c'est le réemploi demandé. Conséquence à accepter : il apparaît au catalogue, et un prix à date passée s'y saisit par l'administrateur. |
| B-Q5 | La source et la date de vérification par valeur tiennent-elles dans une colonne en JSON ? | **Oui** : elles ne servent qu'à l'affichage et voyagent avec le fichier du jeu. |
| B-Q6 | Le jeu « Vaud » propose-t-il la période du 1er juillet au 30 juin et le volume comme clé ? | **Oui**, si la lecture à la source le confirme ; l'immeuble garde le dernier mot. |

## Questions au contributeur de la TVA

- **Électricité revendue au compteur.** Chez un bailleur assujetti, l'électricité propre à l'objet serait imposable
  par nature, même facturée au décompte. Faut-il un code TVA propre à la rubrique, distinct du code du bail ? Le
  modèle ne le pose pas et ne l'interdit pas.

## Risques

| Risque | Parade |
|---|---|
| Les coûts de 2026 n'ont pas été passés sur un compte par bâtiment. | La proposition des écritures est une aide : un coût se saisit aussi à la main. |
| Les valeurs du jeu « Vaud » ont été lues sur copie. | Chaque valeur se vérifie à sa source avant d'être livrée ; une valeur non vérifiée n'est pas livrée. |
| L'Epic 70 n'est pas dans `main` au lancement. | B-2a attend ; B-1 et B-3 n'en dépendent pas. |
| Une rubrique aux relevés et une date d'effet en cours de période demandent un relevé à cette date. | L'aperçu du chantier C le demande ; le manuel le dit. |
| Trois migrations dans une release. | Leur ordre se contrôle sur une base peuplée par la dernière version publiée. |

## Matière TVA reçue du contributeur (2026-12-26), à reprendre au kickoff

Rien n'est décidé ici ; ce qui change le comportement se soumet au Project Lead.

- **Acompte de charges sur un passif** : il suit le bail, soumis à la TVA si le loyer l'est, exclu sinon. Seule la facture refuse aujourd'hui un compte qui n'est pas de produit : une exception bornée au compte de passif désigné suffit. L'imputation finale reste sans TVA ; attention au code par défaut du compte de produit, qui la compterait deux fois. Seul un complément facturé porte de la TVA.
- **Acomptes supérieurs à la part due** : note de crédit de décompte qui cite les factures d'acompte, au taux d'origine (art. 27 al. 4 et 41 LTVA ; Info TVA 16, ch. 2.5.1), remboursée ou déduite des loyers suivants. Kesh n'a pas ce document : l'avoir est total, et refusé sur une facture réglée. Story à prévoir. Pas de facture fournisseur au nom du locataire : la correction deviendrait de l'impôt préalable.
- **Électricité au compteur du locataire** : livraison imposable au taux normal, même si le loyer est exclu (Info secteur 17, ch. 6.3.2.2 et 8.4.3). La ligne doit pouvoir porter un autre code que le bail : un code par rubrique, celui du bail par défaut. L'électricité des locaux communs suit le bail.
- **Facture de plusieurs mois avec un code imposable** : admise si le taux est le même à la date de la facture et pour tous les mois couverts, refusée sinon avec la raison. Ouvre la porte levée par le repli de la 80-5a (AC-10), quand la TVA de la v0.30.0 sera dans `main`.
- **Loyer payé avant la date de sa facture** : l'avance d'un mois reste réservée aux loyers sans taxe, jugés sur le code de la ligne et non sur le montant.

## Complément TVA du 2026-12-27 : facture de plusieurs mois (contributeur chargé de la TVA)

- **Bail avec un code TVA** : une facture de plusieurs mois est admise si toute la période tient dans **une même année civile**, et si le taux du code est **le même au premier et au dernier jour** de la période. Sinon, refus avec la raison ; une période qui passe un 1er janvier demande une facture par année.
- **Code sans taux** (loyer exclu) : admis.
- **Assujettissement ou option en cours de période** : deux factures ; une phrase au manuel suffit, aucun contrôle.
- **Mise en œuvre** : après l'entrée de la TVA (Epics 86 et 87) dans `main`, avant la v0.31.0. D'ici là, le repli de l'AC-10 de la 80-5a reste : plusieurs mois pour les baux sans code TVA seulement, écrit en un seul endroit.
