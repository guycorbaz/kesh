# Story 94-10 : soldes-separateur-milliers

Status: drafted

*Fiche rédigée le 2026-12-08 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/94-10-soldes-separateur-milliers` à `1e5533bea` (tête de l'Epic 94, qui contient la 94-3 ; `origin/main` à `94e3c5b51`, v0.25.1). Étape 0 faite : l'issue relue (`gh issue view 1953`, lecture seule), le symptôme retrouvé au code et **mesuré** (sonde `node` en lecture, voir plus bas), le relevé des formateurs **recompté** sur tout `frontend/src` et `frontend/tests`. Rien n'a été compilé ni exécuté pour cette fiche (hors la sonde `node`) : aucun test ci-dessous n'a encore été vu rouge. Story d'un **epic de nettoyage** (§ *Cadence*) : **frontend seul, affichage seul, aucune migration, aucun changement de contrat de l'API, aucune règle métier changée, aucun montant ne change.** Issue : #1953 (P4, v0.26.0, retenue par Guy le 2026-12-08). #1031 (la limite d'`Intl.NumberFormat` v3, traitée par la 94-3 au doc-comment) est touchée par la même réécriture : voir D3.*

## Story

En tant qu'utilisateur de Kesh,
je veux que les soldes des comptes bancaires s'écrivent comme tous les autres montants (apostrophe des milliers, point décimal : `18’450.30 CHF`),
afin que la tuile « Comptes bancaires » de l'accueil ne montre plus, à côté des « Dernières écritures » et des graphiques, une autre écriture des mêmes nombres.

## Vérification préalable (le défaut est toujours là)

Sur `1e5533bea` (identique à `origin/main` sur ces fichiers) :

- `frontend/src/lib/features/bank-accounts/format.ts:72-77` : `formatChfBalance` appelle `new Intl.NumberFormat('fr-CH', { style: 'currency', currency: 'CHF', minimumFractionDigits: 2 })` ; `:362-367` : `CHF_EXACT`, même locale, `maximumFractionDigits: 4`, appelé par `formatChfExact` (`:381`). Les autres écrans passent par `formatSwissAmount` (`frontend/src/lib/shared/utils/amount-format.ts:25-37`, apostrophe U+2019).
- **Sonde** (`node` v22.22.1, `Intl.NumberFormat('fr-CH', {style:'currency', currency:'CHF', minimumFractionDigits:2})`, lecture seule) : `18450.3` → `"18 450.30 CHF"` (séparateur **U+202F**, espace fine insécable ; espace avant `CHF` **U+00A0**) ; `-1234.5` → `"-1 234.50 CHF"` (signe U+002D) ; `0` → `"0.00 CHF"` ; `-0.004` → `"-0.00 CHF"` (d'où la garde de zéro de `toCentimeNumber`, `format.ts:81-84`) ; `1e15+0.5` → groupé à l'espace fine, **non exact** (un `number`).
- L'issue dit juste ; elle n'est ni corrigée ni couverte ailleurs : aucun commit de l'Epic 94, de l'Epic 95 (`epic/95-tableau-de-bord`), 96 ou 98 ne touche `format.ts` (`git diff --stat HEAD...<branche>` sur `format.ts`, `format.test.ts`, `BankAccountsCard.svelte`, `homepage.test.ts`, `RevaluationPanel.svelte`, `amount-format.ts` : vide pour les quatre branches). #1031 reste ouverte (`gh issue view 1031` : OPEN) ; la 94-3 l'a traitée par un doc-comment (« limite assumée »).

## Relevé des sites (grep du symptôme sur tout `frontend/src` et `frontend/tests`)

Commandes : `grep -rnE "formatChfBalance|formatChfExact|CHF_EXACT" frontend/src frontend/tests` ; `grep -rnE "Intl\.NumberFormat|toLocaleString" frontend/src frontend/tests` (sans les tests) ; `grep -rnP "\x{202f}|\x{00a0}" frontend/src frontend/tests` ; `grep -rnE "[0-9][ ][0-9]{3}[.,][0-9]{2}" frontend/src frontend/tests`.

**Formateurs `Intl.NumberFormat` du frontend : trois, plus deux ailleurs.**

| Site | Montant ? | Décision |
|---|---|---|
| `bank-accounts/format.ts:72` `formatChfBalance` | **oui** (solde, écart, total) | **dans le périmètre** (D1) |
| `bank-accounts/format.ts:362` `CHF_EXACT` → `formatChfExact` (`:381`) | **oui** (aperçu et avis du solde d'ouverture) | **dans le périmètre** (D1, D3) |
| `admin-backup/backup-format.ts:21` `formatBackupSize` (`style: 'unit'`, o/ko/Mo/Go) | non : une taille de fichier | reste : pas un montant, l'unité est localisée par `Intl` |
| `mcp-sends/mcp-sends-format.ts:31` `nombreLocal` (entier, locale de l'installation ; octets d'un envoi, `McpSendDetail.svelte:259-260`) | non : un nombre d'octets | reste, **angle mort déclaré** (une espace de milliers s'y lit : « 24 576 » ; ce n'est ni un montant ni #1953) |
| `Intl.DateTimeFormat`, `Intl.ListFormat`, `Intl.Collator` (dates, listes, tri) | non | hors sujet |
| `toLocaleString` | — | **aucun** appel dans `frontend/src` hors un texte de test (`local-date-guard.test.ts:595`) |

**Appels des deux fonctions : douze, dans cinq fichiers, plus l'appel interne d'`openingAmountPreview`.** Tous affichent un montant avec l'espace fine :

| Fichier | Lignes | Ce qui s'affiche |
|---|---|---|
| `routes/(app)/bank-accounts/+page.svelte` | `:539` (`formatBalance`, colonne solde du tableau) ; `:2109` (avertissement de clôture, `close-balance-warning`) ; `:646`, `:1040`, `:1051` (`formatChfExact` : avis de création et de passation de l'écriture d'ouverture) | solde, avis |
| `features/homepage/BankAccountsCard.svelte` | `:48` (solde comptable), `:68` (solde du relevé), `:84` (écart), `:110` (total) | **la tuile de l'accueil** (c'est le constat de l'issue) |
| `features/fiscal-years/FiscalYearChecks.svelte` | `:100` (K3, « écart de { $amount } entre les livres et le relevé ») | écart |
| `features/fiscal-years/closing-checks-labels.ts` | `:122` (K9, « écart de { $delta } à réévaluer ») | écart |
| `features/fiscal-years/RevaluationPanel.svelte` | `:236` (`chf(v)`, colonnes CHF du panneau de réévaluation) | montants CHF |
| `features/bank-accounts/format.ts` | `:358` (`openingAmountPreview`, via `formatChfExact`) | aperçu du solde d'ouverture |

**Tout est dans le périmètre** : aucun de ces appels n'a de raison de garder l'espace ; **aucun appel ne change** (D1 : les deux fonctions gardent leur nom et leur signature, seul leur corps change). Les tests qui citent la fonction : `format.test.ts` (`:174, :175, :186, :236, :258, :262-264`), `bank-accounts-page.test.ts` (`:899, :904, :910, :922, :925, :999, :1091, :1097, :1108, :1112, :1136, :1144`), `homepage.test.ts` (`:105-113`) ; **aucun** test Playwright ne cite la forme avec espace (les motifs de grep ci-dessus ne rendent que les titres de test `format.test.ts:257`, `bank-accounts-page.test.ts:1082, :1125` et le doc-comment `format.ts:350`, plus des **saisies** de test sans rapport : `TransactionSplitModal.test.ts:794`, `opening-amount-cases.json`).

## Ce que `formatChfBalance` fait de plus que `formatSwissAmount`

| Point | `formatChfBalance` / `formatChfExact` (Intl) | `formatSwissAmount` | Décision |
|---|---|---|---|
| Séparateur de milliers | U+202F (espace fine) | U+2019 (apostrophe) | **le but de la story** : U+2019 |
| Séparateur décimal | `.` | `.` | inchangé |
| Signe | `-` U+002D devant le chiffre | `-` U+002D devant le chiffre | identique, rien à faire |
| Devise | suffixe ` CHF` avec U+00A0 | aucune (les écrans écrivent `… CHF` avec une espace ordinaire, ex. `ManualStatementForm.svelte:615`, ou la phrase i18n `{ $amount } CHF`) | suffixe **gardé dans la fonction**, avec U+00A0 (D2) |
| Arrondi | `big.js` demi loin de zéro au centime, **avant** `Intl` (`toCentimeNumber`) | `big.toFixed(decimals)` | arrondi conservé tel quel : `new Big(x).round(2, Big.roundHalfUp)` puis `formatSwissAmount` (D1) |
| Zéro négatif | gardé à la main (« -0.00 CHF » jamais) | `-0` non gardé | garde **conservée** (D1) |
| Grands montants | passe par un `number` (`toNumber()`) : exact jusqu'à ~9·10¹³ | reste en `Big` : exact sans limite | **gain** : la perte de précision disparaît (D3) |
| Valeur nulle (`null`) | n'accepte pas `null` (`string | Big`) ; l'appelant écrit « — » ou le message « Solde non disponible » | `formatAmountOr` rend `''` | inchangé : les appelants gardent leur traitement de `null` |
| Chaîne illisible | `new Big(x)` lève | `formatAmountOr` rend le repli | inchangé : lève, comme aujourd'hui (un solde du serveur est un `DECIMAL`) |
| Décimales | `formatChfBalance` : deux ; `formatChfExact` : de deux à quatre, **zéros de queue au-delà de deux retirés** | un nombre fixe | voir D3 |

## Décisions

- **D1 — Réutiliser `formatSwissAmount`, ne rien écrire de neuf, ne changer aucun appel.** Les deux fonctions de `format.ts` **gardent leur nom, leur signature et leur emplacement** ; leur corps délègue à `formatSwissAmount` (`$lib/shared/utils/amount-format`, qui n'importe rien de `features/` : aucune dépendance neuve de `bank-accounts` vers `shared/`, déjà admise). `formatChfBalance` : `new Big(balance).round(2, Big.roundHalfUp)`, garde du zéro (`eq(0)` → `new Big(0)`, jamais « -0.00 »), puis `formatSwissAmount(rounded, 2)` suivi du suffixe de D2. **`CHF_EXACT` et `toCentimeNumber` disparaissent** (plus de `Intl`, plus de `number`). *Motif : les douze appels et leurs libellés i18n (`{ $amount }`) ne bougent pas, et les tests qui les citent ne changent que là où ils lisaient la forme ; la story ne recoupe ainsi aucune branche d'epic (voir Recoupements).* Les appelants **ne** sont **pas** migrés vers `formatAmountOr` : il rend `''` pour `null`, là où chaque appelant a son propre repli (« — », message i18n).
- **D2 — Le suffixe ` CHF` reste dans la fonction, avec l'espace insécable U+00A0.** Aujourd'hui le suffixe est écrit par `Intl` avec U+00A0 : le garder évite qu'un « CHF » seul passe à la ligne sous un chiffre dans la tuile étroite (`max-w-[60%]`), et ne change **que** le séparateur de milliers. Les autres écrans écrivent `{ $amount } CHF` avec une espace ordinaire ; la différence (insécable ou non) ne se voit pas et n'est pas harmonisée ici (angle mort, ci-dessous). Une constante exportée (`CHF_SUFFIX = ' CHF'`) évite de répéter le littéral dans les deux fonctions et les tests. Le **signe** reste le trait d'union U+002D devant le chiffre, **comme les autres écrans** : `-1’234.50 CHF`.
- **D3 — `formatChfExact` : mêmes décimales qu'avant, en `Big`, et la limite de #1031 disparaît.** Règle d'arrivée, identique à celle d'`Intl` (`minimumFractionDigits: 2`, `maximumFractionDigits: 4`) : de deux à quatre décimales, les zéros de queue **au-delà de deux** retirés (`'1234.5'` → `1’234.50`, `'1.0050'` → `1.005`, `'0.500'` → `0.50`, `'1.2345'` → `1.2345`) ; au-delà de quatre, arrondi demi loin de zéro (comme `Intl`, jamais atteint : la charge claire a quatre décimales au plus, `openingAmountKind`). Le nombre de décimales se déduit de la valeur par `big.js` (pas de `Intl`, pas de `number`). **Conséquence sur #1031** : la chaîne n'est plus passée à `Intl.NumberFormat` par un cast, le formatage est **exact sur tout moteur** (la limite « Intl.NumberFormat v3, quinze chiffres significatifs » n'existe plus). Le doc-comment de `formatChfExact` écrit par la 94-3 (« **Limite assumée (#1031)** ») est **réécrit** : il dit que le formatage est exact, sans limite de moteur ; la phrase serait fausse sinon (§ *Une promesse fausse dans la documentation est un défaut*). L'issue #1031 reste close sur la 94-3 ; ce que cette story ajoute est tracé au Change Log et aux notes de version, sans écrire sur GitHub. **Le doc-comment de `formatChfBalance`** (« locale `fr-CH` », « seul le résultat … devient un `Number` pour `Intl` — exact jusqu'à ~9·10¹³ CHF ») et celui d'`openingAmountPreview` (« au format suisse de `Intl` pour `fr-CH` (`1 234.50 CHF`, … espace fine insécable, U+202F) ») sont **réécrits** (apostrophe, `Big`, `1’234.50 CHF`).
- **D4 — Plus de `Intl.NumberFormat` monétaire dans le frontend, tenu par une garde.** Un test Vitest (dans `format.test.ts`, ou un fichier de garde voisin) lit les sources de `frontend/src` (`.ts` et `.svelte`, tests exclus) et refuse `style: 'currency'` et `NumberFormat(` hors de l'ensemble **clos** des deux sites admis (`backup-format.ts`, `mcp-sends-format.ts`, avec leur raison) ; sonde positive (un faux source qui contient `new Intl.NumberFormat('fr-CH', { style: 'currency'`) et plancher du nombre de fichiers lus. *Motif : un montant qui reprendrait `Intl` rouvrirait #1953 sans qu'aucun test ne le voie ; § « Inventorier les sites NON RÉSOLUS ».* Les formateurs de dates, de listes et de tri sont hors de la garde (aucun montant).
- **D5 — Aucun test existant ne sert de preuve à lui seul.** Plusieurs tests comparent `formatChfBalance` à `formatChfBalance` ou à `formatChfExact` (`format.test.ts:174, :175, :186, :258, :262-264` ; `bank-accounts-page.test.ts:899…1144`) : vrais par construction, ils ne prouvent rien de la forme. Les tests de la forme écrivent la **valeur littérale** attendue (`'18’450.30 CHF'`). Les comparaisons croisées restent (elles prouvent que l'avis et l'aperçu disent la même chose).
- **D6 — Le manuel écrit la règle.** Une phrase dans `comptes-bancaires.tex` (voir tâche 7), pas à `tableau-de-bord.tex` (l'Epic 95 réécrit ce chapitre : voir Recoupements). Les PDF ne portent aucune forme avec espace (vérifié, ci-dessous) : rien à retirer.

## Critères d'acceptation

1. **AC-1 (solde, forme).** `formatChfBalance('18450.30')` rend exactement `'18’450.30 CHF'` (U+2019, point, U+00A0) ; `'-1234.5'` → `'-1’234.50 CHF'` ; `'0'` → `'0.00 CHF'` ; `'-0.004'` et `'-0.0000'` → `'0.00 CHF'` (jamais « -0.00 ») ; `'1234.5650'` → `'1’234.57 CHF'` (arrondi demi loin de zéro, comme avant) ; `'999.995'` → `'1’000.00 CHF'` ; `'-1234.565'` → `'-1’234.57 CHF'` ; un `Big` en entrée donne la même chose.
2. **AC-2 (grands montants, exactitude).** `formatChfBalance('12345678901234567.89')` rend `'12’345’678’901’234’567.89 CHF'` (un chiffre perdu par un `number` ferait rougir) ; même exigence pour `formatChfExact('12345678901234567.8912')`.
3. **AC-3 (aperçu et avis, forme exacte).** `formatChfExact('1234.5')` → `'1’234.50 CHF'`, `'1.0050'` → `'1.005 CHF'`, `'0.500'` → `'0.50 CHF'`, `'1.2345'` → `'1.2345 CHF'`, `'1234.567'` → `'1’234.567 CHF'` ; `openingAmountPreview("1'234.50")` → `'1’234.50 CHF'` ; les avis de création et de passation de l'écriture d'ouverture (`bank-accounts-page.test.ts`) portent la forme littérale à apostrophe, et un test littéral (`1_000` → `1’000.00 CHF`) remplace les titres « 1 000.00 CHF » (`format.test.ts:257`, `bank-accounts-page.test.ts:1082, :1125`).
4. **AC-4 (écrans, forme exacte).** Un test de `BankAccountsCard` (solde `'18450.30'`, relevé `'18400.00'`, écart `'50.30'`, total) lit `homepage-bank-balance-<id>`, `homepage-bank-statement-<id>`, `homepage-bank-gap-<id>` et `homepage-bank-total` et y trouve la forme à apostrophe **et aucune U+202F** ; un test du tableau de *Comptes bancaires* (colonne solde) et de l'avertissement de clôture (`close-balance-warning`) en fait autant ; K3 (`FiscalYearChecks`), K9 (`closing-checks-labels`) et `RevaluationPanel` (`chf`) : une assertion littérale avec un montant ≥ 1 000. `homepage.test.ts:105-113` (regex `1.234\.57`) devient une égalité littérale.
5. **AC-5 (garde, D4).** La garde rougit sur la mutation « `Intl.NumberFormat` monétaire remis dans `format.ts` » et sur sa sonde positive, est verte sur les deux sites admis, et son plancher est écrit.
6. **AC-6 (propagation).** `grep -rnE "Intl\.NumberFormat|CHF_EXACT|toCentimeNumber" frontend/src --include=*.ts --include=*.svelte` ne rend plus que `backup-format.ts`, `mcp-sends-format.ts` et les commentaires de la garde ; `grep -rnP "\x{202f}" frontend/src` ne rend que les assertions « aucune U+202F » ; aucun commentaire ni doc-comment ne dit plus « espace fine », « U+202F », « locale `fr-CH` » pour un montant.
7. **AC-7 (aucun montant ne change).** Aucun appelant, aucune clé i18n, aucun catalogue, aucune charge envoyée au serveur ne change (`git diff --stat` ne nomme, hors tests, fiche et manuel, que `format.ts`) ; `openingAmountKind` et `openingAmountPayload` sont intacts (`opening-amount-cases.json` relu ligne à ligne par le test existant, vert).
8. **AC-8 (manuel, règle du 2026-12-01).** La phrase de la tâche 7 est écrite ; le PDF aplati ne porte aucune forme avec espace de milliers pour un solde (déjà vrai, recontrôlé au développement).

## Tâches

- [ ] **0. Étape 0 et mise en place.** Reprendre l'Epic 94 (`git log epic/94-nettoyage-issues-simples`), recontrôler que `format.ts` n'a pas bougé et que les Epics 95, 96 et 98 n'y touchent pas (`git diff --stat origin/<epic>...HEAD -- <fichiers du relevé>`) ; **recompter** les sites par les quatre commandes du relevé (toute forme neuve s'ajoute au tableau). Brancher avant le premier `Edit` (déjà fait : `story/94-10-soldes-separateur-milliers`).
- [ ] **1. Recette visuelle « avant ».** Sur une **installation jetable** peuplée par la démonstration, avec des soldes de plus de 1 000 CHF (jamais sur la base du NAS, jamais `~/kesh/`), captures hors dépôt dans `kesh-gate-logs/e94/94-10/avant/` : tuile « Comptes bancaires » de l'accueil (solde, relevé, écart, total), écran *Comptes bancaires* (colonne solde, avertissement de clôture d'un compte au solde non nul, aperçu et avis du solde d'ouverture), *Préparer la clôture* (K3 « écart de … », K9 « écart de … à réévaluer »), panneau de réévaluation. Thème clair seulement.
- [ ] **2. Tests rouges d'abord (AC-1 à AC-5).** `format.test.ts` : la table littérale d'AC-1 à AC-3 (valeurs avec milliers, négatif, zéro, sous le centime, arrondi, très grand) ; `BankAccountsCard` (nouveau test ou `HomepageCards.test.ts`), tableau et avertissement de clôture, K3, K9, `RevaluationPanel` (AC-4) ; la garde de D4 avec sonde et plancher. Les voir **rouges sur l'état actuel** (espace fine U+202F) ; la sonde négative verte ; commit.
- [ ] **3. Le correctif (D1 à D3).** `format.ts` seul : les deux fonctions, `CHF_SUFFIX`, suppression de `CHF_EXACT` et de `toCentimeNumber`, doc-comments réécrits (D3). Test vert. **Mutation de contrôle** : remettre `Intl.NumberFormat('fr-CH', …)` dans `formatChfBalance` doit rougir AC-1 et la garde ; après `cp`/`mv` d'une mutation, toucher le fichier.
- [ ] **4. Les tests qui citent l'ancienne forme (D5, AC-3, AC-4).** Titres `format.test.ts:257`, `bank-accounts-page.test.ts:1082, :1125` ; `homepage.test.ts:105-113` ; comparaisons croisées gardées, littéraux ajoutés. Aucun test Playwright à changer (grep prouvé) : si l'installation jetable de la recette porte un solde de plus de 1 000 CHF, **ajouter** une assertion littérale à un spec existant seulement s'il y trouve déjà ce solde (sinon Vitest seul, déclaré).
- [ ] **5. Propagation (AC-6).** Le grep du symptôme sur tout le dépôt : `frontend/src`, `frontend/tests`, `docs/`, `README.md`, `website/`, `_bmad-output/implementation-artifacts/*.md` récentes (une fiche qui cite « 18 450.30 » ou « espace fine »). Valeur, pas formulation : `202f`, `U+202F`, `1 234.50`, `espace fine`.
- [ ] **6. Recette visuelle « après »** (mêmes écrans, `kesh-gate-logs/e94/94-10/apres/`, jointes au Dev Agent Record et au prompt de la revue) ; une capture lue : apostrophe partout, signe moins devant le chiffre, `CHF` collé sans retour à la ligne dans la tuile à 360 px de large.
- [ ] **7. Manuel (AC-8).** `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex`, en tête de chapitre, près de `:15` (loin des hunks de l'Epic 95 et de la 96-4) : une phrase, « Les soldes et tous les montants se lisent partout de la même façon : apostrophe des milliers, point décimal, deux décimales (\texttt{18'450.30 CHF}) ; un montant négatif porte son signe moins devant le chiffre (\texttt{-1'234.50 CHF}) ». Marqueur `% R###` et ligne d'inventaire `77-1a-inventaire-regles.md` si le chapitre est déjà réécrit (Epic 77, `docs/manual/guide-de-redaction.md`) ; PDF régénérés à la release seulement (jamais commités en `story/…`). Les trois autres langues : plus tard (décision du 2026-12-06).
- [ ] **8. Notes de version.** Dans la fiche seulement (ci-dessous).
- [ ] **9. Gates.** Frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; **gate Rust inutile** (aucun fichier Rust ni catalogue ne change : déclaré) ; E2E complet au dernier commit de code (échecs attendus de `docs/testing.md` § *Les échecs attendus* seuls). Le story file n'affirme que ce qui a tourné.

## Dev Notes

- **Module de production touché : un seul** (`frontend/src/lib/features/bank-accounts/format.ts`), plus des tests, le manuel et la fiche. **Aucune dérogation de splitting.**
- **Fichiers touchés** : `format.ts` ; `format.test.ts`, `homepage.test.ts`, `HomepageCards.test.ts` (ou un test neuf de `BankAccountsCard`), `bank-accounts-page.test.ts`, `FiscalYearChecks.test.ts`, `FiscalYearChecks.k9.test.ts`, un test de `RevaluationPanel` (nouveau ou existant) ; `docs/manual/fr/chapitres/utilisateur/comptes-bancaires.tex` ; `_bmad-output/implementation-artifacts/77-1a-inventaire-regles.md` (ligne de la règle, si le chapitre est réécrit).
- **Captures de la documentation** (vérifiées) : `website/img/vitrine/{accueil-graphiques,bilan,plan-comptable}.png` n'emploient aucun de ces sites (graphiques, bilan, plan comptable : `formatSwissAmount`) ; la tuile « Comptes bancaires » n'y figure pas : **aucune capture de vitrine à reprendre**. Côté manuel, `docs/manual/fr/screenshots/rd-controle-cloture.png` montre le panneau de réévaluation (`chf()`), mais ses montants (« 971.20 CHF », « 980.32 CHF », « 9.12 CHF ») sont **sous 1 000** : aucune forme avec séparateur de milliers n'y paraît, **elle reste valide** ; les autres captures du manuel (`md-*.png`) sont à reregarder à l'étape 0 (leurs écrans, soldes de départ, comptes propres, ne passent pas par `formatChfBalance` : lecture du code, non de l'image). La brochure de la branche `epic/98-socle-interface` (`tableau-de-bord.png`) montre les graphiques seulement.
- **PDF aplatis** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) : `user-manual.pdf`, `admin-manual.pdf`, `marketing-brochure.pdf` : **aucune** forme `\d[   ]\d{3}[.,]\d{2}` ; les montants d'exemple du manuel sont à l'apostrophe (`CHF 1’081.00`). README, `website/` : aucune forme avec espace (grep vide).
- **Recoupements** (contrôlés le 2026-12-08 par `git diff --stat HEAD...<branche>` sur les fichiers de la story, **aucun conflit annoncé, aucun résolu**) :
  - **Epic 95** (`epic/95-tableau-de-bord`, 95-5 et suivantes, tuile de l'accueil) : `BankAccountsCard.svelte`, `format.ts`, `homepage.test.ts` **intacts** sur cette branche ; elle touche `FiscalYearChecks.svelte`, `closing-checks-labels.ts` (**deux textes de phrases voisines, pas les lignes `formatChfBalance` `:100` et `:122`** : D1 ne change aucun appel, donc aucun conflit de texte), `FiscalYearChecks.test.ts` (une ligne, texte du message), `comptes-bancaires.tex` (relevé saisi, hors `:15`) et `tableau-de-bord.tex` (73 lignes, **dont `:106`, dans le § « Solde comptable »** : c'est pourquoi la phrase du manuel va à `comptes-bancaires.tex`). Le test de la tuile de la 95 (`HomepageCards.test.ts:205`, `/800\.00/`) reste vrai. **Risque** : si la 95 réécrit `BankAccountsCard` après coup, le second arrivé reprend ses `formatChfBalance` sans rien changer (les noms ne bougent pas).
  - **Epic 96** (`epic/96-corrections-p2`, 96-4, comptes bancaires) : `bank-accounts/+page.svelte` (`disabled={submitting}` et commentaires) et `bank-accounts-conflict-page.test.ts` ; **aucun** des appels `:539, :646, :1040, :1051, :2109` n'est dans ses hunks ; `comptes-bancaires.tex` (`:204`, loin de `:15`) ; `bank-accounts-page.test.ts` **intact** (celui qu'on retouche).
  - **Epic 98** (`epic/98-socle-interface`, 98-1) : le composant `Amount` **ne formate pas** (« Il reçoit un texte déjà formaté et ne fixe que l'allure », fiche 98-1, C-4) ; aucun fichier commun avec cette story. Il recevra le texte de `formatSwissAmount` ou, ici, de `formatChfBalance`, avec la même apostrophe : aucune dépendance, aucun conflit.
  - **94-3** (déjà fusionnée) : cette story réécrit le doc-comment d'`formatChfExact` qu'elle a écrit (D3) ; **94-3b, 94-4** (`bank-accounts/+page.svelte`, #1071 : une ligne de type) : fichiers sans recouvrement avec `format.ts`.
- **Gates** : base remise à zéro avant un gate complet (non requis ici : aucun Rust) ; `scripts/test-fast.sh` non requis ; frontend et E2E comme à la tâche 9.
- **Mutation de contrôle** : après `cp`/`mv` d'une mutation, toucher le fichier.

### Angles morts assumés (les cas rares s'écrivent)

- **`nombreLocal`** (`mcp-sends-format.ts`) écrit un nombre d'octets avec l'espace de la locale : ce n'est pas un montant, hors de #1953 ; si Guy veut l'apostrophe pour tout nombre, une issue.
- **L'espace avant `CHF`** est insécable (U+00A0) dans ces deux fonctions, ordinaire dans les autres écrans (`{ $amount } CHF`) : indiscernable à l'œil, non harmonisée ici.
- **Le suffixe `CHF` est écrit par la fonction** : un solde en devise étrangère ne passe pas par elle (les comptes liés ne portent jamais de devise, Story 37-1) ; si cela change, la fonction prendra la devise.
- Les montants du **serveur** (PDF, rapports, messages d'erreur à montant) ne sont pas touchés : cette story est frontend seul.

### Notes de version (pour le CHANGELOG, assemblé à la release)

*Corrigé* — Les soldes des comptes bancaires (tuile « Comptes bancaires » de l'accueil, écran *Comptes bancaires*, contrôles de clôture, réévaluation) séparent désormais les milliers par une apostrophe (`18’450.30 CHF`), comme tous les autres montants, au lieu d'une espace. Aucun montant ne change ; les grands montants s'affichent exactement, quel que soit le navigateur.

### References

- Issue #1953 (relevé du 2026-12-07 sur les captures de la 95-5) ; #1031 ; `_bmad-output/implementation-artifacts/94-3-frontend-dette-composants.md` (D5, #1031) ; `98-1-pastille-et-montant.md` (C-4, `Amount`) ; `frontend/src/lib/shared/utils/amount-format.ts` (#1518).
- `CLAUDE.md` : § *Cadence*, § *Toute règle visible s'écrit au manuel*, § *Inventorier les sites NON RÉSOLUS*, § *Les cas rares s'écrivent*, § *Recette visuelle*.

## Questions au Project Lead

- **Q1 — la borne de dix stories de l'Epic 94.** L'epic compte dix stories depuis la scission de la 94-3 (94-1 à 94-9 et 94-3b) ; la 94-10 en fait **onze**, au-dessus de la borne de « huit à dix » (décision du 2026-12-05). La story est petite (un fichier, une issue) ; recommandation : l'accepter comme **dérogation** nommée, ou la porter à l'epic de nettoyage suivant si la 94-8 et la 94-9 ne tiennent pas dans la semaine. Elle passe **après** la 94-9 au `sprint-status.yaml` sur la demande de l'orchestrateur ; si Guy préfère que la story de solde reste la dernière, c'est la 94-9 qui se renumérote. À trancher par Guy.

*Aucune autre question : les choix de forme (apostrophe U+2019, suffixe U+00A0, signe devant le chiffre) suivent les autres écrans, et la lecture exacte en `Big` ne change aucun montant.*

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-08 | Fiche rédigée (Sonnet 5.5) : #1953 relue et **mesurée** (sonde `node` : U+202F et U+00A0) ; relevé recompté sur tout `frontend/src` : **deux formateurs de montant** (`formatChfBalance`, `CHF_EXACT`), **douze appels** dans cinq fichiers, tous dans le périmètre ; deux formateurs `Intl.NumberFormat` hors montant laissés (`formatBackupSize`, `nombreLocal`). Aucun test Playwright ni aucune capture de vitrine ne porte la forme avec espace ; le manuel et ses PDF non plus (règle neuve à écrire). **D1 : corps seul, aucun appel ne change** (réutilisation de `formatSwissAmount`). **D3 : la limite de #1031 disparaît** (formatage exact en `Big`), doc-comment de la 94-3 à réécrire. Recoupements avec les Epics 95, 96 et 98 : aucun conflit de texte annoncé. Statut `drafted` ; Q1 (borne de l'epic) à Guy ; validation P1 à lancer (Opus). |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
