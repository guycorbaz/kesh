# fix-2309 — un message de réussite ne bloque plus le clic sur ce qu'il couvre

Status: review

Issue : #2309. Sans migration, sans changement d'API.

## Critères

1. Un message de réussite ou d'information laisse passer le clic vers le bouton ou le lien qu'il couvre.
2. Un avertissement aussi, puisqu'aucun appel de Kesh ne lui pose de croix ni d'action ; s'il en porte une, il garde le comportement de la bibliothèque.
3. Les boutons, liens et croix portés par un message traversé restent cliquables, sauf sur un message masqué ou replié derrière un autre (invisibles).
4. Le message d'erreur est inchangé : il intercepte le clic et sa croix le ferme.

## Geste

Une règle CSS unique, en fin de `frontend/src/app.css` (`pointer-events`), sur les attributs que
`svelte-sonner` 1.1.0 rend (`data-sonner-toast`, `data-type`, `data-visible`, `data-front`,
`data-expanded`, `data-button`, `data-close-button`). Aucun appel de `toast.*` n'est modifié. Le
contournement de la KF-067 (#1284) dans `opening-balances.spec.ts` est retiré. Celui de la KF-070
(#2058) vise un message d'erreur : il reste.

## Tests

`frontend/tests/e2e/toast-clics.spec.ts` :

- une réussite couvre « Nouveau produit » (fenêtre réduite en hauteur) : le clic ouvre le formulaire, message encore affiché ;
- action, croix et lien posés dans une réussite réelle reçoivent le clic (aucun appel de Kesh n'en pose sur une réussite : les éléments sont ajoutés par le test) ;
- message requalifié en avertissement : traversé nu, intercepte avec une croix ou une action ;
- erreur réelle : intercepte le clic, sa croix la ferme.

## Ce qui a tourné (2026-12-27)

- Rouge, sans la règle : la réussite couvrant le bouton et l'avertissement nu échouent ; les deux autres tests passent (comportement inchangé).
- Mutation, sans les lignes qui gardent boutons et liens cliquables : le test des boutons et liens échoue ; source restaurée.
- Vert : `toast-clics.spec.ts` 4/4 ; `opening-balances.spec.ts` (sans le contournement) et `fiscal-years.spec.ts` verts.
- `check` (0 erreur), `lint-i18n-ownership`, Vitest complet (632 fichiers, 11449 tests), build.
- Non joués : E2E complet, gate backend (aucun code Rust touché).
- Captures hors dépôt : `kesh-gate-logs/fix2309/2309-avant.png` et `2309-apres.png`.

## Angles morts

- Le survol d'un message traversé ne suspend plus sa disparition ; il ne se fait plus glisser pour le fermer et son texte ne se sélectionne plus.
- Des messages empilés ne se déploient plus au survol : les messages repliés derrière le premier (plusieurs avertissements de TVA d'une même écriture, par exemple) ne se lisent plus à la souris et disparaissent avec lui. Le raccourci Alt+T les déploie toujours.
- Une réussite posée devant un message d'erreur laisse passer le clic vers l'erreur, non vers le bouton dessous.
- Le message d'erreur couvre toujours ce qui est dessous (comportement voulu, inchangé).

## Manuel

Aucune phrase des manuels ne décrit ce comportement : rien ne devient faux.

## Notes de version

### Corrigé

- Un message de confirmation, d'information ou d'avertissement affiché en bas à droite n'empêche plus de cliquer sur le bouton qu'il couvre (#2309). En contrepartie, le survoler ne retarde plus sa disparition.
