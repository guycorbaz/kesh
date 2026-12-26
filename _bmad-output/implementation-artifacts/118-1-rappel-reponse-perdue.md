# Story 118-1 : une réponse perdue pendant l'envoi d'un rappel se dit inconnue (#2270)

Status: drafted

*Epic 118, story 118-1 ; issue [#2270](https://github.com/guycorbaz/kesh/issues/2270) (`bug`, **P2**, v0.31.0). **Sans migration, sans changement de l'API, sans code serveur.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`. Tout est établi par lecture ; rien n'a été rejoué.*

## Story

En tant que Comptable qui envoie des rappels,
je veux que Kesh me dise quand il ne sait pas si un e-mail est parti,
afin de vérifier avant de renvoyer, et de ne pas relancer deux fois un client.

## Prémisses vérifiées au code

Abréviations : **page** = `frontend/src/routes/(app)/invoices/reminders/+page.svelte` ; **serveur** = `crates/kesh-api/src/routes/invoice_email.rs`.

### Le défaut

1. **Envoi seul** (`confirmSend`, page `:235-287`). Seuls `REMINDER_SENT_BUT_INVOICE_GONE` et `REMINDER_SENT_BUT_NOT_RECORDED` valent « e-mail parti ». Toute autre erreur laisse la fenêtre ouverte, bouton d'envoi actif (`:278-282`). `TIMEOUT` et `NETWORK_ERROR` en font partie. **Prémisse exacte.** Une exception qui n'est pas une `ApiError` ne dit rien du tout (`:264`).
2. **Envoi par lot** (`submitBatch`, page `:174-188`). **Même défaut, et plus grave.** L'erreur s'affiche, la sélection reste cochée, la liste n'est pas relue. Un second clic renvoie le lot. Or le serveur calcule alors le **prochain** niveau sans contrôler le délai (serveur `:1342-1355`). Une facture déjà rappelée au niveau 1 reçoit donc aussitôt le niveau 2.
3. **La garde des montants ne protège pas.** L'issue dit qu'un rappel sans frais n'a pas ce garde-fou. **Un rappel avec frais ne l'a pas non plus.** Les frais attendus sont ceux « tels qu'ils seront après l'envoi », le niveau visé étant exclu puis rajouté (`unpaid_fees_if_sent`, `crates/kesh-db/src/repositories/invoice_reminders.rs:217-234`). Ils sont identiques avant et après le premier envoi. `REMINDER_AMOUNTS_CHANGED` ne vient que d'un règlement ou d'un changement de frais entre-temps.
4. **La réémission au même niveau est admise** (serveur `:567-571` : seul un niveau supérieur au prochain est refusé). Exact.

### Ce que le client rejoue seul

5. Le rejeu exponentiel ne vise que `GET` et `HEAD` (`frontend/src/lib/shared/utils/api-client.ts:352, 443-445`). Un `POST` n'est jamais rejoué après une coupure, un délai ou un 503.
6. **Une exception, sans danger** : après un 401, la requête repart une fois avec la session renouvelée, `POST` compris (`:530-541`). Le 401 est rendu avant tout envoi.

### Les délais

| Étape | Durée | Source |
|---|---|---|
| Attente du client, envoi seul | 90 s | `EMAIL_SEND_TIMEOUT_MS` |
| Attente du client, lot | 120 s | `EMAIL_SEND_BATCH_TIMEOUT_MS` |
| Échéance du serveur, un e-mail | 45 s | `ECHEANCE_ENVOI_COMPLET`, `mail/echeance.rs` |
| Budget du serveur, lot | 60 s, plus un dernier envoi de 45 s | `ECHEANCE_LOT` |

Le client attend plus longtemps que le serveur. Une réponse perdue vient donc surtout d'une coupure du réseau ou d'un proxy plus impatient (502, 504). **Après une coupure rapide, le serveur peut encore envoyer pendant près de deux minutes** : relire aussitôt ne prouve rien.

### Ce que le serveur fait quand le client part

7. L'issue dit que « le serveur peut être allé au bout ». C'est vrai si la coupure ne lui parvient pas. **Si elle lui parvient, il abandonne le traitement** : les deux routes d'envoi ne détachent pas leur travail (aucun `tokio::spawn` dans le fichier), et le serveur HTTP abandonne une requête dont le client est parti (constat déjà écrit dans `inbox_import.rs:300-303`, et raison de la tâche détachée de `routes/email_test.rs:285-288`).
8. **Un e-mail peut donc partir sans aucune trace** : ni rappel enregistré, ni ligne d'audit. Cela arrive si l'abandon tombe entre l'acceptation du message (`:629`) et l'enregistrement (`:632` et suivantes).

### Ce que l'écran montre ensuite

La liste se relit par `list_reminder_candidates` (`dunning_eligibility.rs`). Après une issue inconnue :

| Ce qui s'est passé | Liste relue | Historique de la facture |
|---|---|---|
| Rappel envoyé et enregistré, délai du niveau suivant non échu | la facture **a disparu** | le rappel du jour y figure |
| Idem, délai suivant de 0 jour | la facture reste, au niveau suivant | le rappel du jour y figure |
| Idem, dernier niveau | la facture reste, *Dernier niveau atteint* | le rappel du jour y figure |
| Rien n'est parti | la facture reste, au même niveau | rien |
| E-mail parti, traitement abandonné avant l'enregistrement | la facture reste, au même niveau | **rien** |
| Envoi encore en cours | la facture reste, au même niveau | rien, pour l'instant |

**Présent à l'historique : l'e-mail est parti. Absent : on ne sait pas.** Le texte de l'avis doit dire les deux.

### `isUnknownOutcome` et ses emplois

- Vrai pour `TIMEOUT`, `NETWORK_ERROR`, 502 et 504 (`shared/utils/unknown-outcome.ts:29-37`). Six fichiers de production l'emploient : envois MCP (`mcp-sends-format.ts`), e-mail d'essai (`EmailTestSection.svelte`), sauvegarde automatique (`AutoBackupSection.svelte`), restauration (`AdminRestorePanel.svelte`), taux de TVA (`settings/vat-rates/+page.svelte`), décomptes de TVA (`VatFilingPanel.svelte`). Aucun ne concerne les rappels.
- `isSettlementOutcomeUnknown`, sa variante large, ajoute tout 5xx. Elle ne convient pas ici (décision D2).

## Décisions de conception

- **D1 — Une seule règle pour l'envoi seul et pour le lot.** Une issue inconnue ferme l'envoi, affiche un avis, relit la liste. Le lot est dans la story : #2270 porte sur l'envoi d'un rappel et sur le second e-mail, et c'est par le lot que l'effet est le pire.
- **D2 — Le prédicat est `!isApiError(err) || isUnknownOutcome(err)`** (précédents : `mcp-sends-format.ts:84`, `AutoBackupSection.svelte:242`). Pas la variante large : après l'envoi du message, le serveur ne rend que les deux codes 409 déjà traités. Un 503 de Kesh précède tout envoi. Un 500 `SMTP_SEND_FAILED` a déjà sa phrase (« le message a pu partir : vérifiez avant de renvoyer ») ; fermer la fenêtre ferait perdre le texte retouché pour un simple mot de passe SMTP faux.
- **D3 — Un avis dans la page, non un toast.** Un toast d'erreur s'efface au premier clic sur un bouton (`shared/utils/notify.ts`), donc avant la vérification. L'avis emploie le composant `Notice`, ton `erreur`, le seul qui existe.
- **D4 — L'avis nomme les factures** (numéro, ou `#id`), car elles peuvent disparaître de la liste relue. Une seconde issue inconnue ajoute les siennes, sans doublon.
- **D5 — L'avis porte *Relire*** (clé existante `invoice-settle-unknown-reread`), puisqu'une relecture immédiate ne suffit pas. Il reste jusqu'à ce qu'on quitte la page.
- **D6 — Kesh ne bloque pas un nouvel envoi.** L'utilisateur, averti, peut renvoyer. Aucune clé d'idempotence, aucun code serveur.
- **D7 — La sélection du lot est vidée** : renvoyer demande de recocher.

## Critères d'acceptation

1. **AC1 — envoi seul, issue inconnue.** Pour `TIMEOUT`, `NETWORK_ERROR`, 502, 504 et une exception ordinaire : la fenêtre se ferme ; l'avis `reminders-outcome-unknown` nomme la facture ; `listReminders` est rappelée une fois ; ni toast de réussite, ni toast d'erreur ; `sendReminder` n'a été appelée qu'une fois.
2. **AC2 — l'avis précède la relecture.** Il est visible pendant qu'elle attend, et le reste si elle échoue, à côté de `reminders-load-error`.
3. **AC3 — envoi seul, refus certain : rien ne change.** 409 `REMINDER_AMOUNTS_CHANGED`, 500 `SMTP_SEND_FAILED`, 503 : fenêtre ouverte, message affiché, objet et texte retouchés conservés, aucun avis, aucune relecture. Les deux codes « envoyé mais » gardent leur toast, la fermeture et la relecture.
4. **AC4 — lot, issue inconnue.** Mêmes cinq cas : l'avis nomme toutes les factures du lot ; la sélection est vide ; la liste est relue une fois ; ni compte-rendu, ni toast.
5. **AC5 — lot, refus certain : rien ne change.** 422, 429, 503 : toast, sélection conservée, aucun avis, aucune relecture.
6. **AC6 — *Relire*.** Le bouton relit la liste une fois et laisse l'avis. Il est inactif tant que la page est occupée.
7. **AC7 — cumul.** Deux issues inconnues sur F-1 puis F-2, puis F-1 de nouveau : l'avis nomme F-1 et F-2, chacune une fois.
8. **AC8 — textes.** Une seule clé neuve, `reminders-outcome-unknown`, dans les quatre catalogues ; le repli de la page est identique au texte français.
9. **AC9 — manuel.** La règle y est écrite (§ *Manuel*).
10. **AC10 — rien au serveur.** Le `git diff` ne contient aucun fichier `.rs`, aucune migration, aucun changement de `docs/api-external.md`.

## Textes (clé `reminders-outcome-unknown`)

- **fr-CH** : `La réponse du serveur n’est pas arrivée. Un rappel a peut-être été envoyé pour : { $invoices }. Attendez deux minutes, puis ouvrez la facture : un rappel d’aujourd’hui à son historique est bien parti. S’il n’y figure pas, il a pu partir quand même : demandez au destinataire avant de renvoyer.`
- **de-CH** : `Die Antwort des Servers ist ausgeblieben. Möglicherweise wurde eine Mahnung versandt für: { $invoices }. Warten Sie zwei Minuten und öffnen Sie dann die Rechnung: Eine Mahnung von heute im Mahnungsverlauf ist versandt worden. Fehlt sie dort, kann sie trotzdem versandt worden sein: Fragen Sie beim Empfänger nach, bevor Sie erneut senden.`
- **it-CH** : `La risposta del server non è arrivata. Un sollecito potrebbe essere stato inviato per: { $invoices }. Attenda due minuti, poi apra la fattura: un sollecito di oggi nella cronologia è stato inviato. Se non compare, potrebbe essere partito comunque: chieda al destinatario prima di inviare di nuovo.`
- **en-CH** : `The server’s answer did not arrive. A reminder may have been sent for: { $invoices }. Wait two minutes, then open the invoice: a reminder dated today in its history was sent. If it is not there, it may still have been sent: ask the recipient before sending again.`

L'italien se relit contre le registre du catalogue (il mêle « tu » et formes impersonnelles).

## Tâches

- [ ] **T0** — Relire à la tête de la branche les lignes citées ; tout écart se note au Dev Agent Record.
- [ ] **T1 — Tests rouges d'abord** (commit séparé). Fichier neuf `reminders-outcome-unknown-page.test.ts`, à côté de la page ; patron et mocks de `reminders-page-load-error.test.ts`. Chaque test nomme sa mutation (tableau ci-dessous).
- [ ] **T2 — Page.** État `unknownInvoices: string[]`. Fonction commune : ajoute les numéros sans doublon, **puis** appelle `load()`. `confirmSend` : tester l'issue inconnue en premier, `sendOpen = false`, puis la fonction commune, facture capturée avant l'appel. `submitBatch` : numéros lus dans `groups` avant l'appel ; dans l'issue inconnue, vider la sélection. `Notice` au-dessus de la liste, **hors** de la chaîne `{#if loading}`.
- [ ] **T3 — Commentaires.** En-tête de la page ; doc-comment d'`isUnknownOutcome` : il renvoie à la variante large pour « une écriture qu'un rejeu doublerait » ; ajouter pourquoi l'envoi d'un rappel emploie la règle étroite (D2).
- [ ] **T4 — Catalogues** : la clé dans les quatre locales, à la suite de `reminders-send-success` ; `sitesTotal` d'`i18n-keys.test.ts` recompté depuis la source.
- [ ] **T5 — E2E**, dans `frontend/tests/e2e/reminders.spec.ts` (deux tests, ci-dessous).
- [ ] **T6 — Propagation** : `grep -rn "sendReminder\|sendReminderBatch" frontend/src` ; chaque appelant traité ou justifié.
- [ ] **T7 — Manuel.**
- [ ] **T8 — Recette visuelle.**
- [ ] **T9 — Gates** : ciblé pendant la boucle (`npm run check`, `lint-i18n-ownership`, vitest de la page et de `shared`), `textes_coherents` (manuel et catalogues) ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test (Vitest) | Critère | Mutation qui le rougit |
|---|---|---|
| `envoi seul : <cas> ferme la fenêtre et nomme la facture` (cinq cas) | AC1 | M1 : branche retirée ; M2 : `status === 0` seul (502 et 504 rougissent) ; M3 : `!isApiError` retiré ; M4 : `sendOpen = false` retiré ; M5 : relecture retirée |
| `l'avis est visible avant la fin de la relecture, et après son échec` | AC2 | M6 : avis posé après `load()` ; M7 : avis placé dans la branche `{:else}` de la liste |
| `refus certain : la fenêtre reste, le texte retouché aussi` (409, 500, 503) | AC3 | M8 : `isSettlementOutcomeUnknown` à la place (500 et 503 rougissent) |
| `« envoyé mais non enregistré » garde son toast` (deux codes) | AC3 | M9 : ces codes confondus avec l'issue inconnue |
| `lot : <cas> nomme toutes les factures et vide la sélection` (cinq cas) | AC4 | M10 : branche du lot retirée ; M11 : sélection non vidée ; M12 : numéros lus après le vidage |
| `lot : un refus certain garde la sélection` (422, 429, 503) | AC5 | M13 : toute erreur traitée en issue inconnue |
| `Relire relit une fois et garde l'avis` | AC6 | M14 : le clic efface l'avis ; M15 : `disabled={occupe}` retiré |
| `deux issues inconnues se cumulent sans doublon` | AC7 | M16 : remplacement au lieu du cumul ; M17 : doublons gardés |

| Test (Playwright) | Ce qu'il prouve |
|---|---|
| `réponse perdue après un envoi réussi` : la requête va au serveur (`route.fetch()`), puis la réponse est coupée (`route.abort()`) | un seul e-mail capturé ; avis présent ; la facture a quitté la liste ; son historique montre le rappel |
| `504 avant le serveur` : `route.fulfill` | aucun e-mail ; avis présent ; la facture est toujours là et peut être renvoyée |

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § *Rappeler les débiteurs* (`sec:relances-user`), « Règles et limites », **après la puce R1845** (`:1152`), avec le premier marqueur `R` libre :

> Si la réponse du serveur n'arrive pas (coupure du réseau, attente trop longue), Kesh ne sait pas si l'e-mail est parti. Il ferme l'envoi, vide la sélection du lot, relit la liste et nomme les factures concernées. Un texte retouché est perdu. Attendez deux minutes, puis ouvrez la facture~: un rappel d'aujourd'hui à son historique (\S\ref{sec:historique-rappels}) est parti. S'il n'y figure pas, l'e-mail a pu partir quand même~: demandez au destinataire avant de renvoyer. Kesh n'empêche pas un second envoi.

La puce R344 (`:1166`, le double clic) reste exacte. Contrôle : PDF aplati, « Kesh ne sait pas si l'e-mail est parti ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-1/`), thème clair, base de démonstration jetable :

1. avis après un envoi seul, liste relue ;
2. avis après un lot de plusieurs factures (retour à la ligne des numéros) ;
3. avis et erreur de chargement ensemble ;
4. avis en allemand, le texte le plus long, dans une fenêtre étroite.

## Modules, version, notes de version

**Un module** : les rappels (page). `shared/utils` ne change que d'un commentaire. Release `c` pour cette story.

*Notes de version* : **Rappels** : quand la réponse du serveur se perd pendant un envoi, seul ou en lot, Kesh dit qu'il ne sait pas si l'e-mail est parti, nomme les factures et relit la liste. Auparavant, il l'annonçait en échec, et un second clic pouvait envoyer un deuxième rappel.

## Ce qui reste possible (angles morts assumés)

- **Deux onglets, ou deux personnes**, peuvent envoyer le même rappel. Le serveur l'admet.
- **Un e-mail peut être parti sans trace** (prémisse 8). L'avis le dit ; il ne le répare pas.
- **Quitter ou recharger la page** pendant l'envoi : aucun avis.
- **Un envoi averti reste un envoi** : qui ne vérifie pas peut relancer deux fois.
- **Hors ligne avant l'envoi**, l'avis s'affiche aussi, alors que rien n'est parti : le navigateur ne distingue pas.
- **Une réponse de lot reçue mais coupée au milieu** est lue comme vide (`api-client.ts`, fin de `request`) : liste relue, sélection vidée, ni compte-rendu ni avis.
- **Un proxy qui rend un autre statut** que 502 ou 504 (520 et suivants, par exemple) est lu comme un refus certain.

## Réponses du Project Lead (2026-12-26)

- **Q1 — Fermer la fenêtre, ou la figer ? Fermer : accord explicite.** Après une réponse perdue, la fenêtre se ferme, la liste se relit et l'avis nomme les factures (D1, D4). Un texte retouché est perdu ; le manuel le dit.
- **Q2 — Le lot est-il dans la story ? Oui : périmètre annoncé, sans objection.** L'orchestrateur lui a présenté l'envoi groupé comme inclus ; il y reste (D1). Ce n'est pas une réponse expresse à la question.

Aucune question ouverte.

## Défauts voisins, hors périmètre

À signaler, non traités ici ; doublons cherchés par mots du titre seulement.

1. **Envoi d'une facture par e-mail** (`invoices/[id]/+page.svelte:1215-1281`) : même défaut. `TIMEOUT` et `NETWORK_ERROR` tombent dans le cas par défaut, fenêtre ouverte et envoi actif.
2. **Rappel manuel** (`confirmManual`, page `:297-324`) : une réponse perdue laisse la fenêtre ouverte ; un second clic enregistre un second rappel du même niveau. Aucun e-mail, et les frais ne se cumulent pas (le dernier du niveau fait foi). L'historique est faux d'une ligne.
3. **Envois non détachés au serveur** (prémisses 7 et 8), pour les rappels et les factures. Le remède serveur existe déjà pour l'e-mail d'essai.
4. **Compte-rendu du lot** : une attente de 45 s dépassée s'y lit « Échec de l'envoi e-mail », sans dire que le message a pu partir, et le manuel (R1846) ne le dit que pour l'envoi seul.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Q1 et Q2 passées en réponses datées. Aucun critère ne change.
