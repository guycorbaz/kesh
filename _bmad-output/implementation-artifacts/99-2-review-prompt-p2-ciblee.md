# Prompt de la revue de code, passe ciblée — story 99-2 (#1985)

Passe **ciblée** (une seule lentille), **modèle Sonnet**, **contexte frais**, sur **le seul commit de la dernière remédiation** (le commit « 99-2 : remédiation de la revue P1 », tête de la branche `story/99-2-fiche-contact-deux-colonnes` ; `git show HEAD`). Remédiation de la P1 (Opus, 0/0/0/2) : aucun code de production.

## Lentille

Le cas E2E « Géométrie de la grille » de `frontend/tests/e2e/contact-form-layout.spec.ts` et l'angle mort écrit à la fiche : le cas prouve-t-il encore ce qu'il dit (colonnes côte à côte, ni débordement sur l'autre colonne ni hors du formulaire) sans l'assertion retirée ; l'angle mort (« un nom sans espace très long peut dépasser l'avertissement IDE ») est-il un cas rare qui ne fausse ni comptes ni données, et la fiche (§ *Angles morts assumés*, Change Log) le dit-elle exactement ? Le Change Log donne-t-il des chiffres justes (7 cas E2E, captures it-CH et en-CH) ? Aucune mention restante d'un test « M8 » ou « Débordement » ailleurs (`grep -rn "Débordement" frontend _bmad-output`) ? **Manuel** : aucun changement ; confirme par `git show HEAD --stat` qu'aucun fichier de `docs/manual` (PDF compris, aplatis avec `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` si tu en lis un) n'est touché.

## Interdits

Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree` ; pas de `sed -i`, de redirection ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `vitest`, `playwright`, `docker`, `make`, `curl`, ni de `scripts/prepare-release.sh` ou d'autre script mutant. Aucune écriture sur GitHub, aucun sous-agent.

## Livrable

Décompte **C / H / M / L**, chaque finding (fichier, ligne, preuve, correctif), puis les axes **exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
