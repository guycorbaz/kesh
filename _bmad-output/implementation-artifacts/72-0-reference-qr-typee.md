# Story 72-0-reference-qr-typee : le rapprochement reconnaît la référence QR des factures clients

Status: ready-for-dev

*Fiche rédigée le 2026-12-12 (Opus 5.5), workflow `bmad-create-story`, sur `epic/72-comptes-clients` après le kickoff de
l'Epic 72 (`d24414c0d`, `main` repris à `81a90d2a5`). Story zéro de l'epic : elle pose le motif de la **référence QR
typée** (décision de Guy du 2026-12-12, Q2) sur deux modules pilotes, `kesh-qrbill` et `kesh-reconciliation`, et corrige
**#2076** (P2), seule issue de la fiche. Aucune migration. Le développement partira d'une branche
`story/72-0-reference-qr-typee` issue de `epic/72-comptes-clients`.*

## Story

En tant que Project Lead dont les clients paient en scannant le bulletin QR de mes factures, je veux que **le
rapprochement reconnaisse la référence QR que Kesh a imprimée sur la facture**, pour que le paiement soit proposé sur
**la facture que le client a désignée**, et non sur une autre du même montant ou sur une facture dont le numéro se trouve
par hasard dans les chiffres de la référence.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code à `81a90d2a5` (`main`, repris dans `epic/72-comptes-clients`) le 2026-12-12. **Non, le défaut est présent.**

- `gh issue view 2076` : OPEN, `bug`, `triage`, `P2`, milestone « Plus tard ». Aucune autre issue ne le couvre (recherche
  du cadrage, `--state all`, 2026-12-12).
- Aucun commit depuis la v0.26.1 ne touche `crates/kesh-reconciliation/src/matching.rs` : la note de référence d'une
  facture client est celle décrite ci-dessous.

## Ce qui se lit au code

### Kesh émet une QRR qu'il ne relit pas

- **Émission.** `build_qrbill_inputs` (`crates/kesh-api/src/routes/invoice_pdf_service.rs:401`) choisit la référence aux
  lignes 437-461 : si le compte bancaire principal a un QR-IBAN, `build_qrr(company.id as u64, invoice.id as u64)`
  (ligne 443) et `Reference::Qrr(qrr)` ; sinon `Reference::None`. La même fonction sert la facture et le **rappel**
  (`PdfDocument::Reminder`, lignes 369 et 489) : le bulletin d'un rappel porte **la QRR de sa facture**.
- **Forme de la QRR.** `build_qrr` (`crates/kesh-qrbill/src/validation.rs:176-204`) : corps
  `format!("000000{:07}{:013}", company_id, invoice_id)` (ligne 199), puis chiffre de contrôle modulo 10 récursif
  (`compute_qrr_checksum`, ligne 125). Les **six premiers chiffres valent toujours `000000`**. Exemple ancré au code :
  `build_qrr(42, 100)` = `000000000004200000000001008` (charge utile de test, `crates/kesh-qrbill/src/pdf.rs:5605`).
  `validate_qrr` (ligne 153) contrôle longueur, chiffres et contrôle ; **aucune fonction ne relit** société et
  identifiant d'une QRR.
- **Import.** Le CAMT.053 range la référence structurée (`<CdtrRefInf><Ref>`) dans `reference`
  (`crates/kesh-import/src/types.rs:64-66` ; `crates/kesh-import/src/camt053/mod.rs:798`,
  `t.cdtr_ref.or_else(|| ntry_reference.clone())`).
- **Note de référence d'une facture client.** `impl MatchableDocument for Invoice`
  (`crates/kesh-reconciliation/src/matching.rs:76-85`) appelle `reference_score` (lignes 231-256) sur
  `coalesce(reference, end_to_end_id, transaction_id)` et le seul **`invoice_number`** : containment bidirectionnel
  après `trim().to_lowercase()` → 1.0 ; préfixe commun d'au moins quatre caractères → 0.5 ; sinon 0. La QRR n'y entre
  jamais. Les factures **fournisseur** (lignes 87-106) comparent, elles, leur `payment_reference` en égalité normalisée
  (`supplier_normalize`, lignes 115-120 ; `is_whole_designation`, lignes 124-126).
- **Crate.** `kesh-reconciliation` dépend de `kesh-core` et `kesh-db` seulement (`crates/kesh-reconciliation/Cargo.toml`) ;
  `kesh-qrbill` dépend de `kesh-core` seul (`crates/kesh-qrbill/Cargo.toml`). Pas de cycle possible entre les deux.

### Deux effets, dont un faux positif que l'issue ne nomme pas

1. **La désignation est perdue** (#2076) : la QRR de 27 chiffres ne contient pas le numéro de facture ; la note de
   référence tombe à 0 ; deux factures du même client et du même montant ne se départagent plus que par l'ordre
   d'imputation (`imputation_order`, `crates/kesh-db/src/repositories/reconciliation.rs:421-426`), alors que le payeur a
   désigné l'une d'elles (art. 86 al. 1 CO).
2. **Une QRR peut désigner la mauvaise facture.** Un format de numéro de facture sans préfixe est permis :
   `validate_template` (`crates/kesh-core/src/invoice_format.rs:190-196`) n'exige qu'un compteur, et `{SEQ:05}` rend
   `00031`. La QRR de la facture d'identifiant 314 de la société 1, `000000000000100000000003146`, **contient** `00031` :
   la facture numérotée `00031` reçoit aujourd'hui la note pleine (1.0), et toute facture dont le numéro commence par
   `0000` reçoit 0.5 (préfixe commun avec `000000…`). Le correctif doit donc **remplacer** la comparaison au numéro
   quand la référence est une QRR, et non s'y ajouter.

### Où la note de référence est lue

`propose_matches` (`matching.rs:166`) est appelée par :

- les propositions de `GET /api/v1/reconciliation/proposals` (`crates/kesh-api/src/routes/reconciliation.rs:1499`,
  candidates de `find_unpaid_invoices_for_window`, ligne 1289) et les factures légèrement trop payées (ligne 1512) ;
- le **masquage d'une règle d'affectation** : `bears_identity_hint` (ligne 306, `reference_score > 0.0 ||
  contact_score > 0.0`) et son rejeu à l'acceptation (`load_rule_mask`, ligne 567) ;
- l'**acceptation** d'une facture client (`accept_one_invoice`, ligne 2886) : refus `RECONCILIATION_SCORE_TOO_LOW` si
  `score.total <= 0.0` (lignes 2897-2913) ; et ligne 3844.

Toutes passent par `MatchableDocument::reference_score` : le correctif s'écrit **une fois**, dans `matching.rs`, et vaut
pour la proposition, le masquage et l'acceptation, qui restent d'accord.

**Ce que la note ne change pas** : les candidates sont choisies **avant** la note, par montant (reste dû, tolérance de
5 centimes, ou reste dû plus frais) et par fenêtre de dates (30 jours après l'ancre ;
`find_unpaid_invoices_for_window`, `reconciliation.rs:660-700`). Une facture désignée par sa QRR mais hors de ces
filtres n'est toujours **pas** proposée (angle mort assumé, § *Hors périmètre*).

## Décisions de la fiche

- **D1 — La QRR typée vit dans `kesh-qrbill`, et `kesh-reconciliation` en dépend.** `kesh-qrbill` possède déjà le
  contrôle modulo 10 et `build_qrr` ; une seconde implantation dans `kesh-reconciliation` dupliquerait l'algorithme
  (règle DRY). La dépendance `kesh-reconciliation → kesh-qrbill` n'ajoute aucun crate tiers au binaire (`kesh-api` compile
  déjà `kesh-qrbill`) et ne crée pas de cycle. Le paragraphe « Dépendances » de `_bmad-output/planning-artifacts/architecture.md:269-270`
  se met à jour.
- **D2 — Une QRR se juge par son identité, jamais par containment.** Si la valeur de la transaction, **blancs
  retirés**, est une QRR **valide** (27 chiffres, contrôle juste, `validate_qrr`), la note de référence d'une facture
  client vaut **1.0 si et seulement si** la QRR est une QRR Kesh de type **facture** (`000000`), de la **même société**
  (`invoice.company_id`) et du **même identifiant** (`invoice.id`) ; **0.0 dans tous les autres cas** (autre facture, autre
  société, type relevé `000001`, préfixe inconnu, QRR d'un autre créancier). La comparaison au numéro de facture ne
  s'applique pas à une QRR valide. Sinon (pas une QRR valide : texte libre, numéro de facture, SCOR, chaîne de 27
  chiffres au contrôle faux), la règle d'aujourd'hui s'applique **inchangée au bit près**. *Motif : art. 86 al. 1 CO,
  seule une désignation entière départage ; et faux positif de l'effet 2.*
- **D3 — Le type de pièce.** Les six premiers chiffres deviennent un **type de pièce** : `000000` facture (inchangé à
  l'octet : toutes les QRR déjà imprimées restent valables et reconnues), `000001` relevé de compte (réservé pour la
  105-4 ; aucune émission dans cette story). Un type inconnu ne se lit pas comme une QRR Kesh (D2 : note 0).
- **D4 — Indépendant du réglage actuel.** La reconnaissance ne dépend pas du QR-IBAN **actuel** de la société : une
  facture imprimée quand le compte principal avait un QR-IBAN reste reconnue après un changement de compte. La QRR ne
  dépend que de la société et de l'identifiant de la facture.
- **D5 — Propose, ne crée jamais.** La QRR ne fait que **monter la note** d'une candidate déjà choisie par montant et
  par dates ; elle n'ajoute aucune candidate, n'accepte rien d'office, ne crée ni règlement ni facture, et une QRR qui
  ne désigne aucune facture ne produit aucune proposition. L'utilisateur accepte comme aujourd'hui (règle
  « Un appariement automatique propose, il ne crée jamais »).
- **D6 — Le numéro du relevé et la QRR `000001`.** Cette story ne construit pas de QRR de relevé dans un document ;
  elle expose la construction et la lecture du type, testées, pour que la 105-2 et la 105-4 n'aient rien à reprendre
  dans `validation.rs` ni dans la note de référence des factures.

## Le contrat de code

Dans `crates/kesh-qrbill/src/validation.rs` (noms indicatifs, à garder si rien ne s'y oppose) :

```rust
/// Le type de pièce que portent les six premiers chiffres d'une QRR Kesh.
pub enum KeshQrrKind { Invoice /* 000000 */, Statement /* 000001 */ }

/// Une QRR Kesh relue : type, société, identifiant de la pièce.
pub struct KeshQrr { pub kind: KeshQrrKind, pub company_id: u64, pub document_id: u64 }

/// Construit une QRR typée (mêmes refus que `build_qrr` : identifiants nuls, débordements).
pub fn build_kesh_qrr(kind: KeshQrrKind, company_id: u64, document_id: u64) -> Result<String, QrBillError>;

/// `build_qrr(c, i)` == `build_kesh_qrr(KeshQrrKind::Invoice, c, i)`, signature inchangée.
pub fn build_qrr(company_id: u64, invoice_id: u64) -> Result<String, QrBillError>;

/// Relit une QRR : `None` si elle n'est pas valide (`validate_qrr`), si son type est inconnu,
/// ou si société ou identifiant valent zéro. Blancs retirés avant lecture.
pub fn parse_kesh_qrr(value: &str) -> Option<KeshQrr>;
```

`build_qrr` garde sa signature : ses sept appelants (`invoice_pdf_service.rs:443`, tests et exemples de `kesh-qrbill`,
`crates/kesh-api/tests/supplier_invoice_scan_qr_e2e.rs:140` et `:233`) ne changent pas.

Dans `crates/kesh-reconciliation/src/matching.rs`, `impl MatchableDocument for Invoice` applique D2 avant
`reference_score`, qui reste la règle de repli inchangée. Le doc-comment du module (lignes 13-16) et celui du trait
(lignes 55-59) disent la nouvelle règle.

## Critères d'acceptation

1. **Identité à l'octet.** `build_qrr(42, 100)` = `000000000004200000000001008` et `build_qrr(1, 42)` =
   `000000000000100000000000425` (littéraux figés dans le test, non recalculés par le même code) ;
   `build_qrr(c, i) == build_kesh_qrr(Invoice, c, i)` sur un échantillon (bornes `1` et `9_999_999` / `9_999_999_999_999`
   comprises). Les tests existants de `rendu_avant_apres.rs` et des PDF restent verts sans retouche de leurs empreintes.
2. **Type relevé.** `build_kesh_qrr(Statement, 1, 42)` = `000001000000100000000000429`, valide par `validate_qrr`.
3. **Lecture.** `parse_kesh_qrr` rend `(Invoice, 42, 100)` pour `000000000004200000000001008`, et la même chose avec des
   blancs (`00 00000 00000 42000 00000 01008`) ; `(Statement, 1, 42)` pour la QRR de l'AC 2 ; `None` pour : contrôle faux,
   26 ou 28 chiffres, un caractère non numérique, préfixe `000002` (contrôle juste), société ou identifiant nuls
   (contrôle juste), la QRR officielle SIX `210000000003139471430009017` (préfixe inconnu).
4. **Désignation par la QRR** (#2076). Deux factures validées du même client, même montant, même échéance (identifiants
   10 et 11, numéros `F-2026-010` et `F-2026-011`) ; transaction du montant exact, `reference` = QRR de la facture 11 :
   la facture 11 vient **en tête** avec `referenceScore = 1.0` ; la facture 10 a `referenceScore = 0.0`. Aujourd'hui, les
   deux ont 0.0 et la 10 passe en tête par l'ordre d'imputation (test rouge d'abord).
5. **Faux positif fermé.** Facture numérotée `00031` (identifiant 7) et facture d'identifiant 314 sans numéro qui la
   contienne, même société 1 ; transaction dont la référence est la QRR de la facture 314 : la facture `00031` a
   `referenceScore = 0.0` (aujourd'hui 1.0), la facture 314 a 1.0. Une facture numérotée `0000-1` n'a plus le
   demi-score (aujourd'hui 0.5 par préfixe commun).
6. **Pas une QRR Kesh de cette facture → 0.** QRR valide d'une **autre société** (même identifiant), QRR de type
   relevé `000001` (même société, même identifiant), QRR à préfixe inconnu : `referenceScore = 0.0` pour toute facture
   client.
7. **Repli inchangé.** Référence qui n'est pas une QRR valide (numéro de facture, texte libre, SCOR `RF18…`, 27 chiffres
   au contrôle faux) : la note est celle d'aujourd'hui ; **tous** les tests existants de `matching.rs` (lignes 403 à 1002)
   restent verts sans retouche, chemin fournisseur compris.
8. **Repli sur `end_to_end_id` et `transaction_id`.** La QRR placée dans `end_to_end_id` (référence vide) est reconnue,
   comme le numéro de facture l'est aujourd'hui (`score_reference_falls_back_to_end_to_end_id`, ligne 440).
9. **De bout en bout** (`crates/kesh-api/tests/reconciliation_e2e.rs`) : import d'un CAMT.053 dont la transaction porte
   la QRR de la seconde de deux factures de même montant et même client ; `GET /api/v1/reconciliation/proposals` →
   `candidates[0].invoiceId` = la seconde, `score.referenceScore = 1.0` ; `POST /api/v1/reconciliation/accept` de cette
   proposition → `200`, `accepted[0].score.referenceScore = 1.0`, la seconde facture réglée, la première intacte.
10. **Masquage d'une règle.** Une règle d'affectation qui correspondrait à la transaction n'est pas proposée quand une
    facture légèrement trop payée (1 à 5 centimes) est désignée par sa QRR (`bears_identity_hint`) — même chemin
    qu'avec un numéro de facture aujourd'hui.
11. **Rien n'est créé.** Une transaction portant une QRR de type relevé, ou la QRR d'une facture déjà payée, ne produit
    ni proposition nouvelle ni écriture ; aucune acceptation automatique.
12. **Manuel et contrat de l'API** (§ T5), et **notes de version** (§ ci-dessous).

## Tâches

- [ ] **T0 — Base.** Branche `story/72-0-reference-qr-typee` depuis `epic/72-comptes-clients` ; relire
  `gh issue view 2076` (lecture seule) ; relire les lignes citées ci-dessus et noter au Dev Agent Record tout écart.
- [ ] **T1 — Tests rouges d'abord** (commit à part, sortie rouge citée au Dev Agent Record) :
  - `crates/kesh-reconciliation/src/matching.rs`, module `tests` : AC 4, 5, 6, 8 (rouges aujourd'hui pour 4, 5, 8) ;
    une fabrique de QRR dans les tests passe par `kesh_qrbill::validation::build_qrr` **et** par un littéral au moins,
    pour qu'aucune assertion ne soit vraie par construction ;
  - `crates/kesh-qrbill/src/validation.rs`, module `tests` : AC 1 à 3 (ne compilent pas avant T2 : le rouge est
    l'échec de compilation, cité) ;
  - `crates/kesh-api/tests/reconciliation_e2e.rs` : AC 9 (rouge : la première facture en tête).
- [ ] **T2 — `kesh-qrbill`** : `KeshQrrKind`, `KeshQrr`, `build_kesh_qrr`, `parse_kesh_qrr` ; `build_qrr` délègue ;
  doc-comments (`///`) qui disent le type de pièce, D3 et l'identité à l'octet. Ré-export éventuel dans `lib.rs`.
- [ ] **T3 — `kesh-reconciliation`** : dépendance `kesh-qrbill = { path = "../kesh-qrbill" }` dans `Cargo.toml` (D1) ;
  D2 dans `impl MatchableDocument for Invoice` ; la normalisation des blancs réemploie `supplier_normalize` ou une
  fonction commune, sans seconde copie ; doc-comments du module et du trait.
- [ ] **T4 — Tests verts** : AC 1 à 11 ; tests existants de `matching.rs`, `validation.rs`, `reconciliation_e2e.rs`,
  `reconciliation_rules_e2e.rs`, `reconciliation_group_e2e.rs` verts sans retouche.
- [ ] **T5 — Manuel, API et architecture** (« Toute règle visible s'écrit au manuel »). Règles visibles à écrire :
  1. la référence QR d'une facture client désigne **cette** facture : un paiement qui la porte la note pleinement, et
     ne note aucune autre facture par la référence ;
  2. la comparaison au numéro de facture (contient, ou début commun de quatre caractères) ne vaut **que** pour une
     référence qui n'est pas une référence QR ;
  3. la référence QR est reconnue même si le compte principal n'a plus de QR-IBAN aujourd'hui (D4) ; un paiement du
     bulletin d'un **rappel** porte la référence de sa facture et la désigne de même ;
  4. la référence ne fait que **classer** les factures déjà candidates par montant et par dates : une facture désignée
     hors de la fenêtre de 30 jours, ou d'un autre montant, n'est toujours pas proposée (renvoi au règlement depuis la
     fiche, puis au rattachement, comme aujourd'hui) ;
  5. rien n'est rapproché sans acceptation.

  Sites à mettre à jour :
  - `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:24` (critère « Référence »), `:34` (« Un
    paiement qui porte le **numéro** d'une facture… » : ajouter la référence QR), `:36` et `:260` (masquage d'une règle
    par « la référence du paiement ») si la formulation change ;
  - `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex:91` ;
  - `docs/manual/fr/chapitres/utilisateur/facturation.tex:514` (« Un compte principal à QR-IBAN donne ce QR-IBAN et une
    référence QRR ») : une phrase de renvoi au rapprochement ;
  - `docs/api-external.md:904` (« référence liée au numéro (`referenceScore > 0`) ») ;
  - `_bmad-output/planning-artifacts/architecture.md:270` (D1).

  **Grep du symptôme**, après écriture, sur la valeur et non la formulation :
  `grep -rn -i "numéro de la facture, ou l'inverse\|contient le numéro de la facture\|référence liée au numéro\|liée au numéro" docs/ crates/ frontend/src`,
  puis `grep -rn -i "invoice_number" crates/kesh-reconciliation/src` (doc-comments). Les PDF des manuels ne se
  régénèrent pas dans la story (§ *Fusions et fichiers communs*) ; la passe de revue lit le `.tex` et le PDF aplati.
  Les manuels DE, IT et EN ne sont pas traduits (CLAUDE.md, 4-ter).
- [ ] **T6 — Mutations** (appliquée, rouge constaté, restaurée, **fichier touché** après restauration) :
  - M1 : `parse_kesh_qrr` n'appelle plus `validate_qrr` → AC 3 (contrôle faux) rouge ;
  - M2 : D2 ne compare plus `company_id` → AC 6 (autre société) rouge ;
  - M3 : D2 accepte tout type (ignore `kind`) → AC 6 (type relevé) rouge ;
  - M4 : après une QRR valide qui ne désigne pas la facture, repli sur `reference_score` au lieu de 0 → AC 5 rouge ;
  - M5 : `build_kesh_qrr(Invoice, …)` émet le préfixe `000001` → AC 1 rouge ;
  - M6 : blancs non retirés avant `parse_kesh_qrr` → AC 3 (forme à blancs) rouge ;
  - M7 : D2 compare à `invoice.contact_id` au lieu de `invoice.id` → AC 4 rouge ;
  - M8 : D2 lit seulement `tx.reference`, sans repli → AC 8 rouge.
  Une mutation qui reste verte se déclare au Dev Agent Record avec sa raison, et un test s'ajoute.
- [ ] **T7 — Gates** : gate ciblé entre deux passes (`cargo nextest run -E 'binary(kesh_reconciliation) | binary(kesh_qrbill) | binary(reconciliation_e2e)'` ou les noms réels des binaires) ; **gate complet** (base remise à zéro) au dernier commit de code et avant tout push ; frontend non touché (pas de contrôle visible changé : pas de recette visuelle) ; **E2E complet** au dernier commit de code. Le story file n'affirme que ce qui a tourné.

## Hors périmètre (angles morts assumés)

- **Une facture désignée par sa QRR hors de la fenêtre de 30 jours, ou d'un autre montant, reste non proposée** :
  élargir les candidates aux factures désignées changerait la règle de proposition et d'acceptation
  (`InvoiceDateWindow`, « une seule définition, deux lecteurs », `reconciliation.rs:428-446`). La 105-4 le traite pour
  le relevé ; pour une facture seule, issue à proposer au Project Lead si le cas gêne à l'usage.
- **Une chaîne de 27 chiffres au contrôle faux** se juge par la règle de repli : une banque refuse une QRR fausse, le
  cas ne vient que d'une saisie libre.
- **La recherche de la fenêtre « Rattacher » par la référence du paiement** (`reconciliation-bancaire.tex:191`) ne lit
  pas la QRR ; inchangée.
- **Référence RF (SCOR)** d'une facture client sans QR-IBAN : Epic 104 de Beat.

## Recoupements

- **Epic 104 de Beat** : il crée `kesh-qrbill/src/creditor_reference.rs` (ajouts seulement) et ne touche `matching.rs`
  que dans ses tests. Cette story ne touche pas `creditor_reference.rs`. Conflit de texte possible dans le module
  `tests` de `matching.rs` : le second arrivé garde les deux côtés.
- **Epic 77** (77-11, réconciliation et lettrage, backlog) : il réécrira `reconciliation-bancaire.tex` et reprendra les
  règles de T5.

## Notes de version (pour le CHANGELOG)

- **Corrigé** — Le rapprochement bancaire reconnaît la référence QR que Kesh imprime sur ses factures (et sur leurs
  rappels) quand le compte principal a un QR-IBAN : un paiement qui la porte est proposé sur la facture qu'il désigne,
  devant une autre facture du même montant. Une référence QR ne fait plus noter une facture dont le numéro figure
  par hasard dans ses chiffres. (#2076)

## Dev Notes

- **Ce qui doit rester** : la règle de repli (containment, demi-score) au bit près ; le chemin fournisseur ; l'ordre
  d'imputation à score égal ; le refus `RECONCILIATION_SCORE_TOO_LOW` (`score.total <= 0.0`) : une facture qu'un
  paiement à QRR ne désigne pas, dont le montant diffère et sans contrepartie liée, peut désormais tomber à 0 et être
  refusée à l'acceptation, alors qu'une coïncidence de chiffres la laissait passer ; c'est voulu (D2), et le manuel le
  dit implicitement par la règle 1 de T5.
- **Pureté** : `kesh-reconciliation::matching` reste pur (zéro I/O) ; `parse_kesh_qrr` aussi.
- **Normes** : SIX, *Implementation Guidelines QR-bill* v2.4 (`docs/six-references/ig-qr-bill-v2.4-en.pdf`), référence
  QR : 27 chiffres, structure libre au créancier, contrôle modulo 10 récursif (annexe B).
- **Recompter** : tout décompte écrit au Dev Agent Record (tests, mutations) se recompte depuis la source.

### Références

- `crates/kesh-reconciliation/src/matching.rs:1-45`, `:57-106`, `:166-215`, `:231-256`, tests `:289-1002`.
- `crates/kesh-qrbill/src/validation.rs:121-204` ; `crates/kesh-qrbill/src/pdf.rs:5605`.
- `crates/kesh-api/src/routes/invoice_pdf_service.rs:401-461` ; `crates/kesh-api/src/routes/reconciliation.rs:300-307`,
  `:567`, `:1289`, `:1499-1512`, `:2876-2913`.
- `crates/kesh-core/src/invoice_format.rs:1-22`, `:190-196`.
- `_bmad-output/planning-artifacts/epic-72-comptes-clients.md`, sections « Décisions de Guy du 2026-12-12 » et
  « Lancement de l'Epic 72 ».

## Change Log

- 2026-12-12 — Fiche créée (Opus 5.5), `ready-for-dev` ; validation à partir de la P1 (première passe complète, ni
  ciblée ni Haiku).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
