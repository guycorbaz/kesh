# Story 116-4b : solde de l'Epic 116 — une liste des propositions lisible

Status: draft

*Rédigée le 2026-12-29, sur le code relu à `60e0f0882` (branche des loyers) et comparé à la 0.32.0 en intégration
(`08dea5c20`). Née de la coupe de la 116-4 (Change Log). Passe 2 à faire.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md` (plafond du solde, décidé : quatre issues ; la 116-4a et la
116-4b en portent une chacune). Issue : **#2278**. Commits : `refs #2278`, aucun mot-clé de fermeture. **Ni migration, ni règle
métier, ni changement d'API.** Release : celle des loyers.

**Dépend de** : la 116-2b close (elle modifie le même fichier) et la reprise de la 0.32.0. Elle n'attend ni la 80-3, ni la 116-4a.

## Récit

En tant que petit bailleur,
je veux lire sans effort la liste des paiements proposés,
afin d'accepter les loyers reçus en sachant ce que j'accepte.

## État des lieux (relu au code)

**P** = `frontend/src/lib/features/reconciliation/ReconciliationProposals.svelte`.

- Table écrite à la main, en-têtes sans `scope`, colonne de sélection sans nom (P 1261-1275) ; liste vide en simple paragraphe (P 1155).
- Six sites de couleur brute dans P : compteur de réussite (1130), erreur de lecture (1154), pastilles *Règle* (1377) et *Facture
  fournisseur* (1419), « déjà comptabilisée » (1785), titre « Échecs partiels » (1901) ; et tout `ScoreBadge.svelte`.
- Jusqu'à quatre boutons de texte de 12 px à la suite (P 1641-1700).
- `ScoreBadge.test.ts` recopie la formule des seuils au lieu de rendre le composant : changer un seuil le laisse vert.
- `ui/table` pose déjà `scope="col"` sur ses en-têtes, mais aussi `whitespace-nowrap` sur chaque cellule (`table-cell.svelte`).
- `Notice` n'a que deux tons, `erreur` et `attention`, et enveloppe son texte dans un `<p>` : ni une réussite, ni une liste n'y entrent.

## Décisions de la fiche

- **D1** — Cible de chaque site de couleur :

| Site | Cible |
|---|---|
| compteur de réussite | texte, jeton `text-success` |
| erreur de lecture, échec d'un geste | `Notice` `erreur`, tels que la 0.32.0 les a faits |
| pastille *Règle* | `StatusBadge` `info` |
| pastille *Facture fournisseur* | `StatusBadge` `warning` |
| « déjà comptabilisée » | `Notice` `attention`, `id` et `data-testid` gardés |
| titre « Échecs partiels » | texte, jeton `text-error` ; la liste ne change pas |
| score | `StatusBadge` : D3 |

- **D2** — Les gestes d'une ligne **restent des boutons à texte** : ils sont rares, et la charte (BO5) les veut en toutes lettres. Ils passent au
  composant `Button` et se rangent dans la dernière colonne. Ni menu « Plus », ni icône. L'issue parle de TA9 : la PR qui la ferme le dit.
- **D3** — Score : 90 % et plus en vert, de 70 à 89 % en orange, au-dessous en rouge, **comme aujourd'hui** (tons `success`, `warning`,
  `danger`). Ni les seuils ni le sens des couleurs ne changent.
- **D4** — Les cellules de texte **passent à la ligne** (`whitespace-normal`, patron de la liste des baux) ; date, montant et score restent sur une ligne.

## Critères d'acceptation

1. La table est `ui/table`, chaque en-tête a `scope="col"`, la colonne de sélection a un nom lisible par un lecteur d'écran.
2. *Contrepartie* et *Proposition* passent à la ligne. À 1280 px, une proposition à phrase longue (loyer à choisir, code TVA, écart) n'élargit
   pas la page.
3. La liste vide est un `EmptyState`, au même texte.
4. Plus aucune couleur brute dans P ni dans `ScoreBadge.svelte` ; chaque site a la cible de D1.
5. Les gestes de ligne gardent leur libellé, leur ordre, leurs conditions, leur raison d'être éteints et leur `data-testid`.
6. Les scores 90, 89, 70 et 69 % rendent les tons vert, orange, orange, rouge, éprouvés sur le composant **rendu**.
7. Accepter, rejeter, choisir une facture, confirmer un client : même comportement ; les specs E2E `reconciliation-*` passent sans changer
   d'attente métier.
8. **#2279 tient après la fusion** : une liste illisible montre l'avis et *Réessayer* ; l'échec d'un geste (`gestureError`) laisse la liste affichée.
9. **#2281 tient après la fusion** : dans le panneau d'écart (`GapTreatmentPanel.svelte`), *Annuler* puis *Confirmer*, à droite, en `Button` ;
   le compte de l'écart est dans un `FormField`.

## Tâches

- [ ] **T0 — Reprise.** Après la 0.32.0 et la 116-2b, relire les lignes citées. **Contrôler que la fusion a gardé les deux corrections** : AC 8
  dans P (la branche des loyers porte encore l'ancienne forme, 1153-1154) et AC 9 dans `GapTreatmentPanel.svelte`, avec leurs tests.
- [ ] **T1 — Tests d'abord, rouges** : P (AC 1 à 5), avec une sonde des couleurs brutes dont on prouve qu'elle voit un cas posé exprès ;
  `ScoreBadge.test.ts` récrit en test de rendu (AC 6).
- [ ] **T2 — Table, vide, cellules** (AC 1 à 3).
- [ ] **T3 — Couleurs, pastilles, score, boutons** (AC 4 à 6).
- [ ] **T4 — Inventaires** recomptés : `tableaux-inventory.test.ts` (P en sort), `notice-inventory.test.ts`, la garde des pastilles
  (`status-badge.test.ts`), `sitesTotal`.
- [ ] **T5 — Mutations**, chacune rouge : seuil du score déplacé ; `scope` retiré ; nom de la colonne de sélection retiré ; couleur brute
  remise ; raison d'un bouton éteint retirée ; *Réessayer* retiré.
- [ ] **T6 — E2E** : toutes les specs `reconciliation-*`.
- [ ] **T7 — Manuel**, `docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex` (le `.tex` seul) : les trois couleurs du score, leurs
  seuils, et qu'un score faible demande une vérification, non une correction. Contrôler ce que le chapitre dit déjà des pastilles.
- [ ] **T8 — Recette visuelle**, thème clair, base de démonstration, captures hors du dépôt, avant et après, à 1280 px : proposition par règle,
  facture fournisseur, loyer ambigu, phrase longue, déjà comptabilisée, les trois scores, réussite, échecs partiels, liste vide, liste
  illisible, panneau d'écart.
- [ ] **T9 — Gates** : ciblés pendant la boucle ; gate complet et E2E complet au dernier commit de code.

Deux modules : `features/reconciliation`, `kesh-i18n` ; aucun composant commun ne change.

## Écarts laissés

- Pagination : #695.

## Issues de l'epic non retenues

| Issue | État | Raison |
|---|---|---|
| #2279, #2281 | **corrigées** dans la 0.32.0 (120-6a, 120-7b) | Contrôle à la reprise (AC 8, 9). |
| #2047 | **corrigée** dans la 0.32.0 (120-3) | À fermer avec elle. |
| #2280 | présente | *Régler des factures…* (`GroupSettlementModal.svelte`, 1519 lignes) : un chantier, pas un solde. Reste telle quelle pour cette release (réponse de l'orchestrateur, 2026-12-29). |
| #76 | présente en partie | Le choix entre plusieurs loyers y répond pour les loyers seulement. |
| #2218, #2333, #2334 | présentes | TVA : au contributeur de la TVA. |

## Angles morts assumés

- **A1** — Sur un écran étroit, la table défile de côté, comme aujourd'hui.

## Hors périmètre

Toute règle de rapprochement ; les fenêtres de la réconciliation ; le règlement depuis une facture (116-4a) ; le serveur.

## Question au Project Lead, qui ne bloque pas

- **Q1** — Un score sous 70 % est **rouge**. Le passer en **gris**, car une ressemblance faible n'est pas une erreur ? La story garde le
  rouge sans réponse ; un oui change un ton, un test, la phrase du manuel et les notes de version.

## Notes de version

- La liste des propositions de réconciliation est plus lisible : les textes longs passent à la ligne, et les couleurs sont celles du reste de Kesh.

## Change Log

- 2026-12-29 : validation, passe 1 complète de la 116-4 : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 7 LOW. **Fiche coupée** en 116-4a (#2277) et 116-4b
  (#2278). Portés ici, prémisses relues au code : M6 (#2281 est le panneau d'écart, non la liste affichée), M7 (cible site par site), M8
  (`whitespace-nowrap`) ; un LOW (`ScoreBadge.test.ts`), et le plafond, dit dans les deux fiches.
- 2026-12-29 : le score garde ses couleurs, Q1 ne bloque plus.
- 2026-12-29 : fiche 116-4 rédigée ; dettes de l'epic relues au code à `60e0f0882` et à la 0.32.0 en intégration.
