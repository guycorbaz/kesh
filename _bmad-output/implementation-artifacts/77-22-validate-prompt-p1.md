# Prompt de la passe de validation P1 — fiche 77-22 (Sécurité, Le serveur MCP)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : première passe, jamais ciblée, jamais Haiku ; la fiche a été rédigée par Opus. Rien n'a encore
été remédié : **tout se cherche**.

## Mission

Valide, comme un relecteur adversarial, la fiche `_bmad-output/implementation-artifacts/77-22-admin-securite-mcp.md` et son inventaire `77-22-inventaire-regles.md`
(worktree de la story, branche `story/77-22-admin-securite-mcp`, partie de `origin/main` à `8a53d2e04`). Elle prépare la réécriture en langage
clair des chapitres *Sécurité* et *Le serveur MCP* du manuel d'administration (`docs/manual/fr/chapitres/administration/securite.tex` et `le-serveur-mcp.tex`) et
propose sa propre scission en trois stories (Q1). **Rien ne se réécrit** : tu juges la fiche, tu ne touches à aucun chapitre ni à aucun fichier de production.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Documentation à synchroniser*,
§ *Cadence* pour la règle « une fiche dont le code change dans un epic qui n'est pas encore dans `main` »), `docs/manual/guide-de-redaction.md` (points 5, 6, 13, 14,
15), le fichier d'epic `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-22), les fiches modèles `77-19a-admin-premier-acces.md`
et `77-23-admin-monitoring-conformite.md`, puis la fiche à valider, son inventaire et les deux chapitres actuels.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Reprends au moins **toutes les lignes classées autre chose que « vraie »** et un échantillon d'au moins trente lignes « vraie »
   (dis lesquelles) parmi S01-S73 et M01-M84 : ouvre le fichier et la ligne cités, juge la classe et le sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un
   finding. Contrôle en particulier **P1** (S08 : la rotation de `KESH_JWT_SECRET` ne ferme pas les sessions) en lisant `crates/kesh-db/src/repositories/refresh_tokens.rs`,
   `crates/kesh-api/src/routes/auth.rs` (`refresh`, `login`) et le client du frontend (`frontend/src/lib/shared/utils/api-client.ts`) : le renouvellement automatique
   reprend-il vraiment la session après un 401 ? Recompte : 73 + 84 = 157 lignes ; 10 + 4 = 14 lignes *(omise)*.
2. **Règles omises.** Cherche au code les règles visibles que ni les chapitres ni l'inventaire n'écrivent : connexion (blocage, messages, `429`), mot de passe
   oublié, cookies, en-têtes posés par Kesh (`middleware/csp.rs`), clés d'API (`routes/api_keys.rs`, `auth/api_key.rs`, gardes des handlers), rôles
   (`lib.rs` : `admin_routes`, `comptable_routes`, `authenticated_routes`), journal d'audit, serveur MCP (`mcp/*`, `routes/mcp*.rs`, `services/{cles_mcp,envois_mcp,prompts_mcp}.rs`,
   `crates/kesh-db/src/entities/mcp_*.rs`). Une règle visible absente est un finding (CLAUDE.md, *Toute règle visible s'écrit au manuel*).
3. **Promesses.** Rejoue P1 à P16 sur les deux chapitres (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>'`) ; cherche toute autre promesse, « garanti »,
   « recommandé », « obligatoire », « pas encore », « à confirmer », version, numéro d'issue, citation de loi, nom de tiers, date de recette. La fiche en
   oublie-t-elle une ? En retire-t-elle une vraie (jamais retirer une règle visible vraie : une borne, un refus, un droit) ?
4. **Plan.** Douze sections (plus A9b) et dix-sept sections : gabarit en trois parties, un concept par section (B10 et B11, B12 et B13 sont-elles bien séparées ?
   A7 porte-t-elle trop ?), étiquettes à conserver et à poser (chacune existe-t-elle ou est-elle libre ?), titres cités hors du manuel (manuel utilisateur
   `l-agent-ia-et-le-serveur-mcp.tex`, catalogue `mcp-server-secret-client`), ce qui déménage (S12, S24 vers `sec:maj-0-17-4`).
5. **Doublons et renvois.** Pour chaque ligne au sort « renvoi », le chapitre visé porte-t-il réellement la règle (`configuration.tex` R909 à R1000,
   `installation.tex`, `premier-demarrage.tex`, `monitoring-et-logs.tex`, `conformite-legale-suisse.tex` C1 à C3) ? Pour chaque ligne « garde », la valeur est-elle
   déjà écrite ailleurs (`grep -rniE` sur `docs/manual/fr` hors des deux fichiers) ? Une règle gardée en double est un finding (décision de Guy du 2026-12-15).
6. **Gardes de texte.** Lis (sans lancer `cargo`) `crates/kesh-api/tests/textes_coherents.rs` (G18 et ses fragments, G19, G23, G25, G26, G29),
   `tests/audit_route_registry.rs`, `tests/mcp_matrice_manuel.rs`, `tests/configuration_transmise.rs`, et tout autre lecteur du manuel d'administration assemblé
   (`grep -rn "admin-manual" crates/*/tests`) : la fiche les nomme-t-elle tous (Dc7) ? Une garde omise, ou un fragment exigé que le plan ferait disparaître, est un finding.
7. **Marqueurs.** La plage `R1800`-`R2099` est-elle libre ? Rejoue `grep -rhoE "% R[0-9]+" docs/manual/fr | sort -t R -k2 -n | tail -3` et un `git grep` des refs
   distantes (`git for-each-ref refs/remotes/origin`) sur `docs/manual` et les fiches `77-*` et `110-*` ; la réserve `R1756`-`R1770` et les plages de l'Epic 110 sont-elles
   respectées ? Les marqueurs conservés (`R1270`-`R1277`, `R1272b`, `R1280`, `R1284`, `R1511`-`R1514`) sont-ils tous listés, et le motif de l'AC1 les lit-il ?
8. **Recoupements et ordre.** Le tableau des recoupements est-il complet et juste ? Lis `git diff origin/main...origin/epic/110-corrections-0271`,
   `origin/epic/70-factures-recurrentes`, `origin/epic/80-baux-loyers` et `origin/epic/107-nettoyage-0270` contre les deux fichiers : un conflit ou une règle changée
   manque-t-il ? La règle de CLAUDE.md (*Cadence*) est-elle bien appliquée à l'Epic 110 (Dc5, Q7) ?
9. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule : session, mot de passe, clé API, MCP, journal d'audit, proxy, blocage) : une issue ouverte
   couvre-t-elle une règle de la fiche ? Une promesse retirée avait-elle une issue ? Les états cités (#173, #431, #538, #541, #759, #773, #1964 ouvertes ;
   #167, #528, #811, #812 fermées) sont-ils exacts ?
10. **Manuel, PDF compris.** Compare le manuel (`docs/manual/fr/`) au code et à la fiche, **PDF compris** : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`
    aplati **avant** de greper (et `user-manual.pdf` pour les renvois du manuel utilisateur). Cherche les autres chapitres qui disent autre chose que la fiche sur
    la rotation du secret, le blocage des connexions, les clés d'API, les rôles, le journal d'audit ou le serveur MCP.
11. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande, et la commande rend-elle ce qu'on dit (rejoue les sondes positives de l'AC1 et de
    l'AC2) ? Recompte tout décompte de la fiche depuis la source, avec son périmètre (157 lignes, 14 omises, 678 phrases, 242 au-dessus du seuil, 44 et 23 mentions
    de version, 28 mentions du client nommé, seize promesses).
12. **Scission et questions.** La scission proposée (Q1) est-elle cohérente avec la règle de splitting et la borne « huit à dix heures » de CLAUDE.md ? Q2 à Q9 : la
    recommandation est-elle sûre ? Une décision que la fiche prend seule revient-elle au Project Lead ?

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue, aucune fiche modifiés. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, `kill`, **ni**
`scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh` ni aucun script qui écrit ; **aucune** écriture sur GitHub (`gh issue create`, `comment`,
`close`, `edit`, `label`) ; pas de sous-agent ; rien sous `/tmp`. Lecture seule : `grep`, `git log/diff/show/grep`, `gh ... list/view`,
`python3 -I scripts/langage-clair.py`, `pdftotext` vers la sortie standard. Le seul fichier que tu écris est ton rapport :
`kesh-gate-logs/e77/77-22/validation-p1.md` (dossier frère du dépôt).

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fichier et ligne de la fiche ou de l'inventaire, preuve citée (extrait du code ou du
manuel, avec sa ligne), correction proposée. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne
compte pas comme passe). Tu relis tes propres affirmations d'absence : un finding CRITICAL ou HIGH qui affirme qu'un code manque se vérifie par `grep -nF` avant
d'être rendu, extrait cité.
