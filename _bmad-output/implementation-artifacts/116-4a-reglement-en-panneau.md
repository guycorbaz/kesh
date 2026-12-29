# Story 116-4a : solde de l'Epic 116 — enregistrer un règlement dans la page

Status: draft

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers) et comparé à la 0.32.0 en intégration
(`08dea5c20`). Née de la coupe de la 116-4 (Change Log). Passe 2 à faire.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md` (plafond du solde, décidé : quatre issues ; la 116-4a et la
116-4b en portent une chacune). Issue : **#2277**. Commits : `refs #2277`, aucun mot-clé de fermeture. **Ni migration, ni règle
métier, ni changement d'API.** Release : celle des loyers.

**Dépend de** : la 80-3 (`AmountInput`) et la reprise de la 0.32.0, qui modifie les mêmes fichiers.

## Récit

En tant que petit bailleur,
je veux voir sous le bon champ ce qui manque à mon règlement,
afin de passer un loyer reçu sans erreur ni double clic.

## État des lieux (relu au code)

**S** = `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte` ; **fiche** = `frontend/src/routes/(app)/invoices/[id]/+page.svelte` ;
**échéancier** = `frontend/src/routes/(app)/invoices/due-dates/+page.svelte`.

- Rendu par la fiche (2844) et par l'échéancier (804). Quatre champs dans une fenêtre, sans `FormField` ; trois `<select>` nus (S 369, 389, 414).
- La liste *Compte* porte tous les comptes actifs et imputables en francs, moins les comptes débiteurs (S 221-226), sans recherche.
- L'erreur se calcule à chaque frappe (`clientError`, S 241-300), s'affiche au pied (S 497-511) et éteint le bouton (S 517) :
  dès qu'on choisit « Espèces ou autre compte », l'écran réclame le compte avant qu'on ait pu le choisir.
- Montant à gauche, sans décimales posées (S 437-444). Pendant l'envoi, le bouton garde son texte (S 517-519).
- Un refus du serveur s'affiche **deux fois** : dans la fenêtre et en toast (fin de `handleSettleConfirm`, dans les deux pages).
- `markOpen` n'est pas remis à faux au changement de facture (fiche 1017, 1201, 1214, 1220, 2847). La fenêtre couvrait la page ; un panneau
  ne la couvre pas.
- La 0.32.0 ajoute l'échec de lecture des comptes et son *Réessayer* (`listsError`, `onRetryLists`, `settle-lists-error`), l'avis « relecture
  en cours » et `clearSettleNotice`.

## Décisions de la fiche

- **D1** — Le règlement devient un **panneau de page** (`PagePanel`, déjà employé par les contacts et les articles) : règle du Project
  Lead du 2026-12-10 pour quatre champs et plus. Un composant pour les deux pages, renommé `SettleInvoicePanel`, sous l'en-tête et
  au-dessus du contenu.
- **D2** — Panneau ouvert, les gestes de cette **liste close** sont éteints, comme sur la fiche d'un immeuble. Les liens et les lectures
  (PDF, écriture, avoirs, *Relire*, retour) restent.

| Page | Gestes éteints |
|---|---|
| fiche, en-tête | *Enregistrer un règlement*, *Solder le reste*, *Envoyer par e-mail*, *Créer un avoir*, *Suspendre* et *Reprendre les rappels*, *Dévalider*, regeler le PDF, joindre ou remplacer le PDF d'origine, *Changer le compte analytique* |
| fiche, sections | annuler un règlement et annuler un rapprochement (`InvoiceSettlements`, 2392-2403), annuler un rappel (`ReminderHistory`, 2416-2419) |
| échéancier | *Régler* de chaque ligne ; recherche, filtres, tri et pagination |

  *Valider*, *Modifier* et *Supprimer* n'existent que sur un brouillon, qui ne se règle pas. À l'échéancier, un filtre change l'adresse
  de la page (259) : D6 y verrait un départ et poserait une question à chaque filtre.
- **D3** — On juge à l'envoi, puis à la sortie d'un champ déjà signalé. Un seul refus à la fois, dans l'ordre d'aujourd'hui (date, montant,
  compte) ; le message va sous son champ, le focus à ce champ. Le bouton n'est éteint que pendant l'envoi (« Enregistrement… »). Entrée
  n'envoie rien, comme aujourd'hui.
- **D4** — Un refus du serveur s'affiche en `Notice` d'erreur en tête du panneau, **sans toast**. Le toast ne reste que si le panneau de cette
  facture n'est plus affiché.
- **D5** — *Compte* emploie `AccountAutocomplete` sur la même liste filtrée ; *Mode* et *Compte bancaire*, courts, emploient `NativeSelect`.
- **D6** — Quitter la page avec une saisie changée demande confirmation : `guardUnsavedChanges` (`shared/navigation/unsaved-changes`).
  « Changée » se juge contre les valeurs proposées, la présélection tardive du compte bancaire comprise. *Annuler* et Échap ferment sans
  question, sauf pendant l'envoi, où ils ne font rien.
- **D7** — Le panneau se ferme quand la fiche passe à une autre facture.
- **D8** — À la fermeture, le focus va au bouton d'ouverture s'il est présent et actif, sinon au titre de la page (patron `restoreFocus`,
  `leases/buildings/[id]/+page.svelte` 162-171). `PagePanel` seul ne suffit pas : il vise un bouton éteint ou disparu.
- **D9** — Aucune règle du règlement ne change : ni les bornes, ni les textes de refus, ni la charge envoyée.

## Critères d'acceptation

1. *Enregistrer un règlement* (fiche) et *Régler* (échéancier) ouvrent un panneau dans la page ; le focus va au premier champ.
2. **Focus à la fermeture** : après *Annuler*, Échap ou un règlement partiel, au bouton d'ouverture ; après un règlement qui solde, une issue
   inconnue ou un conflit de version, au titre de la page. Jamais au corps du document.
3. À l'ouverture, aucun message d'erreur, quels que soient le mode et le compte proposés.
4. Un clic sur l'action avec un montant illisible, ambigu, trop grand ou vide, un compte absent ou une date trop ancienne : aucun appel, le
   message d'aujourd'hui **sous le champ** du refus affiché, focus à ce champ.
5. Montant à droite, `1’250.00` à la sortie du champ. Le reste dû proposé a déjà cette forme. La charge envoyée ne change pas.
6. *Compte* se cherche par numéro ou par nom. Les comptes exclus aujourd'hui le restent.
7. Pied du panneau : *Annuler* puis l'action, à droite (BO1). Pendant l'envoi : bouton éteint et « Enregistrement… » ; un second clic,
   *Annuler* ou Échap ne font rien.
8. **Gestes éteints** : chacun de ceux de D2 l'est panneau ouvert, et revient à la fermeture. Un test parcourt la liste.
9. La fiche passe à une autre facture : le panneau est fermé, rien n'est pré-rempli d'une facture sur l'autre.
10. Refus du serveur : l'avis en tête, une seule fois, saisie gardée. Il s'efface à l'envoi suivant.
11. Saisie changée puis départ (lien, menu, *Retour*, fermeture de l'onglet) : confirmation. Saisie intacte, ou règlement enregistré : aucune.
12. **Rien de perdu** : frais de rappel et leur compte ; loyer réglé d'avance (`settlementAllowedFrom`) ; avis de compte bancaire inutilisable ;
    compte choisi qui quitte la liste ; issue inconnue, conflit, relecture en cours et *Relire* ; saisie gardée si la facture se recharge ;
    **comptes illisibles et *Réessayer*** (0.32.0), saisie gardée.

## Tâches

- [ ] **T0 — Reprise.** Après la 0.32.0 et la 80-3, relire les lignes citées. Contrôler que la fusion a gardé dans S et dans les deux pages
  `listsError`, `onRetryLists`, `clearSettleNotice` et les avis « relecture en cours ». Relever de nouveau la liste de D2 : tout bouton neuf
  qui écrit s'y ajoute.
- [ ] **T1 — Tests d'abord, rouges** : le test du composant (AC 3 à 7, 10 à 12, un test par refus) ; tests des deux pages (AC 1, 2, 8, 9, 11).
  Les tests de S, ceux de la 0.32.0 compris, passent au fichier renommé.
- [ ] **T2 — Composant** : `clientError` devient une fonction pure qui rend `{ champ, message }`, sans changer l'ordre des refus ; puis le
  panneau et ses champs. Échap dans la liste ouverte d'`AccountAutocomplete` ferme la liste, non le panneau : l'éprouver.
- [ ] **T3 — Les deux pages** : gestes éteints, focus, toast, fermeture au changement de facture.
- [ ] **T4 — Nom du fichier et inventaires.** Le nom `SettleInvoiceDialog` est écrit dans `scripts/lint-i18n-ownership.js` (une ligne par clé),
  `dates-` (43) et `formulaires-inventory.test.ts` (62), `fx-account-filter-inventory.test.ts` (82), `bank-accounts/provider.test.ts` (124),
  `SettleInvoiceDialogHost.test.svelte` et des commentaires : le chercher partout. Recompter `sitesTotal` et `notice-inventory.test.ts`.
  `dates-inventory` garde la date native.
- [ ] **T5 — Mutations**, chacune rouge : jugement à la frappe ; message sous un autre champ ; Échap pendant l'envoi ; un geste de D2 laissé
  actif ; panneau laissé ouvert au changement de facture ; focus rendu au bouton éteint ; toast remis ; garde de départ retirée ;
  réinitialisation à la relecture ; *Réessayer* retiré.
- [ ] **T6 — E2E.** Specs qui emploient l'écran, par recherche de ses `data-testid` : `invoices`, `invoices_echeancier`,
  `invoices-settle-unknown-outcome`, `invoices-settle-version`, `invoices-settlement-cancel`, `invoice-role-consultation`,
  `consultation-echeancier-contacts-articles`, `montants-ambigus`, `reminder-fees`, `reconciliation-rent-advance`, `bank-accounts-closed`,
  `vat-return-settlement`, `vat-received-settlement`, `vat-mode-transition`. Refaire la recherche. Seuls les sélecteurs changent.
- [ ] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/` (le `.tex` seul) :
  - `facturation.tex` : « le dialogue » ou « la fenêtre » devient « le panneau » (R262, R423, la règle du compte de frais, R284, R286, la date
    refusée, la règle des comptes illisibles de la 0.32.0) ; `factures-recurrentes.tex` 629 de même ;
  - règles à écrire : les autres gestes, et les filtres de l'échéancier, sont éteints tant qu'il est ouvert ; les refus s'affichent sous le
    champ, à l'envoi ; le montant se réécrit à la sortie du champ ; *Compte* se cherche ; le panneau ne se ferme pas pendant l'envoi ;
    quitter la page avec une saisie changée demande confirmation, *Annuler* non.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt, avant et après, sur les deux pages : panneau
  ouvert et gestes éteints, chaque refus, refus du serveur, comptes illisibles, frais de rappel, loyer d'avance, recherche d'un compte,
  envoi en cours.
- [ ] **T9 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Trois modules : `features/invoices`, les pages des factures, `kesh-i18n`.

## Écarts laissés

- Date native : #1897.
- Un refus du serveur qui vise la date ou le montant s'affiche en tête du panneau, non sous le champ (FO4). Les contrôles faits avant l'envoi
  couvrent les cas ordinaires. **Sans issue à ce jour** : à ouvrir avant de fermer #2277.
- `AccountAutocomplete` relie le message au champ, mais ne pose pas `aria-invalid` pour un compte manquant : #2247.

## Angles morts assumés

- **A1** — Un signet ou une page rechargée ne rouvre pas le panneau, comme la fenêtre d'aujourd'hui.
- **A2** — Un geste fait dans un autre onglet n'est pas éteint : le contrôle de version le couvre.

## Hors périmètre

Toute règle de règlement ; les autres fenêtres de la facture (écart soldé, avoir, rappel) ; la réconciliation (116-4b) ; le serveur ; le
règlement des factures fournisseur. Le tri des issues de l'epic non retenues est à la 116-4b.

## Questions

Aucune en suspens.

## Notes de version

- *Enregistrer un règlement* s'ouvre dans la page. Chaque erreur s'affiche sous son champ, quand vous enregistrez, et le compte se cherche par
  numéro ou par nom.

## Change Log

- 2026-12-29 : validation, passe 1 complète de la 116-4 : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 7 LOW. **Fiche coupée** en 116-4a (#2277) et 116-4b
  (#2278). Portés ici, prémisses relues au code : M1 (liste close, changement de facture), M2 (focus), M3 (`AccountAutocomplete`), M4 (toast),
  M5 (états de la 0.32.0), M9 (manuel) ; cinq LOW (garde de départ, noms du fichier, specs E2E, BO1, focus au refus affiché), et le plafond,
  dit dans les deux fiches. Ajoutés à la relecture : les filtres de l'échéancier, que la garde de départ aurait arrêtés ;
  `lint-i18n-ownership.js`, absent du relevé.
- 2026-12-29 : #2280 confirmée hors de la story.
- 2026-12-29 : fiche 116-4 rédigée ; dettes de l'epic relues au code à `60e0f0882` et à la 0.32.0 en intégration.
