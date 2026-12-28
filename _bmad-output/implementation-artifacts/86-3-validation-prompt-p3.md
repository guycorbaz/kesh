Tu es la passe **P3 ciblée** de validation de la story **86-3** de l'Epic 86 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la passe P2** (dernier commit « validation P2 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/86-3-saisie-tdfn-parts-activites.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/86-3-saisie-tdfn-parts-activites.md`),
rapport `<journal>/epic-86/86-3-validate-p2.md`.

Lis d'abord en entier `<journal>/epic-86/consignes-communes.md`. Worktree : `<worktree-e86-epic>`.
Fiche : `_bmad-output/implementation-artifacts/86-3-saisie-tdfn-parts-activites.md`.

Mission :
1. Pour chaque remédiation de la P2 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches dont elle dépend (86-1-activites-taux-nets-serveur.md, 86-1a-activites-taux-nets-domaine.md, 86-1b-activites-taux-nets-routes.md, 86-2-activites-taux-nets-ecran.md, 86-4-documents-tdfn.md, 86-4a-documents-tdfn-serveur.md, 86-4b-documents-tdfn-ecran.md, 86-5a-formulaire-tdfn-serveur.md, 86-5b-formulaire-tdfn-ecran.md, 86-6-taux-forfaitaires.md, 86-7-ecriture-decompte-tdfn.md, 86-8-transitions-methode.md), testable, conforme au droit
   et à la conception ? A-t-elle introduit un défaut ? Grepe la **valeur** de chaque symptôme corrigé dans toute la
   fiche pour trouver les copies restantes.
   Axes imposés de cette passe : C-0-18 (fin de la cascade : deux temps stricts, chacun avec sa revue complète) ; C-0-19 (parts au seul /shares) ; sortie de 86-6 (renvois)
   Lis aussi `<journal>/epic-86/reprises-croisees.md` et applique (dans la fiche) ce qui vise la 86-3 et n'y est pas encore.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent
   d'une remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<journal>/epic-86/86-3-validate-p3.md` : findings, **liste des axes exercés et de ceux non
   exercés**.
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple) dans la fiche ; après
   chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une question produit va dans la
   section des choix de la fiche (`C-3-<n>`, `Q-3-<n>`, numéros neufs). Une incohérence d'une **autre** fiche se
   signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P3 (ciblée sur la P2) » : décompte C/H/M/L, mode (« passe complète » ou « passe
   ciblée »), sans nom de modèle, ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe
   rend 0 finding au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon
   laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Copie ce prompt, chemins de station retirés (aucun `/home/…`),
   dans `_bmad-output/implementation-artifacts/86-3-validation-prompt-p3.md`. Commit :
   `docs(86-3) : validation P3 ciblée` (la fiche et ce prompt, chemins exacts : `git add <chemins> && git commit -m "…" -- <chemins>` ;
   si `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push. Lentille de validation : aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans `<journal>/epic-86/done/86-3-validate-p3.md` (en dernier) : décompte
C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de splitting
éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final de la fiche, SHA du commit.
Rends-le aussi.
