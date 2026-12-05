# Story 74-3 — prompt de la revue de code, passe 2 (complète)

*Versionné à côté de la fiche (`CLAUDE.md` § La passe ciblée : le prompt d'une passe se versionne). Les chemins
sont relatifs : `<worktree>` est le worktree de la story, `<journaux>` le répertoire des journaux de gate de
l'epic (`kesh-gate-logs/epic-74/74-3/`, hors dépôt). L'orchestrateur les remplace par leurs valeurs au lancement.*

---

Tu es une lentille de **revue de code adversariale**, passe 2 (complète), de la Story 74-3 du projet Kesh
(comptabilité suisse ; Rust/Axum, SvelteKit, MariaDB). Contexte frais. Réponds en français.

- Fiche : `<worktree>/_bmad-output/implementation-artifacts/74-3-sous-total-capitaux-propres.md` (décisions D1–D8,
  AC1–AC9).
- Règles du projet : `<worktree>/CLAUDE.md` (§ Review Iteration Rule et ses sous-sections).
- **Diff à revoir** : `git -C <worktree> diff 5f61054f7..15cc54d86` (les commits propres de la story ; le commit de
  code est `d208b77dd`, la remédiation de la passe 1 `15cc54d86`). Lis aussi le code autour des sites touchés, pas seulement le diff.

Objet de la story (#1827, point 3) : au bilan par groupes, le montant d'un groupe des capitaux propres ne somme que
les comptes ; le résultat reporté calculé et le résultat de l'exercice s'ajoutent après lui jusqu'au total. La story
qualifie ces lignes « (comptes seuls) » au rendu — écran (quatre locales), PDF, CSV — et précise la description de
l'outil MCP `kesh_bilan`, sans changer aucune réponse JSON ni la sortie de l'outil.

## Passe précédente

La passe 1 (`<journaux>/review-p1.md`, 0/0/1/5) a relevé un renvoi `\S\ref` corrompu dans le manuel utilisateur, un
nom de groupe propre au plan PME, « Depuis l'Epic 74 » dans `docs/api-external.md`, un commentaire de test détaché,
deux doc-comments du PDF et une assertion de troncature trop lâche ; tout est remédié par `15cc54d86`. **Relis cette
remédiation** (`git show 15cc54d86`) comme un axe à part entière (axe 0), puis refais les dix axes ci-dessous avec un
regard neuf : ne te contente pas de confirmer la passe 1.

## Axes à exercer (tous ; cite la ligne lue, `grep -nF` à l'appui)

1. **La règle à toute profondeur.** `porte_montant_de_groupe` (Rust) et `showsGroupAmount` (TS) disent-elles la même
   chose que `porte_montant` / `showsAmount`, pour chaque genre × position × ouvert/fermé × profondeur ? Cas : groupe
   dissous ou non (« 2 Passifs » racine sans dette), groupe fermé par `NiveauDetail::Niveau(n)` ou par la liste des
   groupes fermés, solde propre d'un groupe (`Propre`), compte, ligne en devise, compte miroir, section vide. La
   qualification est-elle limitée à la section Capitaux propres du **bilan** partout (PDF, CSV, écran), et jamais
   aux Actifs, Passifs, compte de résultat, balance par groupes ?
2. **La troncature au PDF.** Le suffixe reste-t-il entier (`truncate_keeping_suffix`) pour un pied (sans numéro) et
   un titre (avec numéro), en CHF et en devise, à toute profondeur ? Les limites (`Gabarit::limite`) sont-elles les
   bonnes pour chaque cas ? La seconde ligne en devise, le lien (`lignes_liees`), la mise en gras, la colonne du
   montant sont-ils inchangés ? Le test de fidélité `export_pdf_groupe_fidele_au_json`
   (`crates/kesh-api/tests/reports_export_e2e.rs`) suit-il la règle sans devenir muet ?
3. **La conséquence CSV.** Cellule `NomCompte` seule changée ? `txt()` appliqué à la chaîne composée (injection de
   formule, guillemets, séparateur) ? Nombre de colonnes, de lignes, montants, devise inchangés ? Autres
   consommateurs du CSV dans le dépôt (tests, réimport, documentation, `docs/api-external.md`) ?
4. **MCP.** Description de `kesh_bilan` exacte au regard du code (`totalFondsPropres`, `report`, `resultat`,
   `groupes.fondsPropres` existent-ils sous ces noms dans la sortie ?) ; fixtures
   `crates/kesh-api/tests/fixtures/mcp-groupes/` intactes ; tests `mcp_*` (contrat, gardes lexicales, matrice du
   manuel) ; ligne `kesh_bilan` du manuel d'administration toujours une seule ligne terminée par `\\`.
5. **Les quatre locales.** Les deux clés dans les quatre catalogues, variable `{ $name }`, traductions justes (de,
   it, en), replis `i18nMsg` = texte fr-CH exact ; clés écrites littéralement ; `sitesTotal` de
   `frontend/src/lib/shared/i18n-keys.test.ts` cohérent avec les sites réels ; garde de propriété i18n.
6. **Écran.** `GroupedReportRows.svelte` (prop `accountsOnly`, branches du libellé, `data-testid`, `toggleLabel`,
   liens de compte, retrait), `BalanceSheetView.svelte` (seule la section equity), les autres vues qui emploient le
   composant (compte de résultat, balance) inchangées.
7. **Les tests sont-ils non muets ?** Pour chaque test ajouté ou modifié (Rust, Vitest, E2E
   `frontend/tests/e2e/reports-groupes-capitaux-propres.spec.ts` et son aide `helpers/reports-groupes.ts`), une
   mutation plausible du code (drapeau forcé à `true` partout, `porte_montant` au lieu de `porte_montant_de_groupe`,
   suffixe tronqué) le ferait-elle rougir ? Négatives par absence du suffixe ou texte exact (AC2) ? L'E2E est-il
   isolé (comptes créés par le test, numéros libres, rôle de fonds propres unique ou non par société) ?
8. **Le manuel.** `docs/manual/fr/user-manual.tex` (§ bilan par groupes, exports PDF et CSV, note des troncatures),
   `docs/manual/fr/admin-manual.tex` (ligne `kesh_bilan`), `docs/api-external.md` : disent-ils exactement ce que fait
   le code (quelles lignes, à toute profondeur, titre ou pied, la longueur de troncature annoncée) ? Le PDF des
   manuels n'est **pas** régénéré dans une branche de story (règle du dépôt) : ne pas le signaler comme défaut, mais
   vérifie qu'aucun autre passage du `.tex` (figures, légendes, autres chapitres) ne contredit la nouveauté.
9. **Fiche contre code.** Ce que déclarent les Completion Notes, la File List et les notes de version est-il vrai
   (fichiers, tests nommés, décomptes) ?
10. **DRY et documentation** du code (suffixe en dur dupliqué ? commentaires `///` justes ?).

## Interdits

N'écris, ne modifie, ne crée **aucun** fichier, sauf ton rapport. N'exécute ni `cargo`, ni `npm`, ni `npx`, ni
`python3`, ni rien sous `scripts/` (en particulier pas `scripts/prepare-release.sh`), ni `git` qui écrit (`commit`,
`checkout`, `stash`, `reset`…), ni `docker`, ni `curl` ; aucune redirection (`>`, `>>`, `tee`). Lecture par `cat`,
`sed -n`, `grep`, `rg`, `git show`, `git diff`, `git log` seulement.

## Rapport

Écris-le dans `<journaux>/review-p2.md` (seul fichier autorisé) :

1. findings numérotés `P2-n`, sévérité `CRITICAL` / `HIGH` / `MEDIUM` / `LOW`, **preuve** (fichier:ligne lue,
   sortie `grep -nF` copiée), remède proposé, et si le finding est **dans le périmètre** de la story ou **hors
   périmètre** (défaut préexistant, autre module) ;
2. la liste des **axes exercés** et des **axes non exercés** (une passe qui ne la donne pas ne compte pas) ;
3. le décompte C/H/M/L.

Termine ton message par ce décompte et la liste brève des findings.
