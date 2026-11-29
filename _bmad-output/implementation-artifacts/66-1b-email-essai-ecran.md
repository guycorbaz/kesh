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
12. **Manuels.** `docs/manual/fr/admin-manual.tex:1415` § *Envoi de factures par e-mail* (`sec:invoice-email` ; *Activation*, *Identité d'expédition*, *Garanties et limites*, note « remise au serveur SMTP ») ; `user-manual.tex:1742` § `sec:envoi-email` (astuce « Bouton grisé avec une infobulle ? », `:1780`). Les manuels DE/IT/EN n'ont **pas** de section SMTP (`grep -l 'KESH\\_SMTP\\_FROM' docs/manual/{de,it,en}/*.tex` : vide) — rien à y écrire.

- **Gardes du frontend** (partie frontend de l'item 9 de la 66-1a) : `src/lib/shared/i18n-keys.test.ts` (`sitesTotal: 3985`, `:1300`, et ses autres compteurs), `src/lib/shared/i18n-libelle-en-dur.test.ts` (une fonction `*Label`/`*Text`/`*Display` qui rend un littéral sans `i18nMsg` rougit), `npm run lint-i18n-ownership` (préfixe du domaine : `settings-*` dans `features/settings/`).

## Décisions de la fiche

F1 à F11 sont dans la fiche de la 66-1a ; le contrat consommé est celui de F2 et F11.

- **F12 — L'écran.** Composant neuf `frontend/src/lib/features/settings/EmailTestSection.svelte` (+ `EmailTestSection.test.ts`), rendu par `settings/+page.svelte` **`{#if isAdmin}`**, juste après la section *Modèles d'e-mail* ; appel `sendTestEmail(req)` dans `settings.api.ts`, **avec un délai explicite** `timeoutMs: LONG_OPERATION_TIMEOUT_MS` et `retry: false` (précédent `features/admin-backup/backup-schedule.api.ts:103-104`) : le délai par défaut du client (`REQUEST_TIMEOUT_MS = 30_000`, `api-client.ts:42`) laisse trop peu de marge à un essai de 25 s plus le rendu et l'audit, et son dépassement bascule l'écran en « serveur dégradé » (`apiHealth.setDegraded()`) ; un nouvel essai automatique enverrait un second courriel, types dans `settings.types.ts`. Contenu : titre « E-mail d'essai », phrase d'aide (vérifie la configuration de l'envoi ; rien n'est écrit dans les livres ; la pièce jointe est un spécimen à l'en-tête de la société ; le compte bancaire n'est pas vérifié, F2), champ adresse prérempli (F3), sélecteur de langue (FR, DE, IT, EN ; défaut : langue de l'instance), bouton « Envoyer un e-mail d'essai ». Pendant la requête : bouton désactivé et libellé « Envoi… » (un second clic ne part pas). Résultat : `delivered` → avis de succès « Remis au serveur d'envoi pour <adresse> » + rappel « ce n'est pas un accusé de réception : un rebond n'arrive pas dans Kesh » ; `failed` → message par `kind` (sept libellés, table fermée appelant `i18nMsg`), code SMTP s'il existe, « temporaire » si `temporary`, réponse du serveur. `RATE_LIMITED` → « Un essai vient d'être envoyé ; patientez une trentaine de secondes avant de recommencer. » ; `VALIDATION_ERROR` → le message du serveur ; `SMTP_NOT_CONFIGURED` → le même texte que l'infobulle ; **`INVOICE_NOT_PDF_READY`** (société incomplète, F2, D8 « un message clair ») → une phrase localisée « Le spécimen n'a pas pu être construit avec les données de la société : aucun e-mail n'est parti. » (clé `settings-email-test-company-incomplete`), suivie du message du serveur, qui nomme le champ **et** dit déjà où le corriger (« … Complétez-la dans Paramètres → Organisation … », `invoice-pdf-error-empty-company-postal-code` et voisines, `messages.ftl:1030-1043` : on ne le redit pas) ; sans texte de succès ni d'échec du transport. Un code d'erreur que la section ne connaît pas affiche le message du serveur (repli générique du client). SMTP non configuré (`!featureFlags.smtpConfigured`) : bouton grisé dans un `<span>` porteur d'une infobulle, **même texte** que l'envoi de facture, sous une clé du domaine (`settings-email-test-smtp-tooltip`, `lint-i18n-ownership`). Toutes les clés `settings-email-test-*`, quatre locales.

## Critères d'acceptation

AC1 à AC14 et AC17 (a) sont dans la fiche de la 66-1a.

**L'écran**

- **AC15 (F12).** Vitest (`EmailTestSection.test.ts`, API simulée) : adresse préremplie par l'e-mail de la société, vide sans lui ; langue par défaut = langue de l'instance ; bouton grisé + infobulle quand `smtpConfigured` est faux ; **un double clic n'appelle l'API qu'une fois** ; message de succès et rappel « pas un accusé de réception » ; pour **chacun des sept `kind`**, un message propre (la table couvre exactement l'union TypeScript des `kind`, test d'égalité dans les deux sens) ; code SMTP, mention « temporaire », réponse du serveur affichés ; messages de `RATE_LIMITED`, `VALIDATION_ERROR`, `SMTP_NOT_CONFIGURED` et **`INVOICE_NOT_PDF_READY`** (phrase « Le spécimen n'a pas pu être construit… » puis message du serveur, affiché tel quel ; aucun avis de succès) ; `sendTestEmail` passe `timeoutMs: LONG_OPERATION_TIMEOUT_MS` et `retry: false` (test de `settings.api.ts`). Page : la section n'est rendue que pour l'Administrateur (`settings-page.test.ts` : Comptable et Consultation ne la voient pas ; sonde positive : l'Administrateur la voit).
- **AC16 (E2E).** `frontend/tests/e2e/settings-email-test.spec.ts`, contre le `MockMailer` du mode test : l'Administrateur ouvre *Paramètres*, voit l'adresse préremplie, choisit DE, envoie ; l'écran dit « remis au serveur d'envoi » ; `GET /api/v1/_test/sent-emails` montre un courriel à l'adresse saisie, objet préfixé, pièce jointe `kesh-specimen.pdf` non vide ; un second clic immédiat affiche le message de cadence et n'ajoute aucun courriel ; un Comptable ne voit pas la section ; société sans NPA (posée par `PUT` de la société dans le montage du test, puis rétablie) : l'écran affiche la phrase « Le spécimen n'a pas pu être construit… » et le message du serveur qui nomme le NPA et renvoie à *Paramètres → Organisation*, et `sent-emails` reste inchangé.

**Documentation**

- **AC17 (b).** `admin-manual.tex` § *Envoi de factures par e-mail* : sous-section neuve « Vérifier la configuration : l'e-mail d'essai » — où (*Paramètres*, Administrateur), ce qui part (modèle de la langue choisie, spécimen sans valeur), ce qui n'est **pas** fait (rien dans les livres, aucun numéro), le résultat (« remis au serveur d'envoi » n'est pas un accusé de réception), la table des sept messages d'erreur et ce que chacun invite à vérifier (`KESH_SMTP_HOST`/`PORT`, `KESH_SMTP_TLS`, `USER`/`PASSWORD`, `FROM` et le domaine du relais), pour « délai dépassé », « vérifiez le port : 465 (TLS implicite) n'est pas pris en charge, utilisez 587 (STARTTLS) » (`smtp.rs:71-79` : `starttls_relay` ou `builder_dangerous`, jamais `relay` ; sur 465, client et serveur s'attendent jusqu'à l'échéance), ce que **l'essai ne vérifie pas** — **le compte bancaire** : une société sans compte bancaire principal passe l'essai, alors qu'une vraie facture serait refusée (« compte bancaire principal absent ») ; le spécimen porte un QR-IBAN d'exemple (D8) —, la cadence (un essai par 30 secondes), le redémarrage nécessaire après un changement de `KESH_SMTP_*`, la durée possible (au plus environ 25 secondes si le serveur ne répond pas : 10 s pour la connexion, 15 s pour l'envoi), l'en-tête réel de la société sur le spécimen avec un QR-IBAN d'exemple voulu (D8 : la QR ne se paie pas, et le compte bancaire de la société n'est jamais lu), le refus d'une société à l'adresse incomplète (le même qu'à l'envoi d'une facture), la trace `admin.email_test` ; ajout à *Garanties et limites* (l'essai n'entame pas les 20 envois). `user-manual.tex` § `sec:envoi-email` : l'astuce « Bouton grisé » renvoie aussi à l'e-mail d'essai de l'administrateur. `docs/api-external.md` : AC17 (a), dans la 66-1a. PDF des manuels **non commités** (régénérés à la release). Le manuel est vérifié contre le code, PDF compris, aplati (`pdftotext … - | tr '\n' ' ' | tr -s ' '`).

## Tâches

Les tâches 1 à 7, la partie serveur de la tâche 8 et `docs/api-external.md` (tâche 11) sont dans la fiche de la 66-1a.

8. **i18n de l'écran** (`crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`, chaque locale dans le bloc de l'Epic 66) : les clés d'écran `settings-email-test-*`, dont `settings-email-test-smtp-tooltip` et `settings-email-test-company-incomplete`.
9. **Frontend** : `EmailTestSection.svelte` + test, `settings.api.ts` (+ test), `settings.types.ts`, `settings/+page.svelte`, `settings-page.test.ts` ; recompte de `i18n-keys.test.ts` depuis la source ; `npm run lint-i18n-ownership`.
10. **E2E** : `settings-email-test.spec.ts` (AC16).
11. **Documentation** (AC17) ; **recette visuelle** ; **notes de version** ci-dessous. **Feuille de route** : rien à écrire dans la story — la table de `README.md` ne porte que des releases publiées (vérifié le 2026-11-28 : aucune ligne « à venir », aucune ligne pour la v0.20.2), et `website/roadmap.html` ne promet rien qui ne soit dans `main` ; la ligne de la release s'écrit à l'intégration (audit de release, `CLAUDE.md` § *Documentation à synchroniser*). Si l'Epic 66 change cette convention au kickoff, la tâche se rouvre.

## Tests et mutations (récapitulatif)

Les mutations du serveur sont dans la fiche de la 66-1a.

| Mutation | Test qui doit rougir |
|---|---|
| table des libellés d'échec amputée d'un `kind` | AC15 (égalité des ensembles) |
| `INVOICE_NOT_PDF_READY` non traité par la section | AC15, AC16 |
| `sendTestEmail` sans `timeoutMs` ni `retry: false` | AC15 (test de `settings.api.ts`) |

## Recette visuelle (thème clair, base de démonstration, captures hors dépôt dans `$GATE_LOGS/e66/`)

Sur une installation **jetable** (jamais la base du NAS), captures jointes au Dev Agent Record et au prompt de la revue de code : (1) section *E-mail d'essai* au repos, adresse préremplie ; (2) pendant l'envoi (« Envoi… ») ; (3) succès ; (4) échec réel `unreachable` — backend lancé **hors** mode test avec `KESH_SMTP_HOST=127.0.0.1` et un port fermé, ce qui donne une vraie erreur du transport sans aucun serveur à installer ; (4 bis) **envoi réel réussi contre Mailpit sur idefix (D7)**, backend lancé **hors mode test** (sous `KESH_TEST_MODE`, le `MockMailer` remplace le `SmtpMailer`, `main.rs:362-375` : aucun e-mail réel ne part — vrai aussi de la capture (4)), et sur idefix même ou depuis la station par le tunnel (`ssh -N -L 1025:127.0.0.1:1025 -L 8025:127.0.0.1:8025 kesh-runner`, `kesh-gate-logs/serveur/installation.md:19-21` : Mailpit est lié à l'interface locale d'idefix) : `KESH_SMTP_HOST=127.0.0.1`, `KESH_SMTP_PORT=1025`, `KESH_SMTP_TLS=false`, `KESH_SMTP_USER` et `KESH_SMTP_PASSWORD` **factices** (Kesh pose toujours des `Credentials` ; Mailpit, relancé le 2026-11-28 avec `MP_SMTP_AUTH_ACCEPT_ANY=1` et `MP_SMTP_AUTH_ALLOW_INSECURE=1`, annonce désormais `AUTH LOGIN PLAIN` à l'EHLO et accepte tout identifiant — sans ces deux variables, lettre échouait en `authRejected`, « No compatible authentication mechanism ») ; captures de l'écran de succès et du message reçu dans Mailpit (objet préfixé, pièce jointe `kesh-specimen.pdf`, en-tête de la société de démonstration sur le spécimen) ; (5) message de cadence ; (6) SMTP non configuré : bouton grisé et infobulle ouverte ; (7) section absente pour un Comptable ; (8) le PDF spécimen ouvert (première page entière, filigrane et section de paiement visibles) ; (9) la ligne du journal d'audit ; (10) société de démonstration sans NPA : phrase « Le spécimen n'a pas pu être construit… » et message du refus `INVOICE_NOT_PDF_READY`, qui renvoie à *Paramètres → Organisation*. La capture (8) montre aussi le texte de l'en-tête et de la facture **en noir** sous le filigrane gris (H1-P2).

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
| Mutations : table des `kind`, `INVOICE_NOT_PDF_READY` à l'écran, `timeoutMs`/`retry` | — | ✔ |
| Recette visuelle (1) à (10), Mailpit (4 bis) compris | — (aucun contrôle visible) | ✔ |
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
