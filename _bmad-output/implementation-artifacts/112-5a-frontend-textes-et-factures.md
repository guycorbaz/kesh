# Story 112-5a : frontend — textes, i18n et écrans de facture (lot sans risque ; #1086, #1783 et #1530 sorties ; 112-5b : accessibilité)

Status: done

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

## Change Log (remédiation)

- **2026-12-21 — Revue P1 (Opus) : 0/0/1/4, remédiée** (Sonnet 5.5). R1-1 : 19 sites câblés sur l'i18n (formulaire : placeholder des conditions, aria-label du taux, « Ligne libre », « Depuis catalogue », Enregistrer/Créer ; fiche : Retour, Valider, Modifier, Voir l'écriture comptable, Brouillon ; `ContactPicker` 2 ; `ProductPicker` 6, dont « TVA » seul) ; 4 clés neuves en 4 locales (`invoice-form-create-button`, `invoice-form-payment-terms-placeholder`, `invoice-line-vat-rate-label`, `invoice-vat-short`) ; test étendu (pickers, attributs, `Brouillon`) ; `sitesTotal` 5594 → 5613 relevé par la garde. R1-2 : trois commentaires « en dur » retirés. R1-3 : clé morte `invoice-conflict-body` retirée des 4 locales (grep : aucun site), test de disparition. R1-4 : it « dopo che l'avete aperta », fr « depuis que vous l'avez ouverte » (repli en guillemets doubles, apostrophe). R1-5 : manuel corrigé (rappel toujours affiché ; refus seulement pour le compte débiteurs, vérifié à `OnboardingDone.svelte:132` et à la puce précédente du manuel). Ce qui a tourné : vitest ciblé (113 fichiers, 1744 tests verts), `npm run check` 0 erreur, `lint-i18n-ownership` PASS, `cargo nextest run -p kesh-i18n` 45/45, `npm run build` ; captures fr et en des factures reprises (`avant-apres.html`). Processus arrêtés par PID. Gate complet et E2E : non lancés.
- **Issues fermables** : #1960 oui ; #2078 oui ; #2048 oui (axe non joué, retirer `withTags` à l'intégration de l'Epic 70) ; #1222 oui ; #1206 oui (phrase au manuel) ; **#1775 oui, sous réserve que les messages d'erreur construits en script soient tracés à part**. #1086, #1783, #1530 restent ouvertes.

- **2026-12-21 — Revue P2 (Sonnet) sur 2725660d8..3158ae6d4 : 0/0/0/2.** R2-2 corrigé par l'orchestrateur, texte du manuel seul (`onboarding.tex`) : la finalisation est refusée aussi pour le compte de produit par défaut (`onboarding.rs:1347`, `DefaultInvoiceSetting::Revenue`), relu au code. R2-1 (le test d'inventaire reste une liste fermée) : angle mort déjà déclaré en tête du test, sans changement. **Boucle de revue close** (P1 Opus, P2 Sonnet).
- **2026-12-22 — Clôture.** Gate complet vert sur la tête 1222139c9 : gate-ci (run `112-5a`) 9560 passés, 0 échec, 37 ignorés ; frontend et E2E rejoués (run `112-5a-e2e`) : frontend vert, E2E 858 passés, seulement les sept échecs de la KF-029, aucun « pool timed out » au journal du serveur. Le premier E2E (run `112-5a`) s'était effondré (745 passés, environ 110 échecs) sur l'épuisement du pool de connexions du serveur (75 « pool timed out », 22:23 à 22:53 UTC), environnemental et suivi par la 111-3 (journaux gardés dans `kesh-gate-logs/e111/111-3-pieces/`). Statut `done`.

## Dev Agent Record

*(Sonnet 5.5, 2026-12-21, branche `story/112-5a-frontend-textes-et-factures`.)*

**Étape 0.** `git merge origin/epic/112-nettoyage` : « Déjà à jour » (tête 72662c307). Lignes relues contre l'arbre : catalogues `onboarding-mode-guided-desc` (`:99`), `reconciliation-group-search-placeholder` (`fr-CH:2027`, autres `:1938`), `+page.svelte:627`, `GroupSettlementModal.svelte:975`, `OnboardingDone.svelte` (TVA puis banque), `InvoiceForm.svelte:1103` (`h3`), toutes conformes à la fiche. Écarts de numéro : aucun qui change le comportement.

**Questions de Guy.** Q12 (#1222 ligne toujours affichée ; #1206 phrase au manuel sans code) : recommandation suivie. Q1, Q2 (#1086, #1783, #1530) : issues sorties du lot, non touchées, **restent ouvertes** (AC7 : leur commentaire de renvoi relève de l'orchestrateur, `gh` en écriture m'étant interdit).

**Preuves par issue.**
- #1960 : catalogues des quatre locales + repli `+page.svelte:627` (texte de la fiche) ; test `onboarding/textes-112-5a-i18n.test.ts` rouge puis vert ; manuel `onboarding.tex` (phrase réécrite). `grep -rn "confirmations avant\|conferme prima\|Bestätigungen vor\|confirmations before" crates frontend/src docs/manual` : vide. **Reste un site, sans rapport avec la description du mode** : `docs/kesh-specifications.txt:2445, 2851` (spécification d'origine UX-DR20, archive de planification), non modifié.
- #2078 : placeholder « Nom du tiers ou numéro de facture » (4 locales + repli) ; même test. Le manuel disait déjà la règle (`reconciliation-bancaire.tex:223`), rien ajouté.
- #2048 : `h3` → `h2` (`InvoiceForm.svelte`) ; test de source `invoices/ecrans-facture-i18n.test.ts`. **Non joué** : l'analyse axe complète (la spec Epic 70 qui porte `withTags` n'est pas sur cette branche : `grep withTags` ne rend aucune spec de formulaire de facture) ; sur la recette, `h1` + `h2` « Lignes », aucun `h3` (sortie `titres`).
- #1775 : 21 sites des trois fichiers de l'issue câblés sur les clés existantes ; **3 clés neuves** (`invoice-form-lines-title`, `invoice-conflict-reload`, `invoice-conflict-form-body`) ; en plus des sites de la fiche, le test a trouvé **`Conditions de paiement`** en dur dans `InvoiceForm.svelte:1059` (étiquette sur trois lignes, hors du `grep` de la fiche) et le paragraphe du dialogue de conflit : traités. `invoice-conflict-title` (jusque-là inutilisée) réemployée. `sitesTotal` 5564 → 5594 et `CLES_RELEVEES` 544 → 545 (garde `onboarding-`), relevés par les gardes.
- #1222 : ligne `onboarding-done-todo-payable` (4 locales, `data-testid`) ; test ajouté à `onboarding-fin-i18n.test.ts` ; **mutation M-5a jouée** : ligne retirée de `OnboardingDone.svelte`, 2 tests rouges (repli non demandé, `data-testid` absent) ; fichier restauré (`touch` fait). Manuel `onboarding.tex` (une phrase).
- #1206 : phrase au manuel (`onboarding.tex`, près de la liste des comptes inutilisables) ; aucun code. L'issue se ferme avec la phrase (orchestrateur).

**Ce qui a tourné.** `npm run check` (0 erreur), `npm run lint-i18n-ownership` PASS, `npm run test:unit` 585 fichiers / 10350 tests verts, `npm run build` OK ; `cargo nextest run -p kesh-i18n` 45/45 ; **gate Rust complet, E2E complet et gate-ci : non lancés** (consigne). Aucune spec E2E écrite.

**Recette visuelle** (`/home/gcorbaz/devel/kesh-gate-logs/s112-5a/avant-apres.html`, captures dans `captures/`) : serveur `kesh-api` debug port 3451, base jetable `kesh_112_5a`, `KESH_LANG` par locale ; cartes de mode et fin d'assistant aux quatre locales, champ de recherche groupé vide (fr), formulaire et fiche de facture en fr et en. **Capture « avant » absente** (catalogues compilés dans le serveur ; ancien texte dans le diff). La spec Playwright jetable de recette est gardée hors dépôt (`s112-5a/zz-recette-112-5a.spec.ts.txt`). Processus arrêtés par PID.

**Constat de la passe 1 (corrigé, voir Change Log).** Le constat « hors fiche » de la première rédaction était inexact : ces libellés relèvent de #1775 ; ils sont câblés. **Hors périmètre, à tracer en issues par l'orchestrateur** : les messages d'erreur construits en script (`InvoiceForm.svelte` environ `:479-1003`, `invoices/[id]/+page.svelte` environ `:563, 651, 654, 700`).

**Fichiers.** `crates/kesh-i18n/locales/*/messages.ftl` (×4) ; `frontend/src/routes/onboarding/+page.svelte` ; `lib/features/onboarding/OnboardingDone.svelte` ; `lib/features/reconciliation/GroupSettlementModal.svelte` ; `lib/components/invoices/InvoiceForm.svelte` ; `routes/(app)/invoices/[id]/+page.svelte` et `[id]/edit/+page.svelte` ; tests `onboarding/textes-112-5a-i18n.test.ts`, `onboarding/onboarding-fin-i18n.test.ts`, `invoices/ecrans-facture-i18n.test.ts`, `shared/i18n-keys.test.ts`, `shared/i18n-un-repli-par-cle.test.ts` ; `docs/manual/fr/chapitres/utilisateur/onboarding.tex` (sans marqueur R neuf : phrases ajoutées à des puces existantes). Recoupements : `invoices/[id]/+page.svelte` touché uniquement pour les textes de #1775 (112-5b : `settleAccounts`, `:873`, intact).

- 2026-12-21 — **Passe P2 (Sonnet), remédiée** (Sonnet 5.5). Décompte de la fiche inchangé : **9 issues** (13 au total avec la 112-5b). Corrigés : V2-112-5a-1 (`invoice-line-col-revenue-account` réemployée ; dernière ligne du tableau nommée `InvoiceForm.svelte`) ; V2-112-5a-2 (tests d'abord, test et mutation de #1222, recompte de `sitesTotal`) ; recoupement avec la 112-5b déclaré (V2-112-5b-1). Réfutés : aucun. Prémisses relues au code : `fr-CH/messages.ftl:3370`, existence de `onboarding-fin-i18n.test.ts`, `i18n-keys.test.ts` (`sitesTotal`).
- **2026-12-22 — Revue indépendante de la fusion (Haiku) sur 5a27b8ad9 : 0/0/1/3.** Rapport local : `kesh-gate-logs/e112/revue-fusion-112-5a.md`. Clés Fluent sans doublon, parité des quatre locales, `sprint-status.yaml` valide, aucune interaction avec 112-2 ni 112-3. M1 (le manuel ne nommait pas trois causes de refus de la finalisation : rôle sans compte, compte désigné archivé, compte hors de la société ; `onboarding.rs:1349-1362`, relu) et L1 (« s'il est clos, rouvrez-le d'abord », `onboarding.rs:1376-1380`) corrigés par l'orchestrateur dans `onboarding.tex` ; L2 (commentaire de `textes-112-5a-i18n.test.ts` : la recherche lit aussi la référence du paiement et le numéro du fournisseur) corrigé ; L3 (`common-loading` à trois points dans `InvoiceForm.svelte:1445`) préexistant, laissé. Remédiation de documentation et de commentaire seuls : pas de passe de plus.
