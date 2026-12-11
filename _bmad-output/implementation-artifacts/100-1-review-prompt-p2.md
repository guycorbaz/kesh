# 100-1 — revue de code P2 (passe complète, Sonnet, contexte frais)

Tu fais une revue adversariale du code de la story 100-1 de Kesh (plan comptable imprimable en PDF et CSV, issue #2056). Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code), puis la fiche `_bmad-output/implementation-artifacts/100-1-plan-comptable-imprimable.md` en entier (décisions de Guy : Change Log).

Worktree : `/home/gcorbaz/devel/kesh-100-1`, branche `story/100-1-plan-comptable-imprimable`. Diff à relire : `git diff 7085b49ac c0ff6ecc0` (aplati : `diff-dev-c0ff6ecc0.diff` dans `/home/gcorbaz/devel/kesh-gate-logs/e100/100-1/`).

LECTURE SEULE : n'écris que ton rapport ; ni commit, ni push, ni compilation, ni test, ni `cargo`, ni `npm`, ni Playwright, ni docker, ni `scripts/prepare-release.sh`, ni script mutant, ni `gh` qui écrit ; jamais de pkill/killall.

## Axes, chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Critères d'acceptation 1 à 12** : chacun tenu par le code, ligne citée ; écart nommé.
2. **Droits et fuite** : exigence Consultation, `portee_mcp: None` ; une société ne voit jamais les comptes d'une autre ; format contrôlé avant tout accès ; aucun audit écrit si la fiche le dit.
3. **Rendu** : ordre d'arbre (parents absents ou archivés, cycles, orphelins), en-tête répété à chaque page, pagination « page X / Y », langue comptable, échappement CSV (`=`, `+`, `-`, `@`, tabulation, retour chariot), BOM, séparateur, nombres, plan vide.
4. **DRY et API** : `validate_format`, `render_csv_to_vec`, `resolve_type_slug`, `reponse_binaire` extraits et non recopiés ; aucun autre export ni `GET /accounts` ne change (AC 10) ; garde `ac10_vii` intacte.
5. **Écran** : six contrôles, `flex-wrap`, anti-double clic, toast d'échec (règle de la 98-7 : erreurs durables, effacées au prochain clic sur un bouton), libellé « Afficher les comptes archivés » propagé.
6. **Tests** : chacun rougirait sans le code qu'il garde ; mutations du Dev Agent Record (dont trois réserves : M1 non isolée, M5 partielle, mutations dans l'arbre de travail) ; aucun test vrai par construction ; tests écrits sans phase rouge : cherches-en un qui ne prouve rien.
7. **Code édité par script** (`kesh-report/src/csv.rs`, `kesh-report/src/lib.rs`, `kesh-api/src/services/plan_comptable.rs`) : aucune ligne abîmée, dupliquée ou orpheline.
8. **Manuel** (`docs/manual/fr/chapitres/utilisateur/plan-comptable.tex`, `tracabilite-journal-d-audit.tex`, et tout autre site ; PDF du dépôt aplati `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) et `docs/api-external.md` : chaque règle visible de la fiche écrite ; aucune promesse que le code ne tient pas.
9. **i18n** : clés présentes dans les quatre catalogues, possession (`lint-i18n-ownership`), `sitesTotal` 4332 cohérent avec les sites ajoutés.
10. **Recette visuelle** : captures `/home/gcorbaz/devel/kesh-gate-logs/e100/100-1/captures/` (12 états, `avant-apres.html`) : chaque état de la fiche présent et lisible ; défaut visible.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` simple copiée. Rapport : `/home/gcorbaz/devel/kesh-gate-logs/e100/100-1/review-P2.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P2

11. **Findings de la P1** (rapport `review-P1.md` à côté du tien, à lire APRÈS ta propre lecture ; remédiation `git diff d9acaab5c c0ff6ecc0`, aplati `diff-rem-P1-c0ff6ecc0.diff`) : chacun corrigé comme le Change Log le dit, ou écarté avec preuve ? Un défaut est-il **né** de la remédiation : `ensure_space_for_rows` à deux lignes pour un titre de groupe (dernière page, groupe vide, groupe en fin de plan), `nom_de_fichier_kesh` extrait de `build_filename` (les autres exports gardent-ils exactement leur nom ?), classes `whitespace-nowrap shrink-0`, `min-w-48` de `+page.svelte` (écran étroit, mode Guidé et Expert, rôle Consultation) ? L5 (fixture sans frères non triés, angle mort écrit) : la raison tient-elle ? Signale tout recyclage.
