# Validation P2 de la fiche 66-1b (e-mail d’essai, écran, #1771) — prompt

Tu fais la **passe P2 de validation** de la fiche `_bmad-output/implementation-artifacts/66-1b-email-essai-ecran.md`, dans le
worktree `/home/gcorbaz/devel/kesh-66-1b` (workflow `bmad-create-story`, mode *validate* : `.claude/skills/bmad-create-story/`).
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

`/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1b-validation-p2.md` : findings numérotés avec sévérité (CRITICAL, HIGH,
MEDIUM, LOW), chacun avec sa preuve (`grep -nF` copié ou extrait cité) et le correctif proposé ; puis le décompte par
sévérité ; puis la liste des **axes exercés et non exercés**. Un « 0 finding » sans cette liste ne compte pas. Réponds par
le décompte et les findings au-dessus de LOW, en une ligne chacun.

## Contexte

La 66-1 a été **découpée** (décision du Project Lead du 2026-11-28). La 66-1b porte l'écran des paramètres (F12), le Vitest, l'E2E (AC15, AC16), les manuels (AC17 b), la recette visuelle (Mailpit compris) et les notes de version ; elle consomme le contrat de la 66-1a (`66-1a-email-essai-backend.md`, même dossier) sans le recopier. Première passe de cette fiche : vérifie qu'elle tient seule, que chaque élément qui lui revient est là, qu'elle ne redéfinit pas le contrat du serveur, et le reste des axes. Le worktree est `/home/gcorbaz/devel/kesh-66-1b`.

## Contexte de la P2

La P1 (Opus) a rendu 0/1/2/11, remédiée au commit `ebf8a54b3` (rapport `66-1b-validation-p1.md`, même dossier de journaux). Passe complète en contexte frais : vérifie que la remédiation tient (cas « société sans NPA » hors de l'E2E et capture (10) par SQL sur installation jetable ; table des `kind` comparée aux sept valeurs écrites et repli `settings-email-test-kind-unknown` ; langue `DE` prouvée par Vitest et par l'E2E ; `EMAIL_TEST_TIMEOUT_MS = 40_000` et « résultat inconnu » ; clés `tooltip-smtp-not-configured` et `error-smtp-failure-<kind>` et le lint d'ownership ; réponse du serveur rendue en texte) et cherche ce que la P1 n'a pas vu. Note : la remédiation a été écrite par un script et non par Edit — relis la fiche entière pour une coupure ou un doublon accidentel.
