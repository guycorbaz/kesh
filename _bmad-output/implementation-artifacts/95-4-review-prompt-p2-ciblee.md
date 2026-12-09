# Prompt — revue de code P2 CIBLÉE de la story `95-4-solde-dette-epic` (remédiation de la revue P1)

Tu relis, **en lecture seule**, la **seule remédiation** de la revue P1 de la story 95-4 de Kesh (#1955, solde de l'Epic 95).
La P1 (Opus, tête `d6db3c69f`) a rendu 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW (R1-1 à R1-5), remédiés dans un seul commit.

- **Modèle : Sonnet** (la P1 était Opus). Passe ciblée, une seule lentille, contexte frais. Langue : français.
- **Lentille unique : les corrections du commit sont-elles vraies au code, complètes, et n'ont-elles rien cassé ?** Périmètre :
  `git show HEAD`. Lis d'abord le `CLAUDE.md` du worktree (Propagation post-patch, Toute règle visible s'écrit au manuel).

## Interdits

Aucun fichier écrit hors de ton rapport. Ni `cargo`, `npm`/`npx`, `make`, `docker`, `scripts/*` (dont `scripts/prepare-release.sh`
et `scripts/langage-clair.py` si elle écrit), ni `git commit|add|checkout|stash|restore|reset|push|worktree`, ni `gh` en écriture,
ni `sed -i`, `tee`, `>`, `>>`. Rien sous `~/kesh/`. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`,
`pdftotext … -` en tube, `gh … view|list`. Rapport : `kesh-gate-logs/e95/95-4/review-p2.md`.

## Points à relire (un par finding)

1. **R1-1** : `facturation.tex` R035 (« Dévalidez-la d'abord… ; si quelque chose la retient, émettez un avoir ») : le renvoi
   `sec:suppression-facture` existe-t-il ; l'ordre d'une facture validée se refuse-t-il bien au code, et la dévalidation la rend-elle réordonnable ?
2. **R1-2** : R004 (ligne 30) : le refus à l'enregistrement d'une facture validée ailleurs
   (`crates/kesh-db/src/repositories/invoices.rs:1277-1282`) rend-il bien « Transition d'état interdite » (`error-illegal-state`,
   `errors.rs`, 409) ? Le texte du manuel est-il exact ?
3. **R1-3** : « Chaque refus de dévalider… sauf le premier » (R404) : « Transition d'état interdite » et « Conflit de version »
   (`error-optimistic-lock`) sont-ils les messages réels de ces deux cas dans `unvalidate` ?
4. **R1-4** : `invoice-pdf-error-charset-invoice-number` dans les quatre catalogues et le repli
   (`invoice_pdf_service.rs`) : textes identiques en sens, variables `{ $car }` et `{ $point }` intactes, aucun test ne cite l'ancien texte ;
   AC4, D-c, AC6 de la fiche cohérents (exception texte seul). Le numéro est-il bien conservé par la dévalidation ?
5. **R1-5** : le Dev Agent Record déclare le bandeau des six captures et la dépendance au gate complet de l'orchestrateur.
6. **Manuel** : vérifie `docs/manual/fr/chapitres/utilisateur/facturation.tex` contre le code, **PDF compris**, aplati avant de greper
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; phrases courtes (seuil 25 mots, `scripts/langage-clair.py mesure` en lecture).
7. **Propagation** : grep de la valeur (`ne se corrige pas`, `cannot be corrected`, `nicht korrigieren`, `non si corregge`,
   `Transition d'état interdite`) sur tout le dépôt, catalogues des quatre locales compris ; aucun chemin absolu de la station versionné ;
   aucun mot-clé de fermeture dans `git log origin/main..HEAD --format=%B`.

## Rapport

Findings `R2-n`, sévérité, avec `chemin:ligne` et extrait lu ; décompte recompté ; **axes exercés** et **axes non exercés**
(avec la raison) ; commandes lancées. Un « 0 finding » sans cette liste ne compte pas comme passe.
