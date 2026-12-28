Tu es la passe **P1** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**87-3a** de l'Epic 87 de Kesh (« Contre-prestations reçues, périodes et acomptes », TVA-7). Contexte frais : tu ne connais pas les passes précédentes, sauf par le Change Log de la fiche
et leurs rapports. Mode : **passe complète (P1), modèle B**.

Lis d'abord en entier `<station>/kesh-gate-logs/epic-tva/epic-87/consignes-communes.md` et respecte-le à la lettre (aucune compilation, aucun test, aucun
script ; écriture seulement dans le worktree et sous `<station>/kesh-gate-logs/epic-tva/epic-87/`).

Worktree : `<station>/kesh-wt/e87-epic`. Fiche : `_bmad-output/implementation-artifacts/87-3a-transition-concordance-differes-serveur.md`.

Mission :
1. Revue adversariale de la fiche contre (a) la conception et ses annexes
   (`<station>/kesh-gate-logs/epic-tva/conception-finale.md` : § 0, **§ 1.5**, § 1.3, § 1.6, § 2.1-2.3, § 3.1-3.3, § 6.3, § 9, § 11 (risque 6), § 12 « TVA-7 », l'addendum ; `droit-tva.md` § 2, § 3.2, § 5, § 6, § 7), (b) le fichier d'epic
   `_bmad-output/planning-artifacts/epic-87-recu-periodes-acomptes.md` (noms partagés, interfaces) et le registre `epic-87-choix-autonomes.md`, (c) le code
   réel du worktree (chaque affirmation de la fiche sur le code se vérifie au `grep -nF`, ligne citée), (d) les fiches
   dont elle dépend (Epic 87 sœurs `87-*.md` ; Epics 81 à 84 sur la branche ; Epic 85 sur `epic/tva-5-documents` et Epic TVA-4b dans `<station>/kesh-wt/e84b-epic` s'ils existent — lecture seule) : ce qu'elle en attend existe-t-il, sous ce nom et cette forme ? (e) le `CLAUDE.md`
   (P1–P8 si migration, i18n quatre locales, manuel, captures, API externe, audit, RBAC, multi-société, splitting,
   pattern batch).
   Cherche : AC non testables ou contradictoires, oublis, règles propres à un utilisateur (interdit : conception
   générique — méthodes, périodicités, convenu et reçu), erreurs de droit ou de comptabilité (sens des écritures,
   débit/crédit, signes, arrondis), défauts de sécurité (RBAC, société), concurrence (verrou optimiste, ordre des
   verrous, transactions), un chemin d'écriture qui contournerait un gel, un refus là où la conception dit
   « signaler », un appariement qui créerait au lieu de proposer, DRY (le symétrique existe peut-être déjà), un
   inventaire de sites qui ne serait pas clos.
   Axes imposés de cette passe : Cohérence avec les fiches sœurs 87-* (noms, routes, codes, qui écrit quoi) et avec le registre (C-0-10 : 87-3a lève ConsiderationNotServed du formulaire, du XML et du dépôt ; C-0-11 : numéros de l'Epic 85 ; C-0-12 : échéance de paiement de tva4b-3 ; C-0-13) ; fiches TVA-4b dans <station>/kesh-wt/e84b-epic et Epic 85 dans <station>/kesh-wt/e85-epic, lecture seule. Points propres : C-0-10 à appliquer s'il ne l'est pas (levée de ConsiderationNotServed, formOfReporting = 2 au XML, dépôt, restriction de TRANSITION_ENTRIES_NOT_PROPOSED) ; sens exact de l'art. 106 OTVA dans les deux sens, test chiffré sans double imposition ; Q-3a-1 (chiffre 235 ?) ; dérogation de splitting (découpage i/ii proposé : l'epic est à la borne de dix stories, C-0-13 — juge si la story reste tenable avec C-0-10).
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent d'une
   remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<station>/kesh-gate-logs/epic-tva/epic-87/87-3a-validate-p1.md` : findings, **liste des axes exercés et de ceux non
   exercés** (une passe qui ne la donne pas ne compte pas).
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple et dans le périmètre)
   dans la fiche ; après chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une
   question produit va dans la section des choix de la fiche (tranche comme le dirait la conception). Une incohérence
   d'une **autre** fiche ou du fichier d'epic se signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P1 » : décompte C/H/M/L, modèle (« passe complète (P1), modèle B », sans nom
   de modèle), ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe rend 0 finding
   au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Versionne ce prompt dans
   `_bmad-output/implementation-artifacts/87-3a-validation-prompt-p1.md` en remplaçant le préfixe de station des
   chemins par `<station>` (aucun chemin absolu de station dans un fichier versionné). Commit :
   `docs(87-3a) : validation P1` (la fiche et le prompt seulement, chemins exacts ; si
   `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push.

Quand tout est fini, écris ton rapport final court dans `<station>/kesh-gate-logs/epic-tva/epic-87/done/87-3a-validate-p1.md` (en dernier) :
décompte C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de
splitting éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final, SHA du commit. Rends-le
aussi, court.
