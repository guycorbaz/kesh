# Prompt de la revue de code P1 — story 99-3 (statut des factures fournisseurs à l'écran, #1584)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais**. Le développement (Sonnet 5.5) a livré sur la branche
`story/99-3-factures-fournisseurs-statut`, qui a d'abord fusionné la 98-4 (tableau commun) en `d266a3142`. Frontend, catalogues et manuel :
**ni Rust, ni migration, ni changement de l'API**.

## Mission

Relis en relecteur adversarial ce que la **story seule** ajoute, au-dessus de la fusion de la 98-4 :

```sh
git diff d266a3142...HEAD -- . ':(exclude)_bmad-output'
git log --oneline d266a3142..HEAD
```

Lis chaque commit séparément (`git show <commit> --stat`). Le dernier commit de code de production est `b3ebcdc2f` ou `a4778db4f` : dis lequel.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent, ils ne se codent pas*, § *Priorités des défauts*,
§ *Recette visuelle*, § *Toute règle visible s'écrit au manuel*), puis la fiche
`_bmad-output/implementation-artifacts/99-3-factures-fournisseurs-statut-a-l-ecran.md` en entier : comportement voulu, AC, angles morts,
réponses de Guy (Q1, Q2, dernière entrée du Change Log), **Dev Agent Record : écarts, mutations M1 à M14, ce qui a tourné**.

## Captures (à ouvrir)

`/home/gcorbaz/devel/kesh-gate-logs/s99-3/avant-apres.html` et les images qu'elle cite : les huit états de la tâche T7, en fr-CH et de-CH,
avant et après, plus it-CH et en-CH après. Note du développeur : les clés neuves sont injectées par le script de capture et les listes vides
viennent d'une réponse simulée de l'API. Dis si cela rend une capture trompeuse.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC** : pour chaque AC, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait est un finding. Pour les
   mutations M1 à M14 (nommées dans les tests mais **non rejouées une à une**, dit le Dev Agent Record), vérifie au code que chacune
   rougirait bien le test nommé. Signale celles qui resteraient vertes.
2. **L'adresse** : `?status=` (virgules en clair, écart déclaré), compatibilité avec les liens existants (`status=…` encodé `%2C`,
   `cancelled=…` d'avant la story : que devient un ancien lien ou un favori ?), conservation de `q`, `sort`, `order`, `limit`, remise de
   `offset` à 0, le lien « Statuts par défaut » visible seulement hors défaut. L'API est inchangée : vérifie que chaque valeur envoyée est
   acceptée par le serveur (lis la route et son parseur côté Rust, en lecture).
3. **La règle « au moins une case cochée »** : `disabled` sur la dernière, le clic forcé refusé et la case restaurée (écart déclaré : `toggle`
   part de l'état des cases par `bind:this`, non de l'adresse). Cherche une course : deux clics avant la navigation, navigation arrière,
   rechargement, adresse qui arrive avec un statut inconnu ou vide.
4. **Retraits** : bandeau, case autonome, leurs `data-testid` et les trois clés retirées des quatre catalogues. Aucun site restant
   (grep de chaque clé et de chaque `data-testid` sur tout le dépôt : code, tests, E2E, manuels des quatre langues, `docs/`).
5. **i18n** : trois clés neuves dans les quatre catalogues, traductions justes, gardes (`sitesTotal` 4335, `CLES_RELEVEES` 533) recomptés
   depuis la source ; `lint-i18n-ownership`.
6. **Accessibilité** : `fieldset`/`legend`, nom accessible de chaque case, ordre de tabulation (la case `disabled` sort de l'ordre : conséquence
   acceptée par Guy, Q2), annonce du lien de réinitialisation.
7. **Liste vide à cinq branches** : chaque branche atteignable, son texte, et la cohérence avec la liste vide commune de la 98-3/98-4.
8. **Le manuel** : R500 à R506 (et `mise-a-jour-de-kesh.tex`) contre le code, règle par règle ; une règle visible manquante (refus, bornes,
   défaut, « tous exercices confondus ») ; numéros libres sur toutes les branches
   (`git grep -I "% R50[0-9]" $(git for-each-ref --format='%(refname)' refs/heads refs/remotes)`) ; une phrase devenue fausse ailleurs,
   **dans les deux manuels français et les trois autres langues, PDF compris, aplatis avant de greper** :
   `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '` (sortie standard seulement). Aucun PDF dans le diff.
9. **Tests et E2E** : `supplier-invoice-status-filter.test.ts`, `supplier-invoices-list-page.test.ts`, `supplier-invoices-statut.spec.ts`
   (5 cas), les E2E réécrits (`supplier-invoices.spec.ts`, `supplier-invoice-draft-cycle.spec.ts`) : sonde positive avant chaque assertion
   d'absence ; un E2E réécrit qui prouverait moins qu'avant ; dépendance à l'état de la base.
10. **Propagation** : grep des valeurs touchées (`show-cancelled`, `filter-banner`, `filter-clear`, `cancelled=`, `status-reset`) ; aucun chemin
    de la station ni donnée réelle dans un fichier versionné (`grep -rn "/home/" <fichiers du diff>`).
11. **Chiffres du Dev Agent Record** recomptés depuis la source (tests, cas E2E, commits, règles du manuel), avec leur périmètre.

## Interdits

- Lecture seule : pas de `git commit`, `add`, `merge`, `checkout`, `switch`, `stash`, `reset`, `rebase`, `push`, `worktree` ; pas de `sed -i`,
  de redirection (`>`, `>>`, `tee`) ni de fichier temporaire ; pas de `python3`, `cargo`, `npm`, `npx`, `vitest`, `playwright`, `docker`,
  `make`, `curl` ; pas de `scripts/prepare-release.sh` ni d'autre script mutant ; `pdftotext` vers la sortie standard seulement.
- Aucune écriture sur GitHub (`gh` en lecture seule). Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L**, puis chaque finding avec sa sévérité, son fichier et sa ligne, la preuve (extrait cité) et le correctif proposé ;
puis la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas comme passe. Un finding CRITICAL ou HIGH
qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté. Un cas rare qui ne fausse ni les comptes ni les données s'écrit, il ne
se code pas. Les LOW hors périmètre (autre module) se listent à part.
