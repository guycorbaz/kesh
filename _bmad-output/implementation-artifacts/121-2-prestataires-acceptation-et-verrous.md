# Story 121-2 : prestataires, réglages, acceptation et verrous

Status: review

Lot de dix issues, relues au code à `2e3df367f` (v0.31.0). Ni migration, ni route, ni code d'erreur neuf. À l'écran, un seul changement : le message d'une acceptation arrêtée parce qu'un compte bancaire a changé pendant qu'elle s'écrivait. Un refus d'API neuf, sous un code existant (#1476).

## Verdicts

| Issue | Verdict | Fichier de production |
|---|---|---|
| #1851 | corrigée | `routes/provider_accept.rs`, `wise.rs`, `stripe.rs` |
| #1541 | corrigée | `routes/provider_accept.rs` |
| #1493 | **retirée, traitée dans un autre epic** | — |
| #1477 | corrigée | `routes/provider_accept.rs`, `repositories/provider_review.rs` |
| #1542 | corrigée | `repositories/bank_accounts.rs` |
| #1475 | corrigée | `entities/bank_account.rs`, `routes/bank_accounts.rs` |
| #1570, #1661 | corrigées, un seul geste | `kesh-reconciliation` : `provider_review.rs`, `paypal.rs`, `wise.rs`, `stripe.rs` |
| #1614 | corrigée | `routes/wise_imports.rs` |
| #1476 | corrigée, sur décision du 2026-12-28 | `routes/bank_accounts.rs`, `bank_imports.rs`, `errors.rs`, `repositories/bank_accounts.rs`, `payment_batches.rs` |

**#1476**, sortie du lot d'abord, faute de décision ; le Project Lead a décidé le 2026-12-28 de **refuser**. Voir « #1476 : un compte employé ne devient pas un compte de prestataire ».

## Ordre des verrous

Un croisement est neuf, et rejoué.

1. Verrous nommés des comptes bancaires, par identifiant croissant : ceux des transactions, et maintenant ceux des contreparties (#1851).
2. Écritures à rattacher, puis les lignes que prennent les écritures.
3. En dernier, la ligne des comptes bancaires en verrou **partagé**, par identifiant croissant (#1541) : la place qu'elle a déjà chez les autres écrivains (`recheck_open_locked_in_tx`).

Le règlement d'une facture (`settle_invoice`, `supplier_invoices::pay_in_tx`) fait l'inverse : il tient la ligne de la banque en exclusif, puis demande l'exercice. L'acceptation tient l'exercice, puis demande la ligne de la banque. Les deux ensemble forment un interblocage ; la base annule l'un des deux, et le serveur le rejoue, quel qu'il soit. Test, côté acceptation : `interblocage_rejoue_ligne_de_la_banque`.

Les verrous nommés de l'acceptation sont pris sur la connexion avant la transaction et rendus **après** le commit (`with_account_locks_past_commit`), sur tous les chemins.

## Gestes et tests

- **#1851.** Un retrait, une règle ou un paiement par carte vers une banque prend aussi le verrou des comptes bancaires de sa contrepartie. La réception de la banque et la proposition ne passent plus en même temps. Un compte lié à la contrepartie après la lecture préalable périme la proposition. Tests : `s1851_*` (trois, dont deux courses), `contreparties_declarees_au_moteur`. Relecture, M1 : le verrou est maintenant rendu après le commit ; la route qui attendait voit l'écriture. Tests : `m1_acceptation_d_abord_…` (deux routes réelles), `verrous_rendus_apres_le_commit`. L'autre sens : voir « Après la reprise de la 0.32.0 ».
- **#1541.** Après la dernière écriture, le lot relit sous verrou ses comptes bancaires autres que ceux du prestataire : la destination d'un versement, la banque d'un retrait. Prestataire, compte du plan, type, archivage ou clôture changés : tout est annulé et rejoué sur leur nouvel état, trois fois au plus, puis `409 OPTIMISTIC_LOCK_CONFLICT`. Un changement de nom ne compte pas : rien n'est refusé à tort. Test : `s1541_destination_changee_pendant_l_acceptation`. *Les réglages du compte de prestataire lui-même (compte de frais) sont l'objet de #1493, traitée ailleurs.*
- **#1477.** À l'acceptation, la vente doit être la seule de l'exercice à porter l'identifiant, et les deux moitiés d'une conversion doivent être seules possibles : la règle que la revue applique déjà. Motifs existants (`entry_changed`, `conversion_pair_changed`). Une vente contre-passée ou une transaction hors de l'exercice ne compte pas. Un cas ambigu se rattache à la main, comme avant. Les ventes se lisent une fois par lot, au début. Tests : `s1477_*` (quatre).
- **#1542.** Une carte de crédit n'est plus admise comme compte de versement : `reason: credit_card`, sous le code existant. L'acceptation l'a toujours refusée. Un réglage déjà posé ne se rejuge pas au `PUT` qui ne le change pas. Tests : `creer_un_solde_stripe_et_ses_refus`, `destination_devenue_inutilisable_…`, test unitaire de `destination_refusal`.
- **#1475.** Un champ inconnu de `paypal`, `wise` ou `stripe` est refusé (`400 VALIDATION_ERROR`) au lieu de vider le compte de frais. Le libellé se compare comme la base le compare : corriger une majuscule ou un accent reste possible sur un compte qui a des transactions. Test : `modifier_un_solde_paypal`.
- **#1570, #1661.** Un libellé trop long abrège son début ; l'identifiant reste entier (`label_keeping_tail`). Un libellé de 200 caractères ou moins ne change pas, et la lecture des identifiants dans les écritures déjà passées n'est pas touchée. Tests : `libelle_au_plafond_garde_l_identifiant` (PayPal, Wise), `s1570_libelle_au_plafond_l_ecriture_reste_reconnue`.
- **#1614.** Une coupe dans un séparateur n'en laisse pas de reste ; les deux devises d'une conversion, texte libre du fichier, sont bornées à 64 caractères. Le doublon se juge sur l'identifiant et le sens, non sur ce texte. Tests : trois tests unitaires de `wise_imports`.

## Après la reprise de la 0.32.0 : l'autre sens

Les sept gestes de `routes/reconciliation.rs` sous le verrou d'un compte (rapprochement manuel, éclatement, acceptation, rejet, annulation d'un rejet, dé-rapprochement, rattachements) rendent maintenant leur verrou **après** leur commit (`with_account_lock_past_commit`). Une acceptation PayPal, Wise ou Stripe qui attendait voit donc leur écriture. Les imports et la saisie d'un relevé le faisaient déjà (`create_under_account_lock`).

Test : `m1_rapprochement_manuel_d_abord_l_acceptation_voit_l_ecriture`. **Il était déjà vert sans le correctif** (6 manches) : au réveil, l'acceptation fait plusieurs requêtes avant sa première lecture utile, et le commit passait devant. La fenêtre était étroite ; le test tient le comportement, il ne prouve pas la course. Une garde de source, `verrou_rapprochement_garde.rs`, interdit donc à `routes/reconciliation.rs` les verrous rendus avant le commit.

## #1476 : un compte employé ne devient pas un compte de prestataire

- **Refus.** `PUT /bank-accounts/{id}` qui déclare chez PayPal, Stripe ou Wise un compte bancaire ordinaire portant une transaction (importée ou saisie, tout statut) ou un lot de paiement (tout statut, annulé compris) : `409 PROVIDER_ACCOUNT_IN_USE`, le code de la garde existante, avec un message propre qui dit de créer un nouveau compte (quatre langues). Un compte vierge se convertit ; les autres modifications d'un compte employé passent.
- **Place.** La garde existante, `refuse_provider_change_in_use` : au pré-vol, puis dans la transaction, sous le verrou de la ligne du compte.
- **Courses.** Une transaction ou un lot commité pendant le `PUT` est vu par le contrôle sous verrou. Dans l'autre sens, un relevé (CAMT, CSV, saisi) ou un lot commencé avant la conversion relit le compte après son `INSERT`, sous le verrou de sa clé étrangère, et rend `409 BANK_ACCOUNT_IS_PROVIDER`, rien d'écrit.
- **Écran.** Le refus paraît sous le formulaire de modification, qui garde la saisie ; rien à changer.
- **Limites.** Un compte converti avant ce refus reste tel quel. Un règlement de facture ou une écriture sans transaction ni lot n'empêche pas la conversion : la décision ne les nomme pas.
- Tests : `s1476_*` (trois dans `bank_accounts_e2e`, un dans `payment_batches_repository`) ; un test de page (`bank-accounts-page-paypal.test.ts`). Le test de la garde de devise (CHF vers EUR, compte archivé) reste.

## Essais

Règle du lot : seulement les tests ajoutés ou modifiés, et ceux qui couvrent la fonction corrigée.

- **Rouge, sans correctif** : premier essai, 6 joués, 6 rouges, chacun pour la raison attendue (seconde écriture, ancien compte de frais — test retiré avec #1493 —, versement vers un compte PayPal, vente ou paire ambiguë acceptée). Second essai, 18 joués, 8 rouges. L'un d'eux, `creer_un_solde_stripe_et_ses_refus`, l'était à cause de son montage, corrigé depuis : pour #1542, le rouge utile est celui de la revue (`destination_devenue_inutilisable_…`).
- **Vert, avec tous les correctifs** : 82 joués, 82 verts, sur le code du commit `3506603ec`. Après le resserrement de deux tests : 2 joués, 2 verts. Après le retrait de #1493 : 22 joués, 22 verts (acceptation PayPal, Wise et Stripe). Les commits intermédiaires n'ont pas été compilés un par un.
- Sans rouge préalable : `s1851_banque_liee_a_la_contrepartie_apres_le_prevol`, `contreparties_declarees_au_moteur`, `tete_vide_et_note_rognee_la_premiere` et le premier test de #1476, celui de la garde de devise (couverture seule).
- **Relecture P1, rouge** : 7 joués, 2 rouges. `m1_…` : 3 secondes écritures sur 6 manches (l'issue d'une manche dépend de l'ordonnancement). `s1477_cout_…` : 18,7 s pour 500 rattachements dans un exercice de 5 600 ventes, borne d'essai de 10 s. Les cinq autres couvrent un comportement déjà juste.
- **Relecture P1, vert** : 51 joués, 50 verts ; le 51e est `s1477_cout_…`, 13,8 s, encore au-dessus de la borne d'essai. Le reste du temps est le rattachement lui-même, que ce lot n'a pas changé ; borne portée à 40 s, puis 1 joué seul, 1 vert (14,7 s).
- **Front** : 4 fichiers Vitest, 89 tests verts ; `npm run check` sans erreur ; `lint-i18n-ownership` vert.
- **#1476** : rouge sans le correctif, 4 joués, 4 rouges, chacun pour la raison attendue (conversion admise, relevé et lot écrits sur un compte de prestataire). Vert avec : 144 joués, 144 verts (les quatre, les autres `PUT` de comptes bancaires, `modifier_un_solde_paypal`, la saisie d'un relevé, les courses de création de lot, l'inventaire du compte clos, la cohérence des textes, `kesh-i18n`). Front : 10 fichiers Vitest, 250 tests verts, `npm run check` sans erreur. Clippy, E2E et gate complet restent à jouer. L'interblocage possible entre la conversion et un rapprochement ou un lot est rejoué des deux côtés ; raisonné, non essayé
- **Non couvert** : une clôture ou un archivage de la banque **pendant** l'acceptation (le montage est celui de `s1541_destination_changee_…`, la comparaison est la même ligne de code). `m1_…` joue PayPal ; Wise et Stripe passent par la même fonction du moteur.
- **Non joués** : clippy, E2E, gate complet ; ils se jouent sur la fusion des lots.

## Notes de version

**Changement de l'API** : `PUT /bank-accounts/{id}` refuse désormais (`409 PROVIDER_ACCOUNT_IN_USE`) de déclarer chez PayPal, Stripe ou Wise un compte bancaire ordinaire qui porte une transaction ou un lot de paiement, même annulé. Créez un nouveau compte bancaire pour le prestataire.

- Un compte bancaire qui a déjà servi ne peut plus devenir un compte PayPal, Stripe ou Wise. Le message vous invite à créer un nouveau compte.
- Si vous acceptez une proposition PayPal, Wise ou Stripe et qu'un autre utilisateur traite aussitôt l'autre côté du même virement à la banque, Kesh voit l'écriture déjà passée et n'en crée pas une seconde. Il en va de même dans l'ordre inverse.
- Changer, clore ou archiver le compte de versement pendant l'acceptation d'un versement Stripe ne laisse plus passer d'écriture vers l'ancien réglage.
- Une vente ou une conversion devenue ambiguë depuis la revue n'est plus acceptée : relisez la revue.
- Une carte de crédit ne peut plus être le compte de versement d'un compte Stripe.
- Vous pouvez corriger les majuscules ou les accents du nom d'un compte de prestataire qui a déjà des transactions.
- API : dans `paypal`, `wise` et `stripe`, un champ mal orthographié est refusé au lieu d'être ignoré.
- Le libellé d'une écriture de prestataire garde toujours l'identifiant de la transaction, même très long.
