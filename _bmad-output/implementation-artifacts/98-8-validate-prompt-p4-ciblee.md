# 98-8 — validation de la fiche, P4 (passe ciblée, Sonnet, contexte frais)

Passe **ciblée** : une seule lentille, sur le seul commit `60fa830db` (remédiation de la P3, Opus, 0/0/1/3). Lis `CLAUDE.md` § Review Iteration Rule (« La passe ciblée »). Worktree : `/home/gcorbaz/devel/kesh-98-8`, branche `story/98-8-solde-epic-100`. Fiche : `_bmad-output/implementation-artifacts/98-8-solde-dette-epic.md`. Rapport P3 : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/validation-P3.md` (à lire après ta propre lecture du diff).

LECTURE SEULE : n'écris que ton rapport ; ni commit, push, compilation, test, `cargo`, `npm`, Playwright, docker, `scripts/prepare-release.sh`, script mutant, ni `gh` qui écrit.

## Lentille : le mécanisme de retour du focus après un tri (C-4, AC1-bis, T1, § Tests, § Angles morts)

`git show 60fa830db`, puis confronte chaque phrase changée au code réel de `frontend/src/routes/(app)/invoices/due-dates/+page.svelte` (`load()`, `loadSeq`, le `finally`, l'`$effect` qui relit la liste, `toggleSort`, `syncUrl`) et de `frontend/src/lib/components/ui/table-sort-head.svelte` :
- le focus revient-il au bon bouton après un tri réussi, et jamais après un filtre, une pagination, un règlement, une lecture supplantée ou échouée ? Cherche un chemin où la mémoire `sortFocusCol` survit à tort (deux tris rapides, tri puis navigation, tri qui ne change rien et ne relance pas l'effet, montage initial) ;
- l'`$effect` réécrit relit-il bien les mêmes dépendances qu'avant, sans lecture en double ni boucle ? `sortFocusCol` en `let` non réactif ne casse-t-il rien ?
- les tests et mutations annoncés rougiraient-ils réellement sans le code qu'ils gardent ?
- décomptes : `sitesTotal` 4337 → 4343 et `CLES_RELEVEES` 534 recomptés depuis les sites et clés que la fiche prévoit ; `common-loading` existe-t-il aux quatre locales ?
- plus aucune phrase (hors Change Log historique) ne parle d'un tableau gardé pendant la relecture.

Déclare les axes exercés et non exercés. Classe CRITICAL / HIGH / MEDIUM / LOW avec ligne de la fiche et extrait de code. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/98-8/validation-P4.md` ; réponse finale : le bilan en dix lignes.
