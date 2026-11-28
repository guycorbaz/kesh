# Story 66-1b : L'e-mail d'essai, l'écran — section des paramètres, manuels, recette (#1771)

Status: drafted

<!-- Fiche née le 2026-11-28 du découpage de la 66-1 (décision du Project Lead du 2026-11-28), sur `story/66-1-email-essai`. Fiche neuve pour la validation : la boucle commence ici à la P1. -->

## Story

En tant qu'**Administrateur d'une installation Kesh qui va envoyer ses factures par e-mail**,
je veux **envoyer, depuis *Paramètres*, un e-mail d'essai à une adresse de mon choix et lire à l'écran s'il a été remis au serveur d'envoi, ou pourquoi il ne l'a pas été**,
afin de **vérifier ma configuration avant le premier envoi réel, sans rien écrire dans les livres**.

- Issue : [#1771](https://github.com/guycorbaz/kesh/issues/1771) (`enhancement`, **P2**).
- **Epic 66** (`planning-artifacts/epic-66-administration-menu.md`). **Seconde moitié de la 66-1**, découpée le 2026-11-28 (§ *Répartition*).
- **Dépend de la 66-1a** (`66-1a-email-essai-backend.md`) : elle consomme la route `POST /api/v1/admin/email-test` et son contrat — l'ordre et les codes de F2 (`400 VALIDATION_ERROR`, `400 INVOICE_NOT_PDF_READY`, `412 SMTP_NOT_CONFIGURED`, `429 RATE_LIMITED`), la réponse de F11 et les sept `kind` — **sans le recopier** : la fiche de la 66-1a fait foi. Le développement de la 66-1b part de la 66-1a close ; une modification de ce contrat se reporte ici.
- **Aucune migration**, aucun changement de l'API (la route vient de la 66-1a).
- Les décisions **D1 à D6** (fichier d'epic) et **D8 à D10** (fiche de la 66-1a) font foi ; **D7** (recette Mailpit) est portée ici.
- **Validation** : fiche neuve, la boucle commence à la **P1** (passe complète, contexte frais, jamais Haiku).

## État au code (`aa488d62b`) — ce que la story réemploie

Les items 1 à 10 et 13, et le § *Ce que lettre fait réellement*, sont dans la fiche de la 66-1a. Restent ici :

11. **Écran.** `frontend/src/routes/(app)/settings/+page.svelte` (1276 lignes) : `isAdmin` (`:247`), sections `rounded-lg border … p-6` ; une section d'administration se rend `{#if isAdmin}` (précédent : `SessionIdleSection`, `features/settings/SessionIdleSection.svelte`). Bouton d'envoi de facture grisé : `featureFlags.smtpConfigured` (`$lib/shared/utils/feature-flags.svelte`), `Tooltip.Root` + `<span>` englobant (`invoices/[id]/+page.svelte:1122-1157`), texte « L'envoi d'e-mails n'est pas configuré (variables KESH_SMTP_*) — voir le manuel administrateur. ». L'e-mail de la société : `data.company.email`.
12. **Manuels.** `docs/manual/fr/admin-manual.tex:1415` § *Envoi de factures par e-mail* (`sec:invoice-email` ; *Activation*, *Identité d'expédition*, *Garanties et limites*, note « remise au serveur SMTP ») ; `user-manual.tex:1742` § `sec:envoi-email` (astuce « Bouton grisé avec une infobulle ? », `:1780`). Les manuels DE/IT/EN **n'existent pas encore** (`ls docs/manual/{de,it,en}` : `README.md` seul, aucun `.tex`) : contrôle **sans objet**, rien à y écrire ; il redeviendra utile le jour où un manuel y paraîtra.

- **Gardes du frontend** (partie frontend de l'item 9 de la 66-1a) : `src/lib/shared/i18n-keys.test.ts` (`sitesTotal: 3985`, `:1300`, et ses autres compteurs), `src/lib/shared/i18n-libelle-en-dur.test.ts` (une fonction `*Label`/`*Text`/`*Display` qui rend un littéral sans `i18nMsg` rougit), `npm run lint-i18n-ownership` (préfixe du domaine : `settings-*` dans `features/settings/`).

## Décisions de la fiche

F1 à F11 sont dans la fiche de la 66-1a ; le contrat consommé est celui de F2 et F11.

- **F12 — L'écran.** Composant neuf `frontend/src/lib/features/settings/EmailTestSection.svelte` (+ `EmailTestSection.test.ts`), rendu par `settings/+page.svelte` **`{#if isAdmin}`**, juste après la section *Modèles d'e-mail* ; appel `sendTestEmail(req)` dans `settings.api.ts`, **avec un délai explicite** : une constante locale `EMAIL_TEST_TIMEOUT_MS = 40_000` (`settings.api.ts`), **sans `retry: false`**. Motifs : le délai par défaut du client (`REQUEST_TIMEOUT_MS = 30_000`, `api-client.ts:42`) laisse trop peu de marge à un essai de 25 s plus le rendu et l'audit, et son dépassement bascule l'écran en « serveur dégradé » (`apiHealth.setDegraded()`) ; `LONG_OPERATION_TIMEOUT_MS` (une heure, `api-client.ts:53`) est démesuré pour une opération bornée à environ 25 s (un serveur ou un mandataire figé laisserait l'écran en « Envoi… » une heure) ; 40 s = les 25 s du serveur + 15 s de marge pour le rendu du PDF, l'audit et le réseau. **Pas de `retry: false`** : un `POST` n'est jamais rejoué par le client (`api-client.ts:414` : `maxAttempts = idempotent && call.retry !== false ? … : 1`), l'option serait sans effet ici. Types dans `settings.types.ts`. **Réponse perdue** (coupure, délai de 40 s dépassé, 502 ou 504 d'un mandataire) : l'essai a pu partir, puisqu'il continue dans la tâche `tokio::spawn` (F7 de la 66-1a) ; l'écran n'affirme ni succès ni échec : il affiche le message générique du client suivi de « Le résultat de l'essai est inconnu : l'e-mail a peut-être été envoyé ; vérifiez la boîte de réception et le journal d'audit (`admin.email_test`). » (clé `settings-email-test-outcome-unknown`), couvert par un test Vitest (erreur réseau et délai dépassé). Contenu : titre « E-mail d'essai », phrase d'aide (vérifie la configuration de l'envoi ; rien n'est écrit dans les livres ; la pièce jointe est un spécimen à l'en-tête de la société ; le compte bancaire n'est pas vérifié, F2), champ adresse prérempli (F3), sélecteur de langue (FR, DE, IT, EN ; défaut : langue de l'instance), bouton « Envoyer un e-mail d'essai ». Pendant la requête : bouton désactivé et libellé « Envoi… » (un second clic ne part pas). Résultat : `delivered` → avis de succès « Remis au serveur d'envoi pour <adresse> » + rappel « ce n'est pas un accusé de réception : un rebond n'arrive pas dans Kesh » ; `failed` → message par `kind` (sept libellés, table `Record<SmtpFailureKind, …>` appelant `i18nMsg`), code SMTP s'il existe, « temporaire » si `temporary`, réponse du serveur. **Un `kind` absent de la table** (`settings.types.ts` est un miroir écrit à la main du DTO Rust, que rien ne vérifie : un huitième `kind` côté serveur ou une faute de frappe) reçoit un **libellé de repli** générique « Échec de l'envoi » (clé `settings-email-test-kind-unknown`), suivi de la réponse du serveur. La réponse du serveur se rend **en texte** (`{texte}`), jamais par `{@html}`. **Clés des libellés des `kind`** : `error-smtp-failure-<kind>` (espace de noms `error`, global pour `lint-i18n-ownership`), pour que #1772 les réemploie sur les factures et les rappels sans les recopier ; la table reste dans `features/settings` dans cette story (pas de troisième module), et #1772 la déplace dans `$lib/shared` quand elle la consomme. `RATE_LIMITED` → « Un essai vient d'être envoyé ; patientez une trentaine de secondes avant de recommencer. » ; `VALIDATION_ERROR` → le message du serveur ; `SMTP_NOT_CONFIGURED` → le même texte que l'infobulle ; **`INVOICE_NOT_PDF_READY`** (société incomplète, F2, D8 « un message clair ») → une phrase localisée « Le spécimen n'a pas pu être construit avec les données de la société : aucun e-mail n'est parti. » (clé `settings-email-test-company-incomplete`), suivie du message du serveur, qui nomme le champ **et**, pour les causes propres à la société, dit déjà où le corriger (« … Complétez-la dans Paramètres → Organisation … », `invoice-pdf-error-empty-company-postal-code` et voisines, `messages.ftl:1030-1043` : on ne le redit pas) ; sans texte de succès ni d'échec du transport. Un code d'erreur que la section ne connaît pas affiche le message du serveur (repli générique du client). SMTP non configuré (`!featureFlags.smtpConfigured`) : bouton grisé dans un `<span>` porteur d'une infobulle, **même texte** que l'envoi de facture, sous une clé de l'espace de noms global `tooltip` (`tooltip-smtp-not-configured`, admise par `lint-i18n-ownership`, `GLOBAL_NAMESPACES`), neuve ; brancher `invoices/[id]/+page.svelte` sur cette même clé toucherait un troisième module : hors périmètre, **à porter par une issue DRY** (à ouvrir par l'orchestrateur à la clôture de la story). Les autres clés d'écran sont `settings-email-test-*`, les libellés des `kind` `error-smtp-failure-*` ; quatre locales. **Messages génériques d'`INVOICE_NOT_PDF_READY`** : pour les causes propres à la société, le message du serveur dit où corriger (`messages.ftl:1030-1034`, `1042-1043`, `1049-1053`, `1066`) ; les causes génériques (`invoice-pdf-error-charset-other`, `empty-other`, `too-long-other`, `:1041`, `:1048`, `:1059`) renvoient aux « fiches du client et de l'entreprise » alors que le spécimen n'a pas de client réel : la phrase d'écran « Le spécimen n'a pas pu être construit avec les données de la société » suffit à orienter l'administrateur, et la 66-1a garde ces messages tels quels.

## Critères d'acceptation

AC1 à AC14 et AC17 (a) sont dans la fiche de la 66-1a.

**L'écran**

- **AC15 (F12).** Vitest (`EmailTestSection.test.ts`, API simulée) : adresse préremplie par l'e-mail de la société, vide sans lui ; langue par défaut = langue de l'instance ; **la langue choisie part dans la requête** (après le choix de DE, `sendTestEmail` est appelé avec `{ to, language: 'DE' }`) ; bouton grisé + infobulle quand `smtpConfigured` est faux ; **un double clic n'appelle l'API qu'une fois** (l'API simulée rend une promesse **non résolue** pendant les deux clics, puis la résout : avec une réponse immédiate, le bouton serait réactivé et deux appels seraient le comportement attendu) ; message de succès et rappel « pas un accusé de réception » ; pour **chacun des sept `kind`**, un message propre (le test **énumère en dur les sept valeurs de F11 de la 66-1a** — `unreachable`, `timeout`, `tls`, `authRejected`, `serverRejected`, `sendRejected`, `other` —, source indépendante de la table, et les compare aux clés de la table dans les deux sens ; un `kind` hors de ces sept reçoit le libellé de repli `settings-email-test-kind-unknown`, testé) ; réponse perdue (erreur réseau, délai dépassé) : message « résultat inconnu », ni succès ni échec ; code SMTP, mention « temporaire », réponse du serveur affichés ; messages de `RATE_LIMITED`, `VALIDATION_ERROR`, `SMTP_NOT_CONFIGURED` et **`INVOICE_NOT_PDF_READY`** (phrase « Le spécimen n'a pas pu être construit… » puis message du serveur, affiché tel quel ; aucun avis de succès) ; `sendTestEmail` passe `timeoutMs: EMAIL_TEST_TIMEOUT_MS` (40 s ; test de `settings.api.ts`, qui ne porte pas sur `retry`) ; le message du serveur est rendu en texte, non en HTML (test avec une réponse contenant `<b>`). Page : la section n'est rendue que pour l'Administrateur (`settings-page.test.ts` : Comptable et Consultation ne la voient pas ; sonde positive : l'Administrateur la voit).
- **AC16 (E2E).** `frontend/tests/e2e/settings-email-test.spec.ts`, contre le `MockMailer` du mode test : l'Administrateur ouvre *Paramètres*, voit l'adresse préremplie (le montage pose l'e-mail de la société par `PUT /api/v1/companies/current/email`, les presets n'en posant pas : `test_fixtures.rs:108-112`), choisit DE, envoie ; l'écran dit « remis au serveur d'envoi », et la réponse porte `language: "DE"` ; `GET /api/v1/_test/sent-emails` montre un courriel à l'adresse saisie, dont l'objet **commence par la valeur de `email-test-subject-prefix` du catalogue de-CH** (et non celle de fr-CH : la société E2E est en `FR`, le serveur retomberait sur elle si la langue n'était pas transmise), pièce jointe `kesh-specimen.pdf` non vide ; un second clic immédiat affiche le message de cadence et n'ajoute aucun courriel ; un Comptable ne voit pas la section. **Le cas « société sans NPA » n'est pas en E2E** : aucune route ne permet de poser une société sans NPA (`validate_required_for_qr`, `companies.rs:382`, le refuse) et les presets de `POST /_test/seed` posent tous une société complète ; ce cas est couvert par AC15 (Vitest, `INVOICE_NOT_PDF_READY`) côté écran et par AC4 (b) de la 66-1a côté serveur. Aucun preset de test n'est ajouté à la 66-1a.

**Documentation**

- **AC17 (b).** `admin-manual.tex` § *Envoi de factures par e-mail* : sous-section neuve « Vérifier la configuration : l'e-mail d'essai » — où (*Paramètres*, Administrateur), ce qui part (modèle de la langue choisie, spécimen sans valeur), ce qui n'est **pas** fait (rien dans les livres, aucun numéro), le résultat (« remis au serveur d'envoi » n'est pas un accusé de réception), la table des sept messages d'erreur et ce que chacun invite à vérifier (`KESH_SMTP_HOST`/`PORT`, `KESH_SMTP_TLS`, `USER`/`PASSWORD`, `FROM` et le domaine du relais), la table des sept messages recopie les **valeurs fr-CH des clés** (aucune garde ne compare manuel et catalogue) ; pour `serverRejected` et `other`, le manuel dit ce qu'il invite à vérifier (`KESH_SMTP_FROM` et son domaine, les règles du relais, le journal du serveur d'envoi ; pour `other`, le journal de Kesh) ; pour « délai dépassé », « vérifiez le port : 465 (TLS implicite) n'est pas pris en charge, utilisez 587 (STARTTLS) » (`smtp.rs:71-79` : `starttls_relay` ou `builder_dangerous`, jamais `relay` ; sur 465, client et serveur s'attendent jusqu'à l'échéance), ce que **l'essai ne vérifie pas** — **le compte bancaire** : une société sans compte bancaire principal passe l'essai, alors qu'une vraie facture serait refusée (« compte bancaire principal absent ») ; le spécimen porte un QR-IBAN d'exemple (D8) —, la cadence (un essai par 30 secondes), le redémarrage nécessaire après un changement de `KESH_SMTP_*`, la durée possible (au plus environ 25 secondes si le serveur ne répond pas : 10 s pour la connexion, 15 s pour l'envoi), l'en-tête réel de la société sur le spécimen avec un QR-IBAN d'exemple voulu (D8 : la QR ne se paie pas, et le compte bancaire de la société n'est jamais lu), le refus d'une société à l'adresse incomplète (le même qu'à l'envoi d'une facture), la trace `admin.email_test`, avec son libellé « Essai d'envoi d'e-mail » (modèle de `admin.backup_run`, `admin-manual.tex:2606`) ; la sous-section porte « depuis la v0.20.2 » (numéro **à confirmer au tag**, `\keshVersion` valant 0.20.1) ; **renvoi depuis le § *Test après configuration (recommandé)* de `sec:recovery-smtp`** (`admin-manual.tex:1389`) vers la sous-section neuve, l'e-mail d'essai devenant le moyen recommandé de vérifier la configuration, sans rien retirer du test par le mot de passe oublié ; ajout à *Garanties et limites* (l'essai n'entame pas les 20 envois). `user-manual.tex` § `sec:envoi-email` : l'astuce « Bouton grisé » renvoie aussi à l'e-mail d'essai de l'administrateur. `docs/api-external.md` : AC17 (a), dans la 66-1a. PDF des manuels **non commités** (régénérés à la release). Le manuel est vérifié contre le code, PDF compris, aplati (`pdftotext … - | tr '\n' ' ' | tr -s ' '`).

## Tâches

Les tâches 1 à 7, la partie serveur de la tâche 8 et `docs/api-external.md` (tâche 11) sont dans la fiche de la 66-1a.

8. **i18n de l'écran** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, chaque locale dans le bloc de l'Epic 66) : les clés d'écran `settings-email-test-*` (dont `settings-email-test-company-incomplete`, `settings-email-test-kind-unknown`, `settings-email-test-outcome-unknown`), `tooltip-smtp-not-configured` et les sept `error-smtp-failure-<kind>`.
9. **Frontend** : `EmailTestSection.svelte` + test, `settings.api.ts` (+ test), `settings.types.ts`, `settings/+page.svelte`, `settings-page.test.ts` ; recompte de `i18n-keys.test.ts` depuis la source ; `npm run lint-i18n-ownership`.
10. **E2E** : `settings-email-test.spec.ts` (AC16).
11. **Documentation** (AC17) ; **recette visuelle** ; **notes de version** ci-dessous. **Feuille de route** : rien à écrire dans la story — la table de `README.md` ne porte que des releases publiées (vérifié le 2026-11-28 : aucune ligne « à venir », aucune ligne pour la v0.20.2), et `website/roadmap.html` ne promet rien qui ne soit dans `main` ; la ligne de la release s'écrit à l'intégration (audit de release, `CLAUDE.md` § *Documentation à synchroniser*). Si l'Epic 66 change cette convention au kickoff, la tâche se rouvre.

## Tests et mutations (récapitulatif)

Les mutations du serveur sont dans la fiche de la 66-1a.

| Mutation | Test qui doit rougir |
|---|---|
| table des libellés d'échec amputée d'un `kind` | AC15 (égalité aux sept valeurs écrites en dur) |
| repli d'un `kind` inconnu retiré | AC15 (libellé de repli) |
| sélecteur de langue non lié (requête sans `language`, ou toujours la langue de l'instance) | AC15 (`language: 'DE'`), AC16 (objet de-CH, `language: "DE"`) |
| garde « Envoi… » / `disabled` retirée | AC15 (double clic sur promesse pendante : deux appels) |
| réponse perdue traitée comme un échec ou un succès | AC15 (message « résultat inconnu ») |
| `INVOICE_NOT_PDF_READY` non traité par la section | AC15, AC16 |
| `sendTestEmail` sans `timeoutMs: EMAIL_TEST_TIMEOUT_MS` | AC15 (test de `settings.api.ts`) |

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e66/`)

Sur une installation **jetable** (jamais la base du NAS), captures jointes au Dev Agent Record et au prompt de la revue de code : (1) section *E-mail d'essai* au repos, adresse préremplie ; (2) pendant l'envoi (« Envoi… ») ; (3) succès ; (4) échec réel `unreachable` — backend lancé **hors** mode test avec `KESH_SMTP_HOST=127.0.0.1` et un port fermé, ce qui donne une vraie erreur du transport sans aucun serveur à installer ; (4 bis) **envoi réel réussi contre Mailpit sur idefix (D7)**, backend lancé **hors mode test** (sous `KESH_TEST_MODE`, le `MockMailer` remplace le `SmtpMailer`, `main.rs:362-375` : aucun e-mail réel ne part — vrai aussi de la capture (4)), et sur idefix même ou depuis la station par le tunnel (`ssh -N -L 1025:127.0.0.1:1025 -L 8025:127.0.0.1:8025 kesh-runner`, `kesh-gate-logs/serveur/installation.md:19-21` : Mailpit est lié à l'interface locale d'idefix) : `KESH_SMTP_HOST=127.0.0.1`, `KESH_SMTP_PORT=1025`, `KESH_SMTP_TLS=false`, `KESH_SMTP_USER` et `KESH_SMTP_PASSWORD` **factices** (Kesh pose toujours des `Credentials` ; Mailpit, relancé le 2026-11-28 avec `MP_SMTP_AUTH_ACCEPT_ANY=1` et `MP_SMTP_AUTH_ALLOW_INSECURE=1`, annonce désormais `AUTH LOGIN PLAIN` à l'EHLO et accepte tout identifiant — sans ces deux variables, lettre échouait en `authRejected`, « No compatible authentication mechanism ») ; captures de l'écran de succès et du message reçu dans Mailpit (objet préfixé, pièce jointe `kesh-specimen.pdf`, en-tête de la société de démonstration sur le spécimen) ; (5) message de cadence ; (6) SMTP non configuré : bouton grisé et infobulle ouverte ; (7) section absente pour un Comptable ; (8) le PDF spécimen ouvert (première page entière, filigrane et section de paiement visibles, **la section de paiement portant le QR-IBAN d'exemple de SIX `CH44 3199 9123 0008 8901 2`**, et non celui du compte de la société de démonstration, D8) ; (9) la ligne du journal d'audit ; (10) société de démonstration sans NPA, **sur l'installation jetable seulement, jamais sur la base du NAS** : aucune route ne permet de vider le NPA, il se vide directement en base, `UPDATE companies SET address_postal_code = '';` (colonne `NOT NULL DEFAULT ''`, migration `20260705000001`), à jeter avec l'installation ; phrase « Le spécimen n'a pas pu être construit… » et message du refus `INVOICE_NOT_PDF_READY`, qui renvoie à *Paramètres → Organisation* ; (11) refus `VALIDATION_ERROR` (adresse invalide saisie) ; (12) réponse perdue (« résultat inconnu »), en coupant le backend pendant l'envoi. La capture (8) montre aussi le texte de l'en-tête et de la facture **en noir** sous le filigrane gris (H1-P2).

## Gates et exécution

- **Gates complets sur le serveur idefix**, branche poussée : `$GATE_LOGS/serveur/gate-distant.sh story/66-1b-email-essai-ecran tout` (puis `front`, `e2e` isolément pour un rejeu) ; journaux rapatriés sous `$GATE_LOGS/idefix/<id>/`. Le story file n'affirme que ce qui a tourné. E2E complet au dernier commit de code, `settings-email-test.spec.ts` compris ; « vert » = seulement les échecs attendus (`docs/testing.md` § *Les échecs attendus*).
- Entre deux passes de revue, gate ciblé : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit -- EmailTestSection settings`, et la spécification `settings-email-test.spec.ts` seule ; si une clé neuve entre dans un catalogue que lit `textes_coherents.rs`, `cargo nextest run -E 'binary(textes_coherents)'`.
- Pas de migration ; aucune écriture à `kesh-db`.
- Un LOW de revue qui touche la production se corrige dans la story (lot + passe ciblée) ; sinon issue.

## Règle de splitting préventif

Cette story est le **produit du découpage** de la 66-1 (§ *Répartition*). Modules dont le code de production change : frontend `features/settings` (avec sa page `routes/(app)/settings/`) et `kesh-i18n` (catalogues) — **deux**. Les manuels et les tests ne comptent pas.

## Décisions du Project Lead du 2026-11-28

D8 à D10 sont dans la fiche de la 66-1a.

- **D7 (Q1) — Recette Mailpit sur idefix : oui.** Mailpit est installé sur idefix (accord du Project Lead), en conteneur, lié à l'interface locale. La recette visuelle ajoute un **envoi réel réussi** contre Mailpit (TLS désactivé), capture de l'écran de succès et du message reçu (objet préfixé, pièce jointe `kesh-specimen.pdf`), en plus de l'échec réel `unreachable` (port fermé). Les tests restent ceux du faux serveur scripté (AC10, AC11) : Mailpit sert la recette, pas les gates.

## Notes de version

- **Paramètres → E-mail d'essai** (Administrateur) : vérifie la configuration de l'envoi des factures avant le premier envoi réel. Kesh envoie, à l'adresse saisie et dans la langue choisie, un message rendu par vos modèles d'e-mail, accompagné d'une QR-facture « SPÉCIMEN » à l'en-tête de votre société et aux autres données fictives (QR-IBAN d'exemple, à ne pas payer) ; rien n'est écrit dans les livres. L'écran dit si le message a été remis au serveur d'envoi, ou pourquoi il ne l'a pas été (serveur injoignable, délai dépassé, TLS, identifiant refusé, expéditeur ou destinataire refusé), sans jamais montrer le mot de passe. Un essai toutes les 30 secondes ; chaque essai est inscrit au journal d'audit.
- **API** : route neuve `POST /api/v1/admin/email-test`, réservée à l'Administrateur en session, fermée aux clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`).

## Répartition de la 66-1 entre la 66-1a et la 66-1b

Découpage décidé par le Project Lead le 2026-11-28, selon le repli que prévoyait la fiche 66-1 (§ *Règle de splitting préventif*) : signal de recyclage de la validation P2 (H1 et M3 nés de la remédiation de la P1). Les numéros (F, AC, D, tâches) sont **ceux de la 66-1**, conservés tels quels dans la story qui les porte, pour que la répartition se lise sans table de correspondance. Chaque élément va à **une seule** story ; la 66-1b consomme le contrat de la 66-1a et ne le recopie pas.

| Élément de la 66-1 | 66-1a (backend) | 66-1b (écran) |
|---|---|---|
| État au code 1 à 10, 13 ; § *Ce que lettre fait réellement* | ✔ | — (lit la 66-1a) |
| État au code 11 (écran), 12 (manuels) | — | ✔ |
| État au code 9, partie frontend (`i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`, `lint-i18n-ownership`) | — (l'item 9 garde sa phrase, appliquée par la 66-1b) | ✔ (rappel) |
| F1 à F11 ; § *Ce qui reste à #1772 et #1784* | ✔ | — (contrat consommé : F2, F11) |
| F12 (l'écran) | — | ✔ |
| D7 (recette Mailpit) | — | ✔ |
| D8, D9 (réécrite par la décision du 2026-11-28), D10 | ✔ | — (citées) |
| AC1 à AC14, AC4 (b) | ✔ | — |
| AC15, AC16 | — | ✔ |
| AC17 — `docs/api-external.md` | ✔ (AC17 (a)) | — |
| AC17 — manuels LaTeX (admin, utilisateur) | — | ✔ (AC17 (b)) |
| Tâches 1 à 7 | ✔ | — |
| Tâche 8 (i18n) — clés `invoice-pdf-specimen`, `email-test-*`, `audit-log-action-admin-email-test` | ✔ | — |
| Tâche 8 (i18n) — clés d'écran `settings-email-test-*` | — | ✔ |
| Tâches 9 (frontend), 10 (E2E) | — | ✔ |
| Tâche 11 — `docs/api-external.md` | ✔ | — |
| Tâche 11 — manuels, recette visuelle, notes de version, feuille de route | — | ✔ |
| Mutations : les 23 premières lignes du tableau (sur 26) (route, gardes, cadence, spécimen, filigrane, avoir, `classify`, assainissement, audit) | ✔ | — |
| Mutations : table des `kind` et repli, langue, double clic, réponse perdue, `INVOICE_NOT_PDF_READY` à l'écran, `timeoutMs` | — | ✔ |
| Recette visuelle (1) à (12), Mailpit (4 bis) compris | — (aucun contrôle visible) | ✔ |
| Gates : backend complet, gate ciblé des binaires de la route | ✔ | — |
| Gates : frontend, E2E de la spécification neuve | — | ✔ |
| E2E complet au dernier commit de code (`CLAUDE.md`) | ✔ (non-régression) | ✔ |
| Notes de version (les deux puces) | — | ✔ |
| Change Log de la 66-1 (P1, P2) | conservé dans `66-1-email-essai.md` | conservé dans `66-1-email-essai.md` |

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- **2026-11-28 — Création par découpage de la 66-1** (décision du Project Lead du 2026-11-28). Le texte vient de `66-1-email-essai.md` au commit `a4d370d3e` (F12, AC15, AC16, la partie manuels d'AC17, tâches 9 à 11, trois mutations, recette visuelle, D7, notes de version), après les validations P1 et P2 de la 66-1, dont l'historique reste au Change Log de cette fiche. Répartition au tableau ci-dessus ; numéros de la 66-1 conservés. **Fiche neuve pour la validation : prochaine passe P1**, complète, contexte frais.
- **2026-11-28 — Validation P1 (Opus) : 0/1/2/11, remédiée.** Rapport : `kesh-gate-logs/e66/66-1/66-1b-validation-p1.md`. Prémisses relues au code avant remède. H1 : le cas « société sans NPA » sort de l'E2E (AC16), couvert par AC15 et AC4 (b) de la 66-1a ; la capture (10) se prend sur une installation jetable par une requête SQL écrite dans la fiche ; aucun preset ajouté à la 66-1a (arbitrage de l'orchestrateur). M1 : table des `kind` comparée aux sept valeurs écrites en dur, libellé de repli testé. M2 : `language: 'DE'` vérifié au Vitest, préfixe d'objet de-CH à l'E2E. L1 : `retry: false` retiré (un `POST` n'est pas rejoué), délai `EMAIL_TEST_TIMEOUT_MS` de 40 s, réponse perdue décrite. L2 : clé `tooltip-smtp-not-configured`, issue DRY pour la facture. L3 : clés `error-smtp-failure-<kind>`. L4 : e-mail posé au montage. L5 : promesse pendante. L6 : contrôle des manuels DE/IT/EN sans objet (README seul). L7, L8 : AC17 (b) complété. L9 : phrase de F12 nuancée. L10 : captures (11) et (12), QR-IBAN SIX, rendu en texte. **L11 non traité ici** : la table de `epic-66-administration-menu.md` (ligne 32) nomme encore `66-1-email-essai`, fichier hors du périmètre de cette remédiation, laissé à l'orchestrateur. Statut inchangé : `drafted`. Prochaine passe : P2, modèle différent d'Opus.
