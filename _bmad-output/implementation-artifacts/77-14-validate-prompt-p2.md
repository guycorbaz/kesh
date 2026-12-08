# Prompt de la passe de validation P2 — fiche 77-14 (Isolation des données par société, Traçabilité)

Passe **complète** (non ciblée), **modèle Sonnet**, **contexte frais** : la P1 était Opus (0/0/5/9). Sa remédiation (Change Log de la
fiche, entrée du 2026-12-08) est la seule chose que tu n'as pas à re-trouver ; **tout le reste se cherche**, y compris ce que la
remédiation a introduit (une phrase neuve de règle, une ligne d'inventaire déplacée, un recompte).

## Mission

Valide, comme un relecteur adversarial, la fiche
`_bmad-output/implementation-artifacts/77-14-isolation-tracabilite.md` (worktree de la branche
`story/77-14-isolation-tracabilite`, partie de `epic/77-documentation-langage-clair` à `22445495b`, `main` v0.25.1). La fiche prépare la
réécriture en langage clair des chapitres *Isolation des données par société* et *Traçabilité (journal d'audit)* du manuel utilisateur
et **propose** de fondre le premier dans *Bienvenue* (D1, Q1 ; variante B décrite et exécutable). **Rien ne se réécrit** : tu juges la
fiche, tu ne touches à aucun fichier de production ni à aucun chapitre.

Lis d'abord : `CLAUDE.md` du dépôt (§ *Review Iteration Rule*, § *Les cas rares s'écrivent*, § *Priorités des défauts*, § *Documentation
à synchroniser*), `docs/manual/guide-de-redaction.md`, le fichier d'epic
`_bmad-output/planning-artifacts/epic-77-documentation-langage-clair.md` (ligne 77-14, U20, U21), la fiche `77-3-premiers-pas-onboarding.md`
(modèle, et son Change Log), puis la fiche à valider, puis les deux chapitres actuels
(`docs/manual/fr/chapitres/utilisateur/isolation-des-donnees-par-societe.tex` et `tracabilite-journal-d-audit.tex`) et
`bienvenue-dans-kesh.tex` (R001, R002, R006).

## Ce que la P1 a remédié (à contrôler, non à croire)

M1 (R040 : l'import signe au premier administrateur de la sauvegarde), M2 (R003 en trois idées), M3 (R004 : doublons après restauration),
M4 (D4 : variante simple de R024, source `SITES`), M5 (variante B exécutable), L1 à L9 (R005, R017, R026, R029, R012 et R020, E4 et
R037, R001, phrase « jamais par une clé » gardée en R024, « utilisateurs »). **Recompte la fiche** : inventaire 59 lignes (45 gardées,
8 renvoyées, 6 retirées ; Isolation 7 = 2/2/3, Traçabilité 52 = 43/6/3), 41 marqueurs R001 à R041, total G18 16 = 19 − 3 dans les deux
variantes, G29 à 24 (variante A) ou 25 (variante B). Un chiffre faux est un finding.

## Axes à reprendre en priorité (exercés **en partie** seulement par la P1)

Ces cinq points n'ont pas été relus par la P1 ; relis-les **au code**, fichier et ligne cités :

- **`letterings.rs`** : la mise en forme du détail d'un lettrage de facture fournisseur « numéro interne (numéro du fournisseur) »
  (R027, `repositories/letterings.rs` l. 1052-1080) et le comportement d'une entrée plus ancienne.
- **Les étapes d'`onboarding.rs` pour R033 à R036** : `routes/onboarding.rs` (l. 227, 482-484, 811-853, 1425-1469, 1638, 1702) et
  `repositories/onboarding.rs` (l. 177-210) : que chaque étape inscrit ce que la fiche dit (société, compte bancaire sans l'IBAN,
  réglages de facturation, taux de TVA, premier exercice), que le plan comptable chargé s'inscrit en une seule entrée, que la
  démonstration en inscrit une seule (`kesh-seed/src/lib.rs` l. 160-175 et 439-461).
- **`rbac.rs` et `lib.rs` pour les rôles** : `middleware/rbac.rs` l. 30-45 et `lib.rs` l. 1244-1266 (R007 : `Comptable` et
  `Administrateur`, pas `Consultation`, aucune clé) ; la liste `comptableOnly` de `(app)/+layout.svelte` l. 184-186.
- **Les gardes G4-bis, G25 et G26 de `textes_coherents.rs`** : lis chacune, dis ce qu'elle lit et si les phrases neuves des règles
  R001 à R041 (tableau des règles) en déclenchent un motif ; G25 (« projet »), G4-bis (numéros de compte), G26 (noms de tiers).
- **`isolation` dans tout le dépôt** : tout fichier qui cite le chapitre (`docs/`, `scripts/`, `website/`, `README.md`, manuels DE, IT, EN).

## Axes (tous obligatoires)

1. **Prémisses de code.** Pour chaque ligne de code citée par la fiche (tableau « Ce qui se lit au code », écarts E1 à E9, règles
   R001 à R041, décisions D1 à D9, défauts vus en chemin), ouvre le fichier à la ligne citée et dis si elle porte bien ce que la fiche
   affirme. Cite la ligne lue pour chaque écart. Vérifie en particulier : les rôles (`lib.rs` l. 1248-1264, `rbac.rs`), le filtre
   par société (`repositories/audit_log.rs` l. 259), les jours de Zurich, le plafond de 10 000 lignes et son message exact, le
   contrôle de période inversée (liste oui, export non : `+page.svelte` l. 92-98 et 195-212), les 98 sites `::user(`, les gardes de
   la réinitialisation (`routes/onboarding.rs` l. 289-340, `kesh-seed/src/lib.rs`), le détail de la réinitialisation et celui de
   la réparation (nombres ou listes ?).
2. **Promesses.** P1 à P7 sont-elles les seules phrases des deux chapitres que le code ne tient pas ou que le guide interdit ?
   Cherche-en d'autres sur le texte **aplati** (`tr '\n' ' ' < f | tr -s ' '`) : « à venir », « prévu », « bientôt », « futur »,
   « ultérieure », « pas encore », « encore », « sera », « recommandé », « envisagé », « désormais », « aujourd'hui », « actuelle ».
   Chaque grep négatif de l'AC 3 porte-t-il sur la phrase mot pour mot et rend-il bien **au moins une occurrence aujourd'hui** (les
   chiffres « avant » sont-ils exacts à `22445495b`) ? Le motif P7 en `\mcp\_key\_id` s'écrit-il tel qu'il est dans le source ?
3. **Règles visibles complètes.** Toute règle qu'un utilisateur du journal peut rencontrer figure-t-elle dans R001 à R041 : qui voit
   l'écran, ce qui entre et n'entre pas, filtres, tri, pagination, export (colonnes, plafond, nom, séparateur), durée de
   conservation, refus, libellés exacts du catalogue fr-CH ? **Cherche les règles que ni le texte actuel ni la fiche ne disent** :
   parcours `ACTIONS` de `audit_labels.rs` et le catalogue (`messages.ftl` l. 3869-4063) et dis quelles actions un lecteur peut voir
   sans qu'aucune règle ne les explique ; cherche les écritures du journal faites par une route que la fiche ne cite (`grep -rn
   "insert_in_tx" crates/*/src`).
4. **Manuel, PDF compris.** Vérifie les règles contre `docs/manual/` : le `.tex` de chaque chapitre cité **et** le PDF
   (`docs/manual/fr/user-manual.pdf`, `admin-manual.pdf`), aplati avant de greper :
   `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`. Le PDF du dépôt peut être plus ancien
   que les sources : dis-le quand l'écart vient de là. Pour chaque règle : le manuel la dit-il déjà ailleurs (alors un `\ref`, non
   un second marqueur), la contredit-il, ou la tait-il ? Vérifie les renvois **déclarés « lus »** de l'inventaire
   (`factures-fournisseurs-et-paiements.tex` l. 661 et 681, `premiers-pas.tex` l. 51, `bienvenue-dans-kesh.tex` l. 35 et 70,
   `onboarding.tex` l. 38-80, `configuration.tex` l. 400 et 420-422, `exports-de-souverainete.tex` l. 123,
   `rapports-comptables.tex` l. 635-640) : la phrase visée y figure-t-elle vraiment ? Un renvoi au manuel d'administration se
   fait par le titre (*Le serveur MCP*) : existe-t-il exactement ?
5. **Gardes de `textes_coherents.rs`.** La fiche nomme G18 (`une_installation_une_societe`), G18-ter, G2, G29, G26, G25, G4-bis,
   G18-bis. Lis chacune et dis : lesquelles lisent vraiment ces chapitres, lesquelles la fiche oublie. Recompte à la main (script
   Python en lecture, sous le répertoire temporaire de ta session) les occurrences du motif `MULTI_SOCIETE` dans le chapitre
   d'isolation (la fiche annonce **trois**, donc 19 devient 16) et dans le reste du manuel utilisateur : le total 16 est-il exact ?
   Le retrait du chapitre laisse-t-il une exemption morte ? G29 passe-t-elle à 24 chapitres sans autre ligne à toucher ?
6. **La proposition de fusion (D1, Q1).** Le chapitre d'isolation n'apporte-t-il vraiment que deux règles visibles ? Une troisième
   se perd-elle (par exemple ce que dit le manuel d'administration, `configuration.tex` l. 400-422, ou le journal filtré par
   société) ? Les fichiers à toucher sont-ils tous nommés (cherche `isolation` et `isolation-des-donnees` dans tout le dépôt, y
   compris `docs/`, `scripts/`, `website/`, `README.md`, les manuels DE, IT et EN) ? La variante B est-elle décrite assez pour être
   exécutée ? La question Q1 est-elle posée sans trancher à la place du Project Lead ?
7. **Inventaire phrase par phrase.** L'ancien texte est-il **entièrement** couvert par les deux tableaux (relis les deux fichiers
   ligne à ligne et signale chaque phrase absente) ? Chaque « gardée » pointe-t-elle une règle qui porte bien cette phrase ? Chaque
   « renvoyée » pointe-t-elle une ligne lue qui la dit ? Chaque « retirée » a-t-elle un motif recevable ? Recompte le décompte (59
   lignes ; 48, 5 et 6) avec son périmètre.
8. **Versions, annexe et fenêtre.** La fenêtre des quinze dernières versions (v0.25.1 à v0.17.7, `git tag --sort=-v:refname | head
   -15`), le tri de P4 (0.20.0, 0.18.0, 0.17.8 et 0.17.7 à l'annexe ; 0.17.5 hors borne) et les entrées d'annexe prévues sont-ils
   exacts et vrais au `CHANGELOG.md` (l. 278, 383, 405, 425) ? Une règle de la v0.25.0 ou de la v0.25.1 touche-t-elle l'un des deux
   chapitres ?
9. **Gabarit, guide et AC exécutables.** Les huit sections et leurs trois parties, les 41 marqueurs, les seuils, le glossaire, les
   captures et les tâches sont-ils cohérents et exécutables ? Les commandes `scripts/langage-clair.py` de l'AC 1 existent-elles avec ces
   options (lis le script, ne le lance que sur `mesure`, `structure`, `glossaire`) ? Le motif d'unicité de l'AC 2 (`R0[0-4][0-9]`)
   compte-t-il bien quarante et un marqueurs sans R042 ? D3 (« Réglages » interdit par G2) est-il respectable avec les noms de type
   d'entité du catalogue ? Les chiffres de « Mesures de départ » se recomptent-ils à `22445495b` ?
10. **Cas rares, variante simple, recyclage.** Un cas rare codé ou développé au-delà d'une phrase (CLAUDE.md, *Les cas rares
    s'écrivent*) ? Une décision (D4, le tableau à deux colonnes de R024) qui alourdit la story au point de menacer la règle de
    splitting (plus de cinq modules, ou défauts recyclés) ? Dis-le sans corriger. Les « défauts vus en chemin » sont-ils réels
    (relis chaque ligne citée) et aucun n'est-il déjà une issue (`gh issue list --state all --search "<mots du titre>"`, lecture
    seule) ?

## Interdits

- Aucune commande qui écrit : pas de `git commit`, `git add`, `git merge`, `git checkout`, `git stash`, `git reset`, `git rebase`, pas de
  `sed -i`, `tee`, redirection `>` ou `>>` vers un fichier du dépôt, pas de `make`, `cargo`, `npm`, `docker`, pas de
  `scripts/prepare-release.sh`, `scripts/manuel-decoupe.py`, `scripts/manuel-identite.sh`, `scripts/gate-ci.sh`, `scripts/test-fast.sh`
  ni d'autre script qui modifie le dépôt. Tu peux écrire sous le répertoire temporaire de ta session seulement.
- Aucune écriture sur GitHub (issue, commentaire, label, fermeture) ; `gh issue view` et `gh issue list` en lecture sont permis.
  Aucun sous-agent.
- N'écris ni chapitre, ni correctif : un finding se décrit, il ne se corrige pas. Aucun chemin personnel, aucune donnée réelle, aucun nom
  d'autre logiciel dans ce que tu écris.

## Rendu

Un rapport unique, en français, trié par sévérité (CRITICAL, HIGH, MEDIUM, LOW). Pour chaque finding : identifiant, fichier et ligne
lus (extrait cité), pourquoi c'est faux, remédiation proposée en une phrase. Tout finding CRITICAL ou HIGH qui affirme l'**absence**
d'un texte ou d'un code se prouve par `grep -nF` cité. Un finding réfuté par une relecture est écarté et consigné comme faux positif.
Termine par le **compte par sévérité** (`C/H/M/L`) et par la liste explicite des **axes exercés** et des **axes non exercés** (1 à 10,
et les cinq points prioritaires ci-dessus), avec la raison de chaque axe non exercé. Un « 0 finding » sans cette liste ne compte pas comme
une passe ; l'orchestrateur reprend lui-même les axes déclarés non exercés.
