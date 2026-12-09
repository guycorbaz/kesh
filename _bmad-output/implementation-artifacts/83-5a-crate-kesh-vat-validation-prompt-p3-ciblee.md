# Validation P3 ciblée de la fiche 83-5a — une seule lentille, braquée sur la remédiation de la P2

Tu relis, en lecture seule et en contexte frais, **la seule remédiation de la validation P2** d'une fiche de story.
Réponds en français.

**Fiche** : `<worktree>/_bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`.
**Diff à relire** : `git -C <worktree> show HEAD -- _bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`
(le dernier commit, « validation P2 … remédiée dans la fiche »). Le Change Log de la fiche dit ce que la P2 a trouvé
et comment chaque point a été remédié.

**Lentille unique — « la remédiation a-t-elle introduit le défaut suivant ? »** :
- chaque point remédié (D5, D10, D17, AC4, AC5, AC8, AC9, AC12, bloc API, recopie de la conception) contredit-il
  une autre partie de la fiche restée telle quelle (D8, D9, D11, D15, D16, AC6, AC7, AC10, Dev Notes) ?
- D10 révisé : TVA-0006 sur les seules lignes écrites, arrondi commercial seul. Le dire est-il cohérent avec D8
  (dernier point) et avec D9 ? Reste-t-il dans la fiche une phrase qui admet encore les lignes d'origine ou les deux
  voisins d'un demi-centime ?
- Le bloc API correspond-il au code ? Vérifie-le contre `crates/kesh-vat/src/lib.rs`, `src/tax.rs`, `src/checks.rs`
  (lecture seule ; ce code n'est pas l'objet d'une revue, seulement la référence de la signature).
- AC12 : chaque constante nommée existe-t-elle dans `src/checks.rs` (grep), avec une doc ?
- Les valeurs citées (montants des exemples, 999,945, bornes) sont-elles justes ?

**Rapport** : findings avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), endroit, preuve (ligne lue, commande grep et son
résultat), correctif. Puis le décompte. Puis ce que tu as réellement vérifié, et ce que tu n'as pas vérifié.

**Interdits** : n'écris, ne modifie, ne crée ni ne supprime aucun fichier. N'exécute ni cargo, ni python3, ni aucun
script du dépôt (en particulier pas le script de préparation de release), ni docker, ni gh, ni curl ; git en lecture
seulement (show, log, diff). Lis avec l'outil de lecture, grep, sed -n.
