# 98-6 — validation de la fiche, P6 ciblée (Sonnet, contexte frais)

Story 98-6 de Kesh (champ de date au format suisse, #1978). Worktree `/home/gcorbaz/devel/kesh-98-6`. Lis `CLAUDE.md` § Review Iteration Rule, puis la fiche `_bmad-output/implementation-artifacts/98-6-champ-de-date-suisse.md` (C-9, AC6, T5, angles morts, table du manuel, dernière entrée du Change Log).

**Le seul commit à relire est `1adcf50bf`** (remédiation de la P5 : texte seul, cas rare écrit en angle mort et au manuel sans code (règle des cas rares de Guy du 2026-12-04), M21 et « Réinitialiser » réécrits) ; diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/diff-rem-P5-1adcf50bf.diff` ; rapports de la P4 et de la P5 : `validation-P4.md`, `validation-P5-ciblee.md` dans le même dossier, à lire APRÈS le diff.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Lentille unique : la garde de `load()` tient tous les chemins, et rien n'est né du correctif

Décision de Guy qui ne se rouvre pas : la liste des Factures ne se relance pas tant qu'un des deux champs de date est illisible. Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. Appelants de `load()` dans `frontend/src/routes/(app)/invoices/+page.svelte` : `grep -n "load()"` ; chacun passe-t-il par la garde placée en tête de `load()` ; un chemin relance-t-il la liste sans `load()` (appel direct de `listInvoices`, `invalidate`, navigation) ?
2. La garde : `loading = false` puis sortie ; pas d'effet de bord sur `loadSeq`, `dateRangeError`, `offset` ; `syncUrl()` appelé seulement si les deux champs sont lisibles : l'adresse reste-t-elle cohérente quand le champ redevient lisible ?
3. Tests et mutations M20, M21 : chacun rougirait-il sans le code qu'il garde ?
4. Table du manuel de la fiche : gel du tri, de la page, de la recherche et de l'adresse écrit ; aucune promesse ni numéro d'issue.
5. Chemin `crates/kesh-api/src/services/factures.rs` exact.

Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-6/validation-P6-ciblee.md`. Réponse finale : le bilan en cinq lignes.
