# Prompt de la passe de validation P1 — fiche 77-13 (Comptabilité analytique, Export de souveraineté)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : première passe, jamais ciblée, jamais Haiku. Rien n'a encore été
remédié : **tout se cherche**.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-13-analytique-exports.md` (branche
`story/77-13-analytique-exports`, tête de départ `6ae7538cc`, `main` v0.25.1). Elle prépare la réécriture en langage clair des chapitres
*Comptabilité analytique* et *Exports de souveraineté* du manuel utilisateur
(`docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` et `exports-de-souverainete.tex`). **Rien ne se réécrit** : tu juges la
fiche, tu ne touches à aucun fichier de production ni à aucun chapitre.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Documentation à
synchroniser*), `docs/manual/guide-de-redaction.md`, le fichier d'epic `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`
(ligne 77-13), la fiche modèle `77-14-isolation-tracabilite.md` et son prompt `77-14-validate-prompt-p1.md`, puis la fiche à valider, puis les deux
chapitres actuels.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Reprends chaque ligne OA01-OA37 et OE01-OE34 : ouvre le fichier et la ligne cités, juge l'état (exacte, fausse,
   périmée, douteuse) et le sort. Une preuve à une ligne qui ne dit pas ce qu'on lui fait dire est un finding. Recompte : 71 lignes (37 + 34),
   55 / 5 / 0 / 11.
2. **Règles omises.** Cherche au code les règles visibles que ni le texte actuel ni les tableaux R… n'écrivent : droits par rôle, refus et
   messages, bornes, ordre, effets sur les rapports, audit, formats de CSV, contenu des tables exportées, exclusions. Contrôle en particulier
   `crates/kesh-api/src/routes/projects.rs`, `routes/exports.rs`, `exports/{global,metadata,csv_tables}.rs`,
   `kesh-db/src/repositories/{projects,project_reassignment}.rs`, `kesh-report/src/project_report.rs`, `services/rapports.rs`.
3. **Promesses et mentions.** Rejoue P1 à P7 sur les fichiers (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>'`) ; cherche toute autre
   promesse, tout « pas encore », version, numéro d'issue ou d'epic, jargon, nom de tiers.
4. **Les cinq « fausses » et les onze « douteuses »** : OA07, OA33, OA37, OE11, OE27 et les douteuses. Reprends chaque jugement au code, en
   particulier OA33 / R045 / Q1 (coût investi) et OA09 / R015 / R017 (archivés et rapports).
5. **Plan.** Huit et six sections, gabarit en trois parties, marqueurs 48 et 29 (la ligne libre R024 de l'export et la renumérotation sont-elles
   cohérentes dans toute la fiche ? un renvoi à un numéro d'avant renumérotation est un finding), étiquettes, une capture par tâche.
6. **Étiquettes et renvois.** `sec:exports` (cinq renvois), `sec:reimputation-analytique` : greppe tout le dépôt (`docs`, `crates`, `frontend`,
   `website`) ; vérifie que chaque étiquette citée existe ; que `sec:comptabilite-analytique` n'existe pas déjà.
7. **Recoupement avec la 80-1a.** Relis `git diff $(git merge-base HEAD story/80-1a-fiche-de-bail) story/80-1a-fiche-de-bail -- docs/manual
   frontend crates/kesh-i18n` : le tableau du § *Recoupement* est-il complet et juste ? Un autre chapitre commun (annexes, Bienvenue) ?
8. **Gardes.** Pour `crates/kesh-api/tests/textes_coherents.rs` (G25, G2, G4-bis/ter, G26, G29, G18) et les autres lecteurs du manuel
   assemblé : le plan et les règles respectent-ils chacune ? Une garde omise est un finding.
9. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule) : #1920 et les issues citées sont-elles bien classées ? une issue
   ouverte qui couvre une règle de la fiche est-elle oubliée ? Le § *Défauts vus en chemin* est-il juste ?
10. **Manuel, PDF compris.** Compare le manuel (`docs/manual/fr/`) au code et à la fiche, **PDF compris** : `pdftotext
    docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de greper. Cherche les autres chapitres qui disent autre chose
    que la fiche sur les comptes analytiques ou l'export (facturation, rapports comptables, réconciliation, sauvegarde, FAQ).
11. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande ? Recompte tout décompte de la fiche depuis la source, avec son périmètre.

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh`
ni aucun script qui écrit ; **aucune** écriture sur GitHub (`gh issue create`, `comment`, `close`, `edit`) ; pas de sous-agent ; aucun
fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`, `python3 -I scripts/langage-clair.py`.

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fichier et ligne de la fiche, preuve citée (extrait du code), correction
proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas
comme passe). Tu relis tes propres « 0 » : un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.
