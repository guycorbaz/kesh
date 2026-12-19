# Prompt — revue de code P1 de la story 95-6, passe complète

Passe complète, contexte frais, en français, sur `git diff 819efeffa..4b6f7d153` (branche `story/95-6-accueil-total-et-survol` ; `819efeffa` est la tête de la 95-5, revue close, à ne pas relire). Fiche : `95-6-graphique-mensuel-total-et-survol.md`. Issues : #1273 et #1155.

Trois lectures successives : le diff seul, sans la fiche ; les cas limites de chaque branche changée ; la fiche, critère par critère.

## Axes, chacun à déclarer exercé ou non exercé

1. **Total de l'exercice** : il vient des montants servis, sans recalcul divergent ; montants négatifs, nuls, exercice de plus ou de moins de douze mois, exercice changé dans la liste de la 95-5.
2. **Survol** : demi-zones, sortie, changement d'exercice pendant le survol, toucher, barre très basse ou négative ; aucun état ne reste accroché.
3. **Disposition** : 900, 1024, 1280, 1440 px et au-delà, montants à sept chiffres.
4. **Accessibilité** : noms accessibles du graphique et du résumé, perte du `<title>` des mois, contraste des barres estompées ; ce qui est assumé est écrit au manuel.
5. **Textes** : quatre langues, replis Svelte, arguments à l'appel, `sitesTotal`.
6. **Tests** : chacun rougit-il sur la faute qu'il nomme ? La spec E2E attend-elle le rendu ?
7. **Manuel** (`tableau-de-bord.tex`) contre le code : chaque règle visible y figure et dit vrai. PDF aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '` ; il ne se régénère qu'à la release.
8. **Vitrine** : README, `website/index.html` et `website/en/index.html` disent ce que montre `website/img/vitrine/accueil-graphiques.png` ; données inventées.
9. **Captures** : regarder celles de `kesh-gate-logs/e95/95-6/captures/`. Un utilisateur qui n'a pas lu la fiche comprend-il que les deux grandes barres de droite sont le total de l'exercice, sans intitulé visible ? D-c (« seulement les deux montants ») vient-il de Guy, et interdit-il un intitulé ?
10. **Propagation et fiche** : grep des symptômes ; décomptes, File List et Notes de version exactes.

## Interdits

Lecture seule : aucun fichier écrit sauf le rapport `kesh-gate-logs/e95/95-6/revue-P1.md` ; aucun `git` qui écrit, `gh` d'écriture, `cargo`, `npm`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence cite une sortie `grep -nF` ou `sed -n`.

## Réponse

Moins de 35 lignes : décompte C/H/M/L, findings avec preuve, conséquence et correctif, axes exercés ou non.
