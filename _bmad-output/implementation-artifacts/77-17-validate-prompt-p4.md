# Prompt de la passe de validation P4 — fiche 77-17 (Prérequis système, Installation)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : la P3 était Opus (0/0/4/9), remédiée (voir le Change
Log de la fiche, entrée P3 ; la tête de la branche est celle du commit de remédiation). Les P1 (Opus), P2 (Sonnet) et P3 (Opus)
ont alterné. Ne reprends pas les points écartés ou en attente de Guy : **Q2 (Traefik, S15), Q5 et Q6 attendent le Project
Lead** ; vérifie seulement que la fiche les écrit sans les trancher. Contrôle en particulier les remédiations P3 : ordre du
premier `docker compose up -d` (F8 bis, AC4, R61), règle R59 sur les six cas de `bootstrap.rs:20-30`, base et `DATABASE_URL`
du NAS (F15 bis, R60, `.env.example:43-48`), site corrigé (F17, `website/installer.html` et `website/en/install.html`), et
cherche les défauts **nés de ces remédiations** (renvois S8 devenus faux, comptes de règles, AC contradictoires).

## Mission

Valide, comme un relecteur adversarial, la fiche
`_bmad-output/implementation-artifacts/77-17-admin-prerequis-installation.md` (worktree de la branche
`story/77-17-admin-installation`, fusionnée avec `epic/77-documentation-langage-clair` à `4110a6b2e`, qui porte `main`
v0.25.1). Elle prépare la réécriture en langage clair de `prerequis-systeme.tex` et `installation.tex` du manuel
d'administration. **Rien ne se réécrit** : tu juges la fiche ; tu ne modifies aucun fichier du dépôt.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Ce qu'impose la production*, § *Review Iteration Rule*, § *Les cas rares s'écrivent*,
§ *Priorités des défauts*, § *Documentation à synchroniser*), `docs/manual/guide-de-redaction.md`, le fichier d'epic
`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-17, A3, A4 et les stories voisines 77-16,
77-18 à 77-22), la fiche `77-2-bienvenue-conseils.md` (modèle terminé), puis la fiche à valider et les deux chapitres actuels
(`docs/manual/fr/chapitres/administration/prerequis-systeme.tex`, `installation.tex`).

## Axes (tous obligatoires)

1. **Prémisses de code et de configuration.** Pour chaque ligne citée (relevé R01 à R61, F1 à F17 (F8 bis, F15 bis comprises), Contexte) :
   `docker-compose.yml`, `docker-compose.prod.yml`, `docker-compose.dev.yml`, `.env.example`, `.github/workflows/release.yml`
   et `ci.yml`, `config.rs`, `routes/setup.rs`, `routes/health.rs`, `routes/auth.rs`, `auth/bootstrap.rs`, `main.rs`,
   `mcp/reseau.rs`, `lib.rs`. Ouvre la ligne, dis si elle porte ce que la fiche affirme. Les lignes de `lib.rs`, `ci.yml`,
   `mise-a-jour-de-kesh.tex`, `sauvegarde-et-restauration.tex` et `premier-demarrage.tex` ont été recalées le 2026-12-08 :
   contrôle-les de près. Les autres fichiers sont censés être inchangés depuis `a3edf190c` (`git diff a3edf190c HEAD --stat --
   <fichier>`) : prouve-le.
2. **Étape 0 non jouable ici.** La fiche exige des épreuves sur installation jetable (version fixée, tag inexistant, montage
   `127.0.0.1:8080:80` avec proxy, tunnel SSH, `/setup` sous `http://localhost`, `KESH_PORT` et contrôle de santé). Tu n'as ni
   Docker ni accès au NAS : dis, épreuve par épreuve, si la fiche empêche d'écrire une phrase que l'épreuve n'a pas
   confirmée (formules « à éprouver » exécutables, repli écrit si l'épreuve échoue). Ne les lance pas.
3. **Promesses et chiffres sans preuve.** Cherche dans les deux chapitres, dans `annexes.tex` (administration) et dans la fiche
   toute affirmation qu'aucun fichier du dépôt n'établit (versions minimales, ressources, durées, modèles de NAS, libellés de
   DSM, « recommandé », « garanti », « sans risque ») que F5 et R01 à R61 ne trient pas. Les greps négatifs de la fiche
   portent-ils sur la phrase mot pour mot, et détectent-ils aujourd'hui quelque chose ?
4. **Règles visibles complètes.** Toute règle qu'un administrateur peut rencontrer à l'installation (refus de Compose, refus
   de démarrage, bornes, effet du cookie `Secure`, port, exposition au réseau, fenêtre de `/setup`, limiteur partagé, plafond
   d'import, 413 du proxy, délai de 105 secondes) figure-t-elle au relevé, avec son type (possédée, renvoi, ✘) et son
   marqueur ? Liste les omissions. Le relevé et les AC 5 et 7 se recomptent-ils (nombre de lignes, de marqueurs attendus, de
   renvois) ?
5. **Manuel, PDF compris.** Contrôle les affirmations contre `docs/manual/` : `.tex` des chapitres cités **et** PDF
   (`docs/manual/fr/admin-manual.pdf`, `user-manual.pdf`), aplati avant de greper :
   `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`. Le PDF du dépôt peut dater d'avant
   les sources : dis-le quand l'écart vient de là. Vérifie que les redites hors périmètre citées (T5, AC4, AC13) existent bien
   aux lignes données, et que les renvois prévus (`sec:env-vars`, `sec:mise-a-jour`, `sec:sauvegarde-avant-maj`,
   `sec:firewall`, `sec:lan-http-only`, `sec:paypal-api`, `sec:stripe-api`, `sec:dunning-settings-admin` s'il y a lieu) visent
   des étiquettes qui existent ou que la story pose.
6. **Étiquettes et gardes.** Les six étiquettes du Périmètre se conservent-elles dans le plan F1 (S1 à S17) ? Qui cite chacune
   (`grep -rn '\\ref{sec:…}'` sur tout le manuel, trois locales comprises) ? Les gardes `textes_coherents` (G2, G19, G25, G26,
   G29, G4, G5, G20) et `configuration_transmise` (G14 à G16, `crates/kesh-api/tests/common/manuel.rs`) tiennent-elles avec
   le plan, la sonde positive de l'AC10 est-elle exécutable telle qu'écrite ? Lis le code de ces gardes ; ne les lance pas.
7. **Périmètre et découpage.** Dix-sept sections pour deux chapitres : la règle de splitting préventif
   (`CLAUDE.md`) est-elle respectée, le recyclage de M2 (P3, né de la remédiation P2) et la variante simple proposée appelle-t-il une
   variante simple ? Les frontières avec les 77-16, 77-18 à 77-22 sont-elles nettes (pas de règle possédée deux fois ni par
   personne) ? Le fichier d'epic dit-il la même chose que la fiche ?
8. **Versions et release.** F12, AC9 et AC12 : fenêtre des quinze dernières versions (v0.25.1 à v0.17.7, vérifie
   `git tag --sort=-v:refname | head -15`), tri des mentions de version du corps, `\keshVersion` et URL de `v0.25.1`
   (G19). La fiche dit-elle juste de la migration de la 0.25.0 et de la sauvegarde d'avant la mise à jour (base, `.keshbackup`,
   dossier des documents) ? Les règles propres aux lots de paiement, au refus des frais de rappel sans compte et aux lots
   « inconnus » à l'import d'une sauvegarde tombent-elles vraiment hors des deux chapitres, comme la fiche le dit ?
9. **Cas rares et sécurité.** Un cas rare codé au-delà d'une phrase ? Les deux voies de fermeture de `/setup` (F8) et la
   question Q6 : la fiche décide-t-elle à la place du Project Lead ? Une faille atteignable depuis l'extérieur est P1
   (`CLAUDE.md`, § *Priorités des défauts*) : la fiche en laisse-t-elle une non signalée ?
10. **Chiffres.** Recompte chaque décompte (lignes des fichiers, phrases mesurées, marqueurs, règles, sections, étiquettes)
    depuis la source, avec son périmètre.

## Interdits

- Aucune commande qui écrit : pas de `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, pas de `sed -i`,
  `tee`, redirection `>` ou `>>` vers un fichier du dépôt, pas de `make`, `cargo`, `npm`, `docker`, pas de
  `scripts/prepare-release.sh` ni d'autre script qui modifie le dépôt. Écris seulement sous le répertoire temporaire de ta
  session.
- Aucune écriture sur GitHub (issue, commentaire, label) ; la lecture d'une issue par `gh issue view` est permise, une à la
  fois, 5 secondes entre deux appels. Aucun sous-agent.
- N'écris ni chapitre ni correctif : un finding se décrit, il ne se corrige pas.

## Rendu

Un rapport unique, en français, trié par sévérité (CRITICAL, HIGH, MEDIUM, LOW). Pour chaque finding : identifiant, fichier
et ligne lus (extrait cité), pourquoi c'est faux, remédiation proposée en une phrase. Tout finding CRITICAL ou HIGH qui
affirme l'**absence** d'un texte ou d'un code se prouve par `grep -nF` cité. Termine par le **compte par sévérité**
(`C/H/M/L`) et par la liste explicite des **axes exercés** et des **axes non exercés** (1 à 10), avec la raison de chaque axe
non exercé. Un « 0 finding » sans cette liste ne compte pas comme une passe ; l'orchestrateur reprendra lui-même les axes
déclarés non exercés.
