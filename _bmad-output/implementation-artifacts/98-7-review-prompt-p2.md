# 98-7 — prompt de la revue de code P2 (passe complète, Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/98-7-erreurs-qui-restent, issue #1893). Diff à relire : `git diff 36f47269caeb78de3cb456c80ab065b77463a1f8..f32e5bc9b` (base = départ de la story sur epic/100-socle-interface-suite ; ne relis pas ce qui vient d'ailleurs). Fiche : `_bmad-output/implementation-artifacts/98-7-erreurs-qui-restent.md` (lis-la en entier, Dev Agent Record compris). Lis d'abord `CLAUDE.md` (§ Qualité du code, § Review Iteration Rule, § Recette visuelle).

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni `npm`, ni `cargo`, ni Playwright, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

Décision de Guy du 2026-12-11 qui fait foi : Kesh ne promet pas le retour du focus après la fermeture d'un toast au clavier (variante simple).

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Conformité aux AC** : chaque AC de la fiche est réalisé par le code et prouvé par un test qui rougirait sans lui (mutations du Dev Agent Record : vérifie qu'elles portent sur le bon site).
2. **Correction** : `configurerToastErreur`, dédoublonnage par `id` actif (relance de la minuterie à `Infinity`), `important`/`aria-live`, `closeButton`, erreur d'archivage affichée dans le dialogue (C-6) ; cas limites : deux erreurs identiques, erreur pendant un dialogue, navigation pendant un toast ouvert, toast d'action de `notifyMissingFiscalYearOrFallback`.
3. **Tests** : vrais tests contre la vraie bibliothèque là où la fiche l'exige ; aucun test vrai par construction ; la garde T7 (`toast-erreur-enveloppe`) prouve ce qu'elle dit (ensemble clos des sites, sonde positive).
4. **i18n** : clés neuves dans les quatre locales, `sitesTotal` 4317 → 4320 cohérent avec le diff, `lint-i18n-ownership`.
5. **Manuel** : `docs/manual/fr/` (`conseils-d-utilisation-au-quotidien.tex`, `plan-comptable.tex` et tout autre site), PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` : chaque règle visible de la story est écrite (durée des erreurs, fermeture, clavier, focus qui ne revient pas, erreur dans le dialogue) ; aucune phrase ne promet ce que le code ne fait pas.
6. **Recette visuelle** : les captures de `kesh-gate-logs/e100/98-7/captures/` (9 PNG) couvrent chaque état touché ; les relevés du Dev Agent Record (toast d'erreur sans bord ni teinte rouge, bouton Fermer minuscule, police différente, focus perdu) : sont-ils des défauts de la story, de la charte d'interface (`git show origin/docs/charte-interface:_bmad-output/planning-artifacts/charte-interface.md`) ou hors périmètre ?
7. **E2E** : la spec neuve est stable (sélecteurs, attente, pas de délai fixe) ; les 22 fichiers de specs qui nomment `toast` ou `sonner` : lesquels risquent de rougir avec des erreurs qui ne s'effacent plus seules ? Liste-les avec la ligne.
8. **Qualité** : DRY, documentation des fonctions publiques, pas de code mort.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `kesh-gate-logs/e100/98-7/review-P2.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P2

9. **Findings de la P1** (rapport `review-P1.md` à côté du tien, à lire APRÈS ta propre lecture) : chacun corrigé ou écarté avec preuve ? Un défaut est-il **né** de la remédiation (`git diff 712caefec..f32e5bc9b`) : retrait du `$effect` et de `archiveErrorIsStale` dans `accounts/+page.svelte`, garde T7 étendue à `toast.custom(` et `toast.loading(` (sites existants légitimes ?), taille du bouton de fermeture dans `frontend/src/app.css` (effet sur **tous** les toasts, y compris ceux de succès et le toast d'action ; mode Guidé et mode Expert), section « Écarts à la charte » (ME2) ? Signale tout recyclage.
