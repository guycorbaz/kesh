# Prompt de la revue de code P1 — story 98-1 (pastille d'état et montant)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. Le développement (Opus 5.5) a livré sur la branche
`story/98-1-pastille-et-montant`, partie d'`epic/98-socle-interface`. Frontend et manuel seulement : ni migration, ni API,
ni libellé neuf.

## Mission

Relis, comme un relecteur adversarial, le diff de la branche contre `epic/98-socle-interface`, hors de ce que la fusion de
`main` apporte :

```sh
git diff origin/main...HEAD -- frontend docs/manual
```

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Recette
visuelle*), `docs/agents-orchestration.md` § 6, la fiche
`_bmad-output/implementation-artifacts/98-1-pastille-et-montant.md` (décisions, AC1 à AC10, angles morts, Dev Agent Record),
le fichier d'epic `_bmad-output/planning-artifacts/epic-98-socle-interface.md`, et
`docs/manual/guide-de-redaction.md`.

## Captures jointes (à ouvrir, avant et après au même cadrage)

Dossier `kesh-gate-logs/s98-1/`, voisin du dépôt, sous-dossiers `avant/` et `apres/`, en 1440 et 1280 px :

- `factures-{1440,1280}.png` ;
- `factures-fournisseurs-{1440,1280}.png` ;
- `factures-fournisseurs-survol-{1440,1280}.png` ;
- `factures-fournisseurs-allemand-{1440,1280}.png` ;
- `design-system-{1440,1280}.png` (après seulement).

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **AC par AC.** Pour chacun des AC1 à AC10, la ligne de code et le test qui le tiennent. Un AC sans test qui rougirait
   est un finding.
2. **Aucun chiffre changé (AC5).** `Amount` rend-il le texte à l'octet ? Les deux pages emploient-elles les mêmes fonctions
   de mise en forme qu'avant (`formatInvoiceTotal(inv.totalTtc)`, `formatExactAmount(inv.totalAmount)`) ?
3. **États et couleurs.** Les deux tables contre les types `InvoiceStatus` et `SupplierInvoiceStatus` et contre la règle D1 ;
   la valeur inconnue ; les classes Tailwind écrites en entier ; les dix jetons dans le bloc `@theme` ; les contrastes,
   recalculés depuis `app.css`.
4. **Les gardes.** `status-badge.test.ts` (AC8) et `pastilles-inventory.test.ts` : que laissent-elles passer qu'elles disent
   attraper ? Leurs sondes prouvent-elles quelque chose ? Recompte la table `RESTE` par un `grep` indépendant. Les angles
   morts sont-ils écrits ? L'inventaire dépasse la fiche (il était annoncé pour la 98-2) : juge s'il est à sa place.
5. **Rien d'autre ne change (AC7).** `data-testid`, `data-status`, tri, filtres, pagination, droits ; aucun autre écran. Le
   `class` ignoré par les composants : un piège pour les stories suivantes, ou une protection ?
6. **Accessibilité.** Le mot toujours écrit ; les contrôles axe ajoutés (`invoices.spec.ts`,
   `supplier-invoice-draft-cycle.spec.ts`) mesurent-ils vraiment chaque pastille ?
7. **L'allure, sur les captures.** Montants alignés à droite et au centime, pastilles de même hauteur, « Suspendu » à côté,
   rien de coupé à 1280 px ni en allemand, couleurs sobres. Le gris de « Brouillon » a été soutenu au développement
   (`#e2e8f0` au lieu de `#f1f5f9`) : se distingue-t-il assez de « Suspendu » ?
8. **Le manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, règles R459 et R460, et
   `factures-fournisseurs-et-paiements.tex`, § `sec:brouillon-fournisseur`) contre le code, règle par règle : couleurs,
   mots, ce que la liste ne dit pas (payée), les deux pastilles d'une facture suspendue puis annulée. Toute règle visible y
   figure-t-elle ? Les PDF commités ne portent **pas** encore ce texte, et c'est voulu : ils se régénèrent à la release.
   Vérifie seulement qu'aucun PDF n'est dans le diff, et que le PDF actuel, aplati
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit rien d'autre de ces couleurs qui resterait faux dans un `.tex`.
9. **Propagation.** `grep` de `badgeClass`, `#f1f5f9`, « badge » et « pastille » dans le code, les tests, les manuels et le
   site : un commentaire ou une phrase devenus faux ?
10. **Chiffres du Dev Agent Record.** Recompte ceux qui se recomptent depuis la source, avec leur périmètre.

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
