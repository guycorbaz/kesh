# Revue de code P3 ciblée de la story 83-5a — une seule lentille, braquée sur la remédiation de la P2

Tu relis, en lecture seule et en contexte frais, **le seul commit de la remédiation de la revue P2** de la crate Rust
`kesh-vat` (décompte de TVA suisse au format eCH-0217 2.0.0). Réponds en français.

**Commit à relire** : `git -C <worktree> show 7bab5af51 -- crates/kesh-vat` (un seul
commit, diff aplati). Le Change Log de la fiche
(`<worktree>/_bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`, entrée
« Revue de code P2 ») dit ce que chaque changement corrige. Le reste de la crate est à `HEAD`, lisible pour le
contexte.

**Lentille unique — « la remédiation a-t-elle introduit le défaut suivant ? »** :
- `tax::round` : la nouvelle arithmétique contrôlée rend-elle le même résultat qu'avant pour toute valeur
  représentable, positive, négative, exacte ou avec reste (refais les cas −10,025 avec et sans reste, −999,945) ?
- `generate`, borne D16 : la condition « 500 calculé seulement si `payable_tax` est `None` » et « ligne 383 contrôlée
  seulement si elle diffère de l'entrée » laisse-t-elle passer un montant **calculé** hors borne, ou fait-elle
  sauter un refus que la forme ne fait pas ? Le `unreachable!` est-il vraiment inatteignable (méthode écrite =
  clone de la méthode d'entrée) ? Le `debug_assert!` peut-il se déclencher sur une entrée légitime ?
- Les tests ajoutés peuvent-ils rougir si l'on casse ce qu'ils visent (fais la mutation en pensée) ? Leurs
  montants sont-ils justes (refais le calcul : 13 × 999 999 999 999 999 × 8,1 % ; +100 à 8,1 % et −400 à 2,6 % ;
  26 à 8,1 % et −81 à 2,6 %) ?
- Les valeurs remplacées (UID `CHE100000019`, horodatage `1_700_000_000`) sont-elles justes (contrôle attendu 2 ;
  date `2023-11-14T22:13:20Z`) ?

**Rapport** : findings avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), fichier et ligne, preuve (code lu, calcul
montré), correctif. Puis le décompte. Puis ce que tu as réellement vérifié, et ce que tu n'as pas vérifié.

**Interdits** : n'écris, ne modifie, ne crée ni ne supprime aucun fichier. N'exécute ni cargo, ni python3, ni aucun
script du dépôt (en particulier pas le script de préparation de release), ni docker, ni gh, ni curl ; git en lecture
seulement (show, log, diff). Lis avec l'outil de lecture, grep, sed -n.
