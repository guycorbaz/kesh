# Prompt de la revue de code P2 — story 98-4 (tableau commun)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. La P1 a été jouée par Opus, comme le développement :
c'est donc la première passe d'un autre modèle que celui qui a écrit le code. Elle a rendu 0 / 0 / 1 / 5, remédiés en un lot. Le développement (Opus 5.5) a livré sur la branche
`story/98-4-tableau-commun`. Frontend, deux clés de catalogue et manuel : ni migration, ni API, ni Rust.

## Mission

Relis, comme un relecteur adversarial, **tout** ce que le développement ajoute à la fiche validée, remédiation comprise :

```sh
git diff 494fdc12a...HEAD -- frontend crates/kesh-i18n docs/manual   # toute la story
git diff 072ece04f...HEAD -- frontend docs/manual                    # la seule remédiation de la P1
```

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Recette
visuelle*), `docs/agents-orchestration.md` § 6, la fiche `_bmad-output/implementation-artifacts/98-4-tableau-commun.md`
(décisions C-1 à C-11, AC1 à AC16, angles morts, Dev Agent Record), le fichier d'epic
`_bmad-output/planning-artifacts/epic-98-socle-interface.md` et `docs/manual/guide-de-redaction.md`.

**Hors de cette passe** : la hauteur des lignes attend la réponse du Project Lead à Q-A (AC9, `py-1`, `h-10`, mutation 9,
`style="height"` de `/design-system`, phrase d'`onboarding.tex`). Son absence n'est pas un finding. Une hauteur de ligne
**changée** par le diff en est un.

## Captures jointes (à ouvrir, avant et après au même cadrage)

Dossier `kesh-gate-logs/s98-4/`, voisin du dépôt : `avant/`, `apres/` et la page `avant-apres.html`. Ouvre au moins, en
`-1280.png` : `factures`, `factures-tri-total`, `factures-tri-focus`, `factures-bulle`, `factures-comptable`, `factures-de`,
`fournisseurs`, `fournisseurs-tri-numero`, `fournisseurs-survol`, `fournisseurs-bulle`, `fournisseurs-de` ; et en
`-1440.png` : `utilisateurs`, `exercices`, `design-system`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC.** Pour AC1 à AC8 et AC10 à AC16, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait
   est un finding.
2. **`Table.SortHead`.** `aria-sort`, nom accessible, `scope`, place de l'icône, bouton qui reste le même nœud. Remédiation :
   la zone du bouton couvre le `<th>` (`relative`, `after:absolute after:inset-0`), sans `onclick` sur lui. Déborde-t-elle sur
   la colonne voisine ou sur la première ligne ? L'anneau de focus entoure-t-il encore le bouton ? La sélection du texte ?
3. **`IconLink`.** Remédiation du MEDIUM de la P1 : `delayDuration={500}`, `disableHoverableContent`, et une règle `:global`
   avec `!important` sur l'enveloppe que `bits-ui` pose autour de la bulle (elle porte `pointer-events: auto` en style direct).
   La règle ne touche-t-elle que ces bulles-là ? Le focus ouvre-t-il toujours sans délai ? La contrepartie (bulle non
   survolable, WCAG 1.4.13) est-elle écrite et défendable ? Ordre des attributs (`{...props}` puis les siens),
   `aria-describedby` ; une infobulle par ligne, 50 à 100 par page. Échap, défilement, tactile.
4. **Les Factures pendant une relecture (C-9).** `loading && items.length === 0` : des lignes périmées restent cliquables sous
   des filtres neufs. Cherche un geste qui en devient faux (suppression d'une ligne périmée, pagination, total, erreur de
   lecture, plage de dates refusée), et le passage de vide à vide.
5. **La suppression.** `items`, `total -= 1`, puis `load()` : double décompte, course avec une lecture déjà partie (`loadSeq`),
   échec de la relecture, seule facture de la dernière page (repli de la 98-3).
6. **La ligne cliquable des Factures fournisseurs (C-8).** `openFromRow` : icône SVG comme cible, Ctrl+clic et clic du milieu
   sur la ligne et sur le lien, sélection de texte, une seule entrée d'historique.
7. **`ui/table` ailleurs.** `scope`, survol et en-tête changent pour tous ses emplois : relève-les
   (`grep -rn "ui/table'" frontend/src`) et cherche un `th` de ligne, une classe de survol ou un `thead` qui en souffre.
8. **La garde `tableaux-inventory.test.ts`.** Recompte la table (53 fichiers, 65 `<table>`) et les gestes de
   souris. Remédiation : tous les éléments de tableau, `ondblclick`, `onmousedown`, `on:click`…, et l'alias `Table` exigé (d). Que laisse-t-elle
   passer qu'elle dit attraper ? Les sondes prouvent-elles quelque chose ?
9. **Rien d'autre ne change.** `data-testid`, conditions d'affichage, droits (*Supprimer* : brouillon et administrateur),
   requêtes, textes des cellules sans blanc ajouté.
10. **Catalogues.** Les deux clés dans les quatre langues, parité, traduction ; `sitesTotal` (4317) et les clés relevées (533).
11. **Le manuel** contre le code, règle par règle : `facturation.tex` (R448, R469 à R474) et
    `factures-fournisseurs-et-paiements.tex` (§ *Le numéro interne*, « Une liste paginée et filtrée »). Cherche une règle
    visible absente et une phrase devenue fausse. **PDF compris**, aplatis :
    `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ; ils ne portent pas encore le texte neuf, et c'est voulu (régénérés à la
    release) ; vérifie qu'aucun PDF n'est dans le diff.
12. **L'allure, sur les captures.** Les deux listes se lisent-elles comme un même écran ? Les doubles flèches sont-elles
    discrètes ? Les montants sont-ils alignés sous leur en-tête ? Rien ne déborde-t-il, allemand compris ?
13. **Tests et E2E.** Les tests adaptés (dialogue de suppression, en-tête *Total TTC*) vérifient-ils autant qu'avant ? Les E2E
    neufs portent-ils un libellé français, une attente fragile ?
    Remédiation : l'E2E de la bulle (souris, puis clavier), celui de la cellule d'en-tête, et `helpers/largeur.ts` (AC10 : le
    cadre de Kesh a une largeur minimale de 1280 px, la page défile donc toujours à 1024 px ; l'assertion est-elle encore utile ?). axe couvre-t-il bien la page entière ?
14. **Propagation.** `grep` de `toggleSort`, `aria-sort`, `font-mono`, `Trash2`, `ghost` et « Total TTC » : un commentaire,
    un test ou une phrase devenus faux ?
15. **Chiffres du Dev Agent Record.** Recompte ceux qui se recomptent depuis la source, avec leur périmètre.

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, `push` ; pas de `sed -i`, de redirection
  (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `docker`, `make` ; pas de
  `scripts/prepare-release.sh` ni d'autre script mutant.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le
correctif proposé ; puis la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas
comme passe. Un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté. Un cas
rare qui ne fausse ni les comptes ni les données s'écrit, il ne se code pas.
