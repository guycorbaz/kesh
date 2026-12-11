# 70-1b-3 — prompt de la revue de code P1 (passe complète, Opus, contexte frais)

Dépôt : le worktree de la story (branche story/70-1b-3-bouton-prix-catalogue, issue #1832). Diff à relire : `git diff 50e1a68d909966baf84ad65d6a5671d8fdda9cba..12af4eb80` (base = départ de la story sur epic/70-factures-recurrentes). Fiche : `_bmad-output/implementation-artifacts/70-1b-3-bouton-prix-catalogue.md` (en entier, Dev Agent Record compris). Lis d'abord `CLAUDE.md` (§ Qualité du code, § Review Iteration Rule, § Recette visuelle). L'orchestrateur te donne le chemin des captures et du dossier des rapports.

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni `npm`, ni `cargo`, ni Playwright, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

Les choix 1 à 14 de Q10 et DP17-bis sont des recommandations en attente de Guy : ne les juge pas comme décidés, signale seulement ce qui les contredit au code.

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Conformité aux AC** : chaque AC réalisé et prouvé par un test qui rougirait sans lui ; les mutations du Dev Agent Record portent sur le bon site ; N43 est-elle vraiment équivalente ?
2. **Correction** : `prixCatalogueInactif` (une seule expression pour `disabled` et la garde), gel du formulaire pendant la lecture (`fieldset`), lecture sans relance (`getProduct(…, { retry: false })`, autres appelants inchangés), seul le prix change (taux, compte, quantité intacts), message singulier/pluriel, réponse perdue, démontage pendant la lecture, brouillon rouvert, `created`.
3. **Tests** : aucun test vrai par construction ; aides `prixDeLaLigne`, `gele(el)` ; les remplacements faits par script dans `InvoiceForm.test.ts` n'ont rien cassé d'existant (assertion affaiblie, test retiré).
4. **i18n** : six clés dans les quatre locales, `sitesTotal` 4360 → 4366 cohérent avec le diff.
5. **Manuel** : `docs/manual/fr/` (la sous-section du bouton, R022, R047, « retirez-la, puis reprenez »), PDF compris aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` : chaque règle visible écrite, aucune promesse fausse, phrases courtes.
6. **Recette visuelle** : les 8 captures couvrent chaque état touché (actif, inactif, pluriel, aucune ligne, singulier, échec, gelé, brouillon) ; lisibilité.
7. **E2E** : `invoice-dated-prices.spec.ts` stable (pas de délai fixe), la lecture de l'attribut du `fieldset` est juste ; specs des factures existantes exposées au gel.
8. **Qualité** : DRY, documentation, pas de code mort.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait ; toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `review-P1.md` dans le dossier des rapports (bilan chiffré en tête, axes, constats, recommandation). Réponse finale : le bilan en dix lignes.
