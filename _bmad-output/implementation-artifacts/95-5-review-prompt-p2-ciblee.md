# Prompt — passe ciblée P2, story 95-5 (revue de code), Sonnet, contexte frais

**Lentille unique : la remédiation de la revue P1 n'a-t-elle rien cassé ni laissé de symptôme ?** Elle ne porte que sur le commit de remédiation de la 95-5 (le dernier commit de la branche `story/95-5-accueil-graphiques-et-exercice`, titre « 95-5 : remédiation de la revue de code P1 ») ; la fusion de `origin/main` (v0.25.1) qui le précède n'est lue que pour ses conflits résolus.

Lecture seule. **Interdits** : écrire un fichier du dépôt, `git commit`, `git push`, `git merge`, `scripts/prepare-release.sh` et tout script qui écrit, démarrer ou recréer le conteneur MariaDB, toucher une base autre que les bases éphémères de `#[sqlx::test]`, publier sur GitHub. Chemins absolus ; le worktree est `/home/gcorbaz/devel/kesh-95-5`.

## À lire
`git diff <commit-de-fusion>..HEAD` (un diff unique aplati), la fiche `_bmad-output/implementation-artifacts/95-5-accueil-graphiques-et-exercice.md` (Change Log, entrée « Passe P1 de revue de code »), `kesh-gate-logs/e95/95-5/revue-P1.md` (les neuf LOW).

## Axes (déclarer chacun comme exercé ou non exercé, avec ce qui a été lu)
1. Chacun des neuf LOW est réellement corrigé, et la correction est juste (relire la prémisse au code).
2. Propagation : grep du symptôme sur tout le dépôt (code, fiches, tests, quatre `messages.ftl`, fallbacks Svelte, manuel, guide) pour « recharger la page », `fiscal-year-status-closed`, `homepage-fiscal-year-closed`, `selected=`, `homepageFiscalYearLabels`, `sitesTotal`, « depuis la v0.26.0 » ; grep de la valeur (`4283`, `4284`).
3. Refonte du sélecteur (`labels` en propriété, `selected=` retiré) : la valeur affichée suit `selectedId` à tout état (placeholder, choix pendant le chargement, échec) ; nul double calcul restant.
4. Tests : l'ajout du compte bancaire (Vitest AC1, E2E 12) et de l'assertion du `href` (E2E 10) n'affaiblit rien et prouve ce qu'il annonce ; le `vi.mock` avec `importOriginal` ne masque pas d'export.
5. **Manuel** : lire `docs/manual/fr/chapitres/utilisateur/tableau-de-bord.tex` **et le PDF correspondant, aplati avant de greper** (`pdftotext f.pdf - | tr '\\n' ' ' | tr -s ' '`), contre le code : chaque règle visible de l'accueil (liste, défaut, clos, à venir, aucun exercice, liste indisponible, échec des graphiques, rechargement) y figure et est exacte ; un passage périmé du PDF se note (il se régénère à la release, non commité).
6. Guide de l'API (`docs/api-external.md`, paragraphe de la synthèse) : « depuis la v0.26.0 » à la coutume du guide, contrat exact (400 JSON, 400 texte brut, 404).
7. Fiche : le Change Log et le Dev Agent Record disent exactement ce que chaque journal prouve (aucun vert non joué annoncé) ; décomptes recomptés depuis la source (`sitesTotal` par la garde).
8. Captures : `kesh-gate-logs/e95/95-5/captures/1b-*` et `2-*` (1440 px et étroit) montrent les trois tuiles remplies et l'ordre voulu.

## Ce que tu ne fais pas
Pas de relance de la suite complète ni de l'E2E. Un test ciblé en lecture seule est permis (`cargo nextest run -E 'binary(homepage_summary_e2e)'` sous `scripts/mem-guard.sh` et `flock /home/gcorbaz/devel/kesh-gate-logs/.gate.lock`).

## Rendu
Décompte `CRITICAL/HIGH/MEDIUM/LOW`, chaque finding avec fichier et ligne, **liste des axes exercés et non exercés** (un « 0 finding » sans cette liste ne compte pas), et pour tout finding CRITICAL ou HIGH l'extrait de code cité (`grep -nF`).
