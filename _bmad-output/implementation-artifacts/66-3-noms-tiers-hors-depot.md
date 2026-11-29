# Story 66-3-noms-tiers-hors-depot : Aucun nom de logiciel ou d'entreprise tiers dans les fichiers publics, et une garde (#1802)

Status: ready-for-dev

<!-- Fiche écrite par bmad-create-story le 2026-11-29 (Sonnet 5.5). Validations : voir le Change Log. Cette fiche, archive de `_bmad-output/`, peut nommer les logiciels : c'est la liste de la garde. Les issues, les commits et la PR ne les nomment pas. -->

## Story

En tant que **Project Lead**,
je veux **qu'aucun fichier public du dépôt ne nomme un logiciel ou une entreprise tiers, ni ne les juge**,
afin d'**écarter un risque de conflit, voire de procédure** (décision du 2026-11-29).

- Issue : [#1802](https://github.com/guycorbaz/kesh/issues/1802) (P2). **Epic 66**, release du **mardi 2026-12-01**.
- **Texte, commentaires et une garde de test. Aucune migration, aucun changement d'API, aucune clé i18n nouvelle ni retirée** (seuls des commentaires de catalogue changent). Hors périmètre : la réécriture de l'historique Git (tags publiés).

## Relevé complet (`git grep -nIiw`, 2026-11-29, au commit `91e0bca94`)

Commande : `git grep -nIiwE "<liste de la garde>" -- . ':(exclude)_bmad-output' ':(exclude)_bmad/' ':(exclude).claude/'`. Noms trouvés : **les sept de la liste ci-dessous**, rien d'autre sur ~35 noms du marché cherchés. **40 lignes dans 12 fichiers.**

### A. `docs/kesh-specifications.txt` : 27 lignes (le plus risqué : comparaisons nommées et formules dépréciatives)

`1418` (vision : deux logiciels de bureau et un outil libre cités) ; `1690`, `1693` (section « Analyse des produits inspirants », bloc du logiciel cloud) ; `1700` (bloc de l'ERP) ; `1705`, `1790` (bloc de l'outil de tâches) ; `1731`, `1763`, `1768` (titres de patterns « inspiré / anti- ») ; `1778`, `1779`, `1780`, `1781` (tableau « anti-patterns » : colonne du produit) ; `1788`, `1794`, `1795`, `1799`, `1800`, `1801` (leçons) ; `1952`, `1953`, `1955`, `1958` (modèle mental, « d'où il vient ») ; `1983`, `1990` (flux repris) ; `2460`, `2836` (UX-DR30 et son critère « Given/Then »).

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

- `docs/kesh-specifications.pdf` (106 p., « LaTeX via pandoc » ; **son dernier commit date de la Story 2.1, alors que le `.txt` a été retouché jusqu'à la v0.17.4** : le PDF est déjà périmé par rapport à sa source) **porte les mêmes noms** (`pdftotext` aplati : Bexio ×18, Odoo ×4, Banana ×2, Crésus ×2, GnuCash ×2, Todoist ×2). La garde lit des octets : un PDF compressé lui est **invisible** (angle mort assumé, § *Garde*). Voir D4.
- **Hors liste, relevés pour mémoire** : `Sterchi` (`CHANGELOG.md:1066`, `:1718`, et la garde G4 de `textes_coherents.rs` qui l'interdit comme *plan comptable fictif*) ; `Excel` (format de fichier, 16 lignes de code, de commentaires et de spécification) ; `Paperless-ngx` et `Tesseract` (`docs/kesh-specifications.txt`, composants libres techniques). Décision par défaut : **non retenus** (D3), à trancher par Guy.
- **Exclus par construction** : `_bmad-output/` (archives, dont cette fiche), `_bmad/` et `.claude/` (cadre BMAD : 75 lignes, dont celles de `nano-banana`, outil de génération d'images du cadre WDS, étranger à la comptabilité).

## Décisions

- **D1 — Remplacement.** « un logiciel du marché », « l'usage courant », ou la description du comportement. **Aucun jugement ne survit** : les anti-patterns ne s'attribuent plus à un produit (« anti-pattern : configuration dispersée »), les comparaisons deviennent des principes (« configuration centralisée », « export global »). Le sens des exigences UX-DR30 et de ses critères ne change pas, seul l'attribut tombe.
- **D2 — CHANGELOG et README.** `CHANGELOG.md:1408` est une archive publiée : **on neutralise le nom seul** (« comme dans un logiciel comptable moderne (Odoo/Flectra) » devient « comme dans un logiciel comptable moderne »), phrase intacte pour le reste ; même geste pour `README.md:232` (« modèle virtuel Odoo/Flectra » devient « modèle virtuel »). Pas d'exemption du CHANGELOG : elle rendrait la garde trouée au seul endroit le plus lu.
- **D3 — La liste de la garde (sept noms présents, plus des noms du marché absents).** Présents aujourd'hui : `bexio`, `odoo`, `flectra`, `crésus` (avec sa variante sans accent `cresus`), `banana`, `gnucash`, `todoist`. Ajoutés par prévoyance (zéro occurrence aujourd'hui) : `abacus`, `winbiz`, `sage 50`, `sage50`, `quickbooks`, `xero`, `proffix`, `infoniqa`, `klara`, `datev`, `netsuite`, `sellsy`, `zoho`, `run my accounts`. **Entreprises qui ne sont pas des logiciels** (banques, SIX, TWINT, hébergeurs) : **hors liste et hors périmètre**, citées par nécessité fonctionnelle (formats, import, QR-facture) ; seul un nom de produit ou d'éditeur **comparé** ou **jugé** tombe sous #1802. **Écartés avec raison** : `sage` seul (adjectif français, faux positifs certains), `sap` (mot anglais), `wise` / `stripe` / `paypal` (**intégrations livrées de Kesh**, citées par nécessité fonctionnelle), `excel`, `paperless`, `tesseract`, `sterchi` (D3-bis). **D3-bis, à trancher par Guy** : `sterchi` entre dans la liste si Guy veut aussi retirer le nom de ce plan comptable (2 lignes de CHANGELOG à neutraliser ; la garde G4 le porte déjà comme interdit de plan) ; défaut : hors liste.
- **D4 — Le PDF des spécifications.** Le `.txt` est la source ; le PDF qui en est tiré porte les noms. **Défaut : régénérer le PDF depuis le `.txt` réécrit** (même chaîne pandoc que l'existant ; la commande ne figure pas au dépôt : elle se cherche dans l'historique du PDF, sinon elle se demande à Guy ; **autre voie à lui proposer : retirer le PDF du dépôt**, `git rm`, puisqu'il est déjà périmé et que le `.txt` est la source) et contrôler par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` qu'aucun des noms ne reste. **Si la chaîne n'est pas reconstituable, la story le dit et ne livre pas un PDF périmé en silence** : question à Guy, le travail restant (texte, code, garde) se poursuit sans l'attendre. Un PDF régénéré ne se commite pas dans une branche `story/…` (règle des PDF) : il se régénère **à la release**, la story n'écrit que le `.txt` et inscrit la régénération dans la liste de la release (AC8 la rend contrôlée, et non seulement notée).
- **D5 — Où va la liste.** Dans `textes_coherents.rs`, **constante `NOMS_DE_TIERS`**, à côté de la garde. Le fichier est **exclu du contrôle par son chemin** (il porte la liste) ; chaque exclusion est une constante nommée et commentée : `_bmad-output/`, `_bmad/`, `.claude/`, et le fichier de la garde.
- **D6 — Précédent : la garde des chemins** (`aucun_chemin_de_station_dans_les_fichiers_versionnes`, `fichiers_versionnes_portant`). Même parcours (`git ls-files -z`), même **sonde anti-vacuité** (`vus > 1000`).

## Critères d'acceptation

- **AC1 — Plus aucun nom.** `git grep -nIiwE "<liste>" -- . ':(exclude)_bmad-output' ':(exclude)_bmad/' ':(exclude).claude/'` rend **zéro ligne** (hors le fichier de la garde). Les 40 lignes de l'A et du B sont réécrites ; aucune exigence, titre de section ni critère de la spécification ne perd son sens (relecture des 27 sites).
- **AC2 — La garde.** Un test de `textes_coherents.rs` refuse tout nom de `NOMS_DE_TIERS` dans un fichier versionné, **sans tenir compte de la casse** (`to_lowercase`, accents compris : `Crésus` et `CRÉSUS`) **et sur des mots entiers** : le caractère avant et après le nom n'est ni une lettre ni un chiffre ni `_` (donc `Anti-Bexio` est vu, `bexiologie` ne l'est pas). Il lit les fichiers UTF-8 ; un fichier non UTF-8 est **compté et sauté** (angle mort assumé : PDF et images). Le message d'échec liste `fichier:ligne` et le nom, jamais la ligne entière.
- **AC3 — Sonde positive.** Un test unitaire de la fonction de détection, sur des **fichiers plantés en mémoire** (`(chemin, texte)`), prouve : un nom planté est vu (`Bexio`, `Anti-Bexio`, `CRÉSUS`, un nom en fin de ligne) ; un mot qui le contient ne l'est pas (`bexiologie`, `xbexio`) ; un chemin exclu (`_bmad-output/…`, `.claude/…`, `_bmad/…`) est ignoré ; **la liste n'est pas vide et chaque nom se détecte lui-même** (une boucle sur `NOMS_DE_TIERS`, qui rougit si un nom saisi avec une faute de frappe ou un accent décomposé ne se retrouve pas). Et la garde réelle assure que le parcours a lu le dépôt (`vus > 1000`, et au moins un fichier exclu a bien été vu puis sauté).
- **AC4 — Pas de faux positif connu.** Le dev lance la garde sur l'arbre entier et **lit au code chaque hit non prévu** avant de l'écarter ou de réécrire ; en particulier `banana` : il n'a **aucun** emploi hors de la spécification (lignes 1418 et 1953) ; `nano-banana` ne vit que sous `_bmad/` et `.claude/`, exclus par le chemin.
- **AC5 — Les catalogues.** Les quatre commentaires de catalogue (`fr-CH:1794`, `de-CH:3115`, `en-CH:3122`, `it-CH:3114`) sont réécrits **dans leur langue** ; aucune clé ni valeur ne change : `lint-i18n-ownership` et les gardes G9 / `i18n-keys` restent verts par construction (commentaires seuls) ; `sitesTotal` ne bouge pas (à vérifier par `npm run test:unit -- i18n-keys` au développement).
- **AC6 — Le manuel.** Aucun manuel (`docs/manual/`, PDF compris, aplati avant de greper) ne porte l'un des noms : relevé du 2026-11-29 = **zéro** (`git grep` sur les `.tex`). Le dev le recontrôle et le dit au Dev Agent Record.
- **AC8 — Le PDF avant le tag.** Avant le tag de la release, `docs/kesh-specifications.pdf` est **soit régénéré depuis le `.txt` réécrit, soit retiré** (D4), et `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` ne rend aucun des noms de la liste ; sinon la story ne passe pas `done`. Le résultat se consigne au Dev Agent Record.
- **AC7 — Notes de version.** Une phrase, **sans nom** : « Les textes publics de Kesh ne citent plus de logiciel ni d'entreprise tiers ; un contrôle automatique le garde. »

## Tâches

1. **Branche et relevé** : relancer la commande du relevé, comparer aux 40 lignes (un site nouveau s'ajoute à la fiche avant tout geste).
2. **Rédaction de la spécification** (27 sites, A) : la section « Analyse des produits inspirants » (l. 1688-1730) devient une analyse **de principes** (flux de paiement en deux temps, configuration centralisée, export global, onboarding guidé, simplicité qui dure), sans produit nommé ; le tableau des anti-patterns (l. 1776-1782) perd sa colonne « produit » ou la remplace par « marché » ; `Excel` est laissé (hors liste, D3).
3. **Code et catalogues** (B) : commentaires seulement ; `cargo fmt --check` ne bouge pas (aucun code exécutable ; **gate ciblé** : fmt, clippy, `binary(textes_coherents)`).
4. **README et CHANGELOG** : le nom seul (D2).
5. **La garde** (AC2, AC3) : `NOMS_DE_TIERS`, `fichiers_versionnes_lus`, fonction pure `noms_de_tiers_dans(chemin, texte) -> Vec<(ligne, nom)>`, test de sonde, test réel ; ligne **G26** au tableau de l'en-tête du fichier (« aucun nom de logiciel ou d'entreprise tiers dans un fichier public »).
6. **PDF** (D4) : régénérer si la chaîne se retrouve, sinon question à Guy ; contrôle `pdftotext`.
7. **Mutations** (à écrire au Dev Agent Record, chacune rouge puis restaurée, `touch` du fichier après restauration) : **M1** retirer `bexio` de la liste, la sonde rougit ; **M2** retirer `to_lowercase`, la sonde `CRÉSUS` rougit ; **M3** retirer le contrôle de mot entier, la sonde `bexiologie` rougit ; **M4** replanter un nom dans un commentaire de catalogue, la garde réelle rougit ; **M5** retirer l'exclusion de `.claude/`, la garde réelle rougit sur `nano-banana`.

## Recette visuelle

Aucun contrôle visible n'est touché : commentaires de catalogue et de code, documentation. Pas de captures.

## Notes de version (à assembler dans le CHANGELOG à l'intégration)

Voir AC7.

## Dev Notes

- Précédents à relire : la garde des chemins de la station et son motif assemblé à l'exécution (la nôtre exclut le fichier par chemin, la liste devant y être lisible) ; G4 (`Sterchi`, `KMU`) pour le style d'un interdit nommé.
- Ne pas répéter dans la PR, le commit ni l'issue les noms retirés : `refs #1802`, sans mot-clé de fermeture.
- Le fichier de la garde nomme les logiciels : c'est voulu, il est exclu par son chemin et reste public ; une liste de noms n'est pas un jugement.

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

## Change Log

- 2026-11-29 : fiche créée (bmad-create-story, Sonnet 5.5).
- 2026-11-29 : validation P1 (Sonnet 5.5) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW, tous remédiés dans la fiche (AC8 ajouté, D3 et D4 précisés, recomptes corrigés). Une P2 d'un autre modèle (Opus) reste à lancer : la règle du dépôt demande une passe sans finding au-dessus de LOW.

## Décisions du Project Lead (2026-11-29)

- **D-PL1 — PDF des spécifications** : `docs/kesh-specifications.pdf` est **retiré du dépôt** (`git rm`), périmé depuis la Story 2.1 et sans commande de régénération au dépôt ; le `.txt` réécrit reste la source. L'historique Git garde l'ancienne version (limite acceptée). AC8 se lit en conséquence : plus de PDF à contrôler.
- **D-PL2 — « Sterchi » est gardé** : c'est aussi le nom de l'économiste qui a défini ce plan comptable, cité de façon factuelle ; il reste hors de la liste de la garde (la garde G4 qui l'interdit comme plan fictif n'est pas touchée).
- **D-PL3 — CHANGELOG publié** : neutralisation du nom seul, sans exemption ni réécriture du reste de l'entrée.
