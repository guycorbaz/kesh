# Story 89-6 : solde de la dette de l'Epic 89

Status: done

Décision de Guy du 2026-12-06 : **aucune issue nouvelle** dans cette solde ; elle se réduit au bilan de la dette des
stories de l'epic. Aucun code ne change.

## Bilan

Périmètre : les issues numérotées à partir de #1900 que citent les fiches 89-1, 89-7 et 89-8, état lu sur GitHub le
2026-12-07, et les angles morts écrits dans ces fiches.

| Issue | Priorité | Origine | Sort |
|---|---|---|---|
| #1913 | P1 | 89-1 | corrigée par la 89-1 |
| #1933 | P3 | 89-7 | corrigée par la 89-7 |
| #1938 | P1 | 89-8 | corrigée par la 89-8 |
| #1934 | P3 | 89-7 | ouverte, « Plus tard » : filtrer le Catalogue par taux désactivé (demande de fonction) |
| #1935 | P3 | 89-7 | ouverte, « Plus tard » : `aria-expanded` du champ de compte sans `role="combobox"` |

**Reste donc : deux issues P3 ouvertes**, sans effet sur les comptes.

**Angles morts assumés** : ils restent dans les fiches (89-1 : L10, L11f, L13, L16 et volume du journal d'audit ; 89-7 :
création ouverte avant le chargement des taux, société sans taux actif, issue inconnue d'une désactivation ; 89-8 :
section *Angles morts*). Aucun ne s'ouvre en issue.

**Test lié à l'heure** : `frontend/tests/e2e/reminder-fees.spec.ts:307` échoue entre 00 h et 01 h à Zurich en hiver
(02 h en été) ; antérieur à l'epic, décrit par le commentaire de `sentAtFor`. Un E2E complet ne se juge pas sur ce test
s'il l'a joué dans cette fenêtre : le rejouer après.

**Recette de montée** (T8 de la 89-1) : à jouer au gate de la v0.25.0, avec le crochet `verifs-89-1.sh`.

## Change Log

- 2026-12-07 — Bilan écrit, `done`. Texte seul, sans gate.
