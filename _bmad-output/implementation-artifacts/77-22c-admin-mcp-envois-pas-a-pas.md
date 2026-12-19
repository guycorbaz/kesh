# Story 77-22c : Manuel d'administration, « Le serveur MCP », des envois au pas à pas (#1507)

Status: drafted

*Fiche issue de la scission de la 77-22 (`77-22-admin-securite-mcp.md`, superseded), décidée par Guy le 2026-12-19 (courriel de 13 h 58, « D'accord avec tes
recommandations », Q1). Rédigée le 2026-12-19 (Opus 5.5) dans le worktree `kesh-77-22`, branche `story/77-22-admin-securite-mcp` (partie de `origin/main` à
`8a53d2e04`). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.** Inventaire : section
`## 77-22c` de `77-22-inventaire-regles.md` (lignes `M40`, `M42`-`M83`). Clé de `sprint-status.yaml` : `77-22c-admin-mcp-envois-pas-a-pas`. **Avance tout de
suite** (décision de Guy du 2026-12-19, Q7) : l'Epic 110 ne touche aucune de ces sections. Sœurs : `77-22a-admin-securite.md` (*Sécurité*) et
`77-22b-admin-mcp-serveur-outils.md` (même fichier, sections précédentes ; **validées ensemble**, prompt commun `77-22bc-validate-prompt-p1.md`).*

## Story

En tant qu'administrateur qui branche un agent IA, je veux savoir ce que je valide avant que des données partent, quelles limites bornent un envoi, comment
gérer les prompts et les propositions d'un agent, ce qui est journalisé, ce qu'un client mal configuré reçoit, et comment brancher un agent pas à pas, afin de ne
rien laisser sortir de mes livres sans le vouloir.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et qu'elle s'écrive une fois.

## Périmètre exact

Les sections B10 à B17 du chapitre *Le serveur MCP* (`docs/manual/fr/chapitres/administration/le-serveur-mcp.tex`, l. 184 à 313 à `8a53d2e04` : de « Les envois du
serveur MCP » à la fin du chapitre), **plus** le paragraphe de la l. 180 (M40, journal d'un rapport, qui va à B14), **plus** le cadre de fin du chapitre.

| Étiquettes à conserver | Citées par |
|---|---|
| `sec:mcp-envois` | `premier-demarrage.tex:383` |
| `sec:mcp-prompts` | `premier-demarrage.tex:383`, `sauvegarde-et-restauration.tex:792, 799`, `mise-a-jour-de-kesh.tex:55, 60` |
| `sec:mcp-journal`, `sec:mcp-erreurs`, `sec:mcp-client`, `sec:mcp-brancher` | internes (et renvois de la 77-22b, Dc11) |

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
  93 mots (l. 296), 1 paragraphe de plus de cinq phrases. **Taille** : 43 lignes d'inventaire, environ 178 phrases à reprendre (estimation par plage de lignes,
  plus le paragraphe de la l. 180).
- **Mentions hors manuel dans ces lignes** : le client MCP nommé (la plupart des 28 mentions du chapitre), sa version, ses commandes et ses fichiers ; deux récits de
  recette datés (27 et 28 octobre 2026) ; Traefik (l. 279) ; versions 0.16.0, 0.17.5, 0.18.0 ; #773, #811.

## Faussetés, promesses et réserves trouvées (retirées sans issue)

| # | Texte | Pourquoi |
|---|---|---|
| P15 | « La réinitialisation… voir le paragraphe de la réinitialisation, dans la configuration de la société (`sec:configuration`) » (M65, l. 251) | **renvoi inexact** : la règle est à `sec:sortir-demonstration` |
| P16 (partie) | Réserves « à confirmer », « vraisemblablement », « non éprouvé » (M44, M78, M79, et l. 279-308) | **sans objet** : le manuel décrit ce que fait Kesh, non ce qu'un client tiers fait ou ferait |

Retirés aussi : les deux récits de recette datés (M69, M73), le client nommé et ses commandes (M70, M71, M76, M77), Traefik (M69), les versions et numéros d'issue
du corps. Ni issue ni ligne de dette (règle du 2026-12-05).

## Décisions de Guy du 2026-12-19 appliquées à cette fiche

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
  | B11 | Les limites d'un envoi (`sec:mcp-limites-envoi`, **neuve**) | échéance (24 h), nombre en attente (20), tailles (tableau), caractères invisibles, ce qui part sans validation, ce que la validation ne couvre pas ; la clé d'API qui contourne la validation **en renvoi à B3** (77-22b) | M47-M48, M50-M51 |
  | B12 | Les prompts (`sec:mcp-prompts`) | standards, bornes du nom, de la description et du texte (omises, tableau), l'écran, l'historique, invisibles, revenir au standard, sauvegarde (renvoi corrigé vers `sec:sortir-demonstration`, P15) | M53-M57, M62-M63, M65 |
  | B13 | Les propositions d'un agent (`sec:mcp-propositions`, **neuve**) | proposer, approuver, refuser, recharger (cas rares en une phrase chacun), la marque, l'approbation par mégarde | M58-M61, M64 |
  | B14 | Ce qui est journalisé (`sec:mcp-journal`) | **tableau** action, quand, ce qu'elle porte ; la consultation d'un rapport (M40) ; ce qui ne s'écrit pas ; une entrée non écrite arrête la réponse ; « un appel écrit en base » en renvoi à B3 | M40, M66-M67 |
  | B15 | Ce que voit un client mal configuré (`sec:mcp-erreurs`) | **tableau `keshrefus`** (réponse, pourquoi, que faire) ; B2 (77-22b) y renvoie | M68 |
  | B16 | Configurer un client (`sec:mcp-client`, **titre conservé**) | ce qu'un client doit envoyer ; ne jamais versionner la clé ; protéger le fichier où le client la garde ; historique du terminal ; **aucun client nommé** (Q2) | M69-M72 |
  | B17 | Brancher un agent, pas à pas (`sec:mcp-brancher`) | les dix étapes, sans récit de recette ni observation d'un client ; « Après une restauration » en une phrase de renvoi vers B4, B5, B10, B12 | M73-M83 |

- **Dc3 — Une règle s'écrit une fois.** 24 h et 20 envois : en B11 seulement (B6 et la l. 103 actuelle y renvoient) ; la clé d'API qui contourne la validation et
  « un appel écrit en base » : en B3 (77-22b), ici en renvoi. **Relevé fermé des lignes « garde »** à l'étape 0 (méthode de la 77-19a, Dc13).
- **Dc4 — Aucune version, aucun numéro d'issue, aucun nom de tiers, aucune date de recette** dans le corps.
- **Dc6 — Marqueurs** : une règle possédée porte `% R2000`…`% R2099` ; une règle de renvoi ou une étape n'en a pas. Le contrôle compare deux ensembles.
- **Dc7 — Gardes de texte** : **G26** (aucun nom de tiers nouveau) ; **G29** ; le titre « Configurer un client » mot pour mot. La garde G23 (c) lit le catalogue de
  l'écran, non le manuel : elle n'est pas touchée.
- **Dc9 — Le pas à pas (B17) décrit l'écran actuel** : chaque texte cité se relit au catalogue fr-CH par clé, mot pour mot, à l'étape 0 ; ce que fait un client tiers
  ne s'écrit pas (Q2). Une épreuve sur installation jetable est souhaitable (AC7) ; à défaut, la fiche dit « non éprouvé », le manuel ne le dit pas.
- **Dc11 — Ordre avec la 77-22b** : la 77-22c se développe sur la tête de la 77-22b ; renvois **par étiquette seulement**.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-22b** (même fichier) | B2 → B15, B5 → B14, B6 → B11 ; B3 porte la clé d'API et « un appel écrit en base » | `sec:mcp-limites-envoi` posée ici ; renvois vers B3 par `sec:mcp-garanties` (posée par la 77-22b) |
| **77-19a** (livrée) | `premier-demarrage.tex:383` renvoie à `sec:mcp-prompts` et `sec:mcp-envois` | étiquettes conservées |
| **77-20** (à venir) | `sauvegarde-et-restauration.tex:792, 799` citent `sec:mcp-prompts` | étiquette conservée ; la sauvegarde des envois et des prompts en une phrase ici, la procédure là |
| **77-21** (à venir) | `mise-a-jour-de-kesh.tex:55, 60` citent `sec:mcp-prompts` | étiquette conservée |
| **77-18** (livrée) | `sec:sortir-demonstration` (R1063 à R1069) | renvoi corrigé (P15) |
| **77-23** (livrée) | `sec:mcp-journal-filtre` (trace du filtre, M80) | renvoi |
| **Écran du serveur MCP** (code) | `mcp-server-secret-client` (quatre catalogues) cite « § Configurer un client » et `.mcp.json` | titre gardé ; texte de l'écran relevé pour une issue (T5), **non modifié** |
| **Epic 80** (sur sa branche) | 2 lignes de `le-serveur-mcp.tex` | voir la 77-22b ; à l'étape 0, dire laquelle des deux fiches les porte |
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
- **AC5 — Pas de doublon.** Après `sed 's/\\_/_/g'` : « 24 » heures et « 20 » envois une fois chacun dans `le-serveur-mcp.tex` (B11) ; la clé d'API qui contourne la
  validation une fois dans le fichier (B3). Relevé fermé (Dc3).
- **AC6 — Toute règle visible s'écrit.** Les bornes des prompts (M55, tableau), les tailles d'un envoi (M47, tableau), les réponses du transport (M68, tableau), qui
  valide (M49).
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (catalogue fr-CH par clé, `mcp/textes.rs`), espaces et accents compris ; le pas à
  pas a été joué sur une installation jetable avec un client HTTP (jamais la base du NAS), ou est écrit « non éprouvé » dans la fiche, non dans le manuel.
- **AC8 — Les gardes.** `textes_coherents` vert (G26, G29, et G18, G23 a et b toujours verts) ; `mcp_matrice_manuel` vert.
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt, sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « Claude Code 2.1.312 »,
  « Traefik », « recette du 28 octobre » ; il dit les bornes des prompts. Base « avant » : le PDF du dépôt, aplati.
- **AC11 — La note.** La note « chapitres réécrits » liste *Le serveur MCP* (`\S\ref{sec:mcp}`), une fois.
- **AC12 — Pas d'E2E.** Documentation : gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code les lignes « à relire » (M40, M42, M45, M48, M52, M57 à M63, M66 à M68, M74, M78, M79, M82) ; relire chaque texte cité de B17 au
  catalogue fr-CH (Dc9) ; relevé fermé des lignes « garde » (Dc3) ; **épreuve du pas à pas** sur une installation jetable, avec un client HTTP.
- [ ] T0 — Recompter la section `## 77-22c` de l'inventaire (43 lignes, 1 omise) et dresser la table des marqueurs.
- [ ] T1 — B10 à B13 ; mesurer ; commit.
- [ ] T2 — B14 à B17 ; `\keshfintroisparties` ; commit.
- [ ] T3 — **Manuel** : les règles visibles de l'AC6 figurent aux sections, chacune une fois.
- [ ] T4 — La note « chapitres réécrits » ; l'inventaire final ; commit.
- [ ] T5 — **Relevé seulement** : le texte de l'écran `mcp-server-secret-client` (quatre catalogues) qui parle de « portée locale ou utilisateur » et de `.mcp.json` ;
  une issue si le Project Lead le veut ; commit.
- [ ] T6 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : `cargo nextest run -E 'binary(textes_coherents) | binary(mcp_matrice_manuel)'` ;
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

## Dev Agent Record

*(vide : développement non commencé)*
