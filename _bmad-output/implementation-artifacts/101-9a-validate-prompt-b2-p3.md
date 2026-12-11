# 101-9a — prompt de la validation P3 de la boucle neuve (passe CIBLÉE, Haiku, contexte frais)

Dépôt : le worktree de la story (branche story/101-9-ecart-facture-seule). Lentille unique : **la remédiation de la P2** (commit a144f6ff1, partie 9a seulement), dont le diff aplati est `diff-9a-a144f6ff1.diff` dans le dossier des rapports. Fiche : `_bmad-output/implementation-artifacts/101-9a-seuil-ecart-reglable.md`. Rapport de la P2 : `validation-B2-P2-9a.md` (dossier des rapports).

Vérifie que chaque correctif tient, et qu'il n'en naît pas de défaut :
1. **M1** : le doc-comment prévu pour `difference_accounts` ne contient plus les jetons du `grep` de l'invariant ; la commande de l'invariant ne renvoie alors que les quatre fichiers admis. Copie la commande et les quatre fichiers.
2. **L1** : plus aucun faux précédent cité pour le `422`.
3. **L2** : AC6 b déclaré vrai par construction, M11 retirée, sans laisser de renvoi orphelin (`grep -nF "M11"`).
4. **L3** : le journal `migrations_upgrade_path.rs` l. 107-142 figure à la liste P6.
5. **L4** : R1236 retiré partout dans la fiche (`grep -nF "R1236"`), R1235 cite R255/R256 sans les répéter.

Pour tout finding CRITICAL ou HIGH, `grep -nF` obligatoire avec la sortie copiée. Lecture seule : tu n'écris que `validation-B2-P3-9a.md` dans le dossier des rapports. Interdits : aucune modification du dépôt, aucun commit, aucune commande `gh` qui écrit, ni `scripts/prepare-release.sh`, ni docker, ni compilation, jamais pkill/killall. Déclare les axes exercés et non exercés ; bilan chiffré CRITICAL/HIGH/MEDIUM/LOW en tête.
