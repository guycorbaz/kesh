# Epic 81 — Codes TVA, réglages par année, ligne codée

*Kickoff le 2026-12-03.* Numéro **attribué par le mainteneur le 2026-12-04** : Epic 81 (les epics TVA-2 à TVA-8
deviennent 82 à 88). Les clés provisoires `tva1-N` des fiches et des commits valent `81-N` ; les noms de branches
restent (`epic/tva-1-codes`, `story/tva1-…`). Branche `epic/tva-1-codes`, partie de `main` à `fb291efc2` (v0.23.0). L'epic n'entre
dans `main` que terminé ; il est le premier des huit epics de la TVA opposable, construits d'un tenant.

**Source** : la conception finale de la TVA opposable (document de conception hors dépôt, § 1, § 2, § 9 et § 12,
section *TVA-1*), qui s'appuie sur un inventaire du code à `fb291efc2` et sur une note de droit citée à l'article.
Les fiches recopient ce qu'elles en retiennent : elles font foi pour le développement.

**Type de release** : `b` — trois migrations en DDL seul, **non breaking** (aucune ne relève
`kesh_version_min_required`) ; comme toute migration, elles empêchent le binaire précédent de démarrer, d'où la
sauvegarde complète obligatoire avant la mise à jour. ⚠️ Un changement de contrat de l'API : un taux non valide
**à la date du document** est refusé (400) sur les factures, articles et avoirs (auparavant accepté).

## Principes retenus de la conception

1. **Un code n'est pas un taux** : le code dit ce qu'est l'opération pour le formulaire AFC ; le taux en découle
   à la date de l'opération, par la définition datée (`vat_rates`).
2. **Le compte propose, la ligne décide** : le code par défaut d'un compte se recopie sur la ligne à la saisie ;
   changer le défaut d'un compte ne touche aucune ligne existante.
3. **Le réglage de l'année gouverne** : méthode, périodicité, convenu ou reçu, assujettissement et convention de
   prix se lisent à la date de chaque ligne.
4. **Kesh refuse l'impossible, avertit sur le discutable, et écrit l'avertissement à l'audit.**
5. **Toutes les valeurs d'énumération sont déclarées dès TVA-1** (méthodes, périodicités, modes, genres de code,
   rôles de ligne, rôles de compte différés) : aucun epic ultérieur n'aura à élargir une contrainte, ce qui serait
   une migration breaking.
6. **Aucune migration n'écrit de données** : le jeu suisse de codes s'installe à l'onboarding ou par une action
   explicite ; rien à trier au registre de rejeu (P7) au-delà du triage lui-même.

## Stories

| Story | Contenu | Issues | Migration | Dépend de |
|---|---|---|---|---|
| tva1-1 — Codes TVA | `split` (règle de splitting préventif, six modules) : voir tva1-1a et tva1-1b | closes #394 | oui | — |
| tva1-1a — Codes TVA, côté serveur | tables `vat_codes` et `vat_code_equivalences` (`kind`, `methods` avec toutes leurs valeurs) ; catalogue `kesh-core` ; dépôt ; jeu suisse installé à l'onboarding, à la démonstration ou par route ; taux 2018-2023 en catégories datées ; API ; sauvegarde et export ; libellés du jeu ; `GET /vat-rates` sans taux échus | closes #394 | oui | — |
| tva1-1b — Codes TVA, écran | écran *Paramètres → Codes TVA*, messages i18n, manuel et test G1, E2E et captures | refs #394 | non | tva1-1a |
| 81-1c — Codes lisibles, chiffres datés, juridiction (serveur) | jeu suisse définitif de 27 codes lisibles (`codes-tva-final`), chiffre du formulaire daté par version, juridiction des codes, des taux et des inscriptions (régimes déclarés), rôles `ForeignVatPayable`/`ForeignVatRecoverable`, accès aux taux par juridiction, contrôle de la ligne de TVA par juridiction ; migration `20261205000001_vat_jurisdiction.sql` (DDL, non breaking) | refs #394 | oui | 81-4b, 81-5b |
| 81-1d — Sélecteur de code | composant unique (écran des codes, code par défaut d'un compte, ligne d'écriture, Epic 82) | refs #394 | non | 81-1c |
| tva1-2 — Taux contrôlé à la date | `split` (recyclage des remédiations aux validations P3 et P4, côté écrans) : voir tva1-2a et tva1-2b ; `find_for_category_at_date` comme seul accès ; contrôles des factures, articles et avoirs à la date du document ; `find_active_by_rate` retiré | closes #395 | non | tva1-1a |
| tva1-2a — Taux à la date, serveur | accès daté unique, retrait des accès sans date, contrôles des factures, articles et avoirs, code `VAT_RATE_NOT_VALID_AT_DATE`, garde d'inventaire, API externe | closes #395 | non | tva1-1a |
| tva1-2b — Taux à la date, écrans | chargeur daté unique des taux, formulaires (facture, avoir, article, facture fournisseur, assistant d'achat), i18n, manuel, E2E et captures | refs #395 | non | tva1-2a |
| tva1-3 — Réglages TVA par année | `vat_registrations` et `vat_years` (toutes les valeurs de `method`, `periodicity`, `consideration`) ; contrôles du § 2.2 (refus et avertissements, audit) ; écran *Paramètres → TVA* | — | oui | tva1-1a |
| tva1-4 — Ligne d'écriture codée, côté serveur | `split` (sept modules) : voir tva1-4a et tva1-4b ; `accounts.default_vat_code_id` ; `journal_entry_lines.vat_code_id`, `vat_role` (rôles différés compris), `vat_group`, `vat_base_amount` ; index ; rôles de compte `VatPayableDeferred` et `VatRecoverableDeferred` ; proposition par le compte et l'équivalence ; contrôles ; scission déductible et non déductible ; API | refs #396 | oui | tva1-1a, tva1-3 |
| tva1-4a — Ligne codée, schéma et transport | migration (colonnes de compte et de ligne, index, rôles de compte différés), attributs portés par le `PUT` et la contre-passation, `defaultVatCodeId`, inventaire clos des chemins d'écriture, sauvegarde et export | refs #396 | oui | tva1-1a |
| tva1-4b — Ligne codée, contrôles | réglage à la date, proposition par le compte et l'équivalence, refus et avertissements du § 1.3, scission déductible et non déductible, audit | refs #396 | non | tva1-4a, tva1-3 |
| tva1-5 — Ligne d'écriture codée, côté saisie | `split` (recyclage en validation P2, déclencheur C-5-14) : voir 81-5a et 81-5b ; formulaire d'écriture : colonne de code, proposition, ligne de TVA générée et liée, écart d'arrondi averti ; code affiché au grand livre et au journal | refs #396 | non | tva1-4 |
| 81-5a — Ligne codée, formulaire | formulaire d'écriture : colonne de code (sélecteur de 81-1d), proposition, ligne de TVA ajoutée par un bouton explicite par groupe (C-0-5) et liée, scission, écart averti, `vat` renvoyé au `PUT`, fiche de l'écriture ; assistant d'achat réduit au minimum (C-0-7) | refs #396 | non | 81-4a, 81-4b, 81-1b, 81-1c, 81-1d, 81-2b, 81-3 |
| 81-5b — Ligne codée, comptes et rapports | écran des comptes (`defaultVatCodeId`, rôles différés), code affiché au grand livre et au journal (`kesh-report`) | refs #396 | non | 81-4a |
| tva1-6 — Solde | dette des stories tva1-1 à tva1-5, plafonnée (ci-dessous) | — | non | tva1-1 à tva1-5 |

**Parallélisme** : tva1-2 et tva1-3 ne dépendent que de tva1-1 et touchent des fichiers de code distincts ; elles
peuvent avancer ensemble (deux stories au plus à la fois). Les autres s'enchaînent.

## Dérogation à la borne de six stories

L'epic compte **douze stories** (81-1a à 81-1d, 81-2a, 81-2b, 81-3, 81-4a, 81-4b, 81-5a, 81-5b, 81-6) au lieu
de six — 81-1c et 81-1d viennent d'une décision de conception du 2026-12-05 (registre C-0-8 à C-0-10) ; 81-1 (six crates), 81-2 (recyclage côté écrans), 81-4 (sept modules) et 81-5 (recyclage en validation) ont été découpées par la règle de splitting préventif
(§ *Review Iteration Rule* de `CLAUDE.md`), sans rien ajouter au périmètre. **Dérogation acceptée** (2026-12-04,
consigne transmise par le coordinateur : elle découle de la règle de découpage préventif).

## Story de solde — plafond

**Plafond : 4 issues** de dette des stories de l'epic (LOW de revue hors périmètre, constats tracés pendant
l'epic). Le reste s'ouvre en issue (« on trace toujours »).

## Issues peu coûteuses des modules touchés

Aucune déclarée au kickoff : la liste des P3 et P4 des modules touchés n'a pas pu être relue (pas d'accès
GitHub pour ce travail). Question au mainteneur ; la story de solde peut en absorber si la liste arrive.

## Fichiers communs (déclarés au kickoff)

| Fichier ou module | Stories | Autres epics connus |
|---|---|---|
| `crates/kesh-db/migrations/`, `crates/kesh-db/test-schema/`, `docs/migrations-idempotence-audit.md` (compteurs) | tva1-1a, tva1-3, tva1-4 | tout epic à migration ; compteurs recomptés après fusion |
| `crates/kesh-db/src/post_restore.rs` (triage P7), inventaire du `.keshbackup` (`routes/admin_backup*`) | tva1-1, tva1-3, tva1-4 | 41, #1609 |
| `crates/kesh-db/src/repositories/vat_rates.rs`, `crates/kesh-api/src/routes/vat.rs` | tva1-1, tva1-2 | — |
| `crates/kesh-api/src/routes/{invoices,products,credit_notes}.rs` (contrôle du taux) | tva1-2 | 54, 67, 70, 72 |
| `crates/kesh-db/src/repositories/journal_entries.rs` (`modification_guard`, `PUT`) | tva1-4 | 51 |
| `crates/kesh-core/src/accounting/vat.rs`, `chart_of_accounts/mod.rs` (rôles) | tva1-1, tva1-4 | — |
| `crates/kesh-api/src/routes/onboarding.rs` (installation du jeu suisse) | tva1-1 | — |
| `frontend/…/journal-entries/` (`JournalEntryForm.svelte`), grand livre, journal | tva1-5 | 51 |
| `frontend/src/routes/(app)/settings/` (codes TVA, réglages TVA) | tva1-1, tva1-3 | — |
| catalogues i18n (quatre locales), `sitesTotal` de `i18n-keys.test.ts` | toutes | tous : un bloc par story, compteur recompté |
| `docs/manual/fr/user-manual.tex`, `admin-manual.tex`, `docs/api-external.md` | toutes | tous ; PDF régénérés à la release seulement |
| `sprint-status.yaml` | toutes | un bloc par epic |

## Notes de version

*À assembler à la release depuis les « Notes de version » des fiches.* ⚠️ En tête : sauvegarde complète
(base, `.keshbackup`, dossier des documents) avant la mise à jour — trois migrations, non breaking.

## Décisions du mainteneur (2026-12-04)

- Numéro : Epic 81 (TVA-2 à TVA-8 = 82 à 88).
- Issues reprises par les epics TVA : #390, #391, #392, #525 et #1198.
- Les colonnes `vat_rate` des documents restent un instantané (aucune migration breaking).
- Toutes les valeurs d'énumération dès la première migration : oui.
- Le jeu de codes s'installe à l'onboarding ou par une action explicite (pas de migration qui écrit des données).
- Dérogation à la borne de six stories : acceptée (découpage préventif).
- Les réglages TVA iront dans l'onglet TVA de *Paramètres* (`/settings/vat`), qu'un epic interne prépare : l'écran
  de 81-3 (`Paramètres → TVA`) s'y rangera ; noté pour la fusion.

## Questions au mainteneur (ouvertes)

Celles de la conception (§ 13) ; s'y ajoutent celles des fiches, reportées au registre
`_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`.
