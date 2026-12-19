# Prompt de la passe de validation P1 — fiches 77-22b et 77-22c (Le serveur MCP)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : première passe, jamais ciblée, jamais Haiku ; les fiches ont été rédigées par Opus. Rien
n'a encore été remédié : **tout se cherche**. Les deux fiches portent sur le même fichier et se valident ensemble ; chaque finding nomme la fiche qu'il vise
(b, c, ou les deux).

## Mission

Valide, comme un relecteur adversarial, les fiches `_bmad-output/implementation-artifacts/77-22b-admin-mcp-serveur-outils.md` et
`77-22c-admin-mcp-envois-pas-a-pas.md`, et les sections `## 77-22b` et `## 77-22c` de l'inventaire commun `77-22-inventaire-regles.md` (worktree de la story,
branche `story/77-22-admin-securite-mcp`, partie de `origin/main` à `8a53d2e04`). Elles préparent la réécriture en langage clair du chapitre *Le serveur MCP* du
manuel d'administration (`docs/manual/fr/chapitres/administration/le-serveur-mcp.tex`) : la 77-22b, du serveur aux outils (B1 à B9b, `R1900`-`R1999`) ; la 77-22c,
des envois au pas à pas (B10 à B17, `R2000`-`R2099`). Elles sont issues de la scission de la 77-22 (`77-22-admin-securite-mcp.md`, superseded), décidée par Guy le
2026-12-19. **Rien ne se réécrit** : tu juges les fiches, tu ne touches à aucun chapitre ni à aucun fichier de production. La section `## 77-22a` (*Sécurité*) est
hors de cette passe : elle se valide après la v0.27.1.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Documentation à synchroniser*, § *Qualité du code* pour « Toute règle
visible s'écrit au manuel »), `docs/manual/guide-de-redaction.md` (points 5, 6, 13, 14, 15), la ligne 77-22 du fichier d'epic
`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md`, les fiches modèles `77-19a-admin-premier-acces.md` et `77-19b-admin-email-et-rappels.md`,
la fiche d'origine (pour les décisions Q1 à Q9), puis les deux fiches, l'inventaire et le chapitre actuel.

## Axes (déclare pour chacun : exercé ou non exercé, avec la preuve de ce que tu as lu)

1. **Inventaire contre le code.** Reprends **toutes les lignes classées autre chose que « vraie »** et un échantillon d'au moins vingt-cinq lignes « vraie » (dis
   lesquelles) parmi `M01`-`M84` : ouvre le fichier et la ligne cités, juge la classe et le sort. Une preuve qui ne dit pas ce qu'on lui fait dire est un finding.
2. **Scission.** Rejoue la preuve de couverture du § *Décompte* de l'inventaire (extraction par section, `diff` contre `seq`, `uniq -d`) : 41 + 43 lignes `M`,
   73 lignes `S`, 157 au total, sans perte ni doublon. Chaque ligne est-elle dans la bonne fiche (sa section B du plan) ? `M40` (l. 180, journal) en 77-22c, `M84` en
   77-22b : la répartition tient-elle ? Les plages de marqueurs (`R1800`-`R1899`, `R1900`-`R1999`, `R2000`-`R2099`) sont-elles écrites d'accord dans les trois fiches ?
3. **Règles omises.** Cherche au code les règles visibles du serveur MCP que ni le chapitre ni l'inventaire n'écrivent : `crates/kesh-api/src/mcp/*`,
   `routes/mcp*.rs`, `services/{cles_mcp,envois_mcp,prompts_mcp,poignees}.rs`, `crates/kesh-db/src/entities/mcp_*.rs`, `repositories/mcp_*.rs`, et l'écran
   (`frontend/src/lib/features/mcp-server/`). Une règle visible absente (refus, borne, droit) est un finding.
4. **Promesses et mentions.** Rejoue P14, P15 et P16 sur le chapitre aplati (`tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>'`) ; cherche toute autre promesse,
   « garanti », « recommandé », « pas encore », « à confirmer », version, numéro d'issue, nom de tiers, date de recette. La décision Q2 (aucun client nommé, titre
   « Configurer un client » gardé) est-elle appliquée partout, dans les deux fiches et l'inventaire ? Une règle visible vraie est-elle retirée à tort ?
5. **Plan.** Onze sections (77-22b) et huit (77-22c) : gabarit en trois parties, un concept par section (B10 et B11, B12 et B13 bien séparées ?), étiquettes à
   conserver et à poser (chacune existe-t-elle ou est-elle libre : `sec:mcp-garanties`, `sec:mcp-reparer-reglages`, `sec:mcp-masquage`, `sec:mcp-limites-envoi`,
   `sec:mcp-propositions`), titres cités hors du manuel (`l-agent-ia-et-le-serveur-mcp.tex`, catalogue `mcp-server-secret-client`). Le chapitre à moitié réécrit
   entre les deux livraisons pose-t-il un problème que la fiche n'écrit pas (cadre de fin, note « chapitres réécrits », renvois de la 77-22b vers des étiquettes que
   la 77-22c pose) ?
6. **Doublons et renvois.** Pour chaque ligne au sort « renvoi », le chapitre visé porte-t-il la règle ? Pour chaque ligne « garde », la valeur est-elle déjà écrite
   ailleurs (`grep -rniE` sur `docs/manual/fr` hors de `le-serveur-mcp.tex`) ? Les règles partagées entre b et c (24 h, 20 envois, la clé d'API qui contourne la
   validation, « un appel écrit en base ») s'écrivent-elles chacune une fois, dans une seule fiche, et l'autre y renvoie-t-elle ?
7. **Gardes de texte.** Lis (sans lancer `cargo`) `crates/kesh-api/tests/textes_coherents.rs` (G18 et ses trois fragments, G23 a, b et c, G26, G29),
   `tests/mcp_matrice_manuel.rs`, et tout autre lecteur du manuel d'administration assemblé (`grep -rn "admin-manual\|le-serveur-mcp" crates/*/tests`) : les fiches
   les nomment-elles tous, et chacune dans la bonne fiche ? Un fragment exigé que le plan ferait disparaître est un finding.
8. **Marqueurs.** Les plages `R1900`-`R2099` sont-elles libres ? Rejoue `grep -rhoE "% R[0-9]+" docs/manual/fr | sort -t R -k2 -n | tail -3` et un `git grep` des
   refs distantes (`git for-each-ref refs/remotes/origin`) sur `docs/manual` et les fiches `77-*` et `110-*`.
9. **Recoupements et ordre.** Les tableaux des recoupements sont-ils complets et justes ? Lis `git diff origin/main...origin/epic/110-corrections-0271` et
   `origin/epic/80-baux-loyers` contre `le-serveur-mcp.tex` (lecture seule) : un conflit ou une règle changée manque-t-il ? La décision Q7 (b et c avancent sans
   attendre l'Epic 110) tient-elle au code ?
10. **Issues.** `gh issue list --state all --search "<mots>"` (lecture seule : MCP, envoi, prompt, filtre d'adresse, Origin) : une issue ouverte couvre-t-elle une
    règle des fiches ? Les états cités (#759, #773 ouvertes ; #528, #811, #812 fermées) sont-ils exacts ?
11. **Manuel, PDF compris.** Compare le manuel (`docs/manual/fr/`) au code et aux fiches, **PDF compris** : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`
    aplati **avant** de greper (et `user-manual.pdf` pour le chapitre *L'agent IA et le serveur MCP* du manuel utilisateur). Cherche les autres chapitres qui disent
    autre chose que les fiches sur le serveur MCP.
12. **AC, tâches, décomptes.** Chaque AC est-il vérifiable par une commande, et la commande rend-elle ce qu'on dit (rejoue les sondes positives des AC1 et AC2 des
    deux fiches) ? Recompte tout décompte depuis la source, avec son périmètre (41 et 43 lignes, 3 et 1 omises, 240 et 178 phrases par
    `python3 -I scripts/langage-clair.py mesure le-serveur-mcp.tex --lignes 1-183` puis `184-9999`).

## Interdits

Aucun `.tex`, aucun code, aucun PDF, aucun catalogue, aucune fiche modifiés. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, `kill`, **ni**
`scripts/prepare-release.sh`, `scripts/test-fast.sh`, `scripts/gate-ci.sh` ni aucun script qui écrit ; **aucune** écriture sur GitHub (`gh issue create`, `comment`,
`close`, `edit`, `label`) ; pas de sous-agent ; rien sous `/tmp` (`TMPDIR=kesh-gate-logs/e77/77-22/tmp`). Lecture seule : `grep`, `git log/diff/show/grep`,
`gh ... list/view`, `python3 -I scripts/langage-clair.py`, `pdftotext` vers la sortie standard. Le seul fichier que tu écris est ton rapport :
`kesh-gate-logs/e77/77-22/validation-bc-p1.md` (dossier frère du dépôt).

## Rendu

Trie les findings par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec : fiche visée (b, c ou les deux), fichier et ligne de la fiche ou de l'inventaire, preuve
citée (extrait du code ou du manuel, avec sa ligne), correction proposée. Termine par le **compte C/H/M/L par fiche** et la **liste des axes exercés et non
exercés** (un « 0 finding » sans cette liste ne compte pas comme passe). Tu relis tes propres affirmations d'absence : un finding CRITICAL ou HIGH qui affirme qu'un
code manque se vérifie par `grep -nF` avant d'être rendu, extrait cité.
