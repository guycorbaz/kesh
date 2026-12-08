# Revue de code P1 — story 77-23 (modèle : Opus, contexte frais)

Tu relis, en lecture seule, la réécriture de deux chapitres du manuel d'administration : `docs/manual/fr/chapitres/administration/monitoring-et-logs.tex` et `conformite-legale-suisse.tex`, plus la note de `a-propos-de-ce-manuel.tex` et les entrées d'annexe de `utilisateur/annexes.tex` (0.17.7, 0.18.0, 0.19.0, 0.20.0). Compare la tête de la branche `story/77-23-admin-monitoring-conformite` à `main`.

Lis d'abord : `docs/manual/guide-de-redaction.md`, la fiche `77-23-admin-monitoring-conformite.md` et l'inventaire `77-23-inventaire-regles.md` (dont la section finale règle -> marqueur).

## Axes (déclare pour chacun : exercé ou non exercé)
1. **Chaque règle de l'inventaire contre le texte** : pour chaque ligne « garde » (marqueurs R001-R054 et R201-R259), le texte dit-il la règle, sans l'altérer ? Chaque règle retirée est-elle bien absente ?
2. **Chaque règle contre le code** : relis au code (`logging.rs`, `routes/health.rs`, `mcp/reseau.rs`, `company_invoice_settings.rs` et son dépôt, `invoice_settlements_write.rs`, `grouped_settlements.rs`, `bank_accounts.rs`, compose, plans `kesh-core/assets/charts`). Cherche les affirmations fausses, les bornes omises, les refus sans cause.
3. **Promesses** : aucune garantie, aucun avis, aucune citation de loi, aucun nom de tiers, aucune version, aucun numéro d'issue.
4. **Langage clair** : phrases, paragraphes, trois parties, glossaire (`python3 scripts/langage-clair.py mesure|structure|glossaire --lignes 1-999 ...`).
5. **Gardes** : `textes_coherents` (G18 : fragment « Avec plusieurs sociétés activées, chaque requête écrit », G19, G26, G29), étiquettes conservées, aucun `\ref` vers le manuel utilisateur.
6. **Manuel, PDF compris** : compile hors du dépôt, sous `/home/gcorbaz/devel/kesh-gate-logs/`, trois passes ; aplatis `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` avant de greper ; cherche toute contradiction avec le code dans les autres chapitres d'administration.
7. **Recoupements** : renvois justes (`sec:logs-fichier`, `sec:mcp-filtre`, `sec:conformite-audit`, `sec:test-restauration`, `sec:sauvegarde-automatique`).
8. **Rendu** : relis les pages rendues en image (tableaux, intertitres, débordements).

## Interdits
Aucun fichier écrit dans le dépôt ; aucune commande qui écrit (`scripts/prepare-release.sh`, `make` dans le dépôt, `git commit`, `git push`) ; ne modifie pas `securite.tex` ; aucun PDF commité ; aucun sous-agent. Si une commande est refusée, ne la contourne pas et dis-le.

## Rendu
Findings classés CRITICAL / HIGH / MEDIUM / LOW avec fichier, ligne et preuve citée (pour un finding d'absence, vérifie par `grep -nF`). Termine par la liste des axes **exercés et non exercés** ; un « 0 finding » sans cette liste ne compte pas.
