# Epic 102 — Correctifs v0.26.1

*Kickoff rédigé le 2026-12-10 (Sonnet 5.5), planification seulement : aucun code, aucune écriture sur GitHub, aucun courriel.* Branche `epic/102-correctifs-0261` (partie de `origin/main`, v0.26.0, `9eba79416`). Release visée : **v0.26.1**, milestone n° 24 (échéance 2026-12-15, **coupure visée le lundi 14 décembre**). Release de correction (`c`) : **aucune migration**. L'epic n'entre dans `main` que terminé. Pas de CHANGELOG écrit dans les stories ; aucun PDF commité.

## But

Décision de Guy du 2026-12-10 : une release corrective, courte, qui porte la mise à jour de la dépendance `lettre` et trois défauts mineurs (P3), **une issue par story**. Aucun P1 ouvert au tag v0.26.0.

## Stories et issues

| Story | Issue | Nature | Modules (production) |
|---|---|---|---|
| *(hors story)* **mise à jour de `lettre` 0.11.26** | — | branche `fix/lettre-0-11-26`, déjà faite (gate en cours le 2026-12-10) ; **entre dans l'epic par fusion de cette branche**, sans fiche ni story | `Cargo.toml`, `Cargo.lock` (crate qui dépend de `lettre`) |
| **102-1-rappel-heure-suisse** | **#2042** (bug, P3) | un rappel manuel daté d'aujourd'hui est refusé (`422 REMINDER_DATE_IN_FUTURE`) entre minuit et 1 h (2 h en été), heure suisse : `dunning_reminders.rs:289` compare l'instant à `Utc::now()`. Attendu : comparer le **jour de Zurich** de la date au jour de Zurich du serveur (horloge de l'état) ; le spec E2E `reminder-fees.spec.ts` suit | `kesh-api` (`routes/dunning_reminders.rs`) ; tests `kesh-api`, E2E ; manuel utilisateur (`facturation.tex`), `docs/api-external.md` |
| **102-2-messages-comptable-facturation** | **#1924** (bug, P3) | six messages disent à un Comptable de « choisir un compte dans Administration → Facturation », page qu'il ne peut pas ouvrir. Attendu : nommer l'administrateur comme recours (modèle de la 90-3, `error-dunning-fee-account-not-configured`), quatre locales, replis Rust et Svelte alignés. **Textes seuls** | `kesh-i18n` (4 catalogues), `kesh-api` (`errors.rs`, replis), frontend (`failed-proposal-label.ts`, repli) ; manuel |
| **102-3-reinitialisation-demo-message** | **#1961** (bug, P3) | la bannière de démonstration traduit tout 403 de la réinitialisation en « Seul un administrateur peut… » ; le serveur refuse aussi en 403 (`ONBOARDING_RESET_FORBIDDEN`) quand `KESH_PRODUCTION_RESET` n'est pas posée, cas courant puisque le bouton n'est montré qu'aux administrateurs. Attendu : deux messages distincts, le second nommant le réglage, quatre locales | frontend (`DemoBanner.svelte`), `kesh-i18n` (4 catalogues) ; manuel utilisateur (`onboarding.tex`) ; manuel d'administration (`premier-demarrage.tex`, phrase de la l. 467 qui décrivait le défaut, ajoutée à la validation P1 le 2026-12-10) |
| **102-5-ecart-facture-seule** | **#2050** (CR, **P1**, décision de Guy du 2026-12-10 : le contournement fausse les livres) | rapprocher **une** facture (client ou fournisseur) d'une transaction qui en diffère d'un petit écart, l'écart au compte choisi, dans la limite de `maxDifference` : un groupe d'une seule pièce est admis quand `differenceAccountId` est fourni (`grouped_settlements::check_bounds`) ; l'écran admet une facture seule quand l'écart est non nul ; aucun champ neuf (assouplissement, `c`) | `kesh-db` (`grouped_settlements.rs`), `kesh-api` (doc-comments, un repli de `errors.rs`), `kesh-i18n` (textes, 4 locales), frontend (`features/reconciliation`, replis de `settings/invoicing`) ; manuels utilisateur et administrateur, `docs/api-external.md` |

Aucune reprise, aucune story de solde : trois stories, plus la mise à jour de `lettre`. Une story de solde n'a de sens que s'il reste de la dette à solder ; si l'une des trois en laisse, elle s'ouvre en issue (« on trace toujours »), sans rouvrir l'epic.

## Ordre

Les trois stories sont **indépendantes** (modules disjoints) et se développent en parallèle. La 102-1 d'abord si une seule voie de gate est libre (seule des trois à toucher le code de comportement et un spec E2E). La fusion de `fix/lettre-0-11-26` entre dans l'epic une fois son gate vert.

## Fichiers et modules touchés

- 102-1 : `crates/kesh-api/src/routes/dunning_reminders.rs`, `crates/kesh-api/tests/dunning_reminders_e2e.rs`, `frontend/tests/e2e/reminder-fees.spec.ts`, `frontend/tests/e2e/invoices.spec.ts` (commentaire l. 304-306, validation P3), `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `docs/api-external.md` ; commentaire de `frontend/src/lib/features/reminders/reminder-sent-at.ts` ; `crates/kesh-api/tests/dates_bornes_e2e.rs` (témoin et valeur extrême), `crates/kesh-api/tests/invoice_send_email_e2e.rs` (`today_sent_at()`, cinq sites), `crates/kesh-api/tests/date_du_jour_garde.rs` (commentaire l. 567), `frontend/src/lib/shared/utils/local-date-guard.test.ts` (une entrée retirée) ; marqueurs `% R` du manuel : R1200 à R1204 ;
- 102-2 : `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl` (six clés), `crates/kesh-api/src/errors.rs` (six replis), `frontend/src/lib/features/reconciliation/failed-proposal-label.ts` (un repli), `docs/manual/fr/chapitres/utilisateur/facturation.tex` ; `crates/kesh-api/tests/textes_coherents.rs` (six clés à la table de G9, garde de T1), `crates/kesh-api/tests/invoice_echeancier_e2e.rs` (l. 1316), `frontend/src/lib/features/reconciliation/failed-proposal-label.test.ts` ; marqueurs `% R` : R1205 à R1209 ;
- 102-3 : `frontend/src/lib/shared/components/DemoBanner.svelte`, catalogues i18n (une clé neuve), `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal`), `docs/manual/fr/chapitres/utilisateur/onboarding.tex`, `docs/manual/fr/chapitres/administration/premier-demarrage.tex` ; `frontend/src/lib/shared/components/DemoBanner.test.ts` (neuf) ; marqueurs `% R` : R1210 à R1219 (le bloc **R1200 à R1219** est réservé à l'Epic 102, décision de l'orchestrateur du 2026-12-10 : les autres epics vont jusqu'à R1112) ;
- 102-5 : `crates/kesh-db/src/repositories/grouped_settlements.rs` ; `crates/kesh-api/src/routes/reconciliation.rs` (doc-comments), `crates/kesh-api/src/errors.rs` (repli de `error-project-reassignment-grouped-settlement`), `crates/kesh-api/src/routes/company_invoice_settings.rs` (message de validation) ; catalogues i18n (neuf textes, aucune clé neuve) ; `frontend/src/lib/features/reconciliation/{group-settlement.ts,GroupSettlementModal.svelte,ReconciliationProposals.svelte,failed-proposal-label.ts}` et leurs tests ; `frontend/src/routes/(app)/settings/invoicing/+page.svelte` (replis) ; `frontend/src/lib/features/projects/ProjectReassignDialog.test.ts` ; tests `crates/kesh-db/tests/grouped_settlements{,_supplier}.rs`, `crates/kesh-api/tests/reconciliation_group_e2e.rs`, `crates/kesh-api/tests/textes_coherents.rs` ; `frontend/tests/e2e/reconciliation-group.spec.ts` ; `docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,factures-fournisseurs-et-paiements,comptes-prestataires,comptabilite-analytique}.tex` (l'annexe historique ne change pas avant la release), `docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex`, `docs/api-external.md` ; marqueurs `% R` : **R1220 à R1225** (hors du bloc R1200-R1219, libres sur toutes les branches au 2026-12-10). **Recoupement** avec la 102-2 : `errors.rs` et les catalogues (autres clés), `failed-proposal-label.ts` (autre repli) : conflit de texte possible, deux côtés gardés ;
- `Cargo.toml` / `Cargo.lock` (lettre) ; `sprint-status.yaml` (bloc `epic-102`).

## Migration et contrat de l'API

- **Migration : aucune.** La release est une `c`.
- **Contrat de l'API** : un seul comportement change, celui de `POST /api/v1/invoices/{id}/reminders/manual` : le refus `REMINDER_DATE_IN_FUTURE` se juge au **jour de Zurich**, non plus à l'instant UTC. Un instant postérieur à « maintenant » mais du même jour de Zurich est accepté. C'est la correction d'un comportement contraire au contrat documenté du point de vue de l'utilisateur (la date du jour est valable) ; le code d'erreur, le statut et la forme de la réponse ne changent pas. **À écrire aux notes de version et à `docs/api-external.md`** ; le Project Lead juge si cela relève du ⚠️ de § *Versions de l'API* (la règle y place « la correction d'un comportement contraire au contrat documenté » en `b`, et la 0.26.1 est une `c` sans migration : **question Q1**).

## Dépendances

- **Dépend de** : rien. **Bloque** : rien.
- La mise à jour de `lettre` dépend de son gate (en cours le 2026-12-10).

## Recoupements avec les epics ouverts

Méthode : `git diff --name-only origin/main...origin/<branche>` des branches d'epic ouvertes (Epics 70, 80, 99, 100, 101) filtré sur les fichiers des trois stories, puis `git diff -U0` des fichiers communs filtré sur les clés et phrases touchées (le 2026-12-10) ; la branche `fix/lettre-0-11-26` ne change que `Cargo.lock` ; Epic 37 du contributeur : sa liste de fichiers du kickoff. Rien de ceci ne tranche une conduite.

| Epic | Fichier commun | Story | Observation |
|---|---|---|---|
| **70** (factures récurrentes) | catalogues i18n, `errors.rs`, `docs/api-external.md`, `i18n-keys.test.ts` | 102-1, 102-2, 102-3 | ses ajouts (prix datés : `error-product-price-*`) ne touchent ni les six clés ni `dunning_reminders.rs` : **conflit de texte possible, sans conflit sémantique** ; le second arrivé résout dans sa branche, en gardant les deux côtés ; **recoupements nommés (validation P2)** : `dates_bornes_e2e.rs` (102-1 ; l'Epic 70 y ajoute environ 60 lignes) et la table de G9 de `textes_coherents.rs` (102-2 ; l'Epic 70 y ajoute trois clés `error-product-price-*` à l'entrée `errors.rs`, hunk `@@ -902,0 +903,5 @@`) |
| **80** (baux, loyers) | catalogues i18n, `errors.rs`, `docs/api-external.md` | 102-1, 102-2 | idem ; aucune route de rappel, aucune des six clés touchée ; la table de G9 de `textes_coherents.rs` (environ 60 lignes de l'Epic 80, même endroit que l'insertion de la 102-2) : conflit de texte probable, deux côtés gardés |
| **101** (corrections v0.27.0) | kickoff seul poussé (`git diff` des fichiers de code vide) ; ses stories 101-2 à 101-4 touchent `facturation.tex` et les catalogues | 102-3 surtout | la 101 ne touche ni `dunning_reminders.rs`, ni `DemoBanner.svelte`, ni `failed-proposal-label.ts` ; `sitesTotal` se recompte depuis la source après chaque fusion (une valeur posée à zéro, la garde lancée, la valeur lue) |
| **37** (contributeur, TVA) | catalogues i18n, `errors.rs`, `docs/api-external.md` | 102-1, 102-2 | communs par les fichiers de textes seulement ; rien dans `dunning_reminders.rs` ni dans les six clés (à **reconfirmer à l'agent du contributeur** avant la fusion de la release, par le message de début) |
| **99, 100** (listes, socle de l'interface) | catalogues i18n, `i18n-keys.test.ts`, `facturation.tex`, `onboarding.tex` (lus au diff de chaque branche) | 102-2, 102-3 | aucune ligne des six clés, de `demo-reset-*` ni de la phrase du manuel sur la bannière n'y est touchée ; conflit de texte possible dans les mêmes fichiers, un bloc chacun ; `sitesTotal` à recompter |

**Les catalogues i18n et `errors.rs` sont les fichiers communs de toutes les stories d'un epic** : chacun dans son bloc ; l'intégration de la release recompte `sitesTotal`.

## Lancement (synchro)

*Forme fixe, objet « [Kesh synchro] Epic 102 : début » ; aucun courriel n'est envoyé par ce fichier.* **Périmètre et issues** : #2042, #1924, #1961 ; la mise à jour de `lettre` 0.11.26. **Fichiers et modules** : ci-dessus. **Migration** : aucune. **Release visée** : v0.26.1, échéance 2026-12-15, coupure visée le lundi 14 décembre. **Dépendances** : aucune. **À annoncer** : le refus d'une date de rappel se juge au jour de Zurich (102-1) ; six messages d'erreur et un message de bannière changent de texte (102-2, 102-3).

## Décompte des issues

- **Issues ouvertes au tag v0.26.0** : voir le fichier de l'Epic 101 (791 dont 296 bugs, 0 P1) ; **objectif de l'epic : trois bugs de moins** (#2042, #1924, #1961). Un objectif, non une barrière. Comptes à refaire à la clôture, depuis `gh`, avec leur périmètre (du tag v0.26.0 au tag v0.26.1).

## Questions au Project Lead

- **Q1. Contrat de l'API (102-1).** Le refus d'une date de rappel se juge désormais au jour de Zurich : un `sentAt` encore à venir dans la journée de Zurich est accepté. Ni code, ni statut, ni forme ne changent. Faut-il l'annoncer ⚠️ et passer en `b` (règle des versions de l'API), ou la juger comme un assouplissement sans rupture, donc `c` ? *Recommandation* : `c`, annoncée aux notes de version (aucun client qui s'appuyait sur le refus n'est plausible ; la rupture est un assouplissement).
- **Q2. Formule d'un message (102-2).** Une même phrase pour les six messages (« demandez à un administrateur de désigner… dans Administration → Facturation »), ou une phrase par message ? *Recommandation* : une phrase commune, bâtie sur celle de la 90-3.

## Change Log

- 2026-12-10 — Kickoff rédigé (Sonnet 5.5) ; sprint-status : bloc `epic-102`, stories 102-1 à 102-3 `backlog` ; fiches rédigées dans la foulée, chacune sur sa branche `story/…` (`ready-for-dev` dans la fiche, validation à lancer par l'orchestrateur).
- 2026-12-10 — validation P2 des fiches 102-1 à 102-3 : fichiers non déclarés ajoutés, recoupements de la table G9 avec les Epics 70 et 80 et de `dates_bornes_e2e.rs` avec l'Epic 70 nommés, bloc de marqueurs `% R` R1200-R1219 réservé.
- 2026-12-10 — 102-5 (#2050, **P1**, décision de Guy du 2026-12-10) ajoutée à l'epic après sa fiche (Opus 5.5) : une facture seule rapprochée avec un petit écart, par le chemin du règlement groupé (groupe d'une pièce avec `differenceAccountId`) ; aucune migration, aucun champ neuf ; cinq modules ; marqueurs R1220 à R1224 ; Q1 (libellé du bouton) à Guy ; validation à lancer. L'epic porte désormais un P1 : la phrase « Aucun P1 ouvert au tag v0.26.0 » du § *But* reste vraie au tag, #2050 étant née après.
- 2026-12-10 — 102-5 : validation P1 (Sonnet) 0/0/5/7, remédiée par un agent ; l'AC12 revient en partie sur la décision de la revue P1 de la 43-3 (écart d'une facture seule annoncé s'il est dans le plafond), déclaré à la fiche ; AC14 (double règlement) et AC15 (détachement) ajoutés ; sites du manuel et de `docs/api-external.md` complétés ; Q2 à Guy.
