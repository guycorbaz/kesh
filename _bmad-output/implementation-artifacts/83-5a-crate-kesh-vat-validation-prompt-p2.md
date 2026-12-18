# Validation P2 de la fiche 83-5a (passe complète, contexte frais, autre modèle que la P1)

Tu valides, en lecture seule, une fiche de story BMAD avant développement. Réponds en français.

**Fiche** : `<worktree>/_bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`
(story : une crate Rust pure, `kesh-vat`, qui écrit le décompte de TVA suisse au format eCH-0217 2.0.0). La P1 a
rendu 8 MEDIUM, remédiés dans la fiche (voir son Change Log) : **regarde d'abord si ces remédiations sont justes et
complètes, et si elles ont introduit des contradictions** (décisions D10, D11, D15, D16, D17, AC5, AC6, AC9, AC10).

**Sources** (lecture seule) :
- la conception : `<dossier de conception>/conception-finale.md` (§ 3.1, § 5, § 11, § 12 TVA-3) ;
- la norme, texte extrait : `/tmp/ech0217-fr.txt` ; XSD et exemple officiel dans
  `<copie locale des XSD>/` ;
- le prototype : `<prototype>/src/lib.rs` et `tests/decomptes.rs`
  (ne lis PAS `tva-gen/entrees/`) ;
- le dépôt : `<worktree>`. Un brouillon de code existe dans `crates/kesh-vat/` : il n'est
  pas l'objet de la passe ; tu peux t'y référer pour juger qu'une décision est réalisable, sans le relire en revue.

**Axes** (dis lesquels tu as réellement exercés, et lesquels non) :
1. Justesse des remédiations P1 (en particulier l'exactitude annoncée par D11 : le schéma « partie entière + drapeau
   de reste » suffit-il pour l'arrondi au centime demi loin de zéro et aux 5 centimes vers le bas, en positif et en
   négatif ?) ; D10 (double base de contrôle, égalité exacte) ne rend-il pas TVA-0006 trop lâche ?
2. Fidélité à la norme et à la conception (éléments, ordre, formules, contrôles, ligne 383, faux écart 500/510).
3. Testabilité de chaque AC, tests muets possibles, absence de données réelles.
4. Cohérence interne et conformité au `CLAUDE.md`.

**Rapport** : findings avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), endroit, source citée, correctif proposé ; puis
le décompte ; puis les axes exercés et non exercés.

**Interdits** : n'écris, ne modifie, ne crée ni ne supprime aucun fichier. N'exécute aucune commande qui écrit :
ni cargo, ni python3, ni aucun script du dépôt (en particulier pas le script de préparation de release), ni docker,
ni gh, ni curl ; git en lecture seulement. Lis avec l'outil de lecture, grep, sed -n.
