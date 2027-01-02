# Correctif : rattacher une transaction prend aussi le verrou de l'autre compte bancaire de l'écriture

Status: done

*Rédigée le 2026-12-29. **P1**, `bug` ; issue #2369. Défaut lu au code, **non rejoué**. Sans migration, sans route, champ ni code d'erreur neufs. **Release** : première release après la 0.33.0, à confirmer par Guy. La fiche se développe sur `main` après la sortie de la 0.33.0, indépendamment des loyers.*

*Lignes citées : `local/reunion-033` à `25ea9f326` (0.33.0 en préparation). **RC** = `crates/kesh-api/src/routes/reconciliation.rs` ; **RL** = `crates/kesh-db/src/repositories/reconciliation_link.rs`.*

## Intention

Un versement de Stripe, PayPal ou Wise vers la banque a une seule écriture *E*, saisie au journal. Une personne rattache à *E* la transaction du prestataire. **Pendant** ce rattachement, une autre écrit la réception depuis la réconciliation de la banque : Kesh la passe, et la banque est comptée deux fois.

Après le correctif, ce second geste attend la fin du rattachement, puis est refusé. L'ordre inverse, la banque servie la première, reste ouvert (*Angles morts*).

## Constat (lu au code)

1. `post_link_entry` (RC:8173) → `link_entry_once` (RC:8214) → `locked_link_attempt` (RC:7903) : **un** verrou, celui du compte de la transaction.
2. `…/manual` et `…/split` (`refuse_if_posted_by_provider`, RL:1190), `…/accept` (`find_posted_by_provider_for_lot`) cherchent, sous le verrou de la banque, une écriture **déjà rapprochée** d'un compte de prestataire. C'est ce que le rattachement est en train d'écrire : sans verrou commun, ils ne trouvent rien et écrivent. Leur garde lit *E* sans la verrouiller. Si *E* est la dernière écriture de l'exercice, ils l'attendent ensuite à la numérotation, garde déjà passée : ils écrivent quand même.

**Portée.** Le refus n'existe que pour un compte de **prestataire**. Entre deux comptes ordinaires, Kesh demande une confirmation et ne refuse rien : décision de Guy du 2026-12-04 (#1869), que cette fiche ne rouvre pas.

## Décision

**D1 — Les verrous.** À chaque tentative, avant de prendre sa connexion, `link_entry_once` lit sur le pool les comptes du grand livre des lignes de *E* (requête bornée à la société, dans RL), puis les comptes bancaires qui y sont liés, par `provider_review::bank_accounts_on_ledgers`. Il verrouille ces comptes et celui de la transaction par `with_account_locks_past_commit`, qui trie, dédoublonne et rend les verrous **après** le commit.

- `bank_accounts_on_ledgers` convient telle quelle : elle prend tout exécuteur, pool ou transaction (l'acceptation d'un prestataire l'appelle déjà des deux façons), filtre la société, rend aussi les comptes archivés et clos, triés.
- `locked_link_attempt` reçoit une liste ; `link_once` (règlement) lui passe le seul sien.
- *E* absente ou d'une autre société : liste vide, `404` comme aujourd'hui.

**D2 — La relecture.** Après un rattachement **réussi**, avant le commit, les deux mêmes lectures sont refaites dans la transaction. Un compte non verrouillé y paraît (*E* modifiée ou compte bancaire relié entre-temps) : `DbError::OptimisticLockConflict`, tout est défait, `409`. Pas de reprise automatique.

⛔ **Jamais avant** `link_entry_in_tx`, qui ne change pas : une lecture ordinaire faite avant le verrou de *E* fait naître la vue trop tôt et rouvre le double rattachement.

## Ordre des verrous

Verrous nommés par identifiant croissant, **avant** l'ouverture de la transaction ; puis la transaction bancaire ; puis *E*. Aucun geste ne demande un verrou nommé en tenant une ligne, et ceux qui en prennent plusieurs les trient : pas de cycle. Un interblocage de lignes reste rejoué, verrous rendus puis repris.

Attente : cinq secondes au plus par compte. `RECONCILIATION_ACCOUNT_LOCKED` nomme le compte occupé, qui peut être l'autre. Un autre compte clos ou archivé est verrouillé et n'empêche pas le rattachement.

## Inventaire des gestes de rapprochement

Établi depuis les appels de `with_account_lock*` et les `UPDATE bank_transactions`.

| Geste | Verrouille les deux comptes | Verdict |
|---|---|---|
| `…/link-entry` | **non** | **cette fiche** |
| Acceptation d'un prestataire, `link_entry` | **non** | même trou, par l'API seulement ; corrigé par le contributeur |
| Acceptation d'un prestataire : retrait, règle, cartes, conversion, versement | oui | — |
| `…/link` ; règlement d'une ou de plusieurs factures, TVA ; rejet et son annulation | un seul compte en jeu | — |
| `…/manual`, `…/split`, règle vers un autre de ses comptes (virement entre comptes propres) | non | contre un prestataire, son acceptation verrouille la banque et rejuge ; entre comptes ordinaires, #1869 |
| `…/cancel` | non | pas de trou : la ligne de *E*, verrouillée avant toute lecture ordinaire, met en file annulations et rattachements. Cycle entre comptes d'un même grand livre : #838 |
| Imports | oui, ou un seul compte | aucune écriture |

## Critères d'acceptation

- **AC-1** — Rattachement en cours, puis `…/manual` sur la réception : `409 RECONCILIATION_ALREADY_POSTED_BY_PROVIDER`, **une seule** écriture, réception en attente. De même `…/accept` : `200`, la réception dans `failed[]`. (`…/split` partage la garde de `…/manual`.)
- **AC-2** — Un compte bancaire relié à une ligne de *E* entre la lecture et les verrous : `409 OPTIMISTIC_LOCK_CONFLICT`, ni lien ni trace ; une seconde demande aboutit.
- **AC-3** — La liste des comptes à verrouiller comprend tous les comptes bancaires d'un grand livre partagé, clos et archivés compris ; elle est vide pour une écriture d'une autre société.
- **AC-4** — Guide de l'API et manuel à jour.

## Tests

`crates/kesh-api/tests/reconciliation_versement_deja_passe_e2e.rs`, montage existant (`versement_en_cours`, `lancer`, `corps_manuel`, `regle_sur`, `refus_du_lot`).

**AC-1, ordre forcé.** Les sondes rendent la main dès que l'attente est vue, ou que la tâche a fini.

0. Après `versement_en_cours`, passer une écriture **plus récente** dans le même exercice, d'un autre montant (`ctx.ecriture`), puis compter les écritures. ⚠️ Sans elle, *E* est la dernière de l'exercice : la numérotation (`next_number_for`, `MAX(entry_number) … FOR UPDATE`) attendrait sa ligne, et la sonde de l'étape 3 paniquerait au lieu de laisser juger les livres. Même parade : `ecriture_plus_recente`, `vat_liabilities_repository.rs`.
1. Une connexion du test tient la ligne de *E* (`FOR UPDATE`).
2. Le rattachement est lancé et vu en attente (`journal_entries`, `FOR UPDATE`) : il tient ses verrous nommés et ne peut pas commiter.
3. Le geste de la banque est lancé. Avec le correctif, il attend `GET_LOCK` ; sans, il écrit et finit en `200`. Sonde : `attendre_des_requetes_en_cours_depuis(…, &["GET_LOCK"], 1, 200, …)`. Les 200 ms écartent un `GET_LOCK` servi aussitôt, qui ferait rendre *E* trop tôt et passer le test sans le correctif.
4. *E* est rendue, les deux réponses lues.

Le test juge **d'abord les livres** (aucune écriture de plus que le compte de l'étape 0), puis les réponses (rattachement `200` ; `…/manual` : `409` ; `…/accept` : `200`, réception dans `failed[]`), puis la sonde de l'étape 3. Rouge attendu : une écriture de plus, `…/manual` en `200`, ou la réception dans `accepted[]`. Chaque geste a son versement, et chaque versement son étape 0.

**AC-2.** La banque est d'abord déliée de son compte du grand livre ; le test tient le verrou nommé de Stripe ; rattachement vu en attente ; banque reliée par `UPDATE` ; verrou rendu.

**AC-3.** Test direct des deux lectures. Le double filtre de société est une défense en profondeur : aucune donnée légitime ne croise deux sociétés, sa mutation n'est donc pas jouée.

| | Mutation | Rougit |
|---|---|---|
| M1 | ne verrouiller que le compte de la transaction | AC-1 |
| M2 | retirer la relecture (D2) | AC-2 |
| M3 | relecture placée avant `link_entry_in_tx` | `t_race_3_le_second_attend_le_verrou_de_l_ecriture` |

Les verrous rendus avant le commit sont déjà interdits par `verrou_rapprochement_garde.rs`. Les autres refus et `…/link` sont tenus par les tests existants, au gate.

## Documentation

- **`docs/api-external.md`**, § « Rattacher une transaction à une écriture déjà passée » : le verrou est celui du compte de la transaction **et** de tout compte bancaire lié à une ligne de l'écriture ; `RECONCILIATION_ACCOUNT_LOCKED` nomme l'un d'eux ; `OPTIMISTIC_LOCK_CONFLICT` n'est plus « inatteignable » (un compte bancaire relié à l'écriture pendant l'opération : recommencer).
- **Même fichier**, *Déjà comptabilisée*, « Limites » : retirer le cas entier « une acceptation concurrente (…) », périmé depuis #1851, à condition que la correction du contributeur (`link_entry` de l'acceptation) soit dans `main` ; sinon, le réduire à ce seul cas ; à l'ordre inverse, ajouter le rattachement du versement à son acceptation.
- **Même fichier**, index des codes, ligne `OPTIMISTIC_LOCK_CONFLICT` : ajouter « Au rattachement à une écriture : un compte bancaire non verrouillé touche désormais l'écriture. Renvoyez la demande. » Les lignes du même code de `…/link` et du règlement groupé ne changent pas.
- **Manuel**, `reconciliation-bancaire.tex` :
  - règles du rattachement, numéro libre à prendre : « Kesh attend quelques secondes que l'autre compte bancaire de l'écriture soit libre. S'il reste occupé, il refuse~; réessayez. Si un autre de vos comptes bancaires vient à être touché par l'écriture pendant le rattachement (compte relié, ou écriture modifiée), Kesh dit «~Conflit de version~» et ne rattache rien~; recommencez. » ;
  - R3574 : la réception passée avant l'acceptation du versement « ou son rattachement » n'est pas refusée.
- **Manuel**, `comptes-prestataires.tex`, R070 : « Une fois le versement rapproché, Kesh refuse… ».
- **Commentaires** : `post_link_entry`, `OPTIMISTIC_LOCK_CONFLICT` n'est plus « défensif » ; `link_entry_in_tx`, « Qui sérialise », deux rattachements de la même écriture se croisent d'abord sur les verrous nommés, la ligne de *E* restant la garde ; `locked_link_attempt`, « verrou nommé du compte » devient « verrous nommés des comptes ».
- PDF non commités. Aucun écran changé, pas de capture.

## Notes de version

**Corrigé.** Pendant qu'on rattachait un versement Stripe, PayPal ou Wise par *Rattacher à une écriture*, Kesh acceptait encore d'écrire sa réception à la banque. Ce second geste attend désormais la fin du rattachement, puis est refusé. Si la réception est écrite la première, elle n'est pas refusée.

## Angles morts assumés

- **Une acceptation `link_entry` composée par l'API** (2026-12-29, revue de code P1 et P2) : l'acceptation ne verrouille que le compte du prestataire (`counterparty_ledgers`, `provider_accept.rs`) et ne vérifie pas que l'écriture est déjà rapprochée ailleurs. Pour un virement Wise dont l'écriture n'est rapprochée de rien, la réception s'écrit encore à la banque pendant elle. La revue n'en propose jamais : Wise exige une écriture déjà rapprochée d'un autre compte, PayPal et Stripe ne rattachent que des ventes. Non porté ici : le contributeur le corrige dans son epic suivant, par un commit séparé, avec sa propre issue.
- **L'ordre inverse** : *E* n'étant encore rapprochée de rien, la banque écrit, puis le rattachement aboutit. Seul le signal « déjà comptabilisée » prévient. Défaut distinct.
- **Un compte bancaire relié après la naissance de la vue** (première lecture ordinaire de `link_entry_in_tx`) : la relecture ne le voit pas.

## Tâches

- [x] **0.** Partir de `main` une fois la 0.33.0 publiée ; y reporter la fiche. Contrôler `with_account_locks_past_commit` dans `kesh-reconciliation/src/mutex.rs` (⛔ pas de repli sur `with_account_locks`, qui rend les verrous avant le commit), les lignes citées, et la correction du contributeur : si elle lit déjà les comptes d'une écriture, réutiliser sa lecture.
- [x] 1. Tests AC-1 et AC-2, rouge constaté pour la raison attendue ; commit.
- [x] 2. D1, D2, AC-3 ; mutations.
- [x] 3. Documentation (AC-4).
- [x] 4. *(gate ciblé joué ; gate complet joué le 2026-12-30 au serveur sur `5965aabab` : `gate-ci.sh` 11 362 passés, 0 échoué, 46 ignorés ; frontend vert (vitest 13 084) ; E2E 982 passés, 28 sautés, 7 échecs, tous de la KF-029)* Gate ciblé : `reconciliation_versement_deja_passe_e2e`, `reconciliation_link_entry_e2e`, `reconciliation_link_e2e`, `verrou_rapprochement_garde`, `bank_account_closed_inventory`, `audit_route_registry`, `textes_coherents`. `kesh-db` touché : gate complet à chaque remédiation qui touche RL, et au dernier commit ; E2E Playwright complet au dernier commit de code, avant le push.

## Dev Agent Record

*2026-12-29, Opus 5.6, branche locale `local/fix-verrou`, partie de `25ea9f326` (0.33.0 en préparation) et non de `main` ; rien n'est poussé.*

**Écrit**
- `reconciliation_link::bank_accounts_of_entry` : les deux lectures de D1 en une fonction, employée avant les verrous et à la relecture de D2.
- `link_entry_once` : verrous des comptes de l'écriture et de la transaction, puis relecture après un rattachement réussi. `locked_link_attempt` reçoit une liste.
- Tests, dans `reconciliation_versement_deja_passe_e2e.rs` : `rattachement_en_cours_puis_ecriture_manuelle_de_la_reception` et `rattachement_en_cours_puis_acceptation_de_la_reception` (AC-1), `compte_relie_pendant_le_rattachement` (AC-2), `comptes_bancaires_d_une_ecriture` (AC-3).
- Documentation : guide de l'API (section du rattachement, « Limites » de *Déjà comptabilisée*, index des codes), manuel (règle neuve R4743, R3574, R070), commentaires, dont celui d'`audit_route_registry.rs`.

**Rouge constaté** sur le code d'avant : AC-1, « une écriture de trop dans les livres », rattachement `200`, `…/manual` en `200` (`left: 1, right: 0`) ; `…/accept` de même, la réception dans `accepted[]`. AC-2 : `200` au lieu de `409`. Aucune sonde n'a expiré.

**Tests concurrents** rejoués dix fois de suite après le correctif : dix fois trois verts.

**Mutations**, sur `reconciliation_versement_deja_passe_e2e` et `reconciliation_link_entry_e2e` (72 tests) :

| | Rouges |
|---|---|
| M1, verrou du seul compte de la transaction, relecture gardée | 30, dont les deux tests d'AC-1 par une écriture de trop : la relecture refuse tout rattachement dont l'écriture touche un second compte |
| M1, relecture neutralisée aussi | 3 : les deux tests d'AC-1 par une écriture de trop, et AC-2 |
| M2, relecture neutralisée | 1 : AC-2 |
| M3, relecture lue avant `link_entry_in_tx` | 2 : `t_race_3_…` et `t_race_2_rattachement_et_contre_passation` |

**Contrôles joués**
- `cargo fmt --all -- --check` et `cargo clippy --workspace --all-targets -- -D warnings` : verts.
- `cargo nextest run -p kesh-db -p kesh-reconciliation -p kesh-api` sur `d37df04c1` : 8898 tests, 8897 passés, 1 rouge, 29 ignorés. Tous les binaires de la tâche 4 y sont, verts, avec `mcp_matrice_manuel`.
- ⚠️ Le rouge, `vat_rates::tests::le_manuel_cite_les_taux_poses_par_kesh`, **préexiste** : rejoué avec `docs/manual` de la base `25ea9f326`, même message (ligne « \textbf{TVA due} : la TVA facturée » absente du manuel utilisateur). Hors de la fiche, non corrigé ; à traiter avant le gate de la release. *(Corrigé depuis par `0b85f2837`, fusionné ici le 2026-12-29.)*
- Vitest, les quatre fichiers qui lisent le guide ou le manuel : 235 passés.
- Manuel utilisateur compilé dans une copie hors du dépôt, sans référence manquante ; les trois phrases relues dans le PDF.

**Écarts à la fiche**
- Tâche 0 : base autre que `main`, sur consigne. La correction du contributeur (`link_entry` de `provider_accept.rs`) n'est pas dans l'arbre : la phrase « Limites » du guide est réduite à ce seul cas, au lieu d'être retirée. La retirer quand cette correction entrera.
- AC-3 : l'autre société est un identifiant de société sans données ; aucune seconde société n'est montée.

**N'a pas tourné** : gate complet du workspace, `gate-ci.sh`, E2E Playwright. PDF non régénérés dans le dépôt.

## Change Log

- 2026-12-29 : fiche rédigée (Opus 5.6), par lecture seule.
- 2026-12-29 : validation P1 (Sonnet 5.6, complète) 0/0/3/6, remédiée. Sept AC ramenés à quatre, six mutations à trois ; mutation du filtre de société retirée ; lecture existante réutilisée. LOW-6 écarté pour `annexes.tex` seul : la phrase est l'historique de la 0.24.0 et renvoie déjà à la section qui porte la règle.
- 2026-12-29 : validation P2 (Opus 5.6, complète) 0/0/1/6, remédiée. Le MEDIUM est un défaut d'origine du montage d'AC-1, validé à tort en P1 : la numérotation verrouille la dernière écriture de l'exercice (`journal_entry_number_sequences.rs:134-135`, relu).
- 2026-12-29 : validation P3 ciblée (Sonnet 5.6) 0/0/0/1, corrigée, **validation terminée**. Tendance au-dessus de LOW : 3, 1, 0.
- 2026-12-29 : développée (Opus 5.6), statut `review` ; détail au Dev Agent Record.
- 2026-12-29 : revue de code P1 (Sonnet 5.6, complète) 0/0/2/5, remédiée (Opus 5.6), après fusion de `local/reunion-033`. Prémisses relues au code. M1 : notes de version restreintes à *Rattacher à une écriture*, trou de l'acceptation écrit en angle mort daté. M2 : « Conflit de version » limité au compte bancaire non verrouillé que l'écriture vient à toucher (manuel, guide, commentaire). LOW 1 à 5 corrigés ; LOW 4 par `rattachement_refuse_si_l_autre_compte_est_occupe`, rouge (`200` au lieu de `409`) sous M1 avec relecture neutralisée. Joués : fmt, clippy du workspace, 223 tests verts (binaires touchés, `textes_coherents`, `mcp_matrice_manuel`, `vat_rates` de `kesh-db`), manuel compilé hors du dépôt, les quatre fichiers Vitest qui lisent le guide ou le manuel. Passe 2 ciblée à lancer (Opus).
- 2026-12-29 : revue de code P2 ciblée (Opus 5.6) 0/0/1/2, remédiée par l'orchestrateur, textes seuls. Le MEDIUM naît de la remédiation de P1/M1 : la phrase des notes annonçait un trou que l'écran n'ouvre pas (`linkable: no_extra_kind` pour PayPal et Stripe, `find_matched_elsewhere` pour Wise, relus) ; phrase retirée, angle mort et guide limités à une demande composée par l'API.
- 2026-12-29 : revue de code P3 ciblée (Sonnet 5.6) 0/0/0/0, **revue terminée**. Tendance au-dessus de LOW : 2, 1, 0. Gate complet et E2E restent à jouer.
- 2026-12-30 : gate complet joué le 2026-12-30 au serveur sur `5965aabab` : `gate-ci.sh` 11 362 passés, 0 échoué, 46 ignorés ; frontend vert (vitest 13 084) ; E2E 982 passés, 28 sautés, 7 échecs, tous de la KF-029. Story terminée ; branche non publiée, elle attend la release qui suit la 0.33.0.
