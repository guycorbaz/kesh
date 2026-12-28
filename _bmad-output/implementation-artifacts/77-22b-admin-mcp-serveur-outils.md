# Story 77-22b : Manuel d'administration, « Le serveur MCP », du serveur aux outils (#1507)

Status: review

*Fiche issue de la scission de la 77-22 (`77-22-admin-securite-mcp.md`, superseded), décidée par Guy le 2026-12-19 (courriel de 13 h 58, « D'accord avec tes
recommandations », Q1). Rédigée le 2026-12-19 (Opus 5.5) dans le worktree `kesh-77-22`, branche `story/77-22-admin-securite-mcp` (partie de `origin/main` à
`8a53d2e04`). Epic 77, grand epic par dérogation. **Aucune migration, aucun code de production, aucun changement d'API.** Inventaire : section
`## 77-22b` de `77-22-inventaire-regles.md` (lignes `M01`-`M39`, `M41`, `M84`, `M85`). Clé de `sprint-status.yaml` : `77-22b-admin-mcp-serveur-outils`. **Avance tout de
suite** (décision de Guy du 2026-12-19, Q7) : l'Epic 110 ajoute un avis à l'écran des réglages (`McpSettingsSection.svelte`, +17 lignes de frontend, et une phrase au
manuel : l'état enregistré, puis « Modification non enregistrée … ») ; la ligne M09, que la 110-7 réécrit, se reprend à l'étape 0 et inscrit cet avis. Sœurs :
`77-22a-admin-securite.md` (*Sécurité*) et `77-22c-admin-mcp-envois-pas-a-pas.md` (même fichier, sections suivantes ; **validées ensemble**, prompt commun
`77-22bc-validate-prompt-p1.md`).*

## Story

En tant qu'administrateur qui branche un agent IA, je veux comprendre ce qu'est le serveur MCP, ce qu'une requête traverse, ce que Kesh garantit, comment
l'activer, comment créer et révoquer une clé, d'où l'on peut l'appeler et quels outils il sert, afin de ne rien laisser lire de mes livres sans le vouloir.

En tant que relecteur, je veux que chaque règle de ces sections soit prouvée au code ou retirée, et qu'elle s'écrive une fois.

## Périmètre exact

Les sections B1 à B9b du chapitre *Le serveur MCP* (`docs/manual/fr/chapitres/administration/le-serveur-mcp.tex`, l. 1 à 183 à `8a53d2e04` : du `\section` à la fin
de « Les outils du serveur MCP et leurs portées »), **sauf** le paragraphe de la l. 180 (M40, journal d'un rapport), qui va à la 77-22c (B14). **Ce que la 77-22b
en fait** : elle le **laisse en place, tel quel** (sa rédaction ancienne, ses `\textbf` et sa version restent), à sa place actuelle en fin de B9, jusqu'à ce que la
77-22c le réécrive et le déplace en B14. **Toute mesure et tout contrôle de la 77-22b l'excluent** : AC2 et AC3 se jouent sur les lignes 1 à 179 et 181 à 183 de
`8a53d2e04` (`--lignes` coupé autour de la l. 180), jamais sur 1 à 183.

| Étiquettes à conserver | Citées par |
|---|---|
| `sec:mcp` | `mise-a-jour-de-kesh.tex:542`, `securite.tex:126` |
| `sec:mcp-cles` | `securite.tex:128`, `sauvegarde-et-restauration.tex:799`, `mise-a-jour-de-kesh.tex:55, 60`, `premier-demarrage.tex:383` |
| `sec:mcp-activer` | `sauvegarde-et-restauration.tex:799`, `premier-demarrage.tex:383` |
| `sec:mcp-fonctionnement`, `sec:mcp-validation`, `sec:mcp-origin` | internes (et `premier-demarrage.tex:383` pour les sections MCP, à relire à l'étape 0) |
| `sec:mcp-filtre` | `installation.tex:314`, `monitoring-et-logs.tex:199` |
| `sec:mcp-outils` | `mise-a-jour-de-kesh.tex:507` |

(Relevé : `grep -rnoE "sec:mcp[a-z-]*" docs/manual/fr --include=*.tex`, hors `le-serveur-mcp.tex`, à `8a53d2e04`. Les étiquettes se gardent de toute façon : la garde de
compilation les attrape.)

**Titres cités hors du manuel, à garder mot pour mot** : « Le serveur MCP », « Comment fonctionne le serveur MCP », « Les outils du serveur MCP et leurs portées »
(manuel utilisateur, `l-agent-ia-et-le-serveur-mcp.tex:10, 15-16, 56-57`, cités par leur texte). **Titre à ajouter à cette liste** (arbitrage de l'orchestrateur,
Q-c) : celui de B3 (`sec:mcp-garanties`), que le dernier paragraphe de ce chapitre du manuel utilisateur (« Ce que Kesh garantit… ») cite aujourd'hui sous « Comment
fonctionne le serveur MCP » ; la 77-22b corrige elle-même ce renvoi (T5c, AC15 ; ligne 77-15 de § *Recoupements*).

**Étiquettes à poser** (libres sur `docs/manual` de `HEAD`, relevé du 2026-12-19, refs distantes comprises pour la troisième) : `sec:mcp-reparer-reglages` (B4b), `sec:mcp-masquage` (B9b), `sec:mcp-garanties` (B3, visée par la
77-22c).

**Hors périmètre** : les sections B10 à B17 (77-22c) et le cadre de fin du chapitre (`\keshfintroisparties` définitif, note « chapitres réécrits » : 77-22c, à la livraison
du chapitre entier ; la 77-22b n'en pose qu'un provisoire avant B10, Dc11) ; *Sécurité* (77-22a) ; la trace du filtre d'adresse (*Monitoring et logs*, `sec:mcp-journal-filtre`, 77-23) ; la recette du proxy (77-17) ; le
code et les catalogues de l'écran.

**Marqueurs `% R…`** : **`R1900`-`R1999`** (plage d'accord des trois fiches : 77-22a `R1800`-`R1899`, 77-22b `R1900`-`R1999`, 77-22c `R2000`-`R2099`). Relevé du
2026-12-19 : le plus grand marqueur de `main` est `R1748` ; aucun `R19xx` sur les refs distantes (`kesh-gate-logs/e77/77-22/marqueurs-refs.log`). Aucun marqueur
n'est posé aujourd'hui dans `le-serveur-mcp.tex`.

## Contexte relevé (à `8a53d2e04`)

- **Mesure avant** (`python3 -I scripts/langage-clair.py mesure le-serveur-mcp.tex --lignes 1-183`) : **240 phrases**, 79 au-dessus du seuil, la plus longue de
  87 mots (l. 149), 5 paragraphes de plus de cinq phrases. Pour tout le chapitre : 418 phrases, 144 au-dessus, 41 erreurs de structure, 28 `\paragraph`.
  **Taille** : 42 lignes d'inventaire (M01-M39, M41, M84, M85), 240 phrases mesurées sur les lignes 1 à 183, **dont 5 de M40** (l. 180, laissée en place, réécrite par
  la 77-22c) : la 77-22b reprend donc **235 phrases** (231 sur les l. 1-179, plus 4 sur les l. 181-183 ; `--lignes 1-179`, puis `--lignes 181-183`).
- **Mentions hors manuel dans ces lignes** : versions 0.16.0, 0.17.0, 0.15.0 ; #528, #759, #811, #812 ; le client MCP nommé et sa version (l. 4, 8, 132, 174 :
  `awk 'NR<=183 && /Claude/{print NR}'` rend 4, 8, 132, 174 ; M01 et M02 ordonnent le retrait des l. 4 et 8, que l'AC2 attrape) ; un VPN nommé (l. 119) ; Traefik (l. 125).
- **Gardes** : quatre tests lisent ces sections (G18, G23 a et b, `mcp_matrice_manuel`, et `configuration_transmise` pour la commande de B4b) ; le texte actuel est exact pour l'essentiel.

## Faussetés, promesses et réserves trouvées (retirées sans issue)

| # | Texte | Pourquoi |
|---|---|---|
| P14 | `kesh_pieces` : « leur contenu viendra dans une version ultérieure » (M39, l. 178) | **promesse non tenue** : le manuel ne décrit que la dernière version |
| P16 (partie) | « à confirmer avec le client nommé sur la 0.17.0 » (M37, l. 174) | **sans objet** : ni règle ni promesse ; #811 est fermée |

Retirés aussi : les versions et numéros d'issue du corps, le client nommé (M33), le VPN nommé (M28), Traefik (M31), les phrases sur les tests de Kesh (M03), les
paragraphes d'annonce (M07). Ni issue ni ligne de dette (règle du 2026-12-05).

## Décisions de Guy du 2026-12-19 appliquées à cette fiche

- **Q2** : le client MCP n'est plus nommé (M33 : « un client sans `Origin` n'est pas concerné », sans nom ni version de client).
- **Q7** : la fiche avance tout de suite ; M09 (110-7) se relit contre `origin/epic/110-corrections-0271` et `main` à l'étape 0.
- **H2 et Q-b (courriel de Guy du 2026-12-19, 14 h 42, « J'accepte »)** : deux sortes de limites de sécurité. **Les limites de conception** (le filtre n'est pas un
  pare-feu ; derrière un mandataire, un mandataire qui pose `X-Forwarded-For` ; une clé dispensée et une clé d'API ne passent pas par la validation humaine ; l'enveloppe
  aide sans empêcher ; la connexion de base est en lecture seule ; les outils disposent de trois connexions à la base, un appel peut attendre (**geste : révoquer la
  clé d'un agent dont les appels s'accumulent**) ; l'en-tête `Origin` ne concerne que les requêtes venues d'un navigateur) **restent au manuel**, écrites en
  **comportement et geste protecteur seulement**, sans analyse d'attaque ni scénario ni nom de scénario. **Les défauts** (M30, le dernier point de la liste de B7 ; M08, le second
  point de « Limites connues » ; M33, la phrase sur `Host` ; S47 de la 77-22a et R053 de *Monitoring et logs*, ajoutés par la validation P2) **sortent du manuel** : « retiré du manuel,
  renvoyé à l'audit de sécurité (décision de Guy du 2026-12-19) » ; la fiche ne les décrit pas, le détail est au dossier local de l'audit. **Toute limite gardée porte
  son geste protecteur** (ce que l'administrateur fait) ; sans geste réel, elle est classée en défaut et retirée de même (arbitrage de l'orchestrateur, validation P2) :
  les trois connexions gardent leur geste (B3), le caractère trompeur le sien (77-22c, B11) ; `Host`, sans geste, sort.

## Décisions de la fiche (à confirmer par la validation)

- **Dc2b — Plan** : onze sections, trois parties chacune ; les `\paragraph` de ces lignes disparaissent ; les blocs gardés restent (Dc7).

  | # | Section | Contenu | Lignes |
  |---|---|---|---|
  | B1 | Le serveur MCP (`sec:mcp`) et son fonctionnement (`sec:mcp-fonctionnement`) | ce qu'est MCP, le protocole, sans session, les instructions remises ; désactivé par défaut ; les trois écrans, Administrateur seul ; le menu caché au Comptable si M84 se vérifie | M01-M04, M84 |
  | B2 | Le parcours d'une requête | la liste ordonnée des contrôles ; les réponses HTTP en renvoi au tableau de B15 (`sec:mcp-erreurs`, 77-22c) | M05-M06 |
  | B3 | Ce que Kesh garantit, et ce qu'il ne garantit pas (`sec:mcp-garanties`, **neuve**) | lecture seule par la connexion, ce qu'un appel écrit, ce qui part chez le fournisseur du modèle, l'enveloppe qui aide sans empêcher (comportement et geste, sans scénario) ; **la clé d'API qui contourne la validation, écrite ici une fois** (B11 y renvoie) ; seule limite gardée : « les outils disposent de trois connexions à la base ; un appel peut attendre », **avec son geste** (révoquer la clé d'un agent dont les appels s'accumulent ; la révocation est immédiate : M19, preuve `crates/kesh-db/src/repositories/mcp_keys.rs:259`, la clé non révoquée est testée à chaque appel, sans cache), sans numéro d'issue ni rubrique « Limites connues » ; second point de la rubrique : retiré du manuel, renvoyé à l'audit de sécurité (décision de Guy du 2026-12-19) | M07-M08 |
  | B4 | Activer le serveur (`sec:mcp-activer`) | l'écran, l'avis d'état enregistré et de modification non enregistrée (Epic 110), la forme canonique, **la phrase « Le filtre d'adresse est activé par défaut »** (M10, omise), l'adresse exacte, restauration et réinitialisation (renvoi vers `sec:sortir-demonstration`) | M09-M12 |
  | B4b | Réparer une ligne de réglages (`sec:mcp-reparer-reglages`, **neuve**) | ligne illisible ou de version 0, entrée refusée posée hors de l'écran, bornes en tableau, la commande SQL ; **sauvegarde d'abord** (Dc8) | M13-M14 |
  | B5 | Les clés du serveur MCP (`sec:mcp-cles`) | créer (**refus et bornes en liste ou en tableau : nom requis, 255 caractères au plus, au moins une portée, portée inconnue, expiration dans le futur et au plus le 9999-12-31 (UTC), politique inconnue : M85, omise ; la version invalide est un refus de la révocation et du changement de politique, non de la création**), portées (**bloc `% mcp-portees` conservé**), révoquer, dernière utilisation, créateur actif et Administrateur, portée inconnue, restauration ; l'attribution au journal en renvoi à B14 (`sec:mcp-journal`) | M15-M23, M85 |
  | B6 | La politique de validation (`sec:mcp-validation`) | requise ou dispensée ; ce qui passe outre (deux outils) ; l'échéance et le plafond en renvoi à B11 (`sec:mcp-limites-envoi`, posée par la 77-22c ; **la tâche T3b de la 77-22c re-pointe ce renvoi**) | M24, M07 |
  | B7 | Le filtre d'adresse (`sec:mcp-filtre`) | pair TCP, mandataires déclarés, en-têtes jamais lus ; plages par défaut (**bloc `% mcp-reseaux-defaut` conservé**, `100.64.0.0/10` hors bloc, sans nom de VPN) ; familles entières ; **le dernier point de la liste est retiré** (M30 : protection de `/mcp`, retiré du manuel, renvoyé à l'audit de sécurité, décision de Guy du 2026-12-19 ; T5b, AC12) ; « ce que le filtre ne garantit pas » (comportement et geste seuls), **sans Traefik** ; jamais exposé à Internet ; **fragments G18 gardés** | M25-M32 |
  | B8 | L'en-tête Origin (`sec:mcp-origin`) | ce qu'il fait (il ne concerne que les requêtes venues d'un navigateur ; nom de scénario retiré ; **la phrase sur `Host` est retirée** : limite sans geste, classée en défaut, renvoyée à l'audit de sécurité, décision de Guy du 2026-12-19 ; T5b, AC12), origines propres, origines admises, `403` ou `401` selon l'étape (**fragment G18 gardé**), sans client nommé (Q2) | M33-M34 |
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
  - **G26** (aucun nom de tiers nouveau) ; **G29** (liste des chapitres inchangée) ; les trois titres cités par le manuel utilisateur, plus celui de B3 (Q-c) ;
  - **G14 à G16** (`configuration_transmise.rs`, qui lit le manuel d'administration assemblé) : la commande `docker compose exec mariadb` de B4b entre dans sa
    grammaire (`les_services_cites_existent`) ; la commande doit nommer un service du compose. Le test est à jouer avec les gardes (AC8).
- **Dc8 — Un geste qui écrit en base se précède d'une sauvegarde** : la suppression d'une ligne `mcp_server_settings` par SQL (B4b) ; une phrase, renvoi à
  *Sauvegarde et restauration*. Aucune commande n'est jouée sur la base du NAS.
- **Dc11 — Ordre avec la 77-22c** : la 77-22b s'écrit d'abord, dans le même fichier ; la 77-22c suit, sur la tête de la 77-22b. Les renvois entre les deux passent
  **par étiquette seulement** (`sec:mcp-erreurs`, `sec:mcp-journal`, `sec:mcp-limites-envoi` dans un sens, `sec:mcp-garanties` dans l'autre), jamais par numéro de section ou de ligne.
  **Cadre de la mise en page entre les deux livraisons** : la 77-22b pose `\keshdebuttroisparties` après le `\section` **et `\keshfintroisparties` avant B10** (le
  premier `\paragraph` ancien), de sorte que les `\paragraph` anciens de B10 à B17 ne s'impriment pas en mise en page compacte ; la 77-22c **déplace** ce
  `\keshfintroisparties` en fin de chapitre (T2). Le chapitre suivant rouvre `\keshdebuttroisparties` de lui-même.

## Recoupements

| Avec | Quoi | Traitement |
|---|---|---|
| **77-22c** (même fichier) | B2 → B15, B5 → B14, B6 → B11, M40 (l. 180) | renvois par étiquette (Dc11) ; `sec:mcp-limites-envoi` posée par la 77-22c ; tant que la 77-22c n'est pas livrée, le renvoi de B6 vise `sec:mcp-envois` ; **la 77-22c le re-pointe vers `sec:mcp-limites-envoi`** (sa tâche T3b, son AC13) |
| **77-22a** (*Sécurité*) | S50 renvoie à `sec:mcp` (règle en M08 et M51) | étiquette `sec:mcp` conservée ; la cible de S50 devient `sec:mcp-garanties` (inventaire corrigé) |
| **77-19a** (livrée) | `premier-demarrage.tex:383` renvoie aux sections MCP ; la 77-19a demande que la l. 52 renvoie à `sec:sortir-demonstration` (boucle) | étiquettes conservées ; la boucle se ferme (M12) |
| **77-17** (livrée) | `installation.tex:314` renvoie à `sec:mcp-filtre` ; Traefik retiré par décision de Guy du 2026-12-08 | étiquette conservée ; B7 sans Traefik |
| **77-23** (livrée) | `monitoring-et-logs.tex:199` renvoie à `sec:mcp-filtre` ; `sec:mcp-journal-filtre` | étiquette conservée ; renvoi |
| **77-21** (à venir) | `mise-a-jour-de-kesh.tex:507, 542` citent `sec:mcp-outils` et `sec:mcp` | étiquettes conservées |
| **77-15** (manuel utilisateur, à venir) | cite trois titres de ces sections par leur texte ; son dernier paragraphe (« Ce que Kesh garantit… », `l-agent-ia-et-le-serveur-mcp.tex`) renvoie les garanties à « Comment fonctionne le serveur MCP », qu'elles vont quitter pour B3 | titres conservés ; **arbitrage de l'orchestrateur, Q-c, variante simple** : B3 n'est pas une sous-partie de « Comment fonctionne… » ; **la 77-22b corrige elle-même** la seule phrase du manuel utilisateur qui renvoie les garanties à « Comment fonctionne le serveur MCP » (`docs/manual/fr/chapitres/utilisateur/l-agent-ia-et-le-serveur-mcp.tex:56-57`) vers le titre de B3 (T5c, AC15) ; on n'attend pas la 77-15, qui reprend le chapitre ensuite |
| **Epic 110** | la 110-7 réécrit M09 (l. 46) et ajoute l'avis d'état enregistré / « Modification non enregistrée … » (`McpSettingsSection.svelte`, catalogue fr-CH) | relue à l'étape 0 ; la fiche suit `main` ; M09 inscrit l'avis |
| **Garde `configuration_transmise`** (G14 à G16) | lit le manuel d'administration assemblé ; la commande de B4b est dans sa grammaire | jouée avec les gardes (AC8, ligne *Gates*) |
| **77-23** (livrée), *Monitoring et logs* | `monitoring-et-logs.tex:210` (`% R053`) relève du même sujet que M30 | **retrait de la ligne** (T5d, AC14) ; c'est le marqueur `R053` de *Monitoring et logs* qui disparaît, et lui seul : les cinq autres sites de `R053` restent (`import-bancaire.tex:245`, `comptabilite-analytique.tex:48`, `facturation.tex:254`, `presentation-de-kesh.tex:81`, `prerequis-systeme.tex:214`), la numérotation n'étant pas unique dans le manuel ; il n'est pas réattribué (`R054` garde son numéro) ; aucune garde ne lit ce marqueur (`grep -rn R053 crates/*/tests` : vide) |
| **77-22a** (*Sécurité*) | `securite.tex:118` (S47) : même défaut que S72 | retrait porté par la 77-22a (sa tâche T3b, son AC14) ; sans effet sur ce chapitre |
| **Epic 80** (sur sa branche) | `epic/80` modifie 2 lignes de `le-serveur-mcp.tex` : la **l. 55** (B4b, **portée par la 77-22b**) et la **l. 311** (B17, portée par la 77-22c) ; les deux changent la règle de refus d'une restauration (table manquante ou inconnue, renvoi au paragraphe *Compatibilité*) | M13 (« une version qui ne porte pas ces tables ») s'aligne dessus à l'étape 0 ; à leur entrée dans `main`, l'intégrateur les reporte (décision de Guy du 2026-12-12) |
| **Écran du serveur MCP** (code) | `mcp-server-guarantee-proxy` nomme Traefik (garde G23 c) | relevé pour une issue (T5), **non modifié** |
| **Issues nommées par le texte** | #759 (P3, ouverte), #528, #811, #812 (fermées) | règles sans numéro ; aucune issue ouverte ni fermée ici |

## Critères d'acceptation

- **AC1 — Aucune promesse sans preuve.** Chaque règle possédée figure à la section `## 77-22b` de l'inventaire. Marqueurs, comme deux ensembles :
  `grep -oE '%.*' le-serveur-mcp.tex | grep -oE '\bR19[0-9]{2}\b' | sort -u` égale la table des marqueurs de la 77-22b. P14 et P16 (M37) n'existent plus :
  `grep -niE "viendra|à confirmer|vraisemblablement|non éprouvé|pas éprouvé|observé"` sur les sections B1 à B9b ne rend que des usages justifiés par écrit (**sonde
  positive** : sur le fichier d'avant, au moins les lignes 37, 125, 132, 174, 178).
- **AC2 — Aucune version, aucune issue, aucun tiers** dans les sections B1 à B9b : `grep -nE "\\bv?0\\.1[5-8]\\.[0-9]\\b|\\\\#[0-9]{2,4}"` : zéro ;
  `grep -niE "Claude|Traefik|Tailscale"` : zéro. **Le paragraphe de la l. 180 (M40, laissé en place pour la 77-22c) est exclu** : les commandes se jouent sur les
  lignes 1 à 179 et 181 à 183 de `8a53d2e04` (`sed -n '1,179p;181,183p'`) ; sur 1 à 183, elles rendent la l. 180 (« 0.17.5 ») à tort.
- **AC3 — Les trois parties, le langage clair**, mesurés sur les lignes de B1 à B9b, **l. 180 exclue** (`--lignes 1-179`, puis `--lignes 181-183`) : aucune phrase au-dessus de 25 mots (20 dans une étape),
  aucun paragraphe de plus de cinq phrases, aucun terme à éviter (« encaissement » devient « règlement »), aucune partie manquante, aucun `\paragraph`.
  `\keshdebuttroisparties` suit le `\section`, une fois ; **`\keshfintroisparties` provisoire** (Dc11) : une fois, avant B10 (`grep -c 'keshdebuttroisparties\|keshfintroisparties'
  le-serveur-mcp.tex` rend 2, 0 avant).
- **AC4 — Les étiquettes et les titres.** Celles de § *Périmètre exact* résolvent (`grep -c 'label{<étiquette>}'` = 1) ; `sec:mcp-reparer-reglages` et
  `sec:mcp-masquage` et `sec:mcp-garanties` existent ; tout `\ref` vise une étiquette qui existe ; les trois titres cités par le manuel utilisateur sont présents mot pour mot.
- **AC5 — Pas de doublon.** « 24 heures » et « 20 envois » : zéro dans B1 à B9b (renvoi), **après normalisation** `sed 's/~/ /g;s/\\_/_/g'` avant le `grep` (le fichier
  écrit « 24 heures » à la l. 103 et « 24~heures » à la l. 206) ; la clé d'API qui contourne la validation : une fois, en B3. Relevé fermé (Dc3).
- **AC6 — Toute règle visible s'écrit.** Le filtre activé par défaut (M10), le nom de clé de 255 caractères (M16), **les refus de la création d'une clé (M85 : nom
  requis, au moins une portée, portée inconnue, expiration dans le futur et au plus le 9999-12-31 UTC, politique inconnue ; `grep -c "futur" le-serveur-mcp.tex` rend
  1 ou plus après réécriture, 0 avant)**, les bornes des réglages (M14, tableau), l'avis d'état enregistré et de modification non enregistrée (M09), le menu caché au
  Comptable (M84, si vrai).
- **AC7 — Les faits cités se relisent.** Chaque message cité est égal à sa source (catalogue fr-CH par clé, `mcp/textes.rs`) ; la commande SQL de B4b a servi sur une
  installation jetable, ou est écrite « non éprouvée » dans la fiche.
- **AC8 — Les gardes.** `textes_coherents` vert (G18 et ses trois fragments, G23 a et b, G26, G29) ; `mcp_matrice_manuel` vert ; **`configuration_transmise` vert**
  (la commande de B4b, Dc7 ; la garde lit le manuel assemblé).
- **AC9 — Compilation.** `make -C docs/manual admin user` compile hors du dépôt, sans `undefined reference` ni `Overfull \hbox` nouveau ; **aucun PDF commité**.
- **AC10 — Le manuel, PDF compris.** Le PDF compilé hors dépôt, lu aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`), ne dit plus « Tailscale », « Traefik »
  ni « Claude Code 2.1.312 » dans les sections B1 à B9b ; il dit que le filtre d'adresse est **activé par défaut** par la phrase « Le filtre d'adresse est activé par défaut » (B4, M10). **Sonde** : `grep -oF "filtre d’adresse est
  activé par défaut"` (apostrophe typographique du PDF) rend **0** sur le PDF du dépôt, aplati, et **1** sur le PDF compilé ; ni « activé par défaut » seul (2 avant : la
  case « rester connecté » et le serveur MCP « désactivé par défaut »), ni « filtre d’adresse activé » (nom de la case, déjà dans le PDF). Dans le `.tex` :
  `grep -cF "filtre d'adresse est activé par défaut"` rend 0 avant, 1 après. Mesure « avant » du 2026-12-19 : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' ' | grep -oF
  "filtre d’adresse est activé par défaut" | wc -l` rend 0.
- **AC11 — Pas d'E2E.** Documentation : gardes de texte et compilation seulement.
- **AC12 — Les retraits de la décision de Guy du 2026-12-19** (M30, `Host`, détail de M08), sur les lignes 1 à 179 et 181 à 183 d'avant la réécriture, puis sur B1 à B9b
  après : `grep -ciE "limite de d[ée]bit"` rend 0 (**1 avant**, l. 121) ; `grep -cE "Limites connues|\\\\#759"` rend 0 (**1 avant**, l. 41) ; `grep -cF 'texttt{Host}'` rend 0
  (**1 avant**, l. 132). B3 garde « trois connexions » avec son geste. Sonde qui discrimine (`grep -c "trois connexions"` vaut 1 avant et 1 après, elle ne prouve rien) :
  `tr '\n' ' ' < le-serveur-mcp.tex | tr -s ' ' | grep -oE "trois connexions.{0,300}" | grep -c "révoqu"` rend 1 au moins (fenêtre de 300 caractères, indépendante des points) (**0 avant**, rejouée sur le `.tex` et sur
  le PDF aplati `pdftotext admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`, même motif) : la phrase des trois connexions nomme la révocation de la clé.
- **AC13 — Le geste de chaque limite gardée** (arbitrage de l'orchestrateur) : B3 (trois connexions : révoquer la clé), B7 (mandataire : le déclarer, jamais la
  passerelle), B3 (clé dispensée et clé d'API : ne dispenser qu'en connaissance de cause, ne pas donner une clé d'API au même agent). Relevé fermé à l'étape 0 : chaque
  puce de « ne garantit pas » se termine par un geste ou est retirée.
- **AC14 — R053 de *Monitoring et logs*.** `grep -c "sans limite de débit" monitoring-et-logs.tex` rend 0 (**1 avant**, l. 210) ; `grep -c "% R053" monitoring-et-logs.tex`
  rend 0 (**1 avant**) ; `% R052` et `% R054` y restent (1 chacun) ; `grep -rniE "limit(e|ation) de d[ée]bit" docs/manual/fr` ne rend plus que `installation.tex:315`
  (règle de conception : Kesh n'exige rien du proxy) une fois la 77-22a livrée ; avant elle, aussi `securite.tex:118`. Sonde positive : 4 sites avant, aux quatre fichiers.
- **AC15 — Le manuel utilisateur (Q-c).** Dans `l-agent-ia-et-le-serveur-mcp.tex`, le renvoi des garanties vise le titre de B3 : `tr '\n' ' ' < l-agent-ia-et-le-serveur-mcp.tex | tr -s ' ' |
  grep -oF '§ \emph{Comment fonctionne le serveur MCP}' | wc -l` rend 0 (**1 avant**, l. 56-57) et la même lecture avec `§ \emph{Ce que Kesh garantit, et ce qu'il ne garantit pas}` rend 1
  (0 avant) ; les trois autres titres cités (l. 10, 15-16) ne changent pas.

## Tâches

- [x] **Étape 0** : relire au code les lignes « à relire » (M09, M11, M13, M18, M21, M29, M36, M39, M41, M84, M85) ; `git diff main..origin/epic/110-corrections-0271
  -- le-serveur-mcp.tex` (M09, avis d'état) et `origin/epic/80-baux-loyers` (lecture seule ; l. 55 : M13) ; relevé fermé des lignes « garde » (Dc3) ; la commande SQL de B4b sur une
  installation jetable.
- [x] T0 — Recompter la section `## 77-22b` de l'inventaire (42 lignes, 4 omises : M10, M16, M84, M85) et dresser la table des marqueurs.
- [x] T1 — B1 à B4b ; `\keshdebuttroisparties` ; mesurer (l. 180 exclue, AC2 et AC3) ; commit.
- [x] T2 — B5 à B9b ; **`\keshfintroisparties` provisoire avant B10** (Dc11) ; la l. 180 (M40) reste en place telle quelle ; commit.
- [x] T3 — **Manuel** : les règles visibles de l'AC6 figurent aux sections, chacune une fois.
- [x] T4 — L'inventaire final ; commit.
- [x] T5 — **Relevé seulement** : le texte de l'écran `mcp-server-guarantee-proxy` qui nomme Traefik ; une issue si le Project Lead le veut ; commit.
- [x] T5b — **Q-b** : le manuel retire (AC12) le dernier point de la liste de B7 (`le-serveur-mcp.tex`, l. 121), le détail de la rubrique « Limites connues » (l. 41, ne gardant que les trois connexions et leur geste) et la phrase sur `Host` (l. 132) ; renvoyés à l'audit de sécurité. Aucune garde ne lit ces passages : `grep -n "limite de débit" crates/kesh-api/tests/textes_coherents.rs` ne rend rien au 2026-12-19, à reconfirmer à l'étape 0. La limite de B3 s'écrit en comportement et geste (trois connexions, un appel peut attendre, révoquer la clé).
- [x] T5c — *(sans objet, voir le Dev Agent Record)* **Q-c** : corriger dans `docs/manual/fr/chapitres/utilisateur/l-agent-ia-et-le-serveur-mcp.tex` (l. 56-57) le titre cité, « Comment fonctionne le serveur MCP » devenant le titre de B3, « Ce que Kesh garantit, et ce qu'il ne garantit pas » (AC15) ; seule cette phrase change ; commit.
- [x] T5d — **Retrait de R053** : supprimer la ligne `% R053` de `monitoring-et-logs.tex` (l. 210) ; c'est le marqueur de *Monitoring et logs* qui disparaît (celui de `presentation-de-kesh.tex:81` reste), il n'est pas réattribué (AC14) ; le dire dans l'inventaire (§ *Décompte*, règles retirées) ; commit.
- [x] T6 — Gardes ciblées, compilation hors dépôt, mesure après, relecture du PDF aplati (AC10). Poussée de la branche à chaque étape franchie.

## Gates

Documentation seule, par la place de la station et `scripts/mem-guard.sh` : `cargo nextest run -E 'binary(textes_coherents) | binary(mcp_matrice_manuel) | binary(configuration_transmise)'` ;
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

Aucun module de production. Fichiers : `le-serveur-mcp.tex` (sections B1 à B9b), une phrase de `l-agent-ia-et-le-serveur-mcp.tex` (T5c), une ligne de `monitoring-et-logs.tex` (T5d), l'inventaire commun. Références : `docs/manual/guide-de-redaction.md`,
`docs/manual/shared/gabarit-section.tex`, fiche modèle `77-19a-admin-premier-acces.md` ; code : `crates/kesh-api/src/{mcp/*, routes/{mcp_keys.rs,mcp_server_settings.rs},
services/{cles_mcp.rs,poignees.rs}, lib.rs}`, `crates/kesh-db/src/entities/{mcp_server_settings.rs,mcp_key.rs}` ; gardes :
`crates/kesh-api/tests/{textes_coherents.rs,mcp_matrice_manuel.rs}`. Aucune commande sur la base du NAS.

## Change Log

- 2026-12-19 : fiche issue de la scission de la 77-22 (Opus 5.5), décisions de Guy du 2026-12-19 (Q1, Q2, Q7, recommandations acceptées) ; 41 lignes d'inventaire
  (`M01`-`M39`, `M41`, `M84`), 3 omises, environ 240 phrases ; marqueurs `R1900`-`R1999`. Validation non commencée (prompt commun `77-22bc-validate-prompt-p1.md`).
- 2026-12-19 : **Validation P1 (Sonnet) b 0/1/6/8, c 0/2/3/5 ; remédiée.** Rapport :
  `kesh-gate-logs/e77/77-22/validation-bc-p1.md`. **H2 et Q-b remédiés selon la décision de Guy du 2026-12-19 (limites de conception gardées, défauts renvoyés à l'audit) ; passe P2 (Opus) à suivre** (B3, B7, B8 ; lignes d'inventaire M08, M30, M31, M33, M51, M64). **Arbitrages de l'orchestrateur** :
  **Q-a** (H1, pour la 77-22c) : l'exception « racine du projet » de la garde G25 se retire dans la 77-22c, avec le retrait de `.mcp.json` ; **Q-c** : le titre de B3
  s'ajoute aux titres cités par le manuel utilisateur, la 77-22 en avertit la 77-15 par une ligne de recoupement, sans sous-partie. **Remédiations** : M1 (l. 180
  exclue des mesures), M2 (renvoi de B6 : tâche T3b de la 77-22c), M3 (`M85` et `M86` à l'inventaire, preuve de couverture rejouée : `diff` vide, `uniq -d` vide,
  159 lignes = 73 + 42 + 44, 16 omises), M5 (Epic 110 : un avis à l'écran, inscrit en M09), M6 (sondes normalisées), M7 (Q-c) ; L1 à L4, L6, L8, L9 et L10 (L5 et L7 :
  77-22c). Fiche de 42 lignes d'inventaire, 4 omises. Le Change Log d'origine reste vrai à sa date (41 lignes).
- 2026-12-19 : **Validation P2 (Opus) b 0/0/5/7, c 0/0/2/6 (+1 MEDIUM 77-22a), remédiée ; passe P3 (Sonnet) à suivre.** Rapport :
  `kesh-gate-logs/e77/77-22/validation-bc-p2.md`. **Arbitrages de l'orchestrateur** : (1) les défauts retirés ne sont plus décrits (fiches et inventaire, publics) : chaque
  mention se réduit à « sujet — retiré du manuel, renvoyé à l'audit de sécurité (décision de Guy du 2026-12-19) » ; (2) les limites gardées portent un geste : trois
  connexions (révoquer la clé), caractère trompeur (refuser l'envoi, 77-22c) ; **`Host`, sans geste réel, est classée en défaut et retirée** ; (3) S47 (`securite.tex:118`)
  suit S72, retrait ajouté à la 77-22a ; (4) **R053** de `monitoring-et-logs.tex:210` (même sujet) : T5d, AC14 ; le marqueur de *Monitoring et logs* disparaît (celui de `presentation-de-kesh.tex:81` reste), non réattribué ;
  (5) T5b et le retrait de la l. 41 reçoivent leur AC et leur sonde (AC12) ; (6) **Q-c, variante simple** : la 77-22b corrige elle-même le renvoi du manuel utilisateur
  (T5c, AC15), sans attendre la 77-15 ; (7) M5 corrigée côté c. **Remédiations** : M-1 (et L8 : `configuration_transmise` à l'AC8 et aux *Gates*), M-3 (T5c), M-4
  (AC12), M-5 (propagation aux fiches et à l'inventaire), M-6 (R053), M-7 (77-22a) ; L-1 (sonde de l'AC10 : phrase absente du PDF, 0 avant, 1 après), L-2 (« pas éprouvé »
  à l'AC1), L-3 (gestes, AC13), L-4 (M85, M86 : inventaire), L-5 (`\keshfintroisparties` à l'AC3), L-6 (235 phrases), L-8, L-9 (inventaire : en-tête, § *Décompte*, S72).
  Preuve de couverture rejouée : `diff` vide, `uniq -d` vide, 159 lignes = 73 + 42 + 44, 16 omises.
- 2026-12-19 : **Validation, bilan (P1 Sonnet, P2 Opus, P3 Sonnet).** Tendance (CRITICAL/HIGH/MEDIUM/LOW) : P1 b 0/1/6/8, c 0/2/3/5 ; P2 b 0/0/5/7, c 0/0/2/6 ; P3 b 0/0/0/5, c 0/0/0/3 (aucun finding au-dessus de LOW : arrêt de la boucle). Modèles : Sonnet, Opus, Sonnet. Décisions de Guy du 2026-12-19 : limites de conception gardées avec leur geste protecteur, défauts retirés du manuel et renvoyés à l'audit de sécurité, sans description. Rapport P3 : `kesh-gate-logs/e77/77-22/validation-bc-p3.md`. **LOW corrigés en un lot** (sonde « trois connexions » de l'AC12 remplacée par une sonde 0 avant / 1 après ; preuve de la révocation immédiate : M19 et `mcp_keys.rs:259`, non S45 ; R053 : celui de *Monitoring et logs* seul ; AC15 de la c : phrase de geste « Refusez l'envoi » et sondes par puce, branche de l'AC16 retenue ; défauts désignés par leur sujet seulement ; client nommé sans nom hors motifs de sonde). **Passe ciblée (Haiku) à suivre.**
- 2026-12-19 : **P4 ciblée (Haiku) 0/0/0/5, LOW de texte corrigés et vérifiés par grep sans passe de plus ; validation terminée** (4 passes : Sonnet, Opus, Sonnet, Haiku ciblée). Prémisses relues avant correction (L-C : `grep -rn R053 docs/manual/fr` rend six sites ; L-E : `textes_coherents.rs:3319` porte « dépôt de Claude Code, `.mcp.json` (:3616) »). Vérifications : L-A `grep -cF "Ne dispensez qu'une clé"` sur la c = 2 (sonde de l'AC15 et ce relevé), `grep -cF "Refusez l'envoi"` = 1 sur la sonde ; L-B `grep -cF 'grep -oE "trois connexions.{0,300}"'` sur la b = 1, `grep -cF '[^.]*trois'` = 0 ; L-C `grep -cF 'numérotés par chapitre'` = 0 sur la b, la c et l'inventaire, `grep -cF 'cinq autres sites de `R053`'` = 1 sur la b et 1 sur l'inventaire ; L-D `grep -c "Claude Code" 77-22-inventaire-regles.md` = 0 ; L-E `grep -cF 'dépôt de Claude Code, `.mcp.json` (:3616)'` = 1 sur la c et 1 dans `textes_coherents.rs`, `grep -cF 'dépôt du client nommé'` sur la c = 0.
- 2026-12-28 : **développement (Opus 5.6)**, avec l'autre fiche du chapitre ; `origin/main` (v0.31.0) fusionné, relecture au code, chapitre réécrit. Fiche en `review`, revue à lancer.

## Dev Agent Record

**Développement du 2026-12-28 (Opus 5.6), à `2e3df367f` (v0.31.0). La 77-22b et la 77-22c sont livrées ensemble, en un seul chapitre.**

| Mesure (`langage-clair.py`, chapitre entier) | Avant | Après |
|---|---|---|
| Phrases | 420 | 716 |
| Plus longue phrase | 93 mots | 24 mots |
| Phrases au-dessus du seuil | 144 | 0 |
| Paragraphes de plus de cinq phrases | non relevé | 0 |
| Erreurs de structure | 41 | 0 |
| Termes à éviter | 1 | 0 |
| Mots (`wc -w`) | 10328 | 8009 |

- **Marqueurs** : la plage prévue n'est plus libre ; `R2300`-`R2378` (79, pour les deux fiches), table à la fin de l'inventaire.
- **Relecture au code** : ce qu'elle change est au § *Relecture au code et marqueurs* de l'inventaire.
- **Composition** hors du dépôt (`make admin user`) : aucune référence indéfinie dans les deux manuels, aucun débordement dans le chapitre, pages regardées. PDF de recette : `kesh-gate-logs/e77/77-22/`.
- **Gardes** : lot `textes_coherents`, `configuration_transmise`, `mcp_matrice_manuel`, `lexique_sondes`, `test(le_manuel)` sur `3b8c2b250` : 129 réussis, 1 rouge (G2, « Réglages » en capitale dans le tableau du journal). Texte corrigé (`3d31a6e22`), puis `textes_coherents` et `mcp_matrice_manuel` rejoués : 84 réussis, 0 échec.
- **Non éprouvé** : ni le pas à pas, ni la commande SQL de réparation n'ont été joués sur une installation jetable ; tout est lu au code.
- **Plan** : l'ancien paragraphe des contrôles devient une section à part, *Le parcours d'une requête* (`sec:mcp-parcours`), en plus des sections prévues.
- **T5b, T5d, AC12, AC14** : passages retirés, `R053` retiré de `monitoring-et-logs.tex`, sans description.
- **T5c et AC15 sans objet** : le chapitre utilisateur, réécrit depuis, ne cite plus le titre visé.
- **T2, Dc11** : pas de cadre provisoire, les deux fiches étant livrées d'un coup.
- **T5** : texte d'issue prêt, hors du dépôt (`kesh-gate-logs/e77/77-22/`).
