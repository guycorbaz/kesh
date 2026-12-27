# Story 77-10b : Manuel utilisateur, comptes PayPal, Stripe et Wise en langage clair (#1507)

Status: done

*Fiche refaite le 2026-12-27 (Opus 5.6), à l'ouverture du développement : l'Epic 82, qu'elle attendait, est publié, et deux sections sont entrées
depuis dans le chapitre (montant identique, code TVA à l'acceptation). La version du 2026-12-09 se lit dans l'historique du dépôt.*
Epic 77 (porteur : #1507). Documentation seule : aucune migration, aucun code de production, aucun changement d'API.

## Story

En tant qu'utilisateur qui tient un compte PayPal, Stripe ou Wise, je veux que le manuel dise comment créer ces comptes, quels fichiers Kesh lit
et comment rapprocher les transactions, afin de ne jamais écrire deux fois la même écriture.

## Périmètre

| Fichier | Sort |
|---|---|
| `docs/manual/fr/chapitres/utilisateur/comptes-prestataires.tex` | réécrit : seize sections en trois parties ; l'encadré « À revoir » sort |
| `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` | une ligne de plus à la note des chapitres réécrits |
| `docs/manual/fr/chapitres/utilisateur/annexes.tex` | version 0.24.0 : la règle dont la mention de version sort du corps |

Hors périmètre : la réconciliation bancaire, les règles d'affectation, la création d'un compte bancaire ordinaire, le multi-devises, la clé ou les
identifiants des téléchargements (manuel d'administration). Le chapitre y renvoie. **Aucune règle de TVA neuve** : la dernière section redit
en langage clair ce que l'ancien texte disait.

## Plan

Ce qui vaut pour les trois prestataires s'écrit une fois, en tête : déclarer un compte, traiter la revue, une transaction ne s'écrit qu'une fois,
annuler. L'ancien texte le disait trois fois. Suivent PayPal (importer, télécharger, lire la revue), Stripe (de même), Wise (exporter, importer,
lire la revue, paiement par carte converti), puis le montant identique et le code TVA.

**Étiquettes** : les neuf anciennes sont gardées. `sec:comptes-paypal`, `sec:compte-stripe` et `sec:comptes-wise`, que les autres chapitres citent à
propos de la revue, sont posées sur les sections « lire la revue ». Les filtres de règle, eux, sont à `sec:prestataire-revue` ; deux phrases de
`reconciliation-bancaire.tex` (création d'une règle, règle en devise) citent encore les anciennes : ce chapitre est pris ailleurs, si bien que la
puce *Règle* des sections PayPal et Wise renvoie aux filtres. À repointer avec la réécriture de la réconciliation. Neuves : `sec:prestataire-declarer`,
`sec:prestataire-revue`, `sec:prestataire-une-fois`, `sec:prestataire-annuler`, `sec:paypal-importer`, `sec:stripe-importer`,
`sec:wise-importer`, `sec:wise-carte`.

## Critères d'acceptation

- **AC1** : chaque règle porte un marqueur et sa preuve au code dans `77-10b-inventaire-regles.md` ; rien « à relever ».
- **AC2** : aucune règle utile de l'ancien texte perdue ; le sort de chaque passage est au même fichier.
- **AC3** : `langage-clair.py` : aucune phrase au-dessus du seuil, aucune erreur de structure ; « encaissement » admis dans les deux seuls libellés
  d'écran *Encaissement sans vente* et *Vente sans encaissement*.
- **AC4** : ni version, ni issue, ni code d'erreur dans le corps.
- **AC5** : le manuel se construit hors du dépôt, sans référence indéfinie ; pages regardées ; aucun PDF commité.
- **AC6** : tests qui lisent le manuel verts.

## Affirmations fausses ou imprécises de l'ancien texte

- Un compte du plan en devise « n'est offert qu'au compte PayPal » : Wise et Stripe l'admettent aussi.
- La case *Compte Stripe* « exclut la case *Compte PayPal* » : elle exclut aussi *Compte Wise*.
- Un virement Wise au-delà de cinq jours se rattachait « depuis la réconciliation » : un compte Wise n'y est pas proposé. Le bouton est sur la page Wise.
- L'annulation se faisait « depuis la réconciliation » ou sur la « page Wise » : le bouton est dans le détail du relevé importé.
- Le téléchargement Stripe n'avait « aucune limite de durée » : le début ne remonte pas à plus de trente ans.
- « Les monnaies à trois décimales ne sont pas servies » : prouvé pour le téléchargement seulement, et dit ainsi.
- La destination d'un retrait PayPal se changeait à l'acceptation : une destination préremplie ne se change pas.
- Une société non assujettie ne posait qu'un code hors champ ou de vente non imposable : l'achat sans impôt préalable est admis aussi.
- Un taux manquant s'ajoutait dans *Paramètres → TVA* : c'est *Paramètres → Taux de TVA*.
- Une facture fournisseur payée par un prestataire se réglait « par une écriture à la main » : la facture restait à payer. Et « par un compte
  interne », sans dire que le compte d'un solde en devise n'est pas offert.
- Une ligne *Aucune règle* ou *Encaissement sans vente* se traitait par une règle ou une écriture, sans réserve : si la vente est déjà aux livres,
  le produit comptait deux fois.

## Angles morts assumés

- Deux relevés de même nom dans un zip Wise : un seul est lu.
- Un frais de carte Wise passé seul avant son paiement, et le centime d'arrondi d'une conversion en deux morceaux : aucun compte n'est faux.
- « ß » et « ss » restent distincts entre deux libellés à l'écran.
- Les noms des rapports et des options chez PayPal, Stripe et Wise ne se prouvent pas au code ; ils viennent de l'ancien texte.

## Constats hors périmètre (textes d'écran, non corrigés)

- L'aide du filtre *Type chez le prestataire* donne `FEE-TRANSFER` en exemple : une ligne `FEE-` est toujours un frais, jamais une règle (#1665).
- Le lien *Écriture manuelle* d'une ligne à examiner n'ouvre que la liste des écritures.
- Le bouton *Annuler le rapprochement* manque aux pages PayPal, Stripe et Wise, d'où l'on vient. *Imports précédents*, par où passe l'annulation,
  ne montre que les vingt derniers imports, sans pagination : un rapprochement ancien n'y est plus atteignable.
- **Limites de Kesh** : *Rattacher à une écriture* n'existe que sur les lignes à examiner, ni sur les écarts, ni sur les propositions. Un paiement
  PayPal d'un type non reconnu comme vente (`General Payment`) n'est pas rapproché de sa vente, et rien ne le signale ; si une règle le reconnaît,
  la proposition compterait le produit deux fois. Le manuel dit le geste juste, Kesh n'avertit pas.
  La passe 2 l'a établi par lecture : c'est un défaut du code, suivi par l'issue #2302. Le manuel garde
  ses mises en garde (§ « Une transaction ne s'écrit qu'une fois », tableaux PayPal, filtre de type) : la correction de #2302 devra les adoucir.
- Le motif Wise d'un versement Stripe reçu après cinq jours conseille une écriture à la main, alors que l'écriture existe.

## Les écritures des factures payées par un prestataire, déroulées

Montants inventés. Solde en devise : 105.00 EUR, cours du mois 0.9500, facture de 100.00 CHF. Au cours proposé, 105.00 EUR valent 99.75 CHF.

**Facture client, solde en CHF** (frais 3.20)

| Écriture | Débit | Crédit |
|---|---|---|
| Règlement de la facture | compte de passage 100.00 | débiteurs 100.00 |
| À la main, au brut, identifiant au libellé | compte du solde 100.00 | compte de passage 100.00 |
| Frais, à l'acceptation | compte de frais 3.20 | compte du solde 3.20 |

Passage : 100.00 − 100.00 = **0.00** ; débiteurs soldés ; solde 96.80, comme chez le prestataire ; produit compté une fois, à la validation.

**Facture client, solde en EUR**

| Écriture | Débit | Crédit |
|---|---|---|
| Règlement de la facture | compte de passage 100.00 CHF | débiteurs 100.00 CHF |
| À la main, CHF remplacé | compte du solde 105.00 EUR = 100.00 CHF | compte de passage 100.00 CHF |

Passage : **0.00**. Mouvement de 105.00 EUR, égal à la transaction : le rattachement passe. Sans remplacer le CHF, 99.75 au crédit : reste 0.25.
L'écart de cours reste au compte du solde, que la réévaluation traite.

**Facture fournisseur, solde en CHF**

| Écriture | Débit | Crédit |
|---|---|---|
| Paiement par compte interne, compte du solde | créanciers 100.00 | compte du solde 100.00 |

Aucun compte de passage. Mouvement de −100.00 sur le compte du solde, égal à la transaction ; facture payée.

**Facture fournisseur, solde en EUR**

| Écriture | Débit | Crédit |
|---|---|---|
| Paiement par compte interne, compte de passage | créanciers 100.00 CHF | compte de passage 100.00 CHF |
| À la main, CHF remplacé | compte de passage 100.00 CHF | compte du solde 105.00 EUR = 100.00 CHF |

Passage : **0.00** ; facture payée ; mouvement de −105.00 EUR, égal à la transaction.

## Règles de TVA à relire après l'entrée des Epics 86 et 87

La section « Le code TVA à l'acceptation » (R244 à R269) décrit le code de cette branche, sans règle neuve. Surtout : les codes offerts et leur
origine (`t-origine`, `t-offerts`), la date de la TVA quand l'année se décompte selon les contre-prestations reçues, l'achat et sa présélection
*Aucune*, les refus, « Ce que Kesh ne code pas » et le recodage.

## Recoupements

- **`essai/0300-tva-41`** change deux paragraphes de `sec:tva-acceptation`, *Les refus* et *Les limites*. À la fusion : garder la présente rédaction ;
  dire à la règle « *Aucune* » qu'elle ne convient qu'à une opération sans TVA ou à un achat non déduit, et qu'une vente sans code sort du chiffre
  d'affaires déclaré ; dire à « Ce que Kesh ne code pas » que les codes d'acquisition et de correction ne comptent pas au décompte.
- **`epic/80-baux-loyers`** et **`story/116-6-nom-du-payeur`** ne touchent pas ce chapitre.
- La note de `bienvenue-dans-kesh.tex` : garder les lignes des deux côtés.

## Notes de version

- Manuel utilisateur : le chapitre « Comptes PayPal, Stripe et Wise » est réécrit en langage clair (refs #1507).

## Dev Agent Record

| Mesure | Avant | Après |
|---|---|---|
| Phrases | 326 | 742 |
| Mots par phrase, moyenne | 26,7 | 8,8 |
| Plus longue phrase | 102 mots | 25 mots |
| Phrases au-dessus du seuil | 144 | 0 |
| Paragraphes de plus de cinq phrases | 5 | 0 |
| Erreurs de structure | 37 | 0 |

- `langage-clair.py` : 16 sous-sections, 269 marqueurs distincts ; `glossaire` trouve « encaissement » deux fois, dans les deux libellés
  d'écran admis par AC3.
- L'ancien texte est repris phrase par phrase dans l'inventaire : 364 lignes (titres de paragraphe et points de liste compris), chacune avec son sort.
- Manuel construit hors du dépôt (`make user`) : aucune référence indéfinie ; les pages du chapitre regardées, de nouveau après la passe 1.
- Tests qui lisent le manuel : **verts**, lot unique du 2026-12-27 sur `785b00a7f` (les deux chapitres) : `kesh-db --lib le_manuel` 1 réussi,
  `textes_coherents` 81, `mcp_matrice_manuel` 2, `configuration_transmise` 35, `audit_route_registry` 14 ; 0 échec. Journal : `kesh-gate-logs/e77/77-5/lot-p1.log`.
- Mesures : `kesh-gate-logs/e77/77-10b/`.

## Change Log

- 2026-12-09 : fiche rédigée (Sonnet 5.5) par scission de la 77-10 décidée par Guy ; inventaire de 62 lignes repris de l'inventaire de la 77-10 (déjà remédié par les validations P1 et P2 de la 77-10 : #1665, 41 lignes « à relever » dont 33 ici). **Ce qui diffère de la 77-10** : la 77-10b ne crée ni le chapitre ni G29 (la 77-10a s'en charge) ; AC, tâches et mutations propres. Validation non commencée ; P1 (Opus) : `77-10b-validate-prompt-p1.md`.
- 2026-12-09 : passe ciblée (Sonnet) sur 903139faa, 0/0/2/5, remédiée en un lot. M1 : P3 (`FEE-TRANSFER`) est déjà retiré par la 77-10a (T0) ; reste ici P1, P2, P4, P5 et le retrait de l'encadré « À revoir » (T3). L3 : une seule branche `story/77-10-import-bancaire` pour les deux fiches. L5 : le relevé des redites est dressé par la 77-10a (T6), la 77-10b réécrit.
- 2026-12-09 : validation P1 (Opus) 0/1/1/4, remédiée en un lot, prémisses relues. H1 : l'Epic 82 réécrit `provider_accept.rs`, `routes/stripe.rs` et la page de revue : ligne Recoupements, T0 lit les Epics 82 et 94 à 98, **fiche mise en attente de l'Epic 82** (drafted). M1 : #1665 en refs seulement ; l'aide de l'écran porte le même exemple faux (noté, signalé à Guy). L1 : six motifs PayPal (R224), huit Stripe (R313), onze Wise (R409, sans nombre dans le chapitre). L2 : AC4, AC9 et mutation M2 par `grep` précis. L3 : P2 et P3 retirés de la table (propriété 77-10a). L4 : refus « début après la fin » (R230) et `DateOrderConflict` (R231) ajoutés ; R225 garde la valeur du filtre PayPal des deux côtés du renvoi ; 14 lignes relevées reportées. **Pas de passe suivante** tant que l'Epic 82 n'est pas entré.
- 2026-12-27 : fiche et relevé refaits sur la base actuelle ; développement ouvert (Opus 5.6).
- 2026-12-27 : chapitre écrit (Opus 5.6), statut `review`. Revue à lancer.
- 2026-12-27 : revue de code P1 (Sonnet, complète) 0/1/11/8 sur `563aeb4ab`, remédiée en un lot, prémisses relues au code. H1 : bloc « Une vente
  déjà passée » (rattacher, compléter le libellé, écarter la règle, facture de Kesh), liste fermée des six types PayPal rapprochés. M1 à M11 et L1 à L8
  repris ; L3 en partie : `reconciliation-bancaire.tex` est hors de nos bornes. L'ancien texte est refait phrase par phrase ; quatre pertes de plus
  rétablies (cours de la devise débitée, fichier en cause d'un envoi Wise, paiement par carte proposé sans une ligne, Assistant TVA). Règles non vues
  par la passe relues au code ; une correction : le recodage pose le code sans ajouter la ligne de TVA.
- 2026-12-27 : revue de code P2 (Opus, complète) 0/0/2/6 sur `871ff5b53`, remédiée en un lot, prémisses relues. M1, M2 : deux blocs séparés, facture client
  et facture fournisseur, le solde en CHF d'abord, la devise à part ; écritures déroulées ci-dessus. L1 à L6 repris. Règles qu'aucune passe n'avait vues,
  relues au code (numéros de `871ff5b53`) : R005 à R017, R072, R079 à R084, R132 à R136, R142 à R147, R171 à R176, R183 à R189. Deux précisées : R006 (l'unicité
  vaut par prestataire, hors comptes archivés) et R133 (d'autres colonnes que `source_id` sont exigées). Les autres sont exactes.
- 2026-12-27 : revue de code P3 (Sonnet, ciblée sur `871ff5b53..1db3840b1`) 0/0/0/4, L1 à L4 appliqués (texte seul) ; #2302 notée. **Revue terminée** :
  0/1/11/8 (Sonnet), 0/0/2/6 (Opus), 0/0/0/4 (Sonnet). Statut `done` au vert des tests qui lisent le manuel.
- 2026-12-27 : lot de tests vert, statut `done`.
