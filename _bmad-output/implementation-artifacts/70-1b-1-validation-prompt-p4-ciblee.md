# 70-1b-1 — validation P4, passe CIBLÉE (Haiku), contexte frais

Lis /home/gcorbaz/devel/kesh/CLAUDE.md § « La passe ciblée » et « Haiku-specific guardrails ».
Lecture seule : aucun fichier écrit hors du rapport, ni `git commit`, ni `scripts/prepare-release.sh`,
ni script mutant, ni `gh` en écriture.

Objet : le SEUL commit de la remédiation P3, d04abbc8b, diff aplati dans
`/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/diff-p4-ciblee.patch` ; fiche complète :
`/home/gcorbaz/devel/kesh-70-1b-1/_bmad-output/implementation-artifacts/70-1b-1-fiche-article-prix-dates.md`.
Rapport P3 : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/validation-p3.md`.

Lentille unique : le verrou de fermeture des dialogues « Modifier » et « Prix » pendant l'envoi.
- Le patron prescrit correspond-il au code de référence (`frontend/src/lib/features/**/DeleteBankImportAction.svelte` l. 122-133, `WriteOffDialog`) : `bind:open`, `escapeKeydownBehavior`, `interactOutsideBehavior`, `showCloseButton`, « Annuler » désactivé ?
- Le reste de la fiche (AC, mutations MU, tests, manuel, angle mort) est-il cohérent avec ce patron, sans reste de l'ancien mécanisme `onOpenChange` hors explication et Change Log passé ?
- Les corrections L1 à L5 de P3 sont-elles justes, et le Change Log passé intact ?
Tout CRITICAL/HIGH qui affirme une absence se prouve par `grep -nF`.

Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e70/70-1b-1/validation-p4-ciblee.md` — findings classés, preuves
(ligne lue), axes exercés et non exercés, décompte.
