# Epic 121 — Nos défauts P3 et P4, vague 1 : prestataires et multi-devises

*Composé le 2026-12-28, accord de Guy du même jour.* Branche partie de `epic/120-bugs` (`f173cc39c`, la future 0.32.0).

**Release** : la première où il est prêt, après la 0.32.0. **Ni migration, ni route, ni champ de réponse, ni code d'erreur neufs, ni règle comptable changée.** **Un refus d'API neuf**, sous un code existant (#1476) : `PUT /bank-accounts/{id}` rend `409 PROVIDER_ACCOUNT_IN_USE` quand il pose un prestataire sur un compte bancaire ordinaire qui porte une transaction ou un lot de paiement. Ni CHANGELOG ni PDF dans les stories.

## But

Solder les défauts nés de nos epics 37 à 40 (multi-devises, PayPal, Wise, Stripe). La vague 2, l'Epic 122, prend les rapports, la TVA et les pièces.

## Règles

- Une issue est relue au code avant toute correction ; une prémisse fausse ou déjà réglée se ferme sur preuve.
- Une issue qui demande une migration, une règle comptable ou une décision de produit sort de l'epic.
- Chaque story ne joue que les tests de ses corrections. Le gate complet et l'E2E complet se jouent une fois, sur la réunion des cinq.

## Stories

| Story | Issues |
|---|---|
| 121-1 Lecture des fichiers et téléchargement | #1470, #1473, #1611, #1612, #1613, #1627 |
| 121-2 Réglages, acceptation, verrous | #1475, #1476, #1477, #1541, #1542, #1570, #1614, #1661, #1851 (classée P1) |
| 121-3 Écrans des prestataires et comptes bancaires | #1535, #1537, #1540, #1543, #1544, #1545, #1546, #1624 |
| 121-4 Multi-devises, serveur | #1280, #1281, #1290, #1293, #1294, #1302, #1303, #1307, #1308, #1311, #1323 |
| 121-5 Multi-devises, écrans | #1286, #1306, #1312, #1314, #1315, #1316, #1317, #1318, #1320, #1324, #1485, #1930 |

Soit **46 issues corrigées**.

**Décidées par le Project Lead le 2026-12-28** :

- #1476 : refuser. Un compte bancaire ordinaire qui porte une transaction ou un lot de paiement ne devient pas un compte de prestataire. Corrigée dans la 121-2.
- #1480 : comportement gardé. Un identifiant PayPal qui revient avec d'autres montants fait refuser toute la période téléchargée ; le manuel le dit.
- #1482 : fermée sans changement.

**Retirées, traitées par l'Epic 120** : #1630, #1493, #1625, #1635, #1888, #1319.

## À relire en premier

- **Verrous de la réconciliation.** L'acceptation PayPal, Wise et Stripe, et les sept gestes de `routes/reconciliation.rs`, rendent le verrou nommé d'un compte bancaire **après** leur commit, non avant. Un geste qui attendait pouvait passer une seconde écriture (121-2).
- **Quitter sans enregistrer.** Le formulaire d'écriture retient une saisie en cours, et la page se remonte quand on quitte vers la même route (`+layout.svelte`, 121-5).

## Dépendances

La publication de la 0.32.0. Aucun autre epic. L'Epic 122 passe après celui-ci : fichiers communs des prestataires, des écritures et des catalogues.
