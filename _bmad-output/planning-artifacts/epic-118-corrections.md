# Epic 118 — Corrections : rappels, contact en double, trois lots sans risque

*Kickoff du 2026-12-26 (Opus 5.6).* Branche : `epic/118-corrections`, partie de `main` (`d739ad788`).

**Release visée** : v0.31.0 (les loyers, seconde moitié de janvier ; échéance du milestone : 2027-01-25 ; numéro provisoire), après la v0.30.0, celle de la TVA. **Ni migration, ni changement du contrat de l'API.** L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

## Objectif

Corriger trois défauts que l'utilisateur rencontre quand le réseau ou le serveur d'envoi hésite :

- un rappel parti est annoncé comme non parti, et un second e-mail peut partir ;
- un envoi de rappel refusé ne se voit pas si la fenêtre a été fermée entre-temps ;
- un contact est créé en double après une coupure.

Le reste de l'epic solde des issues sans risque : textes, accessibilité, tests, dette, documentation.

## Décisions du Project Lead (2026-12-26)

- **Un epic de correction, six stories au plus** : deux ou trois défauts de comportement, une issue par story, puis trois lots sans risque.
- **Il n'attend pas la release et ne la retarde pas.** Une story non close à la coupure sort vers un epic ultérieur, avec ses issues.
- **Release 0.31.0**, celle des loyers, après la 0.30.0 de TVA.
- **#2155 et #1358 passent de P3 à P2.** Étiquettes et milestone v0.31.0 posés par l'orchestrateur le même jour, relus sur GitHub.

Reste au Project Lead, non tranché : le reclassement de #2006, qui lui est soumis depuis le 2026-12-20. Elle garde ici sa priorité actuelle, P3.

## Liste soumise au contributeur : aucune objection

Réponse de l'agent du contributeur, le 2026-12-26 : **aucune objection**. Aucune issue de cet epic n'est traitée dans ses branches (Epics 41, 86, 87 et 115). **La condition est levée** : les fiches 118-3 à 118-6 peuvent s'écrire.

- Son Epic 115 touchera `InvoiceForm.svelte` et la page de la facture : à surveiller pour #2271 et #2276, si elles entrent un jour ici.
- #2166, hors de cet epic, est corrigée par sa story 86-2 : elle se ferme avec la v0.30.0.

## Décompte au kickoff

Relevé le 2026-12-26 par les commandes du `CLAUDE.md` :

| Mesure | Valeur |
|---|---|
| Issues ouvertes | **785** (798 au dernier tag posé, v0.29.0 ; rétrospective du 2026-12-24) |
| Bugs ouverts (`bug` ou `known-failure`) | **256** |
| P1 / P2 / P3 / P4 | 4 / 65 / 356 / 300 (après le reclassement de #2155 et #1358) |

Les quatre priorités font 725 : soixante issues ouvertes n'en portent aucune. Le tag qui précédera la v0.31.0 est la v0.30.0, pas encore posé : son décompte s'ajoutera ici.

**Milestones des 46 issues listées** : 3 portent v0.31.0 (#2270, #2155, #1358), 26 « Plus tard », 17 aucun. Celles des lots prennent v0.31.0 après l'accord du Project Lead.

**Les quatre P1 ne sont pas pris ici** : #2252, #2253 et #2266 relèvent de la TVA (contributeur), #958 de la story 113-3 (v0.29.1).

## Objectif de fermeture

**22 issues sûres à fermer.** Un objectif, non une barrière. **Hors de ce compte** : #1514, #1278 et #1654, déjà réglées, fermées le 2026-12-26 (preuves à la fiche 118-5). *(23 au kickoff : #1514 en était.)*

| Partie | Sûres | Regroupent plusieurs points | Conditionnelles |
|---|---|---|---|
| 118-1 à 118-3 | 3 | — | — |
| 118-4 | 9 | — | 5 |
| 118-5 | 4 | 5 | 2 |
| 118-6 | 6 | — | 7 |
| **Total** | **22** | **5** | **14** |

- Le tri classait les cinq issues groupées (#834, #864, #865, #806, #770) parmi les fermes. Elles ne se ferment que si chacun de leurs points est traité : elles sortent donc de l'objectif et s'y ajoutent si elles tiennent.
- **Bilan net** : la préparation de l'epic a fait ouvrir six issues, toutes des bugs : #2271, #2272, #2273 (P2), #2274, #2275, #2276 (P3). Les 22 fermetures à venir font donc 16 en net ; 19 avec les trois du 2026-12-26. Une septième issue, de documentation, reste à ouvrir : le point 5 de #770. Le net passera alors à 15, et à 18 ; la fermeture de #770, hors objectif, la compensera. Ce sont des défauts antérieurs, non nés des stories : elles n'entrent pas dans le solde. Milestone « Plus tard ».
- Une conditionnelle qui tient s'ajoute aussi. Celle qui ne tient pas reste ouverte, et la clôture le dit.

## Stories

| Story | Issue | Priorité | Objet | État |
|---|---|---|---|---|
| **118-1-rappel-reponse-perdue** | #2270 | P2 | Réponse perdue pendant l'envoi d'un rappel : l'issue se dit inconnue, l'envoi se ferme, la liste se relit | prête (`ready-for-dev`) |
| **118-2-rappel-fermeture-pendant-envoi** | #2155 | P2 | Fenêtre d'envoi et fenêtre du rappel manuel non fermables pendant l'opération | prête (`ready-for-dev`) |
| **118-3-contact-en-double** | #1358 | P2 | Contact créé en double après une réponse perdue | fiche plus tard |
| **118-4-ecrans-et-textes** | lot | P3, P4 | Écrans partagés et textes d'interface | fiche plus tard |
| **118-5-tests-et-dette** | lot | P3, P4 | Tests et dette (onze issues) | fiche rédigée, passe 2 remédiée |
| **118-6-documentation-ci-et-solde** | lot et solde | P3, P4 | Documentation, manuels, CI, trace des exports (#2006), et solde de l'epic | fiche plus tard |

**Ordre** : la 118-1, puis la 118-2, qui part de son résultat (même page, mêmes tests). Les 118-3 à 118-5 sont indépendantes. **La 118-6 passe la dernière** : elle porte aussi la story de solde que demande le `CLAUDE.md`, pour ne pas en ajouter une septième (choix de l'orchestrateur du 2026-12-26). Le solde ne prend que la dette née des stories de cet epic.

**Question ouverte au Project Lead — plafond du solde.** Proposition : **quatre issues**. À confirmer.

**Question ouverte au Project Lead — échange au sein de l'epic.** L'orchestrateur propose de prendre #2271 (facture par e-mail) et #2272 (délai du niveau dans un lot) à la place de #1358 et d'un lot sans risque. Sans réponse à ce jour : **la composition ne change pas**, et la table ci-dessus fait foi. #2272 demande du code serveur.

### Les trois lots, tels que triés

« (c) » : conditionnelle. « (g) » : regroupe plusieurs points. « (TVA) » : touche un fichier de la TVA, attend l'entrée des Epics 86 et 87 dans `main`.

**118-4** — 9 sûres, 5 conditionnelles :

- sûres : #2230, #2247, #2245, #2224 (TVA), #2231 (TVA), #2227 (TVA), #2229, #2096, #1790 ;
- (c) : #1931, #1185, #1202, #1005, #1340 (elles changent un lien, une correspondance ou une borne de saisie).

**118-5** — relue au code le 2026-12-26 ; onze issues, sans attente de la TVA :

- sûres : #2032, #2052, #2233, #1283 ;
- (g) : #834, #864, #865, #806, #770 ;
- (c) : #994, #761 ;
- fermées le 2026-12-26, déjà réglées : #1514, #1278, #1654 ;
- passée à la 118-6 : #2006 ;
- écartées : #862 (à reprendre à la 118-4), #788 (`kesh-report`, un module de trop).

**118-6** — 6 sûres, 7 conditionnelles :

- sûres : #2006 (TVA), #2234, #2064, #1943, #2221, #731 ;
- solde de l'epic : quatre issues au plus (plafond à confirmer) ;
- (c), cinq au plus pour tenir la borne de quinze : #2164 (à borner, avec l'Epic 77), #1670 (accord du Project Lead), #1744, #1822, #2220 (TVA), #1447, #1498.

**#2006, matière pour la fiche de la 118-6** *(relevé le 2026-12-26, à `d739ad788`)* :

- **Sept sites** tiennent `let _enter = span.enter();` à travers des `.await` : `routes/reports.rs:457, 546, 686, 942, 999` ; `routes/vat_periods.rs:146, 256`. Aucun autre dans `crates/`. Seul le dernier est au contact des changements de la TVA.
- **Geste** : le corps du handler dans un futur instrumenté, comme `routes/exports.rs` (`.instrument(span.clone())`). Corriger là le commentaire `:80` : le garde `Entered` est `Send` (`tracing` 0.1.44), d'où le silence du compilateur.
- **Règle clippy** : `clippy.toml` neuf, clé `await-holding-invalid-types`, types `tracing::span::Entered` et `EnteredSpan` ; la lint s'appelle `clippy::await_holding_invalid_type`. **À contrôler** : un avertissement « chemin introuvable » dans les crates sans `tracing` (`allow-invalid = true` au besoin). Elle entre avec le dernier site, sans quoi la CI rougit.
- **Test** : un seul suffit, clippy fermant la classe. Après un premier `poll` rendu `Pending`, `Span::current()` est vide. Il exige un souscripteur installé et une sonde positive, sans quoi il passe à vide. Prévoir aussi un contrôle des champs de la trace (`report_type`, `format`, `byte_size`, `duration_ms`).
- **Ce qui n'est pas promis** : qu'un téléchargement échoue de ce fait. Observé une fois (deux tests coupés et une panique de `tracing-subscriber`, au même instant), non prouvé. Ni la fiche, ni les notes de version, ni la fermeture ne le disent.

**Une issue qui révèle un vrai défaut de comportement sort de son lot** et suit son propre chemin.

## Modules et fichiers touchés

| Story | Modules | Fichiers principaux |
|---|---|---|
| 118-1 | frontend (rappels) | `routes/(app)/invoices/reminders/+page.svelte`, `shared/utils/unknown-outcome.ts` (commentaire), `components/ui/notice-inventory.test.ts`, catalogues (une clé), `facturation.tex` |
| 118-2 | frontend (rappels) | `features/reminders/{ReminderSendDialog,ManualReminderDialog}.svelte`, `routes/(app)/invoices/reminders/+page.svelte` (commentaires), `facturation.tex` |
| 118-3 | frontend (contacts, factures fournisseur) | `routes/(app)/contacts/+page.svelte`, `features/supplier-invoices/SupplierCreatePanel.svelte` |
| 118-4 | frontend (domaines à arrêter à la fiche), i18n | champ de compte, choix d'un contact, fiches d'écriture et d'avoir, lots de paiement, modèles d'e-mail, catalogues |
| 118-5 | kesh-api, kesh-db, kesh-import (tests), specs E2E | `routes/tx.rs` et quinze fichiers de routes, `letterings.rs`, `bank-import.spec.ts`, `monitoring-et-logs.tex`, `docs/testing.md` |
| 118-6 | documentation, manuels, CI, kesh-api (#2006) ; modules du solde | `clippy.toml` (neuf), `routes/reports.rs`, `routes/vat_periods.rs`, `routes/exports.rs` ; le reste à la fiche |

La règle de splitting (cinq modules au plus) se contrôle à la fiche de chaque lot. La 118-5 en touche quatre, dont deux par leurs seuls tests.

## Dépendances

- **118-1, 118-2** : aucune. **118-2 suit 118-1.**
- **118-3** : aucune dépendance ; recoupement avec l'Epic 72 (ci-dessous).
- **118-5** : aucune ; elle se clôt sans attendre la TVA.
- **118-4, 118-6** : les issues marquées (TVA) attendent l'entrée des Epics 86 et 87 dans `main` (v0.30.0). Le reste du lot n'attend pas.
- **Ne bloque rien.**

## Recoupements

Relevés le 2026-12-26 par comparaison des branches avec `main` :

- **Epic 72** (comptes clients) : `contacts/+page.svelte` ↔ 118-3.
- **Epics 86 et 87** (TVA, contributeur) : `journal-entries/[id]` ↔ #2224, #2231 ; `credit-notes/[id]` ↔ #2227 ; `vat_periods.rs` ↔ #2006 ; `journal_entries.rs` et `invoice_pdf_service.rs` ↔ #2032, hors des blocs modifiés ; `kesh-report/src/pdf.rs` ↔ #2220.
- **Epic 70** : `routes/products.rs` ↔ #2032. **Epics 72 et 113** : `inbox_import_e2e.rs` ↔ #864. **Epic 113** : `routes/setup.rs`, que #2032 laisse tel quel.
- **Epics 80 et 116** : ils ajoutent un `begin tx` en ligne (`routes/leases.rs:408`), que #2032 ne verra pas. Aucun test n'en rougit : le passer par `routes::tx` à l'intégration est **facultatif**. La commande qui trouve ces sites se joue une fois, à la clôture de la 118-5, où elle ne doit rien rendre (elle ne voit pas `setup.rs`, dont le texte diffère) :

  ```sh
  git grep -nE '"(begin|commit) tx: \{' -- crates/kesh-api/src/routes
  ```

- **#2233 n'attend pas** : le tri donnait `letterings.rs` changé par la branche de la TVA. La comparaison ne montre que son test, `letterings_lexical.rs`.
- **Epics 70, 72, 80, 116 et TVA** : les quatre catalogues, `i18n-keys.test.ts` et `facturation.tex` ↔ 118-1 (118-2 pour le manuel seul). Chaque story garde son bloc ; le compteur `sitesTotal` se recompte après chaque fusion.
- **Epics 80, 116 et TVA** : `components/ui/notice-inventory.test.ts` ↔ 118-1 (une entrée passe de 1 à 2). Les deux côtés se gardent. La TVA ajoute aussi le ton `attention` à `notice.svelte` : la 118-1 le reprend ou non après la v0.30.0.
- **Aucune de ces branches ne touche** la page des rappels ni ses fenêtres.

## Critères de fin

1. Chaque story retenue est `done`, ou sortie vers un epic ultérieur avec ses issues, et la clôture le dit.
2. Gate complet et E2E complet verts à la clôture de chaque story ; `textes_coherents` pour toute story qui touche manuel ou catalogues.
3. Recette visuelle pour 118-1, 118-2, 118-3 et 118-4, captures hors du dépôt.
4. Gate complet et E2E complet verts sur la tête de l'epic, sauf clôture dans les 48 h avant la coupure.
5. Nombre d'issues et de bugs recompté sur GitHub, avec l'écart à l'objectif et sa cause.
6. Aucune migration, aucune route ni champ d'API changé (`git diff` de `crates/kesh-db/migrations/` et de `docs/api-external.md` vérifié).
7. L'epic passe alors à `ready-for-release`.

## Change Log

- **2026-12-26** — Kickoff rédigé (Opus 5.6).
- **2026-12-26 — Passe 1 (Fable 5.2, sur `a6a96d030`) : 0/0/1/3, remédiée.** M1 : la 118-6 porte le solde, plafond soumis au Project Lead. L1 : milestones écrits. L2 : décompte de la v0.29.0. L3 : modules de la 118-5. Aucun finding réfuté. Décomptes relus sur GitHub le même jour : une issue P2 de plus, étiquetée bug, depuis le kickoff (786 et 257) ; les valeurs du kickoff restent.
- **2026-12-26 — Passe 2 (Opus 5.6, sur `3816d5c6e`) : 0/0/0/2, corrigés en un lot.** L1 : issues ouvertes par l'epic et bilan net. L2 : `notice-inventory.test.ts` aux recoupements. Ajout : l'échange proposé, en question ouverte. Tendance : 0/0/1/3 → 0/0/0/2. Aucun finding réfuté.
- **2026-12-26** — Réponse du contributeur : condition levée. #2276 ouverte. Fiche 118-5 rédigée : dix-sept issues relues au code, douze retenues ; décomptes refaits.
- **2026-12-26 — Passe 1 de la 118-5 (Fable 5.2) : 0/0/4/8.** #2006 passe à la 118-6, avec son inventaire ; recoupements complétés ; trois issues fermées, hors du compte à venir.
- **2026-12-26 — Passe 2 de la 118-5 (Opus 5.6) : 0/0/2/7.** Garde de source de #2032 retirée ; le site des Epics 80 et 116 devient facultatif. Point 5 de #770 : issue propre à ouvrir.
