# Prompt — revue de code P2 ciblée de la story 96-9 (Sonnet, une lentille)

Contexte frais, en français. Une seule lentille : **la remédiation de la revue P1 (0/0/1/3)**, et rien d'autre. Seul objet : le diff du dernier commit de la branche `story/96-9-lot-factures-deja-en-lot` (`git diff HEAD~1..HEAD`). Fiche `96-9-lot-factures-deja-en-lot.md` (D3, T5, Change Log). Règles : `CLAUDE.md`.

## Ce que la remédiation devait faire

- M1 : le paragraphe du manuel (`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, section des paiements fournisseurs, après l'étape 1) dit que seule une facture déjà dans un lot « Créé » (téléchargé ou non) est grisée, et que les factures retenues (lot confirmé ; lot annulé dont le fichier avait été téléchargé ou d'état inconnu) ne le sont pas et sont refusées à l'envoi. T5 de la fiche dit la même chose.
- L1 : ce paragraphe a cinq phrases au plus, aucune de plus de 25 mots, et ouvre par « Dans la liste des factures à payer ».
- L2 : l'import local redondant de `OPEN_BATCH_LINE_SQL` est retiré de `list_filtered` (`crates/kesh-db/src/repositories/supplier_invoices.rs`) ; l'import de tête de module suffit.
- L3 : `crates/kesh-db/tests/supplier_invoices_repository.rs`, test `s969_liste_ne_rend_pas_ce_que_le_predicat_ne_retient_pas` : deux lots annulés non libérés retenus (fichier téléchargé ; `suivi: false`), sonde `HOLDING_BATCH_LINE_SQL` à 1, champ `None`.

## Axes, chacun à déclarer exercé ou non exercé

1. Le texte du manuel est-il vrai au code (`OPEN_BATCH_LINE_SQL`, `HOLDING_BATCH_LINE_SQL`, `payment_batches.rs`) pour chaque cas nommé ? Lire le `.tex` et, aplati, tout PDF existant du manuel : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`. Une autre phrase du manuel contredit-elle le grisé ?
2. Langage clair : compter phrases et mots à la main, sans script.
3. Le retrait de l'import compile-t-il sans masquer un autre `use` (grep `-nF` de `OPEN_BATCH_LINE_SQL` dans le fichier) ?
4. Les deux nouveaux cas de L3 peuvent-ils rougir (mutation par la pensée : que se passe-t-il si la sous-requête perd son `status = 'generated'` ?) ; la sonde est-elle juste ?
5. Propagation : grep de la formule « retenue par un lot confirmé, téléchargé ou… » dans fiche, notes de version, `docs/api-external.md`, commentaires, catalogues.

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/s96-9/revue-P2-ciblee.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `python3`, `docker`, `mariadb`, `make`, `sed -i`, ni script du dépôt (`scripts/prepare-release.sh`, `scripts/langage-clair.py` compris). Aucune redirection hors le rapport. Toute affirmation de présence ou d'absence s'appuie sur un `grep -nF` ou `sed -n` cité.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve et correctif, **axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas).
