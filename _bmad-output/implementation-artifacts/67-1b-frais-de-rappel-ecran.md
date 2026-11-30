# Story 67-1b : Frais de rappel encaissés, l'écran (#401)

Status: drafted

*Fiche fille de la [67-1](67-1-frais-de-rappel.md), découpée le 2026-11-29 (D8). Epic 67, priorité **P1**. **Dépend de la [67-1a](67-1a-frais-de-rappel-serveur.md)** (serveur, migration) : elle part après sa fusion. Aucune migration. Modules de production : `frontend/src/lib/features/invoices`, `frontend/src/lib/features/dunning`, `frontend/src/lib/features/reconciliation`, `kesh-i18n` (quatre).*

## Story

En tant que comptable, je veux désigner le compte de produit des frais de rappel et régler une facture du montant d'un rappel, frais compris, depuis l'écran, afin que le serveur de la 67-1a serve réellement.

## Décisions en vigueur (Project Lead, 2026-11-29)

D1 (TVA : hors champ), D2 (compte désigné par la société, paramètres des rappels), D4 (frais partiels acceptés **au règlement manuel**). Texte complet dans la 67-1a. Décisions du Project Lead du 2026-11-29 :

- **D6 (H2)** : la proposition automatique du rapprochement n'accepte que le montant **exact**, reste dû avec ou sans les frais. Un paiement partiel des frais ne passe que par le règlement manuel (« c'est à l'utilisateur de trancher en cas de doute ») ; D4 ne vaut qu'au règlement manuel.
- **D7 (D3 revue)** : aucune installation connue n'est touchée ; ni détection ni procédure de rattrapage ; une ligne dans les notes de version suffit.
- **D8 (M6)** : découpage en 67-1a (serveur) et 67-1b (écran, manuels, notes), la 67-1b dépendant de la 67-1a.

## Constats au code (lus)

- Le dialogue de règlement refuse **côté client** tout montant supérieur au reste dû : `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte:211` (`r.value.gt(dueToCentime(amountDue))`, message `invoice-error-amount-over-due`). Sans changement, le serveur de la 67-1a n'est jamais atteint par le règlement manuel (M6).
- Libellés des `FailedProposal` : `failed-proposal-label.ts` (reconciliation) ; les codes neufs de la 67-1a (`DUNNING_FEE_ACCOUNT_NOT_CONFIGURED`, `REMINDER_FEE_COLLECTED`) y manquent.
- Le réglage du compte vit dans l'écran *Rappels* (paramètres de `company_dunning_settings`).

## Critères d'acceptation

1. Le dialogue accepte un montant jusqu'à `reste dû + frais non annulés` (valeur fournie par le serveur, jamais recalculée côté client) ; au-delà, l'erreur existante. Quand le montant dépasse le reste dû, le dialogue **dit** la part portée au produit des frais, et le compte désigné ; compte non désigné : message `DUNNING_FEE_ACCOUNT_NOT_CONFIGURED` et renvoi au réglage.
2. Écran *Rappels* : champ « compte de produit des frais », liste des comptes imputables en CHF, vide autorisé ; l'erreur du serveur (inactif, devise, créance) s'affiche.
3. Libellés de `failed-proposal-label.ts` pour les codes neufs ; un rappel encaissé annulé affiche `REMINDER_FEE_COLLECTED`.
4. Quatre locales (FR/DE/IT/EN) complètes ; `npm run lint-i18n-ownership`, `sitesTotal` de `i18n-keys.test.ts` recompté depuis la source.
5. Recette visuelle (thème clair, base de démonstration) de chaque état touché : dialogue avec excédent, compte non désigné, réglage, erreurs ; captures dans `kesh-gate-logs/`, jointes au Dev Agent Record.
6. Playwright : règlement manuel avec frais, puis annulation du règlement ; E2E complet au dernier commit de code.
7. Manuels utilisateur et administrateur (FR/DE/IT/EN, PDF aplatis avant grep) : TVA (D1 ; la déclaration éventuelle en non-contre-prestation, ch. 910 du décompte AFC, revient au comptable, Kesh ne la produit pas) ; règlement groupé inchangé (l'excédent va au compte choisi, sans lien avec le rappel) ; avertissements « non comptabilisés » retirés ; sites `user-manual.tex:2068,2071,3965,4053` et `admin-manual.tex:1492,1532`. Notes de version : une ligne (D7) disant qu'un paiement de frais resté en attente se règle une fois la release installée.

## Tâches

- **T1** — `SettleInvoiceDialog.svelte` : borne, avis de la part de frais ; tests unitaires (valeur lue, `Big`, story 36-18a).
- **T2** — Écran *Rappels* : réglage du compte (`features/dunning`).
- **T3** — `failed-proposal-label.ts` (`features/reconciliation`) ; catalogues des quatre locales.
- **T4** — Playwright, recette visuelle, manuels et notes de version (AC 5 à 7).

## Change Log

- 2026-11-29 — Validation P1 (Opus) : 0/2/6/4, remédiée ; découpée (D8). M6 (frontend, `SettleInvoiceDialog.svelte:211`) porté ici ; le reste dans la 67-1a. Une passe P2 (Sonnet) reste à faire.
- 2026-11-30 — Découpage D15 (2026-11-30) ; P4 0/0/5/4 répartie. L'état « frais dus » et l'abandon passent à la 67-1c ; l'écran correspondant en dépendra.
