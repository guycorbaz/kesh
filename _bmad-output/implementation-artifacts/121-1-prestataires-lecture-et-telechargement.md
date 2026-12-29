# Story 121-1 : prestataires, lecture des fichiers et téléchargement

Status: review

*Lot de l'Epic 121 (défauts P3 et P4 de nos epics), parti de `main` `2e3df367f` (v0.31.0). Neuf issues lues au code avant toute correction : six corrigées, une retirée (traitée dans un autre epic), deux sorties du lot. Ni migration, ni route, ni champ de réponse, ni code d'erreur neufs.*

## Issues

| Issue | Prio | Verdict |
|---|---|---|
| #1613 | P3 | corrigé |
| #1611 | P4 | corrigé |
| #1612 | P4 | corrigé |
| #1470 | P4 | corrigé |
| #1473 | P3 | corrigé |
| #1627 | P4 | corrigé |
| #1630 | P4 | retirée : traitée dans un autre epic |
| #1480 | P3 | comportement gardé, sur décision du 2026-12-28 |
| #1482 | P4 | sans changement, sur décision du 2026-12-28 |

## Gestes et tests

- **#1613.** `read_records` servait déjà PayPal et Wise ; Stripe gardait sa copie de la boucle et de la troncature, et les trois lecteurs leur collecte d'erreurs. Stripe passe par `read_records` ; la collecte est dans `csv/line_errors.rs` (`LineError`, `LineErrors`). Aucun comportement changé : les tests existants des trois lecteurs passent tels quels.
- **#1611.** Le crate `csv` pose la position d'un enregistrement avant de sauter les fins de ligne qui le précèdent. La boucle commune compte les lignes depuis l'octet où l'enregistrement commence. Test `a_cited_line_is_the_one_of_the_file` chez les trois lecteurs, fins de ligne Unix et Windows ; il remplace le test qui figeait la limite chez Stripe.
- **#1612.** La collecte garde les erreurs des 100 premières lignes fautives, quel que soit leur genre. La mémoire reste bornée (au plus le double du plafond), au lieu de la collecte sans plafond que proposait l'issue. Test `beyond_the_cap_the_first_lines_are_reported` chez les trois lecteurs.
- **#1470.** (1) Une date à barre oblique qui n'existe dans aucun ordre (`02/31`, `13/13`) n'est plus un indice d'ordre : elle est une erreur de date sur sa ligne, même si aucune autre date ne dit l'ordre. Test `a_date_in_no_calendar_is_a_line_error_not_an_order_conflict`. (2) La branche `Err` du crate `csv`, inatteignable depuis un texte décodé, est testée sur des octets : `an_unreadable_record_is_malformed_at_its_line_and_reading_goes_on`. (3) Phrase sur le BOM annotée à la fiche 38-11a.
- **#1473.** Traces `paypal_import.created` et `paypal_download.created` : au plus 100 lignes non terminées, textes coupés (type et statut à 64 caractères), total dans `skipped.notCompletedTotal`. La réponse de l'API les rend toujours toutes. Test `la_trace_borne_les_lignes_non_terminees` ; total relu aussi à l'E2E du téléchargement.
- **#1627.** La phrase dit « au moins un relevé » et « le premier trouvé », dans les quatre langues ; `docs/api-external.md` le précise. Tests : `wise-labels.test.ts`, `wise-import.spec.ts`.
- **#1630.** Corrigée ici, puis retirée à la réunion des lots : un autre epic la traite.

## Issues sorties du lot

- **#1480** : pour un identifiant répété à montants différents, faut-il garder la première ligne (comme le CSV) ou celle qui affecte le solde ? Aucun cas réel ne le dit, et se tromper fausserait le solde en silence. Aujourd'hui Kesh refuse la période et nomme l'identifiant. *Décision du 2026-12-28 : le refus reste ; le manuel le dit.*
- **#1482** : le constat est juste, le remède proposé se discute. Si la première ligne est à zéro et la seconde porte un montant, le remède écarterait la seconde, comptée en doublon ; le code d'aujourd'hui l'importe. *Décision du 2026-12-28 : sans changement.*

## Ajout : le CSV bancaire (#1611)

Le lecteur du CSV **bancaire** (`csv/parser.rs`) avait le même décalage après une ligne vide, pour les erreurs de ligne et pour la transaction avalée par les lignes à ignorer. Il compte maintenant par la même fonction (`LineCounter`). Le numéro ne sert qu'à l'affichage : ni clé de doublon, ni tri. Tests : `a_cited_line_is_the_one_of_the_file` (fins de ligne Unix et Windows ; 0, 1 et 3 lignes à ignorer) et `ubs_fixture_header_8_reports_title_row_at_its_line`, qui figeait la limite de la story 26-1 (ligne 9) et attend maintenant la ligne 10. La phrase du manuel utilisateur sur ce numéro est corrigée (`.tex` seul).

## Relecture P1

Passe sur `2e3df367f...8fcb36ef0` (avant le commit du CSV bancaire, non relu par elle) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW, 1 observation. Les quatre LOW, vérifiés au code, sont corrigés en un lot.

- **L1** : la coupe en cours de collecte (à 200 erreurs) a son test, `trimming_while_collecting_keeps_the_first_lines` ; il rougit si l'on coupe sans trier.
- **L2** : `read_records` ne garde que les 100 premières lignes de mauvaise largeur. Elles arrivent dans l'ordre du fichier : le refus rendu est le même, la mémoire est bornée. Test `malformed_lines_are_capped_while_reading`.
- **L3** : `docs/api-external.md` dit la borne aussi pour le téléchargement PayPal, et que les textes longs sont coupés.
- **L4** : fiches 40-7a et 39-11a annotées, limites levées.
- **Observation, traitée** : les traces `stripe_import.created` et `stripe_download.created` bornent leurs listes par la même fonction que PayPal (`provider_imports::audit_list`) : au plus 100 versements (`payouts`) et 100 versements manuels (`manual_payouts`), totaux dans `payouts_total` et `manual_payouts_total`. Seule différence avec #1473 : aucun texte à couper, ces éléments sont des identifiants et des montants. La réponse les rend toujours tous. Tests `la_trace_borne_les_versements` et `la_trace_borne_les_versements_manuels`.

Laissée telle quelle : la trace Wise liste les entrées ignorées des zips, au plus 64 par archive ; le nombre d'archives n'est borné que par la taille de l'envoi.

## Essais

- **Rouge** : arbre de #1613 (commité ensuite en `f16e033ad`) avec les tests neufs, sans les autres correctifs. 286 exécutés, 278 verts, 8 rouges : les huit tests neufs de #1611, #1612, #1470 (date) et #1473. Les tests existants des lecteurs y passent : ils couvrent #1613.
- **Vert**, au commit `25d50fccb`, tests ciblés seulement : 109 verts sur 109 côté `kesh-import` (trois lecteurs et boucle commune) ; 3 verts sur 3 côté `kesh-api` (trace bornée, import et téléchargement PayPal).
- **CSV bancaire** : les deux tests ci-dessus rouges sur `8fcb36ef0` ; après correctif, 68 verts sur 68 (`csv::parser`).
- **Relecture P1** : quatre tests neufs rouges avant correctif (L1 : tri retiré de la coupe, puis rétabli) ; après, 44 verts sur 44 côté `kesh-import`, 6 sur 6 côté `kesh-api` (traces bornées PayPal et Stripe, import et téléchargement).
- **Front** : Vitest 269 verts (12 fichiers : Wise, PayPal, réglages, garde des clés i18n) ; `npm run check` 0 erreur ; `lint-i18n-ownership` vert.
- **Non joués ici** : clippy, gate complet, E2E (`wise-import.spec.ts` adaptée), captures. Ils se jouent sur la fusion des lots.

## Notes de version

- Import PayPal, Wise et Stripe : quand un fichier est refusé, le message cite la bonne ligne, même si le fichier contient des lignes vides, et les erreurs montrées sont celles du début du fichier.
- Import d'un relevé bancaire CSV : le message d'erreur cite la bonne ligne, même après des lignes vides.
- Import PayPal : une date impossible (par exemple 02/31) est signalée sur sa ligne, au lieu d'un message sur l'ordre du jour et du mois.
- Import Wise : quand un relevé a déjà été importé, le message précise qu'il nomme le premier trouvé.
- Journal d'audit : la trace d'un import PayPal ne grossit plus avec le nombre de lignes non terminées ; elle en donne le total.
- Journal d'audit : de même pour les versements d'un import ou d'un téléchargement Stripe.
