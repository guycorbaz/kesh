# Story 67-1b : Frais de rappel encaissés, l'écran (#401)

Status: drafted (alignée sur la D27 du 2026-12-01 ; validation complète due)

*Fiche fille de la [67-1](67-1-frais-de-rappel.md), découpée le 2026-11-29 (D8). Epic 67, priorité **P1**. **Dépend de la [67-1a](67-1a-frais-de-rappel-serveur.md)** (serveur, migration) : elle part après sa fusion. Aucune migration. Modules de production : `frontend/src/lib/features/invoices`, `frontend/src/lib/features/dunning`, `frontend/src/lib/features/reminders` (champ « frais », H-P2-1), `frontend/src/lib/features/reconciliation`, `kesh-i18n` : **cinq**, borne atteinte, non dépassée.*

## Story

En tant que comptable, je veux désigner le compte de produit des frais de rappel, choisir les frais d'un rappel unitaire, et régler une facture du montant d'un rappel, frais compris, depuis l'écran, afin que le serveur de la 67-1a serve réellement.

## Décisions en vigueur

**D27 (Project Lead, 2026-12-01)** : les frais se comptabilisent **à l'encaissement seulement** ; aucune écriture à l'envoi ; un client qui ne paie que la facture la solde, et les frais ne sont jamais comptabilisés ; l'annulation d'un rappel ne touche pas aux livres, sauf frais encaissés (D12). **H-P2-1 acceptée** : un champ « frais » sur tout rappel unitaire (e-mail ou manuel), prérempli avec les frais du niveau, modifiable de 0 à ce montant ; le lot garde les frais du niveau. **Écartées par le Project Lead (2026-12-01)** : une liste des frais impayés et une suggestion de ligne « Frais de rappel » à la facture suivante ; l'écran n'en montre rien.

D1 (TVA : hors champ), D2 (compte désigné par la société, paramètres des rappels), D4 (frais partiels acceptés **au règlement manuel**). Texte complet dans la 67-1a. Décisions du Project Lead du 2026-11-29 :

- **D6 (H2)** : la proposition automatique du rapprochement n'accepte que le montant **exact**, reste dû avec ou sans les frais. Un paiement partiel des frais ne passe que par le règlement manuel (« c'est à l'utilisateur de trancher en cas de doute ») ; D4 ne vaut qu'au règlement manuel.
- **D7 (D3 revue)** : aucune installation connue n'est touchée ; ni détection ni procédure de rattrapage ; une ligne dans les notes de version suffit.
- **D8 (M6)** : découpage en 67-1a (serveur) et 67-1b (écran, manuels, notes), la 67-1b dépendant de la 67-1a.

## Constats au code (lus)

- Le dialogue de règlement refuse **côté client** tout montant supérieur au reste dû : `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte:211` (`r.value.gt(dueToCentime(amountDue))`, message `invoice-error-amount-over-due`). Sans changement, le serveur de la 67-1a n'est jamais atteint par le règlement manuel (M6).
- Libellés des `FailedProposal` : `failed-proposal-label.ts` (reconciliation) ; les codes neufs de la 67-1a (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`, `REMINDER_FEE_COLLECTED`) y manquent.
- Le réglage du compte vit dans l'écran *Rappels* (paramètres de `company_dunning_settings`).
- Les dialogues de rappel unitaire sont `frontend/src/lib/features/reminders/ReminderSendDialog.svelte` (e-mail, aperçu puis envoi) et `ManualReminderDialog.svelte` (rappel manuel) ; le lot passe par `ReminderBatchReport.svelte`, sans champ de frais.

## Critères d'acceptation

1. Le dialogue de règlement accepte un montant jusqu'à `reste dû + frais non encaissés` (valeur fournie par le serveur, jamais recalculée côté client) ; au-delà, l'erreur existante. Quand le montant dépasse le reste dû, le dialogue **dit** la part portée au produit des frais, et le compte désigné ; compte non désigné : message `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` et renvoi au réglage. Un montant égal au reste dû solde la facture sans autre avis (les frais non payés ne sont pas comptabilisés).
2. Écran *Rappels* : champ « compte de produit des frais », liste des comptes imputables en CHF, vide autorisé ; l'erreur du serveur (inactif, devise, créance) s'affiche.
3. Libellés de `failed-proposal-label.ts` pour les codes neufs ; un rappel dont les frais sont encaissés, à l'annulation, affiche `REMINDER_FEE_COLLECTED`.
4. **Champ « frais » des rappels unitaires (H-P2-1)** : `ReminderSendDialog` et `ManualReminderDialog` montrent un champ « frais », prérempli avec les frais du niveau, modifiable de 0 à ce montant (borne lue du serveur) ; l'aperçu de l'e-mail se recalcule avec la valeur choisie et l'envoi la renvoie ; l'erreur `REMINDER_FEE_AMOUNT_INVALID` s'affiche ; le lot n'a pas de champ. Tests unitaires (valeur, bornes, `Big`).
5. Quatre locales (FR/DE/IT/EN) complètes ; `npm run lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` recompté depuis la source.
6. Recette visuelle (thème clair, base de démonstration) de chaque état touché : dialogue de règlement avec excédent, compte non désigné, réglage, champ « frais » des deux dialogues de rappel (prérempli, modifié, refusé), erreurs ; captures dans `kesh-gate-logs/`, jointes au Dev Agent Record.
7. Playwright : rappel unitaire à frais réduits, règlement manuel avec frais, puis annulation du règlement ; E2E complet au dernier commit de code.
8. Manuels utilisateur et administrateur (FR/DE/IT/EN, PDF aplatis avant grep) : **frais comptabilisés à l'encaissement seulement** (D27 : aucune écriture à l'envoi ; un client qui ne paie que la facture la solde et les frais ne sont jamais comptabilisés ; prudence) ; imputation sur la facture d'abord (D9, art. 85 al. 1 CO cité comme faculté non pratiquée) ; champ « frais » d'un rappel unitaire ; refus d'annuler un rappel dont les frais sont encaissés (D12) ; TVA (D1 ; la déclaration éventuelle en non-contre-prestation, ch. 910 du décompte AFC, revient au comptable, Kesh ne la produit pas) ; **règlement groupé** : l'excédent va d'abord aux frais non encaissés des factures du groupe, le reste au compte choisi ; avertissements « non comptabilisés » retirés ; sites `user-manual.tex:2068,2071,3965,4053` et `admin-manual.tex:1492,1532`. Aucune mention de créance des frais, d'abandon ni de liste des frais impayés. Notes de version : une ligne (D7) disant qu'un paiement de frais resté en attente se règle une fois la release installée ; une ligne pour le champ « frais » de l'API (ajout).

## Tâches

- **T1** — `SettleInvoiceDialog.svelte` : borne, avis de la part de frais ; tests unitaires (valeur lue, `Big`, story 36-18a).
- **T2** — Écran *Rappels* : réglage du compte (`features/dunning`).
- **T3** — `failed-proposal-label.ts` (`features/reconciliation`) ; catalogues des quatre locales.
- **T4** — Champ « frais » de `ReminderSendDialog.svelte` et `ManualReminderDialog.svelte` (`features/reminders`), tests unitaires (AC 4).
- **T5** — Playwright, recette visuelle, manuels et notes de version (AC 6 à 8).

## Change Log

- 2026-11-29 — Validation P1 (Opus) : 0/2/6/4, remédiée ; découpée (D8). M6 (frontend, `SettleInvoiceDialog.svelte:211`) porté ici ; le reste dans la 67-1a. Une passe P2 (Sonnet) reste à faire.
- 2026-11-30 — Découpage D15 (2026-11-30) ; P4 0/0/5/4 répartie. L'état « frais dus » et l'abandon passent à la 67-1c ; l'écran correspondant en dépendra.
- 2026-12-01 — **Alignement sur la décision D27 du Project Lead du 2026-12-01** (frais comptabilisés à l'encaissement seulement) : borne du dialogue de règlement aux frais **non encaissés** ; champ « frais » des dialogues de rappel unitaire (H-P2-1, acceptée), module `features/reminders` ajouté (cinq modules, borne atteinte, non dépassée), AC 4 et T4 ; manuels : encaissement seulement, D9, D12, règlement groupé qui porte l'excédent aux frais d'abord (la mention « règlement groupé inchangé » est retirée) ; aucun écran de frais dus ni d'abandon (67-1c proposée au retrait) ; liste des frais impayés et suggestion à la facture suivante écartées par le Project Lead. AC renumérotés (1 à 8). Statut `drafted` ; validation complète due.
