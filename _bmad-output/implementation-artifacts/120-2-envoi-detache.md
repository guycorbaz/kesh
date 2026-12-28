# Story 120-2 : un envoi d'e-mail et son enregistrement vont au bout, même si le client est parti (#2273)

Status: draft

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

Un client qui part après la remise du message au serveur SMTP et avant l'enregistrement laisse un e-mail parti, sans date d'envoi, sans rappel et sans trace d'audit. L'utilisateur, ne voyant rien, renvoie. Pour un lot, les factures suivantes ne sont pas tentées.

**Le précédent existe** : l'e-mail d'essai fait son transport et son audit dans un `tokio::spawn` attendu (`email_test.rs:288`), avec son test, `ac14_un_client_parti_n_empeche_ni_l_essai_ni_son_audit` (`email_test_e2e.rs:1414`). La réinitialisation du mot de passe est déjà détachée : rien à y faire.

## Décisions de conception

- **D1 — Tout le geste est détaché, en bloc.** Une requête reçue est menée à son terme, contrôles et gel du PDF compris. Ne détacher que « SMTP et enregistrement » obligerait à découper trois fonctions et à y transporter une dizaine de valeurs, sans rien gagner.
- **D2 — Le gestionnaire attend la tâche.** Tant que le client est là, réponses, codes et délais sont inchangés.
- **D3 — Une erreur sans destinataire se journalise.** Aujourd'hui une erreur n'est journalisée qu'en devenant une réponse HTTP. Si le client est parti, elle disparaîtrait : la tâche l'écrit elle-même.
- **D4 — Pas de file d'envoi.** Elle relève de #1815, prévue pour une version ultérieure. Rien ici ne la prépare : ni table, ni reprise, ni état d'envoi.

## Critères d'acceptation

1. **Facture.** Le client coupe après la remise du message et avant la réponse du serveur SMTP : la facture porte ensuite sa date d'envoi et son destinataire, et **exactement une** ligne d'audit `invoice.emailed`, avec le bon auteur.
2. **Rappel seul.** Même coupure : un rappel enregistré, une ligne d'audit.
3. **Lot.** Coupure pendant le premier envoi d'un lot de trois : les trois rappels partent et sont enregistrés, une fois chacun.
4. **Client présent** : mêmes réponses qu'aujourd'hui, succès et refus. Les tests existants de `T` restent verts sans modification.
5. **Échec après le départ du client** : rien n'est marqué envoyé si le serveur SMTP refuse, et une ligne `error` au journal du serveur nomme le geste et l'erreur.
6. **Panique de la tâche** : client présent, `500` au format JSON ordinaire (`AppError::Internal`) ; dans tous les cas, une ligne `error` au journal. Jamais une connexion muette, jamais un serveur arrêté.
7. **Délais inchangés** : 45 s par envoi et 60 s par lot bornent la tâche détachée comme aujourd'hui.
8. **Audit** : l'auteur et la clé d'API sont ceux de la requête, y compris pour un appel par clé.
9. **Manuel et guide de l'API** disent la règle et sa limite à l'arrêt du serveur.

## Correctif

**Un helper**, dans un petit module de `kesh-api` (par exemple `src/tache_detachee.rs`) :

```rust
/// Mène `geste` à son terme même si l'appelant est abandonné (client parti).
pub async fn mener_a_terme<T, F>(nom: &'static str, geste: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: Future<Output = Result<T, AppError>> + Send + 'static,
```

- Il crée un `tokio::sync::oneshot`, lance une tâche qui attend `geste` et envoie l'issue, puis attend le récepteur.
- L'envoi échoue si le récepteur est parti : si l'issue rendue est une erreur, `tracing::error!(geste = nom, error = …)`. Ne journaliser ni le destinataire ni l'objet.
- La panique : garder le `JoinHandle` dans une tâche de surveillance, ou lancer le geste dans une tâche interne que la première attend. Le `JoinError` se journalise **même si le client est parti** (AC-6) ; le récepteur, lâché, rend `AppError::Internal`.
- Le profil de compilation ne pose pas `panic = "abort"` : une panique reste confinée à sa tâche.

**Les trois gestionnaires** gardent leur nom et leur signature (`lib.rs` et `audit_route_registry.rs:862-864` ne changent pas). Le corps de chacun passe dans une fonction privée à arguments possédés (`AppState`, `CurrentUser`, identifiant, requête), et le gestionnaire devient un appel à `mener_a_terme`. Toute valeur tenue à travers un point d'attente doit être `Send` ; le compilateur le dira.

**L'essai d'e-mail** (`email_test.rs:288`) n'est pas réécrit sur le helper : il marche, et sa panique est traitée. Le lui faire adopter est permis si le diff reste de quelques lignes.

### Les points à ne pas manquer

- **Contexte d'audit.** `CurrentUser` est cloné et passé par valeur. Aucune variable locale de tâche ni portée de trace n'est à propager dans ce code.
- **Double clic et verrous.** Le verrou bref pris avant l'envoi et le quota ne changent pas. Le quota est consommé même si le client part, comme aujourd'hui.
- **Lot.** Un seul détachement, pour toute la boucle. Chaque rappel est enregistré après son envoi : une panique au milieu ne perd que le compte rendu et les factures suivantes. Un second lot lancé trop tôt est refusé facture par facture (`REMINDER_NOT_DUE_YET`) dès que le rappel est enregistré.
- **Arrêt du serveur.** Client présent : l'arrêt attend la requête, 8 s au plus (`arret.rs`, `DELAI_ARRET`), comme aujourd'hui. Client parti : la tâche n'est **pas** attendue, voir l'angle mort 1.

## Tests

**L'abandon se teste d'abord, et doit être vu rouge avant le correctif.** Trois tests dans `T`, un par gestionnaire.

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
2. `smtp_mailer_de_test(serveur.port(), Echeances { … })` (`T:2887`) et `spawn_app_avec_mailer` (`T:96`). Données : `seed_sendable` (`T:331`) pour la facture, `seed_dunning` (`T:1355`) pour le rappel, `seed_lot_de_trois` (`T:2915`) pour le lot.
3. Lancer la requête `reqwest` dans un `tokio::spawn` **du test**.
4. **Attendre que `serveur.donnees()` compte un message** (sondage borné) : le message est remis, la réponse ne l'est pas. Ne pas reprendre le délai fixe de 400 ms d'`ac14` : le rendu du PDF peut le dépasser, et le test couperait avant l'envoi.
5. `abort()` sur la tâche du test : `reqwest` ferme la connexion, le serveur abandonne le gestionnaire.
6. Vérifier que rien n'est **encore** enregistré : sans ce contrôle, un enregistrement antérieur à la coupure rendrait le test vert à vide.
7. Relire la base jusqu'à 10 s : `fetch_emailed` et `count_audit_emailed` (`T:348`, `:358`) pour la facture, `reminder_count` (`T:1371`) et `last_reminder_audit` (`T:3181`) pour les rappels.
8. Contrôler enfin le nombre de messages reçus : un, un, trois.

*Rouge attendu avant le correctif* : message reçu, mais aucune date d'envoi, aucun rappel, aucun audit ; pour le lot, un seul message. Si le test est vert avant le correctif, la coupure n'a pas atteint le serveur : corriger le montage, ne pas conclure.

**Autres tests**
- Coupure, puis réponse SMTP `550` : rien n'est marqué (AC-5).
- Appel par clé d'API, coupé : l'audit porte la clé (AC-8).
- Unitaires du helper : succès, erreur, geste qui panique (`Err(Internal)`), récepteur parti (le geste va au bout, prouvé par un drapeau), récepteur parti et geste qui panique. Le contrôle de la ligne de journal se fait si le dépôt a déjà un capteur de traces ; sinon, le dire au Dev Agent Record.
- Mutation : remplacer `mener_a_terme` par un simple `geste.await` ; les trois tests d'abandon doivent rougir.

## Manuel et guide de l'API

- `docs/manual/fr/chapitres/utilisateur/facturation.tex`, règles de l'envoi d'une facture (vers `:998-1001`) : « Fermer la page ou perdre le réseau n'interrompt pas un envoi que Kesh a reçu : il va à son terme et s'enregistre. Relisez la fiche avant de renvoyer. » Les rappels (vers `:1353-1354`) y renvoient et ajoutent qu'un lot continue de même jusqu'à sa dernière facture ou sa limite de 60 secondes.
- **Garder** le conseil actuel (attendre deux minutes, *Relire*, demander au destinataire si rien ne paraît) : il reste juste quand la requête n'est jamais arrivée, quand le serveur d'envoi n'a pas répondu, ou quand Kesh s'est arrêté.
- `docs/manual/fr/chapitres/administration/mise-a-jour-de-kesh.tex:8` (*Arrêt de Kesh*) : ne pas arrêter Kesh pendant un envoi d'e-mails. Un envoi dont l'utilisateur a quitté la page n'est pas attendu : le message peut être parti sans être enregistré.
- `docs/api-external.md:5508` (`SMTP_SEND_FAILED`) et `:2283` (lot) : une requête reçue va à son terme si le client coupe ; relire la facture avant de recommencer.
- Chaque règle neuve porte un marqueur `% R###` tiré du plus grand du manuel plus un. Les PDF ne se commitent pas dans l'epic.

## Recoupements

- **118-1, 118-7, 118-8** (avis « envoi incertain », refus d'un rappel pas encore dû) : inchangés. Cette story rend leur relecture plus souvent concluante.
- **Epic 80 (loyers, v0.33.0)** change dans `IE` la construction de `PdfContext`. Conflit de texte probable, sans conflit d'intention.
- **#1815 (file d'envoi)** remplacera ce mécanisme. Rien n'en est anticipé.

Modules : `kesh-api` seul, plus le manuel et le guide.

## Tâches

- [ ] **T0** Étape 0 : revérifier les lignes citées.
- [ ] **T1** Les trois tests d'abandon, **vus rouges** ; sorties citées au Dev Agent Record. (AC 1 à 3)
- [ ] **T2** Le helper et ses tests unitaires. (AC 5, 6)
- [ ] **T3** Les trois gestionnaires. (AC 1 à 4, 7, 8)
- [ ] **T4** Tests d'échec et de clé d'API ; mutation. (AC 5, 8)
- [ ] **T5** Manuel et guide de l'API. (AC 9)
- [ ] **T6** Gate ciblé `binary(invoice_send_email_e2e)` et `binary(email_test_e2e)`, puis gate complet.

## Notes de version

*Corrigé*
- L'envoi d'une facture, d'un rappel ou d'un lot de rappels va à son terme et s'enregistre même si vous fermez la page ou perdez le réseau. Auparavant, l'e-mail pouvait partir sans que Kesh le note, et un lot s'interrompait (#2273).

## Angles morts assumés

1. **Arrêt du serveur, client parti.** La tâche n'est pas attendue : si l'arrêt tombe entre la remise du message et l'enregistrement, l'e-mail part sans trace. Fenêtre courte et rare ; écrite au manuel d'administration. L'attendre demanderait un suivi des tâches dans l'état de l'application et dans tous les montages de test ; #1815 réglera le fond.
2. **Échéance de 45 s dépassée** : le message a pu partir, rien n'est enregistré. Inchangé, déjà au manuel.
3. **Second envoi pendant le premier.** Un utilisateur qui part puis renvoie aussitôt, avant que le premier envoi ne soit enregistré, envoie deux messages. C'était déjà possible avec deux onglets. Le manuel dit de relire d'abord.
4. **Coupure avant que la requête ne soit entièrement reçue** : rien ne part, rien n'est enregistré. Correct.

## Relevé hors périmètre

`send_invoice_email` : si `mark_emailed` échoue après l'envoi pour une autre raison que la disparition de la facture (panne de base), l'erreur est rendue **sans** la trace d'audit de secours que les rappels écrivent dans le même cas (`best_effort_reminder_audit`). Défaut voisin, distinct de #2273 : à vérifier contre les issues existantes, puis à ouvrir s'il est neuf.

## Questions au Project Lead

Aucune.

## Change Log

| Date | Entrée |
|---|---|
| 2026-12-28 | Rédaction (Opus 5.6). Prémisse confirmée à la lecture du code ; aucun test exécuté. |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
