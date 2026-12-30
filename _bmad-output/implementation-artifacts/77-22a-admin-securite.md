# Story 77-22a : Manuel d'administration, « Sécurité » (#1507)

Status: review

Fiche issue de la scission de la 77-22, décidée par Guy le 2026-12-19. Remise à jour le 2026-12-29 sur la branche `story/77-22a-securite` (la 0.32.0 en
préparation). Epic 77. **Aucune migration, aucun code de production, aucun changement d'API.** Inventaire : section `## 77-22a — Sécurité` de
`77-22-inventaire-regles.md` (lignes `S01`-`S81`).

## Story

En tant qu'administrateur, je veux savoir ce que Kesh protège lui-même et ce qui reste à ma charge, afin de ne compter sur aucune protection que Kesh n'offre pas.

## Périmètre

`docs/manual/fr/chapitres/administration/securite.tex`, **entier** (241 lignes, 57 471 octets).

- **Étiquettes à garder**, citées ailleurs : `sec:auth-jwt`, `sec:duree-inactivite`, `sec:rester-connecte`, `sec:api-keys`, `sec:rbac-permissions`,
  `sec:conformite-audit`, `sec:supports-modifiables`, `sec:firewall` ; `sec:securite` est déjà posée.
- **Étiquettes à créer avec la section** : `sec:blocage-connexion` (A4), `sec:tva-droits` (A10). Elles n'existent pas encore.
- **Hors du chapitre**, une ligne chacun :
  - la note « Déjà réécrits » (`a-propos-de-ce-manuel.tex`), l'annexe `sec:evolutions-par-version`, l'inventaire ;
  - `migrer-depuis-un-autre-logiciel.tex:44` : retirer « et l'absence de limite de débit » ;
  - `sauvegarde-et-restauration.tex:377` (R2462) : renvoyer à `sec:conformite-audit`, où va la fusion du journal ;
  - `migrer-depuis-un-autre-logiciel.tex:55` et `utilisateur/gestion-de-votre-compte.tex:108` : le guide de l'API par son adresse publique au tag, non « dans le dépôt » ;
  - la garde G6 de `crates/kesh-api/tests/textes_coherents.rs` (l. 792-813) : ses interdits restent sur les deux textes ; la présence de « Dans quelle version »
    n'est plus exigée que dans `docs/api-external.md` ; pour le manuel, un positif de lecture (`API_KEY_ADMIN_FORBIDDEN` présent).
- **Hors périmètre** : *Le serveur MCP* ; *Configuration* (variables et bornes) ; *Installation* (proxy) ; *Conformité légale suisse* ; *Premier démarrage* ;
  *Sauvegarde et restauration* ; *Mise à jour de Kesh* (**pas rouvert**) ; le reste du manuel utilisateur et du code.
- **Marqueurs** : **`R4600`-`R4699`** (aucun `R27xx` sur la branche au 2026-12-29), puis `R4702`-`R4707` aux revues P1 et P2 ; `R4618`, `R4700` et `R4701` retirés. **Conservés sur leur règle** : `R1270`-`R1277`, `R1272b`, `R1280`, `R1284`,
  `R1511`-`R1514`, `R1861`, `R1864`, `R1877`-`R1881`.

**Mesure avant** (à refaire à la fin) : 267 phrases, 98 au-dessus de 25 mots, la plus longue de 165 mots (l. 47), 10 paragraphes de plus de cinq phrases, 1 terme
à éviter (l. 100), 11 sous-sections et 11 erreurs de structure.

## Phrases fausses (corrigées ou retirées, sans issue ; détail à l'inventaire)

Lignes du chapitre actuel : changer le secret des sessions ne force **pas** à se reconnecter (24) ; aucune étiquette ni canal d'annonce de sécurité (239) ; Kesh ne
lit pas ses secrets d'un gestionnaire (22) ; le HTTP n'est pas réservé au développement (6) ; consignes 0.17.3 et 0.17.4 périmées, déjà dans *Mise à jour de
Kesh* (33, 59) ; « pas d'écran de mot de passe », trompeuse (108) ; liste des routes d'administration non close (101) ; « API comparables » (109) ; encadré « Dans
quelle version ? » (102, 123) ; guide « dans le dépôt » (127) ; « conditions 1 à 4 » et « journal de bord » (179-182) ; « supérieure à » (206) ; avis sur la
signature qualifiée (213). Sortent aussi : citations de loi, versions, numéros d'issue, outils tiers, historique des formulations.

## Décisions de Guy appliquées

- **2026-12-19** : Q3, les droits sur les décomptes de TVA ont leur section, en tableau ; Q4, garder ce que l'administrateur voit ou règle, retirer le chemin du
  cookie et les noms de colonnes ; Q5, le guide de l'API par son adresse publique au tag (G19) ; Q6, ni commande de pare-feu ni outil tiers ; Q9, écrire ce qui
  ferme les sessions d'un compte. La dernière phrase du point « Moindre privilège » est retirée.
- **Q8 (texte de montée 0.17.3 et 0.17.4)** : sans objet depuis la réécriture de *Mise à jour de Kesh*. Rien ne se déplace ; les phrases sortent du chapitre.
- **La section TVA** (décision de l'orchestrateur, 2026-12-29) : titre « La TVA : droits et traces » ; elle couvre les décomptes (Q3) et les autres gestes de TVA,
  une ligne par geste. Les effets comptables restent au manuel utilisateur.

## Plan

Trois parties par section (concept, comment faire, règles et limites).

| # | Section | Contenu | Lignes |
|---|---|---|---|
| A1 | Servir Kesh en HTTPS | aucun autre site ne peut afficher les pages de Kesh dans un cadre ; le proxy en renvoi | S01-S04 |
| A2 | Protéger les secrets | `.env` ; changer le secret des sessions (P1) | S05-S08, S73 |
| A3 | Les sessions (`sec:auth-jwt`) | cookies, renouvellement, rejeu, mots de passe ; ce qui ferme les sessions ; les clés d'API et du serveur MCP n'en font pas partie | S09-S16, S74, S75, S77, S81 |
| A4 | Le blocage après des échecs de connexion (`sec:blocage-connexion`) | par adresse ; tout le reste en renvoi, dont ce qui compte comme un échec (`sec:servir-https`, *Configuration*, *Dépannage*) | S17-S19 |
| A5 | La durée d'inactivité (`sec:duree-inactivite`) | les quatre écarts en puces ; clients hors navigateur | S20-S25, S76 |
| A6 | Rester connecté (`sec:rester-connecte`) | marqueurs conservés, règle inchangée | S26-S29 |
| A7 | Les clés d'API (`sec:api-keys`) | règle générale « aucune route d'administration » ; tableau `keshrefus` de **toutes** les opérations fermées (dont la gestion des clés, le battement d'activité, l'accusé en période figée) ; « sauf celles-là, ce que fait le Comptable » ; traces d'une lecture en puces ; la liste des clés et ses règles en renvoi textuel au manuel utilisateur | S30-S50, S72, S78 |
| A8 | Les rôles (`sec:rbac-permissions`) | tableau conservé ; effet d'un changement de rôle (session : au renouvellement, renvoi R1516 ; clé : à chaque requête) ; assistant | S51, S52, S79 |
| A9 | Le journal d'audit (`sec:conformite-audit`) | ce qui s'inscrit (les deux motifs gardés par le test, une fois chacun), consultation, fusion à l'import et effacement de la démonstration | S53-S55, S57, S64, S65 |
| A10 | La TVA : droits et traces (`sec:tva-droits`) | tableau geste, rôles, clés, action d'audit | S56, S80 |
| A11 | Ce qui protège les écritures (`sec:supports-modifiables`) | verrou, gel, décompte, empreinte de l'export | S58-S63, S66, S67 |
| A12 | Le pare-feu (`sec:firewall`) | principes seuls | S68, S69 |
| A13 | Tenir l'hôte et Kesh à jour | sans outil nommé ; notes de version | S70, S71 |

Règles de rédaction : une règle s'écrit une fois, ailleurs un renvoi (textuel vers le manuel utilisateur, sans `\ref`) ; aucune loi, version, issue ni outil tiers
dans le corps (Docker, Compose, MariaDB, Nginx, Caddy restent) ; aucune valeur de variable déjà écrite à *Configuration* ; **aucune analyse d'exploitation ni
recommandation de durcissement** (le dépôt est public).

## Critères d'acceptation

- **AC1** : chaque règle gardée ou neuve figure à l'inventaire avec sa preuve ; les marqueurs du chapitre égalent, comme ensembles, ceux de l'inventaire et les
  marqueurs conservés. La sonde
  `grep -niE "forçant|reconnecter|\{security\}|multi-instances|strictement au développement|n'a pas encore d'écran|comparables|Dans quelle version|api-external|condition [1-4]|journal de bord|supérieure à|p\. ex"`
  ne rend plus que des usages justifiés (avant : lignes 6, 22, 24, 35, 101, 106, 108, 123, 127, 179 à 182, 206, 213, 239).
- **AC2** : zéro (`grep -niE`) pour les citations de loi (`OLICo|LSCSE|LTVA|958f|art\. [0-9]`), pour les versions et issues (`v?0\.[0-9]+\.[0-9]+`, `\\#[0-9]{2,4}`), pour les
  tiers (`Let's Encrypt|Certbot|Mozilla|Vault|AWS|Doppler|systemd|ufw|unattended|Axum|Tower`). Les adresses (lignes à `https://`) sont hors de la sonde : celle du guide de l'API porte le tag.
- **AC3** : `langage-clair.py` : aucune phrase au-dessus du seuil, aucun paragraphe de plus de cinq phrases, aucun terme à éviter, aucune partie manquante.
- **AC4** : chaque étiquette du périmètre existe une fois ; tout `\ref` résout ; **chaque renvoi entrant trouve encore ce qu'il annonce** (relevé par
  `grep -rn 'ref{sec:…}' docs/manual/fr/`, et la promesse de `gestion-de-votre-compte.tex:108` : la liste des opérations fermées aux clés).
- **AC5** : aucune borne ni valeur par défaut de variable redite ; la durée « 1440 » une seule fois.
- **AC6** : au chapitre ce qui n'est écrit nulle part (opérations fermées aux clés, ce qui ferme les sessions, clés d'API et MCP non
  révoquées avec le mot de passe, TVA) ; ce qui est écrit ailleurs (ce qui compte comme un échec de connexion, seuils, proxy, second compteur, réponse `429`, nom de clé de 255 caractères) est un renvoi.
- **AC7** : sur le secret des sessions, le chapitre dit que les sessions en cours reprennent au renouvellement suivant, et rien d'autre.
- **AC8** : chaque message cité égale le catalogue fr-CH ; le blocage et le changement de secret sont éprouvés sur une installation jetable, ou notés « non
  éprouvés » ici.
- **AC9** : `textes_coherents` (G6 ajustée), `audit_route_registry`, `configuration_transmise` et les gardes des consignes de l'epic sont verts.
- **AC10** : le manuel compile hors du dépôt sans référence indéfinie ; PDF lu aplati ; **aucun PDF commité**.
- **AC11** : la note « Déjà réécrits » liste *Sécurité* ; `\keshdebuttroisparties` et `\keshfintroisparties` une fois chacun.
- **AC12** : la dernière phrase du point « Moindre privilège » et « La v0.2 » ont disparu ; le point reste, et dit : la révocation coupe aussitôt cet accès, sans
  défaire ce que la clé a écrit (contrôler le journal d'audit) ; une restauration peut la réactiver (renvoi).

## Tâches

- [x] T0 — Relever de nouveau les lignes si la tête a bougé ; dresser le relevé des valeurs déjà écrites hors du chapitre ; épreuves de l'AC8. *(épreuves de l'AC8 jouées à la réunion, voir le Dev Agent Record)*
- [x] T1 — G6 (rouge d'abord sur un chapitre sans l'encadré) ; A1 à A6 ; mesurer ; commit. *(l'état rouge de G6 n'a pas été joué : une seule exécution des gardes était prévue)*
- [x] T2 — A7 à A13 ; commit.
- [x] T3 — **Manuel** : les règles de l'AC6 figurent au chapitre, chacune une fois.
- [x] T4 — Les lignes « hors du chapitre » du périmètre ; renvois si un point change de nom ; annexe pour les mentions retirées dont la version est dans la fenêtre (au 2026-12-29 :
  0.22.0 à 0.32.0, soit la clé nommée au journal, 0.28.0, et l'e-mail d'essai, 0.22.0 ; sans doublon) ; inventaire final ; commit.
- [x] T5 — Relevé seulement : l'exemple Caddy d'*Installation* n'a pas l'en-tête `Referrer-Policy` que porte l'exemple Nginx ; termes pour le glossaire (77-25).
- [ ] T6 — Orchestrateur : annoncer à l'agent du contributeur la section TVA en tableau.
- [x] T7 — Gardes ciblées sous `scripts/mem-guard.sh`, compilation hors dépôt, mesure après ; ni E2E ni gate complet.

## Angles morts assumés

- Kesh n'a pas de commande dédiée pour fermer toutes les sessions : seule une restauration complète le fait.
- Derrière un proxy, un blocage des connexions touche tous les utilisateurs : écrit au manuel, sans numéro d'issue.

## Notes de version

### Documentation

- Manuel d'administration : le chapitre « Sécurité » est réécrit en langage clair.
- Il corrige une erreur : après un changement du secret des sessions, les sessions en cours reprennent au renouvellement suivant.
- Il décrit le blocage après des échecs de connexion, et donne en tableau les opérations fermées aux clés d'API et les droits sur la TVA.
- Il ne cite plus d'article de loi et ne promet plus d'annonces de sécurité par une étiquette qui n'existe pas.

## Change Log

- 2026-12-19 : fiche issue de la scission de la 77-22 (Opus 5.5) ; MEDIUM de la validation des fiches sœurs remédié ici.
- 2026-12-29 : remise à jour sur la 0.32.0 en préparation (Sonnet 5.6).
- 2026-12-29 : validation P1 (Opus) 0/4/8/8, remédiée après relecture au code (Sonnet 5.6) : garde G6 au périmètre ; A4 et les doublons en renvoi ; fermeture des
  sessions et droits de TVA corrigés ; S81 ajoutée ; Qx1 tranchée par l'orchestrateur. Une passe de plus est due.
- 2026-12-29 : validation P2 (Sonnet) 0/1/2/6, remédiée après relecture au code : S17 réduite ; S81, S09 et S80 complétées ; S12, S53, AC2 et A1 précisés.
- 2026-12-29 : validation P3 ciblée (Haiku) 0/0/0/4, corrigés à l'étape 0 du développement (S80, S17, étiquettes, S09), vérifiés par `grep`. **Validation terminée** :
  P1 Opus 0/4/8/8, P2 Sonnet 0/1/2/6, P3 Haiku ciblée 0/0/0/4 (CRITICAL/HIGH/MEDIUM/LOW). Statut `ready-for-dev`, puis `in-progress` (Opus 5.6).
- 2026-12-29 : développement (Opus 5.6). Chapitre réécrit, garde G6 ajustée, lignes des autres chapitres et inventaire à jour. Statut `review`.
- 2026-12-29 : revue de code P1 (Sonnet) 0/1/2/8, remédiée après relecture au code (Opus 5.6) : portée réelle de chaque gel, entrées de rapport écrites au mieux, ordre
  du pare-feu ; huit LOW corrigés. Aucun constat réfuté.
- 2026-12-29 : revue de code P2 (Opus, complète) 0/0/3/10, remédiée après relecture au code (Opus 5.6). **Premier recyclage** : deux des trois MEDIUM sont nés de la
  remédiation P1. **Variante simple** retenue : la précision que le manuel utilisateur porte déjà se retire, un renvoi la remplace. Aucun constat réfuté. Une passe de
  plus est due.
- 2026-12-29 : revue de code P3 (Sonnet, ciblée sur 5f632f3fd..72b61d19a) 0/0/0/4, quatre LOW de texte corrigés par l'orchestrateur, vérifiés par `grep` et par les
  gardes (102 tests verts). **Revue terminée** : P1 Sonnet 0/1/2/8, P2 Opus 0/0/3/10, P3 Sonnet ciblée 0/0/0/4. Restent l'aplatissement sur `main` après la
  release 0.32.0, le gate et les deux épreuves de l'AC8.
- 2026-12-29 : réunion sur la branche de la petite version (Opus 5.6). Phrase sur ce qui efface un échec de connexion et renvoi pour le changement de mot de passe par
  l'API ajoutés à A4, ligne S17 accordée. Deux renvois au manuel utilisateur suivent le chapitre *TVA*, neuf. Marqueurs `R2700`-`R2807` renumérotés `R4600`-`R4707` : le
  chapitre *Réconciliation bancaire* avait pris les mêmes numéros. La note « Déjà réécrits » dit que tous les chapitres le sont. Les deux épreuves de l'AC8 sont jouées.

## Dev Agent Record

**Modèle** : Opus 5.6, 2026-12-29.

**Mesure après** (`scripts/langage-clair.py`) : 454 phrases, aucune au-dessus du seuil, la plus longue de 24 mots ; aucun paragraphe de plus de cinq phrases ;
aucun terme à éviter ; 13 sous-sections, aucune erreur de structure ; 122 marqueurs distincts (100 neufs, 22 conservés).

**Contrôles joués**

- Gardes ciblées, une exécution, sous `scripts/mem-guard.sh` : 189 tests verts (`textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`,
  `audit_route_registry`, et les tests de la bibliothèque dont le nom contient « nom »). Journal `kesh-gate-logs/e77/77-22a/nextest.txt`.
- `cargo fmt --all -- --check` vert.
- Manuel d'administration et manuel utilisateur compilés hors du dépôt : aucune référence indéfinie. Pages du chapitre relues à l'image ; deux défauts de mise en
  page corrigés (tableau des rôles hors marge, sous-titres collés à « Règles et limites »). Aucun PDF commité.
- Sondes de l'AC1 et de l'AC2 : il ne reste que l'adresse du guide de l'API, au tag. « 1440 » une seule fois.
- Messages et actions d'audit cités, comparés au catalogue fr-CH.

- **Après la revue P1** : 469 phrases, aucune au-dessus du seuil, 125 marqueurs distincts (103 neufs, 22 conservés) ; mêmes gardes, 189 tests verts
  (`nextest-revue-p1.txt`) ; manuel d'administration recompilé, aucune référence indéfinie. Les chiffres ci-dessus sont ceux d'avant la revue.
- **Après la revue P2** : 475 phrases, aucune au-dessus du seuil, 127 marqueurs distincts (105 neufs, 22 conservés) ; mêmes gardes, 189 tests verts
  (`nextest-revue-p2.txt`) ; manuel d'administration recompilé, aucune référence indéfinie. Après ces gardes, seule la place réservée sous trois sous-titres a changé
  (`\Needspace`), et le manuel a été recompilé.
- Ancien et nouveau chapitre comparés paragraphe par paragraphe : les précisions sorties sans sort écrit sont à l'inventaire, deux sont rétablies. Délais de 15 et 2
  secondes relus dans `session-idle.svelte.ts` : exacts.
- Relus au code à la demande de la P1 : bornes 1 à 1440 minutes et 1 à 30 jours (`installation_settings.rs`), refus d'un mot de passe fait d'espaces, à la connexion
  (`routes/auth.rs`) comme à sa création (`auth/password.rs`). Exacts.

**À la réunion et non joués**

- **AC8, joué le 2026-12-29** à la réunion, sur une base jetable, par l'API : aux réglages par défaut, cinq échecs, puis `429` avec `Retry-After`, même avec le bon mot de
  passe ; le blocage finit à son échéance, ou au redémarrage. Après un changement du secret des sessions, le jeton d'accès émis est refusé, et le renouvellement par le
  cookie rend une session valable. Non éprouvé : l'écran de connexion.
- `cargo clippy` du workspace vert à la réunion. G6 n'a pas été vue rouge. Le gate complet et l'E2E n'ont pas tourné.

**Écarts et relevés**

- « Un nom inconnu compte comme un échec » figure aussi à *Dépannage* (`R733`) : l'AC6 le disait écrit nulle part. À la revue P1, la phrase du chapitre est devenue un renvoi.
- L'annexe des versions n'a rien reçu : la marque « clé API » (0.28.0) et l'e-mail d'essai (0.22.0) y sont déjà.
- S80 complétée : gestes sur les taux de TVA, et rapprochement du paiement d'un acompte.
- La note « Déjà réécrits » est retirée : tous les chapitres du manuel d'administration sont réécrits (R019 retiré avec elle).
- T5 : l'exemple Caddy d'*Installation* n'a pas l'en-tête `Referrer-Policy` de l'exemple Nginx. Aucun terme proposé au glossaire.
- T6 reste à l'orchestrateur.

**Fichiers** : `securite.tex`, `a-propos-de-ce-manuel.tex`, `migrer-depuis-un-autre-logiciel.tex`, `sauvegarde-et-restauration.tex` (administration) ;
`gestion-de-votre-compte.tex` (utilisateur) ; `crates/kesh-api/tests/textes_coherents.rs` ; l'inventaire, cette fiche et `sprint-status.yaml`.
