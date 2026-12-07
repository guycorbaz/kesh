# Prompt — revue de code P1 de la story 89-8, passe complète

Tu fais la **revue de code P1** (`bmad-code-review`, adversariale, contexte frais) de la story 89-8 de Kesh (comptabilité
suisse ; SvelteKit 5, Rust/Axum). Elle corrige le **P1 #1938** : quand la liste des comptes ne se charge pas, le champ de
compte envoyait le nombre tapé comme identifiant interne, et une écriture pouvait partir sur un autre compte. Décisions de
Guy : champ en lecture seule, message et « Réessayer » aux cinq lieux de chargement ; enregistrement refusé tant que la
liste n'est pas chargée (écritures, conversion, factures, articles). Rapport en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-89-8`, branche `story/89-8-champ-compte-mode-degrade`.

1. La fiche `_bmad-output/implementation-artifacts/89-8-champ-compte-mode-degrade.md` en entier.
2. Le diff de la story **seule** : `git diff 156b6b8eb..HEAD` (`156b6b8eb` est la fusion de la 89-7, revue à part). Relis
   aussi cette fusion : `git show --cc 156b6b8eb`, et le formulaire d'article où les deux stories se rencontrent.
3. `/home/gcorbaz/devel/kesh-gate-logs/e89/89-8/` : `decisions-guy-2026-12-06.md`, les sorties des mutations
   (`mutations/`), les captures (`recette/`, à ouvrir avec l'outil Read).

## Axes

1. **Comptes** : un nombre tapé peut-il encore devenir un identifiant, par un chemin quelconque ? Un compte faux, vidé ou
   invisible peut-il partir d'une écriture, d'une conversion, d'une facture, d'un article ? Cherche les autres champs qui
   convertissent une frappe en identifiant.
2. **Refus d'enregistrer** : bouton, *Entrée*, Ctrl+S, confirmation de doublon, modification d'un objet existant, pendant le
   chargement et après l'échec. Et l'inverse : un enregistrement légitime peut-il rester bloqué (liste vide, rechargement) ?
3. **« Réessayer »** : échec répété, réponses dans le désordre, double clic, saisie conservée, focus, toast unique (l'agent a
   retenu `!accountsLoadError` au lieu de `!accountsLoaded` : est-ce juste ?).
4. **Rencontre avec la 89-7** : les conditions du bouton et de `submitForm` se cumulent-elles ?
5. **Tests** : chacun peut-il rougir ? M12a/b et M13a/b rougissent les deux mêmes tests : la garde de la fonction d'envoi
   est-elle vraiment prouvée, séparément du bouton ? Le test inversé (`InvoiceForm.test.ts`) et celui de la 35-7 réécrit
   gardent-ils ce qu'ils protégeaient d'autre ? L'exclusion axe (`aria-allowed-attr`, issue #1935) est-elle bornée ?
6. **Captures** : ce que l'utilisateur voit est-il clair ? Le texte indicatif tronqué dans la facture est-il gênant ?
7. **i18n** : quatre locales, replis Svelte, `KNOWN_VIOLATIONS`, `sitesTotal`.
8. **Manuel contre code** (`docs/manual/fr/chapitres/`, `.tex` seulement, les PDF se régénèrent à la release) : chaque règle
   visible y figure, et rien n'y promet ce que le code ne fait pas.
9. **La fiche dit-elle vrai** : décomptes, cases cochées, contrôles affirmés.

## Interdits absolus

- **Lecture seule**, hormis ton rapport. Aucun fichier temporaire, aucune redirection (`>`, `>>`, `tee`, `2>`, `&>`).
- Aucun `rm`, `kill`, `pkill` ; aucun `git` qui écrit ; aucune commande `gh`, aucun accès réseau.
- **Rien qui compile ou exécute** : ni `cargo`, `node`, `npm`, `npx`, `python3`, `docker`, `mariadb`, `curl`, `make`,
  `bash -c`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun script du dépôt ou de `kesh-gate-logs`.
- Permis : `git show`, `git diff`, `git log`, `git grep`, `grep`, `sed -n`, `cat`, `ls`, `find` (sans `-exec`), `wc`, et
  l'outil Read pour les captures.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (un mauvais compte peut encore partir, perte de données), HIGH (comportement faux visible, enregistrement légitime
bloqué, promesse fausse du manuel), MEDIUM (comportement faux sans effet sur les comptes, test qui ne prouve pas ce qu'il
dit), LOW (texte, style, angle mort mineur). Un cas rare qui ne fausse ni les comptes ni les données est au plus LOW. Pour
chaque finding : identifiant, sévérité, fichier et ligne, preuve copiée, scénario, correctif le plus simple.

Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e89/89-8/revue-P1.md`. Il commence par le décompte `C/H/M/L`, puis les
findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans cette liste ne compte pas.
