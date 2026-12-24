# Prompt de la passe de validation P2 — fiche 77-18 (Configuration)

Passe **complète** (non ciblée), **modèle Sonnet** (la P1 était Opus), **contexte frais** : tu ne lis ni le rapport de la P1 ni ses findings ; la fiche corrigée, son Change Log et le code te suffisent. **Tout se cherche** : la remédiation de la P1 a pu introduire des défauts (renvois R###, messages recopiés, nouvelles lignes R1097 à R1110, décisions F12 à F15).

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-18-admin-configuration.md` et son inventaire `77-18-inventaire-regles.md` (branche `story/77-18-admin-configuration`, partie de `main` à `60e5e665a`, tête après la remédiation de la P1).
Elle prépare la réécriture en langage clair du chapitre *Configuration* du manuel d'administration (`docs/manual/fr/chapitres/administration/configuration.tex`). **Rien ne se réécrit** : tu juges la fiche, tu ne touches à aucun
fichier de production ni à aucun chapitre. **La sécurité de l'installation (premier administrateur, port publié) est en attente du Project Lead : n'ouvre pas le sujet, ne propose aucun changement du compose.**

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, le fichier d'epic
`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-18), les fiches modèles `77-17-admin-prerequis-installation.md` et `77-23-admin-monitoring-conformite.md`, puis la fiche, son inventaire et le chapitre actuel.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Variables contre le code.** Recense toi-même **toutes** les variables que lit le binaire (`grep -rn "env_nonempty\|std::env::var\|env::var" crates/*/src/*` et `provider_env.rs`) sans partir de la liste de la fiche ; compare aux 50 lignes R900-R949 et aux lignes R950-R958 : une variable absente, un défaut ou une borne faux, une ligne de présence (compose, `.env.example`, manuel) fausse est un finding. Recompte 50 (41 + 9).
2. **Règles contre le code.** Reprends les lignes R960 à R1110 : ouvre le fichier et la ligne cités, juge la classe (vraie, fausse, périmée, promesse non tenue, doublon, manquante) et le sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un finding. Recompte la ventilation de la section E (151 règles : l'inventaire fait foi).
3. **Règles omises.** Cherche les règles visibles que ni le chapitre ni l'inventaire n'écrivent : messages de `ConfigError`, matrice de `auth/bootstrap.rs`, `logging.rs`, `main.rs` (arrêts), `routes/onboarding.rs`, `inbox_import.rs`, `provider_download.rs`, `mail/`, `routes/admin.rs` (dossier de sauvegarde), compose (défauts `:-` contre `-`).
4. **Faussetés et promesses.** P1 à P9 sont-elles vraiment fausses ou non éprouvées, ou la fiche en retire-t-elle une vraie ? Cherche toute autre promesse (« garanti », « recommandé », « toujours », « jamais », version, numéro d'issue, jargon, nom de tiers).
5. **Plan.** Dix-sept sections, un concept chacune, gabarit en trois parties ; étiquettes conservées et leurs citations (`grep -rn "sec:env-vars\|sec:logs-fichier\|sec:inbox-import\|sec:init-db-manuelle\|sec:paypal-api\|sec:stripe-api" docs/manual`) ; l'ordre « essentiel d'abord » est-il tenu ? La scission 77-18a/77-18b est-elle déjà nécessaire (règle de splitting préventif) ? Plages de marqueurs R900-R1099 réellement libres ?
6. **Recoupements.** Tableau complet et juste ? Relis `prerequis-systeme.tex`, `installation.tex`, `premier-demarrage.tex`, `monitoring-et-logs.tex`, `securite.tex` (**la fiche ne le modifie pas**, Epic 96), `sauvegarde-et-restauration.tex`, `mise-a-jour.tex`, `annexes.tex`, le manuel utilisateur réécrit : un doublon ou une contradiction oubliés ? Lis `sprint-status.yaml` et les fichiers d'epic pour les Epics 81 à 88 et 94 à 98.
7. **Gardes.** `crates/kesh-api/tests/textes_coherents.rs` (G2, G4/G5/G20, G18, G19, G25, G26, G29), `tests/configuration_transmise*.rs` (famille F, G14 à G16), `tests/audit_route_registry.rs` : le plan et les règles respectent-ils chacune ? Une garde omise est un finding. Ne lance **pas** `cargo` : lis les gardes.
8. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule : configuration, variable, inbox, SMTP, PayPal, Stripe, journal, MariaDB) : une issue ouverte couvre-t-elle une règle de la fiche ? Une promesse retirée a-t-elle une issue qui l'attendait ?
9. **Manuel, PDF compris.** Compare le manuel (`docs/manual/fr/`) au code et à la fiche, **PDF compris** : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` aplati **avant** de greper. Cherche les autres chapitres qui disent autre chose que la fiche sur une variable, un défaut ou un refus de démarrage.
10. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande ? Recompte tout décompte de la fiche (50, 41 + 9, 151, 17 sections, neuf promesses) depuis la source, avec son périmètre.
11. **Remédiation de la P1.** Vérifie chacun des points suivants au code, sans croire la fiche : (a) le mode SQL strict ne vient pas de Kesh en production (`create_pool` sans appelant de production, `main.rs` sans `after_connect`) ; (b) S3 distingue `docker-compose.yml`, `docker-compose.prod.yml` et hors Docker pour `KESH_JWT_SECRET` et `DATABASE_URL` ; (c) les messages R983 à R990 sont identiques à `ConfigError::Display` (`config.rs:80-178`) ; (d) « Impossible de bind sur » et l'échec du mailer (R1108, R1109), arrêts hors configuration (R1110) ; (e) G18 (`MULTI_SOCIETE_TOTAL`) et G16 (e) (`HYPER_BACKUP_HORS_SYNOLOGY`) : la décision F12 les satisfait-elle ? (f) **recontrôle par script tous les renvois R### de la fiche et de l'inventaire** (existence, et sens : la ligne visée dit bien ce que le renvoi prétend) ; (g) le recoupement avec la 77-24 (`depannage.tex:57, 59`, `maintenance.tex:32`) ; (h) la plage R900 à R1110 est-elle libre sur toutes les branches ? (i) repasse le chapitre actuel phrase par phrase : une règle visible sans ligne d'inventaire est un finding.
12. **Questions.** Q1 (reformulée) à Q4 : la réponse par défaut est-elle sûre ? Une décision que la fiche prend seule revient-elle au Project Lead ?

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit ; **aucune** écriture sur GitHub (`gh issue create`, `comment`, `close`, `edit`) ; pas de sous-agent ; **ne lis aucun fichier `.env` réel** ; ne modifie pas la fiche ni l'inventaire ; aucun fichier écrit hors de ce rapport. Lecture seule : `grep`, `git log/diff/show`, `gh ... list/view`, `python3 -I scripts/langage-clair.py`.

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fichier et ligne de la fiche, preuve citée (extrait du code), correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Tu relis tes propres « 0 » : un finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu.

Si la P2 recycle (une sévérité égale ou supérieure, défauts nés de la remédiation), le dire : la fiche se coupe en 77-18a (S1 à S9) et 77-18b (S10 à S17) (F15).
