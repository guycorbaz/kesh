# Story 101-1-pain001-schema-six : pain.001 — l'agent du débiteur s'écrit par l'identifiant de sa banque (IID) et le fichier valide contre le schéma SIX

Status: ready-for-dev

*Fiche rédigée le 2026-12-10 (Sonnet 5.5) par `bmad-create-story`, en autonomie. Branche `story/101-1-pain001-dbtragt` (partie de `origin/epic/101-corrections-0270`, `4c0c4ecb7`). Epic 101, release visée du 2026-12-18 (v0.27.0, numéro provisoire). Une issue : **#1843** (bug, P2). **Sans migration. Sans BIC** (le BIC et les paiements à l'étranger relèvent de #2039, hors périmètre ; #1830, virement de 0.00, hors périmètre).*

## Story

En tant que comptable qui dépose le fichier de paiement de ses fournisseurs dans l'e-banking,
je veux que le fichier `pain.001` identifie la banque du compte débité comme le schéma SIX l'exige,
afin que ma banque l'accepte sans dépendre d'une validation plus souple que le schéma.

## Décisions (déjà prises, à ne pas rouvrir)

- **D1 — Project Lead, 2026-12-10** : l'agent du débiteur s'écrit par l'**IID** (numéro de clearing) lu aux positions 5 à 9 de l'IBAN **suisse ou liechtensteinois** du compte débité : `DbtrAgt/FinInstnId/ClrSysMmbId`, `ClrSysId/Cd = CHBCC`, `MmbId` = IID. Sans migration, sans BIC, sans saisie.
- **D2 — Project Lead, 2026-12-10** : un compte débité **non suisse** (IBAN d'un autre pays que CH/LI) : le **lot est refusé**, avec un message clair ; le refus s'écrit au manuel.
- **D3 (cette fiche, conséquence de D2 et du pattern du dépôt)** : le refus est **global** et non un `FailedProposal` : il tient au compte débité, pas à une facture ; comme `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN` (même endroit, même statut). Code constant **`PAYMENT_BATCH_ACCOUNT_NOT_SWISS`**, **409**, `details.bankAccountId`. Il se rend à la **création du lot** (`POST /payment-batches`) et à la **génération du fichier** (premier `GET …/pain001` d'un lot déjà créé).

## Vérification préalable : l'issue est-elle déjà corrigée ?

Non. `crates/kesh-payment/src/pain001/mod.rs:219-228` écrit encore `DbtrAgt/FinInstnId/Othr/Id = NOTPROVIDED`. `xmllint --noout --schema docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/pain.001.001.09.ch.03.xsd` sur `crates/kesh-payment/tests/fixtures/pain001_sample.xml` **et** `pain001_special_chars.xml` : les deux **échouent** (`Element 'Othr': This element is not expected. Expected is one of ( BICFI, ClrSysMmbId, LEI )`), vérifié le 2026-12-10. Le même fichier avec `<ClrSysMmbId><ClrSysId><Cd>CHBCC</Cd></ClrSysId><MmbId>00762</MmbId></ClrSysMmbId>` à la place de `Othr` **valide** (essai fait pendant la rédaction). Recherche `--state all` sur « pain.001 », « DbtrAgt », « NOTPROVIDED » : aucune autre issue ne couvre ce point (#2039 = BIC et étranger, #1830 = virement nul : distinctes).

## La forme XML retenue et sa source

```xml
<DbtrAgt>
  <FinInstnId>
    <ClrSysMmbId>
      <ClrSysId><Cd>CHBCC</Cd></ClrSysId>
      <MmbId>00762</MmbId>
    </ClrSysMmbId>
  </FinInstnId>
</DbtrAgt>
```

- **Structure** : le XSD du dépôt, `docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/pain.001.001.09.ch.03.xsd`. `DbtrAgt` (ligne 1207, **obligatoire**) est du type `BranchAndFinancialInstitutionIdentification6_pain001_ch_2` (l. 123) → `FinancialInstitutionIdentification18_pain001_ch_2` (l. 717 : séquence `BICFI?`, `ClrSysMmbId?`, `LEI?`, **pas de `Othr`**) → `ClearingSystemMemberIdentification2_pain001_ch` (l. 316 : `ClrSysId?` restreint à `Cd` seul, `MmbId` obligatoire `Max35Text`) ; `Cd` : 1 à 5 caractères (`ExternalClearingSystemIdentification1Code`, l. 615). Validé avec `xmllint` (voir ci-dessus).
- **Valeur `CHBCC`** : code ISO 20022 du système de clearing suisse (« Swiss Bank Clearing Number »), repris des Swiss Payment Standards / implementation guideline *Credit Transfer* de SIX (SPS 2026, schéma `ch.03`). **Le guide PDF n'est pas dans le dépôt** (le dossier `docs/six-references/` ne porte que le XSD, qui admet toute valeur de 1 à 5 caractères) : la valeur ne se prouve donc pas par le XSD. Le développeur la **confirme à l'implementation guideline publiée sur iso-payments.ch** (section DbtrAgt) et cite la page au Dev Agent Record ; s'il trouve autre chose, il arrête et le déclare.
- **`MmbId`** : les cinq chiffres de l'IBAN tels quels (`bank_clearing_number`, `kesh-core/src/types/iban.rs:200` : positions 5 à 9, zéros de tête conservés). Même règle pour LI. Point à confirmer avec le guide (forme à 5 chiffres complétée de zéros).

## Ce qui se lit au code (`4c0c4ecb7`)

- `kesh-payment` n'a **aucune dépendance interne** : `crates/kesh-payment/Cargo.toml` (chrono, quick-xml, rust_decimal, thiserror). **Ne pas ajouter `kesh-core`** : la lecture de l'IID s'y réécrit (une fonction de quelques lignes) et un test de `kesh-db` en prouve la **parité** avec `Iban::bank_clearing_number`, comme `instructed_amount` / `round_for_display` (modèle : story 75-1).
- `Pain001Batch.debtor_iban: String` est « supposé déjà validé par l'appelant » (en-tête du module) : l'IBAN stocké est normalisé, sans espaces. `generate_pain001` rend `Result<String, PaymentError>` ; `PaymentError` : `EmptyBatch`, `TooLong`, `Xml`.
- Appelants : `kesh-db/src/repositories/payment_batches.rs` — `create_batch` (refus `iban.is_none()` à la l. 356, **avant** toute écriture) et `generate_pain001_xml_in` (l. 1533, appelée au premier téléchargement ; le fichier est ensuite **gardé**, `pain001_xml`). Aujourd'hui l'erreur de `generate_pain001` devient `DbError::Invariant` (500) : **un IBAN étranger donnerait un 500** si le refus n'était pas posé avant.
- Refus voisin à imiter : `DbError::PaymentBatchAccountHasNoIban { bank_account_id }` (`kesh-db/src/errors.rs:2822`, code `:3256`), rendu 409 par `kesh-api/src/errors.rs:5363` avec la clé i18n `payment-batches-errors-account-has-no-iban` (quatre locales, `messages.ftl` l. 1463 en fr-CH), testé à `payment_batches_repository.rs:2129` et `bank_accounts_e2e.rs:2807`.
- Frontend : `frontend/src/routes/(app)/payment-batches/+page.svelte:93` ne propose que les comptes dont `b.iban !== null` (et non fournisseur de paiement).
- **Fichiers déjà gardés** : un lot dont le fichier a été téléchargé garde ses octets (`pain001_xml`), donc l'**ancien** fichier à `NOTPROVIDED`. La story **ne les réécrit pas** (un fichier téléchargé a pu partir à la banque ; règle de la 89-1 : le fichier gardé est rendu tel quel). À dire au manuel et aux notes de version.
- `xmllint` est installé sur la station (`/usr/bin/xmllint`) ; **ni `ci.yml`, ni `docs/ci.md`, ni `scripts/` ne le mentionnent** : voir AC-6.

## Critères d'acceptation

1. **AC-1 — forme.** Pour un lot dont le compte débité est un IBAN CH ou LI, `generate_pain001` écrit, à la place de `Othr`, `DbtrAgt/FinInstnId/ClrSysMmbId/ClrSysId/Cd = CHBCC` et `ClrSysMmbId/MmbId` = les positions 5 à 9 de l'IBAN (`CH93 0076 …` → `00762`). Ordre des éléments conforme au XSD ; plus aucun `NOTPROVIDED` dans le fichier produit.
2. **AC-2 — validation contre le schéma SIX.** Un test de `kesh-payment` **valide le XML produit** (pas seulement les fixtures) contre `docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/pain.001.001.09.ch.03.xsd` : lot de référence (IBAN et QR-IBAN, référence QRR et libre), lot aux caractères spéciaux, **IBAN LI** débiteur, lot d'une seule ligne. Le test **échoue** (et ne saute pas) si `xmllint` est absent. Les deux fixtures (`pain001_sample.xml`, `pain001_special_chars.xml`) sont régénérées et **valident**.
3. **AC-3 — compte débité non suisse refusé.** Un IBAN débiteur dont le pays n'est ni `CH` ni `LI` : `generate_pain001` rend une erreur nommée (variante neuve de `PaymentError`, par ex. `DebtorIbanNotSwiss`), **sans rien écrire** ; jamais d'IID tiré d'un IBAN étranger, jamais de repli sur `Othr`.
4. **AC-4 — le refus au lot.** `POST /payment-batches` sur un compte dont l'IBAN n'est pas CH/LI : **409 `PAYMENT_BATCH_ACCOUNT_NOT_SWISS`**, `details.bankAccountId`, message traduit (fr, de, en, it), **rien d'écrit** (ni lot, ni ligne, ni audit), refus placé **juste après** `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN` et avant l'examen des factures. Un lot forgé (créé avant, ou en base) dont le compte est étranger : le premier `GET /payment-batches/{id}/pain001` rend le **même 409** (et non un 500), le lot n'est pas modifié, aucun téléchargement n'est tracé ni journalisé. Un compte CH/LI : comportement inchangé.
5. **AC-5 — l'écran.** Le formulaire de création d'un lot **ne propose plus** un compte dont l'IBAN n'est pas suisse ou liechtensteinois (filtre à côté de `b.iban !== null`) ; si une réponse 409 `PAYMENT_BATCH_ACCOUNT_NOT_SWISS` arrive quand même (liste périmée), le message du serveur s'affiche comme les autres refus du formulaire.
6. **AC-6 — la validation XSD tourne en CI.** `xmllint` est disponible là où le test tourne : job `Backend (Rust)` de `.github/workflows/ci.yml`, `scripts/gate-ci.sh` (environnement fermé, `docs/ci.md`), station. Si le paquet manque, il est installé par `ci.yml` / l'image du gate et la dépendance est écrite à `docs/ci.md` et `docs/testing.md`. Prouvé : le test est exécuté (non sauté) dans la CI de la PR.
7. **AC-7 — parité IID.** Un test de `kesh-db` (ou `kesh-api`) prouve que l'IID lu par `kesh-payment` égale `Iban::bank_clearing_number` sur un jeu d'IBAN CH et LI (dont un IID à zéro de tête, `CH93 0076 2011 …`, et un IID `30000…`/`31999…` d'un QR-IBAN, qui est un IBAN valide comme débiteur) ; un IBAN d'un autre pays est refusé des deux côtés.
8. **AC-8 — règles visibles au manuel** (tâche T6) : chaque règle de la section « Manuel » ci-dessous figure dans `factures-fournisseurs-et-paiements.tex` (et `docs/api-external.md`), **PDF inclus** après régénération à la release, non seulement le `.tex`.
9. **AC-9 — rien d'autre ne bouge.** `CtrlSum`, `NbOfTxs`, montants arrondis (75-1), `ChrgBr`, `PmtId`, `Dbtr`, `DbtrAcct` : octet pour octet identiques, sauf le bloc `DbtrAgt` ; les écritures comptables d'un lot et sa confirmation ne changent pas.

## Tests à écrire (rouge d'abord)

- `kesh-payment` (unitaires, `src/pain001/mod.rs`) : `dbtr_agt_porte_l_iid_de_l_iban` (AC-1, valeur `00762`) ; `iban_li_donne_son_iid` ; `un_iban_etranger_est_refuse` (AC-3, par ex. `DE89 3704 0044 0532 0130 00`) ; `un_iban_vide_ou_trop_court_est_refuse` (pas de panique sur `[4..9]` : refus, jamais de découpe hors bornes) ; `aucun_notprovided_dans_le_fichier`.
- `kesh-payment` (intégration, nouveau fichier `tests/pain001_xsd.rs`) : validation `xmllint --noout --schema` du XML produit pour les quatre cas de AC-2 ; **mutation à passer** : remettre `Othr/NOTPROVIDED` fait rougir ce test (le rouge se prouve avant le correctif sur le fichier actuel).
- Fixtures : `pain001_sample.xml`, `pain001_special_chars.xml` régénérées par `KESH_GOLDEN_REGEN` / `examples/gen_golden.rs` (mode verrouillé de `pain001_special_chars.rs`) ; `golden_file_matches` reste vert sur la nouvelle fixture.
- `kesh-db` (`tests/payment_batches_repository.rs`) : création de lot sur un compte à IBAN allemand (`PaymentBatchAccountNotSwiss`, rien d'écrit : comptes des lignes de `payment_batches`, `payment_batch_items`, `audit_log`) ; génération d'un lot **forgé** sur compte étranger (le premier téléchargement rend l'erreur nommée, pas `Invariant`) ; parité IID (AC-7). Un compte LI passe.
- `kesh-api` (`tests/bank_accounts_e2e.rs` ou voisin) : 409 `PAYMENT_BATCH_ACCOUNT_NOT_SWISS` + `details.bankAccountId` à la création, et au `GET …/pain001` d'un lot forgé ; garde `textes_coherents` / catalogues i18n verts (quatre locales, clé `payment-batches-errors-account-not-swiss`).
- Frontend : test unitaire du filtre des comptes proposés (compte à IBAN `DE…` absent, `CH…` et `LI…` présents) ; `npm run check`, `lint-i18n-ownership`, `test:unit`, `build`. **Recette visuelle** : capture du formulaire de lot avec un compte étranger absent de la liste, base de démonstration, thème clair, hors dépôt (`kesh-gate-logs/e101/`).

## Tâches

- [ ] **T0 — confirmer `CHBCC` et la forme de `MmbId`** à l'implementation guideline SIX (voir « La forme XML retenue ») ; citer la page. Écrire d'abord le test XSD de AC-2, le voir **rouge** sur l'état actuel.
- [ ] **T1 — générateur** (`kesh-payment`) : fonction privée de lecture de l'IID (CH/LI seulement, bornes vérifiées), variante `PaymentError::DebtorIbanNotSwiss`, bloc `DbtrAgt` de `generate_pain001` réécrit ; commentaire du module et l. 218 (« DC3 ») mis à jour (la décision DC3 de la 12-3 est remplacée : à dire dans le commentaire). `examples/gen_golden.rs` et les deux fixtures régénérés. (AC-1, 3, 9)
- [ ] **T2 — refus du lot** (`kesh-db`, `kesh-api`) : `DbError::PaymentBatchAccountNotSwiss { bank_account_id }` (+ `error_code`), contrôle dans `create_batch` après `iban.is_none()` (lecture du pays sur l'IBAN stocké, normalisé), conversion de l'erreur de `generate_pain001` dans `generate_pain001_xml_in` (la variante neuve → la même erreur nommée ; les autres restent `Invariant`), rendu 409 dans `errors.rs` avec `details.bankAccountId`. (AC-4)
- [ ] **T3 — i18n** : `payment-batches-errors-account-not-swiss` dans les quatre `messages.ftl`, fr : « Ce compte n'a pas d'IBAN suisse ou liechtensteinois : il ne peut pas servir de compte débité d'un lot de paiement. » ; repli (second argument de `t(…)`) identique ; compteurs de tests i18n recomptés depuis la source. (AC-4)
- [ ] **T4 — frontend** : filtre de `payment-batches/+page.svelte` (AC-5), commentaire de tête mis à jour ; test unitaire ; capture.
- [ ] **T5 — CI** : `xmllint` disponible et utilisé (AC-6) ; `docs/ci.md` et `docs/testing.md` dits. Parité IID (AC-7).
- [ ] **T6 — manuel et API** (AC-8) : voir ci-dessous.
- [ ] **T7 — propagation post-patch** : grep de `NOTPROVIDED`, `DbtrAgt`, `Othr` et `DC3` sur tout le dépôt hors `six-references` et `_bmad-output` (code, tests, `docs/`, manuels FR/DE/IT/EN, `docs/api-external.md`, CHANGELOG) ; les fiches historiques `12-3-…`, `75-1-…`, `96-2-…` ne se réécrivent pas (leur mention est datée). Greper aussi le jeton `PAYMENT_BATCH_ACCOUNT_HAS_NO_IBAN` : chaque site qui le traite se demande s'il doit traiter aussi le refus neuf.
- [ ] **T8 — gates** : gate ciblé entre les passes (`cargo fmt`, `clippy`, `nextest` binaires `kesh-payment`, `payment_batches_repository`, `bank_accounts_e2e`) ; gate complet et suite E2E complète au dernier commit de code ; base remise à zéro avant le gate (CLAUDE.md § *Base de gate*).

## Manuel (CLAUDE.md : toute règle visible s'écrit)

À écrire dans `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` (§ *Paiements par fichier pain.001*, l. 660) et, une phrase, dans `comptes-bancaires.tex` (l. 67, à côté de la carte de crédit) ; **sans « depuis la version X »** (le corps décrit la dernière version) ; l'annexe « Ce qui a changé » reçoit l'entrée à la release, pas dans la story. DE/IT/EN : hors périmètre (les traductions des manuels viendront plus tard).

1. **Compte débité suisse ou liechtensteinois seulement.** Un lot de paiement ne se crée que depuis un compte dont l'IBAN commence par `CH` ou `LI` ; sinon Kesh refuse le lot (« Ce compte n'a pas d'IBAN suisse ou liechtensteinois… »), sans rien écrire, et le compte n'est pas proposé dans la liste. Un compte sans IBAN reste refusé comme aujourd'hui.
2. **Ce que le fichier dit de votre banque.** Kesh identifie la banque du compte débité par son numéro de clearing (IID), lu dans l'IBAN du compte ; vous n'avez rien à saisir ; Kesh n'écrit **pas** de BIC (les paiements à l'étranger ne sont pas pris en charge).
3. **Les fichiers déjà téléchargés ne changent pas.** Le fichier d'un lot dont le téléchargement a déjà eu lieu est rendu tel quel, avec l'**ancienne** identification de banque (« NOTPROVIDED »), que le schéma SIX n'admet pas ; si votre banque le refuse, annulez le lot (si le fichier n'a pas été transmis) et créez-en un nouveau : le fichier neuf est conforme. Une banque qui acceptait l'ancien fichier accepte le nouveau.
4. **Phrase du manuel à contrôler** (§ IBAN du fournisseur, `factures-fournisseurs-et-paiements.tex` l. 142-146) : elle dit qu'un IBAN **étranger** de fournisseur « reste refusé à la création d'un lot de paiement pain.001, qui n'accepte que des IBAN suisses ou liechtensteinois ». Aucun `is_swiss` n'existe dans `kesh-db` ni `kesh-api` (grep du 2026-12-10, hors `kesh-core`) : **cette promesse paraît fausse pour le créancier**. Le développeur lit le code (ce que `create_batch` fait d'un `creditor_iban` étranger), puis **corrige la phrase pour qu'elle dise ce que Kesh fait** (promesse fausse : à retirer dans la story qui la trouve, sans issue, CLAUDE.md § *Qualité du code*) ; si le comportement réel est un défaut de comportement (un fichier que la banque refuse), il le **signale au Project Lead** — une issue par problème — sans le coder ici. Ne pas confondre avec la règle 1, qui porte sur le compte **débité**.

`docs/api-external.md` : l. 311 et le tableau d'erreurs (l. 1823) reçoivent `409 PAYMENT_BATCH_ACCOUNT_NOT_SWISS` (`POST /payment-batches` et premier `GET …/pain001`, `details.bankAccountId`, rien d'écrit) ; la description du fichier dit l'agent du débiteur (IID, `CHBCC`).

## Note de version

*(Pour le `CHANGELOG` et les notes de la release ; sans numéro d'epic, sans migration.)*

> **Fichier de paiement pain.001 : la banque du compte débité s'écrit comme le schéma SIX l'exige.**
> Le fichier désignait la banque du compte débité par la valeur `NOTPROVIDED`, que le schéma de SIX n'admet pas : une banque qui contrôle le fichier strictement pouvait le refuser. Kesh écrit désormais l'identifiant de la banque (numéro de clearing, lu dans l'IBAN du compte débité) ; il n'y a rien à saisir. **Un lot ne se crée plus depuis un compte dont l'IBAN n'est ni suisse ni liechtensteinois** : il est refusé (409 `PAYMENT_BATCH_ACCOUNT_NOT_SWISS`) et le compte n'est plus proposé. **Un fichier déjà téléchargé n'est pas modifié** : s'il n'a pas été transmis à votre banque et qu'elle le refuse, annulez le lot et créez-le de nouveau. Les paiements à l'étranger et le BIC ne sont pas pris en charge. Aucune migration. (#1843)

## Modules touchés (cinq au plus)

Quatre : `kesh-payment` (code, tests, fixtures), `kesh-db` (`payment_batches.rs`, `errors.rs`, tests), `kesh-api` (`errors.rs`, test), `kesh-i18n` (4 `messages.ftl`) ; plus le frontend (`payment-batches/+page.svelte`) et la documentation. Au sens de la Review Iteration Rule (crate ou domaine frontend dont le **code de production** change) : `kesh-payment`, `kesh-db`, `kesh-api`, `kesh-i18n`, frontend `payment-batches` : **cinq**, à la borne, pas au-dessus ; pas de splitting. `kesh-core` : lu seulement. **Rien d'autre** : pas de migration, pas de colonne, pas de saisie de BIC, pas de changement de `CtrlSum`.

## Dev Notes

- **Éviter les pièges** : ne pas lire `[4..9]` sans vérifier la longueur et le pays (un IBAN court ferait paniquer) ; ne pas ajouter `kesh-core` à `kesh-payment` ; ne pas régénérer le fichier d'un lot déjà gardé ; ne pas transformer le refus en `FailedProposal` (D3) ; ne pas écrire un BIC fictif pour contourner (la preuve de 75-1 le montrait seulement comme test) ; ne pas modifier une migration (aucune ici).
- **Pas de migration.** Le contrat de l'API ne rompt pas : un 409 neuf sur un cas qui n'a jamais produit de fichier valide ; contenu de fichier changé : à dire aux notes de version (déjà fait). Release `c`.
- **Données de test** : IBAN CH et QR-IBAN des fixtures existantes ; un IBAN LI valide (`LI21 0881 0000 2324 013A A`) et un IBAN allemand valide (`DE89 3704 0044 0532 0130 00`) pour les refus ; vérifier chacun avec `Iban::parse` avant de l'écrire dans un test.
- **Ressources de développement (worktree)** : `/home/gcorbaz/devel/kesh-101-1`, base `kesh_101_1` (docs/agents-orchestration.md ; le conteneur MariaDB ne se redémarre pas depuis un worktree). Lourd : `scripts/mem-guard.sh`, verrou `flock <kesh-gate-logs>/.gate.lock`.

## Points douteux (déclarés à l'orchestrateur)

1. `CHBCC` et la forme exacte de `MmbId` : la **structure** est prouvée par le XSD et par `xmllint`, la **valeur** vient du guide SIX, absent du dépôt (T0).
2. `xmllint` absent de la CI déclarée : AC-6 ; si l'image Docker du gate l'ignore, la dépendance s'installe.
3. Promesse du manuel sur l'IBAN étranger du **créancier** (Manuel, règle 4) : paraît fausse au code ; à corriger ici, le défaut éventuel en issue par le Project Lead.
4. Un compte dont l'IBAN est étranger **existe déjà** (le manuel dit qu'un IBAN étranger est accepté à la saisie) : il perd la fonction de compte débité d'un lot ; c'est la décision D2, à dire dans les notes de version (fait).
5. Q1 du kickoff (colonne éventuelle) : sans objet, aucune colonne.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 : fiche créée (Sonnet 5.5, `bmad-create-story`), décisions D1 et D2 du Project Lead du 2026-12-10 ; validation (`bmad-create-story validate`) à lancer.
