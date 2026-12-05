# Story 90-1 : Liste des factures — la colonne « Total » affiche le TTC (#1874)

Status: drafted (en attente de Q1 et Q2 (Guy) avant la validation et le développement)

*Epic 90 (corrections nées de l'audit de l'interface) ; issue [#1874](https://github.com/guycorbaz/kesh/issues/1874), **P2**, milestone v0.25.0. Branche `story/90-1-liste-factures-total-ttc`, partie de `origin/epic/90-corrections-audit-interface` à `d7e4f0942` (l'epic a repris `main` v0.24.1). **Aucune migration.** Référence d'audit E-03.*

## Story

En tant qu'utilisateur qui lit la liste des factures, je veux que la colonne « Total » montre le montant que le client paie (TTC), comme l'Échéancier et la fiche, afin de ne plus lire deux montants différents sous le même intitulé.

## Le défaut, au code (lu à `d7e4f0942`)

1. **La liste affiche le HT sous « Total ».** `frontend/src/routes/(app)/invoices/+page.svelte:433-435` rend `formatInvoiceTotal(inv.totalAmount)` ; l'en-tête (l. 412-414) porte la clé `invoice-col-total`, au repli « Total ». `totalAmount` est le **HT comptable** : `crates/kesh-api/src/routes/invoices.rs:251` (« `total_amount` reste le HT comptable (compat) »).
2. **Le TTC est déjà sur le fil.** `InvoiceListItemResponse.total_ttc` (`invoices.rs:451-452`) est rempli par `INVOICE_TTC_DERIVED_SQL = (COALESCE(lt.ttc, 0) + i.rounding_amount)` (`crates/kesh-db/src/repositories/invoices.rs:271`, projeté l. 984 et 3101) ; le type frontend le porte (`invoices.types.ts:231`). **Aucune donnée à ajouter à l'API** pour l'affichage.
3. **Les autres écrans disent le TTC.** Échéancier : `due-dates/+page.svelte:605` (`inv.totalTtc`, en-tête `due-dates-column-total`) ; fiche : `invoices/[id]/+page.svelte:1711` (`invoice.totalTtc`). Factures fournisseurs : deux clés distinctes, `supplier-invoices-col-total = TTC` et `-line-total` pour le HT (`messages.ftl:3355`, commentaire l. 3233). Les avoirs disent « Total HT » (`credit-notes-col-total`, l. 3590) : déjà nommé, hors périmètre.
4. **Le tri suit le HT.** L'en-tête appelle `toggleSort('TotalAmount')` (l. 412) ; côté serveur `InvoiceSortBy::TotalAmount` trie `i.total_amount` (`repositories/invoices.rs:172`). Une fois la colonne en TTC, un tri qui ordonne sur le HT classerait mal des factures à taux de TVA différents.
5. **La clé `invoice-col-total` est une clé à un seul intitulé** (« Total » ; « Totale » en it-CH, `messages.ftl` fr-CH l. 693, de/en/it l. 699) : elle ne dit ni TTC ni HT. La garde i18n de la page la liste (`invoices-list-page-i18n.test.ts:164`).

Aucune écriture n'est fausse : l'écran induit en erreur sur le montant dû.

## Variante retenue (la plus simple)

- **Une colonne, le TTC**, intitulée « Total TTC » ; **pas de colonne HT** dans la liste (le HT reste sur la fiche, avec le récapitulatif TVA). Le montant affiché est `totalTtc`, donc égal à celui de l'Échéancier.
- **Le tri de la colonne suit ce qu'elle montre** : valeur de tri neuve `TotalTtc` (ajout, API `c`), qui ordonne sur `INVOICE_TTC_DERIVED_SQL`. `TotalAmount` reste accepté, inchangé, pour les clients de l'API et l'outil MCP.
- Clé neuve `invoice-col-total-ttc` (quatre locales) ; `invoice-col-total` n'est plus employée par cette page. Elle reste au catalogue si un autre site la lit (à greper en T1) ; sinon elle est retirée des quatre locales.

## Critères d'acceptation

1. La colonne de la liste des factures montre `totalTtc`, pas `totalAmount`. Pour une facture à 1'279.80 HT et 1'379.05 TTC, la liste lit « 1'379.05 », comme l'Échéancier et la fiche.
2. L'en-tête se lit « Total TTC » en fr-CH, « Total inkl. MWST » en de-CH, « Totale IVA incl. » en it-CH, « Total incl. VAT » en en-CH (à aligner sur le vocabulaire déjà employé par `supplier-invoices-col-total` dans chaque locale, qui prime sur ces propositions).
3. Cliquer l'en-tête trie par TTC : `sortBy=TotalTtc` part à l'API, qui ordonne sur `INVOICE_TTC_DERIVED_SQL` avec la même règle « NULL en dernier » et le même départage `i.id DESC` que les autres tris. `TotalAmount` trie toujours le HT. Une valeur de tri inconnue reste refusée comme aujourd'hui.
4. La page n'accepte plus `TotalAmount` comme tri de l'URL ; un favori `?sortBy=TotalAmount` retombe sur le tri par défaut, sans erreur.
5. Sur un **brouillon**, la liste montre le TTC stocké, **sans l'arrondi estimé** que la fiche additionne en « estimé » (`invoices/[id]/+page.svelte:823-835`) : l'écart est de 5 centimes au plus et disparaît à la validation. Règle écrite au manuel (une phrase), non codée (§ *Les cas rares s'écrivent*).
6. Aucune autre colonne, aucun filtre, aucun export ne change : l'export CSV de l'Échéancier porte déjà le TTC et le reste dû ; le CSV de souveraineté garde `total_amount` (HT) tel quel.
7. Quatre locales : la clé neuve est présente et traduite dans fr-CH, de-CH, it-CH, en-CH ; la garde `invoices-list-page-i18n.test.ts` la liste.
8. Le manuel dit la règle (T5) et le PDF est régénéré.

## Tâches

- [ ] **T1 — Tests rouges d'abord** (aucun code de production avant qu'ils échouent, sortie rouge citée au Dev Agent Record).
  - vitest, `invoices-list-page.test.ts` : une ligne `totalAmount: '1279.80'`, `totalTtc: '1379.05'` → la cellule lit « 1'379.05 » et **ne contient pas** « 1'279.80 » (rouge aujourd'hui : elle lit le HT) ; l'en-tête lit « Total TTC » ; clic sur l'en-tête → `listInvoices` appelé avec `sortBy: 'TotalTtc'` ; URL `?sortBy=TotalAmount` → tri par défaut. Mutation à jouer : remettre `inv.totalAmount`.
  - vitest, `invoices-list-page-i18n.test.ts` : `invoice-col-total-ttc` ajoutée à la liste des clés (`⟦clé⟧`, l. 160-166) ; le mot « Total » seul n'est plus cherché si l'en-tête n'est plus ce mot entier (ajuster l. 124).
  - Rust, `crates/kesh-api/tests/services_rollout.rs` (l. 1985, tableau des tris) : deux lignes `TotalTtc` Asc/Desc sur un jeu où l'ordre HT et l'ordre TTC **diffèrent** (taux de TVA différents). Rouge aujourd'hui : `TotalTtc` est refusé.
  - Grep préalable de `invoice-col-total` sur tout le dépôt (code, tests, quatre locales) : un site tiers l'emploie-t-il ?
- [ ] **T2 — Serveur** (`kesh-db`, `kesh-api`). Variante `InvoiceSortBy::TotalTtc` ; `as_sql_column` rend `INVOICE_TTC_DERIVED_SQL` ; contrôler que les jointures `lt` sont présentes dans la requête de liste (elles le sont : `amount_due_derived_joins()`, l. 995) et que la valeur est désérialisée par la route (`SortBy` du paramètre de requête). Le `ORDER BY <col> IS NULL, <col>` reste valide sur une expression. Ne pas toucher à l'outil MCP (`mcp/outils/factures.rs:120-140`) : ajout hors périmètre, dit en Dev Notes.
- [ ] **T3 — Frontend** (`features/invoices`, page `invoices`). `InvoiceSortBy` gagne `'TotalTtc'` (`invoices.types.ts:12`) ; `VALID_SORT_BY` (`+page.svelte:66`) remplace `'TotalAmount'` par `'TotalTtc'` ; l. 412 appelle `toggleSort('TotalTtc')` ; l. 413 prend la clé neuve ; l. 434 lit `inv.totalTtc`. Repli français de la clé : « Total TTC ».
- [ ] **T4 — i18n.** `invoice-col-total-ttc` dans les quatre `messages.ftl`, à côté de `invoice-col-total`. Contrôles : `npm run lint-i18n-ownership` ; compteur `sitesTotal` de `i18n-keys.test.ts` recompté depuis la source.
- [ ] **T5 — Manuel** (`docs/manual/fr/chapitres/utilisateur/facturation.tex`, déjà en langage clair ; guide de rédaction et glossaire de l'Epic 77). Aucun passage ne décrit aujourd'hui les colonnes de la liste. Ajouter, à la section *La facture et ses états* (règles, après la R010 ; numéros suivants, dernier utilisé : R446), trois règles : (a) la liste des factures montre dans « Total TTC » le montant que le client paie, comme l'Échéancier et la fiche, jamais le hors taxe ; (b) cliquer l'en-tête trie sur ce montant ; (c) pour un brouillon, le montant ne compte pas encore l'arrondi à 5 centimes que la fiche estime ; la validation le fige. Le HT se lit sur la fiche, au récapitulatif TVA. Régénérer le PDF (`make fr`, dans `docs/manual/` ; aucun PDF commité dans une branche d'epic ou de story, sauf consigne de la release), puis **vérifier le PDF aplati** : `pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`, et y retrouver les trois règles. Les versions DE, IT, EN du manuel viendront plus tard.
- [ ] **T6 — Recette visuelle** (hors dépôt, `kesh-gate-logs/`, thème clair, base de démonstration). Captures de la liste des factures **avant** (HT sous « Total ») et **après** (TTC sous « Total TTC ») sur les mêmes factures, incluant une facture à TVA et un brouillon ; capture du tri croissant et décroissant sur la colonne ; capture de l'Échéancier à côté pour montrer l'accord des montants. Jointes au Dev Agent Record et au prompt de la revue.
- [ ] **T7 — Playwright.** Le parcours « liste des factures » existe (`frontend/tests/e2e/invoices.spec.ts`) : une assertion e2e que la ligne d'une facture à TVA lit le même montant que sa fiche, au lieu d'un nouveau fichier. Suite complète en local au dernier commit de code, `LANG=fr_CH.UTF-8` (voir `docs/testing.md` § *Prérequis Playwright local*) ; « vert » = seulement les échecs attendus, jugés fichier par fichier.
- [ ] **T8 — Gates.** Entre deux passes : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(services_rollout)'`, vitest des deux fichiers de la page. **Gate complet avant tout push** (base remise à zéro, `scripts/gate-ci.sh`) car un repository est touché ; `cd frontend && npm run check && npm run lint-i18n-ownership && npm run test:unit && npm run build`. Le story file n'affirme que ce qui a tourné. Tout par `scripts/mem-guard.sh`, verrou `flock` du gate.
- [ ] **T9 — Propagation.** Après le correctif, grep de `totalAmount` et `TotalAmount` sur le dépôt (code, tests, locales, manuels, `docs/api-external.md`) : tout site qui présente le HT sous un intitulé « Total » est traité dans le même patch ou tracé en issue. `docs/api-external.md` : ajouter `TotalTtc` à la liste des tris de la liste des factures.

## Questions au Project Lead

- **Q1 — Le tri de la colonne.** (A, recommandée) Valeur neuve `TotalTtc` côté serveur : le tri correspond au montant affiché ; un ajout `c`, deux lignes dans `kesh-db`/`kesh-api`. Coût : un fichier commun avec le contributeur TVA (`repositories/invoices.rs`, une variante d'énumération), à déclarer dans la synchro. (B) Frontend seul : la colonne n'est plus triable ; aucun fichier commun, mais on retire une fonction que l'on utilise peut-être. (C) Frontend seul, tri HT conservé sous un en-tête TTC : écartée, elle reproduit le défaut sous une autre forme.
- **Q2 — Une colonne HT en plus ?** (A, recommandée) Non : le HT est sur la fiche, la liste y gagne en largeur, et le défaut de l'issue est l'intitulé trompeur. (B) Oui, « Total HT » à côté de « Total TTC » : l'issue le suggère (« le HT dans une colonne nommée ») ; coût : une clé de plus par locale, une colonne de plus à 1440 px et sur mobile, et le tri à répartir entre les deux.

*À signaler, sans question* : les avoirs affichent « Total HT » (nommé, correct) ; la liste des avoirs n'est pas à changer ici. L'outil MCP de liste garde `TotalAmount` seul.

## Version et migration

Aucune migration. Classification de l'API : une valeur de tri neuve est un ajout (`c`) ; `totalAmount` et `TotalAmount` sont inchangés, pas de ⚠️. Le changement visible (montant et intitulé de la colonne) se dit en note de version.

## Modules (règle de splitting)

Code de production : `features/invoices` (page `invoices`, types), `kesh-i18n` (quatre catalogues), et, sous Q1 = A, `kesh-db` et `kesh-api` (une variante d'énumération). **Deux à quatre modules**, sous la borne de cinq ; pas de découpage. Manuel, `docs/api-external.md` et tests ne comptent pas.

## Dev Notes

- Le calcul de `totalAmount` : somme des lignes chiffrées, HT, sans TVA (`repositories/invoices.rs:5815`) ; `total_ttc` = `lt.ttc + rounding_amount` (arrondi figé à la validation, zéro sur un brouillon).
- Pas de nouveau test de la formule du TTC : `invoice_ttc_parity.rs` la tient déjà égale à la forme corrélée.

## Notes de version

- **Liste des factures** : la colonne « Total » devient « Total TTC » et montre le montant que le client paie, comme l'Échéancier et la fiche (elle montrait le hors taxe). Le tri de cette colonne suit le TTC. Le hors taxe se lit sur la fiche de la facture.

## Change Log

- 2026-12-05 — fiche rédigée (`bmad-create-story`, Opus 5.5), statut `drafted`. Q1 et Q2 posées au Project Lead.
