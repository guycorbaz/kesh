# Story 66-3-noms-tiers-hors-depot : Aucun nom de logiciel ou d'entreprise tiers dans les fichiers publics, et une garde (#1802)

Status: ready-for-dev

<!-- Fiche écrite par bmad-create-story le 2026-11-29 (Sonnet 5.5). Validations : voir le Change Log. Cette fiche, archive de `_bmad-output/`, peut nommer les logiciels : c'est la liste de la garde. Les issues, les commits et la PR ne les nomment pas. -->

## Story

En tant que **Project Lead**,
je veux **qu'aucun fichier public du dépôt ne nomme un logiciel ou une entreprise tiers, ni ne les juge**,
afin d'**écarter un risque de conflit, voire de procédure** (décision du 2026-11-29).

- Issue : [#1802](https://github.com/guycorbaz/kesh/issues/1802) (P2). **Epic 66**, release du **mardi 2026-12-01**.
- **Texte, commentaires et une garde de test. Aucune migration, aucun changement d'API, aucune clé i18n nouvelle ni retirée** (seuls des commentaires de catalogue changent). Hors périmètre : la réécriture de l'historique Git (tags publiés).

## Relevé complet (`git grep -nIiwE`, 2026-11-29, au commit `91e0bca94`, complété à la remédiation de la validation P2)

Commande : `git grep -nIiwE "<mots présents>" -- . ':(exclude)_bmad-output/implementation-artifacts' ':(exclude)_bmad/' ':(exclude).claude/'` (D-PL4 : `planning-artifacts/` entre dans le périmètre). Mots présents : `bexio`, `odoo`, `flectra`, `crésus`/`cresus`, `banana`, `gnucash`, `todoist`, `paperless` (D3). **84 lignes dans 18 fichiers** = A (32 lignes, 1 fichier) + B (13 lignes, 11 fichiers) + B-bis (39 lignes, 6 fichiers). Un site nouveau au développement s'ajoute à la fiche avant tout geste ; l'ensemble clos des noms cherchés s'écrit au Dev Agent Record (tâche 1).

### A. `docs/kesh-specifications.txt` : 32 lignes (le plus risqué : comparaisons nommées et formules dépréciatives)

`1418` (vision : deux logiciels de bureau et un outil libre cités) ; `1690`, `1693` (section « Analyse des produits inspirants », bloc du logiciel cloud) ; `1700` (bloc de l'ERP) ; `1705`, `1790` (bloc de l'outil de tâches) ; `1731`, `1763`, `1768` (titres de patterns « inspiré / anti- ») ; `1778`, `1779`, `1780`, `1781` (tableau « anti-patterns » : colonne du produit) ; `1788`, `1794`, `1795`, `1799`, `1800`, `1801` (leçons) ; `1952`, `1953`, `1955`, `1958` (modèle mental, « d'où il vient ») ; `1983`, `1990` (flux repris) ; `2460`, `2836` (UX-DR30 et son critère « Given/Then ») : **27 sites d'origine**. Plus **cinq sites de Paperless-ngx** (D3, P2-2) : `1711` (bloc de la gestion documentaire), `1749` (apprentissage local), `1791`, `1796` (leçons, inbox), `1991` (flux « inspiré »).

### B-bis. `_bmad-output/planning-artifacts/` : 39 lignes dans 6 fichiers (D-PL4), relevé par `git grep -niwE`

- `ux-design-specification.md` : 30 lignes, `32`, `304`, `307`, `314`, `319`, `325`, `345`, `363`, `377`, `382`, `392`, `393`, `394`, `395`, `402`, `404`, `405`, `408`, `409`, `410`, `413`, `414`, `415`, `566`, `567`, `569`, `572`, `597`, `604`, `605` (les formules de captivité des données et d'« anti- » de la validation P2 s'y trouvent, tableau des anti-patterns compris) ;
- `epic-43-transaction-plusieurs-factures.md` : 3 (`14`, `93`, `217`) ;
- `epics.md` : 2 (`379`, `761`) ;
- `epic-21-echeances-relances.md` : 2 (`62`, `119`) ;
- `epic-37-multi-devises.md` : 1 (`607`) ;
- `epic-15-lettrage-justificatifs.md` : 1 (`162`).

Même réécriture que la spécification (D1), sans nom ni jugement. Le décompte se refait au développement (les numéros glissent d'une réécriture à l'autre).

### B. Autres fichiers : 13 lignes

| Site | Nom | Nature |
|---|---|---|
| `README.md:232` | Odoo, Flectra | « modèle virtuel » du report à nouveau (feuille de route v0.8.0) |
| `CHANGELOG.md:1408` | Odoo, Flectra | « comme dans un logiciel comptable moderne (Odoo/Flectra) » (v0.8.0) |
| `crates/kesh-api/src/routes/invoices.rs:1028` | Bexio | doc-comment : « même approche que … », API publique citée |
| `crates/kesh-api/tests/invoice_unvalidate_e2e.rs:13`, `:531` | Bexio | idem, deux fois |
| `crates/kesh-db/src/repositories/fiscal_years.rs:6`, `:1599` | Odoo | « modèle … verrou réversible tracé » |
| `crates/kesh-report/src/balance_sheet.rs:3` | Odoo, Flectra | titre de section de doc-comment |
| `frontend/src/lib/features/reconciliation/GroupSettlementModal.svelte:3` | Bexio | « à la manière de … » |
| `crates/kesh-i18n/locales/fr-CH/messages.ftl:1794` | Bexio | « écran façon … » |
| `…/de-CH/messages.ftl:3115`, `…/en-CH/messages.ftl:3122`, `…/it-CH/messages.ftl:3114` | Bexio | « l'usage de … » (trois locales) |

### C. Artefacts liés

- `docs/kesh-specifications.pdf` (106 p. ; **son dernier commit date de la Story 2.1, alors que le `.txt` a été retouché jusqu'à la v0.17.4** : déjà périmé) **porte les mêmes noms** ; il est **retiré du dépôt** (D-PL1, D4). La garde lit des octets : un PDF compressé lui serait **invisible** (angle mort assumé, § *Garde*).
- **Hors liste, relevés pour mémoire** : `Sterchi` (D-PL2, gardé) ; `Excel` (format de fichier, 16 lignes) ; `Tesseract` (moteur OCR, composant technique de `docs/kesh-specifications.txt`, `:1713`). Mentions **fonctionnelles** relevées, hors critère D3 : ChatGPT et OpenAI (`docs/api-external.md:6`, `CHANGELOG.md:1555`, spécification `:230`), Gmail, Google, Apple, Synology, QNAP, Slack, Revolut, LibreOffice.
- **Exclus par construction** : `_bmad-output/implementation-artifacts/` (fiches et rétrospectives, archives de travail, dont cette fiche), `_bmad/` et `.claude/` (cadre BMAD : 75 lignes, dont celles de `nano-banana`, outil de génération d'images du cadre WDS, étranger à la comptabilité). **`_bmad-output/planning-artifacts/` n'est pas exclu** (D-PL4).

## Décisions

- **D1 — Remplacement.** « un logiciel du marché », « l'usage courant », ou la description du comportement. **Aucun jugement ne survit** : les anti-patterns ne s'attribuent plus à un produit (« anti-pattern : configuration dispersée »), les comparaisons deviennent des principes (« configuration centralisée », « export global »). Le sens des exigences UX-DR30 et de ses critères ne change pas, seul l'attribut tombe. **Portée (P2-8)** : un jugement sur une catégorie sans nom (« solutions cloud qui retiennent les données en otage », « logiciels desktop vieillissants », spécification `:1418`, `:44`, `:104`) **est reformulé en principe neutre** quand la phrase se tient sur un des sites réécrits ; hors de ces sites, il n'est pas visé par #1802 (qui ne parle que de noms) : le dev relit `:44` et `:104`, les neutralise s'ils sont dans la même section, sinon les signale au compte rendu.
- **D2 — CHANGELOG et README.** `CHANGELOG.md:1408` est une archive publiée : **on neutralise le nom seul** (« comme dans un logiciel comptable moderne (Odoo/Flectra) » devient « comme dans un logiciel comptable moderne »), phrase intacte pour le reste ; même geste pour `README.md:232` (« modèle virtuel Odoo/Flectra » devient « modèle virtuel »). Pas d'exemption du CHANGELOG : elle rendrait la garde trouée au seul endroit le plus lu.
- **D3 — La liste de la garde (huit noms présents, plus des noms du marché absents ; en empreintes, D5).** Présents aujourd'hui : `bexio`, `odoo`, `flectra`, `cresus` (la normalisation retire l'accent : `Crésus`, `CRÉSUS` et `cresus` partagent une seule empreinte), `banana`, `gnucash`, `todoist`, **`paperless`** (P2-2 : Paperless-ngx est un produit **comparé** dans la spécification, « inspiré », et se traite comme les autres ; la section devient un principe, « apprentissage local des classements »). Ajoutés par prévoyance (zéro occurrence aujourd'hui, **leurs noms ne figurent que dans cette fiche**) : `abacus`, `winbiz`, `sage50` (l'empreinte de « sage 50 » et de « sage50 » est la même, D5), `quickbooks`, `xero`, `proffix`, `infoniqa`, `netsuite`, `sellsy`, `zoho`, `runmyaccounts`. **Retirés par rapport à la première rédaction** : `klara` (prénom, donc faux positif sur des données de démonstration) et `datev` (les noms de champs de taux de TVA portent `dateV…`). **Total : 19 empreintes** ; le dev mesure la garde sur l'arbre et **retire** (jamais ne relâche la garde pour) un nom de prévoyance qui produit un faux positif, en le consignant. **Entreprises qui ne sont pas des logiciels** (banques, SIX, TWINT, hébergeurs) : **hors liste et hors périmètre**, citées par nécessité fonctionnelle (formats, import, QR-facture) ; seul un nom de produit ou d'éditeur **comparé** ou **jugé** tombe sous #1802. **Écartés avec raison** : `sage` seul (adjectif français, faux positifs certains), `sap` (mot anglais), `wise` / `stripe` / `paypal` (**intégrations livrées de Kesh**, citées par nécessité fonctionnelle), `excel`, `tesseract`, `sterchi` (D-PL2).
- **D4 — Le PDF des spécifications (D-PL1).** Le PDF est **retiré** (`git rm docs/kesh-specifications.pdf`) ; le `.txt` réécrit reste la source. Aucun site ne cite le PDF ni le `.txt` (contrôlé : `git grep -nI 'kesh-specifications'` hors `_bmad-output/` : zéro). Plus rien à régénérer ni à contrôler par `pdftotext` ; AC8 se lit « absent de `git ls-files` ».
- **D5 — La garde ne contient aucun nom en clair (D-PL5).** Elle porte `EMPREINTES_DE_TIERS: [&str; 19]`, des SHA-256 hexadécimaux (minuscules, 64 caractères) de mots **normalisés**, dans `textes_coherents.rs`. Les noms vivent dans cette fiche seule. **Normalisation d'un mot** : lecture du texte d'origine, découpe en mots aux caractères non alphanumériques (donc `_`, `-`, `/`, `.`) **et à la transition minuscule vers majuscule** (`BexioLike` donne `Bexio`, `Like` ; `GnuCash` donne `Gnu`, `Cash`) ; les marques combinantes U+0300 à U+036F restent dans le mot et **sont retirées** à la normalisation (un texte NFD est ainsi vu, P2-10) ; passage en minuscules ; **accents retirés** par une table des lettres latines accentuées (é, è, ê, ë, à, â, ä, ô, ö, û, ü, ù, î, ï, ç) : une seule empreinte par nom, qu'il s'écrive avec ou sans accent (le prix : un mot français homographe sans accent, qu'on mesure à l'arbre). Aucune dépendance neuve : `sha2 = "0.10"` est déjà une dépendance (non de dev) de `kesh-api` (`Cargo.toml:55`, déjà utilisée par `document_storage.rs`), la table d'accents est à la main, la sérialisation hexadécimale par `format!("{:02x}")`. **Empreintes d'une suite de mots** : pour chaque ligne, les mots consécutifs sont concaténés par deux et par trois, et chaque concaténation est hachée aussi : « Sage 50 » et « sage50 » partagent l'empreinte, `GnuCash` est vu par sa concaténation `gnucash`, « Run My Accounts » par `runmyaccounts`. La garde contrôle aussi les **chemins** versionnés, par la même fonction. Pas d'exclusion du fichier de la garde (P2-5) : il est lu comme les autres et ne porte aucun nom.
- **D6 — Précédent : la garde des chemins** (`aucun_chemin_de_station_dans_les_fichiers_versionnes`, `fichiers_versionnes_portant`, `motif_chemin_de_station` assemblé à l'exécution). Même parcours (`git ls-files -z`), même **sonde anti-vacuité** (`vus > 1000`). Les exclusions restent des constantes nommées et commentées : `_bmad-output/implementation-artifacts/`, `_bmad/`, `.claude/` (D-PL4).

## Critères d'acceptation

- **AC1 — Plus aucun nom.** `git grep -nIiwE "<mots présents>" -- . ':(exclude)_bmad-output/implementation-artifacts' ':(exclude)_bmad/' ':(exclude).claude/'` rend **zéro ligne**. Les 84 lignes de l'A, du B-bis et du B sont réécrites ; aucune exigence, titre de section ni critère de la spécification ou de la spécification UX ne perd son sens (relecture des sites). Le dev recompte l'inventaire et le consigne (lignes, fichiers).
- **AC2 — La garde, sans nom en clair (D5).** Un test de `textes_coherents.rs` calcule, pour chaque fichier versionné (contenu **et chemin**), l'empreinte SHA-256 de chaque mot normalisé et de chaque concaténation de deux ou trois mots consécutifs d'une ligne, et la compare à `EMPREINTES_DE_TIERS` ; il **refuse** tout hit. La casse, les accents, les formes collées (`bexio_api`, `BexioLike`) et le NFD sont couverts par la normalisation de D5 ; `Anti-Bexio` est vu, `bexiologie` ne l'est pas (mot entier). Il lit les fichiers UTF-8 ; un fichier non UTF-8 est **compté et sauté** (angle mort assumé : PDF et images). **Angles morts écrits** : un nom coupé par un saut de ligne ou séparé de plus de trois mots n'est pas vu ; une espace insécable sépare deux mots comme une espace (vu) ; une URL ou un identifiant où le nom est précédé d'une lettre sans transition (`xbexio`) n'est pas vu. Le message d'échec liste `fichier:ligne`, **jamais le mot ni la ligne** (la garde ne doit pas republier le nom). Le fichier de la garde est contrôlé comme les autres (aucune exclusion de fichier, P2-5).
- **AC3 — Sonde indépendante, sans nom réel (P2-4, D-PL5).** La fonction de détection prend la liste d'empreintes **en paramètre**, de sorte que la sonde plante un **mot neutre** dont l'empreinte est **calculée à la main et fixée en dur** (hors du code testé : `printf zorglub | sha256sum`) : `zorglub` = `12188d7bd910657c39d6afd91a200e83b0cc093285825d8000cb2586590ebbdc` ; `perou` = `087d07d92126baf820800b88d264343a0cc8f8e6889b4a57c5a4e32be53f80b1` ; `zorglubapi` = `d2778fc61a05b318744aa90387d87f6da2488c638758670e0aaaece02fe4e6d7`. Sur des **fichiers plantés en mémoire** (`(chemin, texte)`), la sonde prouve : sont vus `Zorglub`, `Anti-Zorglub`, `ZORGLUB`, `zorglub_api` (forme collée, empreinte `zorglub`), `ZorglubLike` (transition), `ZorgLub` et `Zorg Lub` (concaténation de deux mots), `Pérou`, `PÉROU`, `Pe`+U+0301+`rou` (NFD), un mot en fin de ligne, un mot dans un **chemin** ; ne sont pas vus `zorglubien`, `xzorglub` ; un chemin exclu (`_bmad-output/implementation-artifacts/…`, `.claude/…`, `_bmad/…`) est ignoré, alors que `_bmad-output/planning-artifacts/…` est **lu**. **Invariants de la vraie liste** (tests directs, non circulaires) : exactement 19 entrées, chacune de 64 caractères hexadécimaux en minuscules, sans doublon, triée. **Preuve de portée de la vraie liste** : le **rouge initial** (tâche 5, garde écrite avant les réécritures) rend, sur l'arbre d'origine, au moins un hit pour **chacun des huit noms présents** (consigné au Dev Agent Record, par nom, sans republier de ligne) ; sinon une empreinte est fausse. La garde réelle assure que le parcours a lu le dépôt (`vus > 1000`, et au moins un fichier exclu a bien été vu puis sauté).
- **AC4 — Pas de faux positif connu.** Le dev lance la garde sur l'arbre entier et **lit au code chaque hit non prévu** avant de l'écarter ou de réécrire ; en particulier `banana` : il n'a **aucun** emploi hors de la spécification (lignes 1418 et 1953) et des fichiers de `planning-artifacts/` relevés ; `nano-banana` ne vit que sous `_bmad/` et `.claude/`, exclus par le chemin. Les concaténations de mots (deux et trois) sont une source de faux positifs : chaque hit de ce genre se lit au code, et le nom de prévoyance en cause se retire de la liste (D3).
- **AC5 — Les catalogues.** Les quatre commentaires de catalogue (`fr-CH:1794`, `de-CH:3115`, `en-CH:3122`, `it-CH:3114`) sont réécrits **dans leur langue** ; aucune clé ni valeur ne change : `lint-i18n-ownership` et les gardes G9 / `i18n-keys` restent verts par construction (commentaires seuls) ; `sitesTotal` ne bouge pas (à vérifier par `npm run test:unit -- i18n-keys` au développement).
- **AC6 — Le manuel.** Aucun manuel (`docs/manual/`, PDF compris, aplati avant de greper) ne porte l'un des noms : relevé du 2026-11-29 = **zéro** (`git grep` sur les `.tex`). Le dev le recontrôle et le dit au Dev Agent Record.
- **AC7 — Notes de version.** Une phrase, **sans nom** : « Les textes publics de Kesh ne citent plus de logiciel ni d'entreprise tiers ; un contrôle automatique le garde. »
- **AC8 — Le PDF retiré (D-PL1).** `docs/kesh-specifications.pdf` est **absent de `git ls-files`** ; sinon la story ne passe pas `done`. Le résultat se consigne au Dev Agent Record.

## Tâches

1. **Branche et relevé** : relancer la commande du relevé, comparer aux 84 lignes (un site nouveau s'ajoute à la fiche avant tout geste) ; **écrire au Dev Agent Record l'ensemble clos des noms cherchés** (les huit présents, les onze de prévoyance, `sage`, `sap`, `wise`, `stripe`, `paypal`, `excel`, `tesseract`, `sterchi` et les autres), chacun avec son nombre d'occurrences (P2-11).
2. **Rédaction de la spécification** (32 sites, A) : la section « Analyse des produits inspirants » (l. 1688-1730) devient une analyse **de principes** (flux de paiement en deux temps, configuration centralisée, export global, onboarding guidé, apprentissage local des classements, simplicité qui dure), sans produit nommé ; le tableau des anti-patterns (l. 1776-1782) perd sa colonne « produit » ou la remplace par « marché » ; `Excel` et `Tesseract` sont laissés (hors liste, D3). **Les six fichiers de `planning-artifacts/` (B-bis) se réécrivent de même** (D-PL4), avec relecture de sens des 39 sites.
3. **Code et catalogues** (B) : commentaires seulement ; `cargo fmt --check` ne bouge pas (aucun code exécutable hors la garde ; **gate ciblé** : fmt, clippy, `binary(textes_coherents)`).
4. **README et CHANGELOG** : le nom seul (D2). **PDF** (D4, D-PL1) : `git rm docs/kesh-specifications.pdf`.
5. **La garde, écrite AVANT les réécritures** (AC2, AC3) : `EMPREINTES_DE_TIERS`, constante de chaque exclusion, fonction pure `noms_de_tiers_dans(chemin, texte, empreintes) -> Vec<usize>` (numéros de ligne ; `0` pour un hit de chemin), test de sonde, test réel ; ligne **G26** au tableau de l'en-tête du fichier (« aucun nom de logiciel ou d'entreprise tiers dans un fichier public »). Les empreintes se calculent par `printf <mot normalisé> | sha256sum` (ou `sha256sum` sur les mots de D3), **hors du code testé**. Le **rouge initial** sur l'arbre d'origine se consigne (AC3).
6. **Mutations** (à écrire au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration) : **M1** retirer la table d'accents (ou l'appel), la sonde `Pérou` rougit ; **M2** retirer le passage en minuscules, la sonde `ZORGLUB` rougit ; **M3** retirer le contrôle de mot entier ou la découpe aux `_` et aux transitions, les sondes `xzorglub` / `zorglub_api` / `ZorglubLike` rougissent ; **M3-bis** retirer les concaténations de mots, la sonde `Zorg Lub` rougit ; **M4** replanter un nom dans un commentaire de catalogue, la garde réelle rougit ; **M5** retirer l'exclusion de `.claude/`, la garde réelle rougit sur `nano-banana` ; **M5-bis** retirer l'exclusion de `_bmad-output/implementation-artifacts/`, la garde réelle rougit (28 fichiers de ce dossier nomment, relevé du 2026-11-29) ; **M6** planter un nom en clair dans `textes_coherents.rs` lui-même, la garde réelle rougit (le fichier de la garde est lu).

## Recette visuelle

Aucun contrôle visible n'est touché : commentaires de catalogue et de code, documentation. Pas de captures.

## Notes de version (à assembler dans le CHANGELOG à l'intégration)

Voir AC7.

## Dev Notes

- Précédents à relire : la garde des chemins de la station et son motif assemblé à l'exécution ; G4 (`Sterchi`, `KMU`) pour le style d'un interdit nommé (la nôtre ne nomme personne : empreintes, D5).
- Ne pas répéter dans la PR, le commit, l'issue ni la garde les noms retirés : `refs #1802`, sans mot-clé de fermeture.
- Le commit `c1d9e8c13` de la branche ne porte pas `refs #1802` (P2-12) : l'historique ne se réécrit pas ; chaque commit suivant la porte, et la PR la cite.
- Le fichier de la garde ne nomme aucun logiciel et se lit comme les autres. Seule cette fiche (archive, exclue avec le reste d'`implementation-artifacts/`) porte les noms et la liste de prévoyance.
- Ordre des tâches : la garde d'abord (rouge sur l'arbre d'origine, preuve que les empreintes sont justes), les réécritures ensuite (vert).

## Dev Agent Record

(à remplir au développement)

## Validation P1

Passe P1 (Sonnet 5.5, relecture en contexte frais, relevé et chiffres recontrôlés par `git grep` et `git log` sur le worktree).

**Findings : CRITICAL 0, HIGH 0, MEDIUM 3, LOW 5.**

- **MEDIUM P1-1** : la prémisse de D4 (« PDF régénéré à la v0.17.4 ») est fausse ; `git log -- docs/kesh-specifications.pdf` ne rend que la Story 2.1. Le PDF est déjà périmé, la voie « retirer » est à proposer. Remédié (§ C et D4).
- **MEDIUM P1-2** : rien n'**imposait** le contrôle du PDF avant le tag (le PDF reste invisible à la garde). Remédié : AC8.
- **MEDIUM P1-3** : les entreprises qui ne sont pas des logiciels (banques, SIX, TWINT) n'étaient pas tranchées alors que l'issue dit « entreprises ». Remédié : D3, hors liste, avec raison.
- **LOW P1-4** : « 69 lignes » du cadre BMAD, recompté **75**. Remédié.
- **LOW P1-5** : « Excel 15 lignes », recompté **16**. Remédié.
- **LOW P1-6** : AC4 sur `banana` mal formulé. Remédié (deux emplois, tous deux dans la spécification).
- **LOW P1-7** : « sept noms retenus » ambigu devant la liste de huit jetons. Remédié.
- **LOW P1-8** : la vérification de `sitesTotal` ne nommait pas de commande. Remédié.

**Axes exercés** : exactitude du relevé (40 lignes, 12 fichiers, 27 + 13 : recomptés) ; numéros de ligne des sections de la spécification (1688, 1730, 1776) ; prochain numéro de garde (G26 libre) ; faux positifs (`banana`, `sage`, `sap`, `wise`/`stripe`/`paypal`, `excel`) ; manuels `.tex` (zéro) et PDF des spécifications (`pdftotext` : noms présents) ; site `website/` (zéro, couvert par `git grep`) ; définition du mot entier avec tiret, point, accent et casse ; portée des exclusions ; règle des PDF et des commits (`refs`, aucun mot-clé de fermeture) ; cohérence de la liste avec G4 (`Sterchi`) ; absence de migration, d'API et de clé i18n.

**Axes non exercés** : exécution de la garde et des mutations (aucun build ni test, consigne de la story) ; relecture de sens des 27 phrases de la spécification (faite au développement, AC1) ; PDF des manuels compilés (le relevé des `.tex` est à zéro, les PDF des manuels ne sont pas aplatis ici) ; noms dans les images et fixtures binaires (angle mort assumé, AC2).

## Validation P2

Passe P2 (Opus 5.5, contexte frais, revue adversariale ; relevé refait par `git grep -nIiwE` sur ~150 noms de logiciels, d'ERP, d'éditeurs, de services et de banques, hors `_bmad-output/`, `_bmad/`, `.claude/` ; PDF versionnés aplatis par `pdftotext`). Aucun build ni test.

**Findings : CRITICAL 0, HIGH 1, MEDIUM 5, LOW 7.**

- **HIGH P2-1 — Le texte le plus risqué reste public sous `_bmad-output/planning-artifacts/`.** `ux-design-specification.md` porte 25 lignes nommées, dont les formules mêmes que la fiche juge « les plus risquées » (`:311` « Captivité délibérée des données », `:377` et `:382` « Anti-… », `:394` tableau des anti-patterns) ; `epics.md` (2), `epic-15`, `epic-21` (2), `epic-37`, `epic-43` (3) aussi. Ce ne sont pas des archives (le PRD et la spécification UX y vivent, CLAUDE.md § *Le projet*) : l'exclusion « `_bmad-output/` (archives) » repose sur une prémisse fausse pour ce dossier, et le dépôt est public. **Question à Guy** : réécrire aussi `planning-artifacts/` (et ne garder exclu que `implementation-artifacts/`), ou l'exclure en angle mort écrit. Ne pas trancher à sa place.
- **MEDIUM P2-2 — Paperless-ngx est comparé, non technique.** D3 l'écarte comme « composant libre technique » ; or `docs/kesh-specifications.txt:1710-1715` en fait un « produit inspirant » (« rétention par la valeur, pas la captivité », jugement implicite des autres) et `:1991` dit « inspiré Paperless-ngx » ; la Tâche 2 réécrit la section « sans produit nommé », ce qui contredit D3. À trancher : principe (« apprentissage local des classements ») sans nom, et liste ou non ; Tesseract (`:1713`, moteur OCR) reste technique.
- **MEDIUM P2-3 — Les formes collées échappent à la garde.** AC2 compte `_` comme caractère de mot et ignore la casse avant de borner : `bexio_import`, `odoo_like`, `BexioLike`, `GnuCashImporter` sont invisibles, sans être écrits en angle mort. Mesuré sur l'arbre : une borne qui tient aussi `_` et la transition minuscule → majuscule (bornes lues sur le texte d'origine) ne rend **aucun** hit de plus (les `dateV…` des taux de TVA restent hors, `datev` étant au milieu d'un mot). L'adopter, avec deux sondes (`BexioLike`, `bexio_api`), ou l'écrire comme angle mort assumé.
- **MEDIUM P2-4 — La sonde « chaque nom se détecte lui-même » est vraie par construction.** Planter une entrée de `NOMS_DE_TIERS` et la chercher avec la même entrée la trouve, faute de frappe ou accent décomposé compris : elle ne rougit que sur une entrée vide ou en majuscules. À remplacer par des invariants directs de la liste (entrée non vide, égale à son `to_lowercase`, sans caractère U+0300 à U+036F, sans espace en bord, sans doublon) et par une sonde indépendante : les sept noms présents écrits sous leur forme typographique réelle (`Crésus`, `GnuCash`, `Odoo/Flectra`, `Anti-Bexio`).
- **MEDIUM P2-5 — L'exclusion du fichier de la garde est trop large.** `textes_coherents.rs` fait 3289 lignes et porte une vingtaine de gardes (G2 à G25) : l'exclure entier rend aveugle un fichier public, alors que le modèle nommé par l'issue (`motif_chemin_de_station`, `:3243`) assemble son motif à l'exécution pour **ne pas** s'exclure. Voies : la liste dans un petit fichier dédié, seul exclu ; ou noms assemblés par fragments, sans exclusion. Dans les deux cas, une mutation **M6** (retirer l'exclusion de la liste : la garde réelle rougit) prouve qu'elle est la seule nécessaire.
- **MEDIUM P2-6 — La story publie des noms absents du dépôt.** Les quatorze noms « de prévoyance » (D3 : zéro occurrence aujourd'hui, hors cette fiche et `planning-artifacts/epic-21`) entreraient en clair dans un fichier public, contre l'objet même de la story ; ni l'issue (qui ne parle que de la liste des noms trouvés) ni D-PL1 à D-PL3 ne le décident. Ils ajoutent des faux positifs probables (`klara`, prénom allemand de données de démonstration ou de test ; `abacus` ; `banana`, mot anglais). **Question à Guy** : garder, réduire aux sept présents, ou une liste d'empreintes (SHA-256 des mots et bigrammes en minuscules), qui ne nomme personne.

**LOW** (à corriger dans la fiche au développement, ou par l'orchestrateur, sans passe de plus s'ils restent textuels) :

- **P2-7** : D4, AC8, Tâche 6 et § C décrivent encore la régénération du PDF ; après D-PL1, AC8 se réécrit « `docs/kesh-specifications.pdf` absent de `git ls-files` ». Contrôlé : aucun site ne cite ce PDF ni le `.txt` (`git grep -nI 'kesh-specifications'` hors `_bmad-output/` : zéro ; aucun script, lien, manuel ni README) ; D-PL1 ne casse rien.
- **P2-8** : D1 « aucun jugement ne survit » ne dit pas son sort au jugement de catégorie sans nom : `:1418` garderait « solutions cloud qui retiennent les données en otage » et « logiciels desktop vieillissants » ; `:44` et `:104` portent le même, hors relevé. Préciser la portée.
- **P2-9** : les noms de deux mots (`sage 50`, `run my accounts`) ne se voient pas sur un saut de ligne, une espace insécable ou une double espace : angle mort à écrire.
- **P2-10** : un texte en NFD (`Cre` + U+0301 + `sus`) échappe à `to_lowercase` ; angle mort à écrire (zéro occurrence aujourd'hui, `git grep -P` contrôlé).
- **P2-11** : les « ~35 noms » cherchés ne sont pas énumérés (l'ensemble clos n'est pas écrit). Ce relevé-ci n'a trouvé aucun autre nom comparé ou jugé ; les mentions fonctionnelles relevées (ChatGPT, OpenAI : `docs/api-external.md:6`, `CHANGELOG.md:1555`, spécification `:230` ; Gmail, Google, Apple, Synology, QNAP, Slack, Revolut ; Excel, LibreOffice) sont hors critère D3 et gagnent à figurer au § C.
- **P2-12** : le commit `c1d9e8c13` ne porte pas `refs #1802`.
- **P2-13** : M5 ne prouve que l'exclusion de `.claude/` ; une mutation sur `_bmad-output/` (26 fichiers nommants, donc rouge certain) coûte une ligne. AC8 précède AC7.

**Mutations M1 à M5** : M1 (via la sonde `Bexio` plantée), M2, M3, M4 et M5 prouvent chacune ce qu'elles disent ; il manque M6 (P2-5) et la mutation de `_bmad-output/` (P2-13), et la sonde de P2-4 n'est pas une mutation.

**Axes exercés** : 1, inventaire clos (relevé refait, 40 lignes et 12 fichiers recomptés ; sous-chaînes non bornées triées ; noms de fichiers ; 9 PDF versionnés aplatis, seul celui des spécifications nomme ; `website/`, `docs/manual/` `.tex` des quatre langues et PDF français : zéro ; commentaires et valeurs des quatre catalogues ; NFD ; `_bmad-output/planning-artifacts/`) ; 2, garde G26 (bornes, casse, accents, formes collées, auto-exclusion, faux positifs, sonde) ; 3, D-PL1 (sites qui citent le PDF) ; 4, réécritures (D1, D2, catalogues commentaires seuls, messages des commits de la branche, corps de #1802 sans nom) ; 5, mutations.

**Axes non exercés** : exécution de la garde et des mutations (interdit) ; relecture phrase à phrase des réécritures (elles n'existent pas encore) ; images et archives ZIP (`docs/six-references/`, documents de SIX, hors du sujet) ; historique Git (hors périmètre) ; PDF des manuels DE, IT et EN (non versionnés).

## Validation P3

Passe P3 (Sonnet 5.5, contexte frais, revue adversariale de la remédiation de la P2 ; relevé refait par `git grep -nIiwE`, garde simulée par un script de lecture seule sur l'arbre : normalisation NFD, découpe aux `_` et aux transitions, concaténations de un à trois mots, les 19 noms). Aucun build ni test.

**Findings : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 6.**

**Recomptes** : 84 lignes dans 18 fichiers (32 + 13 + 39 ; 30, 3, 2, 2, 1, 1 à `planning-artifacts/`) : exacts. Garde simulée sur tout l'arbre hors exclusions : aucun hit de plus que ces 84 lignes, aucun faux positif sur les concaténations de deux et trois mots ; `sage`, `sap`, `wise`, `stripe`, `paypal` : sans objet (hors liste). `klara` et `datev` : retraits justes (aucun hit gagné ni perdu sur l'arbre). Aucune garde, test ou script ne lit `planning-artifacts/` ou la spécification (`git grep`) : les réécritures ne cassent rien ; aucun lien vers ces fichiers hors `_bmad-output/`.

- **LOW P3-1** : D3 dit « zéro occurrence » pour les noms de prévoyance ; `epic-21-echeances-relances.md:62` porte `abacus` (même ligne que `bexio`, donc déjà inventoriée, la réécriture le retire). À corriger dans le texte de D3.
- **LOW P3-2** : la sonde ne plante aucune **suite de trois mots** (`Zorg Lub Api` ne donne que `zorglubapi`, l'empreinte fixée en AC3 existe mais aucune sonde ne la nomme) ; M3-bis ne prouve que les deux mots. Ajouter la sonde et lui rattacher M3-bis.
- **LOW P3-3** : coût de la garde non mesuré : environ 4,7 millions de mots hors exclusions, soit 14 millions d'empreintes (1 + 2 + 3 mots), dans un profil `dev` où `sha2` n'est pas optimisé. Le dev mesure le temps du test ; filtre possible (ne hacher que les mots d'au plus la longueur maximale des noms, constante), sans nommer personne.
- **LOW P3-4** : angle mort non écrit : une majuscule suivie de plusieurs majuscules puis d'une minuscule (`BEXIOLike`) ne se découpe pas (seule la transition minuscule vers majuscule coupe) ; les chiffres collés (`bexio2`) non plus. À ajouter aux angles morts d'AC2.
- **LOW P3-5** : table d'accents limitée aux quinze lettres de D5 (ni `á`, `ì`, `ñ`, `œ`) : sans effet sur les noms de la liste, à dire.
- **LOW P3-6** : `epic-37-multi-devises.md:607` est un fichier de Beat (dernier commit : lui) et `epic-43:14`, `:93`, `epic-15:162` citent la parole de Guy (« comme bexio ») : la réécriture neutre perd la provenance du besoin ; garder le sens (« un écran de lettrage à la manière d'un logiciel du marché ») et signaler la ligne d'epic 37 à Beat dans le compte rendu de la PR. Les empreintes de noms publics se retrouvent par dictionnaire : la garde « ne nomme personne » au sens de la lecture, non de la cryptographie (à ne pas promettre davantage).

**Mutations** : M5-bis (une fiche de ce dossier nomme, rouge certain) et M6 (le fichier de la garde est lu) prouvent ce qu'elles disent ; la sonde aux empreintes fixées en dur prouve la normalisation et la découpe indépendamment du code testé (les empreintes `zorglub`, `perou`, `zorglubapi` ne sortent pas de la fonction testée) ; la portée de la vraie liste ne repose que sur le rouge initial, consigné à la main (non rejouable).

**Faisabilité (mardi)** : une seule story de code (la garde) ; le reste est du texte. Modules à code de production touchés par des commentaires seuls : `kesh-api`, `kesh-db`, `kesh-report`, `kesh-i18n`, `frontend/reconciliation` : cinq, au seuil de la règle de splitting (pas au-dessus). Volume : 84 lignes à relire pour le sens, dont 62 sur deux fichiers (spécification, spécification UX). Tenable en une journée ; si la coupure du jeudi presse, sortir `planning-artifacts/` (39 lignes) en story suivante coûte une garde à exclure provisoirement, donc mieux vaut tenir la story entière.

**Axes exercés** : 1 (normalisation, découpe, concaténations, coût, noms de deux mots, sonde, M5-bis, M6), 2 (recompte), 3 (faux positifs, `klara`, `datev`), 4 (réécritures de `planning-artifacts/`), 5 (faisabilité). **Non exercés** : exécution réelle de la garde Rust et des mutations (interdit) ; temps réel du test (P3-3) ; relecture de sens phrase à phrase (au développement) ; PDF et images.

## Change Log

- 2026-11-29 : fiche créée (bmad-create-story, Sonnet 5.5).
- 2026-11-29 : validation P1 (Sonnet 5.5) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW, tous remédiés dans la fiche (AC8 ajouté, D3 et D4 précisés, recomptes corrigés). Une P2 d'un autre modèle (Opus) reste à lancer : la règle du dépôt demande une passe sans finding au-dessus de LOW.
- 2026-11-29 : validation P2 (Opus 5.5) : 0 CRITICAL, 1 HIGH, 5 MEDIUM, 7 LOW ; deux questions à Guy (P2-1, P2-6) ; non remédiés à ce commit, une P3 (Sonnet) suit la remédiation.
- 2026-11-29 : **Validation P2 (Opus) : 0/1/5/7, remédiée** (Sonnet 5.5, par l'outil Edit). P2-1 : `planning-artifacts/` entre dans le périmètre (D-PL4, 39 lignes dans 6 fichiers, B-bis), seul `implementation-artifacts/` reste exclu. P2-2 : Paperless-ngx retenu (D3, cinq sites). P2-3 : formes collées et transitions couvertes par la découpe (D5, AC2, sondes). P2-4 : sonde indépendante, mot neutre et empreintes calculées à la main (AC3), invariants directs de la liste. P2-5 : plus d'exclusion du fichier de la garde ; M6. P2-6 : liste d'empreintes (D-PL5, D5), noms de prévoyance dans la fiche seule, `klara` et `datev` retirés. P2-7 : AC8, D4, § C alignés sur D-PL1. P2-8 : portée du jugement de catégorie (D1). P2-9, P2-10 : angles morts écrits (AC2), NFD couvert. P2-11 : ensemble clos à écrire (tâche 1), mentions fonctionnelles au § C. P2-12 : note aux Dev Notes. P2-13 : M5-bis, AC8 après AC7. **Prémisses relues au code** : `sha2 = "0.10"` en `[dependencies]` de `kesh-api` (`Cargo.toml:55`), utilisée par `document_storage.rs:23` ; `git grep -niwE` recompté : 32 lignes à la spécification (27 + 5 Paperless), 39 à `planning-artifacts/`, 84 au total. Une P3 (Sonnet) reste à lancer.

- 2026-11-29 : validation P3 (Sonnet 5.5) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW (P3-1 à P3-6), à corriger dans la fiche ou au développement ; la boucle se clôt sur cette passe (aucune sévérité au-dessus de LOW).

## Décisions du Project Lead (2026-11-29)

- **D-PL1 — PDF des spécifications** : `docs/kesh-specifications.pdf` est **retiré du dépôt** (`git rm`), périmé depuis la Story 2.1 et sans commande de régénération au dépôt ; le `.txt` réécrit reste la source. L'historique Git garde l'ancienne version (limite acceptée). AC8 se lit en conséquence : plus de PDF à contrôler.
- **D-PL2 — « Sterchi » est gardé** : c'est aussi le nom de l'économiste qui a défini ce plan comptable, cité de façon factuelle ; il reste hors de la liste de la garde (la garde G4 qui l'interdit comme plan fictif n'est pas touchée).
- **D-PL4 — `planning-artifacts/` se réécrit aussi** (P2-1) : les documents de planification de `_bmad-output/planning-artifacts/` (PRD, spécification UX, `epics.md`, fichiers d'epic) ne nomment ni ne jugent ; seuls `_bmad-output/implementation-artifacts/` (fiches, rétrospectives : archives de travail), `_bmad/` et `.claude/` restent exclus de la garde. Sites à l'inventaire : B-bis.
- **D-PL5 — Aucun nom en clair dans la garde** (P2-6) : la garde porte une liste d'empreintes SHA-256 de mots normalisés, calcule celle de chaque mot des fichiers contrôlés et la compare ; les noms (présents et de prévoyance) ne figurent que dans cette fiche. Il s'ensuit que le fichier de la garde est contrôlé comme les autres (P2-5). Mise en œuvre : D5, AC2, AC3.
- **D-PL3 — CHANGELOG publié** : neutralisation du nom seul, sans exemption ni réécriture du reste de l'entrée.
