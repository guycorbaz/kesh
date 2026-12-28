# Story 86-4a : Les documents en TDFN et au taux forfaitaire — serveur

Status: done

> **Encadré (renommage A1, 2026-12-17)** — En TDFN, les documents client (factures, avoirs, soldes, PDF,
> QR-facture) portent toujours les taux légaux de la catégorie du code ; le taux net de l'activité ne sert qu'au
> décompte (art. 37 LTVA). « TDFN » désigne la méthode, jamais un taux de ligne.

*Epic 86 « TDFN et taux forfaitaires » (TVA-6 de la conception, story 6.2, partie serveur). Fiche issue du **découpage
de la story 86-4** (registre, **C-0-17**, 2026-12-10), après sa validation P2 ciblée qui a relevé trois défauts
recyclés (contrepartie (2) de C-0-15). Elle porte les écritures des documents en TDFN et au taux forfaitaire,
l'inventaire des chemins d'écriture, le PDF et l'API ; **86-4b** (écran : avis, sélecteur, dialogues, i18n de l'écran,
manuel, captures, E2E) **dépend d'elle**. L'historique des passes de 86-4 reste dans sa fiche
(`86-4-documents-tdfn.md`, statut `split`). Les choix gardent leur numéro d'origine (C-4-k, Q-4-k), à reporter au
registre par l'orchestrateur ; les choix de la validation P1 de 86-4a sont numérotés **C-4a-k** (numéros neufs). **Elle se
développe après la fin de l'Epic 85**, qui est **repris dans la branche** (tête `8a8c82df6`, fusion `4e93e7a1a`) : ses
lignes « au code » ont été **relues le 2026-12-17 sur cette tête** (validation PP6, reprise de l'Epic 85) ; l'étape 0 les
recontrôle une dernière fois sur la branche du développement.*

## Story

En tant que **Comptable ou Administrateur** d'une société dont l'année est réglée au **taux de la dette fiscale
nette** (TDFN) ou au **taux forfaitaire**,
je veux **que mes factures, avoirs, soldes et factures fournisseur de cette année affichent le taux légal et se
comptabilisent TVA comprise contre le code d'activité, sans aucune ligne de TVA ni impôt préalable**,
afin que **le grand livre porte exactement ce que le décompte TDFN compte (chiffre d'affaires TVA comprise par
activité, art. 37 LTVA, eCH-0217 ch. 3.2) et que la facture remise au client indique le taux légal (Info TVA 12,
ch. 1.2)**.

*(Partie serveur : écritures, refus, avertissements, PDF, réponses de l'API et leur documentation. Ce que voit
l'utilisateur dans les formulaires et les dialogues est à 86-4b.)*

## Contexte

- **Conception § 1.4** : « Les factures affichent le taux légal (`rate_category` du code) et se comptabilisent TVA
  comprise, sans ligne de TVA. » La ligne de vente porte un **code d'activité**, en rôle `base`, pour le montant TVA
  comprise ; l'impôt se calcule au décompte (86-5a1) et s'écrit une fois (ex-86-7, epic « Comptabiliser et payer »,
  C-0-16). Le taux forfaitaire « emploie la même mécanique ».
- **Conception § 1.6** (documents codés, Epic 85) : la validation écrit des lignes codées ; les diminutions (avoirs,
  escomptes, pertes) sont codées avec le code de la vente, au débit ; `write_off_vat` passe à une ventilation par code.
- **Conception § 12, TVA-5 (5.2 à 5.5) et TVA-6 (6.2)** ; principe 4 de la conception (« le réglage de l'année
  gouverne … se lisent à la date de chaque ligne »).
- **Droit** (`droit-tva.md` § 1, 1.2) : TDFN et taux forfaitaire : base = contre-prestations **TVA comprise** ;
  « Die Ermittlung der Vorsteuer entfällt » — **aucun impôt préalable** ; la facture indique le taux légal même en TDFN.
- **Registre** : **C-0-3** (partage avec l'Epic 85 : il code les documents, 86-4a traite la date en TDFN ou en taux
  forfaitaire ; se réduit à ce que l'Epic 85 laisse), **Q-0-1** (le taux affiché vient de la catégorie du code ; une
  activité à deux taux légaux a deux codes), **Q-0-2** (diminutions en TDFN : code d'activité de la vente, au débit ;
  report au 235 à confirmer, constante de 86-5a1), **C-0-11** (TDFN **et** contre-prestations reçues : non servi
  jusqu'à l'Epic 87), **C-0-15** et **C-0-17** (découpage de 86-4).
- **Epic 85** (fichier d'epic `epic-85-documents-codes.md`, fiches 85-1 à 85-8, **code fusionné dans la branche** ;
  fiches et code relus à la reprise du 2026-12-17) : il
  code les documents des années en méthode **effective** et en **convenu** ; pour une année en TDFN, en taux
  forfaitaire ou en reçu il garde l'écriture actuelle **sans code**, avec l'avertissement `VAT_DOCUMENT_NOT_CODED` (son
  **C-0-4** : « Réversible : les Epics 86 et 87 remplacent la branche »). Cette condition est écrite **une seule fois**,
  par le prédicat partagé `service_documents_codes` (85-4a AC-8, C-4a-20 ; `crates/kesh-core/src/accounting/vat_lines_documents.rs:203`,
  réexporté par `vat_lines`), que 85-4a, 85-5 et 85-7a appellent et dont
  l'Epic 85 dit : « 86-4a retire `NetTaxRate` et `FlatRate` de `NonServi` ». **86-4a change cette fonction seule** pour
  la TDFN et le taux forfaitaire, en convenu (AC-2, C-4a-1) ; le reçu (seul ou combiné à la TDFN) garde la branche de
  l'Epic 85 jusqu'à l'Epic 87.
- **Noms partagés de l'Epic 86** (fichier d'epic) : `vat_codes.activity_id`, « code d'activité » (genre `sale`,
  chiffre `NULL`, catégorie de taux obligatoire = taux légal affiché, méthodes ⊆ {`net_tax_rate`, `flat_rate`},
  juridiction `CH`), avertissements `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` (86-3, avertis à la
  saisie). **Écarts motivés** : le refus `VAT_CODE_REQUIRED` de l'Epic 85 **étendu** aux ventes d'une année en TDFN ou
  en taux forfaitaire (C-4-4), et **deux raisons neuves** (`sale_method_differs`, `expense_nature_account`) de
  l'avertissement `VAT_DOCUMENT_NOT_CODED` de l'Epic 85 (C-4-6, C-4-11) — **aucun code neuf**.

## Correspondance des critères (86-4 → 86-4a)

| Ancien AC (86-4) | Nouvel AC (86-4a) | Remarque |
|---|---|---|
| AC-1 à AC-21 | AC-1 à AC-21 | numéros inchangés |
| AC-22 (c), part serveur | AC-22 | champs `saleForm` et `saleHasActivityCode` de la fiche de facture (le dialogue est à 86-4b AC-3) |
| AC-22 (a), (b), (d) | — | 86-4b AC-1, AC-2, AC-4 (les avertissements eux-mêmes sont rendus par AC-11, AC-13, AC-14) |
| AC-23 | AC-23 | |
| AC-24, part serveur | AC-24 | aucune clé serveur (constat de la reprise : les raisons n'ont pas de message serveur, seul `details.reason`) ; les clés de l'écran sont à 86-4b AC-5 |
| AC-25 | — | 86-4b AC-6 (manuel) |
| AC-26 | AC-25 | |

## Acceptance Criteria

### La règle commune — « méthode TDFN »

1. **AC-1 — Un seul prédicat de méthode, posé par 86-3.** `VatMethod::impot_au_decompte(self) -> bool`
   (`crates/kesh-core/src/accounting/vat_codes.rs`, à côté de `VatMethod`, `:123`) rend `true` pour `NetTaxRate` et
   `FlatRate`, `false` pour `Effective` ; **86-3 le pose la première** (C-3-23 : définition et test), 86-4a **le
   réemploie** et ne le redéfinit pas : elle convertit les deux `matches!` qui restent (`vat_lines.rs:634`, rang 5 de
   `controler_lignes` ; `vat_recoding.rs:188`, `raison_d_ecriture`) **et** les deux bras de méthode de `service_documents_codes`
   (`vat_lines_documents.rs:205-209`, dont le commentaire `:199-201` annonce cette conversion) et toute branche neuve de cette story l'appelle (c'est aussi le prédicat que
   `service_documents_codes` de l'Epic 85 appelle, AC-2). Il n'y a qu'**un** test « TDFN ou taux forfaitaire » dans le
   dépôt ; si 86-3 n'était pas développée avant (ordre de l'epic : 86-3 puis 86-4a), 86-4a le poserait sous ce nom, à
   l'étape 0.
2. **AC-2 — Quand la branche s'applique : par `service_documents_codes`, étendu.** La condition « année servie en
   documents codés » est écrite **une seule fois**, par `kesh_core::accounting::vat_lines::service_documents_codes(statut:
   &StatutTva) -> ServiceDocumentsCodes` (`vat_lines_documents.rs:203` ; variantes d'aujourd'hui : `NonAssujetti`, `Servi`,
   `NonServi(RaisonNonServi)`, avec `RaisonNonServi::{NetTaxRate, FlatRate, Received}`, `:138-145`), que
   l'appelant alimente par `vat_settings::status_at_on` (`repositories/vat_settings.rs:107`) à la date du document. Les
   sites de 85-4a, 85-5 et 85-7a l'appellent déjà et **n'écrivent jamais le test à nouveau** (mutation M11 de 85-4a :
   aucun `Agreed` de production hors de cette fonction) : **86-4a ne réécrit donc aucune condition** (ni
   `Assujetti` + `impot_au_decompte()` + `Agreed` à la main), elle change **cette fonction seule** (C-4a-1) :
   - une variante neuve **`ServiParTdfn`** (l'Epic 85 l'annonce sous l'ancien nom `ServiAuTauxNet` : fiche 85-4a AC-8, livrée, qui le garde, et commentaire de `vat_lines_documents.rs:159`, récrit à l'étape 0, T0), rendue pour une date `Assujetti` dont
     `reglage.method.impot_au_decompte()` et `reglage.consideration = Agreed` ; `NonServi(NetTaxRate)` et
     `NonServi(FlatRate)` disparaissent (86-4a « les retire de `NonServi` », dit l'Epic 85) ;
   - **TDFN ou taux forfaitaire en mode reçu** → `NonServi(Received)` (C-0-11 : non servi jusqu'à l'Epic 87) : la
     raison est désormais celle du **mode**, non de la méthode — l'Epic 85 écrivait `net_tax_rate`/`flat_rate` pour ce
     cas parce que la méthode n'était pas servie ; elle l'est (C-4a-1) ; les valeurs `net_tax_rate` et `flat_rate` de
     `details.reason` ne sont plus rendues par aucun site (AC-23, Notes de version). **La raison porte la forme de la
     méthode** (C-4a-7) : `RaisonNonServi::Received { tdfn: bool }` (forme annoncée sous l'ancien nom `Received { au_taux_net }` par `vat_lines_documents.rs:135`, commentaire récrit à l'étape 0, T0), `code()` =
     `"received"` dans les deux cas — sans quoi le verdict d'une date TDFN en reçu serait identique à celui d'une date
     effective en reçu ;
   - **`est_assujetti_en_methode_effective()` reste exact** (accesseur du verdict posé par 85-4a, AC-8, C-4a-26 : 85-4a
     écrit que « 86-4a la garde exacte ») : vrai pour `Servi` et pour `NonServi(Received { tdfn: false })` ;
     **faux** pour `ServiParTdfn`, pour `NonServi(Received { tdfn: true })` et pour `NonAssujetti`. Sans la
     forme portée par la raison, une date TDFN en reçu rendrait l'accesseur vrai, et l'étape 1 de 85-5 (repli d'une vente
     non codée) avertirait `origin_not_coded` — « la diminution ne se compte pas au 235 » — pour une année que le
     décompte effectif ne concerne pas. Tout site qui juge « assujetti en méthode effective » lit cet accesseur, jamais
     un `match` sur `Servi | NonServi(Received)` écrit à la main (à transmettre à 85-5, AC-1 étape 1) ;
   - **Forme du verdict servi** : un champ `Servi { tdfn: bool }` est écarté ; 85-4a (AC-8) prévoit déjà la **variante
     distincte** (`ServiParTdfn`, ancien nom `ServiAuTauxNet`) et 86-4a la retient, parce qu'un site qui filtre `Servi { .. }` prendrait la TDFN pour l'effective
     sans rougir, alors qu'une variante neuve rougit dans tout `match` exhaustif (C-4a-7) ;
   - `est_servi()` reste vrai pour `Servi` **et** `ServiParTdfn` (un document « servi » est codé) ; **chaque site
     fait un `match` exhaustif** sur la fonction (aucun `_ =>`), si bien que la variante neuve rougit à la compilation
     partout où l'Epic 85 a décidé de la branche — facture (générateur codé, paramètre `EcritureTva::Tdfn`, T2),
     avoir et solde (AC-12 à AC-15), facture fournisseur (AC-16 à AC-18) ;
   - **`VAT_CODE_REQUIRED`** : pour une **vente**, exigé en `Servi` **et** en `ServiParTdfn` (AC-8) ; pour un
     **achat**, exigé en `Servi` seulement (AC-17).
   - **Sites à convertir, relevés au code du 2026-12-17** (chacun est un `match` exhaustif sans bras `_` : la variante neuve les
     fait tous rougir, aucun n'est à deviner) : `ServiceDocumentsCodes::est_servi` et `est_assujetti_en_methode_effective`
     (`vat_lines_documents.rs:173`, `:183`, ce dernier avec un `match` interne sur `RaisonNonServi`, `:186-189`) ;
     `forme_ecriture_achat` (`purchase.rs:241`) puis, par `FormeEcritureAchat`, `parts_de_ligne` (`purchase.rs:385`),
     `comptes_de_tva_ecrits` (`:434`) et `controler_achat` (`:456`) ; `avertissement_document_non_code`
     (`sale_documents_vat.rs:158`) ; l'`exige` de `VAT_CODE_REQUIRED` côté vente (`sale_documents_vat.rs:655`) et côté achat
     (`supplier_documents_vat.rs:542`) ; `ecrit_une_tva_codee` (`invoices.rs:2875`) et le choix du générateur
     (`invoices.rs:2986`) ; le champ `service` de `ValidationTvaAchat` (`supplier_documents_vat.rs:441`) et
     `supplier_documents_vat.rs:172` ; `forme_ecriture_achat(tva.service)` de la validation (`supplier_invoices.rs:2696`) et son `match`
     exhaustif sur la forme (`:2832-2847`, avertissement de l'écriture actuelle) ; **`parts_des_lignes` (`supplier_invoices.rs:4244-4262`,
     lue par la saisie, `:1270`, et par la vue, `:4388`), qui n'est PAS un `match` exhaustif et que le compilateur ne signalera donc pas** :
     son raccourci « une pièce sans aucun code a les parts de l'écriture actuelle quel que soit le verdict » est faux à une date en TDFN
     (la pièce sans code y est admise, AC-17 : elle afficherait un impôt préalable déductible que la validation n'écrit pas) — le
     raccourci tombe : le statut se lit **toujours** (lecture ordinaire), et une pièce sans code garde les parts de l'écriture actuelle sauf au
     verdict `ServiParTdfn` (AC-16) ;
     `avertissement_annee_non_servie` et `etape_service` (`diminutions_tva.rs:81`, `:165`) ;
     les tests qui nomment `RaisonNonServi::FlatRate` (`diminutions_tva.rs:565`), `RaisonNonServi::NetTaxRate` ou `Received`
     (`kesh-core/tests/achat_vecteurs.rs:603`, `:629-630`) ou le tableau
     `service_documents_codes_par_statut_methode_et_mode` (`vat_lines_documents_tests.rs:479`), et les tests de bout en bout qui
     assertent `reason: "net_tax_rate"` / `"flat_rate"` (`diminutions_codees_e2e.rs:581-586`,
     `supplier_invoice_vat_codes_e2e.rs:1322`, `:1355`) : **à adapter à `received`** (C-4a-1, AC-23).
   Date non assujettie : `NonAssujetti`, comportement de l'Epic 85 (lignes sans TVA, codes imposables refusés).
   Méthode effective : `Servi`, Epic 85. **Reçu** (avec ou sans TDFN) : `NonServi(Received)`, branche de l'Epic 85
   (`VAT_DOCUMENT_NOT_CODED`, écriture d'avant), inchangée jusqu'à l'Epic 87. La date jugée est celle du document :
   facture `invoices.date`, avoir `credit_notes.date`, solde `settled_on`, facture fournisseur `invoice_date`. **Pour un
   avoir ou un solde, la date ne suffit pas** : la forme de l'écriture de la vente compte aussi (AC-13).
3. **AC-3 — Ce que la branche écrit** (pour les quatre écritures ci-dessous) : **exactement** les lignes codées que
   l'Epic 85 écrirait en méthode effective, à trois différences près, et à aucune autre :
   (a) **aucune ligne en rôle `tax`** (ni TVA due, ni impôt préalable, ni ligne de TVA seule à base déclarée), et
   aucun compte désigné de TVA dans les rôles écrits (`GeneratedLines.roles` sans `VatPayable` ni `VatRecoverable` :
   la garde `check_written` ne réclame donc pas un compte de TVA que l'écriture n'écrit pas) ;
   (b) chaque ligne de base reçoit la **TVA légale** de sa part (AC-5), si bien que son montant est **TVA comprise** ;
   (c) les codes sont ceux valides pour la méthode de la date (proposition, AC-9), contrôlés par `create_in_tx`
   (rangs 1 à 10, `vat_lines.rs`) comme toute ligne codée. La créance (ou la dette fournisseur), la ligne d'arrondi
   aux 5 centimes et leur **position** (créance première ligne au débit, arrondi dernière ligne :
   `poser_l_arrondi`, `invoices.rs:2352`) sont **identiques** à celles de la méthode effective : un client paie le même montant.
4. **AC-4 — Groupes et lignes de base.** Comme l'Epic 85 (`assembler_vente_codee`, `vat_lines_documents.rs:376`) : une ligne de
   base par (compte, code) — **par ligne chiffrée en `per_line`** (C-4a-25 de 85-4a), triée par `(compte, code, position)` — ;
   chaque code a son groupe (`vat_group` ≥ 1, un groupe par code, numérotés par code croissant, `groupes_des_codes`) :
   aucun groupe à deux codes (rang 9), aucune ligne de TVA sans base (rang 10, sans objet).

### Le montant TVA comprise — une variante de l'assembleur, sans seconde répartition

5. **AC-5 — `assembler_vente_tdfn`.** `assembler_vente_codee(pied, lignes, compte_tva)` (`kesh-core`,
   `vat_lines_documents.rs:376`) lit **déjà** le `Pied` de 85-3 par part **(compte, code)** — `TauxPied.par_code[]`,
   `CodePied { compte_id, code_id, net, tva }` (`pied.rs:88-102`) — où `tva` est la part de la TVA du taux **déjà répartie**
   entre les parts : somme des TVA de ligne en `per_line` (`line_vat_amount`, `vat.rs:40`, DC7), répartition au plus fort
   reste en `per_rate` (85-3 AC-4). 86-4a y ajoute **une seconde assemblée** du même module, de même entrée et de même tri
   (`assembler_vente_tdfn` ; nom à confirmer à l'étape 0), appelée **par la seule validation d'une facture** (l'avoir et le
   solde relisent l'écriture de la vente, AC-12 et AC-14 ; la facture fournisseur lit les totaux de 85-7a, AC-16) :
   - **base d'une clé (compte, code) = Σ, sur les taux du pied, de `net + tva` de la part (compte, code)** ; aucune ligne de
     TVA et aucun `compte_tva` en paramètre ; mêmes clés, même tri, même groupe par code que l'assembleur de l'Epic 85 ;
   - **`per_line`** : l'assembleur de l'Epic 85 écrit une base par ligne chiffrée à partir de `LigneDeVenteCodee`
     (`position`, `compte_id`, `code_id`, `montant` : `vat_lines_documents.rs:347`), sans TVA ; la variante TDFN garde cette
     forme et **ajoute à `LigneDeVenteCodee` le champ `tva`** : la TVA arrondie **de la ligne**, que l'appelant
     (`generate_coded_invoice_journal_lines`, `invoices.rs:2407-2423`, qui construit déjà ces lignes) calcule par
     `line_vat_amount(l.line_total, l.vat_rate)` (`vat.rs:40`), **la fonction même que le pied somme en `PerLine`**
     (`pied.rs:384`, dans `pied_des_lignes_net`) — le pied ne garde aucune TVA de ligne (`CodePied` agrège par (compte, code)) : la « lire au pied » est
     impossible, et la retrouver en répartissant `CodePied.tva` entre les lignes serait la seconde répartition qu'interdit
     C-4a-10. Garde : pour chaque clé (compte, code), Σ des `tva` de ses lignes = `CodePied.tva` de la part (égalité
     exacte en `PerLine`), sinon `Err` → `DbError::Invariant`. Base de ligne = `montant + tva` ; une ligne `gross` (88-3a1)
     prend sa TVA de `vat_from_gross`, la fonction que le pied emploie pour elle ;
   - **aucune fonction de répartition n'est écrite ni appelée ici** (C-4a-10, qui remplace la fonction `ventiler_tva_comprise` de la
     rédaction d'origine) : cette fonction reprenait la TVA d'un code et la répartissait **une seconde fois** entre ses comptes
     par `repartir_au_plus_fort_reste`, alors que `par_code` est déjà par (compte, code) ; une seconde répartition pouvait déplacer un
     centime d'un compte à l'autre par rapport à ce que le pied, le PDF et l'avoir (qui relit l'écriture) impriment.
     `repartir_au_plus_fort_reste` (`pied.rs:261`, `total` au centime et parts exactes fournies par l'appelant,
     `Result<Vec<(K, Decimal)>, RefusPied>`) n'est appelée par 86-4a qu'au solde (AC-14) ; son `Err(RepartitionIncoherente)` y
     est un défaut de construction → `DbError::Invariant` (500, `tracing::error!`), jamais un `unwrap` ni un repli silencieux ;
   - **invariant** (les deux règles) : Σ des bases de toutes les clés = `Pied.brut` (avant l'arrondi aux 5 centimes) = débit de
     créance − écart d'arrondi ; Σ des clés d'un code = HT du code + Σ des `CodePied.tva` de ses parts. Aucun second calcul du
     brut : la fonction lit le pied, elle ne le recalcule pas ;
   - branche `gross` (prix saisis TTC, 88-3a1) : la TVA comprise d'une ligne `gross` est son brut tel que le pied le rend ;
     tant que `gross` est refusé (`PRICE_TYPE_NOT_SERVED`, Epic 85 C-0-7), la branche est déclarée et testée par le seul cas
     `net` (Dépendances).
6. **AC-6 — Taux légal.** Le taux légal d'une ligne est celui de la **catégorie du code** à la date du document
   (`vat_rates`, juridiction du code, Epic 81 ; Q-0-1), jamais un taux saisi ni celui de l'article ; un code sans
   catégorie (exportation, exclue, exonérée, hors champ) a une TVA légale nulle : sa base TVA comprise = son HT. La
   colonne `vat_rate` des lignes de document reste l'**instantané** recalculé depuis le code (Epic 85, principe 2 ;
   85-4a AC-5, avertissement `VAT_RATE_FROM_CODE`) : **c'est elle que le pied (85-3) lit**, 86-4a ne relit aucun taux.
   Catégorie **sans taux** à la date (85-4a C-4a-6) : la ligne garde le taux qu'elle porte, avec l'avertissement
   `VAT_RATE_MISSING_AT_DATE` de l'Epic 85 (rendu tel quel) ; le pied, donc l'écriture, s'en servent sans règle de plus.
   **Jamais le taux net** : en TDFN, le `vat_rate` d'une ligne de document est le taux légal de la catégorie, non le
   taux net de l'activité (`vat_net_rates`), que 86-4a ne lit pas pour un document (encadré en tête ; test 28,
   mutation 28).

### Facture client

7. **AC-7 — Validation.** `invoices::validate_invoice` (`repositories/invoices.rs:2570`) d'une facture datée d'une
   année en TDFN (AC-2) écrit : débit créance (brut, arrondi compris), crédit de chaque (compte de produit, code)
   au montant TVA comprise (AC-5), ligne d'arrondi s'il y a lieu — **aucune ligne de TVA due**. Le total de la
   facture, son reste dû, sa QR-facture et son PDF sont **identiques** à ceux de la même facture en méthode effective
      (test de parité). **Deux sites de `validate_invoice` lisent le verdict** : l'étape (2 sexies), où `ecrit_une_tva_codee`
   (`invoices.rs:2875`) vaut `false` pour `ServiParTdfn` (aucun compte de TVA due à contrôler : test 9), et le choix du
   générateur (`invoices.rs:2986`) : `generate_coded_invoice_journal_lines` (`:2383`) reçoit le paramètre `EcritureTva`
   (C-4-1) ; `Tdfn` n'insère ni `VatPayable` dans `roles` ni compte de TVA, et appelle l'assembleur de l'AC-5.

8. **AC-8 — Ligne sans code refusée.** À la validation d'une facture datée d'une année en TDFN, toute ligne
   chiffrée sans code est refusée `400 VAT_CODE_REQUIRED` (refus de l'Epic 85, même forme, même `details` :
   `lines: [ { position, proposedVatCodeId, proposedSource } ]`, 85-4a AC-7) : une ligne sans code d'activité ne
   compterait à aucune activité du décompte (certitude ; C-4-4). Le refus est jugé par `service_documents_codes`
   (AC-2 : `Servi` ou `ServiParTdfn`), à **l'endroit** où l'Epic 85 le juge (étape 2 quinquies de la validation :
   `sale_documents_vat::controler_validation`, `exige`, `sale_documents_vat.rs:655`) :
   aucune condition recopiée. Le brouillon reste libre.
9. **AC-9 — Proposition du code d'activité : déjà livrée par l'Epic 85, 86-4a la teste.** Sur une ligne de facture (et sur
   la ligne d'article), le code proposé suit l'ordre de l'Epic 85 (saisi → article → défaut du compte de produit) **avec
   l'équivalence de méthode à chaque rang autre que « saisi »** : un code d'article ou de compte non valide pour la méthode de la
   date est remplacé par son équivalent actif et valide pour cette méthode (`vat_code_equivalences`), sinon aucun code n'est
   proposé. **Constat de la reprise du 2026-12-17** : 85-4a a étendu elle-même l'équivalence au rang « article »
   (`proposer_code`, `vat_lines.rs:296-327` ; `EntreeProposition.equivalences_article`, `:240`, lu par `vat_lines.rs:527-541` ;
   `equivalent_pour_la_methode`, `vat_lines_documents.rs:111`, **une seule recherche** pour les deux rangs ; registre de
   l'Epic 85 C-0-15, point E86-21 intégré) : la rédaction d'origine, qui « changeait » 85-4a C-4a-9, est **sans objet** (C-4a-2
   amendé). 86-4a **n'écrit aucune règle de proposition** ; elle teste le résultat en TDFN et au forfait (test 6) : un article au
   code de vente réduit propose l'équivalent réduit, non le défaut du compte au taux normal ; la provenance d'un code d'article
   traduit reste `article` (`SourceProposition::Article`, `:324`), celle du compte traduit `equivalence`. Le filtre
   `offert_a_la_methode` (85-8a2, `vat_lines_documents.rs:67`) ne joue qu'aux rangs « compte » et « équivalence » : il écarte le
   code « sans impôt préalable », un code d'achat, jamais un code de vente — aucun effet sur ce critère. *(L'affichage de la
   proposition dans le sélecteur est à 86-4b AC-2.)*
10. **AC-10 — Le PDF et la QR-facture affichent le taux légal.** Le PDF d'une facture TDFN montre, par ligne et au
    pied (« TVA par taux », Epic 85-3 et 85-6), le **taux légal** de la catégorie du code et la TVA légale ; aucune mention d'exonération n'est ajoutée pour un code d'activité (genre `sale`, chiffre `NULL` : les mentions de 85-6
    se lisent au genre et au chiffre, `mention_du_chiffre`, `mentions_tva.rs:76`) ; **la case d'autoliquidation (85-6b1)** ne dépend
    pas de la méthode (la règle de l'attribut `reverse_charge` vise les ventes **sans taux** aux chiffres 220 et 221, codes valides
    pour les trois méthodes) : une facture d'exportation en TDFN la propose et l'imprime comme en effective, écriture identique
    (test d'API) ; le montant de la QR-facture est le total à payer, identique à celui de la
    méthode effective. Aucun mot « TDFN » ni « taux net » n'apparaît sur le document remis au client (le taux net est
    une affaire entre l'assujetti et l'AFC). Le PDF figé (`freeze_pdf`) suit sans changement. **86-4a n'écrit aucun
    format de taux** : le taux est imprimé comme 85-6 l'imprime (décision du mainteneur du 2026-12-10, C-0-21 : en
    français « 8,1 % », virgule et espace insécable avant `%`, les autres langues selon l'Epic 85 ; aujourd'hui
    `kesh-qrbill/src/pdf.rs` écrit les taux par `format_vat_rate(&taux, i18n.langue_taux)` : colonne `:918`, pied `:1419`, formats
    complet et compact `FormatDuPied` ; conversion `Locale` → `LangueTaux` : `kesh-api/src/helpers.rs:141`) — le test lit la forme que
    85-6 fixe, jamais un littéral de cette fiche. Un seul formateur (registre **C-0-24**) : au serveur, celui de 85-4a
    (`kesh_core::accounting::vat_lines::format_vat_rate`, C-4a-23 et Q-4a-p7-1 de l'Epic 85 : dans `kesh-core`, que le PDF de
    `kesh-qrbill` peut appeler) — 86-4a n'en écrit aucun, ni clé portant le « % ».
11. **AC-11 — Taux net manquant : averti.** Une ligne dont le code d'activité n'a pas de taux net pour l'année du
    document (`vat_net_rates`) n'est **pas** refusée. Les avertissements de taux net de 86-3 (`VAT_NET_RATE_MISSING`,
    `VAT_NET_RATE_METHOD_MISMATCH`, mêmes `details` : activité, année, groupe) sont calculés **par la création
    d'écriture elle-même** (`journal_entries::create_in_tx`, `JournalEntryWithLines.vat_warnings`, déjà portés par
    l'audit `journal_entry.created`, `journal_entries.rs:1093`, 86-3 § Contexte) : 86-4a **les relit** de l'écriture
    qu'elle vient d'écrire, les rend dans la réponse de la validation et les ajoute aux détails de l'entrée d'audit du
    document (`invoice.validated`) ; elle n'appelle **aucune seconde fois** les deux fonctions de 86-3 que
    `controler_tva_in_tx` appelle déjà (86-3 AC-5 : `vat_lines::lire_taux_nets_in_tx`, puis
    `avertissements_taux_net_des_lignes`, noms recontrôlés à l'étape 0) et ne relit aucun taux net. **Même relais pour
    l'avoir et le solde de la branche en TDFN** (AC-12 et AC-14, cas (a)) : leurs lignes codées au débit portent
    le code d'activité, et un taux net manquant rend le formulaire de la période non calculable (86-5a1) ; les deux
    avertissements de taux net sont donc rendus dans le champ `warnings` de leur réponse (champ additif de 85-5 AC-1) et
    dans le `vatWarnings` de leur audit. Les avertissements base × taux de l'Epic 81 (`VAT_AMOUNT_DEVIATION`,
    `VAT_RATE_MISSING_AT_DATE`) restent **non repris** pour l'avoir et le solde (85-5 C-5-8, inchangé) ; pour la
    facture, ils suivent 85-4a AC-6 (C-4a-5). **Fonction réemployée** : `sale_documents_vat::avertissements_de_l_ecriture(avertissements, code_du_groupe, lignes)`
    (`sale_documents_vat.rs:165`, 85-4a AC-6) fait déjà cette conversion pour la facture ; elle prend des `InvoiceLine` : l'avoir
    (contre-passation **totale**, mêmes lignes) et le solde (facture soldée) lui passent **les lignes de la facture**, sans
    seconde fonction. 85-5 ne relaie pas `je.vat_warnings` (`credit_notes.rs:1156`, C-5-8) : 86-4a y relaie **les deux seuls
    avertissements de taux net**. **Le rang de ligne** (C-4a-8, C-4a-9) : relus de l'écriture, ces avertissements portent `line` = rang d'une ligne
    **d'écriture** (créance et arrondi compris) et `group` ; 86-4a ne rend jamais ce rang tel quel. Elle remplace ce
    `line` par la **position dans le document** (1-based) de la **première ligne chiffrée dont le code est celui du
    groupe** (la règle de 85-4a AC-6 : `group` → code → positions des lignes chiffrées, la plus petite ; une seule règle,
    réemployée, jamais réécrite), dans le tableau `warnings` et dans le `vatWarnings` de l'audit : **facture** — ses
    lignes ; **avoir** — les lignes de l'avoir (elles héritent du code de la ligne de facture, 85-5 AC-1) ; **solde** —
    qui n'a aucune ligne, la **facture soldée** (ses lignes chiffrées de ce code, relues dans la transaction du solde,
    sous les verrous déjà posés : aucune lecture verrouillante neuve). `line` est donc **présent pour les trois
    documents** ; **aucun champ neuf** (pas de `documentLine` : registre **C-0-25**, l'enveloppe de 85-4a AC-6 reste
    seule). `group`, `activityId` et `year` sont gardés. C'est ce `line` que l'écran de 86-4b (AC-4 (i), C-4b-7) recopie
    tel quel, sans reconstruire de correspondance. Aucune action
    d'audit neuve.

### Avoir

12. **AC-12 — Contre-passation codée en TDFN.** `credit_notes::create_credit_note`
    (`repositories/credit_notes.rs:519`) d'un avoir daté d'une année en TDFN (AC-2) **dont la vente est elle-même
    en TDFN** (AC-13) écrit le **miroir ligne par ligne** de l'écriture de la facture (85-5 AC-2) : crédit créance,
    **débit** de chaque ligne de base de la vente — compte, code, groupe et **montant TVA comprise relus sur
    l'écriture de la vente, jamais recalculés** —, arrondi (la ligne d'arrondi lue sur la vente, inversée par le miroir), **aucune ligne de TVA
    due** ; les lignes d'avoir héritent du code, du taux, du type et de la règle d'arrondi de la ligne de facture
    (85-5 AC-1). Pour une facture et son avoir tous deux en TDFN, les deux écritures s'annulent **compte par compte
    et code par code** (patron du test `contre_passation_cancels_invoice_entry_account_by_account`,
    `credit_notes.rs:1549`). **Ordre à changer dans `create_credit_note`** : aujourd'hui `sale_vat_lines(…)?` (`credit_notes.rs:697`) s'exécute **avant**
    la lecture des lignes de la vente (`sale_entry_lines`, `:712`) et son `SaleVatNotFound` remonte tout de suite (au solde, il est avalé
    jusqu'à ce que la décision exige le repli, `invoice_settlements_write.rs:882-893`) ; sans réordonnancement, tout avoir d'une vente en
    TDFN rend `409` avant la décision. 86-4a **lit les lignes de la vente d'abord**, en déduit la forme (AC-13) et passe
    un `expected` vide quand elle est en TDFN. **Les deux refus de l'Epic 85 ne se lèvent pas** : (i) 85-1 relit la TVA de la vente avec
    un `expected` que l'appelant calcule depuis les lignes de la facture à leur taux légal (85-1 AC-1 et AC-4), non vide
    pour une vente en TDFN qui n'a **aucune** ligne de TVA, ce qui rendrait `409 SALE_VAT_NOT_FOUND` à tout avoir
    et tout solde ; l'appelant passe donc à `sale_vat_lines` un `expected` **vide** quand la vente est en TDFN
    (AC-13), et la lecture ne rend alors aucune ligne et n'exige rien ; (ii) le **recoupement** du miroir de 85-5
    (`miroir_de_la_vente`, `credit_notes.rs:374`, clause (iii) : bases par compte = lignes de la facture, et clause (i) ; AC-3 : « le total des bases au débit par compte égale le total des lignes de la facture par compte », sinon `409
    SALE_VAT_NOT_FOUND`) compare des bases HT : une base en TDFN est TVA comprise et ne l'égale jamais dès que la
    TVA légale n'est pas nulle. Dans la branche en TDFN, le recoupement devient : **Σ des bases lues = débit de
    créance de la vente − son arrondi** (`Pied.brut` figé dans l'écriture) **et** total au débit = total au crédit ;
    sinon le même `409 SALE_VAT_NOT_FOUND`, rien d'écrit. Aucun recalcul du pied ni de l'assembleur de l'AC-5 pour
    ce contrôle.
13. **AC-13 — La forme de la vente décide, pas seulement la date.** La forme se lit **sur l'écriture de la vente**
    (gelée, comme la créance et l'arrondi ; jamais sur les lignes de la facture), **par le lecteur unique des lignes
    de l'écriture de vente de 85-5** (`invoice_settlements::sale_entry_lines`, AC-3 : compte, débit, crédit, code, rôle,
    groupe, lu par `jel.id`, scopé par `je.company_id`, aucun verrou) — 86-4a n'écrit **aucune seconde lecture** — et
    **au-dessus** du prédicat `ecriture_de_vente_codee` de 85-5 (« au moins une ligne porte un attribut `vat` ») ; le
    code d'activité d'une ligne se lit par `vat_codes.activity_id` du code lu (même société). La forme est **« TDFN
     »** si l'écriture porte au moins une ligne de base codée (`journal_entry_lines.vat_code_id` non NULL) et
    **aucune** ligne de TVA (rôle `tax`, ni `tax_deferred` que l'Epic 87 ajoute : le lecteur de 85-5 rend le rôle sous
    un type extensible) ; sinon elle est **à TVA séparée** (écriture codée avec TVA de l'Epic 85, écriture non codée d'avant,
    et **toute facture validée dans une année en TDFN avant le déploiement de 86-4a**, par la branche
    `VAT_DOCUMENT_NOT_CODED` de l'Epic 85). Une vente codée **sans aucune TVA** (exportation, exonérée : codes valides
    pour les trois méthodes) a la forme TDFN quelle que soit la méthode de sa date : ses deux formes coïncident,
    son miroir codé contre-passe tout. Trois cas, et trois seulement :
    - **(a) date en TDFN, vente en TDFN** : branche en TDFN (AC-12, AC-14), codes recopiés, contrôlés par
      `create_in_tx` ;
    - **(b) date en TDFN, vente à TVA séparée** : écriture de repli de l'Epic 85 (85-5 AC-4 : contre-passation
      **sans code**, la TVA de la vente relue par 85-1 et débitée) ;
    - **(c) date hors de la branche TDFN (méthode effective, non assujettie, ou reçu, même en TDFN), vente en TDFN portant au moins un code
      d'activité** (`vat_codes.activity_id` non NULL, 86-1a) : l'Epic 85 ne sait pas l'écrire — son miroir recopierait
      des codes d'activité refusés hors TDFN (rang 4), et son repli recalculerait une TVA que la vente n'a jamais
      créditée (débit sans origine, ou `409 SALE_VAT_NOT_FOUND`). 86-4a l'écrit : **miroir des lignes de base de la
      vente, codes retirés** (montants TVA comprise relus), aucune ligne de TVA, `expected` vide pour 85-1, recoupement
      de l'AC-12 (ii) ; pour un solde, AC-15. Une vente en TDFN **sans** code d'activité (sans TVA) suit, hors de la branche
      TDFN, l'écriture ordinaire de l'Epic 85 (miroir codé), sans avertissement.
    **Où 86-4a s'insère dans la décision de 85-5** (C-4a-6 ; relu au code le 2026-12-17). La décision est
    `diminutions_tva::decider_codage_diminution` (`diminutions_tva.rs`) : une suite de fonctions pures `Etape = fn(&ContexteDecision) ->
    Suite` (`ETAPES: [Etape; 2]` = `etape_origine`, `etape_service`), puis l'étape 4 (codes d'achat, contrôles de l'Epic 81, jugement du
    gel `juger_gel_version_codee`). 85-5 y a prévu l'étape 0 **en tête de la suite** (« `[etape_0, etape_origine, etape_service]` »)
    et le jugement du gel appelable seul. Pris tel quel, le cas (c) n'est **jamais atteint** (une date non assujettie ou en reçu sort
    à `etape_service`, une date effective sort à l'étape 4 en `code_unusable`, vers le repli qui recalcule une TVA que la vente n'a
    jamais créditée) et le cas (b2) n'a pas la bonne raison. 86-4a ajoute donc :
    - **une étape 0** (`ETAPES: [Etape; 3]`), fonction pure ; elle lit dans `ContexteDecision` **un** champ neuf, posé par
      l'appelant avant l'appel (le verdict de la date se tire du `statut` déjà présent) — **la forme de la vente** (`FormeVente { Tdfn { avec_code_d_activite }, TvaSeparee }`,
      calculée par **une seule fonction async** `forme_de_la_vente(tx, company_id, &lignes_vente)` qui lit les lignes par
      `sale_entry_lines` (déjà lues une fois) et `vat_codes.activity_id` des codes de base, et que lit aussi AC-22) ;
    - **une variante de `Suite`** et **une variante de `DecisionDiminution`** pour le cas (c) (« miroir de bases sans code, sans ligne de
      TVA », avertissement `sale_method_differs` **facultatif** : aucun à une date non assujettie, `received` en reçu, C-4a-13 ; le cas (a) rend `Suite::Continuer` et aboutit à `Coder` par
      l'étape 4 — `etape_origine` continue (vente codée), `etape_service` gagne le bras `ServiParTdfn => Continuer` ; le cas (b)
      rend `Replier` avec l'avertissement `sale_method_differs` et **`juger_le_gel: ecriture_de_vente_codee(lignes_vente)`** — vrai
      en (b1), vente codée à TVA séparée, dont la version codée existe ; **faux en (b2)**, vente non codée : l'avoir n'a alors aucune
      version codée, et la demander rend `DbError::Invariant` (« version codée demandée pour une vente non codée »,
      `credit_notes.rs:957-960`), soit un `500` à tout avoir d'une facture validée en TDFN avant 86-4a ; l'étape 1 de 85-5 replie
      ce même cas avec `juger_le_gel: false`, et `create_in_tx` juge le repli non codé comme toute écriture non codée) : les `match` exhaustifs de `credit_notes.rs:1010` et `invoice_settlements_write.rs:991` rougissent, voulu
      (C-5-15) ;
    - la règle de l'étape : **vente en TDFN à code d'activité et date hors de la branche TDFN → cas (c)**, quelle que soit la raison de la
      sortie (non assujettie, effective, reçu) ; **date en TDFN (`ServiParTdfn`) → cas (a) ou (b)** selon la forme ; tout le reste
      continue à `etape_origine` et `etape_service`, inchangés ; le cas (b2), dont l'accesseur
      `est_assujetti_en_methode_effective()` est faux à une date en TDFN, ne rend ainsi jamais `origin_not_coded`.
    Gel : pour (b1), le jugement de la version codée avant repli est celui de 85-5 AC-1, inchangé ; pour (b2), aucune version
    codée n'existe, le repli non codé est jugé par `create_in_tx` ; pour (c), l'écriture est sans code et
    `create_in_tx` la juge comme toute écriture non codée (AC-20) ; pour (a), les lignes codées passent par l'étape 4 (contrôles, gel)
    puis par `create_in_tx` (AC-20). (Ces jugements sont le refus existant `VAT_PERIOD_FILED` — `juger_gel_version_codee`
    appelle `journal_entries::refuser_si_periode_tva_deposee` —, traversé tel quel, sans garantie neuve ; il deviendra un
    avertissement à l'epic de suite des périodes déposées, décision du décideur TVA du 2026-12-17.)
    En (b) et (c), l'avoir ou le solde rend l'avertissement `VAT_DOCUMENT_NOT_CODED` avec `details.reason =
    "sale_method_differs"` (`documentMethod` : méthode à la date du document — `net_tax_rate`, `flat_rate` ou `effective` —,
    `saleForm` : `"tdfn"` ou `"separate_vat"`, `invoiceId`), écrit dans les détails de l'audit de l'avoir ou du solde ; en reçu, la
    raison de l'Epic 85 pour le reçu prime (AC-2) et le cas (c) garde l'écriture de 86-4a ; **à une date non assujettie, aucun
    avertissement** (C-4a-13 : `documentMethod` n'y a pas de valeur, le statut ne porte aucune méthode, et l'Epic 85 écrit la date non assujettie
    « sans avertissement », son C-0-4 — la diminution ne se compte nulle part, il n'y a pas de décompte) : la variante de `DecisionDiminution`
    du cas (c) porte un avertissement **facultatif**. **Aucune traduction par l'équivalence,
    aucun refus** : une écriture qui ne contre-passerait pas la TVA de la vente (une vente à TVA séparée contre-passée
    sans ligne de TVA laisserait le compte de TVA due crédité ; une vente en TDFN contre-passée avec une ligne de
    TVA débiterait un compte jamais crédité) est la seule erreur que ce choix évite. La diminution n'est alors pas
    comptée au décompte de sa date : le recodage (Epic 82 ; transitions de méthode : ex-86-8, Epic 87) la reprend.
    Q-4-2 (règle à confirmer).

### Soldes (escompte, perte)

14. **AC-14 — Ventilation par code, sans TVA séparée.** `invoice_settlements_write::write_off_invoice`
    (`repositories/invoice_settlements_write.rs:624`) d'un solde daté d'une année en TDFN **dont la vente est en
    TDFN** (AC-13), pour une nature qui corrige la TVA (`SettlementWriteOffNature::corrects_vat`,
    `entities/invoice_settlement.rs:162` : escompte, perte) : le montant soldé est réparti entre les **codes** de la
    vente au prorata de leur montant TVA comprise **relu sur les lignes de base de l'écriture de la vente** (somme par
    code ; **`repartir_au_plus_fort_reste`** de 85-3, la même qu'AC-5, parts exactes `montant × brut_du_code ÷ Σ
    bruts`, au centime — et non `write_off_vat_shares` de 85-5 AC-5, dont les parts portent base et TVA séparées et
    laissent le reliquat au compte de la nature : ici il n'y a ni TVA ni reliquat, C-4a-4), une ligne de **débit** par code sur
    le compte de la nature, codée en rôle `base` avec le code d'activité de la vente (Q-0-2), **aucune ligne de TVA
    due** ; `write_off_vat` (C-4-7) reste le tableau vide `[]` de la forme v1 (celui d'un solde sans correction de TVA
    aujourd'hui), lisible par `parse_write_off_vat` ; la forme v2 de 85-5 n'est **pas**
    écrite. Frais bancaires et reste d'arrondi : inchangés (non codés). Σ des lignes de nature = montant soldé.
    **Compte de nature de type charge** (le rang 8 de `controler_lignes` (`vat_lines.rs:673`, `SaleCodeOnExpenseDebit`) refuse un code de vente au débit d'une
    charge ; 85-5 C-5-1 ne code pas la ligne de nature pour cette raison) : la ligne de nature s'écrit **sans code**, le
    solde **n'est pas refusé**, et l'avertissement `VAT_DOCUMENT_NOT_CODED` rend `details.reason =
    "expense_nature_account"` (C-4-11) ; la diminution n'est alors pas comptée au décompte (recodage).
15. **AC-15 — Forme de la vente et date du solde** : même règle que l'AC-13 sur la date du solde (`settled_on`) :
    cas (a), branche en TDFN (AC-14) ; cas (b), l'écriture de repli de 85-5 et `VAT_DOCUMENT_NOT_CODED`
    `sale_method_differs` ; cas (c) (vente en TDFN à code d'activité, date hors de la branche TDFN) : **aucune correction
    de TVA** — la ligne de nature porte le montant soldé entier, sans code, `write_off_vat` = `[]` (forme v1, C-4-7),
    aucune lecture de `sale_vat_lines` exigée (`expected` vide), avec `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` (sauf à une date non
    assujettie : aucun avertissement, AC-13, C-4a-13) ;
    jamais la ventilation par taux de 85-5, qui débiterait une TVA que la vente n'a pas créditée.

### Facture fournisseur

16. **AC-16 — Aucun impôt préalable.** `supplier_invoices::validate_in_tx` (`repositories/supplier_invoices.rs:2444`)
    d'une facture fournisseur datée d'une année en TDFN écrit : débit de chaque ligne de charge au montant **brut**
    de la ligne tel que la fonction des totaux de 85-7a le rend (`(net, tva, brut)` par ligne, **seule définition** :
    elle prend déjà en compte `pricesIncludeVat` — `line_total` est le brut quand il vaut `true` — et la TVA facturée
    saisie `vat_amount` (85-7a AC-2), sinon la TVA attendue ; 86-4a ne recalcule rien ; c'est aussi ce `(net, tva,
    brut)` par ligne que l'écran de 86-4b, AC-7, lit), crédit créanciers inchangé,
    **aucune ligne d'impôt préalable**, aucune part non déductible scindée (tout est charge). **Invariant** : le crédit
    aux créanciers est identique à celui de la même pièce en méthode effective (test de parité, pièce HT et pièce TTC).
    La TVA facturée saisie reste **informative** : elle est gardée sur la ligne, elle entre dans le montant de la
    charge, elle ne crée aucune ligne de TVA ; l'avertissement d'écart de l'Epic 85 (`VAT_AMOUNT_DEVIATION`) reste tel
    qu'il est. **Mécanisme** (relu au code) : le générateur de l'achat est l'assembleur pur
    `purchase::assembler_ecriture_achat` (`purchase.rs:512`) piloté par `FormeEcritureAchat` (`Codee`, `Actuelle(raison)`) ; 86-4a
    ajoute **une forme `Tdfn`** que `forme_ecriture_achat` rend pour `ServiParTdfn` : `parts_de_ligne` (`purchase.rs:385`,
    **seule définition** des parts) y pose `deductible = 0` et `non_deductible = tva` pour toute forme de ligne (la charge est alors
    `net + non_deductible` = le brut), `impot_acquisition = 0` ; `comptes_de_tva_ecrits` rend `(false, false)` ; `controler_achat`
    (`purchase.rs:456`) ne juge aucun compte de TVA ; `roles` n'inclut ni `ImpotPrealable` ni `TvaDue` (test 19, mutation 9 : aucun
    compte désigné requis). **La réponse suit l'écriture** : `parts_des_lignes` (`supplier_invoices.rs:4244`), qui alimente le champ `parts` de la
    saisie et de la vue (le `(net, tva, brut)` que lit 86-4b AC-7), lit **toujours** le statut à la date de la pièce, **même sans aucun code**
    (aujourd'hui elle ne le lit que si une ligne porte un code et rend, sinon, les parts de l'écriture actuelle ; `parts_de_ligne` ignore la
    raison d'`Actuelle(_)`, si bien que seul le verdict `ServiParTdfn` change les parts d'une pièce sans code) ;
    `FormeEcritureAchat::Tdfn` y vaut pour une ligne avec ou sans code (le bras `(Codee, None)` ne l'atteint pas). Aucun cinquième
    générateur.
17. **AC-17 — Codes d'une ligne fournisseur.** Une ligne fournisseur peut rester **sans code** à une date en TDFN
     (aucun `VAT_CODE_REQUIRED` côté achat : aucun impôt préalable à compter ; C-4-4). Une ligne qui porte un code
    l'écrit sur la ligne de charge en rôle `base` (code d'acquisition compris, valide pour les trois méthodes, 86-3
    AC-3.4 : la ligne s'écrit sans ligne de TVA ; l'impôt sur les acquisitions se compte au formulaire, au taux légal de
    la date, sur la base de cette ligne : 86-5a1 et 86-3 Q-3-2 ; Q-4-5 tranchée) et passe les contrôles de `create_in_tx` : un code d'impôt préalable non valide pour la méthode
    est refusé `400 VAT_CODE_NOT_VALID_FOR_METHOD` (rang 4, existant ; certitude : la ligne ne peut pas être écrite
    avec ce code), la ligne nommée. La proposition ne propose pas un code d'impôt préalable non valide pour la
    méthode, ni le code **sans impôt préalable** hors méthode effective (`offert_a_la_methode`, 85-8a2 AC-6, rangs « compte » et
    « équivalence » de `proposer_code`, avec ou sans genre de document) : en TDFN une ligne fournisseur n'a donc le plus souvent
    **aucune proposition**, ce qui est voulu (aucun code requis). **SANSIP** (code sans impôt préalable, valide pour les trois
    méthodes, `est_sans_impot_prealable`, `vat_lines_documents.rs:307`) : choisi à la main en TDFN il est admis, et l'existant
    `SUPPLIER_LINE_VAT_NOT_ALLOWED` (`refuser_une_tva_sans_impot_prealable`, `supplier_documents_vat.rs:118`, TVA facturée saisie
    supérieure à zéro sous ce code) **reste jugé** : 86-4a ne le lève pas (C-4a-11 ; l'utilisateur laisse la ligne sans code ou
    sans TVA saisie). Le refus `VAT_CODE_REQUIRED` d'une ligne d'achat sans code reste celui de 85-7a, jugé par
    `service_documents_codes` en `Servi` seulement (AC-2) : en `ServiParTdfn` il ne s'applique pas.
18. **AC-18 — Ligne de TVA seule** (TVA d'importation, `declared_base_amount`, Epic 85-7a) : à une date en TDFN,
    elle s'écrit comme une **charge** sans code, sur le compte de charge de la ligne (obligatoire, de type charge,
    imputable : 85-7a AC-9), pour le montant de TVA payé (`line_total`, qui est son brut pour la fonction des totaux de
    85-7a : AC-16 la couvre) ; elle n'exige **aucun** code, et un code d'impôt préalable posé sur elle est refusé comme
    à l'AC-17 (rang 4), les refus de genre de 85-7a (`SUPPLIER_LINE_VAT_CODE_KIND`) restant ceux de l'Epic 85
    (non déductible : « die Ermittlung der Vorsteuer entfällt », `droit-tva.md` § 1 ; le cas particulier de
    l'importation n'y est pas traité, Q-4-5). Pièce importée (`imported_supplier_invoices`) : la complétion crée un
    brouillon (`create_draft_in_tx_with_policy`, `supplier_invoices.rs:1179`) puis passe par la même
    validation — aucun chemin propre.

### Transverses

19. **AC-19 — Inventaire clos des écritures de document** (Dev Notes, « Inventaire de l'AC-19 ») : un test de garde
    (`crates/kesh-db/tests/ecritures_de_documents_closes.rs`, lecture des sources) parcourt **tous** les fichiers de
    `crates/*/src/` (modules `#[cfg(test)]` exclus ; `journal_entries.rs`, qui les définit, exclu nommément) et relève
    tout appel des fonctions publiques ou de crate qui **écrivent** une écriture — liste close, relue au code de
    `journal_entries.rs` à l'étape 0 : `create`, `create_with_policy`, `create_in_tx`, `create_in_tx_with_policy`,
    `create_opening_in_tx`, `create_opening_entry`, `create_copying_projects_in_tx`, `reverse`,
    `reverse_at_next_fiscal_year_start`, `reverse_in_tx`, `reverse_owned_in_tx`, `reverse_at_next_fiscal_year_start_in_tx`
    —, qu'il soit préfixé (`journal_entries::`, `super::journal_entries::`) ou importé ; une fonction d'écriture neuve
    de `journal_entries.rs` hors de la liste fait elle aussi rougir le test (lecture du source : toute `fn` publique ou
    `pub(crate)` dont le nom commence par `create` ou `reverse`, **hors liste de lectures nommées** — `reversed_by`
    (`journal_entries.rs:3963`) lit une contre-passation et n'écrit rien : sans cette exclusion écrite, le test rougirait d'emblée ; `update` et `delete_*`, qui modifient ou suppriment une
    écriture existante sous le gel de l'écriture, sont **hors liste, par écrit** dans le test) ; les modules
    `#[cfg(test)]` s'écartent par appariement des accolades du `mod` qui suit l'attribut (non « jusqu'à la fin du
    fichier » : `accounts.rs` en porte deux), vérifié par un test du lecteur sur une source synthétique ; chaque fichier et son **nombre** d'appels figurent
    dans une liste **close** en dur, avec sa classe : **« branché »** (respecte la méthode à la date : validation de
    facture, avoir, solde, validation de facture fournisseur), **« sans TVA »** (règlement, paiement : ni code ni ligne
    de TVA, la méthode est sans effet), **« copie »** (contre-passation ou annulation qui recopie les attributs de
    l'écriture annulée, C-4-10 de l'Epic 81) ou **« écriture hors document »** (saisie, assistant, rapprochement,
    imports de prestataires, réévaluation, recodage, ouverture, données de démonstration : portées par les Epics 81 à
    83 et 86-3, non par 86-4a). Le test
    rougit sur un appel neuf ou un fichier neuf non classé, et sur un nombre d'appels qui change.
20. **AC-20 — Aucun chemin ne contourne le jugement de la période.** Toutes les écritures passent par `create_in_tx` (gels des Epics 84 et 88 :
    `409 VAT_PERIOD_FILED` sur une ligne codée datée d'une période déposée) ; aucun chemin neuf ne les contourne.
    Testé (test 24) : une facture, un avoir et un solde de la branche en TDFN datés d'une période déposée sont
    refusés `409 VAT_PERIOD_FILED`, rien d'écrit, aucun numéro consommé. *Ce refus est celui des Epics 84 et 88,
    traversé tel quel : 86-4a ne le retire pas, ne l'élargit pas et ne s'appuie sur lui pour aucune garantie neuve. Ce que
    l'AC garantit est le **passage par `create_in_tx`** (aucun chemin neuf ne contourne le jugement de la période), non le
    refus lui-même ; le test constate le verdict de la release. Le refus deviendra un avertissement à l'epic de suite
    des périodes déposées (décision du décideur TVA du 2026-12-17) : seul le verdict attendu du test 24 changera.*
21. **AC-21 — Les documents déjà validés ne changent pas.** Une facture, un avoir, un solde ou une facture
    fournisseur validé avant le déploiement (écriture sans code, avec ligne de TVA, branche `VAT_DOCUMENT_NOT_CODED`)
    n'est ni relu ni réécrit ; la concordance (86-5a1) et le recodage (82-3) les montrent. Aucune migration, aucune
    donnée écrite.
22. **AC-22 — Forme de la vente exposée** (ancien AC-22 (c), part serveur ; C-4-13). La réponse de la fiche d'une
    facture validée gagne le champ `saleForm` (`"tdfn"` ou `"separate_vat"`, lu sur l'écriture de la vente selon
    la règle de l'AC-13, la même fonction de lecture que l'avoir et le solde — aucune seconde règle) et le drapeau
    `saleHasActivityCode` (au moins une ligne de base de l'écriture de la vente porte un code d'activité, 86-1a) ;
    mêmes valeurs que `details.saleForm` de `sale_method_differs`. Absents d'un brouillon. Lus de la société de la
    facture. Le dialogue du solde qui s'en sert est à 86-4b (AC-3).
23. **AC-23 — Contrat et documentation.** `docs/api-external.md` : dans les sections des factures (validation), des
    avoirs, du solde du reste et du cycle d'une facture fournisseur, un paragraphe « TDFN et taux forfaitaire »
    (écriture, refus et avertissements, parité des totaux), marqué ⚠️ changement de contrat ; la liste des refus et
    avertissements gagne l'extension de `VAT_CODE_REQUIRED`, les deux raisons neuves de `VAT_DOCUMENT_NOT_CODED` **et le
    retrait des raisons `net_tax_rate` et `flat_rate`** que l'Epic 85 y documente (TDFN et taux forfaitaire en
    convenu sont servis ; en reçu la raison est `received`, AC-2)
    (avec leurs `details`) ; la réponse de la fiche d'une facture, les champs `saleForm` et `saleHasActivityCode`. **Sites du document** (relevés le
    2026-12-17, recomptés à la validation P8 par `grep -nE "net_tax_rate|flat_rate|VAT_DOCUMENT_NOT_CODED|VAT_CODE_REQUIRED"`) :
    `docs/api-external.md` lignes ~868 et ~988 (encadrés ⚠️ des factures et des pièces fournisseur : « refuse une ligne sans code » en méthode
    effective et convenu, à étendre), ~909, ~923, ~1047, ~1078 (factures, fournisseur), ~1241 (solde codé), ~1288 (avoir codé) et **~3508 (le
    tableau des refus : la ligne `VAT_CODE_REQUIRED`, dite « méthode effective »)**, à recompter à l'étape 0 ; ils énumèrent `net_tax_rate` /
    `flat_rate` / `received` comme raisons ou limitent le refus à la méthode effective. Gardes de
    `crates/kesh-api/tests/textes_coherents.rs` vertes.
24. **AC-24 — i18n : aucune clé serveur neuve (constat de la reprise du 2026-12-17).** Les raisons de `VAT_DOCUMENT_NOT_CODED`
    n'ont **aucun message serveur** : la réponse ne porte que `details.reason` ; le texte est une clé d'**écran**
    (`invoices-not-coded-<raison>`, `messages.ftl:6366-6376`), donc à 86-4b (AC-5), qui y ajoute `sale-method-differs` et
    `expense-nature-account`, retire `invoices-not-coded-net-tax-rate` et `…-flat-rate` devenues orphelines et adapte les tests qui les
    énumèrent (`frontend/src/lib/features/invoices/invoice-warnings.test.ts:133`, `:146-147`, `:294`, `:310` ;
    `frontend/src/lib/shared/i18n-keys.test.ts:1902-1903` ; `diminutions-textes.test.ts` ne les nomme pas). Le message du refus `VAT_CODE_REQUIRED`
    (`error-vat-code-required`, `messages.ftl:6323` : « un code TVA est exigé à cette date ») est **neutre quant à la méthode** :
    inchangé. Si le développement ajoute malgré tout un message serveur, il passe par `format_vat_rate` pour tout taux cité
    (C-4a-23 de 85-4a), s'écrit dans les quatre locales, et `sitesTotal` (`frontend/src/lib/shared/i18n-keys.test.ts`) se **recompte** depuis
    la source (valeur lue le 2026-12-17 : 5340 ; jamais recopiée) ; `npm run lint-i18n-ownership` vert.
25. **AC-25 — RBAC et multi-société** (ancien AC-26). Aucune route neuve ; les routes existantes gardent leurs rangs
    (valider : Comptable et Administrateur, clé `read-write`) ; le statut TVA, les codes, les équivalences et les taux
    nets lus le sont **de la société du document** (test à deux sociétés : B en TDFN, A en effective, la facture de A
    s'écrit en effective).

## Tasks / Subtasks

- [x] **T0 — Étape 0 (recontrôle)** : la branche a repris les têtes de l'Epic 84 et de l'Epic 85 (C-0-1) ; lire ce
  qu'ont livré 85-1, 85-2, 85-3, 85-4a, 85-5, 85-6, 85-7a et les sœurs 86-1a, 86-1b, 86-3 (Dépendances) ;
  citer au Change Log les lignes lues : générateurs codés de l'Epic 85 (noms, signatures), `pied`, `Pied`, `par_code`
  et la règle de la pièce, branche `VAT_DOCUMENT_NOT_CODED` (ses `details.reason`), `sale_vat_lines` et son refus
  `SALE_VAT_NOT_FOUND` (85-1), forme v1 et v2 de `write_off_vat`, fonction des totaux d'une ligne fournisseur (85-7a),
  `service_documents_codes` et ses variantes (85-4a AC-8), `repartir_au_plus_fort_reste` (85-3 AC-4),
  `sale_entry_lines` et `ecriture_de_vente_codee` (85-5), la fonction de décision de 85-5 AC-1, prédicat
  `impot_au_decompte` de 86-3 (C-3-23), avertissements de taux net rendus par `create_in_tx` (86-3 :
  `lire_taux_nets_in_tx`, `avertissements_taux_net_des_lignes`, appelées par `controler_tva_in_tx`), extension de
  `proposer_code` au rang article (85-4a C-4a-9). **Récrire les commentaires de l'Epic 85 qui portent les anciens noms** (renommage A1) :
  `crates/kesh-core/src/accounting/vat_lines_documents.rs:135` (`Received { au_taux_net }` → `Received { tdfn }`), `:159` et
  `crates/kesh-core/src/accounting/purchase.rs:240` (`ServiAuTauxNet` → `ServiParTdfn`), puis greper `AuTauxNet|au_taux_net` sur
  `crates/` et `frontend/src/` : aucun reste hors ces trois sites ; les fiches 85-4a et 85-5, livrées, gardent l'ancien nom (historique). **Si l'Epic 85 traite déjà la TDFN** (C-0-3), réduire la story à ce qu'il laisse et
  l'écrire au Change Log, AC par AC. Aucune migration : `grep -rn "migrations.len()\|apply_migrations_up_to" crates/`
  sans objet.
- [x] **T1 — kesh-core, tests d'abord** (AC-1, AC-5, AC-6, AC-9)
  - [x] `VatMethod::impot_au_decompte` **réemployé** (posé par 86-3, C-3-23 ; posé ici seulement s'il manque) ;
    convertir les deux `matches!` restants (`vat_lines.rs:634`, `vat_recoding.rs:188`, comme l'AC-1).
  - [x] `service_documents_codes` : variante `ServiParTdfn`, TDFN et forfait en reçu → `NonServi(Received { tdfn:
    true })`, `NonServi(NetTaxRate|FlatRate)` retirées, `est_assujetti_en_methode_effective()` gardé exact (C-4a-7) ; chaque site de 85-4a, 85-5, 85-7a recompile sur un `match` exhaustif
    (AC-2, C-4a-1).
  - [x] `assembler_vente_tdfn` (AC-5 : base = `net + tva` de la part (compte, code) du pied, `LigneDeVenteCodee.tva` en `per_line` ;
    **aucune fonction de répartition écrite ici**, AC-14 réemploie `repartir_au_plus_fort_reste` ; `tva` d'une ligne `per_line` par
    `line_vat_amount`, garde Σ = `CodePied.tva` ; le commentaire de `repartir_au_plus_fort_reste` (`pied.rs:243`), qui nomme encore
    `ventiler_tva_comprise`, est corrigé) ; `FormeEcritureAchat::Tdfn` et ses
    `match` (`purchase.rs:241`, `:385`, `:434`), avec le test 27.
  - [x] `proposer_code` : **rien à écrire** (rang « article » déjà traduit par 85-4a, AC-9) ; test 6 seul.
- [x] **T2 — kesh-db, tests d'abord** (AC-2 à AC-4, AC-7, AC-8, AC-11 à AC-18, AC-20, AC-21 ; **nextest complète
  obligatoire**, exception `kesh-db` du `CLAUDE.md`)
  - [x] Un paramètre de méthode d'écriture (enum `EcritureTva { Effective, Tdfn }`) passé aux générateurs **codés** de l'Epic 85 — facture
  (`generate_coded_invoice_journal_lines`, `invoices.rs:2383`), avoir (miroir `miroir_de_la_vente`, `credit_notes.rs:374`, et sa variante
  TDFN), solde (`write_off_journal_lines`, `invoice_settlements.rs:429`, `VentilationDuSolde`,
  `invoice_settlements_write.rs:1137`), achat (`assembler_ecriture_achat`, `purchase.rs:512`) ; **aucun cinquième générateur** : la branche
    retire les lignes `tax`, ajoute la TVA légale aux bases (AC-5) et retire les rôles désignés de TVA.
  - [x] La fonction de décision de l'avoir et du solde de 85-5 AC-1 gagne son **étape 0** (forme de la vente, cas (a),
    (b), (c) ; AC-13, C-4a-6) ; la forme se lit par `sale_entry_lines` (85-5), jamais par une seconde lecture.
  - [x] La décision de branche (AC-2) lue **une fois** par écriture, dans la transaction, par `status_at_on`, là où
    l'Epic 85 lit déjà le statut pour sa branche `VAT_DOCUMENT_NOT_CODED` (aucune lecture ni verrou neuf).
  - [x] `VAT_CODE_REQUIRED` étendu aux ventes en TDFN (AC-8) ; avoir et solde : forme de la vente lue une fois sur
    son écriture (AC-13, cas (a) à (c)), `expected` vide pour 85-1, recoupement en TDFN (AC-12 (ii)), branche de l'Epic 85 et `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` (AC-12, AC-13, AC-15), nature
    de charge (AC-14) ; avertissements de taux net relus de l'écriture (AC-11, facture, avoir et solde).
  - [x] `parts_des_lignes` (`supplier_invoices.rs:4244`, réponse de la saisie et de la vue) : raccourci « pièce sans code » levé à une date
    en TDFN (AC-2, AC-16, test 19, mutation 27).
  - [x] Test de garde `tests/ecritures_de_documents_closes.rs` (AC-19).
- [x] **T3 — kesh-api** (AC-6 (test 28), AC-10, AC-11, AC-13 à AC-15, AC-22 à AC-25) : avertissements (`line` = position dans le document, solde compris : C-4a-9, C-0-25) dans les réponses de validation,
  d'avoir et de solde (enveloppe de l'Epic 85) ; détails d'audit ; champs `saleForm` et `saleHasActivityCode` de la
  fiche de facture (AC-22) ; **aucun message serveur neuf ni changement de `errors.rs`** (AC-24 : le message de
  `VAT_CODE_REQUIRED` est neutre quant à la méthode, les raisons n'ont que `details.reason`) ;
  `docs/api-external.md` ; tests d'intégration et PDF, dont le test 28 (ligne, pied et PDF au taux légal, jamais au
  taux net ; mutation 28).
- [x] **T4 — Gates** au dernier commit de code (Gates).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

*(Numéros d'origine de 86-4 gardés : les mutations s'y réfèrent.)*

**kesh-core** (unitaires) :
1. `impot_au_decompte_par_methode` : `Effective` faux, `NetTaxRate` et `FlatRate` vrais (test de 86-3 ; ici seulement
   s'il n'existe pas) ; **`service_documents_codes_par_statut`** (tableau statut × méthode × mode, extension du test
   de 85-4a) : TDFN et forfait convenus → `ServiParTdfn` ; TDFN et forfait **en reçu** → `NonServi(Received {
   tdfn: true })`, `code()` = `"received"` ; effective en reçu → `NonServi(Received { tdfn: false })` ;
   effective convenue → `Servi` ; non assujetti → `NonAssujetti` ; plus aucune valeur `NetTaxRate`/`FlatRate` de
   `RaisonNonServi` ; pour chaque ligne, `est_servi()` et **`est_assujetti_en_methode_effective()`** (vrai pour `Servi`
   et l'effective en reçu seulement ; faux pour `ServiParTdfn`, TDFN ou forfait en reçu, non assujetti — C-4a-7).
2. `base_tdfn_per_line_egale_le_brut` : trois lignes, deux codes, deux comptes, taux 8.1 et 2.6 ; **une base par ligne chiffrée**
   (C-4a-25 de 85-4a) = `montant + tva` de la ligne (`LigneDeVenteCodee.tva` = `line_vat_amount(line_total, vat_rate)`) ; une
   clé (compte, code) porte deux lignes dont les TVA arrondies par ligne diffèrent d'une répartition de `CodePied.tva` ; Σ des `tva` de
   la clé = `CodePied.tva` ; Σ = `Pied.brut` (le total d'une facture client est le pied, non `total_ttc_par_ligne` de `vat.rs`, réservé aux factures fournisseur).
3. `base_tdfn_per_rate_lit_le_pied` : **deux codes au même taux**, l'un sur trois comptes dont les parts HT tombent sur des
   demi-centimes ; la base de chaque (compte, code) = `net + tva` de **sa part du pied** (la TVA que 85-3 a déjà répartie : celle
   que le PDF imprime), jamais recalculée ni répartie une seconde fois ; Σ des bases = `Pied.brut` ; aucun appel à
   `repartir_au_plus_fort_reste` par l'assembleur (compteur ou structure).
4. `tva_comprise_code_sans_categorie` : TVA nulle, base = HT.
5. `repartition_du_solde_au_prorata` : 10.00 sur trois codes (1/3 chacun) → 3.34, 3.33, 3.33 ; Σ = montant ; appelle
   `repartir_au_plus_fort_reste` de 85-3 (un seul corps : le test de 86-4a vérifie les parts exactes fournies et
   le départage par clé croissante, non la fonction elle-même, testée par 85-3).
6. `proposition_article_en_tdfn` (test de **non-régression** de ce que 85-4a livre, `proposer_code`) : article `TVA` (effective) à une
   date TDFN → code d'activité équivalent, source `Article` ; **article au code de vente *réduit* : l'équivalent réduit, non le défaut
   du compte au taux normal** ; sans équivalent valide → rang sauté, défaut du compte ; code saisi : rendu tel quel ; société non
   assujettie : aucun équivalent ; année effective : code valide rendu tel quel ; et, à la date TDFN, un code « sans impôt préalable »
   n'est proposé à aucun rang (`offert_a_la_methode`). Aucun code de production n'est écrit pour ce test.

**kesh-db** (`#[sqlx::test(migrations = "./test-schema")]`, montage commun `tdfn_fixture` : société assujettie, année
`net_tax_rate` convenu, activité, taux net de l'année, code d'activité normal et réduit, équivalences ; et sa variante
`flat_rate` sur une société `Association`) :
7. `facture_tdfn_sans_ligne_de_tva` : aucune ligne `tax`, aucune ligne au compte `VatPayable` ; bases codées TVA
   comprise ; créance = brut + arrondi ; arrondi dernière ligne, créance première au débit.
8. `facture_tdfn_parite_avec_effective` : même facture validée dans une société jumelle en effective : même total,
   même créance, même reste dû (`total_ttc`, `invoices.rs:391`), même montant de QR.
9. `facture_tdfn_sans_compte_de_tva_designe` : aucun `default_vat_payable_account_id` → la validation **réussit**
   (le générateur n'exige pas un compte qu'il n'écrit pas).
10. `facture_tdfn_ligne_sans_code_refusee` : `VAT_CODE_REQUIRED`, ligne nommée, rien d'écrit ; brouillon libre.
11. `facture_tdfn_code_effective_refuse` : code `sale` valide en effective seulement, saisi → `VAT_CODE_NOT_VALID_FOR_METHOD`.
12. `facture_flat_rate_comme_tdfn` : même écriture au taux forfaitaire.
13. `facture_tdfn_recu_garde_la_branche_85` : année TDFN (et forfait) en reçu → écriture de l'Epic 85
    (`VAT_DOCUMENT_NOT_CODED`, `details.reason = "received"`, C-4a-1).
14. `facture_tdfn_taux_net_manquant_averti` : pas de `vat_net_rates` → validée, avertissement `VAT_NET_RATE_MISSING`,
    rendu dans la réponse et dans l'audit `invoice.validated` ; **avoir et solde de la branche en TDFN** (cas (a)) :
    le même avertissement dans leur `warnings` et leur `vatWarnings` ; aucun `VAT_AMOUNT_DEVIATION` ni
    `VAT_RATE_MISSING_AT_DATE` sur l'avoir et le solde (85-5 C-5-8) ; **rang de ligne** (AC-11, C-4a-8, C-4a-9) : facture de
    trois lignes sur un même compte, la **première** au code B sans taux net, les deux autres au code A d'identifiant
    inférieur → `line = 1` (position de facture ; le rang d'écriture de la base B est 3 : créance, base A, base B) ;
    une ligne au code A (position 1) puis deux au code B sans taux net (positions 2 et 3) → `line = 2` (la première
    ligne **du code**, non la première du document) ; une ligne non chiffrée (`line_total = 0`) au code B en position 1,
    la ligne chiffrée au code B en position 2 → `line = 2` ; avoir : `line` = position de la ligne d'avoir ; solde :
    `line` = position de la première ligne chiffrée de la **facture soldée** portant le code du groupe (cas à deux
    lignes, code A puis code B → `line = 2`), `group` présent ; dans aucune réponse ni aucun `vatWarnings` un champ
    `documentLine` (C-0-25).
15. `avoir_tdfn_annule_compte_par_compte_et_code_par_code` : somme des deux écritures nulle par (compte, code) ;
    aucune ligne de TVA ; arrondi recopié ; montants **relus** de l'écriture de la vente (une vente dont les montants
    ont été retouchés après coup est contre-passée telle qu'écrite).
16. `avoir_et_solde_tdfn_ne_refusent_pas_sale_vat_not_found` (85-1) : facture TDFN à taux légal non nul, aucune
    ligne de TVA dans l'écriture : l'avoir et le solde ne rendent pas `409 SALE_VAT_NOT_FOUND`, ni par la lecture de
    85-1 (`expected` vide), ni par le recoupement du miroir (AC-12 (ii) : Σ des bases TVA comprise = créance − arrondi) ;
    contre-épreuves : une vente à TVA séparée dont la ligne de TVA a été retirée après coup le rend toujours, et une
    vente en TDFN dont une base a été retouchée (Σ des bases ≠ créance − arrondi) aussi, rien d'écrit.
17. `avoir_vente_de_forme_differente` (cas de l'AC-13) : (b1) vente effective codée avec TVA, avoir daté d'une année
    en TDFN → repli de l'Epic 85 (sans code, TVA de la vente contre-passée : le compte de TVA due revient à zéro),
    `VAT_DOCUMENT_NOT_CODED` `sale_method_differs` (`saleForm = "separate_vat"`), audit ; (b2) vente validée par la
    branche de l'Epic 85 dans une année en TDFN, avoir daté de la même année → comme (b1), compte de TVA soldé ;
    (c) vente en TDFN à code d'activité, avoir daté d'une année effective → bases TVA comprise au débit **sans
    code**, aucune ligne de TVA, aucun `409`, avertissement (`saleForm = "tdfn"`) ; (a') facture TDFN d'**exportations
    seules** (code `sale` sans catégorie, valide pour les trois méthodes, aucun code d'activité), avoir daté de la même
    année → branche en TDFN, code recopié, **aucun** avertissement ; la même vente, avoir daté d'une année
    effective → miroir codé de l'Epic 85, aucun avertissement ; aucun cas ne rend `VAT_CODE_NOT_VALID_FOR_METHOD`.
18. `solde_tdfn_escompte_par_code_sans_tva` : deux codes, montant réparti au prorata TVA comprise relu de la vente,
    débit de la nature par code, aucune ligne de TVA, `write_off_vat` = `[]` (forme v1) ; frais bancaires : inchangé ;
    `solde_tdfn_nature_de_charge_sans_code` : compte de nature de type charge → solde écrit, ligne de nature sans code,
    `VAT_DOCUMENT_NOT_CODED` `expense_nature_account` ; `solde_vente_de_forme_differente` (cas du test 17 ; en (c) :
    ligne de nature au montant entier, sans code, `write_off_vat` = `[]`, aucune ligne au compte de TVA due).
19. `achat_tdfn_sans_impot_prealable` : charge = brut de la ligne (85-7a) — base + TVA facturée saisie ; sans
    `vat_amount` : TVA attendue ; **pièce TTC (`pricesIncludeVat`)** : charge = `line_total`, non augmentée ; aucune ligne
    `VatRecoverable` ; créancier égal à la même pièce en effective (parité, HT et TTC) ; **sans compte d'impôt préalable désigné** la validation réussit
    (mutation 9) ; **les `parts` de la saisie et de la vue** d'une pièce **sans aucun code** à une date en TDFN : `deductible = 0`,
    `non_deductible = tva` (mutation 27).
20. `achat_tdfn_code_impot_prealable_refuse` et `achat_tdfn_sans_code_admis`.
21. `achat_tdfn_tva_importation_en_charge`.
22. `multi_societe_methode_de_la_societe_du_document` (AC-25).
23. `documents_valides_avant_inchanges` : écriture d'une facture validée par la branche 85 avant le passage, relue
    identique après une nouvelle validation d'une autre facture.
24. `documents_tdfn_periode_deposee_refuses` (AC-20) : un décompte déposé couvrant la date ; la validation d'une
    facture, un avoir et un solde (escompte) de la branche en TDFN datés de la période → `409 VAT_PERIOD_FILED`,
    rien d'écrit, aucun numéro consommé ; contre-épreuve : le même avoir, daté d'une période non déposée, passe. (Verdict
    du gel existant à la release, constaté et non garanti par 86-4a ; l'epic de suite des périodes déposées le
    changera en avertissement, AC-20.)
25. `avoir_cas_c_ecrit_pour_chaque_sortie` (AC-13, point d'insertion) : vente en TDFN à code d'activité, avoir daté
    (i) d'une année effective, (ii) d'une date **non assujettie**, (iii) d'une année en **reçu** : les trois écrivent
    le miroir sans code, sans ligne de TVA, sans `409` ; avertissement `sale_method_differs` en (i) seulement (`documentMethod = "effective"`), **aucun en (ii)** (C-4a-13), et en (iii)
    `VAT_DOCUMENT_NOT_CODED` raison `received` (AC-13 : en reçu, la raison de l'Epic 85 prime) ; contre-épreuve : sans l'étape 0,
    (ii) et (iii) retombent dans le repli de 85-5 qui débite une TVA jamais créditée.

26. `facture_tdfn_exportation_autoliquidation` (kesh-api) : une facture d'exportation en TDFN, case d'autoliquidation proposée et cochée
    (85-6b1) : la case, la mention du PDF et l'écriture (code sans TVA, base = HT) sont ceux de la méthode effective ; une
    facture TDFN à code d'activité (catégorie de taux) ne propose pas la case.
27. `achat_tdfn_sans_impot_prealable_parts` (kesh-core) : `parts_de_ligne` en `Tdfn` pour les trois formes de ligne (ordinaire, TVA
    seule, acquisition) : `deductible = 0`, `non_deductible = tva`, `impot_acquisition = 0` ; `comptes_de_tva_ecrits` = `(false, false)`.
28. `facture_tdfn_ligne_au_taux_legal_jamais_au_taux_net` (kesh-api, `documents_tdfn_e2e.rs` ; renommage A1) : montage
    d'une année `net_tax_rate` convenue, code d'activité de catégorie normale au **taux légal 8,1** à la date, taux net
    de l'activité pour l'année **6,2** (`vat_net_rates`, ligne de l'activité du code, de l'année du document et de la méthode réglée : une ligne que `vat_lines::lire_taux_nets_in_tx` rend, sans quoi la mutation 28 n'aurait rien à lire) ; facture enregistrée en brouillon par la route (où l'instantané se calcule, 85-4a AC-5) puis validée : `vat_rate` de la ligne = `8.10`, pied
    (« TVA par taux », 85-3) au taux `8.10` avec la TVA légale, texte du PDF aplati portant le taux légal sous la forme
    de 85-6 (« 8,1 % » en français) et **ne portant pas le taux net comme taux** (aucun jeton `6,2` isolé suivi de `%`, motif
    `(^|[^0-9,.])6,2\s?%` ; montants du montage choisis hors de la suite « 6,2 », pour qu'aucun total ne la contienne par hasard) ; aucun
    `vatRate` égal à `"6.20"` dans la réponse de la fiche (le champ, non une sous-chaîne de montant).

**kesh-api, intégration** (`tests/documents_tdfn_e2e.rs`) ; à adapter dans les fichiers existants : `diminutions_codees_e2e.rs:581-586`,
`supplier_invoice_vat_codes_e2e.rs:1322`, `:1355` (raisons `net_tax_rate` / `flat_rate` → `received` ou écriture codée) : réponses HTTP de validation, avoir, solde, facture
fournisseur en TDFN (codes, avertissements, forme) ; fiche d'une facture validée : `saleForm` et `saleHasActivityCode`
(vente en TDFN à code d'activité, vente d'exportations seules, vente à TVA séparée ; brouillon : champs absents,
AC-22) ; PDF d'une facture TDFN (`invoice_pdf_e2e.rs` en patron) : le texte du PDF aplati contient le taux légal
(sous la forme que 85-6 fixe : « 8,1 % » en français, C-0-21 ; jamais un littéral propre à cette fiche), ne contient ni « TDFN » ni « taux net » ; audit (détails des avertissements) ; clé `read-write` admise,
Consultation `403` (inchangé).

**Garde** `tests/ecritures_de_documents_closes.rs` (AC-19) : son lecteur exclut `reversed_by`, exercé par un test sur source synthétique.

*(Vitest et E2E Playwright : 86-4b.)*

## Mutations prescrites (règles critiques ; chacune doit faire rougir au moins un test, relevé au Change Log)

*(Numéros d'origine de 86-4 gardés ; toutes les mutations **serveur** de 86-4 sont ici ; 86-4b prescrit ses propres
mutations d'écran, M1 à M6, numérotées à part.)*

1. Laisser la ligne de TVA due en TDFN → tests 7, 15.
2. Bases écrites au HT au lieu du TVA comprise → tests 7, 8 (l'écriture serait déséquilibrée : `create_in_tx` refuse,
   ou la parité rougit).
3. `per_rate` réparti sans plus fort reste (arrondi de chaque clé) → test 3.
4. Prédicat limité à `NetTaxRate` → test 12.
5. Prendre la branche en TDFN en reçu → test 13.
6. Ne pas étendre `VAT_CODE_REQUIRED` → test 10.
7. Solde : garder la correction de TVA → test 18.
8. Achat : charge à la base seule (TVA facturée oubliée) → test 19 (parité du créancier).
9. Achat : exiger le compte d'impôt préalable désigné → test 19 (sans compte désigné, validation réussie).
10. Décider la branche de l'avoir sur sa seule date, sans lire la forme de la vente → test 17 (compte de TVA non soldé).
11. Ajouter un `create_in_tx` dans n'importe quel fichier de `crates/*/src/` sans le classer → garde de l'AC-19.
12. Passer à 85-1 l'`expected` calculé au taux légal pour une vente en TDFN → test 16.
13. Charge fournisseur = brut + TVA d'une pièce TTC (double compte) → test 19.
14. Répartir la TVA d'un taux entre les clés sans passer par `CodePied.tva` → test 3.
15. Refuser un solde dont la nature est un compte de charge → test 18.
16. Garder le recoupement HT par compte de 85-5 dans la branche en TDFN → tests 15, 16.
17. Lire la forme de la vente au seul code d'activité (et non « codée sans ligne `tax` ») → test 17 (a').
18. Cas (c) d'un solde écrit par la ventilation par taux de 85-5 → test 18 (`solde_vente_de_forme_differente`).
19. Écrire la condition « année en TDFN » à la main (`Assujetti` + `impot_au_decompte` + `Agreed`) hors de
    `service_documents_codes` → le test de 85-4a (aucun `Agreed` de production hors de la fonction) et le test 1.
20. Ne pas ajouter l'étape 0 à la décision de 85-5 (cas (c) laissé aux étapes 2 à 4) → test 25.
21. Écrire une seconde fonction de répartition au plus fort reste (ou arrondir chaque clé) → test 3 et test 5.
22. Valider hors du gel (écriture d'avoir en TDFN sans `create_in_tx`) → test 24.
23. `est_assujetti_en_methode_effective()` vrai pour une date TDFN ou forfait en reçu (raison sans la forme de la
    méthode) → test 1.
24. Rendre le `line` d'un avertissement de taux net au rang d'écriture (sans la conversion de 85-4a AC-6), le retirer
    au solde, ou, pour le solde, le prendre sur autre chose que la première ligne chiffrée du code de la facture soldée
    → test 14.
25. Cas (b2) de l'étape 0 rendu avec `juger_le_gel: true` (version codée demandée pour une vente non codée) → test 17
    (b2 : `500` au lieu du repli).
26. TVA d'une ligne `per_line` obtenue en répartissant `CodePied.tva` entre les lignes de la clé (et non par
    `line_vat_amount` de la ligne) → test 2 (une clé à deux lignes dont les TVA arrondies diffèrent de la répartition).
27. Garder dans `parts_des_lignes` le raccourci « pièce sans code → parts de l'écriture actuelle » à une date en TDFN → test 19 (`parts` d'une
    pièce sans code : impôt préalable affiché, absent de l'écriture).
28. Instantaner dans le `vat_rate` d'une ligne de document en TDFN le taux net de l'activité (`vat_net_rates`) au lieu
    du taux légal de la catégorie du code (renommage A1) → test 28 (8,1 attendu sur la ligne, au pied et au PDF ;
    6,2 rendu). Réalisation de la mutation : l'instantané `vat_rate` se recalcule **à l'enregistrement du brouillon**, non à la
    validation (85-4a AC-5 et C-4a-8 : « la validation ne recalcule pas le taux ») — dans `sale_documents_vat::preparer_dans`
    (`sale_documents_vat.rs:547`, `taux_du_code`), prendre à la place du taux de la catégorie celui que rend
    `vat_lines::lire_taux_nets_in_tx` (86-3 AC-5) pour l'activité du code, appel que le mutant ajoute dans la transaction du brouillon
    (aucune lecture des taux nets n'y existe : seule `create_in_tx`, à la validation, la fait, AC-11) ;
    le montage du test 28 le rend lisible (ligne `vat_net_rates` concordante : ni `VAT_NET_RATE_MISSING` ni `…_METHOD_MISMATCH`), si bien
    que le test peut rougir.

## Dev Notes

### État du code lu (worktree `e86-epic`, branche `epic/tva-6-tdfn`)

⚠️ **Relevé d'avant la reprise (tête `403b05fe3`, sur `75f6a73c5`), gardé pour l'historique et PÉRIMÉ.** L'Epic 85 est dans la
branche depuis le 2026-12-17 (tête `8a8c82df6`) : ses lignes (`invoices.rs:2223`, `generate_invoice_journal_lines_rounded` seul,
`generate_purchase_journal_lines`, `credit_notes.rs:274`/`:396`, `vat_lines.rs:247`/`:279-289`/`:556`/`:595`, `:2306`, `:2719`…) ont
**bougé ou disparu** ; les lignes à jour sont **citées aux AC** (relues le 2026-12-17) : `validate_invoice` `invoices.rs:2570`,
générateur codé `:2383`, `create_credit_note` `credit_notes.rs:519`, `write_off_invoice` `invoice_settlements_write.rs:624`,
`validate_in_tx` `supplier_invoices.rs:2444`, `assembler_ecriture_achat` `purchase.rs:512`, décision `diminutions_tva.rs`. L'étape 0
relit une dernière fois.

- **Facture** : `invoices::validate_invoice` (`repositories/invoices.rs:2223`) — taux contrôlés à la date
  (`ensure_rates_valid`, `:2380-2388` environ), puis `generate_invoice_journal_lines_rounded` (`:2580`, définie
  `:2077`) au-dessus de `generate_invoice_journal_lines` (`:1959`) : débit créance (HT + TVA), crédit produit HT par
  compte (`BTreeMap`), **une ligne de TVA due par taux** sur `default_vat_payable_account_id`, toutes `vat: None` ;
  rôles écrits `Receivable` (+ `VatPayable` si TVA > 0), contrôlés par `designated.check_written` (`:2593`) ;
  `create_in_tx` (`:2596`, `enforce_postable = false`). La TVA d'une ligne est arrondie par ligne (`line_vat_amount`,
  `kesh-core/src/accounting/vat.rs:40`, DC7). ⛔ créance première ligne au débit, arrondi dernière ligne
  (`poser_l_arrondi`, `invoices.rs:2352` : relues par le règlement, le solde, le rapprochement et l'avoir).
- **Avoir** : `credit_notes::create_credit_note` (`:396`) — contre-passation **totale** de la facture,
  `generate_credit_note_journal_lines` (`:274`, miroir compte par compte, D5), arrondi recopié (`:770-794`),
  `create_in_tx` (`:799`) **sans** `reverses_entry_id` : les contrôles de lignes codées s'appliquent à l'avoir (seule
  une contre-passation au sens de `reverses_entry_id` les saute, `journal_entries.rs:932-948`, C-4-10 de l'Epic 81).
- **Solde** : `invoice_settlements_write::write_off_invoice` (`:618`) — pour escompte et perte, parts de TVA par taux
  (`write_off_vat_shares`, `vat.rs:227`, lues sur `invoice_lines`, `:724-737`), débit TVA due **courante**
  (`vat_payable_account_for_write`) ; lignes par `invoice_settlements::write_off_journal_lines` (`:396`) ;
  `create_in_tx` (`:805`). Les natures par défaut des plans livrés : escompte `3800`, perte `3805` — comptes de type
  **produit** (`chart_of_accounts/mod.rs:1403-1450`) : le rang 8 (« code de vente au débit d'une charge »,
  `vat_lines.rs:595`) ne refuse donc pas le code d'activité sur ces comptes ; un compte de nature de type charge le
  refuserait, comme pour l'Epic 85 (Dépendances, 85-5).
- **Facture fournisseur** : `validate_in_tx` (`supplier_invoices.rs:2075`) → `generate_purchase_journal_lines`
  (`:147`) : débit charge HT par ligne, **une ligne d'impôt préalable agrégée** (`default_vat_recoverable_account_id`),
  crédit créanciers TTC (`purchase_invoice_totals`, `kesh-core/src/accounting/purchase.rs:96`) ; `create_in_tx`
  (`:2306`). Pièce importée : `create_draft_in_tx_with_policy` (`routes/imported_supplier_invoices.rs:221`) puis la
  même validation. `create_validated_in_tx` (`:716`) appelle `validate_in_tx` (`:723`).
- **Contrôles des lignes codées** : `vat_lines.rs` — rang 4 `NotValidForMethod`, rang 5 `TaxLineNotAllowed` (ligne
  `tax` d'un code `CH` en TDFN ou taux forfaitaire, `:551-559`), rang 8 (`:595`), rangs 9-10 (groupes). La porte
  `controle_tva_requis` (`:438`). La proposition `proposer_code` (`:247`) : saisi et article rendus tels quels,
  équivalence au seul rang « compte » (`:279-289`).
- **Statut TVA à la date** : `vat_settings::status_at_on` (`repositories/vat_settings.rs:107`) → `StatutTva`
  (`kesh-core/src/accounting/vat_settings.rs:552`) ; `ReglageAnnee` (`:326`) porte `method`, `consideration`.
  `VatMethod` : `kesh-core/src/accounting/vat_codes.rs:120`. Le test « TDFN ou taux forfaitaire » est écrit deux
  fois (`vat_lines.rs:556`, `vat_recoding.rs:186`).
- **Précédent d'écriture TDFN** : l'acceptation d'une proposition `rule`/`fee` (Epic 82, `docs/api-external.md:1150-1167`)
  écrit déjà, en TDFN, « la ligne, montant entier, codée (rôle `base`), sans ligne de TVA » — même principe, appliqué
  ici aux documents.
- *(L'état du code de l'écran — `vat-settings.api.ts`, formulaires, E2E voisins — est à 86-4b.)*

### Ce qui doit être préservé

- Effective, non assujetti, reçu : écriture de l'Epic 85 inchangée, octet pour octet — **sauf** l'avoir et le solde
  d'une vente en TDFN à code d'activité (AC-13 (c), AC-15), que l'Epic 85 ne sait pas écrire (tests existants de l'Epic 85
  verts sans modification).
- Totaux, reste dû, QR, PDF figé, échéancier, rappels, lettrage, règlements : rien ne lit la ligne de TVA due de la
  facture, sauf l'avoir et le solde (85-1) — c'est pourquoi l'AC-12 et l'AC-14 l'écrivent.
- Ordre des verrous de `validate_invoice` (`invoices.rs:2135-2170`) : aucune lecture verrouillante neuve ; le statut
  TVA est déjà lu par l'Epic 85.

### Inventaire de l'AC-19 (ensemble clos, à recompter au code de la branche à l'étape 0)

**Recompte du 2026-12-17** (`grep` des fonctions d'écriture de l'AC-19 sous `crates/*/src`, hors commentaires et hors `#[cfg(test)]` ;
la table ci-dessous est celle d'avant la reprise : ses numéros de ligne sont **périmés**, et les `accounts.rs:5228` et `:5283` restent
sous `#[cfg(test)]`) : **34 appels de production** — `kesh-db` : `invoices.rs` 1 (`:3035`), `credit_notes.rs` 1 (`:1019`),
`invoice_settlements_write.rs` 3 (`:424` règlement, `:1018` solde, `:1606` `reverse_owned_in_tx`), `supplier_invoices.rs` 4 (`:2768` paiement,
`:3247` validation, `:3754` et `:4078` `reverse_owned_in_tx`), `grouped_settlements.rs` 3, `reconciliation_cancel.rs` 1,
`journal_entry_conversions.rs` 3, `opening_complement.rs` 1, `fx_revaluation.rs` 1, `vat_recoding.rs` 4 ; `kesh-api` : `routes/journal_entries.rs` 3,
`routes/reconciliation.rs` 5, `routes/opening_balances.rs` 1, `routes/provider_accept.rs` 1, `routes/wise.rs` 1 ; `kesh-seed` : `pieges.rs` 1.
Ni `services/ecritures.rs:266` ni `supplier_invoices.rs:2177` n'écrivent : ce sont des appels de `reversed_by` (lecture, exclue par écrit
du lecteur, AC-19). Les quatre sites « branchés » restent : `invoices.rs:3035`, `credit_notes.rs:1019`, `invoice_settlements_write.rs:1018`,
`supplier_invoices.rs:3247`.


Relevé des appels des fonctions d'écriture de l'AC-19 (`grep -rnE "journal_entries::(create|reverse)\w*\(" crates/*/src`)
sur la branche d'aujourd'hui (tête `e3ee34795`), hors commentaires et hors modules `#[cfg(test)]` (validation P2 de
86-4 : le relevé de la P1 ne cherchait que `journal_entries::create`, omettait quatre sites et deux fonctions, et
classait deux fichiers sans appel). Le test de garde (AC-19) fige **fichier et nombre d'appels** ; l'Epic 85 en ajoute
ou en déplace (étape 0, recompte).

| Site (branche d'aujourd'hui) | Fonction | Écriture | Classe |
|---|---|---|---|
| `kesh-db/…/invoices.rs:2596` (`validate_invoice`) | `create_in_tx` | vente | **branché** |
| `kesh-db/…/credit_notes.rs:799` (`create_credit_note`) | `create_in_tx` | avoir | **branché** |
| `kesh-db/…/invoice_settlements_write.rs:805` (`write_off_invoice`) | `create_in_tx` | solde | **branché** (escompte, perte) ; frais, reste d'arrondi : sans TVA |
| `kesh-db/…/supplier_invoices.rs:2306` (`validate_in_tx`) | `create_in_tx` | achat | **branché** (route, `create_validated_in_tx`, pièce importée) |
| `kesh-db/…/invoice_settlements_write.rs:421` (`settle_invoice`) | `create_in_tx` | règlement | sans TVA |
| `kesh-db/…/supplier_invoices.rs:2719` (`pay_in_tx_as`) | `create_in_tx` | paiement (aussi par le lot, `payment_batches.rs:799` → `pay_in_tx`) | sans TVA |
| `kesh-db/…/grouped_settlements.rs:1307` | `create_copying_projects_in_tx` | règlement groupé (recopie des projets) | sans TVA |
| `kesh-db/…/grouped_settlements.rs:2024`, `:2217` ; `kesh-db/…/reconciliation_cancel.rs:973` | `reverse_in_tx` | annulation de règlement, de rapprochement | **copie** (C-4-10 de l'Epic 81) |
| `kesh-db/…/supplier_invoices.rs:3226`, `:3550` ; `kesh-db/…/invoice_settlements_write.rs:1202` | `reverse_owned_in_tx` | annulation de facture fournisseur, de paiement, de règlement | **copie** |
| `kesh-api/…/routes/journal_entries.rs:780`, `:819` | `reverse`, `reverse_at_next_fiscal_year_start` | contre-passation d'une écriture | **copie** |
| `kesh-api/…/routes/journal_entries.rs:1268` | `create_with_policy` | saisie manuelle | **hors document** |
| `kesh-api/…/routes/reconciliation.rs:3447`, `:4500`, `:5025`, `:5972`, `:6471` (`accept_one_invoice` `:2926`, `accept_one_split` `:4206`, acceptations manuelles) | `create_in_tx` | règlements, écritures de rapprochement | sans TVA (règlements) ou **hors document** (écritures saisies) |
| `kesh-api/…/routes/provider_accept.rs:1892`, `kesh-api/…/routes/wise.rs:1202` | `create_in_tx` | écritures de prestataires (Epic 82, `rule`/`fee`) | **hors document** (déjà en TDFN : codées, sans ligne de TVA) |
| `kesh-api/…/routes/opening_balances.rs:506` ; `kesh-db/…/opening_complement.rs:744` | `create_opening_entry`, `create_opening_in_tx` | soldes d'ouverture | **hors document** |
| `kesh-db/…/fx_revaluation.rs:943` | `create_in_tx` | réévaluation de fin d'exercice (Epic 37) | **hors document** |
| `kesh-db/…/journal_entry_conversions.rs:618`, `:628`, `:751` | `create_in_tx_with_policy`, `create_in_tx` | conversions d'écritures | **hors document** |
| `kesh-db/…/vat_recoding.rs:1998`, `:2257`, `:2408`, `:2500` | `create` | recodage (Epic 82) | **hors document** |
| `kesh-seed/src/pieges.rs:527` | `create` | données de démonstration (en effective) | **hors document** |

La dévalidation d'une facture (`invoices.rs:1647`, `unvalidate`) supprime l'écriture et n'en crée aucune : hors du
relevé (elle figurait à tort dans celui de la P1, comme `settlement_cancellation.rs`, qui n'appelle que
`reversal_blockers` et `cancellation_date_verdict`). Hors inventaire, assumés : les factures de l'API de ventes
externes (epic à venir), qui passeront par la même validation.

### Dérogation à la règle de splitting

**Dix modules métier** au décompte du `CLAUDE.md` (« modules métier de premier niveau », comme les crates ; décision de
l'orchestrateur, C-0-17 et C-4a-3), pour un seuil de cinq : `kesh-core/accounting` (prédicat, pied, proposition),
`kesh-db` dépôts des **factures**, des **avoirs**, des **soldes** (`invoice_settlements` et `_write`) et des **factures
fournisseur**, `kesh-api` routes des factures, des avoirs et des factures fournisseur (réponses, fiche de facture),
catalogues i18n (messages serveur — **aucun** depuis le constat de la reprise, AC-24 : le décompte tombe à neuf, toujours
au-dessus du seuil ; il remonte à dix si le développement en ajoute), `docs/` (`api-external.md`) ; plus un fichier de test de garde neuf. Le décompte par
crate (cinq : `kesh-core`, `kesh-db`, `kesh-api`, i18n, `docs/`) que la fiche d'avant le découpage retenait ne tenait pas
la règle. **Motif de la dérogation : l'arbitrage C-0-15 et la borne de dix stories** (86-4 est déjà découpée en 86-4a et
86-4b par C-0-17 ; un second découpage porterait l'epic à onze stories, que le kickoff interdit ; C-0-18 : fin de la
cascade, aucune story ne sort plus) — et le fait que ce qui s'étale sur ces modules est **un seul geste répété** : un
paramètre de méthode (`EcritureTva`) passé aux quatre générateurs codés de l'Epic 85, une règle de forme lue une fois
sur l'écriture de la vente. `kesh-qrbill` n'est pas modifié (AC-10 se teste sur le PDF livré par 85-6) ; s'il devait
l'être à l'étape 0, il s'ajouterait à ce décompte, à déclarer à l'orchestrateur. Deux contreparties, qui font partie
de la story :

1. **Développement en deux temps ordonnés**, chacun avec son commit et **sa revue de code complète** (C-0-18) :
   **temps 1 — ventes** : `kesh-core` (T1 : AC-1, AC-5, AC-6, AC-9, `service_documents_codes`) puis les dépôts de la
   facture, de l'avoir et du solde (T2 : AC-2 à AC-4, AC-7 à AC-9, AC-11 (relecture, rang de ligne, audit) à AC-15,
   AC-20, AC-21 ; tests 1 à 18, 22 à 25 pour les
   ventes, et le test 27 de `kesh-core`, qui exerce `FormeEcritureAchat::Tdfn` écrit au T1 ; mutations 1 à 7, 10, 12, 14 à 26) ; **temps 2 — achat et API** : le dépôt de la facture fournisseur
   (AC-16 à AC-18, tests 19 à 21, mutations 8, 9, 13), la garde AC-19 (qui ne se ferme qu'une fois tous les appelants
   branchés ; mutation 11), puis `kesh-api`, i18n et `docs/` (T3 : AC-10, AC-11 côté réponses, AC-22 à AC-25 ; test 22 complété pour
   l'achat ; tests 26 et 28, mutations 27 et 28). **Le temps 1 reste compilable** : la variante `ServiParTdfn` fait rougir les `match` exhaustifs de
   l'achat (`forme_ecriture_achat`, `supplier_documents_vat.rs:542`, `supplier_invoices.rs:2832`) dès le temps 1 ; ils reçoivent leurs bras
   **définitifs** dès le temps 1 (T1 écrit déjà `FormeEcritureAchat::Tdfn` et ses `match` de `purchase.rs` ; `ServiParTdfn` →
   `Tdfn`, `exige` faux), jamais un bras provisoire qui écrirait autre chose : la validation d'une pièce à une date en TDFN écrit donc
   la forme TDFN dès le temps 1, couverte au temps 1 par le test 27 (`kesh-core`) ; le temps 2 lève le raccourci de
   `parts_des_lignes`, écrit les tests de bout en bout du dépôt (tests 19 à 21) et porte la revue de ces sites. Le temps 2 ne commence qu'après la clôture de la revue du temps 1 ; les gates s'appliquent au dernier
   commit de code de chaque temps (nextest complète dès `crates/kesh-db/`, donc aux deux ; gate frontend et E2E partiel
   au temps 2).
2. **Un défaut recyclé se déclare** : une passe de validation ou de revue qui voit un défaut né d'une remédiation, ou
   revenu sous une autre forme, le déclare au Project Lead ; aucune story ne sort plus de l'epic (C-0-18) — les deux
   temps ci-dessus se séparent alors **strictement**, chacun avec sa revue de code complète, sans autre économie.

### Sécurité

Aucune route ni rôle neuf ; aucun champ neuf en entrée (`saleForm`, `saleHasActivityCode` sont des champs de sortie).
Les lectures (statut, codes, équivalences, taux nets, forme de la vente) sont filtrées par la société du document, dans
la transaction.

### Dépendances (à recontrôler à la validation et à l'étape 0)

**Epic 85** (aucune fiche à la rédaction de 86-4 ; **lu aux fiches 85-1 à 85-7a à la validation P1 de 86-4a**, worktree
`e85-epic`, états du 2026-12-10, à recontrôler à l'étape 0) :

| Story | Ce que 86-4a attend exactement | Si absent à l'étape 0 |
|---|---|---|
| 85-1 | `invoice_settlements::sale_vat_lines(conn, company_id, sale_entry_id, expected, rounding_amount)` et son refus `409 SALE_VAT_NOT_FOUND` (`DbError::SaleVatNotFound`) ; « Facture sans TVA (`expected` vide) : liste vide, aucune lecture » (85-1 AC-1) ; `expected` calculé par l'appelant (85-1 AC-4) — **86-4a passe un `expected` vide pour une vente en TDFN** (AC-12 (i)) ; recoupement du miroir de 85-5 AC-3 remplacé en TDFN (AC-12 (ii)) | `expected` est déjà un paramètre de l'appelant (fiche 85-1) : rien à demander à 85-1 ; si le développement l'a déplacé dans la fonction, 86-4a le remet à l'appelant (test 16) |
| 85-2 | colonnes `invoice_lines.vat_code_id`, `price_type`, `credit_note_lines.vat_code_id`, `invoices.vat_rounding`, `credit_notes.vat_rounding`, `supplier_invoice_lines.vat_code_id`, `vat_amount`, `declared_base_amount`, `supplier_invoices.prices_include_vat`, `products.vat_code_id` | bloquant : 86-4a ne se développe pas |
| 85-3 *(relu : `pied.rs:433`, `par_code` par (compte, code), `pied.rs:88`)* | `pied(lignes, regle, arrondi) -> Pied` : `Pied.brut`, `par_taux[].par_code[]` (`CodePied.tva`, répartition entre codes d'un taux au **plus fort reste**, AC-4), règles `per_line` / `per_rate` ; **`repartir_au_plus_fort_reste(total, parts_exactes)`**, générique en sa clé, que 85-3 nomme « demande de 86-4a, AC-5 » ; `footer` n'est que la forme de lecture de l'API | bloquant (AC-5 lit `par_code[]` du pied ; AC-14 appelle la répartition) |
| 85-4a | **`service_documents_codes(statut) -> ServiceDocumentsCodes`** (AC-8, C-4a-20 : `NonAssujetti`, `Servi`, `NonServi(RaisonNonServi)`), seule écriture de la condition « année servie », que 85-4a, 85-5 et 85-7a appellent (« 86-4a retire `NetTaxRate` et `FlatRate` de `NonServi` ») ; générateur codé de la facture (une base par (compte, code), une TVA par code, `vat_group`), ordre de proposition, refus `VAT_CODE_REQUIRED` (`Servi`), branche `VAT_DOCUMENT_NOT_CODED` (`details.reason` : `net_tax_rate`, `flat_rate`, `received`), `vat_rate` recalculé depuis le code (AC-5) ; l'ancien générateur est **gardé** pour les années non servies ; **rang « article » traduit par l'équivalence (C-4a-9 révisé, registre 85 C-0-15 : livré)** | 86-4a ajoute la variante `ServiParTdfn` à la fonction (AC-2, C-4a-1), garde `est_assujetti_en_methode_effective()` (C-4a-26 de 85-4a) exact par la forme portée par `Received` (C-4a-7), et branche le générateur codé par paramètre ; l'ancien reste pour le reçu ; AC-9 : rien à changer, test seul |
| 85-5 | **fonction unique de décision** `decider_codage_diminution` (`diminutions_tva.rs`, suite `ETAPES` + étape 4 ; ordre : vente non codée, date non assujettie, année non servie, code inutilisable) ; **lecteur unique** `invoice_settlements::sale_entry_lines` et prédicat `ecriture_de_vente_codee` (AC-3) ; lignes d'avoir héritant du code, du taux, du type et de la règle d'arrondi (AC-2) ; contre-passation ligne par ligne d'une vente codée, **sans code** pour une vente non codée ou une date non servie (AC-3, AC-4), recoupement (iii) « bases par compte = lignes de la facture » ; `write_off_vat_shares` unique et `write_off_vat` v1 (tableau) et v2 (`{version, shares}`), lecture des deux formes ; **ligne de nature d'un solde sans code** (C-5-1, le rang 8 refuse un code de vente au débit d'une charge) ; avertissements de document dans `warnings` et `vatWarnings` (AC-1), base × taux non repris (C-5-8) | 86-4a ajoute son **étape 0** à la fonction de décision (AC-13, C-4a-6), remplace le recoupement (iii) par celui de l'AC-12 (ii) dans la branche en TDFN, lit la forme par `sale_entry_lines`, et ajoute son paramètre aux générateurs livrés ; AC-14 code la ligne de nature **seulement** sur un compte de produit (C-4-11) |
| 85-6 | PDF : pied par taux, mentions lues au genre et au chiffre du code | AC-10 se teste sur le PDF livré |
| 85-7a | générateur codé de l'achat ; fonction des totaux `purchase_invoice_totals(prices_include_vat, lignes) -> Totaux { lignes: [(net, tva, brut)], … }` (convention `pricesIncludeVat`, `vat_amount` saisi ou attendu ; formes ordinaire, de TVA seule, d'acquisition) ; ligne de TVA seule (AC-9 : compte de charge obligatoire) ; scission non déductible ; `VAT_CODE_REQUIRED` en année servie ; années non servies : écriture d'avant (AC-10) | AC-16 à AC-18 se branchent sur ses calculs (charge = brut), sans second calcul de la TVA d'une ligne ; son AC-10 se lit par `service_documents_codes` (variante `ServiParTdfn`) |

*(85-4b et 85-7b — sélecteur, formulaires — sont des attentes de 86-4b.)*

**Sœurs de l'Epic 86** (aucune n'existait à la rédaction de 86-4) :

- **86-1a** : `vat_codes.activity_id` lu dans `CodeLu` (ou équivalent) ; codes d'activité valides pour
  `net_tax_rate`/`flat_rate`, catégorie obligatoire, juridiction `CH` ; `vat_net_rates` et leur lecture par
  (activité, année) ; prédicat de méthode s'il en pose un (AC-1). Bloquant.
- **86-1b** : codes d'activité et **équivalences proposés** puis confirmés (C-0-9), que la proposition de l'AC-9
  traduit. Bloquant pour l'AC-9 (et pour les montages qui posent une année TDFN par l'API).
- **86-3** : le prédicat `VatMethod::impot_au_decompte` (C-3-23, posé par elle, AC-1) ; les avertissements `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH`, calculés **dans**
  `create_in_tx` (86-3 AC-4, AC-5 : `controler_tva_in_tx` appelle `vat_lines::lire_taux_nets_in_tx` puis
  `avertissements_taux_net_des_lignes`) et rendus par `JournalEntryWithLines.vat_warnings` — 86-4a les relit (AC-11),
  sans appel de ces fonctions ; 86-3 n'étend **pas** `proposer_code` (zone de l'Epic 85) : l'extension est à 86-4a
  (AC-9) ; la règle « acquisitions en rôle `base` » (AC-17, 86-3 AC-3.4).
- **86-5a1** : compte les bases TVA comprise des codes d'activité au chiffre 200 et par activité — l'écriture de 86-4a
  est ce qu'il lit ; diminutions au débit (Q-0-2).
- **ex-86-6** (taux forfaitaires, sortie vers l'epic de suite, C-0-18 à C-0-20) : codes valides au taux forfaitaire ;
  aucune attente — l'écriture des documents reste générique (le taux forfaitaire suit la même branche, test 12,
  montage `flat_rate`), le formulaire garde `method_not_served`.
- **86-4b** : dépend de 86-4a (champs `saleForm`/`saleHasActivityCode`, avertissements dont `line` est la position dans le document, solde compris — AC-11, C-4a-9, C-0-25 —, proposition AC-9) ; 86-4a
  n'attend rien d'elle.
- **86-2, 86-5b, 86-9** : aucune attente. **Ex-86-7** (epic « Comptabiliser et payer », C-0-16) et **ex-86-8**
  (transitions de méthode, Epic 87, C-0-17) : aucune attente.

**Autres epics** : **Epic 88, story 8.3** (prix TTC) — la branche `gross` de l'AC-5 reprend le brut qu'elle calcule ;
**Epic 87** (reçu) — reprend la branche reçu, TDFN comprise (C-0-11) ; **epic « Comptabiliser et payer »** — sans
effet ici.

### Project Structure Notes

- Aucune migration, aucune table, aucune colonne ; aucune route.
- Fichiers touchés : `crates/kesh-core/src/accounting/{vat_codes,vat_lines,vat_lines_documents,vat_lines_documents_tests,vat_recoding,purchase}.rs` ;
  `crates/kesh-db/src/repositories/{invoices,credit_notes,diminutions_tva,sale_documents_vat,supplier_documents_vat,invoice_settlements,invoice_settlements_write,supplier_invoices}.rs`,
  `crates/kesh-db/tests/ecritures_de_documents_closes.rs` (neuf) ; routes des
  factures, avoirs, soldes, factures fournisseur (réponses ; fiche de facture : `saleForm`, `saleHasActivityCode`),
  `crates/kesh-api/tests/documents_tdfn_e2e.rs` (neuf) ; `docs/api-external.md`. Ni `crates/kesh-api/src/errors.rs` ni les
  catalogues `messages.ftl` (AC-24 : aucune clé serveur ; les clés d'écran et leurs tests sont à 86-4b AC-5).
- Fichiers communs du kickoff : dépôts des documents (**85**, 87), catalogues i18n et `sitesTotal`,
  `docs/api-external.md`.

### Gates (pour le développement, au dernier commit de code)

`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, **nextest complète** (story
qui touche `crates/kesh-db/` : sans ciblage), gate frontend (`npm run check`, `lint-i18n-ownership`, `test:unit`,
`build` : non-régression, les catalogues ne changent pas — AC-24), **E2E partiel** des specs que l'écriture serveur touche, en non-régression :
`invoices.spec.ts`, `credit-notes.spec.ts`, `invoice-write-off.spec.ts`, `invoice-validation-pdf.spec.ts`, specs
fournisseur de l'Epic 85. Les specs neuves (`invoice-tdfn.spec.ts`, `supplier-invoice-tdfn.spec.ts`) sont à 86-4b.
`scripts/gate-ci.sh` et l'E2E complet : fin d'epic. Ne déclarer que ce qui a tourné.

### References

- Conception (hors dépôt) § 0 (principe 4), § 1.3, § 1.4, § 1.6, § 3.1, § 4, § 12 TVA-5 et TVA-6 ; `droit-tva.md`
  § 1, 1.2, § 11.5.
- `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` (noms partagés, contrat, dépendances) ;
  `_bmad-output/implementation-artifacts/epic-86-choix-autonomes.md` (C-0-3, C-0-11, C-0-15, C-0-17, Q-0-1, Q-0-2).
- Fiche d'origine : `_bmad-output/implementation-artifacts/86-4-documents-tdfn.md` (statut `split`, historique des
  passes) ; fiche sœur `86-4b-documents-tdfn-ecran.md`.
- Epic 85 (lecture seule) : `epic-85-documents-codes.md` (principes 1 à 9, noms partagés, C-0-4 à C-0-8 du registre).
- Code : lignes citées sous « État du code lu ».

## Notes de version

- ⚠️ **Changement de contrat de l'API** : une facture, un avoir, un solde (escompte, perte) ou une facture fournisseur
  daté d'une année au taux de la dette fiscale nette ou au taux forfaitaire (contre-prestations convenues) s'écrit
  **TVA comprise contre son code d'activité, sans ligne de TVA** ; une facture fournisseur n'écrit plus d'impôt
  préalable. Les montants à payer ne changent pas.
- ⚠️ La validation d'une facture de ces années refuse une ligne chiffrée sans code (`400 VAT_CODE_REQUIRED`).
- Un avoir ou un solde dont la facture n'est pas de la même forme que sa date (changement de méthode entre les deux,
  facture validée avant cette version) s'écrit sans code, en contre-passant la facture telle qu'elle a été écrite
  (avec sa TVA si elle en a une, TVA comprise et sans correction de TVA sinon), avec l'avertissement
  `VAT_DOCUMENT_NOT_CODED` (raison neuve `sale_method_differs`, sauf à une date non assujettie où rien n'est signalé ; un solde sur un compte de nature de charge :
  `expense_nature_account`) ; dès la story 86-3, qui les crée, les avertissements de taux net (`VAT_NET_RATE_MISSING`,
  `VAT_NET_RATE_METHOD_MISMATCH`) seront rendus aussi par l'avoir et le solde (relais posé par 86-4a, C-4a-14 ; la
  validation de facture les rend déjà avec tous les avertissements de son écriture) ;
  la fiche d'une facture validée rend `saleForm` et
  `saleHasActivityCode`.
- La facture remise au client affiche le taux légal ; les documents déjà validés ne sont pas modifiés.
- Les raisons `net_tax_rate` et `flat_rate` de l'avertissement `VAT_DOCUMENT_NOT_CODED` (Epic 85) ne sont plus rendues :
  une année en TDFN ou au taux forfaitaire, en contre-prestations convenues, est servie ; en contre-prestations reçues
  la raison est `received`.

*(Les notes de l'écran — avis, dialogue de solde — sont à 86-4b.)*

## Choix autonomes et questions produit

*(Numéros d'origine de 86-4. Ici : C-4-1 à C-4-8, C-4-10 (mis à jour), C-4-11, C-4-12, C-4-13 (commun, part serveur) ; C-4a-1 à C-4a-6 (validation P1 de 86-4a), C-4a-7 et C-4a-8 (validation P2), C-4a-9 (validation P3, révisé P4), C-4a-10 à C-4a-12 (reprise), C-4a-13 (validation P8) ;
Q-4-1 à Q-4-5. C-4-9 est à 86-4b ; C-4-10 et C-4-13 figurent dans les deux fiches.)*

### Choix

- **C-4-1** — **Un paramètre, pas un générateur de plus** : la branche en TDFN est un paramètre des générateurs
  codés de l'Epic 85 (AC-3, T2). Alternatives : quatre générateurs TDFN (doublons, dérive certaine) ; un
  post-traitement qui retire les lignes `tax` d'une écriture générée (fragile : rôles désignés, ordre des lignes).
  Réversible : oui.
- **C-4-2** — **Arrondi de la base TVA comprise** : `per_line` = arrondi par ligne (comme le PDF, consigne de la
  story) ; `per_rate` = TVA de la part (compte, code) lue au pied (`CodePied.tva`, déjà répartie par 85-3), **sans seconde
  répartition entre comptes** *(annoté à la validation P7 : la rédaction d'origine, « puis entre comptes au plus fort
  reste », est remplacée par C-4a-10)*. Motif : Σ des bases = brut du pied, sans
  quoi la créance et les produits divergeraient d'un centime. Alternative : toujours par ligne (faux pour les pièces
  `per_rate` de l'Epic 85). Réversible : oui (calcul, sans donnée).
- **C-4-3** — **Prédicat unique `VatMethod::impot_au_decompte`** (AC-1), les deux `matches!` existants y passent.
  Alternative : un troisième `matches!`. *(Annoté à la validation P1 : 86-3 le pose la première, C-3-23 ; 86-4a le
  réemploie.)*
- **C-4-4** — **`VAT_CODE_REQUIRED` étendu aux ventes en TDFN, pas aux achats** : une vente sans code ne compte
  à aucune activité (certitude) ; un achat n'a rien à compter en TDFN. Réemploi du refus de l'Epic 85 plutôt qu'un code
  neuf.
- **C-4-5** — **Branche décidée par la méthode et le mode à la date du document** (AC-2), reçu exclu jusqu'à
  l'Epic 87 (C-0-11).
- **C-4-6** — **Avoir ou solde dont la vente n'est pas de la même forme que sa date : une contre-passation sans code
  qui suit la forme de la vente, et un avertissement, pas de traduction** (AC-13, AC-15). La forme de la vente (en TDFN ou à TVA séparée) se lit sur
  son écriture (codée sans ligne `tax`, validation P2 de 86-4 : une lecture au seul code d'activité classait à tort une
  facture TDFN d'exportations seules) ; la branche en TDFN exige que la date **et** la vente le soient ; le cas
  d'une vente en TDFN à code d'activité contre-passée hors de la branche TDFN, que l'Epic 85 ne sait pas écrire, est
  écrit par 86-4a (AC-13 (c), AC-15). Motif : une traduction par
  l'équivalence (première rédaction) écrit une diminution qui ne contre-passe pas la TVA de la vente (compte de TVA
  due non soldé, ou débité sans origine) et contredit « une contre-passation reprend le code et le taux de l'écriture
  qu'elle annule » (85-5, AC-2 à AC-4). Pas de code d'avertissement neuf : **raison neuve `sale_method_differs`** de
  `VAT_DOCUMENT_NOT_CODED` (Epic 85), `details` : `documentMethod`, `saleForm`, `invoiceId` (pas d'avertissement à une date non assujettie : C-4a-13). Alternatives : un
  avertissement `VAT_DOCUMENT_METHOD_DIFFERS` (écarté : un code neuf pour le même fait « diminution non codée ») ;
  refuser (écarté : un avoir de janvier sur une facture de décembre après un changement de méthode est le cas
  courant, non une certitude d'erreur). Réversible : oui.
- **C-4-7** — **`write_off_vat` reste `[]` (forme v1) en TDFN** : il décrit la TVA corrigée, et il n'y en a aucune ; la
  ventilation par code vit sur les lignes de l'écriture. La forme v2 de 85-5 est réservée aux soldes d'une vente
  codée à TVA séparée. Alternative : y écrire des parts à TVA nulle en v2 (écarté : une forme lue par le rapport, le
  détail et l'annulation pour un contenu vide). Réversible : oui (aucune donnée lue ailleurs que l'annulation, qui
  relit l'écriture).
- **C-4-8** — **Charge fournisseur = base + TVA facturée saisie** (sinon calculée) : le créancier est celui de la
  pièce, identique à la méthode effective ; la TVA reste informative (aucune ligne de TVA). TVA d'importation en
  charge non codée.
- **C-4-10** — **Règle de splitting** (mise à jour au découpage, C-0-17). *Texte d'origine* : dérogation, motif
  **C-0-15** du registre (borne de dix stories) ; deux contreparties : développement en deux temps ordonnés (serveur,
  puis écran, E2E et manuel), chacun avec son commit et sa revue ; découpage rétabli si un défaut recyclé apparaît.
  *Après le découpage* : la contrepartie (2) a joué (validation P2), 86-4 est devenue 86-4a et 86-4b ; 86-4a touche
  cinq modules (Dev Notes, « Règle de splitting — décompte après le découpage ») : la dérogation est levée ici.
  *(Annoté à la validation P1 de 86-4a : ce décompte par crate est **rectifié** — dix modules métier, dérogation
  rétablie, motif C-0-15 ; C-4a-3.)*
- **C-4-11** — **Solde dont la nature est un compte de charge, en TDFN** : la ligne de nature s'écrit sans code, le solde
  n'est pas refusé, `VAT_DOCUMENT_NOT_CODED` raison `expense_nature_account`. Motif : le rang 8 (`vat_lines.rs:673`)
  refuse un code de vente au débit d'une charge, et 85-5 C-5-1 ne code pas cette ligne pour la même raison (85-5 porte
  la diminution par une ligne de TVA à base déclarée et écarte « coder la ligne de nature seulement quand c'est un
  compte de produit » ; en TDFN il n'y a aucune ligne de TVA qui puisse porter une base déclarée, si bien que coder la
  ligne de nature sur un compte de produit est la seule forme qui compte la diminution — les deux formes, selon le
  plan comptable, sont ici un choix forcé, écrit) ; refuser
  le solde bloquerait un geste courant pour un choix de plan comptable (signaler, jamais bloquer). Coût : la diminution
  n'est pas comptée au décompte (recodage). Réversible : oui.
- **C-4-12** — **Rang « article » de la proposition traduit par l'équivalence** : écrit par 86-4a (AC-9) puisque ni
  85-4a ni 86-3 ne le fait ; zone partagée avec l'Epic 85 (à signaler à son fichier d'epic : même règle pour toutes les
  méthodes, conception § 1.3).
- **C-4-13** — **Forme de la vente exposée à l'écran** (commun : part serveur ici, AC-22 ; usage à 86-4b, AC-3) : la
  réponse de la fiche d'une facture validée gagne `saleForm` (`"tdfn"` | `"separate_vat"`, lu sur l'écriture de
  la vente, AC-13) et `saleHasActivityCode` (booléen), pour que le dialogue de solde dise « sans correction de TVA »
  sans relire l'écriture côté écran ; mêmes valeurs que `details.saleForm` de `sale_method_differs`. Alternative :
  déduire la forme de l'écran depuis la méthode de la date de la facture (fausse pour une facture validée avant
  86-4a). Réversible : oui (champs de sortie, absents d'un brouillon).

- **C-4a-1** *(validation P1)* — **`service_documents_codes` est étendu, la condition n'est pas réécrite** (AC-2). Contexte :
  la fiche d'origine jugeait la branche par `status_at_on` + `impot_au_decompte()` + `Agreed` ; 85-4a AC-8 (C-4a-20)
  écrit cette condition une seule fois, que 85-4a, 85-5 et 85-7a appellent, avec un test de grep (M11), et annonce que
  86-4a en retire `NetTaxRate` et `FlatRate`. Option retenue : variante neuve `ServiParTdfn`, `est_servi()` vrai
  pour elle, `match` exhaustifs aux sites de l'Epic 85 ; TDFN ou forfait **en reçu** → `NonServi(Received)` (la raison
  est le mode : la méthode est servie). Alternatives : une seconde condition dans 86-4a (écartée : deux sites à tenir
  égaux, M11 rouge) ; garder `NonServi(NetTaxRate)` pour TDFN + reçu (écartée : « TDFN non servie » serait faux dès
  86-4a). Réversible : oui (calcul pur). Transmission : 85-4a AC-8/AC-9, 85-5 AC-1.3, 85-7a AC-10, 85-4b table des
  raisons (l. 195). *(Complété à la validation P2 : C-4a-7.)*
- **C-4a-2** *(validation P1, **amendé à la reprise du 2026-12-17 : livré par 85-4a**, voir AC-9 ; le texte qui suit est historique)* — **Le rang « article » de la proposition est traduit par l'équivalence, pour toutes les
  méthodes** (AC-9, C-4-12). Contexte : 85-4a C-4a-9 le filtre **sans équivalence** (motif : conception § 1.3, « si ce
  défaut… ») ; en TDFN, un article au code de vente réduit tomberait sur le défaut du compte (taux normal), taux légal
  faux sur la facture, sans signe. Option retenue : le rang « article » est traduit comme le rang « compte » (même
  recherche d'équivalence, même filtre de genre). Alternative : garder C-4a-9 et accepter le défaut du compte
  (écartée : faux muet). **Change une règle de l'Epic 85** (85-4a C-4a-9 ; 85-4a C-4a-24 délègue l'extension à 86-4a ;
  test d'AC-17 de 85-4a, 85-4b texte de provenance, conception § 1.3 à relire) : à transmettre ; l'extension « pour
  toutes les méthodes » (et non la seule TDFN que vise C-4a-24) reste à confirmer par le Project Lead. Réversible : oui.
- **C-4a-3** *(validation P1)* — **Dérogation à la règle de splitting rétablie** : dix modules métier, motif C-0-15 ;
  deux temps ordonnés, revue complète de chacun (section *Dérogation à la règle de splitting*). Alternative : un second
  découpage, écarté par la borne de dix stories (C-0-15, C-0-18). Réversible : oui.
- **C-4a-4** *(validation P1)* — **Une seule fonction de répartition : `repartir_au_plus_fort_reste` de 85-3** (AC-5,
  AC-14) ; la fiche d'origine en écrivait une seconde (« plus grand reste », nom que 85-3 écrit « plus fort reste »). Pour le solde, parts exactes `montant ×
  brut_du_code ÷ Σ bruts`, Σ des lignes = montant soldé ; `write_off_vat_shares` de 85-5 n'est pas réemployée : ses
  parts séparent base et TVA et laissent un reliquat à la nature, deux choses qu'il n'y a pas en TDFN. Réversible : oui.
- **C-4a-5** *(validation P1)* — **Avertissements de taux net relayés aussi par l'avoir et le solde du cas (a)** (AC-11) :
  leurs lignes de débit portent le code d'activité, le taux manquant rend le formulaire non calculable ; les avertissements
  base × taux de l'Epic 81 restent non repris pour eux (85-5 C-5-8). Réversible : oui.
- **C-4a-6** *(validation P1)* — **Étape 0 de la décision de 85-5** (AC-13) : la forme de la vente se lit avant les
  quatre étapes de 85-5, par `sale_entry_lines` ; sans cela le cas (c) est inatteignable (étapes 2 et 3 : TVA
  recalculée, jamais créditée) et le cas (b2) rend une raison `origin_not_coded` réservée à la date effective.
  Alternative : un second point de décision dans le dépôt de l'avoir (écartée : deux décisions). Réversible : oui.
- **C-4a-7** *(validation P2)* — **La raison `Received` porte la forme de la méthode ; l'accesseur
  `est_assujetti_en_methode_effective()` reste exact** (AC-2). Contexte : la remédiation P1 (C-4a-1) range TDFN et
  forfait en reçu sous `NonServi(Received)` ; or 85-4a (AC-8, C-4a-26) dérive de ce verdict l'accesseur « assujetti en
  méthode effective », vrai pour `NonServi(Received)`, que lit l'étape 1 de 85-5 (`origin_not_coded`) — vrai à tort
  pour une date TDFN en reçu. Option retenue : `RaisonNonServi::Received { tdfn: bool }`, `code()` = `"received"`
  dans les deux cas, accesseur faux pour `tdfn: true` et pour `ServiParTdfn` ; verdict servi en **variante
  distincte** plutôt que `Servi { tdfn }` (écarté ; 85-4a AC-8 prévoit la variante distincte) : une variante neuve rougit dans tout `match`
  exhaustif, un champ neuf passe sous `Servi { .. }`. Alternatives : garder `NonServi(NetTaxRate)` pour la TDFN en reçu
  (écartée par C-4a-1) ; une raison `ReceivedTdfn` au code `"received"` (équivalente, deux variantes pour un code).
  Transmission : 85-5 AC-1 étape 1 lit l'accesseur, non `Servi | NonServi(Received)` écrit à la main. Réversible : oui
  (calcul pur, aucune donnée).
- **C-4a-8** *(validation P2)* — **Rang de ligne des avertissements de taux net relayés** (AC-11) : converti par la
  règle de 85-4a AC-6 pour la facture, la même sur les lignes de l'avoir, et, pour le solde (aucune ligne de
  document), sur les lignes de la facture soldée (registre C-0-25 ; la P2 retirait `line` au solde). Contexte : relus de l'écriture, ils portent le rang d'écriture, que l'écran de 86-4b (C-4b-7) ne doit pas
  reconvertir. Alternative : rendre le rang d'écriture et laisser l'écran convertir (écartée : seconde règle côté
  écran, sans les données). Réversible : oui (forme de sortie). *(Complété à la validation P3 : C-4a-9 ; « retiré pour
  le solde » remplacé à la validation P4 par la position de la facture soldée, registre C-0-25.)*
- **C-4a-9** *(validation P3, **révisé à la validation P4** : le registre C-0-25 prime)* — **`line` = position dans le
  document, solde compris, sans champ neuf ; provenance `article` assumée** (AC-11, AC-9). Contexte : la remédiation P2
  (C-4a-8) retirait toute position au solde ; la P3 avait ajouté un champ `documentLine`, que 86-4b a retiré de son côté
  (C-4b-7, P4) et que le registre C-0-25 écarte. Option retenue : `line` porte, pour la facture, l'avoir et le solde, la
  position de la première ligne chiffrée du document dont le code est celui du groupe (règle de 85-4a AC-6) ; pour le
  solde, ce document est la **facture soldée**. Alternatives : un champ `documentLine` à côté de `line` (écartée par
  C-0-25 : deux champs pour une position, et l'enveloppe de 85-4a AC-6 suffit) ; `line` absent au solde (écartée : l'écran
  n'aurait aucune ligne à nommer, et un texte sans ligne serait un second libellé). Provenance : le code d'article traduit
  garde `article`, le code du compte traduit rend `equivalence` (85-4a) — règle pour la lisibilité de l'écran, sans effet
  sur l'écriture. Réversible : oui (forme de sortie).

- **C-4a-10** *(reprise de l'Epic 85, 2026-12-17)* — **Pas de `ventiler_tva_comprise` : une variante de l'assembleur de 85-4a** (AC-5).
  Contexte : le `Pied` livré par 85-3 porte `par_code[]` par (compte, code) avec la TVA déjà répartie ; l'assembleur
  `assembler_vente_codee` en tire les bases. Option retenue : base = `net + tva` de la part, `LigneDeVenteCodee.tva` en `per_line`.
  Alternatives : la fonction d'origine (écartée : seconde répartition qui peut diverger du pied, du PDF et de l'avoir, et fonction de plus à tenir) ;
  retirer la TVA d'une écriture générée (écarté, C-4-1). Réversible : oui (calcul pur).
- **C-4a-11** *(reprise)* — **SANSIP en TDFN** : non proposé (`offert_a_la_methode`), admis s'il est choisi, avec le refus existant
  d'une TVA saisie sous ce code (AC-17). Alternative : lever le refus en TDFN (écartée : retouche une règle de 85-7a pour un cas que
  la proposition n'amène pas ; une ligne sans code est admise). Réversible : oui.
- **C-4a-12** *(reprise)* — **Étape 0 de la décision** : fonction pure en tête de `ETAPES`, lisant la forme de la vente que l'appelant a
  calculée une fois (`forme_de_la_vente`) ; une variante de `Suite` et de `DecisionDiminution` pour le cas (c). Alternative : un second
  point de décision (écartée par C-4a-6). Réversible : oui.

- **C-4a-13** *(validation P8)* — **Cas (c) à une date non assujettie : repli sans avertissement** (AC-13, AC-15, test 25). Contexte : la fiche
  rendait `sale_method_differs` pour les trois sorties du cas (c) ; or `documentMethod` (« méthode à la date du document ») n'existe pas à une
  date non assujettie (`StatutTva::NonAssujetti` ne porte aucune méthode), et l'Epic 85 rend la date non assujettie sans avertissement (son
  C-0-4, `etape_service`). Option retenue : l'écriture du cas (c) est celle de 86-4a (miroir de bases sans code), l'avertissement n'est rendu
  qu'en date effective (`documentMethod = "effective"`) ; en reçu, la raison `received` ; non assujettie, aucun. Alternative : un
  `documentMethod` nul (écartée : un avertissement sans sa donnée principale, que l'écran de 86-4b ne saurait dire). Réversible : oui.

- **C-4a-14** *(développement)* — **Relais des avertissements de taux net avant 86-3** (AC-11). Contexte : 86-3, qui ajoute
  `VAT_NET_RATE_MISSING` et `VAT_NET_RATE_METHOD_MISMATCH` à `create_in_tx`, n'est pas développée ; aucun de ces codes
  n'existe. Option retenue : le relais est écrit (prédicat `CodeAvertissementTva::est_de_taux_net`, `match` exhaustif
  aujourd'hui `false` partout, que 86-3 complète en ajoutant ses variantes ; filtre et conversion de `line` par la fonction
  de 85-4a) ; le test 14 et la mutation 24 se jouent à l'intégration de 86-3. Alternatives : écrire les codes de 86-3 ici
  (écartée : noms partagés de 86-3, conflit certain) ; ne rien relayer (écartée : l'avoir et le solde perdraient l'avis
  le jour où 86-3 arrive). Réversible : oui.
- **C-4a-15** *(développement)* — **`saleForm` et `saleHasActivityCode` au détail seulement** (AC-22) : ajoutés par la route
  `GET /invoices/{id}` (service `forme_de_la_vente`, `detail` intact pour l'outil MCP) ; les réponses des gestes (règlement,
  solde, réaffectation de projet) ne les portent pas, et les deux tests d'égalité « réponse = GET » les retirent du GET comme
  `unpaidReminderFees`. Alternative : les calculer dans chaque réponse (écartée : une lecture de l'écriture par geste, pour un
  champ que seul le dialogue de solde lit). Réversible : oui.
- **C-4a-16** *(développement)* — **Solde : la ventilation TDFN s'applique au cas (a) et au cas (c)**, non à toute vente de
  forme TDFN : une vente d'exportations seules (forme TDFN sans code d'activité) soldée à une date effective suit l'Epic 85
  (parts sans TVA, `untaxed_part`), comme l'avoir (AC-13 : « Une vente en TDFN sans code d'activité suit, hors de la branche
  TDFN, l'écriture ordinaire de l'Epic 85 »). Le statut de la date du solde est lu une fois, plus tôt, et passé à la
  décision. Réversible : oui.
- **C-4a-17** *(développement)* — **Inventaire de l'AC-19 recompté** : 30 appels dans 15 fichiers ; les 4 appels de
  `vat_recoding.rs` relevés par la fiche sont sous `#[cfg(test)]`. Un fichier qui mêle deux classes porte la classe de son
  appel de document, le motif nomme les autres (le test fige le nombre par fichier, non par site).
- **C-4a-18** *(développement)* — **Tests prescrits reportés** : 22 (deux sociétés : la fixture seed n'en monte qu'une ;
  l'isolation repose sur le `company_id` de chaque lecture, inchangée), 23 (aucun chemin ne relit une écriture validée :
  aucune migration, aucune réécriture), 24 (période déposée : refus existant traversé, montage de dépôt TDFN à écrire), 26
  (autoliquidation en TDFN, sans changement de code) — à reprendre en revue ou en 86-4b. Réversible : oui.

### Questions produit

- **Q-4-1** — **Ligne de vente sans code en TDFN : refus ou avertissement ?** *Réponse retenue* : refus à la
  validation (AC-8), comme l'Epic 85 en effective (C-0-8 de l'Epic 85) ; brouillon libre. *Certitude* : le décompte
  TDFN compte une base **par code d'activité** lue au grand livre (86-5a1) ; une ligne sans code n'entre dans aucune
  activité, la déclaration serait fausse sans signe visible. La conception (§ 1.3) ne liste pas ce refus : il vient de
  l'Epic 85 et s'étend ; `details` nomme la ligne et, si la société n'a aucune activité, dit d'en créer une. Réversible.
- **Q-4-2** — **Avoir ou solde dont la vente est d'une autre forme que sa date** (art. 41 LTVA ; art. 79, 81 OTVA) :
  *réponse retenue* — l'écriture contre-passe la vente telle qu'elle est écrite (C-4-6), sans code, avec
  avertissement ; la diminution n'est pas comptée au décompte de sa date et se reprend par le recodage ; **à
  confirmer** par le décideur TVA (`droit-tva.md` § 4.2 ne traite pas les diminutions après un changement de méthode).
  *(Le manuel de 86-4b la dit « règle à confirmer ».)*
- **Q-4-3** — **Escompte et perte en TDFN** : *réponse retenue* — au débit du compte de la nature, codés du code
  d'activité de la vente, répartis au prorata TVA comprise, sans TVA séparée (Q-0-2) ; leur report au 235 relève de
  86-5a1.
- **Q-4-4** — **Facture fournisseur : faut-il garder le code d'impôt préalable « pour mémoire » en TDFN ?** *Réponse
  retenue* : non — un code non valide pour la méthode est refusé (rang 4), la ligne reste sans code ou porte un code
  valide (acquisition) ; la TVA facturée reste sur la ligne de document (`vat_amount`).
- **Q-4-5** — **Impôt sur les acquisitions et TVA d'importation en TDFN** : **tranchée** (reprise du 2026-12-17). La conception ne traite pas
  l'acquisition en TDFN (§ 1.4 et § 12, 6.2 : ventes seulement) : la réponse suit 86-3 Q-3-2 (ligne `base` d'acquisition, sans
  ligne de TVA) et 86-5a1 (base au 38x, taux légal, `exact_tax` simple `3xx + 38x + 415`). La ligne d'acquisition s'écrit **en charge, au montant brut de la pièce, en
  rôle `base` avec son code d'acquisition**, sans ligne de TVA ni d'impôt préalable ; **l'impôt sur les acquisitions se calcule au
  formulaire**, à la date de la ligne, au **taux légal** (non au taux net), sur la base de cette ligne (86-5a1, ligne `base`
  d'acquisition ; 86-3 Q-3-2), sans déduction d'impôt préalable. La TVA d'importation (ligne de TVA seule) s'écrit en charge non codée
  (« die Ermittlung der Vorsteuer entfällt »), hors formulaire. Exemple chiffré : acquisition de 1 000.00 à l'étranger, taux légal
  8,1 % → charge 1 000.00 ; impôt dû 81.00 au chiffre 38x ; aucun impôt préalable, aucun impôt au taux net sur cette ligne.
  **Décision du décideur TVA (registre 566f7b0f7)**, entrée « Décision du décideur TVA sur Q-5a-4 » (= Q-5a-4 de
  86-5a1) : impôt sur les acquisitions au taux légal à la date, déclaré au formulaire, sans déduction (art. 45 et 37
  LTVA, Info TVA 12) ; la TVA d'importation en charge suit l'absence de déduction de la TDFN (art. 37 LTVA).
  `droit-tva.md` ne traite encore ni l'un ni l'autre sous la TDFN — point à ajouter à son § 11. Aucune constante de
  droit n'est écrite ici.

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, 2026-12-17/18.

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-86/e864a/` (`clippy-1` à `clippy-5`, `complet-1` à `complet-3`,
`cible-1`, `mut-12-27`, `final`, `front` `final`, `e2e-final`).

### Completion Notes List

- **Gates réellement exécutés, au dernier commit de code `cb0f55c25`** : `cargo fmt --all -- --check` vert ; clippy
  `--workspace --all-targets -D warnings` vert (`clippy-5`) ; nextest complète (profil ci, `final`, dev4) **9181 exécutés,
  9181 passés, 31 ignorés** ; gate frontend (`front.sh 4a final`) : check, lint-i18n-ownership, test:unit (**527 fichiers,
  9322 tests**), build — tous rc=0 (aucun fichier frontend modifié : non-régression) ; E2E partiel (`e2e-final`, port 3863,
  fr_CH) : `invoices`, `credit-notes`, `invoice-write-off`, `invoice-validation-pdf`, `supplier-invoice-vat-codes`,
  `supplier-invoices`, `supplier-invoice-draft-cycle` — **46 passés**. Runs intermédiaires : `complet-1` et `complet-2`
  inexploitables (binaires de test effacés en cours de run par un autre worktree sur la cible partagée), `complet-3`
  16 échecs (tests d'avant 86-4a qui supposaient la TDFN non servie, corrigés), `cible-1` 1184/1184 après correction.
  Aucune capture : story serveur, aucun contrôle visible.
- **Revue de code P1** (remédiation `aea02d83a`) : HIGH-1, MEDIUM-1 à 3 et les LOW du périmètre corrigés ; tests 22, 23,
  24, 26 écrits (C-4a-18 caduc) ; mutations exécutées (Change Log). Gates de la remédiation : clippy
  `-D warnings` vert (`clippy-p1b`), ciblée `p1-cible` 2715/2715, nextest complète `review-p1` (profil ci, dev4) **9189 exécutés, 9189 passés, 31 ignorés** ; fmt `--check` vert ; ni front
  ni E2E (aucun fichier frontend touché, aucun écran changé).
- **Étape 0** : voir le Change Log (entrée du développement), lignes lues citées.
- **AC-1** : `VatMethod::impot_au_decompte` **posé ici** (86-3 non développée, autorisé par l'AC-1), `vat_codes.rs` ; les trois
  `matches!` restants convertis (`vat_lines.rs` rang 5, `vat_recoding.rs` `raison_d_ecriture`, et `vat_activities.rs`
  `valider_taux_net` de 86-1a, troisième site non listé par la fiche) ; `service_documents_codes` l'appelle.
- **AC-2** : `ServiceDocumentsCodes::ServiParTdfn`, `RaisonNonServi::Received { tdfn }` (seule variante restante),
  accesseur `est_assujetti_en_methode_effective()` faux pour la TDFN (convenue ou reçue) ; tous les `match` exhaustifs
  convertis (sale/supplier `exige`, `invoices.rs` deux sites, `etape_service`, `forme_ecriture_achat`, avertissement de
  l'écriture actuelle d'achat) ; `parts_des_lignes` lit toujours le statut (mutation 27 constatée rouge).
- **AC-3 à AC-7** : `EcritureTva { Effective, Tdfn }` passé à `generate_coded_invoice_journal_lines` et au recoupement du
  miroir (`RecoupementVente.ecriture`) ; `assembler_vente_tdfn` (`kesh-core`, même module) partage avec
  `assembler_vente_codee` la lecture du pied (`PartsDuPied`, aucune seconde répartition) ; `LigneDeVenteCodee.tva`
  calculée par `line_vat_amount`, garde Σ = `CodePied.tva`.
- **AC-8** : `VAT_CODE_REQUIRED` exigé en `Servi | ServiParTdfn` côté vente, `Servi` seul côté achat.
- **AC-9** : rien à écrire ; test 6 par la route de proposition.
- **AC-10** : PDF inchangé (`kesh-qrbill` non touché) ; test 28 lit la forme de `format_vat_rate`.
- **AC-11** : relais générique : `CodeAvertissementTva::est_de_taux_net()` (`match` exhaustif, `false` partout tant que
  86-3 n'ajoute pas ses deux codes) et `sale_documents_vat::avertissements_de_taux_net` (réemploie
  `avertissements_de_l_ecriture`, `line` = position dans le document), appelés par l'avoir et le solde ; la facture
  relaie déjà tous les avertissements de l'écriture. **Écart** : test 14 non écrit (C-4a-14).
- **AC-12 à AC-15** : `diminutions_tva` : `FormeVente`, `forme_de_la_vente` (lit `vat_codes.activity_id` des codes des
  lignes déjà lues), `etape_0` en tête de `ETAPES` (`[Etape; 3]`), `Suite::MiroirSansCode`,
  `DecisionDiminution::MiroirSansCode`, avertissements `sale_method_differs` et `expense_nature_account` ; avoir : lignes
  de la vente lues **avant** `sale_vat_lines`, `expected` vide pour une vente en TDFN, cas (c) = miroir recoupé, codes
  retirés ; solde : `bases_tdfn_du_solde` (`repartir_au_plus_fort_reste` de 85-3), statut lu une fois et gardé dans
  `VentilationDuSolde` (C-4a-16).
- **AC-16 à AC-18** : `FormeEcritureAchat::Tdfn` (une charge au brut par ligne, codée en `base` si la ligne porte un code,
  aucun compte de TVA).
- **AC-19** : `crates/kesh-db/tests/ecritures_de_documents_closes.rs` (trois tests : inventaire, liste des écrivains,
  lecteur sur source synthétique). **Écart** : l'inventaire de la fiche comptait `vat_recoding.rs` 4 appels ; ils sont tous
  sous `#[cfg(test)]` (`vat_recoding.rs:1801`) : 30 appels de production, 15 fichiers (C-4a-17).
- **AC-22** : `saleForm` et `saleHasActivityCode` au `GET` d'une facture émise (`services::factures::forme_de_la_vente`,
  `detail` non modifié) ; lecture par `invoice_settlements::lire_sale_entry_lines` (corps du lecteur unique, sans la sonde
  de comptage M10 de 85-5).
- **AC-23** : `docs/api-external.md` (factures, factures fournisseur, solde, avoir, tableau des refus).
- **AC-24** : aucune clé serveur, aucun changement de `errors.rs` ni des catalogues.
- **Tests existants adaptés** (raisons `net_tax_rate`/`flat_rate` retirées, TDFN servie) : `achat_vecteurs.rs`,
  `vat_lines_documents_tests.rs`, `diminutions_tva.rs` (unitaires et `tests/`), `diminutions_codees_e2e.rs`,
  `supplier_invoice_vat_codes_e2e.rs`, `invoice_vat_codes_e2e.rs`, `vat_pairing_e2e.rs` et `common::tva::valider_sans_codes`
  (patron « année non servie » : la TDFN y est remplacée par les contre-prestations reçues), `invoice_settlement_response_e2e.rs`
  et `project_reassignment_e2e.rs` (champs du détail retirés avant la comparaison, comme `unpaidReminderFees`),
  `lettering_documents_backfill.rs` (tables du réglage TVA posées le temps de la fixture : la vue d'une facture fournisseur
  lit le statut même sans code).
- **Mutations exécutées** : 12 (`expected` au taux légal pour une vente en TDFN) → rouges `avoir_tdfn_annule…` et
  `avoir_vente_de_forme_differente` (`409 SALE_VAT_NOT_FOUND`) ; 27 (raccourci de `parts_des_lignes`) → rouge
  `achat_tdfn_sans_impot_prealable` (part déductible 8 au lieu de 0) ; journal `mut-12-27`. Les autres mutations ne sont
  pas exécutées : la correspondance test ↔ mutation est écrite dans les commentaires des tests (non vérifiée par exécution).
- **Tests prescrits non écrits** (écarts, C-4a-14, C-4a-18) : 14 (dépend de 86-3), 22 (deux sociétés), 23, 24 (période
  déposée), 26 (autoliquidation en TDFN).
- **Commit de code** : le premier porte `refs #396` (issue de l'Epic 85) au lieu de `refs #397` (Epic 86) ; pas d'amend
  permis, signalé.
- **Un fichier source édité par `sed -i`** (une substitution d'un jeton, `mut warnings` dans
  `invoice_settlements_write.rs`), contre la consigne ; résultat identique à l'édition par l'outil, signalé.

### File List

- `crates/kesh-core/src/accounting/{vat_codes,vat_lines,vat_lines_documents,vat_lines_documents_tests,vat_recoding,vat_recoding_tests,vat_activities,purchase,pied}.rs`
- `crates/kesh-core/tests/achat_vecteurs.rs`
- `crates/kesh-db/src/repositories/{invoices,credit_notes,diminutions_tva,sale_documents_vat,supplier_documents_vat,invoice_settlements,invoice_settlements_write,supplier_invoices}.rs`
- `crates/kesh-db/tests/{diminutions_tva,lettering_documents_backfill}.rs`, `crates/kesh-db/tests/ecritures_de_documents_closes.rs` (neuf)
- `crates/kesh-api/src/routes/invoices.rs`, `crates/kesh-api/src/services/factures.rs`
- `crates/kesh-api/tests/documents_tdfn_e2e.rs` (neuf), `crates/kesh-api/tests/{common/tva,diminutions_codees_e2e,invoice_settlement_response_e2e,invoice_vat_codes_e2e,project_reassignment_e2e,supplier_invoice_vat_codes_e2e,vat_pairing_e2e}.rs`
- `docs/api-external.md`

## Change Log

- 2026-12-10 — **Découpage (C-0-17)** — fiche née du découpage de la story 86-4 (`86-4-documents-tdfn.md`, dont le
  Change Log garde l'historique entier, non réécrit ici). Historique résumé de 86-4 : fiche créée (mode non
  interactif) ; **validation P1** (passe complète) : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW, remédiés ; **validation P2
  ciblée** sur la remédiation de la P1 : 0 CRITICAL, 1 HIGH, 3 MEDIUM, 5 LOW, remédiés, **trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) — contrepartie (2) de C-0-15, découpage décidé par l'orchestrateur
  (C-0-17). Cette fiche reçoit la partie serveur : anciens AC-1 à AC-21, AC-22 (c) part serveur, AC-23, AC-24 part
  serveur, AC-26 (table « Correspondance des critères » : 25 AC), tests 1 à 23, intégration `kesh-api` et garde de
  l'AC-19, mutations 1 à 18, inventaire de l'AC-19, choix C-4-1 à C-4-8, C-4-10 à C-4-13 (C-4-10 et C-4-13 communs avec
  86-4b), questions Q-4-1 à Q-4-5. Renvois précisés : 86-1 → 86-1a (activité, `activity_id`, taux nets, prédicat) ou
  86-1b (codes et équivalences proposés) ; 86-7 → ex-86-7 (epic « Comptabiliser et payer ») ; 86-8 → ex-86-8 (Epic 87).
  Section « Dérogation » retirée (cinq modules, C-4-10). Aucune passe de validation propre à 86-4a encore. Statut
  `drafted`.
- 2026-12-10 — **Validation P1** (passe complète, contexte frais) : **0 CRITICAL, 1 HIGH, 6 MEDIUM, 8 LOW**, tous
  remédiés. Lu : les fiches 85-1, 85-3, 85-4a, 85-5, 85-6, 85-7a de l'Epic 85 (worktree `e85-epic`, lecture seule), les
  sœurs 86-1a, 86-1b, 86-3, 86-4b, 86-5a1, le code de la branche (lignes citées reprises une à une : `vat_codes.rs:120`,
  `vat_lines.rs:247`/`:556`/`:595`, `vat_recoding.rs:186`, `invoices.rs:2077`/`:2223`/`:2580`/`:2596`,
  `credit_notes.rs:274`/`:396`/`:761-799`, `invoice_settlements_write.rs:618`/`:805`, `supplier_invoices.rs:147`/`:2075`/`:2306`,
  `journal_entries.rs:535`/`:934-948`/`:1093`, `kesh-qrbill/src/pdf.rs:791`) ; l'inventaire de l'AC-19 recompté au code :
  32 sites, tous retrouvés, `accounts.rs:5228` et `:5283` sont sous `#[cfg(test)]`, `retry.rs:148` est un commentaire —
  la remédiation P2 (liste close) est **juste** ; les remédiations P2 de l'AC-12 (recoupement au taux net : signe de
  l'arrondi vérifié sur `generate_invoice_journal_lines_rounded` et `credit_notes.rs:773-792`) et de l'AC-13 (forme lue
  sur l'écriture) sont justes au code, mais le cas (c) n'était pas intégré à l'ordre de décision de 85-5 (M3, recyclé).
  **Remédié** : (H1) AC-2 écrit la condition par `service_documents_codes` de 85-4a (variante `ServiAuTauxNet`, TDFN et
  forfait en reçu → `NonServi(Received)`, `match` exhaustifs, `VAT_CODE_REQUIRED` vente/achat), C-4a-1 ; (M1) AC-5, AC-14,
  test 5 : `repartir_au_plus_fort_reste` de 85-3, aucune fonction de répartition écrite, C-4a-4 ; (M2) AC-9 : l'équivalence
  au rang « article » **change** 85-4a C-4a-9 (« sans équivalence »), forme de l'entrée, test 6 (article réduit), C-4a-2 ;
  (M3) AC-13 : étape 0 de la décision de 85-5, lecture par `sale_entry_lines`, test 25, C-4a-6 ; (M4) section
  « Dérogation à la règle de splitting » rétablie (dix modules métier, motif C-0-15, deux temps), C-4a-3 ; (M5) AC-10 et
  test d'API : plus de littéral « 8.1 », la forme de 85-6 (C-0-21) ; (M6) AC-20 : test 24 et mutation 22. LOW : AC-1
  (prédicat posé par 86-3, C-3-23), AC-11 (relais de taux net par l'avoir et le solde, C-4a-5), AC-6 (catégorie sans
  taux), AC-13 (rôle `tax_deferred`), AC-17/18 (ligne de TVA seule sans code requis), AC-19 (détection, `cfg(test)`,
  `update`/`delete_*` hors liste), AC-21 (« recodage (82-3) », reprise croisée), AC-24 (forme de 85-4a AC-16). Reprises
  croisées de la liste appliquées (86-3 P2 : AC-1 et l. « recodage » ; découpage de 86-4 : décompte par module métier).
  Mutations 19 à 22, tests 24 et 25 ajoutés (relevés en Change Log à la fin du développement). Statut : `drafted`
  (un HIGH et six MEDIUM au-dessus de LOW ; une passe de plus est requise).
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `0140eca46`) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW**, tous remédiés. Relu contre les fiches de l'Epic 85 à
  leur dernier état (worktree `e85-epic`, lecture seule : 85-4a jusqu'à sa P6 — AC-8, AC-9, C-4a-9, C-4a-24, C-4a-26 —,
  85-5 jusqu'à sa P7 — AC-1, C-5-13 —, 85-3 — AC-4, `repartir_au_plus_fort_reste`) et 86-3 (forme de
  `VAT_NET_RATE_MISSING`), 86-4b (AC-4, C-4b-7), 86-5a1. Justes : H1 (sauf ce qui suit), M1 (contrat et départage de
  85-3 conformes), M3 (ordre des étapes de 85-5 AC-1 relu), M4, M5, M6. **Remédié** : (M1, **recyclé** de H1 de la P1)
  TDFN ou forfait en reçu → `NonServi(Received)` rendait vrai l'accesseur `est_assujetti_en_methode_effective()` de
  85-4a (C-4a-26), d'où un `origin_not_coded` à tort à l'étape 1 de 85-5 — la raison porte désormais la forme
  (`Received { au_taux_net }`), accesseur exact, variante distincte motivée contre `Servi { au_taux_net }` (AC-2, T1,
  test 1, mutation 23, Dépendances, C-4a-7) ; (M2, recyclé de L2 de la P1 pour l'avoir et le solde, d'origine pour la
  facture) rang de ligne des avertissements de taux net relayés (AC-11, test 14, mutation 24, C-4a-8). LOW : mention
  « 86-4b n'en reçoit aucune [mutation] » corrigée (reprise 86-4b P1) ; AC-9 `source = "article"` et renvois à 85-4a
  C-4a-24 et au test d'AC-17 (non « test M1 ») ; renvois 86-5a → 86-5a1, 86-6 → ex-86-6 ; listes des deux temps
  (AC-10 compté deux fois, mutation 11 absente) ; `Err` de `repartir_au_plus_fort_reste` → `DbError::Invariant` ;
  AC-16 : le `(net, tva, brut)` est ce que lit 86-4b AC-7. Valeurs grepées dans la fiche après chaque patch
  (`86-5a`, `86-6`, `test M1`, `reçoit aucune`, `NonServi(Received)`, `est_assujetti`). AC-10 renvoie au formateur
  unique du registre (C-0-24 ; AC-24 le citait déjà). Statut : `drafted` (deux MEDIUM
  au-dessus de LOW ; une passe de plus est requise).
- 2026-12-10 — **Validation P3 (ciblée sur la P2)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `cc6eede52`) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous remédiés. Relu contre les fiches de l'Epic 85 à leur
  dernier état (85-4a AC-6, AC-8, C-4a-26, Q-4a-p7-1 ; 85-5 AC-1 étapes 1 à 3, reprises déjà faites par 85-5 : l'accesseur
  est lu, aucune variante énumérée), 86-3 (forme des avertissements), 86-4b (AC-4 (i), C-4b-7 : dépendance sur `documentLine`),
  et les reprises croisées visant 86-4a (« Depuis 86-4b P2 » et « P3 »). Justes : M1 de la P2 (accesseur exact, variante
  `ServiAuTauxNet` distincte, `Received { au_taux_net }` ; cohérent avec 85-5 AC-1 étape 3, `raison.code()` = `received`),
  les renvois, le décompte des deux temps (24 mutations, tests 1 à 25 tous attribués), `Err` de la répartition →
  `DbError::Invariant`. **Remédié** : (M1, **recyclé** de la remédiation M2 de la P2) la P2 rendait `line` converti et
  retirait toute position au solde, en déclarant satisfaite la dépendance de 86-4b AC-4 ; or 86-4b (C-4b-7, P3) lit
  `documentLine`, dont le solde nomme la facture soldée — AC-11 rend désormais `documentLine` pour la facture, l'avoir et le
  solde, `line` égal pour facture et avoir, absent pour le solde (AC-11, test 14 — cas d'un code répété —, mutation 24, T3,
  Dépendances, C-4a-9). LOW : AC-10 citait `kesh_i18n::formatting::format_vat_rate`, que 85-4a P7 a déplacé dans `kesh-core`
  (`kesh_core::accounting::vat_lines::format_vat_rate`, Q-4a-p7-1) ; AC-9 : la provenance `article` d'un code traduit, contre
  `equivalence` au rang « compte », est motivée (reprise 86-4b P2, C-4a-9). Valeurs grepées dans la fiche après chaque patch
  (`kesh_i18n`, `formatting::`, `rang d'écriture`, `line`, `documentLine`, `C-4a-9`). Statut : `drafted` (un MEDIUM au-dessus
  de LOW, recyclé : une passe de plus est requise).
- 2026-12-10 — **Validation P4 (ciblée sur la P3)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `654b6d09a`, sous l'arbitrage du registre C-0-25) : **0 CRITICAL, 0 HIGH, 1 MEDIUM, 2 LOW**, tous remédiés.
  **Remédié** : (M1, **recyclé** de la remédiation M1 de la P3) la P3 ajoutait un champ `documentLine` et laissait `line`
  absent au solde ; le registre C-0-25 et 86-4b (C-4b-7, P4 : « nom `documentLine` retiré », l'écran recopie `line`) l'écartent,
  si bien que 86-4a rendait un champ que 86-4b ne lit plus et ne rendait pas, pour le solde, le `line` que 86-4b recopie.
  AC-11 : `line` = position dans le document de la première ligne **chiffrée** du code du groupe (règle de 85-4a AC-6),
  pour la facture, l'avoir et le solde (la facture soldée), aucun champ neuf ; test 14, mutation 24, T3, Dépendances
  (86-4b), C-4a-8 annoté, C-4a-9 révisé. LOW : (L1) test 14 n'exerçait pas le mot « chiffrée » (une ligne à zéro du code
  avant la ligne chiffrée) — cas ajouté ; (L2) le cas du solde n'avait pas de valeur attendue discriminante — cas
  « code A puis code B → `line = 2` » ajouté. Reprises croisées visant 86-4a relues (« Arbitrage C-0-25 », « Depuis 86-4a
  P3 ») : appliquées ; les plus anciennes l'étaient déjà. Valeurs grepées dans la fiche après chaque patch
  (`documentLine`, `absent pour le solde`, `retiré pour le solde`, `sans \`line\``) : restes voulus seulement (C-4a-8
  annoté, C-4a-9 révisé, AC-11 et test 14 qui l'excluent, Change Log P3). Statut : `drafted` (un MEDIUM au-dessus de
  LOW, recyclé : une passe de plus est requise).
- 2026-12-10 — **Validation P5 (ciblée sur la P4)** (passe ciblée, contexte frais ; une lentille : la remédiation du
  commit `ea7882316`) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW**, remédié. La remédiation P4 est juste : AC-11, test 14,
  mutation 24, T3, Dépendances et C-4a-9 disent tous `line` = position dans le document de la première ligne chiffrée du
  code du groupe, solde compris, sans champ `documentLine`, conformément au registre C-0-25 et à 86-4b (C-4b-7, AC-4 (i)) ;
  la règle citée (lignes chiffrées, `line_total > 0`) est celle de 85-4a AC-6. **Remédié** : (L1) le corps de C-4a-8
  disait encore « retiré pour le solde » (seule une annotation en fin d'entrée le corrigeait) — corps réécrit. Valeurs
  grepées dans toute la fiche (`documentLine`, `retiré pour le solde`, `absent pour le solde`, `rang d'écriture`) : restes
  voulus seulement (AC-11, test 14 qui excluent `documentLine`, C-4a-9 révisé, Change Log P3 et P4). Reprises croisées
  visant 86-4a : toutes appliquées. Aucun MEDIUM : statut `ready-for-dev`.

- 2026-12-17 — **Validation PP6 (reprise de l'Epic 85)** (passe de reprise, modèle B ; contexte frais ; lecture seule du code, aucune
  compilation) : **0 CRITICAL, 1 HIGH, 5 MEDIUM, 4 LOW**, remédiés dans la fiche ; rapport `86-4a-reprise-p1.md`. Lu : fiches et code
  des Epics 85-1, 85-3, 85-4a, 85-5, 85-6, 85-6b1, 85-7a, 85-8a1, 85-8a2 (`vat_lines_documents.rs`, `pied.rs`, `purchase.rs`,
  `diminutions_tva.rs`, `sale_documents_vat.rs`, `supplier_documents_vat.rs`, `invoices.rs`, `credit_notes.rs`,
  `invoice_settlements_write.rs`, `pdf.rs`), registres 85 (C-0-4, C-0-13, C-0-15) et 86, reprises croisées et points E86-12 à E86-28.
  **Remédié** : (H1) AC-5 : `ventiler_tva_comprise` répartissait une seconde fois une TVA que le pied répartit déjà par (compte, code) et
  ignorait la forme `per_line` de l'assembleur de 85-4a → `assembler_vente_au_taux_net`, C-4a-10, tests 2, 3 ; (M1) AC-2 : sites exhaustifs
  relevés au code (dix sites, tests existants à adapter) ; (M2) AC-9, T1, test 6, C-4a-2, Dépendances : le rang « article » est déjà
  traduit par 85-4a (registre 85 C-0-15) ; (M3) AC-12/13 : structure réelle de la décision (`ETAPES`, `Suite`, `DecisionDiminution`),
  champs de contexte, réordonnancement de `sale_vat_lines` dans l'avoir (`credit_notes.rs:697`), C-4a-12 ; (M4) AC-24 : les raisons n'ont aucun
  message serveur (clés d'écran, 86-4b), tests e2e existants à adapter ; (M5) AC-19 : `reversed_by` fausse le lecteur du garde, inventaire
  recompté (34 appels) ; (L) lignes citées reprises (AC-1, AC-3, AC-7, AC-10, AC-12, AC-14, AC-16, AC-18), achat par
  `FormeEcritureAchat::AuTauxNet` (AC-16), SANSIP et autoliquidation (AC-10, AC-17, C-4a-11, tests 26-27), AC-11 réemploie
  `avertissements_de_l_ecriture`. Q-4-5 tranchée. Statut `drafted` (HIGH et MEDIUM remédiés : une passe ciblée suivra).
- 2026-12-17 — **Validation P7 (passe ciblée, modèle A)** (contexte frais ; une lentille : la remédiation du commit `87e18ba76` ;
  lecture seule du code, aucune compilation) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 7 LOW**, tous remédiés dans la fiche. Lu en entier :
  `pied.rs`, `vat_lines_documents.rs`, `diminutions_tva.rs` ; `credit_notes.rs` (`:374-470`, `:670-760`, `:940-1070`, `:1083-1095`,
  `:1145-1165`), `invoice_settlements_write.rs` (`:725-1000`), `invoices.rs` (`:2370-2460`, `:2860-3040`), `purchase.rs` (`:220-460`),
  `sale_documents_vat.rs:158-200`, `droit-tva.md` (§ 1, 1.2, 9.2, 11), `conception-finale.md` (§ 1.4, § 2.x TDFN), 86-3 Q-3-2,
  86-5a1 (acquisitions). Justes : H1 (une variante de l'assembleur, base = `net + tva` de `CodePied`, sans seconde répartition,
  invariants), M1 (sites relevés, lignes vérifiées), M2, M4, M5 ; le réordonnancement de `sale_vat_lines` (`:697` avant `:713`) est
  exact, comme l'`expected` vide (`sale_vat_lines` rend une liste vide, `invoice_settlements.rs:987`) ; Q-4-5 cohérente avec 86-3
  Q-3-2 et 86-5a1 ; année effective inchangée (`Codee`, `Actuelle`, `Servi` intouchés ; `AuTauxNet` et `ServiAuTauxNet` neufs).
  **Remédié** : (M1, **recyclé** de H1 de la PP6) AC-5 : la TVA d'une ligne `per_line` « lue au pied » est impossible (`CodePied`
  agrège par (compte, code)) et invitait à répartir `CodePied.tva` entre les lignes — seconde répartition que C-4a-10 interdit ;
  désormais `line_vat_amount(line_total, vat_rate)` (`pied.rs:339`), garde Σ = `CodePied.tva` ; T1, test 2, mutation 26 ; (M2,
  **recyclé** de M3 de la PP6) AC-13 : le cas (b) rendait `Replier { juger_le_gel: true }` ; en (b2), vente non codée, l'avoir n'a
  pas de version codée et la demander rend `DbError::Invariant` (`credit_notes.rs:957-960`) : un `500` à tout avoir d'une facture
  validée en TDFN avant 86-4a — `juger_le_gel = ecriture_de_vente_codee(...)`, phrase du gel, mutation 25 ; (a) précisé
  (`Continuer`, bras `ServiAuTauxNet` de `etape_service`) ; (M3, signalé aussi par la P7 de 86-4b, valeur survivante de M4 de la PP6)
  « messages serveur des deux raisons neuves » subsistait à la table de correspondance, à T3 (avec `errors.rs`), aux fichiers
  touchés et au décompte de la dérogation (neuf modules, toujours au-dessus du seuil), contre l'AC-24 : réécrits. LOW : AC-24 citait
  `diminutions-textes.test.ts`, sites réels `invoice-warnings.test.ts:133,146-147,294,310` et `i18n-keys.test.ts:1902-1903` ;
  « deux champs neufs » (un seul) ; test 25 (iii) disait `sale_method_differs` en reçu, contre l'AC-13 (`received` prime) ; C-4-2
  gardait « puis entre comptes au plus fort reste » (annoté) ; lignes `purchase.rs:385`, `:434`, `:456` ; Q-4-5 se disait « comme le
  dirait la conception », qui ne traite pas l'acquisition en TDFN (renvoi à 86-3 Q-3-2 et 86-5a1) ; le commentaire de
  `repartir_au_plus_fort_reste` (`pied.rs:243`) nomme encore `ventiler_tva_comprise` (à corriger au développement, T1) ; Gates :
  « les catalogues changent » retiré. Valeurs grepées dans la fiche après chaque patch (`lue au pied`, `juger_le_gel`, `messages
  serveur`, `errors.rs`, `diminutions-textes`, `deux champs`, `purchase.rs:396`, `:~4`, `entre comptes`, `dirait la conception`,
  `ventiler_tva_comprise`, `catalogues changent`) : restes voulus seulement (historique, C-4a-10, AC-24 « si le développement
  ajoute »). Statut : `drafted` (trois MEDIUM, deux recyclés : une passe de plus est requise ; défaut recyclé déclaré, C-0-18).
- 2026-12-17 — **Validation P8 (passe ciblée, modèle B ; complète : la fiche entière relue contre le code)** (contexte frais ; remédiation
  des commits `87e18ba76` et `6d4f5d19b` ; lecture seule du code, aucune compilation) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW**, tous remédiés
  dans la fiche ; rapport `86-4a-validate-p8.md`. **Défaut recyclé** : aucun des deux MEDIUM ne recycle un défaut des P6/P7 (le premier est un site
  que la liste « relevée au code » de l'AC-2 oubliait, le second une donnée de l'avertissement du cas (c) sans valeur à une date non assujettie) ;
  en revanche **deux LOW sont des valeurs survivantes d'une remédiation** (T1 gardait `vat_lines.rs:556`/`vat_recoding.rs:186` quand l'AC-1 avait
  été corrigé à `:634`/`:188` ; `pied.rs:339` posé par la remédiation de la P7 est faux), de la famille de la M3 de la P7. Lu : `pied.rs`
  (`:88-102`, `:261`, `:332`, `:352-412`), `vat_lines_documents.rs` (`:105-215`, `:347-420`), `purchase.rs` (`:225-262`, `:330-700`),
  `diminutions_tva.rs` (`:105-300`), `credit_notes.rs` (`:328-462`, `:690-730`, `:940-1030`), `invoice_settlements_write.rs` (`:985-1010`),
  `invoice_settlements.rs` (`:933-1000`, `:1098-1127`), `invoices.rs` (`:405-435`, `:2383-2430`), `sale_documents_vat.rs`,
  `supplier_documents_vat.rs`, `supplier_invoices.rs` (`:2696-2850`, `:4235-4290`, `:4380-4392`), `vat_lines.rs` (`:620-680`), `vat_recoding.rs:188`,
  `kesh-qrbill/src/pdf.rs`, `docs/api-external.md` (sites de `VAT_CODE_REQUIRED` et de `VAT_DOCUMENT_NOT_CODED`), fiche et registre de l'epic,
  86-4b. Justes : la remédiation de la P7 (assemblage au taux net par `line_vat_amount`, garde Σ = `CodePied.tva`, cas (b) à `juger_le_gel =
  ecriture_de_vente_codee`, cas (a) en `Continuer`, réordonnancement `:697`/`:713`, `expected` vide) ; l'**inventaire de l'AC-19 recompté** :
  38 appels de `journal_entries::(create|reverse)*` sous `crates/*/src`, moins deux `reversed_by` et deux sites `accounts.rs` sous `#[cfg(test)]` =
  **34**, ventilation par fichier identique à la fiche ; les 13 fonctions publiques de `journal_entries.rs` commençant par `create` ou `reverse`
  (12 de la liste close et `reversed_by`). **Remédié** : (M1) AC-2/AC-16 : `parts_des_lignes` (`supplier_invoices.rs:4244-4262`), site de lecture
  qui n'est pas un `match` exhaustif et que le compilateur ne signalera pas : son raccourci « pièce sans code → parts de l'écriture actuelle »
  affichait un impôt préalable déductible pour une pièce TDFN sans code, que la validation n'écrit pas (AC-17 admet la pièce sans code) ; levé
  pour le verdict au taux net, test 19, mutation 27, tâche T2 ; sites oubliés ajoutés à la liste de l'AC-2 (`supplier_invoices.rs:2696`,
  `:2832-2847`, tests `achat_vecteurs.rs:603`, `:629-630`) ; (M2) AC-13, AC-15, test 25, C-4-6, Notes de version, C-4a-13 : `documentMethod` n'a
  pas de valeur à une date non assujettie (`StatutTva::NonAssujetti` sans méthode) et l'Epic 85 écrit cette date sans avertissement : aucun
  avertissement `sale_method_differs` en (c) non assujettie. LOW : T1 (`vat_lines.rs:634`, `vat_recoding.rs:188`) ; AC-5 `pied.rs:339` →
  `:384` (annotation ci-dessous pour la P7) ; test 2 (`invoice_total_ttc` n'existe plus pour une facture client : `Pied.brut`) ; test 8
  (`invoices.rs:287` → `:391`) ; C-4-11 (`vat_lines.rs:595` → `:673`) ; AC-16 « test 9 de l'achat » → test 19 et mutation 9 (le test 19 ne disait pas
  « sans compte désigné ») ; AC-23 : sites de `docs/api-external.md` ~868, ~988 et le tableau des refus ~3508 omis ; tests 26 et 27 attribués au temps 2 ;
  temps 1 compilable (bras définitifs de l'achat dès le temps 1). Valeurs grepées dans la fiche après chaque patch (`pied.rs:339`,
  `invoice_total_ttc`, `invoices.rs:287`, `vat_lines.rs:595`, `vat_lines.rs:556`, `vat_recoding.rs:186`, `test 9 de l'achat`, `(i) et (ii)`,
  `sale_method_differs`) : restes voulus seulement (Dev Notes périmées marquées comme telles, Change Log des P1, PP6 et P7). *Annotation de la P7
  (relevé daté, non réécrit) : sa citation `pied.rs:339` était fausse, la ligne est `pied.rs:384`.* Statut : `drafted` (deux MEDIUM au-dessus
  de LOW : une passe de plus est requise).
- 2026-12-17 — **Validation P9 (passe ciblée, modèle A)** (contexte frais ; une lentille : la remédiation `eb85e770e` de la P8 ; lecture seule du
  code, aucune compilation) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** (trois remédiés dans la fiche, un signalé hors fiche) ; rapport
  `86-4a-validate-p9.md`. **Vérifiés au code** : (M1) `parts_des_lignes` (`supplier_invoices.rs:4244`, raccourci `if lines.iter().any(|l|
  l.vat_code_id.is_some())` à `:4255`, appels `:1270` et `:4388`) n'est pas un `match` exhaustif ; la validation, elle, lit toujours le statut
  (`controler_validation`, `supplier_documents_vat.rs:441-443`) et passe `tva.service` à `forme_ecriture_achat` (`supplier_invoices.rs:2696`) :
  l'écart saisie/vue contre écriture est réel, le remède juste ; `:2832-2847`, `supplier_documents_vat.rs:541`, `achat_vecteurs.rs:603`, `:629-630`
  exacts. (M2) `StatutTva::NonAssujetti { motif }` (`vat_settings.rs:554`) ne porte aucune méthode ; `etape_service` (`diminutions_tva.rs:165`)
  rend `NonAssujetti` sans avertissement (C-0-4 de l'Epic 85) : C-4a-13 juste, propagé à AC-13, AC-15, test 25, C-4-6 et aux Notes de version.
  **Remédié** (LOW) : L1 AC-2/AC-16, la levée du raccourci était circulaire (« lit le statut … quand ce statut peut rendre `ServiAuTauxNet` ») :
  le statut se lit toujours, `parts_de_ligne` ignorant la raison d'`Actuelle(_)` (`purchase.rs:398`), seul `ServiAuTauxNet` change les parts
  d'une pièce sans code ; L2 dérogation, la P8 plaçait le test 27 (`kesh-core`, `AuTauxNet`) au temps 2 alors que le T1 écrit `AuTauxNet` avec
  des bras définitifs (validation d'une pièce TDFN au taux net dès le temps 1) : test 27 au temps 1 et au T1, le temps 2 lève le raccourci et
  écrit les tests 19 à 21 ; L3 AC-13, la variante de `DecisionDiminution` du cas (c) disait « avertissement `sale_method_differs` » sans le
  « facultatif » écrit plus bas : précisé. **Signalé** : L4 86-4b AC-3 (« l'avertissement `sale_method_differs` le dit après le geste », cas (c))
  ne réserve pas la date non assujettie (aucun avis) ni le reçu (`received`), copie hors de cette fiche. Valeurs grepées après patch (`même sans
  code`, `peut rendre`, `tests 26 et 27`, `19 à 21, 27`, `relie le dépôt`) : restes voulus seulement (Change Log de la P8). Défaut recyclé : aucun
  au-dessus de LOW (L2 naît de la remédiation P8, déclaré). Statut : `ready-for-dev`.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Sites relevés
  (`VAT_PERIOD_FILED`, `gel`, `409`) : tous des refus existants des Epics 84 et 88 que la story traverse (classe (b)) ;
  aucun refus neuf, aucune garantie neuve qui en dépende. AC-20 et le test 24 disent désormais que ce qui est garanti est
  le passage par `create_in_tx`, que le test constate le verdict de la release, et que ce refus deviendra un
  avertissement à l'epic de suite ; le jugement du gel de la version codée de 85-5 (`juger_gel_version_codee`, qui
  appelle `refuser_si_periode_tva_deposee`, donc `VAT_PERIOD_FILED`) est lui aussi traversé, annoté au même sens
  (« Où 86-4a s'insère »). Les `409 SALE_VAT_NOT_FOUND` ne relèvent pas de la décision (ni période déposée ni taux) :
  inchangés. Statut `drafted`.
- 2026-12-17 — **Validation P10 (passe ciblée, modèle B)** (contexte frais ; une lentille : la remédiation `8a376b085` ; lecture seule du code,
  aucune compilation) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW** (remédié) ; rapport `86-4a-validate-p10.md`. **Vérifié au code** :
  `juger_gel_version_codee` (`diminutions_tva.rs:230`) appelle `journal_entries::refuser_si_periode_tva_deposee` (`journal_entries.rs:2005`),
  dont le refus est `VAT_PERIOD_FILED` (`errors.rs:1145`) : l'annotation de « Où 86-4a s'insère » est juste ; AC-20 et le test 24 ne posent plus de
  garantie neuve sur le refus ; la fiche ne porte ni `VAT_NET_RATE_FROZEN` ni dépendance à un refus de taux net (valeurs grepées : `FROZEN`, `gel`,
  `déposé`, `5a2` — restes voulus). L1 : le titre d'AC-20, « Le gel tient », disait encore la garantie retirée ; renommé « Aucun chemin ne
  contourne le jugement de la période » (un seul site, aucun renvoi au titre). Remédiation limitée à ce titre. Statut : `ready-for-dev`.

- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Identifiants : `ServiParTdfn`, `assembler_vente_tdfn`, `RaisonNonServi::Received { tdfn }`, `Servi { tdfn }`, `ReceivedTdfn`, `EcritureTva::Tdfn`, `FormeEcritureAchat::Tdfn`, `FormeVente::Tdfn`, tests 2 et 3 `base_tdfn_…`, `saleForm: "tdfn"` ; prose « en TDFN » / « hors TDFN ». Gardés (le taux) : « non au taux net », « aucun impôt au taux net » (Q-4-5), `VAT_NET_RATE_*`, « ni « TDFN » ni « taux net » » du PDF. Ajouts : encadré en tête, phrase à l'AC-6, test 28 `facture_tdfn_ligne_au_taux_legal_jamais_au_taux_net`, mutation 28, renvoi en T3. Statut `ready-for-dev` → `drafted`. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).

- 2026-12-17 — Validation P11 (passe ciblée, modèle B) sur la remédiation `08af8f06b` (renommage A1) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 4 LOW avant remédiation, tous remédiés. MEDIUM : (M1) faux renommage « hors du taux net » → « hors TDFN » à l'AC-13 (c) (l. 332, 359, 402) et au C-4a (l. 1020) : la date en reçu est en TDFN et pourtant hors de la branche, d'où « hors de la branche TDFN » ; (M2) test 28 et mutation 28 : la mutation n'était pas réalisable ni le montage garanti de rendre un taux net lisible (`lire_taux_nets_in_tx`), précisés ; (M3) test 28 et mutation 28 non attribués à un temps du développement : ajoutés au temps 2 (T3, AC-6 à l'en-tête de T3). LOW : (L1) AC-2 : « annonce déjà » `ServiParTdfn` / `Received { tdfn }` faux (le code annonce l'ancien nom), reformulé ; (L2) AC-2 et C-4a-7 : « 85-4a suggère `Servi { tdfn }` » faux (85-4a prévoit la variante distincte), corrigé ; (L3) AC-2 « prendrait le taux net pour l'effective » désignait la méthode : « la TDFN » ; (L4) test 28 : sous-chaîne « 6,2 » / « 6.20 » fragile, remplacée par un motif de taux isolé et le champ `vatRate`. T0 : récrire les commentaires de l'Epic 85 (`vat_lines_documents.rs:135`, `:159`, `purchase.rs:240`) et greper `AuTauxNet|au_taux_net`. Copies signalées hors de la fiche : fiches 85-4a (l. 351-368, 431) et 85-5 (l. 127, 602), livrées, gardent l'ancien nom. Statut `drafted` (une passe de plus suivra).

- 2026-12-17 — Validation P12 (passe ciblée, modèle A) sur la remédiation `b6a2ae4cc` (P11) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW avant remédiation, tous remédiés. MEDIUM : (M1) mutation 28 : elle plaçait le recalcul de l'instantané `vat_rate` « à la validation (85-4a AC-5) » et disait que « la même transaction » lit déjà les taux nets ; or 85-4a AC-5 et C-4a-8 recalculent le taux à l'enregistrement du brouillon et jamais à la validation (`sale_documents_vat::preparer_dans`, `sale_documents_vat.rs:547`, `taux_du_code`), et seule `create_in_tx`, à la validation, lit les taux nets : la mutation se réalise dans `preparer_dans`, l'appel à `lire_taux_nets_in_tx` ajouté par le mutant ; le test 28 enregistre le brouillon par la route avant de valider. LOW : (L1) AC-2 disait la fiche 85-4a « récrite à l'étape 0 », contre T0 (« les fiches 85-4a et 85-5, livrées, gardent l'ancien nom ») : seul le commentaire du code est récrit. Jugés justes : les trois sites de T0 (`vat_lines_documents.rs:135`, `:159`, `purchase.rs:240`, seuls résultats de `AuTauxNet|au_taux_net` sur `crates/` et `frontend/src/`), « hors de la branche TDFN » (l. 332, 359, 402, 1023, aucun « hors TDFN » de date restant), le montage du test 28 (`vat_net_rates` unique `(activity_id, year)`, colonne `method`), le motif de taux isolé, l'attribution au temps 2. Statut `drafted` (une passe de plus suivra).

- 2026-12-17 — Validation P13 (passe ciblée, modèle B) sur la remédiation `dbad1f29d` (P12) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 0 LOW, rien à remédier. Jugés justes au code : la mutation 28 dans `sale_documents_vat::preparer_dans` (`sale_documents_vat.rs:547`, `vat_lines::taux_du_code`, appelée par `preparer_brouillon`, :433), l'appel à `lire_taux_nets_in_tx` (86-3 AC-5, :243) que le mutant ajoute ; 85-4a AC-5 et C-4a-8 (« la validation ne recalcule pas le taux ») ; le test 28 (brouillon par la route puis validation) ; la valeur « à la validation » ne survit plus ailleurs (l. 204 : instantané recalculé, lu par le pied). Statut `ready-for-dev`.
- 2026-12-18 — **Développement** (agent de développement ; branche `story/86-4a-documents-tdfn-serveur`, partie de
  `b285dc1a0`). **Étape 0, lignes lues** : `service_documents_codes` `vat_lines_documents.rs:203` (variantes
  `NonAssujetti`, `Servi`, `NonServi(RaisonNonServi::{NetTaxRate, FlatRate, Received})`, commentaires `:135`, `:159`
  récrits) ; `assembler_vente_codee` `:376`, `LigneDeVenteCodee` `:347` ; `pied.rs:88-102` (`CodePied`), `:261`
  (`repartir_au_plus_fort_reste`, commentaire `:243` corrigé), `:384` (`line_vat_amount` en `PerLine`), `pied_des_lignes_ttc`
  rend `TypeNonServi` (la branche `gross` reste à 88-3, `vat_from_gross` `vat.rs:102` existe mais aucun prix TTC n'est servi :
  la note de l'orchestrateur sur 88-3a1 est sans objet ici, la branche `gross` n'est pas écrite) ; `purchase.rs:227-247`
  (`FormeEcritureAchat`, commentaire `:240` récrit), `:385`, `:434`, `:456`, `:512` ; `diminutions_tva.rs` (`ETAPES` `[Etape; 2]`,
  `Suite`, `DecisionDiminution`, `etape_service` `:165`, test `:565`) ; `credit_notes.rs:374` (`miroir_de_la_vente`), `:697`
  (`sale_vat_lines` avant `sale_entry_lines` `:712`) ; `invoice_settlements_write.rs` (ventilation, `VentilationDuSolde`) ;
  `invoices.rs:2383`, `:2875`, `:2986` ; `sale_documents_vat.rs:158`, `:165`, `:655` ; `supplier_documents_vat.rs:172`, `:441`,
  `:542` ; `supplier_invoices.rs:2696`, `:2832-2847`, `:4244-4262` ; `vat_lines.rs:634`, `vat_recoding.rs:188` ;
  `invoice_settlements.rs:1127` (`sale_entry_lines`, sonde `SALE_ENTRY_LINES_READS`). **86-3 n'est pas développée** :
  `impot_au_decompte` absent (posé ici, AC-1), `lire_taux_nets_in_tx` et les codes `VAT_NET_RATE_*` absents de
  `create_in_tx` (C-4a-14). 86-1a fusionnée (`vat_codes.activity_id`, `vat_net_rates`) : un troisième `matches!` TDFN/forfait
  y était (`vat_activities.rs:141`), converti. Grep `AuTauxNet|au_taux_net` sur `crates/` et `frontend/src/` après les
  récritures : aucun reste. C-0-27 (formateur `format_vat_rate`, « 8,1 % ») : aucun formateur écrit, le test 28 lit
  `format_vat_rate`. `REPRISE.md`, `reprises-croisees.md` (« Depuis 86-4a P1 » à « P3 », C-0-25), `issues-a-ouvrir.md`
  (entrée 86-3b : activité des lignes d'exportation, renvoi à un epic de suite — rien à faire ici), rapport
  `86-4a-reprise-p1.md` : relus, rien qui contredise la fiche. Choix C-4a-14 à C-4a-18. Gates : Dev Agent Record. Statut
  `review`.
- 2026-12-18 — **Revue de code P1** (passe complète, modèle B ; rapport `86-4a-review-p1.md`) : **0 CRITICAL, 1 HIGH,
  3 MEDIUM, 8 LOW**. Remédiation `aea02d83a` (`fix(86-4a) : revue de code P1`), prémisses vérifiées au code :
  - **HIGH-1 corrigé** — prémisse juste (`credit_notes.rs` : `expected_vat` vide pour une vente TDFN, puis
    `repli()` → `generate_credit_note_journal_lines`, créance créditée hors taxe). Tout repli de l'avoir d'une vente de
    forme TDFN (étape 0 cas (c), ou repli de l'étape 4 : `code_unusable`, `purchase_code_on_sale`) écrit le miroir recoupé
    sans code (copie `miroir_tdfn` gardée avant que l'étape 4 ne prenne le miroir) ; test
    `avoir_tdfn_repli_de_l_etape_4_sans_code` (code d'activité désactivé), rouge sans le correctif (mutant « gardes
    retirées » : créance créditée 100 au lieu de 108.10, journal `mut-G`). Le solde était sain (nature au montant entier).
  - **MEDIUM-2 corrigé** (décision du coordinateur) — tests 22 `multi_societe_methode_de_la_societe_du_document`, 23
    `documents_valides_avant_inchanges`, 24 `documents_tdfn_periode_deposee_refuses` (facture, avoir (a), solde (a) et repli
    de l'étape 4 datés du T1 déposé : `409 VAT_PERIOD_FILED`, aucun numéro consommé, rien d'écrit ; contre-épreuve hors
    période), écrits dans `documents_tdfn_e2e.rs` ; 26 `facture_tdfn_exportation_autoliquidation` dans
    `pdf_pied_mentions_e2e.rs` (patron du montage PDF). C-4a-18 caduc.
  - **MEDIUM-3 corrigé** — `docs/api-external.md` (avoir) et les Notes de version disent le relais des avertissements de
    taux net au conditionnel (« dès 86-3 ») ; test unitaire `aucun_avertissement_existant_n_est_de_taux_net`.
  - **MEDIUM-1 corrigé** — mutations exécutées, code remis après chaque lot (`git restore` des fichiers mutés, `git status`
    propre vérifié), journaux `e864a/mut-A` à `mut-G` ; chaque mutation a fait rougir son test porteur (message relu) :
    M1 (TVA due gardée en TDFN) → test 7 `facture_tdfn_sans_ligne_de_tva_et_parite` (500) ; M2 (bases HT) → tests 2, 3
    (core) et 7 ; M3 (TVA de chaque clé arrondie, = M14) → test 3 ; M4 (prédicat limité à `NetTaxRate`) → test 1 (forfait
    convenu → `Servi`) et test 12 ; M5 (branche TDFN en reçu) → test 1 et `les_annees_non_servies…` (écriture codée) ; M6
    (`VAT_CODE_REQUIRED` non étendu) → test 10 (500 au lieu de 400) ; M7 (correction de TVA gardée au solde) → test 18
    (`409 SALE_VAT_NOT_FOUND`) ; M8 (charge = base seule) → tests 19 et 27 (déséquilibre) ; M9 (compte d'impôt préalable
    exigé) → tests 19 (`CONFIGURATION_REQUIRED`) et 27 ; M10 (branche de l'avoir sur la date seule) → test unitaire
    `etape_0_forme_contre_date` (b1) ; M11 (appel d'écriture non classé) → garde AC-19 ; M12, M27 (déjà, `mut-12-27`) ;
    M13 (charge = brut + TVA) → tests 19 et 27 ; M15 (solde refusé sur nature de charge) → test 18 (400) ; M16 (recoupement
    HT gardé en TDFN) → test 15 (`409`) ; M17 (forme lue au seul code d'activité) → `forme_de_la_vente_lue_sur_l_ecriture`
    et test 17 (a') ; M18 (cas (c) du solde ventilé par taux) → test 17, partie solde (`409`) ; M19 (condition « année
    servie » recopiée) → `la_condition_annee_servie_n_est_pas_recopiee` (85-7a) ; M20 (sans étape 0) → `etape_0_forme_contre_date`
    et test 17 ; M21 (seconde répartition, arrondi de chaque clé) → test 5 (3.33 au lieu de 3.34) ; M22 (avoir écrit hors
    du gel) → test 24 (201 au lieu de 409) ; M23 (accesseur vrai en TDFN reçue) → test 1 et `etape_1_…` ; M25 (b2 avec
    gel) → `etape_0_forme_contre_date` et test 17 (b2 : 500) ; M26 (garde Σ TVA retirée) → test 2. **M24** : sans objet
    avant 86-3 (aucun avertissement de taux net n'existe). Lots groupés par fichiers et tests porteurs disjoints (A : M1,
    M8, M11, M23 ; B : M2, M6, M9 ; C : M3, M13, M20 ; D : M4, M10, M19, M21 ; E : M5, M7, M17 ; F : M15, M16, M25 ; G : M18,
    M22, M26, HIGH-1).
  - **LOW corrigés** (périmètre, un lot) : LOW-1 — négations converties en `impot_au_decompte` (`vat_lines_documents.rs`
    `offert_a_la_methode`, `vat_lines.rs` deux sites, `vat_assistant.rs` règle 2, `contrepartie_tva.rs`
    `exige_un_compte_tva`) ; `vat_form.rs:403` (`MethodNotServed`) gardé : il distingue la méthode servie par le formulaire,
    non la TDFN (86-5a1 le change) ; LOW-2 — `diminutions_tva::cas_de_la_forme` / `CasDeLaForme`, seule classification
    (a)/(b)/(c), lue par `etape_0` et par le solde ; LOW-3 — garde AC-19 par (fichier, fonction), total 30, et refus d'un
    alias du module (`un_alias_du_module_rougit`) ; LOW-4 — raisons `sale_method_differs` / `expense_nature_account` ajoutées
    aux listes du solde et de l'avoir, `documentMethod` du cas (b) corrigé ; LOW-5 — tests : achat TDFN en reçu
    (`received`), compte de TVA due de mauvais rôle non jugé en TDFN ; LOW-7 — le commit de code `cb0f55c25` porte
    `refs #396` au lieu de `refs #397` : la PR de l'epic portera la bonne référence (aucun amend) ; le `sed -i` relu
    conforme ; LOW-8 — constat accepté (le cas « vente non codée, date TDFN » reste couvert par le test 17 (b2)).
  - **Renvoyé** : LOW-6 (replis non codés hors du gel) — hors périmètre, epic des périodes déposées (texte d'issue au
    rapport `done/86-4a-remed-p1.md`).
  - Gates réellement passés au commit `aea02d83a` : fmt `--check` vert ; clippy `--workspace --all-targets -D warnings`
    vert (`clippy-p1b`) ; nextest complète (`review-p1`, dev4) 9189/9189, 31 ignorés. Frontend non touché : ni front.sh
    ni E2E. Statut `review`.
- 2026-12-18 — **Revue de code P2** (passe ciblée sur `aea02d83a`, modèle A ; rapport `86-4a-review-p2.md`) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 6 LOW**. Remédiation `20cdd9e40` (`fix(86-4a) : revue de code P2`), prémisses vérifiées au code :
  - **MEDIUM-1 corrigé** — prémisse juste (`credit_notes.rs`, copie `miroir_tdfn` gardée seulement pour un miroir recoupé,
    garde `forme_vente.est_tdfn()` vraie aussi pour `Tdfn { avec_code_d_activite: false }`, `sans_code(None)` →
    `Invariant` → 500). Remède retenu : **borner la garde à `a_un_code_d_activite()`** — une vente TDFN sans activité
    (exportations seules) n'a aucune TVA, l'écriture d'avant y est exacte (HT = TTC) et garde le comportement de l'Epic 85 ;
    propager le `409` aurait refusé un avoir que l'Epic 85 écrivait juste. Commentaire de `credit_notes.rs:746-751` corrigé.
    Test `avoir_tdfn_sans_activite_miroir_non_recoupe_se_replie` (écriture de vente retouchée ; reçu → `ReplierSignale`
    `received` ; date non assujettie → `ReplierSansAvertissement`, LOW-6) : rouge sous le mutant « garde `est_tdfn()` »
    (500, `mut-P2`, diff réel `mut-P2.diff`), vert après ; `avoir_tdfn_repli_de_l_etape_4_sans_code` reste vert sous le
    mutant (le HIGH-1 de la P1 tient pour une vente à code d'activité).
  - **LOW-1 corrigé** — test 23 : F1 et F2 et une facture fournisseur G1 validées en reçu (non servi), puis l'année passée
    en TDFN ; avoir **de F1** et solde **de F2** (b2), G2 validée en TDFN ; en-têtes et lignes de F1, F2, G1 identiques.
  - **LOW-2 corrigé** — test 22 : la facture de la première société, demandée avec un jeton de l'autre, n'est pas rendue
    et ne fuit ni `saleForm` ni `saleHasActivityCode`.
  - **LOW-3 corrigé** — test 26 : `saleForm == "tdfn"` sur la facture validée ; la seconde moitié emploie un code
    d'activité.
  - **LOW-4 corrigé** — Notes de version : relais « par l'avoir et le solde ».
  - **LOW-5 corrigé** — diffs des mutants de la P1 reconstitués (`e864a/mutations-diffs.md`) ; **annotation datée de
    l'entrée P1** : « M17 → … et test 17 (a') » n'est pas étayé (`avoir_vente_de_forme_differente` hors du lot E) ; le
    seul porteur constaté de M17 est `forme_de_la_vente_lue_sur_l_ecriture`.
  - **LOW-6** : couvert par le test du MEDIUM-1 (bras `ReplierSansAvertissement`).
  - Rejeté : aucun. Renvoyé : aucun.
  - Gates au commit `20cdd9e40` : fmt `--check` vert (journal `fmt-p2.log`) ; clippy `-D warnings` vert (`clippy-p2`) ;
    ciblée `p2-cible` 23/23 ; nextest complète `review-p2` (profil ci, dev4) **9190 exécutés, 9190 passés, 31 ignorés**. Le mutant `mut-P2` a tourné sur dev2 (place 1) : le
    script prend la première place libre, la place 2 étant occupée. Frontend non touché. Statut `review`.
- 2026-12-18 — **Revue de code P3** (passe ciblée sur `20cdd9e40`, modèle B ; rapport `86-4a-review-p3.md`) : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 3 LOW** — boucle close (aucun finding au-dessus de LOW, remédiation sans ligne de production).
  Correctifs `de4842c7d` (`test(86-4a) : LOW de la revue de code P3`), tests seuls :
  - **LOW-2** — mutants isolés, diffs réels conservés (`e864a/mut-P3a.diff`, `mut-P3b.diff`, `mut-P3c.diff`) :
    bras `ReplierSansAvertissement` seul remis à `est_tdfn()` → `avoir_tdfn_sans_activite_miroir_non_recoupe_se_replie`
    rouge au seul cas non assujetti (500), le cas en reçu restant vert (`mut-P3a`) ; avoir qui réécrit l'écriture de la vente
    (version incrémentée) → test 23 rouge (`mut-P3a`) ; statut lu sur l'autre société (`company_id + 1`) → test 22 rouge
    (500, `mut-P3b`) ; TDFN convenue servie comme la méthode effective → test 26 **vert** (`mut-P3c` : une exportation
    s'écrit pareil dans les deux méthodes, AC-10), d'où le renfort : la moitié au code d'activité est validée et son écriture
    contrôlée sans ligne de TVA — rouge sous le même mutant (500, `mut-P3c2`), vert sans lui.
  - **LOW-3** — test 22 : statut exact `404` (la société vient du jeton, la facture est lue sous elle).
  - **LOW-1** — non traité (décision du coordinateur) : vérifié à l'intégration avec 86-1b (`ActivityRequired`).
  - Gates : fmt `--check` vert (`fmt-p3.log`) ; clippy `-D warnings` vert (`clippy-p3`) ; nextest ciblée des binaires
    touchés `p3-cible` (`documents_tdfn_e2e`, `pdf_pied_mentions_e2e`) 23/23 ; code de production inchangé depuis la
    nextest complète `review-p2` (9190/9190). Statut `done`.
- 2026-12-17 — Correction LOW portée par la validation P9 de 86-5a1 (sans passe de plus) : Q-4-5 ne dit plus « à
  confirmer par le décideur TVA » mais renvoie à la décision du décideur TVA (registre `566f7b0f7`, = Q-5a-4 de
  86-5a1). Aucun AC, test ni code ne change. Statut inchangé (`ready-for-dev`).

### Note de l'orchestrateur — C-0-27 (décision du mainteneur, après la clôture de la validation), renvoyée à l'étape 0

Le formateur unique des taux est `formatSwissRate(rate, locale)` (`frontend/src/lib/shared/utils/amount-format.ts`) à
l'écran et `kesh_core::accounting::vat_lines::format_vat_rate` (85-4a) au serveur ; forme « 8,1 % » (fr), « 8.1 % »
(de), espace **ordinaire**, « 8.1% » (it, en) ; aucune espace insécable. Partout où cette fiche écrit `formatVatRate`,
`tauxCourt`, U+00A0 ou une substitution de l'insécable, l'étape 0 du développement lit la règle C-0-27 (registre) et
corrige, ligne citée au Change Log ; le principe (un seul formateur, aucun « % » écrit ailleurs) ne change pas.

### Note de l'orchestrateur — reprise de l'Epic 88 (88-3a1 P1), renvoyée à l'étape 0

Point déposé par la préparation de l'Epic 88 (prix saisis TTC, 88-3a1) : à l'AC-5, en arrondi `per_line`, une ligne
saisie TVA comprise (`gross`) prend sa TVA par `vat_from_gross` (fonction de 88-3a1). L'étape 0 relit 88-3a1 dans la
branche, aligne l'AC-5 et cite la ligne lue au Change Log.
