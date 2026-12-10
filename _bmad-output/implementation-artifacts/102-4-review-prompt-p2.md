# 102-4 — revue de code P2, passe ciblée (contexte frais)

Lecture seule : aucun fichier écrit hors du rapport `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/revue-P2-ciblee.md` ; ni commit, ni push, ni script mutant ; `gh` en lecture.

Objet : le seul commit `29026cd27` (diff : `/home/gcorbaz/devel/kesh-gate-logs/e102/102-4/diff-revue-p2-ciblee.patch`), remédiation de `revue-P1.md` (même dossier), worktree `/home/gcorbaz/devel/kesh-102-4`.

Lentille unique : **la phrase modifiée de l'avis (`sauvegarde-et-restauration.tex:5`, R1215) est-elle vraie au code et au manuel ?** Vérifie : le lien « Restaurer une sauvegarde » n'est montré qu'aux étapes 0 à 2 de l'assistant, à l'Administrateur (`frontend/src/routes/onboarding/+page.svelte:70-81`) — « sur une installation neuve » est-il juste ? ; l'ancien `.env` est-il bien requis par `sec:restauration-machine-neuve` (même fichier) ; `sec:mise-a-jour` est bien « Mise à jour de Kesh » ; `\keshpath` existe (`docs/manual/shared/kesh-style.sty`). Manuel PDF : compile une copie hors du dépôt (`/tmp/claude-1000/s/832623881637/scratchpad/102-4-p2/`, `make` ou `latexmk` sur une copie de `docs/manual/`), aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) et grepe la phrase ; aucun `??`.

Rapport : findings C/H/M/L avec preuve fichier:ligne, puis **axes exercés et non exercés**.
