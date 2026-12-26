# Story 118-8 : un lot de rappels respecte le délai du niveau (#2272)

Status: drafted

*Epic 118, story 118-8 ; issue [#2272](https://github.com/guycorbaz/kesh/issues/2272) (`bug`, **P2**, v0.31.0). **Code serveur, sans migration.** L'API gagne un code d'erreur dans `failed[]` ; aucune route, aucun champ. Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`, et sur celui de la 118-1 (`fe1e82382`) pour le manuel. Tout est établi par lecture ; rien n'a été rejoué.*

## Story

En tant que Comptable qui envoie des rappels en lot,
je veux que Kesh refuse une facture dont le rappel n'est pas encore dû,
afin qu'un client ne reçoive pas deux niveaux de suite à cause d'une liste périmée.

## Dépendance

**Après la fusion de la 118-1 dans l'epic** : le manuel de la 118-1 dit « Kesh n'empêche pas un second envoi » (R1986), ce que cette story corrige pour les lots.

## Prémisses vérifiées au code

Abréviations : **serveur** = `crates/kesh-api/src/routes/invoice_email.rs` ; **éligibilité** = `crates/kesh-db/src/repositories/dunning_eligibility.rs`.

1. **Le lot ne contrôle pas le délai** (`send_one_batch_reminder`, serveur `:1300`). Sous le verrou de la facture, il juge : existence, facture validée, non payée, non suspendue, niveau suivant. Rien d'autre. Prémisse exacte.
2. **L'échéance n'est pas contrôlée non plus ; l'issue ne le dit pas.** Une facture validée non échue, jamais rappelée, reçoit le niveau 1 si un appel la nomme.
3. **La règle existe déjà, dans la liste** (`list_reminder_candidates`) :
   - jamais rappelée : échéance + période de grâce + délai du niveau 1 ;
   - déjà rappelée : jour de Zurich du dernier rappel non annulé, tous niveaux et tous canaux + délai du niveau suivant ;
   - le rappel est dû **dès ce jour-là** (`aujourd'hui >= date`).

   Le manuel d'administration la décrit déjà ainsi (R1447).
4. **Le lot dispose de presque tout** : les niveaux et la date du jour sont lus une fois avant la boucle ; la facture verrouillée porte son échéance. Il lui manque la période de grâce et l'instant du dernier rappel. **Aucune migration n'est donc nécessaire.**
5. **Deux lots qui se suivent sont bien vus** : le verrou de la facture est la première instruction de la transaction, et la lecture des rappels vient après.
6. **L'écran ne propose que des factures dues.** Le défaut demande une liste périmée (deux onglets, deux personnes, une réponse perdue) ou un appel de l'API. Une clé d'API en écriture atteint la route.
7. **L'écran relit la liste après chaque lot** : une facture refusée pour délai la quitte d'elle-même.
8. **Un code inconnu de l'écran s'affiche brut** : « Échec (REMINDER_NOT_DUE_YET) » (`reminder-error-label.ts`). Il faut donc un libellé.
9. **Un test existant contredit la règle neuve** : `s671_a_reissue_at_lower_fees_replaces_the_level` (`crates/kesh-api/tests/invoice_send_email_e2e.rs:3294`) envoie le niveau 3 en lot le jour même du niveau 2, et l'attend accepté. Les autres tests de lot envoient un premier rappel sur une facture échue le 14 mai 2026 : verts aujourd'hui, ils rougiraient sous un `KESH_TEST_INSTANT` antérieur, par exemple `2026-03-10T23:30:00Z`, que `docs/testing.md` cite.

## Décisions de conception

- **D1 — Une seule règle, celle de la liste.** Le calcul de la date sort de `list_reminder_candidates` dans une fonction pure, sans accès à la base, que la liste et le lot appellent. Aucun changement pour la liste.
- **D2 — Le contrôle se fait sous le même verrou que le niveau**, juste après `NO_NEXT_LEVEL`, donc avant le rendu du PDF, le quota et l'envoi. Une facture refusée ne consomme rien.
- **D3 — Code `REMINDER_NOT_DUE_YET`**, dans `failed[]`, réponse 200. `details` : `{ "nextLevel": 2, "dueOn": "2027-01-05" }`. `dueOn` est `null` si aucune date ne se calcule (facture ancienne sans échéance, délai hors bornes) : la liste ne montre jamais une telle facture, et l'écran affiche alors le code brut. Cas rare, non traité davantage.
- **D4 — Le niveau courant et l'instant du dernier rappel se lisent en une requête**, sous la transaction : une fonction neuve du dépôt des rappels, à côté de `current_level_in_tx`.
- **D5 — La période de grâce se lit une fois**, avec les niveaux, avant la boucle.
- **D6 — L'envoi seul et le rappel manuel ne changent pas.** Voir Q1.
- **D7 — Le compte-rendu dit la date.** `reminderFailureText` lit `details.dueOn` pour ce seul code, et l'affiche au format suisse.
- **D8 — Annoncé en tête des notes de version** : un client de l'API qui envoyait en lot avant l'heure est désormais refusé. Rien ne le promettait au contrat ; l'ajout d'un code n'est pas une rupture.

## Critères d'acceptation

1. **AC1 — niveau suivant.** Un rappel vient d'être envoyé ; un second lot sur la même facture : `failed[]`, `REMINDER_NOT_DUE_YET`, avec le niveau et la date ; aucun e-mail, aucun rappel, aucun jeton de quota consommé.
2. **AC2 — premier rappel.** Facture non échue, ou échue mais dans la grâce et le délai : même refus.
3. **AC3 — borne.** Refusé la veille de la date, accepté le jour même, au jour de Zurich.
4. **AC4 — même jugement que la liste** : au même instant, une facture est acceptée si et seulement si la liste la donne due.
5. **AC5 — dernier rappel** : un rappel manuel compte ; un rappel annulé ne compte pas.
6. **AC6 — délai de zéro jour** : le niveau suivant part le jour même.
7. **AC7 — lot mixte** : la facture due part, l'autre est refusée ; réponse 200.
8. **AC8 — ordre des refus** : facture payée, suspendue, ou au dernier niveau : ces codes l'emportent.
9. **AC9 — l'envoi seul et le rappel manuel** acceptent encore un niveau avant son délai.
10. **AC10 — écran** : le compte-rendu dit « Trop tôt pour ce rappel » et la date ; la liste relue ne montre plus la facture.
11. **AC11 — textes** : une clé neuve dans les quatre catalogues.
12. **AC12 — manuel et `docs/api-external.md`** à jour ; aucune migration.

## Textes (clé `reminders-error-not-due-yet`)

- **fr-CH** : `Trop tôt pour ce rappel : possible dès le { $date }`
- **de-CH** : `Zu früh für diese Mahnung: möglich ab { $date }`
- **it-CH** : `Troppo presto per questo sollecito: possibile dal { $date }`
- **en-CH** : `Too early for this reminder: possible from { $date }`

## Tâches

- [ ] **T0** — Partir de l'epic après la fusion de la 118-1. Relire les lignes citées. Comparer `invoice_reminders.rs` avec l'Epic 72.
- [ ] **T1 — Tests rouges d'abord** (commit séparé), dans `invoice_send_email_e2e.rs`, à horloge arrêtée (`common::horloge`). La variante de montage est celle de la 118-5 (#2052) si elle est déjà dans l'epic.
- [ ] **T2 — `kesh-db`** : fonction pure de la date (D1), lecture groupée (D4), tests unitaires. Les tests existants de l'éligibilité restent verts, inchangés.
- [ ] **T3 — `kesh-api`** : contrôle du lot (D2, D3, D5) ; doc-comments de `send_reminder_batch` et de `send_one_batch_reminder`.
- [ ] **T4 — Tests existants** (prémisse 9) : `s671_a_reissue…` met le délai du niveau 3 à zéro ; les tests de lot reçoivent une échéance dérivée du jour du test. Rejouer le binaire sous `KESH_TEST_INSTANT=2026-03-10T23:30:00Z`.
- [ ] **T5 — Écran** : libellé et date ; catalogues ; `sitesTotal` et gardes i18n recomptés.
- [ ] **T6 — `docs/api-external.md`** : une ligne au tableau des codes. **T7 — Manuel. T8 — E2E. T9 — Recette visuelle.**
- [ ] **T10 — Gates** : complet dès qu'un fichier de `kesh-db/src/repositories` change ; E2E complet au dernier commit de code ; `textes_coherents`.

### Tests et mutations

| Test | Critère | Mutation qui le rougit |
|---|---|---|
| E2E Rust `deux lots de suite : le second est refusé, avec la date` | AC1 | M1 : contrôle retiré |
| E2E Rust `premier rappel avant l'heure` (non échue ; dans la grâce) | AC2 | M2 : contrôle limité aux niveaux 2 et plus ; M3 : grâce oubliée |
| E2E Rust `la veille, puis le jour même`, à 23 h 30 UTC | AC3 | M4 : `>` au lieu de `>=` ; M5 : jour UTC du dernier rappel |
| E2E Rust `le lot juge comme la liste` : quatre factures, comparées à `GET /dunning/reminders` | AC4 | M6 : délai du niveau courant au lieu du suivant |
| E2E Rust `rappel manuel compté, rappel annulé ignoré` | AC5 | M7 : `cancelled_at IS NULL` retiré ; M8 : canal `email` seul |
| E2E Rust `délai zéro` | AC6 | M4 (`>`) |
| E2E Rust `lot mixte, quota intact` | AC1, AC7 | M9 : contrôle placé après le jeton de quota |
| E2E Rust `payée, suspendue, dernier niveau l'emportent` | AC8 | M10 : contrôle placé avant ces gardes |
| E2E Rust `l'envoi seul passe avant l'heure` | AC9 | M11 : même contrôle ajouté à `send_reminder` |
| Vitest `le libellé porte la date ; sans date, le code brut` | AC10 | M12 : `details.dueOn` ignoré |

Douze mutations. Playwright, dans `reminders.spec.ts` : deux onglets sur la même liste ; le second envoi en lot rend « Trop tôt pour ce rappel », et un seul e-mail est capturé.

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § `sec:relances-user`, « Règles et limites » :

**1.** Après R338 (« Un lot compte 20 factures au plus »), une puce neuve, premier marqueur `R` libre :

> Un lot refuse une facture dont le rappel n'est pas encore dû, et le compte-rendu donne la date à partir de laquelle il le sera. La règle est celle de la liste~: les délais et la période de grâce que règle l'administrateur (manuel d'administration, «~Rappels débiteurs~»). Un rappel manuel compte comme dernier rappel, un rappel annulé non. L'envoi seul et le rappel manuel n'y sont pas soumis~: vous décidez.

**2.** R1986, dernière phrase : « Kesh n'empêche pas un second envoi. » devient :

> Kesh n'empêche pas un second envoi, sauf en lot si le premier rappel a été enregistré et que le délai du suivant court encore.

Le manuel d'administration (R1447) reste exact. `docs/api-external.md` : `REMINDER_NOT_DUE_YET`, rendu dans `failed[]` de `POST /dunning/reminders/send-batch`, avec `details`. Contrôle : PDF aplati, « Un lot refuse une facture dont le rappel n'est pas encore dû ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-8/`), thème clair, base de démonstration jetable : compte-rendu d'un lot mixte ; le même en allemand.

## Modules, version, notes de version

**Trois modules** : `kesh-db`, `kesh-api`, frontend (rappels). Release `c` pour cette story : un code ajouté, sans rupture.

*Notes de version* : ⚠️ **Rappels en lot** : Kesh refuse désormais une facture dont le rappel n'est pas encore dû, et dit à partir de quand il le sera. Auparavant, une liste périmée ou un appel de l'API pouvait envoyer le niveau suivant aussitôt après le précédent. API : code `REMINDER_NOT_DUE_YET` dans `failed[]` de `POST /dunning/reminders/send-batch`.

## Angles morts assumés

- **Deux lots exactement simultanés** : le verrou est relâché avant l'envoi. Tous deux peuvent passer le contrôle avant que l'un ait enregistré, et le client reçoit deux fois le **même** niveau. Préexistant ; tenir le verrou pendant l'envoi bloquerait la facture jusqu'à 45 secondes.
- **Un e-mail parti sans être enregistré** ne compte pas : le lot suivant renvoie le même niveau.
- **L'avis de la 118-1 ne se vide pas** quand un lot refuse sa facture pour délai, bien que ce refus montre qu'un rappel est enregistré. L'utilisateur le voit au compte-rendu.
- **Le compte-rendu nomme les factures par leur identifiant interne** (`#123`), comme aujourd'hui.

## Question ouverte au Project Lead

- **Q1 — L'envoi seul doit-il aussi respecter le délai ?** *Recommandation* : **non.** C'est un geste volontaire sur une facture, dont on lit l'aperçu ; le rappel manuel a la même liberté. L'issue demande de trancher ce point à part. Si la réponse est oui, un avertissement dans la fenêtre vaudrait mieux qu'un refus.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
