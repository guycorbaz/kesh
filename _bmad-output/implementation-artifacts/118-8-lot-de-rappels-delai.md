# Story 118-8 : un lot de rappels respecte le délai du niveau (#2272)

Status: review

*Epic 118, story 118-8 ; issue [#2272](https://github.com/guycorbaz/kesh/issues/2272) (`bug`, **P2**, v0.31.0). **Code serveur, sans migration.** L'API gagne un code d'erreur dans `failed[]` ; aucune route, aucun champ. Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`, et sur celui de la 118-1 (`fe1e82382`) pour le manuel. Tout est établi par lecture ; rien n'a été rejoué.*

## Story

En tant que Comptable qui envoie des rappels en lot,
je veux que Kesh refuse une facture dont le rappel n'est pas encore dû,
afin qu'un client ne reçoive pas deux niveaux de suite à cause d'une liste périmée.

## Dépendance

**Après la story 118-5, au moins son commit #2052**, qui date le rappel envoyé par e-mail à l'horloge du serveur (`state.horloge`) au lieu de l'heure réelle. Sans lui, un test qui arrête l'horloge compare deux heures différentes (prémisse 10). Si la 118-5 tarde, ce commit, prévu séparé, passe d'abord.

Avec les 118-1 et 118-2 : `reminders.spec.ts` et les catalogues seulement. Partir de l'epic après leur fusion évite un conflit.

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
10. **Deux horloges se croisent aujourd'hui dans les tests.** Le lot comparera `state.horloge.aujourd_hui()` (serveur `:1233`) au jour d'un `sent_at` pris de l'heure réelle, `Utc::now()` (serveur `:725`). En production, c'est la même heure. La 118-5 (#2052) corrige ce point.

## Décisions de conception

- **D1 — Une seule règle, celle de la liste.** Le calcul de la date sort de `list_reminder_candidates` dans une fonction pure, sans accès à la base, que la liste et le lot appellent. Aucun changement pour la liste.
- **D2 — Le contrôle se fait sous le même verrou que le niveau**, juste après `NO_NEXT_LEVEL`, donc avant le rendu du PDF, le quota et l'envoi. Une facture refusée ne consomme rien.
- **D3 — Code `REMINDER_NOT_DUE_YET`**, dans `failed[]`, réponse 200. `details` : `{ "nextLevel": 2, "dueOn": "2027-01-05" }`. `dueOn` est `null` si aucune date ne se calcule (facture ancienne sans échéance, délai hors bornes) : la liste ne montre jamais une telle facture, et l'écran affiche alors le code brut. Cas rare, non traité davantage.
- **D4 — Le niveau courant et l'instant du dernier rappel se lisent en une requête**, sous la transaction : une fonction neuve du dépôt des rappels, à côté de `current_level_in_tx`.
- **D5 — La période de grâce se lit une fois**, avec les niveaux, avant la boucle, par `company_dunning_settings::find_by_company` (lecture seule ; `get_or_create_default` écrirait). **Ligne de réglages absente : la grâce vaut 5 jours**, la valeur que la liste emploierait. La liste crée la ligne (`ensure_seeded_in_tx`, éligibilité `:76`), dont la grâce vient du défaut de la base (`DEFAULT 5`, migration `20260714000001`, `:48`), et la lit (`:84`). Le lot prend la même valeur **sans rien écrire**, par une constante de `company_dunning_settings.rs`. Le cas n'est atteint que par l'API : un niveau sans frais créé sur une société dont les rappels n'ont jamais été ouverts. Sans niveau, `NO_NEXT_LEVEL` comme aujourd'hui.
- **D6 — L'envoi seul et le rappel manuel n'imposent pas le délai**, et le manuel le dit. *(Décision du Project Lead du 2026-12-26.)*
- **D7 — Le compte-rendu dit la date.** `reminderFailureText` lit `details.dueOn` pour ce seul code, et l'affiche au format suisse.
- **D8 — Annoncé en tête des notes de version** : un client de l'API qui envoyait en lot avant l'heure est désormais refusé. Le guide ne disait rien du délai : c'est un ajout, non une rupture au sens de la règle des versions.

## Critères d'acceptation

1. **AC1 — niveau suivant.** Un rappel vient d'être envoyé ; un second lot sur la même facture : `failed[]`, `REMINDER_NOT_DUE_YET`, avec le niveau et la date ; aucun e-mail, aucun rappel, aucun jeton de quota consommé.
2. **AC2 — premier rappel.** Facture non échue, ou échue mais dans la grâce et le délai : même refus.
3. **AC3 — borne.** Refusé la veille de la date, accepté le jour même, au jour de Zurich.
4. **AC4 — même jugement que la liste** : au même instant, une facture est acceptée si et seulement si la liste la donne due (société dont les réglages de rappel existent).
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

- [x] **T0** — Partir de l'epic après la fusion des 118-1 et 118-2, **et du commit #2052 de la 118-5** : `invoice_email.rs` y date `sent_at` par `state.horloge`. Relire les lignes citées. Comparer `invoice_reminders.rs` avec l'Epic 72.
- [x] **T1 — Tests rouges d'abord** (commit séparé), dans `invoice_send_email_e2e.rs`. **Une seule horloge** : chaque test l'arrête par `common::horloge::avec_horloge`, et date ses rappels antérieurs par `reminder_at`. Instants au tableau ci-dessous.
- [x] **T2 — `kesh-db`** : fonction pure de la date (D1), lecture groupée (D4), tests unitaires. Les tests existants de l'éligibilité restent verts, inchangés.
- [x] **T3 — `kesh-api`** : contrôle du lot (D2, D3, D5) ; doc-comments de `send_reminder_batch` et de `send_one_batch_reminder`.
- [x] **T4 — Tests existants** (prémisse 9). `s671_a_reissue…` met le délai du niveau 3 à zéro. Les tests de lot reçoivent une échéance à trente jours avant `aujourd_hui_test()`, posée après le montage. Rejouer le binaire à l'heure réelle, puis sous `KESH_TEST_INSTANT` = `2026-03-10T23:30:00Z`, `2027-01-04T10:00:00Z` et `2029-06-15T10:00:00Z` : **tout vert aux quatre**, `s671_a_reissue…` compris, puisque #2052 a levé son exception.
- [x] **T5 — Écran** : libellé et date ; catalogues ; `sitesTotal` et gardes i18n recomptés.
- [x] **T6 — `docs/api-external.md`** (texte ci-dessous). **T7 — Manuel. T8 — E2E. T9 — Recette visuelle.**
- [ ] **T10 — Gates** : complet dès qu'un fichier de `kesh-db/src/repositories` change ; E2E complet au dernier commit de code ; `textes_coherents`.

### Tests et mutations

**Montage** : échéance du décor, 14.05.2026 ; grâce 5 ; délais des niveaux **10, 7 et 3**, différents exprès. Instants en UTC.

| Cas | Horloge arrêtée | Attendu |
|---|---|---|
| premier rappel, facture non échue | `2026-05-13T10:00:00Z` | refusé, `dueOn` 2026-05-29 |
| premier rappel, la veille à Zurich | `2026-05-28T21:30:00Z` | refusé, `dueOn` 2026-05-29 |
| premier rappel, le jour même à Zurich | `2026-05-28T22:30:00Z` | accepté |
| niveau 2, dernier rappel le `2026-06-01 22:30:00` (2 juin à Zurich) | `2026-06-08T10:00:00Z` | refusé, `dueOn` 2026-06-09 |
| le même | `2026-06-09T10:00:00Z` | accepté |
| deux lots de suite par la route, facture jamais rappelée | `2026-06-09T10:00:00Z` | le premier accepté, le second refusé, `dueOn` 2026-06-16 |
| rappel manuel du `2026-06-01T12:00:00` par la route | `2026-06-02T10:00:00Z` | refusé, `dueOn` 2026-06-08 |
| niveau 1 le `2026-05-30 10:00:00`, niveau 2 annulé le `2026-06-05 10:00:00` | `2026-06-06T10:00:00Z` | niveau 2 accepté |
| délai du niveau 2 à zéro, rappel le `2026-06-02 08:00:00` | `2026-06-02T10:00:00Z` | accepté |
| ligne de réglages supprimée, niveaux présents, facture jamais rappelée | `2026-05-28T21:30:00Z` | refusé, `dueOn` 2026-05-29 ; la ligne n'est pas recréée |
| comme la liste, quatre factures : (a) jamais rappelée ; (b) niveau 1 le `2026-06-01 22:30:00` ; (c) niveau 1 le `2026-06-03 10:00:00` ; (d) jamais rappelée, échéance 26.05.2026 | `2026-06-09T10:00:00Z` | (a) et (b) acceptées ; (c) et (d) refusées, `dueOn` 2026-06-10 |
| lot mixte : (a) et (c) | `2026-06-09T10:00:00Z` | (a) part, (c) refusée |
| payée ; suspendue ; niveau 3 envoyé le `2026-05-12 10:00:00` | `2026-05-13T10:00:00Z` | `INVOICE_ALREADY_PAID` ; `DUNNING_PAUSED` ; `NO_NEXT_LEVEL` |
| envoi d'un seul rappel de niveau 1 ; rappel manuel du `2026-05-13T08:00:00` | `2026-05-13T10:00:00Z` | acceptés |

| Test | Critère | Mutation qui le rougit |
|---|---|---|
| E2E Rust `deux lots de suite : le second est refusé, avec la date` | AC1 | M1 : contrôle retiré |
| E2E Rust `premier rappel avant l'heure` (non échue ; dans la grâce) | AC2 | M2 : contrôle limité aux niveaux 2 et plus ; M3 : grâce oubliée |
| E2E Rust `la veille, puis le jour même`, niveaux 1 et 2 | AC3 | M4 : `>` au lieu de `>=` ; M5 : jour UTC du dernier rappel ; M6 : délai du niveau courant au lieu du suivant |
| E2E Rust `le lot juge comme la liste` : quatre factures, comparées à `GET /dunning/reminders` | AC4 | M3, M6 |
| E2E Rust `rappel manuel compté, rappel annulé ignoré` | AC5 | M7 : `cancelled_at IS NULL` retiré ; M8 : canal `email` seul |
| E2E Rust `délai zéro` | AC6 | M4 (`>`) |
| E2E Rust `lot mixte, quota intact` | AC1, AC7 | M9 : contrôle placé après le jeton de quota |
| E2E Rust `payée, suspendue, dernier niveau l'emportent` | AC8 | M10 : contrôle placé avant ces gardes |
| E2E Rust `l'envoi seul passe avant l'heure` | AC9 | M11 : même contrôle ajouté à `send_reminder` |
| E2E Rust `réglages absents : grâce de 5 jours, rien n'est écrit` | AC2 | M13 : grâce zéro à défaut de ligne |
| Vitest `le libellé porte la date ; sans date, le code brut` | AC10 | M12 : `details.dueOn` ignoré |

Treize mutations. Playwright, dans `reminders.spec.ts` : deux onglets sur la même liste ; le second envoi en lot rend « Trop tôt pour ce rappel », et un seul e-mail est capturé.

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § `sec:relances-user`, « Règles et limites » :

Après R338 (« Un lot compte 20 factures au plus »), une puce neuve, premier marqueur `R` libre :

> Un lot refuse une facture dont le rappel n'est pas encore dû, et le compte-rendu donne la date à partir de laquelle il le sera. La règle est celle de la liste~: les délais et la période de grâce que règle l'administrateur (manuel d'administration, «~Rappels débiteurs~»). Un rappel manuel compte comme dernier rappel, un rappel annulé non. L'envoi seul et le rappel manuel n'y sont pas soumis~: vous décidez.

R1986 (118-1) et R1447 (manuel d'administration) restent exacts et ne changent pas.

**`docs/api-external.md`**, § « Frais de rappel », une puce après « Date d'un rappel manuel ». Le guide ne nomme aujourd'hui la route du lot qu'aux lignes d'`INVOICE_NOT_PDF_READY` et de `SMTP_SEND_FAILED` :

> **Délai d'un rappel en lot** — `POST /api/v1/dunning/reminders/send-batch` (`{ invoiceIds }`) envoie à chaque facture son prochain niveau. Une facture dont le rappel n'est pas encore dû est rendue dans `failed[]`, `REMINDER_NOT_DUE_YET`, `details { nextLevel, dueOn }` : `dueOn` est la première date admise (`AAAA-MM-JJ`, jour de Zurich), ou `null` si aucune ne se calcule. Rien n'est envoyé ni décompté du quota. La règle est celle de `GET /api/v1/dunning/reminders`. L'envoi d'un seul rappel et le rappel manuel n'y sont pas soumis.

Contrôle : PDF aplati, « Un lot refuse une facture dont le rappel n'est pas encore dû ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-8/`), thème clair, base de démonstration jetable : compte-rendu d'un lot mixte ; le même en allemand.

## Modules, version, notes de version

**Trois modules** : `kesh-db`, `kesh-api`, frontend (rappels). Un code ajouté, sans rupture : `c` pour cette story, dans une v0.31.0 qui est `b` par ailleurs.

*Notes de version* : ⚠️ **Rappels en lot** : Kesh refuse désormais une facture dont le rappel n'est pas encore dû, et dit à partir de quand il le sera. Auparavant, une liste périmée ou un appel de l'API pouvait envoyer le niveau suivant aussitôt après le précédent. API : code `REMINDER_NOT_DUE_YET` dans `failed[]` de `POST /dunning/reminders/send-batch`.

## Angles morts assumés

- **Deux lots qui se recouvrent** : le verrou est relâché avant l'envoi. Du contrôle à l'enregistrement, rendu du PDF et envoi compris, jusqu'à environ 45 secondes par facture, un second lot passe le contrôle pour la facture que le premier a en vol, et le client reçoit deux fois le **même** niveau. Deux onglets ou deux personnes à quelques secondes d'écart suffisent. Les livres sont intacts : les frais d'un niveau sont ceux de son dernier rappel. Préexistant ; tenir le verrou pendant l'envoi bloquerait la facture d'autant. Le manuel le dit (R2083) ; la file d'envoi des e-mails ([#1815](https://github.com/guycorbaz/kesh/issues/1815), v0.33.0) reprendra le sujet.
- **Un e-mail parti sans être enregistré** ne compte pas : le lot suivant renvoie le même niveau.
- **L'avis de la 118-1 ne se vide pas** quand un lot refuse sa facture pour délai, bien que ce refus montre qu'un rappel est enregistré. L'utilisateur le voit au compte-rendu.
- **Un niveau créé par l'API avant toute ouverture des rappels bloque la liste elle-même** *(lu au code, non rejoué)* : en semant ses trois niveaux, elle heurte l'unicité (`uq_dunning_levels_company_level`) et rend une erreur. Défaut préexistant, hors de cette story ; le lot, lui, répond (D5).
- **Le compte-rendu nomme les factures par leur identifiant interne** (`#123`), comme aujourd'hui.

## Décision du Project Lead (2026-12-26)

- **Q1 — L'envoi d'un seul rappel n'impose pas le délai**, et le manuel le dit. Aucune question ouverte.

## Dev Agent Record / File List / Change Log

### Dev Agent Record (2026-12-26, Opus 5.6)

**Étape 0**, à `a3d09fdaf` (tête de la 118-7). Les prémisses tiennent ; deux lignes ont bougé. `send_one_batch_reminder` est à `:1296` (citée `:1300`) ; l'instant de l'envoi, cité `Utc::now()` `:725`, est désormais `state.horloge.maintenant().naive_utc()`, lu après le verrou (118-5, #2052) : la prémisse 10 est levée. `aujourd_hui = state.horloge.aujourd_hui()` reste lu une fois avant la boucle. `company_dunning_settings::find_by_company` existe et n'écrit rien. `s671_a_reissue…` est à `:3338` (citée `:3294`). Epic 72 sur `invoice_reminders.rs` : cinq lignes, hors de `current_level_in_tx`.

**Ce qui est fait**

- `dunning_eligibility::next_reminder_due_on` (D1) : la seule règle de date, appelée par la liste et par le lot. Elle rend `None` sans échéance, sans niveau suivant ou hors plage.
- `invoice_reminders::current_level_and_last_in_tx` (D4), `company_dunning_settings::DEFAULT_GRACE_PERIOD_DAYS` (D5, tenue au `DEFAULT` de la colonne par un test).
- `send_reminder_batch` lit une fois niveaux, grâce et jour (`ReglesDuLot`) ; `send_one_batch_reminder` juge le délai sous le verrou de la facture, juste après `NO_NEXT_LEVEL` (D2, D3).
- Écran : `reminderFailureText` et la clé `reminders-error-not-due-yet` aux quatre catalogues (D7) ; `sitesTotal` 5843 → 5844. La liste `reminders-error-` et son compte de 15 ne changent pas : la clé neuve est littérale au code, non composée.
- Manuel : R2083. Guide de l'API : la puce de la fiche.

**Ce qui a tourné** (base `kesh_118_8`)

- Rouge avant le code : `invoice_send_email_e2e`, 8 échecs sur 67, tous parmi les 11 tests neufs. Les trois autres neufs (délai zéro, gardes qui l'emportent, envoi seul et manuel) décrivent ce qui ne change pas ; M4, M10 et M11 les rougissent.
- Après : 299/299 sur les binaires ciblés — `invoice_send_email_e2e` (67), `services_motif`, `services_rollout`, `textes_coherents`, et ceux des rappels de `kesh-db` et de `kesh-api`.
- `invoice_send_email_e2e` sous `KESH_TEST_INSTANT` `2026-03-10T23:30:00Z`, `2027-01-04T10:00:00Z` et `2029-06-15T10:00:00Z` : 67/67 chaque fois, comme à l'heure réelle.
- 13 mutations sur 13 rouges (M1 à M13) ; M12 par Vitest.
- `cargo fmt --check`, `clippy --workspace --all-targets -D warnings` : propres. `npm run check` : 0 erreur ; `lint-i18n-ownership` : PASS ; `npm run build` : réussi. Vitest `shared`, `features/reminders` et écran des rappels : 1052/1053, seul `sitesTotal` à recompter ; corrigé, puis `i18n-keys` et `features/reminders` 70/70.
- Playwright `reminders.spec.ts` et `homepage-reminders.spec.ts` : 15/15.
- **Non joués, laissés à l'orchestrateur** : gate complet (obligatoire, `kesh-db/src/repositories` change), E2E complet, contrôle du PDF aplati (les PDF se régénèrent à la release).

**Recette visuelle** : `kesh-gate-logs/s118-8/` (et non `e118/118-8/`, consigne de l'orchestrateur pour la 118-7), `avant-apres.html` et trois captures.

**Écarts** : dix-neuf tests existants reçoivent l'échéance à trente jours, y compris ceux que le lot refuse avant de lire l'échéance ; un seul outil, un seul geste. Un test de plus que la fiche : facture sans échéance, `dueOn` à `null`.

**Angle mort du niveau créé avant toute ouverture des rappels, rejoué** (test jetable, non commité ; rien n'est corrigé). Le défaut existe. `POST /dunning-levels` rend `201` ; ensuite `GET /dunning/reminders` et `GET /company/dunning-settings` rendent `409 RESOURCE_CONFLICT`, « Ressource déjà existante », à chaque appel. `GET /dunning-levels` et le lot répondent (`200`). Supprimer le niveau par l'API rétablit tout : la lecture suivante sème les trois niveaux.

### Change Log

- **2026-12-26** — Développement terminé (Opus 5.6), `review`. Revue de code à lancer.
- **2026-12-26** — Revue de code, passe 1 (Sonnet 5.6, complète, sur `a3d09fdaf..0a7036880`) : 0/0/0/1. LOW-1 (deux lots qui se recouvrent) : prémisse relue au code (`tx.commit()` après le contrôle, enregistrement après l'envoi), exacte. Non codé, sur décision de l'orchestrateur (cas rare, livres intacts) : angle mort récrit avec sa fenêtre réelle, une phrase ajoutée à R2083. Aucun code changé.
- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Validation, passe 1 (Fable 5.2, complète) : 0/0/1/5, remédiée en un lot (Opus 5.6). M1 : une seule horloge, instants et dates attendus écrits ; la story passe après #2052 (118-5), qui supprime la seconde horloge et que le rapport ne citait pas. LOW : délais différents et rappel à 22 h 30 UTC pour M5 et M6 ; texte du guide de l'API écrit et placé (le guide nommait déjà la route à deux codes, contrairement au rapport) ; ⚠️ expliqué ; retouche de R1986 retirée ; lecture de la grâce nommée. Q1 devient une décision. Passe ciblée à lancer.
- **2026-12-26** — Validation, passe 2 (Sonnet, ciblée, sur `4dd0f63f7..02eaebbf9`) : 0/0/0/4, remédiée en un lot, texte seul, contrôlée au `grep` (Opus 5.6). Prémisse 10 au futur ; #2052 à T0 ; état de départ et instants de tous les cas ; D5 corrigée : sans ligne de réglages, grâce de 5 jours, celle de la liste. La règle du délai ne change pas. Mutations : 12 → 13. **Validation terminée, `ready-for-dev`.**
- **2026-12-27** — Réunion avec la 118-3, passe 4 ciblée (sur `d5016b36b..7185b5d50`) et revue de la fusion `65435c316` (Opus 5.6) : 0/0/0/4. LOW-1 corrigé au manuel : R339 excepte le délai, que seul le lot contrôle. Les trois autres sont à la 118-7. **Revue terminée** ; gate complet en file sur la tête poussée.
