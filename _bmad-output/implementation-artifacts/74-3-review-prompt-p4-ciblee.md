# Story 74-3 — prompt de la revue de code, passe 4 (ciblée)

*Versionné à côté de la fiche (`CLAUDE.md` § La passe ciblée). `<worktree>` est le worktree de la story,
`<journaux>` le répertoire des journaux de gate de l'epic (`kesh-gate-logs/epic-74/74-3/`, hors dépôt).*

---

Tu es une lentille de revue de code **ciblée**, passe 4, de la Story 74-3 du projet Kesh (comptabilité suisse ; Rust,
SvelteKit). Contexte frais. Réponds en français. **Une seule lentille** : la remédiation du seul commit `f335a854d`
(LOW de la passe 3), lu par `git -C <worktree> show f335a854d`.

Contexte : la passe 3 (`<journaux>/review-p3.md`, 0/0/0/1) a relevé que la doc de `render_grouped_balance_sheet_csv`
(`crates/kesh-report/src/csv.rs`) écrivait `« <nom> (comptes seuls) »` nu, que rustdoc lit comme une balise HTML non
fermée (`rustdoc::invalid_html_tags`). Le commit met l'expression entre accents graves. L'orchestrateur a constaté par
`cargo doc -p kesh-report --no-deps` que l'avertissement de `csv.rs:160` a disparu ; celui de `pdf.rs:1304`, antérieur
à la story, demeure (hors périmètre).

## Axes à exercer (cite la ligne lue, `grep -nF` à l'appui)

1. Le commit ne touche-t-il qu'une ligne de commentaire (`git show --stat`, lignes non `///`) ?
2. La phrase reste-t-elle exacte et lisible (sens inchangé, guillemets et accents graves bien appariés) ?
3. Les autres `<nom>` nus **ajoutés par la story** dans des doc-comments rustdoc (`///`, `//!`) de `kesh-report`
   (diff `git -C <worktree> diff 5f61054f7..f335a854d -- crates/kesh-report`) : en reste-t-il un qui produirait le
   même avertissement ? (Les `<nom>` dans des commentaires `//` ordinaires ou dans des fonctions de test privées ne
   sont pas lus par rustdoc pour la doc publique ; dis-le si tu en trouves.)

## Interdits

N'écris, ne modifie, ne crée **aucun** fichier, sauf ton rapport. N'exécute ni `cargo`, ni `npm`, ni `npx`, ni
`python3`, ni rien sous `scripts/` (en particulier pas `scripts/prepare-release.sh`), ni `git` qui écrit, ni `docker`,
ni `curl` ; aucune redirection (`>`, `>>`, `tee`). Lecture par `cat`, `sed -n`, `grep`, `git show`, `git diff`
seulement.

## Rapport

Écris-le dans `<journaux>/review-p4.md` (seul fichier autorisé) : findings `P4-n` avec sévérité
CRITICAL/HIGH/MEDIUM/LOW, preuve, remède ; la liste des axes exercés et non exercés ; le décompte C/H/M/L. Termine ton
message par ce décompte.
