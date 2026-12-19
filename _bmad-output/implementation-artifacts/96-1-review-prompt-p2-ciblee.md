# Prompt — revue de code P2 de la story 96-1, passe ciblée

Passe ciblée, contexte frais, en français, sur la seule remédiation de la P1 : `git diff 18c46d8d4..HEAD` (18c46d8d4 est la fusion de `main` v0.25.1 dans la branche ; ne relis pas ce qui vient de `main`). La P1 (Opus) a rendu 0/0/2/5 ; son rapport est dans `kesh-gate-logs/e96/96-1/revue-P1.md`, à lire **après** ta propre lecture du diff.

## Axes, chacun à déclarer exercé ou non exercé

1. Le test `les_lignes_du_lot_gardent_le_montant_brut` est supprimé : la preuve « la ligne d'un lot neuf porte le montant de la facture » vit-elle encore (`create_batch_accepts_valid_invoices`) ? Les deux autres tests adaptés (`generate_pain001_xml_arrondit_les_montants_a_quatre_decimales`, `un_lot_existant_garde_son_total`) prouvent-ils encore ce que leur nom annonce ? Les commentaires de `lot_a_demi_centimes` et de `une_facture_au_centime_reste_acceptee` (confirmation et solde de banque ajoutés) disent-ils vrai ?
2. AC 5 : la ligne du lot est forgée à 100.0040 ; `InstdAmt` 100.00 ne vaut-il plus que par l'arrondi du fichier ? Le crédit de banque reste-t-il à 100.0040 ?
3. Manuel, `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, § *Une facture fournisseur au total sous le centime* : chaque phrase du paragraphe « Dans un lot pain.001, Kesh la refuse » est-elle vraie au code (`grouped_settlements.rs`, `pay_supplier_invoices_in_tx` ; `pay` depuis la fiche ; la réconciliation ne propose jamais la facture) ? Toute règle visible y est-elle écrite (refus, motif, ordre des gardes, droits, lot déjà créé, écart du paiement hors lot) ? Le PDF `user-manual.pdf`, aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '`, n'est pas régénéré sur la branche : vérifie seulement qu'aucun autre passage ne contredit le texte neuf. Greper aussi `lisible, payable`, `sont créées` et `payables` dans `docs/` (manuels, `api-external.md`).
4. `mise-a-jour-de-kesh.tex` : la phrase de la 0.17.0 est-elle vraie, sans mention de version nouvelle ?
5. Frontend : commentaires de `payment-batch-helpers.ts` (« Deux de ces libellés ») et ordre du commentaire MEDIUM-4 dans `payment-batch-helpers.test.ts` ; décomptes `sitesTotal` (4280) et `CLES_RELEVEES` (528) inchangés par la fusion.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non.
