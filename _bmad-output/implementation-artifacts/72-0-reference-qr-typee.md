# Story 72-0-reference-qr-typee : le rapprochement reconnaît la référence QR des factures clients

Status: done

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
   `0000` reçoit 0.5 (préfixe commun avec `000000…`). Le cas est plus large que `{SEQ:05}` : `{SEQ}` seul (admis)
   donne des numéros `1`, `2`…, que `contains` trouve dans toute QRR de la société 1 (`0000001`). Le correctif doit donc **remplacer** la comparaison au numéro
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
  déjà `kesh-qrbill`) et ne crée pas de cycle. Cette décision **renverse** celle de `rules.rs:166-168` (« réimplémenté
  inline plutôt que de dépendre de `kesh-qrbill` pour éviter le coupling transverse », pour la seule normalisation
  d'IBAN) : elle reste défendable ici, car l'arête existe déjà au graphe (`kesh-db` dépend de `kesh-qrbill`,
  `crates/kesh-db/Cargo.toml:14`) et que le lien sémantique est réel (l'algorithme de la QRR n'est pas une
  normalisation de chaîne). Précédent exact : `kesh-report` dépend de `kesh-qrbill` (`architecture.md:272`, « l'arête
  était déjà au graphe par `kesh-db` »). Le schéma d'`architecture.md` (lignes 90-100) ne trace aucune arête par crate
  et n'a pas à changer ; seule la ligne 270 (« `kesh-reconciliation` dépend de `kesh-core`, `kesh-db` ») se met à jour ;
  la ligne 274 (« `kesh-qrbill` : zéro dépendance interne »), déjà inexacte, est hors périmètre et n'est pas aggravée.
  **Corollaire (DRY)** : le doublon `normalize_iban` de `rules.rs:173-178`, identique à l'octet à
  `kesh_qrbill::validation::normalize_iban` (`validation.rs:33-38`), n'a plus de raison d'être (T3).
- **D2 — Une QRR se juge par son identité, jamais par containment.** Si la valeur de la transaction, **blancs
  retirés**, est une QRR **valide** (27 chiffres, contrôle juste, `validate_qrr`; états `ValidOther` et `Kesh` de
  `read_qrr`, D7), la note de référence d'une facture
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

- **D7 — `kesh-qrbill` rend un état à trois valeurs, et possède la normalisation des blancs** (remédiation de la
  validation P1, M-1). D2 distingue trois cas : (a) pas une QRR valide, repli inchangé ; (b) QRR valide mais qui n'est
  pas une QRR Kesh lisible (préfixe inconnu, société ou identifiant nuls), note 0.0 ; (c) QRR Kesh, comparée à la
  facture. Un `Option<KeshQrr>` confond (a) et (b). `kesh-qrbill` expose donc `read_qrr(&str) -> QrrReading`, qui
  retire les blancs **une seule fois, en interne** (au sens de `char::is_whitespace`, comme `supplier_normalize`,
  `matching.rs:115-120` : espace, U+00A0, tabulation, saut de ligne ; tout autre caractère reste et fait un `NotAQrr`) :
  `matching.rs` n'appelle ni `validate_qrr` ni sa propre
  normalisation (`supplier_normalize` reste réservé au chemin fournisseur), et D2 se réduit à un `match`. Plus simple
  que d'exposer `normalize_qrr` en plus de `parse_kesh_qrr`, qui obligerait l'appelant à enchaîner trois appels dans
  le bon ordre. `parse_kesh_qrr` disparaît du contrat.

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

/// Ce que `read_qrr` lit dans une valeur (D7).
pub enum QrrReading {
    /// Pas une QRR valide (longueur, chiffres ou contrôle faux, texte libre) : le repli s'applique.
    NotAQrr,
    /// QRR valide (`validate_qrr`) qui n'est pas une QRR Kesh lisible : type inconnu, société ou identifiant nuls.
    ValidOther,
    /// QRR Kesh : type, société, identifiant.
    Kesh(KeshQrr),
}

/// Relit une valeur. Les blancs sont retirés ici, une seule fois, avant `validate_qrr` (qui les refuse).
pub fn read_qrr(value: &str) -> QrrReading;
```

`build_qrr` garde sa signature : ses appelants ne changent pas. Décompte recompté le 2026-12-12, périmètre
`grep -rn "build_qrr(" crates`, définition exclue : 15 appels, dont un en production
(`crates/kesh-api/src/routes/invoice_pdf_service.rs:443`) et 14 dans des tests et exemples (`kesh-qrbill`,
`crates/kesh-api/tests/supplier_invoice_scan_qr_e2e.rs:140` et `:233`).

Dans `crates/kesh-reconciliation/src/matching.rs`, `impl MatchableDocument for Invoice` applique D2 avant
`reference_score`, qui reste la règle de repli inchangée : `NotAQrr` donne le repli ; `ValidOther` donne 0.0 ;
`Kesh(q)` donne 1.0 si `q.kind == Invoice`, `q.company_id == invoice.company_id` et `q.document_id == invoice.id`, sinon
0.0. Le doc-comment du module (lignes 13-16) et celui du trait
(lignes 55-59) disent la nouvelle règle.

## Critères d'acceptation

1. **Identité à l'octet.** `build_qrr(42, 100)` = `000000000004200000000001008` et `build_qrr(1, 42)` =
   `000000000000100000000000425` (littéraux figés dans le test, non recalculés par le même code) ;
   `build_qrr(c, i) == build_kesh_qrr(Invoice, c, i)` sur un échantillon (bornes `1` et `9_999_999` / `9_999_999_999_999`
   comprises). Les tests existants de `rendu_avant_apres.rs` et des PDF restent verts sans retouche de leurs empreintes.
2. **Type relevé.** `build_kesh_qrr(Statement, 1, 42)` = `000001000000100000000000429`, valide par `validate_qrr`.
3. **Lecture.** `read_qrr` rend `Kesh(Invoice, 42, 100)` pour `000000000004200000000001008`, et la même chose avec des
   blancs (`00 00000 00004 20000 00000 01008`, groupes de cinq chiffres depuis la droite), la même avec des espaces
   insécables (U+00A0) à la place des espaces, et la même séparée par des tabulations ; `Kesh(Statement, 1, 42)`
   pour la QRR de l'AC 2 ; `NotAQrr` pour : contrôle faux, 26 ou 28 chiffres, un caractère non numérique **en plus**
   des 27 chiffres (`000000000004200000000001008X`, `0000000000042-00000000001008`) ; `ValidOther` pour : préfixe
   `000002` (`000002000000100000000000420`, contrôle juste), société nulle (`000000000000000000000001008`) ou
   identifiant nul (`000000000000100000000000002`) (contrôles justes), la QRR officielle SIX
   `210000000003139471430009017` (préfixe inconnu). **Préfixe lu en entier** : `100000000000100000000000422`
   (préfixe `100000`, société 1, identifiant 42, contrôle juste) est `ValidOther`, non `Kesh(Invoice, 1, 42)` ; ce cas
   tue la mutation M11 (préfixe lu sur son seul dernier chiffre). Tous les littéraux de cette fiche sont figés et ont
   été recalculés indépendamment (modulo 10 récursif) ; la forme à blancs d'un test se **dérive** du littéral à un
   bloc par un petit utilitaire de test (groupes de cinq chiffres depuis la droite, T1), jamais recopiée à la main.
4. **Désignation par la QRR** (#2076). Deux factures validées du même client, même montant, même échéance (identifiants
   10 et 11, numéros `F-2026-010` et `F-2026-011`) ; transaction du montant exact, `reference` = QRR de la facture 11 :
   la facture 11 vient **en tête** avec `referenceScore = 1.0` ; la facture 10 a `referenceScore = 0.0`. Aujourd'hui, les
   deux ont 0.0 et la 10 passe en tête par l'ordre d'imputation (test rouge d'abord).
5. **Faux positif fermé.** Facture numérotée `00031` (identifiant 7) et facture d'identifiant 314 sans numéro qui la
   contienne, même société 1 ; transaction dont la référence est la QRR de la facture 314 : la facture `00031` a
   `referenceScore = 0.0` (aujourd'hui 1.0), la facture 314 a 1.0. Une facture numérotée `0000-1` n'a plus le
   demi-score (aujourd'hui 0.5 par préfixe commun). Le défaut n'est pas propre à `{SEQ:05}` : `validate_template`
   admet `{SEQ}` seul (`invoice_format.rs:190-196`), numéro `1`, `2`…, et `contains("1")` note 1.0 toute QRR de société
   1 (`0000001`). Une **facture numérotée `1`** a donc aussi `referenceScore = 0.0` face à une QRR qui ne la désigne pas.
6. **Pas une QRR Kesh de cette facture → 0.** QRR valide d'une **autre société** (même identifiant), QRR de type
   relevé `000001` (même société, même identifiant), QRR à préfixe inconnu (la QRR officielle SIX de l'AC 3) et QRR à
   société nulle (`000000000000000000000001008` ; pour un préfixe inconnu à société nulle,
   `000002000000000000000000078`) : `referenceScore = 0.0` pour toute facture client. **La facture de test porte un
   numéro contenu dans la QRR** (par exemple `00031` pour la QRR SIX `…03139471430009017`, et un numéro `0000…` pour la
   QRR à société nulle), faute de quoi le repli sur `reference_score` ne se verrait pas (mutation M9).
7. **Repli inchangé.** Référence qui n'est pas une QRR valide (numéro de facture, texte libre, SCOR `RF18…`, 27 chiffres
   au contrôle faux) : la note est celle d'aujourd'hui ; **tous** les tests existants de `matching.rs` (lignes 403 à 1002)
   restent verts sans retouche, chemin fournisseur compris.
8. **Repli sur `end_to_end_id` et `transaction_id`.** La QRR placée dans `end_to_end_id` (référence vide) est reconnue,
   comme le numéro de facture l'est aujourd'hui (`score_reference_falls_back_to_end_to_end_id`, ligne 440) ; même
   test avec la QRR dans `transaction_id` (références et `end_to_end_id` vides), pour que « lit `reference` puis
   `end_to_end_id` sans `transaction_id` » rougisse (M8). La QRR **à blancs** (forme imprimée par groupes de cinq) est
   aussi testée **au niveau de `matching.rs`**, et pas seulement dans `kesh-qrbill` (M6).
9. **De bout en bout** (`crates/kesh-api/tests/reconciliation_e2e.rs`) : transaction **semée** comme les tests voisins
   (`make_new_tx`, `seed_bank_transactions`) dont la `reference` est la QRR de la seconde de deux factures de même
   montant et même client ; `GET /api/v1/reconciliation/proposals` → `candidates[0].invoiceId` = la seconde,
   `score.referenceScore = 1.0` ; `POST /api/v1/reconciliation/accept` de cette proposition → `200`,
   `accepted[0].score.referenceScore = 1.0`, la seconde facture réglée, la première intacte. Ce fichier n'importe aucun
   CAMT : le **maillon d'import** a son test propre, AC 9 bis.
9. bis. **Import d'une QRR** (`crates/kesh-import/tests/camt053_tests.rs`, qui prouve déjà `<CdtrRefInf><Ref>` vers
   `reference` pour une référence RF, ligne 64) : fixture CAMT.053 dont `<Ref>` porte une QRR (`000000000004200000000001008`)
   et une seconde entrée dont `<Ref>` porte la même QRR **à blancs**. **Test de caractérisation, vert dès
   l'arrivée** : le parseur garde déjà les blancs intérieurs de `<Ref>` et rogne seulement les extérieurs
   (`camt053/mod.rs:414` et `:364`, `:623-625`, `:798`). L'assertion porte sur la valeur **sans blancs extérieurs** ; ce
   qu'il prouve est que la QRR arrive dans `reference` et non dans `details`. Les blancs intérieurs ne sont pas
   assertés : c'est `read_qrr` qui les retire, et l'AC 8 les couvre. Aucun harnais neuf ; la chaîne import,
   `reference`, note de référence est prouvée par AC 9 bis puis AC 4 à 8, sans CAMT dans l'E2E.
10. **Masquage d'une règle** (`crates/kesh-api/tests/reconciliation_e2e.rs`, sur le modèle de
    `accepting_a_rule_replays_the_masking_on_a_credit`, `:11831`). Une règle d'affectation qui correspondrait à la
    transaction **ne s'applique pas** quand une facture légèrement trop payée (1 à 5 centimes) est désignée par sa QRR
    (`bears_identity_hint`). Le code ne change pas ; l'AC s'aligne sur lui. Une telle facture n'est **pas candidate**
    (`reconciliation.rs:1491-1512`, `TxDocuments::Client` : elle ne sert qu'à `rule_mask_for(None, &[],
    &overpaid_matches)`, et la ligne reste « Aucune correspondance » ; `api-external.md:904` : « `candidates` est
    alors vide »). Côté **proposition** (`GET /api/v1/reconciliation/proposals`) : la règle n'est **pas proposée** et
    `candidates` est **vide**. Côté **acceptation de la règle** (`POST /api/v1/reconciliation/accept`) :
    `RECONCILIATION_RULE_MASKED`, `details.reason = "invoice_slightly_overpaid"`, `details.invoiceId` = la facture, et
    la transaction reste `pending` (modèle `reconciliation_e2e.rs:11831-11878`). **Décor du test** : la contrepartie de
    la transaction ne porte **pas** le nom du client (`Recette Bel-Air`, comme `by_ref`), sinon `contact_score > 0`
    masque déjà la règle et le test est vert à vide ; le numéro de la facture ne figure **pas** dans la QRR et n'en partage
    pas non plus les quatre premiers caractères (par exemple `CL-1B46`), car `reference_score` note aussi 0.5 sur quatre
    premiers caractères communs (`matching.rs:231-256`) et un numéro `0000…` (modèle `{SEQ:05}`) masquerait déjà la
    règle : le test serait vert à vide. Chemin : `find_invoices_slightly_overpaid_for_window` puis `propose_matches` puis
    `rule_mask_for` (`load_rule_mask`, `reconciliation.rs:523`, `:557-568`). **Rouge aujourd'hui** : une QRR seule donne
    une note de référence de 0.0, donc la règle est proposée.
11. **Rien n'est créé.** Une transaction portant une QRR de type relevé, ou la QRR d'une facture déjà payée, ne produit
    **aucune proposition de plus qu'aujourd'hui** (la transaction peut rester proposée sur une autre facture du même
    montant, par le seul montant : angle mort assumé, § *Hors périmètre*) ni écriture ; aucune acceptation
    automatique. **Test explicite dans `matching.rs`** : à montant égal, `propose_matches` rend les mêmes candidates,
    dans le même ordre, avec une QRR de relevé (puis la QRR d'une autre facture) qu'avec une référence vide, hors
    la note de référence ; les AC 6 et 11 sont deux tests distincts. **Test de documentation** : il documente D5 et
    reste vert sous toute mutation plausible de D2 (`propose_matches` ne crée aucune candidate) ; il ne compte pas
    parmi les tests qui « prouvent ».
12. **Manuel et contrat de l'API** (§ T5), et **notes de version** (§ ci-dessous).

## Tâches

- [x] **T0 — Base.** Branche `story/72-0-reference-qr-typee` depuis `epic/72-comptes-clients` ; relire
  `gh issue view 2076` (lecture seule) ; relire les lignes citées ci-dessus et noter au Dev Agent Record tout écart.
- [x] **T1 — Tests rouges d'abord** (commit à part, sortie rouge citée au Dev Agent Record) :
  - **Classement** : rouges aujourd'hui, AC 4, 5, 6, 8, 9, 10 ; verts à l'arrivée (non-régression), AC 7 et 11 ;
    caractérisation, AC 9 bis ; AC 1 à 3, échec de compilation.
  - `crates/kesh-reconciliation/src/matching.rs`, module `tests` : AC 4, 5, 6, 8,
    avec formes d'un bloc **et** à blancs (la forme à blancs se dérive du littéral à un bloc par un petit utilitaire
    de test, groupes de cinq chiffres depuis la droite, jamais d'un littéral recopié), `reference`, `end_to_end_id` et
    `transaction_id` ; `make_invoice` fixe
    `company_id: 100` (`matching.rs:335`) : il prend société et identifiant en paramètres (ou les tests construisent
    `Invoice { company_id, id, .. }`) ; une fabrique de QRR dans les tests passe par
    `kesh_qrbill::validation::build_qrr` **et** par un littéral au moins, pour qu'aucune assertion ne soit vraie par
    construction ;
  - `crates/kesh-qrbill/src/validation.rs`, module `tests` : AC 1 à 3 (ne compilent pas avant T2 : le rouge est
    l'échec de compilation, cité) ;
  - `crates/kesh-import/tests/camt053_tests.rs` : AC 9 bis (fixture CAMT à QRR, avec et sans blancs) ; **caractérisation,
    vert à l'arrivée**, donc hors des « tests rouges d'abord » ;
  - `crates/kesh-api/tests/reconciliation_e2e.rs` : AC 9 (transaction semée ; rouge : la première facture en tête) et
    AC 10 (masquage, côtés proposition et acceptation ; rouge : la règle est proposée) ;
  - `matching.rs`, module `tests` : AC 11, test distinct de l'AC 6.
- [x] **T2 — `kesh-qrbill`** : `KeshQrrKind`, `KeshQrr`, `QrrReading`, `build_kesh_qrr`, `read_qrr` (D7) ; `build_qrr` délègue ;
  doc-comments (`///`) qui disent le type de pièce, D3 et l'identité à l'octet. Ré-export éventuel dans `lib.rs`.
- [x] **T3 — `kesh-reconciliation`** : dépendance `kesh-qrbill = { path = "../kesh-qrbill" }` dans `Cargo.toml` (D1) ;
  D2 dans `impl MatchableDocument for Invoice`, un `match` sur `read_qrr` appliqué à la valeur brute (aucun retrait de
  blancs ni appel à `validate_qrr` côté `matching.rs`, D7) ; doc-comments du module et du trait. **DRY** : le
  `normalize_iban` de `crates/kesh-reconciliation/src/rules.rs:173-178` est remplacé par
  `kesh_qrbill::validation::normalize_iban` (identique à l'octet, `validation.rs:33-38`) ; les doc-comments de
  `rules.rs:22-26` et `:166-171` (« réimplémenté inline … pour éviter le coupling transverse ») sont réécrits ; un test
  existant de `rules.rs` sur l'IBAN reste vert sans retouche. Le commit de T3 porte `refs #1512` : l'issue reste
  ouverte (trois copies restent) et son remède, qui regroupe dans `kesh_core`, déplacera aussi cet appel.
- [x] **T4 — Tests verts** : AC 1 à 11 (AC 10 dans `reconciliation_e2e.rs`, AC 11 dans `matching.rs`) ; tests existants de `matching.rs`, `validation.rs`, `reconciliation_e2e.rs`,
  `reconciliation_rules_e2e.rs`, `reconciliation_group_e2e.rs` verts sans retouche.
- [x] **T5 — Manuel, API et architecture** (« Toute règle visible s'écrit au manuel »). Règles visibles à écrire :
  1. la référence QR d'une facture client désigne **cette** facture : un paiement qui la porte la note pleinement, et
     ne note aucune autre facture par la référence ;
  2. la comparaison au numéro de facture (contient, ou début commun de quatre caractères) ne vaut **que** pour une
     référence qui n'est pas une référence QR ;
  3. la référence QR est reconnue même si le compte principal n'a plus de QR-IBAN aujourd'hui (D4) ; un paiement du
     bulletin d'un **rappel** porte la référence de sa facture et la désigne de même ;
  4. la référence ne fait que **classer** les factures déjà candidates par montant et par dates : une facture désignée
     hors de la fenêtre de 30 jours, ou dont le reste dû ne répond pas aux critères de montant (un reste dû égal au
     paiement ou le dépassant d'au plus 5 centimes, ou qui, avec ses frais de rappel non encaissés, égale exactement le
     paiement), n'est toujours pas proposée (renvoi au règlement depuis la fiche, puis au rattachement, comme
     aujourd'hui) ;
  5. rien n'est rapproché sans acceptation ; et une transaction qui porte la référence QR d'une facture **déjà payée**
     peut rester proposée sur une autre facture du même montant, par le seul montant (angle mort, § *Hors périmètre*) ;
  6. la référence QR se lit **sans ses espaces** (le bulletin l'imprime par groupes de cinq chiffres) ;
  7. une référence QR d'un autre créancier ou d'une autre pièce qu'une facture ne désigne **aucune** facture client ;
     celle d'une facture émise par **une autre installation de Kesh** peut désigner ici la facture de même numéro
     (mise en garde du manuel : vérifier la proposition, n'importer que les relevés de ses propres comptes) ; et une
     référence QR valide émise par **un autre logiciel de facturation** ne donne **aucun** point de référence, même si
     elle contient le numéro de la facture (facture reprise d'un autre logiciel : cas rare écrit au manuel, R1600, sans code neuf ; le comportement est
     celui de `matching.rs:100`, `ValidOther` → 0, déjà testé à `matching.rs:1127-1142`) ;
  8. **la note nulle** : une facture que la référence QR du paiement ne désigne pas, dont le montant diffère et sans
     contrepartie liée au client, a une note nulle : **elle n'est pas proposée** (« Une candidate dont le score vaut
     zéro n'est pas proposée », `reconciliation-bancaire.tex:30`) ; si elle l'était sur une page ouverte avant un
     changement de la facture (un règlement partiel enregistré entre-temps), son acceptation est refusée. Le site
     naturel est la FAQ `:44`. Le code `RECONCILIATION_SCORE_TOO_LOW` (`reconciliation.rs:2897-2913`) va dans
     `api-external.md`, non au manuel utilisateur ; l'écran n'accepte que `candidates[0]`
     (`api-external.md:904`).

  Sites à mettre à jour :
  - `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex:24` (critère « Référence »), `:34` (« Un
    paiement qui porte le **numéro** d'une facture… » : ajouter la référence QR), `:36` et `:260` (masquage d'une règle
    par « la référence du paiement ») si la formulation change ;
  - `docs/manual/fr/chapitres/utilisateur/faq-et-depannage-utilisateur.tex:44` (« Le score de la facture est nul :
    la référence de la transaction ne contient pas le \textbf{numéro de la facture} … » : la FAQ où l'on cherche la
    cause d'un refus) ;
  - `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex:85` (« Faites figurer le numéro de la
    facture dans la référence du paiement » : ajouter « ou payez avec le bulletin QR ») et `:91` ;
  - doc-comments : `crates/kesh-api/src/routes/reconciliation.rs:252` et `:302`,
    `crates/kesh-db/src/repositories/reconciliation.rs:721` (« référence liée à son numéro »), en plus de
    `matching.rs:13-16` et `:55-59` ; citer par fonction à la revue, les lignes se décaleront après la fusion de #1374 ;
  - `docs/manual/fr/chapitres/utilisateur/facturation.tex:514` (« Un compte principal à QR-IBAN donne ce QR-IBAN et une
    référence QRR ») : une phrase de renvoi au rapprochement ; `facturation.tex` est aussi touché par fix-1374 (hunks
    vers les lignes 502 et 574, worktree `kesh-fix1374`) : le second arrivé garde les deux côtés ;
  - `docs/api-external.md:904` (« référence liée au numéro (`referenceScore > 0`) » devient « référence liée à la
    facture : sa référence QR, ou son numéro ») et le refus `RECONCILIATION_SCORE_TOO_LOW` (règle 8) ; mention datée
    par la release, pas de ⚠️ : le JSON est inchangé ;
  - `_bmad-output/planning-artifacts/architecture.md:270` (D1) : « …, `kesh-qrbill` (lecture de la QRR, story 72-0 ;
    l'arête était déjà au graphe par `kesh-db`) » ; le schéma des lignes 90-100 ne change pas.

  **Grep du symptôme**, après écriture, sur la valeur et non la formulation :
  `grep -rniE "numéro de (la )?facture" docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,faq-et-depannage-utilisateur,conseils-d-utilisation-au-quotidien}.tex`
  (le `\textbf{` de la FAQ échappait à l'ancien motif), puis
  `grep -rn -i "numéro de la facture, ou l'inverse\|contient le numéro de la facture\|référence liée au numéro\|liée au numéro\|référence liée\|liée à son numéro" docs/ crates/ frontend/src`,
  puis `grep -rn -i "invoice_number" crates/kesh-reconciliation/src` (doc-comments). Les PDF des manuels ne se
  régénèrent pas dans la story (§ *Fusions et fichiers communs*) ; la passe de revue lit le `.tex` et le PDF aplati.
  Les manuels DE, IT et EN ne sont pas traduits (CLAUDE.md, 4-ter).
- [x] **T6 — Mutations** (appliquée, rouge constaté, restaurée, **fichier touché** après restauration) :
  - M1 : `read_qrr` n'appelle plus `validate_qrr` → AC 3 (contrôle faux) rouge ;
  - M2 : D2 ne compare plus `company_id` → AC 6 (autre société) rouge ;
  - M3 : D2 accepte tout type (ignore `kind`) → AC 6 (type relevé) rouge ;
  - M4 : après une QRR valide qui ne désigne pas la facture, repli sur `reference_score` au lieu de 0 → AC 5 rouge ;
  - M5 : `build_kesh_qrr(Invoice, …)` émet le préfixe `000001` → AC 1 rouge ;
  - M6 : blancs non retirés dans `read_qrr` → AC 3 et AC 8 (forme à blancs, niveau `matching.rs`) rouges ;
  - M7 : D2 compare à `invoice.contact_id` au lieu de `invoice.id` → AC 4 rouge ;
  - M8 : D2 lit `reference` puis `end_to_end_id` sans `transaction_id`, ou seulement `tx.reference` → AC 8 rouge ;
  - M9 : repli sur `reference_score` quand `read_qrr` rend `ValidOther` → AC 6 rouge (numéro contenu dans la QRR).
  - M10 : `read_qrr` filtre tout ce qui n'est pas un chiffre au lieu de retirer les blancs → AC 3 rouge (les cas à 27
    chiffres plus un caractère, `NotAQrr` attendu) ;
  - M11 : `read_qrr` lit le préfixe sur son seul dernier chiffre → AC 3 rouge (`100000000000100000000000422`,
    `ValidOther` attendu) ;
  - M12 : `read_qrr` retire `replace(' ', "")` au lieu de `char::is_whitespace` → AC 3 rouge (cas à espace
    insécable U+00A0 et cas à tabulation) ;
  - M13 : `matching.rs`, la branche `NotAQrr` de `Invoice::reference_score` rend 0 pour toute chaîne de 27 chiffres
    au lieu du repli → `what_is_not_a_valid_qrr_keeps_the_fallback_score` (AC 7, contrôle faux) rouge.
  Une mutation qui reste verte se déclare au Dev Agent Record avec sa raison, et un test s'ajoute.
- [ ] **T7 — Gates** : gate ciblé entre deux passes (`cargo nextest run -E 'binary(kesh_reconciliation) | binary(kesh_qrbill) | binary(reconciliation_e2e) | binary(camt053_tests)'` ou les noms réels des binaires) ; **exception `kesh-db`** (CLAUDE.md) : T5 retouche un doc-comment de `crates/kesh-db/src/repositories/reconciliation.rs`, donc **gate complet même en cours de boucle** ; **gate complet** (base remise à zéro) au dernier commit de code et avant tout push ; frontend non touché (pas de contrôle visible changé : pas de recette visuelle) ; **E2E complet** au dernier commit de code. Le story file n'affirme que ce qui a tourné. **Plan de commit** : chaque commit cite `refs #2076` ; celui de T3 cite aussi `refs #1512`.

## Hors périmètre (angles morts assumés)

- **Une facture désignée par sa QRR hors de la fenêtre de 30 jours, ou dont le reste dû ne répond pas aux critères de montant, reste non proposée** :
  élargir les candidates aux factures désignées changerait la règle de proposition et d'acceptation
  (`InvoiceDateWindow`, « une seule définition, deux lecteurs », `reconciliation.rs:428-446`). La 105-4 le traite pour
  le relevé ; pour une facture seule, issue à proposer au Project Lead si le cas gêne à l'usage.
- **Une chaîne de 27 chiffres au contrôle faux** se juge par la règle de repli : une banque refuse une QRR fausse, le
  cas ne vient que d'une saisie libre.
- **La recherche de la fenêtre « Régler plusieurs factures » par la référence du paiement**
  (`reconciliation-bancaire.tex:191`, sous-section `sec:reglement-groupe`) ne lit pas la QRR ; inchangée.
- **Plusieurs installations sur un même compte à QR-IBAN** : la QRR porte la société et la facture, non l'installation ;
  deux installations qui importeraient le relevé d'un même compte verraient une QRR de l'une désigner une facture de
  même identifiant chez l'autre, si le montant concorde. Cas rare, sans effet sans acceptation : non codé (CLAUDE.md,
  *les cas rares s'écrivent*) ; au manuel, une mise en garde : la référence identifie la facture par la société et le numéro
  interne, celle d'une autre installation peut donc désigner ici la facture de même numéro, et la proposition reste à
  vérifier (revue P1, M-1 : la promesse « seulement dans l'installation qui l'a émise » était fausse).
- **Doublon de `normalize_iban` dans `kesh-api`** (`crates/kesh-api/src/routes/reconciliation_rules.rs:198-205`,
  `normalize_iban_canonical`, corps identique, même excuse périmée « pour éviter coupling `kesh-qrbill` » alors que
  `kesh-api` dépend déjà de `kesh-qrbill`) : autre module, non touché ici. Déjà tracé par l'issue **#1512**
  (« Duplication : Quatre normalize_iban », ouverte) ; aucune issue neuve. La 72-0 retire la copie de `rules.rs`, ce
  qui en laisse une de moins à traiter (#1512 propose de regrouper dans `kesh_core`, la 72-0 regroupe dans
  `kesh_qrbill` : la direction diffère, et le commit cite `refs #1512`) ; `bank_imports.rs:944` n'est pas identique et reste à part.
- **Une QRR Kesh qui désigne une facture existante non candidate** (un paiement partiel, par exemple) ne masque pas une
  règle d'affectation : la règle peut être proposée et acceptée. Défaut antérieur à la story, relevé par la revue P1 ;
  tracé par l'issue #2092 (P2, « Plus tard »).
- **Référence RF (SCOR)** d'une facture client sans QR-IBAN : Epic 104 de Beat.
- **Une QRR qui désigne une facture déjà payée** : la transaction reste proposée sur une autre facture du même montant,
  par le seul montant (note 0.5 du montant, plus 0.1 de contact éventuelle), comme aujourd'hui. Le cas est désormais détectable (la QRR
  désigne une facture existante qui n'est pas la candidate), mais il ne fausse ni les comptes ni les données tant que
  rien n'est accepté : cas rare, écrit au manuel en une phrase (T5, règle 5), non codé (CLAUDE.md, *Les cas rares
  s'écrivent, ils ne se codent pas*, décision de Guy du 2026-12-04).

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
  dit **explicitement** (règle 8 de T5).
- **Pureté** : `kesh-reconciliation::matching` reste pur (zéro I/O) ; `read_qrr` aussi.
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
- 2026-12-12 — Validation P1 (Sonnet) : 0/0/4/8 (CRITICAL/HIGH/MEDIUM/LOW), rapport
  `kesh-gate-logs/e72/72-0-validation-P1.md` ; prémisses relues au code (`grep -nF`), toutes tenues. Remédiation
  (Opus 5.5) : M-1, contrat à trois états `read_qrr` (D7, `parse_kesh_qrr` retiré, aucune seconde normalisation) ;
  M-2, AC 6 exige un numéro contenu dans la QRR et mutation M9 ajoutée ; M-3, règles 6 à 8 de T5 (dont le refus
  `RECONCILIATION_SCORE_TOO_LOW`), FAQ `:44` et conseils `:85` ajoutés, grep élargi ; M-4, AC 9 réduit à une
  transaction semée et AC 9 bis (import CAMT à QRR, test `kesh-import`) ; L-1, D1 cite la décision de `rules.rs:166-168`
  et le schéma d'`architecture.md:95-96` ; L-2, ligne 321 du fichier d'epic alignée ; L-3, trois doc-comments ajoutés
  à T5 ; L-4, AC 5 couvre `{SEQ}` seul ; L-5, angle mort déclaré, AC 11 reformulé, règle 5 du manuel ; L-6, QRR à blancs
  et `transaction_id` en AC 8 ; L-7, `make_invoice` paramétré en T1 ; L-8, citation par fonction et note de fusion
  de `facturation.tex`. Passe 2 requise (Review Iteration Rule), modèle différent de Sonnet.
- 2026-12-12 — Validation P2 (Opus) : 0/0/1/8, rapport `kesh-gate-logs/e72/72-0-validation-P2.md` ; prémisses relues
  au code (`grep -nF`), toutes tenues. **Quatre LOW sont des recyclages de la remédiation P1** (L-1 à L-4, nés de
  M-3, M-4, M-1 et L-1 de P1) ; le cinquième de la liste de P1 (L-5, note 0.5) revient aussi en L-6. Remédiation
  (Sonnet) : M-1, AC 10 placé dans `reconciliation_e2e.rs` (proposition et acceptation, rouge aujourd'hui) et AC 11
  en test explicite de `matching.rs` ; L-1, règle 8 reformulée (note nulle non proposée, refus seulement sur page
  périmée, code à `api-external.md`) ; L-2, AC 9 bis déclaré caractérisation, assertion sans blancs extérieurs ; L-3,
  D7 précise `char::is_whitespace`, AC 3 gagne deux cas à 27 chiffres plus un caractère, M10 ajoutée ; L-4, schéma
  d'`architecture.md` retiré de D1 et de T5 (seule la ligne 270 change, précédent ligne 272) ; L-5, `normalize_iban` de
  `rules.rs` remplacé par celui de `kesh-qrbill` et doc-comments réécrits (T3, DRY) ; L-6, « note 0.5 du montant, plus
  0.1 de contact » et fenêtre « Régler plusieurs factures » ; L-7, fichiers ajoutés au fichier d'epic, T7 nomme
  `camt053_tests` et l'exception `kesh-db` ; L-8, angle mort déclaré en « Hors périmètre », sans code. Question
  ouverte, hors de la fiche : la lecture d'une référence RF au rapprochement avec l'Epic 104 de Beat (à demander par
  le message de synchronisation). Tendance : 0/0/4/8 puis 0/0/1/8. Passe 3 requise (Review Iteration Rule), modèle
  différent d'Opus (Sonnet).
- 2026-12-12 — Validation P3 (Sonnet) : 0/0/2/6, rapport `kesh-gate-logs/e72/72-0-validation-P3.md`. **M-1 recycle
  M-1 de P2** (l'AC 10 y avait été écrit « `candidates` est vide » puis récrit faux) : variante simple appliquée,
  l'AC s'aligne sur le code, sans changement de produit (proposition : règle absente, `candidates` vide ; acceptation :
  `RECONCILIATION_RULE_MASKED`, `invoice_slightly_overpaid`, transaction `pending` ; décor neutre ; lignes lues
  `reconciliation.rs:1491-1512` et `api-external.md:904`). M-2, littéral à blancs de l'AC 3 corrigé (`00 00000 00004
  20000 00000 01008`, vérifié par calcul), forme à blancs dérivée par un utilitaire de test (T1). L-1, T1 classe rouges
  et verts ; L-2, trois littéraux calculés et mutation M11 (préfixe lu sur son dernier chiffre) ; L-3, doublon de
  `kesh-api` déclaré hors périmètre, tracé par #1512 ; L-4, décompte des appelants de `build_qrr` recompté (15, un en
  production) ; L-5 et L-6, R2 et R18 du fichier d'epic. L'AC 11 est déclaré test de documentation (D5). Tendance :
  0/0/4/8, 0/0/1/8, 0/0/2/6. Passe 4 requise (Review Iteration Rule), modèle différent de Sonnet (Opus).
- 2026-12-12 — Validation P4 (Opus) : 0/0/0/4, corrigés en un lot ; passe ciblée à suivre. L-1, ligne 105-5 du fichier
  d'epic alignée sur R16 à R18 ; L-2, cas U+00A0 et tabulation à l'AC 3 et mutation M12 ; L-3, décor de l'AC 10
  écartant le préfixe commun de quatre caractères ; L-4, `refs #1512` à T3 et au plan de commit, puce « Hors
  périmètre » nuancée.
- 2026-12-12 — **Validation terminée en 5 passes.** Tendance : P1 Sonnet 0/0/4/8 → P2 Opus 0/0/1/8 → P3 Sonnet 0/0/2/6 (M-1 recycle M-1 de P2 : variante simple, l'AC 10 s'aligne sur le code) → P4 Opus 0/0/0/4 (corrigés en un lot, `6a43e4a09`) → **P5 Haiku ciblée** 0/0/0/1 : L-5 (parenthèse redondante de l'AC 10), texte seul, corrigé et vérifié par `grep` (« sinon le test ne prouve » : vide), sans passe de plus. Reclassements : aucun. Littéraux de QRR recalculés indépendamment par l'orchestrateur (mod 10 récursif) : tous justes. Statut : `ready-for-dev`.
- 2026-12-13 — **Développement** (Opus 5.5, `bmad-dev-story`) sur `story/72-0-reference-qr-typee` : tests rouges
  `7e260e353`, correctif `388a5f32f`, retrait du doublon `normalize_iban` `0e668335a` ; 12 mutations sur 12 tuées ;
  gate ciblé vert ; gate complet et E2E complet laissés à l'orchestrateur (autre serveur). Statut : `review`. L'entrée
  « Validation terminée en 5 passes », rangée par erreur sous *File List*, a été remontée ici, au Change Log, sans
  changement de texte.
- 2026-12-13 — **Revue de code P1** (Opus 5.5) : 0/0/1/5. Remédiation en un lot : M-1 (manuel, mise en garde sur les
  autres installations, plus de promesse), L-1 (contrat de l'API), L-2 (règle 4 du manuel), L-3 (doc-comment de
  `rules.rs`, copie suivie par #1512), L-4 (test de l'AC 7 et mutation M13), L-5 (`format_qrr` publique employée par les
  tests de `kesh-qrbill` et de `kesh-reconciliation` ; `kesh-import` garde un littéral, sans dépendance interne).
  Décision de Guy du 2026-12-13 : release c, phrase datée au guide de l'API (les deux phrases « depuis la v0.27.1 » de
  `docs/api-external.md` : sens de `referenceScore` pour une QRR, cas neuf de `RECONCILIATION_SCORE_TOO_LOW`) ; sans ⚠️.
  P1 Opus : 0/0/1/5.
- 2026-12-13 — **Revue de code P2** (Sonnet 5.5) : 0/0/0/3. P2 Sonnet : 0/0/0/3, corrigés en un lot ; passe ciblée à
  suivre. L-1, T5 règles 4 et 7 et première puce de *Hors périmètre* alignées sur le manuel ; L-2, mutation M13 tracée
  (`M13-P1.diff`, `SYNTHESE.md` à 13 sur 13, T6) ; L-3, cas rare de la référence QR d'un autre logiciel écrit au manuel
  (règle 7, marqueur R1600), non codé.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (`claude-opus-5-5`), workflow `bmad-dev-story`, 2026-12-12 et 2026-12-13.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/e72/` :
- `72-0-build-red.log`, `72-0-red.log` — tests rouges ;
- `72-0-green.log`, `72-0-clippy2.log` — gate ciblé vert ;
- `72-0-mutations/` — `M0-base.log`, `M1` à `M12` (`.diff` et `.log`), `M99-apres-restauration.log`,
  `SYNTHESE.md`, scripts `run.sh` et `run2.sh` ;
- `72-0-manuel/` — copie hors dépôt du manuel, `make.log`, `make-fr.log`, `user-manual.txt` (PDF aplati).

### Completion Notes List

- **T0.** `gh issue view 2076` : OPEN, `bug`, `triage`, `P2`, milestone **v0.27.1** (la fiche disait « Plus tard » :
  le rattachement de Guy du 2026-12-12 au soir est passé depuis). Lignes citées relues : `invoice_pdf_service.rs:443`
  (`build_qrr`), `validation.rs:176-204`, `matching.rs:76-85` et `:231-256`, `rules.rs:166-178` — conformes.
- **T1 — rouge** (`72-0-red.log`, à `7e260e353`) : `Summary 154 tests run: 148 passed, 6 failed` — rouges
  `a_kesh_qrr_designates_its_invoice_among_equal_amounts` (AC 4 : la 10 en tête), `…no_longer_scores_an_invoice_number_found_in_its_digits`
  (AC 5 : `[(7, 1.0), (8, 0.5), (9, 1.0), (314, 0.0)]`), `a_valid_qrr_that_is_not_this_invoice_scores_zero` (AC 6 :
  `[(314, 1.0)]` pour la QRR d'une autre société), `a_kesh_qrr_is_read_through_the_fallbacks_and_with_blanks` (AC 8),
  `a_payment_with_the_qr_reference_is_proposed_on_the_designated_invoice` (AC 9 : `candidates[0]` = la première
  facture) et `a_qr_reference_masks_a_rule_for_a_slightly_overpaid_invoice` (AC 10 : la règle est proposée). AC 1 à 3 :
  `kesh-qrbill (lib test)` ne compile pas (26 erreurs, `build_kesh_qrr`, `read_qrr`, `KeshQrrKind`, `KeshQrr`,
  `QrrReading` introuvables). Verts dès l'arrivée : AC 9 bis (`a_qr_reference_lands_in_reference_with_or_without_blanks`,
  caractérisation), AC 11 (`a_qrr_designating_nothing_adds_no_candidate`) et `qrr_literals_agree_with_build_qrr`.
- **T4 — vert** (`72-0-green.log`, arbre de `388a5f32f`) : lib de `kesh-qrbill` et de `kesh-reconciliation` plus
  `camt053_tests` : `452 tests run: 452 passed, 1 skipped` ; `reconciliation_e2e` entier : `146 tests run: 146 passed,
  1 skipped`. Clippy y a relevé `manual_is_multiple_of` dans l'utilitaire de test `grouped` (deux copies), corrigé ;
  puis `cargo fmt --check` et `cargo clippy --workspace --all-targets -- -D warnings` verts (`72-0-clippy2.log`), et
  les deux lib rejouées : `265 passed` (`M0-base.log`, puis `M99-apres-restauration.log`). `reconciliation_rules_e2e`
  et `reconciliation_group_e2e`, nommés par T4, **n'ont pas tourné** : ils vont au gate complet.
- **T6.** 13 mutations sur 13 tuées (M13 ajoutée par la remédiation de la revue P1 ; sa restauration ne se constate qu'à l'arbre propre, son journal n'ayant pas de relance verte), chacune restaurée par `git checkout --` puis `touch` (tableau :
  `72-0-mutations/SYNTHESE.md`). Remarque : sous M3, l'AC 11 rougit aussi (la QRR de relevé de la facture 11 la
  ferait passer en tête) ; ce test, déclaré « de documentation », discrimine donc plus que prévu.
- **Manuel** : `make user`, puis `make fr`, dans une copie hors dépôt : quatre PDF générés, aucune référence
  indéfinie ; le PDF aplati (`pdftotext | tr '\n' ' ' | tr -s ' '`) porte chacune des huit règles de T5 (grep d'une
  phrase par règle, une occurrence chacune). Aucun PDF commité. Grep du symptôme (T5) : plus aucune « référence liée
  au numéro » ni « liée à son numéro » dans `docs/`, `crates/`, `frontend/src`.
- **Règle 7 de T5, formulation** : le manuel dit « une autre pièce qu'une facture » et non « un relevé » : aucun
  document n'émet encore de QRR de relevé, et nommer le relevé promettrait ce que Kesh ne fait pas.
- **AC 9 bis** : la fixture dérive de `v04_minimal.xml` par remplacement de `<Ref>`, sans fichier neuf —
  `camt053_golden.rs` exige une référence dorée pour chaque fichier du dossier. Deux documents dérivés (QRR d'un bloc,
  QRR imprimée entourée de blancs) plutôt que deux entrées d'un même document.
- **Écarts au mandat.** (1) Les mutations M5 à M12 ont tourné sous `scripts/mem-guard.sh` seul, sans les verrous de
  la voie base : leurs tests (lib de `kesh-qrbill` et `kesh-reconciliation`) ne touchent pas MariaDB (aucun
  `#[sqlx::test]` dans ces crates, vérifié par grep) et l'attente du verrou coûtait près de vingt minutes par
  mutation ; M1 à M4 ont pris les verrous. (2) T7 n'est pas coché : gate complet (exception `kesh-db`, un
  doc-comment de repository change) et E2E complet reviennent à l'orchestrateur. (3) Écritures par outil :
  `cargo fmt --all` (reformatage des fichiers touchés), `git checkout --` des mutations ; scripts et journaux sous
  `kesh-gate-logs/e72/`.

### File List

- `Cargo.lock`
- `crates/kesh-qrbill/src/validation.rs`
- `crates/kesh-reconciliation/Cargo.toml`
- `crates/kesh-reconciliation/src/matching.rs`
- `crates/kesh-reconciliation/src/rules.rs`
- `crates/kesh-api/src/routes/reconciliation.rs` (doc-comments)
- `crates/kesh-db/src/repositories/reconciliation.rs` (doc-comment)
- `crates/kesh-api/tests/reconciliation_e2e.rs`
- `crates/kesh-import/tests/camt053_tests.rs`
- `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`
- `docs/manual/fr/chapitres/utilisateur/faq-et-depannage-utilisateur.tex`
- `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/api-external.md`
- `_bmad-output/planning-artifacts/architecture.md`
- `_bmad-output/implementation-artifacts/72-0-reference-qr-typee.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- 2026-12-13 — **Revue de code P3** (Haiku 5.5, ciblée sur `6435481b7`) : 0/0/1/3. M-1 : `M13-P1.diff` est une
  reconstitution, non rejouable (`git apply --check` échoue : en-tête de hunk faux, aucune ligne de contexte) ; la preuve
  du rouge est `M13-P1.log` (01:04, `what_is_not_a_valid_qrr_keeps_the_fallback_score` seul rouge, 122 verts), et la
  restauration se constate à l'arbre propre. Corrigé par l'écrit : l'en-tête du `.diff` le dit, et l'entrée de P2
  ci-dessus est à lire ainsi (« tracée » = journal du rouge, diff reconstitué). L-1 : T6 recompté à 13 sur 13. L-2 :
  « non codé » remplacé (le comportement existe et est testé ; seule la phrase du manuel est neuve). L-3 : `read_qrr`
  range sous `ValidOther` toute QRR valide non lisible comme QRR Kesh ; la phrase du manuel en dit le cas courant,
  laissée telle quelle. Remédiation de texte par l'orchestrateur ; passe ciblée P4 à suivre (un MEDIUM appelle une passe).
- 2026-12-13 — **Revue de code P4** (Sonnet 5.5, ciblée sur `687e342c1`) : 0/0/0/2, texte seul, corrigés par `grep`
  sans passe de plus (plage `matching.rs:1127-1142`, restauration de M13 dite à T6). **Revue terminée en 4 passes** :
  P1 Opus 0/0/1/5, P2 Sonnet 0/0/0/3, P3 Haiku ciblée 0/0/1/3, P4 Sonnet ciblée 0/0/0/2.
- 2026-12-13 — **Gate complet sur `449a68d2d`** (idefix, run 20261213-011309) : gate-ci 7601 passés, 0 échec ; frontend vert ; E2E 689 passés, 7 échecs, qui sont les sept de la KF-029. **Story close** et fusionnée dans `epic/72-comptes-clients`.
