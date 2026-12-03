# Validation P8 de la fiche 66-1a (e-mail d’essai, serveur, #1771) — prompt

Tu fais la **passe P8 de validation** de la fiche `_bmad-output/implementation-artifacts/66-1a-email-essai-backend.md`, dans le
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

`/home/gcorbaz/devel/kesh-gate-logs/e66/66-1/66-1a-validation-p8.md` : findings numérotés avec sévérité (CRITICAL, HIGH,
MEDIUM, LOW), chacun avec sa preuve (`grep -nF` copié ou extrait cité) et le correctif proposé ; puis le décompte par
sévérité ; puis la liste des **axes exercés et non exercés**. Un « 0 finding » sans cette liste ne compte pas. Réponds par
le décompte et les findings au-dessus de LOW, en une ligne chacun.

## Contexte de la P3

La 66-1 a été **découpée** (décision du Project Lead du 2026-11-28) : la 66-1a porte le serveur (route, spécimen, transport et échéance, classification et assainissement dans `mail/`, audit, `entete_de_la_societe` et l'avoir, `docs/api-external.md`) ; l'écran, l'E2E et les manuels sont à la 66-1b. P1 (Sonnet, 0/4/6/6) et P2 (Opus, 0/1/5/9) ont été remédiées sur la 66-1 (rapports `66-1-validation-p1.md` et `-p2.md` dans ce dossier) ; le découpage est au commit `3ff6bbb5f`. Décision sur M1 : le chemin d'envoi des factures et le message commun sont gardés (piste `AsyncSmtpConnection` renvoyée à #1772). Passe complète en contexte frais : vérifie la remédiation de la P2 (filigrane `q`/`Q` et l'assertion de couleur, codes d'authentification dans toutes les phases, `INVOICE_NOT_PDF_READY`, scission `entete_de_la_societe` / `adresse_qr_du_creancier` et le rendu inchangé des avoirs, mesure d'AC9 sur toutes les tables), que la 66-1a tient seule (aucun AC ni tâche orphelin, rien qui dépende de l'écran) et cherche ce que les passes n'ont pas vu. Les axes du manuel ne portent que sur `docs/api-external.md` (les manuels vont à la 66-1b).

## Contexte de la P6

P3 (Sonnet 0/1/3/8), P4 (Opus 0/1/2/2) et P5 (Sonnet 0/0/2/13) ont relevé un recyclage récurrent sur la classification des refus SMTP. **Décision du Project Lead du 2026-11-28 (D11) : simplification** — un titre en clair par `kind`, puis toujours la réponse du serveur assainie comme détail technique ; `authRejected` pour le seul 535 ; tout autre code en `serverRejected` / `sendRejected` ; STARTTLS et « authentication mechanism » en `tls` ; délai dépassé à message fixe ; contrat F11 inchangé de forme. Remédiation au commit `8076f7f5b`. Passe complète en contexte frais : vérifie que la simplification est appliquée partout (F7, F8, F9, F11, AC10 à AC12, mutations, sans reste de l'ancienne liste de codes), que les titres sont **lisibles par l'utilisateur** et disent quoi vérifier, que l'assainissement couvre tous les codes, et cherche ce que les passes n'ont pas vu. Plafond de huit passes : c’est la HUITIÈME ET DERNIÈRE ; la P7 (Sonnet, 0/0/2/14) a été remédiée au commit `015594fb8` (entrées `<a@b.ch>` et `Nom<a@b.ch>` d’AC3, cas nominal d’AC10 contre le faux serveur, `phase` dans `SmtpFailure` et le `WARN` d’AC12, titre de `tls` avec le certificat). Vérifie cette remédiation en priorité. Pour chaque finding au-dessus de LOW, dis s’il peut se recontrôler au premier pas du développement (clôture au plafond).
