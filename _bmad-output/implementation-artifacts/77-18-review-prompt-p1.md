# Prompt de la revue de code P1 — story 77-18 (Configuration, manuel d'administration)

Passe **complète** (non ciblée), **modèle Opus**, **contexte frais** : la première passe d'une revue n'est jamais ciblée ni
confiée à Haiku ; le développement a été fait par Sonnet. Branche `story/77-18-admin-configuration`, partie de `origin/main`.
Deux gardes de texte changent (G16 (e), G18 de `textes_coherents.rs`) et un test (`configuration_transmise.rs`). Aucun code
de production, aucune migration, aucun E2E.

## Mission

Relis, en relecteur adversarial, le diff de la branche contre `origin/main`
(`git diff origin/main...HEAD -- docs crates website`), c'est-à-dire :

- `docs/manual/fr/chapitres/administration/configuration.tex` (réécrit, dix-sept sections) ;
- les lignes voisines : `a-propos-de-ce-manuel.tex` (note des chapitres réécrits), `monitoring-et-logs.tex` (étiquette
  `sec:ou-lire-journal`) ;
- `crates/kesh-api/tests/textes_coherents.rs` (G16 (e), G18) et `crates/kesh-api/tests/configuration_transmise.rs`.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*,
« Une promesse fausse dans la documentation »), `docs/manual/guide-de-redaction.md`, la fiche
`77-18-admin-configuration.md` (AC, F1 à F18, décisions, Dev Agent Record) et son inventaire de règles.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Règle par règle contre la source.** Pour chaque ligne possédée de l'inventaire, ouvre sa preuve
   (`crates/kesh-api/src/config.rs` et `ConfigError::Display`, `main.rs`, `bootstrap.rs`, `docker-compose.yml`,
   `docker-compose.prod.yml`, `.env.example`, `crates/kesh-i18n/locales/fr-CH/messages.ftl`, le code SMTP, les imports) et dis,
   ligne lue, si la phrase est vraie, complète et sans excès. Les 50 variables et les 7 du compose : chacune figure-t-elle avec
   son défaut, ses bornes et son effet exacts ? Les messages de refus sont-ils recopiés mot pour mot ?
2. **Épreuves.** Le Dev Agent Record dit avoir rejoué les refus de démarrage sur une base jetable. L'épreuve racontée établit-elle
   chaque phrase qui s'en réclame ? Ce qui n'a pas été éprouvé (port 465, `$` et `$$` sous Compose) est-il écrit sans promesse ?
3. **Le lecteur pressé.** Un administrateur qui suit le chapitre peut-il exposer Kesh sans le vouloir (cookie non sécurisé,
   `KESH_TEST_MODE`, hôte, port, mot de passe de base faible) ? Les conseils de sécurité sont-ils au bon endroit, et justes ?
4. **Règles perdues.** Compare l'ancien texte (`git show origin/main:docs/manual/fr/chapitres/administration/configuration.tex`)
   au nouveau : toute règle visible absente sans ligne « renvoi » ou « ✘ » à l'inventaire est un finding. Les renvois mènent-ils
   à un texte qui dit la règle ? Les réglages MariaDB retirés sont-ils bien dits ailleurs (`depannage.tex`, `maintenance.tex`) ?
5. **Promesses.** Aucune phrase ne promet ce que Kesh, Docker ou le NAS ne fait pas. Les promesses fausses P1 à P9 de la fiche
   ont-elles toutes disparu, du `.tex` comme du PDF ?
6. **Manuel, PDF compris.** Compile une COPIE de `docs/manual` sous ton répertoire temporaire (`make admin` dans la copie),
   aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), cherche les références indéfinies et les débordements,
   et vérifie que les commandes et les valeurs se lisent telles qu'on les tape (guillemets, `$`, tirets).
7. **Guide de rédaction.** `python3 -I scripts/langage-clair.py mesure|structure|glossaire <fichier> --lignes 1-9999` ; voix
   active, impératif, concision, règle écrite une seule fois, ni version ni issue dans le corps, marqueurs uniques.
8. **Gardes et périmètre.** G18 (fragments remplacés, total 16 → 15) et G16 (e) (exemption retirée) : l'ajustement est-il prévu
   par la fiche (F12), et la garde garde-t-elle sa force ? Le changement de `configuration_transmise.rs` est-il justifié ?
   Aucun autre fichier de code, aucun compose, aucun `.env.example`, aucun PDF au diff. Greppe sur le dépôt les étiquettes
   retirées ou renommées.
9. **Le renvoi d'un message de démarrage.** Le Dev Agent Record signale qu'un avertissement de démarrage (mot de passe de base
   publié) renvoie au « manuel d'administration, § Passer à la 0.13.0 et § Changer un mot de passe MariaDB ». Ces sections
   existent-elles encore sous ces titres après la réécriture ? Si le renvoi est faux, c'est un finding (correctif hors
   périmètre : issue à proposer).
10. **Chiffres du Dev Agent Record** et de l'inventaire : recompte-les depuis la source.

## Interdits

- Aucune commande qui écrit dans le dépôt : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, de `sed -i`, de
  redirection vers un fichier du dépôt ; pas de `cargo`, `npm`, `docker` ; pas de `scripts/prepare-release.sh` ni d'autre
  script mutant. `make` seulement sur la copie. `scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`) est permis.
- Aucune écriture sur GitHub, aucun sous-agent, rien vers l'installation de production.

## Livrable

Un rapport écrit dans `/home/gcorbaz/devel/kesh-gate-logs/e77/77-18/revue-P1.md` (seule écriture permise) : décompte
**C / H / M / L** ; chaque finding avec sévérité, fichier, ligne, preuve citée et correctif proposé ; puis la liste des axes
**exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas. Un finding CRITICAL ou HIGH qui affirme une
absence se vérifie par `grep -nF` avant d'être rapporté.
