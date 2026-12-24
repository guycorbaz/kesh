# Bilan de la release v0.29.0 — 2026-12-24

Bilan court. La v0.29.0 est une release `b` : elle porte deux migrations non breaking (`20261216000001_vat_documents`, `20261217000001_invoice_reverse_charge`) et change le contrat de l'API (points ⚠️ en tête des notes). Elle réunit la PR d'un contributeur, deux epics de corrections et la partie close d'un epic de sécurité. Les rétrospectives des Epics 85, 111 et 112 restent facultatives : elles sont proposées au Project Lead sur la page de décision.

## Ce qui est parti

- **Tag `v0.29.0`** sur le squash `3d809959e` de la PR de release #2213, posé le 2026-12-24 avec l'accord du Project Lead. L'image `gcorbaz/kesh:0.29.0` est publiée par `release.yml` ; le smoke du workflow rend `status=ok, db=true, version=0.29.0`. `kesh_version_min_required` reste à 0.17.6.
- **Epic 85** (PR #2208 d'un contributeur) : codes TVA sur les factures, les avoirs, les factures fournisseur et les articles, autoliquidation, numéro TVA du contact. Les conflits avec `main` ont été résolus sur la branche de release, sans toucher à la branche du contributeur.
- **Epic 111** (corrections, dont les plafonds de la facture fournisseur) et **Epic 112** (nettoyage).
- **Epic 113, partie close** : 113-1, 113-2, 113-4 et 113-5. Les 113-3 et 113-6 partent en v0.29.1.
- **Issues fermées par la release** : 64. Les quatre issues de sécurité de la release se ferment à la main après la mise à jour du NAS ; #1126 et #2053 restent ouvertes, traitées en partie.
- **PDF joints à la release** : manuels utilisateur et administrateur, brochures FR et EN, fiche technique FR et datasheet EN.
- **NAS** : en 0.28.0 au moment de ce bilan. La mise à jour revient au Project Lead ; la release porte des migrations : sauvegarde complète d'abord, retour par cette sauvegarde.

## Décompte au tag

Lecture du 2026-12-24 vers 12 h, sur toutes les issues ouvertes visibles par l'API : **798 ouvertes** (850 au tag v0.28.0, soit −52), **263 bugs** (283), **P1 : 5** (quatre corrigées par la release, fermées après la mise à jour du NAS ; une pour la v0.29.1), P2 : 54, P3 : 354, P4 : 325. L'objectif « moins d'issues ouvertes qu'au tag précédent » est tenu.

## Ce qui a marché

- **Tous les rouges du gate de la release ont été expliqués avant d'être corrigés**, chacun au code : une interaction entre deux epics sans conflit de texte (le taux de 100 % que la 111-1 testait, refusé par le contrôle des taux datés de l'Epic 85), et un test E2E qui lisait deux boîtes pendant le défilement d'un panneau.
- **La revue du code d'intégration a trouvé ce que les gates ne voient pas** : des phrases du manuel qui ne disaient plus exactement le code après la fusion. Elles ont été corrigées, puis relues par deux passes ciblées.
- **Le canal avec l'agent du contributeur a servi au diagnostic** : le défaut E2E préexistait sur la tête de sa PR, et l'échange a confirmé la mesure à retenir.

## Ce qui a coûté

- **Deux hypothèses fausses sur le test E2E** (polices, puis un premier correctif) avant la vraie cause, le défilement en douceur du panneau.
- **Un gate-ci complet de plus** : il s'arrête au premier binaire rouge, et le rouge d'interaction n'est apparu qu'au gate de la release.
- **Des phrases de manuel trop larges écrites par l'orchestrateur** pendant la remédiation de la revue d'intégration, reprises après une passe ciblée.

## Actions

1. **Lire les boîtes d'un panneau qui défile en un seul `evaluate`** dans les specs E2E (motif `boitesEnsemble`).
2. **Rejouer à l'intégration les tests de bornes d'un epic contre les contrôles neufs de l'autre** quand deux epics touchent la même pièce.
3. **Écrire une règle de remédiation au plus près du code**, portée et sens de l'écart compris, avant de la soumettre à la passe ciblée.
