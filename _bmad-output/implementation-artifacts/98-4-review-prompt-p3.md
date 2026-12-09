# Prompt de la revue de code P3 — story 98-4 (tableau commun), passe ciblée

Passe **ciblée**, une seule lentille, **modèle Haiku**, **contexte frais**, sur **la seule remédiation de la P2**, deux
commits de tests :

```sh
git show f45e1cdc9   # AC10 : un nom de 120 caractères
git show ee27817ba   # course d'un test existant, trouvée au gate
```

La P2 (Sonnet, complète) a rendu 0 / 0 / 1 / 1. Ces commits ne touchent que trois fichiers de `frontend/tests/e2e/` :
`helpers/largeur.ts`, `invoices.spec.ts` et `supplier-invoices.spec.ts`. Lis aussi AC10 et le Change Log de la fiche
`_bmad-output/implementation-artifacts/98-4-tableau-commun.md`, et le code que ces tests visent :
`frontend/src/routes/(app)/invoices/+page.svelte`, `frontend/src/routes/(app)/supplier-invoices/+page.svelte`,
`frontend/src/lib/components/ui/table/table.svelte`.

## Lentille : ces tests prouvent-ils AC10 ?

Déclare chaque axe **exercé** ou **non exercé**.

1. **`nomDe120`** : le nom fait-il 120 caractères dans les deux cas, est-il unique, la variante sans espace n'en a-t-elle
   aucun ? Un blanc final ou double fausserait-il `getByRole('cell', { name, exact: true })` ?
2. **`verifierNomLong`** : le décompte des lignes par `getClientRects` dit-il vrai ? Le bord droit se compare-t-il bien à la
   partie **visible** du conteneur ? `tbody tr button` `.last()` vise-t-il le dernier contrôle de la ligne ?
3. **`verifierDefilementDuTableau`** : rougit-il si `overflow-x-auto` disparaît ? Ses assertions, sans reprise, sont-elles
   fragiles (polices, changement de taille de la fenêtre) ?
4. **`verifierLargeurDeListe`** : l'assertion vraie par construction à 1024 px est-elle partie, `main` et le conteneur
   restent-ils mesurés aux deux largeurs, le commentaire dit-il ce que fait le code ?
5. **`ee27817ba`** : le test « changer le filtre remet la pagination à zéro » attend-il la bonne réponse (relecture avec
   `paused`), et vérifie-t-il au moins autant qu'avant ?
6. **E2E** : aucun sélecteur figé sur un libellé français ; aucune dépendance entre tests.
7. **Manuel** : ces commits ne changent aucun comportement visible ; vérifie qu'aucune règle n'est à y écrire.
8. **Fiche** : l'angle mort de l'allemand et le Change Log disent-ils ce que les commits font ?

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, `push` ; pas de `sed -i`, de redirection
  (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `docker`, `make` ; pas de
  `scripts/prepare-release.sh` ni d'autre script mutant.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, l'extrait cité et le correctif
proposé ; puis les axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe. Tout
finding qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
