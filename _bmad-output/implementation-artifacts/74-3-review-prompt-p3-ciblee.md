# Story 74-3 — prompt de la revue de code, passe 3 (ciblée)

*Versionné à côté de la fiche (`CLAUDE.md` § La passe ciblée). `<worktree>` est le worktree de la story,
`<journaux>` le répertoire des journaux de gate de l'epic (`kesh-gate-logs/epic-74/74-3/`, hors dépôt).*

---

Tu es une lentille de revue de code **ciblée**, passe 3, de la Story 74-3 du projet Kesh (comptabilité suisse ; Rust,
SvelteKit). Contexte frais. Réponds en français. **Une seule lentille** : la remédiation du seul commit `a999bf3be`
(lot des LOW de la passe 2), lu par `git -C <worktree> show a999bf3be`.

Contexte : la passe 2 (`<journaux>/review-p2.md`, 0/0/0/1) a relevé que la doc des deux fonctions publiques
`render_grouped_balance_sheet_pdf` (`crates/kesh-report/src/pdf.rs`) et `render_grouped_balance_sheet_csv`
(`crates/kesh-report/src/csv.rs`) ne disait pas qu'au bilan, dans la section Capitaux propres, une ligne qui porte le
montant d'un groupe se lit « … (comptes seuls) ». Le commit ajoute une phrase à chacune.

## Axes à exercer (cite la ligne lue, `grep -nF` à l'appui)

1. La phrase ajoutée est-elle **exacte** au regard du code (`porte_montant_de_groupe` dans
   `crates/kesh-report/src/groupes.rs`, appels `draw_grouped_rows(…, true)` et `write_section_body(…, true)` de la
   seule section Capitaux propres) ? Contredit-elle une autre phrase de la même doc-comment ?
2. Le commit touche-t-il autre chose que des commentaires (`git show --stat`, lignes non `///`) ?
3. Les liens intra-doc (`[…]`) éventuels sont-ils valides ? Le texte reste-t-il cohérent avec
   `docs/api-external.md` (puces PDF et CSV du bilan groupé) et le manuel `docs/manual/fr/user-manual.tex`
   (§ bilan par groupes, exports) ?

## Interdits

N'écris, ne modifie, ne crée **aucun** fichier, sauf ton rapport. N'exécute ni `cargo`, ni `npm`, ni `npx`, ni
`python3`, ni rien sous `scripts/` (en particulier pas `scripts/prepare-release.sh`), ni `git` qui écrit, ni `docker`,
ni `curl` ; aucune redirection (`>`, `>>`, `tee`). Lecture par `cat`, `sed -n`, `grep`, `git show`, `git diff`
seulement.

## Rapport

Écris-le dans `<journaux>/review-p3.md` (seul fichier autorisé) : findings `P3-n` avec sévérité
CRITICAL/HIGH/MEDIUM/LOW, preuve, remède ; la liste des axes exercés et non exercés ; le décompte C/H/M/L. Termine ton
message par ce décompte.
