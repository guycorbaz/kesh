# Epic 120 — Bugs, vague 2 (v0.32.0)

**Kickoff** : 2026-12-28. **Branche** : `epic/120-bugs`, partie de l'assemblage de la v0.32.0 (TVA, Epic 41, Epic 115). **Release visée** : v0.32.0. **Sans migration.** La release ne l'attend jamais : à la coupure, une story non close sort vers l'epic suivant.

Suite de l'Epic 119 (`epic-119-bugs-simples.md`, § *Vague 2*, *Réponses de Guy* et *Dérogation*, qui valent ici).

## Décisions de Guy (2026-12-28)

- Descendre **sous 700 issues ouvertes** : 728 après la v0.31.0.
- Prendre **un ou deux bugs compliqués** : #2092 (120-1) et #2273 (120-2).

## Objectif

| Source | Issues fermées |
|---|---|
| Déjà dans la v0.32.0 (TVA, pièces, factures externes, suite de bugs) | 12 |
| Campagne de vérification (#1114 à #2319, et demandes de fonctions) | selon les preuves |
| Cet epic | 80 au plus (les issues du tableau ci-dessous) ; #859 garde un second point, à ouvrir à part |

## Stories

| Story | Issues candidates (prémisses à relire au code) |
|---|---|
| 120-1-qrr-non-candidate | #2092 |
| 120-2-envoi-detache | #2273 |
| 120-3-facture-client | #1009, #1219, #1465, #1835, #2047, #2138, #2202, #2276 |
| 120-4a-fournisseurs-et-champs-coupes | #1018, #1019, #1649, #1214, #1765, #1340 |
| 120-4b-ecritures-et-avoirs | #2224, #2231, #1848, #2134, #1213, #2227, #859 (avoir) |
| 120-5a-menu | #1881, #1882, #2176, #2205, #1888 |
| 120-5b-session | #2288, #903 |
| 120-6a-rappels-et-rapports | #2279, #2291, #2292, #2293, #2274, #1637, #1642, #2075 |
| 120-6b-montants-a-droite | #1423, #1399 |
| 120-7a-noms-et-documents | #2284 (P1), hors dépôt de TVA |
| 120-7b-imports-et-petites-dettes | #2301, #2281, #2232, #2294 |
| 120-7c-document-fournisseur | #2283, #2285, #2317 |
| 120-8-tests-et-dette-devises | #1289, #1295, #1297, #1298, #1299, #1301, #1321, #1326, #1420, #1474, #1319, #1257, #1422 |
| 120-9-tests-et-documentation-prestataires | #1701, #1702, #1598, #1567, #1672, #1579, #1630, #1493, #1566, #1575, #1576, #1577, #1625, #1635, #1636, #1638, #1749, #1751 |
| 120-10-noms-des-pieces-de-tva | #2287, #2284 (P1, part du dépôt de TVA) ; suite de la 120-7a |

Quinze stories, au-delà de la borne habituelle : elles sont indépendantes, et une story non close à la coupure sort de l'epic sans retarder la release.

**Garde-fous** : ceux de la vague 1. Un commit et un test par issue ; une issue moins simple sort aussitôt (règle à décider, migration, code d'erreur neuf, module inattendu) ; cinq modules au plus par story. **Le calcul et les écritures de TVA ne changent pas** ; un fichier touché par la TVA se modifie hors de ses règles.

**Recoupement à la réunion** : l'Epic 70 (loyers, v0.33.0) change `InvoiceForm.svelte` et `pdf.rs` ; la branche des loyers reprendra cet epic. #1828 reste avec elle.

## Critères de fin

Ceux de l'Epic 119 ; captures des écrans changés hors du dépôt ; règles visibles au manuel.
