# Story 77-18 : Manuel d'administration, « Configuration » en langage clair

Status: review

*Fiche rédigée le 2026-12-09 (Sonnet 5.5), selon le gabarit des fiches 77-17 et 77-23, dans le worktree `kesh-77-18`, branche `story/77-18-admin-configuration` (partie de `origin/main` à
`60e5e665a`). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.** Aucune compilation ni aucun gate lancé pour écrire la fiche : les mesures sont celles de
`scripts/langage-clair.py` (lecture seule) et les preuves sont des lectures de code, citées avec leur ligne dans `77-18-inventaire-regles.md`. Clé de `sprint-status.yaml` : `77-18-admin-configuration`.*

## Story

En tant qu'administrateur qui installe Kesh, je veux savoir quelles variables poser, lesquelles sont obligatoires, et pourquoi Kesh refuse de démarrer, afin de corriger ma configuration sans lire le code.

En tant qu'administrateur d'une installation en service, je veux trouver, pour chaque réglage rare (journal, dossiers, e-mails, documents à traiter, PayPal, Stripe), sa valeur par défaut, ses bornes et ce qui se passe hors borne.

En tant que relecteur, je veux que chaque variable du programme figure au chapitre avec sa vraie règle, et que chaque affirmation soit prouvée au code ou retirée.

## Périmètre exact

Un chapitre du manuel d'administration, **entier**, et lui seul (A5 de l'epic) :

| Fichier (`docs/manual/fr/chapitres/administration/`) | Lignes | Étiquettes à conserver |
|---|---|---|
| `configuration.tex` | 557 | `sec:configuration`, `sec:env-vars` (citée par `installation.tex:101`, `annexes.tex:6`), `sec:inbox-import`, `sec:logs-fichier` (citée par `monitoring-et-logs.tex:35, 139`), `sec:init-db-manuelle` (citée par `installation`, `sauvegarde-et-restauration`, `mise-a-jour`), `sec:paypal-api` et `sec:stripe-api` (citées par `prerequis-systeme`, `securite`, `mise-a-jour`) |

Plus : la note « chapitres réécrits » de `a-propos-de-ce-manuel.tex` (une ligne) ; l'annexe `sec:evolutions-par-version` si une mention retirée tombe dans sa fenêtre (F9) ; **une étiquette** à ajouter à la section « Où lire le journal de Kesh » de `monitoring-et-logs.tex` (une ligne, hors chapitre, à déclarer : F6).

**Hors périmètre** : la création de l'administrateur à l'écran `/setup`, le SMTP côté écran et les modèles d'e-mail (77-19) ; la sauvegarde (77-20, 77-21) ; la sécurité (77-22, Epic 96 intouchable) ; **la sécurité de l'installation (premier administrateur, port publié) : décision en attente du Project Lead, la fiche n'ouvre pas le sujet et ne propose aucun changement du compose**.

## Contexte relevé (à `60e5e665a`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure docs/manual/fr/chapitres/administration/configuration.tex --lignes 1-999`) : 558 lignes, 442 phrases, 55 phrases au-dessus du seuil (la plus longue : 81 mots, ligne 262), trois paragraphes de plus de cinq phrases.
- **Variables** : 50 lues par le binaire (R900 à R949), dont **aucune ne manque au manuel**, deux y sont fausses (R904 `KESH_LOCALES_DIR`, R906 `KESH_ADMIN_USERNAME`) et douze incomplètes ; neuf appartiennent au compose seul ou aux tests (R950 à R958). Recomptées par l'inventaire.
- **Règles** : 153 règles hors variables (R960 à R1112), ventilées à la section E de l'inventaire, qui fait foi (104 vraies, 28 manquantes, 10 doublons, 1 renvoi mort, 4 promesses non tenues ou non éprouvées, 2 fausses, 2 angles morts, 1 périmée, 1 numéro d'issue).
- **Gardes de configuration** : `configuration_transmise.rs` exige que tout jeton `KESH_…` du manuel nomme une variable connue ; une variable renommée ou inventée casse la CI.

## Faussetés et promesses retirées (sans issue, CLAUDE.md du 2026-12-05)

| # | Texte actuel | Pourquoi | Sort |
|---|---|---|---|
| P1 | « Une valeur hors borne ou invalide déclenche un warning et retombe sur le défaut » (R971) | Faux pour `KESH_COOKIE_SECURE`, `KESH_TEST_MODE`, `KESH_SMTP_TLS`, `KESH_FEATURE_FORGOT_PASSWORD`, les variables PayPal et Stripe, `KESH_ADMIN_PASSWORD`, `KESH_JWT_SECRET` : ces valeurs **refusent le démarrage** (`config.rs:696-737, 896-904, 1101-1106, 1162-1164`) | tableau de S3 : « avertit » contre « refuse » |
| P2 | `KESH_LOCALES_DIR` : « défaut embarqué » (R904) | aucun repli embarqué ; défaut `crates/kesh-i18n/locales` s'il existe, sinon `locales` ; échec de chargement : arrêt (`main.rs:334-358`) | corrige, S17 |
| P3 | `KESH_ADMIN_USERNAME` : « défaut vide » (R906) | les deux compose posent `admin` ; sans mot de passe, aucun compte n'est créé (`docker-compose.yml:74-75`, `bootstrap.rs:96-104`) | corrige, S5 |
| P4 | « Une langue et timezone par défaut » de la société (R1094) | `Company` n'a aucun fuseau horaire | retire |
| P5 | « Toutes les requêtes SQL sont filtrées par `company_id`… en aucun cas » (R1095) | garantie universelle sans preuve ; doublon du manuel utilisateur | retire, renvoi |
| P6 | « Paramètres recommandés » de MariaDB (tampons, journal des requêtes lentes, binlog…) (R1090) | non éprouvés pour les réglages de performance, le journal lent et le binlog. **Le mode SQL strict vient du serveur** : `create_pool` (`pool.rs:31-50`) n'a aucun appelant de production (#669), `main.rs:111` n'a pas d'`after_connect` | retire les réglages de performance, le journal lent et le binlog ; garde le mode strict de MariaDB (actif par défaut), l'isolation par défaut (REPEATABLE READ, dont le code dépend) et `utf8mb4` (Q1) |
| P7 | Mesures « 0,1 s par page scannée… 0,4 s » (R1097) | aucune preuve au dépôt | retire les chiffres |
| P8 | Encadrés PayPal et Stripe « À vérifier… non confirmé par Kesh », « l'hôte réel a répondu » (R1072) | non vérifiables | une phrase : Kesh ne connaît pas les écrans du fournisseur |
| P9 | « Monitoring » : pas de Prometheus ni de Sentry (R1096) | doublon de la 77-23 | retire, renvoi |

## Décisions de la fiche (à confirmer par la validation)

- **F1. Plan : dix-sept sections, l'essentiel d'abord**, un concept chacune, gabarit en trois parties (`\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`, `\keshdebuttroisparties` / `\keshfintroisparties`) :
  S1 *Lire et poser la configuration* (`sec:env-vars` : `.env`, compose, `docker compose up -d`, valeurs vides, `$`, `.env` lu hors Docker) ; S2 *Les deux variables obligatoires* (`DATABASE_URL`, `KESH_JWT_SECRET`, les `MARIADB_*`, mot de passe en hexadécimal) ; S3 *Quand Kesh refuse de démarrer* (tableau `keshrefus`, messages exacts, lecture de `docker compose logs`) ; S4 *Réseau, port, langue et cookies* ; S5 *Le compte administrateur par l'environnement* ; S6 *Session, tentatives de connexion, mots de passe* ; S7 *Le journal* (`sec:logs-fichier`) ; S8 *Les dossiers de Kesh* ; S9 *Les limites de taille des fichiers* ; S10 *Les e-mails sortants* ; S11 *Les documents à traiter* (`sec:inbox-import`) ; S12 *Sortir d'une démonstration* ; S13 *PayPal* (`sec:paypal-api`) ; S14 *Stripe* (`sec:stripe-api`) ; S15 *Créer la base MariaDB à la main* (`sec:init-db-manuelle`) ; S16 *Une installation, une société* (trois phrases et un renvoi) ; S17 *Options de dépannage et de développement* (`KESH_STATIC_DIR`, `KESH_LOCALES_DIR`, `KESH_SKIP_PRE_UPGRADE_BACKUP`, `KESH_TEST_MODE`).
- **F2. Un tableau par thème**, colonnes variable, défaut, bornes, effet ; **un tableau `keshrefus`** de S3 ; chaque variable du code (R900 à R949) y figure une fois. S11 et S13-S14 en sont les sections longues : si la validation recycle, **scinder en 77-18a (S1 à S9) et 77-18b (S10 à S17)** (règle de splitting préventif ; signal à déclarer au Project Lead).
- **F3. Les messages de refus s'écrivent mot pour mot** (R982 à R991), recopiés de `ConfigError::Display` (`config.rs:80-178` : `MissingVar` 83-85, `WeakJwtSecret` 86-93, `InvalidProviderVar` 164-166, `IncompleteSmtpConfig` 167-176) ; `EmptyAdminPassword`, jamais construit, est exclu (R986). Le tableau `keshrefus` n'a **pas de colonne « message »** : le message s'écrit dans la cause ou en liste sous le tableau. **Le glyphe « ⚠️ »** du message de `KESH_COOKIE_SECURE` est à éprouver à la compilation (étape 0), sinon écrit « Attention : ». **S3 distingue trois cas** pour `KESH_JWT_SECRET` et `DATABASE_URL` : `docker-compose.yml` (secret absent : défaut `change-me-…`, donc « contient un placeholder », jamais « manquante » ; mot de passe de base absent : Compose refuse avant Kesh), `docker-compose.prod.yml` et hors Docker (« Variable d'environnement manquante »). S3 ajoute les arrêts « Impossible de bind sur … » (R1108) et « KESH_FEATURE_FORGOT_PASSWORD=true mais le build du mailer SMTP a échoué … » (R1109), puis renvoie, pour les arrêts hors configuration (version de la base, sauvegarde d'avant mise à jour, migrations), aux chapitres de la mise à jour (R1110).
- **F4. Mot de passe de la base** : conseil d'une valeur hexadécimale (`openssl rand -hex 32`), parce que `/`, `?` ou `#` tronquent l'URL (R974) ; avertissement, jamais refus, pour `kesh_dev`, `kesh_dev_root` ou un gabarit (R975).
- **F5. `KESH_HOST` avec le compose du NAS** : valeur fixe `0.0.0.0`, la variable du `.env` est sans effet (R994) ; écrit en une phrase, sans toucher au compose.
- **F6. Monitoring** : S7 donne les quatre variables du journal et renvoie, pour le nom de fichier, la lecture et la rotation, à la section « Où lire le journal de Kesh » de la 77-23 ; une étiquette (`sec:ou-lire-journal`) s'y ajoute (une ligne, déclarée).
- **F7. Le port 465 (TLS implicite)** : non éprouvé (R1061) ; **non écrit** tant que l'étape 0 ne l'a pas rejoué sur un faux serveur.
- **F8. Les noms d'écran de PayPal et de Stripe** ne s'écrivent pas comme des faits : la fiche garde ce que Kesh exige (type d'application, droits, préfixes de clé) et dit que les écrans du fournisseur peuvent changer.
- **F9. Mentions de version et d'issue** (#876, #558, #863, 0.14.0, 0.15.0, 0.17.x…) : sorties du corps ; une entrée d'annexe pour celles de la fenêtre des quinze dernières versions.
- **F10. Cas rares écrits, non codés** : valeur non UTF-8 (R1098, angle mort), `$$` pour Compose (R968, une phrase si rejoué), rejeu des avertissements du journal (retiré).
- **F12. Gardes que le plan fait rougir** : G18 de `textes_coherents.rs` (`MULTI_SOCIETE_ASSUME`, `MULTI_SOCIETE_TOTAL = 16`) : S16 **garde la phrase « une instance par dossier »** (R1103), les fragments assumés et le total se recomptent après réécriture ; G16 (e) de `configuration_transmise.rs:3318-3321` : l'exemption « Hyper Backup (qui tourne en root) les sauvegarde sans problème » devient **morte** une fois la phrase retirée (R1024) et se retire de `HYPER_BACKUP_HORS_SYNOLOGY`. Les deux gardes s'ajustent dans le commit qui réécrit le chapitre (T4).
- **F16. G2** (`textes_coherents.rs:214-219`) interdit le mot capitalisé « Réglages » dans les manuels : le titre de S17 est « Options de dépannage et de développement », et AC2 et AC9 greppent « Réglages ».
- **F17. Deux règles de S11 omises** (R1111, R1112) : fichier encore en écriture laissé en place et signalé « relancez l'import » ; document retiré de la liste puis redéposé : réactivé, non refusé. R1039 précisée.
- **F18. Doublons avec des chapitres déjà écrits** (R993, R998, R999, R1008, R1011, R1012, R990) : le chapitre **garde la ligne de table de chaque variable** (nom, défaut, bornes) ; **seule l'explication se renvoie** (installation.tex:234, 279, 311, 312 ; premier-demarrage.tex:71, 114, 139, 457 ; prerequis-systeme.tex:157). R1011 ajoute la mise en garde du proxy d'installation.tex:311.
- **F13. Titres** : « Variables d'environnement » (S1, citée) et « Initialisation manuelle de la base » (S15, citée) gardent ces mots dans leur titre.
- **F14. Numéros d'issue** (#669, #1895, #1907, #558) : dans la fiche seulement, jamais dans le chapitre ; #1895 (mot de passe oublié depuis Paramètres) : ne rien promettre.
- **F15. Pas de scission maintenant** ; si la validation P2 recycle, couper en 77-18a (S1 à S9) et 77-18b (S10 à S17).
- **F11. Aucun nom de logiciel concurrent, aucun nom de tiers hors liste admise** (G26) ; « Hyper Backup » ne s'ajoute pas hors des sections Synology (R1024 retiré).

## Recoupements

| Fiche | Ce qu'elle possède | Ce que la 77-18 fait |
|---|---|---|
| 77-17 (`prerequis-systeme`, `installation`) | port, `sec:changer-port`, `sec:reverse-proxy`, accès sortant, règle du piège HTTP | renvois seulement (R993, R996, R997, R998, R1008, R1011, R1012) : `prerequis-systeme.tex:157`, `installation.tex:234, 279, 311, 312` ; aucune règle redite |
| 77-19 (`premier-demarrage`) | création de l'administrateur à `/setup`, SMTP côté écran, `sec:recovery-smtp` | S5 et S10 donnent les variables, renvoient à la procédure ; renvois R990 (`premier-demarrage.tex:71`), R999 (457), R1012 (114, 139) |
| 77-20, 77-21 | sauvegarde, `sec:sauvegarde-avant-maj`, `sec:backup-*` | S8, S12, S17 renvoient ; `KESH_SKIP_PRE_UPGRADE_BACKUP` : une règle, un renvoi |
| 77-22 (`securite`) | durée d'inactivité (`sec:duree-inactivite`) ; **Epic 96 intouchable** | S6 renvoie ; aucune tâche ne modifie `securite.tex` |
| 77-23 (`monitoring-et-logs`) | nom, rotation, lecture du journal ; `/health` | S7 renvoie (F6, R1021, R1023, R1096) |
| 77-24 (`depannage.tex`, `maintenance.tex`) | pannes et entretien | **S3 possède les messages de refus de la configuration** ; *Dépannage* y renvoie. `depannage.tex:57, 59` et `maintenance.tex:32` citent des réglages que P6 retire : **légués à la 77-24** (fiche en cours de remédiation), exceptés d'AC11 |
| 77-25 (annexes, glossaire) | `sec:env-vars` citée par `annexes.tex:6` | l'étiquette se conserve ; terme « multi-tenant » du glossaire |
| 77-14 (chapitre utilisateur) | isolation, une société par installation | S16 renvoie (R1094, R1095) |
| Epics 81 à 88 (TVA) et 94 à 98 | aucune variable d'environnement relevée | à rejouer à l'étape 0 |

## Critères d'acceptation

- **AC1 — Toute variable, une fois.** Les 50 variables de l'inventaire (R900 à R949) figurent au chapitre avec défaut, bornes et effet : `grep -c` de chaque nom sur `configuration.tex` ≥ 1 ; la garde `configuration_transmise` (famille F) reste verte.
- **AC2 — Aucune fausseté.** P1 à P9 n'existent plus : `grep -niE "Réglages|embarqué|timezone|fuseau|company_id|innodb_buffer|slow_query|binlog|0,1 s|non confirmé|Prometheus"` sur le chapitre ne rend que des usages justifiés par écrit.
- **AC3 — Refus mot pour mot.** Chaque message de R982 à R991 est au tableau de S3, identique à `config.rs:109-171` ; le tableau distingue « avertit et prend le défaut » de « refuse ».
- **AC4 — Les trois parties, le langage clair.** `mesure` : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de plus de cinq phrases ; `glossaire` : aucun terme à éviter ; `structure` : aucune partie manquante, aucun `\subsubsection` ni `\paragraph`. Mesures avant et après au Dev Agent Record.
- **AC5 — Aucune version, aucune issue.** `grep -nE "[0-9]+\.[0-9]+\.[0-9]+|#[0-9]{2,4}|\\\\#"` : seulement des adresses, des exemples et des valeurs par défaut ; une entrée d'annexe pour toute mention dans la fenêtre (F9).
- **AC6 — Toute règle visible s'écrit.** Chaque refus, borne, défaut et effet visible (**niveau d'isolation compris**) des sections C1 à C14 de l'inventaire classées « manquante » ou « vraie » est en partie (c) ou en tableau `keshrefus` ; le nombre de marqueurs `% R###` égale celui des lignes « garde » (`structure`).
- **AC7 — Les étiquettes.** `sec:configuration`, `sec:env-vars`, `sec:inbox-import`, `sec:logs-fichier`, `sec:init-db-manuelle`, `sec:paypal-api`, `sec:stripe-api` résolvent ; aucun `\ref` ne vise le manuel utilisateur (on écrit « manuel utilisateur, chapitre … »).
- **AC8 — Pas de doublon.** Chaque règle écrite ailleurs (R993, R996, R997, R998, R999, R1008, R1011, R1012, R990, R1021, R1023, R1096 ; port, hôte, cookie, compte par défaut, proxy, limiteur, nom du journal, `/health`) est un renvoi pour l'explication, la ligne de table de la variable restant au chapitre (F18) ; `grep -c` sur la valeur le prouve.
- **AC9 — Les gardes.** `textes_coherents` (G2 : aucun « Réglages », G4/G5/G20, G18 recomptée, G19, G25, G26, G29), `configuration_transmise` (famille F, G14 à G16, G16 (e) sans l'exemption morte, F12), `audit_route_registry` verts ; le chapitre figure à la liste fermée et à la note « chapitres réécrits ».
- **AC10 — Compilation.** `make -C docs/manual admin` compile hors du dépôt, sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC11 — Le manuel, PDF compris.** Le manuel d'administration, **compilé à T6**, puis lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne contredit plus le code sur P1 à P9 ; aucun autre chapitre ne redit « hors borne : warning », « défaut embarqué » ni les paramètres MariaDB retirés, **sauf `depannage.tex:57, 59` et `maintenance.tex:32`**, légués à la 77-24.
- **AC12 — Pas d'E2E.** Documentation seule : ni E2E ni gate complet ; gardes de texte et compilation.

## Tâches

- [x] **Étape 0** : **reprendre `main` après la 0.26.0** (`premier-demarrage.tex`, `installation.tex` et `textes_coherents.rs` y changent : rejouer les renvois de F18 et la garde G2/G18) ; relire les recoupements des Epics 94 à 98 ; relire l'inventaire contre le code à la tête de la branche ; rejouer les épreuves sur une installation **jetable** : démarrage avec `KESH_COOKIE_SECURE=oui` (refus, message exact), `KESH_JWT_SECRET` court, `KESH_PORT=0` (avertissement), `DATABASE_URL` avec `#` dans le mot de passe, `KESH_LOG_FILE_PATH=/` ; `KESH_SMTP_PORT=465` sur un faux serveur (F7) ; `$` dans une valeur de `.env` (R967) ; lire les kickoffs des Epics 81 à 88 et 94 à 98 ; fixer la fenêtre de l'annexe (F9).
- [x] T1 — Réécrire S1 à S6 ; mesurer ; commit.
- [x] T2 — S7 à S12 (l'étiquette du journal de la 77-23 comprise, F6) ; commit.
- [x] T3 — S13 à S17 ; commit.
- [x] T4 — Note « chapitres réécrits », liste fermée, annexe si F9, **G18 et G16 (e) ajustées (F12)**, inventaire final (marqueurs, décomptes recomptés) ; commit.
- [x] T5 — **Manuel** : relever dans les autres chapitres les règles que la 77-18 possède désormais (variables redites, citations de `sec:env-vars`) ; aucune modification de leur texte (`securite.tex` compris) ; commit.
- [x] T6 — Gardes ciblées, compilation, mesure après, relecture du PDF aplati (AC11). Poussée de la branche à chaque étape.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : entre deux étapes `cargo nextest run -E 'binary(textes_coherents) | binary(configuration_transmise) | binary(audit_route_registry)'` ; `make -C docs/manual admin` sur une copie de travail. **Ni E2E ni gate complet.** Le story file n'écrit que ce qui a tourné. Revue : `bmad-code-review`, règle d'itération (contexte frais, modèles alternés, axes déclarés), prompt citant `docs/manual/guide-de-redaction.md` et le manuel **PDF compris**. Prompt de la validation P1 : `77-18-validate-prompt-p1.md`.

## Angles morts assumés

- **Valeur non UTF-8 d'une variable** (R974) : cas rare, aucun effet sur les comptes ni les données.
- **Variables des dépendances** (`NO_COLOR`, `HTTPS_PROXY`, `NO_PROXY`, `TZ`) : non éprouvées ; la 77-17 écrit déjà la règle du proxy.
- **Droits des dossiers montés** (R1099) : pas de règle écrite.
- **Noms d'écran de PayPal et de Stripe** (F8) : Kesh ne les connaît pas.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Manuel d'administration : le chapitre « Configuration » est réécrit en langage clair ; chaque variable, son défaut, ses bornes et les messages de refus au démarrage y sont écrits ; les réglages de MariaDB non éprouvés sont retirés.

## Questions pour le Project Lead (aucune ne bloque la rédaction)

- **Q1.** Retirer de la partie MariaDB les réglages de performance, le journal des requêtes lentes et le journal binaire, en gardant seulement `utf8mb4` / `utf8mb4_unicode_ci` et les consignes de **laisser le mode SQL strict de MariaDB**, actif par défaut, **et le niveau d'isolation par défaut (REPEATABLE READ)**, dont le code dépend (`kesh-db/src/repositories/onboarding.rs:39`, `opening_complement.rs:33, 482`) (Kesh ne le pose pas lui-même en production : #669) ? *Réponse par défaut : oui.*
- **Q2.** Dans la création manuelle de la base, `'kesh'@'%'` ouvre le compte à tout hôte : garder la forme du compose, ou écrire `'kesh'@'localhost'` pour une base sur la même machine ? *Réponse par défaut : garder `'%'` et dire de restreindre l'hôte au besoin.*
- **Q3.** Le port 465 (TLS implicite) : écrire « non pris en charge » seulement si l'épreuve de l'étape 0 le confirme ? *Réponse par défaut : oui.*
- **Q4.** Ajouter une étiquette à `monitoring-et-logs.tex` (une ligne hors chapitre) pour le renvoi du journal ? *Réponse par défaut : oui, déclarée.*

## Dev Notes

### Modules touchés (règle de splitting)

Un seul domaine (documentation du manuel d'administration) : `configuration.tex`, plus une ligne dans `a-propos-de-ce-manuel.tex`, une étiquette dans `monitoring-et-logs.tex`, le test `textes_coherents` seulement s'il énumère les chapitres. Aucun code de production.

### Ce qui doit rester vrai

- Toute variable du manuel nomme une variable du code (garde (F) de `configuration_transmise`).
- Le chapitre ne dit rien du premier administrateur ni du port publié au-delà de ce que le code fait.
- D17 : aucun numéro d'issue ni « depuis la version X » dans le corps.

### Références

`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (A5) ; `docs/manual/guide-de-redaction.md` ; `77-17-admin-prerequis-installation.md` ; `77-23-admin-monitoring-conformite.md` ; `77-18-inventaire-regles.md` ; `crates/kesh-api/src/config.rs`, `main.rs`, `logging.rs`, `provider_env.rs`.

## Change Log

- 2026-12-09 — fiche rédigée (Sonnet 5.5), `drafted`.
- 2026-12-09 — validation P1 (Opus) : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 5 LOW, tous remédiés (mode SQL, gardes G18 et G16 (e), renvois R### recontrôlés par script, trois cas de S3, arrêts hors configuration, recoupement 77-24, règles omises R1097 à R1110, messages recopiés) ; passe P2 complète (Sonnet) : `77-18-validate-prompt-p2.md`.
- 2026-12-09 — validation P2 (Sonnet) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 6 LOW, sans recyclage, tous remédiés en un lot (titre de S17 et G2, doublons avec les chapitres écrits F18, règles R1111 et R1112, isolation REPEATABLE READ, arrêt avant migrations R1030, lignes de `ConfigError`) ; passe P3 ciblée (Haiku) sur le seul commit de cette remédiation : `77-18-validate-prompt-p3.md`.
- 2026-12-09 — validation P3 ciblée (Haiku, commit `76219264d`) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW de texte, corrigés et contrôlés par `grep` (preuve de REPEATABLE READ, R1030, titre de S17 à l'inventaire, décompte : 10 doublons et 1 renvoi mort). **Validation terminée** : tendance 0/0/7/5, 0/0/4/6, 0/0/0/4 (Opus, Sonnet, Haiku). Développement après l'entrée de la 0.26.0 dans `main` (étape 0).
- 2026-12-09 — développement (Sonnet 5.5) : questions Q1 à Q4 tranchées, recommandation acceptée par Guy le 2026-12-09 ; étape 0 (reprise de `main`, épreuves), chapitre réécrit, gardes G18 et G16 (e) ajustées, statut `review`.
- 2026-12-10 — remédiation de la revue de code P1 (Opus, 0 CRITICAL, 0 HIGH, 4 MEDIUM, 13 LOW), tous prémisses relues au code puis corrigées, aucune écartée. M1 : « base fausse » remplacé par l'arrêt « Base de données indisponible au démarrage » (épreuve de l'étape 0). M2 : phrase « Deux sociétés … même compte chez Stripe » retirée ; G18 ne porte aucun motif « deux sociétés » et F12 n'autorise que le recomptage : motif non ajouté, à signaler au Project Lead. M3 : S8 dit que la recréation du conteneur (non son redémarrage) efface un chemin non monté, et pose la règle « sous Docker, laissez `KESH_DOCUMENTS_DIR`, `KESH_INBOX_DIR`, `KESH_ADMIN_BACKUP_DIR` à leur défaut » (montages `docker-compose.yml:176-191`, `docker-compose.prod.yml:192-208`). M4 : S1 nomme les deux compose et dit que l'installation sur Synology enregistre `docker-compose.prod.yml` sous le nom `docker-compose.yml` (`installation.tex:452`) ; S8 et S11 parlent des dossiers du NAS. LOW : L2, L3, L4 (écart déclaré à l'inventaire § F, maintenu : apostrophes typographiques), L5 (preuve `smtp.rs:53-62` à R1061 et à Q3), L6, L7 (`onboarding.rs:296-312` : refus au-delà de l'étape 2 seulement), L8, L9, L10 (sha256, `auto/` et `pre-upgrade/`, `/app/static`, `/app/locales`, renvoi au proxy de DSM), L11, L12 (puces R971/R992 de S6, S9 et R1078 de S14 retirées, S1 et S3 gardées), L13 faits. L1 : quatre erreurs TeX « Infinite glue shrinkage found in box being split » restent (six selon la pagination, toutes en fin de tableau xltabular coupé par une page) ; essais sans effet : `\parskip` nul, retrait de `\sloppy`, retrait de la redéfinition de `\_` ; le style partagé n'est pas touché ; déclarées, rendu des pages relu sans défaut. Contrôles : `langage-clair.py mesure` 0 phrase au-dessus du seuil, aucun paragraphe de plus de 5 phrases, `structure` 0 erreur, `glossaire` 0 ; `cargo nextest run -E 'binary(textes_coherents)'` vert (49 sur 49) ; `make admin` compilé, PDF non commité, aplati relu sur S1, S2, S8 ; propagation : `grep` de « base fausse », « même compte chez Stripe », « redémarrage du conteneur effacerait », « montez-y un dossier », « valeurs sûres » vide sur `docs/manual/fr`, la fiche et l'inventaire ; 201 marqueurs R distincts inchangés.
- 2026-12-10 — remédiation de la revue de code P2 (Sonnet, 0 CRITICAL, 0 HIGH, 1 MEDIUM, 3 LOW), prémisses relues au code puis corrigées. M-A : la consigne du NAS (S1) dit désormais que le fichier `docker-compose.yml` du NAS est le compose du NAS : on lui applique ce que le chapitre dit de `docker-compose.prod.yml` et on ignore ce qu'il dit de `docker-compose.yml` (`installation.tex:452`) ; les autres mentions des deux compose relues, justes pour les deux lecteurs. L-A : « ou qui n'est pas un nombre » ajouté à la règle des bornes (`config.rs:925-931`) et à R992 de l'inventaire. L-B : les phrases « champ inconnu » et « séries 4 à 9 » de S14 passent en puces, l'introduction du tableau finit par « propres à la clé~: ». L-C : rien à corriger, L1 et L4 déclarés aux écarts. Contrôles : `langage-clair.py mesure` 0 phrase au-dessus du seuil (une de 26 mots scindée), `structure` 0 erreur, `glossaire` 0 ; `make admin` compilé, PDF non commité (restauré), aplati relu sur S1 et S14 ; propagation : `grep` de « lisez donc » vide sur le chapitre ; gardes cargo non relancées (texte seul).
- 2026-12-10 — remédiation de la revue P3 (0/0/1/4) ; M1 selon la décision de Guy (service `mariadb`) : S1 départage les deux compose par la présence d'un service `mariadb:` (`docker-compose.yml:3` le porte, `docker-compose.prod.yml` n'en a aucun, grep vide), et « Sur le NAS » devient « Avec le compose du NAS » (S8, S13). L1 : compte des mots de passe de S2. L2 : « obligatoire avec docker-compose.yml ». L3 : `MARIADB_ROOT_PASSWORD` nommée au tableau des refus. L4 : puces de S14 réduites à une, marqueur R1082. Mesure : plus longue phrase 24 mots, 0 paragraphe > 5 phrases, structure 0 erreur, glossaire 0.
- 2026-12-10 — revue de code P4, passe ciblée (Haiku, contexte frais, commit `4cbbe5523` seul) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW. L5 (le chemin du NAS ne nomme pas le mot de passe de la base) corrigé en texte seul (`:84`, `:88`), vérifié par `grep -nF` et `langage-clair.py mesure` (0 phrase au-dessus du seuil), sans passe de plus (règle des LOW de texte). **Boucle de revue close** : tendance P1 Opus 0/0/4/13, P2 Sonnet 0/0/1/3, P3 complète 0/0/1/4, P4 ciblée Haiku 0/0/0/1 ; M1 de la P3 tranché par Guy le 2026-12-10 (les deux compose se distinguent par le service `mariadb`).

## Dev Agent Record

### Agent

Sonnet 5.5 (rédaction de la fiche) ; Sonnet 5.5 (développement, 2026-12-09).

### Ce qui a été fait

Fiche, inventaire et validations : voir le Change Log. Développement : chapitre `configuration.tex` réécrit en 17 sections et trois parties, sans changement d'étiquette ; une ligne dans la note « chapitres réécrits » ; une étiquette au chapitre de la 77-23 ; deux gardes ajustées (T4).

### Contrôles

Lectures de code citées par l'inventaire ; numéros R900 à R1112 vérifiés libres (la 77-24 garde R700 à R899) ; décomptes de l'inventaire recomptés par script.

### Étape 0 (2026-12-09, Sonnet 5.5)

- **Reprise de `main`** : `git merge --no-ff origin/main` (tête `38bd9bb91`, v0.26.0), sans conflit. Depuis `60e5e665a`, `config.rs` ne change que par un test (`env_lock_restitue_une_variable_kesh_effacee`, `config.rs:1809-1840`) : aucune règle de configuration n'a bougé. `installation.tex` ne change que le tag des URL, `premier-demarrage.tex` gagne quatre lignes sur le délai de changement de rôle (`KESH_JWT_EXPIRY_MINUTES`, de 1 à 1440 minutes) : doublon de S6, renvoi. Les numéros de ligne cités de `premier-demarrage.tex` (71, 114, 139, 457) se résolvent à nouveau à l'écriture des renvois.
- **Épreuves** sur installation jetable (base `kesh_77_18`, binaire `cargo build -p kesh-api` du worktree, lancé par `scripts/mem-guard.sh`, `env -i`, hôte 127.0.0.1, port 18077, dossiers dans le répertoire de travail de l'agent) :
  - `KESH_COOKIE_SECURE=oui` : arrêt, code 1, message **identique** à `config.rs:144-153`, glyphe « ⚠️ » compris (reste à éprouver à la compilation du PDF) ;
  - `KESH_JWT_SECRET=abc` : « KESH_JWT_SECRET trop court : 3 bytes, minimum 32. Générer un secret via : openssl rand -hex 32 », code 1 ; secret `change-me-…` : message « contient un placeholder » ;
  - `KESH_PORT=0` : « KESH_PORT=0 invalide, utilisation du port par défaut 80 » (avertissement, Kesh démarre) ;
  - `DATABASE_URL` avec `#` au mot de passe : « Base de données indisponible au démarrage — l'authentification ne peut pas fonctionner sans DB. Arrêt. Erreur : error with configuration: invalid port number », code 1 ;
  - `KESH_LOG_FILE_PATH=/` : « [kesh-api] chemin de log invalide: '/' — logs fichier désactivés, stdout conservé » sur la sortie d'erreur, Kesh démarre ;
  - `KESH_FEATURE_FORGOT_PASSWORD=true` sans SMTP : « … incomplète : vars absentes/vides : KESH_SMTP_HOST, KESH_SMTP_USER, KESH_SMTP_PASSWORD, KESH_SMTP_FROM, KESH_PUBLIC_BASE_URL. … » ; valeur `True` : « non reconnu » ;
  - `KESH_TEST_MODE=true` avec `KESH_HOST=0.0.0.0` : message de `config.rs:98-120`, code 1 ;
  - port déjà pris : « Impossible de bind sur 127.0.0.1:18077 : Address already in use (os error 98) », code 1 ;
  - `.env` lu par Kesh hors Docker (R967, R968, R970) : `KESH_LANG=de$zz` donne `de-CH` (tronquée au `$`, le reste est substitué) ; `'de$zz'` entre apostrophes simples garde la valeur entière (« Locale 'de$zz' non reconnue ») ; `de$$zz` donne `de-CH` : `$$` ne protège pas hors Docker ; `.env` placé dans le dossier parent du dossier courant : lu ; variable déjà posée (`KESH_LANG=en`) : l'emporte sur le `.env` ;
  - **non éprouvée** : `KESH_SMTP_PORT=465` sur un faux serveur (F7) : un envoi exige une session, une base peuplée et un faux serveur ; l'épreuve n'est pas jouée. Le manuel n'écrit donc rien sur le port 465. Le comportement de Compose sur `$` et `$$` n'est pas non plus éprouvé (aucun `docker compose` permis à l'agent) : le chapitre ne le décrit que par la phrase de `.env.example` déjà reprise.
- Epics 81 à 88 et 94 à 98 : aucune variable d'environnement nouvelle dans `config.rs` (diff ci-dessus). Fenêtre de l'annexe (F9) : fixée à l'écriture de T4.

### Questions tranchées (recommandation acceptée par Guy le 2026-12-09)

Q1 : réglages de performance, journal des requêtes lentes et journal binaire retirés ; sont gardés `utf8mb4`, le mode SQL strict de MariaDB et `REPEATABLE READ`. Q2 : `'kesh'@'%'` gardé, avec la phrase « restreignez l'hôte si la base est sur la même machine ». Q3 : le port 465 s'écrit comme « non pris en charge » : le code ne construit que `starttls_relay` ou `builder_dangerous` (`mail/smtp.rs:53-62`), jamais un TLS implicite, et le catalogue fr-CH le dit (`messages.ftl:4957`) ; l'épreuve du faux serveur n'est pas jouée. Q4 : étiquette `sec:ou-lire-journal` ajoutée à `monitoring-et-logs.tex`.

### Ce qui a été fait (T1 à T6)

- **T1 à T3** : 17 sections (S1 à S17) au gabarit en trois parties, un tableau `keshvariables` (variable, défaut, bornes, effet) par thème, deux tableaux `keshrefus` (S3, et motifs de refus PayPal, Stripe), messages de refus recopiés de `ConfigError::Display` (S3), 50 variables plus 7 du compose seul. Le chapitre redéfinit localement `\_` (coupure de ligne autorisée) et un environnement `keshvariables`, restitués en fin de chapitre.
- **T4** : note « chapitres réécrits » de `a-propos-de-ce-manuel.tex` ; liste fermée `chapitres.txt` : inchangée (le chapitre y est déjà) ; annexe `sec:evolutions-par-version` : **aucune entrée**, les mentions retirées (0.1.1, 0.6, 0.12.1, 0.13.0, 0.14.0, 0.15.0, 0.17.0, 0.17.3, 0.17.4, 0.17.6) sont toutes antérieures à la 0.17.8, plus ancienne des quinze dernières versions (0.26.0, 0.25.1, 0.25.0, 0.24.1, 0.24.0, 0.23.1, 0.23.0, 0.22.0, 0.21.0, 0.20.1, 0.20.0, 0.19.1, 0.19.0, 0.18.0, 0.17.8). Gardes : G18 (`textes_coherents.rs`) : trois fragments morts remplacés par deux (« L'interface ne crée pas de seconde société et ne permet pas d'en changer », « Aucun écran ne rattache un compte à une autre société »), `MULTI_SOCIETE_TOTAL` 16 vers 15 avec sa ligne d'historique ; G16 (e) (`configuration_transmise.rs`) : l'exemption « Hyper Backup (qui tourne en root) … » retirée.
- **T5 (relevé sans modification)** : `annexes.tex:6` cite `sec:env-vars` (étiquette conservée) ; `installation.tex:101` y renvoie, `installation.tex:456` renvoie à `sec:init-db-manuelle` ; `prerequis-systeme.tex:199` à `sec:paypal-api` et `sec:stripe-api` ; `monitoring-et-logs.tex:35, 139` à `sec:logs-fichier` ; `premier-demarrage.tex:62, 66` (tableau SMTP : port, TLS) et `premier-demarrage.tex:263-268` (message du délai dépassé, qui dit déjà que le port 465 n'est pas pris en charge) redisent des règles de S10 : doublon assumé (F18). Restes des réglages MariaDB retirés : `depannage.tex` (« Augmenter innodb_buffer_pool_size », « slow.log », lus dans le PDF) et `maintenance.tex` (« Purge binlog … expire_logs_days ») : légués à la 77-24, exceptés d'AC11 comme la fiche le prévoit. `securite.tex` n'est pas touché.
- **Contrôles qui ont tourné** : `python3 -I scripts/langage-clair.py mesure|glossaire|structure` sur `configuration.tex` ; avant : 558 lignes, 442 phrases, 55 au-dessus du seuil (plus longue : 81 mots), 3 paragraphes de plus de cinq phrases ; après : lignes 22 à 738, 673 phrases, **0 au-dessus de 25 mots** (plus longue : 24), 0 paragraphe de plus de cinq phrases, 0 terme à éviter, 17 sous-sections, 0 erreur de structure ; **gate ciblé `binary(textes_coherents) | binary(configuration_transmise) | binary(audit_route_registry)` vert (98 tests)**, après correction de G18 et de G16 (e) ; `make admin` : PDF généré hors dépôt (puis `git checkout` du PDF suivi), aucune référence indéfinie, aucun Overfull dû au chapitre (les surcharges de la table des matières et d'autres chapitres sont préexistantes) ; PDF lu aplati (`pdftotext … | tr`) : plus de « hors borne ou invalide », de « défaut embarqué », de paramètres MariaDB de performance dans le chapitre ; le message « Erreur de configuration » et les messages de S3 sont dans le PDF.
- **Non exercé** : ni E2E ni gate complet (documentation seule, AC12) ; épreuve du faux serveur SMTP sur le port 465 ; comportement de Compose sur `$` et `$$` (aucun `docker compose` permis) ; recette visuelle : aucun contrôle d'écran ajouté ; relecture adversariale (`bmad-code-review`) : à lancer par l'orchestrateur.

### Écarts à la fiche

- AC3 : le glyphe « ⚠️ » s'écrit par la macro `\keshAttention` (F3 laissait le choix) ; le PDF imprime un triangle d'avertissement.
- R1061 écrit (F7) : la preuve est le code du transport (`mail/smtp.rs:53-62`) et le message du catalogue, non l'épreuve du faux serveur.
- Inventaire : R1047 corrigé (le rapport ne donne pas un nombre de fichiers ignorés) ; voir la section F de l'inventaire.
- L1 (revue P2) : quatre erreurs TeX « Infinite glue shrinkage » restent, rendu relu sans défaut ; écart connu.
- L4 (revue P2) : apostrophes typographiques dans les messages recopiés (inventaire § F) ; écart connu, sans incidence sur la lecture des commandes.
- S1 ne porte pas de phrase sur `docker compose config` ni sur la valeur non UTF-8 (angle mort F10).

### File List

- `docs/manual/fr/chapitres/administration/configuration.tex`
- `docs/manual/fr/chapitres/administration/a-propos-de-ce-manuel.tex`
- `docs/manual/fr/chapitres/administration/monitoring-et-logs.tex`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-api/tests/configuration_transmise.rs`
- `_bmad-output/implementation-artifacts/77-18-admin-configuration.md`
- `_bmad-output/implementation-artifacts/77-18-inventaire-regles.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

