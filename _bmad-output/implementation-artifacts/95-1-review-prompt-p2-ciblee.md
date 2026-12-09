# Story 95-1 — revue de code, P2 (passe ciblée)

- **Modèle : Haiku**, contexte frais. Passe **ciblée** : une lentille, le **seul commit de remédiation** de la revue P1 (le dernier commit de la branche `story/95-1-accueil-ecart-releve-manuel`), donné aplati (`git show HEAD`). Lentille : « le texte affiché sans soldes n'atteste rien qu'il n'a pas fait ».
- **Rapport** : `kesh-gate-logs/e95/95-1/revue-P2.md` seulement.
- **Interdits** : aucune commande qui écrit : ni `git commit`, `push`, `checkout`, `stash`, `reset`, `rebase`, ni `cargo`, `npm`, `npx`, `make`, `sed -i`, `perl -pi`, `python3`, `tee`, redirection `>` ou `>>`, ni `scripts/prepare-release.sh` ni aucun script qui écrit ; aucun sous-agent ; aucune écriture sur GitHub. Un finding CRITICAL ou HIGH sur une absence se vérifie par `grep -nF`.

## Axes (à exercer, ou à déclarer non exercés)

1. **M1** : `ManualStatementForm.svelte` choisit la clé `bank-import-manual-preview-ok-no-balances` quand `computedClosingBalance === null`, `bank-import-manual-preview-ok` sinon ; la clé neuve existe aux quatre catalogues (fr-CH, de-CH, en-CH, it-CH), traductions justes, repli Svelte égal au fr-CH ; `sitesTotal` (4283) ; tests Vitest et E2E sur le TEXTE dans les deux cas.
2. **Manuel**, PDF compris (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`, aplati avant de greper ; le PDF commité décrit l'ancien comportement, attendu) : la phrase ajoutée à `import-bancaire.tex` (étape *Vérifier*) ; L1 `exercices-comptables.tex` l. 48 (« relevé avec solde »).
3. **Capture contre texte** : `kesh-gate-logs/e95/95-1/captures/95-1-03-sans-soldes-verifie.png`, lue avec l'outil de lecture d'image, comparée au texte du catalogue fr-CH.
4. **L2** : le test `tile_ignores_statements_without_balances` exerce bien un relevé à soldes plus récent (valeurs attendues justes : livres 700.00, relevé 600.00, écart 100.00). **L3** : commentaire de `manual-statement.ts`. **L4** : la fiche n'affirme que ce qui a tourné.
5. **Propagation** : grep du symptôme (texte attestant un équilibre ou un solde sans soldes) sur tout le parcours.

## Forme

Décompte C/H/M/L ; chaque finding cite la ligne lue ; liste des axes **exercés et non exercés**, obligatoire même à 0 finding.
