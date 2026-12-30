# Story 121-4 : multi-devises, côté serveur

Status: review

*Lot de l'Epic 121, code lu à `2e3df367f` (`main`, version 0.31.0). Douze issues : onze corrigées, une retirée (traitée dans un autre epic). Ni migration, ni route, ni champ, ni code d'erreur nouveau ; `POST /paypal/accept` et `POST /wise/accept` peuvent rendre un code qu'ils ne rendaient pas (Relecture P1, L3).*

## Issues et verdicts

| Issue | Verdict | Fichier de production |
|---|---|---|
| #1280 | corrigée | `kesh-api/src/routes/accounts.rs` |
| #1281 | corrigée | `kesh-db/src/repositories/accounts.rs`, `kesh-api/src/errors.rs` |
| #1290 | corrigée | `kesh-api/src/routes/journal_entries.rs`, `errors.rs` |
| #1293 | corrigée | mêmes fichiers |
| #1294 | corrigée | `kesh-db/src/repositories/journal_entry_fx.rs` |
| #1302 | corrigée | descriptions MCP, guide de l'API, manuel |
| #1303 | corrigée | `kesh-db/src/repositories/account_balances.rs` |
| #1307 | corrigée (texte et test) | même fichier |
| #1308 | corrigée | même fichier |
| #1311 | corrigée | `kesh-api/src/routes/journal_entries.rs` |
| #1319 | retirée : traitée dans un autre epic | aucun |
| #1323 | corrigée | `kesh-api/src/routes/journal_entries.rs` |

## Geste et test par issue

- **#1280** — La réactivation d'un compte passe par `retry_app_on_deadlock`, comme l'archivage. Test : `account_reactivation_is_replayed_when_it_is_the_deadlock_victim` (rouge : 500).
- **#1281** — Créer, dans une société multi-devises, un compte sans devise avec des comptes de change propres : le message parle du compte, non du mode. Raison interne `UnexpectedOnCreate`, rendue `unexpected` à l'API : code et `details` inchangés. Une société mono-devise garde son message. Test : `creation_sans_devise_avec_comptes_propres_le_message_parle_du_compte`.
- **#1290 et #1293** — `FX_AMOUNT_MISMATCH` a un message par cause : CHF contraire au cours (inchangé), aucun cours possible, `chf` contraire à `debit`/`credit`. Code et `details` inchangés. Un seul commit : même geste. Tests : `chf_contraire_au_debit_le_message_le_dit`, `chf_sans_cours_possible_le_message_demande_le_cours`.
- **#1294** — Le dépôt rejuge la partie en devise de chaque ligne (`check_foreign_line`), une fois la provenance et le cours arrêtés. La contre-passation, qui recopie des lignes enregistrées, en reste exemptée : elle n'est jamais refusée de ce fait. Erreur `DbError::FxLine`, rendue comme `AppError::FxLine`. Test : `le_depot_refuse_une_ligne_en_devise_fausse` (rouge : contrainte `CHECK`).
- **#1302** — « devise principale » remplace « CHF » dans les descriptions MCP des quatre rapports et dans le guide, là où le texte énonce la règle. « CHF » reste où il est un fait : `baseCurrency`, champ `chf`, montants légaux, comptabilité fournisseurs. Le chapitre multi-devises du manuel dit déjà que le CHF est la devise principale : inchangé. Test : `descriptions_sans_devise_en_dur`.
- **#1303** — `somme_en_devise` ne prend plus que des `&'static str`. L'exemple `compile_fail` de sa documentation le garde.
- **#1307** — La documentation de `balances_as_of` dit que `None` rend aussi les comptes archivés. Aucun appel de production ne passe `None`. Test : `none_rend_aussi_les_comptes_archives` (vert par nature).
- **#1308** — Au-delà de 10 000 identifiants, la requête lit tous les comptes de la société, puis filtre. Test : `une_tres_longue_liste_rend_les_memes_soldes`, 70 000 identifiants (rouge : erreur 1390 de MariaDB).
- **#1311** — Avec `side`, des colonnes `debit` et `credit` à 0 valent des colonnes absentes : le CHF est calculé, à l'écriture, à l'ouverture et au complément. Sans `side`, la ligne reste refusée. Tests : `colonnes_a_zero_avec_un_cote_le_chf_est_calcule`, `colonnes_a_zero_sans_cote_restent_refusees`.
- **#1319** — Corrigée ici, puis retirée à la réunion des lots : un autre epic la traite.
- **#1323** — Message de catalogue, quatre langues. Test : `conversion_sans_deux_ecritures_message_du_catalogue`.

`messages_dans_les_quatre_langues` contrôle les quatre clés ajoutées.

## Essais joués

Règle du lot : seuls les tests des corrections. Le gate complet et l'E2E complet se jouent sur la fusion des lots.

- **Rouge**, sur `2e3df367f` avec les tests neufs seuls : 17 tests, 10 rouges, chacun pour la raison attendue ; les 7 verts sont les tests existants de `account_balances` et celui de #1307.
- **Vert**, avec tous les correctifs, même code que le dernier commit de code : 72 tests, 72 verts. Tests neufs ; binaires `account_balances`, `journal_entries_foreign_currency`, `journal_entry_conversions` ; tests choisis des écritures en devise par l'API, des comptes propres et des descriptions MCP.
- `cargo fmt` et `clippy` de l'espace de travail : verts, joués avant l'allègement de la règle d'essais.

**N'a pas tourné** : l'exemple `compile_fail` de #1303 (`nextest` ne lance pas les exemples de documentation) ; les tests de cohérence des textes et du manuel (`textes_coherents`, `mcp_matrice_manuel`) ; les commits intermédiaires un à un. Le test de #1302 n'a pas été vu rouge : les textes d'avant contiennent « CHF ».

## Relecture P1

0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW, corrigés en un lot sur `47d743617`.

- **L1** (#1280) — Le commentaire d'`accounts.rs`, le guide et l'inventaire d'`audit_route_registry.rs` disent la réactivation rejouée. L'archivage, absent des deux listes, y entre aussi : quarante-deux routes.
- **L2** (#1294) — Un `DbError::FxLine` porteur d'une erreur sans rapport avec les devises rend 500 au lieu de paniquer. Cas hors d'atteinte aujourd'hui. Test : `db_fx_line_rend_le_refus_ou_500`, non vu rouge.
- **L3** (#1294) — Une transaction de prestataire qui s'arrondit à 0.00 CHF était déjà refusée, sous `DATABASE_ERROR` ; elle l'est maintenant sous `FX_LINE_ROUNDS_TO_ZERO`. Ce code, `FX_VALUE_OUT_OF_RANGE` et `FX_AMOUNT_MISMATCH` ont leur libellé dans les lots, par les textes existants de l'écran des écritures (quatre langues, aucune clé neuve). La garde de `provider-labels.test.ts` les lit maintenant à la source. Guide complété.
- **L4** (#1311) — Le guide date le changement sous sa forme « prochaine release planifiée ». Il dit aussi qu'une ligne à colonnes 0 avec `side`, sans cours ni `chf`, rend `VALIDATION_ERROR` et non plus `FX_VALUE_OUT_OF_RANGE`.
- **L5** (#1294) — « rangs 2 à 5 » dans `create_in_tx_inner`.

Essais : Vitest, libellés retirés, 7 rouges sur 232 ; corrigés, avec les deux gardes i18n, 284 verts sur 284 (`sitesTotal` inchangé). `npm run check` : 0 erreur ; `lint-i18n-ownership` vert. Rust : le test neuf et le binaire `audit_route_registry`, 15 verts sur 15, avant le commit, même code.

## Notes de version

- Réactiver un compte ne rend plus une erreur interne quand une écriture se passe au même moment.
- Un montant CHF refusé sur une ligne en devise dit maintenant ce qui ne va pas : le cours saisi, l'absence de cours possible, ou un montant contraire au débit ou au crédit.
- Créer un compte sans devise avec des comptes de change propres : le message demande de donner une devise au compte.
- API : une ligne en devise envoyée avec `side` et des colonnes `debit` et `credit` à 0 est acceptée, le montant CHF est calculé (écritures, soldes d'ouverture et complément).
- API : le refus d'une conversion qui n'a pas deux écritures s'affiche dans la langue de l'installation.
- Accepter une transaction PayPal ou Wise trop petite pour faire un centime en CHF : le refus dit que le montant s'arrondit à zéro, au lieu d'une erreur de base de données.
- API : une ligne à colonnes 0 avec `side`, sans cours ni montant CHF, est refusée sous `VALIDATION_ERROR` et non plus `FX_VALUE_OUT_OF_RANGE`.
