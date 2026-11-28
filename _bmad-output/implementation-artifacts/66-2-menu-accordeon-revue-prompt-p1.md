# Revue de code P1 de la story 66-2 (menu latéral en accordéon, #852, #959) — prompt

Tu fais la **passe P1 de revue de code** de la story 66-2, dans le worktree `/home/gcorbaz/devel/kesh-66-2`, branche
`story/66-2-menu-accordeon` (workflow `bmad-code-review` : `.claude/skills/bmad-code-review/`, ses couches Blind Hunter,
Edge Case Hunter et Acceptance Auditor). Contexte frais : tu n'as pas écrit ce code. Lis `CLAUDE.md`,
`docs/agents-orchestration.md` § 6, la fiche `_bmad-output/implementation-artifacts/66-2-menu-accordeon.md` (Décisions du
Project Lead : boutons et non `<details>`, Quotidien seul au premier affichage, choix (a) hors de tout groupe), et le diff
`git diff v0.20.1...story/66-2-menu-accordeon -- frontend docs` (le code est au commit `3bcc84795`, le manuel à `ecfd6b5dc`).

## Interdits

Lecture seule : tu n'écris **que** ton rapport. Aucune modification du dépôt, aucun commit, aucun push, aucune commande `gh`
qui écrit, aucun `scripts/prepare-release.sh` ni script mutant, aucun build, test, `npm`, `cargo`, `docker`. Les captures se
lisent (outil de lecture d'image) dans `/home/gcorbaz/devel/kesh-gate-logs/e66/66-2/captures/`.

## Axes (tous à exercer, et à déclarer exercés ou non)

1. **Conformité à la fiche** : chaque AC, chaque D, chaque décision du Project Lead ; mutations M1 à M13 (M8 supprimée) et leurs journaux (`mutations/`) : chaque test cité rougirait-il vraiment ?
2. **Comportement** : un seul groupe ouvert, défaut, refermeture, `choice` / `touched`, `$derived(page.url.pathname)`, oubli au changement de chemin, changement de query seul, ancien format mémorisé et ses clés laissées intactes, stockage qui lève.
3. **Accessibilité** : bouton `aria-expanded` / `aria-controls`, liste `hidden`, clavier (Entrée, Espace, tabulation), liens d'un groupe fermé non atteignables, anneau de focus, axe-core.
4. **Tests** : vrais par construction ? sélecteurs traduits (KF-043) ? compteur de `setItem` filtré sur `kesh:sidebar:` ? specs E2E reprises (`sidebar-navigation`, `company-name-header`, `users`, `audit-log`, `bank-accounts-crud`, `mcp-server`, `onboarding-fin`…) : inventaire des sites non résolus.
5. **Manuel** : `docs/manual/` contre le code, **PDF compris**, aplati avant de greper (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) — le PDF n'est pas régénéré dans la story, dis seulement ce qu'il devra dire.
6. **Recette visuelle** : les six captures montrent-elles chaque état touché ? manque-t-il un état ?
7. **Qualité** : DRY, doc-comments, i18n (aucun libellé en dur), CSS.

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/e66/66-2/66-2-revue-p1.md` : findings numérotés avec sévérité (CRITICAL, HIGH, MEDIUM,
LOW), chacun avec sa preuve (`grep -nF` copié ou extrait cité) et le correctif proposé ; décompte ; axes exercés et non
exercés. Réponds par le décompte et les findings au-dessus de LOW, en une ligne chacun.
