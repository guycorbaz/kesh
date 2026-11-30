# Validation P2 de la fiche 66-1 (e-mail d'essai, #1771) — prompt

Tu fais la **passe P2 de validation** de la fiche `_bmad-output/implementation-artifacts/66-1-email-essai.md`, dans le
worktree `/home/gcorbaz/devel/kesh-66-1` (workflow `bmad-create-story`, mode *validate* : `.claude/skills/bmad-create-story/`).
Contexte frais : tu n'as pas écrit cette fiche. Lis `CLAUDE.md`, `docs/agents-orchestration.md` § 6, l'issue #1771
(`gh issue view 1771 --comments`), et les issues #1772 et #1773.

## Interdits

Lecture seule : tu n'écris **que** ton rapport. Aucune modification de fichier du dépôt, aucun commit, aucun push, aucune
commande `gh` qui écrit, aucun `scripts/prepare-release.sh` ni script mutant, aucun build, test, `npm`, `cargo`, `docker`.
Lecture : fichiers, `git log`/`git show`/`git grep`, `gh issue view`, sources des dépendances (`~/.cargo/registry/src/`).

## Axes (tous à exercer, et à déclarer exercés ou non)

1. **Décisions D7 à D10 du Project Lead (2026-11-28)** : le corps de la fiche (F5, F6, F8, AC7, recette visuelle, tâches)
   les suit-il ? En particulier, D8 : l'en-tête réel de la société sur le spécimen, et **jamais** son IBAN ni son QR-IBAN.
   Que devient une société sans adresse complète ? Et D10 : la classification et l'assainissement sont-ils réemployables
   par #1772 ?
2. **Prémisses au code** : chaque site cité (`fichier:ligne`) existe et dit ce que la fiche affirme (`grep -nF`). Pour lettre
   (F7, F8), lis sa source : ce qu'elle expose vraiment d'une erreur, et ce qu'elle rend en `test_connection()`. D9 : peut-on
   nommer l'expéditeur ou le destinataire refusé sans second client ?
3. **Sécurité** : aucun secret dans la réponse, l'audit ou le journal (F9, AC11) ; route réservée à l'Administrateur et
   fermée aux clés ; pas de relais ouvert (aucun texte libre) ; cadence (F4, AC13).
4. **« Rien n'est écrit dans les livres »** (AC9) : la mesure prouve-t-elle quelque chose (sonde positive) ?
5. **AC et tests** : chacun vérifiable, avec un test qui **rougirait** sur une mutation nommée ; inventaire des **sites non
   résolus** (règle 7 de `classify`, autres usages des fonctions touchées).
6. **Rendu des factures inchangé** (F6) : le partage du corps de `generate_qr_bill_pdf_with_date` laisse-t-il les PDF octet
   pour octet identiques ?
7. **Manuel** : `docs/manual/` contre la fiche et le code, **PDF compris**, aplati avant de greper
   (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) ; `docs/api-external.md` ; les documents pour l'utilisateur ne nomment que
   des numéros de release (« depuis la v0.20.2 » est à confirmer au tag).
8. **Règle de splitting**, recette visuelle (Mailpit sur idefix, `kesh-gate-logs/serveur/installation.md`), gates, décomptes
   recomptés.

## Rapport

`/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1-validation-p2.md` : findings numérotés avec sévérité (CRITICAL, HIGH,
MEDIUM, LOW), chacun avec sa preuve (`grep -nF` copié ou extrait cité) et le correctif proposé ; puis le décompte par
sévérité ; puis la liste des **axes exercés et non exercés**. Un « 0 finding » sans cette liste ne compte pas. Réponds par
le décompte et les findings au-dessus de LOW, en une ligne chacun.

## Contexte de la P2

La P1 (Sonnet) a rendu 0/4/6/6, remédiée au commit `4bae5e2bf` (rapport : `/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1-validation-p1.md`). Passe complète en contexte frais : vérifie que la remédiation tient — échéance `avec_echeance` (10 s + 15 s) et `tokio::spawn` ; spécimen à l'en-tête réel sans IBAN ni QR-IBAN ni lecture de `bank_accounts` (`creancier_de_la_societe` extrait de `build_qrbill_inputs`) ; `rustls` sans `aws-lc-rs` ; pièces neutres de `mail/` réemployables par #1772 et #1784 ; `400 INVOICE_NOT_PDF_READY` ; filigrane prouvé par `operations()`/`Tm` ; faux serveur dans `tests/common/` — et cherche ce que la P1 n'a pas vu. Signale tout défaut qui naîtrait d'un correctif précédent (signal de recyclage). Mailpit est relancé sur idefix avec l'authentification acceptée (`kesh-gate-logs/serveur/installation.md`).
