# Story 95-2 — revue de code P2, passe ciblée

- **Modèle : Haiku** (P1 : Opus ; développement : Sonnet). Contexte frais, une seule lentille.
- **Périmètre** : le seul commit de remédiation de la P1 (`git log -1` de la branche `story/95-2-validation-facture-immuable`). Texte seul : manuel, glossaire, fiche, `sprint-status.yaml`, prompts.
- **Interdits** : n'écrire aucun fichier ; ni `git commit`, `git push`, `git checkout`, `git stash`, ni `make`, `cargo`, `npm`, ni `scripts/prepare-release.sh` ou tout autre script qui écrit. Aucun sous-agent.

## Axes

1. **Manuel** : `docs/manual/fr/chapitres/utilisateur/facturation.tex`, la phrase « Les causes de refus et ce qu'il faut faire sont au tableau de… ». Le tableau de la section `sec:suppression-facture` donne-t-il les causes et la conduite à tenir ? Les causes citées dans le paragraphe y figurent-elles ? Le PDF versionné (`docs/manual/fr/user-manual.pdf`, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) porte l'ancien texte jusqu'à la release : ce n'est pas un finding.
2. **Glossaire** : `docs/i18n-glossaire.md`, ligne « immuable ». Contrôler par `grep -rniE 'immuable|unveränderlich|immutabil|immutable' crates/kesh-i18n/locales` qu'elle est exacte dans les quatre langues.
3. **Propagation** : « et leur message » ailleurs dans les chapitres du manuel pour ce tableau ; « Opus 5.5 » encore donné comme modèle du développement.
4. **Fiche et `sprint-status.yaml`** : Change Log exact, YAML lisible par un parseur, aucune mention périmée sur les lignes `epic-95` et `95-2`.

## Forme

Tout finding cite la ligne lue (`grep -nF`). MEDIUM ou plus exige une conséquence réelle prouvée. Rendre le décompte C/H/M/L, les findings avec leur correctif, et la liste des axes **exercés et non exercés**, obligatoire même à 0 finding.
