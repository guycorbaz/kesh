# 100-1 — revue de code P3 ciblée (Haiku, contexte frais)

Story 100-1 de Kesh (plan comptable imprimable, #2056). Worktree `/home/gcorbaz/devel/kesh-100-1`. Lis `CLAUDE.md` § Review Iteration Rule, puis la fiche `_bmad-output/implementation-artifacts/100-1-plan-comptable-imprimable.md` (Change Log, dernière entrée, et § Angles morts).

**Le seul commit à relire est `e62e3ff78`** (remédiation des six LOW de la P2) ; diff aplati : `/home/gcorbaz/devel/kesh-gate-logs/e100/100-1/diff-rem-P2-e62e3ff78.diff` ; rapport de la P2 : `review-P2.md` dans le même dossier, à lire APRÈS le diff.

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall/kill par motif.

## Lentille unique : chaque correction du lot est juste et ne casse rien

Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ :
1. `+page.svelte` : `flex-wrap` sur `account-print-group` ; rien d'autre ne change.
2. `plan-parite.json` : la suite attendue (écrite à la main) est l'ordre d'arbre exact (frères par numéro) de l'entrée non triée ; le test côté Rust et côté écran lit bien ce fichier.
3. `accounts-export.spec.ts` : l'assertion retirée ne laisse pas le test sans preuve (il vérifie encore `%PDF-` et le contenu).
4. Fiche : l'angle mort L1 (une classe suivie d'un seul titre de groupe peut finir une page) est exact au code de `crates/kesh-report/src/pdf/plan.rs` (`ensure_space_for_rows`) ; le manuel (`docs/manual/fr/`) ne promet rien de contraire pour le plan (`grep -rnF "seul en bas" docs/manual/fr`).
5. Captures `/home/gcorbaz/devel/kesh-gate-logs/e100/100-1/captures/` : `R2-plan-tableur.png` montre le CSV de la route (5 colonnes, accents) ; `R2-1280.png`.

Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; bilan chiffré en tête. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/100-1/review-P3-ciblee.md`. Réponse finale : le bilan en cinq lignes.
