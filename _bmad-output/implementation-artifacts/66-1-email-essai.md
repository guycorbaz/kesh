# Story 66-1 : L'e-mail d'essai — vérifier la configuration de l'envoi des factures (#1771)

Status: split

<!-- Fiche écrite par bmad-create-story le 2026-11-28 (Opus 5.5), validée en P1 (Sonnet) et P2 (Opus), puis découpée le 2026-11-28 par décision du Project Lead. Page de renvoi : le texte vit dans les deux fiches ci-dessous ; le Change Log de la 66-1 reste ici. Le texte complet avant découpage se lit au commit `a4d370d3e`. -->

## Renvoi

La story 66-1 est **découpée** (décision du Project Lead du 2026-11-28, sur le signal de recyclage de la validation P2 : H1 et M3 nés de la remédiation de la P1), selon le repli que la fiche prévoyait :

- **[66-1a — le serveur](66-1a-email-essai-backend.md)** : `kesh-qrbill` (filigrane), le spécimen, `entete_de_la_societe` et `adresse_qr_du_creancier` (l'avoir compris), la route, le transport et son échéance, la classification et l'assainissement dans `mail/`, l'audit, `docs/api-external.md`, et leurs tests. Testable par l'API seule. Validation : reprend à la **P3 (Sonnet)**.
- **[66-1b — l'écran](66-1b-email-essai-ecran.md)** : la section des paramètres, le Vitest, l'E2E, les manuels, la recette visuelle complète (Mailpit compris) et les notes de version. **Dépend de la 66-1a.** Validation : fiche neuve, commence à la **P1**.

**Décision sur M1 de la P2 (D9)** : on garde le chemin d'envoi des factures et le message commun, ce qui rend l'essai plus probant ; la distinction entre expéditeur, destinataire et contenu par `AsyncSmtpConnection` est renvoyée à #1772. D9 est réécrite dans la fiche de la 66-1a.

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

## Change Log

- **2026-11-28 — Validation P1 (Sonnet) : 0/4/6/6, remédiée.** Rapport : `kesh-gate-logs/e66/66-1/66-1-validation-p1.md` (CRITICAL 0, HIGH 4, MEDIUM 6, LOW 6). Chaque prémisse a été relue au code ou à la source de la dépendance avant remédiation (lot unique, Opus, fiche seule) :
  - **H1** confirmé (`lettre-0.11.23/src/transport/smtp/client/async_net.rs:171-172` : seul emploi du délai, autour de la connexion ; `async_connection.rs` sans délai de lecture) → prémisse corrigée, échéance de Kesh partagée dans `mail/` (`avec_echeance`, 10 s + 15 s < 30 s de cadence), transport et audit sous `tokio::spawn`, AC10 (deux cas de serveur muet), AC17 (« au plus environ 25 secondes ») ; l'envoi des factures et des rappels relève de **#1784** (P2).
  - **H2** confirmé (`invoice_pdf_service.rs:353-385`, `:501-510`) → F6, AC7 (c), tâche 3 et mutations réécrits selon D8 : en-tête réel (nom, adresse, IDE, téléphone, e-mail, site), jamais l'IBAN ni le QR-IBAN, `bank_accounts` jamais lu ; construction du créancier **extraite** de `build_qrbill_inputs` (`creancier_de_la_societe`), non recopiée.
  - **H3** confirmé (`rustls-0.23.46/Cargo.toml` : `default = ["aws_lc_rs", …]` ; `Cargo.lock` : `ring` seul, `:3476`) → `default-features = false, features = ["std"]` (`std` nécessaire : `impl std::error::Error`, `error.rs:1024-1025`), contrôle `cargo tree -i aws-lc-rs` vide.
  - **H4** confirmé (`smtp.rs` : erreur aplatie en `String`) → pièces neutres dans `mail/` (`SmtpFailure`, `classify(Option<SmtpPhase>, …)` avec règles sans phase, `TexteServeurBrut` non sérialisable, `SecretsSmtp`, `assainir`), envoi des factures **non réécrit** ; nouvelle section « Ce qui reste à #1772 et #1784 ».
  - **M1** confirmé (`adresse_complete`, `:975` ; `INVOICE_NOT_PDF_READY` = 400, `errors.rs:3110`) → **400 `INVOICE_NOT_PDF_READY`** tranché (même cause, même message qu'une facture ; aucun code neuf), rendu complet **avant** la cadence (créneau non consommé), AC4 (b), mutation « repli inventé ».
  - **M2** : constat de l'orchestrateur (Mailpit relancé avec `MP_SMTP_AUTH_ACCEPT_ANY=1` et `MP_SMTP_AUTH_ALLOW_INSECURE=1`, EHLO `AUTH LOGIN PLAIN`) → recette D7 écrite (4 bis), identifiants factices.
  - **M3** confirmé (`empreinte.rs:83-100`, comparateur gelé) → AC7 (b) par `operations()` et le `Tm` ; filigrane en `TranslateRotate`, dessiné avant le contenu ; mutation y = 50 mm.
  - **M4** → AC9 : liste du dossier identique et non vide, sonde positive.
  - **M5** confirmé (`provider_accept.rs:470-492`) → F1 prescrit l'extracteur à rejet converti ; AC3 gagne corps non JSON, `Content-Type` absent, corps vide, et l'enveloppe.
  - **M6** → faux serveur dans `tests/common/faux_serveur_smtp.rs`, `tests/mail_classify.rs`, `SmtpMailer::pour_test` `pub` `#[doc(hidden)]`, `Config::with_smtp_for_test` (`from_fields_for_test` pose `smtp_password: None`, `config.rs:555`).
  - **L1** : la capture existe (`tests/common/capture_trace.rs`, avec témoin) → AC11 l'emploie ; F9 (e) garantit le journal par le type. **L2** confirmé (`docs/api-external.md:82`) → § 4 seulement, rien au § 7. **L3** → renvois « voir Questions » remplacés par D9/D10, en-tête mis à jour. **L4** → « empreinte identique » ; recompte : 47 lignes dont la définition, 46 sites. **L5** → clé en fin des deux tableaux, test d'appariement. **L6** → vérifié : la feuille de route du `README.md` ne porte que des releases publiées ; rien à écrire dans la story (tâche 11).
  - Recompte : 16 findings (4 + 6 + 6), tous remédiés dans la fiche ; aucun reclassé en dette. Statut inchangé. Passe suivante attendue (contexte frais, Opus ↔ Sonnet : **Opus**).
- **2026-11-28 — Validation P2 (Opus) : 0/1/5/9, remédiée hors M1 ; recyclage déclaré au Project Lead.** Rapport : `kesh-gate-logs/e66/66-1/66-1-validation-p2.md` (CRITICAL 0, HIGH 1, MEDIUM 5, LOW 9 ; 15 findings). **Signal de recyclage** : H1 et M3 naissent des remédiations de la P1 (M3-P1 et M1-P1), à sévérité maximale égale (HIGH) ; déclaré au Project Lead par l'orchestrateur avec la question du découpage de repli (66-1a / 66-1b), **non tranché ici**. **M1** (D9 : distinguer l'expéditeur du destinataire par `AsyncSmtpConnection`, publique dans lettre) est posé au Project Lead et **laissé intact** dans la fiche. Prémisses relues au code avant remédiation (lot unique, Opus, fiche seule) :
  - **H1** confirmé (`kesh-qrbill/src/pdf.rs` : `set_fill_color` seulement `:1838` à `:1914`, section de paiement) → filigrane encadré par `q`/`Q`, couleur dans l'encadrement ; AC7 (b) rejoue la couleur en vigueur au premier `Tj` du contenu ; mutation « `Q` retiré » ; capture (8) du texte en noir.
  - **M2** confirmé (`async_transport.rs:496`, la phase B s'authentifie à nouveau) → règle 4 (et règle 3) dans toutes les phases et sans phase, alignée sur #1772 ; F9 (a) suit ; AC10 : `535` en phase B, `530` au `MAIL FROM`, `530` sans phase.
  - **M3** → F12 (`INVOICE_NOT_PDF_READY` : phrase localisée `settings-email-test-company-incomplete` puis message du serveur, qui renvoie déjà à *Paramètres → Organisation*, `messages.ftl:1030-1043`), AC15, AC16, capture (10).
  - **M4** confirmé (`credit_notes.rs:229-254`, `:252`) → **tranché : scission** en `entete_de_la_societe` (facture, avoir, spécimen) et `adresse_qr_du_creancier` (facture, spécimen), l'avoir branché dans la story (DRY ; même crate, aucun module de plus ; rendu gardé par `golden_test.rs`) plutôt qu'un angle mort.
  - **M5** → AC9 mesure toutes les tables, `audit_log` comprise, témoin `tables.len() > 40` ; seul écart admis : `audit_log` à n + 1 (sommes et `AUTO_INCREMENT`).
  - **Société sans compte bancaire** (réponse du rapport, non comptée) : écrite en F2, en F12 (phrase d'aide) et au manuel d'administration (AC17).
  - **L1** confirmé (`async_connection.rs:399`) → règle 6 « incomplete response », règle 7 réduite à l'écriture sur connexion fermée, cas « fermeture sans bannière → `other` » à AC10. **L2** → AC17 : port 465 non pris en charge (`smtp.rs:71-79`). **L3** → recette (4 bis) hors mode test (`main.rs:362-375`) et par le tunnel (`installation.md:19-21`). **L4** → AC7 (c) : `assert_ne!` contre l'exemple de SIX, IBAN cherché groupé et compact. **L5** → `build_outgoing_message` avant la phase A, sortie `Result<Result<(), SmtpFailure>, AppError>`. **L6** → ordre des couches corrigé (`lib.rs:583-589`), `AppState` à `lib.rs:69`. **L7** → audit dans la tâche dit sans précédent, AC14 « client abandonné » et sa mutation. **L8** → F12 : `timeoutMs: LONG_OPERATION_TIMEOUT_MS`, `retry: false`. **L9** → faux serveur scripté par connexion (deux par essai, `NOOP`, `QUIT`).
  - Recompte : 15 findings (1 + 5 + 9) ; 14 remédiés, 1 au Project Lead (M1) ; aucun reclassé en dette. Statut `drafted`. Passe suivante (contexte frais, Opus ↔ Sonnet : **Sonnet**), après les réponses du Project Lead sur M1 et le découpage.
- **2026-11-28 — Découpage en 66-1a et 66-1b** (décision du Project Lead du 2026-11-28). Le texte de la fiche, au commit `a4d370d3e`, est réparti sans perte ni doublon entre `66-1a-email-essai-backend.md` et `66-1b-email-essai-ecran.md` (tableau de répartition ci-dessus, numéros conservés) ; cette fiche devient une page de renvoi, statut `split`. M1 de la P2 résolu par décision (D9 réécrite dans la 66-1a). La 66-1a reprend la boucle à la P3 (Sonnet) ; la 66-1b commence à la P1.
