# Prompt de la revue de code P2 ciblée — story 98-3

Passe **ciblée**, **modèle Sonnet**, **contexte frais**, **une seule lentille** : les commits **après `66ab4ed98`** (remédiation des cinq LOW de la P1 et fusion de `main`).

```sh
git diff 66ab4ed98...HEAD -- frontend crates docs/manual _bmad-output/implementation-artifacts/98-3-gabarit-de-page.md
```

Lis la fiche `98-3-gabarit-de-page.md` (Change Log, § *À tracer par l'orchestrateur*), `CLAUDE.md` § *La passe ciblée*.

## Axes (déclare ceux exercés et non exercés)

1. **L1** : `load()` des Factures : le repli seulement si la dernière page est inférieure à l'offset ; plus de « Chargement… » figé ; pas de boucle ; le test prouve-t-il ce qu'il dit (mutation : ancienne condition → rouge) ?
2. **L2** : les phrases de l'en-tête de `Pagination`, de C-3 et d'AC4 sont-elles vraies au code ?
3. **L3** : manuel `factures-fournisseurs-et-paiements.tex` (~590-594) et `facturation.tex` R462 à R467, `comptabilite-analytique.tex` R052 et R053 contre le code, règle par règle ; PDF compris, aplatis (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; aucun PDF dans le diff.
4. **L4** : `role="status"` sur la plage : effet sur les tests et l'accessibilité.
5. **L5** et la fiche : § *À tracer* exact et sans promesse fausse.
6. **Fusion de `main`** : conflits résolus à tort ? `sitesTotal`, `link-class.test.ts`, compteurs.
7. **Propagation** : grep du symptôme corrigé (`offset > 0`, `échec de chargement`, `grisé`) sur code, fiches, manuels.

## Interdits

Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, `push` ; pas de redirection ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `docker`, `make`, `scripts/prepare-release.sh`. Aucune écriture sur GitHub, aucun sous-agent.

## Livrable

Décompte C / H / M / L, chaque finding (fichier, ligne, extrait, correctif), puis axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas.
