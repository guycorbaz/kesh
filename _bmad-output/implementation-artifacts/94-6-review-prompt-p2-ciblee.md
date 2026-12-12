# Prompt — revue de code P2 de la story 94-6, passe ciblée

Passe ciblée, contexte frais, en français, sur la seule remédiation de la P1 : `git diff 6bfa5e6ef..74d9f1f9a`. La P1 (Opus) a rendu 0/0/2/8 ; son rapport est dans `kesh-gate-logs/e94/94-6/revue-P1.md`, à lire **après** ta propre lecture du diff.

## Axes, chacun à déclarer exercé ou non exercé

1. Chaque commentaire modifié dit-il vrai au code qu'il commente ? Compte toi-même les cas nommés au site 10a de `supplier_invoices_internal_number.rs` et compare-les à `kesh-gate-logs/e94/94-6/d3/S10a.out`.
2. Le diff ne change-t-il que des commentaires et la fiche, sans toucher à une assertion ni à du code de production (`crates/*/src/*`) ?
3. Les deux rouges annoncés (M3r, M15g) : journaux et diffs dans `kesh-gate-logs/e94/94-6/mut/`. Le rouge vient-il de l'assertion nommée ?
4. La fiche : cinq sites de `src` déclarés avec les bonnes lignes, décomptes exacts, textes « À écrire à la fermeture » fidèles au verdict de la P1 pour #1652, #1705 et #1708.
5. Manuel : aucune règle visible ne change ; confirme-le par le diff.

## Interdits

Lecture seule : aucun fichier écrit, pas même temporaire ; aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `python`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Réponse

Moins de 20 lignes : décompte C/H/M/L, findings avec preuve, axes exercés ou non.
