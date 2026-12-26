# Story 118-6 : documentation, CI et solde de l'epic (deux lots)

Status: drafted

*Epic 118, story 118-6, la dernière ; v0.31.0. **Ni migration, ni changement de l'API, ni règle métier.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Chaque issue a été relue au code. Rien n'a été compilé ni rejoué ; seul un script jetable a lu les PDF publiés (#731).*

## Story

En tant que mainteneur de Kesh,
je veux solder huit issues de documentation, de CI et de trace, puis la dette de l'epic,
afin que les textes disent vrai et que les contrôles voient ce qu'ils doivent voir.

## Deux lots

| Lot | Contenu | Quand |
|---|---|---|
| **A** | #2234, #2064, #2221, #731, #1943, #1822, #1447 | tout de suite |
| **B** | #2006, puis le solde de l'epic (quatre issues au plus, plafond à confirmer) | après l'entrée de la TVA dans `main`, et après la clôture des autres stories |

Chaque lot a sa branche, sa revue et son gate. La story se clôt avec le lot B. Si la TVA n'est pas dans `main` à la coupure, #2006 sort vers un epic ultérieur ; le solde, lui, ne l'attend pas.

## Le tri : treize issues relues

**Huit retenues** : #2006, #2234, #2064, #1943, #2221, #731 (sûres) ; #1822, #1447 (conditionnelles qui tiennent). Aucune n'est déjà corrigée : aucun commit ni aucune PR ne les traite.

**Cinq sorties** :

| Issue | Constat | Suite proposée |
|---|---|---|
| **#2220** | Vraie (`kesh-report/src/pdf.rs:1885`), mais prise seule elle ferait pire. **Tous** les rapports PDF sont en français par choix : `load_pdf_context` (`routes/reports.rs:1053-1070`) prend `PdfContext::fr_ch_default`, et les titres sont en dur (`:995`, `:1650`, `:1861`). Seul le formulaire de TVA suit la langue. Traduire cette ligne mettrait une phrase allemande dans un PDF français | Reste ouverte, à traiter avec la langue de tous les rapports PDF. Elle n'attend pas la TVA |
| **#2164** | Vraie. Le motif de l'issue rend 106 lignes dans 13 chapitres, « avant la version » comprise. **Aucun** de ces chapitres n'est encore réécrit par l'Epic 77, et la TVA en modifie plusieurs | À l'Epic 77 : chaque chapitre réécrit perd ses mentions |
| **#1498** | Vraie. La seule désignation de plus de 44 caractères est sur F1, qui est figée (`recette-montee.sh:714`, `:795`). L'issue demande d'ajouter le cas **avec** la 49-4b | À l'Epic 62, avec la 49-4b (en attente) |
| **#1744** | **Sa condition ne tient pas.** La colonne « Justificatifs » ne s'affiche que si une écriture montrée en porte un (`GeneralLedgerView.svelte:257`). La seule capture du grand livre, `rd-grand-livre-usd.png`, montre une écriture sans justificatif. Elle est ancienne pour d'autres raisons (v0.17.8) | Peut se fermer, preuve ci-contre. Les captures vieillies relèvent de l'Epic 77 |
| **#1670** | Sa prémisse est tombée : deux gardes lisent le `CLAUDE.md` | Question Q1. Aucun travail ici |

**Aucune des huit ne révèle un défaut de comportement.**

## Les huit issues

### Lot A

| Issue | Constat au code | Geste | Contrôle |
|---|---|---|---|
| **#2234** | Vraie : `kesh-style.sty:583`, la ligne « Version … » n'a pas de couleur ; les lignes voisines ont `\color{white}`. `\keshcover` ne sert qu'aux deux manuels : ni la brochure ni la fiche technique ne sont touchées | Ajouter `\color{white}` | Page 1 des deux PDF, compilés hors du dépôt, regardée en image |
| **#2064** | Vraie : `bootstrap.rs:302-307`. Le message propose « Pour annuler : Ctrl-C + retirer la var de .env + redémarrer ». Le remplacement suit aussitôt, et un `restart` ne relit pas `.env` | Texte D1. Le manuel cite le message mot pour mot (`premier-demarrage.tex:342`) et le corrige au `:346` : les deux passages suivent | `grep` de l'ancienne fin sur tout le dépôt : rien. La citation du manuel égale le message |
| **#2221** | Vraie. Une PR qui ne porte que `_bmad-output/` saute les tests. Or `aucun_chemin_de_station_…` (`textes_coherents.rs:4139`) y lit tout, et `g26_…` (`:4514`) y lit `planning-artifacts/`. Le défaut ne se voit qu'à la PR suivante | D2 : le filtre rend `code=true` dans ces deux cas | Cinq cas de plus dans `scripts/tests/ci-seuls-artefacts.test.sh` |
| **#731** | Vraie : aucun contrôle. Relevé sur les PDF de la v0.29.0 : 120 listings, quatre sans page commune à leur première et à leur dernière ligne, tous au manuel d'administration (`installation.tex`, configuration HTTPS, 41 lignes ; `maintenance.tex`, journaux, 5, et contrôle des sauvegardes, 32 ; `mise-a-jour-de-kesh.tex`, 15) | D3 : un script qui les nomme, lancé par `make fr` ; puis traiter les coupures trouvées ce jour-là | Test du script sur des pages fabriquées |
| **#1943** | Vraie. `manuels_fr` et `G25_DOCUMENTS` ne nomment que le français ; `textes_coherents.rs:1877` le déclare angle mort. `make fr` ne construit aucun PDF anglais, et aucun n'est suivi par git | D4 : étendre G25 et G18 aux deux documents anglais et à `website/en/`. Le reste attend Q2 | Mutations M4 et M5 |
| **#1822** | Vraie : `types.rs:444`. Le repli dit « not included », les quatre catalogues disent « compris ». Jamais servi | D5 : aligner sur `en-CH` : « Reminder fees are included in the payment slip. » | Les jeux de référence **ne changent pas** (`git diff` vide sous `tests/fixtures/`) |
| **#1447** | Vraie. `docs/testing.md` § *Le sens inverse d'une sauvegarde* écrit que la version de départ refuse l'archive du nouveau schéma, sans demander de le constater | D6 : une étape de plus, pour les releases à migration | Relecture. Le constat lui-même se fait à la première release à migration ; l'issue se ferme alors |

### Lot B

**#2006** — *vraie.* Sept handlers tiennent `let _enter = span.enter();` à travers des `.await` : `routes/reports.rs:457, 546, 686, 942, 999` ; `routes/vat_periods.rs:146, 256`. La branche de la TVA garde les sept et décale les deux derniers (`:150`, `:273`). Une issue ne se traite pas en deux fois, et la règle clippy n'entre qu'avec le dernier site : tout attend.

1. Passer chaque corps dans un futur instrumenté, comme `routes/exports.rs` (`.instrument(span.clone())`). Mêmes champs, mêmes réponses.
2. Corriger le commentaire d'`exports.rs:80` : le garde **est** `Send`, d'où le silence du compilateur.
3. `clippy.toml` neuf, clé `await-holding-invalid-types` : `tracing::span::Entered` et `tracing::span::EnteredSpan`. À l'étape 0, contrôler que les crates sans `tracing` ne préviennent pas (`allow-invalid = true` au besoin).

**Ne pas promettre** qu'un téléchargement échouait de ce fait : observé une fois, non prouvé. Le reclassement proposé en commentaire de l'issue revient au Project Lead.

**Solde** — voir plus bas.

## Décisions

- **D1 — Le message dit ce qui se passe et quoi faire ensuite.** « ⚠️ Recovery break-glass déclenché pour user '{}' — son mot de passe est remplacé par celui de KESH_ADMIN_PASSWORD, même s'il a été changé dans Kesh. Retirez ensuite KESH_ADMIN_USERNAME et KESH_ADMIN_PASSWORD de .env, puis lancez « docker compose up -d kesh-api ». » Il ne propose plus d'annuler. Au manuel, la puce `:346` se réduit à une règle : le message précède de peu le remplacement et ne laisse pas le temps d'annuler.
- **D2 — Le filtre échoue vers la CI complète, dans deux cas de plus.** (a) Un fichier de `_bmad-output/` de la tête porte le motif de chemin de station de la garde (motif assemblé, jamais écrit en clair). (b) Le diff nomme un fichier de `_bmad-output/planning-artifacts/` : G26 le contrôle par empreintes, qu'on ne recopie pas en shell. Ni job neuf, ni compilation : la garde Rust rend le verdict. Coût du (b) : une PR qui ne touche que des fichiers d'epic joue la CI complète. Depuis le 2026-11-20, deux commits de `main` sur cinq d'artefacts seuls auraient été dans ce cas. `docs/ci.md` et la phrase du `CLAUDE.md` § *CI et commits de documentation* suivent (Q3).
- **D3 — Un listing tient sur une page, ou `make fr` le nomme et échoue.** Script `scripts/controle-listings.py` : il lit les `lstlisting` des chapitres et `pdftotext -layout`, et signale tout listing dont aucune page ne porte à la fois la première et la dernière ligne. Un listing introuvable est aussi une erreur, sinon le contrôle passerait à vide. Remèdes : `\needspace`, ou couper le listing en deux. Il s'inscrit à `G29_LECTEURS_AUTORISES`. La CI ne le joue pas : elle ne compile pas les manuels.
- **D4 — Les gardes lisent l'anglais.** G25 : `en/marketing-brochure.tex`, `en/datasheet.tex` et les cinq pages de `website/en/`, par le motif anglais du catalogue. Le titre « Project » du pied des cinq pages est exempté, une fois par page. G18 : son motif `\bcompanies\b` ne rencontre aujourd'hui aucun texte anglais. Le commentaire `:1877` est réécrit.
- **D5 — Les références gelées restent gelées.** L'issue demandait de régénérer S5. Trois scénarios portent l'ancienne phrase : S5 (`rendu_avant_apres.rs`), P04 et P07 (`rendu_une_page.rs`). Leurs tests passeront l'ancienne phrase dans leurs libellés, comme `i18n_avoir` le fait déjà. Le test `reminder_lines_show_only_what_is_not_zero` (`pdf.rs:4612`) prend la phrase neuve.
- **D6 — #1447** : « Release à migration : importer aussi l'archive de l'étape 4 dans la version de départ. Attendu : refus `IMPORT_SCHEMA_MISMATCH` ou `INVALID_BACKUP_STRUCTURE`, et la base B inchangée. » Le script de cette recette est hors du dépôt : l'orchestrateur l'y ajoute.

## Solde de l'epic

Le solde ne prend que la dette **née des stories de l'epic**. Il se fige à l'ouverture du lot B, après les revues de code. Candidats lus aux Dev Agent Records du 2026-12-26 :

1. **Trois écritures de la même condition**, `!isApiError(err) || isUnknownOutcome(err)` : page des rappels (118-1), `AutoBackupSection.svelte`, `mcp-sends-format.ts`. Une fonction commune dans `unknown-outcome.ts`. *(118-1, L2 de la revue.)*
2. **Rien n'empêche un nouveau `begin tx` écrit à la main** hors de `routes/tx.rs`. *(118-5, #2032.)* La validation a retiré cette garde une fois : à ne reprendre que si un site neuf paraît.

La 118-8 n'est pas close : sa revue peut en ajouter.

**Signalés, mais antérieurs à l'epic : pas dans le solde.** Issues à ouvrir par l'orchestrateur s'il le juge utile :

- **Renouvellement de session sans délai** : `doRefresh` (`api-client.ts:115-205`) appelle `/auth/refresh`, puis `/auth/me`, par un `fetch` sans échéance. Le délai général s'arrête à l'arrivée des en-têtes : la lecture du corps n'est pas bornée non plus. Un serveur qui se tait laisse alors la page en attente, fenêtre d'envoi non fermable comprise. **Défaut de comportement** : une story à lui.
- La fenêtre du rappel manuel n'est pas bornée en hauteur ; ses champs restent modifiables pendant l'enregistrement. *(118-2.)*
- Le compte-rendu d'un lot de rappels nomme les factures par leur identifiant interne. *(118-8.)*
- Le niveau de rappel créé par l'API avant le semis : déjà pris à part par l'orchestrateur.

## Critères d'acceptation

1. **AC1** — La couverture des deux manuels montre la version et la date en blanc.
2. **AC2** — Le message de D1 est au code et au manuel, à l'identique. « Pour annuler » n'y figure plus.
3. **AC3** — Une PR d'artefacts seuls qui porte un chemin de station, ou qui touche `planning-artifacts/`, joue la CI complète. Une PR d'`implementation-artifacts/` seuls et propres la saute toujours.
4. **AC4** — `make fr` échoue si un listing n'est pas entier sur une page, et nomme son fichier. Sur les manuels de la branche, il passe.
5. **AC5** — G25 et G18 lisent les documents anglais et rougissent sur une faute semée.
6. **AC6** — Le repli anglais dit la même chose qu'`en-CH`. Aucun fichier de référence n'a changé.
7. **AC7** — `docs/testing.md` demande de constater le refus à chaque release à migration.
8. **AC8** *(lot B)* — Plus aucun `span.enter()` ni `.entered()` tenu à travers un `.await` ; clippy le refuse. Les champs `report_type`, `format`, `byte_size` et `duration_ms` sont toujours à la trace.
9. **AC9** *(lot B)* — Le solde compte au plus le plafond fixé ; ce qui reste est nommé à la clôture.

## Tâches

**Lot A** (branche `story/118-6a-documentation-et-ci`)

- [ ] **T0** — Relire chaque prémisse à la tête de l'epic, et lire les réponses à Q1, Q2 et Q3.
- [ ] **T1** — #2234, #2064 (code, manuel).
- [ ] **T2** — #2221 : test rouge, filtre, `docs/ci.md`.
- [ ] **T3** — #731 : script, son test (`scripts/tests/controle-listings.test.sh`), `Makefile`, `docs/manual/README.md`, `G29_LECTEURS_AUTORISES`, puis les coupures relevées.
- [ ] **T4** — #1943 : gardes ; `make` et PDF anglais selon Q2.
- [ ] **T5** — #1822, #1447.
- [ ] **T6** — Gate complet ; E2E complet au dernier commit de code.

**Lot B** (branche `story/118-6b-trace-et-solde`, après la TVA dans `main`)

- [ ] **T7** — Figer le solde avec l'orchestrateur.
- [ ] **T8** — #2006 : test rouge, sept handlers, commentaire, `clippy.toml`.
- [ ] **T9** — Solde. Gate complet et E2E complet, contrôle de propagation (`grep`).

## Tests et mutations

| Test | Mutation qui le rougit |
|---|---|
| Filtre : chemin de station dans `implementation-artifacts/` → `code=true` ; le même déjà à la base → `code=true` ; artefact propre → `code=false` | M1 : contrôle retiré |
| Filtre : fichier d'epic seul → `code=true` ; `planning-artifacts-bis/` seul → `code=false` | M2 : dossier remis dans l'exemption |
| Listings : entier → vert ; coupé → rouge et nommé ; introuvable → rouge | M3 : « introuvable » ignoré |
| G25 lit l'anglais | M4 : « analytical project » semé dans `en/datasheet.tex` |
| G18 lit l'anglais | M5 : « several companies » semé dans `website/en/index.html` |
| *(B)* Après un premier `poll` rendu `Pending`, `Span::current()` est vide ; les quatre champs sont enregistrés | M6 : `span.enter()` remis dans un handler (clippy rougit aussi) |

Le test de #2006 exige un souscripteur installé et une sonde positive, sans quoi il passe à vide. `common/capture_trace.rs` ne capte que les évènements : il faut y ajouter `on_record`, ou une couche propre au test.

## Manuel

Une seule règle change, dans `premier-demarrage.tex` (D1). Les remèdes de #731 ne touchent que la mise en page, dans trois chapitres d'administration. Contrôle : PDF aplati, « même s'il a été changé dans Kesh ».

## Recette visuelle

Aucun écran de Kesh ne change. Joindre la couverture des deux manuels, avant et après (hors du dépôt).

## Modules, version, notes de version

Lot A : `kesh-api` (un message, une garde), `kesh-qrbill` (un repli), CI, manuels. Lot B : `kesh-api`, et le frontend si le premier candidat du solde est retenu. **Trois modules au plus**, sous la borne de cinq. Release `c` pour cette story.

*Notes de version* : **Mot de passe de secours** : le message du journal n'invite plus à annuler une opération déjà faite ; il dit quoi retirer de `.env`. **Manuels** : la version se lit sur la couverture, et les exemples de commandes ne sont plus coupés par un changement de page.

## Recoupements

- **TVA** : `vat_periods.rs` ↔ #2006 ; `textes_coherents.rs`, `mise-a-jour-de-kesh.tex` et les deux documents anglais ↔ lot A (zones voisines, on garde les deux côtés). Une page de plus déplace les coupures : le contrôle de #731 se rejoue à la release.
- **Epic 77** : les chapitres d'administration.
- **Rien** avec les autres stories de l'epic dans le lot A.

## Angles morts assumés

- Un nom d'entreprise tiers dans `implementation-artifacts/` n'est vu par aucune garde : G26 exclut ce dossier.
- Le contrôle des listings compare du texte : deux listings identiques peuvent se masquer l'un l'autre.
- Clippy ne voit qu'un garde **nommé par son type** : un garde caché dans une structure lui échappe.

## Questions ouvertes au Project Lead

- **Q1 (#1670) — Une modification du seul `CLAUDE.md` doit-elle sauter les tests de GitHub ?** Accord donné le 2026-11-26, quand aucun test ne lisait ce fichier. Deux contrôles le lisent maintenant : ils cherchent un chemin de votre machine ou un nom d'entreprise. *Recommandation : non, et fermer l'issue.*
- **Q2 (#1943) — Les PDF anglais (brochure et fiche technique) se rangent-ils dans le dépôt, comme les français ?** Ils sont aujourd'hui joints à la release seulement. *Recommandation : oui, et la consigne de release devient `make fr brochure-en datasheet-en`.* Sans réponse, #1943 sort de la story : elle ne se traite pas à moitié.
- **Q3 (#2221) — Accepter que les tests complets tournent quand on ne modifie que des fichiers d'epic ?** C'est ce qui permet d'y voir un nom d'entreprise avant la fusion. *Recommandation : oui.* Une phrase du `CLAUDE.md` change alors.
- **Q4 — Plafond du solde : quatre issues ?** Proposé, non confirmé.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Treize issues relues au code : huit retenues, cinq sorties. Deux lots proposés. Validation à lancer.
