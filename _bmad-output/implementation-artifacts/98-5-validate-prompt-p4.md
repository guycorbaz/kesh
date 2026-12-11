# 98-5 — prompt de la validation P4 (passe complète, Sonnet, contexte frais)

Dépôt : le worktree de la story (branche story/98-5-formulaire-qui-dit-ou-corriger). Fiche : `_bmad-output/implementation-artifacts/98-5-formulaire-qui-dit-ou-corriger.md`. Lis d'abord `CLAUDE.md` (§ Review Iteration Rule, § Qualité du code) et la fiche en entier. Rapports précédents, à lire **après** ta propre lecture : `le dossier des rapports (que l'orchestrateur te donne) : validation-P1.md` (Opus, 0/1/8/11) et `validation-P2.md` (Sonnet, 0/0/5/9), remédiée au commit `f6042879a`.

LECTURE SEULE : n'écris que ton rapport. Ni commit, ni push, ni compilation, ni test, ni `npm`, ni `cargo`, ni `scripts/prepare-release.sh` ni aucun script mutant, ni `gh` qui écrit, ni docker ; jamais de pkill/killall.

## Décisions de Guy qui font foi (ne les remets pas en cause, vérifie qu'elles sont bien appliquées)

- 2026-12-10 : Q1, **panneau de page** (règle « plus de trois ou quatre données : un panneau plutôt qu'une fenêtre »). La charte d'interface fait foi pour sa forme : `git show origin/docs/charte-interface:_bmad-output/planning-artifacts/charte-interface.md`.
- 2026-12-11 : Q5, la **liste native** (`NativeSelect`) est le composant du choix dans une liste de formulaire ; `ui/select` (bits-ui) sort des formulaires au fil des stories de déploiement.
- 2026-12-11 : date à moitié saisie refusée **par le navigateur** (pas de `novalidate`, cinq clés neuves).

## Axes — chacun à déclarer EXERCÉ ou NON EXERCÉ

1. **Findings de P1 et P2** : chacun est-il corrigé, ou écarté avec preuve ? Un défaut est-il **né** de la remédiation `f6042879a` (`git show f6042879a`) ? Signale tout recyclage (même sujet, sévérité égale ou supérieure, né du correctif précédent).
2. **Cohérence interne** : AC, tâches, tests, E2E, manuel et notes de version disent la même chose (panneau de page partout, aucun reste de fenêtre ou de dialog pour ce formulaire ; cinq clés ; table d'exemptions).
3. **Garde des composants** : la table des `<select>` bruts (43 lignes annoncées) et la table des 7 importeurs de `ui/select` sont-elles des **ensembles clos** recomptés depuis la source (`grep -rln` avec la commande citée, sortie copiée) ? La garde n'est-elle pas vraie par construction (une assertion dont les deux côtés sortent du même extracteur ne prouve rien) ? Sonde positive et mutation prévues ?
4. **Prémisses au code** : chaque chemin:ligne cité par la fiche existe et dit ce que la fiche affirme (lis les fichiers). En particulier `accounts/+page.svelte:770`, `ui/native-select`, la page `settings/projects`, le comportement HTML de `badInput` sans `novalidate`.
5. **Manuel** (`docs/manual/fr/`, PDF compris, aplati par `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : chaque règle visible de la story a sa ligne prévue (refus, champs obligatoires, date incomplète, ouverture et fermeture du panneau, qui peut faire quoi) ; aucune phrase actuelle du manuel ne contredit la story.
6. **Charte d'interface** : le panneau décrit est conforme à la charte (TE5 et voisines : fermeture, largeur, focus) ; tout écart est déclaré.
7. **Taille et splitting** : modules de production touchés (crate ou `frontend/src/lib/features/<domaine>`, une page de route compte avec son domaine) ; plus de cinq → signal.
8. **i18n** : clés neuves dans les quatre locales, `sitesTotal` et garde `lint-i18n-ownership` prévus.

Classe chaque constat CRITICAL / HIGH / MEDIUM / LOW avec fichier:ligne et extrait. Toute affirmation de présence ou d'absence : sortie `grep -nF` copiée. Rapport : `le dossier des rapports (que l'orchestrateur te donne) : validation-P4.md` (bilan chiffré en tête, axes exercés et non exercés, constats, recommandation). Réponse finale : le bilan en dix lignes.

## Axe supplémentaire de la P4

- **Remédiations depuis la P3** : `git diff 710ac8fcc..HEAD -- _bmad-output/implementation-artifacts/98-5-formulaire-qui-dit-ou-corriger.md` (remédiation P3 `ef3700488`, décisions Q6 et Échap `2a4525d82`). Le rapport P3 (`validation-P3.md`, dossier des rapports) se lit APRÈS ta lecture. Chaque finding de la P3 est-il corrigé ? Un défaut est-il né des décisions de Guy du 2026-12-11 (focus toujours sur « Nouveau compte analytique » après enregistrement ; Échap ferme le panneau sans enregistrer, comme Annuler) : cohérence C-1, AC8, manuel, tests, mutations, angle mort, NA7 ? Signale tout recyclage.
