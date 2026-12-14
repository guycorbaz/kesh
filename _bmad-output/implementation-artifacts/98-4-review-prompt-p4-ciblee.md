# Prompt de la revue de code P4 — story 98-4 (tableau commun), passe ciblée

Passe **ciblée**, une seule lentille, **modèle Sonnet** (la P3 était Haiku), **contexte frais**, sur **le seul commit de la
hauteur des lignes**, fait après la réponse du Project Lead à Q-A (2026-12-09 : la hauteur suit le mode, 48 px en Guidé et
36 px en Expert ; Q-B : pas de clic sur toute la ligne des Factures dans cette story) :

```sh
git show 3206f4a68
```

Lis aussi, dans la fiche `_bmad-output/implementation-artifacts/98-4-tableau-commun.md` : C-3, C-11, AC9, AC14, la
mutation 9, § *Manuel*, § *Notes de version*, le Dev Agent Record et le Change Log. Les variables sont dans
`frontend/src/app.css` (`--kesh-table-row-height`).

## Captures (à ouvrir)

`kesh-gate-logs/s98-4/avant-apres.html`, voisin du dépôt, sections « mode Guidé » et « mode Expert ». Ouvre au moins, dans
les deux modes : `factures`, `fournisseurs`, `utilisateurs`, `exercices`, `design-system` (1440 px), et `factures-de`,
`fournisseurs-de` (1280 px).

## Lentille : la hauteur selon le mode est-elle juste partout où `ui/table` sert ?

Déclare chaque axe **exercé** ou **non exercé**.

1. **Les quatre écrans** qui emploient `ui/table` (`grep -rln "Table.Root" frontend/src`) : en Expert, une ligne qui tient
   sur une ligne fait-elle 36 px ? Un contrôle plus haut que 28 px (bouton, champ, pastille sur deux lignes) l'agrandit-il ?
   Les lignes d'en-tête et de pied prennent-elles aussi la hauteur du mode, et est-ce souhaitable ?
2. **L'en-tête** : `h-10` retiré de `table-head.svelte`. Le `<th>` garde-t-il une hauteur lisible, la zone cliquable de
   `SortHead` (`after:inset-0`) suit-elle ?
3. **`py-1`** : une cellule de texte sur plusieurs lignes, une pastille, une icône de 28 px restent-elles lisibles et non
   coupées ? Le retrait de `-my-1` aux Factures fournisseurs est-il sans effet de bord ?
4. **`/design-system`** : les quatre `style="height: …"` sont partis ; la page montre-t-elle encore la hauteur selon le mode ?
5. **Tests** : le test unitaire de `table.test.ts` et `verifierHauteurParMode` (`frontend/tests/e2e/helpers/largeur.ts`)
   rougiraient-ils si la hauteur ne suivait plus le mode ? Poser `data-mode` à la main mesure-t-il ce que voit l'utilisateur ?
   Bornes 48 à 50 et 36 à 38 px : trop larges, trop étroites ?
6. **Manuel** : `docs/manual/fr/chapitres/utilisateur/onboarding.tex`, la phrase neuve, contre le code (écrans cités, valeurs,
   texte sur plusieurs lignes). **PDF compris**, aplatis : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ; ils ne portent
   pas encore le texte neuf, et c'est voulu ; aucun PDF dans le diff.
7. **Fiche** : réponses de Guy, AC9, note de version, Dev Agent Record : disent-ils ce que fait le commit ? Les chiffres
   écrits se recomptent-ils depuis la source ou les journaux ?

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, `push` ; pas de `sed -i`, de redirection
  (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `docker`, `make` ; pas de
  `scripts/prepare-release.sh` ni d'autre script mutant.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, l'extrait cité et le correctif
proposé ; puis les axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe. Un
finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté. Un cas rare qui ne fausse
ni les comptes ni les données s'écrit, il ne se code pas.
