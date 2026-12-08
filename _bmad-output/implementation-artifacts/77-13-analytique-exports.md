# Story 77-13 : chapitres « Comptabilité analytique » et « Exports de souveraineté » en langage clair (#1507)

Status: drafted

*Fiche rédigée le 2026-12-08 par l'agent de la 77-13, selon `bmad-create-story`, sur la branche `story/77-13-analytique-exports`
(tête `6ae7538cc`, `epic/77-documentation-langage-clair` après la reprise de `main` ; `main` v0.25.1). **Aucune migration, aucun
code de production, aucun changement d'API, aucun E2E.** Aucune compilation ni aucun gate lancé pour écrire la fiche : seuls
`scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`), `grep`, `git` et `gh` en lecture ont tourné. Les PDF ne se commitent
pas. Modèles : fiches 77-14 et 77-2 (forme, étiquettes, gardes nommées, recoupements). Chaque preuve est un fichier et une ligne lus à la
tête ci-dessus ; le développeur les relit à sa tête de branche.*

## Motif

*Comptabilité analytique* (104 lignes) mêle huit sujets en quatre sections sans parties (créer, imputer, changer après coup, deux
rapports) et porte des règles fausses ou trop larges : « un compte dont des écritures dépendent ne se supprime pas mais
s'archive » (rien ne se supprime jamais), « chaque opération », « tous les flux de saisie », « reste dans les rapports »,
« actifs immobilisés » (le code compte tout actif hors comptes 10…), « décaissement réel » (les dépenses sont des charges
enregistrées, payées ou non), « idéal pour préparer une déclaration fiscale sans rien oublier ». Il tait les droits, le code unique,
les dates *Début* et *Fin* qui bornent la vue cumulée, et l'effet de l'archivage sur les rapports. *Exports de souveraineté*
(125 lignes) tient une phrase de 116 mots, une promesse (« pas encore incluses »), une mention d'issue (#465), un manifeste décrit avec
un « auteur » qui n'existe pas, un nom de fichier d'exemple faux, une durée sans preuve et trois citations de loi que rien au code ne
relie à l'export (même motif que la D6 de la 77-14). Il tait les droits (tout rôle, *Consultation* compris), le format des CSV
(BOM, `;`, instants UTC) et le contenu exact du manifeste. Consigne de Guy : « Enlève les promesses qui n'existent pas. »

## Périmètre

| Fichier (`docs/manual/fr/chapitres/utilisateur/` sauf mention) | Sort |
|---|---|
| `comptabilite-analytique.tex` (104 lignes) | réécrit : huit sections en trois parties, R001 à R048, étiquette neuve `sec:comptabilite-analytique` sur le `\section` (#1920), `sec:reimputation-analytique` conservée |
| `exports-de-souverainete.tex` (125 lignes) | réécrit : six sections en trois parties, R001 à R030, `sec:exports` conservée ; titre « Export de souveraineté » (D1) |
| `bienvenue-dans-kesh.tex`, note « chapitres réécrits » (l. 62-69) | deux `\item` de plus : *Comptabilité analytique* (`\S\ref{sec:comptabilite-analytique}`) et *Export de souveraineté* (`\S\ref{sec:exports}`) |
| `annexes.tex`, glossaire (`sec:glossaire-comptable`) | entrées neuves *Sous-compte analytique* et *Export de souveraineté* ; l'entrée *Compte analytique* se complète d'une phrase sur l'archivage (D2) |
| `annexes.tex`, annexe `sec:evolutions-par-version` | reçoit « 0.23.0 : le titre du PDF d'un rapport analytique garde son libellé et son code entiers » si l'annexe ne le dit pas déjà (D6) |

**Hors périmètre.** `CLAUDE.md` (D18 de l'epic) ; la brochure et le site ; les traductions ; le code et les catalogues ; les autres
chapitres (les écarts vus en chemin vont au § *Défauts vus en chemin*) ; `rapports-comptables.tex`, qui décrit le bandeau de période
et les exports CSV des rapports : il n'est pas modifié, les deux chapitres le **nomment par son titre** (*Rapports comptables*), car il
n'a pas d'étiquette (#1920, 77-12).

**Étiquettes à garder, grep dans tout le dépôt** (`grep -rn "ref{sec:exports}\|ref{sec:reimputation-analytique}" docs crates frontend`) :
`sec:exports` (cinq renvois : `bienvenue-dans-kesh.tex` l. 35, `conseils-d-utilisation-au-quotidien.tex` l. 59,
`tracabilite-journal-d-audit.tex` l. 16 et 32, `lettrage-et-postes-ouverts.tex` l. 177) ; `sec:reimputation-analytique`
(`reconciliation-bancaire.tex` l. 214). Aucun code, aucune garde, aucun `.ts` ne cite l'une ou l'autre. Étiquettes neuves : une par
section (§ *Plan*). Étiquettes citées par les chapitres, qui existent : `sec:reglement-groupe` et `sec:annuler-rapprochement`
(`reconciliation-bancaire.tex` l. 184 et 267), `sec:pdf-fige` (`facturation.tex` l. 582), `sec:tracabilite` (`tracabilite-journal-d-audit.tex`),
`sec:ce-que-fait-kesh` et `sec:responsabilite-utilisateur` (`bienvenue-dans-kesh.tex`), `sec:verrou-periode`, `sec:modifier-ecriture`.
Le manuel d'administration se cite par son titre (*Sauvegarde et restauration*, `sauvegarde-et-restauration.tex` l. 2), jamais par `\ref`.

## Recoupement avec la story 80-1a (branche `story/80-1a-fiche-de-bail`, en attente)

Relevé : `git diff $(git merge-base HEAD story/80-1a-fiche-de-bail) story/80-1a-fiche-de-bail -- '*exports-de-souverainete*'` (14 lignes
changées, tête `ca93b43c0`). **Le chapitre d'analytique n'est pas touché** ; le chapitre d'export l'est de quatre façons :

| Ce que fait la 80-1a | Ce que la 77-13 en fait |
|---|---|
| « Les trente et une tables » → « Les trente-trois tables » | la 77-13 n'écrit plus aucun nombre de tables (D3) : rien à reprendre |
| puce **Baux** : `leases.csv` (fiches de bail, archivées comprises) et `lease_rents.csv` (historique daté du loyer) | une ligne dans le groupe *Baux* de R003 |
| échelle de deux décimales étendue aux « loyers, la garantie et le taux de référence des baux » | une partie de phrase de plus à R018 |
| paragraphe de la cellule qui commence par `=`, `+`, `-` ou `@` (apostrophe, tabulation et retour à la ligne en espaces) | déjà R019 : la phrase de la 77-13 est celle de la 80-1a, dont l'exemple `-5 %` n'est pas repris |

Elle change aussi `frontend/.../export/+page.svelte` et les quatre catalogues (« 33 tables ») et `annexes.tex` (entrées *Mise en demeure*
et *Rappel*, sans lien avec les nôtres). **Le second arrivé résout, dans sa branche, en gardant les deux intentions** (`CLAUDE.md`,
§ *Fusions et fichiers communs*) : si la 77-13 entre la première, la 80-1a reporte ses quatre changements **dans la forme neuve** (la
ligne *Baux* de R003, le membre de phrase de R018, aucune reprise des deux autres) ; si la 80-1a entre la première, la 77-13 reprend
`main`, y lit ces quatre changements et les range à R003 et R018 (E0 du développeur). Dans les deux cas : le conflit est textuel (le
fichier est réécrit de bout en bout), à résoudre à la main ; `git diff` du fichier après fusion relu contre ce tableau.

## Mesures de départ (`scripts/langage-clair.py`, tête `6ae7538cc`, `--lignes`)

| | Analytique (`--lignes 1-104`) | Export (`--lignes 1-125`) |
|---|---|---|
| phrases ; au-dessus de 25 mots ; la plus longue | 34 ; 16 ; 52 mots (l. 64) | 39 ; 7 ; 116 mots (l. 63) |
| paragraphes de plus de 5 phrases | 0 | 0 |
| `structure` : sous-sections ; erreurs ; marqueurs | 4 ; 4 (aucune partie) ; 0 | 5 ; 6 (aucune partie, capture hors de la partie (b)) ; 0 |
| `glossaire` : termes à éviter | 0 | 0 |

## Inventaire clos de l'ancien texte (tête `6ae7538cc`)

États : **exacte** (le code la tient), **fausse** (le code la contredit), **périmée** (vraie hier, fausse aujourd'hui), **douteuse**
(sans preuve au code, ou trop large). Sort : *gardée* (écrite à la règle dite), *corrigée*, *retirée* (motif). Les règles à écrire (R…)
sont au § suivant. Les règles du texte actuel sont toutes en lignes OA (analytique) et OE (export) : **71 lignes**.

### *Comptabilité analytique*

| N° | Le texte dit | État | Preuve (fichier, ligne) | Sort |
|---|---|---|---|---|
| OA01 | on rattache « chaque opération comptable » | douteuse | le solde d'ouverture n'en porte pas (`journal_entries.rs` l. 1091) ; la banque d'un règlement groupé non plus | corrigée, R018, R024 |
| OA02 | il s'ajoute au compte du plan sans le remplacer | exacte | colonne `journal_entry_lines.project_id`, migration `20260702000001` | gardée (concept) |
| OA03 | menu *Administration* → *Comptes analytiques* | exacte | `(app)/+layout.svelte` l. 172 ; `messages.ftl` l. 3688 | gardée, R001 |
| OA04 | code court + nom | exacte | `projects.rs` l. 103-128 | gardée, R002 |
| OA05 | code 32, nom 150, refus sans coupe, message dit le maximum, saisie conservée | exacte | `projects.rs` l. 112-125 ; `+page.svelte` l. 233 | gardée, R003 |
| OA06 | sous-comptes, deux niveaux | exacte | `projects.rs` l. 147-186 | gardée, R008 |
| OA07 | « dont des écritures dépendent ne se supprime pas mais s'archive » | fausse | aucune route `DELETE` (`lib.rs` l. 1235-1247, 1515-1516) ; clé étrangère `RESTRICT` (migration l. 22-25) | corrigée, R011 |
| OA08 | archivé : « disparaît des sélecteurs » | exacte | `projects.api.ts` l. 17 (défaut `false`) ; `JournalEntryForm.svelte` l. 1136-1150 | gardée, R015 |
| OA09 | archivé : « reste dans l'historique et les rapports » | douteuse | le sélecteur des rapports ne propose pas un compte archivé (`reports/+page.svelte` l. 171-173, 1673) ; un sous-compte archivé reste compté dans son parent (`project_report.rs` l. 78-88) | corrigée, R015, R017 |
| OA10 | affectation optionnelle | exacte | `project_id: Option<i64>` partout | gardée, R018 |
| OA11 | « disponible sur tous les flux de saisie » | douteuse | pas au solde d'ouverture (`opening_balances.rs` l. 73) ni à la banque d'un règlement groupé | corrigée, R024 |
| OA12 | écriture manuelle : sélecteur par ligne | exacte | `JournalEntryForm.svelte` l. 1035, 1132 ; `journal_entries.rs` l. 170 | gardée, R019 |
| OA13 | facture : un compte pour le document, reporté sur toutes les lignes | exacte | `invoices.rs` (repository) l. 2569-2576 ; `supplier_invoices.rs` l. 2102 | gardée, R021 |
| OA14 | rapprochement : écriture manuelle, par ligne en ventilation, par défaut sur une règle | exacte | `ManualMatchModal.svelte`, `TransactionSplitModal.svelte`, `RuleFormModal.svelte` ; `reconciliation_rules.rs` l. 84 ; `provider_accept.rs` l. 1898 | gardée, R023 |
| OA15 | brouillon : se corrige dans son formulaire | exacte | `invoices/[id]/+page.svelte` l. 1236-1238 (`status !== 'draft'`) | gardée, R025 |
| OA16 | bouton sur une facture validée, payée ou annulée, pour *Comptable* et *Administrateur* | exacte | idem ; `canManage` l. 110-112 | gardée, R025, R026 |
| OA17 | le dialogue : comptes actifs, le sien s'il est archivé, « — Aucun » ; *Enregistrer* inactif sans changement | exacte | `ProjectReassignDialog.svelte` l. 56-58, 220-233 ; `messages.ftl` l. 4641 | gardée, R027 |
| OA18 | ce qui change : la facture et toutes ses écritures, lignes comprises (vente, règlements, solde du reste, vente et avoir d'une annulée) | exacte | `project_reassignment.rs` (`reassign_invoice`, doc) | gardée, R028 |
| OA19 | règlement groupé : refus, rien d'écrit, annuler le rapprochement | exacte | `project_reassignment.rs` l. (3 bis) ; `errors.rs` l. 6990-7010 ; `messages.ftl` l. 4637 | gardée, R031 |
| OA20 | si l'annulation est impossible, la facture garde son compte | exacte | conséquence de OA19 ; `reconciliation-bancaire.tex` l. 267 | gardée (renvoi), R031 |
| OA21 | ne touche ni montant, ni compte du plan, ni date, ni numéro, ni lettrage, ni rapprochement, ni règlement, ni statut | exacte | `project_reassignment.rs` l. 1-8 ; `messages.ftl` l. 4640 | gardée, R029 |
| OA22 | règlement annulé et sa contre-passation : gardent leur compte, effet net nul | exacte | `reassign_invoice` (lit `invoice_settlements`, où un règlement annulé n'est plus) | gardée, R030 |
| OA23 | exercice clos ou verrou : *Administrateur* web seul, avertissement, *Confirmer* ; *Comptable* et clé refusés | exacte | `project_reassignment.rs` l. 336-352 ; `errors.rs` l. 2089-2135 ; `messages.ftl` l. 4632-4651 | gardée, R032 |
| OA24 | trace « Compte analytique de la facture changé », avec l'ancien et le nouveau compte, les écritures, l'accusé ; clé API nommée | exacte | `project_reassignment.rs` l. 533-548 ; `messages.ftl` l. 4631 | gardée, R034 |
| OA25 | deux onglets de *Rapports* | exacte | `messages.ftl` l. 2449, 2459 ; `reports/+page.svelte` l. 1144-1150 | gardée, R035 |
| OA26 | exportables en PDF et CSV | exacte | `lib.rs` l. 1598-1613 ; `reports/+page.svelte` l. 1709, 1718 | gardée, R038 |
| OA27 | vue « cumulée depuis l'origine du compte » | douteuse | borne basse = *Début* du compte (aucune sans *Début*), borne haute = *Fin* du compte, sinon aujourd'hui (`services/rapports.rs` l. 1029-1045) | corrigée, R037 |
| OA28 | agrégation des sous-comptes | exacte | `project_report.rs` l. 70-92 (racine : ses enfants ; sous-compte : lui seul) | gardée, R036 |
| OA29 | dépenses : charges taguées, par sous-compte puis compte, sous-totaux et total | exacte | `project_report.rs` l. 266-352 | gardée, R041, R042 |
| OA30 | se déplie en écritures ; « #12 » ouvre la fiche | exacte | `ProjectExpensesView.svelte` l. 75-134 | gardée, R043 |
| OA31 | icône de livre : grand livre de la période ; cumulé : exercice en cours | exacte | `ProjectExpensesView.svelte` l. 25, 85-103 | gardée, R043 |
| OA32 | « Idéal pour préparer une déclaration fiscale sans rien oublier » | douteuse | promesse : le rapport ne lit que les lignes taguées ; la déclaration relève de l'utilisateur (R001 de *Bienvenue*) | retirée |
| OA33 | coût investi = « charges + actifs immobilisés », trésorerie banque et caisse exclue | fausse | tout compte d'actif dont le numéro ne commence pas par 10, créances et TVA récupérable comprises (`project_report.rs` l. 457-461) | corrigée, R045, Q1 |
| OA34 | revenus ; résultat net ; rendement % = revenus ÷ coût investi | exacte | `project_report.rs` l. 435-438, 495-520 | gardée, R046, R047 |
| OA35 | PDF : titre entier, nom abrégé par « … » (« depuis la version 0.23.0 ») | exacte | `kesh-report/src/pdf.rs` l. 433-460 | gardée, R040 ; version → annexe (D6) |
| OA36 | « Dépenses » hors TVA (TVA récupérable sur un compte d'actif) | exacte | seuls les comptes de charge comptent (`project_report.rs` l. 269) ; compte désigné d'actif (`supplier_invoices.rs` l. 153-179) | gardée, R044 |
| OA37 | « usage privé : le montant affiché correspond au décaissement réel » | fausse | une facture fournisseur non payée figure déjà aux dépenses (charge débitée à la validation) | corrigée, R044 |

### *Exports de souveraineté*

| N° | Le texte dit | État | Preuve (fichier, ligne) | Sort |
|---|---|---|---|---|
| OE01 | export de vos données en CSV ouvert avec un manifeste portant le SHA-256 de chaque fichier | exacte | `exports/global.rs` l. 286-330 ; `metadata.rs` l. 40-58 | gardée, R002 |
| OE02 | toute la comptabilité : ventes, achats, avoirs, règlements, banque, grand livre, comptes analytiques, journal d'audit | exacte | `global.rs` l. 118-146 (`TABLES_EXPORTEES`) | gardée, R002 |
| OE03 | ce qu'il ne contient pas : réglages techniques, secrets, **fichiers** des pièces | exacte | `global.rs` l. 175-258 (`TABLES_HORS_EXPORT`) | gardée, R008, R010 à R014 |
| OE04 | « la liste exacte figure sur l'écran d'export » ; le manifeste énumère les fichiers | exacte | `export/+page.svelte` l. 72-77 ; `messages.ftl` l. 2780 ; `metadata.rs` l. 54-58 | gardée, R003 |
| OE05 | sauvegarde complète : export `.keshbackup`, format propriétaire, relu dans Kesh seul | exacte | `messages.ftl` l. 2501 (*Sauvegarde complète*) | gardée, R015 |
| OE06 | format ouvert et empreinte « facilitent la conservation exigée par l'art. 958f CO » | douteuse | aucun code ni test ne relie l'export à cet article | retirée (D4), R028 |
| OE07 | « ne constituent pas la garantie que l'Olico (art. 9 al. 1 let. b) demande » ; empreinte calculée et conservée par vous, sans horodatage ni tiers | douteuse | le fait est exact (`metadata.rs` l. 66-82 : aucun horodatage, aucune signature) ; l'article cité ne se prouve pas au code | corrigée (fait gardé, article retiré), R026 |
| OE08 | « complétez par un dispositif d'archivage tiers » | exacte | conseil | gardée, R030 |
| OE09 | « les trente et une tables » | exacte | `TABLES_EXPORTEES` : 31 (la 80-1a la porte à 33) | retirée : plus de nombre (D3) |
| OE10 | la liste des 31 fichiers, par groupe | exacte | `global.rs` l. 437-558 (`push_csv!`) : les 31 noms du texte y sont, aucun de plus | gardée, R003 |
| OE11 | `metadata.json` : « version de Kesh, date, auteur, et le hash SHA-256 de chaque fichier » | fausse | pas d'auteur ; il porte aussi la société, la langue, la portée et le nombre de lignes (`metadata.rs` l. 40-52) | corrigée, R025 |
| OE12 | échelles : 4 décimales (montants, prix, quantités, totaux), 2 (taux de TVA, frais de rappel, montants et soldes des relevés), 10 (cours) ; point décimal sans séparateur | exacte | `csv_tables.rs` l. 110-137 ; l. 446-458, 624-625, 805-806, 909, 1008 | gardée, R018 |
| OE13 | absents : clés d'API, clés du serveur MCP, jetons de session (secrets) | exacte | `global.rs` l. 209-240 | gardée, R010 |
| OE14 | absents : compteurs de numérotation | exacte | `global.rs` l. 177-196 | gardée, R012 |
| OE15 | absents : réglages, envois, prompts et historique du serveur MCP | exacte | `global.rs` l. 197-250 | gardée, R011 |
| OE16 | absent : registre des utilisateurs, sans perte | exacte | `global.rs` l. 229-240 ; `audit_log.actor_label` | gardée, R013 |
| OE17 | absents : gabarits d'e-mail, état d'installation | exacte | `global.rs` l. 241-250 | gardée, R014 |
| OE18 | fichiers des pièces « pas encore » inclus ; chemin dans `imported_supplier_invoices.csv` | exacte (fait), promesse (P1) | `csv_tables.rs` l. 1775, 1809 (`storage_path`) | gardée sans « pas encore », R008 |
| OE19 | PDF des factures émises absents ; `invoices.csv` porte `pdf_sha256`, `pdf_frozen_at`, `pdf_language` | exacte | `csv_tables.rs` l. 603-608, 637-639 | gardée, R009 |
| OE20 | chemin *Administration* → *Export global*, bouton *Lancer l'export* | exacte | `+layout.svelte` l. 173 ; `messages.ftl` l. 2499, 2775 | gardée (étapes) |
| OE21 | pas d'exercice à choisir, pas de format | exacte | `metadata.rs` l. 67, 80 (`fiscal_year_scope = "all"`) | gardée, R005 |
| OE22 | « quelques secondes à une minute selon le volume » | douteuse | aucune durée garantie (un test de charge borne à 10 s sur des données d'essai) | retirée |
| OE23 | tables lues l'une après l'autre : une saisie concurrente peut y être coupée ; lancez-le quand personne ne saisit | exacte | `global.rs` l. 22-27 ; issue #465 ouverte | gardée, R022 (numéro retiré) |
| OE24 | la sauvegarde complète est lue dans un seul instantané | exacte | `kesh_db::snapshot::ReadSnapshot` (`global.rs` l. 27) | gardée, R022 |
| OE25 | `metadata.json` donne un SHA-256 par fichier | exacte | `metadata.rs` l. 54-58 | gardée, R025 |
| OE26 | script : `unzip`, `sha256sum`, `jq -r '.tables["f"].sha256'` | exacte | clés `tables`, `sha256` ; CSV à la racine du ZIP (`build_zip`) | gardée, R027 |
| OE27 | nom d'exemple `kesh-export-2026-05-20.zip` | fausse | `kesh-export-<société>-AAAA-MM-JJ.zip` (`routes/exports.rs` l. 125-132) | corrigée, R020 |
| OE28 | titre : « Conservation OLICo 10 ans (CO Art. 958f al. 1) » | douteuse | citation sans lien au code | corrigée (titre sans article), R028 |
| OE29 | générer l'export à la clôture de chaque exercice | exacte | conseil (l'export n'a pas d'exercice, OE21) | gardée, R029 |
| OE30 | calculer le SHA-256 du ZIP | exacte | conseil ; Kesh ne le calcule pas (`metadata.rs`) | gardée, R029 |
| OE31 | stocker ZIP et empreinte sur un support adapté | exacte | conseil | gardée, R029 |
| OE32 | revérifier l'empreinte chaque année | exacte | conseil | gardée, R029 |
| OE33 | garder le manuel de la version (« procédure documentée OLICo Art. 9 al. 1.b ch. 4 ») | douteuse | l'article ne se prouve pas ; la version se lit au manifeste (`keshVersion`) | corrigée (sans article), R029 |
| OE34 | légende de capture : « pour la conservation OLICo » | douteuse | même motif ; la capture n'existe pas (`export-souverainete.png` absente) | corrigée |

**Décompte** (recompté depuis les deux tableaux, périmètre : lignes OA01 à OA37 et OE01 à OE34 de ce fichier, tête `6ae7538cc`) : **71
règles** = 55 exactes, 5 fausses (OA07, OA33, OA37, OE11, OE27), 0 périmée, 11 douteuses. *Analytique* 37 = 29 + 3 + 0 + 5 ; *Export*
34 = 26 + 2 + 0 + 6. **Promesses fausses** (sans issue) : OA32 et la formule « pas encore » d'OE18 (§ suivant).

## Promesses et mentions à retirer (relevé sur texte aplati : `tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>' | wc -l`)

| # | Affirmation | Fichier | Avant | Sort |
|---|---|---|---|---|
| P1 | « ne sont \textbf{pas encore} incluses » (pièces justificatives) | `exports-de-souverainete.tex` l. 73-74 | 1 (motif : `pas encore`) | fait écrit sans « encore » (R008) |
| P2 | « Idéal pour préparer une déclaration fiscale sans rien oublier » | `comptabilite-analytique.tex` l. 88 | 1 (`Idéal pour préparer`) | retirée |
| P3 | « (depuis la version~0.23.0) » | `comptabilite-analytique.tex` l. 97 | 1 (`-oE '0\.[0-9]{1,2}\.[0-9]{1,2}'`) | annexe (D6) |
| P4 | « issue \#465 » ; « \#12 » n'est pas une issue (numéro d'écriture, gardé) | `exports-de-souverainete.tex` l. 89 | 1 (`-oE '\\#[0-9]+'` rend 2 : #12 et #465) | #465 retiré, la limite reste R022 |
| P5 | « OLICo », « Olico », « art. 958f » | `exports-de-souverainete.tex` (l. 21-24, 83, 114-125) | 7 (`-oiE 'olico\|958f'`) | retirés sauf une mention de la durée légale (D4) |
| P6 | « quelques secondes à une minute selon le volume » | `exports-de-souverainete.tex` l. 87 | 1 (`quelques secondes`) | retirée |
| P7 | jargon : `metadata.json` « auteur », « drill-down », « taguée » | les deux | « auteur » 1 ; « drill-down » 1 ; « taguée » 1 | « auteur » retiré (R025) ; « drill-down » et « taguée » absents du texte neuf |

Après : chaque motif rend 0 aux deux fichiers (P5 : une seule occurrence de « 958f » admise, voir D4). Un balayage sans occurrence
(« prévu », « à venir », « bientôt », « futur », « sera », « ultérieure ») rend 0 aux deux fichiers aujourd'hui : il ne prouve rien et
n'entre pas aux AC.

## Règles à écrire (partie (c)), une règle sous un marqueur

Marqueurs de chaque fichier : `% R001`… (format que compte `structure`). **Analytique : R001 à R048. Export : R001 à R030.** Une règle
s'écrit une fois ; ailleurs, un `\ref`. Origine : OA/OE (ancien texte) ou **N** (règle que le texte actuel tait, lue au code). Ce tableau
décrit le contenu, non le texte final ; le guide fixe la forme (une règle par puce, deux marqueurs au plus par puce, rôles séparés).

### Analytique

| R | Règle | Origine | Preuve (fichier, ligne) | Section |
|---|---|---|---|---|
| R001 | *Administration* → *Comptes analytiques* : réservé au *Comptable* et à l'*Administrateur* ; le rôle *Consultation* voit l'entrée de menu, mais l'écran le renvoie à l'accueil | OA03, **N** | `+layout.svelte` l. 172 ; `settings/projects/+page.ts` l. 9-14 ; `lib.rs` l. 1235-1247 et 1249-1264 (création, modification, archivage : `require_comptable_role`) ; lecture ouverte à tout rôle l. 1515-1516 ; #1883 ouverte | Créer |
| R002 | Un compte porte un *Code* et un *Nom* ; *Description*, *Compte analytique parent*, *Début* et *Fin* sont facultatifs | OA04, **N** | `+page.svelte` l. 198-232 ; `projects.rs` l. 36-57 | Créer |
| R003 | *Code* : 32 caractères au plus ; *Nom* : 150. Kesh refuse un texte trop long, même collé, sans le couper ; le message dit le maximum et la saisie reste à l'écran | OA05 | `projects.rs` l. 112-125 ; `+page.svelte` l. 233 | Créer |
| R004 | Kesh refuse un code vide (« Le code du compte analytique est requis. ») et un nom vide (« Le nom du compte analytique est requis. ») | **N** | `projects.rs` l. 108-121 ; `messages.ftl` l. 3807-3808 | Créer |
| R005 | Un code ne sert qu'une fois dans la société, comptes archivés compris ; sinon « Ressource déjà existante », sans nommer le champ | **N** | migration `20260702000001` l. 33 ; `errors.rs` l. 5602-5640 ; `messages.ftl` l. 20 ; #1977 | Créer |
| R006 | Kesh refuse un *Début* après la *Fin* : « La date de début est postérieure à la date de fin. » | **N** | `projects.rs` l. 131-140 | Créer |
| R007 | Création, modification, archivage et réactivation s'inscrivent au journal (« Compte analytique créé », « modifié », « archivé », « réactivé ») : renvoi à *Traçabilité* | **N** | `projects.rs` l. 251, 305, 368 ; `messages.ftl` l. 4009-4013 | Créer |
| R008 | Un compte a deux niveaux au plus : un compte, puis ses sous-comptes | OA06 | `projects.rs` l. 165-170 | Sous-comptes |
| R009 | Le parent d'un sous-compte est un compte de premier niveau et n'est pas archivé ; un compte n'est pas son propre parent. Messages : « Un sous-compte analytique ne peut pas être parent (hiérarchie limitée à 2 niveaux). », « Le compte analytique parent est archivé — désarchivez-le d'abord. » | **N** | `projects.rs` l. 156-178 | Sous-comptes |
| R010 | Un compte qui a des sous-comptes ne devient pas un sous-compte (« …il ne peut pas devenir lui-même sous-compte analytique. ») | **N** | `projects.rs` l. 179-185 | Sous-comptes |
| R011 | Un compte analytique ne se supprime jamais : il s'archive | OA07 (corrigée) | aucune route `DELETE` ; clé étrangère `RESTRICT` | Archiver |
| R012 | L'archivage est libre, même pour un compte utilisé, et se défait par *Désarchiver* | **N** | `projects.rs` l. 320-380 | Archiver |
| R013 | Kesh refuse d'archiver un compte qui a des sous-comptes actifs : « …archivez-les d'abord. » | **N** | `projects.rs` l. 339-345 | Archiver |
| R014 | Kesh refuse de désarchiver un sous-compte dont le compte parent est archivé | **N** | `projects.rs` l. 346-355 | Archiver |
| R015 | Un compte archivé ne se propose ni dans les écrans de saisie ni dans les rapports ; *Afficher les comptes analytiques archivés* le montre dans la liste | OA08, OA09, **N** | `projects.api.ts` l. 17 ; `reports/+page.svelte` l. 171-173 ; `+page.svelte` l. 179 | Archiver |
| R016 | Kesh refuse un compte archivé sur une nouvelle opération (message d'erreur général « Transition d'état interdite ») ; un avoir, un règlement et leur annulation gardent celui de leur facture | **N** | `projects.rs` (repository) l. 117-121 ; `credit_notes.rs` l. 775-783 ; `facturation.tex` l. 260 | Archiver |
| R017 | Ce qui porte déjà un compte archivé le garde ; un sous-compte archivé reste compté dans le rapport de son compte parent | OA09 (corrigée) | `project_report.rs` l. 78-88 | Archiver |
| R018 | L'imputation est facultative | OA01, OA10 | `Option<i64>` | Imputer |
| R019 | Écriture manuelle : un compte analytique **par ligne** | OA12 | `JournalEntryForm.svelte` l. 1132-1150 | Imputer |
| R020 | Le sélecteur de la grille n'apparaît que si la société a au moins un compte analytique actif, ou si une ligne en porte déjà un | **N** | `JournalEntryForm.svelte` l. 196-199 | Imputer |
| R021 | Facture de vente ou fournisseur : un compte pour tout le document ; Kesh le reporte sur chaque ligne de l'écriture | OA13 | `invoices.rs` (repository) l. 2569-2576 | Imputer |
| R022 | Un avoir et un règlement reprennent le compte de leur facture | **N** | `credit_notes.rs` l. 775-783 ; `invoice_settlements_write.rs` l. 139-147, 431 | Imputer |
| R023 | Rapprochement bancaire : un compte pour une écriture manuelle, un compte par ligne pour une ventilation, un compte par défaut sur une règle d'affectation | OA14 | voir OA14 | Imputer |
| R024 | Pas d'imputation au solde d'ouverture ; la ligne de la banque et celle de l'écart d'un règlement groupé n'en portent pas (renvoi `\S\ref{sec:reglement-groupe}`) | OA01, OA11, **N** | `opening_balances.rs` l. 73 ; `reconciliation-bancaire.tex` l. 214 | Imputer |
| R025 | Brouillon : se corrige dans son formulaire. Facture validée, payée ou annulée : bouton *Changer le compte analytique* de sa fiche | OA15, OA16 | `invoices/[id]/+page.svelte` l. 1236-1243 | Changer |
| R026 | Réservé au *Comptable* et à l'*Administrateur* ; une clé d'API en lecture et écriture le fait aussi, en période ouverte | OA16, **N** | `routes/invoices.rs` l. 1478-1488 (doc du handler) ; `lib.rs` l. 921-928 | Changer |
| R027 | Le dialogue propose les comptes actifs, le compte actuel s'il est archivé, et « — Aucun » ; *Enregistrer* reste inactif tant que rien ne change ; Kesh refuse un compte archivé comme nouveau compte | OA17, **N** | `ProjectReassignDialog.svelte` l. 56-58, 220-233 ; `project_reassignment.rs` (étape 5) | Changer |
| R028 | Le geste change la facture et toutes ses écritures, ligne par ligne : la vente, les règlements (rapprochements compris), le solde du reste, et pour une facture annulée la vente et l'avoir ; les deux rapports suivent aussitôt | OA18 | `project_reassignment.rs` (doc de `reassign_invoice`) | Changer |
| R029 | Le geste ne touche aucun montant, compte du plan, date, numéro, lettrage, rapprochement, règlement ni statut | OA21 | `project_reassignment.rs` l. 1-8 | Changer |
| R030 | Un règlement annulé et sa contre-passation ne sont plus rattachés à la facture : ils gardent leur compte, leur effet net est nul | OA22 | `reassign_invoice` | Changer |
| R031 | Kesh refuse (« Cette facture est réglée avec d'autres par un même virement… ») si la facture est dans un règlement groupé ; **annulez d'abord le rapprochement** (`\S\ref{sec:annuler-rapprochement}`) ; s'il ne s'annule pas, la facture garde son compte | OA19, OA20 | `errors.rs` l. 6990-7010 | Changer |
| R032 | Exercice clos ou période verrouillée : seul un *Administrateur* connecté à l'interface web confirme, après l'avertissement (exercice ou date du verrou, nombre d'écritures, rapports qui changent) ; un *Comptable* ou une clé d'API reçoit un refus ; rien n'est écrit | OA23 | `project_reassignment.rs` l. 336-352 ; `errors.rs` l. 2096-2135 | Changer |
| R033 | Si rien ne change, rien n'est écrit ; si la facture a changé entre-temps : « Conflit de version — la ressource a été modifiée » | **N** | `project_reassignment.rs` (étapes 2 et 4) ; `messages.ftl` l. 21 | Changer |
| R034 | Chaque changement s'inscrit au journal (« Compte analytique de la facture changé »), avec l'ancien et le nouveau compte et les écritures touchées ; une clé d'API y est nommée | OA24 | `project_reassignment.rs` l. 533-548 ; limite : #1450 | Changer |
| R035 | *Rapports* a deux onglets, *Dépenses par compte analytique* et *Rendement par compte analytique* ; chaque rapport porte sur **un seul** compte choisi dans la liste, les sous-comptes en retrait | OA25, **N** | `reports/+page.svelte` l. 1666-1680 ; `lib.rs` l. 1598-1613 | Rapports |
| R036 | Un compte de premier niveau donne lui et ses sous-comptes, archivés compris ; un sous-compte donne lui seul | OA28 | `project_report.rs` l. 70-92 | Rapports |
| R037 | *Période* : *Exercice* (un seul exercice ; dates réglables) ou *Cumulé depuis l'origine* : du *Début* du compte (sans *Début* : aucune borne) à sa *Fin*, sinon à aujourd'hui | OA27 | `services/rapports.rs` l. 1029-1045 ; `reports/+page.svelte` l. 1683-1692 | Rapports |
| R038 | Le bouton *Générer* charge le rapport ; *PDF* et *CSV* exportent le rapport affiché (le bandeau de période et les cellules des CSV : *Rapports comptables*) | OA26 | `reports/+page.svelte` l. 1696-1720 | Rapports |
| R039 | Tous les rôles voient et exportent ces rapports ; chaque affichage et chaque export s'inscrit au journal (renvoi *Traçabilité*) | **N** | `services/rapports.rs` l. 142-176 | Rapports |
| R040 | PDF : le titre garde son libellé et le code du compte ; seul le nom s'abrège par « … » quand il dépasserait la page | OA35 | `kesh-report/src/pdf.rs` l. 433-460 | Rapports |
| R041 | *Dépenses* compte les comptes de charge ; le montant est débit moins crédit : une charge créditée diminue | OA29, **N** | `project_report.rs` l. 266-290 | Dépenses |
| R042 | Une section par compte analytique (le compte, puis ses sous-comptes par code), un sous-total par section, un total ; une section sans dépense et une ligne à zéro sont omises ; message : « Aucune dépense taguée sur ce compte analytique pour la période. » | OA29, **N** | `project_report.rs` l. 297-352 ; `messages.ftl` l. 2452-2455 | Dépenses |
| R043 | Un compte se déplie en écritures ; « #12 » ouvre l'écriture ; l'icône de livre ouvre son grand livre sur la période du rapport (vue cumulée : l'exercice en cours) | OA30, OA31 | `ProjectExpensesView.svelte` l. 75-134 | Dépenses |
| R044 | Les montants sont hors TVA récupérable (un compte d'actif). Ce sont des charges enregistrées, payées ou non, non des paiements | OA36, OA37 | `project_report.rs` l. 269 ; `supplier_invoices.rs` l. 153-179 | Dépenses |
| R045 | *Coût investi* = charges + tous les comptes d'actif dont le numéro ne commence pas par 10 (la trésorerie en est exclue) ; créances et TVA récupérable y entrent donc | OA33 | `project_report.rs` l. 457-461 ; **Q1** | Rendement |
| R046 | *Revenus* = comptes de produit, crédit moins débit ; *Résultat net* = revenus moins charges | OA34 | `project_report.rs` l. 455-466 | Rendement |
| R047 | *Rendement* = revenus ÷ coût investi × 100, à deux décimales ; « — » quand le coût investi n'est pas positif ; le total est calculé sur les totaux, non additionné | OA34, **N** | `project_report.rs` l. 435-438, 506-520 ; `ProjectReturnView.svelte` l. 17 | Rendement |
| R048 | Une ligne sans mouvement est omise ; sans aucun mouvement : « Aucun mouvement tagué sur ce compte analytique pour la période. » | **N** | `project_report.rs` l. 495-499 ; `messages.ftl` l. 2465 | Rendement |

### Export

| R | Règle | Origine | Preuve (fichier, ligne) | Section |
|---|---|---|---|---|
| R001 | Tous les rôles, *Consultation* compris, et une clé d'API en lecture téléchargent l'export : il contient le journal d'audit, que l'écran du journal refuse à *Consultation* (**Q2**) | **N** | `lib.rs` l. 1615-1621 ; `routes/exports.rs` l. 34-40 ; `exports_global_e2e.rs` l. 1214-1219 ; `middleware/auth.rs` l. 141-146 | Contenu |
| R002 | Une archive ZIP : un CSV par table de la société, plus `metadata.json` ; une seule société | OE01, OE02, **N** | `global.rs` l. 286-330 ; `exports.rs` l. 55 | Contenu |
| R003 | Les fichiers, par groupe : écritures et plan comptable ; ventes ; achats ; tiers et analytique ; banque ; paramètres et traçabilité (et *Baux*, par la 80-1a) ; la liste se lit aussi sur l'écran d'export | OE04, OE10 | `global.rs` l. 437-558 ; `messages.ftl` l. 2780 | Contenu |
| R004 | L'export reprend aussi les éléments archivés ou inactifs : comptes, contacts, comptes bancaires clos, comptes analytiques, produits | **N** | `global.rs` l. 299-323, 388-392 ; `exports_global_e2e.rs` l. 733 | Contenu |
| R005 | Un seul export, toute la comptabilité : pas d'exercice ni de format à choisir | OE21 | `metadata.rs` l. 67, 80 | Contenu |
| R006 | Le journal d'audit est le fichier `audit_log.csv`, sans borne (renvoi *Traçabilité*) | OE02 | `audit_log.rs` (repository) l. 384-395 | Contenu |
| R007 | Un compte analytique se retrouve par `project_id` (`journal_entry_lines.csv`, `invoices.csv`, `supplier_invoices.csv`), `default_project_id` (`reconciliation_rules.csv`) et `projects.csv` | **N** | `csv_tables.rs` l. 427, 598, 1184, 1391 | Contenu |
| R008 | Les **fichiers** des pièces justificatives n'y sont pas : le chemin de chaque pièce est dans `imported_supplier_invoices.csv` (colonne `storage_path`) ; le document se sauvegarde à part | OE03, OE18 | `csv_tables.rs` l. 1775, 1809 | Exclusions |
| R009 | Les PDF des factures émises n'y sont pas (`\S\ref{sec:pdf-fige}`) : `invoices.csv` porte leur empreinte, la date et la langue du gel ; le PDF se garde avec le répertoire des documents | OE19 | `csv_tables.rs` l. 603-608, 637-639 | Exclusions |
| R010 | Les clés d'API, les clés du serveur MCP et les jetons de session n'y sont pas : ce sont des secrets | OE13 | `global.rs` l. 209-240 | Exclusions |
| R011 | Les réglages, les envois, les prompts et l'historique des prompts du serveur MCP n'y sont pas | OE15 | `global.rs` l. 197-228 | Exclusions |
| R012 | Les compteurs de numérotation n'y sont pas : les numéros attribués sont déjà sur les pièces | OE14 | `global.rs` l. 177-196 | Exclusions |
| R013 | Le registre des utilisateurs n'y est pas : chaque entrée du journal garde le nom de son auteur au moment de l'écriture | OE16 | `global.rs` l. 229-240 | Exclusions |
| R014 | Les gabarits d'e-mail et l'état d'installation n'y sont pas | OE17 | `global.rs` l. 241-250 | Exclusions |
| R015 | Pour tout sauvegarder, utilisez *Sauvegarde complète* : son fichier `.keshbackup` ne se relit que dans Kesh | OE05 | `messages.ftl` l. 2501 | Exclusions |
| R016 | Chaque CSV est en UTF-8 avec marque d'ordre des octets, séparé par `;`, fin de ligne CRLF, en-têtes à la première ligne ; une cellule qui contient `;`, un guillemet ou un retour est entre guillemets | **N** | `csv_tables.rs` l. 8-16, 56-67 | Format |
| R017 | Les dates s'écrivent `AAAA-MM-JJ` ; les instants en UTC, `AAAA-MM-JJThh:mm:ssZ` (non l'heure de Zurich) ; les booléens `true` et `false` ; une valeur absente est une cellule vide | **N** | `csv_tables.rs` l. 85-107, 177-185 | Format |
| R018 | Les nombres gardent l'échelle de leur colonne, sans arrondi : quatre décimales (montants, prix, quantités, totaux), deux (taux de TVA, frais de rappel, montants et soldes des relevés ; par la 80-1a : loyers), dix (cours de change) ; point décimal, sans séparateur des milliers | OE12 | `csv_tables.rs` l. 110-137 | Format |
| R019 | Une cellule de texte qui commence par `=`, `+`, `-` ou `@` sort précédée d'une apostrophe ; tabulation et retour à la ligne deviennent des espaces ; les nombres ne sont jamais touchés | **N** | `kesh-core/src/csv.rs` l. 36-55 ; `csv_tables.rs` l. 172-174 | Format |
| R020 | Le fichier s'appelle `kesh-export-<société>-AAAA-MM-JJ.zip` : le nom de la société en minuscules sans accents, coupé à 20 caractères, puis la date du jour à Zurich | OE27, **N** | `routes/exports.rs` l. 62-66, 125-132 ; `util.rs` l. 39-41 | Télécharger |
| R021 | Succès : « Export téléchargé. » ; échec : « Impossible de générer l'export global. Vérifiez votre connexion et réessayez. » ou « L'export global n'a pas pu être généré… » | **N** | `export/+page.svelte` l. 22-45 ; `messages.ftl` l. 2777-2778, 2783 | Télécharger |
| R022 | Kesh lit les tables l'une après l'autre : une saisie en cours peut y laisser une ligne sans sa pièce ; lancez l'export quand personne ne saisit. La sauvegarde complète est lue dans un seul instantané | OE23, OE24 | `global.rs` l. 22-27 ; #465 ouverte | Télécharger |
| R023 | Chaque export s'inscrit au journal (« Export global effectué ») ; deux exports de mêmes livres diffèrent donc par `audit_log.csv` | **N** | `routes/exports.rs` l. 88-110, 134-175 ; `messages.ftl` l. 4055 | Télécharger |
| R024 | (marqueur libre : réserve de numérotation, non écrit si inutile) | | | |
| R025 | `metadata.json` porte : la version de Kesh, la date de l'export (UTC), l'identifiant et le nom de la société, la langue, la portée (`all`) et, pour chaque CSV, son nombre de lignes et son SHA-256 | OE11, OE25 | `metadata.rs` l. 40-58, 66-82 | Intégrité |
| R026 | L'empreinte porte sur le fichier décompressé ; Kesh ne calcule aucune empreinte du ZIP, n'horodate rien et ne signe rien : la preuve de l'intégrité reste à vous | OE07 | `metadata.rs` l. 17-20, 66-82 | Intégrité |
| R027 | Vérification : décompresser, recalculer le SHA-256 de chaque CSV, le comparer à `tables.<fichier>.sha256` du manifeste | OE26 | `metadata.rs` l. 54-58 | Intégrité |
| R028 | Kesh ne garde aucune copie de l'export ; la conservation légale sur dix ans reste à vous (`\S\ref{sec:ce-que-fait-kesh}`) | OE06, **N** | `routes/exports.rs` l. 69-85 (en mémoire) ; `messages.ftl` l. 2782 | Conserver |
| R029 | Conseil : exporter à la clôture de chaque exercice ; garder le ZIP et son empreinte, calculée par vous, sur un support sûr ; la vérifier chaque année ; garder le manuel de la version de Kesh du manifeste | OE29 à OE33 | conseil | Conserver |
| R030 | Kesh ne remplace pas un archivage par un tiers si vos livres doivent résister à une contestation | OE08 | conseil | Conserver |

*(La ligne R024 de l'export n'est pas une règle : le développeur la supprime et renumérote R025 à R030 en R024 à R029, d'où **29**
marqueurs d'export, R001 à R029. Le décompte est celui du fichier à la sortie, recompté par `grep -o '% R0[0-9][0-9]' … | sort | uniq -c`.)*

## Plan de chaque chapitre (gabarit en trois parties, `\keshdebuttroisparties` … `\keshfintroisparties`)

**Comptabilité analytique** (`\section{Comptabilité analytique}\label{sec:comptabilite-analytique}`), huit sections, une étiquette chacune :
*Créer un compte analytique* (`sec:analytique-creer`, R001-R007) ; *Organiser en sous-comptes* (`sec:analytique-sous-comptes`,
R008-R010) ; *Archiver un compte analytique* (`sec:analytique-archiver`, R011-R017) ; *Imputer une opération* (`sec:analytique-imputer`,
R018-R024) ; *Changer le compte analytique d'une facture* (**`sec:reimputation-analytique`**, R025-R034) ; *Choisir le compte et la
période d'un rapport* (`sec:analytique-rapports`, R035-R040) ; *Dépenses par compte analytique* (`sec:analytique-depenses`, R041-R044) ;
*Rendement par compte analytique* (`sec:analytique-rendement`, R045-R048). Étapes (partie (b)) : *Administration* → *Comptes
analytiques* → *Nouveau compte analytique* ; *Archiver* ; le sélecteur de la ligne ; le bouton de la fiche de facture ; *Rapports*, l'onglet,
le compte, la période, *Générer*. La partie (b) d'*Imputer* tient en une phrase par flux, avec renvoi aux chapitres des flux. La partie (c)
des refus voisins se met en tableau à trois colonnes (`keshrefus`) : R004 à R006, R009, R010, R013, R014, R031, R032.

**Export de souveraineté** (`\section{Export de souveraineté}\label{sec:exports}`), six sections : *Ce que contient l'export*
(`sec:export-contenu`, R001-R007) ; *Ce que l'export ne contient pas* (`sec:export-exclusions`, R008-R015) ; *Lire les fichiers CSV*
(`sec:export-format`, R016-R019) ; *Télécharger l'export* (`sec:export-telecharger`, R020-R023) ; *Vérifier l'intégrité*
(`sec:export-integrite`, R025-R027, renumérotés) ; *Conserver l'export* (`sec:export-conserver`, R028-R030, renumérotés). Étapes :
*Administration* → *Export global* → *Lancer l'export* ; décompresser, comparer. Le listing de la vérification (`lstlisting`, hors
mesure) reste, réduit ; sa commande `sha256sum` et `jq` se contrôle contre les clés de `metadata.rs`. Le `keshwarning` actuel (ce que
l'export couvre) disparaît : sa substance est R002, R008, R009 et R028.

**Captures** (parcimonie, une par tâche, partielles, données de démonstration inventées, thème clair, dans la partie (b)) :
`comptes-analytiques.png` (liste et formulaire, *Créer*), `analytique-changer-compte.png` (le dialogue, *Changer*),
`analytique-depenses.png` (un compte déplié, *Dépenses*), `export-global.png` (l'écran, *Télécharger*). L'outil de la 77-1b n'existe pas
encore à cette tête : script Playwright **hors du dépôt** (`kesh-gate-logs/e77/77-13/`), base jetable `kesh_77_13`, comme à la 77-14.
`export-souverainete.png` (cadre d'attente, `% TODO capture`) disparaît du chapitre.

## Décisions de la fiche

- **D1 — Le titre devient « Export de souveraineté »** (singulier : il n'existe qu'un export) ; fichier, `sec:exports` et la ligne de
  `chapitres.txt` ne changent pas (le nom ne suit pas le titre). Aucune garde, aucun code ne lit le titre ; `faq-et-depannage-utilisateur.tex`
  l. 65 écrit déjà « Export ZIP de souveraineté » (77-15).
- **D2 — Glossaire** : *Sous-compte analytique* (« Compte analytique rattaché à un autre. Un compte en a au plus un niveau de
  sous-comptes. ») et *Export de souveraineté* (« Archive ZIP des données comptables de la société en CSV, avec un manifeste. Elle se
  télécharge dans *Administration* → *Export global*. »), colonne « à éviter » vide (l'écran dit « Export global », la garde G25 interdit
  « projet »). L'entrée *Compte analytique* gagne « Il s'archive ; il ne se supprime pas. » (R011).
- **D3 — Aucun nombre de tables n'est écrit au chapitre** : il se périme (31, puis 33 par la 80-1a) et l'écran le dit déjà
  (`export-global-content-includes`). La liste par groupe (R003) tient lieu de décompte.
- **D4 — Les trois citations de loi se retirent** (OE06, OE07, OE28, OE33, OE34), comme à la D6 de la 77-14 : le code ne relie pas
  l'export à l'OLICo, et la règle vraie est R001 de *Bienvenue* (la conformité relève de l'utilisateur ou de son comptable). **Reste** une
  phrase : « La loi suisse impose dix ans de conservation des livres » (R028), sans article, car la dernière puce de *Bienvenue* l'annonce
  déjà (`\S\ref{sec:exports}`). Le développeur vérifie que *Bienvenue* R006 ne cite ni article ni sigle. À confirmer en revue.
- **D5 — R045 s'écrit comme le code le fait** (tout actif hors comptes 10…) et ne promet pas « les actifs immobilisés » ; le doute sur
  l'intention de la décision DC8 est la **Q1**, tranchée par Guy, non par le développeur.
- **D6 — Versions à l'annexe** : « 0.23.0 : le titre du PDF d'un rapport analytique garde son libellé et son code entiers » (P3), à ajouter
  à `sec:evolutions-par-version` si la fenêtre des quinze dernières versions (`git tag --sort=-v:refname | head -15`) la contient et si
  l'annexe ne la porte pas déjà (E0 : `grep -n "0.23.0" annexes.tex`).
- **D7 — Renvois** : un chapitre se cite par `\ref`, *Rapports comptables* et le manuel d'administration par leur titre ; aucun nom de
  logiciel (« tableur », jamais un produit).
- **D8 — Cas rares écrits, non codés** : le changement d'heure et les exports simultanés ne sont pas traités ; l'écriture du journal
  d'un export qui échoue (« au mieux », `routes/exports.rs` l. 134-136) ne s'écrit pas (A2).

## Gardes de `crates/kesh-api/tests/textes_coherents.rs` (et autres lecteurs du manuel) qui lisent ces chapitres

- **G25** `le_vocabulaire_analytique_est_compte_analytique` (l. 3234) : « projet » interdit dans les manuels ; l'**écran** se nomme
  « Comptes analytiques » (preuve de lecture l. 3280 : le manuel assemblé doit contenir ce mot, en `\emph{Comptes analytiques}`). Aucune
  exception ne vise ces chapitres (`G25_EXCEPTIONS`, l. 2865 : *admin-manual* et *README*).
- **G2** `aucun_renvoi_au_menu_reglages` : « Réglages » interdit (écrire « Paramètres »).
- **G4-bis/ter** (`les_comptes_cites_en_exemple…`, `la_forme_libre_nnnn_nom_est_juste_partout`) : un nombre de quatre chiffres isolé
  se lit comme un compte du plan ; le chapitre ne cite aucun numéro de compte (R045 dit « dont le numéro commence par 10 », deux chiffres).
- **G26** (noms de tiers) : aucun nom de logiciel ; la norme se cite comme référence.
- **G29** `g29_les_manuels_coupes_sont_coherents` : la liste de `chapitres.txt` (l. 33-34) reste ; aucune ligne ne change.
- **G18** et **G18-ter** (motif « multi-société ») : aucun site dans ces chapitres.
- **Test G1 de `kesh-db/src/repositories/vat_rates.rs`** (l. 405-465) : aucun pourcentage périmé (« 7.7 % », « 2.5 % »…) dans aucun `.tex` ;
  le chapitre n'en écrit aucun.
- **`audit_route_registry.rs`, `configuration_transmise.rs`, `mcp_matrice_manuel.rs`** lisent le manuel assemblé par
  `common/manuel.rs` : relus par le gate (`textes_coherents` et ces trois binaires), aucun motif propre à ces chapitres relevé.

## Issues ouvertes que la réécriture couvre (`gh issue list --state all`, lecture, 2026-12-08)

- **#1920** (étiquettes de section manquantes ; « posée au plus tard par la story de réécriture de chacun ») : couverte pour *Comptabilité
  analytique* (`sec:comptabilite-analytique`, ajoutée par cette story) ; `sec:exports` existe. **À fermer par l'orchestrateur après
  fusion, si les autres chapitres de la liste sont posés**, sinon à laisser ouverte avec la liste réduite.
- **#1917** (« sélecteur multi-dossiers »), **#1921** (frais de rappel) : traitées par la 77-14 et la 77-25, hors de cette story.
- **Non couvertes, ouvertes, relevant du code** (le chapitre écrit la règle d'aujourd'hui, sans l'issue) : #1883 (*Consultation* et l'entrée
  *Comptes analytiques*, R001), #1977 (le formulaire ne nomme pas le champ refusé, R005), #1369 (409 : seconde tentative sur une version
  périmée), #1450 (une trace par écriture modifiée par le changement de compte, R034), #1442 (rendement arrondi au pair, R047), #1211 (le
  nom du fichier d'un rapport analytique diffère à l'écran et au serveur : R038 n'écrit aucun nom de fichier), #465 (lectures
  successives, R022), #1217 et #1449 (réimputation d'une écriture passée). Aucune n'est « déjà corrigée » : preuve par les lignes citées.
- Recherches sans résultat utile : « coût investi » (voir **Q1**), « rendement actif », « pièces justificatives export » (#235, non couvert).

## Acceptance Criteria

1. **Mesure** : les deux chapitres suivent le guide : `structure` rend 0 erreur (8 et 6 sous-sections), aucune phrase de plus de 25 mots,
   aucune étape de plus de 20, aucun paragraphe de plus de cinq phrases, `glossaire` sans écart. **Avant**, au journal de la story, pour
   chaque sous-commande : `python3 -I scripts/langage-clair.py <mesure|structure|glossaire>
   docs/manual/fr/chapitres/utilisateur/<fichier>.tex --lignes 1-104` (analytique) et `--lignes 1-125` (export) ; **après**, avec
   `--label sec:comptabilite-analytique` et `--label sec:exports`.
2. **Marqueurs** : analytique R001 à R048, **48** marqueurs distincts ; export R001 à R029, **29** (le fichier neuf ne porte pas la ligne
   libre R024 du tableau) ; chacun une fois (`cd docs/manual/fr/chapitres/utilisateur && grep -o '% R0[0-9][0-9]' <fichier> | sort | uniq
   -c`, sortie citée au Dev Agent Record).
3. **Promesses** : P1 à P7 : chaque motif du § précédent rend au moins une occurrence à `6ae7538cc` (l'avant est cité) et 0 après, sauf
   « 958f » (une occurrence au plus, D4).
4. **Preuves** : chaque règle R… et chaque ligne d'inventaire OA/OE a sa preuve (fichier, ligne) relue à la tête de branche, au Dev Agent
   Record ; les cinq lignes « fausse » et les onze « douteuse » sont écrites comme dites (corrigées ou retirées) ; **E0** : relire les
   sites 1478-1488 de `routes/invoices.rs` et 921-928 de `lib.rs` (clé d'API, R026), l'archivage sur une nouvelle opération (R016, message
   d'erreur général), et la présence dans `annexes.tex` de l'entrée 0.23.0 (D6).
5. **Écrans** : chaque nom d'écran, de bouton, de champ et de menu se lit au catalogue fr-CH, en italique, sous sa forme exacte ; « Réglages »
   et « projet » absents (`grep -ci "projet\|Réglages"` rend 0 aux deux chapitres) ; *Comptes analytiques* est écrit tel quel (G25).
6. **Renvois et recoupement** : `sec:exports` (cinq renvois) et `sec:reimputation-analytique` résolvent ; `sec:comptabilite-analytique` et
   les étiquettes neuves existent ; la note « chapitres réécrits » de *Bienvenue* gagne les deux `\item` ; `make user` ne signale aucune
   référence indéfinie ; le recoupement avec la 80-1a est relu contre le tableau du § *Recoupement*, `git diff` du fichier d'export après
   fusion en main.
7. **Tâche « manuel »** : chaque règle visible de ce fichier figure au manuel, PDF compris (`pdftotext docs/manual/fr/user-manual.pdf - | tr
   '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`, aplati avant le grep) ; la revue vérifie qu'elle y est, non seulement que rien ne la contredit. Le PDF
   du dépôt peut être plus ancien que les sources : l'écart est dit.
8. **Gate** : `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` vert (G25, G2, G4, G26, G29) ; `make user` et `make admin` sur une
   copie hors du dépôt, 0 référence indéfinie ; aucun PDF commité (`git status --porcelain`). Pas d'E2E. Le story file n'affirme que ce qui
   a tourné.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 1, 4) : mesurer les deux chapitres (avant), relire le tableau d'inventaire et les R… à la tête de branche,
      relire le diff de la 80-1a (E0), trancher chaque E0.
- [ ] **Tâche 1 — Comptabilité analytique** (AC 1, 2, 3, 5) : huit sections, R001-R048, étiquettes, tableau `keshrefus`, une capture par tâche.
- [ ] **Tâche 2 — Export de souveraineté** (AC 1, 2, 3, 5) : six sections, R001-R029, `sec:exports`, titre (D1), listing de vérification réduit.
- [ ] **Tâche 3 — Note, glossaire, annexe** (AC 6) : deux `\item` de la note ; entrées D2 ; entrée 0.23.0 si D6 la demande.
- [ ] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure`, `structure`, `glossaire` après ; `textes_coherents` ; `make user`, `make admin` hors dépôt.
- [ ] **Tâche « manuel »** (AC 7) : règles vérifiées au texte aplati du PDF.
- [ ] **Tâche 5 — Écarts** (AC 4) : consigner au Dev Agent Record ce qui sort du périmètre (§ *Défauts vus en chemin*).

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md`, `CLAUDE.md` (§ *Les cas rares s'écrivent*) et le manuel, PDF compris, aplati.
- **Fichiers** : les deux `.tex`, `bienvenue-dans-kesh.tex`, `annexes.tex`, captures hors dépôt. Rien dans `crates/`, `frontend/` ni `user-manual.tex`.
- **Références** : fiches 77-14 et 77-2 ; guide ; fiche 80-1a (`story/80-1a-fiche-de-bail`).
- **Le journal de la production** (livres réels de Guy) ne se lit pas : tout se prouve au code.

## Défauts de Kesh vus en chemin (à signaler, sans issue ouverte par le rédacteur)

- Le rendement compte les créances et la TVA récupérable dans le coût investi (**Q1**) : défaut de calcul s'il n'est pas voulu (P1 ou P2 selon
  la décision) ; aucune issue ouverte (recherches « coût investi », « rendement actif »).
- `export-global-content-excludes` (`messages.ftl` l. 2781, quatre locales) dit « ne sont pas encore incluses » : même promesse que P1, dans
  l'écran ; catalogue hors périmètre.
- `faq-et-depannage-utilisateur.tex` l. 65 (« ce qu'il ne contient pas encore ») : 77-15. `sauvegarde-et-restauration.tex` l. 777 (« ne bénéficie
  pas encore de cette garantie… issue #465 ») : 77-20. `annexes.tex` l. 35 (glossaire *Journal d'audit* « exigé par le CO Art. 957a ») : 77-25.
- `+page.svelte` des comptes analytiques : les deux boutons d'un compte et le titre « Comptes analytiques » ne portent pas le rôle
  *Consultation* (#1883, ouverte) ; `reports/+page.svelte` l. 163 : le commentaire « Export CSV réservé Comptable+ (D24) » ne vaut pas pour
  les rapports analytiques, que tous les rôles exportent (`lib.rs` l. 1602-1613) : à relire par la 77-12.

## Angles morts assumés

- **A1** : le texte d'erreur d'un compte archivé sur une nouvelle opération est « Transition d'état interdite » (message général) ; R016 le dit,
  sans règle de plus.
- **A2** : l'inscription au journal d'un export est « au mieux » : un échec d'écriture n'empêche pas le téléchargement ; cas rare, sans effet
  sur les comptes, aucun mot au manuel.
- **A3** : une société avec plusieurs milliers de comptes analytiques (liste non paginée) ; hors du public visé.

## Questions pour le Project Lead

- **Q1 — Le coût investi doit-il compter tous les actifs hors 10… ?** Le code (`project_report.rs` l. 457-461) compte toute ligne d'un compte
  d'actif dont le numéro ne commence pas par 10 : une facture client taguée non payée (compte des débiteurs) et la TVA récupérable d'un achat entrent
  dans le coût investi, puis en sortent au paiement. Le texte actuel promet « actifs immobilisés ». R045 écrit le comportement réel ; si
  l'intention était les seuls immobilisés, c'est un défaut de calcul à ouvrir et à corriger, et R045 se réécrit.
- **Q2 — *Consultation* doit-il pouvoir télécharger l'export, qui contient le journal d'audit ?** L'écran du journal le refuse à *Consultation*
  (R007 de *Traçabilité*) ; l'export (`lib.rs` l. 1615-1621, tous rôles) lui donne le même contenu. R001 écrit l'état réel ; à votre arbitrage
  si c'est voulu (le manuel le dit) ou un trou de droits (issue à ouvrir).

## Notes de version

Le manuel utilisateur : les chapitres « Comptabilité analytique » et « Export de souveraineté » sont réécrits en langage clair ; ils disent qui
ouvre l'écran des comptes analytiques, l'effet de l'archivage et la vue cumulée des rapports, le contenu exact du manifeste de l'export, son format et
son nom de fichier. Sont retirés : la promesse que les pièces justificatives seront incluses, « actifs immobilisés » et « décaissement réel »
(rapports analytiques), « sans rien oublier » (déclaration fiscale) et les citations de loi de l'export.

## Change Log

- 2026-12-08 : fiche rédigée (agent de la 77-13) sur `6ae7538cc` ; seul `langage-clair.py` en lecture a tourné. **Recompté depuis les tableaux** :
  inventaire 71 lignes (OA 37, OE 34) = 55 exactes, 5 fausses, 0 périmée, 11 douteuses ; R001-R048 (analytique), R001-R029 (export, 30 lignes de
  tableau dont une réserve non écrite) ; 21 + 13 règles omises par le texte actuel (colonne « Origine » N) ; deux questions. Validation P1 à lancer
  (Opus, `77-13-validate-prompt-p1.md`).
