# Story 118-1 : une réponse perdue pendant l'envoi d'un rappel se dit inconnue (#2270)

Status: review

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

7. L'issue dit que « le serveur peut être allé au bout ». C'est vrai si la coupure ne lui parvient pas. **Si elle lui parvient, il abandonne le traitement** : les deux routes d'envoi ne détachent pas leur travail (aucun `tokio::spawn` dans le fichier), et le serveur HTTP abandonne une requête dont le client est parti (constat déjà écrit dans `crates/kesh-api/src/inbox_import.rs:300-301`, et raison de la tâche détachée de `crates/kesh-api/src/routes/email_test.rs:281-288`).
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

**La liste suffit donc à vérifier**, sans quitter la page : une facture qui l'a quittée, ou dont le « dernier le … » porte la date du jour (page `:437-441`), a reçu son rappel. **Sinon, on ne sait pas.** L'historique le confirme. Deux cas rares échappent à la règle : une facture réglée ou suspendue entre-temps quitte aussi la liste (elle n'est de toute façon plus à rappeler), et un autre rappel du même jour porte la même date.

### Les tests existants

Aucun test de la page ne fige l'ancien comportement sur une erreur d'envoi, seul ou en lot. Le seul refus joué est celui du rappel manuel (`reminders-fee-page.test.ts`). Rien n'est à réécrire.

### `isUnknownOutcome` et ses emplois

- Vrai pour `TIMEOUT`, `NETWORK_ERROR`, 502 et 504 (`shared/utils/unknown-outcome.ts:29-37`). Six fichiers de production l'emploient : envois MCP (`features/mcp-sends/mcp-sends-format.ts`), e-mail d'essai (`EmailTestSection.svelte`), sauvegarde automatique (`AutoBackupSection.svelte`), restauration (`AdminRestorePanel.svelte`), taux de TVA (`settings/vat-rates/+page.svelte`), décomptes de TVA (`VatFilingPanel.svelte`). Aucun ne concerne les rappels.
- `isSettlementOutcomeUnknown`, sa variante large, ajoute tout 5xx. Elle ne convient pas ici (décision D2).

## Décisions de conception

- **D1 — Une seule règle pour l'envoi seul et pour le lot.** Une issue inconnue ferme l'envoi, affiche un avis, relit la liste. Le lot est dans la story : #2270 porte sur l'envoi d'un rappel et sur le second e-mail, et c'est par le lot que l'effet est le pire.
- **D2 — Le prédicat est `!isApiError(err) || isUnknownOutcome(err)`** (précédents : `mcp-sends-format.ts:84`, `AutoBackupSection.svelte:242`). Pas la variante large : après l'envoi du message, le serveur ne rend que les deux codes 409 déjà traités. Un 503 de Kesh précède tout envoi. Un 500 `SMTP_SEND_FAILED` a déjà sa phrase (« le message a pu partir : vérifiez avant de renvoyer ») ; fermer la fenêtre ferait perdre le texte retouché pour un simple mot de passe SMTP faux.
- **D3 — Un avis dans la page, non un toast.** Un toast d'erreur s'efface au premier clic sur un bouton (`shared/utils/notify.ts`), donc avant la vérification. L'avis emploie le composant `Notice`, ton `erreur`, le seul qui existe sur `main`.
- **D4 — L'avis nomme les factures** (numéro, ou `#id`), car elles peuvent quitter la liste relue. Une seconde issue inconnue ajoute les siennes. L'état est indexé par l'identifiant de la facture.
- **D5 — On vérifie par la liste et par *Relire***, sans quitter la page (tranché à la passe 1). Pas de lien vers les factures. *Relire* reprend la clé existante `invoice-settle-unknown-reread`. Si la relecture échoue, *Réessayer* apparaît aussi et fait la même chose : admis.
- **D6 — L'avis reste jusqu'à ce qu'on quitte la page, ou qu'un geste réussi en retire les factures.** Un envoi réussi, seul ou dans un lot, retire la sienne. **Un rappel manuel enregistré aussi** : c'est ce que l'on fait quand le destinataire a bien reçu l'e-mail. Vidé, l'avis disparaît. Aucun autre geste ne le ferme.
- **D7 — Kesh ne bloque pas un nouvel envoi.** L'utilisateur, averti, peut renvoyer. Aucune clé d'idempotence, aucun code serveur.
- **D8 — La sélection du lot est vidée** : renvoyer demande de recocher.
- **D9 — Une réponse de lot vide est une issue inconnue.** Le client rend `undefined` quand le corps est coupé (`api-client.ts`, fin de `request`). Une ligne suffit : `if (!res)` rejoint la branche. L'envoi seul n'en a pas besoin : son 201 suffit à prouver l'envoi.
- **D10 — L'avis reste court** : l'essentiel à l'écran, le détail au manuel.

**Écart déclaré à la charte (ME4)** : un bandeau porte « une phrase » ; celui-ci en porte quatre. Il porte aussi le ton `erreur`, alors qu'« attention » conviendrait mieux : `Notice` n'a pas ce ton sur `main`. **`erreur` est donc provisoire** : la branche de la TVA ajoute `attention` (`role="status"`), et la v0.30.0 précède cette release. Le passage à `attention` se décide à la reprise de `main` après la v0.30.0. Rien à coder d'ici là.

## Critères d'acceptation

1. **AC1 — envoi seul, issue inconnue.** Pour `TIMEOUT`, `NETWORK_ERROR`, 502, 504 et une exception ordinaire : la fenêtre se ferme ; l'avis `reminders-outcome-unknown` nomme la facture ; `listReminders` est rappelée une fois ; ni toast de réussite, ni toast d'erreur ; `sendReminder` n'a été appelée qu'une fois.
2. **AC2 — l'avis précède la relecture.** Il est visible pendant qu'elle attend, et le reste si elle échoue, à côté de `reminders-load-error`.
3. **AC3 — envoi seul, refus certain : rien ne change.** 409 `REMINDER_AMOUNTS_CHANGED`, 500 `SMTP_SEND_FAILED`, 503 : fenêtre ouverte, message affiché, objet et texte retouchés conservés, aucun avis, aucune relecture. Les deux codes « envoyé mais » gardent leur toast, la fermeture et la relecture.
4. **AC4 — lot, issue inconnue.** Mêmes cinq cas, plus une réponse vide : l'avis nomme toutes les factures du lot ; la sélection est vide ; la liste est relue une fois ; ni compte-rendu, ni toast.
5. **AC5 — lot, refus certain : rien ne change.** 412 `SMTP_NOT_CONFIGURED`, 422, 429, 503 : toast, sélection conservée, aucun avis, aucune relecture.
6. **AC6 — *Relire*.** Le bouton relit la liste une fois et laisse l'avis.
7. **AC7 — cumul et retrait.** Deux issues inconnues, sur F-1 puis F-2 : l'avis nomme les deux. Un envoi seul réussi pour F-1 : il ne nomme plus que F-2. Un lot qui accepte F-2 : l'avis disparaît. Une facture d'un lot en échec y reste. Un rappel manuel enregistré pour une facture nommée l'en retire ; refusé, il l'y laisse.
8. **AC8 — textes.** Une seule clé neuve, `reminders-outcome-unknown`, dans les quatre catalogues ; le repli de la page est identique au texte français.
9. **AC9 — manuel.** La règle y est écrite (§ *Manuel*).
10. **AC10 — rien au serveur.** Le `git diff` ne contient aucun fichier `.rs`, aucune migration, aucun changement de `docs/api-external.md`.

## Textes (clé `reminders-outcome-unknown`)

- **fr-CH** : `Kesh n’a pas répondu : un rappel a peut-être été envoyé pour { $invoices }. Attendez deux minutes, puis cliquez sur « Relire ». Une facture qui a quitté la liste, ou dont le dernier rappel date d’aujourd’hui, a reçu son rappel. Sinon, il a pu partir quand même : demandez au destinataire avant de renvoyer.`
- **de-CH** : `Kesh hat nicht geantwortet: Möglicherweise wurde für { $invoices } eine Mahnung versandt. Warten Sie zwei Minuten und klicken Sie dann auf «Neu lesen». Ist eine Rechnung nicht mehr in der Liste oder trägt ihre letzte Mahnung das heutige Datum, wurde die Mahnung versandt. Andernfalls kann sie trotzdem versandt worden sein: Fragen Sie beim Empfänger nach, bevor Sie erneut senden.`
- **it-CH** : `Kesh non ha risposto: un sollecito potrebbe essere stato inviato per { $invoices }. Attendere due minuti, poi fare clic su «Rileggere». Se una fattura non è più nell’elenco, o se il suo ultimo sollecito porta la data di oggi, il sollecito è stato inviato. Altrimenti potrebbe essere partito comunque: chiedere al destinatario prima di inviare di nuovo.`
- **en-CH** : `Kesh did not answer: a reminder may have been sent for { $invoices }. Wait two minutes, then click “Read again”. If an invoice has left the list, or its last reminder is dated today, its reminder was sent. Otherwise it may still have been sent: ask the recipient before sending again.`

Le nom du bouton suit, dans chaque langue, la clé `invoice-settle-unknown-reread`. L'italien emploie l'infinitif, comme la clé voisine `invoice-settle-unknown-outcome` (aligné sur le catalogue à la remédiation de la P1).

## Tâches

- [x] **T0** — Relire à la tête de la branche les lignes citées ; tout écart se note au Dev Agent Record.
- [x] **T1 — Tests rouges d'abord** (commit séparé). Fichier neuf `reminders-outcome-unknown-page.test.ts`, à côté de la page ; patron et mocks de `reminders-page-load-error.test.ts`. Chaque test nomme sa mutation (tableau ci-dessous).
- [x] **T2 — Page.** État `unknownInvoices`, une table identifiant → numéro. Fonction commune : ajoute les factures, **puis** appelle `load()`. `confirmSend` : tester l'issue inconnue en premier, `sendOpen = false`, puis la fonction commune, facture capturée avant l'appel. `submitBatch` : factures lues dans `groups` avant l'appel ; une réponse vide rejoint la branche (D9) ; vider la sélection. Un envoi réussi retire sa facture, un lot retire ses seules `accepted`, un rappel manuel enregistré (`confirmManual`) la sienne. `components/ui/notice-inventory.test.ts` : l'entrée de la page passe de 1 à 2, avec un commentaire qui nomme la story (cet inventaire exige l'égalité). `Notice` au-dessus de la liste, **hors** de la chaîne `{#if loading}` ; *Relire* suit `occupe`, comme les autres boutons.
- [x] **T3 — Commentaires**, même commit. En-tête de la page. « L'e-mail n'est PAS parti » (`:279`) : faux si le serveur d'envoi a tardé, le corriger. Doc-comment d'`isUnknownOutcome` : dire pourquoi l'envoi d'un rappel emploie la règle étroite (D2) ; « Kesh n'émet ni l'un ni l'autre » est faux en général (502 des prestataires bancaires, `errors.rs`), le borner aux routes qui l'emploient.
- [x] **T4 — Catalogues** : la clé dans les quatre locales, à la suite de `reminders-send-success` ; `sitesTotal` d'`i18n-keys.test.ts` recompté depuis la source.
- [x] **T5 — E2E**, dans `frontend/tests/e2e/reminders.spec.ts` (deux tests, ci-dessous).
- [x] **T6 — Propagation** : `grep -rn "sendReminder\|sendReminderBatch" frontend/src` ; chaque appelant traité ou justifié.
- [x] **T7 — Manuel.**
- [x] **T8 — Recette visuelle.**
- [ ] **T9 — Gates** (le ciblé est vert ; le complet et l'E2E complet restent à lancer par l'orchestrateur) : ciblé pendant la boucle (`npm run check`, `lint-i18n-ownership`, vitest de la page, de `shared` et de `notice-inventory.test.ts`), `textes_coherents` (manuel et catalogues) ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test (Vitest) | Critère | Mutation qui le rougit |
|---|---|---|
| `envoi seul : <cas> ferme la fenêtre et nomme la facture` (cinq cas) | AC1 | M1 : branche retirée ; M2 : `status === 0` seul (502 et 504 rougissent) ; M3 : `!isApiError` retiré ; M4 : `sendOpen = false` retiré ; M5 : relecture retirée |
| `l'avis est visible avant la fin de la relecture, et après son échec` | AC2 | M6 : avis posé après `load()` ; M7 : avis placé dans la branche `{:else}` de la liste |
| `refus certain : la fenêtre reste, le texte retouché aussi` (409, 500, 503) | AC3 | M8 : `isSettlementOutcomeUnknown` à la place (500 et 503 rougissent) |
| `« envoyé mais non enregistré » garde son toast` (deux codes) | AC3 | M9 : ces codes confondus avec l'issue inconnue |
| `lot : <cas> nomme toutes les factures et vide la sélection` (cinq cas, et une réponse vide) | AC4 | M10 : branche du lot retirée ; M11 : sélection non vidée ; M12 : `if (!res)` retiré |
| `lot : un refus certain garde la sélection` (412, 422, 429, 503) | AC5 | M13 : toute erreur traitée en issue inconnue |
| `Relire relit une fois et garde l'avis` | AC6 | M14 : le clic efface l'avis |
| `deux issues inconnues se cumulent, un envoi réussi retire la sienne` | AC7 | M15 : remplacement au lieu du cumul ; M16 : retrait supprimé, à chacun des deux sites (envoi seul, lot) |
| `une facture du lot en échec reste dans l'avis` | AC7 | M17 : tout le lot retiré, au lieu de ses `accepted` |
| `un rappel manuel enregistré retire sa facture de l'avis, un refus l'y laisse` | AC7 | M18 : retrait supprimé dans `confirmManual` ; M19 : retrait fait avant la réponse |

Dix-neuf mutations. *Relire* inactif pendant une relecture n'a pas de test propre : c'est la garde commune de la page.

| Test (Playwright) | Ce qu'il prouve |
|---|---|
| `réponse perdue après un envoi réussi` : la requête va au serveur (`route.fetch()`), puis la réponse est coupée (`route.abort()`) | un seul e-mail capturé ; avis présent ; la facture a quitté la liste ; son historique montre le rappel |
| `504 avant le serveur` : `route.fulfill` | aucun e-mail ; avis présent ; la facture est toujours là et peut être renvoyée |

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`.

**1. Dire de quel serveur on parle.** Les puces voisines disent « serveur » pour celui qui envoie les e-mails. Trois corrections de mots :

- R1845 (`:1152`) : « Sans réponse du serveur **d'envoi** en 45 secondes, … » ;
- R1846 (`:1153`) : « … ou à la première attente de 45 secondes **du serveur d'envoi** » ;
- R1844 (`:848`, envoi d'une facture) : « Sans réponse du serveur **d'envoi** en 45 secondes, … ».

**2. La règle neuve**, § *Rappeler les débiteurs* (`sec:relances-user`), « Règles et limites », après R1846, avec les premiers marqueurs `R` libres. Trois puces :

> Si la réponse de Kesh n'arrive pas à votre navigateur (coupure du réseau, attente trop longue), Kesh ne peut pas vous dire si l'e-mail est parti. La fenêtre se ferme, un texte retouché est perdu, la sélection du lot est vidée. Un avis nomme les factures. Il s'affiche aussi quand rien n'est parti, par exemple hors ligne.

> Attendez alors deux minutes, puis cliquez sur \emph{Relire}. Une facture qui a quitté la liste, ou dont le dernier rappel date d'aujourd'hui, a reçu son rappel~; l'historique de sa fiche le confirme (\S\ref{sec:historique-rappels}). Une facture réglée ou suspendue entre-temps quitte aussi la liste, et un autre rappel du même jour porte la même date. Sinon, l'e-mail a pu partir quand même~: demandez au destinataire. S'il l'a reçu, enregistrez-le par \emph{Rappel manuel}~; sinon, renvoyez-le. Kesh n'empêche pas un second envoi.

> L'avis reste jusqu'à ce que vous quittiez la page. Une facture en sort quand un nouvel envoi réussit pour elle, ou quand vous enregistrez son rappel manuel~; l'avis disparaît avec la dernière.

La puce R344 (`:1166`, le double clic) reste exacte. Contrôle : PDF aplati, « Kesh ne peut pas vous dire si l'e-mail est parti ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-1/`), thème clair, base de démonstration jetable :

1. avis après un envoi seul, liste relue ;
2. avis après un lot de plusieurs factures (retour à la ligne des numéros) ;
3. avis et erreur de chargement ensemble ;
4. avis en allemand, le texte le plus long, dans une fenêtre étroite.

## Modules, version, notes de version

**Un module** : les rappels (page). `shared/utils` ne change que d'un commentaire. Release `c` pour cette story.

*Notes de version* : **Rappels** : quand la réponse du serveur se perd pendant un envoi, seul ou en lot, Kesh dit qu'il ne sait pas si l'e-mail est parti, nomme les factures et relit la liste. Auparavant, il l'annonçait en échec, ce qui invitait à renvoyer. Kesh avertit ; il n'empêche pas un second envoi.

## Ce qui reste possible (angles morts assumés)

- **Deux onglets, ou deux personnes**, peuvent envoyer le même rappel. Le serveur l'admet.
- **Un e-mail peut être parti sans trace** (prémisse 8). L'avis le dit ; il ne le répare pas.
- **Quitter ou recharger la page** pendant l'envoi : aucun avis.
- **Un envoi averti reste un envoi** : qui ne vérifie pas peut relancer deux fois.
- **Hors ligne, ou Kesh arrêté**, l'avis s'affiche alors que rien n'est parti, et le texte retouché est perdu : le navigateur ne distingue pas. Accepté : c'est la conséquence de la réponse à Q1. Le manuel le dit.
- **Un proxy qui rend un autre statut** que 502 ou 504 (520 et suivants, par exemple) est lu comme un refus certain.

## Réponses du Project Lead (2026-12-26)

- **Q1 — Fermer la fenêtre, ou la figer ? Fermer : accord explicite.** Après une réponse perdue, la fenêtre se ferme, la liste se relit et l'avis nomme les factures (D1, D4). Un texte retouché est perdu ; le manuel le dit. L'échéance du serveur d'envoi (500 `SMTP_SEND_FAILED`) garde, elle, la fenêtre ouverte (D2).
- **Q2 — Le lot est-il dans la story ? Oui : périmètre annoncé, sans objection.** L'orchestrateur lui a présenté l'envoi groupé comme inclus ; il y reste (D1). Ce n'est pas une réponse expresse à la question.

Aucune question ouverte.

## Défauts voisins, hors périmètre

Non traités ici. Issues ouvertes par l'orchestrateur le 2026-12-26.

1. [#2271](https://github.com/guycorbaz/kesh/issues/2271). **Envoi d'une facture par e-mail** (`invoices/[id]/+page.svelte:1215-1281`) : même défaut. `TIMEOUT` et `NETWORK_ERROR` tombent dans le cas par défaut, fenêtre ouverte et envoi actif.
2. [#2274](https://github.com/guycorbaz/kesh/issues/2274). **Rappel manuel** (`confirmManual`, page `:297-324`) : une réponse perdue laisse la fenêtre ouverte ; un second clic enregistre un second rappel du même niveau. Aucun e-mail, et les frais ne se cumulent pas (le dernier du niveau fait foi). L'historique est faux d'une ligne.
3. [#2273](https://github.com/guycorbaz/kesh/issues/2273). **Envois non détachés au serveur** (prémisses 7 et 8), pour les rappels et les factures. Le remède serveur existe déjà pour l'e-mail d'essai.
4. [#2275](https://github.com/guycorbaz/kesh/issues/2275). **Compte-rendu du lot** : une attente de 45 s dépassée s'y lit « Échec de l'envoi e-mail », sans dire que le message a pu partir, et le manuel (R1846) ne le dit que pour l'envoi seul.
5. [#2272](https://github.com/guycorbaz/kesh/issues/2272). **Le lot n'applique pas le délai du niveau** (prémisse 2) : par l'API ou par deux onglets, une facture peut recevoir deux niveaux de suite.

## Dev Agent Record / File List / Change Log

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Q1 et Q2 passées en réponses datées. Aucun critère ne change.
- **2026-12-26 — Passe 1 (Fable 5.2, complète, sur `a6a96d030`) : 0/0/2/9, remédiée.** M1 : on vérifie par la liste et *Relire*, sans quitter la page (D5, texte réécrit). M2 : « la réponse de Kesh » et « serveur d'envoi », R1844 comprise. L1 à L9 traités : L1, *Relire* gardé ; L2, D6 ; L3, écart déclaré ; L4, D9 ; L5 et L6, notes et manuel ; L7, T3 ; L8, références et 412 ; L9, cinquième voisin. Aucun finding réfuté. Mutations : 17 → 16 (trois retirées, deux ajoutées pour D6 et D9). Passe 2 à lancer.
- **2026-12-26 — Passe 2 (Opus 5.6, complète, contexte frais, sur `3816d5c6e`) : 0/0/0/8, corrigés en un lot.** L1 : manuel, et le rappel manuel enregistré retire la facture de l'avis (D6, AC7, M18, M19). L2 : `notice-inventory.test.ts` (T2, T9). L3 : M16 précisée, M17. L4 et L5 : manuel. L6 : numéros d'issues. L7 : allemand. L8 : ton `erreur` provisoire. Aucun finding réfuté. Mutations : 16 → 19.
- **2026-12-26 — Validation terminée, `ready-for-dev`.** Deux passes, Fable 5.2 puis Opus 5.6. Tendance (CRITICAL/HIGH/MEDIUM/LOW) : 0/0/2/9 → 0/0/0/8. Aucun reclassement. Le dernier lot est contrôlé au `grep`, sans passe de plus ; le retrait par le rappel manuel, seul point de comportement de ce lot, se relit à la revue de code.

### Dev Agent Record (2026-12-26, Opus 5.6)

**Étape 0.** Chaque prémisse a été relue à `e7a3a985e` (dont `main` `d739ad788`) : toutes tiennent, lignes comprises. Lu notamment : page `:180-181` (`catch … notifyError`, sélection gardée), `:264` (`if (isApiError(err))`, exception muette), `:278-282` (fenêtre laissée ouverte) ; `api-client.ts:352` (`isIdempotentMethod`) et `:530-541` (rejeu unique après 401) ; serveur `:567-571` (réémission admise), `:629-632` (envoi, puis enregistrement), `:1342-1355` (lot au prochain niveau, sans délai), aucun `tokio::spawn`.

**Fait.** T1 à T8. Le tri des erreurs vit dans la page (`sendOutcomeUnknown`), avec deux gestes communs : `reportUnknownOutcome` (nomme, puis relit) et `clearUnknownOutcome` (retire).

**T6, propagation.** `sendReminder` et `sendReminderBatch` n'ont qu'un appelant chacun, la page ; les autres occurrences sont la définition, la réexportation et un commentaire de délai.

**Écarts à la fiche.**

1. **Italien** : infinitifs (« Attendere », « fare clic », « chiedere ») au lieu de la forme « Lei » du texte d'abord proposé, comme la clé voisine `invoice-settle-unknown-outcome` (« Verificare … »). La fiche demandait cette relecture.
2. **M12 survit : mutation équivalente.** Sans `if (!res)`, lire `res.accepted` sur une réponse vide lève une exception, qui n'est pas une `ApiError` et prend la même branche : même avis, une seule relecture. La ligne reste, pour ne pas dépendre d'un accident. Le test de la réponse vide rougit bien sans la story, et par M11 sur son propre site.
3. **M11 jouée aux deux sites** où la sélection se vide (échec, réponse vide).
4. **Recette 4, « fenêtre étroite »** : la mise en page de Kesh garde une largeur minimale ; à 420 px, l'écran défile et l'avis ne se resserre pas.

**Mutations** (21 jouées pour les dix-neuf de la fiche : M11 et M16 à deux sites chacune) : 20 rouges, 1 survivante équivalente (M12). Fichiers restaurés, `git diff` contrôlé.

**Ce qui a tourné.** Rouge : Vitest de la page, 16 rouges sur 25 avant le code, les 9 verts étant AC3 et AC5. Vert : Vitest de `invoices/reminders`, `features/reminders`, `lib/shared` et `components/ui` ; `npm run check` (0 erreur) ; `lint-i18n-ownership` ; `textes_coherents` 81/81 ; `npm run build` ; `reminders.spec.ts` 11/11 sur une base et des ports propres à la story.

**Ce qui n'a pas tourné.** Ni le gate complet, ni l'E2E complet. Les PDF des manuels ne sont pas régénérés dans la branche.

**À relever à la revue.** Dans l'avis d'un lot, un numéro de facture peut se couper à son trait d'union en fin de ligne. (Corrigé à la remédiation de la P1, L1.)

**Captures** (hors du dépôt, `kesh-gate-logs/s118-1/`, page `avant-apres.html`) : avant (envoi seul, lot), avis après un envoi seul, après un lot, avec l'erreur de chargement, en allemand.

**Fichiers.** `frontend/src/routes/(app)/invoices/reminders/+page.svelte`, `reminders-outcome-unknown-page.test.ts` (neuf), `frontend/src/lib/shared/utils/unknown-outcome.ts` (commentaire), `frontend/src/lib/components/ui/notice-inventory.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` 5838 → 5840), `frontend/tests/e2e/reminders.spec.ts`, les quatre `messages.ftl`, `docs/manual/fr/chapitres/utilisateur/facturation.tex` (R1844 à R1846 précisées, R1985 à R1987 neuves).

- **2026-12-26 — Développement terminé, `review`** (Opus 5.6). Gate ciblé vert ; gate complet et E2E complet à lancer.
- **2026-12-26 — Revue de code P1 (Fable 5.2, complète, contexte frais, sur `7e779ddc1`, avec la 118-2) : 0/0/0/5, remédiée en un lot, commité sur la branche de la 118-2** (Opus 5.6). L1 : chaque numéro de l'avis est insécable par `whitespace-nowrap`, sans changer un caractère, donc sa copie reste juste. L3 : 401 `UNAUTHENTICATED` et 500 ordinaire joués parmi les refus certains, seul et en lot. L5 : texte italien de la fiche aligné. L2 laissé : la condition `!isApiError(err) || isUnknownOutcome(err)` est écrite dans trois modules ; la réunir toucherait les envois MCP et la sauvegarde automatique, hors de la story. L4 noté, rien à faire : l'avis n'est vu qu'à 1280 px, largeur minimale de Kesh. Aucun finding réfuté. Passe ciblée à lancer.
- **2026-12-26 — Revue de code P2 (Sonnet 5.6, ciblée, sur `19aaa5c56`) : aucun finding sur la 118-1. Revue terminée**, deux passes, tendance 0/0/0/5 → 0. Restent le gate complet et l'E2E complet, joués sur la branche de la 118-2.
