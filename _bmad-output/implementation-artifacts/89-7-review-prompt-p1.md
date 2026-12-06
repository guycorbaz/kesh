# Prompt — revue de code P1 de la story 89-7, passe complète

Tu fais la **revue de code P1** (`bmad-code-review`, adversariale, contexte frais) de la story 89-7 de Kesh
(comptabilité suisse ; SvelteKit 5, Rust/Axum) : un article dont le taux de TVA a été désactivé s'ouvre avec le champ
TVA vide, un avis et un choix obligatoire ; la liste du Catalogue marque ces articles ; l'écran des taux vide le cache
des taux (#1854, P1, et #1933). Le serveur n'est pas modifié (un test seulement). Rapport en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-89-7`, branche `story/89-7-article-taux-tva-inactif`, tête `9819b04c6`.

1. La fiche `_bmad-output/implementation-artifacts/89-7-article-taux-tva-inactif.md` en entier (décision de conception,
   AC, angles morts assumés, réserve de sûreté, Dev Agent Record).
2. Le diff de la story : `git -C /home/gcorbaz/devel/kesh-89-7 diff origin/main...HEAD` (base : `origin/main`, pas le
   `main` local, qui peut être en retard).
3. Les journaux cités par le Dev Agent Record sous `/home/gcorbaz/devel/kesh-gate-logs/e89/89-7/` (Vitest, mutations
   `mut/`, `e2e-cible.log`) et la recette `recette/` (les PNG se lisent avec l'outil Read).

## Axes

1. **Comptes** : un article à taux désactivé peut-il encore partir sur une facture avec ce taux, ou avec un autre taux
   choisi en silence (le défaut d'origine) ? Chemins : fiche de l'article, création d'une facture depuis le Catalogue,
   ligne de facture, duplication, factures récurrentes s'il y en a. La réserve de sûreté de la fiche tient-elle ?
2. **États de chargement** : taux pas encore chargés, chargement en échec, article ouvert avant l'arrivée des taux,
   réouverture après Annuler — l'avis et le champ vide n'apparaissent-ils qu'à bon escient, et la valeur enregistrée
   n'est-elle jamais écrasée ?
3. **Cache des taux** (#1933) : un seul vidage en tête de `load()`, invalidé après chaque mutation de l'écran des taux ;
   un autre écran peut-il lire un cache périmé ?
4. **Tests** : chaque Vitest et la spec E2E peuvent-ils rougir sur ce qu'ils annoncent ? Les mutations M1 à M8 (et M8
   côté E2E) le prouvent-elles ? L'exclusion de `#form-revenue-account` de l'axe-core (issue #1935) est-elle bornée à ce
   seul champ ?
5. **i18n** : trois clés dans les quatre locales, replis Svelte cohérents, garde `i18n-keys.test.ts` recomptée.
6. **Manuel contre code** (`docs/manual/fr/chapitres/…`, `carnet-d-adresses.tex` et le chapitre du Catalogue ; le PDF
   n'est pas régénéré sur une branche de story) : chaque règle visible (champ vide, avis, choix obligatoire, marque de
   la liste, conditions de paiement) y figure-t-elle, et rien n'y promet ce que le code ne fait pas ?
7. **La fiche dit-elle vrai** : décomptes, cases cochées, gates affirmés (T8 : gate complet et E2E complet non joués).

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucun fichier temporaire ;
  aucune redirection (`>`, `>>`, `tee`, `2>`, `&>`).
- Aucun `rm`, `kill`, `pkill` ; aucun `git` qui écrit (`commit`, `checkout`, `reset`, `stash`, `worktree add`, `push`…).
- **Rien qui compile ou exécute** : ni `cargo`, `node`, `npm`, `npx`, `python3`, `docker`, `mariadb`, `curl`, `make`,
  `xelatex`, `bash -c`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun script du dépôt ou de
  `kesh-gate-logs`. Aucune commande `gh`, aucun accès réseau.
- Permis : `git show`, `git diff`, `git log`, `git grep`, `grep`, `sed -n`, `cat`, `ls`, `find` (sans `-exec`), `wc`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (facture au mauvais taux, écriture fausse, perte de données), HIGH (comportement faux visible, promesse
fausse du manuel sur une règle), MEDIUM (comportement faux sans effet sur les comptes, test qui ne prouve pas ce qu'il
dit), LOW (texte, style, angle mort mineur). Un cas rare qui ne fausse ni les comptes ni les données est au plus LOW.
Pour chaque finding : identifiant, sévérité, fichier et ligne, preuve copiée, scénario, correctif.

Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e89/89-7/revue-P1.md`. Il commence par le décompte `C/H/M/L`,
puis les findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans cette
liste ne compte pas.
