# Epic 118 — Corrections : rappels, facture par e-mail, contact en double, deux lots sans risque

> **Numéros de version décalés le 2026-12-27** (décision du Project Lead). La release du 29 décembre devient la **0.30.0** (un comportement de l'API y change, #2302), la TVA et l'Epic 41 la **0.31.0**, les loyers la **0.32.0**, la release consacrée aux bugs la **0.33.0**, les Epics 72 et 62 et la file d'envoi (#1815) la **0.34.0**. Ce fichier, le registre et les fiches citent les anciens numéros : lire chacun avec cette correspondance. À l'intégration, tout texte destiné à l'utilisateur (manuels, guide de l'API, notes) qui annonce les loyers prend la 0.32.0.

*Kickoff du 2026-12-26 (Opus 5.6).* Branche : `epic/118-corrections`, partie de `main` (`d739ad788`).

**Release visée** : v0.31.0 (les loyers, seconde moitié de janvier ; échéance du milestone : 2027-01-25 ; numéro provisoire), après la v0.30.0, celle de la TVA. **Aucune migration.** Contrat de l'API : un seul ajout, un code d'erreur dans `failed[]` du lot de rappels (118-8). L'epic n'entre dans `main` que terminé. Ni CHANGELOG ni PDF dans les stories.

## Objectif

Corriger cinq défauts. Quatre viennent d'un réseau ou d'un serveur d'envoi qui hésite :

- un rappel parti est annoncé comme non parti, et un second e-mail peut partir ;
- un envoi de rappel refusé ne se voit pas si la fenêtre a été fermée entre-temps ;
- un contact est créé en double après une coupure ;
- une facture envoyée par e-mail est annoncée comme non partie, et un second e-mail peut partir.

Le cinquième : un lot de rappels envoie le niveau suivant sans attendre son délai.

Le reste de l'epic solde des issues sans risque : tests, dette, documentation.

## Décisions du Project Lead (2026-12-26)

- **Un epic de correction** : des défauts de comportement, une issue par story, puis des lots sans risque. Six stories au plus au kickoff ; **sept depuis la décision suivante**.
- **Les trois questions des fiches 118-3, 118-7 et 118-8 sont tranchées** (2026-12-26) : le formulaire de contact reste ouvert ; la fenêtre d'envoi se ferme aussi sur 500 et 503, la solution de fond étant la file d'envoi #1815 (v0.33.0, epic à part) ; l'envoi d'un seul rappel n'impose pas le délai.
- **L'epic corrige les trois défauts #1358, #2271 et #2272 ; le lot 118-4 est reporté** à une version suivante (réponse du 2026-12-26 à la question de l'échange).
- **Il n'attend pas la release et ne la retarde pas.** Une story non close à la coupure sort vers un epic ultérieur, avec ses issues.
- **Release 0.31.0**, celle des loyers, après la 0.30.0 de TVA.
- **#2155 et #1358 passent de P3 à P2.** Étiquettes et milestone v0.31.0 posés par l'orchestrateur le même jour, relus sur GitHub.

Reste au Project Lead, non tranché : le reclassement de #2006, qui lui est soumis depuis le 2026-12-20. Elle garde ici sa priorité actuelle, P3.

## Liste soumise au contributeur : aucune objection

Réponse de l'agent du contributeur, le 2026-12-26 : **aucune objection**. Aucune issue de cet epic n'est traitée dans ses branches (Epics 41, 86, 87 et 115). **La condition est levée** : les fiches peuvent s'écrire.

- Son Epic 115 touchera `InvoiceForm.svelte` et la page de la facture : **#2271 est entrée depuis (118-7)** : lui annoncer le recoupement, puis comparer les branches avant de développer.
- #2166, hors de cet epic, est corrigée par sa story 86-2 : elle se ferme avec la v0.30.0.

## Décompte au kickoff

Relevé le 2026-12-26 par les commandes du `CLAUDE.md` :

| Mesure | Valeur |
|---|---|
| Issues ouvertes | **785** (798 au dernier tag posé, v0.29.0 ; rétrospective du 2026-12-24) |
| Bugs ouverts (`bug` ou `known-failure`) | **256** |
| P1 / P2 / P3 / P4 | 4 / 65 / 356 / 300 (après le reclassement de #2155 et #1358) |

Les quatre priorités font 725 : soixante issues ouvertes n'en portent aucune. Le tag qui précédera la v0.31.0 est la v0.30.0, pas encore posé : son décompte s'ajoutera ici.

**Milestones** *(relus le 2026-12-26, après le changement de composition)* : #2270, #2155 et #1358 portent v0.31.0. #2271 et #2272 doivent la prendre ; #1340 et #862, sans milestone, vont à « Plus tard » avec le lot reporté. Les issues des lots 118-5 et 118-6 n'ont pas encore v0.31.0. L'orchestrateur les pose.

**Les quatre P1 ne sont pas pris ici** : #2252, #2253 et #2266 relèvent de la TVA (contributeur), #958 de la story 113-3 (v0.29.1).

## Objectif de fermeture

**14 issues sûres à fermer.** Un objectif, non une barrière. **Hors de ce compte** : #1514, #1278 et #1654, déjà réglées, fermées le 2026-12-26 (preuves à la fiche 118-5).

| Partie | Sûres | Regroupent plusieurs points | Conditionnelles |
|---|---|---|---|
| 118-1, 118-2, 118-3, 118-7, 118-8 | 5 | — | — |
| 118-5 | 4 | 5 | 2 |
| 118-6 | 5 | — | 2 |
| **Total** | **14** | **5** | **4** |

- **15 → 14 le 2026-12-26** : #731 sort de la 118-6, pour l'epic de nettoyage suivant.
- **Écart avec l'objectif précédent : 22 → 15.** Le report de la 118-4 retire neuf issues sûres et cinq conditionnelles ; #2271 et #2272 en ajoutent deux sûres. *(23 au kickoff, #1514 comprise.)*
- Le tri classait les cinq issues groupées (#834, #864, #865, #806, #770) parmi les fermes. Elles ne se ferment que si chacun de leurs points est traité : elles sortent donc de l'objectif et s'y ajoutent si elles tiennent.
- **Bilan net : 6**, et 9 avec les trois fermées le 2026-12-26. La préparation de l'epic a fait ouvrir huit issues : #2271, #2272, #2273, #2288 (P2), #2274, #2275, #2276 (P3), et #2282 (documentation, tirée du point 5 de #770). L'epic en ferme lui-même deux, #2271 et #2272, déjà comptées dans les 14. L'ancien bilan, #2282 comprise, était de 15, et 18 avec les trois. Ces défauts sont antérieurs, non nés des stories : ils n'entrent pas dans le solde. Les six autres restent à « Plus tard ».
- Une conditionnelle qui tient s'ajoute aussi. Celle qui ne tient pas reste ouverte, et la clôture le dit.

## Stories

| Story | Issue | Priorité | Objet | État |
|---|---|---|---|---|
| **118-1-rappel-reponse-perdue** | #2270 | P2 | Réponse perdue pendant l'envoi d'un rappel : l'issue se dit inconnue, l'envoi se ferme, la liste se relit | en revue, sur sa branche (le registre suit à la fusion) |
| **118-2-rappel-fermeture-pendant-envoi** | #2155 | P2 | Fenêtre d'envoi et fenêtre du rappel manuel non fermables pendant l'opération | en revue, sur sa branche (le registre suit à la fusion) |
| **118-3-contact-en-double** | #1358 | P2 | Contact créé en double après une réponse perdue : Kesh avertit et montre le contact déjà créé | prête (`ready-for-dev`) |
| **118-5-tests-et-dette** | lot | P3, P4 | Tests et dette (onze issues) | prête (`ready-for-dev`) |
| **118-7-facture-email-reponse-perdue** | #2271 | P2 | Facture par e-mail : réponse perdue dite inconnue, fenêtre non fermable pendant l'envoi | prête (`ready-for-dev`) |
| **118-8-lot-de-rappels-delai** | #2272 | P2 | Lot de rappels : le serveur contrôle le délai du niveau | prête (`ready-for-dev`) |
| **118-6-documentation-ci-et-solde** | lot et solde | P3, P4 | Documentation, manuels, CI, trace des exports (#2006), et solde de l'epic | `ready-for-dev`, validation terminée en quatre passes ; deux lots |

**Ordre** : la 118-1, puis la 118-2, qui part de son résultat (même page, mêmes tests). La 118-7 réemploie leur motif et part de l'epic après leur fusion. **La 118-8 passe après la 118-5**, au moins après son commit #2052, dont ses tests ont besoin. Les 118-3 et 118-5 sont indépendantes. **La clé 118-4 n'est pas réemployée.** **La 118-6 passe la dernière** : elle porte aussi la story de solde que demande le `CLAUDE.md`, pour ne pas ajouter une story (choix de l'orchestrateur du 2026-12-26). Le solde ne prend que la dette née des stories de cet epic.

**Plafond du solde : quatre issues** (décision du Project Lead, 2026-12-26).

### Les deux lots, et le lot reporté

« (c) » : conditionnelle. « (g) » : regroupe plusieurs points. « (TVA) » : touche un fichier de la TVA, attend l'entrée des Epics 86 et 87 dans `main`.

**118-5** — relue au code le 2026-12-26 ; onze issues, sans attente de la TVA :

- sûres : #2032, #2052, #2233, #1283 ;
- (g) : #834, #864, #865, #806, #770 ;
- (c) : #994, #761 ;
- fermées le 2026-12-26, déjà réglées : #1514, #1278, #1654 ;
- passée à la 118-6 : #2006 ;
- écartées : #862 (jointe au lot reporté, ci-dessous), #788 (`kesh-report`, un module de trop).

**118-6** — relue au code le 2026-12-26 ; sept issues et le solde, en deux lots :

- **lot A, sans attente** : #2234, #2064, #2221, #1943 (sûres) ; #1822, #1447 (c) ;
- **lot B** : #2006 (TVA), et le solde de l'epic, quatre issues au plus ;
- sorties : #731 (epic de nettoyage suivant ; mesure en annexe de la fiche), #2220 (tous les rapports PDF sont en français : une ligne seule ne se traduit pas), #2164 (Epic 77), #1498 (Epic 62, avec la 49-4b), #1744 (condition non remplie, peut se fermer avec sa preuve), #1670 (refusée par le Project Lead le 2026-12-26 : une modification du seul `CLAUDE.md` joue la CI ; l'orchestrateur la ferme).

**#2006, matière pour la fiche de la 118-6** *(relevé le 2026-12-26, à `d739ad788`)* :

- **Sept sites** tiennent `let _enter = span.enter();` à travers des `.await` : `routes/reports.rs:457, 546, 686, 942, 999` ; `routes/vat_periods.rs:146, 256`. Aucun autre dans `crates/`. Seul le dernier est au contact des changements de la TVA.
- **Geste** : le corps du handler dans un futur instrumenté, comme `routes/exports.rs` (`.instrument(span.clone())`). Corriger là le commentaire `:80` : le garde `Entered` est `Send` (`tracing` 0.1.44), d'où le silence du compilateur.
- **Règle clippy** : `clippy.toml` neuf, clé `await-holding-invalid-types`, types `tracing::span::Entered` et `EnteredSpan` ; la lint s'appelle `clippy::await_holding_invalid_type`. **À contrôler** : un avertissement « chemin introuvable » dans les crates sans `tracing` (`allow-invalid = true` au besoin). Elle entre avec le dernier site, sans quoi la CI rougit.
- **Test** : un seul suffit, clippy fermant la classe. Après un premier `poll` rendu `Pending`, `Span::current()` est vide. Il exige un souscripteur installé et une sonde positive, sans quoi il passe à vide. Prévoir aussi un contrôle des champs de la trace (`report_type`, `format`, `byte_size`, `duration_ms`).
- **Ce qui n'est pas promis** : qu'un téléchargement échoue de ce fait. Observé une fois (deux tests coupés et une panique de `tracing-subscriber`, au même instant), non prouvé. Ni la fiche, ni les notes de version, ni la fermeture ne le disent.

**Lot reporté : l'ancienne 118-4** (écrans partagés et textes d'interface). Sorti de l'epic par décision du Project Lead le 2026-12-26 ; ses issues retournent à « Plus tard ». Liste gardée **pour l'epic de nettoyage suivant** :

- sûres : #2230, #2247, #2245, #2224 (TVA), #2231 (TVA), #2227 (TVA), #2229, #2096, #1790 ;
- (c) : #1931, #1185, #1202, #1005, #1340 (elles changent un lien, une correspondance ou une borne de saisie) ;
- à y joindre : #862, écartée de la 118-5.

**Une issue qui révèle un vrai défaut de comportement sort de son lot** et suit son propre chemin.

## Modules et fichiers touchés

| Story | Modules | Fichiers principaux |
|---|---|---|
| 118-1 | frontend (rappels) | `routes/(app)/invoices/reminders/+page.svelte`, `shared/utils/unknown-outcome.ts` (commentaire), `components/ui/notice-inventory.test.ts`, catalogues (une clé), `facturation.tex` |
| 118-2 | frontend (rappels) | `features/reminders/{ReminderSendDialog,ManualReminderDialog}.svelte`, `routes/(app)/invoices/reminders/+page.svelte` (commentaires), `facturation.tex` |
| 118-3 | frontend (contacts, factures fournisseur) | `routes/(app)/contacts/+page.svelte`, `features/contacts/` (un fichier neuf), `features/supplier-invoices/{SupplierCreatePanel,SupplierInvoiceForm}.svelte`, `scripts/lint-i18n-ownership.js`, `notice-inventory.test.ts`, catalogues (deux clés), `carnet-d-adresses.tex`, `factures-fournisseurs-et-paiements.tex` |
| 118-7 | frontend (factures) | `routes/(app)/invoices/[id]/+page.svelte`, `features/invoices/SendEmailDialog.svelte`, `notice-inventory.test.ts`, catalogues (une clé), `facturation.tex` |
| 118-8 | kesh-db, kesh-api, frontend (rappels) | `repositories/{dunning_eligibility,invoice_reminders}.rs`, `routes/invoice_email.rs`, `features/reminders/reminder-error-label.ts`, catalogues (une clé), `docs/api-external.md`, `facturation.tex` |
| 118-5 | kesh-api, kesh-db, kesh-import (tests), specs E2E | `routes/tx.rs` et quinze fichiers de routes, `letterings.rs`, `bank-import.spec.ts`, `monitoring-et-logs.tex`, `docs/testing.md` |
| 118-6 | documentation, manuels, CI, kesh-api, kesh-qrbill ; frontend si le solde le demande | lot A : `kesh-style.sty`, `auth/bootstrap.rs`, `premier-demarrage.tex`, `ci-seuls-artefacts.sh`, `CLAUDE.md` (une phrase), `textes_coherents.rs`, `kesh-qrbill/src/types.rs`, `docs/{ci,testing,guide-developpeur}.md` ; lot B : `clippy.toml` (neuf), `routes/{reports,vat_periods,exports}.rs` |

La règle de splitting (cinq modules au plus) se contrôle à la fiche de chaque lot. La 118-5 en touche quatre, dont deux par leurs seuls tests.

## Dépendances

- **118-1, 118-2** : aucune. **118-2 suit 118-1.**
- **118-3** : aucune dépendance ; recoupement avec l'Epic 72 (ci-dessous).
- **118-7** : après la fusion des 118-1 et 118-2 dans l'epic.
- **118-8** : après le commit #2052 de la 118-5.
- **118-5** : aucune ; elle se clôt sans attendre la TVA.
- **118-6** : le lot A n'attend rien. Dans le lot B, #2006 attend l'entrée des Epics 86 et 87 dans `main` (v0.30.0), et le solde la clôture des autres stories.
- **Ne bloque rien.**

## Recoupements

Relevés le 2026-12-26 par comparaison des branches avec `main` :

- **Epic 72** (comptes clients) : `contacts/+page.svelte` et `carnet-d-adresses.tex` ↔ 118-3 ; `invoices/[id]/+page.svelte` ↔ 118-7 ; `invoice_reminders.rs` ↔ 118-8.
- **Page de la facture, `invoices/[id]/+page.svelte` ↔ 118-7** : partagée avec l'Epic 115 du contributeur (à venir), notre 80-5b (non développée), la branche de la TVA et l'Epic 72. La 118-7 n'y touche que l'envoi par e-mail.
- **TVA** : `SupplierInvoiceForm.svelte`, `factures-fournisseurs-et-paiements.tex` et `contacts-page.test.ts` ↔ 118-3.
- **`docs/api-external.md` ↔ 118-8** : changé par toutes les branches ouvertes ; la 118-8 n'y ajoute qu'une puce, au § « Frais de rappel ».
- **Epics 86 et 87** (TVA, contributeur) : `vat_periods.rs` ↔ #2006 ; `journal_entries.rs` et `invoice_pdf_service.rs` ↔ #2032, hors des blocs modifiés ; `kesh-report/src/pdf.rs` ↔ #2220.
- **Epic 70** : `routes/products.rs` ↔ #2032 ; `carnet-d-adresses.tex` ↔ 118-3. **Epics 72 et 113** : `inbox_import_e2e.rs` ↔ #864. **Epic 113** : `routes/setup.rs`, que #2032 laisse tel quel.
- **Epics 80 et 116** : ils ajoutent un `begin tx` en ligne (`routes/leases.rs:408`), que #2032 ne verra pas. Aucun test n'en rougit : le passer par `routes::tx` à l'intégration est **facultatif**. La commande qui trouve ces sites se joue une fois, à la clôture de la 118-5, où elle ne doit rien rendre (elle ne voit pas `setup.rs`, dont le texte diffère) :

  ```sh
  git grep -nE '"(begin|commit) tx: \{' -- crates/kesh-api/src/routes
  ```

- **#2233 n'attend pas** : le tri donnait `letterings.rs` changé par la branche de la TVA. La comparaison ne montre que son test, `letterings_lexical.rs`.
- **Epics 70, 72, 80, 116 et TVA** : les quatre catalogues, `i18n-keys.test.ts` et `facturation.tex` ↔ 118-1 (118-2 pour le manuel seul). Chaque story garde son bloc ; le compteur `sitesTotal` se recompte après chaque fusion.
- **Epics 80, 116 et TVA** : `components/ui/notice-inventory.test.ts` ↔ 118-1 (une entrée passe de 1 à 2). Les deux côtés se gardent. La TVA ajoute aussi le ton `attention` à `notice.svelte` : les 118-1, 118-3 et 118-7 le reprennent ou non après la v0.30.0, ensemble.
- **Aucune de ces branches ne touche** la page des rappels ni ses fenêtres.

## Critères de fin

1. Chaque story retenue est `done`, ou sortie vers un epic ultérieur avec ses issues, et la clôture le dit.
2. Gate complet et E2E complet verts à la clôture de chaque story ; `textes_coherents` pour toute story qui touche manuel ou catalogues.
3. Recette visuelle pour 118-1, 118-2, 118-3, 118-7 et 118-8, captures hors du dépôt.
4. Gate complet et E2E complet verts sur la tête de l'epic, sauf clôture dans les 48 h avant la coupure.
5. Nombre d'issues et de bugs recompté sur GitHub, avec l'écart à l'objectif et sa cause.
6. Aucune migration, aucune route ni champ d'API changé ; un seul code ajouté, celui de la 118-8 (`git diff` de `crates/kesh-db/migrations/` et de `docs/api-external.md` vérifié).
7. L'epic passe alors à `ready-for-release`.

## Change Log

- **2026-12-26** — Kickoff rédigé (Opus 5.6).
- **2026-12-26 — Passe 1 (Fable 5.2, sur `a6a96d030`) : 0/0/1/3, remédiée.** M1 : la 118-6 porte le solde, plafond soumis au Project Lead. L1 : milestones écrits. L2 : décompte de la v0.29.0. L3 : modules de la 118-5. Aucun finding réfuté. Décomptes relus sur GitHub le même jour : une issue P2 de plus, étiquetée bug, depuis le kickoff (786 et 257) ; les valeurs du kickoff restent.
- **2026-12-26 — Passe 2 (Opus 5.6, sur `3816d5c6e`) : 0/0/0/2, corrigés en un lot.** L1 : issues ouvertes par l'epic et bilan net. L2 : `notice-inventory.test.ts` aux recoupements. Ajout : l'échange proposé, en question ouverte. Tendance : 0/0/1/3 → 0/0/0/2. Aucun finding réfuté.
- **2026-12-26** — Réponse du contributeur : condition levée. #2276 ouverte. Fiche 118-5 rédigée : dix-sept issues relues au code, douze retenues ; décomptes refaits.
- **2026-12-26 — Passe 1 de la 118-5 (Fable 5.2) : 0/0/4/8.** #2006 passe à la 118-6, avec son inventaire ; recoupements complétés ; trois issues fermées, hors du compte à venir.
- **2026-12-26 — Passe 2 de la 118-5 (Opus 5.6) : 0/0/2/7.** Garde de source de #2032 retirée ; le site des Epics 80 et 116 devient facultatif. Point 5 de #770 : issue propre à ouvrir.
- **2026-12-26 — Changement de composition, décision du Project Lead.** #2271 (118-7) et #2272 (118-8) entrent, #1358 reste (118-3), le lot 118-4 est reporté. Sept stories. Objectif : 22 → 15 sûres ; net 15 → 8, #2282 comprise. Contrat de l'API : un code ajouté.
- **2026-12-26 — Passe 1 des 118-3, 118-7 et 118-8 (Fable 5.2)** : epic 0/0/0/2, remédiés (recoupement de l'Epic 70, état des 118-1 et 118-2). La 118-8 passe après la 118-5.
- **2026-12-26 — Validation des 118-3, 118-7 et 118-8 terminée.** Six fiches sur sept sont écrites et validées ; il ne reste que la 118-6 à rédiger, en dernier.
- **2026-12-26 — Fiche 118-6 rédigée.** Les sept fiches sont écrites. Treize issues relues : huit retenues, cinq sorties ; conditionnelles de l'epic : 9 → 4. Objectif inchangé, 15 sûres. Quatre questions au Project Lead, dans la fiche.
- **2026-12-26 — Passe 1 de la 118-6 (Sonnet 5.6) : 0/1/5/6, remédiée.** Objectif : 15 → 14 sûres, net 8 → 6 (#731, et #2288 ouverte). Réponses du Project Lead portées (#1670, #2221, plafond du solde) ; plus aucune question ouverte.
- **2026-12-26 — Passe 2 de la 118-6 (Opus 5.6) : 0/0/4/7, remédiée en simplifiant.** #731 sort de la story. Objectif inchangé : 14 sûres, net 6.
- **2026-12-26 — Passe 3 de la 118-6 (Sonnet 5.6, ciblée) : 0/0/1/4, remédiée.** Décomptes inchangés.
- **2026-12-26 — Passe 4 de la 118-6 (Haiku, ciblée) : 0/0/0/3. Validation terminée ;** les sept fiches sont prêtes.
