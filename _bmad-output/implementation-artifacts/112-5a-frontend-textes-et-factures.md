# Story 112-5a : frontend — textes, i18n et écrans de facture (lot sans risque ; #1086, #1783 et #1530 sorties ; 112-5b : accessibilité)

Status: ready-for-dev

*Fiche rédigée le 2026-12-20 (Sonnet 5.5), workflow `bmad-create-story`, code lu dans `kesh-rel0280` (tête `ad81a4500`, branche de la 0.28.0), fichier d'epic `_bmad-output/planning-artifacts/epic-112-nettoyage.md`. Branche de développement : `story/112-5a-frontend-textes-et-factures`, partie de `main` après l'entrée de la 0.28.0. **Scission de la 112-5 d'origine** (passe P1 de validation, 2026-12-21) : voir *Dérogation et scission* ; la 112-5b porte la moitié accessibilité et contours. Les issues et leurs commentaires ont été relus (`gh api`, lecture seule), chaque prémisse cherchée au code, **les décomptes de #1086, #1783 et #1530 refaits** (§ *Les trois issues larges*). **Rien n'a été compilé ni exécuté** : aucun test ci-dessous n'a encore été vu rouge, aucune capture prise. Lot **sans risque** : textes (quatre locales), attributs ; **aucune règle métier, aucune migration, aucun contrat d'API**.*

## Story

En tant qu'utilisateur de Kesh,
je veux que les écrans ne promettent que ce que Kesh fait (mode Guidé, recherche du règlement groupé), que les écrans de facture soient traduits et suivent l'ordre des titres, et que la page « Configuration terminée » dise le compte créanciers à désigner,
afin que le texte à l'écran soit vrai et dans la langue de l'installation.

## Dérogation et scission

**Signal de splitting, déclaré au Project Lead** (règle de splitting préventif : plus de cinq modules ; décision de l'orchestrateur du 2026-12-21, à confirmer par Guy). La 112-5 d'origine changeait le code de production dans **sept modules** (`kesh-i18n`, l'onboarding, `features/reconciliation`, `features/dunning`, `shared/utils`, `components/ui`, les factures) sans section de dérogation. Elle se scinde, par domaine du frontend, sans issue en double :

- **112-5a** (cette fiche) : textes et factures — #1960, #2078, #1222, #1206, #1775, #2048 ; **quatre modules** : `kesh-i18n` (catalogues), l'onboarding, `features/reconciliation`, les factures (`InvoiceForm.svelte`, `invoices/[id]`, `edit`). #2048 (`h3` → `h2`) rejoint #1775 parce que les deux touchent `InvoiceForm.svelte`. Y restent aussi les trois sorties du lot : #1086, #1783, #1530.
- **112-5b** : accessibilité et contours — #1992, #1993, #1998, #1925 ; **trois modules** : `shared/utils` (`i18n.svelte.ts`, `app.html`), `components/ui` (`button.svelte`, `empty-state.svelte`), `features/dunning` (`fee-income-account.ts`, `settings/dunning`).

**Recoupement avec la 112-5b** : la 112-5b envisage, si son voisin se vérifie, de corriger `fetchAccounts(false)` à `invoices/[id]/+page.svelte:873` (`settleAccounts`), fichier que la présente fiche réécrit pour #1775 : ordre de fusion 112-5a puis 112-5b (la 5b reprend `main`), ou voisin sorti du lot en issue ; la 112-5b le déclare aussi.

**Recoupement** : #2078 (cette fiche) et #1264 (112-1) modifient tous deux `GroupSettlementModal.svelte`, son test et les quatre catalogues : ordre de fusion 112-1 puis 112-5a, ou le second arrivé reprend l'autre.

## Questions pour Guy (ouvertes, la fiche ne tranche pas)

- **Q1 — #1086 (espaces insécables autour de « »)** : deux façons, **à choisir avant d'écrire la story** (§ *Les trois issues larges*). (A) corriger les catalogues : 265 lignes fr-CH, plus les replis du code et tous les tests qui comparent le texte exact ; (B) **une seule correction au rendu** (`i18nMsg` côté Svelte, le formateur de `kesh-i18n` côté serveur), sans toucher aux catalogues. **Recommandation : B, en story propre (112-6)**, après l'accord de Guy ; elle change aussi les messages d'erreur de l'API (un client qui comparerait le texte exact verrait une espace insécable), ce qui n'est pas un « sans risque ».
- **Q2 — #1783 (it-CH, « voi »)** : l'heuristique de la 58-4 compte **124 messages de plus de 40 caractères** hors refus, **431** sans le filtre de longueur ; faut-il passer au « voi » les **libellés de bouton à l'impératif** (« Salva », « Annulla ») ? **Recommandation** : non, seulement les phrases qui s'adressent à l'utilisateur ; découpage en **112-7 et 112-8 par domaine** (112-6 est la story des espaces insécables, Q1) (§ *Les trois issues larges*).
- **Q4 — #1222** : la ligne « compte créanciers » s'affiche-t-elle **toujours** (variante simple, sans lecture de plus) ou **seulement quand le réglage est vide** (nécessite une lecture des réglages de facturation par l'écran) ? **Recommandation : toujours**, formulée comme la ligne TVA voisine (« vérifiez… »).
- **Q5 — #1206** : le motif du refus de finalisation nomme déjà les deux remèdes ; seul le lien vers *Comptes bancaires* manque. **Recommandation : ne pas coder** (cas rare, `RoleAccountLinkedToBankAccount`, ne fausse ni comptes ni données) ; une phrase au manuel, et l'issue se ferme avec elle (règle du 2026-12-04). Alternative : deux liens fixes, mais trois autres causes (`NoRoleAccount`…) ont d'autres remèdes que le lien unique.

## Ce qui se lit au code (`ad81a4500`)

| Issue | Prio | État au code | Décision |
|---|---|---|---|
| **#1960** | P4 | Vrai : `onboarding-mode-guided-desc` promet « confirmations avant actions » (`messages.ftl` `:99` des quatre locales ; repli `routes/onboarding/+page.svelte:627`). Le mode ne pilote que la densité, les cartes d'accueil (`isGuided`, `RecentEntriesCard.svelte:45`, `OpenInvoicesCard.svelte:55`) et `Ctrl+N` : `grep` de `modeState`/`isGuided` ne rend aucune confirmation. **Le manuel s'en excuse déjà** (`onboarding.tex:33`). | **retenue** (§ 1) |
| **#2078** | P4 | Vrai : placeholder « Nom du tiers, numéro ou référence » (quatre locales, `GroupSettlementModal.svelte:976`) ; côté client la recherche ne lit que `i.invoice_number` (`reconciliation_group_candidates.rs:159-160`), côté fournisseur trois colonnes dont `payment_reference` (`:161-166`). Le manuel dit la règle juste (`reconciliation-bancaire.tex:213`). | **retenue** (§ 2) |
| **#1775** | P4 | **Recompté** (§ 4) : 21 textes en dur aux quatre fichiers de l'issue **plus** 3 non listés ; **la plupart des clés existent déjà** au catalogue. | **retenue** |
| **#1222** | P3 | Vrai : `OnboardingDone.svelte:126-135` (la ligne TVA, la ligne banque conditionnelle) ne dit rien du compte créanciers. | **retenue** (Q4) |
| **#1206** | P4 | Vrai : `OnboardingFinalizeScreen.svelte:86-95` un seul lien (`/settings/invoicing`) ; `RoleAccountLinkedToBankAccount` (`onboarding.rs:1374-1383`) propose deux remèdes. | **retenue sous Q5** (phrase au manuel, sans code) |
| **#2048** | P4 | Vrai : `InvoiceForm.svelte:1103` `<h3>Lignes</h3>` ; la page porte un `<h1>` (`invoices/new/+page.svelte:10`, `[id]/edit/+page.svelte:36`), aucun `h2`. | **retenue** (§ 3) |
| **#1086** | P4 | **Large** : 265 lignes du catalogue fr-CH (298 guillemets), pas seulement les citations. | **sort du lot** → story propre (Q1) |
| **#1783** | P4 | **Large** : 124 à 431 messages selon le périmètre. | **sort du lot** → deux stories (Q2) |
| **#1530** | P4 | **Refactorisation** de 132 clés (§ *Les trois issues larges*) : changement de clés des quatre catalogues, des sites et des tests. | **sort du lot** |

## § 1 — #1960 : la description du mode Guidé

Nouveaux textes (une seule règle : ce que le mode fait — l'espacement et les indications de la page d'accueil, seules aides contextuelles que le code montre : deux phrases d'accueil, `RecentEntriesCard.svelte:45`, `OpenInvoicesCard.svelte:55` ; le manuel le dit déjà, `onboarding.tex:29` : « Il change aussi les indications de la page d'accueil ») :

| Locale | `onboarding-mode-guided-desc` |
|---|---|
| fr-CH | `Espacements généreux, indications sur la page d'accueil` |
| de-CH | `Grosszügige Abstände, Hinweise auf der Startseite` |
| it-CH | `Spaziature generose, indicazioni nella pagina iniziale` |
| en-CH | `Generous spacing, hints on the home page` |

Le **repli** de `+page.svelte:627` suit **à l'identique** (les gardes exigent repli = catalogue). Le **manuel** (`docs/manual/fr/chapitres/utilisateur/onboarding.tex:33`) dit aujourd'hui « Malgré la description du mode Guidé à l'écran, Kesh ne demande pas plus de confirmations » : la description ne promet plus rien, la phrase se réécrit en règle propre : *« Le mode n'ouvre aucun droit et ne change pas les confirmations : Kesh demande les mêmes dans les deux modes. »* (`grep -n "confirmations" docs/manual/fr/chapitres/utilisateur/onboarding.tex` : un site, `:33` ; `import-bancaire.tex:375` en porte un autre, sans rapport — les confirmations de l'import — et ne se touche pas.)

## § 2 — #2078 : le champ de recherche du règlement groupé

La modale sert les deux familles ; un placeholder par famille serait du code. Variante simple : ne promettre que ce que les deux font : `Nom du tiers ou numéro de facture` (fr-CH), `Name der Gegenpartei oder Rechnungsnummer` (de), `Nome della controparte o numero di fattura` (it, « voi » sans objet ici), `Counterparty name or invoice number` (en). Repli `GroupSettlementModal.svelte:976` identique. La **référence du paiement** d'une facture fournisseur reste cherchable et reste écrite **au manuel seulement** (`reconciliation-bancaire.tex:223`) : rien à y ajouter (une règle s'écrit une fois).

## § 3 — #2048 : le titre « Lignes »

- **#2048.** `InvoiceForm.svelte:1103` : `<h3>` → `<h2>` (mêmes classes). Le formulaire est utilisé sous un `h1` à la création et à la modification : les deux pages sont couvertes. **Recoupement Epic 70** : `InvoiceForm.svelte` y est modifié (story 70-1b-2, branche `epic/70-factures-recurrentes`) et **sa spec garde `withTags(['wcag2a','wcag2aa'])` en attendant ce correctif** : cette spec **n'est pas dans la 0.28.0**. Le second arrivé résout ; **si l'Epic 70 est dans `main` au développement, retirer `withTags` de cette spec** (l'issue le demande) ; sinon le noter à l'orchestrateur. Test : une analyse axe complète du formulaire (sans `withTags`) ne rend plus `heading-order` (spec ou Vitest + `@testing-library`, au plus simple : un test de composant qui cherche `h2` et pas `h3`).

## § 4 — #1775 : libellés français en dur

Sites **recomptés** (`grep -nP '>\s*[A-ZÉÈ][^<>{}]{2,40}\s*<'`) :

| Fichier | Sites | Clé **déjà au catalogue** |
|---|---|---|
| `invoices/[id]/+page.svelte` | `:1217` (`<title>`), `:1585` h1 Facture, `:1603` Date, `:1608` Échéance, `:1614` Conditions de paiement, `:1656-1659` Description, Quantité, Prix unitaire, TVA %, `:1667` Compte de produit, `:1668` Total | `invoice-view-title`, `invoice-form-date`, `invoice-form-due-date`, `invoice-form-payment-terms`, `invoice-line-description`, `-quantity`, `-unit-price`, `-vat-rate`, `-total` ; **réemployer** `invoice-line-col-revenue-account` (« Compte de produit », `crates/kesh-i18n/locales/fr-CH/messages.ftl:3370` : ne pas la recréer, cf. #1530) |
| `invoices/[id]/edit/+page.svelte` | `:33` `<title>`, `:36` h1 | `invoice-edit-title` ; titre de page : à voir |
| `lib/components/invoices/InvoiceForm.svelte` | `:1050` Date, `:1054` Échéance, `:1103` Lignes, `:1204-1207`, `:1217` | `invoice-form-date`, `-due-date`, `invoice-line-*` ; **à créer** : « Lignes » |
| non listés par l'issue (`grep -nP` rend aussi) | `invoices/[id]/+page.svelte:1579` et `invoices/[id]/edit/+page.svelte:38`, tous deux `<p class="text-sm text-text-muted">Chargement…</p>` | `common-loading` (à relire : le repli `Chargement...` du relevé Vitest, typographie seule, tolérée) |
| non listés par l'issue, **`lib/components/invoices/InvoiceForm.svelte`** (et non `invoices/[id]/+page.svelte` : ces lignes n'y sont pas) | `:1447` Annuler, `:1476` Conflit de version, `:1498` Recharger | `common-cancel`, `invoice-conflict-title` ; « Recharger » à voir |

`invoices/due-dates/+page.svelte` (« Actions », `:584`) est **déjà corrigé** (`:666`, `common-actions`). `invoices/+page.svelte` et `invoices/new` : traités par #339 (fermée). Chaque clé neuve va **dans les quatre locales** (fr-CH, de-CH, it-CH en « voi », en-CH) et le repli identique (`lint-i18n-ownership` : clé du domaine `invoice-*`), puis **recompter `sitesTotal`** de `frontend/src/lib/shared/i18n-keys.test.ts:1851` (une fois, depuis la source) ; les E2E qui citent le texte suivent (par `data-testid` : `grep -rn "Prix unitaire\|Quantité" frontend/tests/e2e`).

## § 5 — #1222 : la ligne « compte créanciers »

`OnboardingDone.svelte:126-135` : une troisième ligne fixe `onboarding-done-todo-payable`, après la TVA (Q4) : fr *« Avant votre première facture fournisseur, vérifiez le compte créanciers dans Administration → Facturation. »*, de *« Prüfen Sie vor Ihrer ersten Lieferantenrechnung das Kreditorenkonto unter Administration → Fakturierung. »*, it *« Prima della vostra prima fattura fornitore, verificate il conto creditori in Amministrazione → Fatturazione. »*, en *« Before your first supplier invoice, check the payables account in Administration → Invoicing. »* ; `data-testid="onboarding-done-todo-payable"`. **Le terme du catalogue est « compte créanciers »** (`settings-invoicing-payable-account`, `messages.ftl:890`) : relire celui des trois autres locales avant de figer la phrase. Manuel : la règle y est (`onboarding.tex:162`) ; ajouter à la même ligne que l'écran le dit.

## § 6 — #1206 (sous Q5)

Aucun code. Tâche **manuel** : une phrase à `onboarding.tex` (près de `:162`) : *la finalisation refusée parce qu'un compte de rôle est lié à un compte bancaire propose deux remèdes (délier ce compte dans Comptes bancaires, ou en désigner un autre dans Facturation) ; l'écran n'offre le lien que vers Facturation.* Puis l'issue se ferme avec cette phrase.

## Les trois issues larges (recomptées)

- **#1086.** Catalogue fr-CH : **265 lignes, 298 guillemets** (`« ` et ` »` avec espace ordinaire), dans **254 messages** ; **aucune** espace insécable aujourd'hui. Mais **de-CH (235 `«`) et it-CH (282 `«`) emploient aussi « »** : le défaut est le leur aussi. Variante A (catalogues) : les replis du code qui contiennent « » (repli = catalogue, garde `i18n-un-repli-par-cle.test.ts`), les assertions de Vitest et de Rust qui comparent le texte (4 923 lignes de `frontend/src` portent « » ou ` »`, dont les tests), 180 specs E2E (690 lignes, surtout des commentaires), 355 lignes de manuel ; **plus** les ` :`, ` ;`, ` ?`, ` !` (1 955 sites en fr-CH, 29 déjà en insécable) si l'on suit la typographie jusqu'au bout. Variante B (au rendu) : deux fonctions (Svelte, Rust), un test chacune, **aucun catalogue** ; mais le texte rendu (donc les messages d'erreur de l'API) change. **Proposition de découpage** : story 112-6 « espaces insécables », après Q1.
- **#1783.** Relevé rejoué (`releve-it-adresse.py` de la 58-4, **6 045 messages lus**) : 202 messages de plus de 40 caractères au « tu » (159) ou au « Lei » (47), dont **78 refus** (déjà traités ou hors de ce relevé) donc **124 hors refus** ; **431** en retirant le filtre de longueur ; le relevé a une liste **fermée** de lemmes : c'est un plancher (32 lignes portent encore `tuo/tua/ti/Suo/Sua`). Répartition des 431 par domaine (premiers préfixes) : `supplier-invoices` 31, `bank-import` 25, `journal-entries` 20, `bank-accounts` 16, `fiscal-years` 15, `vat-returns` 15, `vat-code` 14, `reconciliation-group` 12, … **Proposition** : **112-7** (factures fournisseur, banque, rapprochement, paiements) et **112-8** (écritures, exercices, TVA, API, MCP, administration), chacune ~200 messages, gate `it-CH` sans repli (le repli est en français : le catalogue seul change). **L'italien emploie « voi »** (décision du 2026-11-28) ; Q2 pour les libellés.
- **#1530.** Recompté au 2026-12-20 : 5 402 appels `i18nMsg(` (2 544 à l'étude du 2026-11-24), et **132 clés** portent les sept mots cités (`Annuler` 23, `Date` 24, `Enregistrer` 19, `Nom` 20, `Compte` 18, `Statut` 15, `Montant` 13). Les fondre en `common-*` renomme des clés dans quatre catalogues, tous leurs sites et `sitesTotal` ; l'issue elle-même dit « risque faible » et le commentaire du 2026-11-24 demande de **vérifier les prémisses au code avant tout développement**. **Sort du lot** ; si Guy y tient : une story par mot, mécanique, revue fichier par fichier.

## Critères d'acceptation

1. **AC1 (#1960)** : les quatre locales et le repli disent la même chose (« Espacements généreux, indications sur la page d'accueil » et ses trois jumeaux) ; la phrase du manuel est réécrite ; `grep -rn "confirmations avant\|conferme prima\|Bestätigungen vor\|confirmations before" crates frontend docs` ne rend plus rien (le **symptôme**, pas la formulation).
2. **AC2 (#2078)** : le placeholder est le même dans les quatre locales et le repli ; test de la modale mis à jour.
3. **AC3 (#2048)** : plus de `heading-order` sur le formulaire.
4. **AC4 (#1775)** : plus un texte français en dur aux quatre fichiers (recompter par le `grep`, **y compris** `invoices/[id]/+page.svelte:1579` et `edit/+page.svelte:38`), `sitesTotal` recompté, `i18n-keys.test.ts` et `lint-i18n-ownership` verts.
5. **AC5 (#1222)** : la ligne s'affiche aux quatre locales, `data-testid` posé ; **AC6 (#1206)** : la phrase du manuel est écrite (si Q5 retenue).
6. **AC7** : #1086, #1783 et #1530 **restent ouvertes**, chacune avec un commentaire qui renvoie à la story qui les reprend.

## Recette visuelle (captures hors dépôt, `kesh-gate-logs/e112/`, thème clair, base de démonstration)

Un état par contrôle touché : les deux cartes de mode de l'assistant (#1960) ; le champ de recherche du règlement groupé (#2078) ; la page « Configuration terminée » aux quatre locales (#1222) ; le formulaire de facture et la fiche en **français et en une autre locale** (#1775, #2048, titre `h2`).

## Tâches (tests d'abord)

1. [ ] Brancher ; reprendre `main` si l'Epic 70 y est entré (§ 3). 2. [ ] #1960 et #2078 : **tests d'abord** (les deux `GroupSettlementModal.test.ts`/cartes de mode existants, rouges contre l'ancien texte), puis quatre catalogues + replis. 3. [ ] #2048 : `h2`. 4. [ ] #1775 : câbler les clés existantes, créer les neuves (4 locales), recompter `sitesTotal` (`i18n-keys.test.ts:1851`, valeur 5564). 5. [ ] #1222 : **test Vitest d'abord** de la ligne `onboarding-done-todo-payable` (patron : `features/onboarding/onboarding-fin-i18n.test.ts` ; rouge sans la ligne), puis ligne et clé (4 locales), `sitesTotal` recompté (la clé neuve ajoute un site). Mutation **M-5a** : retirer la ligne de `OnboardingDone.svelte` : le test rougit.
6. [ ] **Manuel** (`.tex` seulement) : (a) `onboarding.tex:33` réécrit ; (b) `onboarding.tex:162`, la ligne créanciers dite à l'écran ; (c) phrase de #1206 (Q5) ; chaque règle **une fois**. Passe de validation : vérifier que chacune figure, `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '` avant de greper.
7. [ ] Recette visuelle. 8. [ ] Gates : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; gate Rust ciblé (`kesh-i18n` : catalogues touchés) puis complet ; **E2E complet** au dernier commit de code (montage de `docs/testing.md`).

## Notes de version

- La description du mode *Guidé* ne promet plus de confirmations ; le champ de recherche du règlement groupé dit ce qu'il cherche ; la page « Configuration terminée » rappelle le compte créanciers ; les écrans de facture sont traduits dans les quatre langues et suivent l'ordre des titres. Sans migration.

## Angles morts assumés

Le motif du refus de finalisation n'offre qu'un lien si Q5 est retenue.

## Hors périmètre

#1086, #1783, #1530 ; la 112-5b (#1992, #1993, #1998, #1925) ; les libellés de bouton italiens à l'impératif (Q2).

## Change Log

- 2026-12-20 : fiche rédigée (aucune passe de validation encore).
- 2026-12-21 — **Passe P1 (Opus 5.5), remédiée** (Sonnet 5.5). **Signal de splitting, déclaré au Project Lead** : la 112-5 d'origine (13 issues listées, 10 traitées, sept modules de production) se scinde en **112-5a** (cette fiche : 9 issues listées dont 6 traitées et 3 sorties) et **112-5b** (4 issues) ; 9 + 4 = 13, aucune issue en double. Corrigés : V1-112-5-1 (scission, section *Dérogation et scission*) ; V1-112-5-2 (texte du mode Guidé : « indications sur la page d'accueil », le code ne montre que deux phrases d'accueil ; `grep confirmations` : un second site sans rapport, `import-bancaire.tex:375`) ; V1-112-5-3 (§ 4 : deux sites `Chargement…` ajoutés) ; V1-112-5-4 (règle de la recherche à `reconciliation-bancaire.tex:223` ; numéro **112-6** donné deux fois : #1086 garde 112-6, #1783 passe à 112-7 et 112-8 ; `EmptyState` : traité à la 112-5b). Réfutés : aucun. Prémisses relues au code : `onboarding.tex:29, :33`, `import-bancaire.tex:375`, `reconciliation-bancaire.tex:223`, `invoices/[id]/+page.svelte:1579`, `edit/+page.svelte:38`, `RecentEntriesCard.svelte:45`.

- **2026-12-21 — Passe P3 ciblée (Haiku) sur 5fcee5b47 : 0/0/0/1.** LOW de texte (V3-112-5a-1, citation `:5564` → valeur à `:1851`) corrigé par l'orchestrateur, vérifié par grep, sans passe de plus. **Validation terminée** (P1 Opus 5.5, P2 Sonnet, P3 ciblée Haiku). Statut : ready-for-dev.

## Dev Agent Record

*(à remplir au développement)*
- 2026-12-21 — **Passe P2 (Sonnet), remédiée** (Sonnet 5.5). Décompte de la fiche inchangé : **9 issues** (13 au total avec la 112-5b). Corrigés : V2-112-5a-1 (`invoice-line-col-revenue-account` réemployée ; dernière ligne du tableau nommée `InvoiceForm.svelte`) ; V2-112-5a-2 (tests d'abord, test et mutation de #1222, recompte de `sitesTotal`) ; recoupement avec la 112-5b déclaré (V2-112-5b-1). Réfutés : aucun. Prémisses relues au code : `fr-CH/messages.ftl:3370`, existence de `onboarding-fin-i18n.test.ts`, `i18n-keys.test.ts` (`sitesTotal`).
