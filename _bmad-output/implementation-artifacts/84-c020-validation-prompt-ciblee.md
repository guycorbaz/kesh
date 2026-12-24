# Validation ciblée C-0-20 — prompt de la passe (Epic 84)

Prompt versionné de la passe ciblée qui valide la remédiation de l'orchestrateur `84f267a90` (« C-0-20 propagée
aux fiches 84-3a, 84-3b et 84-5 »). Chemins relatifs au dépôt ; les journaux de la passe vivent hors dépôt, sous
le répertoire de journaux de l'epic (`consignes-communes.md`).

---

Tu es une passe **ciblée** de validation de l'Epic 84 de Kesh. Contexte frais. Une seule lentille : **la remédiation
de l'orchestrateur `84f267a90`** (« C-0-20 propagée aux fiches 84-3a, 84-3b et 84-5 ») — une remédiation de
l'orchestrateur n'a aucun privilège de justesse.

Lis d'abord en entier `<répertoire des journaux>/consignes-communes.md`. Worktree : `<worktree epic 84>` (branche
`epic/tva-4-depots`, 84-3a y est fusionnée). Décision à appliquer : **C-0-20** dans
`_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (grep `C-0-20`), et sa forme livrée
**C-3a-27** (`reason: { code: "settings_changed" }`, `acknowledgeable: false`). Code livré de référence :
`crates/kesh-api/src/services/depots_tva.rs` (grep `settings_changed`, `acknowledgeable`), clé
`error-vat-return-stale-settings-changed` dans `crates/kesh-i18n/locales/fr-CH/messages.ftl`.

Mission :
1. `git show 84f267a90`. Pour chaque amendement des fiches `84-3b-depot-ecran.md`, `84-5-concordance-annuelle.md` et
   `84-3a-depot-serveur.md` : juste contre C-0-20 et le code livré (ligne citée, `grep -nF`) ? Cohérent avec le reste
   de la fiche ? Testable ? Grepe la VALEUR des formules périmées (`toujours accusable`, `toujours possible`,
   `toujours \`true\``, `même case, même bouton`, `acknowledgeable: true`, `n'est pas lu`, `accusable` près de
   `settingsChanged`) dans les trois fiches **et** dans `84-4a-rectificatif-serveur.md` et
   `84-4b-rectificatif-ecran.md` : toute copie restante hors historique daté (Change Log, annotations « réécrit à… »)
   est un finding. La phrase de l'écran proposée dans 84-3b doit être compatible avec la clé livrée par 84-3a.
2. Classe CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport :
   `<répertoire des journaux>/84-c020-cible.md`, avec axes exercés et non exercés.
3. Remédie dans ces cinq fiches seulement (amendements marqués « amendé par C-0-20 », pas de réécriture d'historique).
   Change Log de chaque fiche touchée : « Validation ciblée C-0-20 », décompte, « passe ciblée, modèle C ». Ne change
   aucun statut.
4. Versionne ce prompt dans `_bmad-output/implementation-artifacts/84-c020-validation-prompt-ciblee.md` sans préfixe
   de station (aucun chemin absolu de poste). Commit : `docs(epic-84) : validation ciblée C-0-20` (chemins exacts ; si
   `index.lock`, attends 10 s). Aucune ligne d'attribution, aucun push. Aucune compilation, aucun test, aucun script du
   dépôt, aucun `gh`.

Quand tout est fini, écris ton rapport final court dans `<répertoire des journaux>/done/84-c020-cible.md` (en dernier)
: décompte, une ligne par MEDIUM+, SHA. Rends-le aussi.
