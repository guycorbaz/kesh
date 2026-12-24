# Validation P1 de la fiche 83-5a (passe complète, contexte frais)

Tu valides, en lecture seule, une fiche de story BMAD avant développement. Réponds en français.

**Fiche** : `<worktree>/_bmad-output/implementation-artifacts/83-5a-crate-kesh-vat.md`
(story : une crate Rust pure, `kesh-vat`, qui écrit le décompte de TVA suisse au format eCH-0217 2.0.0).

**Sources à confronter** (lecture seule) :
- la conception : `<dossier de conception>/conception-finale.md` (§ 3.1, § 5, § 11, § 12 TVA-3) ;
- la norme, texte extrait : `/tmp/ech0217-fr.txt` ; PDF, XSD `eCH-0217-2-0-0.xsd` et ses imports (eCH-0108-7-0,
  eCH-0058-5-0), exemple officiel `eCH-0217_V2.0.0_example_effectiveReportingMethod.xml`, tous dans
  `<copie locale des XSD>/` ;
- le prototype dont la logique se porte : `<prototype>/src/lib.rs`
  et `tests/decomptes.rs` (ne lis PAS `tva-gen/entrees/` : données réelles) ;
- le dépôt : `<worktree>` (`CLAUDE.md`, `Cargo.toml`, `crates/kesh-core/Cargo.toml`).

**Axes** (exerce-les tous et dis lesquels tu as réellement exercés, et lesquels non) :
1. Fidélité à la norme : ordre et noms des éléments, types, bornes, formules de 500/510 (tableaux 22 et 25),
   TVA-0005 (§ 6.3/6.4), arrondis (§ 6.2.1), codes d'activité techniques (tableau 15), méthode simple dès 2025.
2. Fidélité à la conception (§ 5 surtout) et au prototype : rien de la logique utile n'est perdu, rien n'est ajouté
   sans motif ; les écarts au prototype sont-ils justifiés ?
3. Exactitude du calcul (D11) : le groupement par taux et l'échelle 10^-12 suffisent-ils à garantir l'arrondi ?
   Le sens de l'arrondi aux 5 centimes et au centime pour un montant négatif.
4. L'agrégation 383 (D8) : est-elle juste, testable, cohérente avec TVA-0006 et TVA-0007 ?
5. Testabilité des AC : chaque AC est-il vérifiable, sans test muet ? Les tests ignorés (D7) peuvent-ils passer
   à vide ? Les données synthétiques sont-elles garanties hors données réelles ?
6. Cohérence interne (décisions, AC, API) et conformité au `CLAUDE.md` (pas d'I/O, docs `///`, tests).

**Rapport** : liste de findings, chacun avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), l'endroit de la fiche, la
source citée (fichier et ligne ou section), et le correctif proposé. Puis le décompte par sévérité, puis la liste des
axes exercés et non exercés.

**Interdits** : n'écris, ne modifie, ne crée ni ne supprime aucun fichier. N'exécute aucune commande qui écrit :
ni cargo, ni python3, ni aucun script du dépôt (en particulier pas le script de préparation de release), ni docker,
ni gh, ni curl ; git en lecture seulement (log, show, diff). Lis avec l'outil de lecture, grep, sed -n.
