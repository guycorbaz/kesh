# Story 77-23 : Manuel d'administration, « Monitoring et logs » et « Conformité légale suisse » (#1507)

Status: done

*Fiche rédigée le 2026-12-09 (Opus 5.5), selon le gabarit des fiches 77-13 et 77-17, dans le worktree `kesh-77-23`, branche
`story/77-23-admin-monitoring-conformite` (partie de l'epic à `8d4f2b5d6`, `main` v0.25.1). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de
production, aucun changement d'API.** Aucune compilation ni aucun gate lancé pour écrire la fiche : les mesures sont celles de `scripts/langage-clair.py` (lecture
seule) et les preuves sont des lectures de code, citées avec leur ligne dans `77-23-inventaire-regles.md`. Clé de `sprint-status.yaml` :
`77-23-admin-monitoring-conformite`.*

## Story

En tant qu'administrateur qui exploite Kesh, je veux savoir où lire le journal du serveur, comment contrôler que Kesh vit, et ce que son journal dit du filtre d'adresse
du serveur MCP, afin de diagnostiquer sans outil que Kesh ne fournit pas.

En tant qu'administrateur et comptable, je veux que le manuel dise ce que Kesh fait pour la conformité légale suisse et ce qui reste à ma charge, sans garantie qu'il ne
peut pas tenir, afin de ne pas me reposer sur une promesse.

En tant que relecteur, je veux que chaque affirmation des deux chapitres soit prouvée au code ou retirée, afin que le manuel ne promette rien que Kesh ne tient pas.

## Périmètre exact

Deux chapitres du manuel d'administration, **entiers**, et eux seuls (A11 et A12 de l'epic) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Étiquettes à conserver |
|---|---|---|
| `monitoring-et-logs.tex` | 140 | `sec:mcp-journal-filtre` (cité par `installation.tex`, `le-serveur-mcp.tex`) |
| `conformite-legale-suisse.tex` | 102 | `sec:dunning-retention`, `sec:ecart-admis-reglement-groupe` (aucun renvoi extérieur aujourd'hui : on les garde, par prudence et pour la liste de la validation) |

Plus : l'annexe « Ce qui a changé, version par version » (`sec:evolutions-par-version`, seulement si une mention retirée tombe dans sa fenêtre, F9) ; **une ligne**
dans la note « chapitres réécrits » (tenue par la 77-16 au chapitre « À propos de ce manuel » ; la 77-23 y ajoute sa ligne, ou la note elle-même si la 77-16 n'est pas fusionnée) ;
`77-23-inventaire-regles.md`.

**Hors périmètre** : `securite.tex` (Epic 96 : **jamais modifié ici**, signalé seulement) ; la ligne des variables de journalisation (`sec:env-vars`, `sec:logs-fichier` : 77-18) ; le serveur MCP
(`sec:mcp-filtre` : 77-22) ; la sauvegarde et son test (77-20) ; les chapitres du manuel utilisateur, déjà réécrits ou à réécrire.

## Contexte relevé (à `8d4f2b5d6`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure|glossaire|structure <fichier> --lignes 1-9999`) :

  | Fichier | Phrases au-dessus du seuil | Plus longue | Paragraphes > 5 phrases | Termes à éviter | Erreurs de structure |
  |---|---|---|---|---|---|
  | `monitoring-et-logs.tex` | 14 | 74 mots (l. 38) | 0 | 0 | 11 |
  | `conformite-legale-suisse.tex` | 41 | 101 mots (l. 11) | 6 | 1 (« encaissement », l. 83) | 15 |

- **Structure actuelle** : monitoring, cinq `\subsection` dont trois sans partie ; conformité, sept `\subsection` et huit `\paragraph`, dont la **majeure partie du texte** (dès la ligne 55) porte la page
  *Administration* → *Facturation* (comptes de TVA, d'arrondi, de solde, plafond de règlement groupé), non la conformité.
- **Mentions de version et d'issue dans le corps** (recomptées le 2026-12-09, `grep -noE`) : monitoring, une de version (« Depuis la 0.16.0 », l. 16) ; conformité, **22** (20 de version, de `v0.2` à `0.20.0`, dont `0.19.1` à la ligne 77 ; 2 d'issue, `#386` et `#260`). Tout sort du corps (guide, point 13).
- **Bilan de l'inventaire** (recompté par script) : **112 lignes** : monitoring 43 (32 vraies, 3 doublons, 2 périmées, 2 fausses, 2 promesses non tenues, 2 règles omises) ;
  conformité 36 (18 vraies, 3 doublons, 1 périmée, 1 fausse, **13 promesses non tenues**) ; page *Facturation* 33 (31 vraies, 2 périmées : F11 et F20).

## Promesses et affirmations fausses trouvées (retirées sans issue)

| # | Texte | Pourquoi |
|---|---|---|
| P1 | « Kesh satisfait **intégralement** les exigences de l'Art. 957a CO » (C01) | aucun avis ; Bienvenue (R001) dit l'inverse : la conformité relève de l'utilisateur ou de son comptable |
| P2 | Conservation 10 ans « **garantie** par MariaDB » ; rappels « 10 ans » ; `sent_to` « base de licéité admise par la LPD » ; « preuve de recouvrement » ; support « garanti par `audit_log` + SHA-256 + CSV » (C11, C14, C17, C18, C20) | Kesh n'impose aucune durée ; un avis juridique ne s'écrit pas au manuel ; même retrait que la 77-13 (OE06) |
| P3 | « Conditions 1-4 satisfaites » (Art. 9), test de restauration « **obligatoire** » (Art. 10), « signature non obligatoire » (LSCSE), principe de régularité « instancié par les patterns » (C07, C08, C27 à C29) | affirmations de conformité ou de droit sans code |
| P4 | Renvoi à `_bmad-output/planning-artifacts/research-swiss-co-958f.md`, « à conserver dans votre archive », « §Verdict », « revue juridique CHF 1'000–3'000 » (C02, C35, C36) | le fichier n'existe que dans le dépôt de développement : un administrateur Docker ne l'a pas ; chiffre sans source |
| P5 | « Le healthcheck Docker redémarre automatiquement si la DB est injoignable » (M38) | **fausse** : `curl -f` marque `unhealthy`, rien ne redémarre (`docker-compose.yml:194-199`) |
| P6 | « Alerting recommandé » : cinq alertes Prometheus, dont `kesh_db_queries_total` (M41) | **promesse non tenue** : aucune métrique n'existe ; le chapitre le dit lui-même trois lignes plus haut |
| P7 | Exemple `logging: driver: loki`, service `kesh`, image `latest` ; ELK, Loki, Grafana « recommandé » (M34, M35) | service inexistant (`kesh-api`), greffon absent par défaut, `latest` contredit la 77-17 ; noms de tiers (guide, point 14) |
| P8 | Exemple de `/health` à trois champs (M37) | **périmé** : cinq champs (`smtpConfigured`), et une branche 503 (`routes/health.rs:42-63`) |
| P9 | « multi-monnaies prévu v0.2 » (C09) | périmée : la comptabilité multi-devises existe |

Ni issue ni ligne de dette : la règle du 2026-12-05 (une promesse fausse du manuel se retire dans la story qui la trouve).

## Décisions de la fiche (à confirmer par la validation)

- **F1 — Plan du chapitre « Monitoring et logs »** : quatre sections, trois parties chacune (le concept, comment faire, règles et limites).

  | # | Section | Contenu |
  |---|---|---|
  | M1 | Où lire le journal de Kesh | sortie standard et fichier ; commandes `docker compose logs` ; couleurs ; rotation et dossier (renvoi à `sec:logs-fichier` pour les variables) ; **règle omise** : `docker-compose.yml` ne borne pas le journal propre de Docker, `docker-compose.prod.yml` le borne (M42) |
  | M2 | Contrôler que Kesh fonctionne | `GET /health` (champs, 200 et 503), état `unhealthy` de Docker, **ce que Kesh n'expose pas** (aucune métrique), ce que Kesh montre pour la sauvegarde (renvoi) ; aucune recommandation d'outil, aucun nom de tiers |
  | M3 | Activer la trace du filtre d'adresse du serveur MCP (`sec:mcp-journal-filtre`) | niveaux `warn` et `debug`, directive `RUST_LOG=info,kesh_api::mcp::reseau=debug`, étapes pour l'ouvrir, vérifier et refermer, où lire, limites de la commande `grep` |
  | M4 | Lire une ligne de décision du filtre | exemple, tableau des onze champs, un tableau « ce que dit la ligne / ce que cela veut dire » (les neuf cas de lecture), ce que le journal ne contient jamais |

  M3 et M4 sont deux concepts (régler la trace, lire la ligne) : la section unique d'aujourd'hui les mêle (`monitoring-et-logs.tex:14-89`). Les règles de fond du filtre (défense en
  profondeur, mandataire déclaré) **restent à `sec:mcp-filtre`** (77-22) : M4 y renvoie (M22).
- **F2 — Plan du chapitre « Conformité légale suisse »** : neuf sections ; le chapitre dit **ce que Kesh fait réellement**, et renvoie pour le détail.

  | # | Section | Contenu |
  |---|---|---|
  | C1 | Ce que Kesh fait, ce qui reste à vous | aucune garantie de conformité ; l'arrêté des comptes, la signature, la conservation, le test de restauration, le contrôle par un professionnel sont à vous ; Kesh ne signe pas ses exports (C30) ; renvoi textuel : manuel utilisateur, chapitre Bienvenue (R001) |
  | C2 | Ce que Kesh protège dans les écritures | un tableau « Kesh fait / où le lire » : refus d'une écriture déséquilibrée, modification tracée, clôture, verrou de période, contre-passation, journal d'audit ; **variante simple** : le Comptable et l'Administrateur peuvent modifier ou supprimer une écriture (`lib.rs:692-694`) et repasser une facture, client ou fournisseur, en brouillon (`lib.rs:804, 888`) ; **seul l'Administrateur supprime un brouillon de facture** (`lib.rs:383-385`, `facturation.tex:1127-1141`) ; dans les limites dites au manuel utilisateur (chapitres *Écritures comptables* et *Facturation*, nommés en toutes lettres) ; chaque geste laisse une trace au journal d'audit avec l'état d'avant. **Aucune borne recopiée** (C03 à C06, C11, C26) |
  | C3 | Conserver les livres | Kesh ne supprime **jamais de lui-même** une écriture, une facture ni une entrée d'audit (seuls les gestes de C2, la restauration et la réinitialisation de démonstration le font) ; la conservation tient à la base, à la sauvegarde et au dossier des pièces, **à votre charge** ; un import bancaire sans rapprochement se supprime et laisse `bank_import.deleted` (C12) ; l'export (renvoi) |
  | C4 | L'historique des rappels (`sec:dunning-retention`) | ce qui est gardé (texte, frais, destinataire, date, voie), où il est exporté et sauvegardé, dévalidation refusée, l'avoir comme voie (C16, C19, C21) |
  | C5 | La TVA et les comptes désignés | trois comptes de TVA ; débiteurs et créanciers ; la règle commune (actif, bon type, imputable) ; les refus ; le message qui ne nomme que le premier champ ; **Kesh n'écrit rien sur le compte *Décompte TVA* (le virement à ce compte se fait à la main)** ; les comptes de TVA ne sont jamais désignés d'office, **hors données de démonstration** (`kesh-seed/src/lib.rs:426`) ; refus d'un compte en devise ou de différence de change ; **un compte lié à un compte bancaire est refusé comme compte débiteurs ou créanciers** (F32, garde) ; l'avoir ignore type et imputabilité mais refuse un compte archivé ; limites de la TVA, alignées sur Bienvenue (F01 à F11, F17, F18, F32, C31 à C34) |
  | C6 | Le compte de différences d'arrondi | renvoi textuel (manuel utilisateur, chapitre Facturation) pour l'arrondi ; ici : le compte, son type, son refus, la consigne de garder l'ancien compte actif (F12 à F15) |
  | C7 | Les comptes du solde du reste | trois natures, comptes de charge ou de produit, plans livrés, plan des associations sans escompte, refus si le compte est celui des débiteurs (F19 à F23) |
  | C8 | L'écart admis pour un règlement de plusieurs factures (`sec:ecart-admis-reglement-groupe`) | défaut 5.00, bornes 0 à 100.00, effet à 0, lecture au geste, administrateur seul, audit ; le compte d'écart est choisi par l'utilisateur au règlement ; **`1.250` refusé** (écrire `1.25`) ; le cas rare des quatre décimales en une phrase (F28 à F31) |
  | C9 | Le montant minimum d'une facture | renvoi textuel pour la règle (manuel utilisateur, chapitre Facturation) ; **borne omise** : le seuil est positif, au centime, et ne dépasse pas 1'000'000'000 (`limits.rs:13-14`, F25) |

  **Ce qui sort, avec un renvoi textuel court partout où le manuel utilisateur porte la règle** : l'arrondi à 5 centimes, le montant minimum, le règlement qui solde, le plafond d'un règlement manuel, l'archivage d'un compte désigné (doublons des chapitres
  utilisateur : F12, F16, F24 à F27, C22 à C25) ; la consigne de montée « après la 0.13.0 / la 0.17.7 » (F11).
- **F3 — Aucune citation de loi ne reste** (décision proposée, Q2). Le texte exact d'un article n'a pu être contrôlé : `fedlex.admin.ch` rend une page vide à une lecture web (application
  JavaScript ; deux lectures, 2026-12-09). Une citation qu'on ne peut relire est une promesse en puissance, et la correspondance « alinéa → fonction de Kesh » du chapitre actuel
  (al. 3 « pièce papier ou électronique », al. 4 « monnaie », al. 5 « langues ») n'est établie par aucun code. Le chapitre dit ce que Kesh fait ; la loi, le comptable la lit. **Aucune
  mention** de CO, OLICo, LSCSE, LTVA, LPD dans le corps. *Reste à la 77-25 et aux autres stories* : le glossaire et les liens de `administration/annexes.tex:50-65`, les mentions dispersées
  (liste en *Recoupements*).
- **F4 — Les comptes désignés se vérifient aux plans livrés** : les dix numéros cités (2200, 1171, 2206, 1170, 2000, 1100, 6940, 3800, 6900, 3805) existent dans les trois plans
  (`kesh-core/assets/charts/*.json`). La garde G4 ne lit que le manuel utilisateur : une sonde de la story (T6) le prouve pour le manuel d'administration, sans modifier la garde.
- **F5 — Noms de tiers** : le chapitre ne nomme ni outil de supervision ni collecteur ni produit de fédération. Il nomme Docker, Compose et le proxy déjà admis par la 77-17 (décision de Guy du 2026-12-08).
- **F6 — Un compte désigné non imputable ou retypé** : la règle s'écrit **une fois**, en C5 (c), au tableau `keshrefus` (guide, point 15) : refus, raison, remède. Chaque réglage
  y a sa ligne, sans « idem » ; le motif d'un refus de TVA n'est pas celui d'un refus de créanciers.
- **F7 — Les messages cités** se lisent au code et au catalogue fr-CH (`messages.ftl`), mot pour mot ; ceux de la route des réglages sont en français en dur
  (`company_invoice_settings.rs:220-231, 264-269`). L'étape 0 relève aussi le libellé exact des champs de l'écran *Facturation* (`messages.ftl`, clés `invoices-settings-*`).
- **F8 — `/health`** : la règle écrit les cinq champs et les deux statuts, et dit que le conteneur Docker se déclare `unhealthy`, **sans redémarrage**. Si l'administrateur veut qu'un
  conteneur `unhealthy` soit relancé, c'est à lui de le mettre en place ; le manuel n'en recommande aucun moyen (aucun n'est éprouvé).
- **F9 — Annexe** : la fenêtre de l'annexe (quinze dernières versions) se lit à l'étape 0. Une mention retirée dont la version s'y trouve reçoit une entrée (candidates : 0.17.7,
  0.18.0, 0.19.0, 0.19.1, 0.20.0) ; les mentions plus anciennes (`v0.2` à `0.17.0`) sortent sans entrée.
- **F10 — Marqueurs** : une règle possédée porte `% R###`. Plages distinctes pour ne pas confondre les deux chapitres : `R001` et suivants pour le monitoring, `R201` et suivants pour la conformité ; une règle de renvoi n'a pas de marqueur. `structure` compte les marqueurs ; ils égalent les lignes « garde » possédées de l'inventaire.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-22** (A9 Sécurité, A10 MCP) ; **Epic 96** (touche `securite.tex`) | doublons : journal d'audit et ses exclusions (`securite.tex:100-112`), « Conformité OLICo Art. 9 » et ses deux réserves (`:115-160`), QES (`:158`), filtre d'adresse (`le-serveur-mcp.tex:37, 125`) ; la section citée à C06 n'a pas d'étiquette | **ne pas modifier `securite.tex`** ; la 77-23 renvoie à `sec:conformite-audit` et `sec:mcp-filtre` ; la fiche de la 77-22 reçoit la liste des mentions de loi de `securite.tex` |
| **77-18** (A5 Configuration) | `configuration.tex:306-307` redit « pas de Prometheus ni Sentry en v0.x » et « le monitoring se fait via /health » ; `sec:logs-fichier` possède les variables de journalisation | M2 possède la règle ; la 77-18 renvoie à M2 ; M1 renvoie à `sec:logs-fichier` |
| **77-20** (A7), **77-24** (A13, A14), **77-16** (A1, A2), **77-25** (annexes) | mentions de loi : `sauvegarde-et-restauration.tex:10, 22, 66, 126-128, 717, 723` ; `maintenance.tex:36-38` ; `depannage.tex:95` ; `a-propos-de-ce-manuel.tex:14` ; `presentation-de-kesh.tex:25-26` ; `administration/annexes.tex:50-52, 64-65` ; `utilisateur/annexes.tex:36` | noté dans la fiche de chacune, **non corrigé ici** (`grep -rnE "OLICo|LSCSE|957a|958f|CO Art" docs/manual/fr`) ; les renvois à `sec:test-restauration` se gardent |
| Chapitres utilisateur déjà réécrits | `facturation.tex:477, 1113` cite « CO art. 957a » ; `comptes-bancaires.tex:106`, `exercices-comptables.tex:70`, `ecritures-comptables.tex:133, 242`, `factures-fournisseurs-et-paiements.tex:315, 579`, `rapports-comptables.tex:630` citent le CO | hors périmètre : relevé pour l'orchestrateur (F3 : une décision de fond, Q2) ; `facturation.tex:998` dit « la preuve du recouvrement » (C17) |
| **Epics 81 à 88** (TVA, un contributeur) | comptes TVA, décompte, format AFC, arrondi de la TVA : C5, C6, F01 à F11, C31 à C34 | la 77-23 écrit l'état de `main` ; ces epics reçoivent C5 **dans sa forme nouvelle** à leur entrée ; la phrase de limites de la TVA s'aligne sur Bienvenue (Q3). Lire à l'étape 0 les kickoffs 81 à 88 (absents de cette branche) |
| **Epics 94 à 98** | 96-1 (#1844, lot de règlement et arrondi) : F26 ; 98 (écrans hors TVA) et 91 (menus) : le chemin *Administration* → *Facturation* et les libellés des champs ; 94, 95, 97 : fichiers d'epic absents de cette branche | à l'étape 0, relire `sprint-status.yaml` et les fichiers d'epic de `main` ; si un chemin de menu ou un libellé change, la règle suit le catalogue fr-CH, jamais la fiche |
| **77-9 / 77-11** (factures fournisseurs, réconciliation) | doublons F26, F27, F29 | renvois seulement |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à l'inventaire, avec son fichier et sa ligne ; le nombre de marqueurs `% R###` égale celui des lignes « garde » possédées (`structure`). Les neuf
  promesses P1 à P9 n'existent plus : `grep -niE "intégralement|garanti|obligatoire|licéité|preuve|Prometheus|Alerting|loki|ELK|Grafana|recommand" ` sur les deux chapitres ne rend que des usages justifiés par écrit.
- **AC2 — Aucune loi citée.** `grep -nE "Art\.|art\.|CO |OLICo|LSCSE|LTVA|LPD|958f|957a" ` sur les deux chapitres : zéro (F3). Le chapitre dit « ce que Kesh fait » et « ce qui reste à vous » (C1, C3).
- **AC3 — Les trois parties, le langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter ; `structure` :
  aucune partie manquante, aucun `\subsubsection` ni `\paragraph`. Mesures avant et après au Dev Agent Record.
- **AC4 — Aucune version, aucune issue.** `grep -nE "[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}|\\\\#"` : seulement des adresses IP, des exemples d'adresse et la date d'un exemple de journal. Une entrée d'annexe pour toute mention dans la fenêtre (F9).
- **AC5 — Toute règle visible s'écrit.** Chaque refus (compte non imputable, mal typé, archivé ; arrondi sans compte ; solde du reste refusé ; écart au-delà du plafond ; dévalidation d'une facture relancée), chaque
  borne (plafond de 0 à 100.00 au centime ; seuil minimum au plus égal au plafond d'un prix unitaire, borne omise aujourd'hui, F25) et chaque effet visible (200 et 503, `unhealthy`, niveau des lignes de décision) est en
  partie (c), en liste ou en tableau `keshrefus`.
- **AC6 — Les faits du journal.** Le tableau des champs égale `reseau.rs:209-221` (onze champs, même ordre) ; l'exemple de ligne a ses champs dans cet ordre ; `/health` a cinq champs ; aucune règle de M4 ne
  contredit `reseau.rs:67-92` (relecture ligne à ligne au Dev Agent Record).
- **AC7 — Les étiquettes.** `sec:mcp-journal-filtre`, `sec:dunning-retention` et `sec:ecart-admis-reglement-groupe` résolvent ; aucune étiquette du manuel ne casse (compilation, F1/F2). **Aucun `\ref` ne vise une étiquette du manuel utilisateur** (les PDF sont séparés) : on écrit « manuel utilisateur, chapitre … ».
- **AC8 — Pas de doublon.** Chaque règle écrite ailleurs (F12, F16, F24 à F27 ; C03 à C06, C26 ; M22, M36) est un renvoi ; `grep -c` sur la valeur le prouve (`5.00`, `2200`, `kesh.*.log`, `smtpConfigured`).
- **AC9 — Les gardes.** `textes_coherents` vert : **G18** (`MULTI_SOCIETE_ASSUME` exige une fois, dans `monitoring-et-logs.tex`, le fragment « Avec plusieurs sociétés activées, chaque requête écrit », gardé mot pour mot en M4 ; aucune autre tournure de `MULTI_SOCIETE` n'est écrite), G19, G2, G4/G5/G20, G25, G26 (noms de tiers), G29 (liste fermée : aucun chapitre ajouté ou retiré) ; `audit_route_registry` (le manuel dit son compte, dans `securite.tex`,
  non touché) ; `configuration_transmise` (G14 à G16, borne Synology : le mot « Hyper Backup » ne s'ajoute pas).
- **AC10 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt (copie de travail), sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC11 — Le manuel, PDF compris.** Le manuel d'administration, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne contredit plus le code sur P5, P6, P8 ; aucun autre chapitre ne dit « redémarrage automatique » du
  conteneur ni « Prometheus » (`configuration.tex:306` est noté pour la 77-18).
- **AC12 — La note.** La note « chapitres réécrits » liste les deux chapitres.
- **AC13 — Pas d'E2E.** Story de documentation : ni E2E ni gate complet ; les gardes de texte et la compilation seulement.

## Tâches

- [x] **Étape 0** (épreuves sur installation jetable non jouées : voir Dev Agent Record) : relire l'inventaire contre le code à la tête de la branche ; relire les dix lignes relevées le 2026-12-09 (F09, F10, F14, F20, F22, F23, F26, F27, F29, F32) ; lire les kickoffs des Epics 81 à 88 et 94 à 98 de `main` ;
  relever le libellé exact des champs de l'écran *Facturation* dans `messages.ftl` ; fixer la fenêtre de l'annexe (F9) ; **épreuves sur une installation jetable** : `GET /health` (200, puis 503 base arrêtée), `docker compose ps`
  (`unhealthy`), `RUST_LOG=info,kesh_api::mcp::reseau=debug` (une ligne `DEBUG` après un `curl` vers `/mcp`, puis retour à `info`), le motif `./log/kesh.*.log`.
- [x] T1 — Réécrire `monitoring-et-logs.tex` (M1 à M4), une section à la fois ; `\keshdebuttroisparties` en tête, `\keshfintroisparties` en queue ; mesurer ; commit.
- [x] T2 — Réécrire `conformite-legale-suisse.tex`, C1 à C4 ; commit.
- [x] T3 — C5 à C8 ; commit.
- [x] T4 — La note « chapitres réécrits », l'annexe si F9, l'inventaire final (marqueurs, décomptes recomptés) ; commit.
- [x] T5 — **Manuel** : relever dans les autres chapitres les règles redites que M2, C3 et C5 possèdent désormais, et les mentions de loi (tableau *Recoupements*), pour les fiches des 77-16, 77-18, 77-20, 77-22, 77-24 et 77-25 ;
  aucune modification de leur texte (`securite.tex` compris) ; commit.
- [x] T6 — Gardes ciblées, sonde des comptes (F4), compilation, mesure après, relecture du PDF aplati (AC11). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, passage par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise) | binary(audit_route_registry)'` ;
`make -C docs/manual admin user` sur une copie de travail ; au dernier commit, le même gate ciblé vert sur la tête. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné. Revue : `bmad-code-review`, règle
d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel d'administration **PDF compris**, aplati avant de greper. Prompt de la validation P1 :
`77-23-validate-prompt-p1.md`.

## Angles morts assumés

- **Les quatre décimales du plafond de règlement groupé** (F31) : cas rare qui ne fausse ni les comptes ni les données (CLAUDE.md, 2026-12-04) ; une phrase, pas de recette en trois étapes.
- **L'écart informatif de la TVA** (C33) : borné aux lignes de ventes de la période ; son exactitude comptable n'est pas jugée ici.
- **Les renvois à l'Epic 96** : la fiche ne lit pas son contenu (fichier absent de la branche) ; elle ne touche pas `securite.tex`.
- **Citations de loi des autres chapitres** (tableau *Recoupements*) : décision de fond, à trancher (Q2) avant qu'une autre story ne les réécrive.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration : les chapitres « Monitoring et logs » et « Conformité légale suisse » sont réécrits en langage clair, section par section.
- Le chapitre de conformité ne garantit plus la conformité de Kesh et ne cite plus d'article de loi : il dit ce que Kesh fait et ce qui reste à la charge de l'administrateur ou de son comptable.
- Le chapitre de supervision ne promet plus de redémarrage automatique ni d'alertes de métriques : Kesh n'expose aucune métrique ; l'exemple de `/health` est corrigé.
- Les exemples de collecteurs de journaux sont retirés.

## Questions pour le Project Lead (aucune ne bloque la rédaction ; la fiche avance sur la réponse par défaut)

- **Q1 — Le chapitre « Conformité légale suisse » porte la page *Facturation* (C5 à C8).** *Défaut* : titre et fichier inchangés (la liste des chapitres est fermée, G29 ; la 77-18 écrit en parallèle) ; le chapitre dit en tête
  que sa seconde moitié règle les comptes que la conformité suppose. Variante : retitrer le chapitre « Conformité légale et comptes de facturation ».
- **Q2 — Aucune citation de loi dans le manuel d'administration** (F3). *Défaut* : retirées des deux chapitres, relevées pour les autres. Variante : garder le nom des lois sans article ; elle exige de relire les textes, que `fedlex.admin.ch` ne livre pas à une lecture web.
- **Q3 — La TVA.** Bienvenue dit « la TVA n'est pas encore complète : une entreprise assujettie ne peut pas tenir ses livres », le chapitre actuel dit « Kesh comptabilise la TVA suisse ». *Défaut* : C5 reprend la phrase de Bienvenue et
  décrit ce qui existe (comptes, décompte, écart informatif), sans qualificatif ; Epics 81 à 88 la réécrivent à leur entrée.
- **Q4 — Aucun outil de supervision recommandé** (F5, F8). *Défaut* : aucun. Variante : un exemple de sonde sans nom de produit, éprouvé sur l'installation jetable à l'étape 0.

## Dev Notes

### Modules touchés (règle de splitting)

Aucun module de production. Fichiers : `monitoring-et-logs.tex`, `conformite-legale-suisse.tex`, la note de `a-propos-de-ce-manuel.tex` (une ligne), `utilisateur/annexes.tex` (l'annexe, si F9), `77-23-inventaire-regles.md`. **Treize sections pour
deux chapitres** : si la validation recycle ses défauts (N+1 de sévérité égale), signaler et scinder au chapitre : 77-23a (monitoring) et 77-23b (conformité, la plus lourde : C5 à C8 d'abord).

### Ce qui doit rester vrai

- Les trois étiquettes du périmètre ; `docs/manual/chapitres.txt` et les `\input` de `admin-manual.tex` inchangés (G29).
- Aucun numéro d'issue, aucune mention de version dans le corps ; aucune citation de loi (F3).
- `securite.tex` n'est pas modifié.

### Références

`docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, `utilisateur/facturation.tex` (modèle), `77-17-admin-prerequis-installation.md` et `77-13-analytique-exports.md` (fiches modèles), `crates/kesh-api/src/{logging.rs,routes/health.rs,mcp/reseau.rs,mcp/transport.rs,routes/company_invoice_settings.rs}`, `docker-compose.yml`, `docker-compose.prod.yml`, `.env.example`, `crates/kesh-report/src/vat_report.rs`.

## Change Log

- 2026-12-09 : fiche rédigée (Opus 5.5), inventaire de 112 lignes (43 + 36 + 33). Les articles de loi n'ont pas pu être relus (Fedlex vide à une lecture web) : F3 propose de les retirer. Validation non commencée.
- 2026-12-09 : validation P1 (Opus, `29a87c869`) 0/0/5/6, remédiée en un lot (Opus 5.5). MEDIUM : M1 (compte *Décompte TVA* employé par aucune écriture, #397 : C5 le dit), M2 (F32 est une garde, non un doublon), M3 (aucun `\ref` vers le manuel utilisateur ; `sec:rapports` n'existe pas), M4 (G18 : fragment de M4 gardé, AC9), M5 (la suppression d'une écriture et d'un brouillon existe : C2, C3 et C11 corrigés). LOW : L1 à L6 appliqués (formule d'Onboarding, refus devise et change, `1.250` et borne du seuil en C9, renvois textuels, 22 mentions dont 0.19.1, titre de C1). Dix lignes de l'inventaire relevées au code ; F20 devient inexacte (désignation à l'assistant, non à la création de société) ; C03 à C05, C15, C19, C23, C30 et M33 rouvertes et relues (C19 : `company_dunning_settings` figure à `backup.rs:122`). Q1 à Q4 retenues. Passe ciblée P2 (Sonnet) : `77-23-validate-prompt-p2.md`.
- 2026-12-09 : validation P2 ciblée (Sonnet, `fe7a56f03`) 0/0/1/1, remédiée (Opus 5.5). MEDIUM M1 (défaut né du correctif de la P1 : C2 recopiait des bornes nombreuses) : variante simple de la règle des cas rares, C2 ne dit que les rôles (Comptable et Administrateur : `lib.rs:692-694`, dévalidation Comptable+ `lib.rs:794`), le renvoi textuel aux chapitres et la trace ; les limites sont relues dans les deux chapitres visés (`ecritures-comptables.tex:75-130` : exercice, verrou, lettrage, pièce, contre-passation ; `facturation.tex:1147-1180` : règlement, avoir, rappels, envoi, rapprochement, exercice, verrou) : **aucune limite ne manque**, rien à noter pour les 77-6 ou Facturation. LOW L1 : « hors données de démonstration » (C5). Passe ciblée P3 (Haiku) : `77-23-validate-prompt-p3.md`.
- 2026-12-09 : validation P3 ciblée (Haiku, `ed5c2fc00`) 0/0/0/3, validation terminée. LOW corrigés : C30 (preuve égale à la sortie réelle du `grep`, fragment dupliqué retiré), C2 (routes `lib.rs:804, 888` au lieu de commentaires) et C2 ajoute la suppression d'un brouillon de facture (Administrateur seul), pour que C3 reste vraie. Statut `ready-for-dev`. Tendance des findings par passe : P1 0/0/5/6 (Opus), P2 0/0/1/1 (Sonnet), P3 0/0/0/3 (Haiku).
- 2026-12-09 : développement (Sonnet 5.5). Deux chapitres réécrits en trois parties : `monitoring-et-logs.tex` (4 sections, 54 marqueurs R001-R054), `conformite-legale-suisse.tex` (9 sections, 59 marqueurs R201-R259) ; note des chapitres réécrits ; annexe de l'utilisateur : entrées 0.17.7, 0.18.0, 0.19.0 et 0.20.0 (mentions retirées du corps). Statut `review`.
- 2026-12-09 — **Revue P2 ciblée** (Sonnet, sur `d8a074003`) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, boucle terminée. Les deux LOW sont des angles morts assumés : les libellés des comptes omettent le suffixe « (Actif) » ou « (Passif) » de l'écran ; un compte créanciers absent du corps d'une requête de l'API est gardé sans contrôle de type, ce que l'écran, qui l'envoie toujours, ne permet pas. Restent les trois binaires de test en file sur la station.
- 2026-12-09 — 93 tests ciblés verts (`textes_coherents`, `configuration_transmise`, `audit_route_registry`). Les quatre chapitres des 77-16 et 77-23 réunis se compilent sans référence indéfinie. Le gate complet est celui de la CI de la PR commune. Statut `done`.

## Dev Agent Record

### Agent
Sonnet 5.5 (développement, 2026-12-09), sur la branche `story/77-23-admin-monitoring-conformite`.

### Ce qui a été fait
- `monitoring-et-logs.tex` : M1 (journal, fichier, bornes du journal de Docker), M2 (`/health`, `unhealthy` sans redémarrage, aucune métrique), M3 (activer la trace du filtre MCP, `sec:mcp-journal-filtre`), M4 (lire la ligne : tableau des onze champs de `reseau.rs:209-221`, cas de lecture ; fragment G18 gardé mot pour mot).
- `conformite-legale-suisse.tex` : C1 à C9 selon la fiche, sans citation de loi (F3), sans version ni numéro d'issue ; le tableau `keshrefus` porte les cinq refus de désignation (R220-R224) ; étiquettes `sec:dunning-retention` et `sec:ecart-admis-reglement-groupe` conservées.
- `a-propos-de-ce-manuel.tex` : ligne courte dans la note des chapitres réécrits (la 77-16 ajoute la sienne : la fusion garde les deux).
- `utilisateur/annexes.tex` : quatre entrées (0.17.7, 0.18.0, 0.19.0, 0.20.0) pour les mentions de version retirées ; 0.19.1 y figurait déjà ; 0.13.x et antérieures sortent sans entrée (hors fenêtre).
- Inventaire : section de correspondance règle -> marqueur.

### Mesures (`scripts/langage-clair.py`, `--lignes 1-999`)
- Avant (fiche) : monitoring, 14 phrases au-dessus du seuil, plus longue 74 mots ; conformité, 41 phrases au-dessus, plus longue 101 mots, 6 paragraphes de plus de 5 phrases, 1 terme à éviter.
- Après : monitoring 142 phrases, plus longue 22 mots, 0 au-dessus du seuil, 0 paragraphe > 5 phrases, 0 terme à éviter ; conformité 155 phrases, plus longue 23 mots, 0 au-dessus, 0 paragraphe > 5 phrases, 0 terme à éviter. `structure` : 0 erreur (4 et 9 sous-sections).

### Contrôles
- AC2 : `grep` des lois, zéro (un faux positif : « écart. » correspond à `art\.`). AC4 : seulement des adresses IP et la date de l'exemple. AC1 : le seul « garanti » est « ne garantit aucune conformité ». G18 : le fragment figure une fois, aucune autre tournure.
- F4 : les dix numéros de comptes (2200, 1171, 2206, 1170, 2000, 1100, 6940, 3800, 6900, 3805) figurent une fois dans chacun des trois plans de `kesh-core/assets/charts/`.
- Compilation du manuel d'administration, hors du dépôt (copie sous `kesh-gate-logs/s77-23/`), trois passes `xelatex` : aucune référence indéfinie ; 171 `Overfull` contre 180 sur `main` (aucun de plus). Pages rendues relues en image et en texte aplati : un tableau débordait après l'intertitre en ligne (corrigé par une phrase d'introduction avant chaque tableau).
- `textes_coherents` (`cargo nextest run -p kesh-api -E 'binary(textes_coherents)'`, file de la station, tête `0c55d5c5f`) : 44 tests, 44 réussis (G18, G19, G26, G29 compris). `configuration_transmise` et `audit_route_registry` n'ont pas tourné : gate ciblé au seul binaire `textes_coherents` ; ils tournent à la revue.

### Non exercé
- Les épreuves sur installation jetable de l'étape 0 (`/health` 200 puis 503, `unhealthy`, ligne `DEBUG` du filtre) n'ont pas été jouées : aucune installation Docker n'a été montée. Les règles s'appuient sur la lecture du code (`health.rs`, `logging.rs`, `reseau.rs`, compose) citée à l'inventaire.
- Les kickoffs des Epics 81 à 88 et 94 à 98 sont absents de cette branche : C5 écrit l'état de `main`.
- Manuel utilisateur PDF et autres langues : hors périmètre.

### Relevé pour les autres fiches (T5, rien modifié)
Voir le tableau *Recoupements* : mentions de loi (`grep -rnE "OLICo|LSCSE|957a|958f|CO Art" docs/manual/fr`), `configuration.tex:306-307` (Prometheus, `/health`), `securite.tex` (Epic 96).
- 2026-12-09 : revue de code P1 (Opus, `6d2f0b228`) 0/0/2/8, remédiée en un lot (Sonnet 5.5) après relecture des prémisses au code : M1 (R214 : le journal d'audit survit à l'import d'une sauvegarde, `backup.rs:909`), M2 (R050), L1 à L8 (R223, R241, R233, libellés d'écran, R247, rôle Administrateur et F17/F32/F16, cinq précisions, en-têtes de tableaux alignés). Relu en plus : numéros de comptes des plans (R244 corrigé), trace de suppression d'un import (R213 complété). Grep du symptôme M1 sur les manuels : `securite.tex:139`, `onboarding.tex:79` et `premier-demarrage.tex:469` concordent. Contrôles : `langage-clair.py` (plus longue 24 et 24 mots, 0 au-dessus du seuil), compilation hors dépôt (0 référence indéfinie, 171 Overfull), pages relues. Gate ciblé `binary(textes_coherents) | binary(configuration_transmise) | binary(audit_route_registry)` (crate `kesh-api`) en file, journal `kesh-gate-logs/s77-23/gate-p1-remediation.log`. Passe ciblée suivante : `77-23-review-prompt-p2-ciblee.md` (Sonnet).
