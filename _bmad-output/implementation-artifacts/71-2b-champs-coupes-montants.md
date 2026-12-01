# Story 71-2b : Frontend — champs qui coupent en silence, montants de la réconciliation à deux décimales (#1337, #1338, #1339, #1020)

Status: drafted

<!-- Fille de `71-2-textes-titres-champs-frontend.md` (découpée le 2026-12-01 : six modules, signal de splitting préventif V3/D6, la 71-2 reste dans la release du 2026-12-04 par décision du Project Lead du 2026-12-01). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-2b-champs-coupes-montants`. Sœur : `71-2a-textes-titres-coque.md` (#1788, #1585, #1196, #1108). Les décisions, critères, constats relus et remédiations de la validation P1 de la mère qui concernent ces quatre issues sont repris ici à l'identique ; le texte intégral de la validation reste dans la fiche mère. Fiche mère rédigée le 2026-11-30 (Sonnet 5.5), workflow `bmad-create-story`. Worktree `/home/gcorbaz/devel/kesh-71-2-textes-frontend`, branche `story/71-2-textes-frontend`, partie de `epic/71-corrections-0204`. Release visée : vendredi 2026-12-04. -->

**Aucune migration, aucune règle métier changée, aucun changement d'API** : frontend seul ; aucune route du serveur ne bouge, **aucune clé i18n neuve** (le compteur `sitesTotal` de `i18n-keys.test.ts` ne bouge pas). Issues P4 toutes les quatre.

**Modules touchés en code de production : trois** : `settings` (`settings/projects/+page.svelte`) ; `reconciliation` (`RuleFormModal`, `ManualMatchModal`, `TransactionSplitModal`, `LinkSettlementModal`, `GroupSettlementModal`, `ReconciliationProposals`, `already-booked.ts`) ; `bank-import` (`BankProfileForm.svelte`).

## Story

En tant qu'utilisateur qui colle un texte long dans un champ ou qui rapproche une ligne de relevé, je veux que les champs ne coupent plus mon texte en silence et que les montants du rapprochement s'affichent à deux décimales, afin de ne perdre aucun texte sans le savoir et de lire des montants justes.

## Ce qui se lit au code (`6b05e703b`)

Les quatre défauts existent ; aucun n'est déjà corrigé. Les numéros de ligne des issues ont bougé : ceux ci-dessous sont relus.

### #1337, #1338, #1339 — `maxlength` qui coupe en silence (refus serveur vérifié champ par champ)

| Champ | Site (relu) | Refus serveur explicite |
|---|---|---|
| code de projet (32), nom (150) | `settings/projects/+page.svelte:199`, `:203` | `routes/projects.rs:111-124` (« dépasse 32/150 caractères ») |
| libellé de règle (120), valeur (255) | `reconciliation/rules/RuleFormModal.svelte:176`, `:226` | `routes/reconciliation_rules.rs:212-227` (`label`/`matchValue trop long`) |
| type prestataire (64), e-mail (254) du même formulaire | `:251`, `:274` | `reconciliation_rules.rs:246-267` : même défaut, **inclus** (même fichier, même cause) |
| description (200) du rapprochement manuel et de l'éclatement | `ManualMatchModal.svelte:205`, `TransactionSplitModal.svelte:423` | serveur : `reconciliation.rs:1817`, `:3801`, `:5629` ; **client** : le message « description trop longue » existe déjà (`ManualMatchModal.svelte:123`, `TransactionSplitModal.svelte:273`) mais ne se déclenche jamais, le `maxlength` coupant avant |
| nom de banque (100), motif de fichier (200), format de date (50) | `bank-import/BankProfileForm.svelte:139`, `:157`, `:170` | `kesh-import/src/csv/profile.rs:211` (nom), `:311` (motif), `:256` (format, borne en octets) ; mappés en `BankCsvProfileValidation` (`bank_profiles.rs:173-178`) |

Les trois issues sont donc de pur frontend : le remède de l'issue (« retirer le `maxlength` quand un refus serveur explicite existe ») s'applique partout, aucune borne serveur à ajouter. Le message du serveur pour le profil et les règles est en français technique (`bank_name length 150 doit être 1..=100`) : il s'affiche déjà aujourd'hui pour les autres refus ; sa traduction est hors story (angle mort, D5).

### #1020 — montants de réconciliation sans deux décimales

Le serveur normalise (`-1450`, `-612.3`) ; l'écran affiche la chaîne brute : `ReconciliationProposals.svelte:750` (ligne de transaction), `already-booked.ts:119` (`describeTransaction`, partagée par l'avertissement de ligne et par `AlreadyBookedConfirmDialog.svelte:78`, la confirmation « déjà comptabilisée »), et, par la même cause, `ManualMatchModal.svelte:179`, `TransactionSplitModal.svelte:369`, `LinkSettlementModal.svelte:213`, `:299`, `:361`, `GroupSettlementModal.svelte:915` (repli brut). Fonction commune existante : `formatAmountString` (`lib/features/open-items/open-items-labels.ts:96`, notation suisse, deux décimales, quatre pour une fraction de centime, chaîne illisible rendue telle quelle). Le « bilan d'un lot » de l'issue : à situer par `grep -n "amount" failed-proposal-label.ts` (`:421`, `reconciliation-failed-amount-mismatch`) et le résumé de lot de `ReconciliationProposals.svelte` ; si un site de bilan ne rend aucun montant brut, l'écrire au Dev Agent Record.

## Décisions

- **D4 (#1337-#1339, #1338).** Retrait des `maxlength` des onze champs du tableau ; le message client existant de `ManualMatchModal` et `TransactionSplitModal` devient atteignable. Pas de compteur de caractères neuf (hors périmètre).
- **D5. Angle mort assumé, sans issue neuve (déjà couvert ou hors règle) :** textes serveur en français des refus de profil et de règle. *(Les deux autres angles morts de la mère, rôles bruts de `users/+page.svelte` et menu `Langue`, vont à la 71-2a.)*
- **D6. Signal de splitting préventif.** Déclaré au Project Lead par la mère (six modules plus les catalogues) ; **résolu par le découpage** du 2026-12-01 : cette fille touche trois modules, la 71-2a cinq. Aucun cycle de dépendances entre les deux filles : elles ne partagent aucun fichier.

## Critères d'acceptation

*(Numérotation de la mère conservée : les AC1 à AC4 sont à la 71-2a.)*

- **AC5 (#1337-#1339).** Un texte collé plus long que la borne se lit en entier dans chacun des champs listés, et le refus (serveur ou message client existant) s'affiche ; plus aucun `maxlength` sur ces onze champs.
- **AC6 (#1020).** `-1450` s'affiche `-1'450.00`, `-612.3` s'affiche `-612.30`, `0.0050` reste à quatre décimales, une chaîne illisible reste telle quelle, sur chaque site de l'inventaire ci-dessus.
- **AC7.** Aucune clé neuve ; aucun fichier de migration, de route ou de crate Rust n'est touché.
- **AC8.** Le manuel est contrôlé contre le code (voir Tâches 3).

## Tests à écrire, et la preuve du rouge

Chaque test se montre **rouge sur `6b05e703b`** avant le correctif (rapport au Dev Agent Record). Numérotation de la mère conservée (les tests 1 à 4 sont à la 71-2a).

5. Tests de composant `settings/projects`, `RuleFormModal`, `ManualMatchModal`, `TransactionSplitModal`, `BankProfileForm` : un texte de 201 caractères saisi ne se coupe pas (`input.value.length === 201`) ; pour les deux modales, le message « trop longue » s'affiche.
6. `already-booked.test.ts` et `ReconciliationProposals.test.ts` : `-1450` → `-1'450.00 CHF`, `-612.3` → `-612.30 CHF` ; une fraction de centime et une chaîne illisible (les cas de `formatAmountString`).

**Tests existants que la story fait changer (relevés à la validation P1, V2, à adapter dans le même commit)** : `frontend/tests/e2e/reconciliation-already-booked.spec.ts:153` (`${-Number(amount)} CHF` : « 612.3 CHF » devient « 612.30 CHF ») ; `ReconciliationProposals.test.ts` (cellule de montant, dont le cas de la 58-5, `:1381`) et `LinkSettlementModal.test.ts` (`:155`, vérifier qu'il ne vise pas une cellule modifiée). Un `grep -rn "CHF" frontend/tests/e2e/reconciliation*.spec.ts` sur les montants bruts clôt l'inventaire.

## Tâches

1. [ ] Branche déjà posée ; tests rouges (5 et 6) commités avec la preuve du rouge.
2. [ ] #1337-#1339, #1020 : retraits d'attributs ; `formatAmountString` sur chaque site de l'inventaire ; situer le « bilan d'un lot ».
3. [ ] **Manuel contre le code** (PDF aplati : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, puis `grep -F`) : reste à relire pour `maxlength` / « coupé » (profils, règles, comptes analytiques) et les montants de la réconciliation. Mettre à jour le `.tex` FR et ses jumeaux DE, IT, EN **s'ils existent** (à la 71-1 : `docs/manual/{de,en,it}/` ne portent qu'un `README.md`, à contrôler) ; aucun PDF commité (règle des fichiers communs).
4. [ ] Propagation : `grep -rnF` de `maxlength=` sur les onze sites ; montants bruts de la réconciliation.
5. [ ] Recette visuelle, gates (ci-dessous).

## Gates

Gate ciblé en cours de boucle : `cd frontend && npm run check && npm run lint-i18n-ownership && npx vitest run <fichiers touchés>`. Gate complet (Rust, Vitest, `npm run build`) et **E2E complet** à la clôture, au dernier commit de code ; base remise à zéro avant. Commits : `refs #1337`, `#1338`, `#1339`, `#1020`, sans mot-clé de fermeture.

## Recette visuelle

Captures de chaque état touché, thème clair, base de démonstration, hors dépôt : `kesh-gate-logs/71-2b/captures/` — chacun des champs coupés avec un texte collé de 201 caractères et le refus ; ligne de transaction, confirmation « déjà comptabilisée » et bilan de lot avec `-1'450.00`.

## Note de version

*Champs qui ne coupent plus un texte collé ; montants du rapprochement à deux décimales.*

## Dev Notes

- Aucune migration, aucune route, aucun crate Rust, aucune clé i18n neuve.
- Dépendances : aucune avec 71-1, 71-3 ni 71-2a ; **71-4** (close) a touché `reconciliation/GroupSettlementModal.svelte` (#1419) comme #1020 (`:915`) : reprendre la version de l'epic avant de modifier ce fichier ; arbitrage de fusion au second arrivé, qui garde les deux intentions.
- Pas de CHANGELOG ici ; aucun PDF des manuels commité.

## Validation P1 (reprise de la mère, Sonnet 5.5, 2026-11-30)

Passe P1 de la mère (complète, première passe) : trois MEDIUM et un LOW, tous remédiés ou déclarés. Reprise ici : **V1** (le décompte « quatorze champs » était faux ; recompté depuis le tableau : 2 projets + 4 règles + 1 rapprochement manuel + 1 éclatement + 3 profil = **onze** ; réécrit « onze » aux sites d'AC5 et de D4) ; **V2** (tests existants cassés par #1020, paragraphe ci-dessus) ; **V3** (six modules : résolu par ce découpage, trois modules). **V4** (LOW, espace insécable) est à la 71-2a. Axes exercés de la mère valant ici : réalité de chaque symptôme au code (lignes relues) ; issue déjà corrigée (aucune) ; règle métier, migration, API cachées (refus serveur vérifié champ par champ pour les onze `maxlength`) ; tests existants cassés (grep des montants dans `tests/e2e` et Vitest) ; décomptes (onze champs) ; manuel FR contre le code (tâche 3) ; recette visuelle. Non exercés : manuels DE, IT, EN ; exécution ; `grep` exhaustif des specs E2E sur chaque texte (renvoyé à la tâche 4).

Comme la P1 de la mère a rendu des MEDIUM, la règle d'itération des revues veut une passe de plus : **la P2 (Opus, contexte frais) de cette fille est due** avant le développement.

## Change Log

- 2026-12-01 : fiche créée par découpage de la 71-2 (quatre issues, trois modules). Contenu repris de la mère issue par issue (#1337, #1338, #1339, #1020). Statut `drafted`, P2 due.
