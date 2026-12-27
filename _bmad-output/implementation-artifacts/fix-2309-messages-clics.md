# fix-2309 — un message de réussite ne bloque plus le clic sur ce qu'il couvre

Status: review

Issue : #2309. Sans migration, sans changement d'API.

## Critères

1. Un message de réussite ou d'information laisse passer le clic vers le bouton ou le lien qu'il couvre.
2. Un avertissement garde le comportement de la bibliothèque (interception, survol qui suspend la disparition, pile dépliée, sélection) : il porte un texte à lire, comme ceux de la TVA. L'accord de Guy porte sur les messages de réussite.
3. Les boutons, liens et croix portés par une réussite ou une information restent cliquables, sauf sur un message masqué ou replié derrière un autre (invisibles).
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
- message requalifié : traversé en information, interceptant en avertissement ;
- deux messages requalifiés en avertissements : le survol déplie la pile et suspend la disparition ;
- erreur réelle : intercepte le clic, sa croix la ferme.

## Ce qui a tourné (2026-12-27)

- Première version (avertissements traversés aussi) : rouge sans la règle, mutation des boutons rouge, `opening-balances.spec.ts` (sans le contournement) et `fiscal-years.spec.ts` verts, `lint-i18n-ownership`, Vitest complet (632 fichiers, 11449 tests).
- Après restriction à la réussite et à l'information : `toast-clics.spec.ts` 5/5 ; avec la règle précédente, les deux tests d'avertissement échouent (les trois autres passent) ; Vitest `src/lib/shared` et `root-layout-toaster` (63 fichiers, 1013 tests), `check` (0 erreur), build.
- Non joués : E2E complet, gate backend (aucun code Rust touché).
- Captures hors dépôt : `kesh-gate-logs/fix2309/2309-avant.png` et `2309-apres.png`.

## Angles morts

- Le survol d'une réussite ou d'une information ne suspend plus sa disparition ; elle ne se fait plus glisser pour la fermer et son texte ne se sélectionne plus. Des réussites empilées ne se déploient plus au survol (Alt+T les déploie toujours).
- Une réussite empilée devant un avertissement laisse passer le clic vers l'avertissement, non vers le bouton dessous, qui reste couvert tant que l'avertissement est là ; le survol y déplie la pile par l'avertissement.
- Une réussite posée devant un message d'erreur laisse de même passer le clic vers l'erreur.
- Le message d'erreur couvre toujours ce qui est dessous (comportement voulu, inchangé).

## Manuel

Aucune phrase des manuels ne décrit ce comportement : rien ne devient faux.

## Notes de version

### Corrigé

- Un message de confirmation ou d'information affiché en bas à droite n'empêche plus de cliquer sur le bouton qu'il couvre (#2309). En contrepartie, le survoler ne retarde plus sa disparition.
