# Prompt — revue de code P2 de la story 89-7, passe ciblée, une lentille

Tu relis, en **passe ciblée** (`CLAUDE.md` § *La passe ciblée*), **la remédiation de la revue P1** de la story 89-7
(taux de TVA désactivé d'un article : champ vide, avis, choix obligatoire, marque de la liste, cache des taux ; Kesh,
SvelteKit 5). Contexte frais, rapport en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-89-7`.

1. **Les commits ciblés** : `git show ee8896cee` (commentaire de `vat-rates.store.svelte.ts`, spec E2E
   `products-vat-disabled.spec.ts`, test Vitest « pendant le chargement puis en échec », test Rust
   `renaming_with_disabled_vat_rate_is_still_rejected`, manuel `carnet-d-adresses.tex`) et `git show a05c7d22a` (fiche).
2. Les journaux sous `/home/gcorbaz/devel/kesh-gate-logs/e89/89-7/` : `mut/M1-e2e.log`, `mut/M3-e2e.log`,
   `mut/L6-M1.log`, `e2e-cible-complet.log` ; les captures `recette/1-avant-main-fiche-taux-remplace-en-silence.png` et
   la capture 4 reprise (outil Read).
3. Le rapport P1 `/home/gcorbaz/devel/kesh-gate-logs/e89/89-7/revue-P1.md`, **après** ta propre lecture.

## Axes

1. **Les tests renforcés** (L-6 Vitest, L-7 Rust) prouvent-ils ce qu'ils annoncent ? Le contrôle positif de L-7 (même
   `PUT` avec un taux actif → 200) est-il réellement le même corps ? Le journal de L-6 rougit-il pour la bonne raison ?
2. **Mutations E2E** M1 et M3 : rouges sur l'assertion qui compte, fichiers restaurés ?
3. **Manuel contre code** : la phrase ajoutée à `carnet-d-adresses.tex` (taux jugé par sa valeur) est-elle exacte au
   code (`products/+page.svelte`, calcul de `vatRateDisabled` et de la marque) ?
4. **Commentaire du store** : exact sur les appelants de `resetVatRatesCache()` (`git grep -n resetVatRatesCache`) ?
5. **La fiche dit-elle vrai** : chaque contrôle affirmé se lit-il tel quel dans les journaux ? Le gate complet et l'E2E
   complet ne doivent pas être déclarés joués.

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucune redirection.
- Aucun `git` qui écrit ; rien qui compile ou exécute (`cargo`, `npm`, `node`, `npx`, `python3`, `bash -c`, `sed -i`,
  scripts du dépôt ou de `kesh-gate-logs`, **`scripts/prepare-release.sh`**) ; aucune commande `gh`, aucun réseau.
- Permis : `git show/diff/log/grep`, `grep`, `sed -n`, `cat`, `ls`, `find` (sans `-exec`), `wc`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (facture au mauvais taux, écriture fausse), HIGH (comportement faux visible, promesse fausse du manuel),
MEDIUM (test qui ne prouve pas ce qu'il dit, affirmation fausse sur un contrôle), LOW (texte). Rapport unique :
`/home/gcorbaz/devel/kesh-gate-logs/e89/89-7/revue-P2-ciblee.md`, qui commence par le décompte `C/H/M/L`, puis les
findings (identifiant, sévérité, fichier et ligne, preuve copiée, correctif), puis **la liste des axes exercés et de
ceux qui ne l'ont pas été**.
