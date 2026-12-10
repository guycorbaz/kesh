# Story 102.1 : un rappel manuel daté d'aujourd'hui se juge au jour de Zurich (#2042)

Status: ready-for-dev

*Epic 102 (correctifs v0.26.1), première story ; issue [#2042](https://github.com/guycorbaz/kesh/issues/2042), **P3**, milestone v0.26.1. Fiche rédigée le 2026-12-10 (Sonnet 5.5), workflow `bmad-create-story`, sur `story/102-1-rappel-heure-suisse`, partie de `origin/epic/102-correctifs-0261` (= `origin/main`, `9eba79416`, v0.26.0). **Aucune migration.** Validation à lancer par l'orchestrateur.*

## Story

En tant que Comptable qui enregistre un rappel papier daté d'aujourd'hui,
je veux que Kesh l'accepte à toute heure du jour de Zurich, y compris entre minuit et 1 h (2 h en été),
afin de ne pas voir un refus « date dans le futur » pour une date qui est bien celle d'aujourd'hui.

## Le défaut, au code (lu à `9eba79416`)

1. **La comparaison est faite à l'instant UTC.** `record_manual_reminder` (`crates/kesh-api/src/routes/dunning_reminders.rs`) refuse en `422 REMINDER_DATE_IN_FUTURE` quand `body.sent_at > Utc::now().naive_utc()` (l. 289-290). `sent_at` est un `NaiveDateTime` lu comme un **instant UTC** (`ManualReminderBody`, l. 122 : « Instant UTC sans suffixe de fuseau ; la D29 le compare au jour de Zurich »). Entre 00 h et 01 h à Zurich (02 h en été), l'instant UTC est encore la veille : le début du jour de Zurich (`AAAA-MM-JJT00:00:00`) est « dans le futur », et il n'existe aucun instant « aujourd'hui » à envoyer. Le frontend envoie, pour la date du poste, l'instant courant (`reminderSentAtDateTime`, `frontend/src/lib/features/reminders/reminder-sent-at.ts`, branche « date du jour ») : le dialogue réel s'en tire, pas un client d'API ni un script qui date au début du jour.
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

1. **Le jour même passe, à toute heure.** Horloge arrêtée à 23 h 20 UTC le 2026-12-09 (00 h 20 le 10 à Zurich) : `POST …/reminders/manual` avec `sentAt` = `2026-12-10T00:00:00` → **201** (rouge aujourd'hui : 422). Même chose en été : horloge à 22 h 20 UTC le 2026-07-14 (00 h 20 CEST le 15), `sentAt` = `2026-07-15T00:00:00` → 201.
2. **Un instant du jour de Zurich encore à venir passe.** Même horloge d'hiver : `2026-12-10T22:59:59` (23 h 59 min 59 s à Zurich) → 201 ; en été : `2026-07-15T21:59:59` → 201.
3. **Le jour de Zurich suivant est refusé.** Hiver : `2026-12-10T23:00:00` (début du 11 à Zurich) → **422 `REMINDER_DATE_IN_FUTURE`** ; été : `2026-07-15T22:00:00` → 422. Rien n'est écrit (aucun rappel, facture et version inchangées). Le refus de cinq jours d'avance (`dunning_reminders_e2e.rs:411-427`) reste vert.
4. **Le reste ne change pas.** Code, statut, message (`error-reminder-date-in-future`) et ordre des refus sont inchangés : niveau invalide, refus du futur, plage (`borner`), note, niveau inexistant, frais, D29. Les rappels en passé et la D29 (`jour_suisse` des deux côtés) gardent leur comportement.
5. **Le spec E2E suit.** `sentAtFor(day)` rend midi sans condition ; son commentaire (l. 98-104) est réécrit ; `reminder-fees.spec.ts` passe à toute heure, dont entre minuit et 1 h de Zurich.
6. **Manuel et contrat** : voir tâche T5.

## Tâches

- [ ] **T0 — Recontrôles** : relire les lignes citées sur la tête de la branche ; dire au Dev Agent Record si l'Epic 70, 80 ou un autre a touché `dunning_reminders.rs` (au 2026-12-10, aucun : `git diff origin/main...origin/epic/<N>` des Epics 70, 80, 99, 100 ne le nomme pas).
- [ ] **T1 — Tests rouges d'abord** (commit « test rouge », `refs #2042`) dans `crates/kesh-api/tests/dunning_reminders_e2e.rs` : paramétrer `spawn_app` d'une horloge facultative (DRY : `spawn_app(pool)` appelle `spawn_app_a(pool, None)` ; `Some(instant)` passe par `common::horloge::avec_horloge`, déjà utilisé par `jour_suisse_nuit_e2e.rs:103-135`), puis un test par cas des AC 1 à 3 (hiver et été), chacun sur sa **facture** (le même niveau le même jour passe, la D29 accepte le même jour, mais une facture par cas évite tout couplage de version). **Rouges aujourd'hui (discriminants)** : AC 1 (hiver et été) et AC 2 (l'instant du jour encore à venir). Verts aujourd'hui, et qui le restent : AC 3 (422).
- [ ] **T2 — Correctif** : remplacer la comparaison (l. 288-290) par `kesh_core::horloge::jour_suisse(body.sent_at.and_utc()) > state.horloge.aujourd_hui()`, réécrire le commentaire (le motif devient « un jour de Zurich à venir gèlerait le cycle »), retirer l'import `Utc` s'il n'est plus utilisé (`use chrono::{NaiveDateTime, Utc}`, l. 16 ; sinon `clippy -D warnings` rougit). Commenter la ligne du défaut dans `ManualReminderBody` si utile (l. 122).
- [ ] **T3 — Spec E2E** : simplifier `sentAtFor` (`reminder-fees.spec.ts:98-109`), commentaire réécrit ; jouer le spec (ou, à défaut de pouvoir se placer entre minuit et 1 h, **dire** que le cas de nuit est couvert par T1 seulement). Le commentaire de `frontend/src/lib/features/reminders/reminder-sent-at.ts` (l. 5-12) décrit un refus du futur à l'instant : le **texte** s'aligne (le comportement du frontend ne change pas : l'instant courant reste valable), sans toucher à la logique ni à son test.
- [ ] **T4 — Mutations** (hors de l'arbre de travail, § 7 d'`agents-orchestration.md` ; restauration `git checkout -- <fichier>` puis `touch`) : **M1** rétablir `body.sent_at > Utc::now().naive_utc()` → AC 1 et AC 2 rougissent ; **M2** remplacer `>` par `>=` → l'AC 1 reste vert mais la paire de bornes de l'AC 2 (début du jour suivant refusé, dernier instant accepté) en rougit, preuve que la borne est tenue des deux côtés ; **M3** remplacer `jour_suisse(…)` par `body.sent_at.date()` (jour UTC) → AC 1 rouge ; **M4** remplacer `state.horloge.aujourd_hui()` par `Utc::now().date_naive()` → rouge sous l'horloge arrêtée (preuve que le test lit l'horloge de l'état) ; **M5** `Europe/Zurich` remplacé par `Paris` : mutation **équivalente** (`horloge.rs`, l. 60-64), non jouée. Les mutations non jouées se disent.
- [ ] **T5 — Manuel et contrat** (« toute règle visible s'écrit au manuel ») : `docs/manual/fr/chapitres/utilisateur/facturation.tex` l. 953 (« sa date n'est pas future », `% R342`) devient : la date d'un rappel manuel n'est pas postérieure à **aujourd'hui, jour de Zurich** ; le jour même passe à toute heure, y compris entre minuit et 1 h (2 h en été), et un instant encore à venir dans la journée passe aussi ; le jour suivant est refusé. Une ligne par règle ; un `% R` neuf (le dernier du manuel au 2026-12-10 : R468). `docs/api-external.md` : sur la ligne de `POST /invoices/{id}/reminders/manual` (l. 1013, 1792) et au code `422 REMINDER_DATE_IN_FUTURE` (l. 120 le cite pour l'année) : « refusé quand le jour de Zurich de `sentAt` est postérieur au jour de Zurich du serveur » ; **Notes de version** (section ci-dessous). Les traductions DE, IT et EN des manuels viendront plus tard ; **PDF non commités**. Vérifier le manuel **PDF compris**, aplati avant de greper : `pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`.
- [ ] **T6 — Gate** : `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(dunning_reminders_e2e)'` et `binary(date_du_jour_garde)` (la garde compte les formes de date du jour ; `Utc::now()` n'est pas relevé, mais la ligne `.date()` de `JOUR_D_UN_INSTANT_ADMIS` cite `:267` en commentaire seulement), puis, hors de la story, gate complet et E2E complet à l'orchestrateur (voie rapide de la v0.26.1).
- [ ] **T7 — Recette** : aucun contrôle visible ne change ; **pas de capture** (le message de refus est inchangé).

## Version, migration, contrat de l'API

- **Migration : aucune.** `kesh_version_min_required` inchangé.
- **Contrat** : un seul comportement change (refus à l'instant → refus au jour de Zurich), en **assouplissement** ; code, statut, forme inchangés. **Question Q1 de l'epic** (annoncée ⚠️ et `b`, ou `c`) : à trancher par le Project Lead ; recommandation : `c`, annoncée aux notes.

## Modules (règle de splitting)

Un seul module de production : `kesh-api` (une route). Tests (`kesh-api`, E2E Playwright), manuel, `api-external.md` : hors compte. La règle de splitting n'est pas atteinte.

## Dev Notes

- **Le symétrique existe déjà** : `jour_suisse` / `state.horloge.aujourd_hui()` ; aucune fonction neuve.
- **Ne rien faire de plus** : le défaut voisin « le frontend envoie l'instant courant » n'est pas un défaut ; ne pas réécrire `reminderSentAtDateTime`.
- Les cas de bord que cette fiche écrit et ne code pas : **changement d'heure** (dernier dimanche de mars et d'octobre) : `jour_suisse` le tient (chrono-tz) ; heure en double d'octobre : cas rare qui ne fausse ni comptes ni données (règle du 2026-12-04), non testé.

## Notes de version

*Corrigé* : un rappel manuel daté d'aujourd'hui n'est plus refusé entre minuit et 1 h (2 h en été), heure suisse : Kesh compare désormais le jour de Zurich de la date au jour de Zurich du serveur. Un rappel daté plus tard dans la même journée est lui aussi accepté ; le jour suivant reste refusé (`REMINDER_DATE_IN_FUTURE`). *(refs #2042)*

## Dev Agent Record

### Agent Model Used

*(à remplir au développement)*

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche rédigée (Sonnet 5.5) ; statut `ready-for-dev` ; validation à lancer par l'orchestrateur (modèle différent de la passe précédente, première passe jamais ciblée).
