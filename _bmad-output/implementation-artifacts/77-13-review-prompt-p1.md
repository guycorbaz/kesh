# Prompt de la revue de code P1 — story 77-13, *Comptabilité analytique* et *Export de souveraineté*

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais**. Le développement (Opus 5.5) a livré sur la branche
`story/77-13-analytique-exports`. Aucun code de production, aucune migration, aucun E2E : seuls des `.tex` et quatre captures changent.

**Hors de cette revue** : les réponses à **Q1** (ce que compte le coût investi) et à **Q2** (qui télécharge l'export) reviennent au Project Lead. Le
manuel décrit le code tel qu'il est ; que la règle soit bonne ou non n'est pas un finding. Qu'elle soit mal décrite en est un.

## Mission

Relis en relecteur adversarial le diff `git diff 9494d4d09..HEAD -- docs/manual` :

- `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex` et `exports-de-souverainete.tex` (réécrits) ;
- `bienvenue-dans-kesh.tex` (deux `\item` de la note des chapitres réécrits) ;
- `annexes.tex` (trois entrées du glossaire, version 0.23.0) ;
- `tracabilite-journal-d-audit.tex` (l'API du journal, l'export) ;
- `../administration/securite.tex` (point *Portée*) et `../administration/sauvegarde-et-restauration.tex` (titre cité, deux fois) ;
- `docs/manual/fr/screenshots/` : `comptes-analytiques.png`, `analytique-changer-compte.png`, `analytique-depenses.png`, `export-global.png`.

Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Qualité du code*),
`docs/manual/guide-de-redaction.md`, la fiche `77-13-analytique-exports.md` en entier (Dev Agent Record compris), puis
`tracabilite-journal-d-audit.tex` et `facturation.tex` comme modèles de ton et de forme.

## Axes (tous obligatoires)

1. **Ancien texte contre nouveau, règle par règle.** Les anciens chapitres se lisent par
   `git show 9494d4d09:docs/manual/fr/chapitres/utilisateur/<fichier>.tex`. Reprends-les phrase par phrase, **sans partir de l'inventaire de la
   fiche** : pour chaque règle, donne la puce neuve qui la porte, le renvoi lu (fichier et ligne) ou le motif du retrait. Compare ensuite ton
   relevé à l'inventaire (71 lignes, OA01 à OA37 et OE01 à OE34). Une règle perdue est un finding.
2. **Chaque règle contre le code.** Pour R001 à R051 (analytique), R001 à R029 (export) et chaque puce sans marqueur, ouvre le code et dis si la
   phrase est vraie, complète et sans excès. Vise d'abord les écarts à la fiche et les points délicats :
   - archivage (R015, R016, R017, R049, R050) : `repositories/projects.rs`, `invoices.rs`, `supplier_invoices.rs`, `reconciliation.rs`, et les
     formulaires du frontend ;
   - dates *Début* et *Fin* : bornent-elles autre chose que la vue cumulée ? (puce sans marqueur de *Créer*, R037) ;
   - changement de compte (R025 à R034, R051) : `project_reassignment.rs`, `ProjectReassignDialog.svelte`, périodes closes et clés API ;
   - rapports (R035 à R048) : `project_report.rs`, `services/rapports.rs` ; R045 au mot près ;
   - export (R001 à R029) : `exports/global.rs`, `csv_tables.rs`, `metadata.rs`, `routes/exports.rs`, `util.rs` ; la liste des fichiers contre
     `TABLES_EXPORTEES`, les absents contre `TABLES_HORS_EXPORT`, les décimales colonne par colonne.
3. **Libellés.** Chaque nom d'écran, de bouton, de champ et chaque message cité se lit mot pour mot, apostrophe comprise, au catalogue fr-CH
   (`crates/kesh-i18n/locales/fr-CH/messages.ftl`) ou au code du serveur. « Réglages » (majuscule) et « projet » sont absents.
4. **Gestes.** Joue chaque procédure au code de l'écran : chaque étape est-elle possible, dans cet ordre, pour le rôle dit ? Le remède de chaque
   ligne des tableaux de refus aboutit-il (sous-comptes archivés à détacher, brouillon au compte archivé, règle d'affectation) ?
5. **Manuel, PDF compris.** Compile une **copie** de `docs/manual` sous ton dossier temporaire (`make user`, `make admin`), zéro référence
   indéfinie. Aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`), vérifie que chaque règle y figure, et regarde les
   pages des deux chapitres en image : débordement, titre seul en bas de page, capture illisible. Un autre chapitre contredit-il ceux-ci
   (`reconciliation-bancaire.tex`, `rapports-comptables.tex`, `ecritures-comptables.tex`, `factures-fournisseurs-et-paiements.tex`,
   `faq-et-depannage-utilisateur.tex`, `securite.tex`, `sauvegarde-et-restauration.tex`) ? Le PDF du dépôt est plus ancien que les sources : il se
   régénère à la release, ce n'est pas un finding.
6. **Captures.** Données inventées, thème clair, chacune dans la partie « Comment faire », conforme à sa légende et au texte.
7. **Promesses et loi.** Relance les motifs P1 à P8 et `\bart\.` de l'AC 3 sur le texte aplati : 0 après. Cherche toute promesse neuve.
8. **Guide de rédaction.** `python3 -I scripts/langage-clair.py` (`mesure`, `structure`, `glossaire` ; `--label sec:comptabilite-analytique` et
   `--label sec:exports`) : 0 phrase au-dessus de 25 mots, 0 erreur, 8 et 6 sous-sections, 51 et 29 marqueurs, 0 terme à éviter. À la main : une
   idée par puce, voix active, mots d'un lecteur ni comptable ni informaticien, une règle écrite une seule fois (point 15), aucun numéro
   d'issue, de version ou d'epic, aucun nom de tiers.
9. **Journal d'audit et export (D9).** Les trois textes (R001 de l'export, *Traçabilité*, *Portée* de `securite.tex`) disent-ils la même chose, et
   chaque phrase est-elle vraie lue seule ? Reste-t-il au manuel une phrase que l'export dément ?
10. **Périmètre et chiffres.** Le diff ne touche ni PDF, ni `CHANGELOG.md`, ni code. Recompte depuis la source les chiffres du Dev Agent Record.
    Relis le § *Recoupement avec la story 80-1a* : la forme neuve reçoit-elle ses changements sans perte ?

## Interdits

- Aucune écriture dans le dépôt : pas de `git add`, `commit`, `merge`, `checkout`, `stash`, ni `sed -i`, ni redirection vers un fichier du
  dépôt ; pas de `cargo`, `npm`, `docker`, `scripts/prepare-release.sh` ni d'autre script mutant. `make` seulement dans la copie.
- Aucune écriture sur GitHub. Aucun sous-agent.

## Livrable

Le décompte **C / H / M / L** ; chaque finding avec sa sévérité, son fichier, sa ligne, la preuve citée et le correctif proposé ; puis la liste
des axes **exercés** et **non exercés**, avec ce qui a été lu pour chacun. Un « 0 finding » sans cette liste ne compte pas comme passe. Un finding
CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
