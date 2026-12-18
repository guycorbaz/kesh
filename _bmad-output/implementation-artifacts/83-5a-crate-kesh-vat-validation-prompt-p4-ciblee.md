# Validation P4 ciblée de la fiche 83-5a — une seule lentille, braquée sur la remédiation de la P2

Tu relis, en lecture seule et en contexte frais, **la seule remédiation de la validation P3** d'une fiche de story.
Réponds en français.

**Fiche** : `<worktree>/_bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`.
**Diff à relire** : `git -C <worktree> show HEAD -- _bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`
(le dernier commit, « validation P3 ciblée … remédiée dans la fiche »). Le Change Log de la fiche dit ce que la P3 a trouvé
et comment chaque point a été remédié.

**Lentille unique — « la remédiation a-t-elle introduit le défaut suivant ? »** (la remédiation a aussi touché deux
doc-comments du brouillon de code non suivi : `crates/kesh-vat/src/tax.rs`, doc de `Rounding::Cent`, et
`crates/kesh-vat/src/checks.rs`, doc de `PERIOD_MONTHS_NET_TAX_RATE` et `PERIOD_MONTHS_ANNUAL_RECONCILIATION`) :
- D10 et AC8 parlent désormais du « voisin le plus proche de zéro » à un demi-centime exact. Est-ce juste en positif
  et en négatif, contre `round()` et `admissible_roundings()` de `src/tax.rs`, et contre les tests
  `tva_0006_half_cent_tie_rounds_away_from_zero` (`tests/checks.rs`) et `half_cent_ties_round_away_from_zero_only`
  (`src/tax.rs`) ?
- Reste-t-il, dans la fiche hors Change Log ou dans `crates/kesh-vat`, une phrase qui admet les deux voisins, les
  lignes d'origine, ou qui parle de « voisin inférieur » ?
- La recopie de la conception (écarts voulus sous le point 3), le bloc API complété, l'ordre AC11 puis AC12 :
  cohérents avec le reste de la fiche ?

**Rapport** : findings avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), endroit, preuve (ligne lue, commande grep et son
résultat), correctif. Puis le décompte. Puis ce que tu as réellement vérifié, et ce que tu n'as pas vérifié.

**Interdits** : n'écris, ne modifie, ne crée ni ne supprime aucun fichier. N'exécute ni cargo, ni python3, ni aucun
script du dépôt (en particulier pas le script de préparation de release), ni docker, ni gh, ni curl ; git en lecture
seulement (show, log, diff). Lis avec l'outil de lecture, grep, sed -n.
