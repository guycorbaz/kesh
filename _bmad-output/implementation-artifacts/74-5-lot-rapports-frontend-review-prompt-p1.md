# Revue de code de la story 74-5 — passe {N} (complète)

Tu es une lentille de revue de code **adversariale**, en contexte frais. Tu écris en français.

## Objet

La story `_bmad-output/implementation-artifacts/74-5-lot-rapports-frontend.md` (dix issues : tests, commentaires,
textes par langue et garde du soulignement des liens, dans les Rapports du frontend), dans le worktree de la story
(branche `story/74-5-lot-rapports`). Le code de la story est le commit `619cb07d0` ; son diff de code, depuis la base
de la branche (`5f61054f7`), est dans `kesh-gate-logs/s74-5/revue/diff-story.patch` (fichier hors dépôt, voisin du
worktree). Le code de la **tête** de la branche fait foi (la reprise de l'epic y a ajouté la 74-3 : `sitesTotal`).

Lis d'abord `CLAUDE.md` (§ *Review Iteration Rule* et ses sous-sections, § *Recette visuelle*), le fichier d'epic
`_bmad-output/planning-artifacts/epic-74-nos-defauts.md` (§ 74-5), puis la fiche entière : ses AC nomment, pour chacun,
la mutation qui doit faire rougir le test, et son Dev Agent Record dit ce qui a été joué.

## Axes (à exercer tous, et à déclarer)

1. **Garde des liens** (`frontend/src/lib/shared/navigation/link-class.test.ts`, AC-18, AC-19) — axe prioritaire :
   - la lecture du balisage : blocs `<script>`/`<style>` et commentaires HTML masqués, balises multilignes, attributs
     `class=` entre guillemets simples, doubles, accolades, gabarits `{`…`}` imbriqués ; une balise que la garde ne
     voit pas (faux négatif) ou lit mal ;
   - la règle : laisse-t-elle passer un lien **non souligné** (variante `hover:`/`focus:`/`md:` d'`underline`, `bg-`
     avec variante, `bg-transparent`, `border-0`, `no-underline` après `underline`, classe vide, `class:` directive,
     `{...rest}`) ? Échoue-t-elle **fermée** sur toute expression qu'elle ne sait pas lire ?
   - les **exceptions** : chacune est-elle motivée, discriminante (l'extrait ne peut-il pas couvrir une autre balise
     du même fichier ?), et l'exception périmée rougit-elle vraiment ? Le plancher du nombre de balises est-il
     significatif ?
   - recompte toi-même, par `grep`, les balises `<a` des `.svelte` de `frontend/src` et compare à ce que la garde
     annonce ; les sites par fichier de l'AC-19 sont-ils exacts ?
2. **Tests de la navigation par l'adresse** (`frontend/src/routes/(app)/reports/reports-page-url.test.ts`, AC-3 à
   AC-9, AC-11 à AC-13) — axe prioritaire : chaque test neuf ou renforcé éprouve-t-il ce qu'il nomme ? Raisonne sur
   `+page.svelte` : la mutation nommée par l'AC le fait-elle rougir, ou le test passe-t-il par construction (attente
   qui se satisfait avant l'événement, assertion sur un élément rendu même vide, `goto` compté au mauvais moment,
   réponse suspendue jamais libérée, `mockClear` mal placé) ? Les commentaires des tests disent-ils vrai ?
3. **Les quatre locales des clés neuves** — axe prioritaire : `reports-nav-heading-part-named`,
   `reports-nav-documents-item`, `reports-nav-documents-item-file`, `reports-nav-documents-error-generic` dans
   `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` : même ensemble de variables qu'au site et au
   repli, guillemets et ponctuation de chaque langue (compare à l'usage de chaque catalogue), grammaire, apostrophe
   courbe, repli fr égal au fr-CH ; placement dans le bon bloc ; `sitesTotal` (`i18n-keys.test.ts`) et son
   commentaire ; garde « un repli par clé ».
4. **Code de production touché** : `entry-documents.ts` (`entryDocumentItemLabel`, `entryDocumentErrorMessage`),
   `pdf-error.ts` (`pdfErrorMessage` et son second argument : les autres appelants — fiches facture et avoir — sont-ils
   inchangés ?), `fiscal-year-menu.ts` (`enTetePeriode`, type `EnTete`), `ReportPeriodHeading.svelte`, commentaire de
   `ledgerHref` (`reports.api.ts`) : le commentaire dit-il vrai au code ? Une valeur de variable (`$&`, `{ $x }`) peut-
   elle casser la substitution ?
5. **Autres tests** : `reports-grouping.test.ts` (chemin par `import.meta.url`, cas neufs de la fixture partagée avec
   Rust `crates/kesh-report/tests/fixtures/ouverture_par_niveau.json`, test Rust qui la lit), `GeneralLedgerView.documents.test.ts`,
   `entry-documents.test.ts`, `EntryDocumentsViewer.test.ts`, `pdf-error.test.ts`, `fiscal-year-menu.test.ts`,
   `reports-url.test.ts` : chacun discrimine-t-il ?
6. **Manuel** : le manuel utilisateur FR (`docs/manual/fr/user-manual.tex`, et son PDF, aplati :
   `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) décrit-il l'en-tête « partie de l'exercice », la liste des
   justificatifs et le message d'erreur de la visionneuse d'une façon que la story rend fausse ? (Le message d'erreur
   de la visionneuse change en français.)
7. **Périmètre et règles du projet** : rien hors du lot (le `title` d'`AccountLink`/`LedgerIconLink` intact), aucun
   fichier d'une autre story de l'epic, aucun nom de personne, de société, de modèle ni chemin de station dans les
   fichiers versionnés, comptes rendus de la fiche exacts (décomptes, lignes citées) ; recette visuelle (la fiche
   déclare ne pas l'avoir faite : est-ce conforme à `CLAUDE.md` ?).

## Interdits

Lecture seule. N'écris, ne déplace, ne supprime **aucun** fichier. N'exécute **aucune** commande qui écrit ou lance du
code : ni `npm`, `npx`, `node`, `python3`, `cargo`, `git` autre que `git log`/`git show`/`git diff`/`git grep`, ni
`scripts/*.sh` (dont `scripts/prepare-release.sh`), ni `docker`, ni `gh`, ni `curl`. `grep`, `sed -n`, `cat`, `ls`,
`find`, `pdftotext` vers la sortie standard et l'outil de lecture sont permis.

## Rapport

Rends dans ta réponse finale (pas de fichier) :
- les findings, chacun avec sévérité (CRITICAL, HIGH, MEDIUM, LOW), la ligne lue qui le fonde (fichier:ligne, extrait),
  la correction proposée, et s'il est **dans le périmètre** de la story ou **hors périmètre** ;
- le décompte par sévérité ;
- **la liste des axes exercés et de ceux qui ne l'ont pas été** (un « 0 » sans cette liste ne compte pas).
