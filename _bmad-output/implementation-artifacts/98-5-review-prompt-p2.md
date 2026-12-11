# 98-5 — prompt de la revue de code P2 (passe complète, Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/98-5-formulaire-qui-dit-ou-corriger, issue #1977). Diff à relire : `git diff 36f47269caeb78de3cb456c80ab065b77463a1f8..c75e4118a` (base = départ de la story sur epic/100-socle-interface-suite). Fiche : `_bmad-output/implementation-artifacts/98-5-formulaire-qui-dit-ou-corriger.md` (en entier, Dev Agent Record compris). Charte : `git show origin/docs/charte-interface:_bmad-output/planning-artifacts/charte-interface.md`. Lis d'abord `CLAUDE.md` (§ Qualité du code, § Review Iteration Rule, § Recette visuelle). L'orchestrateur te donne le dossier des rapports et des captures.

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni `npm`, ni `cargo`, ni Playwright, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Conformité aux AC** : chaque AC réalisé et prouvé par un test qui rougirait sans lui ; les 25 mutations du Dev Agent Record portent sur le bon site.
2. **Correction** : `FormField` (erreur reliée, `aria-invalid`, « (facultatif) », icône), `NativeSelect`, `focusFirstInvalid`, validation (FO3 : revalidation à la sortie d'un champ signalé, jamais à la frappe, erreur du serveur effacée au changement), panneau de page (focus à l'ouverture, retour au bouton d'origine après Annuler et Échap, Échap seulement dans le panneau, focus sur « Nouveau compte analytique » après enregistrement), `mousedown` annulé sur les boutons du pied (effets de bord : clavier, lecteur d'écran, double clic).
3. **Garde** des `<select>` bruts et des importeurs de `ui/select` : ensemble clos, sonde positive, aucun test vrai par construction.
4. **Tests** : aucun test affaibli par les remplacements faits par script (`INPUT_CLASSES`, `CSS.escape`).
5. **i18n** : six clés, quatre locales, `sitesTotal` 4317 → 4323 cohérent avec le diff.
6. **Manuel** : `docs/manual/fr/` (comptabilité analytique et tout autre site), PDF compris aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` : chaque règle visible écrite, aucune promesse fausse.
7. **Recette visuelle** : captures avant/après couvrent chaque état, lisibilité, conformité à la charte (écarts déclarés).
8. **Qualité** : DRY, documentation, code mort, composants partagés réutilisables par d'autres écrans.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `review-P2.md` dans le dossier des rapports (bilan chiffré en tête, axes, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P2

9. **Findings de la P1** (`review-P1.md`, dossier des rapports, à lire APRÈS ta lecture) : chacun corrigé ? Défaut **né** de la remédiation (`git diff bd3fdd39f..HEAD`) : « Annuler » grisé et `cancel()` sans effet pendant l'envoi (Échap compris : l'utilisateur peut-il rester bloqué si l'envoi ne répond jamais ?), sélecteurs E2E, `color-contrast` réactivé, règles R054 et R060 du manuel, traduction allemande. Les modifications faites par `sed` et la restauration par `git checkout` du script de mutations n'ont-elles rien laissé de travers ? Signale tout recyclage.
