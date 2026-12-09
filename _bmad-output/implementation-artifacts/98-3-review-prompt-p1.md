# Prompt de la revue de code P1 — story 98-3 (gabarit de page)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais**. Le développement (Opus 5.5) a livré sur la branche
`story/98-3-gabarit-de-page`, partie de la 98-2. Frontend, deux clés de catalogue et manuel : ni migration, ni API.

## Mission

Relis, comme un relecteur adversarial, ce que la story ajoute à la tête de la 98-2 :

```sh
git diff 0b9527fa7...HEAD -- frontend crates/kesh-i18n docs/manual
```

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Recette
visuelle*), `docs/agents-orchestration.md` § 6, la fiche `_bmad-output/implementation-artifacts/98-3-gabarit-de-page.md`
(décisions C-1 à C-8, AC1 à AC12, angles morts, Dev Agent Record), le fichier d'epic
`_bmad-output/planning-artifacts/epic-98-socle-interface.md` et `docs/manual/guide-de-redaction.md`.

## Captures jointes (à ouvrir, avant et après au même cadrage)

Dossier `kesh-gate-logs/s98-3/`, voisin du dépôt : `avant/` et `apres/`, chaque vue en `-1440.png` et `-1280.png` (pages
prises en entier), et la page `avant-apres.html` qui les met côte à côte. Ouvre au moins, des deux côtés :
`factures-page-milieu`, `factures-moins-de-20`, `factures-vide`, `factures-suppression-derniere-page`,
`fournisseurs-page-1`, `fournisseurs-derniere-page`, `fournisseurs-vide-recherche`, `fournisseurs-sans-droit`,
`analytiques-liste` et `analytiques-liste-de` (1280 px, français et allemand), `analytiques-vide`, `design-system`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC.** Pour chacun des AC1 à AC12, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait est
   un finding.
2. **`Pagination`.** `uneSeulePage`, `avecPlage`, `to`/`from`, `disabled`, `onoffset`, `data-testid` déduits. Cherche un
   `offset` ou un `total` qui produit une plage fausse ou une navigation perdue (`total` 0 avec `offset` > 0, `limit` > `total`,
   `offset` non multiple de `limit` venu de l'adresse, `limit` forcé à 100 sur les Factures).
3. **Le repli des Factures (AC5).** `load()` : `replie`, `loading` qui reste vrai, boucle possible (`offset` remis à une valeur
   qui renvoie encore une page vide), course avec `loadSeq`, `syncUrl`, suppression suivie d'un second `load()`.
4. **Les pages.** Rien d'autre ne change (AC9) : `data-testid`, conditions, clés, droits (`canWrite`), message vide à l'octet
   (quatre variantes des Factures fournisseurs), `Button href` à la place du `<a>`.
5. **`PageHeader` et `EmptyState`.** Classes en toutes lettres, classe reçue ignorée, un seul `<h1>`, `min-w-0`, absence de
   `flex-wrap` ; titre long de Comptes analytiques à 1280 px en français et en allemand.
6. **La garde `gabarit-inventory.test.ts`.** Lecture du balisage par `svelte/compiler` : que laisse-t-elle passer qu'elle dit
   attraper (un `<h1>` en `{#snippet}`, en `{@html}`, un « Précédent » en `{#if}`) ? Les sondes prouvent-elles quelque chose ?
   Les trois tables (57 `<h1>`, 7 paginations) se recomptent-elles ? Les exemptions sont-elles motivées ?
7. **Catalogues.** `common-pagination` et `common-pagination-range` dans les quatre langues, parité, sens de la
   plage, traduction (« Seitennavigation », « Impaginazione »), `sitesTotal` de `i18n-keys.test.ts` (inchangé : −4 +4, à
   recompter).
8. **`/design-system` (AC10).** La section montre-t-elle bien tous les états demandés ? Un second `<h1>` y nuit-il à autre
   chose (E2E, accessibilité) ?
9. **Le manuel** (`facturation.tex` R462 à R467, `factures-fournisseurs-et-paiements.tex`) contre le code, règle par règle.
   `comptabilite-analytique.tex` **n'est pas modifié** : la PR #1983 le réécrit et n'est pas entrée dans `main` ; la fiche
   prévoit une phrase pour la liste vide et le « + » de Comptes analytiques, à ajouter après la fusion de #1983 : dis si
   cette règle manque. Cherche dans les deux manuels français les phrases devenues fausses (« boutons Précédent et Suivant »,
   « 20 par page »). **PDF compris**, aplatis : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ; ils ne portent pas
   encore le texte neuf, et c'est voulu (régénérés à la release) ; vérifie qu'aucun PDF n'est dans le diff.
10. **L'allure, sur les captures.** Le bloc vide se lit-il comme un état (son bord pointillé est discret) ? La plage à côté du
    compteur est-elle lisible ? Le « + » est-il à sa place ? Rien ne déborde-t-il à 1280 px (allemand compris) ?
11. **E2E et tests.** Les specs `invoices`, `supplier-invoices`, `supplier-internal-number`, `projects`,
    `destructive-buttons` sont-elles encore justes ? Un test lit-il un texte que le composant a changé ?
12. **Propagation.** `grep` de `common-previous`, `common-next`, `supplier-invoices-count`, `invoice-list-count`,
    `<h1`, `text-primary-foreground` dans le code, les tests, les manuels et le site : un commentaire ou une phrase devenus faux ?
13. **Chiffres du Dev Agent Record.** Recompte ceux qui se recomptent depuis la source, avec leur périmètre.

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
