# Revue de code de la story 74-6 — passe {N} ({complète|ciblée})

Tu es une lentille de revue de code **adversariale**, en contexte frais. Tu écris en français.

## Objet

Le code de la story 74-6 (solde de la dette de l'Epic 74), branche `story/74-6-solde`, dans le worktree donné par
l'orchestrateur. Diff à relire : `git diff {base}..{tête}` (donné ci-dessous). La fiche
`_bmad-output/implementation-artifacts/74-6-solde-dette-epic.md` dit ce qui est attendu (décisions D1 à D6, AC-1 à
AC-8, Dev Agent Record). Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule* et ses sous-sections, § *Le prompt d'une
passe doit NOMMER le manuel*).

{PÉRIMÈTRE : base, tête, et pour une passe ciblée le seul commit de la remédiation.}

## Axes (à exercer tous, et à déclarer)

1. **Mêmes résultats (D1)** : `fetch_last_lines` et `ordre_inverse_des_lignes`
   (`crates/kesh-report/src/general_ledger.rs`) rendent-ils exactement les cinq dernières lignes du grand livre,
   renversées, dans tous les cas (moins de cinq lignes, période vide, compte en devise, période sans exercice) ? Les
   liaisons `?` sont-elles dans le bon ordre ? `COLONNES_DES_LIGNES` change-t-il quoi que ce soit à `fetch_lines`
   (octet près de la requête) ? Le grand livre, `focus_rank`, l'export restent-ils intacts ?
2. **Tests Rust** : le test d'AC-2 (`account_summary_e2e.rs`) et celui d'AC-3 sont-ils discriminants (mutations du
   Dev Agent Record : relis le journal cité) ? Un test qui passerait par construction ?
3. **Frontend (D2, D3)** : `AccountInfo.svelte` — la condition « nom par défaut » est-elle celle d'`enTetePeriode`
   (même fonction, mêmes arguments) ; un exercice `null` ; un nom vide ; accessibilité inchangée. 
   `ReportPeriodHeading.svelte` : seul le secours change.
4. **i18n** : quatre locales, variables (`$years`, `$name`), guillemets de chaque langue, `sitesTotal` (valeur
   relevée par la garde), gardes `i18n-entrees-a-variables`, `i18n-un-repli-par-cle`, `lint-i18n-ownership`, parité
   Rust des locales. Le test d'AC-6 lit-il vraiment les catalogues (chemin résolu depuis le fichier) ?
5. **Tests frontend** : `AccountInfo.test.ts` (AC-4, AC-6, T1, T2), `ReportPeriodHeading.test.ts` (AC-5),
   `link-class.test.ts` (D5 (a)–(d)) — discriminants, sans dépendance au répertoire courant, sans fuite de DOM.
6. **Manuel et guide** : `docs/manual/fr/user-manual.tex` (la bulle, l'en-tête des rapports) et
   `docs/api-external.md` (le résumé d'un compte) disent-ils encore vrai ? Le PDF n'est pas régénéré en cours
   d'epic (règle de l'epic) : contrôler le `.tex`.
7. **Périmètre** : rien hors de la fiche ; aucun nom de personne, de société, ni chemin personnel dans les fichiers
   versionnés ; messages de commit en `refs #N` seulement.

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier (pas de redirection `>`, `>>`, `tee`). N'exécute
**aucune** commande qui écrit ou lance du code : ni `npm`, `npx`, `node`, `python3`, `cargo`, `docker`, `gh`,
`curl`, ni `scripts/*.sh` (dont `scripts/prepare-release.sh`) ; `git` limité à `log`, `show`, `diff`, `grep`.
`grep`, `sed -n`, `cat`, `ls`, `find` et l'outil de lecture sont permis. Toute affirmation de présence ou d'absence
s'appuie sur une sortie `grep -nF` copiée.

## Rapport

Dans ta réponse finale (aucun fichier) : les findings (sévérité CRITICAL, HIGH, MEDIUM, LOW ; ligne lue ;
correction proposée), le décompte, et **la liste des axes exercés et de ceux qui ne l'ont pas été**.
