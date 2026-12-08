# Story 77-14 : chapitres « Isolation des données par société » et « Traçabilité (journal d'audit) » en langage clair (#1507)

Status: drafted

*Fiche rédigée le 2026-12-08 (Opus 5.5), selon `bmad-create-story`, sur la branche `story/77-14-isolation-tracabilite`
partie de `epic/77-documentation-langage-clair` à `22445495b` (77-3 fusionnée ; `main` v0.25.1). **Aucune migration, aucun code
de production, aucun changement d'API, aucun E2E.** Aucune compilation ni aucun gate lancé pour écrire la fiche : seul
`scripts/langage-clair.py` a tourné (mesure, structure, glossaire). Les PDF ne se commitent pas. Modèle : la fiche 77-3,
dont le Change Log a servi de liste de défauts à éviter (inventaire phrase par phrase, promesses relevées sur texte aplati,
gardes de `textes_coherents.rs` nommées, étiquettes visées, « la personne qui a installé Kesh »).*

## Motif

Ces deux chapitres (U20 et U21 de l'epic) ont deux défauts opposés. *Isolation des données par société* (18 lignes) décrit
un mécanisme interne (`company_id`, « multi-tenant ») que l'utilisateur ne voit jamais, répète la règle que *Bienvenue* écrit
déjà (« Kesh ne tient qu'une société par installation ») et porte une promesse : « Un sélecteur multi-dossiers est envisagé
pour une version ultérieure ». *Traçabilité (journal d'audit)* (152 lignes) tient une phrase de 398 mots, des mentions de
version (huit), des numéros d'issue (quatre), une citation de loi que le code ne prouve pas, et une affirmation fausse sur la
traduction d'un message de l'export. Consigne de Guy : « Enlève les promesses qui n'existent pas. » La story réécrit
*Traçabilité* selon `docs/manual/guide-de-redaction.md` et **propose** de fondre *Isolation* dans *Bienvenue* (D1, Q1).

## Périmètre

| Fichier (`docs/manual/fr/chapitres/utilisateur/` sauf mention) | Sort |
|---|---|
| `tracabilite-journal-d-audit.tex` (152 lignes) | réécrit : huit sections en trois parties (D2) |
| `isolation-des-donnees-par-societe.tex` (18 lignes) | **variante A (D1, proposée)** : retiré, sa règle vit à *Bienvenue* ; **variante B (si le Project Lead refuse)** : réécrit en une section de trois parties |
| `bienvenue-dans-kesh.tex`, section *Ce que fait Kesh* (l. 30, R002) | variante A : une règle de plus, marqueur `% R007` (D1) |
| `bienvenue-dans-kesh.tex`, note « chapitres réécrits » de *Lire ce manuel* | une `\item` de plus : *Traçabilité (journal d'audit)* (`\S\ref{sec:tracabilite}`) ; variante B : deux |
| `docs/manual/fr/user-manual.tex` l. 67 (`\input` de l'isolation) et `docs/manual/chapitres.txt` l. 35 | variante A : les deux lignes se retirent ensemble (G29, `compter_sections`) |
| `crates/kesh-api/tests/textes_coherents.rs` : `MULTI_SOCIETE_ASSUME` (deux fragments du manuel utilisateur, l. 1578-1585) et `MULTI_SOCIETE_TOTAL` (l. 1669) | variante A : les deux fragments se retirent, `19` devient `16` (le chapitre porte trois sites du motif : « entre plusieurs dossiers », « sélecteur permettant de basculer », « sélecteur multi-dossiers »), commentaire de la constante complété ; variante B : les fragments et le total se recomptent selon le texte écrit (le fragment « envisagé » se retire dans tous les cas) |
| `annexes.tex`, annexe `sec:evolutions-par-version` | reçoit les mentions 0.20.0, 0.18.0, 0.17.8 et 0.17.7 qui quittent le corps (P4, D7) |
| `annexes.tex`, glossaire, entrée *Journal d'audit* (l. 35) | « voir la section « Traçabilité » » et « Aucune entrée ne peut y être modifiée, ni supprimée sur une installation en service » se relisent contre R003 et R037 (D6) |
| `rapports-comptables.tex` | une étiquette sur le paragraphe *Les cellules de texte du CSV* (l. 635) pour le `\ref` de R023, si le développeur le renvoie plutôt que de le répéter (E0) |

**Hors périmètre.** Les autres chapitres (une règle visible fausse y relève de leur story ou d'une issue : écarts du § *Défauts
vus en chemin*) ; `chapitres.txt` et les maîtres, sauf la variante A ; `CLAUDE.md` (D18 de l'epic) ; la brochure et le site ; les
traductions. **Étiquettes** : `sec:tracabilite` se conserve sur le `\section` (visée par `ecritures-comptables.tex` l. 132 et 313,
`lettrage-et-postes-ouverts.tex` l. 199, `l-agent-ia-et-le-serveur-mcp.tex` l. 40, `onboarding.tex` l. 79 : cinq renvois) ;
une étiquette neuve `sec:tracabilite-auteur` sur la section *Reconnaître l'auteur d'une opération* (la 77-15 y renverra le
paragraphe « Reconnaître l'activité de l'agent »). `sec:retrouver-mot-de-passe`, `sec:date-du-jour` et
`sec:explorer-demonstration`, que le chapitre actuel cite, existent (`premiers-pas.tex` l. 47, `ecritures-comptables.tex`
l. 246, `onboarding.tex` l. 38). Le chapitre d'isolation ne porte aucune étiquette et aucun autre fichier ne le cite (`grep -rn
"isolation-des-donnees" .` ne nomme que `user-manual.tex`, `chapitres.txt` et deux fiches).

## Mesures de départ (`scripts/langage-clair.py`, tête `22445495b`, `--lignes`)

| | Isolation (`--lignes 1-18`) | Traçabilité (`--lignes 1-152`) |
|---|---|---|
| phrases ; au-dessus de 25 mots | 5 ; 1 (39 mots, l. 11) | 44 ; 20 (la plus longue : 398 mots, l. 58) |
| paragraphes de plus de 5 phrases | 0 | 1 (l. 11 : 7 phrases) |
| `structure` : sous-sections ; erreurs ; marqueurs | 0 ; 0 ; 0 | 1 ; 4 (trois `\paragraph` l. 103, 133 et 145, une section sans partie) ; 0 |
| `glossaire` : termes à éviter | 0 | 0 |

Le fichier de *Traçabilité* compte 152 lignes, non 149 comme au tableau de l'epic (les retouches de la 77-3 y sont entrées).

## Ce qui se lit au code (relevé du 2026-12-08, à relire par le développeur à la tête de branche)

| Règle | Fichier et ligne lus |
|---|---|
| L'écran, l'export et le vocabulaire sont réservés à `Comptable` et `Administrateur` (couche `require_comptable_role`) ; une clé API est refusée en tête de chaque route | `lib.rs` l. 1248-1264 ; `routes/audit_log.rs` l. 318, 455 et 486 (`ensure_not_pat`) ; `middleware/rbac.rs` l. 36-40 |
| L'entrée de menu n'est montrée qu'à `Comptable` et `Administrateur` (liste `comptableOnly`) ; chemin *Administration* → *Journal d'audit* | `(app)/+layout.svelte` l. 184-186 ; `messages.ftl` fr-CH l. 133 (`nav-administration`) et 4089 (`nav-audit-log`) |
| Aucun outil du serveur MCP ne lit le journal | `ls crates/kesh-api/src/mcp/outils` (quatorze fichiers, aucun d'audit) ; `grep -rn "audit_log" crates/kesh-api/src/mcp` ne nomme que `balance_agee.rs`, `rapports.rs` et `repartiteur.rs` (écriture de la trace ; E0 : relire qu'aucun n'y lit le journal) |
| La liste ne montre que les entrées de la société de l'utilisateur ; une entrée sans société (acteur absent à l'écriture) n'apparaît dans aucune consultation | `repositories/audit_log.rs` l. 255-261 (`WHERE company_id = ?`, sans `IS NULL`) |
| Les dates des filtres sont des jours de Zurich ; le tableau montre l'heure de Zurich ; l'export garde des instants UTC | `repositories/audit_log.rs` l. 221-229 (`bornes_du_filtre`) ; `reports.api.ts` l. 282-303 (`formatInstant`) ; `+page.svelte` l. 375 ; `routes/audit_log.rs` l. 423-428 |
| Tri : le plus récent d'abord ; 50 entrées par page ; *Précédent* et *Suivant* ; « 1–50 sur N » | `repositories/audit_log.rs` l. 319 ; `query-helpers.ts` l. 19 ; `+page.svelte` l. 412-430 ; `messages.ftl` l. 4113-4115 |
| Filtres : *Du*, *Au*, *Type d'entité*, *N° d'entité*, *Action*, *Réinitialiser* ; le champ *N° d'entité* est inactif sans type et se vide au changement de type ; un numéro nul, négatif ou non entier est ignoré | `+page.svelte` l. 67-81, 152-176, 299 ; `messages.ftl` l. 4092-4099 ; la route le refuse à part (`audit_log.rs` l. 183-197) |
| Une période inversée est refusée par l'écran pour la liste, avec « La date de début doit précéder ou égaler la date de fin. » ; l'export ne fait pas ce contrôle : le serveur refuse avec « dateFrom doit être inférieur ou égal à dateTo » | `+page.svelte` l. 92-98 (liste) et 195-212 (`exportCsv`, aucun contrôle) ; `messages.ftl` l. 4081 et 4112 |
| Export : mêmes filtres que l'écran, sans la pagination ; dix colonnes ; séparateur `;` ; BOM UTF-8 ; plafond de 10 000 lignes ; nom `kesh-journal-audit-<société>-<AAAA-MM-JJ>.csv` | `routes/audit_log.rs` l. 258-290, 333-343, 348-351 et 425 ; `audit-log.api.ts` l. 37-52 ; `messages.ftl` l. 4068-4078 |
| Une cellule de texte d'un export qui commence par `=`, `+`, `-` ou `@` est précédée d'une apostrophe ; tabulation et retour à la ligne deviennent des espaces | `kesh-core/src/csv.rs` l. 36-55 ; `routes/audit_log.rs` l. 376-410 |
| Une action ou un type d'entité absent des listes (code d'une version ancienne) s'affiche sous son code | `audit_labels.rs` l. 278-284 (`label`) ; `query-helpers.ts` l. 8-9 |
| L'auteur est le nom au moment de l'écriture ; une entrée écrite par une clé API porte `actor_type = api_key`, et l'écran ajoute « (clé API) » | `repositories/audit_log.rs` l. 69-107 (sous-sélection de `actor_label`) ; `+page.svelte` l. 379-384 ; `messages.ftl` l. 4107 |
| L'attribution à la clé API n'est que partielle : 98 sites écrivent `NewAuditLogEntry::user(` (le créateur de la clé, sans marque), `grep -rn "api_key(\|from_current_user\|for_actor\|::par("` rend 141 occurrences (définitions comprises) de l'autre forme, qui passe l'acteur | `grep -rn "NewAuditLogEntry::user(" crates/*/src --include=*.rs` (98, dont des tests) ; issue #431 encore ouverte (`gh issue view 431` en lecture) |
| Chaque affichage d'un rapport inscrit « Rapport généré », chaque export « Rapport exporté » (format au détail), grand livre compris ; un rapport demandé par le serveur MCP porte `channel` et `mcp_key_id` au détail, sans la marque « clé API » | `routes/reports.rs` (dix-huit appels `Affichage` ou `Export`, l. 322 à 1051 ; `grep -n "Affichage\|Export("`) ; `services/rapports.rs` l. 87-91, 492-512, 1181-1229 |
| La bulle d'information d'un compte et la liste des outils du serveur MCP n'écrivent rien | `routes/reports.rs` l. 372-376 ; `services/mod.rs` l. 295-303 |
| Changer son mot de passe (route d'API sous session) écrit « Mot de passe modifié », sans détail ; une clé API est refusée | `routes/auth.rs` l. 640 (refus d'une clé), 690-700 (entrée) |
| L'administrateur qui réinitialise le mot de passe d'un utilisateur écrit « Mot de passe réinitialisé », au nom de l'administrateur, sans détail ; une demande de lien écrit « Réinitialisation de mot de passe demandée » pour tout compte trouvé, même inactif ou sans e-mail ; l'aboutissement écrit « Réinitialisation de mot de passe effectuée » | `routes/users.rs` l. 469-485 ; `routes/auth.rs` l. 1099-1127 et 1288-1299 |
| « Vol de jeton détecté, sessions révoquées » : écrit seulement si une session vivante a été fermée, au nom du titulaire de la session, avec le nombre de sessions ; un échec d'écriture se journalise sans défaire la révocation | `routes/auth.rs` l. 475-489 et 593-620 |
| Une entrée « Étape d'installation franchie » par étape, au nom de l'acteur (la clé API quand la route en vient) ; le plan comptable chargé s'écrit en une seule entrée ; la démonstration s'écrit en une entrée « Données de démonstration chargées » (société, comptes créés, exercice, taux de TVA créés, réglages de facturation créés) ; l'IBAN n'entre jamais au détail (`iban_present`, `iban_changed`) | `repositories/onboarding.rs` l. 177-210 ; `routes/onboarding.rs` l. 227, 482-484, 811-853 ; `kesh-seed/src/lib.rs` l. 160-175 et 439-461 |
| La réinitialisation est une route d'administration, refusée à l'étape 7 et plus (installation finalisée), vide `audit_log` avec les données de la société, puis écrit « Installation réinitialisée » en dernier, avec l'étape et le mode d'avant, le nombre d'entrées effacées, la plage de leurs numéros, les tables vidées et les comptes rattachés ; les numéros ne repartent pas de 1 | `routes/onboarding.rs` l. 289-340 ; `kesh-seed/src/lib.rs` l. 496-529 et 640-678 ; `repositories/audit_log.rs` l. 1-40 |
| La réparation de l'installation s'écrit « Réparation de l'installation » ; au démarrage elle est signée par le plus ancien administrateur actif (à défaut, le premier utilisateur) ; à l'import, par la personne qui importe | `repositories/companies.rs` l. 740-775 ; `auth/bootstrap.rs` l. 411 ; `routes/admin.rs` l. 569 |
| Aucune route, aucun écran ne modifie ni ne supprime une entrée : le dépôt n'a ni `update` ni `delete` ; seuls la réinitialisation et deux remplissages de colonnes manquantes à la migration touchent la table | `repositories/audit_log.rs` l. 1-40 ; `grep -rn "UPDATE audit_log\|DELETE FROM audit_log" crates --include=*.rs --include=*.sql` hors tests : `kesh-seed/src/lib.rs` (reset), migrations `20260910000001` et `20260915000001`, `post_restore/20260910000001` (remplissent `actor_label` et `company_id` d'entrées anciennes, jamais l'action ni le détail) |
| L'import d'une sauvegarde **ajoute** les entrées de l'archive ; la colonne `id` est écartée, les entrées gardent leur `created_at` et reçoivent de nouveaux numéros | `backup.rs` l. 909 et 954-956 ; `repositories/audit_log.rs` l. 294-296 |
| Aucune purge automatique, aucune durée de conservation réglable : seul `reset_demo` efface le journal | `grep -rn "DELETE FROM audit_log" crates --include=*.rs` hors tests (une occurrence, `kesh-seed/src/lib.rs`) |
| Un utilisateur créé reçoit la société de celui qui le crée ; aucun écran ne rattache un compte à une autre société | `routes/users.rs` l. 210 ; manuel d'administration, `configuration.tex` l. 400-402 et 420-422 |

### Écarts relevés entre le manuel actuel et le code

| # | Le manuel dit (`tracabilite-journal-d-audit.tex`) | Le code dit | Sort |
|---|---|---|---|
| E1 | l. 97-98 : « À l'export, une période inversée est refusée par le serveur avec un message qui n'est pas encore traduit » | Le message existe dans les quatre catalogues (`messages.ftl` fr-CH l. 4081, de-CH l. 3999, it-CH l. 4000, en-CH l. 4005) ; il garde les noms d'API `dateFrom` et `dateTo` **par décision** (commentaire l. 4080 : « ils ne se traduisent pas »). La phrase est fausse et en plus une promesse (« pas encore ») | **corrigée** : R022 dit que le message nomme `dateFrom` (*Du*) et `dateTo` (*Au*) |
| E2 | l. 83-87 : seul « la consultation d'un rapport par un agent » paraît comme « Rapport généré » | **Chaque** affichage d'un rapport, par n'importe quel rôle ou clé, s'inscrit ainsi (`routes/reports.rs`, `Affichage`) ; `rapports-comptables.tex` l. 28 le dit déjà (« Chaque rapport chargé est inscrit au journal d'audit ») | **corrigée** : R026 |
| E3 | l. 25-26 : « aucune entrée ne peut être modifiée » (`insert-only`) | Vrai des écrans et des routes ; la base n'a aucun déclencheur qui l'impose (`grep -n "TRIGGER" crates/kesh-db/migrations/*.sql` ne nomme pas `audit_log`), et trois remplissages de colonnes manquantes d'entrées anciennes existent (tableau précédent) | **reformulée** : « Kesh n'offre aucun geste pour modifier ou supprimer une entrée » (R003) ; le remplissage d'une colonne manquante d'une entrée ancienne est un angle mort assumé (A2) |
| E4 | l. 30-31 : la réinitialisation « est refusée dès que l'installation est finalisée » | Vrai (étape 7 et plus) ; mais la réinitialisation exige en plus la variable `KESH_PRODUCTION_RESET` dès l'étape 3 (`routes/onboarding.rs` l. 289-340) : le chapitre le dit déjà à l. 134-135 par un renvoi | **gardée**, la condition de la variable reste à *Onboarding* (R011 de la 77-3) |
| E5 | l. 33 : « traçabilité attendue par l'OLICo Art. 9 al. 1.b ch. 4 » | Aucun code ni test ne relie le journal à cet article. Le manuel place la même référence, à l'art. 9 al. 1.b ch. 4, sur la **procédure documentée** (`exports-de-souverainete.tex` l. 123) : l'une des deux citations est fausse, et le code ne dit pas laquelle | **retirée** (D6) ; la conformité légale renvoie à *Bienvenue* (`sec:responsabilite-utilisateur`, R001) |
| E6 | l. 35 : « enregistré en base à des fins de conformité et d'expertise » | Détail d'implémentation, et « conformité » promet ce que R001 de *Bienvenue* refuse | **retirée** |
| E7 | l. 133-141 : la réinitialisation écrit une entrée dont « le détail dit … la liste des tables vidées, et les utilisateurs, clés d'API ou clés du serveur MCP rattachés à la société » | `kesh-seed/src/lib.rs` l. 660-672 : `users_repointed` (un nombre), `api_keys_revoked`, `api_keys_repointed`, `mcp_keys_revoked`, `mcp_keys_repointed` : **des nombres**, non des listes | **corrigée** : R038 |
| E8 | l. 145-151 : la réparation « nomme les utilisateurs rattachés » | `repositories/companies.rs` l. 753-758 : `user_ids` (liste d'identifiants), `users_repointed`, nombres de clés révoquées ou rattachées, `stub_companies_removed` | **gardée**, R041 dit « identifiants » |
| E9 | l. 11-14 : le changement de mot de passe « seul le passage par l'API sous session l'écrit » | Vrai (aucun écran n'appelle `PUT /auth/password`) ; mais ni la demande ni l'aboutissement d'un lien « Mot de passe oublié ? », ni la réinitialisation par l'administrateur, que le chapitre ne cite pas, ne sont dits | **complétée** : R029 (omission) |

## Promesses et mentions à retirer (relevé sur texte aplati)

Méthode unique, comme à la 77-3 : le fichier s'aplatit avant le grep, `tr '\n' ' ' < f | tr -s ' ' | grep -oF -- '<motif>' | wc -l`
(`-oE` pour P3 et P4). Les chiffres « avant » sont ceux de la tête `22445495b` et chaque motif y rend **au moins une
occurrence** ; « après » doit rendre 0. Un balayage sans occurrence (« prévu », « à venir », « bientôt », « futur »,
« sera », « recommandé », « ne sont pas encore », « n'existe pas encore ») rend 0 aux deux fichiers aujourd'hui : il ne prouve
rien et ne figure pas à l'AC 3.

| # | Affirmation actuelle | Constat | Sort |
|---|---|---|---|
| P1 | « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » (isolation l. 12-13) | Aucun sélecteur de société au code (`(app)/+layout.svelte` ne porte que le nom de la société, `companyIdentity.name`, l. 75 et 323 ; aucun sélecteur) ; promesse d'une version ultérieure | **retirée** ; la règle vraie est « chaque société demande sa propre installation » (R002 de *Bienvenue*) |
| P2 | « qui n'est pas encore traduit » (tracabilité l. 97-98) | Fausse et promesse : E1 | **corrigée** |
| P3 | « paraissent encore au seul nom de son créateur » (l. 59-61) | Limite vraie, tenue par l'issue #431 encore ouverte ; « encore » promet une correction | **corrigée** : « paraissent au seul nom de son créateur », sans « encore » (R024) |
| P4 | Mentions de version : « Depuis la version 0.17.5 » (l. 9), « Depuis la version 0.20.0 » (l. 53), « Depuis la version 0.18.0 » (l. 54), « depuis la 0.17.7 » (l. 62), « depuis la 0.17.8 » (l. 75), « avant la 0.17.7 / 0.17.8 » (l. 78-79), « à partir de la 0.17.5 » (l. 86) | Point 13 du guide. Les quinze dernières versions vont de v0.25.1 à v0.17.7 (`git tag --sort=-v:refname \| head -15`) : 0.20.0, 0.18.0, 0.17.8 et 0.17.7 restent dans la fenêtre et passent à `sec:evolutions-par-version` ; 0.17.5 est hors borne et se retire sans report | **retirées** du corps (D7) |
| P5 | Numéros d'issue « \#431 » (l. 61), « \#538 » (l. 129), « \#528, \#542 » (l. 147) | Jargon de développeur ; la limite reste une règle sans son numéro (guide, point 13) | **retirés** |
| P6 | « OLICo Art. 9 al. 1.b ch. 4 » (l. 33) | E5 | **retirée** (D6) |
| P7 | « insert-only » (l. 25), « enregistré en base » (l. 35), « `audit_log` » (l. 5), « `documentNumber` », « `channel` », « `mcp_key_id` » | Noms techniques sans geste à faire ; *Détails* montre des noms de champs bruts, que le chapitre décrit par ce qu'ils disent | **retirés** (R003, R027) ; seul `dateFrom` / `dateTo` reste nommé, parce que le message de l'écran les nomme |

Greps de l'AC 3 : voir ci-dessous.

## Inventaire de l'ancien texte, phrase par phrase (`22445495b`)

**Gardée** : la règle est écrite dans le chapitre neuf, à la règle dite. **Renvoyée** : le chapitre visé la porte, ligne lue.
**Retirée** : motif. Les règles R001 à R042 sont au tableau des règles (R042 n'est qu'un renvoi) ; « Bienvenue R007 » est la règle neuve de *Bienvenue* (D1).

### *Isolation des données par société* (18 lignes, `22445495b`)

| Règle de l'ancien texte | Sort |
|---|---|
| « Kesh repose sur une architecture multi-tenant : le modèle de données isole chaque société » | retirée : jargon et mécanisme sans geste ; la règle visible est celle de la ligne suivante |
| « une installation en porte une » | renvoyée : `bienvenue-dans-kesh.tex` l. 30 (R002), lue : « Kesh ne tient qu'une société par installation » |
| « L'isolation est appliquée au niveau de chaque requête API (portée par le `company_id`), garantissant qu'aucune donnée ne fuit d'une société à l'autre » | retirée : mécanisme interne, promesse que l'utilisateur ne vérifie pas, sans objet avec une société ; l'administrateur la trouve à `configuration.tex` l. 400, lue |
| « chaque utilisateur appartient à une seule société (son `company_id` est porté par le jeton de connexion) » | gardée sans le jeton : Bienvenue R007 (« Tous les comptes de l'installation appartiennent à sa société ») |
| « Il n'y a pas de sélecteur permettant de basculer entre plusieurs dossiers depuis un même compte » | renvoyée : R002 de *Bienvenue* dit la règle à l'endroit (« Chaque société demande sa propre installation ») ; le sélecteur absent n'est pas une règle visible |
| « un cabinet fiduciaire gère aujourd'hui chaque dossier client via une instance dédiée — un compte de la même installation appartient à la même société » | gardée : Bienvenue R002, en une phrase (un cabinet installe Kesh une fois par dossier) ; détail à `configuration.tex` l. 420-422 |
| « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » | retirée : promesse (P1) |

### *Traçabilité (journal d'audit)* (152 lignes, `22445495b`)

| Règle de l'ancien texte | Sort |
|---|---|
| l. 5-9 : « Kesh tient un journal d'audit des actions comptables significatives — création, modification, annulation, imports, réconciliations, exports, gestion des utilisateurs, modification de la société, configuration initiale — avec l'auteur, l'horodatage et le contexte » | gardée, R001 (la liste de l'écran dit tout ce que Kesh inscrit) |
| l. 9 : « le lettrage d'une facture fournisseur y nomme la pièce par son numéro interne et celui du fournisseur (`documentNumber`) » | gardée, R027 ; la version 0.17.5 sort du corps (hors fenêtre, sans report) |
| l. 9-10 : « les entrées passées gardent le seul numéro du fournisseur » | gardée, R027 (« une entrée plus ancienne ne donne que le numéro du fournisseur ») |
| l. 11 : « La connexion, la déconnexion et le renouvellement de session n'y figurent pas, par décision » | gardée, R002 |
| l. 12-14 : « Le changement de votre propre mot de passe y figure (« Mot de passe modifié »), sans aucun secret » | gardée, R028 |
| l. 13-14 : « Kesh n'a pas d'écran pour ce changement, et seul le passage par l'API sous session l'écrit » | renvoyée : `premiers-pas.tex` l. 51 (R003, lue : « Kesh n'a pas d'écran pour changer son mot de passe ») ; « seul l'API l'écrit » retirée : détail d'API sans geste pour l'utilisateur |
| l. 14-16 : « Le rejeu d'un jeton de session déjà renouvelé aussi (« Vol de jeton détecté, sessions révoquées », avec le nombre de sessions vivantes révoquées) » | gardée, R030 |
| l. 16 : « l'auteur affiché est le titulaire de la session, non l'auteur du rejeu, que Kesh ne connaît pas » | gardée, R030 |
| l. 16-17 : « un rejeu qui ne ferme aucune session vivante n'est pas inscrit » | gardée, R030 |
| l. 17-18 : « Kesh observe un rejeu, non un vol : un renouvellement dont la réponse s'est perdue le produit aussi » | gardée, R030 |
| l. 19 : « Si vous n'en voyez pas la cause, réinitialisez votre mot de passe par la procédure *Mot de passe oublié ?*, ou demandez-le à l'administrateur » | gardée, R030 (que faire) ; `\ref{sec:retrouver-mot-de-passe}` |
| l. 19-20 : « L'entrée est écrite au mieux : si elle échoue, vos sessions restent fermées, et seul le journal du serveur en garde la trace » | gardée, R031 |
| l. 21-22 : « L'export d'un rapport se distingue de sa consultation, grand livre compris : « Rapport exporté », avec son format au détail » | gardée, R026 (corrigée : E2) |
| l. 25-26 : « Ce journal d'audit est insert-only : aucune entrée ne peut être modifiée, et aucune ne peut être supprimée sur une installation en service » | gardée reformulée, R003 (E3) ; « insert-only » retirée (P7) |
| l. 27-28 : « l'import d'une sauvegarde ne le remplace plus — les entrées de l'archive s'y ajoutent, les vôtres restent » | gardée, R004 |
| l. 29-32 : « la réinitialisation des données de démonstration reste possible, mais elle est réservée à un administrateur et refusée dès que l'installation est finalisée ; elle efface le journal et y laisse sa propre entrée, la première du journal neuf » | gardée, R037 |
| l. 32-35 : « Il contribue à la traçabilité attendue par l'OLICo Art. 9 al. 1.b ch. 4 — sans que cela vaille attestation de conformité : celle-ci se juge sur l'installation entière et son exploitation, non sur une table » | retirée : citation non prouvée (E5, D6) ; l'idée vraie (la conformité ne tient pas au journal seul) est renvoyée à `bienvenue-dans-kesh.tex` l. 70 (R001 de *Bienvenue*), lue |
| l. 35-36 : « enregistré en base à des fins de conformité et d'expertise, et se consulte à l'écran » | retirée : E6 ; la consultation est la section *Consulter le journal* |
| l. 41-43 : chemin *Administration* → *Journal d'audit*, rôles `Comptable` et `Administrateur`, pas `Consultation`, pas de clé API | gardée, R007 |
| l. 46-47 : filtres (période, type d'entité, numéro, action), listes dans la langue de l'installation | gardée, R008 |
| l. 47-50 : le numéro exige un type, champ inactif, vidé au changement de type, nul/négatif/non entier ignoré | gardée, R009 |
| l. 51-53 : les dates filtrent des jours de Zurich ; le tableau affiche l'heure de Zurich quel que soit le fuseau du poste | gardée, R010 ; « Depuis 0.20.0 ; avant, l'heure du poste » : annexe (P4) |
| l. 54-56 : « Depuis 0.18.0 ; avant, les dates filtraient sur des jours UTC… » | retirée du corps, annexe `sec:evolutions-par-version` (0.18.0, paragraphe existant) |
| l. 56-57 : « Une date de début postérieure à la date de fin est refusée par l'écran » | gardée, R011 (message cité) |
| l. 58-59 : colonnes : date, auteur (nom au moment de l'opération), action et type d'entité traduits, numéro de la pièce (« — » sans pièce), bouton du détail | gardée, R012, R013, R014 |
| l. 58-62 : « clé API » paraît seulement pour une partie des opérations d'une clé ; beaucoup paraissent au nom du créateur (#431) | gardée, R024 (sans le numéro, sans « encore ») |
| l. 61-64 : le retour en brouillon d'une facture fournisseur porte la marque (0.17.7) ; les écritures saisies, modifiées, supprimées ou contre-passées par les routes du journal, et celles du rapprochement bancaire (règlement d'une facture client, paiement d'une facture fournisseur) | gardée, R024 (ligne « porte la marque », E0 ligne à ligne) ; la version sort (annexe 0.17.7) |
| l. 65-70 : celles que Kesh passe pour une facture (validation, dévalidation), un avoir, un règlement saisi sur la facture, le solde de son reste, une facture fournisseur (validation, paiement depuis la fiche ou par un lot, annulation), un solde d'ouverture restent au nom du créateur de la clé | gardée, R024 (ligne « sans la marque », E0) |
| l. 70-71 : un dé-rapprochement par clé contre-passe au nom de la clé une écriture rapprochée seule ; un simple détachement ne contre-passe rien | gardée, R024 (E0 : relire `reconciliation.rs`) |
| l. 71-73 : le téléchargement du fichier d'un lot de paiement s'inscrit à chaque fois, au nom de la clé quand elle l'a fait (« Fichier d'un lot de paiement téléchargé ») | renvoyée : `factures-fournisseurs-et-paiements.tex` l. 681 (« Chaque téléchargement s'inscrit au journal d'audit, au nom de l'utilisateur ou de la clé qui l'a fait »), lue |
| l. 73-75 : la libération d'une facture d'un lot et l'annulation d'un lot téléchargé, réservées à l'administrateur en session, ne se font jamais par une clé | renvoyée : `factures-fournisseurs-et-paiements.tex` § *Lot téléchargé* (`sec:lot-telecharge`, l. 661) ; E0 : relire que la phrase y figure, sinon elle reste ici dans R024 |
| l. 75-79 : l'annulation d'un règlement ou d'un solde porte la marque (0.17.8) ; une ligne écrite avant (0.17.7, 0.17.8) ne la porte pas | gardée, R024 (ligne « porte la marque », « une entrée plus ancienne ne la porte pas ») ; les versions vont à l'annexe |
| l. 80-83 : un appel du serveur MCP paraît au nom du créateur de la clé, sans la marque ; l'action « Outil du serveur MCP appelé » et le numéro de la clé au détail le distinguent | gardée, R025 |
| l. 83-88 : la consultation d'un rapport par un agent paraît « Rapport généré » au nom du créateur de la clé, avec `channel` et `mcp_key_id` au détail (0.17.5) | gardée, R026 (corrigée : E2) ; version et noms de champ retirés |
| l. 88-89 : le numéro de la pièce (« — » sans pièce) et le bouton qui déplie le détail | gardée, R012 et R014 |
| l. 90-92 : une action ancienne, absente de la liste *Action*, s'affiche sous son code ; on la retrouve par type et numéro | gardée, R017 |
| l. 93-95 : l'export CSV reprend les filtres affichés, heures en UTC, libellés dans la langue de l'installation | gardée, R018 et R020 |
| l. 94-96 : le nom du fichier porte la date du jour de Zurich (`sec:date-du-jour`) ; les filtres choisissent des jours de Zurich | gardée, R019 ; les filtres : R010 |
| l. 96-97 : plafonné à 10 000 lignes, un message demande d'affiner les filtres | gardée, R021 |
| l. 97-98 : une période inversée est refusée par le serveur avec un message pas encore traduit | gardée corrigée, R022 (E1) |
| l. 101 : « Ni la consultation ni l'export ne s'inscrivent eux-mêmes au journal » | gardée, R002 |
| l. 103-107 : l'assistant inscrit une entrée par étape (« Étape d'installation franchie », type *Installation*) ; langue et mode communs aux deux chemins | gardée, R032 |
| l. 107-111 : chaque étape précédée de ce qu'elle a changé (société, compte bancaire sans l'IBAN, réglages de facturation, taux de TVA, premier exercice) | gardée, R033 |
| l. 111-115 : le plan comptable chargé s'inscrit en une seule entrée (« Plan comptable chargé », type *Compte*) qui liste les comptes ; filtrer le type *Compte* et un numéro ne retrouve pas la création d'un compte du plan livré | gardée, R034 |
| l. 116-117 : la société de départ créée au premier démarrage n'est pas inscrite | gardée, R032 (E0 : lire `bootstrap.rs`) |
| l. 119-124 : le chargement de la démonstration s'inscrit en une seule entrée (« Données de démonstration chargées »), suivie de l'étape ; son détail ; les données n'ont pas chacune une entrée | gardée, R035 |
| l. 124-131 : l'entrée n'est écrite que si le chargement aboutit ; un chargement interrompu laisse des données sans entrée et un nouveau chargement échoue jusqu'à une réinitialisation (#538) ; de même si la configuration de production franchit l'étape pendant le chargement | gardée, R036 (limite, sans numéro) |
| l. 133-137 : la réinitialisation (bouton *Réinitialiser pour la production*, autorisée par la personne qui a installé Kesh) efface le journal avec les données, puis inscrit sa propre entrée « Installation réinitialisée », la seule du journal neuf | gardée, R037 ; le bouton et la variable : renvoi `sec:explorer-demonstration` (lu : `onboarding.tex` l. 38-80) |
| l. 138-141 : son détail (étape et mode d'avant, nombre d'entrées effacées, plage de leurs numéros, tables vidées, comptes rattachés) | gardée corrigée, R038 (E7) |
| l. 141-143 : les numéros ne repartent pas de 1 : le trou avant cette entrée s'explique par elle | gardée, R039 |
| l. 145-149 : « Réparation de l'installation » : Kesh a réparé une installation touchée par un défaut d'une version antérieure, au démarrage ou à l'import ; personne ne l'a faite ; au démarrage, signée par le plus ancien administrateur actif ; les numéros #528, #542 | gardée, R040 ; numéros retirés (P5) |
| l. 149-151 : son détail nomme les utilisateurs rattachés, les clés d'API et du serveur MCP révoquées, les sociétés provisoires supprimées | gardée corrigée, R041 (E8) |

Décompte des lignes des deux tableaux, recompté le 2026-12-08 depuis la source (une ligne = une règle de l'ancien texte,
en-têtes exclus ; « gardée corrigée » et « gardée reformulée » comptent parmi les gardées) : 59 lignes, dont 48 gardées,
5 renvoyées et 6 retirées. *Isolation* : 7 lignes (2 gardées, 2 renvoyées, 3 retirées). *Traçabilité* : 52 lignes (46 gardées,
3 renvoyées, 3 retirées). Le développeur recompte après rédaction (AC 6) et écrit le décompte final au Dev Agent Record.

## Règles visibles à écrire (partie (c))

Une règle s'écrit **une fois**, sous un seul marqueur `% R001` à `% R041` (format que compte `scripts/langage-clair.py`) ; ailleurs, un
`\ref`, sans marqueur. Les règles sont celles de *Traçabilité* ; la règle neuve de *Bienvenue* (variante A) porte le marqueur
`% R007` de ce chapitre-là. **Rôles et sujets** : une puce par sujet et par rôle (guide, point 15) ; les noms d'écran sont ceux du
catalogue fr-CH, en italique ; l'ordre des sections est celui du tableau.

| n° | Règle | Preuve (fichier, ligne) | Écrite en |
|---|---|---|---|
| R001 | Kesh inscrit les opérations qui modifient les livres, les utilisateurs et les clés, la société et l'installation, avec l'auteur, l'heure, le type d'entité, le numéro de la pièce et un détail ; la liste *Action* de l'écran dit tout ce qu'il inscrit | `audit_labels.rs` (`ENTITY_TYPES`, `ACTIONS`) ; `messages.ftl` l. 3869-4063 | *Ce que le journal garde* |
| R002 | Il n'inscrit ni la connexion, ni la déconnexion, ni le renouvellement de session (volontairement), ni sa propre consultation, ni son export | absence de `auth.login`/`logout` dans `ACTIONS` (sonde positive : `grep -c '"auth\.' audit_labels.rs` rend les entrées d'authentification qui existent) ; `routes/audit_log.rs` l. 19-21 et 306 | *Ce que le journal garde* |
| R003 | Kesh n'offre aucun geste pour modifier ou supprimer une entrée | `repositories/audit_log.rs` l. 1-40 ; E3, A2 | *Ce que le journal garde* |
| R004 | L'import d'une sauvegarde ajoute les entrées de l'archive aux vôtres ; elles gardent leur date et reçoivent de nouveaux numéros | `backup.rs` l. 909 et 954-956 | *Ce que le journal garde* |
| R005 | Kesh ne supprime jamais une entrée de lui-même et n'a pas de durée de conservation à régler ; la conservation légale reste à vous (`\ref{sec:ce-que-fait-kesh}`, *Ce que Kesh ne fait pas*, dernière puce) | `grep -rn "DELETE FROM audit_log"` hors tests ; `bienvenue-dans-kesh.tex` l. 35 (R006), lue | *Ce que le journal garde* |
| R006 | Le journal montre les entrées de votre société seulement | `repositories/audit_log.rs` l. 259 | *Ce que le journal garde* |
| R007 | *Administration* → *Journal d'audit* : réservé aux rôles `Comptable` et `Administrateur` ; le rôle `Consultation` n'a ni l'entrée de menu ni l'accès ; ni une clé API ni le serveur MCP ne lisent le journal | tableau « Ce qui se lit au code », lignes 1 à 3 | *Consulter le journal* |
| R008 | Cinq filtres : *Du*, *Au*, *Type d'entité*, *N° d'entité*, *Action* ; les listes sont dans la langue de l'installation ; *Réinitialiser* les efface ; un changement de filtre ramène à la première page | `+page.svelte` l. 67-81, 152-176 ; `messages.ftl` l. 4092-4099 | *Consulter le journal* |
| R009 | *N° d'entité* est inactif tant qu'aucun type n'est choisi et se vide quand le type change ; un numéro nul, négatif ou non entier est ignoré | `+page.svelte` l. 67-81, 152-176 et 299 | *Consulter le journal* |
| R010 | Les dates sont des jours de Zurich ; le tableau montre l'heure de Zurich, quel que soit le fuseau du poste | `repositories/audit_log.rs` l. 221-229 ; `reports.api.ts` l. 282-303 | *Consulter le journal* |
| R011 | Une date de début après la date de fin est refusée avec « La date de début doit précéder ou égaler la date de fin. » ; E0 : les bornes 1000-01-01 et 9999-12-31 de la saisie (`saisieDeFiltre`, `estDateStockable`) | `+page.svelte` l. 92-98, 246 et 265 ; `messages.ftl` l. 4112 | *Consulter le journal* |
| R012 | Le tableau classe le plus récent d'abord ; colonnes *Date*, *Auteur*, *Action*, *Type d'entité*, *N°* (« — » quand l'opération ne vise aucune pièce), *Détails* | `repositories/audit_log.rs` l. 319 ; `+page.svelte` l. 355-410 | *Consulter le journal* |
| R013 | La colonne *Auteur* donne le nom tel qu'il était à l'opération, même si le compte a changé de nom depuis | `repositories/audit_log.rs` l. 69-107 | *Consulter le journal* |
| R014 | *Afficher* déplie le détail enregistré, *Masquer* le replie ; une entrée sans détail n'a pas de bouton | `+page.svelte` l. 388-405 | *Consulter le journal* |
| R015 | 50 entrées par page, *Précédent* et *Suivant*, la position « 1–50 sur N » | `query-helpers.ts` l. 19 ; `+page.svelte` l. 412-430 ; `messages.ftl` l. 4113-4115 | *Consulter le journal* |
| R016 | Sans résultat, l'écran dit « Aucune entrée ne correspond à ces filtres. » | `+page.svelte` l. 344-352 ; `messages.ftl` l. 4110 | *Consulter le journal* |
| R017 | Une action ou un type d'entité d'une version ancienne, absent des listes, s'affiche sous son code ; on retrouve l'entrée par son type et son numéro | `audit_labels.rs` l. 278-284 | *Consulter le journal* |
| R018 | *Exporter en CSV* reprend les filtres affichés, sans la pagination : toutes les entrées qui correspondent ; mêmes rôles que l'écran | `audit-log.api.ts` l. 37-52 ; `routes/audit_log.rs` l. 300-330 | *Exporter le journal en CSV* |
| R019 | Le fichier s'appelle `kesh-journal-audit-<société>-<AAAA-MM-JJ>.csv`, le jour étant celui de Zurich | `routes/audit_log.rs` l. 423-428 | *Exporter le journal en CSV* |
| R020 | Dix colonnes (*N°*, *Date (UTC)*, *Auteur*, *Identifiant d'auteur*, *Type d'auteur*, *Action*, *Type d'entité*, *Identifiant d'entité*, *Clé API*, *Détails*) ; heures en UTC ; libellés dans la langue de l'installation ; séparateur point-virgule ; accents lisibles dans un tableur | `routes/audit_log.rs` l. 262-290 et 348-351 ; `messages.ftl` l. 4068-4077 | *Exporter le journal en CSV* |
| R021 | Au-delà de 10 000 lignes, l'export est refusé avec « Trop de résultats (> 10000). Veuillez affiner vos filtres (par ex. plage de dates, action ou type d'entité) avant de relancer l'export. » (chiffre tel que Fluent l'écrit : à lire à l'écran de la recette) | `routes/audit_log.rs` l. 258 et 333-343 ; `messages.ftl` l. 4078 ; `+page.svelte` l. 198-205 | *Exporter le journal en CSV* |
| R022 | Une période inversée est refusée à l'export par un message qui nomme `dateFrom` (*Du*) et `dateTo` (*Au*) : corrigez les deux dates | `+page.svelte` l. 195-212 (aucun contrôle) ; `messages.ftl` l. 4080-4081 | *Exporter le journal en CSV* |
| R023 | Une cellule de texte qui commence par `=`, `+`, `-` ou `@` est précédée d'une apostrophe ; tabulation et retour à la ligne deviennent des espaces | `kesh-core/src/csv.rs` l. 36-55 ; `rapports-comptables.tex` l. 635-640 (même règle pour les rapports, E0 : `\ref` ou une phrase) | *Exporter le journal en CSV* |
| R024 | Quand une clé API a fait l'opération, la colonne *Auteur* ajoute « (clé API) » à son nom ; **pour une partie des opérations seulement** : les autres paraissent au seul nom du créateur de la clé. Un tableau à deux colonnes les range (inventaire à refaire, E0 ligne à ligne, D4) | `+page.svelte` l. 379-384 ; `NewAuditLogEntry::user(` 98 sites contre `for_actor`/`par`/`from_current_user` ; tableau de l'ancien texte l. 58-89 | *Reconnaître l'auteur d'une opération* |
| R025 | Un appel du serveur MCP paraît au nom du créateur de la clé du serveur MCP, sans « (clé API) » ; l'action « Outil du serveur MCP appelé » et le numéro de la clé, au détail, le distinguent | `services/rapports.rs` l. 492-498 ; `mcp/repartiteur.rs` (écriture de `mcp.tool_called`) | *Reconnaître l'auteur d'une opération* |
| R026 | Kesh inscrit chaque affichage d'un rapport (« Rapport généré ») et chaque export (« Rapport exporté », format au détail), grand livre compris ; pour un agent du serveur MCP, le détail dit le canal et le numéro de la clé | `routes/reports.rs` l. 322-1051 ; `services/rapports.rs` l. 1181-1229 | *Reconnaître l'auteur d'une opération* |
| R027 | Le détail d'un lettrage de facture fournisseur nomme la pièce par son numéro interne puis, entre parenthèses, celui du fournisseur ; une entrée plus ancienne ne donne que celui du fournisseur | `repositories/letterings.rs` l. 1052-1080 (E0 : lire la mise en forme « interne (fournisseur) ») | *Reconnaître l'auteur d'une opération* |
| R028 | Changer son mot de passe (route d'API sous session) s'inscrit « Mot de passe modifié », sans détail ; Kesh n'a pas d'écran pour ce changement (`\ref{sec:retrouver-mot-de-passe}`) | `routes/auth.rs` l. 640 et 690-700 | *Mots de passe et sessions* |
| R029 | L'administrateur qui réinitialise un mot de passe écrit « Mot de passe réinitialisé » ; une demande de lien « Mot de passe oublié ? » écrit « Réinitialisation de mot de passe demandée » pour tout compte trouvé, même inactif ou sans e-mail ; l'aboutissement écrit « Réinitialisation de mot de passe effectuée » | `routes/users.rs` l. 469-485 ; `routes/auth.rs` l. 1099-1127 et 1288-1299 | *Mots de passe et sessions* |
| R030 | « Vol de jeton détecté, sessions révoquées » dit qu'un jeton de session déjà renouvelé a été rejoué ; elle donne le nombre de sessions fermées, au nom du titulaire de la session ; aucune entrée si aucune session vivante n'a été fermée. Kesh observe un rejeu, non un vol : un renouvellement dont la réponse s'est perdue le produit aussi. Que faire : réinitialisez le mot de passe | `routes/auth.rs` l. 475-489 et 593-620 | *Mots de passe et sessions* |
| R031 | Cette entrée s'écrit au mieux : si elle échoue, les sessions restent fermées et seul le journal du serveur garde la trace | `routes/auth.rs` l. 611-618 | *Mots de passe et sessions* |
| R032 | L'assistant de configuration inscrit une entrée « Étape d'installation franchie », type *Installation*, par étape ; les deux premières (langue, mode) sont communes aux deux chemins ; la société créée au premier démarrage n'est pas inscrite | `repositories/onboarding.rs` l. 177-210 ; E0 (`bootstrap.rs`) | *La configuration de l'installation* |
| R033 | Chaque étape est précédée de ce qu'elle a changé : la société (langue, type d'organisation, langue comptable, coordonnées), le compte bancaire sans jamais l'IBAN en clair, puis à la finalisation les réglages de facturation, les taux de TVA et le premier exercice | `routes/onboarding.rs` l. 482, 811-853, 1425-1469, 1638, 1702 (E0 lignes) | *La configuration de l'installation* |
| R034 | Le plan comptable chargé s'inscrit en une seule entrée (« Plan comptable chargé », type *Compte*) qui liste les comptes créés ; filtrer sur le type *Compte* et un numéro ne retrouve pas la création d'un compte du plan livré : ouvrez le détail | `routes/onboarding.rs` l. 482-484 | *La configuration de l'installation* |
| R035 | Le chargement de la démonstration s'inscrit en une seule entrée (« Données de démonstration chargées » : société, comptes créés, exercice, taux de TVA créés, réglages de facturation créés ou non), suivie de l'étape ; les données n'ont pas chacune une entrée | `kesh-seed/src/lib.rs` l. 439-461 | *La configuration de l'installation* |
| R036 | Cette entrée n'est écrite que si le chargement aboutit : un chargement interrompu peut laisser des données sans entrée, et un nouveau chargement échoue jusqu'à une réinitialisation ; de même si la configuration de production franchit l'étape pendant le chargement (ces données restent sur l'installation) | `kesh-seed/src/lib.rs` l. 160-175 | *La configuration de l'installation* |
| R037 | La réinitialisation de l'installation efface le journal avec les données de la société, puis inscrit « Installation réinitialisée » (type *Installation*), la seule entrée du journal neuf ; réservée à l'administrateur, refusée dès que l'installation est finalisée (bouton et variable : `\ref{sec:explorer-demonstration}`) | `routes/onboarding.rs` l. 289-340 ; `kesh-seed/src/lib.rs` l. 496-529 | *La réinitialisation de l'installation* |
| R038 | Son détail dit l'étape et le mode d'avant, le nombre d'entrées effacées et la plage de leurs numéros, les tables vidées, et les nombres d'utilisateurs, de clés API et de clés du serveur MCP rattachés ou révoqués | `kesh-seed/src/lib.rs` l. 660-672 (E7) | *La réinitialisation de l'installation* |
| R039 | Les numéros ne repartent pas de 1 : le trou qui précède cette entrée s'explique par elle | `kesh-seed/src/lib.rs` l. 640-678 (E0 : le `DELETE` ne remet pas `AUTO_INCREMENT` à zéro) | *La réinitialisation de l'installation* |
| R040 | L'entrée « Réparation de l'installation » (type *Installation*) dit que Kesh a réparé de lui-même une installation touchée par un défaut d'une version antérieure, au démarrage ou à l'import d'une sauvegarde ; personne ne l'a faite : au démarrage elle est signée par le plus ancien administrateur actif, à l'import par la personne qui importe | `repositories/companies.rs` l. 740-775 ; `auth/bootstrap.rs` l. 411 ; `routes/admin.rs` l. 569 | *La réparation de l'installation* |
| R041 | Son détail donne les identifiants des utilisateurs rattachés, les nombres de clés API et de clés du serveur MCP révoquées ou rattachées, et les sociétés provisoires supprimées (manuel d'administration, § *Le serveur MCP*) | `repositories/companies.rs` l. 753-773 (E8) | *La réparation de l'installation* |
| R042 | La conformité légale ne dépend pas du journal seul : renvoi `\ref{sec:responsabilite-utilisateur}` (**sans marqueur**, la règle est R001 de *Bienvenue*) | `bienvenue-dans-kesh.tex` l. 70 | *Ce que le journal garde* |

(R042 ne porte pas de marqueur : le chapitre compte donc **quarante et un marqueurs distincts, R001 à R041**.) *Bienvenue* R007 : « Tous les comptes de l'installation appartiennent à la société de l'installation. Un cabinet qui tient plusieurs dossiers installe Kesh une fois par dossier. » Preuve : `routes/users.rs` l. 210 ; `configuration.tex` l. 420-422.

## Décisions de la fiche

- **D1 — L'isolation se fond dans *Bienvenue* (variante A, proposée, Q1).** Ce que ce chapitre apporte à l'utilisateur tient en deux
  règles : une société par installation, tous les comptes dans cette société. *Bienvenue* dit déjà la première (R002) ;
  la seconde s'y ajoute en une phrase (R007). Le reste est un mécanisme (`company_id`, jeton, « multi-tenant ») sans geste, et
  une promesse (le sélecteur). Garder un chapitre de trois parties pour deux phrases en répéterait une. **Renvois à corriger** :
  aucun (aucun fichier ne cite le chapitre) ; **fichiers à toucher** : le périmètre ci-dessus (le `.tex`, `user-manual.tex`,
  `chapitres.txt`, deux fragments et un total de G18). **Variante B** (si le Project Lead garde un chapitre) : une section de
  trois parties `sec:isolation`, concept « une société par installation », règles R002 et R007 de *Bienvenue* renvoyées par `\ref`
  sans second marqueur ; la promesse se retire de la même façon. Le développeur ne choisit pas : il attend la réponse à Q1.
- **D2 — Huit sections, un concept chacune, trois parties chacune** (`\keshdebuttroisparties` … `\keshfintroisparties`) : *Ce que
  le journal garde* (R001-R006, renvoi R042) ; *Consulter le journal* (R007-R017, capture de l'écran après l'étape qui l'ouvre) ;
  *Exporter le journal en CSV* (R018-R023) ; *Reconnaître l'auteur d'une opération* (`sec:tracabilite-auteur`, R024-R027) ;
  *Mots de passe et sessions* (R028-R031) ; *La configuration de l'installation* (R032-R036) ; *La réinitialisation de
  l'installation* (R037-R039) ; *La réparation de l'installation* (R040-R041). Les quatre derniers sujets n'ont pas de geste :
  leur partie « Comment faire » tient en une phrase (guide, point 15 : « Rien à faire : Kesh l'inscrit seul. »).
- **D3 — Les noms d'écran se lisent au catalogue fr-CH, en italique** (*Du*, *Au*, *Type d'entité*, *N° d'entité*, *Action*,
  *Réinitialiser*, *Exporter en CSV*, *Afficher*, *Masquer*, *Précédent*, *Suivant*) ; les libellés d'action cités entre
  guillemets sont ceux du catalogue (« Mot de passe modifié », « Vol de jeton détecté, sessions révoquées »…). Le mot
  « Réglages », que le catalogue emploie dans trois noms de type d'entité (*Réglages de facturation*, *Réglages de recouvrement*,
  *Réglages du serveur MCP*), **ne s'écrit pas** dans le chapitre : la garde G2 (`aucun_renvoi_au_menu_reglages`) lit tous les manuels
  et rougit sur « Réglages » sous toute forme. Le chapitre écrit « Paramètres » pour le menu et ne cite pas ces trois noms
  (D8).
- **D4 — R024 : un tableau à deux colonnes**, « porte (clé API) » / « paraît au nom du créateur de la clé ». C'est le seul
  moyen de ne perdre aucune règle de la phrase de 398 mots. Le contenu est celui de l'ancien texte (l. 58-89) et le développeur
  le **re-prouve ligne à ligne** : pour chaque opération du tableau, le site d'écriture (`for_actor` ou `::user(`) et la route
  qu'une clé atteint (une route fermée aux clés par `ensure_not_pat` ou par le bloc admin n'a pas de ligne). Inventaire clos des
  sites qui **ne résolvent pas** (méthode de `CLAUDE.md`) : les 98 sites `NewAuditLogEntry::user(` hors tests et hors routes
  fermées aux clés sont chacun rangés dans une des deux colonnes ou déclarés angle mort. Une ligne d'une opération qu'aucune clé
  n'atteint ne s'écrit pas.
- **D5 — « La personne qui a installé Kesh »** pour tout ce qui se règle hors de l'application (aucun « exploitant » : `grep -ci
  exploitant` rend 0 aux deux fichiers aujourd'hui, à contrôler après) ; les mots de métier (jeton, rejeu, instantané,
  attribution) sont évités ou expliqués par ce que l'utilisateur voit : « session », « le même lien de renouvellement utilisé deux
  fois ».
- **D6 — La citation de l'OLICo se retire** (E5, P6) et avec elle la phrase « sans que cela vaille attestation » : la règle
  vraie, que la conformité ne tient pas au journal seul, est R001 de *Bienvenue*, que R042 renvoie. Le glossaire (`annexes.tex`
  l. 35) cite « exigé par le CO Art. 957a » : la 77-25 en juge ; cette story n'y touche que pour accorder les deux phrases qui
  parlent de R003 et R037 (périmètre).
- **D7 — Versions à l'annexe** (fenêtre v0.25.1 à v0.17.7) : 0.20.0 (le tableau montre l'heure de Zurich ; avant, l'heure du
  poste), 0.18.0 (les dates filtrent des jours de Zurich ; avant, des jours UTC : phrase de plus au paragraphe 0.18.0
  existant), 0.17.8 (l'annulation d'un règlement ou d'un solde porte la marque « clé API »), 0.17.7 (le retour en brouillon d'une
  facture fournisseur et les écritures passées par une clé portent la marque). L'annexe va de la plus récente à la plus ancienne :
  0.20.0 se place avant 0.19.1, 0.17.8 et 0.17.7 après 0.18.0. Chaque phrase se vérifie au `CHANGELOG.md` (l. 278, 383, 405, 425).
  0.17.5 (numéro interne du lettrage, canal du rapport MCP) est hors borne : retirée sans report.
- **D8 — Ne sont pas écrits, par décision** : l'URL de la page avec ses filtres (comportement attendu), l'ordre des colonnes de
  l'export (R020 les nomme), la liste complète des quelque deux cents actions (l'écran la montre ; R001 la renvoie à l'écran),
  les noms de champs bruts du JSON de *Détails* (R014 dit « le détail enregistré »).
- **D9 — Renvois** : un autre chapitre se cite par `\ref` ; le manuel d'administration par son titre (*Le serveur MCP*), jamais par
  `\ref` (D7 de la 77-3). Aucun nom de produit tiers ; « tableur » et non le nom d'un logiciel.

## Acceptance Criteria

1. Le chapitre *Traçabilité* suit le guide : trois parties par section (`structure` rend 0 erreur, 8 sous-sections), aucune
   phrase de plus de 25 mots, aucune étape de plus de 20, aucun paragraphe de plus de cinq phrases, glossaire sans écart. **Avant**,
   au journal de la story, depuis la racine du worktree, pour chaque sous-commande `mesure`, `structure` et `glossaire` :
   `python3 -I scripts/langage-clair.py <sous-commande> docs/manual/fr/chapitres/utilisateur/tracabilite-journal-d-audit.tex --lignes 1-152`
   (état mesuré à la rédaction : § *Mesures de départ*). **Après** : les trois sous-commandes avec `--label sec:tracabilite`.
   Variante B : même mesure pour `isolation-des-donnees-par-societe.tex` (`--lignes 1-18`, puis `--label sec:isolation`).
2. **Quarante et un** marqueurs distincts, R001 à R041, chacun une seule fois : `structure` les compte, et
   `cd docs/manual/fr/chapitres/utilisateur && grep -o '% R0[0-4][0-9]' tracabilite-journal-d-audit.tex | sort | uniq -c`
   rend quarante et une lignes au compte 1 (sortie citée au Dev Agent Record). Variante A : `bienvenue-dans-kesh.tex` porte
   `% R007` exactement une fois, et ses sept marqueurs R001 à R007 restent distincts.
3. **Aucune des promesses et mentions du tableau P1 à P7 ne subsiste.** Méthode du § *Promesses* ; l'avant (tête `22445495b`) est
   cité, chaque motif y rend au moins une occurrence, l'après vaut 0 :

   | Promesse | Fichier (`docs/manual/fr/chapitres/utilisateur/`) | Motif | Avant |
   |---|---|---|---|
   | P1 | `isolation-des-donnees-par-societe.tex` | `envisagé pour une version ultérieure` | 1 |
   | P2 | `tracabilite-journal-d-audit.tex` | `pas encore traduit` | 1 |
   | P3 | `tracabilite-journal-d-audit.tex` | `paraissent encore` | 1 |
   | P4 | `tracabilite-journal-d-audit.tex` | `\b0\.[0-9]{1,2}\.[0-9]{1,2}\b` (`-oE`) | 8 |
   | P5 | `tracabilite-journal-d-audit.tex` | `\\#[0-9]` (`-oE`) | 4 |
   | P6 | `tracabilite-journal-d-audit.tex` | `OLICo` | 1 |
   | P7 | `tracabilite-journal-d-audit.tex` | `insert-only` ; `enregistré en base` ; `documentNumber` ; `mcp\_key\_id` | 1 ; 1 ; 1 ; 1 |
   | P7 (variante A) | `isolation-des-donnees-par-societe.tex` | `multi-tenant` | 1 (le fichier n'existe plus : le motif se lit sur `bienvenue-dans-kesh.tex`, après : 0) |

   Les mentions retirées du corps sont à l'annexe `sec:evolutions-par-version` (0.20.0, 0.18.0, 0.17.8, 0.17.7) ; 0.17.5 sans report.
4. Chaque règle R001-R041 et chaque affirmation de la § *Ce qui se lit au code* a sa preuve au Dev Agent Record, au fichier et à
   la ligne lus à la tête de branche ; chaque **E0** est tranché (prouvé, corrigé ou retiré), et R024 porte son inventaire clos
   (D4). Les écarts E1 à E9 sont corrigés comme dit ou écrits comme angle mort.
5. Chaque nom d'écran, de bouton et de chemin de menu se lit au catalogue fr-CH, en italique, sous sa forme exacte (D3) ; le mot
   « Réglages » est absent des deux chapitres et de l'annexe (`grep -c "Réglages"` rend 0).
6. **Renvois et chiffres** : les cinq `\ref{sec:tracabilite}` d'autres chapitres résolvent ; `sec:tracabilite-auteur` existe ;
   la note « chapitres réécrits » de `bienvenue-dans-kesh.tex` gagne l'`\item` *Traçabilité (journal d'audit)* (variante B : et
   *Isolation des données par société*) ; `make user` ne signale aucune référence indéfinie. **Variante A** : plus de ligne
   d'isolation dans `user-manual.tex` ni `chapitres.txt`, `cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` vert avec
   `MULTI_SOCIETE_TOTAL = 16` ; **les deux gardes qui voient ce motif** (`une_installation_une_societe` pour le manuel,
   `les_ecrans_multi_societe_sont_assumes` pour les catalogues) restent vertes ; G29 (`g29_les_manuels_coupes_sont_coherents`)
   vert avec 24 chapitres au manuel utilisateur ; le décompte de l'inventaire (§ *Inventaire*) est recompté depuis la source,
   avec son périmètre, et écrit au Dev Agent Record.
7. **Tâche « manuel »** : chaque règle visible de la section précédente figure au manuel, PDF compris
   (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`, aplati avant le grep) ; la revue
   vérifie qu'elle y est, pas seulement que rien ne la contredit. Les écarts relevés dans d'autres chapitres sont des issues
   (voir § *Défauts vus en chemin*).
8. Gate : `cargo nextest run -E 'binary(textes_coherents)'` vert ; `make user` et `make admin` verts ; aucun PDF commité
   (`git status --porcelain` ne nomme aucun `.pdf`). Pas d'E2E. Le story file n'affirme que ce qui a tourné.

## Tasks / Subtasks

- [ ] **Tâche 0 — Relevé** (AC 3, 4) : relire les tableaux « Ce qui se lit au code » et E1 à E9 à la tête de branche, mesurer les deux
      chapitres (avant), lister les sites `NewAuditLogEntry::user(` pour R024 (D4), trancher chaque **E0** ; attendre la réponse à Q1.
- [ ] **Tâche 1 — *Traçabilité*** (AC 1, 2, 3, 5) : huit sections (D2), R001-R041, `sec:tracabilite` et `sec:tracabilite-auteur`,
      renvois R042, R005 et R028.
- [ ] **Tâche 2 — *Isolation*** (AC 2, 6) : variante A (retrait, R007 de *Bienvenue*, `user-manual.tex`, `chapitres.txt`, G18) ou
      variante B (une section).
- [ ] **Tâche 3 — Note, annexe et glossaire** (AC 6) : `\item` de la note ; annexe 0.20.0, 0.18.0, 0.17.8, 0.17.7 (D7) ; deux phrases du
      glossaire *Journal d'audit*.
- [ ] **Tâche 4 — Mesure et gate** (AC 1, 8) : `mesure`, `structure`, `glossaire` après ; `textes_coherents` ; `make user` et `make admin`.
- [ ] **Tâche « manuel »** (AC 7) : règles vérifiées au texte aplati du PDF.
- [ ] **Tâche 5 — Écarts** (AC 4) : lister au Dev Agent Record ce qui sort du périmètre.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md`, `CLAUDE.md` (§ *Les cas rares s'écrivent*) et le manuel, PDF compris.
- **Gardes de `textes_coherents.rs` qui lisent ces chapitres** (greppées, à relire à la tête de branche) :
  - **G18** `une_installation_une_societe` (l. 1678-1750) : lit le manuel utilisateur assemblé, compte les occurrences du motif
    `MULTI_SOCIETE` (`sélecteur (…|multi-dossiers|permettant de basculer)`, `entre (plusieurs )?(sociétés|dossiers)`…), exige que
    chacune tombe dans un fragment de `MULTI_SOCIETE_ASSUME` et que le total soit `MULTI_SOCIETE_TOTAL` (19). Les deux fragments
    du manuel utilisateur qui relèvent de ce chapitre sont « Il n'y a pas de sélecteur permettant de basculer entre plusieurs
    dossiers depuis un même compte » et « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » (l. 1578-1585).
    Chaque fragment doit être trouvé **une fois exactement** : le retrait du texte sans celui des fragments **rougit**. Le chapitre
    porte trois sites du motif (relevé du 2026-12-08, par un motif équivalent en Python sur le texte normalisé) : 19 − 3 = 16.
  - **G18-ter** `les_ecrans_multi_societe_sont_assumes` : catalogues et panneau de sauvegarde, pas ces chapitres.
  - **G2** `aucun_renvoi_au_menu_reglages` : « Réglages » interdit dans tous les manuels (D3).
  - **G29** `g29_les_manuels_coupes_sont_coherents` : `\section` du maître = lignes de `chapitres.txt` ; variante A retire les deux
    ensemble.
  - **G26** (noms de tiers) : « tableur » et jamais un nom de logiciel ; la norme se nomme comme référence (aucune ici).
  - **G18-bis**, **G25** (« projet » : le chapitre n'emploie pas le mot), **G4-bis** (aucun numéro de compte cité) : rien à faire.
- **Issues à ouvrir par l'orchestrateur après recherche des doublons** (le développeur n'en ouvre aucune) : voir § *Défauts vus en chemin*.
- **Fichiers** : les `.tex` ci-dessus, `bienvenue-dans-kesh.tex`, `annexes.tex`, `user-manual.tex`, `chapitres.txt`,
  `textes_coherents.rs`. **Références** : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-14, U20, U21) ;
  fiche 77-3 (modèle) ; fiche 77-1a (guide, gabarit, glossaire).
- **Le journal d'une installation de production** (livres réels de Guy) ne se lit pas pour cette story : tout se prouve au code.

## Défauts de Kesh vus en chemin (à signaler, sans issue ouverte par le rédacteur)

- `+page.svelte` du journal l. 195-212 : l'export n'applique pas le contrôle de période inversée que fait la liste (l. 92-98) ;
  l'utilisateur reçoit le message d'API « dateFrom doit être inférieur ou égal à dateTo » (`messages.ftl` l. 4081) dans une
  notification.
- `messages.ftl` l. 4091 (`audit-log-subtitle`) : « La trace de chaque opération qui modifie les livres de votre société » promet plus
  que le journal ne tient : l'attribution à la clé API est partielle (#431, ouverte) et le chargement interrompu de la démonstration
  ne laisse aucune entrée (#538, ouverte).
- `annexes.tex` l. 31 (glossaire, *Frais de rappel*) : « Kesh ne les comptabilise pas » contredit l'annexe de la version 0.24.0
  (« Kesh comptabilise les frais de rappel quand le client les paie ») : à la 77-25.
- `exports-de-souverainete.tex` l. 123 et ce chapitre citent tous deux « OLICo Art. 9 al. 1.b ch. 4 » pour deux objets différents
  (E5) : à la 77-13.
- `ecritures-comptables.tex` l. 273 et 302-304 portent encore « depuis la version 0.18.0 », « depuis la version 0.17.0 » : à la 77-6.
- `l-agent-ia-et-le-serveur-mcp.tex` l. 45 : « à partir de la 0.17.5 » (version dans le corps) : à la 77-15.

## Angles morts assumés

- **A1** : une entrée dont l'acteur n'existait pas à l'écriture n'a pas de société et n'apparaît dans aucune consultation
  (`repositories/audit_log.rs` l. 255-261) ; cas rare, sans effet sur les comptes. Aucun mot au manuel.
- **A2** : une migration ou l'import d'une archive ancienne remplit `actor_label` et `company_id` d'entrées anciennes
  (`post_restore/20260910000001`) ; jamais l'action ni le détail. Cas rare qui ne fausse rien : R003 dit « aucun geste » et rien de plus.
- **A3** : la route `/api/v1/_test/reset` efface le journal en mode d'essai (`KESH_TEST_MODE`) ; sans objet pour une installation réelle.
- **A4** : les entrées d'une archive importée ont de nouveaux numéros dans la colonne *N°* de l'export (R004) : une phrase, sans plus.

## Questions pour le Project Lead

- **Q1 — Le chapitre *Isolation des données par société* se fond-il dans *Bienvenue* (variante A, retenue par la fiche) ou reste-t-il
  une section de trois parties (variante B) ?** Ses deux règles visibles (une société par installation, tous les comptes dans cette
  société) tiennent en deux phrases, dont l'une est déjà à *Bienvenue* ; le reste est du mécanisme et une promesse retirée. La
  variante A touche en plus `user-manual.tex`, `chapitres.txt` et le test G18 (deux fragments, un total).

## Notes de version

Le manuel utilisateur : le chapitre « Traçabilité (journal d'audit) » est réécrit en langage clair ; il dit désormais que tout
affichage d'un rapport est inscrit, ce que contiennent les entrées sur les mots de passe, la configuration, la réinitialisation et
la réparation de l'installation, et le message d'une période inversée à l'export ; la promesse d'un sélecteur multi-dossiers et la
citation de loi non prouvée sont retirées ; le chapitre « Isolation des données par société » est fondu dans « Bienvenue » (sous
réserve de la décision du Project Lead).

## Change Log

- 2026-12-08 : fiche rédigée (Opus 5.5), validation P1 à lancer : `77-14-validate-prompt-p1.md`.

## Dev Agent Record

*(vide : à remplir par le développeur)*
