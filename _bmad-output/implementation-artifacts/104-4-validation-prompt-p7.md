Tu es la passe **P7** de validation (`bmad-create-story validate`, revue adversariale de fiche) de la story
**104-4** de l'Epic 104 de Kesh (« Comptabiliser et payer le décompte de TVA », #397). Contexte frais : tu ne connais pas les passes précédentes, sauf par le Change Log de la fiche
et leurs rapports. Mode : **passe ciblée (P7), modèle C**.

Lis d'abord en entier `<station>/claude/kesh-gate-logs/epic-tva/epic-84b/consignes-communes.md` et respecte-le à la lettre (aucune compilation, aucun test, aucun
script ; écriture seulement dans le worktree et sous `<station>/claude/kesh-gate-logs/epic-tva/epic-84b/`).

Worktree : `<station>/claude/kesh-wt/e84b-epic`. Fiche : `_bmad-output/implementation-artifacts/tva4b-4-paiement-rapprochement-serveur.md`.

Mission :
1. Une seule lentille : **la remédiation de la P6** (dernier commit « validation P6 » de la fiche :
   `git log --oneline -- _bmad-output/implementation-artifacts/tva4b-4-paiement-rapprochement-serveur.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/tva4b-4-paiement-rapprochement-serveur.md`),
   rapport `<station>/claude/kesh-gate-logs/epic-tva/epic-84b/tva4b-4-validate-p6.md`. Pour chaque remédiation : est-elle juste au code (grep -nF, ligne citée),
   cohérente avec le reste de la fiche, le fichier d'epic, le registre et les fiches dont elle dépend, testable ?
   A-t-elle introduit un défaut ? Grepe la VALEUR de chaque symptôme corrigé dans la fiche pour trouver les copies
   restantes. Points particuliers : Reprise appliquée en P6 sans relecture : clés des traces vat_return.paid (AC-11) et vat_return.payment_cancelled (AC-14) en snake_case (C-4-19, arbitrage C-0-19 du registre), vatLiabilityTarget de reconciliation.cancelled gardé en camelCase comme les autres clés de cette trace (reconciliation_cancel.rs:1041-1050) — vérifie au code, cohérence avec tests et mutations ; LOW de la P6 (M16, précondition de verrouiller_exercices_du_paiement, périmètre de T-30).
   **Toujours** : (a) applique d'abord, dans ta remédiation, les entrées de `<station>/claude/kesh-gate-logs/epic-tva/epic-84b/reprises-croisees.md` qui concernent cette fiche (et vérifie celles déjà appliquées) ; (b) décisions du mainteneur du 2026-12-10 (consignes communes, fin) : taux en « 8,1 % » en français, et règle d'interface (formulaire de quatre champs ou plus dans un panneau de la page, fiche à historique en page entière, fenêtre de création rapide réduite aux champs indispensables) — pour une fiche d'écran, chaque formulaire et dialogue s'y conforme.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent d'une
   remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<station>/claude/kesh-gate-logs/epic-tva/epic-84b/tva4b-4-validate-p7.md` : findings, **liste des axes exercés et de ceux non
   exercés** (une passe qui ne la donne pas ne compte pas).
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple et dans le périmètre)
   dans la fiche ; après chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une
   question produit va dans la section des choix de la fiche (tranche comme le dirait la conception). Une incohérence
   d'une **autre** fiche ou du fichier d'epic se signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P7 » : décompte C/H/M/L, modèle (« passe ciblée (P7), modèle C », sans nom
   de modèle), ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe rend 0 finding
   au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Versionne ce prompt dans
   `_bmad-output/implementation-artifacts/tva4b-4-validation-prompt-p7.md` en remplaçant le préfixe de station des
   chemins par `<station>` (aucun chemin absolu de station dans un fichier versionné). Commit :
   `docs(104-4) : validation P7 ciblée (refs #397)` (la fiche et le prompt seulement, chemins exacts ; si
   `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push.

Quand tout est fini, écris ton rapport final court dans `<station>/claude/kesh-gate-logs/epic-tva/epic-84b/done/tva4b-4-validate-p7.md` (en dernier) :
décompte C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de
splitting éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final, SHA du commit. Rends-le
aussi, court.
