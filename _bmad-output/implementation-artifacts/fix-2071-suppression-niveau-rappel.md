# Correctif : refuser la suppression d'un niveau de rappel dont dépendent des modèles ou des factures (#2071)

Status: drafted

*Fiche rédigée le 2026-12-12, branche `fix/2071-suppression-niveau-rappel`, partie de `origin/main` à `550077842` (v0.26.1). Issue #2071 (P2, `bug`), rattachée à la **v0.27.0** par décision de Guy du 2026-12-12, avec la correction la plus simple : refuser. **Sans migration** (vérifié, § Prémisses). Un code d'erreur neuf : contrat `c`.*

## Intention

Supprimer un niveau de rappel (`DELETE /api/v1/dunning-levels/{id}`) renumérote les niveaux suivants, mais ni les modèles d'e-mail par niveau ni les rappels déjà envoyés ne suivent. Le texte d'un rappel et la progression d'une facture changent alors sans que rien ne le dise. Aucune écriture comptable fausse (les frais sont un instantané au rappel), mais un courrier au débiteur qui porte le mauvais texte.

**Décision de Guy (2026-12-12)** : Kesh **refuse** la suppression tant qu'un modèle d'e-mail propre au niveau, ou une facture en cours de rappel, en dépend. Sinon la suppression et la renumérotation restent **telles qu'aujourd'hui**. Pas de renumérotation des modèles, pas de migration des rappels.

## Prémisses vérifiées (origin/main `550077842`)

1. **Route** `crates/kesh-api/src/routes/dunning_levels.rs:242-282` (`delete_dunning_level`) : ouvre une transaction, prend le verrou sentinelle de la société (`bank_accounts::acquire_company_sentinel_lock`, l. 252), lit le niveau (`find_by_id_for_company`, 254-256), appelle `delete_and_renumber` (258), écrit l'audit `dunning_level.deleted` avec `{ dunning_level_id, level_number }` (260-275), commit. Aucun contrôle de dépendance.
2. **Dépôt** `crates/kesh-db/src/repositories/dunning_levels.rs:157-193` (`delete_and_renumber`) : contrôle `version` (OptimisticLockConflict), `DELETE`, puis `UPDATE … SET level_number = level_number - 1, version = version + 1 WHERE company_id = ? AND level_number > ?`. Les niveaux sont contigus à partir de 1 (D5).
3. **Modèles** : `email_templates.level_number SMALLINT NOT NULL DEFAULT 0` (migration `20260714000002_email_templates_reminder.sql`), 0 = générique ; la résolution (`repositories/email_templates.rs:98-128`) lit `level_number IN (N, 0) ORDER BY level_number DESC LIMIT 1`. Un modèle `invoice_reminder` de niveau `L` est donc lu pour le niveau `L` *actuel*, et rien ne le renumérote. **Tout modèle `invoice_reminder` de niveau `L >= K`** (K = niveau supprimé) change de sens : celui de `K` est orphelin et son texte passe au niveau (ex-`K+1`) renuméroté `K`, celui de `K+1` passe à (ex-`K+2`), etc. Le refus doit donc couvrir **`level_number >= K`**, pas seulement `= K` (réponse à la question de l'orchestrateur : oui, un modèle d'un niveau suivant est aussi décalé à tort). Le type `invoice_send` est toujours au niveau 0 : exclu (`template_type = 'invoice_reminder'`).
4. **Rappels envoyés** : `invoice_reminders.level_number` est un instantané ; le niveau courant d'une facture = `MAX(level_number)` des rappels non annulés (`repositories/invoice_reminders.rs:333-350`). Le niveau suivant = plus petit niveau configuré `> courant` (`repositories/dunning_eligibility.rs:124-128`) ; terminal = courant `>= 1` et aucun suivant (130). Les factures rappelables sont `status = 'validated' AND paid_at IS NULL AND dunning_paused_at IS NULL` (97-102) ; un avoir fait passer la facture à `cancelled` (la facture n'est plus `validated`).
5. **Effet exact sur une facture de niveau courant `c`**, niveau `K` supprimé, niveaux `> K` décalés de 1 :
   - `c < K` : le « suivant » est le plus petit niveau `> c`, soit `K+1` ancien, désormais `K` ; la facture saute le niveau supprimé, ce qui est le sens même de la suppression. **Non protégé.**
   - `c = K` : le niveau `K` n'existe plus ; le suivant devient le niveau (ex-`K+2`) : la facture **saute un niveau**, ou, si `K` était l'avant-dernier ou le dernier, devient terminale (ou le reste) sous un numéro qui ne désigne plus rien. **Protégé.**
   - `c > K` : le numéro enregistré désigne désormais un autre niveau (ou aucun) : la facture ne reçoit plus le niveau qui devait suivre. **Protégé.**
   Donc le critère est **`c >= K`**.
6. **Migration** : aucune. Ni colonne, ni contrainte ; deux lectures (`COUNT`) dans la transaction existante. Les migrations existantes restent intactes (P8) ; pas de ligne à ajouter à `docs/migrations-idempotence-audit.md`, pas de bump `min_required`. `ls crates/kesh-db/migrations/*.sql | wc -l` inchangé.
7. **Erreurs voisines** : les refus « en usage » portent un code constant et `details` (`BANK_ACCOUNT_HAS_TRANSACTIONS` 412 avec `details.transactionCount`, `errors.rs:4825-4843` ; `PROVIDER_ACCOUNT_IN_USE`, 1032). Les refus de conflit d'état utilisent 409 (`BANK_ACCOUNT_NOT_CLOSED`, `REMINDER_AMOUNTS_CHANGED`, 3257). Le verrou optimiste est 409 (`OptimisticLockConflict`). Ce refus est un **conflit avec l'état courant** (modèles, factures) : **409 `DUNNING_LEVEL_IN_USE`** (voir question Q2). Les bras `AppError` portent le message via `t("clé", repli)` ; les clés d'erreur de rappel sont `error-dunning-*` (`kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, ex. `error-dunning-level-not-found` l. 4707 en fr).
8. **Écran** `frontend/src/routes/(app)/settings/dunning/+page.svelte` : `doDelete()` (254-270) affiche `toast.error(e.message)` à l'échec, **recharge puis ferme** le panneau de confirmation (`confirmDelete = null`). Le texte du refus s'afficherait donc dans un toast fugitif ; pour un refus à plusieurs causes, mieux vaut le garder visible (§ Conception).
9. **Pas du pattern batch** : endpoint unitaire ; un refus propre est une `AppError` normale.
10. **Concurrence** : le verrou sentinelle de la société est pris (l. 252) ; mais l'enregistrement d'un modèle (`routes/email_templates.rs`) et l'envoi d'un rappel (`routes/dunning_reminders.rs`, verrou `FOR UPDATE` de la facture) **ne prennent pas** ce verrou. Un modèle enregistré ou un rappel envoyé entre le comptage et le commit n'est pas vu. Voir angles morts : **cas rare qui ne fausse ni les comptes ni les données**, il s'écrit, il ne se code pas (règle du 2026-12-04).

## Définition retenue : « facture en cours de rappel »

Une facture est **en cours de rappel au niveau supprimé `K`** quand :
- `invoices.status = 'validated'` **et** `paid_at IS NULL` (donc ni soldée, ni annulée par un avoir) — la même condition que l'éligibilité aux rappels ; **suspendue (`dunning_paused_at` non nul) comprise** : la suspension est temporaire, et à la reprise la progression serait faussée ;
- **et** son niveau courant, `MAX(level_number)` de ses rappels **non annulés** (`cancelled_at IS NULL`), est **`>= K`**.

Une facture soldée ou annulée garde son historique (instantané) et ne se protège pas : sa progression ne compte plus. Une facture rappelée seulement à des niveaux `< K`, ou jamais rappelée, ne se protège pas (le saut du niveau supprimé est l'effet voulu). Le code ne tranchait pas entre `>= K` et `> 0` ni sur les factures suspendues : la définition ci-dessus est la proposition, soumise à Guy (Q1).

Le refus compte aussi **les modèles** : `email_templates` de la société, `template_type = 'invoice_reminder'`, `level_number >= K` (toutes langues confondues ; le compte est en lignes).

## Conception

- **Dépôt** (`kesh-db`), dans `repositories/dunning_levels.rs` : une fonction `count_dependents_in_tx(tx, company_id, level_number) -> Result<DunningLevelDependents { templates: i64, invoices: i64 }, DbError>`, deux `SELECT COUNT(*)` bornés par `company_id` :
  - modèles : `email_templates WHERE company_id = ? AND template_type = 'invoice_reminder' AND level_number >= ?` ;
  - factures : `invoices i WHERE i.company_id = ? AND i.status = 'validated' AND i.paid_at IS NULL AND (SELECT MAX(r.level_number) FROM invoice_reminders r WHERE r.invoice_id = i.id AND r.company_id = i.company_id AND r.cancelled_at IS NULL) >= ?` (un `NULL` ne passe pas la comparaison : une facture jamais rappelée n'est pas comptée).
  Pas de logique dans `kesh-core` ; une seule source du « niveau courant » : la sous-requête reprend la définition de `current_level_in_tx` (même table, même filtre) — **DRY** : un test de cohérence la compare à `current_level_in_tx` sur le même jeu.
- **Route** : dans `delete_dunning_level`, après `find_by_id_for_company` et **avant** `delete_and_renumber`, sous le verrou sentinelle déjà pris, dans la même transaction : si `templates + invoices > 0`, `return Err(AppError::DunningLevelInUse { template_count, invoice_count })` (la transaction est abandonnée, rien n'est écrit, **pas d'audit**, la version du niveau n'est pas consommée). Le contrôle de version (verrou optimiste) passe en premier : un `version` périmé donne toujours 409 `OPTIMISTIC_LOCK_CONFLICT` (ordre : introuvable, version, dépendances), à fixer par un test.
- **Erreur** : `AppError::DunningLevelInUse { template_count: i64, invoice_count: i64 }` (`errors.rs`, près de `DunningLevelNotFound`, 742) ; réponse 409, code constant `DUNNING_LEVEL_IN_USE`, `details: { "templateCount": n, "invoiceCount": m }` (camelCase comme les voisins), message i18n `error-dunning-level-in-use`, **sans nombre interpolé** (les nombres sont dans `details`). Message fr proposé : « Ce niveau de rappel ne peut pas être supprimé : un modèle d'e-mail propre à ce niveau ou aux suivants, ou une facture déjà rappelée à ce niveau ou aux suivants, en dépend. Supprimer un niveau décale les suivants ; vos modèles et les factures en cours ne suivraient pas. Rétablissez d'abord le modèle par défaut du niveau, ou attendez que ces factures soient soldées. » (DE, IT, EN traduits ; clé dans les **quatre** locales ; la garde de complétude des catalogues et `textes_coherents.rs` doivent rester verts).
  - ⚠️ « Rétablissez d'abord le modèle par défaut » ne vaut que si l'écran des modèles le permet : vérifier à l'exécution que *Restaurer le défaut* existe (manuel utilisateur `facturation.tex:693`, R456) et que la phrase du message ne promet que ce qui existe ; sinon, la reformuler (« supprimez d'abord le modèle »).
- **Écran** (`settings/dunning/+page.svelte`) : en cas d'`isApiError(e)` avec `e.code === 'DUNNING_LEVEL_IN_USE'`, **ne pas fermer** le panneau de confirmation : afficher le message du serveur dans le panneau (`role="alert"`, `data-testid="dunning-level-delete-blocked"`), avec les deux nombres tirés de `details` (« N modèle(s), M facture(s) ») en phrase, sans recharger le niveau supprimé (inchangé) ; un bouton *Fermer*. Les autres erreurs gardent le comportement actuel (toast, rechargement). Les nombres du `details` sont formatés côté écran par clé i18n à paramètres dans les quatre locales (`dunning-delete-blocked-counts`), repli français en ligne. Le texte de confirmation actuel (« Les niveaux suivants seront renumérotés. ») reste vrai.
- **API externe / OpenAPI** : l'erreur s'ajoute à la description de `DELETE /dunning-levels/{id}` (409 `DUNNING_LEVEL_IN_USE`, `details`) et à `docs/api-external.md` s'il liste les erreurs de cette route ; **ajout d'un code d'erreur = contrat `c`**, pas `b`, pas de `/api/v2`.
- **Journal d'audit** : un refus n'écrit rien (aucune entrée `dunning_level.delete_refused` : les refus voisins n'en écrivent pas). Angle assumé.
- **Clé API / MCP** : la route est « Administrateur » ; vérifier au développement si une surface MCP expose la suppression (non, d'après `grep` du dépôt à la rédaction : à reconfirmer) — sinon aucun impact.

## Critères d'acceptation

- **AC1 — refus par modèle propre.** Trois niveaux, un modèle `invoice_reminder` enregistré au niveau 2 (une langue suffit) : `DELETE` du niveau 2 → 409 `DUNNING_LEVEL_IN_USE`, `details.templateCount = 1`, `invoiceCount = 0` ; **rien n'est supprimé** (niveaux 1-3 et leurs `version` inchangés), aucune entrée d'audit.
- **AC2 — refus par modèle d'un niveau suivant.** Même base, `DELETE` du niveau 1 avec un modèle seulement au niveau 3 → refus, `templateCount = 1` (le décalage atteint les niveaux `>= K`). `DELETE` du niveau 3 avec un modèle seulement au niveau 1 ou 2, ou seulement générique (niveau 0), ou un modèle `invoice_send` → **permis**.
- **AC3 — refus par facture en cours.** Facture `validated`, impayée, dont le dernier rappel non annulé est au niveau 2 : `DELETE` du niveau 2 → refus, `invoiceCount = 1` ; `DELETE` du niveau 1 → refus (`c = 2 >= 1`) ; `DELETE` du niveau 3 → **permis** (`c < K`). Même verdict pour une facture suspendue.
- **AC4 — les factures hors définition ne bloquent pas.** Facture soldée, ou annulée (avoir), ou dont le seul rappel de niveau `>= K` est annulé (`cancelled_at` non nul), ou jamais rappelée : suppression permise. Annuler le rappel qui bloquait débloque la suppression.
- **AC5 — suppression permise, renumérotation intacte.** Sans modèle ni facture concernés : 204 ; niveaux suivants renumérotés (`level_number - 1`) avec `version + 1`, audit `dunning_level.deleted` identique à aujourd'hui (test de non-régression sur les valeurs exactes).
- **AC6 — verrou optimiste d'abord.** `version` périmée avec dépendances : 409 `OPTIMISTIC_LOCK_CONFLICT` (et non `DUNNING_LEVEL_IN_USE`) ; niveau d'une autre société ou inexistant : 404 comme aujourd'hui.
- **AC7 — message lisible à l'écran.** Sur refus, le panneau de suppression reste ouvert et affiche le message dans la langue de l'interface, avec le nombre de modèles et de factures ; un autre échec garde le toast ; le panneau se ferme après une suppression réussie.
- **AC8 — contrat.** L'erreur figure à l'OpenAPI et au guide de l'API ; `details` en camelCase ; code constant ; 409.
- **AC9 — manuel.** La règle et sa cause sont écrites (tâche manuel, ci-dessous).

## Tâches (tests d'abord)

1. **Tests rouges** : `crates/kesh-api/tests/dunning_config_e2e.rs` (ou fichier voisin : suivre l'existant) — AC1 à AC6 en bout en bout (société d'essai, niveaux seedés, `email_templates` insérés, factures et `invoice_reminders` insérés avec `cancelled_at` selon le cas) ; `crates/kesh-db/tests/` : test du dépôt `count_dependents_in_tx` (cohérence avec `current_level_in_tx`, ne compte jamais une autre société). Les trois erreurs de test à vérifier : refus sans aucune écriture (niveaux, audit), isolation par société.
2. **Dépôt** : `count_dependents_in_tx` + struct `DunningLevelDependents` (doc `///`).
3. **Erreur** : variante `AppError::DunningLevelInUse`, bras de réponse (409, code constant, `details`), clés `error-dunning-level-in-use` dans les **quatre** catalogues.
4. **Route** : contrôle avant `delete_and_renumber`, dans la transaction, sous le verrou sentinelle.
5. **Écran** : branche `DUNNING_LEVEL_IN_USE` dans `doDelete`, panneau conservé ; clé `dunning-delete-blocked-counts` ×4 ; test vitest (page : refus garde le panneau ouvert et affiche les deux nombres ; autre erreur : toast, panneau fermé).
6. **OpenAPI et `docs/api-external.md`** : code d'erreur ajouté.
7. **Manuel** (tâche « manuel », ci-dessous) — `.tex` seulement, PDF non commités.
8. **Gates** : `cargo fmt`, `clippy -D warnings`, tests ciblés puis gate complet avant push ; `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; E2E Playwright complet au dernier commit de code ; recette visuelle ; `kesh_version_min_required` non touché.

## Tests et mutations

- Tests listés ci-dessus. **Mutations à prouver** (chaque mutation fait rougir au moins un test, binaire touché après restauration) : (a) `>= K` remplacé par `= K` côté modèles (AC2 rougit) ; (b) `>= K` remplacé par `> K` ou `= K` côté factures (AC3) ; (c) retrait du filtre `cancelled_at IS NULL` (AC4) ; (d) retrait de `paid_at IS NULL` ou de `status = 'validated'` (AC4) ; (e) retrait du filtre `company_id` d'une des deux requêtes (test d'isolation) ; (f) `template_type = 'invoice_reminder'` retiré (un modèle `invoice_send` bloquerait à tort) ; (g) contrôle déplacé après `delete_and_renumber` (le refus laisserait la suppression si la transaction n'était pas abandonnée : AC1 « rien n'est supprimé ») ; (h) refus qui écrit l'audit.
- Sonde positive pour les tests de refus : chaque cas de refus a son cas jumeau « permis » qui ne diffère que d'un élément (le niveau, le statut, l'annulation).

## Tâche « manuel » (règle visible)

La règle est visible (refus, cause, bornes, ce qui ne bloque pas) : elle s'écrit, FR d'abord (DE/IT/EN viendront plus tard).
- **Manuel d'administration**, chapitre `docs/manual/fr/chapitres/administration/premier-demarrage.tex`, sous-section *Niveaux de rappel* (`\subsubsection{Niveaux de rappel}`, ligne 336 de la branche `story/77-19-admin-premier-demarrage`, qui y réécrit « On peut ajouter, modifier ou supprimer des niveaux » l. 338, les modèles par niveau l. 343 et la phrase **« Sa suppression, elle, n'est jamais refusée. » l. 352**, laquelle devient fausse pour le refus des *dépendances* : elle ne concerne que le refus des frais sans compte, à la reformuler : « Sa suppression n'est jamais refusée pour cette raison »). **Recoupement déclaré avec la 77-19b** (en cours, chapitre en langage clair) : au moment de la rédaction, la 77-19b n'écrit pas la renumérotation ni ses effets sur les modèles et les factures ; elle écrit « supprimer des niveaux » sans réserve. Cette fiche **ne touche le `.tex` qu'après l'entrée de la 77-19b dans `main`** (règle : une fiche dont le code change dans une branche non fusionnée se valide après son entrée) ; si la 77-19b entre d'abord, rebase sur son texte ; sinon la 77-19b reçoit une note de recoupement (à déclarer par l'orchestrateur).
- Contenu minimal (chaque ligne porte un marqueur `% R…`, **R1286 à R1299** libres, vérifiés sur les 191 branches distantes à la rédaction : aucun marqueur `>= R1269` n'existe nulle part ; plages réservées R1269, R1270-R1285, R1300-R1549 évitées) :
  1. Supprimer un niveau renumérote les niveaux suivants (« le niveau 3 devient le niveau 2 »). % R1286
  2. Kesh **refuse** la suppression tant qu'un modèle d'e-mail propre à ce niveau ou à un niveau suivant, ou une facture impayée déjà rappelée à ce niveau ou à un suivant, en dépend ; le refus nomme les deux causes avec leur nombre. % R1287
  3. Ce qui ne bloque pas : le modèle général, les modèles d'envoi de facture, une facture soldée ou annulée, un rappel annulé, une facture rappelée à un niveau plus bas ou jamais rappelée. % R1288
  4. Pour supprimer : rétablir le modèle par défaut du niveau (ou le supprimer), attendre que les factures soient soldées, ou faire annuler leur dernier rappel par un administrateur (§ historique des rappels). % R1289
  5. Angle mort écrit : un modèle enregistré ou un rappel envoyé au même instant que la suppression par un autre administrateur n'est pas vu ; les valeurs se contrôlent après coup. % R1290
- **Manuel utilisateur**, `facturation.tex` § *Rappeler les débiteurs* (l. 929) : une phrase pour dire que l'administrateur ne peut pas supprimer un niveau tant que des rappels en cours en dépendent. % R1291. Le contrôle est celui de l'axe « manuel » : relire aussi les **PDF** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour toute autre mention de suppression de niveau, et greper la valeur (« supprim » avec « niveau »).

## Recette visuelle

Base de démonstration, thème clair, captures hors dépôt dans `kesh-gate-logs/` (jointes au Dev Agent Record et au prompt de revue) : (1) écran *Paramètres → Rappels débiteurs*, liste des trois niveaux ; (2) panneau de confirmation de suppression, état ordinaire ; (3) **le refus à l'écran** : panneau conservé avec message et nombres, modèle propre au niveau 2 (puis facture en cours) ; (4) suppression réussie du dernier niveau sans dépendance. Aucune base de production.

## Notes de version

- **Fixed** — Supprimer un niveau de rappel est refusé tant qu'un modèle d'e-mail propre à ce niveau ou aux suivants, ou une facture impayée déjà rappelée à ce niveau ou aux suivants, en dépend : la suppression renumérote les niveaux, mais ni les modèles ni les rappels envoyés ne suivent, d'où un texte de rappel inattendu. Le refus (409, code `DUNNING_LEVEL_IN_USE`, `details.templateCount` et `details.invoiceCount`) dit pourquoi, à l'écran comme dans l'API. Aucune migration.

## Angles morts assumés

- Concurrence : l'enregistrement d'un modèle et l'envoi d'un rappel ne prennent pas le verrou sentinelle ; un modèle ou un rappel inscrit entre le comptage et le commit n'est pas vu (cas rare, ni les comptes ni les données faussés : écrit au manuel, pas codé).
- Aucune entrée d'audit sur un refus.
- Les modèles de niveau `>= K` sont comptés par ligne (une par langue) : « 3 modèles » peut désigner un seul niveau en trois langues ; le message dit « modèles », pas « niveaux ».
- Un niveau supprimé ne se recrée pas avec son ancien texte : les modèles des niveaux suivants gardent leur numéro ; aucune réparation rétroactive d'une suppression passée (déjà faite avant ce correctif : aucune migration de données, voulu).

## Questions au Project Lead

- **Q1 — Définition de « en cours ».** Proposition : facture `validated` et impayée (suspendue comprise), niveau courant non annulé **`>= K`**. Alternatives : `> 0` (protège toute facture déjà rappelée, plus rigide : on ne pourrait jamais supprimer tant qu'une facture est rappelée) ou `= K` (laisse passer les factures de niveau supérieur, dont le numéro change de sens). **Recommandation : `>= K`**, suspendues comprises.
- **Q2 — Statut HTTP.** 409 (conflit avec l'état, comme le verrou optimiste) plutôt que 412 (refus d'archiver un compte). **Recommandation : 409 `DUNNING_LEVEL_IN_USE`.**
- **Q3 — Modèles des niveaux suivants.** Le refus couvre `level_number >= K` (les suivants sont décalés à tort aussi). Variante plus étroite : `= K` seulement, qui laisserait le texte de l'ancien niveau 3 partir au niveau 2. **Recommandation : `>= K`.**
- **Q4 — Séquencement avec la 77-19b.** Le `.tex` de cette fiche attend l'entrée de la 77-19b dans `main` (recoupement l. 338/343/352 du chapitre). **Recommandation : l'attendre ; la 77-19b ne change pas ces trois phrases.**

## Dev Notes

- Fichiers à toucher : `crates/kesh-db/src/repositories/dunning_levels.rs` (+ entité de retour dans `entities/dunning_level.rs` ou le dépôt), `crates/kesh-api/src/routes/dunning_levels.rs`, `crates/kesh-api/src/errors.rs` (variante, bras, éventuel test de statut), `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, `frontend/src/routes/(app)/settings/dunning/+page.svelte` et son test, OpenAPI et `docs/api-external.md`, manuels FR. Ne pas toucher aux migrations (P8) ni à `delete_and_renumber` (sa renumérotation reste telle quelle).
- À préserver : le `version + 1` des lignes renumérotées (verrou optimiste), la sentinelle, l'audit `dunning_level.deleted` à l'identique, la suppression réussie du dernier niveau (liste vide : « les rappels sont désactivés », garde C1).
- Faits à ne pas inventer : la liste des états d'une facture ne contient que `draft`, `validated`, `cancelled` côté code lu ; un avoir met la facture à `cancelled` (`invoices.rs`, test 4125). Re-lire `invoice.rs:24-44` avant d'écrire la sous-requête.
- Grep du symptôme après le patch (valeurs, pas formulations) : `delete_and_renumber`, `dunning-delete-confirm-body` (4 locales), `Les niveaux suivants seront renumérotés`, « supprimer des niveaux » dans les manuels et le site (`website/`, README), « jamais refusée », `DUNNING_LEVEL_NOT_FOUND` voisins ; promesses fausses : toute doc qui dit qu'on peut supprimer un niveau sans réserve se corrige dans cette story.
- Pas de nombre à écrire ici (décomptes : à la PR de release). Pas de mot-clé de fermeture dans les commits : `refs #2071`.
- Revue : les prompts de passe nomment le manuel (PDF aplati) et déclarent les axes exercés et non exercés ; première passe jamais Haiku ; une boucle ne se clôt pas sur une remédiation de code de production sans passe ciblée.

## Change Log

- 2026-12-12 : fiche rédigée (`bmad-create-story`), état `drafted` ; en attente des réponses Q1 à Q4 et de la validation.
