# Prompt — revue de code P1 de la story 95-5, passe complète

Revue de code adversariale (`bmad-code-review`), contexte frais, en français, de la story 95-5 (#1950, #1951) : graphiques de l'accueil avant les tuiles, choix de l'exercice affiché.

## À lire

Worktree `kesh-95-5`, branche `story/95-5-accueil-graphiques-et-exercice`. Diff : `git diff f84369157..8bbe2cc66`. Fiche `95-5-accueil-graphiques-et-exercice.md`. Règles : `CLAUDE.md`. Journaux et captures : `kesh-gate-logs/e95/95-5/`.

Décisions de Guy : les graphiques d'abord, puis « Dernières écritures », « Factures ouvertes » et « Comptes bancaires » ; un choix d'exercice pour les graphiques ; par défaut l'exercice en cours, ou le précédent si celui du jour n'est pas créé.

## Axes, chacun à déclarer exercé ou non exercé

1. Serveur : règle de défaut (date de Zurich, exercice clos, à venir, trou entre deux exercices, aucun exercice), portée par `company_id`, refus des deux paramètres, réponse sans paramètre inchangée octet pour octet, droits (Consultation, clé d'API, MCP).
2. Chiffres : les montants des graphiques de l'exercice choisi sont-ils ceux du compte de résultat du même exercice, clôture et `asOf` compris ?
3. Écran : réponses arrivées dans le désordre, échec puis nouvel essai, liste en échec, liens des cartes, accessibilité (libellé, clavier), écran étroit.
4. Tests : chacun peut-il rougir sur ce qu'il annonce ? Tests existants modifiés : affaiblis ou non ? Mutations crédibles ?
5. Manuel (`docs/manual/`, `.tex` ; PDF non régénéré sur la branche, à lire aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '` pour trouver les passages devenus faux), `docs/api-external.md`, quatre langues : chaque règle visible y est-elle, et rien de faux ?
6. Captures : regarde-les toutes ; défaut visible, texte tronqué, ordre faux ?
7. Simplicité et DRY : code de trop, fonctions en double.
8. La fiche dit-elle vrai : décomptes, écarts, File List, notes de version ?

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/e95/95-5/revue-P1.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `mariadb`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Sévérités et réponse

CRITICAL (chiffre faux, fuite entre sociétés), HIGH (comportement faux visible), MEDIUM, LOW ; un cas rare sans effet sur les comptes ni les données est au plus LOW. Réponse en moins de 35 lignes : décompte C/H/M/L, findings avec preuve et correctif, axes exercés ou non.
