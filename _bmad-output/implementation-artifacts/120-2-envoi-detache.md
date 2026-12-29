# Story 120-2 : un envoi d'e-mail et son enregistrement vont au bout, même si le client est parti (#2273)

Status: done

*Fiche rédigée le 2026-12-28 (Opus 5.6), équivalent de `bmad-create-story` sans interaction, code lu à `35b3704f0` (branche `epic/120-bugs`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-120-bugs-vague-2.md`. Rien n'a été compilé ni exécuté à la rédaction : aucun test n'a été vu rouge. Release visée : v0.32.0 (provisoire). Sans migration, sans changement d'API, sans texte d'écran neuf.*

## Story

En tant qu'utilisateur qui envoie une facture ou un rappel,
je veux que Kesh finisse et enregistre l'envoi même si je ferme la page ou perds le réseau,
afin que la fiche dise la vérité et que mon client ne reçoive pas deux fois le même message.

## Comment lire cette fiche

Chemins : `IE` = `crates/kesh-api/src/routes/invoice_email.rs` ; `T` = `crates/kesh-api/tests/invoice_send_email_e2e.rs`.

**Prémisse relue : retenue.** Quand un client coupe sa connexion, le serveur abandonne la tâche du gestionnaire au point d'attente où elle se trouve. Les trois gestionnaires d'envoi font tout dans cette tâche :

| Gestionnaire | Envoi SMTP | Enregistrement |
|---|---|---|
| `send_invoice_email` (`IE:810`) | `:899` | `invoices::mark_emailed` `:905` |
| `send_reminder` (`IE:510`) | `:626` | `record_reminder_email`, après `:626` |
| `send_reminder_batch` (`IE:1190`), par `send_one_batch_reminder` (`:1312`) | `:1513` | juste après, facture par facture |

Un client qui part après la remise du message au serveur SMTP et avant l'enregistrement laisse un e-mail parti, sans date d'envoi, sans rappel et sans trace d'audit. L'utilisateur, ne voyant rien, renvoie. Pour un lot, les factures suivantes ne sont pas tentées, et ce comportement reste (D2).

**Le précédent existe** : l'e-mail d'essai fait son transport et son audit dans un `tokio::spawn` attendu (`email_test.rs:288`), avec son test, `ac14_un_client_parti_n_empeche_ni_l_essai_ni_son_audit` (`email_test_e2e.rs:1414`). La réinitialisation du mot de passe est déjà détachée : rien à y faire.

## Décisions de conception

- **D1 — Facture seule et rappel seul : tout le geste est détaché, en bloc.** Une requête reçue est menée à son terme, contrôles et gel du PDF compris.
- **D2 — Lot : chaque facture est détachée à son tour, pour son envoi et son enregistrement seulement.** La boucle reste dans la requête. Si le client part, la facture en cours d'envoi va au bout et s'enregistre ; les suivantes ne partent pas, comme aujourd'hui. *Motif : une boucle détachée continuerait sans témoin, et un lot relancé entre-temps enverrait deux fois tout le reste.*
- **D3 — Le gestionnaire attend la tâche.** Tant que le client est là, réponses, codes et délais sont inchangés.
- **D4 — Une erreur sans destinataire se journalise.** L'erreur d'un envoi seul n'est journalisée qu'en devenant une réponse HTTP. Si le client est parti, elle disparaîtrait : la tâche l'écrit elle-même.
- **D5 — Une panique garde son effet d'aujourd'hui** : la connexion se coupe, et l'écran affiche l'avis « envoi incertain ». La rendre en `500` serait une régression : la page des rappels tient un `500` ordinaire pour un refus certain, laisse la fenêtre ouverte (`sendOutcomeUnknown`, `reminders/+page.svelte:191`) et invite à renvoyer un message peut-être parti.
- **D6 — Pas de file d'envoi.** Elle relève de #1815, prévue pour une version ultérieure. Rien ici ne la prépare : ni table, ni reprise, ni état d'envoi.

## Critères d'acceptation

1. **Facture.** Le client coupe après la remise du message et avant la réponse du serveur SMTP : la facture porte ensuite sa date d'envoi et son destinataire, et **exactement une** ligne d'audit `invoice.emailed`, avec le bon auteur.
2. **Rappel seul.** Même coupure : un rappel enregistré, une ligne d'audit.
3. **Lot.** Coupure pendant l'envoi de la deuxième facture d'un lot de trois : la première et la deuxième ont chacune **un** rappel et **une** ligne d'audit ; la troisième n'est ni envoyée ni enregistrée, et ne consomme pas de quota.
4. **Client présent** : mêmes réponses qu'aujourd'hui, succès et refus. Les tests existants de `T` restent verts sans modification.
5. **Échec après le départ du client** : rien n'est marqué envoyé si le serveur SMTP refuse, et une ligne `error` au journal du serveur nomme le geste et l'erreur. **Accepté (revue P1, L2)** : un refus métier (`429`, facture déjà payée) y paraît aussi en `error` quand le client est parti, et l'échec SMTP d'un lot s'écrit alors deux fois. Les distinguer demanderait de classer toutes les erreurs de l'API, pour des lignes rares.
6. **Panique de la tâche** : une ligne `error` au journal nomme le geste, que le client soit présent ou parti. Client présent, la panique est relancée dans le gestionnaire (D5). Le serveur continue de servir.
7. **Délais inchangés** : 45 s par envoi, 60 s par lot. Un dépassement arrête encore le lot (`timeout` rendu par la tâche).
8. **Audit** : l'auteur et la clé d'API sont ceux de la requête, y compris pour un appel par clé.
9. **Manuel et guide de l'API** disent la règle et sa limite à l'arrêt du serveur.

## Correctif

**Un helper**, dans un petit module public de `kesh-api` (par exemple `src/tache_detachee.rs`) :

```rust
/// Mène `geste` à son terme même si l'appelant est abandonné (client parti).
pub async fn mener_a_terme<T, E, F>(nom: &'static str, geste: F) -> Result<T, E>
where
    T: Send + 'static,
    E: std::fmt::Display + Send + 'static,
    F: Future<Output = Result<T, E>> + Send + 'static,
```

- Une tâche de surveillance lance `geste` dans une tâche interne, l'attend, puis envoie l'issue à l'appelant par un `oneshot`.
- Si le récepteur est parti et que l'issue est une erreur : `tracing::error!(geste = nom, error = …)`. Le helper n'ajoute ni destinataire ni objet.
- Panique (`JoinError`) : `tracing::error!` dans tous les cas, puis l'appelant, s'il est là, la relance par `std::panic::resume_unwind`.
- Le profil de compilation ne pose pas `panic = "abort"` : une panique reste confinée à sa tâche.

**`send_invoice_email` et `send_reminder`** gardent leur nom et leur signature (`lib.rs` et `audit_route_registry.rs:862-864` ne changent pas). Leur corps passe dans une fonction privée à arguments possédés (`AppState`, `CurrentUser`, identifiant, requête), et le gestionnaire devient un appel à `mener_a_terme`.

**`send_one_batch_reminder`** : seule sa fin change, de l'envoi SMTP (`IE:1513`) au retour. Elle devient un bloc `async move` passé à `mener_a_terme`, qui prend `email`, `to`, `subject`, `body`, le niveau et ses frais, `company.id`, et des clones de `state` et de `current_user`. `ReglesDuLot<'_>` et `company`, empruntés, n'y entrent pas : aucune durée de vie à changer. `BatchItemError` reçoit un `Display` (son code). Ne mettre **aucun point d'attente** entre le jeton de quota (`check_and_record`) et le lancement de la tâche : un jeton consommé correspond alors toujours à un envoi mené au bout.

`send_reminder_batch` ne change pas : la boucle, `accepted`, `failed` et `ArretDuLot` restent dans la requête, et disparaissent avec elle si le client part.

**L'essai d'e-mail** (`email_test.rs:288`) n'est pas réécrit sur le helper : il marche, et sa panique est traitée. Le lui faire adopter est permis si le diff reste de quelques lignes.

### Les points à ne pas manquer

- **Contexte d'audit.** `CurrentUser` est cloné et passé par valeur. Aucune variable locale de tâche ni portée de trace n'est à propager dans ce code.
- **Double clic et verrous.** Le verrou bref (`FOR UPDATE`) est commité avant l'envoi : la tâche n'en tient aucun. Le quota ne change pas.
- **Lot : relecture avant chaque envoi.** Chaque facture relit sous verrou son état, son niveau et son délai (`IE:1335-1401`). Un lot relancé après une coupure refuse donc les factures déjà enregistrées (`REMINDER_NOT_DUE_YET`), celle qui était en vol comprise dès son enregistrement, et envoie les autres.
- **Arrêt du serveur.** Client présent : l'arrêt attend la requête, 8 s au plus (`arret.rs`, `DELAI_ARRET`). Client parti : la tâche n'est **pas** attendue, voir l'angle mort 1.

## Tests

**L'abandon se teste d'abord, et doit être vu rouge avant le correctif.** Trois tests dans `T`, un par gestionnaire, plus celui de l'échec.

Montage, avec les outils existants :

1. Faux serveur SMTP dont la réponse au message tarde :
   ```rust
   FauxServeurSmtp::demarrer(vec![Script {
       data_fin: Reponse::Apres(Duration::from_millis(1500),
           Box::new(Reponse::ligne("250 2.0.0 Queued"))),
       ..Script::default()
   }])
   ```
   Un seul script suffit pour le lot : le faux serveur rejoue le dernier aux connexions suivantes.
2. `smtp_mailer_de_test(serveur.port(), Echeances { … })` (`T:2887`) et `spawn_app_avec_mailer` (`T:96`). Données : `seed_sendable` (`T:331`) pour la facture, `seed_dunning` (`T:1355`) pour le rappel, `seed_lot_de_trois` (`T:2915`) pour le lot, **suivi d'`echues_il_y_a_30_jours`** (`T:321`) : sans elle, les trois factures sont refusées en `REMINDER_NOT_DUE_YET` et rien ne part.
3. Lancer la requête `reqwest` dans un `tokio::spawn` **du test**.
4. **Attendre que `serveur.donnees()` compte un message, deux pour le lot** (sondage borné) : le message est remis, la réponse ne l'est pas. Ne pas reprendre le délai fixe de 400 ms d'`ac14` : le rendu du PDF peut le dépasser, et le test couperait avant l'envoi.
5. `abort()` sur la tâche du test, puis **attendre son `JoinHandle`** : la requête est alors lâchée, `reqwest` ferme la connexion, le serveur abandonne le gestionnaire.
6. Vérifier que la facture en vol n'est pas **encore** enregistrée. Ce contrôle dit que la réponse SMTP tardait ; il ne prouve pas la coupure. La seule preuve du montage est le rouge de T1.
7. Relire la base jusqu'à 10 s : `fetch_emailed` et `count_audit_emailed` (`T:348`, `:358`) pour la facture, `reminder_count` (`T:1371`) pour les rappels. **Ne pas** employer `last_reminder_audit` (`T:3181`) : elle panique sans ligne et ne compte pas. Écrire une petite aide qui rend toutes les lignes d'audit d'une action pour une facture, avec `user_id` et `actor_api_key_id` : elle prouve à la fois « exactement une » et le bon auteur (AC 1 à 3, 8).
8. Contrôler enfin les messages reçus : un, un, deux. Pour le lot, laisser passer deux secondes de plus après l'enregistrement de la deuxième facture avant de compter : la troisième aurait eu le temps de partir. Vérifier aussi qu'elle n'a ni rappel ni audit.

*Rouge attendu avant le correctif* : message reçu, mais aucune date d'envoi, aucun rappel, aucun audit ; pour le lot, deux messages mais un seul rappel. Si le test est vert avant le correctif, la coupure n'a pas atteint le serveur : corriger le montage, ne pas conclure.

**Échec après la coupure (AC-5), rouge avant le correctif** : `CaptureTrace::installer()` (`tests/common/capture_trace.rs`), faux serveur qui répond `550` après 1,5 s, `send_invoice_email` ou `send_reminder`, coupure comme ci-dessus. **Attendre** (sondage borné) un même évènement portant `ERROR`, le nom du geste et l'échec SMTP ; seulement ensuite, vérifier que rien n'est marqué. Contrôler l'absence aussitôt après la coupure passerait à vide. La capture vaut pour le fil du test : `#[sqlx::test]` n'en a qu'un, où tournent aussi le serveur et ses tâches.

**Autres tests**
- **Lot relancé** après la coupure du test du lot : la première et la deuxième facture sont refusées en `REMINDER_NOT_DUE_YET`, la troisième part. Un rappel par facture au total. **Quota de 5** : les deux envois du premier lot prennent deux jetons, il en reste trois, juste assez pour le second lot de trois ; si la troisième facture avait consommé le sien, ce lot rendrait `429` (AC-3, « ne consomme pas de quota »).
- **Appel par clé d'API, coupé** : l'audit porte la clé (AC-8). Clé créée par `common::audit_traces::create_key_via_http` (portée d'écriture ; exemple : `payment_batches_telechargement_e2e.rs:693`).
- **Le helper**, dans `T` et non dans `src/`, pour disposer de `CaptureTrace` : succès ; erreur ; récepteur parti (le geste va au bout, prouvé par un drapeau) ; panique, récepteur présent (relancée, ligne `ERROR`) ; panique, récepteur parti (ligne `ERROR`).

**Mutations** : `geste.await` à la place de la tâche (les trois tests d'abandon rougissent) ; retirer le `tracing::error!` de l'erreur sans destinataire (l'AC-5 rougit) ; détacher toute la boucle du lot (la troisième facture part, le test du lot rougit).

## Manuel et guide de l'API

- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, envoi d'une facture (vers `:998-1001`) : « Fermer la page ou perdre le réseau n'interrompt pas un envoi que Kesh a reçu : il va à son terme et s'enregistre. Attendez deux minutes et relisez la fiche avant de renvoyer. »
- Même fichier, rappels (vers `:1349-1354`) : un renvoi à cette règle pour l'envoi seul ; pour un lot, « Si vous fermez ou rechargez l'onglet pendant un lot, le rappel en cours d'envoi part et s'enregistre, les suivants ne partent pas. Si le réseau se coupe, le lot peut s'arrêter ou continuer. Dans les deux cas, attendez deux minutes, relisez la liste, puis relancez un lot pour le reste. Passer à un autre écran de Kesh n'arrête pas le lot. » La phrase actuelle (`% R2083`, ne pas relancer un lot sur les mêmes factures tant que le premier n'est pas terminé) reste.
- **Garder** le conseil actuel (attendre deux minutes, *Relire*, demander au destinataire si rien ne paraît) : il reste juste quand la requête n'est jamais arrivée, quand le serveur d'envoi n'a pas répondu, ou quand Kesh s'est arrêté.
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex:8` (*Arrêt de Kesh*) : ne pas arrêter Kesh pendant un envoi d'e-mails. Un envoi dont l'utilisateur a quitté la page n'est pas attendu : pendant toute sa durée (45 secondes au plus), l'arrêt peut l'interrompre, ou laisser partir le message sans l'enregistrer.
- `docs/api-external.md:5508` (`SMTP_SEND_FAILED`) : une requête d'envoi reçue va à son terme si le client coupe ; attendre deux minutes et relire la facture avant de recommencer. `:2283` (lot) : si le client coupe, la facture en cours d'envoi va à son terme, les suivantes ne sont pas tentées, et le compte rendu est perdu ; une panne de réseau que Kesh ne voit pas n'arrête pas le lot. Les deux passages portent la réserve « sauf si Kesh s'arrête entre-temps ».
- Chaque règle neuve porte un marqueur `% R###` tiré du plus grand du manuel plus un. Les PDF ne se commitent pas dans l'epic.

## Recoupements

- **118-1, 118-7, 118-8** (avis « envoi incertain », refus d'un rappel pas encore dû) : inchangés. Cette story rend leur relecture plus souvent concluante.
- **Epic 80 (loyers, v0.33.0)** change dans `IE` la construction de `PdfContext`. Conflit de texte probable, sans conflit d'intention.
- **#1815 (file d'envoi)** remplacera ce mécanisme. Rien n'en est anticipé.

Modules : `kesh-api` seul, plus le manuel et le guide.

## Tâches

- [x] **T0** Étape 0 : revérifier les lignes citées.
- [x] **T1** Les trois tests d'abandon et celui de l'échec, **vus rouges** ; sorties citées au Dev Agent Record. (AC 1 à 3, 5)
- [x] **T2** Le helper et ses tests. (AC 5, 6)
- [x] **T3** Les deux envois seuls, puis la fin de `send_one_batch_reminder`. (AC 1 à 4, 7, 8)
- [x] **T4** Lot relancé, clé d'API, mutations. (AC 3, 8)
- [x] **T5** Manuel et guide de l'API. (AC 9)
- [ ] **T6** Gate ciblé `binary(invoice_send_email_e2e)` et `binary(email_test_e2e)`, puis gate complet. *(Ciblé : vert. Reste le gate complet et l'E2E, sur la tête finale de la 0.32.0.)*

## Notes de version

*Corrigé*
- L'envoi d'une facture ou d'un rappel va à son terme et s'enregistre même si vous fermez la page ou perdez le réseau ; auparavant, l'e-mail pouvait partir sans que Kesh le note. Dans un lot, le rappel en cours d'envoi s'enregistre de même. Si vous fermez ou rechargez l'onglet, les suivants ne partent pas ; si le réseau se coupe, le lot peut s'arrêter ou continuer. Relisez la liste avant de relancer (#2273).

## Angles morts assumés

- Un envoi détaché encore en vol au moment d'une restauration complète : fenêtre de quelques secondes, préexistante (une requête ouverte faisait de même). Constaté à la revue d'intégration de la 0.32.0, non codé.

1. **Arrêt du serveur, client parti.** La tâche n'est pas attendue : le pool se ferme et Kesh sort. La fenêtre est toute la durée de l'envoi, 45 s au plus : l'e-mail peut être interrompu, ou partir sans trace. Ce n'est pas une régression : aujourd'hui, la coupure seule suffit à perdre l'enregistrement. Écrit au manuel d'administration. L'attendre demanderait un suivi des tâches dans l'état de l'application et dans tous les montages de test ; #1815 réglera le fond.
2. **Échéance de 45 s dépassée** : le message a pu partir, rien n'est enregistré. Inchangé, déjà au manuel.
3. **Second envoi pendant le premier.** Renvoyer aussitôt après être parti, avant l'enregistrement du premier envoi, peut doubler **un** message : celui de la facture en vol. C'était déjà possible après la remise du message, ou avec deux onglets. S'y ajoute le court moment qui la précède (préparation d'un envoi seul, connexion au serveur d'envoi), où la coupure annulait l'envoi. Le reste d'un lot dont la connexion s'est fermée n'est jamais doublé (D2) ; deux lots lancés de front, eux, le doublent toujours, comme aujourd'hui (R2083). Le manuel dit d'attendre et de relire d'abord.
4. **Coupure avant que la requête ne soit entièrement reçue** : rien ne part, rien n'est enregistré. Correct.
5. **Import d'installation** lancé pendant qu'un envoi orphelin court : l'envoi peut encore écrire dans la base remplacée. Il y faut un import dans la minute qui suit la coupure ; non codé.
6. **Réseau coupé sans fermeture de la connexion** (Wi-Fi perdu, veille), ou proxy inverse qui garde la sienne quand le navigateur ferme : le serveur ne voit rien, la boucle du lot continue et les rappels suivants partent, chacun enregistré. Un lot relancé ensuite les refuse (`REMINDER_NOT_DUE_YET`). Écrit au manuel.

## Relevé hors périmètre

`send_invoice_email` : si `mark_emailed` échoue après l'envoi pour une autre raison que la disparition de la facture (panne de base), l'erreur est rendue **sans** la trace d'audit de secours que les rappels écrivent dans le même cas (`best_effort_reminder_audit`). Défaut voisin, distinct de #2273 : à vérifier contre les issues existantes, puis à ouvrir s'il est neuf.

## Questions au Project Lead

Aucune.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction (Opus 5.6). Prémisse confirmée à la lecture du code ; aucun test exécuté. |
| 2026-12-28 | Validation, passe 1 (complète) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 5 LOW, tous remédiés. M1 : le lot ne détache plus sa boucle, mais chaque facture à son tour (décision de l'orchestrateur). M2 : l'AC-5 se prouve par la ligne de journal. Trouvé en remédiant : une panique rendue en `500` aurait fait croire à un refus certain sur la page des rappels ; elle garde son effet d'aujourd'hui (D5). |
| 2026-12-28 | Validation, passe 2 (complète) : 0 au-dessus de LOW, 4 LOW. Étape 0 du développement (Opus 5.6) : les quatre relus au code et reportés ici. L1 : factures échues au montage du lot. L2 : une aide qui compte les lignes d'audit et dit l'auteur. L3 : quota de 5 au lot relancé. L4 : « fermer ou recharger l'onglet », et non « la page » ; passer à un autre écran n'arrête pas le lot (`submitBatch` n'annule rien) ; angle mort 3 précisé. |
| 2026-12-28 | Revue de code, passe 1 (complète, Opus 5.6) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW. M1 : « les suivants ne partent pas » ne vaut que pour l'onglet fermé ou rechargé ; réseau coupé, le lot peut continuer (manuel, guide, notes, angle mort 6). L1 : le marquage échoué d'une facture partie s'écrit au journal avec `invoice_id`. L2 : accepté, écrit à l'AC-5. L3 : réserve de l'arrêt au guide de l'API. L4 : marqueurs R2282 à R2284, libres sur toutes les branches locales. |
| 2026-12-28 | Revue de code, passe 2 (ciblée sur la remédiation, Sonnet 5.6) : 0 au-dessus de LOW, 2 LOW de texte, corrigés (angle mort 3, parenthèse au guide) ; le proxy inverse rejoint l'angle mort 6. Boucle terminée : MEDIUM ou plus par passe, 1 puis 0. |
| 2026-12-28 | Développement terminé, statut `review`. Tests d'abandon vus rouges puis verts, dix répétitions, quatre mutations rouges. Restent le gate complet et l'E2E sur la tête finale de la 0.32.0. |

## Dev Agent Record

### Agent Model Used

Opus 5.6 (développement et remédiations) ; revues de code : passe 1 Opus 5.6, passe 2 Sonnet 5.6.

### Debug Log References

Tout a tourné en un seul lot sur le serveur d'exécution, à `2eb7b9635`, base neuve. Aucun fichier de code ne change après ce commit.

**Rouge, avant le correctif** (`544e28653`, tests seuls) : 5 joués, 5 rouges. Dans les quatre premiers, le message est remis (la sonde passe) et l'enregistrement manque.

| Test | Rouge |
|---|---|
| facture, client parti | `une ligne d'audit : []`, 0 au lieu de 1 |
| facture par clé d'API, client parti | `une ligne d'audit : []`, 0 au lieu de 1 |
| rappel seul, client parti | `une ligne d'audit : []`, 0 au lieu de 1 |
| lot, client parti à la deuxième | `la facture en vol : []`, 0 au lieu de 1 |
| échec SMTP, client parti | aucun évènement `ERROR` ne nomme le geste |

**Vert** : 1364 tests joués, 1364 verts, 7 ignorés : `kesh-api --lib` 1131, `invoice_send_email_e2e` 78 (dont 10 neufs), `email_test_e2e` 17, `textes_coherents` 87, `mcp_matrice_manuel` 2, `configuration_transmise` 35, `audit_route_registry` 14.

**Répétitions** : les 10 tests neufs, dix fois de suite, 10 verts à chaque fois.

**Mutations**, chacune compilée puis défaite (arbre contrôlé propre) :

| Mutation | Rouges sur 10 | Ce qui rougit |
|---|---|---|
| M1, le geste attendu sur place, sans tâche | 9 | les quatre abandons, l'échec, la panique, trois tests du helper |
| M2, pas de trace de l'erreur sans destinataire | 2 | l'échec SMTP (AC-5) et le helper |
| M3, toute la boucle du lot détachée | 1 | le lot : trois messages au lieu de deux, `la troisième n'est pas partie` |
| M4, pas de trace de la panique | 3 | la panique (AC-6) et deux tests du helper |

**Contrôles** : `fmt`, `clippy --workspace --all-targets -D warnings`, `kesh-db` `le_manuel…` (1) et `cancellation_dating_today_lexical` (2) verts. Frontend, dont aucun fichier ne change : `check`, `lint-i18n-ownership`, `build` et Vitest (694 fichiers, 12 587 tests) verts.

### Completion Notes List

- Les deux envois seuls sont détachés en bloc ; dans un lot, chaque facture l'est à son tour, de l'envoi à l'enregistrement. L'e-mail d'essai garde son code.
- Le test de la panique va au-delà de la fiche : il prouve, sur les trois routes, que la connexion se ferme sans réponse (D5) et que le serveur continue.
- **Non prouvé par un test** : la trace du marquage échoué d'une facture partie (L1 de la revue P1) ; l'arrêt du serveur pendant un envoi (angle mort 1) ; le réseau coupé sans fermeture de la connexion et le proxy inverse (angle mort 6) ; l'absence de point d'attente entre le jeton de quota et la tâche, tenue par un commentaire et par la lecture (le quota de 5 du lot relancé prouve seulement que la troisième facture n'a rien consommé).
- **Pas encore joués** : gate complet et E2E, sur la tête finale de la 0.32.0. Aucune capture : aucun écran ne change.

### File List

- `crates/kesh-api/src/tache_detachee.rs` (neuf), `crates/kesh-api/src/lib.rs`
- `crates/kesh-api/src/routes/invoice_email.rs`
- `crates/kesh-api/tests/invoice_send_email_e2e.rs`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex`
- `docs/api-external.md`
