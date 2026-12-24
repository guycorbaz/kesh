# 101-9a — prompt de la validation P2 (passe complète, Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/101-9-ecart-facture-seule, partie de epic/101-corrections-0270). Fiche : `_bmad-output/implementation-artifacts/101-9a-seuil-ecart-reglable.md` (lis-la en entier ; la fiche sœur `101-9b-ecart-facture-seule.md` et l'ancienne `101-9-ecart-facture-seule.md` pour le contexte). Lis d'abord `CLAUDE.md` en entier (§ Qualité du code, § Migration breaking policy, § Review Iteration Rule, « Toute règle visible s'écrit au manuel »).

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni test, ni `npm`, ni `cargo`, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

Décisions de Guy qui font foi (2026-12-11) : seuil réglable par l'administrateur seul, de 0 à 1 CHF, 0,05 par défaut ; un changement n'agit que sur les écritures futures, jamais sur les passées ; release v0.27.0 (migration).

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Prémisses au code** : chaque chemin, ligne, colonne, route, composant cité existe tel que la fiche le dit (sortie `grep -nF` copiée).
2. **Migration** : P1 à P8 de § Migration breaking policy (breaking ou non, audit d'idempotence, couplage positionnel, triage `POST_RESTORE_BACKFILLS` / `EXEMPT_MIGRATIONS`, schéma de test `crates/kesh-db/test-schema/`), date postérieure à toutes les migrations de `main`, de la PR #1997 (cinq migrations de la TVA) et des branches d'epic en cours ; CHECK 0..1 ; `DECIMAL(19,4)`.
3. **Règle métier** : le seuil n'est lu qu'à l'écran et jamais par le serveur — est-ce vrai et suffisant pour « les écritures passées ne sont pas touchées » ? Que fait un import d'installation, une sauvegarde `.keshbackup` et sa restauration ?
4. **Droits** : seul l'administrateur change le seuil (route, garde du rôle, refus et sa cause, test).
5. **Tests et mutations** : chaque AC a un test qui rougirait sans lui ; aucun test vrai par construction.
6. **Manuel** : chaque règle visible (bornes, défaut, qui peut, effet sur le futur seul, refus) a sa tâche au manuel ; marqueurs R1229 à R1233 libres (`grep -rn "% R12" docs/manual/` sur cette branche et sur `origin/epic/*`).
7. **i18n** : clés neuves dans les quatre locales, `sitesTotal`.
8. **Découpage** : la 9a se tient seule (aucune dépendance cachée à la 9b), cinq modules au plus.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Rapport : `validation-P2-9a.md` dans le dossier des rapports que l'orchestrateur te donne (bilan chiffré en tête, axes, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P2

9. **Findings de la P1** (`validation-P1-9a.md`, dossier des rapports, à lire APRÈS ta lecture) : chacun corrigé ou écarté avec preuve ? Défaut **né** de la remédiation `7cf5c79c6` (`git show 7cf5c79c6`) : lien de sortie 9a/9b, tests de comportement d'AC7, garde statique d'AC4 (liste close, sonde positive), colonne d'export en fin de ligne et son paragraphe de `docs/api-external.md` (ajout sans rupture : vrai ?), R1235 et R1236, textes du plafond réécrits (le bouton garde le libellé décidé par Guy, « Régler des factures… ») ? Signale tout recyclage.
