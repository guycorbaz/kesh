# fix-2071 — validation de la fiche, P1 (passe complète, Opus, contexte frais)

Tu valides, en adversaire, la fiche `_bmad-output/implementation-artifacts/fix-2071-suppression-niveau-rappel.md` (issue #2071 : supprimer un niveau de rappel renumérote les suivants, mais ni les modèles d'e-mail par niveau ni les rappels envoyés ne suivent), selon le workflow `bmad-create-story` en mode *validate* (invoque le skill, étapes dans l'ordre). Première passe. Lis d'abord `CLAUDE.md` en entier (Pattern batch, Versions de l'API, « Toute règle visible s'écrit au manuel », Review Iteration Rule, « Les cas rares s'écrivent », « Un défaut qui perd ou altère des données est un P1 »).

Worktree : `/home/gcorbaz/devel/kesh-fix2071`, branche `fix/2071-suppression-niveau-rappel`. Décision de Guy du 2026-12-12 : v0.27.0 ; correction la plus simple, **refuser la suppression d'un niveau tant qu'un modèle propre ou une facture en cours de rappel en dépend**. Les questions Q1-Q4 de la fiche sont ouvertes : juge-les, ne les tranche pas.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Le refus protège-t-il exactement les cas de #2071 ?** Définition de « facture en cours de rappel » (`status='validated'`, `paid_at IS NULL`, suspendues comprises, niveau courant `>= K`) relue contre le calcul réel du niveau courant et du niveau suivant (rappels annulés, factures annulées, avoirs, paiements partiels, factures soldées puis rouvertes) ; modèles `level_number >= K` (type, langue, générique 0) ; un cas qui fausse encore le texte ou la progression = constat.
2. **Tous les chemins de suppression** : route, éventuelle surface MCP, import ou restauration d'une installation, remise à zéro, suppression en cascade d'une société : inventaire clos, chacun « refuse » ou « n'en a pas besoin, parce que ».
3. **Transaction et concurrence** : ordre version → comptage → suppression, verrou sentinelle, envoi de rappel ou enregistrement de modèle concurrent (l'angle mort écrit est-il vraiment rare et sans effet sur les données ?).
4. **Contrat** : 409 `DUNNING_LEVEL_IN_USE`, `details`, quatre locales, `c` ; cohérence avec les refus voisins du même domaine.
5. **Écran** : panneau gardé ouvert, refus lisible avec les deux nombres ; recette visuelle prévue.
6. **Critères d'acceptation, tests et mutations** : chacun rougirait sans le code gardé.
7. **Manuel** (`docs/manual/fr/`, PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : la règle du refus écrite ; recoupement avec la 77-19b (`story/77-19-admin-premier-demarrage`, phrase « Sa suppression, elle, n'est jamais refusée » et voisines) et ce que la fiche propose (Q4) : tenable pour la v0.27.0 si la 77-19b n'y entre pas ? marqueurs R1286-R1291 libres sur toutes les branches distantes (plages réservées R1269-R1285, R1300-R1549).
8. **Questions et angles morts** : bien posés, recommandation motivée.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/fix2071/validation-P1.md` (bilan chiffré, axes exercés et non exercés, constats, recommandation). Réponse finale : bilan en dix lignes.
