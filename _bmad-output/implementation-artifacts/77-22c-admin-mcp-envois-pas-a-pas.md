# Story 77-22c : Manuel d'administration, « Le serveur MCP », des envois au pas à pas (#1507)

Status: done

*Fiche issue de la scission de la 77-22 (`77-22-admin-securite-mcp.md`, superseded), décidée par Guy le 2026-12-19 (courriel de 13 h 58, « D'accord avec tes
recommandations », Q1). Rédigée le 2026-12-19 (Opus 5.5) dans le worktree `kesh-77-22`, branche `story/77-22-admin-securite-mcp` (partie de `origin/main` à
`8a53d2e04`). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.** Inventaire : section
`## 77-22c` de `77-22-inventaire-regles.md` (lignes `M40`, `M42`-`M83`, `M86`). Clé de `sprint-status.yaml` : `77-22c-admin-mcp-envois-pas-a-pas`. **Avance tout de
suite** (décision de Guy du 2026-12-19, Q7) : l'Epic 110 touche **une règle de ces sections** : sous la case *Serveur activé*, il ajoute l'avis « Modification non enregistrée : … »
(`mcp-server-state-pending-on` et `-off`, `McpSettingsSection.svelte`), que décrit l'étape 1 de B17 (M74) ; voir § *Recoupements* et l'étape 0. Sœurs : `77-22a-admin-securite.md` (*Sécurité*) et
`77-22b-admin-mcp-serveur-outils.md` (même fichier, sections précédentes ; **validées ensemble**, prompt commun `77-22bc-validate-prompt-p1.md`).*

## Story

En tant qu'administrateur qui branche un agent IA, je veux savoir ce que je valide avant que des données partent, quelles limites bornent un envoi, comment
gérer les prompts et les propositions d'un agent, ce qui est journalisé, ce qu'un client mal configuré reçoit, et comment brancher un agent pas à pas, afin de ne
rien laisser sortir de mes livres sans le vouloir.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et qu'elle s'écrive une fois.

## Périmètre exact

Les sections B10 à B17 du chapitre *Le serveur MCP* (`docs/manual/fr/chapitres/administration/le-serveur-mcp.tex`, l. 184 à 312 à `8a53d2e04` (`wc -l` : 312 lignes) : de « Les envois du
serveur MCP » à la fin du chapitre), **plus** le paragraphe de la l. 180 (M40, journal d'un rapport, qui va à B14 ; la 77-22b le laisse en place tel quel), **plus**
le cadre de fin du chapitre (la 77-22b pose un `\keshfintroisparties` provisoire avant B10 : la 77-22c le **déplace** en fin de chapitre, T2).

| Étiquettes à conserver | Citées par |
|---|---|
| `sec:mcp-envois` | `premier-demarrage.tex:383`, `sauvegarde-et-restauration.tex:792, 799` |
| `sec:mcp-prompts` | `premier-demarrage.tex:383` |
| `sec:mcp-journal`, `sec:mcp-erreurs`, `sec:mcp-client`, `sec:mcp-brancher` | internes (et renvois de la 77-22b, Dc11) |

(Relevé : `grep -rnoE "sec:mcp[a-z-]*" docs/manual/fr --include=*.tex`, hors `le-serveur-mcp.tex`, à `8a53d2e04`. `sauvegarde-et-restauration.tex:792, 799` cite
aussi `sec:mcp-activer` et `sec:mcp-cles` à la l. 799 seulement (la l. 792 ne cite que `sec:mcp-envois`), et `mise-a-jour-de-kesh.tex:55, 60` cite `sec:mcp-cles` : étiquettes de la 77-22b.)

**Titre cité hors du manuel, à garder mot pour mot** (décision de Guy du 2026-12-19, Q2) : « Configurer un client » (message de l'écran `mcp-server-secret-client`,
`crates/kesh-i18n/locales/fr-CH/messages.ftl:4491`, et ses trois sœurs).

**Étiquettes à poser** (libres sur `docs/manual` de `HEAD`, relevé du 2026-12-19) : `sec:mcp-limites-envoi` (B11, visée par la 77-22b), `sec:mcp-propositions`
(B13).

**Plus** : `\keshfintroisparties` à la fin du chapitre ; une ligne de la note « chapitres réécrits » (`a-propos-de-ce-manuel.tex:65-75`) pour *Le serveur MCP*
(`\S\ref{sec:mcp}`), le chapitre étant complet à cette livraison ; la section `## 77-22c` de l'inventaire commun. **Annexe** : aucune entrée (les versions retirées,
0.15.0 à 0.18.0, sont hors de la fenêtre des quinze dernières versions).

**Hors périmètre** : B1 à B9b (77-22b) ; *Sécurité* (77-22a) ; la sauvegarde et la restauration (77-20) ; le manuel utilisateur ; le code et les catalogues de
l'écran (relevés seulement, T5).

**Marqueurs `% R…`** : **`R2000`-`R2099`** (plage d'accord des trois fiches : 77-22a `R1800`-`R1899`, 77-22b `R1900`-`R1999`, 77-22c `R2000`-`R2099`). Relevé du
2026-12-19 : aucun `R2xxx` dans `docs/manual` ni sur les refs distantes (`kesh-gate-logs/e77/77-22/marqueurs-refs.log`).

## Contexte relevé (à `8a53d2e04`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure le-serveur-mcp.tex --lignes 184-9999`) : **178 phrases**, 65 au-dessus du seuil, la plus longue de
  93 mots (l. 296), 1 paragraphe de plus de cinq phrases. **Taille** : 44 lignes d'inventaire (M40, M42-M83, M86), **183 phrases à reprendre** : 178 sur les l. 184 à
  312 plus 5 sur la l. 180 (M40, paragraphe laissé en place par la 77-22b).
- **Mentions hors manuel dans ces lignes** : le client MCP nommé (la plupart des 28 mentions du chapitre), sa version, ses commandes et ses fichiers ; deux récits de
  recette datés (27 et 28 octobre 2026) ; Traefik (l. 279) ; versions 0.16.0, 0.17.5, 0.18.0 ; #773, #811.

## Faussetés, promesses et réserves trouvées (retirées sans issue)

| # | Texte | Pourquoi |
|---|---|---|
| P15 | « La réinitialisation… voir le paragraphe de la réinitialisation, dans la configuration de la société (`sec:configuration`) » (M65, l. 251) | **renvoi inexact** : la procédure de réinitialisation est à `sec:sortir-demonstration` (R1063 à R1069) ; `configuration.tex` ne contient aucun « MCP ». **Seul le renvoi de la procédure change** : les effets de la réinitialisation sur le serveur, les clés, les envois et les prompts restent écrits en B4, B5, B10 et B12 (`premier-demarrage.tex:383` y renvoie) |
| P16 (partie) | Réserves « à confirmer », « vraisemblablement », « non éprouvé » (M44, M78, M79, et l. 279-308) | **sans objet** : le manuel décrit ce que fait Kesh, non ce qu'un client tiers fait ou ferait |

Retirés aussi : les deux récits de recette datés (M69, M73), le client nommé et ses commandes (M70, M71, M76, M77), Traefik (M69), les versions et numéros d'issue
du corps. Ni issue ni ligne de dette (règle du 2026-12-05).

## Décisions de Guy du 2026-12-19 appliquées à cette fiche

- **H2 (courriel de Guy du 2026-12-19, 14 h 42, « J'accepte »)** : les limites de conception de B11 et B13 (clé dispensée, clé d'API, agent qui pilote le navigateur,
  caractère visible trompeur, version approuvée qui ne se défait pas) **restent au manuel**, en **comportement et geste protecteur seulement**, sans analyse d'attaque ni
  scénario. Les défauts à corriger vont à l'audit de sécurité (« retiré du manuel, renvoyé à l'audit de sécurité (décision de Guy du 2026-12-19) ») ; aucun ne relève de
  cette fiche. **Chaque limite gardée porte son geste** (arbitrage de l'orchestrateur, validation P2) : clé dispensée (ne dispenser qu'en connaissance de cause) ; clé d'API
  (ne pas la donner au même agent, B3) ; agent qui pilote le navigateur (ne pas lui confier une session d'Administrateur) ; caractère visible trompeur (**lire le texte montré
  et refuser l'envoi qui paraît étrange**, le bouton *Refuser* existant) ; version approuvée (la parade de M64).
- **Q2** : **le client MCP n'est plus nommé**. B16 dit ce qu'un client doit envoyer (adresse exacte, transport HTTP, en-tête `Authorization: Bearer`) et la règle de
  prudence (ne jamais versionner la clé ; protéger le fichier où le client la garde ; que la clé ne reste pas dans l'historique du terminal). **Le titre
  « Configurer un client », que l'écran cite, est gardé.** Le texte de l'écran (`mcp-server-secret-client`, « portée locale ou utilisateur », `.mcp.json`) est
  relevé pour une issue (T5), non modifié.
- **Q7** : la fiche avance tout de suite.

## Décisions de la fiche (à confirmer par la validation)

- **Dc2c — Plan** : huit sections, trois parties chacune ; les `\paragraph` disparaissent.

  | # | Section | Contenu | Lignes |
  |---|---|---|---|
  | B10 | Valider un envoi (`sec:mcp-envois`) | l'accusé, l'écran, **un tableau des trois gestes**, qui valide, sauvegarde et réinitialisation ; l'action d'audit en renvoi à B14 | M42-M46, M49, M52 |
  | B11 | Les limites d'un envoi (`sec:mcp-limites-envoi`, **neuve**) | échéance (24 h), nombre en attente (20), tailles (tableau), caractères invisibles, ce qui part sans validation, ce que la validation ne couvre pas (limites de conception : comportement et **geste protecteur** — clé dispensée : ne dispenser qu'en connaissance de cause ; agent qui pilote le navigateur : ne pas lui confier une session d'Administrateur ; caractère visible trompeur : lire le texte montré et *Refuser* l'envoi qui paraît étrange —, sans scénario) ; la clé d'API qui contourne la validation **en renvoi à B3** (77-22b) | M47-M48, M50-M51 |
  | B12 | Les prompts (`sec:mcp-prompts`) | standards, bornes du nom, de la description et du texte (omises, tableau), **refus : nom déjà pris, description vide, texte vide (M86, omise)**, l'écran, l'historique, invisibles, revenir au standard, sauvegarde (renvoi corrigé vers `sec:sortir-demonstration`, P15) | M53-M57, M62-M63, M65, M86 |
  | B13 | Les propositions d'un agent (`sec:mcp-propositions`, **neuve**) | proposer, approuver, refuser, recharger (cas rares en une phrase chacun), la marque, la version approuvée qui ne se défait pas et les gestes qui protègent (comportement et gestes, sans scénario) | M58-M61, M64 |
  | B14 | Ce qui est journalisé (`sec:mcp-journal`) | **tableau** action, quand, ce qu'elle porte ; la consultation d'un rapport (M40) ; ce qui ne s'écrit pas ; une entrée non écrite arrête la réponse ; « un appel écrit en base » en renvoi à B3 | M40, M66-M67 |
  | B15 | Ce que voit un client mal configuré (`sec:mcp-erreurs`) | **tableau `keshrefus`** (réponse, pourquoi, que faire) ; B2 (77-22b) y renvoie | M68 |
  | B16 | Configurer un client (`sec:mcp-client`, **titre conservé**) | ce qu'un client doit envoyer ; ne jamais versionner la clé ; protéger le fichier où le client la garde ; historique du terminal ; **aucun client nommé** (Q2) | M69-M72 |
  | B17 | Brancher un agent, pas à pas (`sec:mcp-brancher`) | les dix étapes, sans récit de recette ni observation d'un client ; « Après une restauration » en une phrase de renvoi vers B4, B5, B10, B12 | M73-M83 |

- **Dc3 — Une règle s'écrit une fois.** 24 h et 20 envois : en B11 seulement (B6 et la l. 103 actuelle y renvoient) ; la clé d'API qui contourne la validation et
  « un appel écrit en base » : en B3 (77-22b), ici en renvoi. **Relevé fermé des lignes « garde »** à l'étape 0 (méthode de la 77-19a, Dc13).
- **Dc4 — Aucune version, aucun numéro d'issue, aucun nom de tiers, aucune date de recette** dans le corps.
- **Dc6 — Marqueurs** : une règle possédée porte `% R2000`…`% R2099` ; une règle de renvoi ou une étape n'en a pas. Le contrôle compare deux ensembles.
- **Dc7 — Gardes de texte** : **G26** (aucun nom de tiers nouveau) ; **G29** ; le titre « Configurer un client » mot pour mot ; **G25** (voir Q-a ci-dessous). La garde
  G23 (c) lit le catalogue de l'écran, non le manuel : elle n'est pas touchée.
- **Q-a (arbitrage de l'orchestrateur, 2026-12-19) — la garde G25 et `.mcp.json`.** `crates/kesh-api/tests/textes_coherents.rs` porte, dans `G25_EXCEPTIONS`
  (`[ExceptionG25; 10]`, l. 3264), l'exception `ExceptionG25 { fichier: "docs/manual/fr/admin-manual.tex", extrait: "racine du projet", lignes: 1 }`, motif
  « dépôt de Claude Code, `.mcp.json` (:3616) » (texte exact du code, cité ici comme texte à retirer ; l. 3314-3319 à `ccebd1d50`). Le seul site est `le-serveur-mcp.tex:289` (la ligne `--scope project`, que M71 retire, B16) ;
  quand le compte tombe à 0, le test rougit (« exception périmée … n'excuse plus aucune occurrence », l. 3667). **On retire l'exception, sans garder de phrase
  « racine du projet »** : dans le **même commit** que le retrait de `.mcp.json` (B16, T2), la table passe à `[ExceptionG25; 9]` et `textes_coherents` tourne. C'est une
  édition de test, sans code de production ; le relevé des gardes de la 77-22c est donc G25, G26, G29, G18, G23 a et b.
- **Dc9 — Le pas à pas (B17) décrit l'écran actuel** : chaque texte cité se relit au catalogue fr-CH par clé, mot pour mot, à l'étape 0 ; ce que fait un client tiers
  ne s'écrit pas (Q2). Une épreuve sur installation jetable est souhaitable (AC7) ; à défaut, la fiche dit « non éprouvé », le manuel ne le dit pas.
- **Dc11 — Ordre avec la 77-22b** : la 77-22c se développe sur la tête de la 77-22b ; renvois **par étiquette seulement**.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-22b** (même fichier) | B2 → B15, B5 → B14, B6 → B11 ; B3 porte la clé d'API et « un appel écrit en base » | `sec:mcp-limites-envoi` posée ici ; renvois vers B3 par `sec:mcp-garanties` (posée par la 77-22b) ; **le renvoi de B6 (provisoirement `sec:mcp-envois` dans la 77-22b) est re-pointé ici vers `sec:mcp-limites-envoi`** (T3b, AC13) ; la l. 180 (M40) reste en place jusqu'ici |
| **77-19a** (livrée) | `premier-demarrage.tex:383` renvoie à `sec:mcp-prompts` et `sec:mcp-envois` (et à `sec:mcp-cles`, `sec:mcp-activer` de la 77-22b) | étiquettes conservées |
| **77-20** (à venir) | `sauvegarde-et-restauration.tex:792, 799` citent `sec:mcp-envois` (et `sec:mcp-activer`, `sec:mcp-cles`, de la 77-22b) | étiquette conservée ; la sauvegarde des envois et des prompts en une phrase ici, la procédure là |
| **77-21** (à venir) | `mise-a-jour-de-kesh.tex:55, 60` citent `sec:mcp-cles` (étiquette de la 77-22b) ; aucune citation de `sec:mcp-prompts` | étiquette conservée |
| **77-18** (livrée) | `sec:sortir-demonstration` (R1063 à R1069) | renvoi de la procédure corrigé (P15) ; les effets sur le serveur MCP restent écrits ici |
| **77-23** (livrée) | `sec:mcp-journal-filtre` (trace du filtre, M80) | renvoi |
| **Écran du serveur MCP** (code) | `mcp-server-secret-client` (quatre catalogues) cite « § Configurer un client » et `.mcp.json` | titre gardé ; texte de l'écran relevé pour une issue (T5), **non modifié** |
| **Epic 110** (sur sa branche) | la 110-7 ajoute sous la case *Serveur activé* l'avis « Modification non enregistrée : le serveur sera activé / désactivé à l'enregistrement » (`McpSettingsSection.svelte`, +17 ; catalogue fr-CH) ; l'étape 1 de B17 (M74, l. 299) décrit les textes sous la case avant et après l'enregistrement | lue à l'étape 0 contre `origin/epic/110-corrections-0271` ; l'avis se cite mot pour mot, ou renvoi à B4 (M09, 77-22b) ; la fiche suit `main` si l'Epic 110 y est entré |
| **Epic 80** (sur sa branche) | 2 lignes de `le-serveur-mcp.tex` : la l. 55 (B4b, portée par la 77-22b) et la **l. 311 (B17, portée par la 77-22c)** ; la règle de refus d'une restauration (table manquante ou inconnue, renvoi au paragraphe *Compatibilité*) | M83 (« tables compatibles ») s'aligne dessus à l'étape 0 ; à l'entrée de l'Epic 80 dans `main`, l'intégrateur reporte |
| **Garde G25** (`textes_coherents.rs`) | l'exception « racine du projet » ne sert qu'à `--scope project` (B16) | retirée avec `.mcp.json` (Q-a, Dc7, T2) |
| **Issues nommées par le texte** | #773 (P3, ouverte), #811 (fermée) | règles sans numéro ; aucune issue ouverte ni fermée ici |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à la section `## 77-22c` de l'inventaire. Marqueurs, comme deux ensembles :
  `grep -oE '%.*' le-serveur-mcp.tex | grep -oE '\bR20[0-9]{2}\b' | sort -u` égale la table des marqueurs de la 77-22c. P15 et P16 (M44, M78, M79) n'existent plus :
  `grep -niE "à confirmer|vraisemblablement|non éprouvé|observé|sec:configuration"` sur les sections B10 à B17 ne rend que des usages justifiés par écrit (**sonde
  positive** : sur le fichier d'avant, au moins les lignes 192, 251, 279, 296, 301 à 303, 305, 308, 311).
- **AC2 — Aucune version, aucune issue, aucun tiers, aucune date de recette** dans B10 à B17 : `grep -nE "\\bv?0\\.1[5-8]\\.[0-9]\\b|\\\\#[0-9]{2,4}|octobre 2026|2\\.1\\.312|2026-07-28"` :
  zéro ; `grep -niE "Claude|Traefik|\\.claude|\\.mcp\\.json|HISTCONTROL|MAX_MCP"` : zéro.
- **AC3 — Les trois parties, le langage clair**, mesurés sur les lignes de B10 à B17 : aucune phrase au-dessus de 25 mots (20 dans une étape), aucun paragraphe de
  plus de cinq phrases, aucun terme à éviter, aucune partie manquante, aucun `\paragraph`. **Sur le chapitre entier** (b et c livrées) : `structure` sans erreur,
  `\keshdebuttroisparties` et `\keshfintroisparties` une fois chacun.
- **AC4 — Les étiquettes et le titre.** Celles de § *Périmètre exact* résolvent ; `sec:mcp-limites-envoi` et `sec:mcp-propositions` existent ; tout `\ref` vise une
  étiquette qui existe ; `grep -cF "\\subsection{Configurer un client}"` = 1.
- **AC5 — Pas de doublon.** Après `sed 's/~/ /g;s/\\_/_/g'` (le fichier écrit « 24 heures » à la l. 103 et « 24~heures » à la l. 206 : sans la normalisation du `~`, le
  compte varie de 1 à 2) : « 24 » heures et « 20 » envois une fois chacun dans `le-serveur-mcp.tex` (B11) ; la clé d'API qui contourne la
  validation une fois dans le fichier (B3). Relevé fermé (Dc3).
- **AC6 — Toute règle visible s'écrit.** Les bornes des prompts (M55, tableau) et leurs refus (M86 : nom déjà pris, description vide, texte vide), les tailles d'un envoi (M47, tableau), les réponses du transport (M68, tableau), qui
  valide (M49).
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (catalogue fr-CH par clé, `mcp/textes.rs`), espaces et accents compris ; le pas à
  pas a été joué sur une installation jetable avec un client HTTP (jamais la base du NAS), ou est écrit « non éprouvé » dans la fiche, non dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (**G25 sans l'exception « racine du projet », la table à 9 entrées**, G26, G29, et G18, G23 a et b toujours verts) ;
  `mcp_matrice_manuel` vert ; `configuration_transmise` vert.
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt, sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « Claude Code 2.1.312 »,
  « Traefik », « recette du 28 octobre » ; il dit les bornes des prompts. Base « avant » : le PDF du dépôt, aplati.
- **AC11 — La note.** La note « chapitres réécrits » liste *Le serveur MCP* (`\S\ref{sec:mcp}`), une fois.
- **AC12 — Pas d'E2E.** Documentation : gardes de texte et compilation seulement.
- **AC13 — Le renvoi de B6.** Dans B6 (livrée par la 77-22b), le `\ref` vise `sec:mcp-limites-envoi` : `grep -c 'ref{sec:mcp-limites-envoi}'` sur la section B6
  rend 1 ; plus aucun `\ref{sec:mcp-envois}` ne tient lieu de renvoi aux limites.
- **AC14 — La garde G25.** `grep -c 'extrait: "racine du projet"' crates/kesh-api/tests/textes_coherents.rs` rend 0, et `grep -cF "racine du projet"` sur
  `le-serveur-mcp.tex` rend 0 (sonde positive : 1 sur le fichier d'avant, l. 289).
- **AC15 — Le geste de chaque limite de B11** (arbitrage de l'orchestrateur) : dans « ce que la validation ne couvre pas », chaque puce (clé dispensée, clé d'API en
  renvoi à B3, agent qui pilote le navigateur, caractère visible trompeur) se termine par ce que l'administrateur fait. Sonde sur la puce du caractère trompeur :
  le mot « refuser » seul ne prouve pas le geste ; la puce dit **la phrase de geste** : « Refusez l'envoi (bouton \emph{Refuser}) dont le texte vous paraît étrange, même
  si rien n'y est signalé ». Sondes : `sed -n '/Ce que la validation ne couvre pas/,/end{itemize}/p' le-serveur-mcp.tex | grep -c "Refusez l'envoi"` rend 1 et la même
  commande avec `emph{Refuser}` rend 1 (**0 et 0 avant**, `grep -c "Refusez l'envoi"` et `grep -c "emph{Refuser}"` rendent 0 sur le fichier entier d'avant) ; sur le PDF
  aplati, `grep -c "Refusez l’envoi"` (apostrophe typographique) rend 1 (0 avant). Contrôle par puce : `sed -n '/Ce que la validation ne couvre pas/,/end{itemize}/p'
  le-serveur-mcp.tex | grep -c "\\item"` rend 4 (il compte les puces, il ne prouve pas leur geste) ; le geste se sonde puce par puce, sur le même `sed`, par
  `grep -cF "Ne dispensez qu'une clé"`, `grep -cF "Ne confiez pas une session d'Administrateur"` et `grep -cF "Refusez l'envoi"`, qui rendent chacun 1 ; la quatrième puce (le renvoi à
  B3, qui dit de ne pas donner de clé d'API au même agent) se lit à l'étape 0 et se consigne comme telle, relevé fermé.
- **AC16 — L'avis de l'Epic 110 (M74).** **Branche retenue** : l'étape 1 de B17 **cite l'avis** « Modification non enregistrée » (et peut y ajouter le renvoi à B4, qui ne suffit pas seul) :
  `grep -c "Modification non enregistrée"` sur B17 rend 1 au moins (0 avant, l. 299) ; `grep -c "ref{sec:mcp-activer}"` sur l'étape 1 rend 1 en plus (0 avant) ; texte relu au catalogue fr-CH de `origin/epic/110-corrections-0271`.

## Tâches

- [x] **Étape 0** : relire au code les lignes « à relire » (M40, M42, M45, M48, M52, M57 à M63, M66 à M68, M74, M78, M79, M82, M86) ; dire que la l. 311 (B17, M83) est
  portée par la 77-22c et la lire contre `origin/epic/80-baux-loyers` ; **lire M74 (étape 1 de B17, l. 299) contre `origin/epic/110-corrections-0271`** : l'avis
  « Modification non enregistrée : … » (`mcp-server-state-pending-on` et `-off`) s'ajoute aux textes cités, mot pour mot, ou l'étape renvoie à B4 de la 77-22b, qui l'inscrit (M09, Dc3) ; relire chaque texte cité de B17 au
  catalogue fr-CH (Dc9) ; relevé fermé des lignes « garde » (Dc3) ; **épreuve du pas à pas** sur une installation jetable, avec un client HTTP.
- [x] T0 — Recompter la section `## 77-22c` de l'inventaire (44 lignes, 2 omises : M55, M86) et dresser la table des marqueurs.
- [x] T1 — B10 à B13 ; mesurer ; commit.
- [x] T2 — B14 à B17 ; **`\keshfintroisparties` déplacé de sa place provisoire (avant B10, posée par la 77-22b) en fin de chapitre** ; **dans le même commit que le
  retrait de `.mcp.json` (B16) : retirer l'exception G25 « racine du projet » de `G25_EXCEPTIONS` (`textes_coherents.rs`, table à 9) et faire tourner
  `textes_coherents`** (Q-a, H1) ; commit.
- [x] T3 — **Manuel** : les règles visibles de l'AC6 figurent aux sections, chacune une fois.
- [x] T3b — **Re-pointer le `\ref` de B6** (section de la 77-22b, `sec:mcp-validation`) de `sec:mcp-envois` vers `sec:mcp-limites-envoi`, une fois B11 posée (AC13).
- [x] T4 — La note « chapitres réécrits » ; l'inventaire final ; commit.
- [x] T5 — **Relevé seulement** : le texte de l'écran `mcp-server-secret-client` (quatre catalogues) qui parle de « portée locale ou utilisateur » et de `.mcp.json` ;
  une issue si le Project Lead le veut ; commit.
- [x] T6 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : `cargo nextest run -E 'binary(textes_coherents) | binary(mcp_matrice_manuel) | binary(configuration_transmise)'` ;
`make -C docs/manual admin user` sur une copie de travail. **Ni E2E ni gate complet.** Validation : `77-22bc-validate-prompt-p1.md`, commun avec la 77-22b.

## Angles morts assumés

- **Le comportement d'un client MCP tiers** : non décrit (Q2) ; le manuel décrit ce que le serveur attend et répond.
- **Les cas rares des écrans MCP** (rechargement après un conflit, panne à l'instant d'une validation) : une phrase chacun (CLAUDE.md, 2026-12-04).

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration, « Le serveur MCP » : les envois, leurs limites, les prompts, les propositions d'un agent, le journal, les erreurs d'un client et le pas
  à pas sont réécrits en langage clair ; le chapitre ne raconte plus ses recettes, ne nomme plus de client et dit les bornes des prompts.

## Dev Notes

Aucun module de production. Fichiers : `le-serveur-mcp.tex` (sections B10 à B17, paragraphe de la l. 180, cadre de fin), une ligne de `a-propos-de-ce-manuel.tex`,
l'inventaire commun. Références : `docs/manual/guide-de-redaction.md`, `docs/manual/shared/gabarit-section.tex`, fiche modèle `77-19b-admin-email-et-rappels.md` ;
code : `crates/kesh-api/src/{mcp/*, routes/mcp*.rs, services/{envois_mcp.rs,prompts_mcp.rs}, audit_labels.rs}`,
`crates/kesh-db/src/{repositories/mcp_sends.rs, entities/{mcp_prompt.rs,mcp_prompt_standards.rs}, backup.rs}` ; catalogue `crates/kesh-i18n/locales/fr-CH/messages.ftl` ;
gardes : `crates/kesh-api/tests/{textes_coherents.rs,mcp_matrice_manuel.rs}`. Aucune commande sur la base du NAS.

## Change Log

- 2026-12-19 : fiche issue de la scission de la 77-22 (Opus 5.5), décisions de Guy du 2026-12-19 (Q1, Q2, Q7, recommandations acceptées) ; 43 lignes d'inventaire
  (`M40`, `M42`-`M83`), 1 omise, environ 178 phrases ; marqueurs `R2000`-`R2099`. Validation non commencée (prompt commun `77-22bc-validate-prompt-p1.md`).
- 2026-12-19 : **Validation P1 (Sonnet) b 0/1/6/8, c 0/2/3/5 ; remédiée.** Rapport :
  `kesh-gate-logs/e77/77-22/validation-bc-p1.md`. **H2 et Q-b remédiés selon la décision de Guy du 2026-12-19 (limites de conception gardées, défauts renvoyés à l'audit) ; passe P2 (Opus) à suivre** (B11, B13 ; lignes d'inventaire M51, M64). **Arbitrages de l'orchestrateur** : **Q-a** (H1) :
  l'exception « racine du projet » de la garde G25 (`textes_coherents.rs`) se retire, dans le même commit que `.mcp.json` (B16) : Dc7, T2, AC8, AC14 ; **Q-c** : le
  titre de B3 s'ajoute côté manuel utilisateur dans la 77-22b, la 77-15 en est avertie par une ligne de recoupement, sans sous-partie. **Remédiations** : M2 (T3b et
  AC13 : le renvoi de B6), M4 (`M86`, bornes et refus des prompts ; preuve de couverture rejouée : `diff` vide, `uniq -d` vide, 159 lignes = 73 + 42 + 44, 16 omises),
  M6 (sondes normalisées) ; L1, L4 à L7 (L5 : 312 lignes ; L7 : P15 réduite au renvoi de la procédure). Fiche de 44 lignes d'inventaire, 2 omises. Le Change Log
  d'origine reste vrai à sa date (43 lignes).
- 2026-12-19 : **Validation P2 (Opus) b 0/0/5/7, c 0/0/2/6 (+1 MEDIUM 77-22a), remédiée ; passe P3 (Sonnet) à suivre.** Rapport :
  `kesh-gate-logs/e77/77-22/validation-bc-p2.md`. **Arbitrages de l'orchestrateur** : limites gardées avec geste protecteur (B11 : AC15) ; défauts retirés sans description ;
  **Q-c, variante simple** : la 77-22b corrige elle-même le renvoi du manuel utilisateur (l'entrée de la P1, « la 77-15 en est avertie par une ligne de recoupement », est
  remplacée : le Change Log de la 77-22b dit pourquoi, et L8 de la P2 est levée, les deux fiches disent la même chose) ; M5 : l'Epic 110 touche M74 (l'en-tête, le
  recoupement, l'étape 0 et l'AC16 le disent). **Remédiations** : M-1 et L8 (`configuration_transmise` aux *Gates* ; l'AC8 l'avait), M-2 (M5), L-3 (AC15), L-6 (183 phrases :
  178 + 5 de la l. 180), L-7 (l. 792 : `sec:mcp-envois` seulement), L-8, L-9 (inventaire). Preuve de couverture rejouée : `diff` vide, `uniq -d` vide, 159 lignes = 73 + 42 + 44,
  16 omises.
- 2026-12-19 : **Validation, bilan (P1 Sonnet, P2 Opus, P3 Sonnet).** Tendance (CRITICAL/HIGH/MEDIUM/LOW) : P1 b 0/1/6/8, c 0/2/3/5 ; P2 b 0/0/5/7, c 0/0/2/6 ; P3 b 0/0/0/5, c 0/0/0/3 (aucun finding au-dessus de LOW : arrêt de la boucle). Modèles : Sonnet, Opus, Sonnet. Décisions de Guy du 2026-12-19 : limites de conception gardées avec leur geste protecteur, défauts retirés du manuel et renvoyés à l'audit de sécurité, sans description. Rapport P3 : `kesh-gate-logs/e77/77-22/validation-bc-p3.md`. **LOW corrigés en un lot** (sonde « trois connexions » de l'AC12 remplacée par une sonde 0 avant / 1 après ; preuve de la révocation immédiate : M19 et `mcp_keys.rs:259`, non S45 ; R053 : celui de *Monitoring et logs* seul ; AC15 de la c : phrase de geste « Refusez l'envoi » et sondes par puce, branche de l'AC16 retenue ; défauts désignés par leur sujet seulement ; client nommé sans nom hors motifs de sonde). **Passe ciblée (Haiku) à suivre.**
- 2026-12-19 : **P4 ciblée (Haiku) 0/0/0/5, LOW de texte corrigés et vérifiés par grep sans passe de plus ; validation terminée** (4 passes : Sonnet, Opus, Sonnet, Haiku ciblée). Prémisses relues avant correction (L-C : `grep -rn R053 docs/manual/fr` rend six sites ; L-E : `textes_coherents.rs:3319` porte « dépôt de Claude Code, `.mcp.json` (:3616) »). Vérifications : L-A `grep -cF "Ne dispensez qu'une clé"` sur la c = 2 (sonde de l'AC15 et ce relevé), `grep -cF "Refusez l'envoi"` = 1 sur la sonde ; L-B `grep -cF 'grep -oE "trois connexions.{0,300}"'` sur la b = 1, `grep -cF '[^.]*trois'` = 0 ; L-C `grep -cF 'numérotés par chapitre'` = 0 sur la b, la c et l'inventaire, `grep -cF 'cinq autres sites de `R053`'` = 1 sur la b et 1 sur l'inventaire ; L-D `grep -c "Claude Code" 77-22-inventaire-regles.md` = 0 ; L-E `grep -cF 'dépôt de Claude Code, `.mcp.json` (:3616)'` = 1 sur la c et 1 dans `textes_coherents.rs`, `grep -cF 'dépôt du client nommé'` sur la c = 0.
- 2026-12-28 : **développement (Opus 5.6)**, avec l'autre fiche du chapitre ; `origin/main` (v0.31.0) fusionné, relecture au code, chapitre réécrit. Fiche en `review`, revue à lancer.
- 2026-12-28 : **revue de code P1 (Opus 5.6, complète) 0/0/3/10** (CRITICAL/HIGH/MEDIUM/LOW), pour les deux fiches ; prémisses relues au code, corrigées en un lot de texte. Rapport : `kesh-gate-logs/rel032/e120/77-22-revue-p1.md`. M-1 : le `405` d'un serveur désactivé en tête du tableau des erreurs. M-2 : ce que l'agent lit des règlements. M-3 : une clé d'API `read-write` peut aussi modifier les livres. L-1 à L-9 corrigés ; L-10 : fiche 77-22b.
- 2026-12-28 : **revue de code P2 (Sonnet 5.6, ciblée) 0/0/0/6**, les six LOW corrigés en un lot de texte. Rapport : `kesh-gate-logs/rel032/e120/77-22-revue-p2.md`.
- 2026-12-28 : la garde G18 (une installation, une société) refuse la requête sur la table des sociétés ajoutée par L-2 de la revue P1 ; requête retirée, le numéro se lit dans `company_id` du relevé des réglages.
- 2026-12-29 : **pas à pas joué sur une installation jetable** (poste `poste-77-22-c`, tête 51d4c86de, client HTTP) : 44 étapes, aucune en échec : activation, codes 405, 401 et 200, filtre d'adresses, envoi validé et relu, journal d'audit, sauvegarde, les trois pannes de réglages réparées par les deux commandes SQL du manuel, mandataire invalide, clé révoquée. Gardes sur la même tête : 84 tests verts. **Revue terminée** : P1 Opus 0/0/3/10, P2 Sonnet ciblée 0/0/0/6. Restent le gate complet et l'E2E sur la tête finale de la 0.32.0.

## Dev Agent Record

**Développement du 2026-12-28 (Opus 5.6), à `2e3df367f` (v0.31.0). La 77-22b et la 77-22c sont livrées ensemble, en un seul chapitre.**

| Mesure (`langage-clair.py`, chapitre entier) | Avant | Après |
|---|---|---|
| Phrases | 420 | 734 |
| Plus longue phrase | 93 mots | 24 mots |
| Phrases au-dessus du seuil | 144 | 0 |
| Paragraphes de plus de cinq phrases | non relevé | 0 |
| Erreurs de structure | 41 | 0 |
| Termes à éviter | 1 | 0 |
| Mots (`wc -w`) | 10328 | 8285 |

- **Marqueurs** : la plage prévue n'est plus libre ; `R2300`-`R2378` (79, pour les deux fiches), table à la fin de l'inventaire.
- **Relecture au code** : ce qu'elle change est au § *Relecture au code et marqueurs* de l'inventaire.
- **Composition** hors du dépôt (`make admin user`) : aucune référence indéfinie dans les deux manuels, aucun débordement dans le chapitre, pages regardées. PDF de recette : `kesh-gate-logs/e77/77-22/`.
- **Gardes** : lot `textes_coherents`, `configuration_transmise`, `mcp_matrice_manuel`, `lexique_sondes`, `test(le_manuel)` sur `3b8c2b250` : 129 réussis, 1 rouge (G2, « Réglages » en capitale dans le tableau du journal). Texte corrigé (`3d31a6e22`), puis `textes_coherents` et `mcp_matrice_manuel` rejoués : 84 réussis, 0 échec.
- **Éprouvé** le 2026-12-29 sur une installation jetable : le pas à pas et les commandes SQL de réparation (Change Log). Journaux : `kesh-gate-logs/e77/77-22/essai/`.
- **Non éprouvé** : les écrans (l'essai passe par l'API), un client MCP réel, la commande `docker compose exec` (base jointe par un client MariaDB).
- **Non relu** : la retouche de texte faite après la P2 pour la garde G18 (`51d4c86de`).
- **T2, AC14** : l'exception G25 « racine du projet » est retirée dans le même commit que le texte qu'elle excusait ; la table passe de 20 à 19 entrées (la fiche disait 9, vrai à sa date).
- **T4** : le chapitre figure à la note « Déjà réécrits » du manuel d'administration.
- **T5** : texte d'issue prêt, hors du dépôt (`kesh-gate-logs/e77/77-22/`), commun avec la 77-22b.
