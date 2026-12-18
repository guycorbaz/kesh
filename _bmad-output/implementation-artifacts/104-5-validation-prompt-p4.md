Tu es la passe **P4** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**104-5** de l'Epic 104 de Kesh (« Comptabiliser et payer le décompte de TVA », #397). Contexte frais : tu ne connais pas les passes précédentes, sauf par le Change Log de la fiche
et leurs rapports. Mode : **passe ciblée (P4), modèle B**.

Lis d'abord en entier `<station>/kesh-gate-logs/epic-tva/epic-84b/consignes-communes.md` et respecte-le à la lettre (aucune compilation, aucun test, aucun
script ; écriture seulement dans le worktree et sous `<station>/kesh-gate-logs/epic-tva/epic-84b/`).

Worktree : `<station>/kesh-wt/e84b-epic`. Fiche : `_bmad-output/implementation-artifacts/tva4b-5-ecran-comptabiliser-payer.md`.

Mission :
1. Une seule lentille : **la remédiation de la P3** (dernier commit « validation P3 » de la fiche :
   `git log --oneline -- _bmad-output/implementation-artifacts/tva4b-5-ecran-comptabiliser-payer.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/tva4b-5-ecran-comptabiliser-payer.md`),
   rapport `<station>/kesh-gate-logs/epic-tva/epic-84b/tva4b-5-validate-p3.md`. Pour chaque remédiation : est-elle juste au code (grep -nF, ligne citée),
   cohérente avec le reste de la fiche, le fichier d'epic, le registre et les fiches dont elle dépend, testable ?
   A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies
   restantes. Points particuliers : Remédiation de la P3 (C-5-14 propagé aux AC-4, AC-9, AC-11 ; notice VAT_PAYMENT_NO_PORTAL_PDF par son message servi) ; reprises : nothing_due (104-3 C-3-19), refus de forme 400 VALIDATION_ERROR (104-1 C-1-17), PROPOSAL_CHANGED quand une date devient proposable ; règle d'interface : le formulaire de comptabilisation (date, compte d'arrondi, aperçu) et celui du paiement (référence, montant, sens) — panneau de la page s'il a quatre champs ou plus ; taux en « 8,1 % ».
   **Toujours** : (a) applique d'abord, dans ta remédiation, les entrées de `<station>/kesh-gate-logs/epic-tva/epic-84b/reprises-croisees.md` qui concernent cette fiche (et vérifie celles déjà appliquées) ; (b) décisions du mainteneur du 2026-12-10 (consignes communes, fin) : taux en « 8,1 % » en français, et règle d'interface (formulaire de quatre champs ou plus dans un panneau de la page, fiche à historique en page entière, fenêtre de création rapide réduite aux champs indispensables) — pour une fiche d'écran, chaque formulaire et dialogue s'y conforme.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent d'une
   remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<station>/kesh-gate-logs/epic-tva/epic-84b/tva4b-5-validate-p4.md` : findings, **liste des axes exercés et de ceux non
   exercés** (une passe qui ne la donne pas ne compte pas).
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple et dans le périmètre)
   dans la fiche ; après chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une
   question produit va dans la section des choix de la fiche (tranche comme le dirait la conception). Une incohérence
   d'une **autre** fiche ou du fichier d'epic se signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P4 » : décompte C/H/M/L, modèle (« passe ciblée (P4), modèle B », sans nom
   de modèle), ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe rend 0 finding
   au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Versionne ce prompt dans
   `_bmad-output/implementation-artifacts/tva4b-5-validation-prompt-p4.md` en remplaçant le préfixe de station des
   chemins par `<station>` (aucun chemin absolu de station dans un fichier versionné). Commit :
   `docs(104-5) : validation P4 ciblée (refs #397)` (la fiche et le prompt seulement, chemins exacts ; si
   `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push.

Quand tout est fini, écris ton rapport final court dans `<station>/kesh-gate-logs/epic-tva/epic-84b/done/tva4b-5-validate-p4.md` (en dernier) :
décompte C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de
splitting éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final, SHA du commit. Rends-le
aussi, court.
