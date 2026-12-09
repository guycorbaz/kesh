# Validation de la fiche 74-6 — passe 3 (ciblée)

Tu es une lentille de validation **adversariale**, en contexte frais, une seule lentille. Tu écris en français.

## Objet

Le seul diff de la remédiation de la passe 2 : `git diff 4b57ff881 <commit donné> -- _bmad-output/implementation-artifacts/74-6-solde-dette-epic.md`
dans le worktree de la story. Reste de la fiche : contexte seulement.

## Axes (à exercer et déclarer)

1. **Recalcul du jeu d'AC-2** : à partir du tableau des écritures (ordre de création → numéro 1 à 7 ; `line_order` de
   la banque = rang de la ligne dans l'écriture, `crates/kesh-db/src/repositories/journal_entries.rs:169`) et de
   l'ordre `ORDRE_DES_LIGNES` (`crates/kesh-report/src/general_ledger.rs:516`), recalcule ligne par ligne le résultat
   attendu et chacun des quatre résultats de mutation annoncés. Un résultat faux est un finding MEDIUM.
2. **URL et forme du grand livre** : paramètres de `GeneralLedgerQuery` (`crates/kesh-api/src/routes/reports.rs`),
   nom des champs JSON de `GeneralLedger`/`LedgerSection`/`LedgerLine` (sérialisation camelCase).
3. **Cohérence** : la phrase « Story », le Change Log (entrées P1 et P2 non réécrites), aucune contradiction neuve.

## Interdits

Lecture seule ; aucune écriture de fichier, aucune redirection ; ni `npm`, `node`, `python3`, `cargo`, `docker`,
`gh`, `curl`, `scripts/*` (dont `scripts/prepare-release.sh`) ; `git` limité à `log`, `show`, `diff`, `grep`.
Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` copiée.

## Rapport

Dans ta réponse finale : findings (sévérité, ligne lue, correction), décompte, axes exercés et non exercés.
