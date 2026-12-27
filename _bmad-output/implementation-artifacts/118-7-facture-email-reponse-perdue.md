# Story 118-7 : une réponse perdue pendant l'envoi d'une facture par e-mail se dit inconnue (#2271)

Status: review

*Epic 118, story 118-7 ; issue [#2271](https://github.com/guycorbaz/kesh/issues/2271) (`bug`, **P2**, v0.31.0). **Sans migration, sans changement de l'API, sans code serveur.** Fiche rédigée le 2026-12-26 (Opus 5.6), sur le code de `main` à `d739ad788`, et sur celui des 118-1 et 118-2 (`fe1e82382`). Tout est établi par lecture ; rien n'a été rejoué.*

## Story

En tant que Comptable qui envoie une facture par e-mail,
je veux que Kesh me dise quand il ne sait pas si l'e-mail est parti, et que la fenêtre reste ouverte pendant l'envoi,
afin de ne pas envoyer deux fois la facture, ni manquer un refus.

## Dépendance et ordre

**Après la fusion des 118-1 et 118-2 dans l'epic** : elle en reprend le motif (avis, *Relire*, trois propriétés de la fenêtre), et le manuel déjà corrigé (R1844, « serveur d'envoi »).

La page `invoices/[id]/+page.svelte` est **partagée** : Epic 115 du contributeur (à venir), notre 80-5b (non développée), branche de la TVA, Epic 72. Cette story n'y touche que l'envoi par e-mail. Comparer les branches à T0.

## Prémisses vérifiées au code

Abréviations : **page** = `frontend/src/routes/(app)/invoices/[id]/+page.svelte` ; **serveur** = `crates/kesh-api/src/routes/invoice_email.rs`.

1. **Le défaut** (`handleSendEmailConfirm`, page `:1215-1281`). `TIMEOUT`, `NETWORK_ERROR`, 502 et 504 tombent dans `default` : le message s'affiche, la fenêtre reste ouverte, *Envoyer* est actif. Exact. Une exception ordinaire donne « Erreur inattendue », fenêtre ouverte.
2. **La fenêtre se ferme pendant l'envoi.** La garde `if (!o && sendEmailSubmitting) return;` (page `:2486`) ne la retient pas : la bibliothèque a déjà fermé quand elle l'appelle (118-2, prémisse 1). `SendEmailDialog` n'emploie aucune des trois propriétés. Exact. **Effet de plus** : `sendEmailOpen` est resté vrai, et le bouton n'ouvre plus rien jusqu'au rechargement, comme à la 118-2.
3. **Un 500 peut suivre un envoi réussi ; l'issue ne le dit pas.** Après l'envoi, si l'enregistrement échoue pour une autre cause que « facture disparue », le serveur rend l'erreur de base telle quelle : `Err(e) => return Err(e.into())` (serveur, `send_invoice_email`). Les rappels ont un code pour ce cas (`REMINDER_SENT_BUT_NOT_RECORDED`), la facture non. **La règle étroite de la 118-1 ne suffit donc pas ici** (D2).
4. **La facture dit elle-même si l'envoi a été enregistré** : `emailedAt`, à la microseconde (`DATETIME(6)`), change à chaque envoi, renvoi compris. L'écran n'en montre que le jour ; la comparaison doit donc se faire au code. **C'est plus sûr que pour les rappels** : Kesh peut conclure seul quand la valeur a changé.
5. **Une réponse coupée après l'en-tête rend `undefined`** (`api-client.ts`, fin de `request`). La page fait `invoice = await sendInvoiceEmail(…)` : la facture affichée deviendrait `undefined`. Le 200 prouve pourtant l'envoi.
6. **Délais** : le client attend 90 s (`EMAIL_SEND_TIMEOUT_MS`), le serveur 45 s le serveur d'envoi. Après une coupure rapide, l'e-mail peut donc encore partir pendant près d'une minute.
7. **Le serveur ne refuse pas un second envoi.** Seule la limite du nombre d'envois l'arrête.
8. **Le bloc d'erreur de la fenêtre n'a ni `role` ni repère** pour les tests.
9. *Relire* a son moteur : `rereadInvoiceAndReminders` (page `:334`), qui relit la facture et l'historique, et lève l'erreur de lecture.

## Décisions de conception

- **D1 — Une issue inconnue ferme la fenêtre, affiche un avis, relit la facture.** Même règle que la 118-1 (accord exprès du Project Lead du 2026-12-26 pour les rappels). Le texte retouché est perdu ; le manuel le dit.
- **D2 — Le prédicat est `isSettlementOutcomeUnknown`, moins deux codes** : `SMTP_SEND_FAILED`, qui a déjà sa phrase et garde la fenêtre, et `PDF_GENERATION_FAILED`, rendu avant tout envoi. La règle large vient de la prémisse 3. Conséquence : un 503 ou un 500 d'avant l'envoi ferme aussi la fenêtre, avec un avis qui dit « peut-être ». *(Décision du Project Lead du 2026-12-26.)*
- **D3 — La relecture tranche.** `emailedAt` est retenu avant l'envoi. S'il a changé après une relecture, un envoi a été enregistré : l'avis disparaît et le message habituel « Facture envoyée par e-mail » s'affiche. Sinon, l'avis reste : l'absence de changement ne prouve rien.
- **D4 — Une seule phrase d'avis**, composant `Notice`, avec *Relire* (clé existante). Placé avec les autres avis, hors de la chaîne « chargement / erreur / fiche ».
- **D5 — La première relecture est silencieuse si elle échoue. Celle de *Relire* s'annonce** par un toast : se taire laisserait croire que rien n'est parti.
- **D6 — Kesh ne bloque pas un nouvel envoi.** Un envoi réussi efface l'avis ; un refus certain le laisse.
- **D7 — Réponse vide sur un 200** : traitée comme une réussite, sans remplacer la facture affichée ; la relecture suit, comme aujourd'hui.
- **D8 — Trois propriétés sur `Dialog.Content`**, selon `submitting`, comme à la 118-2 (`escapeKeydownBehavior`, `interactOutsideBehavior`, `showCloseButton`). La garde de la page reste en ceinture, commentaire corrigé.
- **D9 — Le refus s'annonce** : `role="alert"` sur les deux blocs d'erreur, `data-testid="send-email-error"` sur celui du serveur.

**Écart déclaré à la charte (ME4, ton)** : trois phrases, et le ton `erreur` provisoire, comme à la 118-1. Le passage à `attention` se décide pour les trois stories ensemble, après la v0.30.0.

## Critères d'acceptation

1. **AC1 — issue inconnue.** Pour `TIMEOUT`, `NETWORK_ERROR`, 502, 504, 500 `INTERNAL_ERROR`, 503 et une exception ordinaire : la fenêtre se ferme ; l'avis (`data-testid="send-email-outcome-unknown"`) paraît ; la facture est relue une fois ; ni toast de réussite ni d'erreur ; un seul envoi.
2. **AC2 — envoi enregistré.** `emailedAt` relu différent de celui d'avant l'envoi, premier envoi ou renvoi du même jour : l'avis disparaît, le toast de réussite paraît, la fiche montre *Envoyée le*.
3. **AC3 — envoi non enregistré.** `emailedAt` inchangé : l'avis reste.
4. **AC4 — *Relire*** relit la facture et applique AC2 ou AC3. Son échec s'annonce et laisse l'avis.
5. **AC5 — refus certain : rien ne change.** `SMTP_SEND_FAILED`, `PDF_GENERATION_FAILED`, 422, 400 et 409 gardent leur comportement, sans avis neuf.
6. **AC6 — nouvel envoi.** Le bouton reste actif sous l'avis ; une réussite l'efface, un refus certain le laisse.
7. **AC7 — réponse vide sur un 200** : la fiche reste affichée, toast de réussite.
8. **AC8 — pendant l'envoi**, ni Échap, ni un clic au dehors ne ferment la fenêtre, et la croix est absente. Après un refus, les trois ferment de nouveau, et le bouton rouvre la fenêtre sans l'ancien message.
9. **AC9 — le refus est annoncé** (`role="alert"`).
10. **AC10 — textes** : une clé neuve dans les quatre catalogues, repli identique au français.
11. **AC11 — manuel** : les règles y sont écrites.
12. **AC12 — rien au serveur** : aucun fichier `.rs` dans le `git diff`.

## Textes (clé `invoice-send-email-outcome-unknown`)

- **fr-CH** : `Kesh n’a pas confirmé l’envoi : la facture a peut-être été envoyée. Attendez deux minutes, puis cliquez sur « Relire ». Si cet avis reste, l’e-mail a pu partir quand même : demandez au destinataire avant de renvoyer.`
- **de-CH** : `Kesh hat den Versand nicht bestätigt: Die Rechnung wurde möglicherweise versandt. Warten Sie zwei Minuten und klicken Sie dann auf «Neu lesen». Bleibt dieser Hinweis stehen, kann die E-Mail trotzdem versandt worden sein: Fragen Sie beim Empfänger nach, bevor Sie erneut senden.`
- **it-CH** : `Kesh non ha confermato l’invio: la fattura potrebbe essere stata inviata. Attendere due minuti, poi fare clic su «Rileggere». Se questo avviso rimane, l’e-mail potrebbe essere partita comunque: chiedere al destinatario prima di inviare di nuovo.`
- **en-CH** : `Kesh did not confirm the sending: the invoice may have been sent. Wait two minutes, then click “Read again”. If this notice stays, the e-mail may still have been sent: ask the recipient before sending again.`

« N'a pas confirmé » reste vrai quand Kesh a répondu par une erreur 500 ou 503.

## Tâches

- [x] **T0** — Partir de l'epic après la fusion des 118-1 et 118-2. Relire les lignes citées. Comparer la page avec les branches de la section *Dépendance*, et avec l'Epic 115 s'il est ouvert.
- [x] **T1 — Tests rouges d'abord** (commit séparé) : `invoice-send-email-unknown-page.test.ts`, à côté de la page ; patron `invoice-dialogs-reopen-page.test.ts`.
- [x] **T2 — Page** : état de l'avis, `emailedAt` retenu avant l'envoi, fonction commune de relecture.
- [x] **T3 — `SendEmailDialog.svelte`** : D8, D9.
- [x] **T4 — Commentaires** : garde de la page ; doc-comment d'`isSettlementOutcomeUnknown` (un emploi de plus, les deux codes retirés).
- [x] **T5 — Catalogue**, `sitesTotal` recompté ; `notice-inventory.test.ts` : une entrée pour la page.
- [x] **T6 — E2E**, dans `invoice-send-email.spec.ts`. **T7 — Manuel. T8 — Recette visuelle.**
- [ ] **T9 — Gates** : ciblé (`npm run check`, `lint-i18n-ownership`, vitest de la page, de `features/invoices` et de `shared`), `textes_coherents` ; complet et E2E complet au dernier commit de code.

### Tests et mutations

| Test (Vitest) | Critère | Mutation qui le rougit |
|---|---|---|
| `<cas> : la fenêtre se ferme, l'avis paraît` (sept cas) | AC1 | M1 : branche retirée ; M2 : `isUnknownOutcome` seul (500 et 503 rougissent) ; M3 : fenêtre laissée ouverte |
| `emailedAt a changé, premier envoi et renvoi du même jour` | AC2 | M4 : comparaison au jour, ou à `null` seulement |
| `emailedAt inchangé : l'avis reste` (facture déjà envoyée une fois) | AC3 | M5 : conclure dès que `emailedAt` existe |
| `Relire tranche ; son échec s'annonce` | AC4 | M6 : échec silencieux |
| `refus certain : fenêtre ouverte, aucun avis` (`SMTP_SEND_FAILED`, `PDF_GENERATION_FAILED`, 422) | AC5 | M7 : chacun des deux codes retiré de l'exception |
| `un nouvel envoi réussi efface l'avis, un refus le laisse` | AC6 | M8 : avis non effacé ; M9 : avis effacé dès le clic |
| `200 sans corps : la fiche reste` | AC7 | M10 : `invoice = undefined` admis |
| `Échap pendant l'envoi ne ferme pas ; après le refus il ferme et le bouton rouvre` | AC8 | M11 : `escapeKeydownBehavior` retiré ; M12 : `'ignore'` en permanence |
| `la croix disparaît puis revient` | AC8 | M13 : `showCloseButton` retiré |
| `le refus est annoncé` | AC9 | M14 : `role="alert"` retiré |

| Test (Playwright) | Ce qu'il prouve |
|---|---|
| réponse coupée après un envoi réussi (`route.fetch()`, puis `route.abort()`) | un seul e-mail capturé ; l'avis cède au message de réussite ; *Envoyée le* paraît |
| 504 avant le serveur | aucun e-mail ; l'avis reste ; un nouvel envoi réussit et l'efface |
| clic hors de la fenêtre pendant l'envoi | la fenêtre reste ; M15 : `interactOutsideBehavior` retiré |

Quinze mutations.

## Manuel

`docs/manual/fr/chapitres/utilisateur/facturation.tex`, § `sec:envoi-email`, « Règles et limites », après R1844, avec les premiers marqueurs `R` libres :

> Si Kesh ne confirme pas l'envoi (coupure du réseau, attente trop longue, erreur interne du serveur), la fenêtre se ferme, un texte retouché est perdu, et un avis le dit. Un échec d'envoi annoncé comme tel laisse au contraire la fenêtre ouverte, votre texte avec. Il s'affiche aussi quand rien n'est parti. Kesh relit alors la facture~: si un envoi y a été enregistré depuis l'ouverture de la page, l'avis disparaît. Sinon, attendez deux minutes, puis cliquez sur \emph{Relire}. Si l'avis reste, demandez au destinataire avant de renvoyer, comme pour un rappel (\S\ref{sec:relances-user}).

> Pendant l'envoi, la fenêtre ne se ferme pas, comme celle d'un rappel (même section). Si elle attend encore après deux minutes, rechargez la page et regardez \emph{Envoyée le}.

Le reste est déjà dit au même chapitre (R1985, R1986, R1988) et ne se répète pas.

Contrôle : PDF aplati, « Kesh relit alors la facture ».

## Recette visuelle

Hors du dépôt (`kesh-gate-logs/e118/118-7/`), thème clair, base de démonstration jetable : fenêtre avant, pendant (croix absente) et après un refus ; avis sur la fiche ; fiche après *Relire*, envoi enregistré ; avis en allemand, fenêtre étroite. Contrôler que le titre laisse sa place à la croix et que la fenêtre tient à 720 px de haut, comme à la 118-2 (V1, V2).

## Modules, version, notes de version

**Un module** : les factures. Release `c` pour cette story.

*Notes de version* : **Factures** : quand la réponse du serveur se perd pendant un envoi par e-mail, Kesh dit qu'il ne sait pas si l'e-mail est parti, et relit la facture pour le vérifier. La fenêtre ne se ferme plus pendant l'envoi. Auparavant, l'écran annonçait un échec, ce qui invitait à renvoyer.

## Angles morts assumés

- **Un e-mail peut être parti sans trace** (prémisse 3, et traitement abandonné quand le client part, [#2273](https://github.com/guycorbaz/kesh/issues/2273)). L'avis le dit ; il ne le répare pas.
- **Un autre envoi de la même facture depuis l'ouverture de la page** (un collègue, un autre onglet) change aussi `emailedAt` : Kesh annonce la facture envoyée. Elle l'a bien été, mais peut-être pas par ce clic.
- **Quitter ou recharger la page** pendant l'envoi : aucun avis.
- **Un second envoi à issue inconnue, avant toute relecture réussie du premier** : si le premier a été enregistré entre-temps, la relecture du second voit `emailedAt` changé, annonce la facture envoyée et retire l'avis. La facture est bien partie ; un doublon possible n'est pas signalé.
- **La page passée à une autre facture pendant l'envoi** (historique du navigateur) : au 200, la première revient à l'écran, sans montants, jusqu'à la relecture ; si celle-ci échoue, elle y reste. Un règlement viserait la facture affichée : aucun effet sur les comptes.
- **Un proxy qui rend un autre statut 4xx** est lu comme un refus certain.
- La fenêtre *Suspendre les rappels*, de la même page, garde son défaut : [#2276](https://github.com/guycorbaz/kesh/issues/2276).

## Décision du Project Lead (2026-12-26)

- **Q1 — Fermer la fenêtre aussi sur une erreur 500 ou 503 : oui.** C'est la petite correction. La solution de fond est la file d'envoi des e-mails, [#1815](https://github.com/guycorbaz/kesh/issues/1815), dans son propre epic (v0.33.0). **Cette story ne prépare rien pour elle.** Aucune question ouverte.

## Dev Agent Record / File List / Change Log

### Dev Agent Record (2026-12-26, Opus 5.6)

**Étape 0**, à `e28b03f21`. Les neuf prémisses tiennent. Lignes lues : page `:1215-1281` (`default: sendEmailError = err.message`), `:2486` (`if (!o && sendEmailSubmitting) return;`), `:334` (`rereadInvoiceAndReminders`, lève l'erreur de lecture) ; serveur `:904` environ (`Err(e) => return Err(e.into())` après l'envoi) ; `invoices.rs:3494` (`emailed_at = NOW(6)`) ; `api-client.ts`, fin de `request` (`catch { return undefined as T; }`). `SMTP_NOT_CONFIGURED` est un 412 et `EMAIL_SENT_INVOICE_GONE` un 409 : la règle large de D2 ne les capte pas. Branches comparées sur la page : l'Epic 72 (+11 lignes) et la TVA (`integration/tva-86-87`, 145 lignes) la touchent aussi ; pas de branche de l'Epic 115.

**Fait.** T1 à T8. Page : `sendEmailUnknown` garde l'`emailedAt` d'avant l'envoi ; `rereadAfterSendEmail` relit et conclut, silencieuse à la première relecture, annoncée par *Relire*. Une relecture encore en vol ne conclut pas si un autre envoi a, entre-temps, effacé ou remplacé l'avis. `SendEmailDialog` : D8 et D9. Manuel : R2080 à R2082. Aucun fichier `.rs` (AC12).

**Écarts à la fiche.**

1. **Manuel** : dans la première règle, « Il s'affiche aussi quand rien n'est parti » suit directement « un avis le dit » ; à la place proposée, après l'échec d'envoi, « Il » désignait autre chose. La règle proposée est coupée en deux puces.
2. **Captures** : dans `kesh-gate-logs/s118-7/` (consigne du développement), non `e118/118-7/`.
3. **« Fenêtre étroite »** : sous 1280 px, la mise en page défile en largeur ; l'avis ne se resserre pas, comme à la 118-1.
4. La fenêtre n'a pas repris le défilement interne de la 118-2 : elle fait 590 px avec un message de trois lignes, et le titre reste loin de la croix.

**Mutations** : quinze, jouées en dix-huit variantes (M4 et M7 en deux, M14 aux deux blocs d'erreur) ; toutes rouges. M15 est jouée en Playwright, sur un frontend construit avec la mutation.

**Ce qui a tourné.** Rouge avant le code : vitest de la page, 20 rouges sur 22 ; les 2 verts sont les refus certains qui ferment la fenêtre (AC5). Vert : la page 22/22 ; `src/lib/shared`, `components/ui`, `features/invoices` et `routes/(app)/invoices`, 2101 tests (2100 au premier passage, le compteur `sitesTotal` corrigé puis `i18n-keys` rejoué, 11/11) ; `npm run check`, 0 erreur ; `lint-i18n-ownership` ; `npm run build` ; `textes_coherents` 81/81 ; `invoice-send-email.spec.ts` 7/7 sur la base `kesh_118_7`.

**Ce qui n'a pas tourné.** Ni le gate complet, ni l'E2E complet. PDF des manuels non régénérés.

**Captures** (hors du dépôt, `kesh-gate-logs/s118-7/`, page `avant-apres.html`) : avant ; fenêtre avant, pendant, après un refus ; avis ; *Relire* en échec, puis réussi ; allemand.

**Fichiers.** `frontend/src/routes/(app)/invoices/[id]/+page.svelte`, `invoice-send-email-unknown-page.test.ts` (neuf), `frontend/src/lib/features/invoices/SendEmailDialog.svelte`, `frontend/src/lib/shared/utils/unknown-outcome.ts` (commentaire), `frontend/src/lib/components/ui/notice-inventory.test.ts`, `frontend/src/lib/shared/i18n-keys.test.ts` (`sitesTotal` 5840 → 5843), `frontend/tests/e2e/invoice-send-email.spec.ts`, les quatre `messages.ftl`, `docs/manual/fr/chapitres/utilisateur/facturation.tex`.

- **2026-12-26** — Fiche rédigée (Opus 5.6). Validation à lancer.
- **2026-12-26** — Validation, passe 1 (Fable 5.2, complète) : 0/0/0/4, remédiée en un lot (Opus 5.6), contrôlée au `grep`. Angle mort élargi à tout envoi depuis l'ouverture de la page ; « n'a pas confirmé l'envoi » ; `data-testid` distingué de la clé ; manuel allégé, renvoi aux rappels. Q1 devient une décision. **Validation terminée, `ready-for-dev`.**
- **2026-12-26** — Passe 2 (Sonnet, ciblée) : 0/0/0/1, corrigée au manuel proposé : l'échec d'envoi garde la fenêtre ouverte. Reste `ready-for-dev`.
- **2026-12-26 — Développement terminé, `review`** (Opus 5.6). Gate ciblé vert ; gate complet et E2E complet à lancer.
- **2026-12-27** — Revue de code, passe 1 (Sonnet 5.6, complète, sur `e28b03f21..a3d09fdaf`) : 0/0/1/5. Chaque prémisse relue au code, toutes exactes ; remédiée en un lot (Opus 5.6), sur la branche de la 118-8.
  - **M1** : R2081 dit que Kesh n'empêche pas un second envoi, quand l'avis disparaît, et que cela ne prouve rien. R1986 et R1987 ne parlent que des rappels : pas de renvoi possible.
  - **L1** : R2082 traite le renvoi du même jour et l'absence de date ; « même section » retiré.
  - **L2** : au 200, la fenêtre se ferme et l'envoi s'annonce ; la relecture suit, **sans être attendue** : attendue, elle aurait aussi retenu une fenêtre rouverte. Test, mutations M16 et M16b.
  - **L3** : angle mort écrit, non codé.
  - **L4** : l'avis retient sa facture ; il ne s'affiche et ne conclut que pour elle. Test, mutations M19a et M19b.
  - **L5** : deux tests, mutations M17a, M17b (*Relire* désactivé) et M18 (relecture dépassée par un nouvel envoi).
  - Contrôles : Vitest `shared`, `features/invoices`, `features/reminders` et écrans des factures 1888/1888 ; les sept variantes de mutation rouges ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; `npm run build` réussi ; `textes_coherents` 81/81 ; Playwright `invoice-send-email.spec.ts` 7/7 (second essai : au premier, la préparation de la base avait dépassé 30 secondes et aucun test n'avait tourné ; la spec sans SMTP n'a pas été rejouée). Captures non reprises : aucun état ne change d'aspect. Gate complet et E2E complet toujours à lancer.
- **2026-12-27** — Revue de code, passe 2 (Opus 5.6, ciblée, sur `0a7036880..002fd40d7`) : 0/0/1/1. Tendance : 0/0/1/5 → 0/0/1/1. Prémisses relues au code et reproduites par des tests ; remédiée en un lot (Opus 5.6), sur la branche de la 118-8. La passe 3, ciblée, est à lancer.
  - **M1** : une relecture de la facture, fenêtre de règlement ouverte, remplaçait le montant, la date, le mode et le compte saisis, même quand le reste dû ne changeait pas. `SettleInvoiceDialog` ne se réinitialise plus qu'à l'ouverture. La limite du montant suit toujours le reste dû relu ; la saisie reste. Défaut antérieur à la story, que L2 de la passe 1 rendait plus facile à rencontrer. L'échéancier, qui emploie la même fenêtre, reçoit le correctif.
  - Fenêtre ouverte sans reste dû connu : le montant reste vide jusqu'à la saisie (forme la plus simple). Seule la réponse d'une validation dont la relecture échoue ou tarde y mène encore.
  - Un compte bancaire **choisi** qui quitte la liste n'est plus remplacé par un autre : la fenêtre en redemande un.
  - La fenêtre se remonte quand la page passe à une autre facture : sans relecture du reste dû, la saisie de la première lui serait restée.
  - **LOW-1** : au 200, la fiche garde le réglé, le reste dû et les frais de rappel affichés ; plus d'état intermédiaire.
  - Tests : huit neufs. Rouge avant le code : sept ; celui de la page passée à une autre facture était déjà vert, il garde contre une régression du correctif. Un autre rouge venait d'une constante masquée dans le fichier de test, corrigée. Mutations M20 à M25, huit variantes : toutes rouges, M23c au second essai (son montant témoin était aussi une somme affichée ; test renforcé).
  - Contrôles : Vitest `shared`, `components/ui`, `features/invoices`, `features/reminders` et écrans des factures 2172/2172, avant le renforcement de M23, rejoué seul ensuite avec la fenêtre de règlement (85/85) ; `npm run check` 0 erreur ; `lint-i18n-ownership` PASS ; `npm run build` réussi. **Aucun Playwright rejoué** ; aucun fichier `.rs` ni `.tex` changé. Captures non reprises : aucun état ne change d'aspect. Gate complet et E2E complet toujours à lancer.
- **2026-12-27** — Revue de code, passe 3 (Sonnet 5.6, ciblée, sur `002fd40d7..d5016b36b`) : 0/0/0/2. Tendance : 0/0/1/5 → 0/0/1/1 → 0/0/0/2. Les deux corrigés (Opus 5.6) ; passe ciblée à venir, avec la réunion de la 118-3.
  - **LOW-1** : au 200, la fenêtre de règlement se ferme et le succès s'annonce avant la relecture. Rouverte pendant la relecture, elle propose le nouveau reste dû, reste ouverte, et ne se confirme qu'à la fin de la relecture. **Même remède pour *Solder le reste***, qui demandait de choisir la nature de l'écart pendant la relecture d'un solde déjà écrit.
  - **LOW-2** : au 200 d'un envoi, les montants de la fiche ne sont repris que pour la même facture.
  - Tests : trois neufs (M26, M27, M28) ; les deux premiers rouges avant le code, le troisième écrit avec le correctif et prouvé par sa mutation.
  - A tourné : les trois fichiers de tests touchés, 93/93 ; M26, M27 et M28 rouges. Vitest entier, `check`, lint i18n et build : au commit de réunion de la 118-3. Ni gate complet, ni E2E.
- **2026-12-27** — Revue de code, passe 4 ciblée (sur `d5016b36b..7185b5d50`) et revue de la fusion `65435c316` (Opus 5.6) : 0/0/0/4. Tendance : 0/0/1/5 → 0/0/1/1 → 0/0/0/2 → 0/0/0/4. LOW-1 : le manuel (118-8). LOW-2 : cas rare, angle mort déclaré, non codé. LOW-3 : M26 affirme que la fenêtre rouverte ne se confirme qu'à la fin de la relecture. LOW-4 : commentaire. Aucun code de production changé, donc sans passe de plus. **Revue terminée** ; gate complet en file sur la tête poussée.
