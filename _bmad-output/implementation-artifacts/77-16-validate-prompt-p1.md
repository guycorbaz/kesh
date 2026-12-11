# Prompt de la passe de validation P1 — fiche 77-16 (À propos de ce manuel, Présentation de Kesh)

Passe **complète** (non ciblée, c'est la première), **modèle Opus**, **contexte frais**. La fiche vient d'être rédigée ; tu n'as
rien à reprendre d'une passe précédente.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-16-admin-a-propos-presentation.md` et son
relevé `77-16-inventaire-regles.md` (worktree de la branche `story/77-16-admin-a-propos-presentation`). Ils préparent la réécriture en
langage clair de `a-propos-de-ce-manuel.tex` et `presentation-de-kesh.tex`
(`docs/manual/fr/chapitres/administration/`). **Rien ne se réécrit** : tu juges la fiche ; tu ne modifies aucun fichier du dépôt.

Lis d'abord : `CLAUDE.md` (§ *Ce qu'impose la production*, § *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des
défauts*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md` (cité dans ce prompt, comme l'exige la règle D10),
le fichier d'epic `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`, la fiche modèle
`77-17-admin-prerequis-installation.md` et les chapitres réécrits `installation.tex`, `prerequis-systeme.tex`,
`utilisateur/bienvenue-dans-kesh.tex`, puis la fiche à valider et les deux chapitres actuels.

## Axes (tous obligatoires)

1. **Chaque ligne de l'inventaire contre la source.** Pour R001 à R058, ouvre le fichier et la ligne cités, dis si elle porte ce que
   l'inventaire affirme, et si la classe (vraie, fausse, périmée, promesse non tenue, doublon) et le type (possédée, renvoi, ✘) sont
   justes. Cherche en priorité R008, R015, R020, R032, R035, R039, R044, R045, R052, R054. Les lignes de source de l'ancien texte
   (colonne « Source ») sont-elles celles des fichiers ?
2. **Promesses fausses manquées.** Relis les deux chapitres actuels ligne à ligne : y a-t-il une affirmation que l'inventaire ne trie
   pas, ou une promesse fausse classée « vraie » ? Contrôle aussi les phrases neuves de F1 (R020, R021, R054, R057, R058) : sont-elles
   prouvées, ou promettent-elles plus que le code ?
3. **La règle des versions prises en charge et du retour en arrière (F4).** Le chapitre Mise à jour la porte-t-il vraiment
   (`mise-a-jour-de-kesh.tex:18-26`, `:65`, `:869`) ? Le plan de A1-4 évite-t-il tout doublon, et le renvoi seul suffit-il à
   `CLAUDE.md` (« le manuel d'administration dit cette règle ») ? Les quatre étiquettes citées existent-elles ?
4. **La garde G18 et les autres gardes.** Lis `crates/kesh-api/tests/textes_coherents.rs` (G18 `:1536-1730`, G19, G26, G29) et
   `tests/common/manuel.rs` : le plan de F1 et F3 les tient-il (fragment verbatim une fois, total 16, « une instance par dossier »,
   aucune forme du motif `MULTI_SOCIETE` ailleurs) ? Une phrase du plan en déclenche-t-elle une autre ? Ne lance aucun test.
5. **Manuel, PDF compris.** Contrôle les affirmations contre `docs/manual/` : `.tex` et PDF (`docs/manual/fr/admin-manual.pdf`,
   `user-manual.pdf`), aplatis avant de greper : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`. Le PDF du
   dépôt peut dater d'avant les sources : dis-le quand l'écart vient de là. Vérifie les contradictions notées pour les 77-18, 77-21,
   77-23 et 77-25 (existent-elles aux lignes données ?) et qu'aucune règle des deux chapitres n'est déjà écrite ailleurs sans renvoi.
6. **Plan et gabarit.** Un concept par section ? Trois parties chacune, parties vides en une phrase ? Le plan de F1 respecte-t-il le
   guide (points 5, 8, 14, 15) ? La note « chapitres réécrits » (F6) est-elle juste ? L'entrée de glossaire (F7) ne crée-t-elle pas une
   contradiction avec G18 ou avec un chapitre réécrit ?
7. **Recoupements.** Les Epics 94 à 98 touchent-ils ces deux fichiers (relis `sprint-status.yaml` et les fichiers d'epic présents) ? La
   note partagée entre les stories du manuel d'administration est-elle bien traitée ?
8. **Versions, issues, noms de tiers.** F9 et F10 : fenêtre des quinze dernières versions (`git tag --sort=-v:refname`), noms de
   produits cités dans le plan, mentions de version ou d'issue prévues dans le corps.
9. **AC, tâches, gates.** Chaque AC est-il vérifiable par la commande qu'il cite (testée à blanc sur l'ancien texte quand c'est
   possible, par `grep` ou par `scripts/langage-clair.py` en lecture seule) ? Les chiffres (lignes, phrases, marqueurs, règles,
   sections) se recomptent-ils depuis la source ? Les questions Q1 à Q4 ont-elles un défaut raisonnable, et la fiche décide-t-elle à
   la place du Project Lead ?
10. **Cas rares.** Un cas rare codé au-delà d'une phrase (`CLAUDE.md` § *Les cas rares s'écrivent*) ? Une faille de sécurité
    atteignable laissée non signalée par la fiche (`CLAUDE.md` : P1) ?

## Interdits

- Aucune commande qui écrit : pas de `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, pas de `sed -i`, `tee`,
  redirection `>` ou `>>` vers un fichier du dépôt, pas de `make`, `cargo`, `npm`, `docker`, pas de `scripts/prepare-release.sh` ni
  d'autre script qui modifie le dépôt. Écris seulement sous le répertoire temporaire de ta session.
- Aucune écriture sur GitHub ; la lecture d'une issue ou d'une release par `gh` est permise, une à la fois, 5 secondes entre deux
  appels. Aucun sous-agent.
- N'écris ni chapitre ni correctif : un finding se décrit, il ne se corrige pas.

## Rendu

Un rapport unique, en français, trié par sévérité (CRITICAL, HIGH, MEDIUM, LOW). Pour chaque finding : identifiant, fichier et ligne
lus (extrait cité), pourquoi c'est faux, remédiation proposée en une phrase. Tout finding CRITICAL ou HIGH qui affirme l'**absence**
d'un texte ou d'un code se prouve par `grep -nF` cité. Termine par le **compte par sévérité** (`C/H/M/L`) et par la liste explicite des
**axes exercés** et des **axes non exercés** (1 à 10), avec la raison de chaque axe non exercé. Un « 0 finding » sans cette liste ne
compte pas comme une passe ; l'orchestrateur reprendra lui-même les axes déclarés non exercés.
