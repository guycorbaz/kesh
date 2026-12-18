# Story 83-4 — Les corrections de l'impôt préalable et la part déductible (fiche mère)

Status: split

<!-- Fiche écrite par bmad-create-story le 2026-12-06, en autonomie, sur `epic/tva-3-xml` (Epic 81 fusionné, tête
7e80b426e ; 83-1 rédigée et en validation, non développée). Contexte relu au code de cette tête ; les numéros de
ligne cités sont ceux de ce commit. Découpée dès la fiche en 83-4a (serveur) et 83-4b (écran, PDF, manuel). Le 2026-12-06, la fille 83-4b a été regroupée
avec la fille d'écran de 83-3 en `83-3b-concordance-corrections-ecran.md` (C-0-7). -->

## Story

En tant qu'**assujetti à la TVA en méthode effective dont une part de l'impôt préalable n'est pas déductible**
(prestations exclues, usage mixte, part privée, subventions),
je veux **que le formulaire du décompte montre mes corrections de l'impôt préalable (410, 415, 420) avec leur motif,
et, code par code, la part de l'impôt préalable que je n'ai pas déduite**,
afin de **pouvoir justifier chaque correction devant l'AFC et de voir, avant le dépôt, un impôt préalable déduit en
entier sur un code qui ne l'est qu'en partie** (art. 29 à 33 LTVA, #393).

- Epic **83**, story **3.4** de la conception (§ 3.1 « La déductibilité », § 4, § 12 ligne 3.4). Fichier d'epic :
  `_bmad-output/planning-artifacts/epic-83-decompte-tva.md`.
- **Issue** : `refs #393` seulement (fermeture **partielle**, ce qui reste ouvert est écrit plus bas). Aucun mot-clé
  de fermeture, ni dans les commits ni dans la PR de l'epic pour #393.
- **Aucune migration.** Aucune règle propre à un utilisateur. Aucun changement des chiffres du formulaire de 83-1.

## Découpage (règle de splitting préventif)

| Fille | Contenu | Modules | Dépend de |
|---|---|---|---|
| **83-4a** — `83-4a-corrections-impot-prealable-serveur.md` | calcul pur : liste des corrections et de leur motif, part non déductible par code, avertissements ; champs neufs de `FormulaireTva` ; concordance sans faux écart ; `docs/api-external.md` | `kesh-core`, `kesh-api` (tests e2e), `kesh-db` (seulement si la lecture des taux de 83-1 ne couvre pas les codes d'achat), docs | 83-1, 83-3 |
| **83-3b** (ex-83-4b, regroupée, C-0-7) — `83-3b-concordance-corrections-ecran.md` | écran du formulaire et PDF : motifs au détail des 410, 415, 420, section « part non déductible », avertissements traduits ; manuel utilisateur — avec la section « Concordance » de 83-3 | `frontend`, `kesh-report` et `kesh-api` (PDF), catalogues i18n, `docs/manual` | 83-4a, 83-3a, 83-2 |

**Motif du découpage.** Le compte des modules de la story entière (cinq : `kesh-core`, `kesh-api`, `kesh-report`,
`frontend`, catalogues, plus `kesh-db` au besoin) touche le seuil de la règle ; surtout, les deux moitiés n'ont pas
les mêmes dépendances : la moitié serveur ne dépend que de 83-1 (et du test de 83-3), et c'est elle seule dont 83-5b
(XML) a besoin ; la moitié écran attend l'écran et le PDF de 83-2. Les fusionner obligerait 83-5b à attendre 83-2.
Aucun cycle de dépendance Cargo, chaque fille se teste seule (C-4-1).

## Ce que l'Epic 81 fait déjà (établi au code, tête 7e80b426e)

1. **Part déductible d'un code** : `vat_codes.deductible_pct` (0 à 100, 100 par défaut) ; différente de 100
   **seulement** pour les genres `purchase` et `acquisition` (`valider_code`,
   `crates/kesh-core/src/accounting/vat_codes.rs:362-368`, refus `DeductibleOutOfRange`, `DeductibleNotAllowed`) ;
   champ `deductiblePct` de l'écran des codes (`frontend/src/lib/features/vat-codes/VatCodeDialog.svelte:73`) et de
   l'API (`crates/kesh-api/src/routes/vat_codes.rs:131`). Le jeu suisse pose 100 partout (`vat_codes.rs:401`).
2. **Scission pure** : `scinder_tva(montant, pct) -> (déductible, non déductible)` (`vat_lines.rs:724`, déductible =
   `line_vat_amount(montant, pct)`, reste exact) et `tva_attendue(base, taux, pct)` (`:732`) ; parité TypeScript
   `scinderTva` / `tvaAttendue` (`frontend/src/lib/features/journal-entries/vat-lines.ts:304`, `:313`).
3. **Scission à la saisie** (81-5a) : le bouton « Ajouter la ligne de TVA » (`taxLineOffer`, `vat-lines.ts:435`) d'un
   groupe d'un code **`purchase`** partiellement déductible insère la ligne `tax` de la part déductible au compte
   `VatRecoverable` **et** la part non déductible en **ligne ordinaire, sans code**, au compte de la première base
   (`:474-494`) — choix C-4-18 de l'Epic 81 (Q-4-1) : la part non déductible **n'est pas une ligne codée**. Le bouton
   n'est pas offert pour un code `acquisition` (motif `kind`, `:453`).
4. **Contrôle à l'enregistrement** (81-4b) : l'avertissement `VAT_AMOUNT_DEVIATION` compare, côté impôt préalable,
   la TVA saisie à la **part déductible** de base × taux (`avertissements_du_groupe`, `vat_lines.rs:534`, `pct` `:582`,
   tolérance `0,01 × max(1, nombre de bases)` `:598`, `:641`) ; non bloquant, non conservé (rendu à la réponse du
   `POST`/`PUT`).
5. **Codes de correction** (jeu suisse, `vat_codes.rs:631-668`) : `DEGR` (410, sans catégorie), `COR` (415,
   `normal`), `CORRED` (415, `reduced`), `REDDED` (420, sans catégorie) ; règle : 415 exige une catégorie, 410 et 420
   l'interdisent (`categorie_exigee`, `vat_codes.rs:303-313`) ; part déductible toujours 100.
6. **Motif** : une écriture porte un **libellé obligatoire** — `accounting::validate` refuse un libellé vide
   (`crates/kesh-core/src/accounting/balance.rs:189`) et la base le contraint pour **tous** les chemins d'écriture
   (`chk_journal_entries_description_nonempty`, `crates/kesh-db/migrations/20260412000001_journal_entries.sql:31`).
   Les lignes d'écriture n'ont **pas** de libellé propre (`JournalEntryLine`, `entities/journal_entry.rs:153-198`).
7. **Ce que 83-1 compte** (fiche en validation) : 400/405 = lignes `tax` des codes `purchase` (`débit − crédit`), la
   part non déductible n'y étant pas (AC-10) ; 410 = `débit − crédit`, 415 et 420 = `crédit − débit` des lignes `tax`
   des codes `correction` (C-1-15) ; `impot_prealable = 400 + 405 + 410 − 415 − 420` (AC-11) ; lignes `base` des codes
   `purchase` et `correction` « sans contribution admise » (AC-10 bis) ; le détail `lines` porte la `description` de
   l'écriture (AC-13). Le motif et la part déductible au formulaire sont renvoyés à 83-4 (C-1-15).

## Ce que la story ajoute (réparti entre les filles)

- **Motif** (83-4a, 83-3b) : le motif d'une correction est **le libellé de l'écriture**, déjà obligatoire ; aucun
  refus neuf, aucune colonne neuve (C-4-2). Le formulaire porte la liste des corrections (une par écriture et chiffre,
  avec son motif) ; l'écran et le PDF l'affichent au détail des 410, 415, 420.
- **Part non déductible par code** (83-4a, 83-3b) : information, sans effet sur aucun chiffre — base, part
  déductible et part non déductible **attendues** par `tva_attendue` / `scinder_tva` (les fonctions de la saisie et du
  contrôle, aucun calcul divergent), et impôt préalable effectivement déduit (C-4-3).
- **Concordance** (83-4a) : la part non déductible portée à la charge n'est pas un écart ; l'écart base × taux d'un
  code partiellement déductible se juge sur la part déductible, par la même fonction (C-4-5).
- **Avertissements** (83-4a, 83-3b) : impôt préalable déduit au-delà de la part déductible d'un code à
  `deductible_pct` < 100 (la part non déductible n'a pas été scindée) ; chiffre 410, 415 ou 420 négatif sur la
  période. « Correction sans motif » ne peut pas se produire (libellé obligatoire) : pas d'avertissement (C-4-2).

## Limites écrites

- **Factures fournisseur** : leur validation débite encore l'impôt préalable de la totalité de la TVA
  (`crates/kesh-db/src/repositories/supplier_invoices.rs:114-141`, texte de #393) ; elles ne sont pas touchées ici —
  **Epic 85** (documents codés).
- **Acquisitions** : la part non déductible d'un code `acquisition` est montrée au formulaire (83-4a), mais la saisie
  ne la scinde pas (bouton absent, `vat-lines.ts:453`) ; à tracer (issue à ouvrir par l'orchestrateur, Q-4-4).
- **Calcul des corrections** : Kesh ne calcule ni la réduction proportionnelle (double affectation, art. 30), ni la
  part privée (art. 31), ni la réduction pour subventions (art. 33 al. 2) ; l'utilisateur passe l'écriture codée, le
  formulaire la montre avec son motif.

## Ce qui reste ouvert de #393 après la story

Le débit à 100 % des factures fournisseur (Epic 85) ; l'aide au calcul des corrections des art. 30, 31 et 33 ; le
lien automatique entre un chiffre d'affaires exclu (art. 21, 29) et la réduction de la déduction ; la scission des
acquisitions à la saisie ; le rappel de la reprise sur cinq ans (art. 42). Commentaire à poser sur l'issue par
l'orchestrateur à la PR de l'epic.

## Choix autonomes et questions produit (communs aux filles)

À reporter au registre `epic-83-choix-autonomes.md` par l'orchestrateur (cette fiche n'y écrit pas).

- **C-4-1** — Découpage 83-4a (serveur) / 83-4b (écran, PDF, manuel ; regroupée depuis dans 83-3b, C-0-7), par les dépendances (83-5b n'attend que la
  moitié serveur). Alternative : une seule story (cinq modules, au seuil). Réversible.
- **C-4-2** — Le motif d'une correction est le **libellé de l'écriture**, obligatoire partout (validation et
  contrainte de base). Pas de champ neuf (une colonne serait une migration, exclue de l'epic), pas de refus neuf, pas
  d'avertissement « sans motif » (impossible). Alternative écartée : un libellé de ligne (inexistant) ou un champ
  « motif » dédié (migration, Epic 84 au plus tôt ; Q-4-1).
- **C-4-3** — La part non déductible au formulaire est une **information attendue**, calculée par `tva_attendue` et
  `scinder_tva` sur la base du groupe et le taux à la date, à côté de l'impôt préalable effectivement déduit ; la
  ligne ordinaire de la part non déductible n'étant pas codée (C-4-18 de l'Epic 81), elle ne se retrouve pas au grand
  livre par un code. Aucun chiffre ne change.
- **C-4-4** — L'avertissement « non scindé » ne vise que l'excès de déduction (déduit > part déductible attendue +
  tolérance de 81-4b) ; un défaut de déduction relève de la concordance (écart base × taux). Non bloquant (principe
  5 : Kesh avertit sur le discutable) ; Q-4-2.
- **C-4-5** — À la concordance, l'attendu d'un groupe d'un code partiellement déductible, côté impôt préalable, est
  sa part déductible (`tva_attendue(…, Some(pct))`), comme à la saisie.
- **C-4-6** — Les sens 410 = `débit − crédit`, 415 et 420 = `crédit − débit` (C-1-15) sont confirmés par la formule du
  formulaire (impôt préalable = 400 + 405 + 410 − 415 − 420) ; un chiffre de correction négatif sur la période est
  averti (non bloquant), non refusé.

- **Q-4-1** — Un champ « motif » distinct du libellé (choix : le libellé suffit) ?
- **Q-4-2** — L'excès de déduction d'un code partiellement déductible doit-il **bloquer** le XML (83-5b) ? Suivi :
  non bloquant.
- **Q-4-3** — Un chiffre 410, 415 ou 420 négatif (contre-passation d'une correction d'une période antérieure) : à
  déclarer négatif, ou à reporter en sens inverse sur un autre chiffre ? Suivi : montré tel quel, averti.
- **Q-4-4** — Scission des acquisitions partiellement déductibles à la saisie (bouton absent) : dans quel epic ?

## Notes de version

Celles de 83-4a et de 83-3b (qui porte celles de l'ex-83-4b) ; rien de propre à la mère.

## Change Log

- 2026-12-06 — Fiche créée et découpée (`split`) : filles 83-4a (`drafted`) et 83-4b (`drafted`) ; choix C-4-1 à
  C-4-6, questions Q-4-1 à Q-4-4.
- 2026-12-06 — Regroupement : la fille 83-4b (`83-4b-corrections-impot-prealable-ecran-pdf.md`, retirée) est réunie
  avec la fille d'écran de 83-3 en **83-3b — Concordance et corrections à l'écran**
  (`83-3b-concordance-corrections-ecran.md`), qui garde ses AC (AC-7 à AC-11 et parts des AC-12 à AC-15) et ses choix
  C-4-11, C-4-12 ; motif : la borne de dix stories de l'epic et les fichiers communs — C-0-7.
