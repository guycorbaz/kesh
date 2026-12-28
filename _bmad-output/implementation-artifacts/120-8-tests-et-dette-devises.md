# Story 120-8 : tests manquants et petite dette — devises, PDF de rapports, PayPal (lot de 13 issues)

Status: review

*Créée le 2026-12-28 pour l'Epic 120 (`epic-120-bugs-vague-2.md`),
prémisses relues au code de la branche `epic/120-bugs` (`35b3704f0`). Rien n'a été compilé ni exécuté à la rédaction :
aucun test n'a été vu rouge, aucune mutation jouée, aucune taille mesurée. Release visée : v0.32.0.*

## Story

En tant que développeur de Kesh, je veux que les règles des écritures en devise, des PDF de rapports et des comptes
PayPal soient tenues par des tests qui rougissent quand on les casse, et que trois petites dettes soient soldées, afin
qu'une régression ne passe pas au vert.

## Comment lire cette fiche

Une section par issue ; **un commit par issue** (`refs #N`, sans mot-clé de fermeture). Deux natures :

- **test seul** : le test est **vert** sur le code actuel ; sa preuve est la **mutation** nommée, jouée, vue rouge, puis
  défaite (fichier touché après restauration, pour que cargo ne garde pas le binaire muté) ;
- **correctif** (§ 12 et § 13) : test rouge d'abord, puis vert.

Un test qui rougirait **sans** mutation révèle un vrai défaut : l'issue **sort du lot**, se déclare au Change Log et
prend son propre chemin ; on ne corrige pas en passant et on n'affaiblit pas l'assertion.

| § | Issue | Nature | Où vit le test |
|---|---|---|---|
| 1 | #1289 taille de page MCP en devise | test | `kesh-api/tests/mcp_outils_e2e.rs` |
| 2 | #1295 changement de compte d'une ligne au PUT | test | `kesh-api/tests/journal_entries_foreign_currency_e2e.rs` |
| 3 | #1297 reprise d'un cours par la route | test | idem |
| 4 | #1298 PUT d'une facture, compte de produit en devise | test | `kesh-api/tests/account_currency_e2e.rs` |
| 5 | #1299 comptes désignés en devise | test | `kesh-db/tests/account_currency_repository.rs`, `currency_settings_repository.rs` |
| 6 | #1301 charge en devise à signe inversé | test | `kesh-report/tests/rapports_en_devise.rs` |
| 7 | #1321 complément d'ouverture, société mono-devise, avis d'écart | test | `kesh-api/tests/journal_entries_fx_ecrans_e2e.rs`, `JournalEntryForm.fx.test.ts` |
| 8 | #1326 conversion par clé, variante `OPENING_DAY` | test | idem § 7, `opening-balances-page.test.ts` |
| 9 | #1420 bords droits des PDF | test | `kesh-report/src/pdf.rs`, `pdf/vat_form/tests.rs` |
| 10 | #1474 sondes PayPal | test | `kesh-api/tests/paypal_import_e2e.rs` |
| 11 | #1319 `details.entry` non documenté | doc | `docs/api-external.md` |
| 12 | #1257 `RaceDuringUpdate` inatteignable | correctif (`kesh-db`) | `kesh-db/tests/grouped_settlements_supplier.rs` |
| 13 | #1422 titre de PDF qui échoue fermé | correctif (`kesh-report`) | `kesh-report/src/pdf.rs` |

Code de production touché : `kesh-db` (§ 12), `kesh-report` (§ 13), `kesh-api` (un commentaire, § 1). Aucune migration,
aucune route, aucun champ ni code d'erreur neuf, aucun texte i18n, aucun `.svelte` de production, aucun calcul de TVA.

## Sorties du lot

- **#1296 — déjà couverte, fermée à part.** `create_opening_in_tx` (`kesh-db/src/repositories/journal_entries.rs:571`,
  `PorteeDevises::Ouverture`) n'a que deux appelants (`:1455`, `opening_complement.rs:744`), gardés par
  `chf_line_lexical.rs:79`. La variante à deux devises est exercée par `ac4_ouverture_a_deux_devises_exemptee`
  (`kesh-db/tests/journal_entries_foreign_currency.rs:964`), `ouverture_a_deux_devises_puis_put_du_libelle` (`:286`) et
  `complement_a_deux_devises_contrepartie_au_report` (`:585`) de `journal_entries_fx_ecrans_e2e.rs`. Passer la portée à
  `UneSeule` les ferait rougir.
- **#1280 — comportement, non « sans risque ».** `reactivate_account` (`kesh-api/src/routes/accounts.rs:1048-1066`)
  appelle `accounts::reactivate` sans `retry_app_on_deadlock`, à la différence des six gestes voisins : un interblocage
  rend 500. Hors de cette story.
- **#1259 — comportement visible.** `has_fulltext_token` et `push_search`
  (`kesh-db/src/repositories/reconciliation_group_candidates.rs:137-183`) ne découpent que sur les espaces : corriger
  change les résultats d'une recherche (« A.G. »). Hors de cette story.

## § 1 — #1289 : taille d'une page `kesh_ecritures` avec trois lignes en devise

**Défaut** : `LIMITE_MAX_MCP = 18` et `LIMITE_DEFAUT = 10` (`kesh-api/src/mcp/outils/ecritures.rs:17-24`) sont établies
sur un élément à **une** ligne en devise (1 249 octets, 22 823 à 18, borne de mesure 23 552) ; aucune mesure à trois. Une
ligne qui passe en devise coûte une vingtaine d'octets de plus : à trois lignes, l'estimation (non mesurée) est de 1 291
à 1 300 octets l'élément, soit environ 23 600 à 23 700 à 18, **au-dessus de la borne de mesure 23 552** mais sous le
plafond réel `MCP_ENVOI_OCTETS_MAX` = 24 576 (`services/envois_mcp.rs:55`, refus `mcp/sortie.rs:501`), que nomme
l'issue.

**Voulu** : la page la plus lourde est mesurée et tient sous le plafond réel.

**Correctif** : test seul ; le commentaire de `ecritures.rs` reçoit la taille mesurée à trois lignes et dit que la marge
de 23 552 n'est pas tenue dans ce cas. Les limites 18 et 10 ne changent pas (schéma publié : contrat).

**Test** : en fin de `tailles_mesurees_en_devise` (`mcp_outils_e2e.rs`, aides `societe_piegee`,
`compte_usd_mouvemente`, `b.appeler`, `structure`, `elements`), à la fin pour ne pas déranger les mesures précédentes :
des comptes USD neufs et **au moins 25 écritures** qui touchent toutes le compte passé en `accountId`, de **trois lignes en tout**, toutes en USD (deux débits, un crédit,
équilibrées en CHF, montants de l'ordre de ceux de `ligne_usd`), sans contrepartie CHF, libellé de 55 caractères ; appel
avec `accountId` et `limit` lu sur `kesh_api::mcp::outils::ecritures::LIMITE_MAX_MCP`, puis `LIMITE_DEFAUT`.
Assertions : autant d'éléments que la limite (la page est pleine, il reste des écritures) ; les trois lignes ont
`devise` non nul ; taille ≤ `MCP_ENVOI_OCTETS_MAX`.

**Mutation** : `LIMITE_MAX_MCP` de 18 à 19 ; le test suit la constante, la page passe à 19 éléments, environ 24 900 à
25 000 octets : rouge **par la taille** (refus de l'enveloppe ou assertion). `bornes_des_schemas` rougit aussi ; vérifier
la cause du rouge de ce test-ci.

**Sortie possible** : si 18 éléments dépassent `MCP_ENVOI_OCTETS_MAX`, c'est un défaut réel.

**Manuel** : rien.

## § 2 — #1295 : changement de compte d'une ligne au PUT

**Défaut** : `put_d_une_ecriture_en_devise` (`journal_entries_foreign_currency_e2e.rs:643`) n'exerce par HTTP que
USD → EUR. Le dépôt couvre les autres cas (`ac7_changer_le_compte_d_une_ligne`,
`kesh-db/tests/journal_entries_foreign_currency.rs:1562`), pas la route.

**Test** : nouvelle fonction, aides `monter`, `compte`, `cours`, `corps`, `post`, `put`, `code` ; un second compte USD
(« 1021 »). Chaque cas est un PUT avec la version courante, joués **dans l'ordre du tableau** (les deux derniers partent de la
ligne passée en CHF, comme le test de dépôt) :

| Cas | Attendu |
|---|---|
| ligne USD portée sur le compte EUR en annonçant USD | 400 `FX_CURRENCY_MISMATCH` |
| sur un compte CHF, `foreign` gardé | 400 `FX_ACCOUNT_IN_CHF` |
| USD vers « 1021 » | 200, ligne en USD |
| USD vers un compte CHF sans `foreign` | 200, ligne sans `foreign` |
| puis cette ligne, devenue CHF, vers un compte USD sans `foreign` | 400 `ACCOUNT_REQUIRES_CURRENCY` |
| puis la même vers le compte USD avec `foreign` (ajouté en revue, passe 1) | 200, ligne en USD |

Après chaque refus, l'écriture relue est inchangée (comptes, version).

**Mutation** : retirer l'appel à `journal_entry_fx::controler_lignes` dans `update_in_tx`
(`kesh-db/src/repositories/journal_entries.rs:2915`).

**Manuel** : rien.

## § 3 — #1297 : reprise d'un cours corrigé par la route

**Défaut** : `ac7_put_apres_reprise_d_un_cours` (`kesh-db/tests/…:1046`) pose le cours repris en SQL ; aucune ligne
d'écriture n'est rejouée après `POST /api/v1/exchange-rates/rates/reset` (`routes/exchange_rates.rs:899`).

**Test** : dans `journal_entries_foreign_currency_e2e.rs`. Montage : une valeur publiée insérée dans
`_kesh_fetched_exchange_rates` (recopier l'aide `publier`, `kesh-db/tests/…:112`), USD, mois de mars 2026, 0.91194 ;
cours `afc` 0.91193 posé par `cours` ; POST d'une écriture USD 1234.56 à 0.91193, CHF 1125.83. Puis
`{currency: "USD", kind: "month", rateDate: "2026-03-01", version: 1, publishedRate: "0.91194"}` (modèle :
`le_reset_reprend_la_valeur_publiee`, `exchange_rates_api_e2e.rs:778`). Assertions :

1. reset 200, `source` = `afc`, cours 0.91194 ;
2. PUT du seul libellé : 200, la ligne garde 0.91193 et `rateSource` `afc` ;
3. PUT avec un montant changé (100, CHF 91.19) à l'ancien cours, `rateSource` `afc` : 400 `FX_RATE_NOT_AFC`, le
   détail nomme le cours attendu 0.91194 ;
4. même PUT à 0.91194 : 200.

**Mutation** : dans `reset_rate`, réécrire l'ancienne valeur au lieu de la publiée (rougit en 1 et 3).

**Manuel** : rien.

## § 4 — #1298 : PUT d'une facture brouillon avec un compte de produit en devise

**Défaut** : le refus `400 ACCOUNT_IN_FOREIGN_CURRENCY` n'est testé qu'au POST (`account_currency_e2e.rs`,
`un_compte_en_devise_n_est_designable_nulle_part`). Au PUT, il passe par
`validate_line_revenue_accounts_in_tx` (`kesh-db/src/repositories/invoices.rs:933`, appelée `:1943`, refus `:1005`).

**Test** : à la suite du POST refusé de la même fonction (`monter`, `multi`, `compte`, `envoyer`, `code`) : un contact,
un `POST /api/v1/invoices` avec un compte de produit CHF (201), puis le PUT du même corps avec `version` et
`revenueAccountId` = `produit_usd`. Attendu : 400 `ACCOUNT_IN_FOREIGN_CURRENCY` ; relue, la facture garde sa version et
son compte.

**Mutation** : retirer l'appel `:1943` (chemin de modification seul) ; le POST reste vert, le PUT rougit.

**Manuel** : rien.

## § 5 — #1299 : chaque compte désignable refuse une devise, dans les deux sens

**Défaut** : `DESIGNATED_ACCOUNT_COLUMNS` (`kesh-db/src/repositories/company_invoice_settings.rs:92`) porte dix comptes ;
les tests de devise n'en nomment que deux (`revenue` au site de configuration,
`account_currency_repository.rs:566` ; `rounding` au sens inverse, `:1168`). Pour les comptes de change, seul
`Gain`/`en_devise` est dans la table de `currency_settings_repository.rs` (l. 270-340).

**Test** : dans `account_currency_repository.rs`, une fonction qui **parcourt `DESIGNATED_ACCOUNT_COLUMNS`** (exposer
la constante au test si elle ne l'est pas, sans élargir autrement), avec un `match` colonne → champ et un bras par
défaut qui `panic!` (une onzième colonne fera rougir). Aides `compte`, `reglages`, `reglages_tels_quels`, `modifier`,
`site`, `seed_accounting_company`. Pour chaque colonne, sur un compte neuf :

1. désigner un compte USD du type voulu → `DbError::AccountInForeignCurrency { account_id: Some(usd), .. }` ;
2. désigner un compte CHF (au besoin en SQL), puis lui poser la devise → site `InvoiceSettings(<code de la colonne>)` ;
   remettre les réglages avant la colonne suivante.

Et dans `currency_settings_repository.rs` (`le_controle_partage_rend_chaque_raison`, `:231`) : `(Loss, en_devise)` →
`FxAccountReason::ForeignCurrency` ; pour `Transit`, **un compte `Asset` en USD neuf** (« 1028 ») → `ForeignCurrency`.
`en_devise` est une charge : `fx_account_rejection` juge le type avant la devise et rendrait `AccountType`.

**Mutations** : sens 1, dans la boucle de `update()`, `if code == "badDebt" { continue; }` ; sens 2, dans
`designations_of_account_with` (`company_invoice_settings.rs:141`), sauter le même code ; comptes de change, ne pas
juger la devise (`fx_account_rejection`) pour `Loss`, puis pour `Transit`.

**Sortie possible** : une colonne qui accepte la devise est un défaut réel.

**Manuel** : rien.

## § 6 — #1301 : charge en devise de signe inversé

**Défaut** : `sign_exprs` (`kesh-report/src/balance_sheet.rs:225`) et `signed` (`opening.rs:48`) orientent le solde en
devise selon `is_debit_natured` (`opening.rs:36` : actif **et charge**) ; aucun test ne croise les deux pour une charge
en devise mouvementée dans les deux sens.

**Test** : nouvelle fonction dans `rapports_en_devise.rs` (aides `jeu`, `compte`, `poser`, `debit`, `credit`, `fx`) :
compte « 4200 » charge USD ; sur 2026, contre « 1100 », un débit USD 100 (CHF 91.00) et un crédit USD 20 (CHF 18.20).
Assertions, les trois rapports concordant : compte de résultat, solde 72.80 et solde en devise +80 ; balance, clôture
72.80 et clôture en devise +80 ; grand livre, clôture et clôture en devise de la section identiques.

**Mutation** : dans `sign_exprs`, orienter l'expression en devise par `account_type == AccountType::Asset` seul.

**Manuel** : rien.

## § 7 — #1321 : cas non testés de la conversion et du complément d'ouverture

**Tests** (`journal_entries_fx_ecrans_e2e.rs`) :

- **Complément** : ajouter à la table de `complement_refus_fx_en_400` (`:630`) les deux cas déjà présents à la
  génération (`ouverture_refus_par_cause`, `:382`) : colonnes absentes sans `side`
  (`{"accountId": usd, "foreign": {"amount": "100", "rate": "0.8846"}}`) et ni cours ni CHF
  (`{"amount": "100", "side": "debit"}`), attendus 400 `VALIDATION_ERROR`, rien d'écrit.
- **Société sans multi-devises** : nouvelle fonction ; `monter`, puis
  `UPDATE companies SET multi_currency_enabled = FALSE` ; POST sur `ROUTE` avec
  `conversion(ecriture_1, ecriture_2, Some(true))`. Attendu : 409 `MULTI_CURRENCY_DISABLED`, **sans** `details.entry`
  (le refus précède les deux écritures, `journal_entry_conversions.rs:426`), rien d'écrit.

**Avis « pas un arrondi »** : dans `frontend/src/lib/features/journal-entries/JournalEntryForm.fx.test.ts`, test
« bouton d'écart : un clic ajoute exactement une ligne » (`:171`, écart 0.06), avant le clic :
`expect(screen.getByTestId('journal-entry-fx-difference-note').textContent).toContain('pas un arrondi')`. Ce test
unitaire remplace la vérification E2E demandée.

**Mutations** : complément, donner un sens par défaut quand `side` manque ; mono-devise, retirer le bloc
`if !state.multi_currency_enabled` ; avis, inverser le ternaire sur `differencePlan.beyondRounding`
(`JournalEntryForm.svelte`, l. 2038-2050).

**Angle mort assumé** : l'exercice mono-devise de la conversion reste fabriqué par SQL (montage de test, aucun
comportement).

**Manuel** : rien.

## § 8 — #1326 : conversion par clé d'API, variante `OPENING_DAY`

**Tests** :

- **Clé `read-write`** (`journal_entries_fx_ecrans_e2e.rs`) : `common::audit_traces::create_key_via_http`, **puis**
  `max_audit_id` (après la création de la clé, sinon sa trace s'ajoute aux attendues), puis `envoyer_avec` sur `ROUTE`
  avec la conversion complète : 201. Relire la trace (`audit_depuis`, `createur_de_la_cle`, `assert_toutes_a_la_cle`) : exactement deux `journal_entry.created`, toutes deux à la clé. La
  clé en lecture seule est déjà testée (403).
- **`OPENING_DAY`** : ce n'est pas un refus mais la nature de la date du complément
  (`opening_complement.rs:172-180`) ; `opening-balances-page.test.ts` ne teste que la variante `TODAY` (l. 712). Ajouter
  (a) avec le statut par défaut (`complementDateKind: 'OPENING_DAY'`, date 2026-01-01) :
  `opening-balances-complete-date` porte `data-kind="OPENING_DAY"`, contient « faisait partie de l’ouverture »
  (apostrophe typographique, comme au gabarit) et « 01.01.2026 » ; (b) dans le bloc « 37-3b — soldes en devise »
  (l. 926), `fetchAccountsMock` **sans** le compte USD (`[ASSET, RETAINED, LIABILITY]`) et un compte USD dans les seuls
  `completableAccounts` (`currency: 'USD'`) : `lookupRateMock` appelé avec `('USD', '2025-12-31', 'day')`. Avec le
  compte dans la grille, `load()` propose aussi pour elle et l'assertion serait vraie sans le complément.

**Mutations** : clé, passer `Acteur::utilisateur` à la place de `Acteur::from(&current_user)` dans
`create_conversion` (`routes/journal_entries.rs:1968`) ; (a) inverser la condition
`status.complementDateKind === 'TODAY'` du gabarit (`+page.svelte:732`) ; (b) figer `dateKind` à `'TODAY'` dans
`complementProposal` (`:111-116`).

**Manuel** : rien.

## § 9 — #1420 : bords droits non contrôlés

**Défaut** (`kesh-report/src/pdf.rs`) : `assert_montants_alignes` (`:3873`) ne lit que les montants ; la colonne
« Rendement » (`RET_RENDEMENT_RIGHT_MM`, pourcentages) lui échappe, comme les en-têtes du grand livre, du rendement et
du décompte TVA (les en-têtes de la balance sont tenus).

**Tests** :

- `rapports_de_projet_pdf_alignent_les_montants_a_droite` (`:4146`) : donner un `rendement_pct` aux deux sections ;
  les trois textes finissant par `%` finissent à `RET_RENDEMENT_RIGHT_MM` (et il y en a trois) ; les quatre en-têtes de
  `ProjectReturnPdfLabels::default()` finissent chacun à son bord (`bord_de`).
- `grand_livre_pdf_aligne_les_montants_a_droite` (`:4126`) : « Débit CHF », « Crédit CHF », « Solde CHF » finissent à
  `LEDGER_DEBIT_RIGHT_MM`, `LEDGER_CREDIT_RIGHT_MM`, `LEDGER_RUNNING_RIGHT_MM` (tolérance 0.01, corps
  `LEDGER_FONT_PT`).
- `pdf/vat_form/tests.rs` : nouvelle fonction avec les jetons de `labels` (`poses`, `largeur_mm`, gras, `x_pt` converti
  en mm) : `COLTAUX`, `COLBASE`, `COLIMPOT` finissent à `TAUX_DROITE_MM`, `BASE_DROITE_MM`, `AMOUNT_RIGHT_MM` ;
  `COLMONTANT` à `AMOUNT_RIGHT_MM`.

**Mutations** : dans `draw_return_cells`, `RET_RENDEMENT_RIGHT_MM - 1.0` ; dans la boucle des en-têtes du grand livre
(l. 2350-2357), `right + 1.0` ; dans `en_tete_de_colonnes` (`pdf/vat_form.rs:512`), `droite + 1.0`.

**Sortie possible** : un en-tête hors de son bord est un défaut réel (P4).

**Manuel** : rien.

## § 10 — #1474 : sondes négatives PayPal

**Relu** : le refus du paiement fournisseur est **déjà** exercé par
`les_autres_chemins_refusent_un_compte_paypal` (`paypal_import_e2e.rs:1151`, `POST …/supplier-invoices/{id}/pay`,
refus posé à `supplier_invoices.rs:3251`), comme CAMT et le relevé manuel. Restent trois manques.

**Tests** :

- **CSV par la route des relevés** : dans la même fonction, après la boucle CAMT, envoyer un fichier CSV aux deux routes
  (`preview` et création) : 409 `BANK_ACCOUNT_IS_PROVIDER`.
- **Rejugement du PATCH sous verrou** (`patch_once`, `routes/bank_accounts.rs`) : compte bancaire ordinaire CHF non
  principal ; la transaction de test tient `company_invoice_settings` de la société `FOR UPDATE` (première lecture de
  `patch_once`, `claim_accounts_in_share_mode`) ; lancer le PATCH de `journalAccountId` (un autre compte CHF) en tâche ;
  attendre qu'il patiente (patron d'`import_relit_les_soldes_sous_ses_verrous`, `:671`,
  `attendre_une_requete_en_cours` avec les motifs `FROM company_invoice_settings` et `LOCK IN SHARE MODE`) ; poser
  `provider = 'paypal', provider_account = 'x'` sur la ligne ; valider. Attendu : 400
  `BANK_ACCOUNT_FIELD_NOT_ALLOWED`, `details.field` = `journalAccountId`, lien et version inchangés.
- **Garde 3 au PUT** (unicité par devise) : un solde EUR PayPal, un solde USD du même libellé ; PUT du solde USD vers
  le compte du plan `eur2` : 409 `PROVIDER_CURRENCY_DUPLICATE` (`details.bankAccountId` = le solde EUR), rien de changé.
  Témoin : le PUT inchangé du solde EUR rend 200 (un compte n'est pas son propre doublon). Dans
  `modifier_un_solde_paypal` ou une fonction à part.

**Mutations** : CSV, **déplacer** `refuse_provider_account` après la branche `ImportFormat::Csv`, à `bank_imports.rs:1082`
puis à `:1269`, l'une après l'autre (CAMT reste refusé, seul le cas CSV rougit ; la retirer ferait rougir la boucle CAMT
d'abord et n'établirait rien) ; retirer le bloc
`if before.provider_settings.is_provider()` de `patch_once` (le PATCH rend 200) ; retirer l'appel à
`check_provider_guards_in_tx` du PUT (`:2055`).

**Manuel** : rien.

## § 11 — #1319 : `details.entry` des refus de la conversion

**Défaut** : `docs/api-external.md` (l. 2846-2850) dit que seuls les refus visant une écriture portent `details.entry`
et que `FX_ACCOUNT_INVALID` du compte de conversion n'en porte pas ; il tait que `FX_ACCOUNT_INVALID` de la **paire
d'écart**, lue pour la ligne calculée, le porte (testé : `details.entry == 2`).

**Correctif** (documentation seule) : ajouter « `FX_ACCOUNT_INVALID` d'un compte d'écart de change, lu pour la ligne
d'écart d'une écriture, porte `details.entry` (l'écriture complétée), avec `details.field` et `details.reason`, et,
seulement quand la paire est propre au compte en devise, `details.holderAccountId`. » (`errors.rs:4346`,
`accounts.rs:3245`.)

**Test** : aucun neuf ; `textes_coherents.rs` au gate.

**Manuel** : rien.

## § 12 — #1257 : `RaceDuringUpdate` inatteignable au règlement groupé fournisseur

**Défaut** : à l'étape (8) du règlement fournisseur (`kesh-db/src/repositories/grouped_settlements.rs`, l. 3140-3163),
`rows_affected() != 1` rend `InvoiceNotEligible { reason: RaceDuringUpdate }` alors que les factures sont verrouillées
`FOR UPDATE` depuis l'étape (4) : le cas ne peut venir que d'un défaut du code.

**Voulu** : un invariant rompu rend une erreur interne, pas un refus métier.

**Correctif** : à ce seul site, `return Err(DbError::Invariant(format!(…)))` nommant la facture. Les deux autres sites
(client, `:1181` ; fournisseur après `instantane_a_jour_in_tx`, `:2925`) sont atteignables et ne changent pas ;
`IneligibleReason::RaceDuringUpdate` reste.

**Test rouge** : dans `grouped_settlements_supplier.rs` (`monter`, `transaction`, `acteur`, `jour`, `empreinte`,
`empreinte_du_groupe`), créer un déclencheur
`AFTER INSERT ON journal_entries … UPDATE supplier_invoices SET version = version + 1 WHERE id = <facture>`
(précédent : `fx_revaluation.rs:1130` ; réserve sur le binlog, `tests/support/installations_atteintes.rs:61`), puis
appeler **directement** `grouped_settlements::pay_supplier_invoices_in_tx` dans une transaction que le test annule
(`payer` et `payer_par` font `expect` sur l'erreur de base puis valident). Attendu : `Err(DbError::Invariant(_))` et, après annulation, facture toujours `open`, aucune écriture.
Aujourd'hui : `Ok(Err(refus))`. Si le déclencheur ne peut pas être posé, ou agit avant une lecture qui rend un autre
refus, le déclarer au Dev Agent Record ; à défaut de montage, le correctif se garde avec un angle mort écrit.

**Manuel** : rien.

## § 13 — #1422 : un titre de PDF non posé ne casse plus le rapport

**Défaut** : `PdfBuilder::finalize` rend l'erreur de `set_pdf_title` (`kesh-report/src/pdf.rs:738`). Le procédé dépend
du fonctionnement interne de printpdf 0.7 et lopdf 0.31 : après une montée, tout rapport au titre accentué cesserait de
se produire.

**Voulu** : le rapport sort, avec son titre provisoire dans les propriétés du document, et un avertissement au journal.

**Correctif** : `set_pdf_title(bytes: &mut [u8], …) -> Result<(), ReportError>` ; une fonction
`poser_le_titre(mut bytes: Vec<u8>, placeholder, title) -> Vec<u8>` qui journalise (`tracing::warn!`) et rend les
octets tels quels sur échec ; `finalize` l'appelle. Corriger le doc-comment de `title_placeholder` (« ferait échouer le
rendu »). Le test `le_titre_des_proprietes_du_pdf_se_relit_juste` (`:4282`) reste inchangé : il demeure le signal d'une
montée qui casse le procédé.

**Test rouge** : `le_titre_ne_se_pose_que_sur_un_gabarit_unique` (`:4265`) adapté à la nouvelle signature, et une
assertion neuve : `poser_le_titre` sur des octets sans gabarit, ou avec deux, rend les octets à l'identique. Et un test
qui passe par `finalize` : `PdfBuilder::new("Bilan")`, `title_fix` forgé avec un gabarit absent, `finalize()` rend `Ok`
(rouge aujourd'hui). Mutations après correctif : rendre un `Vec` vide sur échec ; dans `finalize`, propager de nouveau
l'erreur. Corriger aussi le doc-comment de `set_pdf_title` (« sans quoi le PDF n'est pas rendu »).

**Manuel** : rien.

## Critères d'acceptation

1. Chaque test des § 1 à § 10 est ajouté, vert sur le code, et **vu rouge** sous sa mutation ; la mutation est défaite.
2. Le test du § 5 parcourt la liste des comptes désignables et échoue sur une colonne inconnue.
3. `docs/api-external.md` dit quand `FX_ACCOUNT_INVALID` porte `details.entry` (§ 11).
4. Le règlement groupé fournisseur rend `DbError::Invariant` au site de l'étape (8), et à lui seul (§ 12).
5. Un échec de pose du titre ne fait plus échouer un rapport PDF, et laisse une trace au journal (§ 13).
6. Aucune issue dont le test a révélé un défaut n'est corrigée dans ce lot : elle est sortie et déclarée.
7. Aucune migration, aucun contrat d'API changé, aucun texte i18n, aucun comportement visible changé hors § 13.
8. Gate complet (`kesh-db` touché, sur base remise à zéro), contrôles frontend et E2E complet verts au dernier commit de
   code, aux échecs attendus près.

## Tâches

- [x] 0. Rejouer les prémisses et les numéros de ligne sur la tête de la branche.
- [x] 1. § 12 (#1257), rouge puis vert.
- [x] 2. § 13 (#1422), rouge puis vert.
- [x] 3. § 1 à § 6 : un commit par issue, mutation jouée.
- [x] 4. § 7, § 8 : idem, frontend compris.
- [x] 5. § 9, § 10 : idem.
- [x] 6. § 11 : documentation.
- [x] 7. Manuel : rien à écrire (aucune règle visible neuve) ; le vérifier à la revue.
- [ ] 8. Gates : contrôles ciblés faits (Dev Agent Record) ; gate complet et E2E complet non joués dans la story.

Compteurs : aucune clé i18n, notice ni composant neufs, donc `i18n-keys.test.ts`, `notice-inventory.test.ts` et
`rendu_avant_apres.rs` ne bougent pas ; `textes_coherents.rs` relit la documentation ; aucune migration, donc ni
`docs/migrations-idempotence-audit.md` ni schéma de test.

Recoupement : la story 120-6 et l'Epic 70 touchent `kesh-report/src/pdf.rs` ou les PDF ; reprendre les numéros de ligne
après leur fusion.

## Notes de version

- Un rapport PDF se produit même si son titre accentué ne peut pas être inscrit dans les propriétés du document
  (précaution pour les mises à jour de dépendances ; sans effet aujourd'hui).
- Le guide de l'API précise quand un refus de conversion entre devises désigne l'écriture visée.

## Angles morts assumés

- § 13 (#1422) : le `pdfinfo` d'un PDF produit par l'image de release, que l'issue demande aussi, se joue à la
  recette de release (liste de l'orchestrateur), sur un **rapport au titre accentué** (« Compte de résultat » ; « Bilan »,
  ASCII, ne passe pas par le procédé, et les factures viennent d'un autre crate) ; aucun test ni script du dépôt ne le fait.
- § 13 : aucun test ne vérifie la trace `tracing::warn!` ; la revue de code la contrôle à la lecture.
- § 13 : en cas d'échec, les propriétés du PDF montrent un titre provisoire illisible. Cas inatteignable avec les
  versions verrouillées.
- § 7 : exercice mono-devise de la conversion fabriqué par SQL.
- § 1 : la mesure porte sur des libellés de 55 caractères, comme les mesures existantes.

## Change Log

- 2026-12-28 — Rédaction. Seize candidates : treize retenues, une déjà couverte (#1296), deux sorties (#1280, #1259).
- 2026-12-28 — Validation, passe 1 (complète, Opus) : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 8 LOW, tous remédiés dans la fiche
  (M1 à M4, L1 à L8) ; #1280 et #1259 restent hors de la story, #1296 est fermée à part, questions retirées.
- 2026-12-28 — Validation, passe 2 (ciblée, Sonnet) : 0/0/0/2, texte seul, remédiés par l'orchestrateur ; validation terminée.
- 2026-12-28 — Développement (Sonnet 5.6), treize issues. Revue de code, passe 1 (complète, Opus) : 0 CRITICAL, 0 HIGH,
  1 MEDIUM, 10 LOW ; passe 2 (ciblée) : 0/0/0/3, texte seul. Boucle close.

## Dev Agent Record

2026-12-28, Claude Sonnet 5.6. Tests et correctifs écrits d'abord sans compiler, commités par issue sur
`story/120-8-tests-devises`, puis compilés et joués en deux lots sur le poste de compilation du serveur.

**Rouges sur commit de test** : § 12, `Ok(Err(InvoiceNotEligible … RaceDuringUpdate))` ; § 13,
`PdfGeneration("titre du document : gabarit absent")` (rejoué avec le gabarit du test de la tête : le premier gabarit,
trop long, échouait sur la longueur).

**Verts** (tête `6b122cf24`) : `kesh-report` lib et `rapports_en_devise` 317 (1 ignoré) ; `kesh-db`
`account_currency_repository`, `account_columns_inventory`, `grouped_settlements_supplier` 62 ;
`currency_settings_repository` (lot précédent) ; `kesh-api` `journal_entries_foreign_currency_e2e`,
`paypal_import_e2e`, `journal_entries_fx_ecrans_e2e`, `mcp_outils_e2e` 103, `account_currency_e2e` (lot précédent).
La réussite CHF vers USD avec `foreign` rend bien 200. Clippy des trois crates, `fmt`, `textes_coherents`,
`mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, `kesh-db --lib le_manuel` ; frontend après
`npm ci` : svelte-check 0 erreur, Vitest 12 589 sur 12 589, build, `lint-i18n-ownership`.

**Mutations, toutes vues rouges puis défaites** (§ / test) :

| § | Mutation | Test rougi |
|---|---|---|
| 1 | `LIMITE_MAX_MCP` 19 | `tailles_mesurees_en_devise` (envoi refusé pour sa taille) |
| 2 | `controler_lignes` retiré de `update_in_tx` | `put_changement_de_compte_d_une_ligne` |
| 3 | reprise qui garde l'ancien cours | `put_apres_reprise_d_un_cours_par_la_route` |
| 4 | contrôle des comptes de produit retiré au `PUT` de facture | `un_compte_en_devise_n_est_designable_nulle_part` |
| 5 | colonne `badDebt` sautée (deux sens) | `chaque_compte_designable_refuse_une_devise` |
| 5 | pertes, puis conversion, admises en devise | `le_controle_partage_rend_chaque_raison` |
| 6 | signe orienté par le seul actif | `charge_en_devise_mouvementee_dans_les_deux_sens` |
| 7 | côté par défaut au débit ; refus sans multi-devises retiré ; avis inversé | `complement_refus_fx_en_400`, `conversion_societe_sans_multi_devises`, « bouton d’écart » |
| 8 | acteur sans la clé ; variante `TODAY` inversée ; date forcée | `conversion_par_cle_en_ecriture_tracee_a_la_cle`, les deux tests de la page d'ouverture |
| 9 | bord décalé d'un millimètre (rapport de projet, grand livre, TVA) | les trois tests d'alignement |
| 10 | refus CSV déplacé (aperçu, import) ; garde sous verrou retirée ; gardes du `PUT` retirées | les trois tests PayPal |
| 13 | octets vidés sur échec ; erreur de nouveau propagée | `un_titre_non_pose_ne_casse_pas_le_rapport` (et l'unicité du gabarit pour la première) |

**Taille à trois lignes** (§ 1) : 18 écritures 23 845 o, 10 écritures 13 401 o ; sous le plafond de 24 576 o, au-dessus
des bornes de mesure.

**Non prouvé** : gate complet et E2E complet non joués (critère 8 ; `kesh-db` est touché) — à couvrir par le gate
d'epic ou de release ; la trace `tracing::warn!` du § 13 (angle mort).
