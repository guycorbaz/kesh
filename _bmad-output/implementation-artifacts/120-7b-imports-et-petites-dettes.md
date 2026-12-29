# Story 120-7b : liste des imports et petites dettes (lot de 4)

Status: review

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Écran seulement, plus un commentaire de test en Rust : ni migration, ni changement d'API, ni calcul de TVA.*

*La story 120-7 dépassait cinq modules : elle est coupée en 120-7a (noms de fichiers), 120-7b (cette fiche) et 120-7c (document fournisseur).*

## Story

En tant qu'utilisateur qui importe ses relevés et les rapproche,
je veux parcourir tous mes imports et retrouver partout les mêmes boutons au même endroit,
afin de ne rien croire perdu et de ne pas me tromper de geste.

## Comment lire cette fiche

- **Une section par issue**, indépendantes.
- **Un commit par issue** (`refs #N`, aucun mot-clé de fermeture), test d'abord rouge, puis vert.
- **Une issue moins simple que prévu sort du lot**, avec une ligne au Change Log.
- Les numéros de ligne sont ceux de `35b3704f0` : à relire avant d'écrire.

Chemins : `A` = `crates/kesh-api/src` ; `R` = `frontend/src/routes/(app)` ; `F` = `frontend/src/lib/features` ; `M` = `docs/manual/fr/chapitres`.

| § | Issue | Prio | Production |
|---|---|---|---|
| 1 | #2301 | P2 | `R/bank-import/+page.svelte`, quatre catalogues |
| 2 | #2281 | P3 | `F/reconciliation/GapTreatmentPanel.svelte` |
| 3 | #2232 | P4 | `crates/kesh-reconciliation/src/matching.rs` (commentaire de test) |
| 4 | #2294 | P3 | `frontend/src/lib/shared/utils/unknown-outcome.ts`, trois appelants |

**Modules touchés : cinq** (import bancaire, rapprochement, rappels, envois MCP, sauvegarde automatique). Les trois derniers ne changent que d'une ligne, au § 4 ; `kesh-reconciliation` ne change que d'un commentaire.

## § 1 — #2301 : la liste des imports s'arrête à vingt

**Défaut.** `R/bank-import/+page.svelte:71` appelle `listBankImports()` sans argument : vingt lignes (`F/bank-import/bank-import.api.ts:82-93`). L'écran ne dit pas qu'il en manque, et rien ne mène aux autres.

**Voulu.** Toute la liste se parcourt, cinquante par page, avec son total (charte TA4).

**Correctif.** L'API pagine déjà (`limit` jusqu'à 100, `offset`, `total`, `A/routes/bank_imports.rs:1643`) : écran seul. Modèle : `R/credit-notes/+page.svelte:20-60, 136-145`.
- `PAR_PAGE = 50`, `offset`, `total`, composant `ui/pagination` sous la liste, compteur.
- Garder `listSeq` : une réponse dépassée ne change rien. La page remplace aujourd'hui la liste par « Chargement… » à chaque lecture (`:132`) : ne le faire que si aucune ligne n'est encore à l'écran (`listLoading && imports.length === 0`, comme `credit-notes`). La liste et la pagination restent alors montées, et le focus aussi.
- Page en échec : l'avis et *Réessayer* remplacent la liste et la pagination, comme aujourd'hui.
- Après un import réussi, revenir à la première page : le nouvel import y est. *Réessayer* relit la page demandée.
- Page vide avec un total non nul : relire la dernière page.
- L'autre appelant, `ManualStatementForm.svelte:267` (`limit` 20, un seul compte), ne change pas.

**Textes neufs** : `bank-import-list-count-one` et `-other`.

| Langue | one | other |
|---|---|---|
| fr | { $count } import | { $count } imports |
| de | { $count } Import | { $count } Importe |
| it | { $count } importazione | { $count } importazioni |
| en | { $count } import | { $count } imports |

**Test rouge** (`R/bank-import/bank-import-page.test.ts`) : `total: 120`, premier appel `(undefined, 50, 0)` ; *Suivant*, appel `(undefined, 50, 50)` ; « 120 imports » affiché. Cas : import réussi depuis la page 2, page vidée, échec de la page 2 puis *Réessayer* (`bank-import-page-load-error.test.ts`).

**Manuel** (`M/utilisateur/import-bancaire.tex:57`) : « … Le nom ouvre le détail. La liste montre cinquante imports par page, les plus récents d'abord. »

## § 2 — #2281 : le panneau d'écart n'a pas les boutons ni le champ de la charte

**Défaut.** `F/reconciliation/GapTreatmentPanel.svelte` : deux `<button>` écrits à la main, *Confirmer* puis *Annuler*, à gauche ; le champ « Compte de l'écart » porte son étiquette et son aide à la main.

**Voulu.** Charte BO1 : *Annuler* en contour, puis l'action pleine, à droite. Charte FO1 : `FormField`.

**Correctif.**
- `Button` commun dans un pied `flex justify-end gap-2` : *Annuler* (`variant="outline"`), puis *Confirmer*. Garder `disabled`, `aria-describedby` et les `data-testid`.
- `FormField` avec `label` et `help`. `AccountAutocomplete` attend `id` et `describedBy`, non des attributs `aria-*` : passer `id={control.id}` et `describedBy={control['aria-describedby']}`.
- `FormField` ne pose pas de `data-testid` sur son aide : les tests qui lisent `gap-panel-hint` (`GapTreatmentPanel.test.ts:104, 126, 144`, `ReconciliationProposals.test.ts:3578, 3639`, E2E `reconciliation-proposal-gap.spec.ts:224`) lisent alors l'élément que désigne `aria-describedby` du champ. Ne pas ajouter de propriété à `FormField` pour cela.

**Test rouge** (`GapTreatmentPanel.test.ts`) : *Annuler* précède *Confirmer* dans le DOM ; c'est la seule assertion rouge. Le champ est déjà nommé et décrit aujourd'hui : garder ces assertions comme témoins, et prouver le passage à `FormField` par la classe de son étiquette (`text-sm font-medium`). Autres témoins : Échap et *Annuler* rendent toujours la main sans rien retenir.

**Manuel** : rien.

## § 3 — #2232 : un commentaire de test parle d'une facture « ouverte »

**Défaut.** `crates/kesh-reconciliation/src/matching.rs:1019` (l'issue disait `:812`) : « Une facture fournisseur ouverte de `total` (TTC) » : le mot n'est pas un statut de Kesh.

**Correctif.** « Une facture fournisseur validée, non encore réglée (état `open`), de `total` (TTC), du fournisseur 60, datée du 2026-05-10 sans échéance. » Aucun test, aucun manuel.

## § 4 — #2294 : la même condition recopiée dans trois écrans

**Défaut.** « Pas une erreur de l'API, ou une issue inconnue » s'écrit à la main à `R/invoices/reminders/+page.svelte:191-193`, `F/mcp-sends/mcp-sends-format.ts:84` et `F/admin-backup/AutoBackupSection.svelte:242`.

**Correctif.** Dans `frontend/src/lib/shared/utils/unknown-outcome.ts`, une fonction documentée, appelée par les trois :

```ts
export function isUnknownOutcomeOrUnreadable(err: unknown): boolean {
	return !isApiError(err) || isUnknownOutcome(err);
}
```

Retirer les imports devenus inutiles. Aucun comportement ne change.

⚠️ `AutoBackupSection.svelte:256` lit `err.status` dans la branche `else`, où l'ancienne condition garantissait le type. La fonction rend un booléen et ne le garantit plus : écrire `if (isApiError(err) && err.status >= 500)` et garder l'import. `mcp-sends-format.ts` contrôle déjà `isApiError` après, et garde le sien.

`VatInstalmentPanel.svelte:190` et `VatInstalmentDeleteDialog.svelte:58` portent la même condition : laissés, ils sont dans les écrans de TVA du contributeur (angle mort).

**Test** (`unknown-outcome.test.ts`) : la fonction, sur une erreur quelconque, une issue inconnue et un refus ordinaire de l'API. Il est rouge parce que la fonction n'existe pas. Les tests des trois écrans restent verts sans être modifiés ; s'ils simulent un module entier, garder la vraie fonction.

**Manuel** : rien.

## Critères d'acceptation

1. La liste des imports se parcourt en entier, cinquante par page, les plus récents d'abord, avec son total ; après un import réussi, le nouvel import est à l'écran.
2. Une réponse dépassée ou un échec de lecture ne remplace jamais une page plus récente ; *Réessayer* relit la page demandée.
3. Le panneau d'écart suit BO1 et FO1, au clavier comme à la souris.
4. La condition du § 4 ne s'écrit plus qu'une fois pour les trois écrans, sans changement de comportement.
5. Le manuel dit la pagination des imports.

## Pièges des compteurs

- `sitesTotal` (`i18n-keys.test.ts:2055`, 6687 à la lecture) : le § 1 ajoute deux sites. Relever la valeur par la garde, jamais par addition : la 120-7c la change aussi.
- `notice-inventory.test.ts` et `gabarit-inventory.test.ts` : inchangés si aucun avis n'est ajouté à la page des imports.

## Recoupements

| Travail | Fichier commun | Suite |
|---|---|---|
| 120-7a | `R/bank-import/` | les noms de fichiers là-bas, la liste ici |
| 120-7c | catalogues, `i18n-keys.test.ts` | le second arrivé recompte |

## Tâches

- [x] 0. Rejouer les prémisses et les lignes citées.
- [x] 1 à 4. Une par section : test rouge (sauf § 3), correctif, manuel, commit.
- [x] 5. Greper chaque symptôme : autre appel de liste paginée sans suite, autre copie de la condition du § 4. Un site neuf se relève, il ne s'ajoute pas.
- [ ] 6. Compteurs recomptés depuis la source.
- [x] 7. Recette visuelle, base de démonstration, captures hors du dépôt : liste des imports (première et dernière page), panneau d'écart.
- [ ] 8. Gate complet et E2E complet à la clôture.

## Notes de version (à reprendre au CHANGELOG)

- Imports bancaires : la liste se parcourt en entier, par pages de cinquante.
- Rapprochement : le panneau d'écart suit la disposition des autres panneaux.

## Angles morts assumés

- § 1 : la page n'est pas dans l'adresse : revenir d'un import ramène à la première page.
- § 4 : deux écrans d'acomptes de TVA gardent leur copie de la condition.
- Tâche 5, même défaut ailleurs, relevé sans être corrigé (issue ouverte par l'orchestrateur) : `BankProfileList.svelte` et le choix du profil à l'envoi (`BankImportUpload.svelte`) lisent cinquante profils, `reconciliation/rules/+page.svelte` deux cents règles, sans dire qu'il en manque.
- § 1 : pendant la lecture d'une page, la plage affichée est déjà celle de la page demandée, comme aux avoirs.

## Questions au Project Lead

Aucune.

## Dev Agent Record

**Développement** (Opus 5.6, 2026-12-28). Les quatre prémisses, relues au code, sont vraies.

| § | Geste |
|---|---|
| 1 | cinquante par page, compteur, pagination ; import réussi : première page ; page vidée : la dernière qui reste ; après un échec, *Réessayer* montre le chargement ; manuel |
| 2 | `Button` dans un pied à droite, *Annuler* puis *Confirmer* ; `FormField` |
| 3 | commentaire |
| 4 | `isUnknownOutcomeOrUnreadable`, trois écrans ; la petite fonction locale des rappels disparaît |

**Écarts à la fiche.** Les tests de pagination vivent dans un fichier neuf, `bank-import-pagination.test.ts` : le mock de `bank-import-page.test.ts` rend la clé, non le texte. Le test du `FormField` est rouge lui aussi, par la classe de l'étiquette.

**Exécuté au serveur, sur `b333752af`** :
- rouge : les six fichiers de test touchés contre les sources de `bb2156603`, 21 échecs sur 261 ; vert à la tête, 261 sur 261 ;
- 14 mutations : 13 rouges sur l'assertion visée ; `echec-garde-lignes` (lignes gardées après un échec) survivait : test ajouté ensuite ; sources restaurées, contrôlées par `cmp` ;
- `check`, `lint-i18n-ownership`, `build`, `fmt --check`, `clippy --workspace --all-targets` : verts ;
- Vitest entier : 12608 sur 12608, avec `sitesTotal` posé à la valeur relevée ;
- nextest : `kesh-reconciliation` et `kesh-i18n` 192 ; `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry` 138 ; `kesh-db --lib le_manuel` 1.

**`sitesTotal`** : la garde relève **6689** sur cette branche (6687 + les deux clés). La valeur n'est **pas** écrite ici : l'orchestrateur la recompte à la fusion. D'ici là, `i18n-keys.test.ts` est rouge sur cette seule ligne.

**Exécuté au serveur, sur `fc118af3f`** : tests de `routes/(app)/bank-import` verts (83) ; la mutation `echec-garde-lignes` rougit le test ajouté, et lui seul ; E2E des écrans touchés, douze fichiers : 49 verts, 0 rouge, 2 sautés (les deux `test.skip` de `bank-import-confirms.spec.ts`, d'avant la story).

**Captures** (hors du dépôt, données inventées) : panneau d'écart, compte et perte, avant et après ; liste des imports à une page. Liste à 120 imports (`375b9648e`) : première page avant et après, dernière page après (« 120 imports », « 101–120 sur 120 », le focus passé sur *Précédent*). **Pas de capture** de la page en échec : le client rejoue un 503 pendant quatorze secondes environ, le script n'en attendait que cinq. L'avis n'est pas modifié par la story ; ce cas est prouvé par Vitest seulement.

**Reste** : gate complet et E2E complet, sur la tête finale de la 0.32.0.

## Change Log

- 2026-12-28 : fiche rédigée. Les quatre prémisses sont vraies au code ; aucune issue déjà corrigée.
- 2026-12-28 : la 120-7 est coupée en 120-7a et 120-7b.
- 2026-12-28 : validation P1 (Sonnet), 0/0/0/4. L1 (type de l'erreur à la sauvegarde automatique), L2 (test rouge du panneau) et L3 (liste montée) corrigés. L4 : #1280 et #1259 n'entrent pas dans cette story ; elles restent pour un autre lot.
- 2026-12-28 : développement, quatre commits, un par issue.
- 2026-12-28 : revue de code P1 complète (Opus), 0/0/0/5. L1 à L4 corrigés (commentaires et tests seulement) ; L5 hors du périmètre, en issue par l'orchestrateur. Boucle close.
- 2026-12-28 : une mutation survivante, couverte par un test de plus ; aucun code de production changé depuis la revue.
- 2026-12-29 : second lot au serveur (tête fc118af3f) : la mutation survivante est tuée (1 rouge avec elle, 83 verts sans), douze specs E2E des écrans touchés 49 verts, 2 sautés de longue date, 0 rouge. Captures de la liste longue refaites à part (donnée de démonstration mal écrite, non le produit). Restent le gate complet et l'E2E complet sur la tête finale de la 0.32.0.
- 2026-12-29 : captures de la liste longue prises ; celle de la page en échec manque (motif au Dev Agent Record).
