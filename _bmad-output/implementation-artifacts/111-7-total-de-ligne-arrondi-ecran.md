# Story 111.7 : le total de ligne estimé à l'écran s'arrondit au pair, comme le serveur (#1443)

Status: in-progress

*Epic 111 (corrections de la v0.28.0), story 111-7 ; issue [#1443](https://github.com/guycorbaz/kesh/issues/1443) (**P3**). **Sans migration, sans changement du contrat de l'API, aucune facture existante ne change** (voir « Pourquoi rien déjà émis ne bouge »). Fiche rédigée le 2026-12-20 (Sonnet 5.5) ; **code lu sur `kesh-rel0280`**. Décision du kickoff : l'écran s'aligne sur le serveur, jamais l'inverse.*

## Prémisse vérifiée au code

- **Serveur** : `crates/kesh-db/src/repositories/invoices.rs:519-522`, `compute_line_total` = `(qty * unit_price).round_dp(4)` ; `Decimal::round_dp` de `rust_decimal` arrondit **au pair** (`MidpointNearestEven`) — le dépôt le dit lui-même : `kesh-core/src/types/money.rs:98` et `kesh-payment/src/pain001/mod.rs:137` (« À ne pas confondre avec `Decimal::round_dp(2)`, qui arrondit au pair »). Les numéros de ligne de l'issue (`:460`) sont périmés. Appelé par `new_line_total` (`:524-531`), lui-même par `compute_total` (`:538-541`) et l'insertion de ligne (`:578`).
- **Écran** : `frontend/src/lib/features/invoices/invoice-helpers.ts:23` (`const ROUND_HALF_UP = 1`), `:30-36` (`computeLineTotal` : `.round(4, ROUND_HALF_UP)`) et `:44-60` (`computeInvoiceTotal` : même arrondi par ligne avant la somme). **Écart réel** : big.js `RM = 1` est le demi loin de zéro ; `Big.roundHalfEven` vaut `2` (vérifié par exécution de big.js du dépôt : `roundHalfEven = 2`, `roundHalfUp = 1`). **Le commentaire `:14-22` est faux** : il affirme l'équivalence avec `round_dp` « (MidpointAwayFromZero) » ; `round_dp` est au pair.
- Exemple (sans exécuter le serveur) : quantité `0.5` × prix `0.0001` = `0.00005` ⇒ serveur `0.0000`, écran `0.0001` ; `1.5 × 0.0003 = 0.00045` ⇒ serveur `0.0004`, écran `0.0005`. L'écart est d'un dix-millième par ligne ; il ne se propage au centime que si la somme des lignes franchit un demi-centime (la TVA est calculée par ligne sur le `line_total` **serveur**, `kesh-core/src/accounting/vat.rs:56-60`).

## Pourquoi rien déjà émis ne change

**L'écran n'envoie jamais** de total de ligne : `InvoiceForm.svelte` n'emploie `lineTotal` et `totalAmount` (`:643-650`) que pour **afficher** (`:1345`, `:1388`) ; la charge de création/modification ne les porte pas (`grep -n "lineTotal\|totalAmount"` : aucune occurrence dans la construction de la charge) ; le serveur recalcule tout (`new_line_total`). Une facture enregistrée, validée ou émise garde ses `line_total` ; l'écran de consultation les affiche tels que le serveur les a stockés (`invoices/[id]/+page.svelte:1702`, `formatInvoiceTotal(l.lineTotal)`). **Le correctif ne touche que l'estimation affichée en saisie.**

## Inventaire des calculs de total de ligne côté écran (liste close, du symptôme)

Relevé par `grep -rnE "ROUND_HALF|\.round\(|roundHalf|times\(" frontend/src` hors tests, puis lecture :

| Site | Calcul | Concerné ? |
|---|---|---|
| `features/invoices/invoice-helpers.ts:30-36` `computeLineTotal` | `qty × prix`, arrondi 4 déc. demi-haut | **OUI** |
| `features/invoices/invoice-helpers.ts:44-60` `computeInvoiceTotal` | Σ des lignes chiffrées arrondies une à une | **OUI** (même arrondi) |
| `components/invoices/InvoiceForm.svelte:643-650` | consomme les deux fonctions (seul consommateur) | par ricochet : rien à changer |
| `features/supplier-invoices/supplier-invoice-form.ts:96-106` et `:144` | `quantity × prix` **exact**, sans arrondi, puis TVA par `lineVatAmount` | **NON** : le serveur n'arrondit pas non plus (`kesh-core/src/accounting/purchase.rs:56-68`, `purchase_line_total` : refuse un produit à plus de deux décimales, `LineNotInCentimes`) ; l'écran le refuse avant (`:154-157`) |
| `features/journal-entries/vat-amount.ts:30` (TVA par ligne), `fx.ts:93`, `bank-accounts/format.ts:74`, `reports.api.ts:279`, `TransactionSplitModal`, `vat-lines.ts` | demi loin de zéro **voulu** (TVA, cours, affichage), miroir de `MidpointAwayFromZero` du serveur (`kesh-core/.../vat.rs:56-60`, `money.rs:61-69`) | **NON** : autres règles, déjà alignées |
| **Avoirs** (`features/credit-notes/`, `routes/(app)/credit-notes/[id]/+page.svelte:203`) | aucune multiplication à l'écran : le total de ligne affiché est celui du serveur (`line.lineTotal`) ; `credit-note-helpers.ts` ne manipule pas de `Big` | **NON** |
| Prix unitaire (`invoice-line` : `unitPricePayload`, `products/+page.svelte:338` `toFixed(4)`) | mise en forme, pas un total | **NON** |

**Facture fournisseur et avoirs : non concernés** (preuve ci-dessus). **Angles morts assumés** : les lignes négatives (le commentaire `invoice-helpers.ts:19-22` dit que les avoirs devraient « revoir cette équivalence ») n'existent pas à l'écran : une ligne de facture exige `quantity > 0` et `unit_price ≥ 0` (`kesh-api/src/routes/invoices.rs:569` et `:585`) ; `roundHalfEven` est de toute façon **symétrique**, donc sans écart de signe.

## Critères d'acceptation

1. **AC1** : `computeLineTotal` arrondit à 4 décimales **au pair** (`Big.roundHalfEven`) : `('0.5', '0.0001') → '0.0000'`, `('1.5', '0.0003') → '0.0004'`, `('0.5', '0.0003') → '0.0002'` (0.00015 → pair 0.0002). **Les cas d'égalité exacte sont les seuls qui changent** ; un produit non équidistant est identique à l'ancien résultat (`('4.5','200.00') → '900.0000'`, `('0.1','0.2') → '0.0200'`, tests existants inchangés).
2. **AC2** : `computeInvoiceTotal` somme les mêmes lignes arrondies de la même façon ; lignes de texte toujours exclues (tests existants `invoice-helpers.test.ts:23-44` inchangés).
3. **AC3 (une seule définition)** : l'arrondi s'écrit **une fois** (une constante nommée `ROUND_HALF_EVEN = 2` ou `Big.roundHalfEven`, utilisée par les deux fonctions) ; **le commentaire `:14-22` est réécrit** (il dit « au pair, comme `Decimal::round_dp` de `kesh-db` `invoices.rs:520` » et ne parle plus d'équivalence MidpointAwayFromZero) — la règle ne s'annote pas, elle se réécrit.
4. **AC4 (preuve de l'alignement, sans copier les deux côtés du même extracteur)** : un test de **table partagée** : une liste de cas `(quantité, prix, line_total attendu)` figée **dans les deux langages** — côté Rust un test d'unité `compute_line_total` dans `kesh-db` (`invoices.rs`, module de tests) avec les mêmes cas à égalité, côté Vitest le même tableau — pour que **chaque côté** soit figé sur les mêmes cas : changer l'arrondi du serveur fait rougir le test Rust, changer celui de l'écran fait rougir le test Vitest. **Angle mort assumé** : les deux tables sont deux copies ; une dérive entre elles ne rougit rien. *Variante plus simple si Guy préfère* : les cas ne s'écrivent que côté Vitest, avec en commentaire la ligne du serveur ; Question 1.
5. **AC5 (rien d'enregistré ne change)** : aucun fichier hors `invoice-helpers.ts`, son test et (AC4) un test Rust ; aucune route, aucune migration ; `git diff --stat` le montre.

## Tâches

- [ ] **T0** — Relire `invoice-helpers.ts:14-60` et `invoices.rs:519-531` à la tête de la branche d'epic ; confirmer par une exécution (T1) que `round_dp(4)` rend `0.0000` pour `0.00005` et `0.0004` pour `0.00045` (**non exécuté dans cette fiche**).
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #1443`) : `invoice-helpers.test.ts` : table des égalités (AC1) ; somme (AC2) ; **M1** : remettre `ROUND_HALF_UP` → cas à égalité rouges ; **M2** : un seul des deux sites changé → le test de la somme (ou de la ligne) rouge ; **M3** : `roundDown` à la place → rouge. Test Rust (AC4) : une mutation `round_dp_with_strategy(4, MidpointAwayFromZero)` dans `compute_line_total` doit faire rougir la table. *Un test E2E n'est pas utile* : l'estimation s'affiche, rien ne s'enregistre ; **un seul cas Playwright** peut montrer que le **total** estimé égale celui rendu après enregistrement, sur l'exemple à deux lignes `1 × 10.0049` et `0.5 × 0.0001` : le serveur enregistre `10.0049` (affiché `10.00`), l'écran estimait `10.0050` (affiché `10.01`) avant le correctif ; on lit le total (`InvoiceForm.svelte:1388`, `data-testid` à relever au développement) avant et après l'enregistrement. *Relu au code : l'écran formate les totaux **à deux décimales** (`formatInvoiceTotal` → `formatAmountOr` sans décimales → `formatSwissAmount(big, 2)`) ; la ligne seule `0.5 × 0.0001` s'affiche « 0.00 » des deux côtés, avant comme après le correctif, donc ne distingue rien ; l'écart ne se voit qu'au **total**, par accumulation (d'où le cas à deux lignes, que le test Playwright d'une ligne unique manquerait).*
- [ ] **T2 — Le code** (un fichier : `invoice-helpers.ts`).
- [ ] **T3 — Propagation** : `grep -rn "ROUND_HALF_UP\|roundHalfUp\|\.round(4" frontend/src` ; `grep -rn "round_dp(4)" crates` ; tout site non listé à l'inventaire se note au Dev Agent Record.
- [ ] **T4 — Recette visuelle** (hors dépôt, `kesh-gate-logs/e111/111-7/`) : les deux lignes `1 × 10.0049` et `0.5 × 0.0001` : le **total** affiché avant enregistrement (`10.00`) est celui d'après enregistrement ; avant le correctif l'écran montrait `10.01`. Les totaux s'affichent au centime.
- [ ] **T5 — Manuel** : voir ci-dessous.
- [ ] **T6 — Gates** : ciblé (`npm run check`, `npx vitest run src/lib/features/invoices`) ; si AC4 côté Rust : `cargo nextest run -E 'binary(...)'` du module touché ; complet au push (Rust compris dans ce cas), E2E complet au dernier commit de code.

## Question pour Guy

1. **Table partagée Rust + Vitest (AC4) ou test Vitest seul ?** Recommandation : **partagée** (modeste : un test Rust de quatre cas), car la divergence est née d'un commentaire qui affirmait l'équivalence sans test ; coût : un second module (`kesh-db`) en lecture et un test, sous la borne de cinq. Variante simple : Vitest seul, le serveur n'étant pas touché.

## Manuel (T5)

`docs/manual/fr/chapitres/utilisateur/facturation.tex` : **vérifier d'abord** (`grep -n "au pair\|quatre décimales" facturation.tex`) si le chapitre dit comment le total de ligne s'arrondit ; relevé de cette fiche : il dit « quatre décimales au plus » pour le **prix** (`:199`) mais **aucune règle d'arrondi du total de ligne**. Règle visible à écrire, **une fois**, en puce de « Règles et limites » : « Le total d'une ligne est arrondi à quatre décimales, à la valeur paire en cas d'égalité exacte ; les montants s'affichent au centime ; le total affiché pendant la saisie est celui que Kesh enregistrera. » + marqueur `% R<n>`. Cas rare qui ne fausse ni comptes ni données (un dix-millième) : écrit au manuel, **non codé davantage**. Contrôle : PDF aplati.

## Version, modules

Aucune migration ; contrat inchangé ; release `c`. **Modules** : un domaine frontend (`features/invoices`), plus `kesh-db` seulement si AC4 est retenu en table partagée. Sous la borne de cinq.

## Notes de version

Factures : le total d'une ligne estimé pendant la saisie s'arrondit désormais comme celui que Kesh enregistre (au pair en cas d'égalité exacte au dix-millième). Aucune facture enregistrée ne change.

- **2026-12-21 — Passe P2 (Sonnet) : aucun finding sur cette fiche.** **Validation terminée** (P1 Opus 5.5 remédiée, P2 Sonnet sans finding au-dessus de LOW). Statut : ready-for-dev.

## Dev Agent Record / File List / Change Log

*(à remplir ; déclarer les mutations non jouées.)*

### Dev Agent Record (Opus 5.5, 2026-12-21)

**Étape 0.** `git fetch origin` : `origin/epic/111-corrections-bugs` = `ecf86f92b`, ancêtre de la tête de la branche (fusion sans objet). Lignes citées relues sur l'arbre :
- `crates/kesh-db/src/repositories/invoices.rs:520` `fn compute_line_total(qty: Decimal, unit_price: Decimal) -> Decimal {` / `:521` `(qty * unit_price).round_dp(4)` — la fiche cite `:519-522` (doc-comment en `:519`) : inchangé. `new_line_total` `:526`, `compute_total` `:536`, insertion `:578` `let line_total = new_line_total(l);` : conformes.
- `frontend/src/lib/features/invoices/invoice-helpers.ts:23` `const ROUND_HALF_UP = 1;`, `:30-36` `computeLineTotal`, `:44-60` `computeInvoiceTotal`, commentaire `:13-22` : conformes.
- `InvoiceForm.svelte:643-650` (`lineTotal`, `totalAmount`), `:1345` et `:1388` (`formatInvoiceTotal`) : conformes ; seuls consommateurs.
- Choix de l'AC4 : **table partagée Rust + Vitest** (tranché à la validation, prompt de l'orchestrateur).
- Marqueur `R1778` : absent de `docs/manual` sur `origin/main`, `origin/epic/111-corrections-bugs` et les cinq branches `origin/story/111-*` poussées (`git grep -c 'R1778\b'`).

- **2026-12-21 — Passe P1 (Opus 5.5), remédiée.** Décompte de la passe sur la fiche : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 1 LOW (V1-111-7-1, V1-111-7-2) ; sur l'epic : 0/1/5/12. **Aucun finding réfuté.** Prémisses relues au code : `InvoiceForm.svelte:1345` et `:1388` (`formatInvoiceTotal`), `invoice-helpers.ts:105-106` (`formatAmountOr(d, d ?? '')`, sans décimales), `amount-format.ts:25` (`decimals = 2`, et `:53-65` : `formatAmountOr` sans `decimals`) : les totaux s'affichent à deux décimales. Corrigé : recette et cas E2E sur le total de l'exemple à deux lignes, phrase du manuel (affichage au centime), AC4 réécrit (chaque côté figé, dérive non détectée : angle mort).
