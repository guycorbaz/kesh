# Validation ciblée C-0-20 (3) — prompt versionné

Passe **ciblée** de validation de l'Epic 84. Contexte frais. Une seule lentille : **la remédiation de l'orchestrateur `22f64e48b`** (passe ciblée (2) sur `c4e384c35`, qui a propagé C-0-20 aux fiches 84-3a, 84-3b et 84-5). Une remédiation de l'orchestrateur n'a aucun privilège de justesse.

Lire d'abord en entier `kesh-gate-logs/epic-tva/epic-84/consignes-communes.md`. Worktree : `kesh-wt/e84-epic` (branche `epic/tva-4-depots`). Décision à appliquer : **C-0-20** dans `_bmad-output/implementation-artifacts/epic-84-choix-autonomes.md` (grep `C-0-20`), et sa forme livrée **C-3a-27** (`reason: { code: "settings_changed" }`, `acknowledgeable: false`). Code livré de référence : `crates/kesh-api/src/services/depots_tva.rs` (grep `settings_changed`, `acknowledgeable`), clé `error-vat-return-stale-settings-changed` dans `crates/kesh-i18n/locales/fr-CH/messages.ftl`.

Mission :

1. `git show 22f64e48b`. Pour chaque amendement des fiches `84-3b-depot-ecran.md`, `84-5-concordance-annuelle.md` et `84-3a-depot-serveur.md` : juste contre C-0-20 et le code livré (ligne citée, `grep -nF`) ? Cohérent avec le reste de la fiche ? Testable ? Grepper la VALEUR des formules périmées (`toujours accusable`, `toujours possible`, `toujours \`true\``, `même case, même bouton`, `acknowledgeable: true`, `n'est pas lu`, `accusable` près de `settingsChanged`) dans les trois fiches **et** dans `84-4a-rectificatif-serveur.md` et `84-4b-rectificatif-ecran.md` : toute copie restante hors historique daté (Change Log, annotations « réécrit à… ») est un finding. La phrase de l'écran proposée dans 84-3b doit être compatible avec la clé livrée par 84-3a.
2. Classer CRITICAL/HIGH/MEDIUM/LOW, preuve à l'appui. Rapport : `kesh-gate-logs/epic-tva/epic-84/84-c020-cible3.md`, avec axes exercés et non exercés.
3. Remédier dans ces cinq fiches seulement (amendements marqués « amendé par C-0-20 », pas de réécriture d'historique). Change Log de chaque fiche touchée : « Validation ciblée C-0-20 (3) », décompte, « passe ciblée, modèle C ». Ne changer aucun statut.
4. Versionner ce prompt dans `_bmad-output/implementation-artifacts/84-c020-validation-prompt-ciblee-3.md` sans préfixe de station. Commit : `docs(epic-84) : validation ciblée C-0-20 (3)` (chemins exacts). Pas de Co-Authored-By, aucun push. Aucune compilation, aucun test, aucun script du dépôt, aucun `gh`.

Vérification de l'écran (ajoutée à la demande de l'orchestrateur) : le code frontend existant (`frontend/src/lib/features/`, `frontend/src/lib/shared/utils/api-client.ts`, `error-message.ts`) doit permettre d'afficher le `message` du corps d'erreur `VAT_RETURN_STALE`. Contrôle : `parseErrorResponse` reprend `body.error.message` dans `ApiError.message` et `body.error.details` dans `ApiError.details` ; `errorMessageOf` affiche ce `message` tel quel (règle 1).

Quand tout est fini, écrire le rapport final court dans `kesh-gate-logs/epic-tva/epic-84/done/84-c020-cible3.md` : décompte, une ligne par MEDIUM+, SHA.
