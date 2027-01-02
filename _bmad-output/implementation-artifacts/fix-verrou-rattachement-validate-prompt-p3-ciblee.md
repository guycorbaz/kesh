# fix-verrou-rattachement — validation de la fiche, P3 (passe ciblée, Sonnet, contexte frais)

Une seule lentille : **la remédiation de la passe 2**, soit le commit qui ajoute ce prompt (`git log -1 --format=%H -- _bmad-output/implementation-artifacts/fix-verrou-rattachement-validate-prompt-p3-ciblee.md`, puis `git show` de ce commit). Fiche : `_bmad-output/implementation-artifacts/fix-verrou-rattachement.md`, branche `story/fix-verrou-rattachement`, arbre `<worktree>`. Rapport remédié : `$GATE_LOGS/verrou/validation-p2.md`. Lis d'abord `CLAUDE.md` (Review Iteration Rule).

Le code à lire est celui de la 0.33.0 : `git show local/reunion-033:<chemin>`, ou `main` une fois la 0.33.0 publiée.

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni `cargo`, ni `npm`, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de kill par motif.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Montage d'AC-1, étape 0** : avec une écriture plus récente, le geste de la banque finit-il sans le correctif, *E* étant tenue ? Suis `create_in_tx`, `next_number_for`, l'`INSERT` et l'`UPDATE bank_transactions`, pour `…/manual` **et** `…/accept` (règle). L'écriture ajoutée peut-elle fausser la garde du prestataire ou le compte des écritures ?
2. **Constat 2** : la phrase sur la numérotation est-elle exacte ?
3. **Documentation** : « Limites », index des codes et lignes laissées, contre `docs/api-external.md` ; commentaires cités contre le code.
4. **Manuel** (`docs/manual/`, PDF aplati compris : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : les règles que la fiche y porte restent-elles justes après cette remédiation ?
5. **Tâche 4 et release** contre `CLAUDE.md`.
6. **Cohérence interne** de la fiche après ces retouches ; dis si un constat est né du correctif précédent (recyclage).

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW, avec fichier:ligne et extrait ; toute absence ou présence affirmée s'appuie sur une sortie `grep -nF` copiée. Rapport : `$GATE_LOGS/verrou/validation-p3.md` (bilan chiffré, axes exercés et non exercés, constats). Un « 0 constat » sans la liste des axes ne compte pas. Réponse finale : bilan en cinq lignes.
