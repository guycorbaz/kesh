# Prompt : revue de code P2 de la 94-5 (crates, dette et gardes), passe ciblée

Passe ciblée, contexte frais, en français, **une seule lentille**, sur le **seul commit de remédiation** de la revue P1 : sur `story/94-5-crates-dette-et-gardes`, le commit « 94-5 : revue P1 remédiée… » (`git log --oneline -4` ; le commit qui suit ne porte que la fiche et ce prompt). Diff unique aplati : `git show <ce commit>`. Modèle : Sonnet (la P1 était Opus 5.5). Rapport de la P1 : `kesh-gate-logs/e94/94-5/revue-P1.md`, à lire **après** ta lecture du diff.

## La lentille

**Le correctif est-il vrai, et ne crée-t-il pas un défaut neuf ?** Pour chaque finding de la P1 remédié, relire le diff contre le code, citer une sortie `grep -nF` ou `sed -n` :

1. **M1** : `lexique_sondes.rs` repère chaque item par fichier, tête et forme, **sans numéro de ligne**. Le tableau attendu est-il l'ensemble clos (comparer à `grep -rn '#\[cfg(test)\]' crates/*/src`, hors `mod tests {`) ? Trois lignes vides ajoutées en tête de `post_restore.rs` laissent-elles le test vert (journal `mutation-M1.log`), l'ancienne règle le rend-elle rouge ? `tete_d_item` lit-elle juste `pub`, `pub(crate)`, les attributs multiples, une `fn` générique ? Reste-t-il un numéro de ligne de production épinglé à égalité dans les tests neufs de la story (`git diff origin/epic/94-nettoyage-issues-simples -- 'crates/*/tests/*'`) ?
2. **L2** : le cas `autre::ensure_open_in_tx(` de `the_group_unlink_caller_inventory_reports_each_fault_on_built_cases` rougit-il avec l'ancien `contains` (journal `mutation-L2.log`) ? Le littéral de `garde_masquee` est-il bien qualifié ?
3. **L1, L4, L5, L7** : `facturation.tex:948` (« enregistrez-le »), commentaires de `mcp_prompts_lexical.rs`, noms `provider_accept::AcceptBodyExtractor` et `reconciliation::AcceptBodyExtractor` (aucun test ni doc ne cite l'ancien nom : `grep -rnF AcceptBodyExtractor`), compteur « 455 » et ligne § 22 de `77-1a-inventaire-regles.md` (recompter par le `grep -hoE` de la fiche) ; **la branche `story/80-1a-fiche-de-bail` n'est pas touchée** (même faute à signaler à son propriétaire).
4. **L3, L6** : angle mort de D6 écrit au doc-comment de `date_du_jour_garde.rs` ; journaux `mutation-AC6-et-mcp_prompts_lexical.log` et `gate3-*.log` présents, File List et première ligne de `sprint-status.yaml` à jour.
5. **Captures contre les textes du code** : les sept captures de `kesh-gate-logs/e94/94-5/recette/` (défaut du niveau 3 en fr, de, it, en ; aperçu ; confirmation de restauration ; après restauration) disent-elles, mot pour mot, le texte de `crates/kesh-db/src/entities/email_template_defaults.rs` (objet et corps, quatre langues) et celui du manuel (`facturation.tex:678-679`) ? Aucune ne montre « mise en demeure », « poursuite » ou une procédure annoncée ? **Les traductions de, it et en sont soumises à Guy : elles ne sont pas validées**, ne les déclare ni validées ni fausses.
6. **Manuel (obligatoire)** : vérifier `docs/manual/fr/` contre le code, PDF compris, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` (les PDF de la v0.25.1 portent l'ancien texte : attendu).

Les autres axes (D1 à D11 hors ceux ci-dessus, décisions de la validation) : **non exercés ici**, à déclarer comme tels.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `mariadb`, `sed -i`, ni script du dépôt (`scripts/prepare-release.sh`, `scripts/langage-clair.py` et tout script mutant compris). Pas de processus du serveur de recette ni de base `kesh_e2e_94_5`. Toute affirmation de présence ou d'absence s'appuie sur une sortie citée.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, **axes exercés et non exercés** (liste exigée : un « 0 finding » sans elle ne compte pas).
