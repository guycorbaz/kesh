# Prompt de la passe de validation P3 ciblée — fiche 77-18 (Configuration)

Passe **ciblée**, **modèle Haiku** (la P2 était Sonnet), **contexte frais**, **une seule lentille** : la cohérence interne de la remédiation de la P2. Ne lis aucun rapport de passe précédent.

## Mission

Juge **le seul commit `76219264d`** (« 77-18 : remédiation de la validation P2 ») sur la branche `story/77-18-admin-configuration`. Donne-toi un diff unique aplati : `git show 76219264d` (le commit ne touche que `_bmad-output/implementation-artifacts/77-18-admin-configuration.md` et `77-18-inventaire-regles.md`). **Rien ne se modifie.**

## Lentille unique : le commit dit-il ce qu'il prétend, sans casser le reste ?

1. **Renvois R###.** Chaque `R###` cité par le diff existe en première colonne de l'inventaire (`grep -nF "| R1111 |" 77-18-inventaire-regles.md`), et la ligne visée dit bien ce que le renvoi prétend (R1111 et R1112 : S11 ; R1039 : renvoie à R1111 ; R1110 : renvoie à R904 pour l'i18n).
2. **Décompte.** La section E de l'inventaire annonce 153 règles (R960 à R1112) : recompte les lignes `| R9[6-9]x |` et `| R1[01]xx |` du tableau C, et la ventilation (104 vraies, 28 manquantes, 11 doublons, 4 promesses, 2 fausses, 2 angles morts, 1 périmée, 1 autre) ; la fiche (section *Contexte relevé*) répète les mêmes nombres.
3. **Doublons F18.** Les sept lignes R990, R993, R998, R999, R1008, R1011, R1012 portent la classe « doublon » et le renvoi ; **vérifie au texte des chapitres** `installation.tex:234, 279, 311, 312`, `premier-demarrage.tex:71, 114, 139, 457`, `prerequis-systeme.tex:157` que la règle y est bien écrite. Un renvoi vers une ligne qui ne dit pas cela est un finding.
4. **Titre de S17 et G2.** Aucun « Réglages » capitalisé ne reste dans la fiche comme titre de section (`grep -nF "Réglages"` ; les occurrences dans le texte de F16 et dans le grep d'AC2 sont attendues).
5. **Lignes de code citées.** Ouvre `config.rs:80-178`, `main.rs:198-216`, `inbox_import.rs:135-143, 220-229, 482-500, 595-613`, `routes/onboarding.rs:39`, `opening_complement.rs:33, 482` : chaque citation du diff dit-elle ce qu'on lui fait dire ?
6. **Plage de numéros.** « R900 à R1112 » partout (en-tête de l'inventaire, fiche), et la 77-24 garde R700 à R899.
7. **Manuel, PDF compris.** Cet axe ne porte ici que sur les chapitres cités à l'axe 3 : lis les `.tex` cités **et** le PDF du manuel d'administration aplati (`pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '`) avant de greper ; un renvoi du diff que le PDF contredit est un finding.

## Interdits

Aucun fichier modifié. Ne lance **ni** `cargo`, `npm`, `make`, `docker`, **ni** `scripts/prepare-release.sh` ni aucun script qui écrit ; aucune écriture sur GitHub ; pas de sous-agent ; ne lis aucun `.env` réel.

## Rendu

Findings triés par sévérité (CRITICAL, HIGH, MEDIUM, LOW), chacun avec fichier, ligne et extrait cité. Tout finding CRITICAL ou HIGH qui affirme une absence se vérifie par `grep -nF` avant d'être rendu. Termine par le **compte C/H/M/L** et la **liste des axes exercés et non exercés** (sans elle, un « 0 finding » ne compte pas comme passe).
