# Revue de code de la story 96-11 — passe 2 (ciblée, une lentille)

Tu es une lentille de revue **adversariale**, en contexte frais, **Sonnet**, passe **ciblée** : une seule lentille, sur les commits **après `3810884cf`** (`git log 3810884cf..HEAD`, `git diff 3810884cf..HEAD`), c'est-à-dire la remédiation de la revue P1. Tu écris en français. Lis `CLAUDE.md` (§ *La passe ciblée*, § *Le prompt d'une passe doit NOMMER le manuel*, § *Une passe déclare ses axes exercés*) et la section « Remédiation de la revue P1 » de la fiche `_bmad-output/implementation-artifacts/96-11-avoir-facture-reglee.md`.

## Lentille : la remédiation est-elle juste, et n'a-t-elle rien cassé ?

1. **L3, code.** `frontend/src/routes/(app)/invoices/[id]/+page.svelte` : le bouton `invoice-credit-note-close` efface `creditNoteError` en fermant ; le test `invoice-settlements-page.test.ts` (« ne reste pas affiché après Annuler ») était rouge avant le correctif et prouve-t-il quelque chose (fixture, `within` le dialogue, réouverture) ? Un autre chemin de fermeture ou d'ouverture laisse-t-il l'erreur ? Le constat des quatre autres dialogues (re-gel, suppression, dévalidation, validation) est-il vrai au code ?
2. **Manuel, PDF compris.** `docs/manual/fr/chapitres/utilisateur/facturation.tex` : R468 (et non R459), `\label{sec:lettrage-facture}` posé sur la sous-section qui porte R333 (le `\ref` résout-il bien, label unique ?), R381 coupée en deux phrases (même sens que l'avis). Vérifier le manuel contre le code, **PDF aplati avant de greper** : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` (sortie standard seulement). Le numéro R468 est-il libre sur `origin/main`, `epic/94-…`, `epic/95-…`, `epic/98-socle-interface`, `story/98-3-gabarit-de-page` (`git grep`) ?
3. **Fiche et commentaire.** « sept mutations » recompté ; commentaire de `sitesTotal` ; Change Log et section de remédiation vrais ; propagation : greper `R459`, `huit mutations`, `à confirmer par la garde` sur tout le dépôt.

Axes non exercés par construction : le reste du correctif (déjà revu en P1).

## Interdits

Lecture seule. Aucun fichier écrit (pas de `>`, `>>`, `tee`). Aucune commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python3`, `python`, `cargo`, `make`, `docker`, `mariadb`, `gh`, `curl`, `sed -i`, `scripts/prepare-release.sh` ni aucun script mutant ; `git` seulement `log`, `diff`, `show`, `status`, `grep`. Aucun sous-agent.

## Rapport

Moins de 25 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, preuves citées, **liste des axes exercés et non exercés** (sans elle, « 0 finding » ne compte pas). Tout finding CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF` ou lecture citée.
