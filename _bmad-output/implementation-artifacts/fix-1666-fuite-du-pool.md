# Correctif : une requête abandonnée ne fait plus perdre ni salir une connexion du pool (#1666, #2248)

Status: review

*Branche `fix/1666-fuite-du-pool`, partie de `main` à `f2859c9e2`. Sans migration, sans changement d'API.*

## Constat

Des suites E2E complètes ont rougi par paquets sur des `pool timed out while waiting for an open connection`
(#1666), le pool de cinq connexions du backend ne servant plus personne. Une veille du 2026-12-25 a relevé des
sessions du pool en `Sleep`, sans transaction ouverte.

## Mécanismes prouvés

Les deux partent du même geste : Axum lâche la future du gestionnaire quand le client coupe la requête, et la
connexion revient au pool en cours de dialogue avec le serveur.

1. **Requête abandonnée pendant la préparation de son instruction** (sqlx-mysql 0.8.6, `prepare_statement`). La
   réponse à `COM_STMT_PREPARE` reste dans le flux sans que sqlx la compte ; la première instruction du crochet de
   restitution la prend pour la sienne, puis attend une suite qui ne vient pas. sqlx ne borne pas `after_release`
   (sqlx-core 0.8.6, `pool/connection.rs`, `return_to_pool`) : la connexion n'était ni rendue ni fermée. Prouvé par
   `requete_abandonnee_pendant_sa_preparation_la_connexion_est_remplacee`, rouge avant le correctif.
2. **`BEGIN` abandonné entre son envoi et la lecture de sa réponse** (sqlx-mysql 0.8.6, `transaction.rs` : la
   profondeur de transaction n'est augmentée qu'après `conn.execute("BEGIN").await?`). Aucun `Transaction` n'existe,
   aucun `ROLLBACK` n'est mis en file ; la connexion revenait au pool avec une transaction ouverte sur le serveur.
   Une écriture faite ensuite hors transaction entrait dans celle-ci. Prouvé par
   `begin_abandonne_la_connexion_ne_revient_pas_en_transaction`, rouge avant le correctif : `(1, 0, 0)` au lieu de
   `(0, 1, 1)` — session en transaction au ré-emprunt, écriture invisible d'une autre connexion, écriture perdue à
   la fermeture du pool. Ce mécanisme existait avant le crochet et sans lui (témoin).

**Réserves.** Le premier mécanisme produit le symptôme relevé et lui est conforme (sessions en `Sleep`, sans
transaction) ; qu'il soit la cause des cascades relevées, et a fortiori la seule, n'est pas prouvé par rejeu. Le
second n'a été constaté que par le test : aucune perte d'écriture n'a été relevée en production, et sa fenêtre est
d'un aller-retour avec le serveur.

## Correctif

`crates/kesh-db/src/pool.rs`, `avec_remise_a_zero_de_session` :

- le crochet est borné à `DELAI_REMISE_A_ZERO` (5 s) ; passé le délai, il rend une erreur, sqlx ferme la connexion
  et le pool la remplace ;
- il commence par un `ROLLBACK`, puis `DO RELEASE_ALL_LOCKS()`, puis `SET SESSION foreign_key_checks = 1`, sous la
  même borne. Coût : trois instructions par restitution au lieu de deux ; un `ROLLBACK` à vide coûte comme un
  `DO 1` (mesuré au client `mariadb` sur la base de dev : 20 000 en 0,24 s contre 0,22 s), plus un aller-retour.

**Innocuité du `ROLLBACK`** — sites lus :

- aucune transaction voulue n'est ouverte à la restitution : `sqlx::Transaction` possède ou emprunte la connexion et
  son `Drop` met déjà son `ROLLBACK` en file (sqlx-core 0.8.6, `transaction.rs`) ;
- aucun `BEGIN` ni `START TRANSACTION` brut en production : `grep -rnE "START TRANSACTION|\"BEGIN" crates/*/src` ne
  rend, hors commentaires, que `snapshot.rs` (`START_SNAPSHOT`, passé à `Transaction::begin` par
  `pool::begin_avec_niveau`) et `backup.rs:2741`, dans son module de tests ;
- aucun `detach()` (`grep -rn "\.detach()" crates/*/src` : une seule mention, en commentaire, dans
  `kesh-reconciliation/src/mutex.rs`) ;
- les verrous nommés : `kesh-reconciliation/src/mutex.rs` les prend dans une `Transaction` ;
  `kesh-api/src/inbox_import.rs` tient le sien sur une connexion dédiée marquée `close_on_drop()`, hors
  transaction ; un `ROLLBACK` ne rend pas un verrou nommé, c'est `RELEASE_ALL_LOCKS` qui le fait ;
- `kesh-seed/src/lib.rs` (`reset_attempt`) : connexion `close_on_drop()`, transaction par `Connection::begin` ;
- les six `SAVEPOINT` écrits en SQL vivent dans une `Transaction` (`grep -rn "SAVEPOINT" crates/*/src`, sites qui
  posent le point lus un à un) : `kesh-api/src/routes/accounts.rs:1481`, `kesh-api/src/routes/reconciliation.rs:2619`,
  `kesh-api/src/routes/provider_accept.rs:1285`, `kesh-db/src/repositories/vat_recoding.rs:1421`,
  `kesh-db/src/repositories/grouped_settlements.rs:480`, `kesh-db/src/repositories/companies.rs:594` (par
  `savepoint_statement`, appelé ligne 615).

**Effet de bord constaté** (client `mariadb`, 10.11) : un `ROLLBACK` consomme le niveau d'isolation posé par un
`SET TRANSACTION` sans `SESSION` pour la transaction suivante. Les doc-comments de `avec_remise_a_zero_de_session`,
`begin_read_committed`, `begin_avec_niveau` et `ReadSnapshot::begin_on` le disent ; la fermeture de la connexion de
`begin_read_committed` reste, parce qu'elle ne dépend d'aucun crochet.

## Tests

`crates/kesh-db/tests/pool_requete_abandonnee.rs`, quatre tests, par un relais TCP qui gèle la réponse du serveur :
les deux mécanismes avec le crochet, et un témoin sans crochet pour chacun (le premier prouve que sqlx ferme seul la
connexion désynchronisée ; le second que l'abandon tombe bien sur le `BEGIN`). La requête n'est lâchée qu'une fois
que le relais a vu partir ses octets vers le serveur, et non au bout d'un délai fixe. Le test du `BEGIN` compare
`CONNECTION_ID()` avant et après : la connexion réempruntée est la même, la transaction a donc été annulée par le
`ROLLBACK` du crochet, et non par une fermeture suivie d'un remplacement.

## Contrôles

- Gate ciblé, à la remédiation de la passe 2 : `cargo fmt --all -- --check`,
  `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo nextest run -p kesh-db -E 'binary(pool_requete_abandonnee) | binary(pool_session_reset)'` (décompte au
  Change Log).
- Gate complet et E2E complet, joués sur le serveur d'exécution à la tête 057c90826 (dernier commit de code :
  ebf1d3082 ; les commits suivants ne touchent que cette fiche) :
  - `gate-ci.sh` : 9952 passés, 0 échoué, 43 ignorés ;
  - frontend : 10 915 tests unitaires passés, `svelte-check` 0 erreur ;
  - E2E complet : 884 passés, 8 échecs, tous attendus — les sept de la KF-029 et un de la KF-077
    (`diminutions-codees.spec.ts:193`, message `page.goto` interrompu par `session_expired` lu au journal) ;
  - aucun `pool timed out` au journal du backend ; le crochet a fermé deux connexions sur sa borne pendant
    l'E2E (deux lignes `error from after_release … non terminée dans le délai`), sans qu'aucun test en pâtisse ;
    aucune session en `Sleep` de plus de 600 s au relevé de veille.
  Un seul run ne prouve pas que ce mécanisme est le seul (§ *Angles morts assumés*).

## Angles morts assumés

- Un `Executor::prepare`, `prepare_with` ou `describe` abandonné ramènerait au pool une connexion décalée d'une
  réponse. Aucun code de production ne les appelle (`grep -rnE "\.prepare(_with)?\(|\.describe\(" crates/*/src` ne
  rend rien) ; l'interdit est écrit au doc-comment, sans garde lexicale.
- Un identifiant d'instruction dont l'octet faible vaut au moins `0xfb`, et un serveur sans `CLIENT_DEPRECATE_EOF`,
  n'ont pas été exécutés (revue P1, axe 2).
- La fermeture forcée (`close_hard`) n'est pas bornée ; elle ne bloquerait que si le serveur cessait de lire.
- L'annulation d'une transaction qui dure plus de 5 s ferme la connexion, avec un avertissement et sans perte.
- Pendant le délai, la connexion garde sa place : chaque abandon de ce genre retire une connexion au pool pendant au
  plus 5 s.

## Tâche « manuel »

Manuel d'administration, § *Où lire le journal de Kesh* : une règle sur l'avertissement que l'administrateur peut
lire (connexion fermée et remplacée, rien à faire). Marqueur de règle à tirer à la fusion ; PDF non régénérés.

## Notes de version

### Corrigé

- Quand une page était quittée ou rechargée pendant qu'elle interrogeait le serveur, Kesh pouvait perdre une de ses
  connexions à la base de données ; à force, le serveur ne répondait plus et il fallait le redémarrer. La connexion
  est désormais fermée et remplacée au bout de cinq secondes. Le journal du serveur porte alors un avertissement
  « remise à zéro de la session non terminée dans le délai », sans suite à donner.
- Dans le même cas, une connexion pouvait rester au milieu d'une opération inachevée, et l'enregistrement suivant
  qui passait par elle pouvait ne pas être conservé alors qu'il était annoncé réussi. Kesh annule désormais toute
  opération inachevée avant de réutiliser une connexion.

## Change Log

- Revue de code, passe 1 (Opus, complète) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW. Le MEDIUM (`BEGIN` abandonné,
  préexistant) est prouvé par un test rouge puis corrigé par le `ROLLBACK` en tête du crochet. Les six LOW sont
  traités en un lot : angle mort `prepare` écrit ; doc-comment du délai complété ; dernière assertion du test en
  boucle bornée ; texte exact du message de journal cité avec son `grep` ; « un mécanisme », non « une cause », dans
  `docs/testing.md` et au doc-comment ; avertissement au manuel d'administration et notes de version ci-dessus.
  Contrôles joués après la remédiation : gate ciblé et tout le crate `kesh-db` ; gate complet et E2E au serveur
  d'exécution, par l'orchestrateur.
- Revue de code, passe 2 (Fable, complète) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW, tous de texte, de fiche ou de test.
  Traités en un lot : doc-comments de `avec_remise_a_zero_de_session`, `begin_avec_niveau` et
  `ReadSnapshot::begin_on` réécrits (le `ROLLBACK` du crochet consomme le niveau posé par un `SET TRANSACTION` sans
  `SESSION`) ; le test du `BEGIN` compare `CONNECTION_ID()` avant et après — observé : même connexion avec le crochet
  comme dans le témoin, `(true, 0, 1, 1)` et `(true, 1, 0, 0)` ; l'abandon attend que le relais ait vu partir la
  commande au lieu d'un délai de 100 ms ; « Rien de ce que Kesh a annoncé enregistré n'est perdu » au manuel ; six
  `SAVEPOINT` inventoriés, non quatre ; § *Contrôles* ci-dessus et lentilles des deux passes dans
  `fix-1666-prompts-de-revue.md`. Contrôles joués sur ce lot : `cargo fmt --all -- --check` vert ;
  `cargo clippy --workspace --all-targets -- -D warnings` vert ;
  `cargo nextest run -p kesh-db -E 'binary(pool_requete_abandonnee) | binary(pool_session_reset)'` : 8 tests, 8
  passés (4 + 4). Gate complet et E2E : voir § *Contrôles*.
- Revue de code, passe 3 (Sonnet, ciblée sur le lot de la passe 2) : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW de texte,
  laissés sans changement : la ligne à compléter du § *Contrôles* attend le gate (voulu) ; la phrase du manuel est
  exacte, sa tournure reste. Aucune ligne exécutable de production changée par le lot. **Boucle de revue terminée** :
  tendance 1 MEDIUM, puis 0, puis 0 ; modèles Opus, Fable, Sonnet ; aucun reclassement.
- 2026-12-25 : le second mécanisme (`BEGIN` abandonné, perte possible d'une écriture hors transaction) a son issue,
  #2248 (P1, décision du Project Lead) ; la PR de cette branche traite #1666 et #2248.
