# Prompt de la passe ciblée P4 — remédiation de la scission 77-10a / 77-10b

Passe **ciblée**, **modèle Haiku**, **contexte frais**, **une seule lentille** : la cohérence interne des deux fiches après la remédiation de la passe ciblée (Sonnet, 0/0/2/5). Tu ne lis que le diff du **dernier commit de la branche** (`git show HEAD`, à aplatir en un seul diff) et les fichiers qu'il touche :
`_bmad-output/implementation-artifacts/77-10a-import-bancaire.md`, `77-10b-prestataires-paiement.md`, `sprint-status.yaml`. Tu ne relis ni le code ni les manuels, sauf pour vérifier une citation.

## Ce que le commit a changé (à vérifier, pas à croire)

1. 77-10a : tâche de déplacement T0 (par ancres `\subsection{Comptes Wise}` ... `\subsection{Détection des doublons}`, puis `\subsection{Comptes PayPal}` ... fin de fichier), seules retouches permises : retrait de `FEE-TRANSFER` (#1665) et de « pas encore » ; encadré « À revoir » en tête du chapitre neuf ; AC2 contrôle `comptes-prestataires.tex`.
2. 77-10a : restes d'avant la scission retirés (tableau F1, F6, angles morts R416/R417) ; tâches renumérotées T0 à T7 sans trou.
3. 77-10b : P3 déjà fait par la 77-10a ; reste P1, P2, P4, P5 et le retrait de l'encadré (T3) ; relevé des redites confié à la 77-10a (T6).
4. `sprint-status.yaml` : ligne 77-10a.

## Axes (déclare pour chacun : exercé ou non exercé)

- **A1 Numérotation** : `grep -noE "\bT-?[0-9]\b"` sur la 77-10a hors Change Log : chaque renvoi à une tâche vise la bonne tâche après renumérotation ; aucun trou ; la 77-10b renvoie bien à « 77-10a (T0) » et « 77-10a (T6) ».
- **A2 Restes de la scission** : aucune trace de R2xx, R3xx, R4xx, PayPal-blocs P/S/W ou R416/R417 dans la 77-10a hors renvois à la 77-10b ; `grep -nE "R[234][0-9]{2}"`.
- **A3 Cohérence entre fiches** : qui retire `FEE-TRANSFER`, qui retire « pas encore », qui retire l'encadré, qui dresse le relevé des redites : un seul propriétaire à chaque fois ; pas de contradiction avec les AC et tâches de la 77-10b.
- **A4 Ancres** : les deux ancres de T0 existent-elles dans `docs/manual/fr/chapitres/utilisateur/import-bancaire.tex` (`grep -nF`) et le bloc entre elles ne contient-il pas la section « Détection des doublons » ni « Rejet partiel » ? `sec:doublons-kesh` reste-t-il hors du bloc déménagé ?
- **A5 Décomptes** : ceux qui ont bougé (112, 62, 8, 33) sont cohérents avec `77-10a-inventaire-regles.md` et `77-10b-inventaire-regles.md` (`grep -c '^| R'`).
- **A6 YAML** : `python3 -I -c` avec `yaml.safe_load` sur `sprint-status.yaml` en lecture seule ; la ligne 77-10a dit l'état réel.

## Interdits

Aucun fichier modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit ; aucune écriture sur GitHub ; pas de sous-agent ; aucun `git push`, `git merge` ; rien lu dans `~/kesh/`.

## Rendu

Findings par sévérité avec fichier et ligne, preuve citée (`grep -nF` pour toute affirmation d'absence) ; **compte C/H/M/L** ; **axes exercés et non exercés** (sans cette liste, « 0 finding » ne compte pas).
