# Prompt : validation P3 de la fiche 96-2 (#1850), passe ciblée

Passe ciblée, contexte frais, en français, **une seule lentille**, sur la seule remédiation de la P2 : le commit qui suit `d6f4859a3` sur `epic/96-corrections-p2`, c'est-à-dire `git diff d6f4859a3..HEAD -- _bmad-output/implementation-artifacts/96-2-versement-prestataire-ecrit-deux-fois.md` (les autres fichiers du commit sont le registre et ce prompt). Modèle recommandé : Haiku (les passes précédentes : P1 Opus, P2 Sonnet) ; donner un diff unique aplati. La P2 (Sonnet) a rendu 0/0/1/7 ; son rapport est dans `kesh-gate-logs/e96/validation-P2-96-1-96-2.md`, à lire **après** ta propre lecture du diff.

## La lentille

**Chaque affirmation ajoutée par la remédiation est-elle vraie au code et au manuel, tel que le dépôt les porte ?** Les affirmations à contrôler, une par une, avec une sortie `grep -nF` ou `sed -n` citée pour chacune :

1. `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex:635` finit-il bien par « La réception n'est \textbf{jamais} comptée deux fois~: ne passez pas d'autre écriture pour elle » ? Les lignes 447 et 639 disent-elles « jamais une règle qui l'écrirait une seconde fois » ? Existe-t-il, dans `import-bancaire.tex` et `reconciliation-bancaire.tex`, **une autre** promesse fausse en « jamais » ou « deux fois » que la fiche a omise (relève par `grep -nE "jamais|deux fois"`, lis chaque occurrence) ? La phrase de remplacement de T5 ne promet-elle que ce que le critère final (a) à (e) fait ?
2. La sortie 2b : `refuse_if_posted_by_provider` n'est-il appelé que par `post_manual` (~`:5610`), `post_split` (~`:6125`) et le lot d'acceptation (~`:2226`) de `crates/kesh-api/src/routes/reconciliation.rs` ? `…/link` (`post_link_transaction`) n'est-il gardé par aucun des trois ? Le rattachement d'une transaction au règlement saisi depuis la fiche d'une facture existe-t-il (`reconciliation_link.rs`) ?
3. Les lignes citées : `lib.rs:634-1264`, `:1264`, `:1148`, `:1182`, `:1167`, `:681`, `:911`, `:1077-1089` ; `reconciliation_cancel.rs:867`, `:908` ; `reconciliation_link.rs:847-855` ; `bank_account.rs:352-361` ; `paypal_reconciliation_e2e.rs:1118-1144`, `stripe_reconciliation_e2e.rs:858-875`, `wise_reconciliation_e2e.rs:2793-2803`, `provider-labels.test.ts:52` et `:71`, `paypal-labels.test.ts:120`. Chacune désigne-t-elle ce que la fiche dit ?
4. L'AC 13 (isolation par société) et ses mutations sont-ils réalisables avec une seule lecture sur trois tables ? Le Change Log dit-il vrai sur ce qui a été corrigé (aucun finding écarté) ?

Les autres axes (le critère final, le message, les modules, le remède lui-même) ont été passés en P1 et P2 : **non exercés ici**, à déclarer comme tels.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non exercés (liste exigée : un « 0 finding » sans elle ne compte pas).
