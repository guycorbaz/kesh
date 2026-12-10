# Story 102.1 : un rappel manuel daté d'aujourd'hui se juge au jour de Zurich (#2042)

Status: ready-for-dev

*Epic 102 (correctifs v0.26.1), première story ; issue [#2042](https://github.com/guycorbaz/kesh/issues/2042), **P3**, milestone v0.26.1. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-1-rappel-heure-suisse`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration.** Validation à lancer par l'orchestrateur.*

## Story

En tant que Comptable qui enregistre un rappel papier daté d'aujourd'hui,
je veux que Kesh l'accepte à toute heure du jour de Zurich, y compris entre minuit et 1 h (2 h en été),
afin de ne pas voir un refus « date dans le futur » pour une date qui est bien celle d'aujourd'hui.

## Le défaut, au code (lu à `9eba79416`)

1. **La comparaison est faite à l'instant UTC.** `record_manual_reminder` (`crates/kesh-api/src/routes/dunning_reminders.rs`) refuse en `422 REMINDER_DATE_IN_FUTURE` quand `body.sent_at > Utc::now().naive_utc()` (l. 289-290). `sent_at` est un `NaiveDateTime` lu comme un **instant UTC** (`ManualReminderBody`, l. 122 : « Instant UTC sans suffixe de fuseau ; la D29 le compare au jour de Zurich »). C'est l'heure **réelle** du processus, non `state.horloge`. Entre 00 h et 01 h à Zurich (02 h en été), l'instant UTC est encore la veille : les instants UTC du jour de Zurich qui suivent « maintenant » (par exemple, à 00 h 20 le 10 décembre, de 23 h 20 Z à 22 h 59 Z le lendemain) sont refusés, bien qu'ils soient « aujourd'hui » à Zurich ; le client qui date au **début du jour de Zurich** (`2026-12-09T23:00:00` en hiver) passe, mais celui qui date en `AAAA-MM-JJT00:00:00` (lu UTC, donc 01 h à Zurich) est refusé entre 00 h et 01 h. (Revue P1, L1 : la rédaction précédente confondait l'instant UTC et le début du jour de Zurich.) Le frontend envoie, pour la date du poste, l'instant courant (`reminderSentAtDateTime`, `frontend/src/lib/features/reminders/reminder-sent-at.ts`, branche « date du jour ») : le dialogue réel s'en tire et n'a jamais été refusé depuis #889 ; seuls un client d'API ou un script qui date autrement sont touchés.
2. **Tout le reste de la route juge au jour de Zurich.** La garde D29 compare `jour_suisse(body.sent_at.and_utc()) < jour_suisse(l.sent_at.and_utc())` (l. 344-345) ; l'éligibilité des rappels lit `jour_suisse(last_reminder_at)` (`crates/kesh-db/src/repositories/dunning_eligibility.rs:144`) contre `state.horloge.aujourd_hui()` (`dunning_reminders.rs:191`). **Un instant postérieur à « maintenant » mais du même jour de Zurich a donc le même effet sur le cycle qu'un instant antérieur** : le motif du refus (« gèlerait le cycle », commentaire l. 288) n'est pas atteint par un instant du jour. Ce qui gèlerait le cycle est un **jour** de Zurich à venir.
3. **Le spec E2E rougit pour la même raison.** `frontend/tests/e2e/reminder-fees.spec.ts` : `sentAtFor(day)` (l. 105-109) prend midi, ou le début du jour si midi est à venir, et son commentaire (l. 98-104) décrit déjà le cas sans issue (« encore refusé entre 00 h et 01 h/02 h à Zurich ») ; constaté au gate complet du 2026-12-10 vers 00 h 20 (issue).
4. **Origine** : #259 (refus avant midi UTC, fermé) avait corrigé le frontend par l'instant courant ; il reste le côté serveur.

## Les autres comparaisons à `Utc::now()` du même genre (grep, `crates/*/src`, lu à `9eba79416`)

`git grep -n "Utc::now()" -- 'crates/*/src/*'` ; une comparaison d'une **date saisie** à l'instant UTC, pour juger « futur » ou « passé », n'existe qu'**ici**. Tous les autres sites sont d'une autre nature :

| Site | Nature | Verdict |
|---|---|---|
| `routes/dunning_reminders.rs:289` | date saisie contre l'instant UTC | **le défaut ; dans la story** |
| `routes/mcp_keys.rs:281`, `routes/api_keys.rs:142` (`exp <= Utc::now()`) | échéance d'une clé : un **instant** contre un instant | juste ; hors sujet |
| `middleware/auth.rs:157` (`Utc::now().timestamp() >= deadline`) | jeton : un instant contre un instant | juste |
| `routes/auth.rs:501` (`token.expires_at <= now`), `auto_backup.rs:860` (`last_success_at > now`) | instant contre instant (échéance d'un jeton, horloge d'une tâche) | juste |
| `routes/backup_schedule.rs:104,149,164`, `bank_imports.rs:1396,2564`, `bank_statements_manual.rs:302`, `invoice_email.rs:727`, `exchange_rates/recuperation.rs:178`, `main.rs:206,312` | horodatage d'un fait écrit ou fenêtre d'une tâche : un **instant**, jamais comparé à une date saisie (relevé par lecture des sites, non exhaustif à la ligne près : le dev refait le grep à T0) | juste |
| `routes/stripe.rs:656`, `kesh-reconciliation/src/{stripe,wise,paypal,provider_review}.rs`, `auth/bootstrap.rs:806,809`, `kesh-db/…/reconciliation_link.rs:1940` | gabarits et fixtures de test | hors sujet |
| `.date()` sur un instant UTC (`dunning_reminders.rs:294`, `borner(body.sent_at.date(), …)`) | contrôle de plage de la **colonne** (33-4) : c'est son jour UTC qui compte ; déjà justifié à `date_du_jour_garde.rs` (`JOUR_D_UN_INSTANT_ADMIS`) | **inchangé** |

**Dette non retenue** : aucune comparaison de même nature n'a été trouvée ailleurs ; les autres dates « futures » refusées par le serveur (période de rapport, verrou de période, début de téléchargement) passent déjà par `state.horloge.aujourd_hui()` (Story 35-5b, inventaire de `date_du_jour_garde.rs`). Rien n'est élargi au-delà de l'issue.

## Décision de conception

**Comparer le jour de Zurich de la date au jour de Zurich du serveur.** `jour_suisse(body.sent_at.and_utc()) > state.horloge.aujourd_hui()` → `ReminderDateInFuture`. Ni `Utc::now()` ni nouveau fuseau : `kesh_core::horloge` (`jour_suisse`, l. 65 ; `Horloge::aujourd_hui`, l. 38) est la seule source, et l'horloge de l'état se fixe en test (`HorlogeFixe`, `tests/common/horloge.rs::avec_horloge`).

Conséquence **voulue**, à écrire au manuel et à l'API : un `sentAt` encore à venir **dans la journée de Zurich** est accepté (midi, ce soir) ; le premier instant refusé est le début du jour de Zurich suivant. Aucune règle n'est ajoutée à la D29, aux frais ou au cycle : la date d'un rappel ne s'exprime qu'en jour à Zurich partout ailleurs.

**Variante écartée** : garder la comparaison d'instants et accepter le début du jour de Zurich seulement (`max(sent_at, début du jour)`) : deux règles pour une ; elle laisse refuser « midi » le matin, ce que le spec E2E contourne aujourd'hui.

## Critères d'acceptation

**Choix des instants (revue P1, H1).** Le code fautif lit `Utc::now()` (l. 289), non `state.horloge` : des instants fixes de 2026 sont **déjà passés** à l'heure réelle et seraient acceptés avant le correctif (tests verts à vide). Les cas à horloge arrêtée sont donc calés sur l'**année 2098** (l'horloge de l'état arrêtée sur un instant de 2098, `sentAt` en 2098 : postérieur à l'heure réelle quelle que soit la date de développement, donc refusé par l'ancien code, quelle que soit l'heure du lancement ; 2098 et non 2099 : la base de fuseaux de `chrono-tz` ne modélise l'heure d'été que jusqu'en 2099, `horloge.rs:100-105`). Si `borner` ou une autre garde refuse 2098, le dev le dit et choisit l'année valide la plus lointaine. Un cas en **heure réelle** (R1, R2) complète, sans fixer d'horloge.

1. **Le jour même passe, à toute heure.** Horloge arrêtée à `2098-12-09T23:20:00Z` (00 h 20 le 10 à Zurich) : `POST …/reminders/manual` avec `sentAt` = `2098-12-10T00:00:00` → **201** (rouge avant le correctif : l'instant est dans le futur réel, 422). Été : horloge `2098-07-14T22:20:00Z` (00 h 20 CEST le 15), `sentAt` = `2098-07-15T00:00:00` → 201.
2. **Un instant du jour de Zurich encore à venir passe.** Même horloge d'hiver : `2098-12-10T22:59:59` (23 h 59 min 59 s à Zurich) → 201 ; été : `2098-07-15T21:59:59` → 201 (rouges avant le correctif, même raison).
3. **Le jour de Zurich suivant est refusé.** Hiver : `2098-12-10T23:00:00` (début du 11 à Zurich) → **422 `REMINDER_DATE_IN_FUTURE`** ; été : `2098-07-15T22:00:00` → 422. Ces cas sont **verts avant et après** (l'ancien code refuse aussi un futur réel) : ils tiennent la borne haute, ils ne la découvrent pas. Rien n'est écrit (aucun rappel, facture et version inchangées). Le refus de cinq jours d'avance (`dunning_reminders_e2e.rs:411-427`) reste vert.
- **R1 (heure réelle, horloge de test)** : `sentAt` = `fin_du_jour_suisse(horloge_de_test().aujourd_hui())` formaté sans fuseau → **201** ; rouge avant le correctif (l'instant est postérieur à l'heure réelle, sauf dans la dernière seconde du jour, cas non discriminant déclaré) ; vert à toute heure du développement.
- **R2 (heure réelle)** : `sentAt` = `debut_du_jour_suisse(aujourd_hui + 1)` → 422 (vert avant et après ; tient la borne haute à l'heure réelle). Rien n'est écrit (aucun rappel, facture et version inchangées). Le refus de cinq jours d'avance (`dunning_reminders_e2e.rs:411-427`) reste vert.
4. **Le reste ne change pas.** Code, statut, message (`error-reminder-date-in-future`) et ordre des refus sont inchangés : niveau invalide, refus du futur, plage (`borner`), note, niveau inexistant, frais, D29. Les rappels en passé et la D29 (`jour_suisse` des deux côtés) gardent leur comportement.
5. **Le spec E2E suit.** `sentAtFor(day)` rend midi sans condition ; son commentaire (l. 98-104) est réécrit ; `reminder-fees.spec.ts` passe à toute heure, dont entre minuit et 1 h de Zurich.
6. **Manuel et contrat** : voir tâche T5.

## Tâches

- [ ] **T0 — Recontrôles** : relire les lignes citées sur la tête de la branche ; dire au Dev Agent Record si l'Epic 70, 80 ou un autre a touché `dunning_reminders.rs` (au 2026-12-10, aucun : `git diff origin/main...origin/epic/<N>` des Epics 70, 80, 99, 100 ne le nomme pas).
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2042`) dans `crates/kesh-api/tests/dunning_reminders_e2e.rs` : paramétrer `spawn_app` d'une horloge facultative (DRY : `spawn_app(pool)` appelle `spawn_app_a(pool, None)` ; `Some(instant)` passe par `common::horloge::avec_horloge`, déjà utilisé par `jour_suisse_nuit_e2e.rs:103-135`), puis un test par cas des AC 1 à 3 (hiver et été, horloge en 2098) et R1, R2 (horloge de test de l'état, sans la remplacer), chacun sur sa **facture** (le même niveau le même jour passe, la D29 accepte le même jour, mais une facture par cas évite tout couplage de version). **Rouges aujourd'hui, réellement, à toute date de développement** : AC 1 (hiver et été), AC 2 (hiver et été) et R1 ; à **constater** en lançant la T1 avant la T2 (commit « test rouge »), la sortie citée au Dev Agent Record. Verts aujourd'hui, et qui le restent : AC 3 (hiver et été) et R2 (422), non discriminants contre l'ancien code, déclarés tels.
- [ ] **T2 — Correctif** : remplacer la comparaison (l. 288-290) par `kesh_core::horloge::jour_suisse(body.sent_at.and_utc()) > state.horloge.aujourd_hui()`, réécrire le commentaire (le motif devient « un jour de Zurich à venir gèlerait le cycle »), retirer l'import `Utc` s'il n'est plus utilisé (`use chrono::{NaiveDateTime, Utc}`, l. 16 ; sinon `clippy -D warnings` rougit). Commenter la ligne du défaut dans `ManualReminderBody` si utile (l. 122). **Inventaire des tests datés sur l'heure réelle (revue P1, M2)** : `git grep -n "reminders/manual" -- 'crates/*/tests/*'`, et convertir au jour du serveur de test les quatre sites connus, pour qu'ils ne dépendent plus de `KESH_TEST_INSTANT` (recette de `docs/testing.md:123`, `2027-01-04T10:00:00Z`, ou instant antérieur au réel) : `dunning_reminders_e2e.rs:381` et `:486` (`now − 1 jour`, 201 attendu), `:412` (`now + 5 jours`, 422 attendu), `dates_bornes_e2e.rs:1700` (témoin `now − 1 jour`) ; remplacer `Utc::now()` par `kesh_api::horloge::horloge_de_test().maintenant()` (même source que `aujourd_hui_test()`). Sans cela, après le correctif, le +5 jours devient un jour passé du serveur sous l'instant postérieur au réel et les « −1 jour » deviennent futurs sous un instant antérieur : le correctif créerait la régression.
- [ ] **T3 — Spec E2E** : simplifier `sentAtFor` (`reminder-fees.spec.ts:98-109`), commentaire réécrit ; jouer le spec (ou, à défaut de pouvoir se placer entre minuit et 1 h, **dire** que le cas de nuit est couvert par T1 seulement). **Garde `local-date-guard.test.ts` (revue P1, M1)** : retirer l'entrée `reminder-fees.spec.ts` / `const nowUtc = new Date().toISOString().slice(0, 19);` de `ALLOWLIST_SPECS` (`:316-320`), que la simplification de `sentAtFor` orpheline (la garde rougit sur une entrée sans objet, `:247-250`), et aligner le commentaire « Les trois sites admis » (`:294`) : la liste compte quatre entrées, elle en comptera trois ; `docs/testing.md:119` (« n'y admet que trois sites ») redevient alors exact. Le gate frontend de T6 inclut `npm run test:unit`. Le commentaire de `frontend/src/lib/features/reminders/reminder-sent-at.ts` (l. 5-12) décrit un refus du futur à l'instant : le **texte** s'aligne (le comportement du frontend ne change pas : l'instant courant reste valable), sans toucher à la logique ni à son test.
- [ ] **T4 — Mutations** (hors de l'arbre de travail, § 7 d'`agents-orchestration.md` ; restauration `git checkout -- <fichier>` puis `touch`). Prédictions refaites (revue P1, H1, M3), à confirmer en les jouant : **M1** rétablir `body.sent_at > Utc::now().naive_utc()` → AC 1, AC 2 (2098, futur réel) et R1 rougissent ; AC 3 et R2 restent verts ; **M2** remplacer `>` par `>=` → AC 1, AC 2 et R1 rougissent (tout instant du jour est refusé) ; AC 3 reste vert : la borne **basse** (le jour même passe) est tenue par AC 1, AC 2 et R1, la borne **haute** par AC 3 et R2, que cette mutation ne vise pas ; **M3** remplacer `jour_suisse(…)` par `body.sent_at.date()` (jour UTC) → AC 3 rouge (hiver : `2098-12-10T23:00:00` a le jour UTC 10, égal au jour de Zurich du serveur, donc accepté ; été de même), AC 1 reste vert (jour UTC 10 = 10) ; **M4** remplacer `state.horloge.aujourd_hui()` par `Utc::now().date_naive()` → AC 1 et AC 2 rouges (le jour réel précède 2098), R1 vert : preuve que les cas de 2098 lisent l'horloge de l'état ; **M5** `Europe/Zurich` remplacé par `Paris` : mutation **équivalente** (`horloge.rs`, l. 60-64), non jouée. Les mutations non jouées se disent.
- [ ] **T5 — Manuel et contrat** (« toute règle visible s'écrit au manuel ») : `docs/manual/fr/chapitres/utilisateur/facturation.tex` l. 953 (« sa date n'est pas future », `% R342`) devient, en **une phrase** (revue P1, L5 ; le dialogue ne fait choisir qu'une date, les instants relèvent de l'API) : la date d'un rappel manuel ne dépasse pas aujourd'hui, jour de Zurich. Un `% R` neuf (le dernier du manuel au 2026-12-10 : R468). `docs/api-external.md` : au paragraphe « Date d'un rappel manuel » (l. 1014), le détail des instants (un instant encore à venir dans la journée de Zurich est accepté ; le premier refusé est le début du jour suivant) ; et **ajouter** à la table des erreurs (l. 1792, à côté de `REMINDER_SENT_BEFORE_LAST`) une ligne `422 REMINDER_DATE_IN_FUTURE` : « le jour de Zurich de `sentAt` est postérieur au jour de Zurich du serveur ; rien n'est enregistré » (revue P1, L3 : la ligne n'existe pas ; `:120` ne cite le code que pour l'année) ; **Notes de version** (section ci-dessous). Les traductions DE, IT et EN des manuels viendront plus tard ; **PDF non commités**. Vérifier le manuel **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`.
- [ ] **T6 — Gate** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(dunning_reminders_e2e)'`, `binary(dates_bornes_e2e)` (M2) et `binary(date_du_jour_garde)` ; **L2** : le commentaire de `date_du_jour_garde.rs:567` (« Le futur est refusé avant (`:267`) ») cite le **symbole** (`record_manual_reminder`, garde du futur) et non une ligne ; côté frontend, `npm run check` et `npm run test:unit` (garde `local-date-guard`, M1), puis, hors de la story, gate complet et E2E complet à l'orchestrateur (voie rapide de la v0.26.1).
- [ ] **T7 — Recette** : aucun contrôle visible ne change ; **pas de capture** (le message de refus est inchangé).

## Version, migration, contrat de l'API

- **Migration : aucune.** `kesh_version_min_required` inchangé.
- **Contrat** : un seul comportement change (refus à l'instant → refus au jour de Zurich), en **assouplissement** ; code, statut, forme inchangés. **Question Q1 de l'epic** (annoncée ⚠️ et `b`, ou `c`) : à trancher par le Project Lead (Guy), non par cette fiche. Éléments (revue P1) : l'ancien comportement n'était **pas** documenté comme contrat (`api-external.md:120` ne parle que de l'année future), l'assouplissement ne casse aucun client ; le fichier d'epic (l. 34) le présente comme « correction d'un comportement contraire au contrat documenté » (→ `b`) : les deux textes doivent dire la même chose une fois la décision prise.

## Modules (règle de splitting)

Un seul module de production : `kesh-api` (une route). Tests (`kesh-api`, E2E Playwright), manuel, `api-external.md` : hors compte. La règle de splitting n'est pas atteinte.

## Dev Notes

- **Le symétrique existe déjà** : `jour_suisse` / `state.horloge.aujourd_hui()` ; aucune fonction neuve.
- **Ne rien faire de plus** : le défaut voisin « le frontend envoie l'instant courant » n'est pas un défaut ; ne pas réécrire `reminderSentAtDateTime`.
- Les cas de bord que cette fiche écrit et ne code pas : **changement d'heure** (dernier dimanche de mars et d'octobre) : `jour_suisse` le tient (chrono-tz) ; heure en double d'octobre : cas rare qui ne fausse ni comptes ni données (règle du 2026-12-04), non testé.
- **Angle mort assumé (revue P1, L4)** : un rappel manuel daté de « ce soir » s'affiche dans l'historique (`ORDER BY sent_at DESC`, `invoice_reminders.rs:42`) au-dessus d'un e-mail envoyé plus tard le même jour ; cas rare, qui ne fausse ni les comptes ni le cycle (D29 et éligibilité sont au jour) ; écrit, non codé.

## Notes de version

*Corrigé* (API et scripts ; le dialogue de Kesh n'était pas touché, il envoie l'instant courant) : un rappel manuel daté d'aujourd'hui n'est plus refusé entre minuit et 1 h (2 h en été), heure suisse : Kesh compare désormais le jour de Zurich de la date au jour de Zurich du serveur. Un rappel daté plus tard dans la même journée est lui aussi accepté ; le jour suivant reste refusé (`REMINDER_DATE_IN_FUTURE`). *(refs #2042)*

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur (modèle différent de la passe précédente, première passe jamais ciblée).
- 2026-12-10 — validation P1 (Opus) 0/1/3/5 ; remédiée : H1 (cas calés sur 2098 + R1/R2 en heure réelle, tableau rouge/vert et mutations refaits), M1 (entrée de `local-date-guard`), M2 (quatre tests datés sur l'horloge de test), M3 (mutation `>=`), L1 à L5. Q1 (`c` ou `b`) laissée à Guy.
