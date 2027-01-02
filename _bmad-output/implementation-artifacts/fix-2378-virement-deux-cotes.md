# Correctif : les deux côtés d'un virement ne s'écrivent plus en même temps

Status: done

*Rédigée le 2026-12-31. **P1**, `bug` ; issue #2378. Défaut lu au code, puis rejoué au développement (cinq tests d'AC-1 et d'AC-3 passaient deux écritures). Sans migration, sans route, champ ni code d'erreur neufs. **Release** : à fixer par le Project Lead ; jamais avant #2369 et #2370, dont ce correctif dépend. Un seul module de production : `kesh-api` (commentaires seuls dans `kesh-db`).*

*Lignes citées : `local/fix-2378` à `e75471af0`. **RC** = `crates/kesh-api/src/routes/reconciliation.rs` ; **RL** = `crates/kesh-db/src/repositories/reconciliation_link.rs` ; **PR** = `crates/kesh-db/src/repositories/provider_review.rs` ; **PA** = `crates/kesh-api/src/routes/provider_accept.rs`.*

## Intention

Un virement va du compte A au compte B, tous deux tenus dans Kesh. Une personne comptabilise la ligne de A avec B pour contrepartie ; au même instant, une autre comptabilise celle de B avec A pour contrepartie. Aucune ne voit l'écriture de l'autre : le virement est compté deux fois, et les deux soldes sont faux.

Après le correctif, le second geste attend la fin du premier, puis reçoit le refus de #2370 : une écriture semblable existe. Il peut rattacher, ou confirmer.

Hors périmètre : refuser sans confirmation possible (#1869) ; la fenêtre de dates du signal (#982).

## Constat (lu au code)

1. `accept_once` (RC:3161), `post_manual_once` (RC:6985) et `post_split_once` (RC:7535) prennent **un** verrou nommé, celui du compte de la transaction.
2. La revérification de #2370 (`similar_entries_for_lot`, RC:3349 ; `refuse_if_possibly_booked`, RC:7037 et 7567) lit les écritures commitées. Sous deux verrous différents, chacun lit avant le commit de l'autre.
3. L'exercice, pris ensuite `FOR UPDATE`, met bien les deux gestes en file, mais **après** cette lecture : le second attend, puis écrit quand même.

## Décision

**D1 — Verrouiller aussi l'autre compte.** Avant d'ouvrir sa transaction, chaque tentative des trois gestes :

1. relève les comptes du plan des contreparties **dans la demande** ;
2. lit les comptes bancaires qui y sont liés, par `bank_accounts_on_ledgers` (PR:58) ;
3. prend leurs verrous **et** celui de la transaction par `with_account_locks_past_commit`, qui trie, dédoublonne et ne les rend qu'après le commit.

| Geste | Contreparties |
|---|---|
| `…/manual` | `counterpartyAccountId` |
| `…/split` | `counterpartyAccountId` de chaque ligne |
| `…/accept` | réunion, pour les propositions éligibles, de `counterpartyAccountId` d'une `rule` et de ceux des lignes d'un `split` ; rien pour les cinq autres types |

- `bank_accounts_on_ledgers` convient telle quelle : bornée à la société, comptes clos et archivés compris, **tous** les comptes bancaires d'un compte du plan partagé, aucune requête si la liste est vide.
- Pour le lot, une méthode `counterparty_ledgers` sur `AcceptProposalInput`, `match` **exhaustif** sans `_` : un huitième type devra se prononcer. Comptes dédoublonnés avant la lecture.
- Une seule aide dans RC, employée par les trois gestes : elle lit sur la connexion déjà prise, **avant** les verrous et hors transaction, ajoute le compte de la transaction, puis appelle `with_account_locks_past_commit`. Aucune connexion de plus. Elle reçoit les comptes du plan et `f`, et rend `Result<T, ReconciliationError>` comme `with_account_lock_past_commit` : les `match` d'erreur ne changent pas.
- Tout est **dans** la tentative : un rejeu après interblocage relit la liste.

**D2 — La règle d'affectation n'est pas relue pour verrouiller.** La demande porte le compte de contrepartie, et `accept_one_rule` refuse s'il n'est plus celui de la règle (`RECONCILIATION_RULE_MISMATCH`, RC:5911). Le compte verrouillé est donc le compte écrit.

**D3 — Rien n'est relu sous les verrous.** Les contreparties sont fixées par la demande ; seul le **lien** d'un compte bancaire à son compte du plan peut changer entre la lecture et les verrous. Or deux gestes qui s'écrivent l'un chez l'autre gardent un verrou commun, sauf si le lien de B naît après la lecture du premier geste **et** celui de A après la lecture du second : il faudrait relier les deux comptes pendant les deux gestes. Le cas restant, d'un seul côté, est écrit aux *Angles morts*. #2369 relit, parce que les lignes de son écriture peuvent être modifiées ; ici, rien de tel.

### Pourquoi la revérification voit alors l'autre écriture

Les verrous sont pris avant le `BEGIN` et rendus après le `COMMIT` (`mutex.rs`). La vue du second geste naît à sa première lecture, donc après le commit du premier. L'écriture du premier, *E*, a sur le compte du plan du second un mouvement égal à sa transaction, et n'est rapprochée que d'une transaction d'un autre compte, de montant opposé : c'est exactement ce qu'admet `linkable_side` (RL:836, par `other_side_predicate`, RL:788). *E* est dans la liste, le geste est refusé sous `RECONCILIATION_POSSIBLY_ALREADY_BOOKED`, `journalEntryIds` la nomme, et la demande renvoyée avec cette liste passe. Le cas en deux temps est déjà testé (`p2370_ac5_virement_rapproche_de_l_autre_cote`).

Il suffit que **le premier** geste tienne le verrou du compte où il écrit : le second, quelle que soit sa contrepartie, demande toujours celui de son propre compte.

### Variantes écartées

- **Verrouiller tous les comptes bancaires de la société** : plus court, mais un import sur un compte bloquerait la réconciliation de tous les autres.
- **La ligne `companies` en tête de transaction** : même défaut, étendu à toute écriture du journal, pendant tout un lot.
- **Relire les liens sous les verrous et rendre `409`**, comme #2369 : la fenêtre se réduit sans se fermer (un lien posé après la naissance de la vue échappe encore), pour un refus neuf sur `…/accept`.
- **Verrouiller proposition par proposition dans le lot** : un verrou nommé serait demandé en tenant des lignes, donc un cycle possible.

## Inventaire clos des gestes

Établi depuis les appels de `with_account_lock*` et les `UPDATE bank_transactions` (repris de #2369 et #2370, recontrôlés).

| Geste | Second compte bancaire possible | Verdict |
|---|---|---|
| `…/manual` ; `…/split` ; `…/accept` types `rule` et `split` | la contrepartie de la demande | **D1** |
| `…/accept`, `invoice`, `supplier_invoice`, les deux groupes ; perte et reste gardé dû | débiteurs ou créanciers ; compte d'écart d'un groupe (tout compte actif et imputable) | **laissé** : une écriture de règlement n'a jamais d'autre côté (RL:793-799), le signal ne la montre pas ; un verrou n'y changerait rien. Ces gestes demandent le verrou de leur compte : ils voient l'écriture d'un geste de D1 passée d'abord |
| `…/accept`, `vat_liability` ; ligne de TVA d'une `rule` | un compte de TVA choisi par le serveur | **laissé** : il faudrait un compte bancaire relié à un compte de TVA |
| Autres comptes bancaires reliés au **même** compte du plan que la transaction | oui | **laissé** : leurs transactions vont dans le même sens, elles ne sont jamais l'autre côté |
| `…/link-entry` | les lignes de l'écriture | fait, #2369 |
| `…/link`, `…/reject`, `…/unreject`, `…/cancel` | — | aucune écriture de virement ; cycle de `…/cancel` : #838 |
| Imports, relevés saisis | — | aucune écriture |
| Écriture au journal, règlement sur une fiche | — | aucun verrou de compte bancaire : angle mort de #2370, inchangé |

**Revues PayPal, Stripe et Wise** (domaine du contributeur, non touchées) : le défaut **n'y est pas** pour les genres qui écrivent vers un autre compte ; l'acceptation verrouille déjà la contrepartie et rejuge (PA:1219, #1851). Reste son genre `link_entry`, suivi par #2367. Un geste de D1 vers un compte de prestataire prend désormais aussi le verrou de ce compte.

## Ordre des verrous

Verrous nommés par identifiant croissant, tous avant la transaction, puis les lignes. C'est l'ordre du rattachement, des imports de prestataires (`with_account_locks`) et de leurs revues ; l'import bancaire et les autres gestes n'en prennent qu'un. Aucun ne demande un verrou nommé en tenant une ligne. L'import par dossier tient en plus un verrou à lui, que personne ne demande en tenant un compte. Pas de cycle ; les interblocages de lignes restent rejoués.

## Coût

- **Une lecture indexée de plus** par tentative, seulement s'il y a une contrepartie, et trois instructions courtes par compte bancaire verrouillé en plus. Un lot, même de 500 lignes, verrouille au plus les comptes bancaires de la société.
- **Attente** : cinq secondes au plus **par compte**, l'une après l'autre. Au premier délai dépassé, les verrous déjà pris sont rendus et rien n'est écrit : `409 RECONCILIATION_ACCOUNT_LOCKED`, `details.bankAccountId` nommant le compte occupé, qui peut être l'autre. Pour un lot, le `409` vaut pour toute la requête, comme aujourd'hui. C'est **assumé** au regard du § *Pattern batch* du `CLAUDE.md` : les verrous se prennent avant toute proposition, comme celui du compte de la transaction jusqu'ici ; ce n'est pas l'erreur d'une proposition mais une ressource occupée pour la requête, rien n'est écrit, et il suffit de recommencer.
- **Effet visible** : une ligne de A vers B attend pendant un import sur B. En attendant B, elle tient A, si A a le plus petit identifiant : un autre geste sur A peut alors recevoir le même `409`. Il suffit de recommencer.

## Contrat, écran

- **API** : ni champ, ni code, ni statut neufs. `RECONCILIATION_ACCOUNT_LOCKED` peut nommer un autre compte que celui de la demande, comme à `…/link-entry`. Ce n'est pas une rupture.
- **Écran** : aucun changement. Le refus suit le parcours de #2370 (toast, ligne relue et signalée, confirmation) ; le compte occupé affiche le message existant, reformulé dans les quatre langues à la revue de code (L-4) : il disait « Compte bancaire en cours de réconciliation », lu comme le compte de la page ; il dit « un compte bancaire concerné par cette opération », vrai pour tous ses emplois (imports, relevés, rapprochement, revues de prestataires). Pas de capture.

## Critères d'acceptation

- **AC-1** — Deux gestes croisés sur les deux côtés d'un virement, le premier ayant écrit sans avoir commité : **une** écriture ; le premier `200`, le second refusé sous `RECONCILIATION_POSSIBLY_ALREADY_BOOKED` avec l'écriture du premier, sa transaction en attente. Pour `…/manual`, `…/split`, le lot `rule` et le lot `split`, chacun **contre lui-même**.
- **AC-2** — Le second geste, renvoyé avec la liste du refus, écrit.
- **AC-3** — Le second geste a une autre contrepartie (un compte de produit) : même refus.
- **AC-4** — Le compte bancaire de la contrepartie reste occupé : `409 RECONCILIATION_ACCOUNT_LOCKED` qui le nomme, rien d'écrit, pour les quatre gestes. Le même compte occupé ne gêne pas un geste dont la contrepartie n'y touche pas.
- **AC-5** — Guide de l'API et manuel à jour.

## Tests

`crates/kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs` : `monter` donne deux comptes ordinaires, `banque` et `epargne`. `requete` y fixe le compte bancaire et les contreparties : lui ajouter ces paramètres. Il faut deux règles de plus, une vers chaque compte, de valeurs autres que « payeuse » (déjà prise par `monter`) et différentes entre elles : `uq_reconciliation_rules_match_active` refuse sinon la création. ⚠️ Les deux éclatements portent **deux lignes sur le compte de l'autre banque** (20 et 30) : avec une seule ligne partielle, les montants diffèrent et le signal ne voit rien (*Angles morts*).

**AC-1, ordre forcé.**

1. Une connexion du test tient la ligne `bank_accounts` de l'épargne (`FOR UPDATE`).
2. Le geste de l'épargne est lancé, et vu en attente (`bank_accounts`, `LOCK IN SHARE MODE`) : c'est `recheck_not_provider_locked_in_tx`, sa dernière prise de verrou. Il a écrit, sans commiter. Même procédé : `m1_acceptation_d_abord_…`, `paypal_reconciliation_e2e.rs`.
3. Le geste de la banque est lancé. Avec le correctif, il attend `GET_LOCK` ; sans, il a passé la revérification et attend l'exercice. La sonde doit voir **les deux** : `attendre_des_requetes_en_cours_depuis(…, &["SELECT"], 2, 200, …)`. ⛔ Pas `&["GET_LOCK"]` : sans le correctif, elle paniquerait au lieu de laisser juger les livres.
4. La ligne est rendue ; les deux réponses sont lues.

Juger **d'abord les livres** (une écriture de plus), puis les réponses. **Rouge attendu** : deux écritures de plus, les deux gestes acceptés. AC-2 suit dans le même test. AC-3 : même montage, `…/manual`, seconde contrepartie `4000`.

**AC-4** : le test tient le verrou nommé de l'épargne (`prendre_verrou`). Les deux éclatements y portent la ligne vers l'épargne en **seconde** position, la première sur `frais` : une lecture de la seule première ligne doit rougir. Rouge attendu : le geste écrit.

**Sans base** : `counterparty_ledgers` sur les sept types.

| | Mutation | Rougit |
|---|---|---|
| M1 | `…/manual` : ne verrouiller que son compte | AC-1 `manual`, AC-3, AC-4 |
| M2 | `…/split` : de même | AC-1 `split`, AC-4 |
| M3 | `accept_once` : de même | AC-1 des deux lots, AC-4 |
| M4 | `counterparty_ledgers` : rien pour `Split` | AC-1 lot `split`, test sans base |
| M6 | `…/split` et `counterparty_ledgers` : la première ligne seulement | AC-4 `split` et lot `split` |
| M7 | `accept_once` : la première proposition seulement (`.take(1)`) | AC-4 des deux lots |
| M5 | verrouiller tous les comptes de la société | AC-4, second cas |

⚠️ Les paires d'AC-1 sont **du même geste** à dessein : un seul des deux verrous croisés suffit, une paire mixte resterait verte sous M1, M2 ou M3. Les verrous rendus avant le commit sont interdits par `verrou_rapprochement_garde.rs` ; le tri et l'interblocage de deux listes, par `paypal_import_e2e.rs` ; un compte du plan partagé, par `comptes_bancaires_d_une_ecriture`.

**À surveiller au gate** : les tests qui tiennent un verrou nommé ou une ligne pendant un geste vers un autre compte bancaire (`m1_*` et les courses de `paypal_`, `stripe_` et `wise_reconciliation_e2e`, `rejeu_interblocage_e2e`). Attendu : verts sans changement.

## Documentation

- **`docs/api-external.md`** :
  - *Écriture semblable* (l. 2211) et `…/manual`, `…/split` (l. 2257) : le verrou est celui du compte de la transaction **et** de tout compte bancaire lié à une contrepartie de la demande, clos ou archivé compris ; cinq secondes au plus par compte ;
  - `…/accept` (l. 2235, fin) : `RECONCILIATION_ACCOUNT_LOCKED` peut nommer le compte bancaire de la contrepartie d'une `rule` ou d'un `split` ;
  - *Déjà comptabilisée* (l. 2368) : retirer « ou les deux côtés d'un virement traités ensemble » ;
  - index des codes (l. 6336) : « le compte, ou le compte bancaire de la contrepartie ; `bankAccountId` nomme le compte occupé ».
- **Manuel**, `reconciliation-bancaire.tex`, § `sec:deja-comptabilisee` :
  - **R4748** : retirer « ou les deux côtés d'un virement traités par deux personnes » ;
  - **R4749** (premier numéro libre sur toutes les branches locales et suivies le 2026-12-31 ; à recontrôler) : « Deux personnes peuvent traiter au même instant les deux côtés d'un virement. Si la première écrit sur le compte de l'autre banque, la seconde attend quelques secondes, puis Kesh lui signale cette écriture. Si l'autre compte bancaire reste occupé, par un import par exemple, Kesh n'enregistre rien, pas même les autres lignes d'un lot~; réessayez. »
- **Commentaires** : `accept_once`, `post_manual_once`, `post_split_once`, « UN seul lock » (RC:2826 et RC:3064) ; « sous le verrou nommé du compte » de `refuse_if_possibly_booked` et `similar_entries_for_lot` (RL:1466, 1506).
- PDF non commités.

## Notes de version

**Corrigé.** Quand deux personnes comptabilisaient au même instant les deux côtés d'un virement entre deux de vos comptes, Kesh pouvait passer deux écritures sans rien dire. La seconde attend désormais la première, puis Kesh signale l'écriture et demande de confirmer. En contrepartie, un geste vers un autre de vos comptes bancaires attend si ce compte est occupé.

## Angles morts assumés

1. **Un compte bancaire relié à la contrepartie pendant le geste** : après la lecture de D1 et avant le commit, quelqu'un relie B à son compte du plan, et une troisième demande comptabilise aussitôt la ligne de B vers un compte **sans rapport** avec A. Elle ne voit pas l'écriture. Trois gestes en quelques secondes, dont un changement de réglage.
2. **Un éclatement dont une partie seulement va à l'autre banque** (virement et frais) : les montants des deux côtés diffèrent, le signal ne voit rien, même en deux temps. Limite existante, écrite au manuel (« ni un virement de montants différents »).
3. **Le premier côté passé sur un autre compte** que celui de l'autre banque (compte d'attente, charge) : pas de signal sur le second, même en deux temps. Déjà au manuel.
4. **Écriture au journal ou règlement sur une fiche au même instant** : angle mort 1 de #2370, inchangé.
5. **Pool de connexions** : un geste en attente garde sa connexion, comme avant ; il peut attendre plus longtemps s'il demande plusieurs comptes.

## Tâches

- [x] **0.** Contrôler les lignes citées, R4749, et la présence de #2369 et #2370 dans la branche de départ.
- [x] **1.** Tests d'AC-1, AC-3 et AC-4, rouge constaté pour la raison attendue ; commit.
- [x] **2.** D1 ; AC-2 ; test sans base ; les tests de concurrence rejoués dix fois ; mutations M1 à M5.
- [x] **3.** Documentation (AC-5). Greper « traités ensemble », « deux personnes », « UN seul lock », « verrou nommé du compte ».
- [x] **4.** Gate ciblé : `reconciliation_versement_deja_passe_e2e`, `reconciliation_e2e`, `reconciliation_manual_e2e`, `reconciliation_split_e2e`, `reconciliation_rules_e2e`, `reconciliation_carte_credit_e2e`, `reconciliation_group_e2e`, `reconciliation_vat_liability_e2e`, `reconciliation_link_e2e`, `reconciliation_link_entry_e2e`, `rejeu_interblocage_e2e`, `paypal_reconciliation_e2e`, `stripe_reconciliation_e2e`, `wise_reconciliation_e2e`, `verrou_rapprochement_garde`, `bank_account_closed_inventory`, `audit_route_registry`, `textes_coherents`, `mcp_matrice_manuel` ; les fichiers Vitest qui lisent le guide ou le manuel.
- [ ] **5.** *(orchestrateur)* RL touché : gate complet, et E2E complet au dernier commit de code.

## Dev Agent Record

Développement du 2026-12-31, Opus 5.6.

**Code.** `with_counterparty_locks` (RC), employée par `accept_once`, `post_manual_once` et `post_split_once` ; `AcceptProposalInput::counterparty_ledgers`, `match` exhaustif. Dans `kesh-db`, deux commentaires seulement. Aucune migration, aucun champ ni code neufs, aucun fichier des revues de prestataires.

**Rouge constaté avant le correctif** (neuf tests, `17ac4d6d2`) : AC-1 (quatre gestes) et AC-3, deux écritures au lieu d'une, les deux gestes en `200` ; AC-4 (quatre gestes), le geste écrit malgré le compte occupé.

**Stabilité.** `reconciliation_versement_deja_passe_e2e` (33 tests, les neuf neufs et les courses de #2369 et #2370 compris) joué 25 fois de suite : 25 fois 33 verts.

**Mutations**, toutes tuées, sur ce binaire et les tests unitaires de `kesh-api` :

| | Tests rouges |
|---|---|
| M1 | AC-1 `manual`, AC-3, AC-4 `manual` |
| M2 | AC-1 et AC-4 `split` |
| M3 | AC-1 et AC-4 des deux lots |
| M4 | AC-1 et AC-4 du lot `split`, test sans base |
| M5 | AC-4 des quatre gestes (second cas) |
| M6 | AC-4 `split` et lot `split`, test sans base |
| M7 *(revue P1)* | AC-4 des deux lots |

**Gate ciblé**, à `11db8098c`, dernier commit de code : `fmt` et `clippy --workspace --all-targets -D warnings` verts ; `kesh-api`, 46 binaires et les tests unitaires, 3246 verts, 9 ignorés ; tests unitaires de `kesh-db` et de `kesh-reconciliation` et `pool_session_reset`, 852 verts ; les trois fichiers Vitest qui lisent le guide de l'API (`lease-batch-labels`, `lease-helpers`, `vat-refusals`), 83 verts. **Non joués** : gate complet, `gate-ci.sh`, E2E (tâche 5).

**Inventaire des binaires** : les 42 fichiers de `crates/kesh-api/tests` qui nomment une route `/reconciliation/…`, `/accept`, `/link` ou `/link-entry`, ou un verrou nommé (`grep -lE 'reconciliation/(accept|manual|split|link)|/link-entry|/accept"|/link"|GET_LOCK|with_account_lock|/reconciliation/'`), dont tous ceux de la tâche 4, et quatre gardes : `bank_account_closed_inventory`, `audit_route_registry`, `mcp_matrice_manuel`, `configuration_transmise`. Aucun test existant n'a dû changer.

**Écarts à la fiche.** `requete` garde sa signature et délègue à `requete_de`, qui reçoit un `Cote` (compte, deux contreparties, règle) ; les deux règles neuves se créent dans les tests de #2378 et non dans `monter`, pour ne pas ajouter de candidates aux autres tests. M6 ajoutée (LOW 1 de la validation).

**Grep de la tâche 3.** « traités ensemble », « traités par deux personnes », « UN seul lock » : plus aucun site. « verrou nommé du compte » : les sites restants parlent de gestes à un seul compte, ou du verrou du compte de la transaction, toujours pris.

## Change Log

- 2026-12-31 — Fiche rédigée (Opus 5.6), par lecture seule. Aucun test joué.
- 2026-12-31 — Validation terminée : passe 1 (complète, Sonnet 5.6) 0/0/0/3. Les trois LOW sont corrigés (ligne vers l'autre banque en seconde position à l'AC-4 et mutation M6 ; R4749 dit qu'un lot entier est refusé ; RC:2826 ajouté aux commentaires), et la note sur la valeur des règles est reprise aux *Tests*.
- 2026-12-31 — Étape 0 (Opus 5.6) : `local/loyers-sur-033` reprise (deux textes de manuel) ; #2369 et #2370 présentes ; prémisses relues au code, exactes ; R4749 libre sur toutes les branches locales et suivies.
- 2026-12-31 — Développement terminé (Opus 5.6), statut `review`. Gate et E2E complets à jouer par l'orchestrateur.
- 2026-12-31 — Revue de code, passe 1 (complète, Sonnet 5.6) : 0/0/1/4, remédiée en un lot (Opus 5.6). M-1 : à l'AC-4, chaque lot porte en tête une proposition vers `4000`, celle vers l'épargne en seconde ; mutation M7 (`.take(1)` sur les propositions) ajoutée et tuée par les deux lots. L-1 : `409` du lot entier assumé au § *Coût*, au regard du *Pattern batch*. L-2 : trois commentaires au pluriel. L-3 : une phrase à l'annexe, version 0.34.0. L-4 : le message `reconciliation-errors-account-locked` se lisait comme le compte de la page ; reformulé dans les quatre langues (texte seul, code inchangé), avec les deux citations du manuel (R021, R3506). Joués : `fmt`, `clippy` de `kesh-api` et `kesh-i18n`, tests unitaires des deux crates, `reconciliation_versement_deja_passe_e2e` et `textes_coherents` (1397 verts, 6 ignorés), `lint-i18n-ownership`, Vitest `shared`, `bank-import` et `reconciliation` (2691 verts ; `copy-pdfjs-assets.test.ts` non chargé, `pdfjs-dist` n'étant pas installé dans les `node_modules` de cet arbre). Passe ciblée à jouer.
- 2026-12-31 — **Revue de code, passe 2, ciblée (Haiku) : 0/0/0/3, revue terminée.** L-1 : la proposition de tête du lot est exigée, non optionnelle (test). L-2 : le guide de l'API reprend le nouveau sens du message. L-3 : deux fiches anciennes citent l'ancien texte, laissées telles quelles. Au-dessus de LOW : 1, 0.
