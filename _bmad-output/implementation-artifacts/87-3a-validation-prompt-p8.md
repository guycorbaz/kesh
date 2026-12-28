Tu es la passe **P8** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**87-3a** de l'Epic 87 de Kesh (« Contre-prestations reçues, périodes et acomptes », TVA-7). Contexte frais : tu ne connais pas les passes précédentes, sauf par le Change Log de la fiche
et leurs rapports. Mode : **passe ciblée (P8), modèle A**.

Lis d'abord en entier `<station>/kesh-gate-logs/epic-tva/epic-87/consignes-communes.md` et respecte-le à la lettre (aucune compilation, aucun test, aucun
script ; écriture seulement dans le worktree et sous `<station>/kesh-gate-logs/epic-tva/epic-87/`).

Worktree : `<station>/kesh-wt/e87-epic`. Fiche : `_bmad-output/implementation-artifacts/87-3a-transition-concordance-differes-serveur.md`.

Mission :
1. Une seule lentille : **la remédiation de la P7** (dernier commit « validation P7 » de la fiche :
   `git log --oneline -- _bmad-output/implementation-artifacts/87-3a-transition-concordance-differes-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/87-3a-transition-concordance-differes-serveur.md`),
   rapport `<station>/kesh-gate-logs/epic-tva/epic-87/87-3a-validate-p7.md`. Pour chaque remédiation : est-elle juste au code (grep -nF, ligne citée),
   cohérente avec le reste de la fiche, le fichier d'epic, le registre et les fiches dont elle dépend, testable ?
   A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies
   restantes. Points particuliers : Remédiation de la P7 : forme_canonique(&Proposition, sens, date, comptes exigés) écrivant seulement les comptes de comptes_requis (AC-4, test), blockers fiscal_year_unavailable / period_filed seulement si la proposition porte une pièce (C-3a-17), ordre des refus de l'étape 2, find_open_covering_date puis FiscalYearInvalid, tests des refus POST. DERNIÈRE PASSE PERMISE (8) : si un MEDIUM reste, remédie au plus juste et écris au Change Log que le recontrôle se fera à l'étape 0 du développement, ligne lue citée.
   **Toujours** : (a) applique d'abord, dans ta remédiation, les entrées de `<station>/kesh-gate-logs/epic-tva/epic-87/reprises-croisees.md` qui concernent cette fiche (et vérifie celles déjà appliquées) ; (b) décisions du mainteneur du 2026-12-10 (consignes communes, fin) : taux en « 8,1 % » en français, et règle d'interface (formulaire de quatre champs ou plus dans un panneau de la page, fiche à historique en page entière, fenêtre de création rapide réduite aux champs indispensables) — pour une fiche d'écran, chaque formulaire et dialogue s'y conforme.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent d'une
   remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<station>/kesh-gate-logs/epic-tva/epic-87/87-3a-validate-p8.md` : findings, **liste des axes exercés et de ceux non
   exercés** (une passe qui ne la donne pas ne compte pas).
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple et dans le périmètre)
   dans la fiche ; après chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une
   question produit va dans la section des choix de la fiche (tranche comme le dirait la conception). Une incohérence
   d'une **autre** fiche ou du fichier d'epic se signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P8 » : décompte C/H/M/L, modèle (« passe ciblée (P8), modèle A », sans nom
   de modèle), ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe rend 0 finding
   au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Versionne ce prompt dans
   `_bmad-output/implementation-artifacts/87-3a-validation-prompt-p8.md` en remplaçant le préfixe de station des
   chemins par `<station>` (aucun chemin absolu de station dans un fichier versionné). Commit :
   `docs(87-3a) : validation P8 ciblée` (la fiche et le prompt seulement, chemins exacts ; si
   `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push.

Quand tout est fini, écris ton rapport final court dans `<station>/kesh-gate-logs/epic-tva/epic-87/done/87-3a-validate-p8.md` (en dernier) :
décompte C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de
splitting éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final, SHA du commit. Rends-le
aussi, court.
