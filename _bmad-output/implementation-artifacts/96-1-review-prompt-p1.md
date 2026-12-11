# Prompt — revue de code P1 de la story 96-1, passe complète

Revue de code adversariale (`bmad-code-review`), contexte frais, en français, de la story 96-1 (#1844) : une facture fournisseur dont le total a plus de deux décimales est refusée à la création d'un lot de paiement.

## À lire

Worktree `kesh-96-1`, branche `story/96-1-lot-reglement-arrondi`. Diff : `git diff d6f4859a3..31bfb4813`. Fiche `96-1-lot-reglement-arrondi.md`. Règles : `CLAUDE.md`. Journaux et capture : `kesh-gate-logs/e96/96-1/`.

Décision de Guy : refuser la facture, avec un message qui dit comment la corriger. Les lots existants ne changent pas.

## Axes, chacun à déclarer exercé ou non exercé

1. Argent : reste-t-il un chemin par lequel un lot neuf contient une facture dont le montant viré diffère du montant dû ? Un lot existant se confirme-t-il, s'annule-t-il et se télécharge-t-il comme avant ?
2. La garde : sa place dans `validate_invoice_for_batch`, l'ordre des refus, la règle d'arrondi unique, la portée par `company_id`, aucune écriture partielle. *Pattern batch* : 200, `failed[]`, code constant, `details`.
3. Message : vrai dans tous les cas où il s'affiche ; le geste de correction qu'il indique est-il possible pour le rôle Comptable, au code et à l'écran ? Quatre langues.
4. Tests : chacun peut-il rougir ? Les trois tests existants adaptés prouvent-ils encore ce qu'ils prouvaient ? La garde de source (mutation d) est-elle solide, ou vraie par construction ?
5. Manuel (`docs/manual/`, `.tex` ; PDF non régénéré sur la branche, à lire aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '` pour trouver les passages devenus faux) et `docs/api-external.md` : chaque règle visible y est-elle, et rien de faux ?
6. Capture : regarde-la.
7. Simplicité et DRY.
8. La fiche dit-elle vrai : décomptes, écarts, File List, notes de version ?

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/e96/96-1/revue-P1.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `mariadb`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Sévérités et réponse

CRITICAL (montant ou écriture faux), HIGH (comportement faux visible, refus sans issue), MEDIUM, LOW ; un cas rare sans effet sur les comptes ni les données est au plus LOW. Réponse en moins de 30 lignes : décompte C/H/M/L, findings avec preuve et correctif, axes exercés ou non.
