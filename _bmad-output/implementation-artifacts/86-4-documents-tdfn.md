# Story 86-4 : Les documents en TDFN et au taux forfaitaire

Status: split

> **Story découpée** (registre, **C-0-17**, 2026-12-10) : la validation P2 ciblée a relevé trois défauts recyclés ;
> par la contrepartie (2) de C-0-15, le découpage est redevenu la règle. Pour tenir la borne de dix stories, l'ex-86-8
> (transitions de méthode) est proposée à l'Epic 87.
>
> - **`86-4a-documents-tdfn-serveur.md`** — serveur : prédicat, branche « TDFN », écritures des factures,
>   avoirs, soldes et factures fournisseur, PDF, inventaire clos des chemins d'écriture, API (champs `saleForm` et
>   `saleHasActivityCode`), messages serveur, `docs/api-external.md` ; anciens AC-1 à AC-21, AC-22 (c) part serveur,
>   AC-23, AC-24 part serveur, AC-26 ; tests 1 à 23 et mutations 1 à 18.
> - **`86-4b-documents-tdfn-ecran.md`** — écran (dépend de 86-4a) : avis des formulaires, sélecteur, dialogues,
>   avertissements affichés, i18n de l'écran, manuel, captures, Vitest, E2E ; anciens AC-22 (a), (b), (c) part écran,
>   (d), AC-24 part écran, AC-25.
>
> Chaque fiche porte la table de correspondance « ancien AC → nouvel AC » et garde les numéros d'origine des choix
> (C-4-k) et des questions (Q-4-k). Le contenu de cette fiche avant le découpage reste dans l'historique git
> (dernière version : commit précédant celui du découpage) ; son Change Log est gardé ci-dessous, tel quel.

## Change Log

- 2026-12-10 — Fiche créée (mode non interactif), statut `drafted`.
- 2026-12-10 — **Validation P1** — passe complète : 0 CRITICAL, 2 HIGH, 5 MEDIUM, 6 LOW (avant remédiation) ; tous d'origine
  de la fiche (aucun recyclage : première passe). Statut laissé `drafted` (findings au-dessus de LOW). Remédié :
  - **H1** (AC-12, AC-13, AC-15, C-4-6, Q-4-2) : l'avoir et le solde d'une vente de forme différente de leur date
    (effective codée contre-passée en TDFN, vente au taux net contre-passée en effective, facture validée avant 86-4 par
    la branche de l'Epic 85) laissaient le compte de TVA due non soldé ou débité sans origine ; la traduction par
    l'équivalence contredisait 85-5 (AC-2 à AC-4). La forme de la vente décide ; écriture de l'Epic 85 et raison neuve
    `sale_method_differs` de `VAT_DOCUMENT_NOT_CODED` ; **plus aucun code d'avertissement neuf**.
  - **H2** (AC-12, Dépendances 85-1) : refus nommé `CREDIT_NOTE_SALE_VAT_ACCOUNT_NOT_FOUND` — inexistant, c'est
    `409 SALE_VAT_NOT_FOUND` — et `attendu` de 85-1 (calculé au taux légal) non vide pour une vente au taux net sans
    ligne de TVA : l'avoir et le solde de toute facture TDFN auraient été refusés ; l'appelant passe un `attendu` vide.
  - **M1** (AC-5) : seconde répartition de la TVA entre clés au prorata du HT par taux, doublon de `par_code` (85-3
    AC-4) ; TVA d'un code lue au `Pied`, répartie seulement entre ses comptes. **M2** (AC-14, C-4-11) : compte de
    nature de type charge, rang 8 — 85-5 C-5-1 évite ce refus, la fiche l'attribuait à tort à l'Epic 85 ; ligne sans
    code et raison `expense_nature_account`. **M3** (AC-16) : `pricesIncludeVat` oublié, charge TTC comptée deux fois ;
    totaux de 85-7a. **M4** (AC-19) : garde limitée à quatre fichiers, inventaire non clos (prestataires, réévaluation,
    conversions, recodage, rapprochement) ; garde sur `crates/*/src`, fichier et nombre d'appels. **M5** (AC-11) :
    avertissements de taux net relus de l'écriture (86-3 les calcule dans `create_in_tx`), les deux codes.
  - LOW : C-4-7 (`[]` v1), Q-4-5 (acquisitions et importation en TDFN, à confirmer), C-4-12 (rang « article » de
    `proposer_code`, propriétaire désigné), Q-4-1 (certitude argumentée), libellé « avis de l'Epic 85 », raison de
    l'avertissement pour TDFN et reçu. Signal de splitting déclaré (Dérogation). Propagation : grep des valeurs
    `VAT_DOCUMENT_METHOD_DIFFERS`, `CREDIT_NOTE_SALE_VAT_ACCOUNT_NOT_FOUND`, `footer`, « traduit », « équivalence » dans la
    fiche, résidus traités.
- 2026-12-10 — **Validation P2 (ciblée sur la P1)** — passe ciblée (remédiation de la P1) : 0 CRITICAL, 1 HIGH,
  3 MEDIUM, 5 LOW (avant remédiation). Statut laissé `drafted` (findings au-dessus de LOW). **Trois MEDIUM recyclés**
  (nés des remédiations H1 et M4 de la P1) : contrepartie (2) de C-0-15 déclarée — le découpage 86-4a/86-4b redevient
  la règle, décision à l'orchestrateur (section « Dérogation », coupe prête). Remédié :
  - **H1** (AC-12, tests 15-16, mutation 16 ; fiche d'origine, remédiation H2 de la P1 incomplète) : le recoupement du
    miroir de 85-5 AC-3 (bases au débit par compte = lignes HT de la facture, sinon `409 SALE_VAT_NOT_FOUND`) refusait
    tout avoir d'une vente au taux net, dont les bases sont TVA comprise ; recoupement au taux net : Σ des bases =
    créance − arrondi, débit = crédit.
  - **M1** (AC-13, C-4-6, test 17 (a'), mutation 17 ; recyclé de H1) : la forme lue au seul code d'activité classait
    « à TVA séparée » une facture TDFN d'exportations seules (`EXPORT`, `TOUTES` les méthodes, `vat_codes.rs:497-504`),
    d'où un avertissement et une diminution 220 non comptée ; forme lue sur l'écriture (codée, sans ligne `tax`).
  - **M2** (AC-13 (c), AC-15, AC-22 (c), Préservé, test 17 (c), test 18, mutation 18 ; recyclé de H1) : « s'écrit comme
    l'Epic 85 » était inécrivable pour une vente au taux net contre-passée hors du taux net (codes d'activité refusés
    au rang 4, repli de 85-5 AC-4 qui recalcule une TVA jamais créditée) et contredisait le test 17 (b) ; 86-4 écrit ce
    cas : miroir des bases sans code, aucune TVA ; solde sans correction de TVA, `write_off_vat` = `[]`.
  - **M3** (AC-19, inventaire ; recyclé de M4) : liste des fonctions sans `create_with_policy`,
    `create_opening_in_tx`, `create_opening_entry`, ni les `reverse*` (contre-passations, classe « copie ») ; sites
    omis (`routes/journal_entries.rs:1268`, `opening_balances.rs:506`, `opening_complement.rs:744`,
    `journal_entry_conversions.rs:618`) ; `kesh-seed` déclaré hors inventaire alors que la garde parcourt
    `crates/*/src` ; `invoices.rs:1647` et `settlement_cancellation.rs` classés sans aucun appel. Relevé refait à la tête
    `e3ee34795` (`grep -rnE "journal_entries::(create|reverse)\w*\("`), tableau avec la fonction de chaque site.
  - LOW : signature de 85-1 (`expected`, `rounding_amount` ; `expected` déjà calculé par l'appelant, 85-1 AC-4 — la
    reprise demandée à 85-1 par la P1 est sans objet) ; rang 8 à `vat_lines.rs:595` (et non `:598`) ; C-4-11 répond à
    l'alternative que 85-5 C-5-1 écarte (choix forcé en TDFN, sans ligne de TVA porteuse d'une base déclarée) ;
    champ `saleForm`/`saleHasActivityCode` de la fiche de facture nommé (C-4-13, AC-22, AC-23, notes de version) ;
    `details.saleMethod` (indéfini pour une vente d'avant 86-4) remplacé par `saleForm`.
  - Reprises croisées appliquées : C-0-15 (motif et deux contreparties de la dérogation, C-4-10) ; 86-3 P1 (AC-11,
    T0, Dépendances : `lire_taux_nets_in_tx` puis `avertissements_taux_net_des_lignes`, appelées par
    `controler_tva_in_tx`, non rappelées par 86-4). Propagation : grep des valeurs `attendu`, `saleMethod`, `:598`,
    « comme l'Epic 85 l'écrit », « lue sur ses lignes », `journal_entries::create" crates` dans la fiche ; seules
    restent les occurrences de l'entrée P1 du Change Log (relevé daté, non réécrit).
- 2026-12-10 — **Découpage (C-0-17)** — fiche découpée en 86-4a (serveur) et 86-4b (écran) après la validation P2
  ciblée (trois MEDIUM recyclés, contrepartie (2) de C-0-15) ; contenu remplacé par ce renvoi, Change Log gardé tel
  quel. Statut `split`.
- 2026-12-17 — Renommage : la méthode TDFN, non « au taux net » (A1). Site renommé : le renvoi à 86-4a (« branche « TDFN » »). Statut `split` gardé : fiche découpée, historique. Registre : entrée « Vocabulaire : la méthode TDFN, jamais « au taux net » pour un document » (table des noms).
