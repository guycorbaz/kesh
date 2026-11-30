# Story 71-1a : Échéance de l'envoi SMTP de bout en bout, côté serveur et côté écran (#1784)

Status: drafted

<!-- Fille de `71-1-correction.md` (découpée le 2026-11-30 : règle de splitting, six modules ; signal déclaré au Project Lead). Épic : `planning-artifacts/epic-71-corrections-0204.md`. Clé `sprint-status.yaml` : `71-1a-delai-smtp`. Les Validations P1 et P2 de la mère (H1, M2, L4) sont remédiées ici ; leur texte intégral reste dans la fiche mère. -->

## Story

En tant que **personne qui envoie une facture ou un rappel par e-mail**,
je veux **qu'un serveur SMTP qui se tait ne bloque pas l'envoi sans fin, et que l'écran n'annonce un échec qu'une fois le serveur d'accord**,
afin de **savoir si ma facture est partie**.

- Issue : [#1784](https://github.com/guycorbaz/kesh/issues/1784) (**P2**). **Aucune migration, aucun changement de contrat de l'API** (la réponse reste `500 SMTP_SEND_FAILED`, `errors.rs:3434`), **aucune règle comptable**.
- Modules touchés : **trois** (`kesh-api`, frontend `features/invoices`, frontend `features/reminders`) ; la documentation (`docs/manual/fr`) ne compte pas.
- Prémisse au code (`main` `0865ab9f7`) : `smtp.rs:243-246` (`send_password_reset`) et `:254-257` (`send_email`) appellent `self.transport.send(…).await` **sans** `avec_echeance` ; lettre 0.11.23 ne borne que la connexion de la socket (`async_net.rs:171-172`). La 66-1a a posé l'outil : `mail/echeance.rs:48-62` (`avec_echeance`), `SmtpFailure::echeance_de_kesh` (`echec.rs:136`) ; elle n'enveloppe que `send_test_email` (`smtp.rs:266-292`). Tous les envois métier passent par le trait `Mailer` : `routes/invoice_email.rs:612` (rappel), `:854` (facture), `:1379` (lot) ; `routes/auth.rs:1204` (mot de passe oublié) : **un seul site à corriger, dans `SmtpMailer`**.

## Décisions

- **D1 — une échéance de bout en bout, `ECHEANCE_ENVOI_COMPLET = 45 s`, posée dans `SmtpMailer`.** `avec_echeance` enveloppe `self.transport.send(…)` dans `send_email` **et** `send_password_reset` (un assistant privé commun `envoyer_sous_echeance`, DRY) : connexion, TLS, `AUTH`, `MAIL`, `RCPT`, `DATA` et sa réponse finale, **une seule échéance**. Constante dans `mail/echeance.rs`, à côté de `ECHEANCE_ENVOI` (15 s, l'essai, dont le commentaire L2-P3 renvoyait ce choix à #1784) ; champ `envoi_complet` dans `Echeances`, injectable par `pour_test`. **45 s** : assez pour un serveur à *greylisting* ou à antispam en ligne (15 à 30 s) et une pièce jointe de PDF.
  - **M2 (P3) : une variante dédiée.** Le résultat est `AppError::SmtpSendTimeout(String)` (détail « send: timeout (échéance de Kesh : 45 s) »), **nouvelle variante** à côté de `SmtpSendFailed` (`errors.rs:3434`) : même statut 500, même code `SMTP_SEND_FAILED`, même journalisation (le détail n'est pas exposé, `errors.rs:3436`) ; le lot la reconnaît par un `matches!`, non par une recherche de sous-chaîne. Tout `match` exhaustif sur `AppError` est complété (`grep -rn "SmtpSendFailed" crates/`, chaque site inspecté). Le « pourquoi » à l'écran est #1772, hors de cette story.
  - **Angle mort assumé, écrit au code et aux manuels** : une échéance atteinte après l'acceptation de `DATA` mais avant la réponse finale laisse un e-mail **peut-être parti** alors que Kesh l'annonce en échec (rien n'est enregistré côté rappel, `record_reminder_email` n'est pas appelé). C'est déjà le cas d'une coupure réseau ; au pire un doublon, jamais une écriture fausse.
  - **L4 (P2)** : les envois métier n'appellent **pas** `classify` (ils font `format!("send: {e}")`, `smtp.rs:243-257`) ; la règle 1 de `classify` (`echec.rs:160-161`) n'est donc pas « inatteignable aussi pour les envois métier », elle n'est pas en jeu. Le commentaire `echec.rs:176` est réécrit en ce sens (le branchement de `classify` sur `send_email` reste la promesse de #1772, `echec.rs:7`).
- **D2 — H1 (P2) : la borne du client, voie (b), `timeoutMs` explicite au-delà de 45 s.** Le client frontend abandonne tout appel à **30 s** (`api-client.ts:42`, `REQUEST_TIMEOUT_MS = 30_000`, remplacé par `call.timeoutMs`, `:403`) ; `sendInvoiceEmail` (`invoices.api.ts:192`), `sendReminder` et `sendReminderBatch` (`reminders.api.ts:63`, `:71`) n'en passent aucun. Sans correctif, l'écran annonce « Le serveur ne répond pas » à 30 s et bascule en « serveur dégradé » pendant que le serveur poursuit jusqu'à 45 s, puis marque la facture envoyée si l'e-mail part à 31-45 s. **Voie (a) écartée** : une échéance serveur sous 30 s (rendu du PDF compris, ≈ 20 s) réintroduit le compromis L2-P3 (un serveur à *greylisting* de 15 à 30 s rendrait un faux échec). **Voie (b)** : sur le modèle de la 66-1b (`settings.api.ts:112-118`, `EMAIL_TEST_TIMEOUT_MS = 40_000`), une constante `EMAIL_SEND_TIMEOUT_MS = 90_000` (45 s d'échéance serveur + 45 s de marge pour le rendu du PDF, l'audit et le réseau) passée en `{ timeoutMs }` aux trois appels, et un test qui lie les deux nombres (la constante reste strictement supérieure à 45 s plus une marge de 15 s). Pas de `retry: false` : un `POST` n'est jamais rejoué par le client.
- **D3 — M2 (P2) : l'envoi en lot face à un serveur muet.** L'échéance est par appel de `send_email`, donc un lot n'est pas coupé à tort ; mais un lot de `REMINDER_BATCH_MAX = 20` (`invoice_email.rs:945`) durerait jusqu'à 20 × 45 s = 15 min (chaque facture consommant un jeton du quota, `:1351-1356`), bien au-delà de tout délai du client. **Décision (M1 de la P3 : budget global)** : un **budget de lot `ECHEANCE_LOT = 60 s`**, mesuré par `Instant` depuis le début de la boucle, constante de `mail/echeance.rs`. Avant chaque facture, si le budget est écoulé **ou** si une `SmtpSendTimeout` a déjà été rendue dans le lot (un seul drapeau), la facture n'est pas tentée et rejoint `failed[]` avec le code existant `SMTP_SEND_FAILED` et `details: { "skipped": true }` (pattern batch du `CLAUDE.md` : 200, par proposition, jamais d'`AppError` globale). Cela couvre aussi un serveur lent mais répondant (30 à 44 s par envoi), que l'échéance seule ne coupait pas. Le lot dure donc au plus 60 s + 45 s (la tentative en cours à l'expiration) = 105 s, sous le délai du client du lot, **aligné sur lui** : `EMAIL_SEND_BATCH_TIMEOUT_MS = 120_000` (budget + échéance + 15 s de marge), et un test lie les trois nombres. L'affirmation « au plus 45 s de plus qu'un lot sain » est retirée (fausse). Les factures non tentées ne consomment pas de jeton. **À confirmer par le Project Lead** (c'est un comportement de lot, non une règle comptable) ; sans réponse, cette décision tient.
- **D4 — documentation.** Manuel d'administration (`docs/manual/fr/admin-manual.tex`, paragraphe « E-mails sortants (SMTP) », `:846`) : un envoi qui dépasse 45 secondes est annoncé en échec, un e-mail peut être parti malgré tout. Manuel d'utilisation, **deux sites (L1 de la P3)** : `user-manual.tex:1872-1876` (la note de la **facture**, « En cas d'échec \emph{immédiat} … la facture n'est pas marquée envoyée ») : ajouter l'échec par dépassement (45 s, e-mail peut-être parti : vérifier avant de renvoyer) ; `:2120` (puce « Envoi par lot » des rappels) : la phrase du lot (arrêt au budget de 60 s ou à la première échéance, factures suivantes non tentées, à renvoyer : **L2** — le rapport les affiche comme n'importe quel `SMTP_SEND_FAILED`, `details.skipped` n'étant lu par aucun écran, et aucune clé i18n neuve n'est permise ; le manuel le dit). Aucun PDF commité.

## Critères d'acceptation

1. **L'envoi sous échéance.** Avec un serveur qui accepte la connexion puis se tait (`banniere: Reponse::Silence`), `Mailer::send_email` rend `Err(AppError::SmtpSendFailed(_))` **dans le délai injecté** (300 ms au test) et non après 60 s ; idem quand le silence tombe à l'`AUTH` (`auth: Silence`) et à la réponse finale de `DATA` (`data_fin: Silence`). `send_password_reset` de même (un cas : banniere).
2. **Un serveur sain n'est pas touché.** Script par défaut : `send_email` rend `Ok(())` et `donnees()` du faux serveur n'est pas vide. `ECHEANCE_ENVOI_COMPLET` (45 s) est bornée par une assertion de compilation : strictement plus que `ECHEANCE_ENVOI` (15 s).
3. **Un seul site.** `grep -n "transport\.send(" crates/kesh-api/src/mail/smtp.rs` ne rend aucun appel nu : chacun est sous `avec_echeance` (l'essai `:284` et l'assistant commun). Les commentaires de `smtp.rs:37-38`, `echeance.rs:5`, `:19-20` et `echec.rs:176` ne disent plus « #1784 l'enveloppera / pas encore ».
4. **Le lot (D3).** Le test injecte un **`SmtpMailer::pour_test` contre `FauxServeurSmtp`** (champ `mailer: Arc<dyn Mailer>` de l'`AppState`), non le `MockMailer` (`invoice_send_email_e2e.rs:34`, `:86`), qui ne rend pas d'échéance de Kesh. (a) Serveur muet (échéance injectée 300 ms) : un lot de trois factures rend 200, **une** tentative faite (échec `SMTP_SEND_FAILED`), les deux autres en `failed[]` avec `details.skipped = true`, quota consommé pour la seule tentative faite. (b) **Serveur lent mais répondant** (réponse retardée, budget de lot injecté court) : les factures au-delà du budget sont `skipped`, aucune n'est tentée après lui. (c) Un lot sain reste inchangé.
5. **L'écran n'annonce pas d'échec pendant que le serveur envoie encore (H1).** Un test Vitest à horloge simulée : l'appel d'`sendInvoiceEmail`, de `sendReminder` et de `sendReminderBatch` ne rejette pas à 31 s et 44 s d'un `fetch` pendant, et rejette au-delà de leur `timeoutMs` ; le test lie la constante à l'échéance du serveur (`EMAIL_SEND_TIMEOUT_MS ≥ 45 000 + 15 000`).
6. **Manuels** : les phrases de D4 sont écrites ; `grep -n "45 secondes" docs/manual/fr/*.tex` en trouve dans les deux manuels.
7. **Aucune régression** : `mail_classify.rs` et `email_test_e2e.rs` restent verts après l'ajout du champ à `Echeances` ; pas de clé i18n neuve ; aucune migration ; aucun PDF commité.

## Tâches

- [ ] **T1 — échéance** (AC 1-3).
  - [ ] `mail/echeance.rs` : `pub const ECHEANCE_ENVOI_COMPLET: Duration = Duration::from_secs(45)` ; champ `envoi_complet` dans `Echeances` (`:34-37`) et son `Default` (`:39-46`) ; assertion de compilation ; en-tête `:1-6` et commentaire L2-P3 `:17-20` réécrits.
  - [ ] `mail/smtp.rs` : `envoyer_sous_echeance(&self, message: Message) -> Result<(), AppError>` sous `avec_echeance(Some(SmtpPhase::Envoi), self.echeances.envoi_complet, …)`, appelé par `send_password_reset` (`:243-246`) et `send_email` (`:254-257`) ; champ `echeances` documenté sans « pas encore » (`:37-38`).
  - [ ] `mail/echec.rs:176` (L4) ; littéraux `Echeances { connexion, envoi }` de `tests/email_test_e2e.rs:1054`, `:1429` et de `tests/mail_classify.rs` (`:64`, `:188-`, `:196`, `:214-`) complétés par `..Echeances::default()` (L3 de la P3 : ces tests n'exercent que l'essai, `connexion`/`envoi` : `envoi_complet` et le budget de lot gardent leurs valeurs de production sans les ralentir ; à vérifier au gate).
- [ ] **T2 — le lot** (AC 4) : `routes/invoice_email.rs` (`send_one_batch_reminder`, `:1379` ; boucle du lot) : drapeau « échéance de Kesh atteinte » ; factures suivantes en `failed[]` `skipped` sans jeton. Budget `ECHEANCE_LOT` (60 s, injectable par `Echeances::pour_test`) ; l'échéance se reconnaît par la variante `AppError::SmtpSendTimeout` (D1, M2), sans recherche de sous-chaîne ; `EMAIL_SEND_BATCH_TIMEOUT_MS` aligné (D3).
- [ ] **T3 — le client** (AC 5) : `EMAIL_SEND_TIMEOUT_MS`, `EMAIL_SEND_BATCH_TIMEOUT_MS` ; `{ timeoutMs }` passé dans `invoices.api.ts:192`, `reminders.api.ts:63`, `:71` (signature de l'appel : `api-client.ts:403`, `:635-662`) ; test Vitest à horloge simulée.
- [ ] **T4 — manuels** (AC 6) : D4.
- [ ] **T5 — propagation** : grep du symptôme sur tout le dépôt, valeur et non formulation : `\b60\b` et `\b45\b` dans les commentaires de mail, `timeoutMs` des appels qui déclenchent un envoi SMTP (autres sites que les trois : relevé en issue s'il en reste).

## Tests (récapitulatif)

| AC | Test | Fichier |
|---|---|---|
| 1, 2 | banniere / `AUTH` / fin de `DATA` en `Silence` → `Err` sous 2 s ; script sain → `Ok` ; `send_password_reset` sur banniere muette | **nouveau** `crates/kesh-api/tests/mail_echeance_envoi.rs` (sans base ; `FauxServeurSmtp`, `pour_test` avec `envoi_complet: 300 ms`) |
| 2 | assertion de compilation `ECHEANCE_ENVOI_COMPLET > ECHEANCE_ENVOI` | `mail/echeance.rs` |
| 4 | lot de trois contre un serveur muet : une tentative, deux `skipped` ; lot sain inchangé | test d'intégration du lot (fichier voisin de l'existant, `grep -ln "send-batch" crates/kesh-api/tests/`) |
| 5 | horloge simulée : pas de rejet à 31 s et 44 s, rejet au-delà du délai ; lien entre les deux nombres | `frontend/src/lib/features/invoices/invoices.api.test.ts` et `frontend/src/lib/features/reminders/reminders.api.test.ts` |

Mutations à faire tuer : retirer `avec_echeance` de `send_email` (test 1 rouge) ; retirer l'arrêt du lot (test 4 rouge) ; retirer `timeoutMs` d'un des trois appels (test 5 rouge).

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e71-1a/`)

Contrôles visibles touchés : l'état de l'écran pendant un envoi qui dure (faux serveur muet de la recette, aucun envoi réel) : pas de « serveur dégradé » à 31 s ; message d'échec d'envoi à 45 s ; rapport d'un lot (factures non tentées, affichées comme des échecs d'envoi ordinaires : L2 de la P3). Une capture par état, en `fr-CH`.

## Gates et exécution

- **Entre deux passes** : gate ciblé (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run -E 'binary(mail_echeance_envoi) | binary(mail_classify)'` et le binaire du lot, Vitest des deux fichiers). **Gate complet** au dernier commit de code, E2E complet une fois à la revue (`docs/testing.md`).
- Le faux serveur n'ouvre qu'un port local : aucune base de production, aucun envoi réel (`~/kesh/` intact).
- **Corps de la PR** : `Closes #1784` (titre ou corps de la PR seulement, jamais dans un commit).

## Fichiers

`crates/kesh-api/src/mail/{echeance,smtp,echec}.rs` ; `crates/kesh-api/src/routes/invoice_email.rs` ; `frontend/src/lib/features/invoices/invoices.api.ts` ; `frontend/src/lib/features/reminders/reminders.api.ts` ; `docs/manual/fr/{user,admin}-manual.tex` ; tests ci-dessus.

## Questions pour le Project Lead

- **Q1 (D3)** : le lot s'arrête au budget de 60 s ou à la première échéance de Kesh atteinte (factures suivantes non tentées, `failed[]` avec `skipped`) : confirmé, ou comportement différent ?

## Notes de version (v0.22.1 ou la release du 2026-12-04)

- **Correction.** Un serveur d'e-mail qui se tait ne bloque plus l'envoi d'une facture ou d'un rappel : au bout de 45 secondes l'envoi est annoncé en échec, et l'écran attend ce verdict au lieu de se déclarer en panne à 30 secondes (un e-mail peut être parti malgré tout : vérifiez avant de renvoyer). Un envoi par lot s'arrête au bout de 60 secondes ou au premier dépassement : les factures restantes ne sont pas tentées.

## Validation P3 (Sonnet 5.5, contexte frais ; passe complète) — 2026-11-30

Décompte : **0 CRITICAL / 0 HIGH / 2 MEDIUM / 3 LOW**. Axes exercés (au code `0865ab9f7`) : D1 (`smtp.rs:238-258`, `echeance.rs:1-62`, `echec.rs:136`), D2 (`api-client.ts:42`, `:340-343`, `:418` ; `reminders.api.ts:63,71` ; `invoices.api.ts:192` ; `settings.api.ts:112-118`), D3 (`invoice_email.rs:1151-1203`, `:1351-1385`), chemins d'envoi (`invoice_email.rs:612,854,1379`, `auth.rs:1204`, `send_test_email`), état après coupure (`:854-880`), conformité au pattern batch, manuels FR (`user-manual.tex:1872`, `:2114-2133`, PDF aplati par `pdftotext`), tests. Non exercés : exécution des tests (interdit), recette visuelle.

Confirmé au code : un seul site nu (`smtp.rs:243`, `:254`), tous les envois métier passent par `Mailer::send_email` ; l'envoi d'un mot de passe oublié est non fatal (`auth.rs:1204-1208`), la coupure n'a aucun effet d'état ; une facture n'est marquée envoyée qu'après `send_email` (`:854-860`) donc une coupure à 45 s ne la marque pas ; le rappel unitaire ne s'enregistre qu'après l'envoi ; 90 s > 45 s + 15 s ; D3 respecte le pattern batch (200, `failed[]` par facture, code constant `SMTP_SEND_FAILED`, `details` en JSON, pas d'`AppError` globale), le quota n'étant pris qu'à `check_and_record` (`:1353`, après le rendu) ; `avec_echeance` et `Echeances` sont réemployés sans duplication.

- **M1 — le lot n'a pas de budget global : l'affirmation de D3 est fausse pour un serveur lent.** D3 ne coupe qu'à la première échéance de 45 s. Un serveur qui répond en 30 à 44 s (greylisting, antispam : le cas même que D1 veut accepter) ne déclenche jamais l'arrêt : 20 envois durent jusqu'à ~15 min, l'écran abandonne à 120 s (`EMAIL_SEND_BATCH_TIMEOUT_MS`) en annonçant « serveur dégradé », alors que le serveur continue d'envoyer et d'enregistrer des rappels ; l'utilisateur relance un lot et des débiteurs reçoivent deux rappels. « Le lot dure au plus 45 s de plus qu'un lot sain » est donc inexact. **Remède** : un budget de lot (par exemple `ECHEANCE_LOT = 60 s` mesuré depuis le début de la boucle, `Instant`) : au-delà, plus aucune tentative, les restantes en `failed[]` `SMTP_SEND_FAILED` + `details.skipped` (même mécanisme que D3, un seul drapeau) ; la borne du client du lot = budget + 45 s + marge (≥ 120 s, d'où le choix du budget) ; AC 4 ajoute un cas « serveur lent mais répondant ».
- **M2 — T2/AC 4 : le « prédicat explicite » n'existe pas et le test visé est inatteignable tel qu'écrit.** `AppError::SmtpSendFailed(String)` ne porte qu'une chaîne : un prédicat dessus **est** la recherche de sous-chaîne que la fiche veut éviter, couplée au `format!` de `smtp.rs`. Et le test du lot de `invoice_send_email_e2e.rs` injecte un `MockMailer` (`:34`, `:86`), qui ne peut pas rendre une échéance de Kesh. **Remède** : trancher en D1 — soit une variante dédiée (`AppError::SmtpSendTimeout`, même statut et même code `SMTP_SEND_FAILED` à `errors.rs:3434`, journalisée pareil), soit une constante de préfixe partagée par le producteur et le prédicat, avec un test qui les lie ; et écrire que AC 4 injecte un `SmtpMailer::pour_test` contre `FauxServeurSmtp` (champ `mailer: Arc<dyn Mailer>` de l'`AppState`) ou fait rendre au `MockMailer` l'erreur de la variante.
- **L1** — D4 place la phrase du lot à `user-manual.tex:1872-1876`, qui est la note de la **facture** ; le lot de rappels se décrit à `:2120` (puce « Envoi par lot »), seul endroit qui parle des échecs par facture. Écrire les deux sites (note de la facture : échec par dépassement ; `:2120` : arrêt du lot).
- **L2** — la facture non tentée s'affiche dans le rapport (`ReminderBatchReport`, `reminder-error-label.ts`) comme n'importe quel `SMTP_SEND_FAILED`, `details.skipped` n'étant lu par aucun écran ; la recette promet pourtant un état « factures non tentées » alors que l'AC 7 interdit toute clé i18n neuve. Ou accepter l'affichage indistinct et le dire au manuel (« non tentées : renvoyez-les »), ou retirer cette ligne de la recette.
- **L3** — T1 : le `Default` d'`Echeances` change de forme ; `mail_classify.rs:63-64, 196, 225` et `email_test_e2e.rs:1054, 1429` sont bien nommés, mais écrire `..Echeances::default()` ne vaut que si le test garde ses valeurs courtes : vérifier que `envoi_complet` reste à 45 s dans les tests de l'essai sans les rendre plus lents.

Verdict : remédier M1 et M2, puis passe ciblée sur les remèdes (le patch touche un module de plus, `kesh-api` seul : ciblée suffit).

## Dev Agent Record / Change Log

### Change Log

- 2026-11-30 — Validation P2 (Opus) : 0/2/3/4, remédiée ; découpage (six modules). H1 (borne du client à 30 s : `timeoutMs` explicite, D2), M2 (lot face à un serveur muet, D3, phrase de `user-manual.tex:1872-1876`, D4) et L4 (`classify`, D1) traités ici ; le reste est dans `71-1b-corrections-ecran.md`. Prochaine : validation P3 (contexte frais, modèle différent).
- 2026-12-01 — Validation P3 (Sonnet) : 0/0/2/3, remédiée (M1 budget de lot de 60 s, D3 ; M2 variante `SmtpSendTimeout` et test sur `SmtpMailer`/`FauxServeurSmtp`, D1 et AC 4 ; L1 deux sites du manuel ; L2 affichage indistinct écrit ; L3 `Echeances::default()`). Prochaine : passe ciblée sur les remèdes (`kesh-api` seul).
- 2026-12-01 — Découpage (sept modules) de la fiche sœur 71-1b en 71-1b et 71-1c ; sans effet sur cette fiche.
