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
| Cet epic | 25 à 35, à recompter fiche par fiche |

## Stories

| Story | Issues candidates (prémisses à relire au code) |
|---|---|
| 120-1-qrr-non-candidate | #2092 |
| 120-2-envoi-detache | #2273 |
| 120-3-facture-client | #1009, #1219, #1465, #1835, #2047, #2138, #2202, #2276, #1713 (reste éventuel) |
| 120-4-fournisseurs-ecritures-avoirs | #1018, #1019, #1214, #1649, #1765, #1848, #2134, #2224, #2227, #2231, #1213, #859, #1340 |
| 120-5-menu-session | #903, #1881, #1882, #1888, #2176, #2205, #2288 |
| 120-6-rappels-rapports-pdf | #2279, #2291, #2292, #2293, #1423, #1399, #1637, #1642, #2274, #2075 |

**Garde-fous** : ceux de la vague 1. Un commit et un test par issue ; une issue moins simple sort aussitôt (règle à décider, migration, code d'erreur neuf, module inattendu) ; cinq modules au plus par story. **Le calcul et les écritures de TVA ne changent pas** ; un fichier touché par la TVA se modifie hors de ses règles.

**Recoupement à la réunion** : l'Epic 70 (loyers, v0.33.0) change `InvoiceForm.svelte` et `pdf.rs` ; la branche des loyers reprendra cet epic. #1828 reste avec elle.

## Critères de fin

Ceux de l'Epic 119 ; captures des écrans changés hors du dépôt ; règles visibles au manuel.
