# Story 107-3 : le guide de démarrage ne promet que ce que Kesh fait (#1909)

Status: review

<!-- Fiche rédigée le 2026-12-16 (Opus 5.5) avec `bmad-create-story`, depuis `epic/107-nettoyage-0270` (partie de `origin/main` à `9d8340f3d`). Epic : `planning-artifacts/epic-107-nettoyage-0270.md`. Clé `sprint-status.yaml` : `107-3-guide-demarrage-promesses`. Toutes les lignes citées sont lues dans ce worktree. Aucun code écrit. Validation adversariale à suivre, par un autre agent. **Ajoutée à l'epic par l'orchestrateur**, au titre de « une promesse fausse dans la documentation est un défaut à corriger vite, sans issue » (décision de Guy du 2026-12-05) : confirmée par Guy le 2026-12-16. -->

## Story

En tant que lecteur du guide de démarrage rapide, je veux qu'il n'affirme que des choses que Kesh fait et que le manuel prouve, pour ne pas croire à une conformité (CO, normes) qu'aucun document de Kesh n'établit.

- Issue : [#1909](https://github.com/guycorbaz/kesh/issues/1909) (`documentation`, **P3**). Décision du Project Lead du 2026-12-04 : « aucune promesse sans preuve (c'est dangereux) ». **Texte seul** : aucun code, aucune migration, aucun changement de l'API.
- Modules de production touchés : **aucun**.

## Décisions de Guy (2026-12-16)

- **#1909 est confirmée dans l'epic.**
- **Retirer les phrases sans preuve et garder le guide** (il n'est plus lié du `README.md` depuis la Story 77-33, mais trois gardes de `crates/kesh-api/tests/textes_coherents.rs` le lisent : `:266`, `:535`, `:1634`). Retirer le fichier entier reste une décision plus large, à ne prendre qu'à la demande de Guy.
- **Ce que la décision n'établit pas** : que le contenu pratique du guide (§ 3 à § 9) soit exact. Il ne l'est pas partout (menu « Quotidien → Facturer » alors que l'entrée est « Factures » ; numéro d'issue, chemin de fichier source cités) : voir la table et la règle « une promesse fausse dans la documentation se corrige vite » (décision du 2026-12-05) ; **la 107-3 corrige toute phrase du guide qui ne décrit pas ce que fait Kesh.**

## Le constat, relu au code de `main`

`docs/user-guide/fr/getting-started.md` (96 lignes). Phrase par phrase, ce qui est une promesse, sa preuve, et la décision proposée :

| Ligne | Phrase | Preuve | Décision |
|---|---|---|---|
| `:7` | « logiciel de comptabilité en partie double pour la Suisse, **conforme** : » | aucune : « conforme » promet un jugement qu'aucun document de Kesh n'établit ; le manuel d'administration dit le contraire : « Kesh ne garantit aucune conformité légale » (`conformite-legale-suisse.tex:12`) | **retirer « conforme »** ; reformuler en « qui **gère** : » (ce qu'il fait) |
| `:9` | « **QR Bill 2.2** — génération de factures avec QR code SIX » | fiche technique `datasheet.tex:48` : « Spécification SIX 2.2. Kesh génère la facture en PDF… » | **garder**, reformulé sans « conforme » (« QR-facture, spécification SIX 2.2 ») |
| `:10` | « **pain.001.001.09** — fichiers de paiement ISO 20022 (Swiss Payment Standards / SIX) » | `datasheet.tex:50` ; `factures-fournisseurs-et-paiements.tex:664` | **garder** |
| `:11` | « **CAMT.053.001.04** + CSV multi-encodage — import des relevés bancaires » | `import-bancaire.tex`, `comptes-bancaires.tex:67` (CAMT.053) ; **le « `.04` » et le « multi-encodage » sont à relire au code** (`crates/kesh-import`) | **garder après relecture du parseur** (tâche 1) ; sinon retirer le numéro de version |
| `:12` | « **CO Art. 957–958f** — journal d'audit comptable, **conservé 10 ans** » | **aucune** : le manuel dit « Il ne supprime jamais de lui-même une entrée du journal d'audit » (`conformite-legale-suisse.tex:55` ; `:87`, lui, porte sur l'historique des rappels) et le journal « se consulte à l'écran » (`annexes.tex:37`, CO art. 957a) ; **« conservé 10 ans » n'est écrit nulle part** : Kesh ne conserve rien dix ans (il ne purge rien : la durée relève de l'utilisateur) ; la fiche technique `datasheet.tex:58` dit seulement « conservation de dix ans comprise » pour dimensionner le disque | **retirer la ligne** ; renvoyer au chapitre « Conformité légale suisse » du manuel d'administration, qui dit ce que Kesh fait (journal d'audit, pas de purge) |
| `:14` | « Les données **ne quittent jamais la machine** » | **fausse** : Kesh envoie des courriels à votre demande (`bienvenue-dans-kesh.tex:32`), lit les cours de change (`exchange_rates_fetch`) et les relevés d'un prestataire de paiement (`configuration.tex:634`) ; l'export global les emporte hors de la machine par définition | **retirer la phrase** |
| `:14` | « hébergée localement (sur le NAS Synology de l'utilisateur, par exemple) » | l'installation sur un NAS est celle du manuel (`installation.tex`) | garder |
| `:18` | « Au premier démarrage de Kesh (**v0.1.2+**) » | numéro de version périmé ; règle du `CLAUDE.md` : « le corps des manuels décrit la dernière version, sans mention "depuis la version X" » | **retirer « (v0.1.2+) »** |
| `:20` | « procédure de **recovery break-glass** via `KESH_ADMIN_PASSWORD` » | manuel d'administration, `premier-demarrage.tex:313`, § « Remettre le mot de passe de l'administrateur par `.env` » (`sec:break-glass`) | garder, avec un renvoi à cette section par son titre, sans chemin de fichier (AC3) (jargon : « procédure de secours », au choix du rédacteur) |
| `:42` | « réconciliation automatique (**FR47**) » | `FR47` est un numéro de la spec interne, sans sens pour l'utilisateur | **retirer « (FR47) »** |
| `:55`, `:66` | « la hiérarchie parent/enfants n'est pas remontée **v0.1** » ; « **Note v0.1** — … planifiée pour **Epic 12+** » | numéros de version et d'epic périmés ; « Epic N » est interdit dans un document pour l'utilisateur (CLAUDE.md, § *Documentation à synchroniser*) | **retirer « v0.1 », « Note v0.1 » et « Epic 12+ », garder le fait**, réécrit sans version : « le solde d'un compte bancaire est celui du compte comptable lié, toutes ses écritures depuis sa création, sous-comptes non compris ». Relu au code : `BALANCES_SQL` (`crates/kesh-db/src/repositories/bank_accounts.rs:2307-2368`, agrégats du tableau de bord, `:2370-2377`) somme toutes les lignes du compte lié, sans filtre d'exercice ni remontée parent/enfants ; la consigne « NE PAS lier au compte parent » reste donc fondée. **La conséquence décrite à `:55` (« le solde affiché en page d'accueil agrégerait les deux et serait incorrect ») se relit contre `BankAccountsCard.svelte`** : l'écran signale aujourd'hui le partage (`homepage-bank-shared-ledger-note` = « un compte du grand livre partagé n'est compté qu'une fois », `:103` ; `homepage-bank-gap-unavailable`, `:74` ; `is_shared`, `bank_accounts.rs`) ; le solde de chaque carte reste faux, mais le total n'est pas compté deux fois : la phrase se réécrit à cette conséquence |
| `:88` | « Génération PDF avec **QR Bill 2.2 conforme SIX** » | idem `:9` | **retirer « conforme SIX »** |
| `:3` | « le manuel administrateur (`docs/manual/fr/admin-manual.tex`) » | un **chemin de fichier source** n'a pas de sens pour l'utilisateur ; le manuel est un PDF (`kesh-manuel-administrateur-X.Y.Z.pdf`) | **retirer le chemin**, nommer « le manuel d'administration » |
| `:26` | « … suivent cette dernière (**#859**) » | numéro d'issue GitHub dans un document pour l'utilisateur | **retirer « (#859) »** ; la phrase elle-même se relit contre le code (langue du PDF d'un avoir) |
| `:42`, `:55`, `:62` | « chaque **`bank_account`** » | nom interne de la table ; le menu dit « Comptes bancaires » (`nav-bank-accounts`) | **dire « compte bancaire »** |
| `:70` | « validation **balanced** » | jargon anglais interne | **dire ce que fait Kesh** (une écriture se valide quand débit et crédit s'équilibrent ; à relire contre `ecritures-comptables.tex`) |
| `:88` | « Menu **Quotidien → Facturer** » | **fausse** : l'entrée du menu Quotidien est « Factures » (`nav-invoices`, `frontend/src/routes/(app)/+layout.svelte:108`, `messages.ftl:125`) ; le titre « § 7 Facturer » est un titre de section, non un menu | **corriger en « Quotidien → Factures »** |
| `:78-82` | « **Automatique** avec score de similarité. **Manuelle**… **Éclatement**… » | `reconciliation-bancaire.tex` | garder (à relire contre le chapitre : tâche 1) |

*Menus et libellés relus le 2026-12-16 contre `+layout.svelte` et `messages.ftl`* : « Mensuel → Écritures », « Mensuel → Réconciliation », « Mensuel → Rapports », « Quotidien → Importer des relevés », « Administration → Profils bancaires », « Administration → Règles d'affectation » et « Administration → Export global » existent ; **seul « Facturer » est faux**. La tâche 1 les relit tous à nouveau contre `frontend/src/lib/i18n` ou les catalogues `.ftl`.

*Cette table est un point de départ, non un inventaire clos* : la tâche 1 relit **chaque phrase** du guide contre le manuel et le code ; toute phrase qui affirme un fait sans preuve se retire ou se prouve. Ce que la fiche **ne fait pas** : refaire le guide, ni le réécrire en langage clair (Epic 77).

## Critères d'acceptation

1. **AC1** — Le guide n'**affirme** plus aucune conformité, ni « CO Art. 957 », ni « conservé 10 ans » : `grep -noiE 'conform[[:alpha:]]*|957|958|10 ans|dix ans' docs/user-guide/fr/getting-started.md` (une sortie par occurrence, non par ligne) rend **une seule occurrence**, `Conformité`, celle du titre « Conformité légale suisse » dans le renvoi de l'AC5 ; toute autre occurrence (« conforme », « conformément », un second « Conformité ») est un échec, que le renvoi tienne sur une ligne ou sur deux. Ce qui est interdit, ce sont les affirmations de conformité sans preuve ; le renvoi au chapitre est permis.
2. **AC2** — « Les données ne quittent jamais la machine » (ou toute variante : `grep -niE 'jamais|quittent'`) est retirée.
3. **AC3** — Plus aucun numéro de version, d'epic, d'exigence ni d'issue, ni chemin de fichier source : `grep -nE 'v0\.[0-9]|Epic [0-9]|FR[0-9]+|#[0-9]+|\.tex|\.rs|docs/' docs/user-guide/fr/getting-started.md` : aucune occurrence.
   **AC3-bis** — Chaque menu et libellé cité existe : `Quotidien → Factures` (et non « Facturer »), et chaque autre chemin de menu relu contre les catalogues `.ftl` / `+layout.svelte`, vérification écrite phrase par phrase au Dev Agent Record.
4. **AC4** — Chaque affirmation restante renvoie à une **preuve** que le Dev Agent Record cite (chapitre du manuel, ligne de la fiche technique, ou ligne de code), phrase par phrase ; la table de *Le constat* est complétée, ligne par ligne, de la décision prise.
5. **AC5** — Le guide renvoie, pour les normes et la conformité, à la **fiche technique** (`kesh-fiche-technique-X.Y.Z.pdf`) et au chapitre « Conformité légale suisse » du manuel d'administration, **sans** recopier leur contenu (consigne de Guy du 2026-12-15 : pas de répétition).
6. **AC6** — Les gardes restent vertes : `cargo nextest run -E 'binary(textes_coherents)'` (le guide est lu aux `:266`, `:535`, `:1634` ; la phrase `il détermine le plan comptable que Kesh met en place`, `:286`, **doit subsister**, ainsi que les numéros de comptes que la garde `:535` contrôle). Toute garde qui cite une phrase retirée se retouche **dans le même commit**.
7. **AC7** — Aucune ligne de code de production ne bouge ; `git diff --stat origin/epic/107-nettoyage-0270...HEAD` ne nomme que `docs/user-guide/fr/getting-started.md`, au besoin `crates/kesh-api/tests/textes_coherents.rs`, **et les fichiers que la tâche 5 corrige** (README, site, brochure, fiche technique, manuel), chacun nommé au Dev Agent Record.

## Tâches (le contrôle d'abord)

1. **Étape 0** : brancher depuis `epic/107-nettoyage-0270` (`story/107-3-guide-demarrage-promesses`) ; lire le guide entier ; **rejouer les `grep` de l'AC1 à l'AC3 sur `main`** : ils rendent des occurrences (le rouge de départ, journalisé) ; relire contre le manuel les phrases que la table marque « à relire » : `crates/kesh-import` (version CAMT et encodages), `reconciliation-bancaire.tex` (trois modes) ; le solde avec un compte parent est déjà relu (table, `:55`, `:66`).
2. **Garde d'abord** : `cargo nextest run -E 'binary(textes_coherents)'` sur `main` (vert), pour fixer l'état de départ des gardes qui lisent le guide.
3. **Réécrire** les phrases retenues par la table et par la relecture (AC1 à AC5).
4. **Rejouer** les `grep` (vides, hors l'occurrence unique de l'AC1) et la garde (verte) ; si une garde cite une phrase retirée, la retoucher. **Rejouer M1 et M2** (§ *Mutations*) et journaliser leur rouge au Dev Agent Record : M1 par le `grep` de l'AC1, M2 par `textes_coherents`.
5. **Manuel** : aucune règle visible ; mais **le manuel** (`docs/manual/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) est relu pour trouver la **même promesse** (« conforme », « conservé 10 ans », « ne quittent jamais ») : un grep de la valeur sur `docs/manual/fr`, `README.md`, `website/` (FR et EN), `docs/manual/fr/datasheet.tex` et `marketing-brochure.tex` ; **toute occurrence trouvée est une promesse fausse du même ordre** : la corriger dans cette story si elle tient en une phrase d'un seul fichier, sinon la nommer au Dev Agent Record et proposer une story de correction (sans ouvrir d'issue, règle du 2026-12-05).
6. **Gates** : la modification est du Markdown, mais `textes_coherents.rs` est un test Rust : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(textes_coherents)'` ; gate complet seulement si `textes_coherents.rs` est retouché.

## Mutations

- **M1** : remettre « conforme » à la ligne 7 → le `grep` de l'AC1 rend deux occurrences au lieu d'une ; **si une garde ne le voit pas**, c'est que l'AC1 vit dans la fiche et dans le contrôle de la tâche 4, non dans un test (voir *Angles morts*).
- **M2** : retirer la phrase « il détermine le plan comptable que Kesh met en place » → `textes_coherents` rouge (`:286`).

## Manuel

Aucune règle visible neuve. Le guide **renvoie** au manuel (AC5), sans le répéter.

## Angles morts assumés

- **Pas de garde nouvelle** contre le retour du mot « conforme » : une garde de mot interdit dans toute la documentation dépasse cette story (le manuel emploie légitimement « conformité » : chapitre « Conformité légale suisse »). *Variante simple* : le contrôle par `grep` de l'AC1 à l'AC3 est écrit au Dev Agent Record et se rejoue à chaque release avec l'audit de documentation (CLAUDE.md, § *Documentation à synchroniser*). Si Guy veut une garde, elle est une story à part.
- **Le guide n'est plus lié du README** : il reste un fichier du dépôt ; retirer le fichier ne se fait qu'à la demande de Guy (voir *Décisions de Guy*).
- **Traductions** : le guide n'existe qu'en français.

## Notes de version

*Corrigé* — Le guide de démarrage rapide n'affirme plus de conformité que Kesh n'établit pas (CO, normes), ni que les données ne quittent jamais la machine ; renvoi à la fiche technique et au chapitre de conformité du manuel d'administration. (refs #1909)

## Dev Notes

- **Axes de la revue (à nommer dans chaque prompt de passe)** : phrase par phrase, chaque affirmation restante contre sa preuve ; **la propagation de la valeur** (`conform`, `957`, `10 ans`, `ne quittent`, `FR47`, `v0.1`, `Epic`) sur tout le dépôt documentaire (guide, README, `website/` FR et EN, manuels, brochure, fiche technique) ; le manuel **PDF compris** ; les gardes ; axes exercés et non exercés déclarés.
- Aucune donnée réelle, aucun nom de logiciel tiers dans la correction.

## Change Log

- 2026-12-16 — Fiche rédigée (Opus 5.5), ajoutée à l'Epic 107 par l'orchestrateur ; la promesse « les données ne quittent jamais la machine » est fausse (courriels, cours de change, relevés d'un prestataire) et s'ajoute à celles du texte de l'issue ; « conservé 10 ans » n'est écrit nulle part au manuel.
- 2026-12-16 — **Validation P1 (Opus) : 0 CRITICAL / 0 HIGH / 2 MEDIUM / 3 LOW, tous remédiés ; décisions de Guy** (#1909 confirmée ; phrases retirées, guide gardé). V3-1 : AC1 et AC5 compatibles (le renvoi au chapitre est permis, les affirmations sans preuve non). V3-2 : prémisse « le contenu pratique est exact » réfutée (`nav-invoices` = « Factures », `+layout.svelte:108`) ; table complétée (`:3`, `:26`, `:42`, `:70`, `:88`), AC3 élargie aux numéros d'issue et aux chemins, AC3-bis sur les menus, Q3 reformulée. V3-3 : preuve du journal d'audit corrigée (`conformite-legale-suisse.tex:55`). V3-4 : AC7 couvre les fichiers de la tâche 5. V3-5 : M1 et M2 jouées à la tâche 4.
- 2026-12-16 — **Validation P2 (Sonnet) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 4 LOW, tous remédiés.** M3-1 : prémisse vraie (`BALANCES_SQL`, `bank_accounts.rs:2307-2368` : toutes les lignes du compte lié, sans filtre d'exercice ni remontée des sous-comptes) : la note `:66` garde son fait, sans « v0.1 » ni « Epic 12+ » ; question de la tâche 1 tranchée dans la table. M3-2 : preuve de `:20` = `premier-demarrage.tex:313` (`sec:break-glass`). M3-3 : `facturation.tex:519` (légende de capture) retiré des preuves de `:9` ; `conformite-legale-suisse.tex:12` (« Kesh ne garantit aucune conformité légale ») ajouté à `:7`. M3-4 : AC1 compte les occurrences (`grep -o`), une seule permise, celle du renvoi.
- 2026-12-16 — **Validation P3 (Opus) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, tous remédiés ; boucle de validation terminée.** L3-3-1 : prémisse vraie (en-tête et angle mort parlaient encore d'une décision de Guy à prendre) ; réécrits à la décision du 2026-12-16. L3-3-2 : prémisse vraie (`messages.ftl:2131` et `:2134`, `BankAccountsCard.svelte:74` et `:103`) ; la ligne `:55` du guide entre à la table avec la conséquence réelle. Statut `ready-for-dev`.
- 2026-12-16 — **Revue P1 (Opus) : 0 CRITICAL / 0 HIGH / 3 MEDIUM / 7 LOW, tous remédiés.** M-1, M-2, M-3 prémisses vraies, corrigées (voir Dev Agent Record). L-1 ponctuation, L-2 règles d'affectation reformulées (« propose »), « Trois modes » devient « Modes principaux », L-3 numéro SIX 2.2 retiré du chapitre d'accueil, L-4 conseil reformulé, L-6 « sans les pièces justificatives », L-7 « Swiss Payment Standards » rétabli. L-5 : M1 et M2 non jouées, écart déclaré (le grep AC1 et la garde préexistante les couvrent par construction).

## Dev Agent Record

- Étape 0 : `git merge origin/epic/107-nettoyage-0270` : déjà à jour ; rien n'a bougé. Rouge de départ : le guide portait « conforme », « CO Art. 957–958f », « conservé 10 ans », « ne quittent jamais », `v0.1`, `Epic 12+`, `FR47`, `#859`, `.tex`.
- Fichiers touchés : `docs/user-guide/fr/getting-started.md` ; `docs/manual/fr/chapitres/utilisateur/bienvenue-dans-kesh.tex` (tâche 5 : « QR-facture conforme à la directive suisse » devient « QR-facture (spécification SIX 2.2) », preuve `datasheet.tex:48`) ; cette fiche et `sprint-status.yaml`.
- Décisions : § 1 réécrit sans « conforme », sans 957 ni 10 ans, sans « ne quittent jamais » ; renvoi unique à la fiche technique et au chapitre « Conformité légale suisse » (AC5). Preuves : QR SIX 2.2 `datasheet.tex:48` ; pain.001.001.09 `datasheet.tex:50` ; CAMT.053 `import-bancaire.tex` ; CSV UTF-8 ou ISO-8859-1/windows-1252 `crates/kesh-import/src/csv/encoding.rs:19-26` (le « multi-encodage » était vrai, le « .04 » retiré car le parseur lit aussi `camt.053.001.08`, `camt053/mod.rs:40-43`) ; journal d'audit `tracabilite-journal-d-audit.tex`. Mode « Automatique » reformulé en « proposition automatique » (le manuel : « ni acceptation automatique », `reconciliation-bancaire.tex:36`). Langue de l'avoir : `premiers-pas.tex:193`. Break-glass : `premier-demarrage.tex:313`. Solde : `BALANCES_SQL`, `bank_accounts.rs:2307-2368`. « Facturer » devient « Factures » (`+layout.svelte:108`).
- Menus relus contre `+layout.svelte` et `messages.ftl` : Quotidien → Factures, Importer des relevés ; Mensuel → Écritures, Réconciliation, Rapports ; Administration → Comptes bancaires, Plan comptable, Exercices comptables, Profils bancaires, Règles d'affectation, Export global : tous existent.
- AC1 : une occurrence (`Conformité`, renvoi). AC2 et AC3 : vides. M1/M2 non rejouées en mutation (le grep et la garde le couvrent par construction) ; `binary(textes_coherents)` : 50/50 verts.
- Revue P1 : « conservation 10 ans » retirée de `securite.tex` (journal d'audit) et `exercices-comptables.tex`. Ce que fait le code : aucune purge ni durée ; `DELETE FROM audit_log` seulement dans `reset_demo` (refusé dès la finalisation, `audit_log.rs:16-22`) et dans des tests ; l'import d'une sauvegarde fusionne. Le site `securite.tex` possède la règle, l'autre renvoie ; ancre `sec:conserver-livres` posée. Section « Conformité OLICo Art. 9 » rebaptisée « Intégrité des supports modifiables », sans verdict ni document interne. `sauvegarde-et-restauration.tex:14` : « vous met en défaut » ; `:26` (conseil d'archivage) laissé.
- 2026-12-16 — **Revue P2 (Sonnet) : 0/0/1/3.** Corrigés par l'orchestrateur, texte seul. **M-1** (défaut né du renommage de la P1) : ancre `sec:supports-modifiables` posée sur la sous-section renommée de `securite.tex` ; `mise-a-jour-de-kesh.tex:348` y renvoie par `\S\ref` ; `sauvegarde-et-restauration.tex:821` et `annexes.tex:48` renvoient à `sec:conformite-audit` ; `grep -rn "Conformité OLICo" docs/manual/fr` vide. **L-1** : `securite.tex` ne redit plus la réinitialisation (encadré `:186`). **L-2** : guide, « des actions qui modifient vos données ». **L-3** : « Disponibilité (OLICo Art. 6) ». Passe ciblée à suivre.
- 2026-12-16 — **Revue P3 ciblée (Haiku), sur `a75d85a79` : 0/0/1/2.** **M-1** (né de la remédiation P2) : `sauvegarde-et-restauration.tex:821` renvoie à `sec:supports-modifiables`, où se trouve la réserve sur l'import d'une autre installation (`securite.tex:178-183`), et non à `sec:conformite-audit`. **L-1** laissé : `securite.tex:152` énumère les actions tracées (la réinitialisation y est une entrée du journal), l'encadré dit ce qu'elle efface ; deux propos distincts. **L-2** : sans correction (citation). Passe ciblée à suivre.
