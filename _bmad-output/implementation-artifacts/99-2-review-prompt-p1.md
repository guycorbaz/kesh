# Prompt de la revue de code P1 — story 99-2 (la fiche de contact élargie, sur deux colonnes, #1985)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais**. Le développement (Sonnet 5.5) a livré sur la branche
`story/99-2-fiche-contact-deux-colonnes`, partie de la tête de l'Epic 99 (99-1 comprise, fusionnée en `3bc5f1424`). Frontend et manuel :
**ni Rust, ni migration, ni clé de catalogue, ni changement de l'API**. Le correctif est un **balisage** d'un seul fichier de production.

## Mission

Relis, comme un relecteur adversarial, ce que la story ajoute :

```sh
git diff 3bc5f1424...HEAD -- frontend docs/manual
git diff -w 3bc5f1424...HEAD -- 'frontend/src/routes/(app)/contacts/+page.svelte'
```

Le second montre le déplacement des blocs sans le bruit de l'indentation (non reprise, volontairement). Les commits : `fef1b5b60` (rouge Vitest),
`dceeded3f` (rouge E2E), `9e5068744` (correctif, **dernier commit de code de production**), `310f0ee2d` (E2E seulement : test de débordement),
`4c8e5a3a4` (manuel R493 à R497 et capture). Lis chacun séparément (`git show <commit> --stat`).

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent, ils ne se codent pas*, § *Priorités des défauts*, § *Recette
visuelle*, § *Toute règle visible s'écrit au manuel*), `docs/agents-orchestration.md` § 6, la fiche
`_bmad-output/implementation-artifacts/99-2-fiche-contact-deux-colonnes.md` (comportement voulu, AC1 à AC11, angles morts, réponses de Guy aux
Q1 à Q4, **Dev Agent Record : écarts, mutations, gates**) et le composant `frontend/src/lib/components/ui/dialog/dialog-content.svelte`
(classe de base `sm:max-w-sm`, fusionnée par `cn`).

## Captures jointes (à ouvrir, avant et après au même cadrage)

Dossier `kesh-gate-logs/s99-2/`, voisin du dépôt : `avant/` et `apres/` (création et modification, à 1280, 768 et 600 px, 1280 × 720, une
personne, avertissements, conflit de la 99-1, pays inconnu ; français, et allemand pour la plupart) et la page `avant-apres.html` qui les met
côte à côte. Ouvre-les toutes (au moins celles de 600 et 768 px, et l'allemand).

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC.** Pour chacun des AC1 à AC11, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait est un finding. Les
   tests portent leur mutation dans leur titre (M1 à M7) : le tableau du Dev Agent Record dit ce que chacune rougit ; **vérifie au code** qu'une
   mutation donnée rougirait bien le test nommé. **M8** (retirer `min-w-0`) est déclarée **équivalente** (Tailwind 4 écrit `grid-cols-N` en
   `repeat(N, minmax(0, 1fr))`) : vérifie-le dans la source de Tailwind ou le CSS construit, et dis si le `min-w-0` doit rester.
2. **La largeur** : `sm:max-w-[min(48rem,calc(100%-2rem))]` contre `tailwind-merge` (la classe de base `sm:max-w-sm` est-elle bien remplacée,
   `max-w-[calc(100%-2rem)]` de la base reste-t-elle pour moins de 640 px ?) ; marge d'au moins 16 px à 700 px ; `max-h-[90vh] overflow-y-auto`
   conservés ; le composant `ui/dialog` **non modifié** (Q1) ; l'archivage et le conflit d'archivage restent `max-w-sm`.
3. **Le balisage** (`+page.svelte`) : chaque `div` ouvert est fermé (compte-les), la grille `grid-cols-1 … md:grid-cols-2` et ses deux colonnes
   `min-w-0 space-y-3`, aucun bloc perdu ni dupliqué par le déplacement (compare `git diff -w` bloc par bloc : l'IDE, son avertissement
   `aria-live`, sa ligne de conflit, son aide ; les deux cases et leurs `data-testid`), **le script n'a pas changé** (`git diff -w` hors balisage).
4. **Ordre de lecture et de tabulation** = ordre du DOM : gauche, droite, personnes de contact, boutons ; sans `order-*` ni `tabindex` ;
   identique à une colonne. Entreprise et personne. Les `data-testid` des deux cases (garde KF-043 de `e2e-selecteurs-traduits.test.ts`).
5. **La 99-1 intacte** : saisie gardée au conflit, lignes « Enregistré entre-temps » sous leur champ (donc dans leur colonne), région de conflit
   et avis de refus sous les colonnes ; les 29 + 12 tests de la 99-1 passent **sans modification** (`git diff 3bc5f1424...HEAD --stat` ne doit pas
   les nommer). Les régions `aria-live` (nom proche, IDE, conflit) toujours dans le DOM.
6. **Les captures** : lis-les. Rien de coupé, de chevauché ni de serré à 768 px et à 600 px ; l'allemand ; la colonne de droite plus longue que
   celle de gauche (angle mort assumé) ; la fiche d'une personne ; l'avertissement de pays inconnu ; le conflit.
7. **Le manuel** (`docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, § *Création d'un contact* et note des personnes de contact,
   **R493 à R497**) contre le code, règle par règle : chacune dit-elle ce que fait l'écran, une règle visible manque-t-elle (refus, bornes,
   imputation, droits) ? La liste « Renseigner » suit-elle l'ordre des colonnes ? **Les numéros R493 à R497 sont-ils libres** sur toutes les
   branches (`git grep -I "% R49[0-9]\|% R5[0-9][0-9]" $(git for-each-ref --format='%(refname)' refs/heads refs/remotes)`) ? Cherche, dans les deux
   manuels français **et dans les trois autres langues**, une phrase devenue fausse (largeur de la fiche, ordre des champs, « une seule colonne »).
   **PDF compris, aplatis avant de greper** : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` (sortie standard seulement) ;
   les PDF ne portent pas le texte neuf, et c'est voulu (régénérés à la release) : vérifie qu'**aucun PDF n'est dans le diff**. La capture
   `docs/manual/fr/screenshots/contact-nouveau.png` (données inventées, pas de donnée réelle) ; le commentaire `TODO capture` retiré. Langage clair :
   le Dev Agent Record dit que R493 est coupée en trois phrases ; relis les phrases neuves (lignes 24 à 30 du fichier) contre le seuil de 25 mots.
8. **Tests et E2E.** `contacts-layout-page.test.ts` (11 tests) : sonde positive avant chaque assertion d'absence (`order-*`, personnes de contact) ;
   la détection `(^|\s)order-` à frontière de mot ; `contact-form-layout.spec.ts` (7 cas) : les rouges l'étaient-ils pour la bonne raison (journal
   `kesh-gate-logs/s99-2/rouge.log`) ; le cas de débordement (nom de 201 caractères, IDE connu) prouve-t-il quelque chose, puisque M8 reste verte ;
   le test d'archivage remonté ; l'état de la base après `seedTestState`.
9. **Propagation** (grep de la valeur) : `max-w-lg` (reste `products/+page.svelte:737`, hors fiche, déclaré), `sm:max-w`, `contact-form-col-`,
   `contact-form-is-client`, `form-ide` dans le code, les tests, les E2E (`contacts.spec.ts`, `v0174-correctifs.spec.ts` #817) et les manuels ; un
   commentaire ou une phrase devenus faux ; **aucun chemin de la station ni donnée réelle** dans un fichier versionné (`grep -rn "/home/" <fichiers du
   diff>`).
10. **Chiffres du Dev Agent Record** : recompte ceux qui se recomptent depuis la source (11 tests Vitest, 7 cas E2E, 5 commits, R493 à R497 = 5 règles,
    7501 tests au gate : périmètre `npm run test:unit` au HEAD `4c8e5a3a4`).
11. **Angles morts** : ceux de la fiche (§ *Angles morts assumés* : 640 à 767 px sur une colonne, pas de titres de colonne, longueur inégale, la fiche
    des Articles à 384 px) sont-ils bien des cas rares qui ne faussent ni comptes ni données ? Un finding qui en relève s'écrit, il ne se code pas.

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `merge-tree`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree` ; pas de `sed -i`,
  de redirection (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3` (donc pas de `scripts/langage-clair.py`), `cargo`, `npm`, `npx`, `vitest`,
  `playwright`, `docker`, `make`, `curl` ; pas de `scripts/prepare-release.sh` ni d'autre script mutant ; `pdftotext` vers la sortie standard seulement.
- Aucune écriture sur GitHub (`gh` en lecture seule : `gh issue view 1985`). Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le correctif proposé ; puis la
liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe. Un finding CRITICAL ou HIGH qui affirme une
absence se vérifie par `grep -nF` avant d'être rapporté. Un cas rare qui ne fausse ni les comptes ni les données s'écrit, il ne se code pas. Les LOW
hors périmètre (autre module) se listent à part, pour l'orchestrateur.
