# Story 116-4 : solde de l'Epic 116 — enregistrer un règlement et relire les propositions sans hésiter

Status: draft

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers) et comparé à la 0.32.0 en intégration
(`08dea5c20`). Aucune passe de validation à ce jour.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issues, deux (plafond proposé : quatre) : **#2277, #2278**.
Commits : `refs #N`, aucun mot-clé de fermeture. **Ni migration, ni règle métier, ni changement d'API.** Release : celle des loyers.

**Dépend de** : la 80-3 (`AmountInput`) ; la 116-2b close (elle modifie la liste des propositions) ; la reprise de la 0.32.0, qui
modifie les deux mêmes fichiers.

## Récit

En tant que petit bailleur,
je veux voir sous le bon champ ce qui manque à mon règlement, et lire sans effort la liste des paiements proposés,
afin de passer les loyers reçus sans erreur ni double clic.

## État des lieux (relu au code)

**S** = `frontend/src/lib/features/invoices/SettleInvoiceDialog.svelte` ; **P** = `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`.

**#2277, *Enregistrer un règlement*** — rendu par la fiche (`routes/(app)/invoices/[id]/+page.svelte` 2844) et par l'échéancier
(`routes/(app)/invoices/due-dates/+page.svelte` 804).

- Quatre champs dans une fenêtre, sans `FormField` ; trois `<select>` nus (S 369, 389, 414).
- L'erreur se calcule à chaque frappe (`clientError`, S 241-300), s'affiche au pied (S 497-511) et éteint le bouton (S 517) :
  dès qu'on choisit « Espèces ou autre compte », l'écran réclame le compte avant qu'on ait pu le choisir.
- Montant à gauche, sans décimales posées (S 437-444). Pendant l'envoi, le bouton garde son texte (S 517-519).

**#2278, liste des propositions**

- Table écrite à la main, en-têtes sans `scope` (P 1261-1275) ; liste vide en simple paragraphe (P 1155).
- Couleurs brutes : réussite (P 1130), erreurs (P 1154, 1901), pastilles (P 1377, 1419), bordure (P 1785), et tout
  `ScoreBadge.svelte` (vert, jaune, rouge).
- Jusqu'à quatre boutons de texte de 12 px à la suite (P 1641-1700).

## Décisions de la fiche

- **D1** — Le règlement devient un **panneau de page** (`PagePanel`, déjà employé par les contacts et les articles) : c'est la règle du
  Project Lead du 2026-12-10 pour quatre champs et plus. Même composant pour les deux pages, renommé `SettleInvoicePanel`.
- **D2** — Tant que le panneau est ouvert, les autres gestes de la page qui écrivent sont éteints, comme sur la fiche d'un immeuble :
  la fenêtre les couvrait. Échap et *Annuler* ferment, sauf pendant l'envoi.
- **D3** — On juge à l'envoi, puis à la sortie d'un champ déjà signalé. Le message va sous son champ, le focus au premier fautif. Le
  bouton n'est éteint que pendant l'envoi (« Enregistrement… »). Un refus du serveur s'affiche en tête du panneau, en `Notice`.
- **D4** — Aucune règle du règlement ne change : ni les bornes, ni les textes de refus, ni la charge envoyée.
- **D5** — Les gestes d'une ligne **restent des boutons à texte** : ils sont rares, et la charte (BO5) les veut en toutes lettres. Ils
  passent au composant `Button` et se rangent dans la dernière colonne. Ni menu « Plus », ni icône.
- **D6** — Score : 90 % et plus en vert, de 70 à 89 % en orange, au-dessous en rouge, **comme aujourd'hui** (tons `success`, `warning`, `danger` de
  `StatusBadge`). Ni les seuils ni le sens des couleurs ne changent.

## Critères d'acceptation

**Lot A, règlement (#2277)**

1. *Enregistrer un règlement* ouvre un panneau dans la page, sur la fiche et sur l'échéancier ; le focus va au premier champ, et
   revient au bouton à la fermeture.
2. À l'ouverture, aucun message d'erreur, quels que soient le mode et le compte proposés.
3. Un clic sur l'action avec un montant illisible, trop grand ou vide, un compte absent ou une date trop ancienne : aucun appel, le
   message d'aujourd'hui **sous le champ**, `aria-invalid`, focus au premier fautif.
4. Montant à droite, `1’250.00` à la sortie du champ. Le reste dû proposé a déjà cette forme. La charge envoyée ne change pas.
5. Pendant l'envoi : bouton éteint et « Enregistrement… » ; un second clic, Entrée ou Échap ne font rien.
6. Panneau ouvert : aucun autre geste d'écriture de la page n'est possible.
7. **Rien de perdu** : frais de rappel et leur compte, règlement anticipé d'un loyer (`settlementAllowedFrom`), comptes exclus, avis de
   compte bancaire inutilisable, issue inconnue et relecture, saisie gardée si la facture se recharge panneau ouvert.

**Lot B, propositions (#2278)**

8. La table est `ui/table`, chaque en-tête a `scope="col"`, la colonne de sélection a un nom lisible par un lecteur d'écran.
9. La liste vide est un `EmptyState`, au même texte.
10. Plus aucune couleur brute dans P ni dans `ScoreBadge.svelte`. Pastilles en `StatusBadge` ; avis en `Notice`.
11. Les gestes de ligne gardent leur libellé, leur ordre, leurs conditions, leur raison d'être éteints et leur `data-testid`.
12. Accepter, rejeter, choisir une facture, confirmer un client : même comportement ; les specs E2E `reconciliation-*` passent sans
    changer d'attente métier.

**Reprise de la 0.32.0**

13. Une liste illisible montre toujours l'avis et *Réessayer* (#2279) ; l'échec d'un geste laisse toujours la liste affichée (#2281).

## Tâches

- [ ] **T0 — Reprise.** Après la 0.32.0 et la 116-2b, relire les lignes citées. **Contrôler que la fusion a gardé les corrections de
  #2279 et #2281** (`gestureError` et *Réessayer* dans P) : la branche des loyers porte encore l'ancienne forme (P 1153-1154).
- [ ] **T1 — Tests d'abord, rouges** : `SettleInvoiceDialog.test.ts` (AC 2 à 7, un test par refus et par champ) ; tests des deux
  pages (AC 1, 6) ; tests de P et de `ScoreBadge` (AC 8 à 11, une sonde des couleurs brutes).
- [ ] **T2 — Lot A** (AC 1 à 7) : `clientError` devient une fonction pure qui rend `{ champ, message }`, sans changer l'ordre des refus ;
  puis le panneau, ses champs (`FormField`, `NativeSelect`, `AmountInput`) et les deux pages.
- [ ] **T3 — Lot B** (AC 8 à 12) : table, vide, couleurs, boutons, score. Un commit à part.
- [ ] **T4 — Inventaires** recomptés : `formulaires-`, `tableaux-`, `notice-inventory.test.ts`, `sitesTotal`,
  `fx-account-filter-inventory.test.ts` (il nomme le fichier renommé). `dates-inventory` garde la date native.
- [ ] **T5 — Mutations**, chacune rouge : jugement à la frappe ; message sous un autre champ ; Échap pendant l'envoi ; geste laissé
  actif sous le panneau ; réinitialisation à la relecture ; `scope` retiré ; seuil du score déplacé.
- [ ] **T6 — E2E** : `invoices-settle-*`, `invoices_echeancier`, `reminder-fees`, `montants-ambigus`, `reconciliation-*`. Seuls les
  sélecteurs de la fenêtre changent.
- [ ] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/` (le `.tex` seul) :
  - `facturation.tex` § *Enregistrer un règlement* : « le dialogue » devient « le panneau » (R265 à R290, R423, et la règle du
    compte de frais) ; les autres gestes sont éteints tant qu'il est ouvert ; les refus s'affichent sous le champ, à l'envoi ;
  - `reconciliation-bancaire.tex` : les couleurs du score et leur sens ;
  - `faq-et-depannage-utilisateur.tex` 154 et `factures-recurrentes.tex` : même mot. Chercher « dialogue » et « fenêtre ».
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt, avant et après : panneau sur les deux
  pages, chaque refus, frais de rappel, loyer d'avance, envoi en cours ; propositions avec règle, facture fournisseur, loyer ambigu,
  les trois scores, liste vide, liste illisible.
- [ ] **T9 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Cinq modules : `features/invoices`, pages des factures, `features/reconciliation`, `components/ui`, `kesh-i18n`. **À couper en
116-4a (lot A) et 116-4b (lot B) dès le premier recyclage** ; les deux lots ne partagent aucun code.

## Écarts laissés

- Date native du règlement : #1897. Pagination des propositions : #695.

## Issues de l'epic non retenues

| Issue | État | Raison |
|---|---|---|
| #2279, #2281 | **corrigées** dans la 0.32.0 (120-6a, 120-7b) | Contrôle à la reprise (AC 13). |
| #2047 | **corrigée** dans la 0.32.0 (120-3) | À fermer avec elle. |
| #2280 | présente | *Régler des factures…* (`GroupSettlementModal.svelte`, 1519 lignes) : deux tableaux et leurs champs à passer en page. Un chantier, pas un solde. |
| #76 | présente en partie | Le choix entre plusieurs loyers y répond pour les loyers seulement. |
| #2218, #2333, #2334 | présentes | TVA : au contributeur de la TVA. |

## Angles morts assumés

- **A1** — Un signet ou une page rechargée ne rouvre pas le panneau, comme la fenêtre d'aujourd'hui.
- **A2** — Quitter la page panneau ouvert perd la saisie sans question : quatre champs, presque tous proposés.
- **A3** — Sur un écran étroit, la table des propositions défile de côté, comme aujourd'hui.

## Hors périmètre

Toute règle de règlement ou de rapprochement ; les autres fenêtres de la facture (écart soldé, avoir, rappel) et de la réconciliation ;
le serveur ; le règlement des factures fournisseur.

## Question au Project Lead, qui ne bloque pas

- **Q1** — Un score sous 70 % est **rouge**. Le passer en **gris**, car une ressemblance faible n'est pas une erreur ? La story garde le
  rouge sans réponse ; un oui change un ton, un test, la phrase du manuel et les notes de version.

#2280 reste telle quelle pour cette release (réponse de l'orchestrateur, 2026-12-29).

## Notes de version

- *Enregistrer un règlement* s'ouvre dans la page. Chaque erreur s'affiche sous son champ, quand vous enregistrez.
- La liste des propositions de réconciliation est plus lisible.

## Change Log

- 2026-12-29 : #2280 confirmée hors de la story ; le score garde ses couleurs, Q1 ne bloque plus.
- 2026-12-29 : fiche rédigée ; dettes de l'epic relues au code à `60e0f0882` et à la 0.32.0 en intégration.
