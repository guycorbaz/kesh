# Story 77-14 : chapitres « Isolation des données par société » et « Traçabilité (journal d'audit) » en langage clair (#1507)

Status: done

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
version (huit), des numéros d'issue (quatre), une citation de loi que rien au code ne relie au journal, et une affirmation fausse sur la
traduction d'un message de l'export. Consigne de Guy : « Enlève les promesses qui n'existent pas. » La story réécrit
*Traçabilité* selon `docs/manual/guide-de-redaction.md` et fond *Isolation* dans *Bienvenue* (D1, décision de Guy du 2026-12-08).

## Périmètre

| Fichier (`docs/manual/fr/chapitres/utilisateur/` sauf mention) | Sort |
|---|---|
| `tracabilite-journal-d-audit.tex` (152 lignes) | réécrit : huit sections en trois parties (D2) |
| `isolation-des-donnees-par-societe.tex` (18 lignes) | retiré, sa règle vit à *Bienvenue* (D1) |
| `bienvenue-dans-kesh.tex`, section *Ce que fait Kesh* (l. 30, R002) | une règle de plus, marqueur `% R007`, écrite en une phrase **après** la liste « Ce que Kesh ne fait pas » (`\end{itemize}` de la l. 36), non dans cette liste négative, et sans répéter R002 (D1) |
| `bienvenue-dans-kesh.tex`, note « chapitres réécrits » de *Lire ce manuel* | une `\item` de plus : *Traçabilité (journal d'audit)* (`\S\ref{sec:tracabilite}`) |
| `docs/manual/fr/user-manual.tex` l. 67 (`\input` de l'isolation) et `docs/manual/chapitres.txt` l. 35 | les deux lignes se retirent ensemble (G29, `compter_sections`) |
| `crates/kesh-api/tests/textes_coherents.rs` : `MULTI_SOCIETE_ASSUME` (deux fragments du manuel utilisateur, l. 1578-1585) et `MULTI_SOCIETE_TOTAL` (l. 1669) | les deux fragments se retirent, `19` devient `16` (le chapitre porte trois sites du motif : « entre plusieurs dossiers », « sélecteur permettant de basculer », « sélecteur multi-dossiers »), commentaire de la constante complété |
| `annexes.tex`, annexe `sec:evolutions-par-version` | reçoit les mentions 0.20.0, 0.18.0, 0.17.8 et 0.17.7 qui quittent le corps (P4, D7) |
| `annexes.tex`, glossaire, entrée *Journal d'audit* (l. 35) | « voir la section « Traçabilité » » et « Aucune entrée ne peut y être modifiée, ni supprimée sur une installation en service » se relisent contre R003, R005 et R037 (D6) |
| `rapports-comptables.tex` | une étiquette sur le paragraphe *Les cellules de texte du CSV* (l. 635) pour le `\ref` de R023, si le développeur le renvoie plutôt que de le répéter (E0) |

**Hors périmètre.** Les autres chapitres (une règle visible fausse y relève de leur story ou d'une issue : écarts du § *Défauts
vus en chemin*) ; `chapitres.txt` et les maîtres, sauf le retrait du chapitre *Isolation* ; `CLAUDE.md` (D18 de l'epic) ; la brochure et le site ; les
traductions. **Étiquettes** : `sec:tracabilite` se conserve sur le `\section` (visée par `ecritures-comptables.tex` l. 132 et 313,
`lettrage-et-postes-ouverts.tex` l. 199, `l-agent-ia-et-le-serveur-mcp.tex` l. 40, `onboarding.tex` l. 79 : cinq renvois) ;
deux étiquettes neuves : `sec:tracabilite-auteur` sur la section *Reconnaître l'auteur d'une opération* (la 77-15 y renverra le
paragraphe « Reconnaître l'activité de l'agent ») et `sec:tracabilite-reinitialisation` sur *La réinitialisation de l'installation* (R003 y renvoie). `sec:retrouver-mot-de-passe`, `sec:date-du-jour` et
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
| L'attribution à la clé API n'est que partielle : une opération faite par une clé peut paraître au seul nom du créateur de la clé, sans la marque. La table close `SITES` de `audit_acteur_garde.rs` (l. 197) tient l'inventaire des sites qui n'attribuent pas la clé, sous **cinq motifs** (`NewAuditLogEntry::user(`, `Acteur::utilisateur(`, `api_key_id: None`, `for_actor(<user_id>, None, …)`, `delete_in_tx(…, None, …)`, l. 15-35) ; le manuel d'administration cite les opérations concernées (`securite.tex` l. 82) ; issue #431 encore ouverte (`gh issue view 431` en lecture) | `crates/kesh-api/tests/audit_acteur_garde.rs` l. 15-35 et 197 ; `securite.tex` l. 82 |
| Chaque affichage d'un rapport inscrit « Rapport généré », chaque export « Rapport exporté » (format au détail), grand livre compris ; un rapport demandé par le serveur MCP porte `channel` et `mcp_key_id` au détail, sans la marque « clé API » | `routes/reports.rs` (dix-huit appels `Affichage` ou `Export`, l. 322 à 1051 ; `grep -n "Affichage\|Export("`) ; `services/rapports.rs` l. 87-91, 492-512, 1181-1229 |
| La bulle d'information d'un compte et la liste des outils du serveur MCP n'écrivent rien | `routes/reports.rs` l. 372-376 ; `services/mod.rs` l. 295-303 |
| Changer son mot de passe (route d'API sous session) écrit « Mot de passe modifié », sans détail ; une clé API est refusée | `routes/auth.rs` l. 640 (refus d'une clé), 690-700 (entrée) |
| L'administrateur qui réinitialise le mot de passe d'un utilisateur écrit « Mot de passe réinitialisé », au nom de l'administrateur, sans détail ; une demande de lien écrit « Réinitialisation de mot de passe demandée » au nom du **titulaire du compte** (non du demandeur, qui n'est pas connecté), pour tout compte trouvé : une demande par **nom d'utilisateur** trouve aussi un compte inactif ou sans e-mail (`recoverable: false` au détail), une demande par **e-mail** ne retient que les comptes actifs ; l'aboutissement écrit « Réinitialisation de mot de passe effectuée » ; au démarrage, la réinitialisation d'urgence de l'administrateur par les variables d'environnement écrit « Réinitialisation d'urgence de l'administrateur », au nom du compte concerné | `routes/users.rs` l. 469-485 ; `routes/auth.rs` l. 1040-1085 (`process_forgot_password_request`), 1099-1127 et 1288-1299 ; `auth/bootstrap.rs` l. 330-340 |
| « Vol de jeton détecté, sessions révoquées » : écrit seulement si une session vivante a été fermée, au nom du titulaire de la session, avec le nombre de sessions ; un échec d'écriture se journalise sans défaire la révocation | `routes/auth.rs` l. 475-489 et 593-620 |
| Une entrée « Étape d'installation franchie » par étape, au nom de l'acteur (la clé API quand la route en vient) ; le plan comptable chargé s'écrit en une seule entrée ; la démonstration s'écrit en une entrée « Données de démonstration chargées » (société, comptes créés, exercice, taux de TVA créés, réglages de facturation créés) ; l'IBAN n'entre jamais au détail (`iban_present`, `iban_changed`) | `repositories/onboarding.rs` l. 177-210 ; `routes/onboarding.rs` l. 227, 482-484, 811-853 ; `kesh-seed/src/lib.rs` l. 160-175 et 439-461 |
| La réinitialisation est une route d'administration, refusée à l'étape 7 et plus (installation finalisée) **et** pour toute installation de production au-delà de l'étape 2, même avec la variable `KESH_PRODUCTION_RESET` (deuxième garde de `reset_body`), vide `audit_log` avec les données de la société, puis écrit « Installation réinitialisée » en dernier, avec l'étape et le mode d'avant, le nombre d'entrées effacées, la plage de leurs numéros, les tables vidées et les comptes rattachés ; les numéros ne repartent pas de 1 | `routes/onboarding.rs` l. 289-340 ; `kesh-seed/src/lib.rs` l. 496-529 (vidage l. 625-640), 575-600 (gardes l. 589-595) et 640-678 ; `repositories/audit_log.rs` l. 1-40 |
| La réparation de l'installation s'écrit « Réparation de l'installation » ; au démarrage elle est signée par le plus ancien administrateur actif (à défaut, le premier utilisateur) ; **à l'import, elle est signée par le premier administrateur de la sauvegarde restaurée** (`SELECT MIN(id) FROM users WHERE role = 'Admin'`, « PAS current_user », l. 534-548), la personne qui importe n'étant qu'au détail (`triggered_by_user`, numéro d'utilisateur) ; les entrées « Verrou de période rétabli après restauration » (`books.restored`) et « Sauvegarde importée » (`admin.full_import`) sont signées de même (l. 608-609 et 669-670) | `repositories/companies.rs` l. 740-775 ; `auth/bootstrap.rs` l. 411 ; `routes/admin.rs` l. 534-548, 560-571, 608-609 et 669-670 |
| Aucune route, aucun écran ne modifie ni ne supprime une entrée : le dépôt n'a ni `update` ni `delete` ; seuls la réinitialisation et trois remplissages de colonnes manquantes à la migration touchent la table | `repositories/audit_log.rs` l. 1-40 ; `grep -rn "UPDATE audit_log\|DELETE FROM audit_log" crates --include=*.rs --include=*.sql` hors tests : `kesh-seed/src/lib.rs` (reset), migrations `20260910000001` et `20260915000001`, `post_restore/20260910000001` (remplissent `actor_label` et `company_id` d'entrées anciennes, jamais l'action ni le détail) |
| L'import d'une sauvegarde **ajoute** les entrées de l'archive : le vidage saute `audit_log` (l. 909), puis toutes les lignes de l'archive s'insèrent sans leur `id` et sans dédoublonnage (l. 954-981) ; les entrées gardent leur `created_at` et reçoivent de nouveaux numéros. **Restaurer sa propre sauvegarde sur la même installation fait donc paraître deux fois chaque opération antérieure**, à l'écran comme au CSV (lu, non exécuté ; issue #1964, ouverte, pour Kesh) | `kesh-db/src/backup.rs` l. 909 et 954-981 ; `repositories/audit_log.rs` l. 294-296 |
| Aucune purge automatique, aucune durée de conservation réglable : seul `reset_demo` efface le journal. L'export de souveraineté contient le journal de la société (`audit_log.csv`, non borné) : le journal se conserve avec les livres, par cet export | `grep -rn "DELETE FROM audit_log" crates --include=*.rs` hors tests (une occurrence, `kesh-seed/src/lib.rs`) ; `exports/global.rs` l. 400 et 555 ; `exports-de-souverainete.tex` l. 11 et 52 |
| La libération d'une facture d'un lot et l'annulation d'un lot téléchargé sont réservées à l'administrateur en session : une clé d'API n'y atteint pas | `lib.rs` l. 596-606 (commentaire de la 89-1 : « Administrateur en session seul ») ; `securite.tex` l. 70 |
| Un utilisateur créé reçoit la société de celui qui le crée ; aucun écran ne rattache un compte à une autre société | `routes/users.rs` l. 210 ; manuel d'administration, `configuration.tex` l. 400-402 et 420-422 |

### Écarts relevés entre le manuel actuel et le code

| # | Le manuel dit (`tracabilite-journal-d-audit.tex`) | Le code dit | Sort |
|---|---|---|---|
| E1 | l. 97-98 : « À l'export, une période inversée est refusée par le serveur avec un message qui n'est pas encore traduit » | Le message existe dans les quatre catalogues (`messages.ftl` fr-CH l. 4081, de-CH l. 3999, it-CH l. 4000, en-CH l. 4005) ; il garde les noms d'API `dateFrom` et `dateTo` **par décision** (commentaire l. 4080 : « ils ne se traduisent pas »). La phrase est fausse et en plus une promesse (« pas encore ») | **corrigée** : R022 dit que le message nomme `dateFrom` (*Du*) et `dateTo` (*Au*) |
| E2 | l. 83-87 : seul « la consultation d'un rapport par un agent » paraît comme « Rapport généré » | **Chaque** affichage d'un rapport, par n'importe quel rôle ou clé, s'inscrit ainsi (`routes/reports.rs`, `Affichage`) ; `rapports-comptables.tex` l. 28 le dit déjà (« Chaque rapport chargé est inscrit au journal d'audit ») | **corrigée** : R026 |
| E3 | l. 25-26 : « aucune entrée ne peut être modifiée, et aucune ne peut être supprimée sur une installation en service » (`insert-only`) | Vrai des écrans et des routes ; la base n'a aucun déclencheur qui l'impose (`grep -n "TRIGGER" crates/kesh-db/migrations/*.sql` ne nomme pas `audit_log`), la protection est « portée par l'application, non par le SGBD » (`securite.tex`, réserves) ; trois remplissages de colonnes manquantes d'entrées anciennes existent (tableau précédent) ; et la réinitialisation efface tout le journal (`reset_body`, point 4, `kesh-seed/src/lib.rs` l. 625-640) | **reformulée** en trois idées courtes (R003) : aucun écran ne modifie une entrée ; sur une installation en service, aucun n'en supprime (renvoi à la réinitialisation, R037) ; la protection ne vaut que dans Kesh, non pour qui accède à la base ; le remplissage d'une colonne manquante d'une entrée ancienne est un angle mort assumé (A2) |
| E4 | l. 30-31 : la réinitialisation « est refusée dès que l'installation est finalisée » | Vrai (étape 7 et plus) ; mais la réinitialisation exige en plus la variable `KESH_PRODUCTION_RESET` dès l'étape 3, **et une installation passée en production est refusée dès l'étape 3, même avec la variable** (`reset_body`, `kesh-seed/src/lib.rs` l. 589-595, deuxième garde ; `routes/onboarding.rs` l. 289-340) ; `onboarding.tex` l. 76 le dit (« ne se réinitialise jamais ») | **complétée** : R037 dit les deux refus (étape 7 et plus ; production dès l'étape 3) ; la variable reste à *Onboarding* (R011 de la 77-3) |
| E5 | l. 33 : « traçabilité attendue par l'OLICo Art. 9 al. 1.b ch. 4 » | Aucun code ni test ne relie le journal à cet article. Le chiffre 4 de l'article porte à la fois les procédures consignées **et** les « protocoles, journal de bord des connexions [log files] » également conservés (`research-swiss-co-958f.md` l. 223) : les deux citations se défendent, celle de l'export de souveraineté (`exports-de-souverainete.tex` l. 123, procédure documentée) comme celle du journal | **retirée** (D6) : le retrait reste recevable (rien au code ne relie le journal à l'article, et la conformité ne tient pas à une table) ; **la règle utile reste** : le journal se conserve avec les livres, par l'export de souveraineté (R005) ; la conformité légale renvoie à *Bienvenue* (`sec:responsabilite-utilisateur`, R001) |
| E6 | l. 35 : « enregistré en base à des fins de conformité et d'expertise » | Détail d'implémentation, et « conformité » promet ce que R001 de *Bienvenue* refuse | **retirée** |
| E7 | l. 133-141 : la réinitialisation écrit une entrée dont « le détail dit … la liste des tables vidées, et les utilisateurs, clés d'API ou clés du serveur MCP rattachés à la société » | `kesh-seed/src/lib.rs` l. 660-672 : `users_repointed` (un nombre), `api_keys_revoked`, `api_keys_repointed`, `mcp_keys_revoked`, `mcp_keys_repointed` : `users_repointed` et les deux `…_repointed` sont des nombres ; les deux `…_revoked` sont des **listes** de clés (`RevokedKey` : numéro, nom, créateur, dates, `companies.rs` l. 260-267 ; corrigé à la remédiation de la P1, la fiche disait « des nombres ») | **corrigée** : R038 |
| E8 | l. 145-151 : la réparation « nomme les utilisateurs rattachés » | `repositories/companies.rs` l. 753-758 : `user_ids` (liste d'identifiants), `users_repointed`, listes des clés révoquées (`RevokedKey`), nombres de clés rattachées, `stub_companies_removed` | **gardée**, R041 dit « identifiants » |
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
| « une installation en porte une » | renvoyée : `bienvenue-dans-kesh.tex` l. 30 (R002, marqueur de la l. 30), lue : « Kesh ne tient qu'une société par installation » |
| « L'isolation est appliquée au niveau de chaque requête API (portée par le `company_id`), garantissant qu'aucune donnée ne fuit d'une société à l'autre » | retirée : mécanisme interne, promesse que l'utilisateur ne vérifie pas, sans objet avec une société ; l'administrateur la trouve à `configuration.tex` l. 400, lue |
| « chaque utilisateur appartient à une seule société (son `company_id` est porté par le jeton de connexion) » | gardée sans le jeton : Bienvenue R007 (« Tous les utilisateurs d'une installation appartiennent à sa société ») |
| « Il n'y a pas de sélecteur permettant de basculer entre plusieurs dossiers depuis un même compte » | renvoyée : R002 de *Bienvenue* dit la règle à l'endroit (« Chaque société demande sa propre installation ») ; le sélecteur absent n'est pas une règle visible |
| « un cabinet fiduciaire gère aujourd'hui chaque dossier client via une instance dédiée — un compte de la même installation appartient à la même société » | gardée : Bienvenue R007 (un cabinet installe Kesh une fois par dossier) ; détail à `configuration.tex` l. 420-422 |
| « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » | retirée : promesse (P1) |

### *Traçabilité (journal d'audit)* (152 lignes, `22445495b`)

| Règle de l'ancien texte | Sort |
|---|---|
| l. 5-9 : « Kesh tient un journal d'audit des actions comptables significatives — création, modification, annulation, imports, réconciliations, exports, gestion des utilisateurs, modification de la société, configuration initiale — avec l'auteur, l'horodatage et le contexte » | gardée, R001 (la liste de l'écran dit tout ce que Kesh inscrit) |
| l. 9 : « le lettrage d'une facture fournisseur y nomme la pièce par son numéro interne et celui du fournisseur (`documentNumber`) » | gardée, R027 ; la version 0.17.5 sort du corps (hors fenêtre, sans report) |
| l. 9-10 : « les entrées passées gardent le seul numéro du fournisseur » | gardée, R027 (« une entrée plus ancienne ne donne que le numéro du fournisseur ») |
| l. 11 : « La connexion, la déconnexion et le renouvellement de session n'y figurent pas, par décision » | gardée, R002 |
| l. 12-14 : « Le changement de votre propre mot de passe y figure (« Mot de passe modifié »), sans aucun secret » | gardée, R028 |
| l. 13-14 : « Kesh n'a pas d'écran pour ce changement, et seul le passage par l'API sous session l'écrit » | gardée, R028, avec le renvoi `\ref{sec:retrouver-mot-de-passe}` (corrigé à la rédaction : sans « par l'API », le lecteur ne comprend pas une entrée pour un geste sans écran) |
| l. 14-16 : « Le rejeu d'un jeton de session déjà renouvelé aussi (« Vol de jeton détecté, sessions révoquées », avec le nombre de sessions vivantes révoquées) » | gardée, R030 |
| l. 16 : « l'auteur affiché est le titulaire de la session, non l'auteur du rejeu, que Kesh ne connaît pas » | gardée, R030 |
| l. 16-17 : « un rejeu qui ne ferme aucune session vivante n'est pas inscrit » | gardée, R030 |
| l. 17-18 : « Kesh observe un rejeu, non un vol : un renouvellement dont la réponse s'est perdue le produit aussi » | gardée, R030 |
| l. 19 : « Si vous n'en voyez pas la cause, réinitialisez votre mot de passe par la procédure *Mot de passe oublié ?*, ou demandez-le à l'administrateur » | gardée, R030 (que faire) ; `\ref{sec:retrouver-mot-de-passe}` |
| l. 19-20 : « L'entrée est écrite au mieux : si elle échoue, vos sessions restent fermées, et seul le journal du serveur en garde la trace » | gardée, R031 |
| l. 21-22 : « L'export d'un rapport se distingue de sa consultation, grand livre compris : « Rapport exporté », avec son format au détail » | gardée, R026 (corrigée : E2) |
| l. 25-26 : « Ce journal d'audit est insert-only : aucune entrée ne peut être modifiée, et aucune ne peut être supprimée sur une installation en service » | gardée reformulée, R003 (E3, trois idées) ; « insert-only » retirée (P7) |
| l. 27-28 : « l'import d'une sauvegarde ne le remplace plus — les entrées de l'archive s'y ajoutent, les vôtres restent » | gardée, R004 (complétée : les anciennes entrées paraissent deux fois si l'on restaure sa propre sauvegarde) |
| l. 29-32 : « la réinitialisation des données de démonstration reste possible, mais elle est réservée à un administrateur et refusée dès que l'installation est finalisée ; elle efface le journal et y laisse sa propre entrée, la première du journal neuf » | gardée, R037 (complétée : refus dès l'étape 7, et dès l'étape 3 en production) |
| l. 32-35 : « Il contribue à la traçabilité attendue par l'OLICo Art. 9 al. 1.b ch. 4 — sans que cela vaille attestation de conformité : celle-ci se juge sur l'installation entière et son exploitation, non sur une table » | retirée : citation que rien au code ne relie au journal (E5, D6) ; l'idée vraie (la conformité ne tient pas au journal seul) est renvoyée à `bienvenue-dans-kesh.tex` l. 70 (R001 de *Bienvenue*), lue ; la règle utile (le journal se conserve avec les livres, par l'export de souveraineté) entre en R005 |
| l. 35-36 : « enregistré en base à des fins de conformité et d'expertise, et se consulte à l'écran » | retirée : E6 ; la consultation est la section *Consulter le journal* |
| l. 41-43 : chemin *Administration* → *Journal d'audit*, rôles `Comptable` et `Administrateur`, pas `Consultation`, pas de clé API | gardée, R007 |
| l. 46-47 : filtres (période, type d'entité, numéro, action), listes dans la langue de l'installation | gardée, R008 |
| l. 47-50 : le numéro interne exige un type, champ inactif, vidé au changement de type, nul/négatif/non entier ignoré | gardée, R009 |
| l. 51-53 : les dates filtrent des jours de Zurich ; le tableau affiche l'heure de Zurich quel que soit le fuseau du poste | gardée, R010 ; « Depuis 0.20.0 ; avant, l'heure du poste » : annexe (P4) |
| l. 54-56 : « Depuis 0.18.0 ; avant, les dates filtraient sur des jours UTC… » | retirée du corps, annexe `sec:evolutions-par-version` (0.18.0, paragraphe existant) |
| l. 56-57 : « Une date de début postérieure à la date de fin est refusée par l'écran » | gardée, R011 (message cité) |
| l. 58-59 : colonnes : date, auteur (nom au moment de l'opération), action et type d'entité traduits, numéro interne de ce que l'opération vise (« — » s'il n'y en a pas), bouton du détail | gardée, R012, R013, R014 |
| l. 58-62 : « clé API » paraît seulement pour une partie des opérations d'une clé ; beaucoup paraissent au nom du créateur (#431) | gardée, R024 (sans le numéro, sans « encore » ; « sans la marque, l'opération peut venir d'une clé ») |
| l. 61-64 : le retour en brouillon d'une facture fournisseur porte la marque (0.17.7) ; les écritures saisies, modifiées, supprimées ou contre-passées par les routes du journal, et celles du rapprochement bancaire (règlement d'une facture client, paiement d'une facture fournisseur) | renvoyée : manuel d'administration, *Sécurité*, *Clés API (PAT)*, point *L'attribution n'est pas encore complète* (`securite.tex` l. 82, lue : retour en brouillon, écritures saisies, modifiées ou contre-passées, rapprochement bancaire) ; R024 n'en garde que les exemples (D4) ; la version sort (annexe 0.17.7) |
| l. 65-70 : celles que Kesh passe pour une facture (validation, dévalidation), un avoir, un règlement saisi sur la facture, le solde de son reste, une facture fournisseur (validation, paiement depuis la fiche ou par un lot, annulation), un solde d'ouverture restent au nom du créateur de la clé | renvoyée : `securite.tex` l. 82 (lue : « celles que Kesh passe pour une facture (validation, dévalidation), un avoir, un règlement saisi sur la facture… restent au nom du créateur de la clé ») ; R024 en cite des exemples (D4) |
| l. 70-71 : un dé-rapprochement par clé contre-passe au nom de la clé une écriture rapprochée seule ; un simple détachement ne contre-passe rien | renvoyée : `securite.tex` l. 82 (lue : « un dé-rapprochement par clé contre-passe au nom de la clé une écriture rapprochée seule, et un simple détachement ne contre-passe rien ») |
| l. 71-73 : le téléchargement du fichier d'un lot de paiement s'inscrit à chaque fois, au nom de la clé quand elle l'a fait (« Fichier d'un lot de paiement téléchargé ») | renvoyée : `factures-fournisseurs-et-paiements.tex` l. 681 (« Chaque téléchargement s'inscrit au journal d'audit, au nom de l'utilisateur ou de la clé qui l'a fait »), lue |
| l. 73-75 : la libération d'une facture d'un lot et l'annulation d'un lot téléchargé, réservées à l'administrateur en session, ne se font jamais par une clé | gardée, R024 (dernière phrase) : `factures-fournisseurs-et-paiements.tex` (`sec:lot-telecharge`, l. 655-661) parle de l'administrateur sans exclure expressément la clé ; la preuve est au code (`lib.rs` l. 596-606, « Administrateur en session seul », tableau « Ce qui se lit au code ») et à `securite.tex` l. 70 |
| l. 75-79 : l'annulation d'un règlement ou d'un solde porte la marque (0.17.8) ; une ligne écrite avant (0.17.7, 0.17.8) ne la porte pas | renvoyée : `securite.tex` l. 82 (lue : « les entrées de ces gestes écrites par une clé avant la v0.17.7 — avant la v0.17.8 pour l'annulation d'un règlement ou d'un solde — gardent la marque « utilisateur » ») ; les versions vont à l'annexe |
| l. 80-83 : un appel du serveur MCP paraît au nom du créateur de la clé, sans la marque ; l'action « Outil du serveur MCP appelé » et le numéro de la clé au détail le distinguent | gardée, R025 |
| l. 83-88 : la consultation d'un rapport par un agent paraît « Rapport généré » au nom du créateur de la clé, avec `channel` et `mcp_key_id` au détail (0.17.5) | gardée, R026 (corrigée : E2 ; « une ligne plus ancienne ne le dit pas » reste) ; version et noms de champ retirés |
| l. 88-89 : le numéro interne de ce que l'opération vise (« — » s'il n'y en a pas) et le bouton qui déplie le détail | gardée, R012 et R014 |
| l. 90-92 : une action ancienne, absente de la liste *Action*, s'affiche sous son code ; on la retrouve par type et numéro interne | gardée, R017 (complétée : un type ancien s'affiche aussi sous son code, mais la liste ne le propose pas) |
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
| l. 145-149 : « Réparation de l'installation » : Kesh a réparé une installation touchée par un défaut d'une version antérieure, au démarrage ou à l'import ; personne ne l'a faite ; au démarrage, signée par le plus ancien administrateur actif ; les numéros #528, #542 | gardée corrigée, R040 (signée à l'import par le premier administrateur de la sauvegarde : M1) ; numéros retirés (P5) |
| l. 149-151 : son détail nomme les utilisateurs rattachés, les clés d'API et du serveur MCP révoquées, les sociétés provisoires supprimées | gardée corrigée, R041 (E8) |

Décompte des lignes des deux tableaux, recompté le 2026-12-08 depuis la source (une ligne = une règle de l'ancien texte,
en-têtes exclus ; « gardée corrigée » et « gardée reformulée » comptent parmi les gardées) : 59 lignes, dont 46 gardées,
7 renvoyées et 6 retirées. *Isolation* : 7 lignes (2 gardées, 2 renvoyées, 3 retirées). *Traçabilité* : 52 lignes (44 gardées,
5 renvoyées, 3 retirées) ; recompté après la rédaction (une ligne passe de « renvoyée » à « gardée », R028). Le développeur recompte après rédaction (AC 6) et écrit le décompte final au Dev Agent Record.

## Règles visibles à écrire (partie (c))

Une règle s'écrit **une fois**, sous un seul marqueur `% R001` à `% R041` (format que compte `scripts/langage-clair.py`) ; ailleurs, un
`\ref`, sans marqueur. Les règles sont celles de *Traçabilité* ; la règle neuve de *Bienvenue* porte le marqueur
`% R007` de ce chapitre-là. **Rôles et sujets** : une puce par sujet et par rôle (guide, point 15) ; les noms d'écran sont ceux du
catalogue fr-CH, en italique ; l'ordre des sections est celui du tableau. **Ce tableau décrit le contenu, non le texte final.** Le guide veut une règle par puce (§ 6), au plus deux marqueurs par puce, jamais deux sujets ni deux rôles dans une puce (§ 15), et 25 mots au plus par phrase (AC 1) : le développeur scinde donc chaque ligne à plusieurs sujets en puces courtes (R001, R003, R020, R029, R040 en particulier). Le guide ne dit pas où poser le marqueur d'une règle scindée : la fiche le pose sur la première puce, une fois, et les 41 marqueurs distincts ne changent pas ; les puces suivantes n'en portent pas (angle mort assumé).

| n° | Règle | Preuve (fichier, ligne) | Écrite en |
|---|---|---|---|
| R001 | Kesh inscrit la plupart des opérations qui modifient les livres, ainsi que les imports, les rapprochements, les exports, les rapports, les utilisateurs et les clés, la société et l'installation, (ce que porte une entrée se lit à R012) ; la liste *Action* de l'écran dit tout ce qu'il peut inscrire ; quelques gestes des livres n'y laissent pas de trace, exemple écrit : un compte qui n'accepte plus d'écritures, parce qu'il a reçu un sous-compte (`accounts.rs` l. 377-384) (E0 : relire que chaque famille citée a une action dans `ACTIONS`) | `audit_labels.rs` (`ENTITY_TYPES`, `ACTIONS`) ; `messages.ftl` l. 3869-4063 ; issues #1432 et #1450, ouvertes (gestes des livres sans entrée) | *Ce que le journal garde* |
| R002 | Il n'inscrit ni la connexion, ni la déconnexion, ni le renouvellement de session (volontairement), ni sa propre consultation, ni son export | absence de `auth.login`/`logout` dans `ACTIONS` (sonde positive : `grep -c '"auth\.' audit_labels.rs` rend les entrées d'authentification qui existent) ; `routes/audit_log.rs` l. 19-21 et 306 | *Ce que le journal garde* |
| R003 | Aucun écran ne modifie une entrée. Sur une installation en service, aucun n'en supprime (la réinitialisation, `\ref{sec:tracabilite-reinitialisation}`, efface tout le journal d'une installation qui n'est pas finalisée). Cette protection ne vaut que dans Kesh, non pour qui ouvre directement les données de l'installation sans passer par Kesh | `repositories/audit_log.rs` l. 1-40 ; `kesh-seed/src/lib.rs` l. 625-640 ; `securite.tex` (réserves : « portée par l'application, non par le SGBD ») ; E3, A2 | *Ce que le journal garde* |
| R004 | L'import d'une sauvegarde ajoute les entrées de l'archive aux vôtres ; elles gardent leur date et reçoivent de nouveaux numéros (visibles au seul export CSV). Si vous restaurez une sauvegarde sur la même installation, les anciennes entrées paraissent deux fois, à l'écran comme à l'export | `kesh-db/src/backup.rs` l. 909 et 954-981 (lu, non exécuté) | *Ce que le journal garde* |
| R005 | Kesh ne supprime jamais une entrée de lui-même et n'a pas de durée de conservation à régler. Le journal se conserve avec les livres : l'export de souveraineté (`\ref{sec:exports}`) le contient, dans le fichier `audit_log.csv`, et c'est cet export qu'on garde. La conservation légale reste à vous (`\ref{sec:ce-que-fait-kesh}`, *Ce que Kesh ne fait pas*, dernière puce) | `grep -rn "DELETE FROM audit_log"` hors tests ; `exports/global.rs` l. 400 et 555 ; `exports-de-souverainete.tex` l. 11 et 52, lues ; `bienvenue-dans-kesh.tex` l. 35 (R006), lue | *Ce que le journal garde* |
| R006 | Le journal montre les entrées de votre société seulement | `repositories/audit_log.rs` l. 259 | *Ce que le journal garde* |
| R007 | *Administration* → *Journal d'audit* : réservé aux rôles `Comptable` et `Administrateur` ; le rôle `Consultation` n'a ni l'entrée de menu ni l'accès ; ni une clé API ni le serveur MCP ne lisent le journal | tableau « Ce qui se lit au code », lignes 1 à 3 | *Consulter le journal* |
| R008 | Cinq filtres : *Du*, *Au*, *Type d'entité*, *N° d'entité*, *Action* ; les libellés des listes, du tableau et de l'export sont dans la langue de l'installation ; *Réinitialiser* les efface ; un changement de filtre s'applique aussitôt et ramène à la première page ; *N° d'entité* attend la sortie du champ ou Entrée (`onchange`, l. 303) | `+page.svelte` l. 67-81, 152-176 ; `messages.ftl` l. 4092-4099 | *Consulter le journal* |
| R009 | *N° d'entité* est inactif tant qu'aucun type n'est choisi et se vide quand le type change ; un numéro nul, négatif ou non entier est ignoré. Ce numéro est un numéro interne de Kesh, celui de la colonne *N°* du journal : ce n'est pas le numéro imprimé sur la facture ou affiché sur l'écriture. Seule la fiche d'une écriture a un lien *Historique* qui ouvre le journal déjà filtré (rôles `Comptable` et `Administrateur`). Pour tout le reste, choisissez le type et la période, repérez la ligne, puis reprenez le numéro de sa colonne *N°* | `+page.svelte` l. 67-81, 152-176 et 299 (`audit-log`) ; `journal-entries/[id]/+page.svelte` l. 365-368 et 656 (`entityId={entry.id}`, lien *Historique*, `canWrite` : `Admin` ou `Comptable`) ; `invoices.rs` l. 886-888 (`invoice.id`) ; `journal_entries.rs` l. 910-911 (`entry_id`) ; `messages.ftl` l. 367 ; seul lien du dépôt vers `/audit-log?entityType=` (grep) | *Consulter le journal* |
| R010 | Les dates sont des jours de Zurich ; le tableau montre l'heure de Zurich, quel que soit le fuseau du poste | `repositories/audit_log.rs` l. 221-229 ; `reports.api.ts` l. 282-303 | *Consulter le journal* |
| R011 | Une date de début après la date de fin est refusée avec « La date de début doit précéder ou égaler la date de fin. » ; E0 : les bornes 1000-01-01 et 9999-12-31 de la saisie (`saisieDeFiltre`, `estDateStockable`) | `+page.svelte` l. 92-98, 246 et 265 ; `messages.ftl` l. 4112 | *Consulter le journal* |
| R012 | Le tableau classe le plus récent d'abord ; colonnes *Date*, *Auteur*, *Action*, *Type d'entité*, *N°* (le numéro interne de ce que l'opération vise, facture, contact ou compte, R009 ; « — » quand elle ne vise rien de précis), *Détails* ; l'écran ne montre pas le numéro de l'entrée elle-même, que seul l'export donne (R020) | `repositories/audit_log.rs` l. 319 ; `+page.svelte` l. 355-410 | *Consulter le journal* |
| R013 | La colonne *Auteur* donne le nom d'utilisateur au moment de l'opération, même si l'import d'une sauvegarde a remplacé les utilisateurs (corrigé à la rédaction : un nom d'utilisateur ne se change pas, `UpdateUserRequest`, `routes/users.rs` l. 51-62) | `repositories/audit_log.rs` l. 69-107 | *Consulter le journal* |
| R014 | *Afficher* déplie le détail enregistré, *Masquer* le replie ; une entrée sans détail n'a pas de bouton | `+page.svelte` l. 388-405 | *Consulter le journal* |
| R015 | 50 entrées par page, *Précédent* et *Suivant*, la position « 1–50 sur N » | `query-helpers.ts` l. 19 ; `+page.svelte` l. 412-430 ; `messages.ftl` l. 4113-4115 | *Consulter le journal* |
| R016 | Sans résultat, l'écran dit « Aucune entrée ne correspond à ces filtres. » | `+page.svelte` l. 344-352 ; `messages.ftl` l. 4110 | *Consulter le journal* |
| R017 | Une action ancienne, absente de la liste *Action*, s'affiche sous son code ; on la retrouve en filtrant par type d'entité et par numéro interne (R009), si l'entrée porte un numéro. Un type d'entité ancien s'affiche aussi sous son code, mais la liste *Type d'entité* ne le propose pas : on retrouve l'entrée par la date ou par l'action. Une entrée affichée « — » ne se filtre pas par numéro | `audit_labels.rs` l. 278-284 ; `vocabulary-options.ts` l. 28-30 (seul le code de l'adresse s'ajoute à la liste) ; `+page.svelte` l. 67-81 | *Consulter le journal* |
| R018 | *Exporter en CSV* reprend les filtres affichés, sans la pagination : toutes les entrées qui correspondent ; mêmes rôles que l'écran | `audit-log.api.ts` l. 37-52 ; `routes/audit_log.rs` l. 300-330 | *Exporter le journal en CSV* |
| R019 | Le fichier s'appelle `kesh-journal-audit-<société>-<AAAA-MM-JJ>.csv`, le jour étant celui de Zurich | `routes/audit_log.rs` l. 423-428 | *Exporter le journal en CSV* |
| R020 | Dix colonnes (*N°* : le numéro de l'entrée du journal, non celui de ce que l'opération vise ; *Date (UTC)*, *Auteur*, *Identifiant d'auteur*, *Type d'auteur*, *Action*, *Type d'entité*, *Identifiant d'entité* : le numéro interne de ce que l'opération vise (R009), `0` quand elle ne vise rien de précis, là où l'écran met « — » ; *Clé API*, *Détails*) ; heures en UTC ; *Auteur*, *Action* et *Type d'entité* dits « comme à l'écran » avant le tableau, les sept autres au tableau ; libellés : R008 ; séparateur point-virgule ; accents lisibles dans un tableur | `routes/audit_log.rs` l. 262-290 et 348-351 ; `messages.ftl` l. 4068-4077 | *Exporter le journal en CSV* |
| R021 | Au-delà de 10 000 lignes, l'export est refusé avec « Trop de résultats (> 10000). Veuillez affiner vos filtres (par ex. plage de dates, action ou type d'entité) avant de relancer l'export. » (chiffre tel que Fluent l'écrit : à lire à l'écran de la recette) | `routes/audit_log.rs` l. 258 et 333-343 ; `messages.ftl` l. 4078 ; `+page.svelte` l. 198-205 | *Exporter le journal en CSV* |
| R022 | Une période inversée est refusée à l'export par un message qui nomme `dateFrom` (*Du*) et `dateTo` (*Au*) : corrigez les deux dates | `+page.svelte` l. 195-212 (aucun contrôle) ; `messages.ftl` l. 4080-4081 | *Exporter le journal en CSV* |
| R023 | Une cellule de texte qui commence par `=`, `+`, `-` ou `@` est précédée d'une apostrophe ; tabulation et retour à la ligne deviennent des espaces | `kesh-core/src/csv.rs` l. 36-55 ; `rapports-comptables.tex` l. 635-640 (même règle pour les rapports, E0 : `\ref` ou une phrase) | *Exporter le journal en CSV* |
| R024 | Quand une clé API a fait l'opération, la colonne *Auteur* ajoute « (clé API) » à son nom. **Sans la marque, l'opération peut venir d'une clé** : beaucoup d'opérations d'une clé paraissent au seul nom du créateur de la clé. Exemples : les factures clients (validation, dévalidation : `SITES`, `invoices.rs`), les factures fournisseurs (validation, paiement depuis la fiche), les avoirs, les règlements saisis sur une facture, les contacts, les articles, les comptes, les lots de paiement, la clôture d'un exercice (`fiscal_years.rs::build_audit_entry`). Le manuel d'administration en cite d'autres, sans être complet (*Sécurité*, *Clés API (PAT)*, point *L'attribution n'est pas encore complète*, `securite.tex` l. 82). La libération d'une facture d'un lot et l'annulation d'un lot téléchargé sont réservées à l'administrateur en session : une clé ne les fait jamais | `+page.svelte` l. 379-384 ; table close `SITES` de `crates/kesh-api/tests/audit_acteur_garde.rs` (l. 197 : source des exemples, E0 : chaque exemple y figure) ; `securite.tex` l. 70 et 82 ; `lib.rs` l. 596-606 | *Reconnaître l'auteur d'une opération* |
| R025 | Un appel du serveur MCP paraît au nom du créateur de la clé du serveur MCP, sans « (clé API) » ; l'action « Outil du serveur MCP appelé » et le numéro de la clé, au détail, le distinguent ; de même un prompt remis à l'agent, action « Prompt du serveur MCP servi ». Les actions « Envoi du serveur MCP validé » et « Envoi du serveur MCP refusé » sont écrites au nom de la personne qui décide à l'écran, non de l'agent | `services/rapports.rs` l. 492-498 ; `mcp/repartiteur.rs` (écriture de `mcp.tool_called`) ; `services/serveur_mcp.rs` l. 274-298 (`mcp.prompt_served`) ; `routes/mcp_envois.rs` l. 247 et 255 (`mcp_send.approved`, `mcp_send.refused`) ; `audit_labels.rs` l. 173-174 et 183-184 ; `messages.ftl` l. 4029-4031 et 4033 | *Reconnaître l'auteur d'une opération* |
| R026 | Kesh inscrit chaque affichage d'un rapport (« Rapport généré ») et chaque export (« Rapport exporté », format au détail), grand livre compris ; pour un agent du serveur MCP, le détail dit le canal et le numéro de la clé, qu'une ligne plus ancienne ne dit pas | `routes/reports.rs` l. 322-1051 ; `services/rapports.rs` l. 1181-1229 | *Reconnaître l'auteur d'une opération* |
| R027 | Le détail d'un lettrage de facture fournisseur nomme la pièce par son numéro interne puis, entre parenthèses, celui du fournisseur ; si l'un manque, il donne l'autre seul ; une entrée plus ancienne ne donne que celui du fournisseur | `repositories/letterings.rs` l. 2024-2031 (le champ `number`) ; `kesh-core/src/invoice_format.rs` l. 326-335 (`supplier_invoice_long_label` : `format!("{i} ({f})")`, et le numéro seul quand l'autre manque) ; `letterings.rs` l. 1052-1080 n'est que `audit_details` | *Reconnaître l'auteur d'une opération* |
| R028 | Changer son mot de passe, une fois connecté, par l'API, s'inscrit « Mot de passe modifié », sans détail ; Kesh n'a pas d'écran pour ce changement (`\ref{sec:retrouver-mot-de-passe}`) | `routes/auth.rs` l. 640 et 690-700 | *Mots de passe et sessions* |
| R029 | L'administrateur qui réinitialise un mot de passe écrit « Mot de passe réinitialisé » ; une demande de lien « Mot de passe oublié ? » écrit « Réinitialisation de mot de passe demandée » au nom du titulaire du compte (non du demandeur) ; une demande par nom d'utilisateur trouve aussi un compte inactif ou sans e-mail, une demande par e-mail ne s'inscrit que si un seul compte actif porte l'adresse (`auth.rs`, `candidates.len() == 1`) ; l'aboutissement écrit « Réinitialisation de mot de passe effectuée » ; la réinitialisation d'urgence de l'administrateur, au démarrage, écrit « Réinitialisation d'urgence de l'administrateur » au nom du compte concerné | `routes/users.rs` l. 469-485 ; `routes/auth.rs` l. 1040-1085, 1099-1127 et 1288-1299 ; `auth/bootstrap.rs` l. 330-340 | *Mots de passe et sessions* |
| R030 | « Vol de jeton détecté, sessions révoquées » dit qu'un code de renouvellement de session (à usage unique) déjà utilisé l'a été une seconde fois ; elle donne le nombre de sessions fermées, au nom du titulaire de la session ; aucune entrée si aucune session vivante n'a été fermée. Kesh observe une seconde utilisation, non un vol : un renouvellement dont la réponse s'est perdue le produit aussi. Que faire : réinitialisez le mot de passe | `routes/auth.rs` l. 475-489 et 593-620 | *Mots de passe et sessions* |
| R031 | Cette entrée s'écrit au mieux : si elle échoue, les sessions restent fermées et seul le journal du serveur garde la trace | `routes/auth.rs` l. 611-618 | *Mots de passe et sessions* |
| R032 | L'assistant de configuration inscrit une entrée « Étape d'installation franchie », type *Installation*, par étape ; les deux premières (langue, mode) sont communes aux deux chemins ; la société créée au premier démarrage n'est pas inscrite | `repositories/onboarding.rs` l. 177-210 ; E0 (`bootstrap.rs`) | *La configuration de l'installation* |
| R033 | Chaque étape est précédée de ce qu'elle a changé : la société (langue, type d'organisation, langue comptable, coordonnées), le compte bancaire sans jamais l'IBAN en clair, puis à la finalisation les réglages de facturation, les taux de TVA et le premier exercice | `routes/onboarding.rs` l. 482, 811-853, 1425-1469, 1638, 1702 (E0 lignes) | *La configuration de l'installation* |
| R034 | Le plan comptable chargé s'inscrit en une seule entrée (« Plan comptable chargé », type *Compte*) qui liste les comptes créés ; filtrer sur le type *Compte* et un numéro ne retrouve pas la création d'un compte du plan livré : ouvrez le détail | `routes/onboarding.rs` l. 482-484 | *La configuration de l'installation* |
| R035 | Le chargement de la démonstration s'inscrit en une seule entrée (« Données de démonstration chargées » : société, comptes créés, exercice, taux de TVA créés, réglages de facturation créés ou non), suivie de l'étape ; les données n'ont pas chacune une entrée | `kesh-seed/src/lib.rs` l. 439-461 | *La configuration de l'installation* |
| R036 | Cette entrée n'est écrite que si le chargement aboutit : un chargement interrompu peut laisser des données sans entrée, et un nouveau chargement échoue jusqu'à une réinitialisation, que l'écran ne propose pas dans ce cas (bannière de démonstration absente, `isDemo` faux : s'adresser à la personne qui a installé Kesh) ; de même si la configuration de production franchit l'étape pendant le chargement (ces données restent sur l'installation) | `kesh-seed/src/lib.rs` l. 160-175 | *La configuration de l'installation* |
| R037 | La réinitialisation de l'installation efface le journal avec les données de la société, puis inscrit « Installation réinitialisée » (type *Installation*), la seule entrée du journal neuf ; réservée à l'administrateur ; refusée dès que l'installation est finalisée, et pour une installation de production dès l'étape 3, même avec la variable (bouton et variable : `\ref{sec:explorer-demonstration}`) | `routes/onboarding.rs` l. 289-340 ; `kesh-seed/src/lib.rs` l. 496-529 et 589-595 | *La réinitialisation de l'installation* |
| R038 | Son détail dit l'étape et le mode d'avant, le nombre d'entrées effacées, du premier au dernier numéro, la liste de ce qui a été vidé, le nombre d'utilisateurs et de clés restés sans société que Kesh rattache, et les clés révoquées, par leur nom (renvoi à R041, `\ref{sec:tracabilite-reparation}`) | `kesh-seed/src/lib.rs` l. 660-672 (E7) | *La réinitialisation de l'installation* |
| R039 | Les numéros ne repartent pas de 1 : le trou qui précède cette entrée s'explique par elle | `kesh-seed/src/lib.rs` l. 640-678 (E0 : le `DELETE` ne remet pas `AUTO_INCREMENT` à zéro) | *La réinitialisation de l'installation* |
| R040 | L'entrée « Réparation de l'installation » (type *Installation*) dit que Kesh a réparé de lui-même une installation touchée par un défaut d'une version antérieure, au démarrage ou à l'import d'une sauvegarde ; personne ne l'a faite : au démarrage elle est signée par le plus ancien administrateur actif ; à l'import, elle est signée par le premier administrateur **de la sauvegarde** (comme « Sauvegarde importée » et « Verrou de période rétabli après restauration »), et la personne qui importe n'est qu'au détail, par son numéro d'utilisateur | `repositories/companies.rs` l. 740-775 ; `auth/bootstrap.rs` l. 411 ; `routes/admin.rs` l. 534-548, 560-571, 608-609 et 669-670 | *La réparation de l'installation* |
| R041 | Un défaut ancien a pu laisser des utilisateurs et des clés sans société : Kesh les rattache et révoque ces clés. Le détail donne les numéros des utilisateurs rattachés, nomme les clés révoquées, compte les clés rattachées, et donne les numéros des sociétés provisoires supprimées (manuel d'administration, § *Le serveur MCP*) | `repositories/companies.rs` l. 753-773 (E8) | *La réparation de l'installation* |
| R042 | La conformité légale ne dépend pas du journal seul : renvoi `\ref{sec:responsabilite-utilisateur}` (**sans marqueur**, la règle est R001 de *Bienvenue*) | `bienvenue-dans-kesh.tex` l. 70 | *Ce que le journal garde* |

(R042 ne porte pas de marqueur : le chapitre compte donc **quarante et un marqueurs distincts, R001 à R041**.) *Bienvenue* R007 : « Tous les utilisateurs d'une installation appartiennent à sa société. Un cabinet qui tient plusieurs dossiers installe Kesh une fois par dossier. » (« utilisateurs », non « comptes » : un compte se lit comme un compte comptable.) Preuve : `routes/users.rs` l. 210 ; `configuration.tex` l. 420-422.

## Décisions de la fiche

- **D1 — L'isolation se fond dans *Bienvenue* (variante A, décision de Guy du 2026-12-08, réponse à Q1).** Ce que ce chapitre apporte à l'utilisateur tient en deux
  règles : une société par installation, tous les utilisateurs dans cette société. *Bienvenue* dit déjà la première (R002) ;
  la seconde s'y ajoute en une phrase positive (R007), placée après la liste « Ce que Kesh ne fait pas » (elle ne dit pas ce que Kesh ne fait pas) et sans redire que chaque société demande sa propre installation, que R002 dit déjà. Le reste est un mécanisme (`company_id`, jeton, « multi-tenant ») sans geste, et
  une promesse (le sélecteur). Garder un chapitre de trois parties pour deux phrases en répéterait une. **Renvois à corriger** :
  aucun (aucun fichier ne cite le chapitre) ; **fichiers à toucher** : le périmètre ci-dessus (le `.tex`, `user-manual.tex`,
  `chapitres.txt`, deux fragments et un total de G18).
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
- **D4 — R024 : la variante simple, sans classement.** Aucun classement site par site ne s'écrit au chapitre : un tableau
  à deux colonnes serait une règle de plus à chaque site neuf, source de défauts recyclés. R024 dit : « sans la marque, l'opération peut venir d'une clé », donne quelques exemples (factures clients et fournisseurs,
  avoirs, règlements, contacts, articles, comptes, lots de paiement : ceux que cite `securite.tex` l. 82) et renvoie au manuel
  d'administration (*Sécurité*, *Clés API (PAT)*). **La source est la table close `SITES` de `crates/kesh-api/tests/audit_acteur_garde.rs`**
  (cinq motifs, non les seuls 98 `NewAuditLogEntry::user(`) ; le développeur y relit que chaque exemple y figure (E0), sans rien ranger de plus.
  Le contenu n'est donc pas celui de l'ancien texte : les phrases de l'ancien texte qui énumèrent les opérations avec et sans la marque
  sont **renvoyées** à `securite.tex` l. 82 (inventaire).
- **D5 — « La personne qui a installé Kesh »** pour tout ce qui se règle hors de l'application (aucun « exploitant » : `grep -ci
  exploitant` rend 0 aux deux fichiers aujourd'hui, à contrôler après) ; les mots de métier (jeton, rejeu, instantané,
  attribution) sont évités ou expliqués par ce que l'utilisateur voit : « session », « le même lien de renouvellement utilisé deux
  fois ».
- **D6 — La citation de l'OLICo se retire** (E5, P6) et avec elle la phrase « sans que cela vaille attestation » : la règle
  vraie, que la conformité ne tient pas au journal seul, est R001 de *Bienvenue*, que R042 renvoie ; la règle utile qui survit est R005 (le journal se conserve avec les livres, par l'export de souveraineté ; la conservation légale reste à l'utilisateur). Le glossaire (`annexes.tex`
  l. 35) cite « exigé par le CO Art. 957a » : la 77-25 en juge ; cette story n'y touche que pour accorder les deux phrases qui
  parlent de R003, R005 et R037 (périmètre).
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
2. **Quarante et un** marqueurs distincts, R001 à R041, chacun une seule fois : `structure` les compte, et
   `cd docs/manual/fr/chapitres/utilisateur && grep -o '% R0[0-4][0-9]' tracabilite-journal-d-audit.tex | sort | uniq -c`
   rend quarante et une lignes au compte 1 (sortie citée au Dev Agent Record). `bienvenue-dans-kesh.tex` porte
   `% R007` exactement une fois, et ses sept marqueurs R001 à R007 restent distincts.
3. **Aucune des promesses et mentions du tableau P1 à P7 ne subsiste.** Méthode du § *Promesses* ; l'avant (tête `22445495b`) est
   cité, chaque motif y rend au moins une occurrence, l'après vaut 0. **Exception** : les lignes P1 et P7 visent un fichier retiré, dont l'avant se lit à `22445495b` et dont l'après est son absence ; leur preuve est alors le fragment retiré de G18 (AC 6) :

   | Promesse | Fichier (`docs/manual/fr/chapitres/utilisateur/`) | Motif | Avant |
   |---|---|---|---|
   | P1 | `isolation-des-donnees-par-societe.tex` | `envisagé pour une version ultérieure` | 1 (le fichier est retiré ; la preuve est le fragment « sélecteur multi-dossiers » retiré de G18, AC 6) |
   | P2 | `tracabilite-journal-d-audit.tex` | `pas encore traduit` | 1 |
   | P3 | `tracabilite-journal-d-audit.tex` | `paraissent encore` | 1 |
   | P4 | `tracabilite-journal-d-audit.tex` | `\b0\.[0-9]{1,2}\.[0-9]{1,2}\b` (`-oE`) | 8 |
   | P5 | `tracabilite-journal-d-audit.tex` | `\\#[0-9]` (`-oE`) | 4 |
   | P6 | `tracabilite-journal-d-audit.tex` | `OLICo` | 1 |
   | P7 | `tracabilite-journal-d-audit.tex` | `insert-only` ; `enregistré en base` ; `documentNumber` ; `mcp\_key\_id` | 1 ; 1 ; 1 ; 1 |
   | P7 (*Isolation*) | `isolation-des-donnees-par-societe.tex` | `multi-tenant` | 1 (fichier retiré : l'avant se lit à `22445495b`, l'après est l'absence du fichier ; le mot n'est ni dans `bienvenue-dans-kesh.tex` ni dans `user-manual.tex`, avant comme après) |

   Les mentions retirées du corps sont à l'annexe `sec:evolutions-par-version` (0.20.0, 0.18.0, 0.17.8, 0.17.7) ; 0.17.5 sans report.
4. Chaque règle R001-R041 et chaque affirmation de la § *Ce qui se lit au code* a sa preuve au Dev Agent Record, au fichier et à
   la ligne lus à la tête de branche ; chaque **E0** est tranché (prouvé, corrigé ou retiré), et R024 cite ses exemples depuis `SITES`
   (D4). Les écarts E1 à E9 sont corrigés comme dit ou écrits comme angle mort.
5. Chaque nom d'écran, de bouton et de chemin de menu se lit au catalogue fr-CH, en italique, sous sa forme exacte (D3) ; le mot
   « Réglages » est absent des deux chapitres et de l'annexe (`grep -c "Réglages"` rend 0).
6. **Renvois et chiffres** : les cinq `\ref{sec:tracabilite}` d'autres chapitres résolvent ; `sec:tracabilite-auteur` existe ;
   la note « chapitres réécrits » de `bienvenue-dans-kesh.tex` gagne l'`\item` *Traçabilité (journal d'audit)* ;
   `make user` ne signale aucune référence indéfinie ; `sec:tracabilite-reinitialisation` existe et R003 la cite. Plus de ligne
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

- [x] **Tâche 0 — Relevé** (AC 3, 4 ; pour *Traçabilité*, avant la réponse à Q1) : relire les tableaux « Ce qui se lit au code » et E1 à E9 à la tête de branche, mesurer les deux
      chapitres (avant), relire la table `SITES` de `audit_acteur_garde.rs` pour les exemples de R024 (D4), trancher chaque **E0**.
- [x] **Tâche 1 — *Traçabilité*** (AC 1, 2, 3, 5) : huit sections (D2), R001-R041, `sec:tracabilite`, `sec:tracabilite-auteur` et `sec:tracabilite-reinitialisation`,
      renvois R042, R005 et R028.
- [x] **Tâche 2 — *Isolation*** (AC 2, 6) : chapitre retiré, R007 de *Bienvenue*, `user-manual.tex`, `chapitres.txt`, G18.
- [x] **Tâche 3 — Note, annexe et glossaire** (AC 6) : `\item` de la note ; annexe 0.20.0, 0.18.0, 0.17.8, 0.17.7 (D7) ; deux phrases du
      glossaire *Journal d'audit*.
- [x] **Tâche 4 — Mesure et gate** (AC 1, 8 ; rejouée avec la tâche 2) : `mesure`, `structure`, `glossaire` après ; `textes_coherents` ; `make user` et `make admin`.
- [x] **Tâche « manuel »** (AC 7) : règles vérifiées au texte aplati du PDF.
- [x] **Tâche 5 — Écarts** (AC 4) : lister au Dev Agent Record ce qui sort du périmètre.

## Dev Notes

- **Prompts** : citent `docs/manual/guide-de-redaction.md`, `CLAUDE.md` (§ *Les cas rares s'écrivent*) et le manuel, PDF compris.
- **Gardes de `textes_coherents.rs` qui lisent ces chapitres** (greppées, à relire à la tête de branche) :
  - **G18** `une_installation_une_societe` (l. 1678-1750) : lit le manuel utilisateur assemblé, compte les occurrences du motif
    `MULTI_SOCIETE` (`sélecteur (…|multi-dossiers|permettant de basculer)`, `entre (plusieurs )?(sociétés|dossiers)`…), exige que
    chacune tombe dans un fragment de `MULTI_SOCIETE_ASSUME` et que le total soit `MULTI_SOCIETE_TOTAL` (19 avant la story, 16 après). Les deux fragments
    du manuel utilisateur qui relèvent de ce chapitre sont « Il n'y a pas de sélecteur permettant de basculer entre plusieurs
    dossiers depuis un même compte » et « Un sélecteur multi-dossiers est envisagé pour une version ultérieure » (l. 1578-1585).
    Chaque fragment doit être trouvé **une fois exactement** : le retrait du texte sans celui des fragments **rougit**. Le chapitre
    porte trois sites du motif (relevé du 2026-12-08, par un motif équivalent en Python sur le texte normalisé) : 19 − 3 = 16.
  - **G18-ter** `les_ecrans_multi_societe_sont_assumes` : catalogues et panneau de sauvegarde, pas ces chapitres.
  - **G2** `aucun_renvoi_au_menu_reglages` : « Réglages » interdit dans tous les manuels (D3).
  - **G29** `g29_les_manuels_coupes_sont_coherents` : `\section` du maître = lignes de `chapitres.txt` ; le retrait du chapitre touche les deux
    ensemble.
  - **G26** (noms de tiers) : « tableur » et jamais un nom de logiciel ; la norme se nomme comme référence (aucune ici).
  - **G18-bis**, **G25** (« projet » : le chapitre n'emploie pas le mot), **G4-bis** (aucun numéro de compte cité) : rien à faire ; **la passe P2 les relit** (`77-14-validate-prompt-p2.md`).
- **Issues à ouvrir par l'orchestrateur après recherche des doublons** (le développeur n'en ouvre aucune) : voir § *Défauts vus en chemin*.
- **Fichiers** : les `.tex` ci-dessus, `bienvenue-dans-kesh.tex`, `annexes.tex`, `user-manual.tex`, `chapitres.txt`,
  `textes_coherents.rs`. **Références** : `_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-14, U20, U21) ;
  fiche 77-3 (modèle) ; fiche 77-1a (guide, gabarit, glossaire).
- **Le journal d'une installation de production** (livres réels de Guy) ne se lit pas pour cette story : tout se prouve au code.

## Défauts de Kesh vus en chemin (à signaler, sans issue ouverte par le rédacteur)

- `+page.svelte` du journal l. 195-212 : l'export n'applique pas le contrôle de période inversée que fait la liste (l. 92-98) ;
  l'utilisateur reçoit le message d'API « dateFrom doit être inférieur ou égal à dateTo » (`messages.ftl` l. 4081) dans une
  notification : **issue #1965, ouverte**. Le commentaire de `+page.svelte` l. 90-91 (« message non traduit ») est périmé : le message
  est traduit, avec des noms d'API (E1).
- Restaurer sa propre sauvegarde sur la même installation fait paraître deux fois les entrées antérieures (`backup.rs` l. 909 et
  954-981) : **issue #1964, ouverte** ; R004 le dit au manuel, sans numéro.
- `messages.ftl` l. 4091 (`audit-log-subtitle`) : « La trace de chaque opération qui modifie les livres de votre société » promet plus
  que le journal ne tient : l'attribution à la clé API est partielle (#431, ouverte), des gestes des livres n'y laissent pas de trace
  (#1432 et #1450, ouvertes) et le chargement interrompu de la démonstration ne laisse aucune entrée (#538, ouverte).
- `annexes.tex` l. 31 (glossaire, *Frais de rappel*) : « Kesh ne les comptabilise pas » contredit l'annexe de la version 0.24.0
  (« Kesh comptabilise les frais de rappel quand le client les paie ») : à la 77-25.
- `ecritures-comptables.tex` l. 273 et 302-304 portent encore « depuis la version 0.18.0 », « depuis la version 0.17.0 » : à la 77-6.
- `l-agent-ia-et-le-serveur-mcp.tex` l. 45 : « à partir de la 0.17.5 » (version dans le corps) : à la 77-15.

## Angles morts assumés

- **A1** : une entrée dont l'acteur n'existait pas à l'écriture n'a pas de société et n'apparaît dans aucune consultation
  (`repositories/audit_log.rs` l. 255-261) ; cas rare, sans effet sur les comptes. Aucun mot au manuel.
- **A2** : une migration ou l'import d'une archive ancienne remplit `actor_label` et `company_id` d'entrées anciennes
  (`post_restore/20260910000001`) ; jamais l'action ni le détail. Cas rare qui ne fausse rien : R003 dit « aucun geste » et rien de plus.
- **A3** : la route `/api/v1/_test/reset` efface le journal en mode d'essai (`KESH_TEST_MODE`) ; sans objet pour une installation réelle.

## Questions pour le Project Lead

- **Q1 — Le chapitre *Isolation des données par société* se fond-il dans *Bienvenue* ?** **Tranchée : « oui », Guy, 2026-12-08** (variante A, D1).
  Aucune question ouverte.

## Notes de version

Le manuel utilisateur : le chapitre « Traçabilité (journal d'audit) » est réécrit en langage clair ; il dit que tout
affichage d'un rapport est inscrit, ce que contiennent les entrées sur les mots de passe, la configuration, la réinitialisation et
la réparation de l'installation, et le message d'une période inversée à l'export ; la promesse d'un sélecteur multi-dossiers et la
citation de loi non prouvée sont retirées ; le chapitre « Isolation des données par société » est fondu dans « Bienvenue ».

## Change Log

- 2026-12-08 : fiche rédigée (Opus 5.5) ; validation P1 (Opus, contexte frais, tête `04a87482e`, prompt `77-14-validate-prompt-p1.md`) :
  **0 CRITICAL / 0 HIGH / 5 MEDIUM / 9 LOW**, tous d'origine ; rapport `kesh-gate-logs/e77/77-14-validation-P1.md`. **Remédiation** (Sonnet,
  prémisses relues au code, aucune écartée) : M1 (R040 : l'import signe au premier administrateur de la sauvegarde, `admin.rs`
  l. 534-548, 569, 608-609, 669-670) ; M2 (R003 en trois idées, renvoi à la réinitialisation, étiquette neuve) ; M3 (R004 : doublons après
  restauration, `backup.rs` l. 909 et 954-981, issue #1964 citée à la fiche seulement) ; M4 (D4 : variante simple, source `SITES`,
  exemples complétés, renvoi à `securite.tex` ; quatre lignes d'inventaire passent de « gardée » à « renvoyée ») ; M5 (variante B
  exécutable : D1, périmètre, AC 1, 2, 3 et 6, total 16, G29 à 25 chapitres ; Q1 posée, non tranchée) ; L1 (R005 : le journal se
  conserve avec les livres par l'export de souveraineté ; E5 corrigé, renvoi à la 77-13 retiré) ; L2 (R017) ; L3 (R026) ; L4 (R029) ;
  L5 (R012, R020 : deux « N° ») ; L6 (E4, R037, deuxième garde) ; L7 (R001, #1432 et #1450) ; L8 (la phrase « jamais par une clé »
  gardée en R024, preuve `lib.rs` l. 596-606) ; L9 (« utilisateurs »). La période inversée à l'export est ouverte en #1965.
  **Recompté depuis la fiche** : inventaire 59 lignes (45 gardées, 8 renvoyées, 6 retirées) ; 41 marqueurs R001 à R041 ; 16 =
  19 − 3. - 2026-12-08 : validation P2 (Sonnet, contexte frais, tête `f506d526b`, prompt `77-14-validate-prompt-p2.md`) : **0 CRITICAL / 0 HIGH /
  1 MEDIUM / 7 LOW** (tendance P1 0/0/5/9, P2 0/0/1/7) ; rapport `kesh-gate-logs/e77/77-14-validation-P2.md`. Les cinq MEDIUM de la P1
  sont tenus ; la validation confirme les recomptes (59 lignes, 41 marqueurs, 16, 24/25). **Remédiation** (Sonnet, prémisses relues au
  code, aucune écartée) : M1 (le « N° » est le numéro interne de la pièce, celui de l'adresse de sa page, non le numéro imprimé :
  `invoices.rs` l. 886-888, `journal_entries.rs` l. 910-911, `journal-entries/[id]/+page.svelte` l. 656 ; R001, R009, R012, R017, R020
  et l'inventaire corrigés ; R009 dit où lire ce numéro : seul lien du dépôt vers le journal, *Historique* sur la fiche d'une écriture,
  rôles `Comptable` et `Administrateur`, sinon l'adresse de la page) ; L1 (R027 : preuve `letterings.rs` l. 2024-2031 et
  `invoice_format.rs` l. 326-335, numéro seul si l'autre manque) ; L2 (renvoi nommé *L'attribution n'est pas complète*) ; L3 (R024 :
  « validation, paiement depuis la fiche ») ; L4 (variante simple : le tableau décrit le contenu, le développeur scinde les lignes à
  plusieurs sujets en puces de 25 mots au plus, marqueur sur la première puce, le guide § 6 étant muet sur cette place ; jargon
  remplacé en R003, R028, R030, R038) ; L5 (R025 : « Prompt du serveur MCP servi », décisions d'envoi écrites au nom de la personne) ;
  L6 (variante A : R007 de *Bienvenue* en une phrase positive après la liste négative, sans répéter R002) ; L7 (AC 3 : exception de la
  variante A, preuve par le fragment de G18). **Recompté depuis la fiche** (inchangé) : inventaire 59 lignes (45 gardées, 8 renvoyées,
  6 retirées) ; 41 marqueurs ; 16 = 19 − 3. Q1 reste posée au Project Lead. Passe ciblée P3 (Haiku, une lentille, ce seul commit) :
  `77-14-validate-prompt-p3-ciblee.md`.
- 2026-12-08 : validation P3, passe ciblée (Haiku, `f506d526b..e538a2f48`) : 0/0/1/3. M-1, **né de la remédiation de la P2** (« le
  numéro se lit dans l'adresse de sa page » : faux pour les types sans page propre, contacts, articles, comptes) : variante la plus
  simple, R009 renvoie à la colonne *N°* du journal, qui porte le numéro de tous les types (`audit-log/+page.svelte` l. 387). L-1 (« n'est
  pas **encore** complète ») et L-3 (guide § 6 et § 15) corrigés ; l'angle mort du marqueur unique d'une règle scindée est déclaré.
  L-2 écarté : `Administrateur` est le nom du rôle au manuel (guide de rédaction, § 15), le code teste `Admin`. Remédiation de
  l'orchestrateur ; passe ciblée P4 (Sonnet) à suivre.
- 2026-12-08 : validation P4, passe ciblée (Sonnet, `d3bb5ca76`) : 0/0/0/1, **boucle terminée**. LOW de texte corrigé (R020), vérifié par
  `grep`. Tendance : 0/0/5/9, 0/0/1/7, 0/0/1/3, 0/0/0/1 ; modèles : Opus, Sonnet, Haiku (ciblée), Sonnet (ciblée). Statut `in-progress`.
  La rédaction commence par *Traçabilité* ; *Isolation* et *Bienvenue* attendent la réponse du Project Lead à Q1.

- 2026-12-08 : développement, première étape (Opus 5.5) : *Traçabilité* réécrit (huit sections, R001 à R041), note de *Bienvenue*, annexe
  (0.20.0, 0.18.0, 0.17.8, 0.17.7), glossaire. Fiche corrigée là où la rédaction s'en écarte (R001, R013, R024, R028, R029, R030, R036,
  inventaire : 46 gardées, 7 renvoyées, 6 retirées). *Isolation* (tâche 2) reste ouverte, dans l'attente de Q1. Prompt de la revue P1 :
  `77-14-review-prompt-p1.md` (passe complète, Sonnet). Statut `in-progress`.

- 2026-12-08 : **revue de code P1** (Sonnet, passe complète, tête `637d9ff1d`) : 0/0/0/5. Les cinq LOW sont corrigés en un lot : L1 (le filtre
  *N° d'entité* attend la sortie du champ ou Entrée) ; L2 (répétitions retirées : 2780 → 2676 mots au `wc -w` du fichier, marqueurs inchangés ;
  les marqueurs R024 et R025 passent à une autre puce, leur règle étant portée aussi par le concept et les étapes) ; L3 (« par l'API (sans écran) »,
  renvoi à `sec:cles-api`, étiquette neuve de `gestion-de-votre-compte.tex`, « imputable » remplacé) ; L4 (« rattachés ou révoqués » expliqué,
  étiquette neuve `sec:tracabilite-reparation`) ; L5 (« ces trois entrées »). **Erreur de la fiche trouvée en relisant L4** : le détail ne
  compte pas les clés révoquées, il les liste (`RevokedKey`) ; E7, E8, R038, R041 et le chapitre sont corrigés. Capture `journal-audit.png` prise.
- 2026-12-08 : **Q1 tranchée par Guy : « oui »**, variante A. Epic 77 repris (`3cd860424`, sans conflit), puis tâche 2 : chapitre *Isolation* retiré,
  R007 de *Bienvenue*, G18 à 16, 24 chapitres ; les passages de la variante B quittent la fiche. Revue P2 à lancer :
  `77-14-review-prompt-p2-ciblee.md` (Sonnet ; complète sur *Bienvenue* et les gardes, ciblée sur le reste). Statut `review`.
- 2026-12-08 : **revue P2** (Opus, tête `e0194647a`) : 0/0/1/0. M1, né du lot de LOW de la P1 : « la liste complète » du manuel d'administration ne
  l'est pas (`securite.tex` l. 82, « entre autres »). Corrigé par l'orchestrateur, prémisse relue au code (`audit_acteur_garde.rs` l. 304,
  `AConvertir` ; `close_fiscal_year`, sans `ensure_not_pat`) : « en cite d'autres », et la clôture d'un exercice entre aux exemples. Passe ciblée P3
  (Sonnet) à suivre.
- 2026-12-08 : **passe ciblée P3** (Sonnet, `4f7f2bc88`) : 0/0/0/0, revue terminée. **Gate complet** sur la station, tête `4f7f2bc88` : commande de
  la CI, 7479 tests Rust réussis, 0 échec, 24 ignorés ; frontend (check, lint i18n, build) vert, 7022 tests Vitest. E2E complet non lancé : aucun code
  de production ne change. Story `done`.

## Dev Agent Record

### Agent et étendue

Opus 5.5, 2026-12-08, branche `story/77-14-isolation-tracabilite`, à partir de `7c37b071e`. Trois étapes : *Traçabilité* (jusqu'à
`637d9ff1d`), le lot de LOW de la P1 et la capture, puis la fusion d'*Isolation* dans *Bienvenue* (variante A). `textes_coherents.rs` ne change
que pour G18 : deux fragments retirés, total 19 → 16.

### Mesures (`scripts/langage-clair.py`)

| *Traçabilité* | Avant (`--lignes 1-152`) | Après (`--label sec:tracabilite`) |
|---|---|---|
| phrases ; au-dessus de 25 mots | 44 ; 20 | 252 ; 0 |
| mots par phrase, moyenne ; médiane ; plus longue | 35,1 ; 24,5 ; 398 | 9,1 ; 9 ; 23 |
| paragraphes de plus de 5 phrases | 1 | 0 |
| `structure` : sous-sections ; erreurs ; marqueurs | 1 ; 4 ; 0 | 8 ; 0 ; 41 |
| `glossaire` : termes à éviter | 0 | 0 |

Marqueurs (AC 2) : `grep -o '% R0[0-4][0-9]' … | sort | uniq -c` rend quarante et une lignes, toutes au compte 1.
AC 3 (texte aplati, avant `22445495b`, après tête) : P2 1 → 0 ; P3 1 → 0 ; P4 8 → 0 ; P5 4 → 0 ; P6 1 → 0 ; P7 (quatre motifs du
chapitre) 1 → 0 chacun. P1 et « multi-tenant » visaient *Isolation* : fichier retiré, 0 au PDF aplati. `Réglages` : 0 au chapitre. Journaux :
`kesh-gate-logs/e77/77-14/`.

### Preuves au code (AC 4) et E0 tranchés

Les lignes du tableau « Ce qui se lit au code » ont été relues à la tête de branche ; les E0 :

- **R001** : chaque famille citée a ses actions (`messages.ftl` l. 3907-4063 ; `invoice.project_reassigned` est à la l. 4631, dans `ACTIONS`
  l. 158) ; l'exception écrite est prouvée à `accounts.rs` l. 377-384 (parent passé non imputable sans entrée).
- **R002** : `audit_labels.rs` porte quatre actions `auth.` (sonde positive), aucune de connexion ni de déconnexion.
- **R007** : aucun fichier de `crates/kesh-api/src/mcp` ne nomme plus `audit_log` ; aucun des outils ne lit le journal.
- **R011** : une date incomplète ou hors de 1000 à 9999 n'est pas appliquée, et le champ reprend la date du filtre en le quittant
  (`date-filtre.ts`, `saisieDeFiltre`, `sortieDeFiltre`) : écrit en une puce.
- **R021** : le chapitre cite le début du message (« Trop de résultats »), non le chiffre : aucun écran n'a été lancé pour le lire.
- **R023** : une phrase au chapitre, sans renvoi ; `rapports-comptables.tex` n'est pas touché.
- **R024** : chaque exemple est dans `SITES` sous `AConvertir` (`invoices.rs` `validate_invoice` et `unvalidate` ; `supplier_invoices.rs`
  `validate_in_tx` et `pay_in_tx` ; `credit_notes.rs` ; `settle_invoice` ; `contacts.rs` ; `products.rs` ; `accounts.rs` ; `payment_batches.rs`).
- **R032** : `insert_stub_company` (`bootstrap.rs` l. 449) et `companies::insert_stub` n'écrivent aucune entrée.
- **R033** : `routes/onboarding.rs` l. 225 (mode), 480 (plan), 809-853 (compte bancaire, `iban_present` et `iban_changed` seulement),
  1423-1467 (facturation et taux), 1636 et 1792 (société).
- **R039** : `DELETE` sans remise à zéro d'`AUTO_INCREMENT` (aucune occurrence d'`AUTO_INCREMENT =` dans `kesh-seed` ni `kesh-db/src`).

### Écarts à la fiche, à juger en revue

- **R013** : la fiche disait « même si le compte a changé de nom » ; un nom d'utilisateur ne se change pas (`UpdateUserRequest` n'a pas le
  champ). Écrit : le nom reste, même si l'import d'une sauvegarde a remplacé les utilisateurs.
- **R024** : « dévalidation » au lieu d'« annulation » (le geste que nomment `SITES` et le manuel d'administration).
- **R028** : « par l'API » rétabli. **R029** : « un seul compte actif porte cette adresse », plus exact que « comptes actifs ».
- **R030** : « code à usage unique » au lieu de « lien de renouvellement » (l'utilisateur ne voit aucun lien). Le remède est dans *Comment faire*.
- **R036** : dit en plus que l'écran ne propose pas la réinitialisation dans ce cas (doc de `seed_demo`, `kesh-seed/src/lib.rs`).
- **Ajouts** : le détail affiche des intitulés techniques (R014) ; exporter le journal avant une réinitialisation ; recréer une clé révoquée
  par la réparation ; deux étiquettes de plus, `sec:tracabilite-consulter` et `sec:tracabilite-export`, pour les renvois internes.
- **Formes** : un tableau pour les dix colonnes de l'export, un pour les entrées de mot de passe, `keshrefus` pour les deux refus de l'export.

### Compilation et lecture

`make user` et `make admin` sur une copie de `docs/manual`, hors du dépôt : stables, 0 `undefined` aux deux journaux. Les pages du
chapitre et celle de l'annexe ont été converties en image et regardées : deux intertitres collés à « Règles et limites » et un en-tête de
tableau décalé, vus et corrigés. Puces et étapes retrouvées au texte aplati du PDF ; les cellules des deux tableaux à trois colonnes
ont été lues à l'image. Aucun PDF commité.

### Gardes

`cargo nextest run -p kesh-api -E 'binary(textes_coherents)'` : 44 tests, 44 verts, avant la rédaction terminée puis sur le texte final (`gate-textes.log`). Gate complet Rust, E2E : non lancés (aucun code ne change).

### Remédiation de la P1, capture et variante A

- **Mesures finales** : *Traçabilité* 240 phrases (252 à la P1), 0 au-dessus de 25 mots, la plus longue 24 ; 8 sous-sections, 0 erreur, 41 marqueurs, 0 terme à éviter. *Bienvenue* : 58 phrases, 0 au-dessus de
  25 mots, 4 sous-sections, 0 erreur, 7 marqueurs (R001 à R007), 0 terme à éviter. Inventaire inchangé : 59 lignes (46 gardées, 7 renvoyées, 6 retirées).
- **Capture** `docs/manual/fr/screenshots/journal-audit.png` (1560 pixels de large) : journal filtré sur le type *Produit* et sur une période, cinq
  entrées, un détail déplié, thème clair, recadrée sur la page (D22). Les captures du chapitre *Facturation* sont encore des cadres d'attente et
  l'outil de la 77-1b n'existe pas : elle est donc prise par un script Playwright hors du dépôt (`kesh-gate-logs/e77/77-14/capture-journal-audit.sh`
  et `.mjs`), sur la base jetable `kesh_77_14`, créée puis supprimée, avec la société de démonstration et quatre articles inventés. Binaire de ce
  worktree, frontend construit depuis sa copie.
- **Compilation** de `docs/manual` hors dépôt (`make user admin`) : 0 référence indéfinie ; pages du chapitre et de *Bienvenue* regardées en image. Le
  retrait d'*Isolation* laissait le titre du chapitre et un « Règles et limites » seuls en bas de page : deux `\Needspace` les retiennent.
- **Gardes** : `cargo fmt --check`, `clippy -p kesh-api --test textes_coherents` et `binary(textes_coherents)` verts (44 sur 44), G18 à 16 et G29 à 24
  chapitres compris. Gate complet, E2E : non lancés.

### Défauts vus en chemin, hors périmètre

- Promesses dans d'autres chapitres : `import-bancaire.tex` (« prévus pour une version ultérieure (#233) ») ; `le-serveur-mcp.tex` (« leur contenu
  viendra dans une version ultérieure ») ; `sauvegarde-et-restauration.tex` (« pourra être fournie dans une version ultérieure ») ; `annexes.tex`,
  *Nouveautés et limites (v0.3.0)* (« restent à venir »).
- `ecritures-comptables.tex` garde « depuis la version 0.20.0 », « 0.18.0 » et « 0.17.5 » à propos du journal d'audit (77-6).
- `gestion-de-votre-compte.tex` l. 22 cite un numéro d'issue (#528) à propos de « Réparation de l'installation ».
