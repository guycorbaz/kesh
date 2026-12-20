# Story 112-5 : frontend — textes, i18n, accessibilité, cosmétique (lot sans risque ; #1086, #1783 et #1530 sorties)

Status: drafted

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, code lu dans `kesh-rel0280` (tête `ad81a4500`, branche de la 0.28.0), fichier d'epic `_bmad-output/planning-artifacts/epic-112-nettoyage.md`. Branche de développement : `story/112-5-frontend-textes-accessibilite`, partie de `main` après l'entrée de la 0.28.0. Les treize issues et leurs commentaires ont été relus (`gh api`, lecture seule), chaque prémisse cherchée au code, **les décomptes de #1086, #1783 et #1530 refaits** (§ *Les trois issues larges*). **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : textes (quatre locales), attributs, une classe CSS ; **aucune règle métier, aucune migration, aucun contrat d'API**.*

## Story

En tant qu'utilisateur de Kesh (et de son lecteur d'écran),
je veux que les écrans ne promettent que ce que Kesh fait (mode Guidé, recherche du règlement groupé), nomment un compte archivé au lieu de `#6`, déclarent leur langue, suivent l'ordre des titres, disent le compte créanciers à désigner, et que les contours de bouton et de liste vide se voient,
afin que le texte à l'écran soit vrai, lisible et dans la langue de l'installation.

## Questions pour Guy (ouvertes, la fiche ne tranche pas)

- **Q1 — #1086 (espaces insécables autour de « »)** : deux façons, **à choisir avant d'écrire la story** (§ *Les trois issues larges*). (A) corriger les catalogues : 265 lignes fr-CH, plus les replis du code et tous les tests qui comparent le texte exact ; (B) **une seule correction au rendu** (`i18nMsg` côté Svelte, le formateur de `kesh-i18n` côté serveur), sans toucher aux catalogues. **Recommandation : B, en story propre (112-6)**, après l'accord de Guy ; elle change aussi les messages d'erreur de l'API (un client qui comparerait le texte exact verrait une espace insécable), ce qui n'est pas un « sans risque ».
- **Q2 — #1783 (it-CH, « voi »)** : l'heuristique de la 58-4 compte **124 messages de plus de 40 caractères** hors refus, **431** sans le filtre de longueur ; faut-il passer au « voi » les **libellés de bouton à l'impératif** (« Salva », « Annulla ») ? **Recommandation** : non, seulement les phrases qui s'adressent à l'utilisateur ; découpage en **112-6/112-7 par domaine** (§ *Les trois issues larges*).
- **Q3 — #1993 (contour des boutons)** : l'issue demande « décider ». **Recommandation : assombrir** par le jeton **existant** `border-input` (§ 5) ; ne pas écrire que « le libellé suffit », l'écran de 280 boutons à contour serait le seul contrôle sans bord visible.
- **Q4 — #1222** : la ligne « compte créanciers » s'affiche-t-elle **toujours** (variante simple, sans lecture de plus) ou **seulement quand le réglage est vide** (nécessite une lecture des réglages de facturation par l'écran) ? **Recommandation : toujours**, formulée comme la ligne TVA voisine (« vérifiez… »).
- **Q5 — #1206** : le motif du refus de finalisation nomme déjà les deux remèdes ; seul le lien vers *Comptes bancaires* manque. **Recommandation : ne pas coder** (cas rare, `RoleAccountLinkedToBankAccount`, ne fausse ni comptes ni données) ; une phrase au manuel, et l'issue se ferme avec elle (règle du 2026-12-04). Alternative : deux liens fixes, mais trois autres causes (`NoRoleAccount`…) ont d'autres remèdes que le lien unique.

## Ce qui se lit au code (`ad81a4500`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1960** | P4 | Vrai : `onboarding-mode-guided-desc` promet « confirmations avant actions » (`messages.ftl` `:99` des quatre locales ; repli `routes/onboarding/+page.svelte:627`). Le mode ne pilote que la densité, les cartes d'accueil (`isGuided`, `RecentEntriesCard.svelte:45`, `OpenInvoicesCard.svelte:55`) et `Ctrl+N` : `grep` de `modeState`/`isGuided` ne rend aucune confirmation. **Le manuel s'en excuse déjà** (`onboarding.tex:33`). | **retenue** (§ 1) |
| **#2078** | P4 | Vrai : placeholder « Nom du tiers, numéro ou référence » (quatre locales, `GroupSettlementModal.svelte:976`) ; côté client la recherche ne lit que `i.invoice_number` (`reconciliation_group_candidates.rs:159-160`), côté fournisseur trois colonnes dont `payment_reference` (`:161-166`). Le manuel dit la règle juste (`reconciliation-bancaire.tex:213`). | **retenue** (§ 2) |
| **#1925** | P4 | Cause **établie** : `fetchAccounts(false)` (`settings/dunning/+page.svelte:208`) n'apporte pas les comptes archivés ; `feeAccountLabel` replie sur `#id` (`fee-income-account.ts:32-35`). | **retenue** (§ 3) |
| **#1992** | P3 | Vrai : `app.html:2` `<html lang="fr">` ; seul `document.documentElement.setAttribute('data-mode', …)` existe (`routes/+layout.svelte:29`) ; la locale est connue dans `loadI18nMessages` (`i18n.svelte.ts:41-47`). | **retenue** (§ 4) |
| **#2048** | P4 | Vrai : `InvoiceForm.svelte:1103` `<h3>Lignes</h3>` ; la page porte un `<h1>` (`invoices/new/+page.svelte:10`, `[id]/edit/+page.svelte:36`), aucun `h2`. | **retenue** (§ 5) |
| **#1993** | P4 | Vrai : `button.svelte:12` `outline: "border-border …"` ; `--color-border: #e2e8f0` (`app.css:37`). **Le jeton est partagé** : `border-border` à 345 endroits, 101 fichiers `.svelte`, et la couche de base l'applique à tout élément sans couleur (`app.css:111-119`). **Ne pas le changer.** Le remède existe : `border-input` → `--border-color-input: #7f8ea3` (3,33:1 sur blanc, tenu par `theme-contrastes.test.ts:74-77` et `:87`). | **retenue** (Q3) |
| **#1998** | P4 | Vrai : `empty-state.svelte:32` `border border-dashed border-border bg-surface-alt` ; huit fichiers l'emploient. Décision du Project Lead du 2026-12-09 : « jeton existant plus foncé ». | **retenue** (§ 5) |
| **#1775** | P4 | **Recompté** (§ 6) : 21 textes en dur aux quatre fichiers de l'issue **plus** 3 non listés ; **la plupart des clés existent déjà** au catalogue. | **retenue** |
| **#1222** | P3 | Vrai : `OnboardingDone.svelte:126-135` (la ligne TVA, la ligne banque conditionnelle) ne dit rien du compte créanciers. | **retenue** (Q4) |
| **#1206** | P4 | Vrai : `OnboardingFinalizeScreen.svelte:86-95` un seul lien (`/settings/invoicing`) ; `RoleAccountLinkedToBankAccount` (`onboarding.rs:1374-1383`) propose deux remèdes. | **retenue sous Q5** (phrase au manuel, sans code) |
| **#1086** | P4 | **Large** : 265 lignes du catalogue fr-CH (298 guillemets), pas seulement les citations. | **sort du lot** → story propre (Q1) |
| **#1783** | P4 | **Large** : 124 à 431 messages selon le périmètre. | **sort du lot** → deux stories (Q2) |
| **#1530** | P4 | **Refactorisation** de 132 clés (§ *Les trois issues larges*) : changement de clés des quatre catalogues, des sites et des tests. | **sort du lot** |

## § 1 — #1960 : la description du mode Guidé

Nouveaux textes (une seule règle : ce que le mode fait — l'espacement et l'aide contextuelle) :

| Locale | `onboarding-mode-guided-desc` |
|---|---|
| fr-CH | `Espacements généreux, aide contextuelle` |
| de-CH | `Grosszügige Abstände, kontextuelle Hilfe` |
| it-CH | `Spaziature generose, aiuto contestuale` |
| en-CH | `Generous spacing, contextual help` |

Le **repli** de `+page.svelte:627` suit **à l'identique** (les gardes exigent repli = catalogue). Le **manuel** (`docs/manual/fr/chapitres/utilisateur/onboarding.tex:33`) dit aujourd'hui « Malgré la description du mode Guidé à l'écran, Kesh ne demande pas plus de confirmations » : la description ne promet plus rien, la phrase se réécrit en règle propre : *« Le mode n'ouvre aucun droit et ne change pas les confirmations : Kesh demande les mêmes dans les deux modes. »* (`grep -rn "confirmations" docs/manual/fr` : un site.)

## § 2 — #2078 : le champ de recherche du règlement groupé

La modale sert les deux familles ; un placeholder par famille serait du code. Variante simple : ne promettre que ce que les deux font : `Nom du tiers ou numéro de facture` (fr-CH), `Name der Gegenpartei oder Rechnungsnummer` (de), `Nome della controparte o numero di fattura` (it, « voi » sans objet ici), `Counterparty name or invoice number` (en). Repli `GroupSettlementModal.svelte:976` identique. La **référence du paiement** d'une facture fournisseur reste cherchable et reste écrite **au manuel seulement** (`reconciliation-bancaire.tex:213`) : rien à y ajouter (une règle s'écrit une fois).

## § 3 — #1925 : le compte archivé se nomme

Au développement, **lire d'abord** : `settings/dunning/+page.svelte:208` passe `fetchAccounts(false)` ; le sélecteur ne propose que `eligibleFeeIncomeAccounts` (actifs : `fee-income-account.ts:19-26`), et le compte archivé est ajouté à part (`:439-441`) avec `feeAccountLabel(accounts, id)`. Correctif : `fetchAccounts(true)` (les archivés **entrent** dans `accounts` ; `eligibleFeeIncomeAccounts` les écarte toujours, `a.active`), et `feeAccountLabel` (`fee-income-account.ts:32`) ajoute le marqueur **quand `!a.active`** : `3490 Frais de rappel — archivé`. La clé `account-archived-label = Archivé` existe déjà (`messages.ftl:229`) : **la réemployer**, sinon une clé neuve dans les quatre locales. **Voisins, même cause, hors lot** : `SettleInvoiceDialog.svelte:421` appelle le même `feeAccountLabel` avec la liste de la fiche de facture, chargée par `fetchAccounts(false)` (`settleAccounts`, `invoices/[id]/+page.svelte:873`) : `#id` s'y verrait aussi. **Vérifier** avant de décider (l'issue ne parle que des réglages) ; si oui, le même patch, l'inventaire s'écrit au Dev Agent Record.

## § 4 — #1992 : `lang` suit la langue chargée

Dans `loadI18nMessages` (`i18n.svelte.ts`, après `_locale = data.locale`) : `document.documentElement.lang = _locale` (garde `typeof document !== 'undefined'`). La langue est celle de l'**installation** (`KESH_LANG`, pas de langue par utilisateur : commentaire `:32-34`), donc un seul site, et « à chaque changement » = à chaque chargement. **Angle mort écrit** : le point d'entrée est authentifié (`+layout.svelte:78-88`, le point de terminaison l'exige) ; la **page de connexion** reste `lang="fr"` tant que personne n'est connecté. Le dire en une phrase au manuel d'accessibilité s'il existe (`grep -rn "lecteur d'écran" docs/manual/fr`), sinon l'écrire en Notes de version/angle mort. Test Vitest : `loadI18nMessages` avec `{ locale: 'de-CH', … }` → `document.documentElement.lang === 'de-CH'` ; **M1** : retirer la ligne.

## § 5 — #2048, #1993, #1998

- **#2048.** `InvoiceForm.svelte:1103` : `<h3>` → `<h2>` (mêmes classes). Le formulaire est utilisé sous un `h1` à la création et à la modification : les deux pages sont couvertes. **Recoupement Epic 70** : `InvoiceForm.svelte` y est modifié (story 70-1b-2, branche `epic/70-factures-recurrentes`) et **sa spec garde `withTags(['wcag2a','wcag2aa'])` en attendant ce correctif** : cette spec **n'est pas dans la 0.28.0**. Le second arrivé résout ; **si l'Epic 70 est dans `main` au développement, retirer `withTags` de cette spec** (l'issue le demande) ; sinon le noter à l'orchestrateur. Test : une analyse axe complète du formulaire (sans `withTags`) ne rend plus `heading-order` (spec ou Vitest + `@testing-library`, au plus simple : un test de composant qui cherche `h2` et pas `h3`).
- **#1993.** `button.svelte:12` : `border-border` → `border-input` dans la variante `outline`. Le `dark:border-input` voisin reste (inerte). **Aucun jeton ne change.** Test : `theme-contrastes.test.ts` porte déjà le contraste de `--border-color-input` ≥ 3:1 ; ajouter l'assertion « la variante `outline` emploie `border-input` » (**M2** : la remettre à `border-border` → rouge).
- **#1998.** `empty-state.svelte:32` : `border-border` → `border-input` (3,33:1 sur blanc, 3,19:1 sur `surface-alt`, test existant `theme-contrastes.test.ts:74-77`). Contrôle par la recette visuelle.

## § 6 — #1775 : libellés français en dur

Sites **recomptés** (`grep -nP '>\s*[A-ZÉÈ][^<>{}]{2,40}\s*<'`) :

| Fichier | Sites | Clé **déjà au catalogue** |
|---|---|---|
| `invoices/[id]/+page.svelte` | `:1217` (`<title>`), `:1585` h1 Facture, `:1603` Date, `:1608` Échéance, `:1614` Conditions de paiement, `:1656-1659` Description, Quantité, Prix unitaire, TVA %, `:1667` Compte de produit, `:1668` Total | `invoice-view-title`, `invoice-form-date`, `invoice-form-due-date`, `invoice-form-payment-terms`, `invoice-line-description`, `-quantity`, `-unit-price`, `-vat-rate`, `-total` ; **à créer** : « Compte de produit » (colonne) |
| `invoices/[id]/edit/+page.svelte` | `:33` `<title>`, `:36` h1 | `invoice-edit-title` ; titre de page : à voir |
| `lib/components/invoices/InvoiceForm.svelte` | `:1050` Date, `:1054` Échéance, `:1103` Lignes, `:1204-1207`, `:1217` | `invoice-form-date`, `-due-date`, `invoice-line-*` ; **à créer** : « Lignes » |
| non listés par l'issue, même fichier | `:1447` Annuler, `:1476` Conflit de version, `:1498` Recharger | `common-cancel`, `invoice-conflict-title` ; « Recharger » à voir |

`invoices/due-dates/+page.svelte` (« Actions », `:584`) est **déjà corrigé** (`:666`, `common-actions`). `invoices/+page.svelte` et `invoices/new` : traités par #339 (fermée). Chaque clé neuve va **dans les quatre locales** (fr-CH, de-CH, it-CH en « voi », en-CH) et le repli identique (`lint-i18n-ownership` : clé du domaine `invoice-*`), puis **recompter `sitesTotal`** de `frontend/src/lib/shared/i18n-keys.test.ts:1851` (une fois, depuis la source) ; les E2E qui citent le texte suivent (par `data-testid` : `grep -rn "Prix unitaire\|Quantité" frontend/tests/e2e`).

## § 7 — #1222 : la ligne « compte créanciers »

`OnboardingDone.svelte:126-135` : une troisième ligne fixe `onboarding-done-todo-payable`, après la TVA (Q4) : fr *« Avant votre première facture fournisseur, vérifiez le compte créanciers dans Administration → Facturation. »*, de *« Prüfen Sie vor Ihrer ersten Lieferantenrechnung das Kreditorenkonto unter Administration → Fakturierung. »*, it *« Prima della vostra prima fattura fornitore, verificate il conto creditori in Amministrazione → Fatturazione. »*, en *« Before your first supplier invoice, check the payables account in Administration → Invoicing. »* ; `data-testid="onboarding-done-todo-payable"`. **Le terme du catalogue est « compte créanciers »** (`settings-invoicing-payable-account`, `messages.ftl:890`) : relire celui des trois autres locales avant de figer la phrase. Manuel : la règle y est (`onboarding.tex:162`) ; ajouter à la même ligne que l'écran le dit.

## § 8 — #1206 (sous Q5)

Aucun code. Tâche **manuel** : une phrase à `onboarding.tex` (près de `:162`) : *la finalisation refusée parce qu'un compte de rôle est lié à un compte bancaire propose deux remèdes (délier ce compte dans Comptes bancaires, ou en désigner un autre dans Facturation) ; l'écran n'offre le lien que vers Facturation.* Puis l'issue se ferme avec cette phrase.

## Les trois issues larges (recomptées)

- **#1086.** Catalogue fr-CH : **265 lignes, 298 guillemets** (`« ` et ` »` avec espace ordinaire), dans **254 messages** ; **aucune** espace insécable aujourd'hui. Mais **de-CH (235 `«`) et it-CH (282 `«`) emploient aussi « »** : le défaut est le leur aussi. Variante A (catalogues) : les replis du code qui contiennent « » (repli = catalogue, garde `i18n-un-repli-par-cle.test.ts`), les assertions de Vitest et de Rust qui comparent le texte (4 923 lignes de `frontend/src` portent « » ou ` »`, dont les tests), 180 specs E2E (690 lignes, surtout des commentaires), 355 lignes de manuel ; **plus** les ` :`, ` ;`, ` ?`, ` !` (1 955 sites en fr-CH, 29 déjà en insécable) si l'on suit la typographie jusqu'au bout. Variante B (au rendu) : deux fonctions (Svelte, Rust), un test chacune, **aucun catalogue** ; mais le texte rendu (donc les messages d'erreur de l'API) change. **Proposition de découpage** : story 112-6 « espaces insécables », après Q1.
- **#1783.** Relevé rejoué (`releve-it-adresse.py` de la 58-4, **6 045 messages lus**) : 202 messages de plus de 40 caractères au « tu » (159) ou au « Lei » (47), dont **78 refus** (déjà traités ou hors de ce relevé) donc **124 hors refus** ; **431** en retirant le filtre de longueur ; le relevé a une liste **fermée** de lemmes : c'est un plancher (32 lignes portent encore `tuo/tua/ti/Suo/Sua`). Répartition des 431 par domaine (premiers préfixes) : `supplier-invoices` 31, `bank-import` 25, `journal-entries` 20, `bank-accounts` 16, `fiscal-years` 15, `vat-returns` 15, `vat-code` 14, `reconciliation-group` 12, … **Proposition** : **112-6** (factures fournisseur, banque, rapprochement, paiements) et **112-7** (écritures, exercices, TVA, API, MCP, administration), chacune ~200 messages, gate `it-CH` sans repli (le repli est en français : le catalogue seul change). **L'italien emploie « voi »** (décision du 2026-11-28) ; Q2 pour les libellés.
- **#1530.** Recompté au 2026-12-20 : 5 402 appels `i18nMsg(` (2 544 à l'étude du 2026-11-24), et **132 clés** portent les sept mots cités (`Annuler` 23, `Date` 24, `Enregistrer` 19, `Nom` 20, `Compte` 18, `Statut` 15, `Montant` 13). Les fondre en `common-*` renomme des clés dans quatre catalogues, tous leurs sites et `sitesTotal` ; l'issue elle-même dit « risque faible » et le commentaire du 2026-11-24 demande de **vérifier les prémisses au code avant tout développement**. **Sort du lot** ; si Guy y tient : une story par mot, mécanique, revue fichier par fichier.

## Critères d'acceptation

1. **AC1 (#1960)** : les quatre locales et le repli disent la même chose (« Espacements généreux, aide contextuelle » et ses trois jumeaux) ; la phrase du manuel est réécrite ; `grep -rn "confirmations avant\|conferme prima\|Bestätigungen vor\|confirmations before" crates frontend docs` ne rend plus rien (le **symptôme**, pas la formulation).
2. **AC2 (#2078)** : le placeholder est le même dans les quatre locales et le repli ; test de la modale mis à jour.
3. **AC3 (#1925)** : avec un compte archivé désigné, le sélecteur affiche `numéro nom — archivé`, jamais `#id` ; test Vitest du sélecteur (le compte archivé dans `fetchAccounts(true)`) ; **M3** : `fetchAccounts(false)` rétabli → rouge.
4. **AC4 (#1992)** : `lang` suit la locale servie ; rouge sous M1.
5. **AC5 (#2048)** : plus de `heading-order` sur le formulaire ; **AC6 (#1993, #1998)** : `border-input` aux deux sites, rouge sous M2 ; contraste ≥ 3:1 par le test existant.
6. **AC7 (#1775)** : plus un texte français en dur aux quatre fichiers (recompter par le `grep`), `sitesTotal` recompté, `i18n-keys.test.ts` et `lint-i18n-ownership` verts.
7. **AC8 (#1222)** : la ligne s'affiche aux quatre locales, `data-testid` posé ; **AC9 (#1206)** : la phrase du manuel est écrite (si Q5 retenue).
8. **AC10** : #1086, #1783 et #1530 **restent ouvertes**, chacune avec un commentaire qui renvoie à la story qui les reprend.

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e112/`, thème clair, base de démonstration)

Un état par contrôle touché : les deux cartes de mode de l'assistant (#1960) ; le champ de recherche du règlement groupé (#2078) ; le sélecteur des frais de rappel avec un compte archivé (#1925) ; la page « Configuration terminée » aux quatre locales (#1222) ; le formulaire de facture et la fiche en **français et en une autre locale** (#1775, #2048, titre `h2`) ; **#1993** : au moins six écrans à boutons à contour (liste des factures, dialogue de confirmation avec *Annuler*, assistant, réglages, journal, rapprochement), avant et après ; **#1998** : **chacun des huit fichiers** qui emploient `EmptyState` (`grep -rln EmptyState frontend/src`), avant et après. **Contrôler** que le contour pointillé à 3,33:1 ne paraît pas lourd ; sinon le dire à Guy plutôt que d'inventer un troisième jeton.

## Tâches (tests d'abord)

1. [ ] Brancher ; reprendre `main` si l'Epic 70 y est entré (§ 5). 2. [ ] #1992 : test + `lang` (M1). 3. [ ] #1993/#1998 : test de variante (M2), deux classes. 4. [ ] #1925 : test (M3), `fetchAccounts(true)`, marqueur ; inventaire des voisins. 5. [ ] #1960 et #2078 : quatre catalogues + replis + tests existants. 6. [ ] #2048 : `h2`. 7. [ ] #1775 : câbler les clés existantes, créer les neuves (4 locales), recompter `sitesTotal`. 8. [ ] #1222 : ligne et clé (4 locales).
9. [ ] **Manuel** (`.tex` seulement) : (a) `onboarding.tex:33` réécrit ; (b) `onboarding.tex:162`, la ligne créanciers dite à l'écran ; (c) phrase de #1206 (Q5) ; (d) `lang` de la page de connexion : angle mort (§ 4) ; chaque règle **une fois**. Passe de validation : vérifier que chacune figure, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` avant de greper.
10. [ ] Recette visuelle. 11. [ ] Gates : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; gate Rust ciblé (`kesh-i18n` : catalogues touchés) puis complet ; **E2E complet** au dernier commit de code (montage de `docs/testing.md`).

## Notes de version

- La description du mode *Guidé* ne promet plus de confirmations ; le champ de recherche du règlement groupé dit ce qu'il cherche ; un compte de frais de rappel archivé se nomme dans les réglages ; la page déclare sa langue aux lecteurs d'écran ; la page « Configuration terminée » rappelle le compte créanciers ; les contours des boutons et des listes vides se distinguent mieux ; les écrans de facture sont traduits dans les quatre langues. Sans migration.

## Angles morts assumés

La page de connexion reste `lang="fr"` (§ 4). Le motif du refus de finalisation n'offre qu'un lien si Q5 est retenue.

## Hors périmètre

#1086, #1783, #1530 ; les autres sites d'un `#id` de compte (§ 3) tant qu'ils ne sont pas relevés ; les libellés de bouton italiens à l'impératif (Q2).

## Change Log

- 2026-12-20 : fiche rédigée (aucune passe de validation encore).

## Dev Agent Record

*(à remplir au développement)*
