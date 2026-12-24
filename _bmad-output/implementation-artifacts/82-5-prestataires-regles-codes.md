# Story 82-5 : Prestataires et règles de rapprochement codés

Status: split

<!-- Fiche mère, découpée à sa création (2026-12-05, règle de splitting préventif appliquée dès la fiche, choix
     C-82-5-1). Ses deux filles portent les AC, les tâches et les notes de développement :
     - `82-5a-prestataires-regles-codes-serveur.md` — le serveur (calcul, écriture codée, revue, corps d'acceptation) ;
     - `82-5b-prestataires-regles-codes-ecrans.md` — les écrans (revue des prestataires, propositions de
       rapprochement), le manuel, les captures et l'E2E.
     Cette fiche garde le contexte commun, les dépendances, la décision de découpage et les choix communs. -->

**Epic** : 82 — Saisie assistée et recodage (fichier `_bmad-output/planning-artifacts/epic-82-saisie-recodage.md` ;
conception § 12, ligne TVA-2.5). **Branches** : `story/82-5a-prestataires-regles-codes-serveur`, puis
`story/82-5b-prestataires-regles-codes-ecrans`, parties de `epic/82-saisie-recodage`. **Issue** : refs #1605 (aucune
fermeture : la conception ferme #1605 en TVA-3.1, quand le formulaire lira les lignes codées ; commits et PR en
`refs #1605`). **Migration** : aucune (une fille qui en exigerait une serait un défaut de la fiche).

## Story

En tant qu'**utilisateur assujetti à la TVA qui importe ses transactions PayPal, Stripe ou Wise et applique des règles
de rapprochement**,
je veux qu'à l'acceptation **le code TVA du compte de contrepartie soit proposé**, que je puisse le **corriger avant
d'accepter**, et que **la ligne de TVA soit écrite quand la méthode de l'année l'exige**,
afin que **les ventes et les achats passés par un prestataire ou une règle entrent dans le décompte tiré du grand
livre** (#1605 : aujourd'hui, le rapport de TVA est vide de ces opérations).

## Contexte commun

- **Conception** (hors dépôt, citée « conception ») : § 0 principes 3 (« le compte propose, la ligne décide »), 4 (le
  réglage de l'année gouverne) et 6 (« un appariement propose, il ne crée jamais ») ; § 1.3 (ordre de proposition :
  code saisi, article, défaut du compte, équivalent pour la méthode ; contrôles ; « Kesh ne recalcule pas ») ; § 1.4
  (TDFN et taux forfaitaire : la ligne de vente porte le code, **TVA comprise**, et **aucune ligne de TVA**) ; § 1.5,
  dernier point (une écriture de banque ou d'import de prestataire est datée du paiement : **rôles ordinaires**, même
  en mode « reçu ») ; § 3.1 (déductibilité : la part non déductible va au compte de la charge) ; § 9.2, ligne TVA-2
  (ajouts, type `c`) ; § 12, ligne 2.5.
- **Inventaire du code** (hors dépôt) § 4 : « Imports de prestataires PayPal, Stripe, Wise : « Aucun code TVA »
  (`provider_accept.rs:58-65`) ; deux lignes par transaction » ; « Banque (… règles de rapprochement) : aucune TVA. Une
  règle de rapprochement peut proposer un compte de contrepartie, pas une ventilation de TVA. » ; § 7 : « Ses ventes …
  venues de PayPal, Stripe, Wise … n'entrent pas dans le rapport TVA … (#1605) ».
- **#1605** (relue dans `plan.md` § 1 et `inventaire-code.md` § 7, sans accès à GitHub) : rapport de TVA vide malgré
  des écritures Stripe, PayPal ou Wise — toute vente qui n'est pas une facture Kesh est hors du décompte. Cette story
  en livre la moitié « saisie » (les lignes codées) ; la moitié « rapport » est TVA-3.1, qui la ferme.

## Décision de découpage (règle de splitting préventif, appliquée dès la fiche)

Modules touchés par la story entière : `kesh-core` (calcul TVA comprise, plan de codage), `kesh-reconciliation`
(propositions et revue), `kesh-api` (acceptation, écriture, revue, corps), `kesh-i18n` (catalogues des écrans),
`frontend` (deux écrans) — **six** avec `kesh-db`, **certain** *(validation P4 de 82-5a : deux lectures, `company_invoice_settings::find_by_company` — réglages de facturation sans création ni verrou, partagée avec 82-1a, C-82-1a-11 — et le défaut du compte de contrepartie ; le compte de TVA désigné, lui, se choisit par `compte_tva_designe`, qui vit dans `kesh-api`, décision C-82-0-5 ; 82-5a compte quatre modules, la story entière six)*. La story est en outre longue :
quatre chemins d'écriture, la revue, le corps d'acceptation, deux écrans, le manuel et l'E2E. Elle est donc découpée
(choix **C-82-5-1**), sur le patron de 81-4 / 81-5 (serveur, puis écrans) :

| Fille | Contenu | Modules |
|---|---|---|
| **82-5a** — serveur | calcul TVA comprise et plan de codage (purs) ; lignes codées à l'acceptation (frais, règle et paiement par carte groupé des prestataires ; règle du rapprochement bancaire) ; proposition montrée par la revue et par les propositions de rapprochement ; champ `vatCodeId` du corps d'acceptation ; refus par proposition ; audit ; `docs/api-external.md` | `kesh-core`, `kesh-db` (deux lectures : `find_by_company`, défaut du compte), `kesh-reconciliation`, `kesh-api` — quatre (validation P2 ; liste complétée à la validation P5 de 82-5a) |
| **82-5b** — écrans | colonne « Ce qui sera fait » de la revue des prestataires et propositions de règle du rapprochement : code proposé, ligne de TVA annoncée, choix d'un autre code ou « sans code » avant d'accepter ; libellés des refus ; manuel FR ; captures ; E2E | `frontend`, `kesh-i18n` (deux) |

82-5b dépend de 82-5a (forme de la revue et du corps). Chaque fille a sa section **Dépendances** et sa tâche T0.

## Correspondance avec les filles

| Exigence de la story | Fille |
|---|---|
| code proposé par le compte de contrepartie, à la date, selon la méthode (81-4b `proposer_code`) | 82-5a AC-2, AC-3 |
| ligne de TVA si la méthode l'exige (effective), aucune en TDFN ou taux forfaitaire, aucune hors assujettissement ; la ligne d'**impôt préalable**, calculée du montant payé, seulement sur un code choisi explicitement (C-82-5-22) ; compte de TVA désigné aux réglages de facturation (C-82-5-5) | 82-5a AC-1, AC-2, AC-4 |
| montant TTC, arrondi et ligne qui absorbe l'écart | 82-5a AC-1 |
| refus de TVA d'une proposition dans `failed[]` (*Pattern batch*) | 82-5a AC-6 |
| proposer, ne jamais imposer : correction avant l'acceptation | 82-5a AC-5 (corps) ; 82-5b AC-1, AC-2 (écran) |
| manuel, i18n, captures, E2E | 82-5b |

## Choix communs (numérotation unique pour la story et ses filles)

- **C-82-5-1** — Découpage en 82-5a (serveur) et 82-5b (écrans). *Contexte* : six modules dont `kesh-db` (deux lectures), story longue. *Retenu* : découpage dès la fiche, patron 81-4 / 81-5. *Écarté* : une
  story unique avec dérogation (une fiche de plus de quatre chemins d'écriture et deux écrans, où une passe de revue
  ne tiendrait pas le tout). *Réversible* avant la validation de 82-5a.
- **C-82-5-2** — **Périmètre des chemins codés** : ceux où **une règle ou un réglage choisit la contrepartie** et où
  Kesh écrit l'écriture : frais (`fee`), règle (`rule`) et paiement par carte groupé de Wise (`card_group`) des
  prestataires, règle du rapprochement bancaire (`accept_one_rule`). **Exclus** : `link_entry` (aucune écriture : la
  vente rattachée se code à sa propre écriture, par la saisie de 81-5a ou le recodage de 82-3) ; `conversion`,
  `withdrawal` et le versement Stripe (`payout`) (comptes d'actif, virements entre comptes propres, hors champ de la
  TVA) ; `POST /reconciliation/manual` et `…/split` (contrepartie et montants saisis par l'utilisateur, au même titre
  qu'une écriture manuelle : relève de l'assistant de 82-1 ou du recodage ; issue à ouvrir, texte au registre :
  « Rapprochement manuel et éclatement : proposer le code et la ligne de TVA comme 82-5 ») ; les **règlements de
  factures** (`invoice`, `supplier_invoice`, `invoice_group`, `supplier_invoice_group` : la TVA est portée par le
  document) — leurs lignes d'écart sur un compte choisi et de produit des frais de rappel restent sans code, limite
  écrite, issue à ouvrir (texte au registre : « Règlements groupés : coder la ligne d'écart et celle des frais de
  rappel ») ; les lignes de **frais** et d'écart de change d'un paiement par carte Wise groupé (C-82-5-12 de 82-5a).
  L'inventaire clos, genre par genre, est aux Dev Notes de 82-5a *(complété à la validation P1 de 82-5a)*.
  *Réversible* : un chemin de plus appelle la même fonction.

## Questions produit (communes)

- **Q-82-5-1** — Les services étrangers payés par un prestataire (abonnements, publicité en ligne) relèvent de l'impôt
  sur les acquisitions (art. 45 LTVA, conception § 3.1, chiffre 38x). 82-5a ne les code pas automatiquement (C-82-5-8) :
  la ligne reste sans code et va au recodage. Faut-il, dans un epic suivant, écrire aussi les deux lignes de
  l'acquisition (TVA due et impôt préalable) ? Proposition suivie : non dans cette story.
- **Q-82-5-2** — #1605 reste ouverte à la fusion de 82-5 (elle se ferme en TVA-3.1). Confirmer.

## Change Log

- 2026-12-05 — Fiche créée (agent de fiche, mode non interactif) et découpée dès sa création (C-82-5-1) ; contexte
  établi au code du worktree `epic/82-saisie-recodage` (`4b904e8f6`) et dans les fiches 81-3, 81-4a, 81-4b, 81-5a et
  88-1b.
- 2026-12-05 — Validation P1 de 82-5a : C-82-5-2 complété (règlements de factures et frais du paiement par carte Wise
  groupé, exclus et nommés ; renvoi à l'inventaire clos de 82-5a). Statut inchangé (`split`).
- 2026-12-05 — Validation P2 de 82-5a : décompte des modules corrigé (`kesh-db` certain, quatre modules pour 82-5a, six pour
  la story entière) ; C-82-5-5 (compte de TVA désigné, C-82-0-5) et C-82-5-22 (impôt préalable calculé, jamais par une
  proposition implicite) sont dans la fille. Statut inchangé (`split`).
- 2026-12-05 — Validation P3 de 82-5a : correspondance « ligne de TVA » complétée (impôt préalable calculé seulement
  sur un code choisi, C-82-5-22 ; compte de TVA désigné, C-82-5-5). Statut inchangé (`split`).
- 2026-12-05 — Validation P4 de 82-5a : décompte des modules rectifié (`kesh-db` : `find_by_company` et le défaut du compte ;
  le compte de TVA désigné vit dans `kesh-api`) ; C-82-5-27 (plan calculé à l'application et à la revue) et C-82-5-28
  sont dans la fille. Statut inchangé (`split`).
- 2026-12-05 — Validation P5 de 82-5a : tableau de découpage, la ligne de 82-5a nomme ses quatre modules (`kesh-db` y
  manquait, seul le décompte le disait). C-82-5-29 (`category` et `role` dans la vue de TVA) et C-82-5-30 (code choisi
  sur une contrepartie en devise refusé) sont dans la fille. Statut inchangé (`split`).
