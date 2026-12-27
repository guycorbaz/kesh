# Story 112-5b : frontend — accessibilité, contours et compte archivé (lot sans risque ; scindée de la 112-5)

Status: done

*Fiche issue de la scission de la 112-5 d'origine (passe P1 de validation, 2026-12-21, décision de l'orchestrateur, à confirmer par Guy) ; rédigée le 2026-12-20 (Sonnet 5.5) avec la 112-5, code lu dans `kesh-rel0280` (tête `ad81a4500`), fichier d'epic `_bmad-output/planning-artifacts/epic-112-nettoyage.md`. Branche de développement : `story/112-5b-frontend-accessibilite`, partie de `main` après l'entrée de la 0.28.0. Les quatre issues et leurs commentaires ont été relus (`gh api`, lecture seule), chaque prémisse cherchée au code. **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : attributs, une classe CSS, un libellé ; **aucune règle métier, aucune migration, aucun contrat d'API**. **Trois modules** de production : `shared/utils`, `components/ui`, `features/dunning`.*

## Story

En tant qu'utilisateur de Kesh (et de son lecteur d'écran),
je veux que la page déclare sa langue, que les contours de bouton et de liste vide se voient, et qu'un compte de frais archivé s'affiche par son nom au lieu de `#6`,
afin que l'interface soit lisible et dans la langue de l'installation.

## Questions pour Guy (ouvertes, la fiche ne tranche pas)

- **Q3 — #1993 (contour des boutons)** : l'issue demande « décider ». **Recommandation : assombrir** par le jeton **existant** `border-input` (§ 3) ; ne pas écrire que « le libellé suffit », l'écran de 280 boutons à contour serait le seul contrôle sans bord visible.

## Ce qui se lit au code (`ad81a4500`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1925** | P4 | Cause **établie** : `fetchAccounts(false)` (`settings/dunning/+page.svelte:208`) n'apporte pas les comptes archivés ; `feeAccountLabel` replie sur `#id` (`fee-income-account.ts:32-35`). | **retenue** (§ 1) |
| **#1992** | P3 | Vrai : `app.html:2` `<html lang="fr">` ; seul `document.documentElement.setAttribute('data-mode', …)` existe (`routes/+layout.svelte:29`) ; la locale est connue dans `loadI18nMessages` (`i18n.svelte.ts:41-47`). | **retenue** (§ 2) |
| **#1993** | P4 | Vrai : `button.svelte:12` `outline: "border-border …"` ; `--color-border: #e2e8f0` (`app.css:37`). **Le jeton est partagé** : `border-border` à 345 endroits, 101 fichiers `.svelte`, et la couche de base l'applique à tout élément sans couleur (`app.css:111-119`). **Ne pas le changer.** Le remède existe : `border-input` → `--border-color-input: #7f8ea3` (3,33:1 sur blanc, tenu par `theme-contrastes.test.ts:74-77` et `:87`). | **retenue** (Q3) |
| **#1998** | P4 | Vrai : `empty-state.svelte:32` `border border-dashed border-border bg-surface-alt` ; le composant est employé par quatre écrans (`supplier-invoices/+page.svelte`, `admin/client-number-issues/+page.svelte`, `settings/projects/+page.svelte`, `invoices/+page.svelte`), `notice.svelte` et la page `design-system/+page.svelte` ; le reste du grep (`empty-state.svelte`, `index.ts`, un hôte de test, tests, `gabarit*`) n'est pas un écran. Décision du Project Lead du 2026-12-09 : « jeton existant plus foncé ». | **retenue** (§ 3) |

## § 1 — #1925 : le compte archivé se nomme

Au développement, **lire d'abord** : `settings/dunning/+page.svelte:208` passe `fetchAccounts(false)` ; le sélecteur ne propose que `eligibleFeeIncomeAccounts` (actifs : `fee-income-account.ts:19-26`), et le compte archivé est ajouté à part (`:439-441`) avec `feeAccountLabel(accounts, id)`. Correctif : `fetchAccounts(true)` (les archivés **entrent** dans `accounts` ; `eligibleFeeIncomeAccounts` les écarte toujours, `a.active`), et `feeAccountLabel` (`fee-income-account.ts:32`) ajoute le marqueur **quand `!a.active`** : `3490 Frais de rappel — archivé`. La clé `account-archived-label = Archivé` existe déjà (`messages.ftl:229`) : **la réemployer**, sinon une clé neuve dans les quatre locales. **Voisins, même cause, hors lot** : `SettleInvoiceDialog.svelte:421` appelle le même `feeAccountLabel` avec la liste de la fiche de facture, chargée par `fetchAccounts(false)` (`settleAccounts`, `invoices/[id]/+page.svelte:873`) : `#id` s'y verrait aussi. **Vérifier** avant de décider (l'issue ne parle que des réglages) ; si oui, le même patch, l'inventaire s'écrit au Dev Agent Record. **Recoupement avec la 112-5a** : `invoices/[id]/+page.svelte` est le fichier que la 112-5a réécrit pour #1775 ; ordre de fusion 112-5a puis 112-5b (la 5b reprend `main`), ou le voisin sort du lot en issue ; avec ce voisin, la fiche touche cinq modules (`shared/utils`, `components/ui`, `features/dunning`, `features/invoices`, route des factures) : si le voisin se vérifie, il **sort du lot en issue** plutôt que de dépasser la règle de splitting.

## § 2 — #1992 : `lang` suit la langue chargée

Dans `loadI18nMessages` (`i18n.svelte.ts`, après `_locale = data.locale`) : `document.documentElement.lang = _locale` (garde `typeof document !== 'undefined'`). La langue est celle de l'**installation** (`KESH_LANG`, pas de langue par utilisateur : commentaire `:32-34`), donc un seul site, et « à chaque changement » = à chaque chargement. **Angle mort écrit** : le point d'entrée est authentifié (`+layout.svelte:78-88`, le point de terminaison l'exige) ; la **page de connexion** reste `lang="fr"` tant que personne n'est connecté. Le dire en une phrase au manuel d'accessibilité s'il existe (`grep -rn "lecteur d'écran" docs/manual/fr`), sinon l'écrire en Notes de version/angle mort. Test Vitest : `loadI18nMessages` avec `{ locale: 'de-CH', … }` → `document.documentElement.lang === 'de-CH'` ; **M1** : retirer la ligne.

## § 3 — #1993, #1998

- **#1993.** `button.svelte:12` : `border-border` → `border-input` dans la variante `outline`. Le `dark:border-input` voisin reste (inerte). **Aucun jeton ne change.** Test : `theme-contrastes.test.ts` porte déjà le contraste de `--border-color-input` ≥ 3:1 ; ajouter l'assertion « la variante `outline` emploie `border-input` » (**M2** : la remettre à `border-border` → rouge).
- **#1998.** `empty-state.svelte:32` : `border-border` → `border-input` (3,33:1 sur blanc, 3,19:1 sur `surface-alt`, test existant `theme-contrastes.test.ts:74-77`). Contrôle par la recette visuelle.

## Critères d'acceptation

1. **AC1 (#1925)** : avec un compte archivé désigné, le sélecteur affiche `numéro nom — archivé`, jamais `#id` ; test Vitest du sélecteur (le compte archivé dans `fetchAccounts(true)`) ; **M3** : `fetchAccounts(false)` rétabli → rouge.
2. **AC2 (#1992)** : `lang` suit la locale servie ; rouge sous M1.
3. **AC3 (#1993, #1998)** : `border-input` aux deux sites, rouge sous M2 ; contraste ≥ 3:1 par le test existant.

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e112/`, thème clair, base de démonstration)

Un état par contrôle touché : le sélecteur des frais de rappel avec un compte archivé (#1925) ; **#1993** : au moins six écrans à boutons à contour (liste des factures, dialogue de confirmation avec *Annuler*, assistant, réglages, journal, rapprochement), avant et après ; **#1998** : **chacun des écrans réels qui emploient `EmptyState`** (les quatre pages et `notice.svelte` nommés dans le tableau, hors le composant, ses tests et `design-system`), avant et après. **Contrôler** que le contour pointillé à 3,33:1 ne paraît pas lourd ; sinon le dire à Guy plutôt que d'inventer un troisième jeton.

## Tâches (tests d'abord)

1. [ ] Brancher. 2. [ ] #1992 : test + `lang` (M1). 3. [ ] #1993/#1998 : test de variante (M2), deux classes. 4. [ ] #1925 : test (M3), `fetchAccounts(true)`, marqueur ; inventaire des voisins.
5. [ ] **Manuel** (`.tex` seulement) : `lang` de la page de connexion : angle mort (§ 2) ; une règle **une fois**, au chapitre `conseils-d-utilisation-au-quotidien.tex` (`:119`, qui traite déjà des lecteurs d'écran). Passe de validation : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` avant de greper.
6. [ ] Recette visuelle. 7. [ ] Gates : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; **E2E complet** au dernier commit de code (montage de `docs/testing.md`).

## Notes de version

- La page déclare sa langue aux lecteurs d'écran ; un compte de frais de rappel archivé se nomme dans les réglages ; les contours des boutons et des listes vides se distinguent mieux. Sans migration.

## Angles morts assumés

La page de connexion reste `lang="fr"` (§ 2).

## Hors périmètre

La 112-5a (#1960, #2078, #1775, #1222, #1206, #2048) ; les autres sites d'un `#id` de compte (§ 1) tant qu'ils ne sont pas relevés.

## Change Log

- 2026-12-21 — Fiche issue de la scission de la 112-5 (voir la 112-5a, *Dérogation et scission* : **signal de splitting, déclaré au Project Lead**). **Passe P1 (Opus 5.5), remédiée** : décompte de la fiche **4 issues** (#1925, #1992, #1993, #1998), trois modules, aucune issue partagée avec la 112-5a (9 + 4 = 13). Corrigé : V1-112-5-4 (`EmptyState` : le grep rend huit fichiers dont le composant, un hôte de test, `design-system` et `notice` ; la recette vise les écrans réels). Réfutés : aucun. Prémisses relues au code : `grep -rln EmptyState frontend/src`, `button.svelte:12`, `empty-state.svelte:32`.

- **2026-12-21 — Passe P3 ciblée (Haiku) sur 5fcee5b47 : aucun finding sur cette fiche. **Validation terminée** (P1 Opus 5.5 sur la 112-5, P2 Sonnet, P3 ciblée Haiku).** Statut : ready-for-dev.

- **2026-12-21 — Revue P2 (Sonnet) sur 0fb68ad36..7e0d4c4d4 : 0/0/0/0.** Remédiation de la P1 conforme (R1800, marque « (archivé) » des quatre locales, renvoi R1801 vers `sec:plan-comptable-archivage`, `sitesTotal` 5565). Remarque sans sévérité : l'onboarding appelle aussi `loadI18nMessages`, cas rare non écrit. **Boucle de revue close** (P1 Opus 0/0/2/2, P2 Sonnet 0/0/0/0).

## Dev Agent Record

*(développement 2026-12-21, Sonnet 5.5)*

**Étape 0** : tête `72662c307` = tête de l'epic, fusion sans objet. Lignes citées relues, toutes exactes : `settings/dunning/+page.svelte:208` `fetchAccounts(false)` ; `fee-income-account.ts:32-35` repli `#id` ; `app.html:2` `lang="fr"` ; `i18n.svelte.ts` `_locale = data.locale` ; `button.svelte:12` `border-border` ; `empty-state.svelte:32` ; `invoices/[id]/+page.svelte:873` `fetchAccounts(false)` pour `settleAccounts`.

**Preuves par issue** (rouge vu au commit « tests rouges », vert au suivant ; la mutation = l'état d'avant le correctif) :
- **#1992** : `i18n.svelte.test.ts` « `<html lang>` suit la locale servie » (M1 : sans l'affectation, rouge) ; `i18n.svelte.ts`, une ligne après `_locale = data.locale`.
- **#1993** : `theme-contrastes.test.ts` « la variante `outline` emploie `border-input` » (M2, rouge avec `border-border`) ; `button.svelte:12`. Q3 : recommandation écrite suivie (jeton `border-input` existant, aucun jeton changé, `dark:border-input` laissé).
- **#1998** : même fichier, « `EmptyState` emploie `border-input` » (M2) ; `empty-state.svelte:32` ; `empty-state.test.ts:28` mis à jour (assertion des classes).
- **#1925** : `dunning-fee-account-page.test.ts` « un compte désigné puis archivé se nomme … » (M3 : `fetchAccounts(false)` rétabli, rouge, `#3`) ; `+page.svelte:208` `fetchAccounts(true)` ; `feeAccountLabel` ajoute « — archivé » quand `!a.active`. **Clé** : `account-archived-label` ne peut pas être réemployée (`lint-i18n-ownership` refuse la clé d'une autre feature) ; clé neuve `dunning-fee-account-archived` dans les quatre locales, `sitesTotal` 5564 → 5565.

**Voisin de #1925 (vérifié, sorti du lot, non touché)** : `SettleInvoiceDialog.svelte:421` appelle le même `feeAccountLabel` avec `settleAccounts` de `invoices/[id]/+page.svelte:873` (`fetchAccounts(false)`) : avec un compte de frais archivé, la fiche de facture affiche toujours `#id`. Conformément à la fiche (cinq modules, recoupement 112-5a), **aucune ligne de `invoices/[id]/+page.svelte` n'est touchée** ; à ouvrir en issue par l'orchestrateur (correctif : `fetchAccounts(true)` à la ligne 873 ; le marqueur est déjà prêt dans `feeAccountLabel`). Autres sites d'`#id` : non inventoriés (hors périmètre).

**Fichiers touchés** : `button.svelte`, `empty-state.svelte`, `i18n.svelte.ts`, `fee-income-account.ts`, `settings/dunning/+page.svelte`, quatre `messages.ftl`, tests (`i18n.svelte.test.ts`, `theme-contrastes.test.ts`, `empty-state.test.ts`, `dunning-fee-account-page.test.ts`, `i18n-keys.test.ts`), manuel `conseils-d-utilisation-au-quotidien.tex` (R1800, page de connexion toujours en `fr`) et `facturation.tex:1106` (R1801, compte de frais archivé nommé). R1800 et R1801 libres sur les branches `story/111-*` et `story/112-*` poussées.

**Ce qui a tourné** : `npm run check` 0 erreur ; `lint-i18n-ownership` vert ; `vitest run` complet : 10 336 tests, deux échecs (`empty-state.test.ts`, `i18n-keys.test.ts`) corrigés ensuite, ces deux fichiers rejoués verts (15 tests), sans relancer la suite entière ; `cargo test -p kesh-i18n` vert ; `npm run build` vert. **Gate complet, E2E complet et `vitest` complet après correction finale : non lancés** (à l'orchestrateur). `ftl` : clé ajoutée sans test E2E.

**Recette visuelle** : `kesh-gate-logs/s112-5b/avant-apres.html` (base `kesh_112_5b`, port 3452, thème clair, serveur arrêté par PID). Boutons à contour : factures, écritures, réglages, rapprochement, contacts, plan comptable, dialogue « Nouveau compte » avec *Annuler* ; listes vides : factures, factures fournisseurs, projets, numéros de client ; frais de rappel avec compte actif puis archivé. « Avant » des contours obtenu en remettant `border-border` dans le DOM de la même page (aucun fichier écrasé). **Absente** : capture « avant » du compte archivé (`#id`), l'ancienne build n'étant pas conservée. Le contour pointillé à 3,33:1 ne paraît pas lourd ; aucun troisième jeton.

- 2026-12-21 — **Passe P2 (Sonnet), remédiée** (Sonnet 5.5). Décompte de la fiche inchangé : **4 issues**. Corrigé : V2-112-5b-1 (recoupement avec la 112-5a sur `invoices/[id]/+page.svelte` déclaré, voisin sorti en issue s'il se vérifie ; chapitre du manuel nommé). Réfutés : aucun. Prémisses relues au code : `conseils-d-utilisation-au-quotidien.tex:119`, § 1 de la fiche.

### Remédiation de la revue P1 (2026-12-21)

- **R1-1 (#1992)** : variante simple. `lang` suit la locale au chargement d'une page connectée ; après une connexion dans l'onglet il ne la suit qu'au prochain rechargement (défaut de fond : #647, non touché). R1800 réécrit en ce sens. **#1992 se ferme en renvoyant à #647 pour ce cas.**
- **R1-2 (#1925)** : marque alignée sur « (archivé) » (`plan-comptable.tex:324`, `settings/invoicing/+page.svelte:221`). La clé `settings-invoicing-account-archived` reste interdite par le lint de propriété : la clé `dunning-fee-account-archived` porte la même forme dans les quatre locales (`(archivé)`, `(archiviert)`, `(archived)`, `(archiviato)`). R1801 renvoie à la règle déjà écrite (`\S\ref{sec:plan-comptable-archivage}` ; refus des paiements et niveaux à frais, R446) au lieu de la réécrire.
- **R1-3** : ligne d'annotation de `sitesTotal` ajoutée (5564 + 1 = 5565, relevé par la garde).
- **R1-4** : contrastes mesurés du contour `border-input` (`#7f8ea3`) : 3,33 sur blanc, 3,19 sur `surface-alt`, 3,04 sur `muted` (survol), 2,85 sur `error-soft` (bouton *Réessayer* d'un avis d'erreur), 2,99 sur `warning-soft`, 2,73 sur `accent`. Admis : un bouton qui porte un texte n'exige pas de contour à 3:1 (WCAG 1.4.11), et le contour passe de 1,05 à 2,85 au pire ; le 3:1 ne vaut pas « partout ».

## Change Log (développement)

- 2026-12-21 — Revue P1 (Opus) : 0/0/2/2, remédiée. Rejeu après remédiation : `npm run check` 0 erreur ; `lint-i18n-ownership` vert ; `npm run build` vert ; `vitest run` complet 583 fichiers, 10 336 tests, tous verts ; capture du compte archivé reprise (« 3490 Frais de rappel (archivé) »). Gate complet et E2E complet : non lancés (orchestrateur).
- **2026-12-22 — Clôture.** Gate complet vert sur la tête 855d86cf6 : gate-ci (run `112-5b`) 9560 passés, 0 échec, 37 ignorés ; frontend 10 336 tests verts ; E2E rejoué (run `112-5b-e2e`) 858 passés, seulement les sept échecs de la KF-029. Le premier E2E (run `112-5b`) avait cinq échecs de plus (`theme-couleurs:80`, `vat-assistant:290`, `vat-return-correction:113`, `vat-return-documents:135`, `wise-import:270` ; 846 passés, 12 échecs, 7 non joués), tous dans ses dix dernières minutes, pendant la compilation d'un autre gate sur la seconde voie ; aucun ne touche un fichier de la story, et aucun ne se reproduit au rejeu sur la même tête : classés comme pollution de l'environnement, non comme échecs attendus. Liste gardée dans `kesh-gate-logs/e112/112-5b-e2e-echecs-run1.txt`. Statut `done`.
- **2026-12-22 — Revue indépendante de la fusion (Haiku) sur 6aaa1b077 : 0/0/2/2.** Rapport local : `kesh-gate-logs/e112/revue-fusion-112-5b.md`. Résolution des conflits juste (`sitesTotal` 5613 + 1 = 5614, garde vitest 11/11 ; `sprint-status.yaml` valide) ; clés Fluent uniques dans les quatre locales ; aucun test ne vise `border-border` des boutons `outline`. **Reclassés en angles morts assumés** (cas rares sans effet sur les comptes, règle du 2026-12-04) : M1 — déjà suivi par l'issue #2203 (P4) ; le dialogue de règlement reçoit les comptes actifs seuls (`invoices/[id]/+page.svelte:873`, `fetchAccounts(false)`, relu) : un compte de frais archivé y apparaît en `#id` et non marqué « (archivé) » ; les paiements qui portent des frais sont alors refusés (R1801), et la marque promise par le manuel est celle des réglages des rappels, où elle s'affiche ; doc-comment de `fee-income-account.ts` précisé. Passer la liste complète changerait `accountIdsWithRole(…, 'Receivable')` (`:146`) : non fait. M2 — après une connexion sans rechargement, `<html lang>` garde la langue d'avant jusqu'au chargement suivant (`+layout.svelte:87-89`, `login/+page.svelte:89`) : limite déjà écrite au manuel (`conseils-d-utilisation-au-quotidien.tex`). LOW : L1 (chemin absolu de la station dans la recette visuelle de cette fiche et de la 112-5a) corrigé par l'orchestrateur, avec les fiches 111-4, 111-6, 111-7 et 113-4 de la même forme ; L2 (le manuel dit « page connectée », les pages de l'assistant posent aussi la langue) laissé : précision sans effet.
