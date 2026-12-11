# Prompt : validation P3 de la fiche 94-5 (crates, dette et gardes), passe ciblée

Passe ciblée, contexte frais, en français, **une seule lentille**, sur la seule remédiation de la P2 : le commit de remédiation P2 de la fiche 94-5 sur `epic/94-nettoyage-issues-simples` (le commit « 94-5 : validation P2 remédiée… », repéré par `git log --oneline -5`), c'est-à-dire `git show <ce commit> -- _bmad-output/implementation-artifacts/94-5-crates-dette-et-gardes.md` (les autres fichiers du commit sont le registre, l'epic le cas échéant et ce prompt). Modèle recommandé : Haiku (les passes précédentes : P1 Opus, P2 Sonnet) ; donner un diff unique aplati. La P2 a rendu son rapport dans `kesh-gate-logs/e94/94-5/validation-P2.md` (à lire **après** ta propre lecture du diff).

## La lentille

**Chaque affirmation ajoutée par la remédiation est-elle vraie au code, au manuel et au fichier d'epic, tels que le dépôt les porte ?** Les affirmations à contrôler, une par une, avec une sortie `grep -nF` ou `sed -n` citée pour chacune :

1. D4 : `sans_modules_de_test` est-elle appelée à `textes_coherents.rs:1446` (garde #1099), `:1391` et `:1397` (sa sonde) et `:3333` (G25) ? `fin_du_bloc` n'a-t-elle qu'un appelant (`:1296`) ? Sa branche brute (`:1306` et suivantes) interdit-elle bien `br"` aujourd'hui, et la sonde du `'\''` (Story 36-15, B1-1) existe-t-elle ? L'AC-4 promet-il autre chose que ce que D4 fait ?
2. D9 : `grep -rn "/\*" crates/*/src` ne rend-il aucun commentaire de bloc imbriqué ? `'\''` figure-t-il à `post_restore.rs:837-850`, `accounts.rs:6662` et `csv.rs:49`, et `lexique/mod.rs:93-111` cherche-t-il la quote fermante depuis `i + 2` ? Les formes réelles nommées (`lib.rs:32` de `kesh-report`, `pre_upgrade_backup.rs:432`, `parse.rs:736`, `manual.rs:815`, `qr_decode.rs:23-24`, `bootstrap.rs:48`, `config.rs:1661`, `jwt.rs:84` et `:172`, `invoice_email.rs:1074` et `:1081`, `post_restore.rs:824` et `:875`, `kesh-qrbill/texte.rs:110` et `:120`, `kesh-qrbill/pdf.rs:1348`) portent-elles chacune un `#[cfg(test)]` de la forme annoncée ? `lexique/mod.rs` est-il inclus par `#[path]` dans cinq binaires (`grep -rn "tests/lexique" crates/*/tests`, `mod lexique`) ?
3. D6 : recompter les appels de `retry_on_deadlock(`, `retry_on_deadlock_with(`, `retry_app_on_deadlock(`, `retry_with(` hors définitions et commentaires : 83 appels, 27 fichiers (25 `kesh-api`, 1 `kesh-db`, 1 `kesh-seed`) ? Le `maintenant_ms(` de `exchange_rates.rs:1149` et `recuperation.rs:177` est-il tel que décrit ?
4. D1 : `revenue_ids` est-il à `credit_notes.rs:564-567` ? D3 : `JsonRejection` ne se construit-il que par `Json::<T>::from_request` (lire `extractors.rs` et la dépendance axum) ?
5. Tâche 10 (c) : `77-1a-inventaire-regles.md` porte-t-il § 22 en R244-R253, `facturation.tex` porte-t-il des marqueurs `% R###`, `docs/manual/guide-de-redaction.md` § 10 nomme-t-il `scripts/langage-clair.py` ?
6. Le Change Log dit-il vrai (recyclage déclaré, variante simple, aucun finding écarté) ; la ligne « 29 fichiers » de l'entrée P1 est-elle bien reconnue fausse à sa date ?

Les autres axes (le remède lui-même, les décisions de la P1, les traductions, le texte arrêté par Guy) ont été passés en P1 et P2 : **non exercés ici**, à déclarer comme tels. Non exercé d'office : l'exécution, la qualité des traductions de, it, en.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `mariadb`, `sed -i`, ni script du dépôt (`scripts/prepare-release.sh`, `scripts/langage-clair.py` et tout script mutant compris). Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée. Les **deux** premiers axes de la P2 (D4 et D9) sont ceux d'un premier recyclage : la sévérité se déplace vers ce qu'on vient d'écrire.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non exercés (liste exigée : un « 0 finding » sans elle ne compte pas).
