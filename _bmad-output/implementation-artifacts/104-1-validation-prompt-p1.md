Tu es la passe **P1** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**104-1** de l'Epic 104 de Kesh (« Comptabiliser et payer le décompte de TVA », #397). Contexte frais : tu ne connais pas les passes précédentes, sauf par le Change Log de la fiche
et leurs rapports. Mode : **passe complète (P1), modèle B**.

Lis d'abord en entier `<station>/kesh-gate-logs/epic-tva/epic-84b/consignes-communes.md` et respecte-le à la lettre (aucune compilation, aucun test, aucun
script ; écriture seulement dans le worktree et sous `<station>/kesh-gate-logs/epic-tva/epic-84b/`).

Worktree : `<station>/kesh-wt/e84b-epic`. Fiche : `_bmad-output/implementation-artifacts/tva4b-1-ecriture-de-decompte-serveur.md`.

Mission :
1. Revue adversariale de la fiche contre (a) la conception et ses annexes
   (`<station>/kesh-gate-logs/epic-tva/conception-finale.md` : § 0, § 3.2, § 4, § 6.1, § 6.2, **§ 6.3**, § 7.2, § 9, § 11, § 12 « TVA-4 », l'addendum ; `droit-tva.md` § 6), (b) le fichier d'epic
   `_bmad-output/planning-artifacts/epic-104-comptabiliser-payer.md` (noms partagés, interfaces) et le registre `epic-104-choix-autonomes.md`, (c) le code
   réel du worktree (chaque affirmation de la fiche sur le code se vérifie au `grep -nF`, ligne citée), (d) les fiches
   dont elle dépend (Epic 104 sœurs `104-*.md`, Epic 84 `84-*.md` et son registre, Epic 83 `83-3a-*.md`, Epic 88 `88-2-*.md`) : ce qu'elle en attend existe-t-il, sous ce nom et cette forme ? (e) le `CLAUDE.md`
   (P1–P8 si migration, i18n quatre locales, manuel, captures, API externe, audit, RBAC, multi-société, splitting,
   pattern batch).
   Cherche : AC non testables ou contradictoires, oublis, règles propres à un utilisateur (interdit : conception
   générique — méthodes, périodicités, convenu et reçu), erreurs de droit ou de comptabilité (sens des écritures,
   débit/crédit, signes, arrondis), défauts de sécurité (RBAC, société), concurrence (verrou optimiste, ordre des
   verrous, transactions), un chemin d'écriture qui contournerait un gel, un refus là où la conception dit
   « signaler », un appariement qui créerait au lieu de proposer, DRY (le symétrique existe peut-être déjà), un
   inventaire de sites qui ne serait pas clos.
   Axes imposés de cette passe : Cohérence avec les fiches sœurs 104-1 à 104-7 (noms, routes, codes d'erreur, champs, qui écrit quoi : un champ ou une tâche écrits deux fois ou par personne) ; C-0-11 du registre (historique des comptabilisations annulées, vat_return_settlement_cancellations) à appliquer d'abord si la fiche en dépend ; signal de splitting déjà écrit dans la fiche (dérogation) : juge-le et, si un découpage s'impose, propose-le au rapport sans l'appliquer. Points propres : la migration doit créer aussi vat_return_settlement_cancellations (C-0-11) ; règle du delta (C-0-4) cas par cas ; sens débit/crédit de chaque ligne (dû et remboursement) ; arrondi 5 ct ; ordre des verrous de l'Epic 84 ; inventaire des chemins d'écriture.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent d'une
   remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<station>/kesh-gate-logs/epic-tva/epic-84b/tva4b-1-validate-p1.md` : findings, **liste des axes exercés et de ceux non
   exercés** (une passe qui ne la donne pas ne compte pas).
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple et dans le périmètre)
   dans la fiche ; après chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une
   question produit va dans la section des choix de la fiche (tranche comme le dirait la conception). Une incohérence
   d'une **autre** fiche ou du fichier d'epic se signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P1 » : décompte C/H/M/L, modèle (« passe complète (P1), modèle B », sans nom
   de modèle), ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe rend 0 finding
   au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Versionne ce prompt dans
   `_bmad-output/implementation-artifacts/tva4b-1-validation-prompt-p1.md` en remplaçant le préfixe de station des
   chemins par `<station>` (aucun chemin absolu de station dans un fichier versionné). Commit :
   `docs(104-1) : validation P1 (refs #397)` (la fiche et le prompt seulement, chemins exacts ; si
   `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push.

Quand tout est fini, écris ton rapport final court dans `<station>/kesh-gate-logs/epic-tva/epic-84b/done/tva4b-1-validate-p1.md` (en dernier) :
décompte C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de
splitting éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final, SHA du commit. Rends-le
aussi, court.
