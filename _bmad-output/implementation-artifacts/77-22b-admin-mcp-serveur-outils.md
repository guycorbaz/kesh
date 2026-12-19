# Story 77-22b : Manuel d'administration, « Le serveur MCP », du serveur aux outils (#1507)

Status: drafted

*Fiche issue de la scission de la 77-22 (`77-22-admin-securite-mcp.md`, superseded), décidée par Guy le 2026-12-19 (courriel de 13 h 58, « D'accord avec tes
recommandations », Q1). Rédigée le 2026-12-19 (Opus 5.5) dans le worktree `kesh-77-22`, branche `story/77-22-admin-securite-mcp` (partie de `origin/main` à
`8a53d2e04`). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.** Inventaire : section
`## 77-22b` de `77-22-inventaire-regles.md` (lignes `M01`-`M39`, `M41`, `M84`). Clé de `sprint-status.yaml` : `77-22b-admin-mcp-serveur-outils`. **Avance tout de
suite** (décision de Guy du 2026-12-19, Q7) : l'Epic 110 ne change aucun code MCP ; la ligne M09, que la 110-7 réécrit, se reprend à l'étape 0. Sœurs :
`77-22a-admin-securite.md` (*Sécurité*) et `77-22c-admin-mcp-envois-pas-a-pas.md` (même fichier, sections suivantes ; **validées ensemble**, prompt commun
`77-22bc-validate-prompt-p1.md`).*

## Story

En tant qu'administrateur qui branche un agent IA, je veux comprendre ce qu'est le serveur MCP, ce qu'une requête traverse, ce que Kesh garantit, comment
l'activer, comment créer et révoquer une clé, d'où l'on peut l'appeler et quels outils il sert, afin de ne rien laisser lire de mes livres sans le vouloir.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et qu'elle s'écrive une fois.

## Périmètre exact

Les sections B1 à B9b du chapitre *Le serveur MCP* (`docs/manual/fr/chapitres/administration/le-serveur-mcp.tex`, l. 1 à 183 à `8a53d2e04` : du `\section` à la fin
de « Les outils du serveur MCP et leurs portées »), **sauf** le paragraphe de la l. 180 (M40, journal d'un rapport), qui va à la 77-22c (B14).

| Étiquettes à conserver | Citées par |
|---|---|
| `sec:mcp` | `mise-a-jour-de-kesh.tex:542` |
| `sec:mcp-fonctionnement`, `sec:mcp-activer`, `sec:mcp-cles`, `sec:mcp-validation`, `sec:mcp-origin` | internes (et `premier-demarrage.tex:383` pour les sections MCP, à relire à l'étape 0) |
| `sec:mcp-filtre` | `installation.tex:314`, `monitoring-et-logs.tex:199` |
| `sec:mcp-outils` | `mise-a-jour-de-kesh.tex:507` |

**Titres cités hors du manuel, à garder mot pour mot** : « Le serveur MCP », « Comment fonctionne le serveur MCP », « Les outils du serveur MCP et leurs portées »
(manuel utilisateur, `l-agent-ia-et-le-serveur-mcp.tex:10, 15-16, 56-57`, cités par leur texte).

**Étiquettes à poser** (libres sur `docs/manual` de `HEAD`, relevé du 2026-12-19, refs distantes comprises pour la troisième) : `sec:mcp-reparer-reglages` (B4b), `sec:mcp-masquage` (B9b), `sec:mcp-garanties` (B3, visée par la
77-22c).

**Hors périmètre** : les sections B10 à B17 (77-22c) et le cadre de fin du chapitre (`\keshfintroisparties`, note « chapitres réécrits » : 77-22c, à la livraison
du chapitre entier) ; *Sécurité* (77-22a) ; la trace du filtre d'adresse (*Monitoring et logs*, `sec:mcp-journal-filtre`, 77-23) ; la recette du proxy (77-17) ; le
code et les catalogues de l'écran.

**Marqueurs `% R…`** : **`R1900`-`R1999`** (plage d'accord des trois fiches : 77-22a `R1800`-`R1899`, 77-22b `R1900`-`R1999`, 77-22c `R2000`-`R2099`). Relevé du
2026-12-19 : le plus grand marqueur de `main` est `R1748` ; aucun `R19xx` sur les refs distantes (`kesh-gate-logs/e77/77-22/marqueurs-refs.log`). Aucun marqueur
n'est posé aujourd'hui dans `le-serveur-mcp.tex`.

## Contexte relevé (à `8a53d2e04`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure le-serveur-mcp.tex --lignes 1-183`) : **240 phrases**, 79 au-dessus du seuil, la plus longue de
  87 mots (l. 149), 5 paragraphes de plus de cinq phrases. Pour tout le chapitre : 418 phrases, 144 au-dessus, 41 erreurs de structure, 28 `\paragraph`.
  **Taille** : 41 lignes d'inventaire, environ 240 phrases à reprendre (estimation par plage de lignes ; M40, l. 180, en fait partie mais va à la 77-22c).
- **Mentions hors manuel dans ces lignes** : versions 0.16.0, 0.17.0, 0.15.0 ; #528, #759, #811, #812 ; le client MCP nommé et sa version (l. 132, 174) ; un VPN
  nommé (l. 119) ; Traefik (l. 125).
- **Gardes** : trois tests lisent ces sections (G18, G23 a et b, `mcp_matrice_manuel`) ; le texte actuel est exact pour l'essentiel.

## Faussetés, promesses et réserves trouvées (retirées sans issue)

| # | Texte | Pourquoi |
|---|---|---|
| P14 | `kesh_pieces` : « leur contenu viendra dans une version ultérieure » (M39, l. 178) | **promesse non tenue** : le manuel ne décrit que la dernière version |
| P16 (partie) | « à confirmer avec Claude Code sur la 0.17.0 » (M37, l. 174) | **sans objet** : ni règle ni promesse ; #811 est fermée |

Retirés aussi : les versions et numéros d'issue du corps, le client nommé (M33), le VPN nommé (M28), Traefik (M31), les phrases sur les tests de Kesh (M03), les
paragraphes d'annonce (M07). Ni issue ni ligne de dette (règle du 2026-12-05).

## Décisions de Guy du 2026-12-19 appliquées à cette fiche

- **Q2** : le client MCP n'est plus nommé (M33 : « un client sans `Origin` n'est pas concerné », sans nom ni version de client).
- **Q7** : la fiche avance tout de suite ; M09 (110-7) se relit contre `origin/epic/110-corrections-0271` et `main` à l'étape 0.

## Décisions de la fiche (à confirmer par la validation)

- **Dc2b — Plan** : onze sections, trois parties chacune ; les `\paragraph` de ces lignes disparaissent ; les blocs gardés restent (Dc7).

  | # | Section | Contenu | Lignes |
  |---|---|---|---|
  | B1 | Le serveur MCP (`sec:mcp`) et son fonctionnement (`sec:mcp-fonctionnement`) | ce qu'est MCP, le protocole, sans session, les instructions remises ; désactivé par défaut ; les trois écrans, Administrateur seul ; le menu caché au Comptable si M84 se vérifie | M01-M04, M84 |
  | B2 | Le parcours d'une requête | la liste ordonnée des contrôles ; les réponses HTTP en renvoi au tableau de B15 (`sec:mcp-erreurs`, 77-22c) | M05-M06 |
  | B3 | Ce que Kesh garantit, et ce qu'il ne garantit pas (`sec:mcp-garanties`, **neuve**) | lecture seule par la connexion, ce qu'un appel écrit, ce qui part chez le fournisseur du modèle, l'enveloppe qui aide sans empêcher ; **la clé d'API qui contourne la validation, écrite ici une fois** (B11 y renvoie) ; limites connues sans numéro | M07-M08 |
  | B4 | Activer le serveur (`sec:mcp-activer`) | l'écran, la forme canonique, le filtre activé par défaut (omise), l'adresse exacte, restauration et réinitialisation (renvoi vers `sec:sortir-demonstration`) | M09-M12 |
  | B4b | Réparer une ligne de réglages (`sec:mcp-reparer-reglages`, **neuve**) | ligne illisible ou de version 0, entrée refusée posée hors de l'écran, bornes en tableau, la commande SQL ; **sauvegarde d'abord** (Dc8) | M13-M14 |
  | B5 | Les clés du serveur MCP (`sec:mcp-cles`) | créer (nom de 255 caractères au plus : omise), portées (**bloc `% mcp-portees` conservé**), révoquer, dernière utilisation, créateur actif et Administrateur, portée inconnue, restauration ; l'attribution au journal en renvoi à B14 (`sec:mcp-journal`) | M15-M23 |
  | B6 | La politique de validation (`sec:mcp-validation`) | requise ou dispensée ; ce qui passe outre (deux outils) ; l'échéance et le plafond en renvoi à B11 (`sec:mcp-limites-envoi`, posée par la 77-22c) | M24, M07 |
  | B7 | Le filtre d'adresse (`sec:mcp-filtre`) | pair TCP, mandataires déclarés, en-têtes jamais lus ; plages par défaut (**bloc `% mcp-reseaux-defaut` conservé**, `100.64.0.0/10` hors bloc, sans nom de VPN) ; familles entières ; aucune limite de débit ; « ce que le filtre ne garantit pas », **sans Traefik** ; jamais exposé à Internet ; **fragments G18 gardés** | M25-M32 |
  | B8 | L'en-tête Origin (`sec:mcp-origin`) | ce qu'il protège, origines propres, origines admises, `403` ou `401` selon l'étape (**fragment G18 gardé**), sans client nommé (Q2) | M33-M34 |
  | B9 | Les outils et leurs portées (`sec:mcp-outils`) | **bloc `% matrice-mcp` conservé** ; ce que Kesh rend, en puces ; ce qui n'est pas servi | M35-M37, M41 |
  | B9b | Ce qui est masqué (`sec:mcp-masquage`, **neuve**) | masquage sans `contacts:read`, ce qui ne l'est pas, contacts et pièces, sans promesse de version future (P14) | M38-M39 |

- **Dc3 — Une règle s'écrit une fois.** Les bornes 24 h et 20 envois s'écrivent en B11 (77-22c) seulement ; « un appel écrit en base » en B3 seulement (B14 y
  renvoie) ; la clé d'API qui contourne la validation en B3 seulement. **Relevé fermé des lignes « garde »** à l'étape 0 (méthode de la 77-19a, Dc13).
- **Dc4 — Aucune version, aucun numéro d'issue, aucun nom de tiers** dans le corps ; Nginx et le proxy de DSM restent nommés comme dans *Installation*.
- **Dc6 — Marqueurs** : une règle possédée porte `% R1900`…`% R1999` ; une règle de renvoi n'en a pas. Le contrôle compare deux ensembles.
- **Dc7 — Gardes de texte, mot pour mot** (relevé du 2026-12-19, `crates/kesh-api/tests/`) :
  - **`mcp_matrice_manuel`** : le bloc `% matrice-mcp:debut` … `% matrice-mcp:fin`, une rangée par outil (B9) ;
  - **G23** (`le_serveur_mcp_dit_vrai`) : (a) le bloc `% mcp-reseaux-defaut` égal aux sept réseaux par défaut et `100.64.0.0/10` dans `sec:mcp-filtre` hors du bloc ;
    (b) le bloc `% mcp-portees`, les cinq portées dans l'ordre ; `sec:mcp-filtre` reste une sous-section (la garde lit `sous_section`) ;
  - **G18** (`MULTI_SOCIETE_ASSUME`, `textes_coherents.rs:1929-1940`) : « Sur une installation à plusieurs sociétés, la clé d'une société ainsi coupée », « quand
    elle vient d'une adresse qu'une autre société servie admet » (B7) et « admise par une autre société servie --- reçoit le 401 » (B8), une fois chacun ;
  - **G26** (aucun nom de tiers nouveau) ; **G29** (liste des chapitres inchangée) ; les trois titres cités par le manuel utilisateur.
- **Dc8 — Un geste qui écrit en base se précède d'une sauvegarde** : la suppression d'une ligne `mcp_server_settings` par SQL (B4b) ; une phrase, renvoi à
  *Sauvegarde et restauration*. Aucune commande n'est jouée sur la base du NAS.
- **Dc11 — Ordre avec la 77-22c** : la 77-22b s'écrit d'abord, dans le même fichier ; la 77-22c suit, sur la tête de la 77-22b. Les renvois entre les deux passent
  **par étiquette seulement** (`sec:mcp-erreurs`, `sec:mcp-journal`, `sec:mcp-limites-envoi` dans un sens, `sec:mcp-garanties` dans l'autre), jamais par numéro de section ou de ligne.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-22c** (même fichier) | B2 → B15, B5 → B14, B6 → B11, M40 (l. 180) | renvois par étiquette (Dc11) ; `sec:mcp-limites-envoi` posée par la 77-22c ; tant que la 77-22c n'est pas livrée, le renvoi de B6 vise `sec:mcp-envois` |
| **77-22a** (*Sécurité*) | S50 renvoie à `sec:mcp` | étiquette conservée |
| **77-19a** (livrée) | `premier-demarrage.tex:383` renvoie aux sections MCP ; la 77-19a demande que la l. 52 renvoie à `sec:sortir-demonstration` (boucle) | étiquettes conservées ; la boucle se ferme (M12) |
| **77-17** (livrée) | `installation.tex:314` renvoie à `sec:mcp-filtre` ; Traefik retiré par décision de Guy du 2026-12-08 | étiquette conservée ; B7 sans Traefik |
| **77-23** (livrée) | `monitoring-et-logs.tex:199` renvoie à `sec:mcp-filtre` ; `sec:mcp-journal-filtre` | étiquette conservée ; renvoi |
| **77-21** (à venir) | `mise-a-jour-de-kesh.tex:507, 542` citent `sec:mcp-outils` et `sec:mcp` | étiquettes conservées |
| **77-15** (manuel utilisateur, à venir) | cite trois titres de ces sections par leur texte | titres conservés |
| **Epic 110** | la 110-7 réécrit M09 (l. 46) | relue à l'étape 0 ; la fiche suit `main` |
| **Epic 80** (sur sa branche) | `epic/80` modifie 2 lignes de `le-serveur-mcp.tex` | à l'étape 0, dire laquelle des deux fiches (b ou c) les porte ; à leur entrée dans `main`, l'intégrateur les reporte (décision de Guy du 2026-12-12) |
| **Écran du serveur MCP** (code) | `mcp-server-guarantee-proxy` nomme Traefik (garde G23 c) | relevé pour une issue (T5), **non modifié** |
| **Issues nommées par le texte** | #759 (P3, ouverte), #528, #811, #812 (fermées) | règles sans numéro ; aucune issue ouverte ni fermée ici |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à la section `## 77-22b` de l'inventaire. Marqueurs, comme deux ensembles :
  `grep -oE '%.*' le-serveur-mcp.tex | grep -oE '\bR19[0-9]{2}\b' | sort -u` égale la table des marqueurs de la 77-22b. P14 et P16 (M37) n'existent plus :
  `grep -niE "viendra|à confirmer|vraisemblablement|non éprouvé|observé"` sur les sections B1 à B9b ne rend que des usages justifiés par écrit (**sonde positive** : sur
  le fichier d'avant, au moins les lignes 132, 174, 178).
- **AC2 — Aucune version, aucune issue, aucun tiers** dans les sections B1 à B9b : `grep -nE "\\bv?0\\.1[5-8]\\.[0-9]\\b|\\\\#[0-9]{2,4}"` : zéro ;
  `grep -niE "Claude|Traefik|Tailscale"` : zéro.
- **AC3 — Les trois parties, le langage clair**, mesurés sur les lignes de B1 à B9b (`--lignes A-B`) : aucune phrase au-dessus de 25 mots (20 dans une étape),
  aucun paragraphe de plus de cinq phrases, aucun terme à éviter (« encaissement » devient « règlement »), aucune partie manquante, aucun `\paragraph`.
  `\keshdebuttroisparties` suit le `\section`, une fois.
- **AC4 — Les étiquettes et les titres.** Celles de § *Périmètre exact* résolvent (`grep -c 'label{<étiquette>}'` = 1) ; `sec:mcp-reparer-reglages` et
  `sec:mcp-masquage` et `sec:mcp-garanties` existent ; tout `\ref` vise une étiquette qui existe ; les trois titres cités par le manuel utilisateur sont présents mot pour mot.
- **AC5 — Pas de doublon.** « 24 heures » et « 20 envois » : zéro dans B1 à B9b (renvoi) ; la clé d'API qui contourne la validation : une fois, en B3. Relevé fermé
  (Dc3).
- **AC6 — Toute règle visible s'écrit.** Le filtre activé par défaut (M10), le nom de clé de 255 caractères (M16), les bornes des réglages (M14, tableau), le menu
  caché au Comptable (M84, si vrai).
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (catalogue fr-CH par clé, `mcp/textes.rs`) ; la commande SQL de B4b a servi sur une
  installation jetable, ou est écrite « non éprouvée » dans la fiche.
- **AC8 — Les gardes.** `textes_coherents` vert (G18 et ses trois fragments, G23 a et b, G26, G29) ; `mcp_matrice_manuel` vert.
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt, sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « Tailscale », « Traefik »
  ni « Claude Code 2.1.312 » dans les sections B1 à B9b ; il dit que le filtre d'adresse est activé par défaut. Base « avant » : le PDF du dépôt, aplati.
- **AC11 — Pas d'E2E.** Documentation : gardes de texte et compilation seulement.

## Tâches

- [ ] **Étape 0** : relire au code les lignes « à relire » (M09, M11, M13, M18, M21, M29, M36, M39, M41, M84) ; `git diff main..origin/epic/110-corrections-0271
  -- le-serveur-mcp.tex` (M09) et `origin/epic/80-baux-loyers` (lecture seule) ; relevé fermé des lignes « garde » (Dc3) ; la commande SQL de B4b sur une
  installation jetable.
- [ ] T0 — Recompter la section `## 77-22b` de l'inventaire (41 lignes, 3 omises) et dresser la table des marqueurs.
- [ ] T1 — B1 à B4b ; `\keshdebuttroisparties` ; mesurer ; commit.
- [ ] T2 — B5 à B9b ; commit.
- [ ] T3 — **Manuel** : les règles visibles de l'AC6 figurent aux sections, chacune une fois.
- [ ] T4 — L'inventaire final ; commit.
- [ ] T5 — **Relevé seulement** : le texte de l'écran `mcp-server-guarantee-proxy` qui nomme Traefik ; une issue si le Project Lead le veut ; commit.
- [ ] T6 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : `cargo nextest run -E 'binary(textes_coherents) | binary(mcp_matrice_manuel)'` ;
`make -C docs/manual admin user` sur une copie de travail. **Ni E2E ni gate complet.** Validation : `77-22bc-validate-prompt-p1.md`, commun avec la 77-22c.

## Angles morts assumés

- **Le comportement d'un client MCP tiers** : non décrit (Q2) ; le manuel décrit ce que le serveur attend et répond.
- **Le chapitre à moitié réécrit** entre la livraison de la 77-22b et celle de la 77-22c : les sections B10 à B17 gardent leur rédaction ancienne ; la note
  « chapitres réécrits » ne liste le chapitre qu'à la livraison de la 77-22c.

## Notes de version (à reprendre au CHANGELOG à l'intégration)

### Documentation

- Le manuel d'administration, « Le serveur MCP » : le fonctionnement, l'activation, les clés, le filtre d'adresse, l'en-tête Origin et les outils sont réécrits en
  langage clair ; le chapitre dit que le filtre d'adresse est activé par défaut, et comment réparer une ligne de réglages.

## Dev Notes

Aucun module de production. Fichiers : `le-serveur-mcp.tex` (sections B1 à B9b), l'inventaire commun. Références : `docs/manual/guide-de-redaction.md`,
`docs/manual/shared/gabarit-section.tex`, fiche modèle `77-19a-admin-premier-acces.md` ; code : `crates/kesh-api/src/{mcp/*, routes/{mcp_keys.rs,mcp_server_settings.rs},
services/{cles_mcp.rs,poignees.rs}, lib.rs}`, `crates/kesh-db/src/entities/{mcp_server_settings.rs,mcp_key.rs}` ; gardes :
`crates/kesh-api/tests/{textes_coherents.rs,mcp_matrice_manuel.rs}`. Aucune commande sur la base du NAS.

## Change Log

- 2026-12-19 : fiche issue de la scission de la 77-22 (Opus 5.5), décisions de Guy du 2026-12-19 (Q1, Q2, Q7, recommandations acceptées) ; 41 lignes d'inventaire
  (`M01`-`M39`, `M41`, `M84`), 3 omises, environ 240 phrases ; marqueurs `R1900`-`R1999`. Validation non commencée (prompt commun `77-22bc-validate-prompt-p1.md`).

## Dev Agent Record

*(vide : développement non commencé)*
