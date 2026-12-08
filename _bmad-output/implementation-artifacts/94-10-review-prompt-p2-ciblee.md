# Revue de code de la story 94-10 (soldes, séparateur de milliers) — passe 2 (ciblée)

Tu es une lentille de revue **adversariale**, en contexte frais. Tu écris en français. **Modèle : Sonnet.** **Passe ciblée : une seule lentille**, sur **le seul commit de la remédiation de la revue P1** (`git show HEAD`, rien d'autre : ne relis pas les commits antérieurs).

## Objet et périmètre

Fiche `_bmad-output/implementation-artifacts/94-10-soldes-separateur-milliers.md`, branche `story/94-10-soldes-separateur-milliers` (worktree `/home/gcorbaz/devel/kesh-94-10`). La revue P1 (Opus, tête `c65b10ff2`) : 0 CRITICAL, 0 HIGH, 1 MEDIUM (M1), 5 LOW (L1 à L5). Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Une passe déclare ses axes exercés*).

## Lentille unique : la remédiation est-elle vraie au code et complète ?

1. **M1.** La note de version et la tâche 7 ne disent plus rien de faux sur les importations et les rapprochements. Vérifie au code que `ReconciliationProposals.svelte:801`, `TransactionSplitModal.svelte:191` et `:373`, `ManualMatchModal.svelte:181`, `LinkSettlementModal.svelte:300` portent bien l'apostrophe. Greper `importations`, `rapprochements`, `sans séparateur` dans la fiche : toute généralisation est bornée aux sites du relevé. La phrase de `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex:15` ne généralise pas. **Manuel** : lis `docs/manual/fr/` contre le code, PDF compris, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
2. **L1.** Le Dev Agent Record décrit-il juste les captures (K3 708×139 puis 710×123, aide coupée, 06 non coupée, dialogue hors périmètre) ? Contrôle les PNG de `/home/gcorbaz/devel/kesh-gate-logs/e94/94-10/recette/{avant,apres}/` (lecture).
3. **L2.** Le doc-comment de `roundedAmount` (`format.ts`) est-il vrai (`Big.round` rend un zéro sans signe ; `toFixed(2)` direct rendrait `-0.00`) ? Les trois cas ajoutés à `format.test.ts` (`-0.001`, `-0.00004`, `-0.004` pour `formatChfExact`) ont-ils des valeurs attendues justes, et la mutation (arrondi préalable retiré : trois rouges, `mutations.log`) est-elle crédible ? Le code de production de `format.ts` est-il inchangé hors du commentaire ?
4. **L3.** Les angles morts écrits (`sans-commentaires.test-helper.ts`, `montants-sans-intl.test.ts`) sont-ils exacts et sans code ajouté ?
5. **L4, L5.** `grep -rnF "ne groupait"` et `grep -rn "quatre chiffres"` sur la fiche et les autres fiches de la 94-10 : plus de trace de la phrase fausse. Cases cochées (tâches 0 à 8) justifiées par le Dev Agent Record ; tâche 9 laissée ouverte.
6. **Propagation.** Greper le symptôme corrigé sur le dépôt (`restent écrits`, `à l'identique`, `ne groupait`, `-0.00`).

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier. N'exécute **aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python`, `cargo`, `make`, `docker`, `gh`, `curl`, `sed -i`, ni `git` autre que `git log`, `git show`, `git diff`, `git grep`, ni aucun script du dépôt (`scripts/prepare-release.sh`, `scripts/*.sh` et tout script mutant compris). Permis : `grep`, `sed -n`, `cat`, `ls`, `pdftotext … -`.

## Rapport

Moins de 30 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, chaque finding avec sa preuve citée, puis **la liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Indique le modèle employé.
