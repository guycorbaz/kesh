# Validation de la fiche 96-11 (avoir sur une facture qui porte un règlement) — passe 1 (complète)

Tu es une lentille de validation **adversariale**, en contexte frais. Tu écris en français. **Modèle : Opus** (première passe, jamais ciblée, jamais Haiku). Passe complète.

## Objet

La fiche `_bmad-output/implementation-artifacts/96-11-avoir-facture-reglee.md`, sur la branche `story/96-11-avoir-facture-reglee` (partie de `epic/96-corrections-p2`). Issue #1878 (P3). Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Le prompt d'une passe doit NOMMER le manuel*, § *Une passe déclare ses axes exercés*, § *Les cas rares s'écrivent, ils ne se codent pas*), `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`, la fiche modèle `96-4-comptes-bancaires-relecture-perimee.md`, puis le code. Le texte de #1878 est cité dans la fiche ; ne lance pas `gh`.

## Axes (à exercer tous, et à déclarer)

1. **Prémisses au code.** Chaque ligne citée (`invoices/[id]/+page.svelte` : bouton, dialogue, `loadSettlements`, `creditNoteError` ; `credit_notes.rs` : garde de règlement ; `errors.rs` de `kesh-db` et de `kesh-api`) est lue, dans la branche. Une prémisse fausse est un finding.
2. **Complétude : l'ensemble clos des cas où le serveur refuse.** Recompte de zéro, sans repartir du tableau de la fiche : toute cause de refus de `create_credit_note` et de `CreditNoteBlockedBySettlement` (règlement unitaire, groupé, `write_off`, `paid_at` seul, règlement annulé puis refait, facture non validée, avoir déjà présent). Pour chacune : la page la connaît-elle (liste, `paidAt`, `amountSettled`) ? Le signal `settlementsLoaded && settlements.length > 0` ne dit-il jamais « refus » à tort ? Une liste non vide peut-elle coexister avec un avoir accepté ?
3. **Le conseil est un geste qui existe.** « Annuler le règlement », « Annuler le solde », « Annuler le rapprochement », le titre « Règlements » : existent-ils à l'écran, dans les cas annoncés, pour le rôle qui voit « Créer un avoir » (`canManage`) ? Le cas du règlement qui ne s'annule pas (motifs de `settlement-cancel`) est-il honnêtement dit ? Le cas d'un règlement groupé : la ligne figure-t-elle dans la liste de la page de chaque facture ?
4. **Textes en quatre langues.** Variables, ponctuation et guillemets de chaque locale, cohérence avec les catalogues voisins (`invoices-settlement-cancel-button` etc.), repli Svelte égal au catalogue, gardes i18n (G9, G13, `i18n-keys.test.ts` `sitesTotal`, un repli par clé, `lint-i18n-ownership`), D3 (le seul texte français modifié).
5. **Tests et mutations.** Les tests rouges prouvent-ils l'AC 1 à 5 ? Les six mutations sont-elles tuées, chacune par un test nommé ? Le test du refus serveur (AC 4) change-t-il de fixture sans perdre sa portée ? `fireEvent.click` atteint-il un gestionnaire sur un bouton non rendu : la leçon de la 96-4 (jsdom) s'applique-t-elle ?
6. **Manuel, PDF compris.** Vérifier le manuel (`docs/manual/fr/`) contre le code, **PDF aplati avant de greper** : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` pour `user-manual.pdf` et `admin-manual.pdf` (sortie standard seulement). R381 et la règle neuve sont-elles justes ? Une autre phrase du manuel (annuler un règlement, solder un reste, dévalider) promet-elle ou contredit-elle le nouveau comportement ? Toute règle visible figure-t-elle ?
7. **Recoupements.** Epic 95 (`epic/95-tableau-de-bord`, lecture par `git show` et `git diff main..epic/95-tableau-de-bord -- <chemin>`) : la fiche dit-elle juste (une ligne de repli de `invoice-validate-confirm-body`, aucun chevauchement) ? Epic 94 (§ *Écartées au tri*, #1878), Epic 91, contributeur (TVA) : fichiers communs relevés au code des branches ?
8. **Périmètre et règles.** Aucune migration, aucun changement d'API ni du refus du serveur ; modules ; Q1 et Q2 sont-elles de vraies décisions, sans trancher à la place de Guy ? Le choix de ne pas rejouer la règle entière est-il cohérent avec la 25-4-a ? Existe-t-il une variante plus simple et aussi sûre ? Gates, captures (six états), notes de version : complets.
9. **Cohérence interne.** Décomptes (six mutations, six captures, cinq cas) recomptés ; Change Log vrai ; statut `drafted` ; ligne de `sprint-status.yaml` (lis le texte) et ligne du fichier d'epic alignées.

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier (pas de redirection `>`, `>>`, `tee`, pas de fichier temporaire). N'exécute **aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python`, `cargo`, `make`, `docker`, `mariadb`, `gh`, `curl`, `sed -i`, ni `git` autre que `git log`, `git show`, `git diff`, `git grep`, `git ls-tree`, ni aucun script du dépôt : **`scripts/prepare-release.sh`, `scripts/regen-test-schema.sh`, `scripts/gate-ci.sh`, `scripts/test-fast.sh`, `scripts/mem-guard.sh` et tout script mutant**.

## Rapport

Moins de 40 lignes : décompte CRITICAL/HIGH/MEDIUM/LOW, chaque finding avec sa preuve citée et sa sévérité, puis **la liste des axes exercés et des axes non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Un finding qui affirme l'absence d'un code ou la présence d'un anti-pattern se prouve par un `grep -nF` cité (§ *Haiku-specific guardrails*).
