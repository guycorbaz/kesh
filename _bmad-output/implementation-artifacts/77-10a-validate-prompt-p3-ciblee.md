# Prompt de la passe de validation P3 ciblée — fiche 77-10 (Import bancaire)

Passe **ciblée**, **modèle Haiku**, **contexte frais**, sur **le seul commit de la dernière remédiation** (celui qui suit la P2 ; tête de la branche `story/77-10a-import-bancaire`). Une seule lentille : **le patch est-il juste, complet et cohérent ?**
Donne-toi un diff unique aplati : `git diff HEAD~1 HEAD -- _bmad-output/implementation-artifacts/` (lecture seule). La P2 (Sonnet) a rendu 0/0/1/7.

## Ce que le patch prétend faire (à vérifier un par un)

1. **M1** : `T8` corrige `docs/manual/fr/chapitres/utilisateur/comptabilite-multi-devises.tex:78` (l'exception du lien d'un compte en devise ne vaut pas que pour PayPal : `crates/kesh-api/src/routes/bank_accounts.rs:505-512`) ; un recoupement 77-7 est ajouté. Relis les lignes de code et la phrase du chapitre.
2. **L1** : 41 lignes « (à relever) » partout (`grep '^| R' 77-10a-inventaire-regles.md | grep -c "(à relever)"`) ; plus de « 55 » ni de « signal de splitting » dans la fiche ni dans la ligne 77-10 de `sprint-status.yaml` (`grep -nF`).
3. **L2** R409 sans nombre ; **L3** T1 reprend `sec:doublons-kesh` dans B3 et T4 ne déplace rien ; **L4** P8 « deux fois dans le PDF » (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' ' | grep -oF "dans cette version" | wc -l`) ;
   **L5** R052 ; **L6** R068 « garde, B4 (sans nom de banque ; Q2) » ; **L7** ligne B10 de F1.
4. **Change Log** : une ligne P2, sans contredire les lignes P1 ; `yaml.safe_load` de `sprint-status.yaml` passe.
5. **Propagation** : greper le symptôme corrigé (« PayPal et Stripe » comme exception de devise, « 42 lignes », « 55 », « trois fois ») sur tout `docs/manual/fr` et la fiche ; un site oublié est un finding.

## Axes à déclarer (exercés ou non exercés, avec preuve)

A. exactitude de chaque correction contre le code ; B. cohérence interne des décomptes ; C. propagation du symptôme ; D. Change Log et `sprint-status.yaml`.

## Interdits

Aucun fichier modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, ni `scripts/prepare-release.sh` ni aucun script qui écrit ; aucune écriture sur GitHub ; pas de sous-agent ; aucun `git push`, `git merge` ; rien lu dans `~/kesh/` ;
aucune donnée réelle. Lecture seule : `grep -nF`, `git diff`, `git show`, `pdftotext`.

## Rendu

Findings par sévérité avec fichier, ligne, preuve citée (`grep -nF` obligatoire pour toute affirmation d'absence), correction proposée ; **compte C/H/M/L** ; **axes exercés et non exercés** (sans cette liste, « 0 finding » ne compte pas).
