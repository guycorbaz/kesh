# fix-2309 — un message de réussite ne bloque plus le clic sur ce qu'il couvre

Status: review

Issue : #2309. Sans migration, sans changement d'API.

## Critères

1. Un message de réussite laisse passer le clic vers le bouton ou le lien qu'il couvre.
2. L'information, l'avertissement et l'erreur gardent le comportement de la bibliothèque (interception, survol qui suspend la disparition, pile dépliée, sélection) : ce sont des textes à lire. L'accord de Guy porte sur les messages de réussite.
3. Les boutons, liens et croix portés par une réussite restent cliquables, sauf si elle est masquée ou repliée derrière un autre message (invisibles).

## Geste

Une règle CSS unique, en fin de `frontend/src/app.css` (`pointer-events`), sur les attributs que
`svelte-sonner` 1.1.0 rend (`data-sonner-toast`, `data-type`, `data-visible`, `data-front`,
`data-expanded`, `data-button`, `data-close-button`). Aucun appel de `toast.*` n'est modifié. Le
contournement de la KF-067 (#1284) dans `opening-balances.spec.ts` est retiré.

## Tests

`frontend/tests/e2e/toast-clics.spec.ts` (horloge de la page arrêtée après le premier message) :

- une réussite couvre « Nouveau produit » (fenêtre réduite en hauteur) : le clic ouvre le formulaire, message encore affiché ;
- action, croix et lien posés dans une réussite réelle reçoivent le clic (aucun appel de Kesh n'en pose sur une réussite : les éléments sont ajoutés par le test) ;
- un bouton posé dans une réussite repliée, puis masquée, ne reçoit pas le clic ;
- message requalifié en information ou en avertissement : il intercepte ;
- deux messages requalifiés en avertissements : le survol déplie la pile et suspend la disparition ;
- erreur réelle : intercepte le clic, sa croix la ferme.

`facture-validation-pose-client.spec.ts` (inchangée) survole le message d'information pour déplier la pile : elle reste valable.

## Ce qui a tourné (2026-12-27)

- Règle restreinte à la réussite (revue P1, M1) : `toast-clics.spec.ts` 6/6, et 120/120 avec `--repeat-each=20` ; `toast-erreur-persistante`, `facture-validation-pose-client` (inchangée), `opening-balances` et `fiscal-years` verts avec elle (26 tests) ; Vitest complet (632 fichiers, 11449 tests), `check` (0 erreur), `lint-i18n-ownership`, build.
- Versions précédentes de la règle : rouge sans elle, et la mutation des boutons rouge.
- Non joués : E2E complet, gate backend (aucun code Rust touché), compilation du manuel et gardes Rust sur ses textes.
- Captures hors dépôt : `kesh-gate-logs/fix2309/2309-avant.png` et `2309-apres.png`.

## Angles morts

- Le survol d'une réussite ne suspend plus sa disparition ; elle ne se fait plus glisser pour la fermer et son texte ne se sélectionne plus. Des réussites empilées ne se déploient plus au survol (Alt+T les déploie toujours).
- Une réussite empilée devant une information, un avertissement ou une erreur laisse passer le clic vers ce message, non vers le bouton dessous, qui reste couvert. Au survol de la zone commune, la pile se déplie puis se replie aussitôt, à chaque mouvement du pointeur (mesuré dans Chromium devant un avertissement et devant une erreur) : la disparition n'y est pas suspendue. Cas rare : Kesh émet la réussite avant le message qui l'accompagne, qui se retrouve devant.
- Cas inverse, courant : à la validation d'une facture qui pose le rôle client, l'information est devant la réussite ; le survol de l'information déplie la pile comme avant. Quand le pointeur passe ensuite sur la réussite dépliée, la pile se replie : le numéro de facture ne se lit plus au survol (déduit du code, assumé).
- Le message d'erreur couvre toujours ce qui est dessous (comportement voulu, inchangé).

## Manuel

Une puce ajoutée à « Conseils d'utilisation au quotidien » (manuel utilisateur, français). PDF non régénéré (à la release).

## Notes de version

### Corrigé

- Un message de confirmation affiché en bas à droite n'empêche plus de cliquer sur le bouton qu'il couvre (#2309). En contrepartie, le survoler ne retarde plus sa disparition.

**Clôture de la revue (2026-12-27)** : P1 Opus 0/0/1/6, P2 ciblée Sonnet 0/0/0/3 ; les trois LOW de P2 corrigés en un lot. La marge du test passe de 500 à 2000 ms, non rejouée : la spec repasse dans l’E2E complet de l’intégration.
