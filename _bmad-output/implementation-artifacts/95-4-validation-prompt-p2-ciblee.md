# Prompt — validation P2 CIBLÉE de la fiche `95-4-solde-dette-epic` (remédiation de la passe P1)

Tu valides, **en lecture seule**, la **seule remédiation** de la passe P1 sur la fiche de story `95-4-solde-dette-epic` de Kesh
(story de solde de l'Epic 95, #1955, texte seul : le refus de modification d'une facture client validée dit la dévalidation).
La P1 (Opus, tête `a5ce10d50`) a rendu 0 CRITICAL, 0 HIGH, 0 MEDIUM, 7 LOW (V1-1 à V1-7), tous remédiés dans un seul commit.

- **Modèle : Haiku ou Sonnet** (la P1 était Opus ; passe ciblée, une seule lentille). Contexte frais. Langue : français.
- **Lentille unique : les corrections du commit sont-elles vraies au code, complètes, et n'ont-elles rien cassé ?** Le périmètre est
  `git show HEAD` (le commit de remédiation) : la fiche `_bmad-output/implementation-artifacts/95-4-solde-dette-epic.md`, le fichier d'epic
  `_bmad-output/planning-artifacts/epic-95-tableau-de-bord.md` et `sprint-status.yaml`. Haiku : donne-toi le diff unique aplati
  (`git diff HEAD~1 HEAD`), et vérifie tout CRITICAL ou HIGH par `grep -nF` avant de le rendre.
- Lis d'abord le `CLAUDE.md` du worktree (Propagation post-patch, Inventorier les sites NON RÉSOLUS, Les cas rares s'écrivent, Toute
  règle visible s'écrit au manuel, Review Iteration Rule).

## Interdits

Aucun fichier écrit hors de ton rapport. Ni `cargo`, `npm`/`npx`, `make`, `docker`, `scripts/*` (dont `scripts/prepare-release.sh`),
ni `git commit|add|checkout|stash|restore|reset|push|worktree`, ni `gh` en écriture, ni `sed -i`, `perl -pi`, `tee`, `>`, `>>`, ni
interpréteur de script. Rien sous `~/kesh/`. Permis : `git log|show|diff|grep`, `grep`, `sed -n`, `cat`, `ls`, `wc`,
`pdftotext … -` en tube, `gh … view|list`. Rapport : `kesh-gate-logs/e95/95-4/validation-p2.md`.

## Points à relire (un par finding de la P1), chacun au code

1. **V1-1** : `invoice-pdf-error-charset-invoice-number` (fr-CH:1092, de/it/en-CH:1023, repli `invoice_pdf_service.rs:868`) : la fiche
   (D-c, AC6) dit-elle vrai (le numéro est conservé par la dévalidation) ? Les motifs ajoutés à l'AC6 (`ne se corrige pas`,
   `cannot be corrected`, `nicht korrigieren`, `non si corregge`) correspondent-ils au texte réel des quatre catalogues ?
2. **V1-2** : `invoice-error-illegal-state` est-elle réellement morte (grep dans `crates/*/src`, `frontend/src`, accès par préfixe
   `invoice-error-`) ? Le retrait des quatre catalogues et `sitesTotal` 4290 sont-ils cohérents (AC2, T2, D-c) ?
3. **V1-3** : `REPLIS_A_SITE_UNIQUE` (`frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts`, 97 vers 98, commentaire et prose
   « quatre-vingt-dix-sept » compris) ; `MOTIF_DEVALIDATION` (`i18n-validation-facture-promesse.test.ts:28`) : l'extension demandée à
   l'AC2 est-elle faisable et non fausse par construction ?
4. **V1-4** : l'angle mort sur l'utilisateur sans droit est retiré ; la page affiche bien `invoice-edit-forbidden` en premier
   (`invoices/[id]/edit/+page.svelte`, branche `!canWrite`) ; plus aucune trace du texte retiré dans la fiche.
5. **V1-5** : les deux restes de la 95-6 en D5 (`ExpensePieCard.svelte:103`, `de-CH/messages.ftl:1292`) : lignes exactes, motif de
   la classe « rien » juste.
6. **V1-6** : `gh issue view 1955 --json milestone` rend v0.26.0 ; plus aucune question périmée (Q2, Q4, « aucun milestone ») dans la
   fiche, le fichier d'epic ni `sprint-status.yaml` (grep de la valeur : `Q4`, `aucun milestone`, `sans milestone`).
7. **V1-7** : `frontend/tests/e2e/invoice-edit-guard.spec.ts:81` ; sites attendus de l'AC6 (`de-CH:255, 511, 1253, 4280, 4438`,
   `it-CH:508`) : chaque ligne citée est-elle bien le texte annoncé ? AC5 : `facturation.tex:30` est-elle la règle R004 ?
8. **Propagation** : grep du symptôme corrigé sur tout le dépôt (`Q4`, `97`, `4290`, `invoice-error-illegal-state`, `sans milestone`,
   chemins absolus de la station) ; cohérence fiche, fichier d'epic et `sprint-status.yaml` (parse YAML valide, statut `drafted`) ;
   aucun mot-clé de fermeture dans `git log origin/main..HEAD --format=%B`.

## Rapport

Findings `V2-n`, sévérité (CRITICAL, HIGH, MEDIUM, LOW), avec `chemin:ligne` et extrait lu ; décompte recompté ; **axes exercés** et
**axes non exercés** (avec la raison) ; commandes lancées. Un « 0 finding » sans cette liste ne compte pas comme passe.
