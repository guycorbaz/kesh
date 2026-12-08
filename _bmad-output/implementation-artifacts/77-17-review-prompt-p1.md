# Prompt de la revue de code P1 — story 77-17 (Prérequis système, Installation)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : la première passe d'une revue n'est jamais ciblée ni
confiée à Haiku. Le développement (Opus 5.5) a livré sur la branche `story/77-17-admin-installation`. Une garde de texte change (G25). Aucun code de
production, aucune migration, aucun E2E : la story change des `.tex`, deux pages du site et ses propres artefacts.

## Mission

Relis, en relecteur adversarial, le diff de la branche contre `origin/epic/77-documentation-langage-clair`
(`git diff origin/epic/77-documentation-langage-clair...HEAD -- docs/manual website`), c'est-à-dire :

- `docs/manual/fr/chapitres/administration/prerequis-systeme.tex` et `installation.tex` (réécrits, seize sections) ;
- les lignes voisines : `premier-demarrage.tex` (étiquette, encadrés des l. 23 et 39), `annexes.tex:36`,
  `a-propos-de-ce-manuel.tex`, `le-serveur-mcp.tex:125`, `sauvegarde-et-restauration.tex:596` ;
- `website/installer.html` et `website/en/install.html`.

Lis d'abord : `CLAUDE.md` (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*),
`docs/manual/guide-de-redaction.md`, `docs/agents-orchestration.md`, la fiche `77-17-admin-prerequis-installation.md` (AC1 à
AC14, F1 à F17, décisions de Guy, Dev Agent Record) et `77-17-inventaire-regles.md`.

## Axes (tous obligatoires ; déclare ceux que tu exerces et ceux que tu n'exerces pas)

1. **Règle par règle contre la source.** Pour chaque ligne possédée de l'inventaire, ouvre sa preuve (`docker-compose.yml`,
   `docker-compose.prod.yml`, `.env.example`, `release.yml`, `config.rs`, `bootstrap.rs`, `routes/setup.rs`,
   `routes/auth.rs`, `middleware/rate_limit.rs`, `exchange_rates/`, `http_client.rs`, `mail/echeance.rs`) et dis, ligne lue,
   si la phrase est vraie, complète et sans excès. Les règles fondées sur une épreuve se jugent au Dev Agent Record : l'épreuve
   racontée établit-elle la phrase ? Cherche en priorité R016 et R080 à R084 (calendrier des cours), R015, R018, R036, R039,
   R071, R072, R088.
2. **Le premier accès.** Suis les deux voies de S11 pas à pas, comme un lecteur pressé : y a-t-il un instant où Kesh est
   joignable du réseau sans administrateur ? Même question pour S5 (macvlan, `"8080:80"`), S12 à S16, les deux encadrés de
   `premier-demarrage.tex` et les deux pages du site. Aucun mode d'emploi pour abuser de l'écran, aucune route d'API nommée.
3. **Les gestes, dans l'ordre.** Chaque commande est-elle exécutable telle quelle, dans le bon dossier, avec le bon droit ?
   Le port lié convient-il aux deux voies et au proxy ? Un seul premier `up -d` par installation (AC4).
4. **Règles perdues.** Compare l'ancien texte (`git show 25ca98022:docs/manual/fr/chapitres/administration/<fichier>`) au
   nouveau : toute règle visible absente sans ligne « renvoi » ou « ✘ » à l'inventaire est un finding. Les renvois mènent-ils
   à un texte qui dit la règle ?
5. **Promesses.** Aucune phrase ne promet ce que Kesh, Docker, le proxy ou DSM ne fait pas. Les libellés de DSM n'ont été
   éprouvés par personne : le texte le laisse-t-il voir assez ?
6. **Manuel, PDF compris.** Compile une COPIE de `docs/manual` sous ton répertoire temporaire (`make admin user` dans la
   copie), aplatis le PDF (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) et vérifie les trois affirmations fausses du Contexte
   de la fiche, les renvois et l'absence de référence indéfinie. Regarde les pages des deux chapitres en image. Le PDF montre-t-il
   les guillemets, les tirets et les chevrons des commandes tels qu'on les tape ?
7. **Guide de rédaction.** `python3 -I scripts/langage-clair.py mesure|structure|glossaire <fichier> --lignes 1-9999` ; voix active,
   impératif, concision, règle écrite une seule fois, ni version ni issue dans le corps, marqueurs uniques.
8. **Périmètre et propagation.** Aucun fichier de code hors les exceptions de G25 (`textes_coherents.rs`, retrait justifié ?), aucun compose, aucun `.env.example`, aucun PDF au diff. Greppe
   `sec:traefik`, `traefik`, `localhost:8080`, `officiellement`, `Localhost uniquement` sur le dépôt ; les sites laissés
   sont-ils déclarés (F10, notes T5) ? Les deux pages du site disent-elles la même chose, et la même chose que S11 ?
9. **Chiffres du Dev Agent Record** et de l'inventaire : recompte-les depuis la source.

## Interdits

- Aucune commande qui écrit dans le dépôt : pas de `git commit`, `add`, `merge`, `checkout`, `stash`, de `sed -i`, de
  redirection vers un fichier du dépôt ; pas de `cargo`, `npm`, `docker` ; pas de `scripts/prepare-release.sh` ni d'autre
  script mutant. `make` seulement sur la copie. `scripts/langage-clair.py` (`mesure`, `structure`, `glossaire`) est permis.
- Aucune écriture sur GitHub, aucun sous-agent, rien vers l'installation de production.

## Livrable

Un rapport : décompte **C / H / M / L** ; chaque finding avec sévérité, fichier, ligne, preuve citée et correctif proposé ; puis
la liste des axes **exercés** et **non exercés**. Un « 0 finding » sans cette liste ne compte pas. Un finding CRITICAL ou HIGH
qui affirme une absence se vérifie par `grep -nF` avant d'être rapporté.
