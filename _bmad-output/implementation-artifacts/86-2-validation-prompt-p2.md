Tu es la passe **P2 ciblée** de validation de la story **86-2** de l'Epic 86 de Kesh. Contexte frais. Une seule
lentille : **la remédiation de la passe P1** (dernier commit « validation P1 » de la fiche :
`git log --oneline -- _bmad-output/implementation-artifacts/86-2-activites-taux-nets-ecran.md` puis `git show <sha> -- _bmad-output/implementation-artifacts/86-2-activites-taux-nets-ecran.md`),
rapport `<journaux de l'epic>/86-2-validate-p1.md`.

Lis d'abord en entier `<journaux de l'epic>/consignes-communes.md`. Worktree : `<worktree de l'epic>`.
Fiche : `_bmad-output/implementation-artifacts/86-2-activites-taux-nets-ecran.md`.

Mission :
1. Pour chaque remédiation de la P1 : est-elle juste au code (`grep -nF`, ligne citée), cohérente avec le reste de la
   fiche, avec le fichier d'epic, le registre et les fiches dont elle dépend (86-1-activites-taux-nets-serveur.md, 86-1a-activites-taux-nets-domaine.md, 86-1b-activites-taux-nets-routes.md, 86-3-saisie-tdfn-parts-activites.md, 86-4-documents-tdfn.md, 86-4a-documents-tdfn-serveur.md, 86-4b-documents-tdfn-ecran.md, 86-5a-formulaire-tdfn-serveur.md, 86-5a1-formulaire-xml-tdfn-serveur.md, 86-5a2-depot-tdfn-serveur.md, 86-5b-formulaire-tdfn-ecran.md, 86-6-taux-forfaitaires.md, 86-7-ecriture-decompte-tdfn.md, 86-8-transitions-methode.md), testable, conforme au droit
   et à la conception ? A-t-elle introduit un défaut ? Grepe la **valeur** de chaque symptôme corrigé dans toute la
   fiche pour trouver les copies restantes.
   Axes imposés de cette passe : décisions du mainteneur C-0-21 (taux « 8,1 % », virgule, formatage existant) et C-0-22 (règle d'interface du 10.12 : quatre champs ou plus → panneau de la page, fiche à historique → page entière, création rapide réduite) — classe chaque formulaire et dialogue de la fiche avec son nombre de champs et corrige ; alignement sur 86-1a/86-1b (codeProposal, POST …/codes atomique répondant 201 { codes, updatedCodes }, activityId seul) ; toutes les reprises croisées qui visent 86-2
   Lis aussi `<journaux de l'epic>/reprises-croisees.md` et applique (dans la fiche) ce qui vise la 86-2 et n'y est pas encore.
2. Classe chaque finding CRITICAL / HIGH / MEDIUM / LOW, avec sa preuve (ligne lue). Dis si tes MEDIUM+ viennent
   d'une remédiation d'une passe précédente (recyclage) ou de la fiche d'origine.
3. **Écris ton rapport** dans `<journaux de l'epic>/86-2-validate-p2.md` : findings, **liste des axes exercés et de ceux non
   exercés**.
4. **Remédie** toi-même tous les findings (MEDIUM et plus obligatoirement, LOW aussi si simple) dans la fiche ; après
   chaque patch, grepe la VALEUR du symptôme dans toute la fiche. Un choix nouveau ou une question produit va dans la
   section des choix de la fiche (`C-2-<n>`, `Q-2-<n>`, numéros neufs). Une incohérence d'une **autre** fiche se
   signale au rapport (section « À reprendre ailleurs »), sans l'éditer.
5. Ajoute au Change Log de la fiche une entrée « Validation P2 (ciblée sur la P1) » : décompte C/H/M/L, mode (« passe complète » ou « passe
   ciblée »), sans nom de modèle, ce qui a été remédié (ne réécris jamais l'entrée d'une passe passée). Si ta passe
   rend 0 finding au-dessus de LOW, passe le statut de la fiche à `ready-for-dev` dans la même entrée ; sinon
   laisse `drafted`.
6. N'écris pas au registre (l'orchestrateur reporte). Copie ce prompt, chemins de station retirés (aucun chemin de station),
   dans `_bmad-output/implementation-artifacts/86-2-validation-prompt-p2.md`. Commit :
   `docs(86-2) : validation P2 ciblée` (la fiche et ce prompt, chemins exacts : `git add <chemins> && git commit -m "…" -- <chemins>` ;
   si `index.lock`, attends 10 s et réessaie). Pas de Co-Authored-By. Aucun push. Lentille de validation : aucune
   compilation, aucun test, aucun script du dépôt.

Quand tout est fini, écris ton rapport final court dans `<journaux de l'epic>/done/86-2-validate-p2.md` (en dernier) : décompte
C/H/M/L **avant remédiation**, une ligne par finding MEDIUM+ (et s'il vient d'une remédiation), signal de splitting
éventuel, axes non exercés, ce que d'autres fiches doivent reprendre, statut final de la fiche, SHA du commit.
Rends-le aussi.
