# Story 86-8 — Transitions de méthode

Status: moved

> **Sortie de l'Epic 86** (registre, C-0-17) : cette story est proposée à l'Epic 87, qui porte la transition
> convenu ↔ reçu ; il reprend la fiche, la renumérote et la valide (aucune passe de validation faite dans l'Epic 86).
> S'il ne la prend pas, elle ouvre un epic de suite de la TDFN. Les renvois « 86-x » sont ceux de l'Epic 86 au moment
> du départ (86-1 est devenue 86-1a et 86-1b, 86-4 est devenue 86-4a et 86-4b).
> *(Annoté le 2026-12-25 : l'Epic 87 ne l'a pas prise — son registre, C-0-19. Elle ouvre donc un petit epic dédié aux
> transitions de méthode, art. 79, 81 et 107 OTVA, après les Epics 86 et 87.)*

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie (mode non interactif), sur `epic/tva-6-tdfn`
(tête `403b05fe3` ; le code de `crates/`, `frontend/` et `docs/` y est celui de `75f6a73c5` : Epics 81, 82, la partie
« gels » de l'Epic 88, l'Epic 83 jusqu'à 83-5b, l'Epic 84 de 84-1 à 84-5). Aucune fiche sœur de l'Epic 86 n'existait à
l'écriture (86-1 à 86-7 écrites en même temps) : ce que cette story attend de chacune est à la section « Dépendances »
et se recontrôle à la validation et à l'étape 0 (T0). Lignes citées : ce commit. -->

## Story

En tant qu'**Administrateur d'une société assujettie qui change de méthode de décompte** (méthode effective vers le
taux de la dette fiscale nette ou le taux forfaitaire, ou retour à la méthode effective),
je veux que Kesh, dès l'enregistrement du changement, me **propose** l'écriture de transition que le droit exige —
reprise de l'impôt préalable sur la valeur résiduelle des biens, ou dégrèvement ultérieur —, datée, codée par genre
et par chiffre, sur le compte d'impôt préalable, avec les montants **que je saisis**, et ne la crée qu'après ma
confirmation,
afin que le décompte de la dernière période de l'ancienne méthode, ou de la première de la nouvelle, porte la
correction au bon chiffre, sans que Kesh calcule une valeur résiduelle qu'il ne connaît pas (art. 73 OTVA) ni passe
une écriture d'office.

- Epic **86** (« TDFN et taux forfaitaires », TVA-6 de la conception), story **86-8** du découpage du kickoff (C-0-5) ;
  conception 6.5. Fichier d'epic : `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md`, ligne 86-8.
- **Serveur et écran** dans la même story (C-0-5 : « 86-3, 86-6 et 86-8, petites, portent serveur et écran »).
- **Aucune migration**. **Contrat de l'API** : un ajout (une route de lecture) et le texte d'un avertissement existant
  dont la condition se resserre (C-8-3).
- **Aucune issue rattachée** ; commits en `refs` seulement s'il y a lieu.

## Ce que la conception et le droit demandent (recopié, fait foi pour le développement)

- **Conception § 0, principe 6** : « Un appariement propose, il ne crée jamais. L'écriture du décompte, le recodage et
  les **transitions de méthode** sont des propositions, que l'utilisateur confirme. »
- **Conception § 2.2** (contrôles à l'enregistrement d'un réglage) : « Effective → TDFN : … **avertit** (durée, seuils,
  délai d'annonce) ; **propose la reprise de l'impôt préalable sur la valeur résiduelle** (§ 2.3) » ; « TDFN →
  effective : après une période au moins | avertit ; **propose le dégrèvement ultérieur** ». Les avertissements sont
  posés par l'Epic 81 (`vat_settings.rs`) : **cette story ne les refait pas**.
- **Conception § 2.3** (les écritures de transition, toujours proposées) :

  | Changement | Ce que Kesh propose | Source |
  |---|---|---|
  | Effective → TDFN | une écriture de reprise de l'impôt préalable sur la valeur résiduelle des biens, **que l'utilisateur saisit** ; le calcul de la valeur résiduelle reste à sa charge | art. 79 al. 3-4 OTVA ; art. 73 OTVA |
  | TDFN → effective | une écriture de dégrèvement ultérieur, en code 410 | art. 81 al. 4-5 OTVA |
  | Convenu ↔ reçu | transfert entre comptes différés et comptes de TVA | art. 106-107 OTVA — **hors de cette story** (Epic 87) |

  « Les stocks au changement de méthode restent *à confirmer* (`droit-tva.md` § 11.7). »
- **Conception § 4** : « Ce qui distingue un ajustement d'une erreur, c'est la date de l'écriture. Une écriture codée
  datée d'une période déposée n'est admise que si cette période est rouverte (§ 6.1). »
- **Conception § 3.1** : 410, 415, 420 = « lignes des codes `correction` (dégrèvement ultérieur, corrections,
  réductions) » ; en TDFN : « Viennent ensuite 415 (corrections) et 500 ».
- **Droit** (`droit-tva.md`) : § 4.1 — tout changement de méthode prend effet au début d'une période fiscale (art. 37
  al. 4 LTVA) ; § 4.2 — « Effective → TDFN : l'impôt préalable sur les biens et prestations est remboursé à
  concurrence de leur valeur résiduelle au moment du changement (art. 79 al. 3 OTVA) » ; « TDFN → effective : un
  dégrèvement ultérieur, sur la valeur résiduelle, dans la période suivante (art. 81 al. 4-5 OTVA) » ; « les débiteurs
  et créanciers sont corrigés dans les deux cas (art. 79 al. 4 ; art. 81). La valeur résiduelle se calcule selon
  l'art. 73 OTVA » ; « *Déduit* : les stocks relèvent de ces biens. Ce n'est pas lu » ; § 1 — TDFN et taux forfaitaires :
  impôt préalable « aucun » ; § 11.7 — « Les corrections de stocks au changement de méthode » : à confirmer.
- **Registre de l'epic** : **C-0-10** — débiteurs et créanciers : en convenu, rien n'est proposé (déjà déclarés dans
  leur période, *déduit*, écrit au manuel) ; en reçu, l'Epic 87 ; 86-8 ne propose que la reprise et le dégrèvement.
  **Q-0-3** — *réponse retenue en attendant* : reprise datée du dernier jour de la dernière période en effective,
  codée en correction (chiffre 415) ; dégrèvement daté de la première période en effective, codé au chiffre 410 ;
  constantes nommées de 86-8, à confirmer. **C-0-6** — constantes de droit dans `kesh_vat::droit`, en un seul endroit.

## Contexte au code (relevé à `403b05fe3`)

### État du code lu

- **Réglages par année** — `crates/kesh-core/src/accounting/vat_settings.rs` : `VatMethod` (`vat_codes.rs:120`, trois
  valeurs) ; `ReglageAnnee` (`:326`) ; `periodicites_admises` (`:299`) ; constantes `PERIODES_MIN_EFFECTIVE_AVANT_TDFN`
  (`:229`) et voisines, que 86-1 déplace dans `kesh_vat::droit` (C-0-6). Les avertissements de changement sont posés
  par `avertissements_de_l_annee` (`:947`) : `NetTaxRateTooEarly` (`:967-972`), `EffectiveTooEarly` (`:974-979`),
  `FlatRateTooShort` (`:981-985`), `AnnouncementDeadlinePassed` (`:998-1006`) et **`TransitionEntriesNotProposed`**
  (`:1007-1014`) :
  ```rust
  if r.method != p.method || r.consideration != p.consideration {
      v.push(Avertissement::annee(C::TransitionEntriesNotProposed, Nature::Information, n));
  }
  ```
  Liste close des dix-neuf codes (`:629-649`, `ALL` `:654-674`, `as_str` `:677-699`, `est_de_changement` `:714-724`).
  Tests : `annee_precedente_inconnue_n_emet_pas_les_changements` (`vat_settings_tests.rs:554-559`),
  `transition_entries_not_proposed` (`:896-914`).
- **Textes de cet avertissement** : `crates/kesh-i18n/locales/fr-CH/messages.ftl:5397`, `de-CH:5307`, `en-CH:5313`,
  `it-CH:5308` (« Kesh ne propose pas encore les écritures de transition du changement de méthode ou de mode ») ; repli
  `frontend/src/lib/features/vat-settings/vat-settings-labels.ts:42` ; garde des clés
  `frontend/src/lib/shared/i18n-keys.test.ts:1832` ; manuel `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:515`
  (« écritures de transition pas encore proposées par Kesh »).
- **Routes des réglages** — `crates/kesh-api/src/routes/vat_settings.rs` : lectures `get_vat_settings` (`:569`) et
  `get_vat_status` (`:604`), montées pour tout rôle et les clés d'API (`crates/kesh-api/src/lib.rs:1465-1473`) ;
  mutations Administrateur (`lib.rs:378-391`) ; `annee_du_chemin` (`vat_settings.rs:321`, refus `400
  VALIDATION_ERROR`) ; `put_year` (`:842`). Repository : `crates/kesh-db/src/repositories/vat_settings.rs`
  `load_for_company` (`:54`), `find_year_for_company` (`:340`).
- **Codes** — `crates/kesh-core/src/accounting/vat_codes.rs` : genre `Correction` (`:41-42`), chiffres admis
  `[410, 415, 420]` (`:88`) ; catégorie exigée pour 415, interdite pour 410 et 420 (`categorie_exigee`, `:296-306`).
  Jeu suisse : un code de chiffre 410 sans catégorie, méthode effective seule ; deux codes de chiffre 415 (catégories
  `normal`, `reduced`), les trois méthodes ; un code 420 (`:644-680`) — **leurs noms ne s'emploient jamais dans le
  code de production**. Entité `crates/kesh-db/src/entities/vat_code.rs:28-48` (`kind`, `form_box`, `rate_category`,
  `valid_*`, `active`, `jurisdiction`) ; `list_by_company` (`repositories/vat_codes.rs:67`).
- **Chiffres et sens** — `crates/kesh-core/src/accounting/vat_form.rs` : `CHIFFRE_DEGREVEMENT_ULTERIEUR = 410`
  (`:92`), `CHIFFRE_CORRECTION_PREALABLE = 415` (`:94`) ; `SENS_PREALABLE = DebitMoinsCredit` pour 410
  (`:180`), `SENS_CORRECTION_REDUCTRICE = CreditMoinsDebit` pour 415 (`:183`, « à confirmer », C-1-15) ; `prealable`
  (`:189-198`) : le 410 s'ajoute à l'impôt préalable, le 415 s'en retranche. **Conséquence** : la ligne de TVA d'une
  reprise est **au crédit** du compte d'impôt préalable ; celle d'un dégrèvement **au débit**. Périodes :
  `periodes_de_l_annee` (`:280`), `periode` (`:287`).
- **Ligne codée** — `crates/kesh-core/src/accounting/vat_lines.rs` : refus de rang 1 à 10 (`:318-345`) — rang 3 (date
  non assujettie, code de correction), rang 4 (code non valide pour la méthode de l'année), **rang 5 (ligne de TVA
  d'un code `CH` en TDFN ou en taux forfaitaire, `:551-560`)**, rang 6 (ligne de TVA hors compte de TVA), rang 10
  (ligne de TVA sans base dans un groupe sans ligne de base : la **base déclarée** `baseAmount` l'admet).
  `avertissements_du_groupe` (`:608`) : pas d'avertissement base × taux pour un code sans catégorie (410) ;
  avertissement `VAT_AMOUNT_DEVIATION` possible pour un 415 (catégorie, taux à la date). Rang 5 ⇒ **la reprise doit
  être datée dans une année en méthode effective** (la dernière de l'ancienne méthode), le dégrèvement aussi (la
  première de la nouvelle) : c'est ce que fixe Q-0-3, et ce qui rend la date non négociable par l'écran.
- **Comptes** — `AccountRole::VatRecoverable` (`crates/kesh-core/src/chart_of_accounts/mod.rs:76`, singleton `:163`) ;
  lecture `find_singleton_role_in_tx` (`crates/kesh-db/src/repositories/accounts.rs:742`).
- **Exercices et décomptes** — `fiscal_years::find_open_covering_date` (`repositories/fiscal_years.rs:1016`) ;
  `vat_returns::find_current_for_period` (`repositories/vat_returns.rs:744`, statuts `filed` et `reopened`). Une
  écriture codée datée d'une période déposée et non rouverte est refusée par le gel de 84-2 (`409 VAT_PERIOD_FILED`,
  `kesh-db/src/errors.rs:2886`) — refus existant traversé, qui deviendra un avertissement à l'epic de suite des
  périodes déposées (décision du décideur TVA du 2026-12-17) : une écriture de transition ne doit pas en dépendre.
- **Création d'une écriture** — `POST /api/v1/journal-entries` (corps `CreateJournalEntryBody`,
  `frontend/src/lib/features/journal-entries/journal-entries.types.ts:358-379` ; ligne `CreateJournalEntryLineRequest`
  `:316-327`, `vat: { codeId, role, group, baseAmount? }` `:54-60` ; client `createJournalEntry`
  `journal-entries.api.ts:85-90`). Elle trace déjà `journal_entry.created` à l'audit et rend les avertissements de TVA.
  Le formulaire d'écriture (`JournalEntryForm.svelte:116-194`) n'a **pas** de pré-remplissage en création :
  `initialEntry` le met en mode édition (`:200`).
- **Écran des réglages** — `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte` (664 lignes) : dialogue
  unique `Dialogue` (`:71-77`), `appel` (`:191-230`), `enregistrer` (`:234-262` : simulation, avertissements, motif,
  enregistrement réel, `toast.success`, `fermer()`, `load()`) ; client `vat-settings.api.ts` (`putYear` `:66`).
  E2E existant `frontend/tests/e2e/vat-settings.spec.ts` (captures par `capturePath`, `:28-30`) ; aides
  `frontend/tests/e2e/helpers/vat-settings.ts`.
- **API externe** — `docs/api-external.md:245` (table des routes, ligne « Paramètres TVA ») et `:2318-2345`
  (paragraphe des réglages TVA).
- **Manuel** — `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:494-524` (§ « Paramètres TVA »,
  `sec:parametres-tva`).

### Le symétrique existe-t-il ? (DRY)

Recherché : `grep -rn -i "transition" crates/ frontend/src --include=*.rs --include=*.ts --include=*.svelte` ne rend que
l'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` ; aucune proposition d'écriture de transition n'existe. Les
propositions voisines — assistant de TVA (`POST …/vat-assistant`, 82-1), réévaluation de fin d'exercice (37-5) — ne se
réemploient pas telles quelles : l'assistant part d'un montant de pièce et d'un taux, la transition d'un montant
d'impôt saisi et d'un chiffre. Réemplois retenus : `periodes_de_l_annee`, `find_singleton_role_in_tx`,
`find_open_covering_date`, `find_current_for_period`, `POST /journal-entries` (validation, audit, avertissements),
`AccountAutocomplete.svelte`, la traduction des refus d'écriture (`vat-refusals.ts`, `errorMessageOf`).

## Le modèle de la transition (décisions structurantes)

1. **Quand y a-t-il transition ?** Pour l'année `N` réglée et l'année `N − 1` réglée (C-8-1) :

   | Méthode `N − 1` | Méthode `N` | Transition proposée | Date (Q-0-3) | Chiffre |
   |---|---|---|---|---|
   | `effective` | `net_tax_rate` ou `flat_rate` | **reprise de l'impôt préalable** (`input_tax_recapture`) | dernier jour de la dernière période de `N − 1` (= 31 décembre `N − 1`) | 415 |
   | `net_tax_rate` ou `flat_rate` | `effective` | **dégrèvement ultérieur** (`subsequent_input_tax_deduction`) | premier jour de la première période de `N` (= 1er janvier `N`) | 410 |
   | `net_tax_rate` ↔ `flat_rate` | | aucune (`no_input_tax_change`) — les deux méthodes sont sans impôt préalable (Q-8-1) | — | — |
   | même méthode | | aucune (`same_method`) | — | — |

   Le taux forfaitaire suit la TDFN dans les deux sens (Q-8-1 : « appelle-t-il une transition ? » — la conception ne le
   dit pas ; la méthode est sans impôt préalable comme la TDFN, `droit-tva.md` § 1 ; réponse retenue : oui, mêmes
   écritures, à confirmer).
2. **Kesh propose, l'utilisateur saisit et confirme.** La proposition donne la date, la période, le chiffre, les codes
   candidats (genre `correction`, chiffre, valides pour la méthode de la date, actifs, juridiction `CH` — jamais par
   nom), le compte d'impôt préalable (rôle `VatRecoverable`), le côté de la ligne de TVA, et ce qui empêcherait la
   création (`blockers`). **Les montants viennent de l'utilisateur** : l'impôt préalable à reprendre ou à dégrever, et
   la valeur résiduelle (hors TVA), portée en **base déclarée** de la ligne de TVA (rang 10). Kesh ne calcule ni l'une
   ni l'autre (art. 73 OTVA).
3. **Création après confirmation, par la route existante** (C-8-2) : le dialogue construit le corps de
   `POST /api/v1/journal-entries` (deux lignes, journal `OD`) et ne l'envoie qu'après une étape de confirmation qui
   récapitule l'écriture. Aucune route d'écriture neuve, aucune action d'audit neuve : la trace est celle de toute
   écriture (`journal_entry.created`), le libellé dit la transition.
4. **Les deux lignes** (montant `M` saisi, base déclarée `B` saisie, contrepartie `X` choisie) :

   | Transition | Ligne 1 | Ligne 2 |
   |---|---|---|
   | reprise (415) | `X` au débit `M`, sans code | compte d'impôt préalable au **crédit** `M`, `vat { codeId, role: tax, group: 1, baseAmount: B }` |
   | dégrèvement (410) | compte d'impôt préalable au **débit** `M`, `vat { codeId, role: tax, group: 1, baseAmount: B }` | `X` au crédit `M`, sans code |

   Le côté vient du sens du chiffre (`SENS_CORRECTION_REDUCTRICE`, `SENS_PREALABLE`, `vat_form.rs:180-198`), rendu par
   la route (`taxLineSide`), jamais recodé par l'écran.
5. **Signaler, jamais bloquer** : la route ne refuse rien d'autre que le chemin mal formé. Ce que le `POST` refuserait
   se dit d'avance (`blockers`, liste close) et désactive le bouton de création avec son motif ; une écriture qui
   semble déjà passée se signale (`existingEntries`), sans empêcher.

## Critères d'acceptation

### A. Le calcul (`kesh-core`, pur) et les constantes (`kesh-vat`)

**AC-1 — Constantes de droit.** Le module `kesh_vat::droit` (créé par 86-1) reçoit, avec source et état lu, et une
entrée chacune au registre `CONSTANTES_A_CONFIRMER` :
- `CHIFFRE_TRANSITION_REPRISE: u16 = 415` (art. 79 al. 3 OTVA ; Q-0-3) ;
- `CHIFFRE_TRANSITION_DEGREVEMENT: u16 = 410` (art. 81 al. 4-5 OTVA ; Q-0-3) ;
- `JOUR_TRANSITION_REPRISE: JourDeTransition = JourDeTransition::DernierJourDeLAnneePrecedente` ;
- `JOUR_TRANSITION_DEGREVEMENT: JourDeTransition = JourDeTransition::PremierJourDeLAnnee` ;
- `TRANSITION_TAUX_FORFAITAIRE_COMME_TDFN: bool = true` (Q-8-1).
`JourDeTransition` est un `enum` de la crate (sans dépendance). Un test de `kesh-vat` vérifie que chaque nom figure
au registre ; un test de `kesh-core` vérifie que les deux chiffres sont admis pour le genre `Correction`
(`VatCodeKind::Correction.form_boxes()`), et que `CHIFFRE_TRANSITION_DEGREVEMENT == CHIFFRE_DEGREVEMENT_ULTERIEUR` et
`CHIFFRE_TRANSITION_REPRISE == CHIFFRE_CORRECTION_PREALABLE` (`vat_form.rs:92-94`) — égalité gardée, sans second
littéral dans le module neuf.

**AC-2 — `transitions_de_l_annee`.** Module neuf `crates/kesh-core/src/accounting/vat_transitions.rs`, fonction pure
`transitions_de_l_annee(annees: &[ReglageAnnee], year: i32) -> Transitions` ; `Transitions { previous: Option<(i32,
VatMethod)>, reason: Option<MotifSansTransition>, items: Vec<TransitionProposee> }`. Table de l'AC (cas écrits) :
1. `N` absente → `reason = YearNotSet`, `items` vide ;
2. `N − 1` absente → `PreviousYearNotSet` ;
3. même méthode → `SameMethod` ;
4. `net_tax_rate` ↔ `flat_rate` → `NoInputTaxChange` ;
5. `effective` → `net_tax_rate` : un item `InputTaxRecapture`, chiffre 415, date 31.12.`N − 1`, période = dernière
   période de `N − 1` selon **sa** périodicité (`periodes_de_l_annee(N − 1, p).last()` : 12 en mensuel, 4 en
   trimestriel, 1 en annuel) ;
6. `effective` → `flat_rate` : idem (Q-8-1 ; si `TRANSITION_TAUX_FORFAITAIRE_COMME_TDFN` est faux, `reason =
   NoInputTaxChange` — branche testée par une fonction interne paramétrée) ;
7. `net_tax_rate` → `effective`, `flat_rate` → `effective` : un item `SubsequentInputTaxDeduction`, chiffre 410, date
   1.1.`N`, période 1 de `N` selon la périodicité de `N` ;
8. le côté de la ligne de TVA : `Credit` pour 415, `Debit` pour 410, **dérivé** de `prealable` / du sens du chiffre
   (fonction publique `sens_de_la_ligne_de_tva(chiffre) -> Option<Cote>` dans `vat_form.rs`, seule écriture de la
   table, C-8-6).
Le mode (convenu, reçu) n'entre pas dans la décision (C-0-10, Epic 87).

**AC-3 — `codes_candidats`.** Fonction pure `codes_candidats(codes: &[CodeCandidat], chiffre: u16, methode_de_la_date:
VatMethod, date: NaiveDate) -> Vec<CodeCandidat>` : genre `Correction`, `form_box == Some(chiffre)`, actif, valide pour
`methode_de_la_date`, juridiction `CH` ; triés par catégorie (`normal`, `reduced`, `special`, puis sans catégorie —
ordre lu d'une constante de catégories existante si elle existe, sinon déclaré ici et testé), puis par `id`. Le
premier est le code proposé. **Aucune comparaison sur le nom du code** (test : un jeu où les codes sont renommés rend
le même choix). `methode_de_la_date` vaut toujours `Effective` pour les deux transitions (rang 5) : la fonction le
reçoit tout de même, pour rester juste si Q-0-3 change.

**AC-4 — Limites écrites en code.** Doc-commentaire du module : stocks (`droit-tva.md` § 11.7, *à confirmer*, aucune
écriture distincte : ils relèvent des biens dont l'utilisateur saisit la valeur résiduelle, ce que le manuel dit) ;
débiteurs et créanciers (C-0-10) ; changement de mode (Epic 87) ; changement de taux net en cours d'année (C-0-7).

### B. Le serveur (`kesh-api`, `kesh-db`)

**AC-5 — Route.** `GET /api/v1/vat-settings/years/{year}/transitions`, montée à côté de `GET /vat-settings`
(`lib.rs:1465-1473`) : **tout rôle, clés d'API comprises** (lecture, comme les réglages). `year` lu par
`annee_du_chemin` (`400 VALIDATION_ERROR` hors forme). Aucune écriture, aucune trace d'audit. Réponse `200` :

```json
{
  "year": 2027,
  "method": "net_tax_rate",
  "previousYear": { "year": 2026, "method": "effective" },
  "reason": null,
  "transitions": [{
    "kind": "input_tax_recapture",
    "entryDate": "2026-12-31",
    "vatYear": 2026, "periodNumber": 4, "periodFrom": "2026-10-01", "periodTill": "2026-12-31",
    "formBox": 415,
    "taxLineSide": "credit",
    "codes": [{ "id": 31, "code": "…", "label": "…", "rateCategory": "normal" }],
    "proposedCodeId": 31,
    "vatAccount": { "id": 12, "number": "1170", "name": "…" },
    "blockers": [],
    "existingEntries": []
  }]
}
```
`reason` ∈ `year_not_set`, `previous_year_not_set`, `same_method`, `no_input_tax_change`, ou `null` quand
`transitions` n'est pas vide (liste close, testée). `previousYear` `null` si `N − 1` n'est pas réglée ; `method` `null`
si `N` ne l'est pas.

**AC-6 — `blockers` (liste close, ordre fixe).** Calculés à la lecture, chacun testé par un cas qui le fait apparaître
seul :
1. `code_missing` — aucun code candidat (AC-3) ;
2. `vat_account_missing` — aucun compte actif de rôle `VatRecoverable` ;
3. `not_registered_at_date` — la date de l'écriture n'est pas assujettie (`statut_a_la_date`) ;
4. `fiscal_year_unavailable` — aucun exercice **ouvert** ne couvre la date (`find_open_covering_date`) ;
5. `period_filed` — la version courante de la période est `filed` (non `reopened`) (`find_current_for_period`) ; le
   dialogue renvoie au rectificatif (Epic 84).
Chaque blocage correspond à un refus que le `POST` rendrait ; aucun n'est un refus de la route.

**AC-7 — `existingEntries`.** Les écritures de la société datées de `entryDate` qui portent une ligne de TVA codée
avec l'un des codes candidats, sur le compte d'impôt préalable (`{ journalEntryId, entryNumber, entryDate }`, au plus
10, triées par numéro). Lecture neuve dans `crates/kesh-db/src/repositories/vat_lines.rs`
(`coded_tax_lines_at_date(conn, company_id, date, code_ids, account_id)`), bornée par `company_id`. Signal seulement.

**AC-8 — Multi-société.** Réglages, codes, compte, exercices, décomptes et écritures lus avec `current_user.company_id`.
Test : deux sociétés, réglages différents ; la route de l'une ne rend ni les codes, ni le compte, ni les écritures de
l'autre ; une société sans réglage rend `year_not_set`.

**AC-9 — RBAC.** Administrateur, Comptable, Consultation et clé d'API (lecture seule et lecture-écriture) : `200`.
Sans jeton : `401`. La route n'est pas exposée par le serveur MCP (liste des routes exposées relue, inchangée).

**AC-10 — L'écriture créée passe le décompte au bon chiffre.** Test de bout en bout (`kesh-api/tests/
vat_transitions_e2e.rs`) : réglages 2026 effective trimestriel, 2027 TDFN semestriel ; la route propose la reprise ;
le corps construit **comme l'écran le construit** (fixture partagée qui reproduit AC-4 du modèle) est envoyé à
`POST /journal-entries` → `201`, une trace `journal_entry.created` ; le formulaire de 2026 T4 compte `M` au 415 (et
le total de l'impôt préalable diminue de `M`) ; `existingEntries` rend l'écriture à la lecture suivante. Symétrique :
2028 effective → dégrèvement au 410 de 2028 T1. Témoin : la même écriture datée du 1.1.2027 (année TDFN) est refusée
au rang 5 — preuve que la date n'est pas libre.

**AC-11 — Avertissement resserré (C-8-3).** `TRANSITION_ENTRIES_NOT_PROPOSED` n'est plus émis pour un changement de
méthode ; il l'est encore pour un changement de mode (convenu ↔ reçu, Epic 87). Condition `vat_settings.rs:1007` :
`r.consideration != p.consideration`. Les tests `transition_entries_not_proposed` (`vat_settings_tests.rs:896`) et
`annee_precedente_inconnue_n_emet_pas_les_changements` (`:554`) sont réécrits : changement de méthode seul → non émis ;
changement de mode → émis ; les deux → émis. La liste close (dix-neuf codes) ne change pas.

### C. L'écran (`frontend`)

**AC-12 — Après l'enregistrement d'un changement.** Dans `VatSettingsScreen.svelte`, après l'enregistrement **réel**
d'un `PUT …/years/{year}` réussi (`enregistrer`, `:252`), l'écran appelle `GET …/years/{year}/transitions` ; si
`transitions` n'est pas vide, il ouvre le dialogue **Écritures de transition** (`VatTransitionsDialog.svelte`, neuf,
`data-testid="vat-transitions-dialog"`). Rien ne s'ouvre pour une simulation, une suppression, une inscription, ni une
année sans transition. Un échec de lecture n'empêche pas l'enregistrement : une notification le dit, et le bouton de
l'AC-13 reste.

**AC-13 — Accès ultérieur.** Chaque ligne d'année dont la méthode diffère de celle de l'année précédente réglée porte
un bouton **Écritures de transition** (`data-testid="vat-year-transitions-{year}"`) qui ouvre le même dialogue. Le
dialogue fermé (« Plus tard ») ne laisse aucune trace.

**AC-14 — Le dialogue, par transition.** Titre selon le genre (reprise, dégrèvement) ; texte qui dit la règle (art. 79
al. 3 / art. 81 al. 4-5 OTVA), que **Kesh ne calcule pas la valeur résiduelle** (art. 73 OTVA) et ce qu'il advient
des stocks, débiteurs et créanciers (limites, une phrase chacune) ; date en forme suisse et période (« 4e trimestre
2026 ») ; chiffre ; liste des codes candidats (code et libellé ; le code proposé choisi ; chiffre et genre affichés,
jamais déduits du nom) ; compte d'impôt préalable affiché (non modifiable) ; champs saisis : **contrepartie**
(`AccountAutocomplete`, obligatoire, comptes imputables), **valeur résiduelle hors TVA** (`baseAmount`, obligatoire,
> 0), **impôt préalable à reprendre** ou **à dégrever** (obligatoire, > 0), **libellé** prérempli et modifiable
(« Reprise de l'impôt préalable — passage à la TDFN au 1er janvier 2027 »). Les montants s'analysent par l'aide de
saisie des montants existante (`amount-entry-centimes.ts`), comme le formulaire d'écriture.

**AC-15 — Confirmation puis création.** « Créer l'écriture » mène à une étape de **confirmation** qui récapitule les
deux lignes (compte, débit, crédit, code, base déclarée) ; « Confirmer » envoie `POST /api/v1/journal-entries`
construit par la fonction pure `transitionEntryBody(proposal, saisie)` (`vat-transitions.ts`, neuf). Succès : le
dialogue montre le numéro de l'écriture et un lien vers elle (`/journal-entries/{id}`), et les avertissements de TVA
de la réponse (par exemple `VAT_AMOUNT_DEVIATION` sur un 415, que le texte explique : taux historique ou part non
déductible). Refus : le message existant du refus (`errorMessageOf`, `vat-refusals.ts`) ; `JOURNAL_ENTRY_PROBABLE_DUPLICATE`
offre la confirmation existante (« Ce n'est pas un doublon, enregistrer », `confirmNotDuplicate`).

**AC-16 — Blocages et signal.** Un `blocker` désactive « Créer l'écriture » et affiche son motif (une phrase par code,
avec le chemin du geste : *Paramètres → Codes TVA*, *Plan comptable*, *Paramètres → Exercices*, rectificatif du
décompte). `existingEntries` non vide affiche « Une écriture semble déjà passée » avec ses liens, sans désactiver.

**AC-17 — Rôles à l'écran.** L'écran des réglages est réservé à l'Administrateur (inchangé) ; le dialogue n'y ajoute
aucun contrôle de rôle (l'Administrateur crée des écritures).

### D. Textes, documentation, captures

**AC-18 — i18n.** Clés neuves dans les quatre catalogues (`crates/kesh-i18n/locales/{fr,de,en,it}-CH/messages.ftl`),
bloc « 86-8 », préfixe `vat-transitions-` : titres, textes de règle, champs, boutons, étape de confirmation, cinq
blocages, cinq motifs `reason`, signal d'écriture existante, libellés par défaut, notification d'échec de lecture ;
replis TS identiques au texte français. Texte de `vat-settings-warning-transition-entries-not-proposed` récrit dans les
quatre locales (« … les écritures de transition du changement de mode (convenu ou reçu) ») et son repli
(`vat-settings-labels.ts:42`). `sitesTotal` de `i18n-keys.test.ts` **recompté** depuis la garde, non incrémenté.

**AC-19 — Manuel FR** (`.tex` seulement, sans PDF) : dans `rapports-comptables.tex`, § « Paramètres TVA », un
paragraphe neuf `\paragraph{Les écritures de transition.}` (quand, quoi, date et chiffre *à confirmer*, ce que Kesh ne
calcule pas, la confirmation, l'accès ultérieur, les blocages, les stocks, débiteurs et créanciers) avec deux
captures ; la puce « À savoir » (`:515`) récrite (« écritures de transition d'un changement de mode pas encore
proposées »).

**AC-20 — `docs/api-external.md`** : la route ajoutée à la table (`:245`) et décrite après le paragraphe des réglages
(`:2318-2345`) : forme, `reason`, `blockers`, `existingEntries`, rôles ; le resserrement de
`TRANSITION_ENTRIES_NOT_PROPOSED` noté.

**AC-21 — Captures** (thème clair, base de démonstration, hors dépôt sous `kesh-gate-logs/`, prises par l'E2E) :
`86-8-transition-reprise` (dialogue rempli), `86-8-transition-confirmation`, `86-8-transition-creee`,
`86-8-transition-degrevement`, `86-8-transition-bloquee` (`period_filed` ou `code_missing`), `86-8-bouton-annee`.

## Tâches

- [ ] **T0 — Étape 0** : relire au code chaque ligne citée (branche reprise des Epics 84 et 85, C-0-1) et chaque
  dépendance (section « Dépendances ») ; Change Log : lignes lues citées, écarts.
- [ ] **T1 — Tests d'abord** (AC-1 à AC-3, AC-11) : tests `kesh-vat` et `kesh-core` rouges sans le code.
- [ ] **T2 — `kesh-vat`** : constantes et `JourDeTransition` (AC-1).
- [ ] **T3 — `kesh-core`** : `vat_transitions.rs` (AC-2 à AC-4), `sens_de_la_ligne_de_tva` (`vat_form.rs`), condition
  resserrée (AC-11).
- [ ] **T4 — `kesh-db`** : `coded_tax_lines_at_date` (AC-7) ; si `find_singleton_role_in_tx` n'a pas de forme de
  lecture hors transaction, la route ouvre une transaction de lecture (pas de second SQL).
- [ ] **T5 — `kesh-api`** : handler `get_year_transitions` (`routes/vat_settings.rs`), montage, réponse, blocages ;
  `tests/vat_transitions_e2e.rs` (AC-5 à AC-10).
- [ ] **T6 — Frontend** : types et client (`vat-settings.types.ts`, `vat-settings.api.ts`), `vat-transitions.ts`
  (`transitionEntryBody`, analyse des saisies), `VatTransitionsDialog.svelte`, branchement dans
  `VatSettingsScreen.svelte` (AC-12, AC-13) ; Vitest.
- [ ] **T7 — Textes** : i18n quatre locales, replis, `sitesTotal` recompté (AC-18) ; manuel (AC-19) ;
  `docs/api-external.md` (AC-20).
- [ ] **T8 — E2E et captures** (AC-21) ; gates (section « Gates »).

## Dev Notes

### Ce que cette story ne fait pas
- Les avertissements de durée, de seuils et de délai d'annonce (Epic 81) : inchangés.
- Le changement de mode (convenu ↔ reçu) et les débiteurs et créanciers : C-0-10, Epic 87.
- Le calcul de la valeur résiduelle (art. 73 OTVA), des stocks (§ 11.7) : saisis par l'utilisateur.
- Une route d'écriture ou une action d'audit neuve (C-8-2).
- Le pré-remplissage du formulaire d'écriture en création (C-8-2, alternative écartée).

### Pièges
- **Rang 5** : une ligne de TVA d'un code `CH` est refusée dans une année TDFN ou forfaitaire. La reprise se date dans
  `N − 1` (effective) et le dégrèvement dans `N` (effective) : ne jamais proposer une date de l'année sans impôt
  préalable ; l'écran n'offre pas de champ de date (C-8-4).
- **Le côté de la ligne de TVA** vient du sens du chiffre ; inverser le côté donnerait un 415 négatif
  (`VAT_FORM_CORRECTION_NEGATIVE`) au formulaire.
- **Base déclarée obligatoire** (rang 10) : sans elle, le `POST` refuse ; l'écran l'exige avant la confirmation.
- **Codes par genre et chiffre, jamais par nom** : aucun littéral de code du jeu suisse dans le code de production ;
  les tests peuvent installer le jeu par la route d'installation.
- **Le dialogue suit l'enregistrement réel**, jamais la simulation (`dryRun`) : la proposition se lit sur l'état écrit.
- **Exercice** : la date du 31.12.`N − 1` peut tomber dans un exercice clôturé ; c'est un blocage, non un refus.

### Tests prescrits (tests d'abord ; chacun rougit sans le code)
- `kesh-vat` : AC-1 (registre).
- `kesh-core` (`vat_transitions_tests.rs`) : AC-2 (les sept cas de la table, quatre périodicités pour la dernière
  période de `N − 1`), AC-3 (filtres un à un, tri, renommage sans effet), AC-1 (égalités de chiffres), AC-11.
- `kesh-api/tests/vat_transitions_e2e.rs` (`#[sqlx::test]` sur le squash) : AC-5 (forme, `reason` × 4), AC-6 (cinq
  blocages, chacun seul), AC-7, AC-8, AC-9 (rôles et clés), AC-10 (de bout en bout, deux sens, témoin rang 5).
- Frontend Vitest : `vat-transitions.test.ts` (`transitionEntryBody` : deux genres, côtés, `baseAmount`, journal,
  contrepartie ; analyse des montants refusant 0, négatif, vide) ; `VatTransitionsDialog.test.ts` (blocages,
  confirmation, succès avec lien, refus, doublon, signal) ; `VatSettingsScreen.test.ts` étendu (ouverture après
  l'enregistrement réel seulement ; pas après simulation ; bouton par année) ; `vat-settings-labels.test.ts`.
- E2E `frontend/tests/e2e/vat-transitions.spec.ts` : réglages 2026 effective (API), 2027 TDFN par l'écran (motif
  saisi si l'exception l'exige) → dialogue → saisie → confirmation → écriture créée, lien ouvert, lignes codées
  visibles ; 2028 effective → dégrèvement ; bouton de l'année rouvre le dialogue, `existingEntries` affiché ; cas
  bloqué (code 410 désactivé par l'API → `code_missing`). Captures de l'AC-21.

### Mutations prescrites (chacune rougit au moins un test nommé au Change Log)
1. Le taux forfaitaire traité comme sans transition (`effective → flat_rate` → aucun item) → AC-2 cas 6 rougit.
2. `net_tax_rate ↔ flat_rate` rend une transition → AC-2 cas 4 rougit.
3. La reprise datée du 1.1.`N` → AC-2 cas 5 et AC-10 (rang 5) rougissent.
4. Le côté de la ligne de TVA inversé (reprise au débit) → AC-2 cas 8 et AC-10 (415 négatif) rougissent.
5. `codes_candidats` ne filtre pas la méthode de la date → AC-3 rougit.
6. `codes_candidats` choisit par nom → AC-3 (renommage) rougit.
7. `period_filed` vrai aussi pour `reopened` → AC-6 (période rouverte : aucun blocage) rougit.
8. La route lit les codes sans `company_id` → AC-8 rougit.
9. L'avertissement resserré oublie le mode → AC-11 (mode seul : émis) rougit.
10. Le dialogue s'ouvre après la simulation → Vitest `VatSettingsScreen` rougit.
11. `transitionEntryBody` omet `baseAmount` → Vitest et AC-10 rougissent.

### Inventaire des sites non résolus
Classe : « un endroit qui dit ou décide qu'une écriture de transition de méthode est (ou n'est pas) proposée ».
À inventorier à T0 et au Dev Agent Record (`grep -rn -i "transition" crates/ frontend/src docs/manual/fr docs/api-external.md
--include=*.rs --include=*.ts --include=*.svelte --include=*.ftl --include=*.tex --include=*.md`), chaque site classé
« résolu » ou « angle mort assumé » :
1. `avertissements_de_l_annee` (`vat_settings.rs:1007`) — résolu (AC-11) ;
2. les quatre textes de l'avertissement et son repli — résolus (AC-18) ;
3. le manuel (`rapports-comptables.tex:515`) — résolu (AC-19) ;
4. `docs/api-external.md` — résolu (AC-20) ;
5. `vat_transitions.rs` — seule décision (AC-2) ;
6. le changement de mode — angle mort assumé (Epic 87, l'avertissement le dit) ;
7. les stocks, débiteurs et créanciers — angle mort assumé (C-0-10, § 11.7 ; manuel).
Un site non classé est un finding de revue.

### Dérogation à la règle de splitting
La story touche **six modules** : `kesh-vat` (cinq constantes et un `enum`), `kesh-core` (module pur neuf, une
condition), `kesh-db` (une lecture), `kesh-api` (un handler, un test), `kesh-i18n` (catalogues) et `frontend` (un
dialogue, un branchement). Le seuil de cinq est dépassé d'un module, par deux ajouts mécaniques (`kesh-vat` : des
constantes déclarées par C-0-6 en un seul endroit ; `kesh-db` : une requête de lecture bornée). Le découpage est fixé
au kickoff (C-0-5 : « 86-8, petite, porte serveur et écran » ; aucune fiche ne se découpe sans accord de
l'orchestrateur). Risque accepté : faible — aucune règle métier ne se disperse, la décision vit dans une fonction pure.
Ligne de coupe si la revue boucle : 86-8a (AC-1 à AC-11) / 86-8b (AC-12 à AC-21), proposée à l'orchestrateur, non
appliquée.

### Gates (développement à venir)
- Au dernier commit de code : la story touche `crates/kesh-db/` → **nextest complète, sans ciblage** ; gate frontend
  (`npm run check`, `lint-i18n-ownership`, `test:unit`, `build`) ; **E2E partiel** : `vat-transitions.spec.ts`,
  `vat-settings.spec.ts`. `fmt` et `clippy` workspace. gate-ci et E2E complet : fin d'epic.
- Captures jointes au Dev Agent Record et au prompt de la revue de code ; le prompt nomme le manuel (`.tex`).

### Références
- Conception (hors dépôt) § 0 (principe 6), § 2.2, § 2.3, § 3.1, § 4, § 12 TVA-6 (6.5).
- `droit-tva.md` (hors dépôt) § 1, § 4.1, § 4.2, § 11.7.
- Fichier d'epic (noms partagés : route `…/transitions` ; constantes de 86-8 ; « Hors de l'epic ») ; registre
  `epic-86-choix-autonomes.md` (C-0-5, C-0-6, C-0-7, C-0-10, Q-0-3).
- CLAUDE.md § Review Iteration Rule, § Règle de splitting préventif, § Test Locally First, § « Un appariement
  automatique propose, il ne crée jamais », § Priorités des défauts, § Travailler à plusieurs développeurs.

## Dépendances (à recontrôler à la validation et à l'étape 0)

| Réf. | De | Ce que cette story attend exactement |
|---|---|---|
| **D-1** | 86-1 | Le module `kesh_vat::droit` existe avec le registre `CONSTANTES_A_CONFIRMER` (forme : nom, valeur, source, état lu) ; `kesh-core` lit ses constantes ; les constantes de méthode de `vat_settings.rs` y sont passées (C-0-6) — cette story **ajoute** cinq entrées, sans changer la forme du registre. Si 86-1 nomme le registre ou la forme autrement, cette story suit 86-1. |
| **D-2** | 86-5a | Le formulaire servi en TDFN ne change ni le sens du 410 et du 415 (`prealable`, `vat_form.rs:189-198`) ni leur place parmi les corrections ; la reprise et le dégrèvement étant datés en méthode effective, 86-5a n'a rien à servir pour eux. Si 86-5a factorise le sens des chiffres, `sens_de_la_ligne_de_tva` (AC-2) s'y range. |
| **D-3** | 86-2 | Aucun conflit dans `VatSettingsScreen.svelte` : 86-2 bâtit l'écran des activités ailleurs (*Paramètres → TVA → Activités*) ; si 86-2 ajoute des onglets à `/settings/vat`, le dialogue de cette story reste attaché à l'onglet des réglages par année. |
| **D-4** | 86-6 | Les périodicités du taux forfaitaire ramenées à une source n'influent pas sur la date (dernière période de `N − 1` en effective, première de `N` en effective) ; aucun autre attendu. |
| **D-5** | 86-3, 86-4, 86-5b, 86-7 | Aucun attendu (aucune interaction : ces stories écrivent en TDFN, la transition s'écrit en effective). |
| **D-6** | Epic 84 | Gel 84-2 (`409 VAT_PERIOD_FILED` sur une écriture codée datée d'une période `filed`) ; `find_current_for_period` (`vat_returns.rs:744`) ; réouverture 84-4a (une période `reopened` admet l'écriture). |
| **D-7** | Epic 81 / 82 | Liste close des avertissements (`vat_settings.rs:629-674`) ; refus de ligne codée rangs 3, 4, 5, 6, 10 (`vat_lines.rs:318-345`) ; `POST /journal-entries` avec `vat` et `baseAmount`. |
| **D-8** | Epic 85 | Aucun attendu (documents). À l'intégration : si l'Epic 85 touche `VatSettingsScreen.svelte` ou `vat_lines.rs`, les deux intentions se gardent. |
| **D-9** | Epic 87 | Le changement de mode et les débiteurs et créanciers en reçu ; l'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED`, resserré ici au seul mode, est à retirer ou à remplacer par l'Epic 87 quand il propose ces écritures. |

## Choix autonomes et questions produit

- **C-8-1 — Comparaison à l'année précédente réglée seulement** (`N − 1`). Une année intermédiaire non réglée rend
  `previous_year_not_set` : Kesh ne remonte pas plus loin (un trou n'est pas un changement connu). Alternative :
  remonter à la dernière année réglée (écartée : la date de la reprise se lirait dans une année non réglée, refusée au
  rang 3). Réversible : oui.
- **C-8-2 — Création après confirmation, par `POST /journal-entries`**, plutôt que l'ouverture du formulaire
  d'écriture prérempli. Motifs : le formulaire n'a pas de pré-remplissage en création (`JournalEntryForm.svelte:200`,
  `initialEntry` = édition) ; l’ajouter toucherait un écran que d’autres epics touchent aussi (82, 85, 88 ; fichiers communs du kickoff) ; la création par la
  route existante garde validation, gel, avertissements et audit (`journal_entry.created`) sans code neuf ; l'écriture
  créée reste modifiable depuis sa fiche. L'étape de confirmation tient le principe « propose, ne crée jamais »
  (rien n'est écrit sans le geste explicite). Alternative : prop `prefill` du formulaire (écartée, ci-dessus).
  Réversible : oui.
- **C-8-3 — `TRANSITION_ENTRIES_NOT_PROPOSED` resserré au changement de mode.** Son texte (« ne propose pas encore les
  écritures de transition du changement de méthode ou de mode ») deviendrait faux pour la méthode. La condition et les
  textes changent ; le code, sa nature (`information`) et la liste close restent. Alternative : le retirer (écartée :
  le mode n'est pas encore servi) ; ou ajouter un code « proposées » (écartée : la route et le dialogue le disent).
- **C-8-4 — La date n'est pas modifiable à l'écran.** Elle découle de Q-0-3 et du rang 5 ; une autre date serait soit
  refusée (année sans impôt préalable), soit hors de la période que le droit vise. L'écriture créée se corrige depuis
  sa fiche si l'AFC en décide autrement.
- **C-8-5 — Deux lignes, contrepartie non codée, base déclarée.** La valeur résiduelle va en base déclarée de la ligne
  de TVA (rang 10) ; la contrepartie (charge ou actif, au choix) reste sans code, comme toute correction globale.
  Alternative : une ligne de base codée (écartée : base × taux comparerait la contrepartie, non la valeur résiduelle).
- **C-8-6 — Le côté de la ligne de TVA se lit du sens du chiffre** (`sens_de_la_ligne_de_tva`, extrait de
  `prealable`), seule écriture de la table ; la route le rend, l'écran ne le recode pas.
- **C-8-7 — Aucune action d'audit neuve.** La route ne fait que lire ; la création passe par la trace existante. Le
  libellé prérempli nomme la transition, ce qui la retrouve au journal d'audit et au grand livre.
- **C-8-8 — Tout rôle en lecture** (comme `GET /vat-settings`) : la proposition ne révèle rien que les réglages,
  codes et comptes ne rendent déjà.

- **Q-8-1 — Le taux forfaitaire appelle-t-il une transition ?** La conception ne le dit pas. *Réponse retenue en
  attendant* : oui, comme la TDFN, dans les deux sens (méthode sans impôt préalable, `droit-tva.md` § 1 ; art. 37
  al. 5 LTVA) ; aucune entre TDFN et taux forfaitaire. Constante `TRANSITION_TAUX_FORFAITAIRE_COMME_TDFN`, à
  confirmer (article de l'OTVA sur les taux forfaitaires non lu dans `droit-tva.md`).
- **Q-8-2 — Date et chiffre** : ceux de Q-0-3 (31.12 de la dernière année effective, 415 ; 1.1 de la première année
  effective, 410). Le dégrèvement se date du **premier jour** de la première période (choix dans la période que Q-0-3
  désigne). Constantes `JOUR_TRANSITION_*`, `CHIFFRE_TRANSITION_*`, à confirmer.
- **Q-8-3 — Les stocks** : pas d'écriture distincte ; ils entrent dans la valeur résiduelle que l'utilisateur saisit
  (*déduit*, `droit-tva.md` § 4.2 ; à confirmer, § 11.7). Écrit au manuel et au dialogue.
- **Q-8-4 — Plusieurs taux historiques** dans une même reprise : une seule écriture proposée ; l'utilisateur ajuste
  depuis la fiche de l'écriture (ou en crée une seconde) ; l'avertissement `VAT_AMOUNT_DEVIATION` d'un 415 est
  attendu et expliqué. *Réponse retenue en attendant* : oui.

## Notes de version (à assembler à la release)

- **Ajouté** — Au changement de méthode de décompte TVA (méthode effective ↔ TDFN ou taux forfaitaire), Kesh propose
  l'écriture de transition : reprise de l'impôt préalable sur la valeur résiduelle (chiffre 415, au 31 décembre de la
  dernière année en méthode effective) ou dégrèvement ultérieur (chiffre 410, au 1er janvier de la première année en
  méthode effective). Les montants sont saisis par l'utilisateur ; l'écriture n'est créée qu'après confirmation.
  Date et chiffre sont des points de droit à confirmer.
- **API** — `GET /api/v1/vat-settings/years/{year}/transitions` (ajout, tout rôle).
- **Modifié** — L'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` ne vise plus que le changement de mode (convenu ou
  reçu).
- **Limites** — stocks (dans la valeur résiduelle saisie, à confirmer), débiteurs et créanciers (rien en convenu ;
  reçu : epic à venir).

## Reprises transmises par l'Epic 86

*Écrites par la story de solde 86-9 le 2026-12-24 (son AC-17), depuis les reprises croisées et le registre de l'epic. Un
point par ligne, avec son origine. Les renvois « 86-1 », « 86-4 », « 86-5a » du reste de la fiche ne sont pas réécrits :
l'encadré de sortie donne la correspondance. À recontrôler au code à la validation.*

- Lister au dialogue des transitions les lignes dont le sens change avec la méthode : un 415 porté par une ligne de base en
  TDFN n'est plus compté si l'année repasse en méthode effective (86-5a, P1 ; 86-5a1, D-7).
- La route `GET /api/v1/vat-settings/years/{year}/transitions` se crée avec cette story (fichier d'epic, § Routes).
- Débiteurs et créanciers : rien à corriger en contre-prestations convenues est une déduction, à confirmer (C-0-10, Q-0-3).
- Les stocks au changement de méthode restent à confirmer (`droit-tva.md`, § 11.7).
- L'impôt préalable d'une année effective corrigé dans une année en TDFN (achat contre-passé), et l'avoir d'une vente à
  TVA séparée : ni l'un ni l'autre n'a de chiffre établi au décompte TDFN (question Q-5b-P5a). Kesh les laisse hors du
  décompte, sur confirmation (86-9, C-9-20).
- Règle d'interface du 10.12 pour le dialogue (C-0-22).
- Pièces en attente (contre-prestations reçues) au passage à la TDFN ou au taux forfaitaire : leur règlement y est refusé
  (`details.reason = "deferred_document"`), le contournement est au manuel (`sec:recu-limites`) ; l'écriture juste de leur
  extinction (art. 107 OTVA) revient à cette story (jonction des Epics 86 et 87, revue P1, F1).
- Aucune passe de validation faite.
- Issue à citer, à ouvrir par qui a l'accès (numéro à reporter ici) : « TVA : écritures de transition de méthode (impôt
  préalable, dégrèvement, stocks) non proposées » (86-9 AC-14 bis, b).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (bmad-create-story, mode non interactif). Statut `drafted`.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). Le gel de 84-2
  (`VAT_PERIOD_FILED`, contexte et D-6) est un refus existant traversé ; il est dit futur avertissement, et la fiche
  n'en tire aucune garantie. (fiche `moved`, statut gardé : elle a quitté l'epic, C-0-16 à C-0-18 ; l'epic qui la reprendra relira ce point).
