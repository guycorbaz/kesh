# Story 116-2a : loyer payé en moins, proposé en paiement partiel

Status: draft (fiche rédigée ; validation à ouvrir)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources :
`epic-116-reglement-loyers.md`, la section « Epic 116 » de l'epic 80, la fiche 80-5a, le code relu à cette tête. Née de la
coupe de la 116-2 : l'autre moitié est la 116-2b. Elle suppose la 80-5a et la 116-1 fusionnées.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire). Branche : `story/116-2a-loyer-paye-en-moins`.
**Aucune migration.** Dépend de : 80-5a, 116-1. Bloque : 116-2b.

## Ce qui est déjà décidé

- **D1** — Un loyer payé en moins laisse un **reste dû** ; la perte n'est jamais la proposition par défaut.
- **D2** — La règle ne vaut que pour les factures de loyer (`lease_kind = 'rent'`). Les autres ne changent pas.
- **D3** — Rien ne s'accepte sans un clic.

## Story

En tant que bailleur,
je veux qu'un loyer payé en moins soit proposé comme paiement partiel de ce loyer,
afin que le reste demeure dû, au lieu de passer en perte ou de m'obliger à chercher la facture.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

- **La requête des candidates s'arrête à cinq centimes** sous le reste dû : `find_unpaid_invoices_for_window`
  (`kesh-db/src/repositories/reconciliation.rs`), condition `amount_due BETWEEN ? AND ? + ?`. Un loyer payé 100 francs de
  moins **n'est pas proposé du tout**.
- **Le règlement partiel existe** : `accept_one_invoice` (`routes/reconciliation.rs`) enregistre un partiel quand le
  paiement est inférieur au reste dû, et `paid_at` reste vide. Il recalcule la note et refuse une note nulle
  (`RECONCILIATION_SCORE_TOO_LOW`).
- **La perte par défaut est à l'écran** : `gapTreatment` (`group-settlement.ts`), seule définition, rend `loss` pour une
  seule facture client payée en moins au-delà du seuil. Elle sert la fenêtre *Régler des factures…*
  (`GroupSettlementModal.svelte`) et le panneau de l'écart de la ligne (`proposal-gap.ts`, `GapTreatmentPanel.svelte`).
- `settleWithLoss` enchaîne : relecture de la facture, règlement (`settleInvoice`), rattachement à la transaction
  (`linkTransaction`), puis perte (`writeOffAfterPayment`).
- **La note de référence `0.5`** ne demande que quatre caractères communs en tête (`matching.rs`) : deux factures de la
  même année les partagent. Ce n'est pas une identité.
- La ligne affiche le numéro et le montant de la facture, **pas le nom du client**. `ReconciliationCandidate` et
  `GroupCandidate` ne portent ni genre ni période.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`.

## Critères d'acceptation

### Serveur

1. **AC-1 — Une lecture de plus.** `find_underpaid_rents_for_window` : même SQL commun (`unpaid_invoices_in_window_sql`),
   condition `lease_kind <=> 'rent'` et reste dû **supérieur** au montant payé plus la tolérance ; crédits seulement,
   même fenêtre de dates que la 116-1, même ordre d'imputation. Aucun recouvrement avec la lecture actuelle. Elle ne sert
   ni une carte de crédit, ni une devise étrangère.
2. **AC-2 — Une identité forte est exigée.** Un loyer payé en moins n'est proposé que si sa note de référence ou de
   contact vaut `1.0`. Le préfixe commun (`0.5`) ne suffit pas. Le plafond de la lecture (200 loyers) s'applique avant
   ce filtre : angle mort écrit.
3. **AC-3 — Place dans la liste.** Ces candidates suivent `order_candidates` sans changement : après un montant exact,
   avant une règle d'affectation. Entre plusieurs loyers du même locataire, l'échu le premier. Le cas où le montant exact
   d'un **autre** client passe devant se traite en 116-2b (Q2 de l'epic).
4. **AC-4 — Acceptation.** `{type: "invoice"}`, sans champ nouveau : règlement partiel existant, une écriture du montant
   payé, `paid_at` vide, reste dû exact. Aucune perte, aucune correction de TVA.
5. **AC-5 — Champs additifs.** Les candidates de facture client et celles du règlement groupé portent `leaseKind`,
   `leasePeriodStart`, `leasePeriodEnd` (`null` hors bail).

### Écran

6. **AC-6 — La ligne** montre, pour un loyer, le locataire et la période. Payé en moins, elle dit le payé, le dû et le
   reste (§ « Textes »). *Accepter* est actif ; aucun panneau d'écart.
7. **AC-7 — `gapTreatment` gagne un genre `partial`** : une seule facture, de loyer, payée en moins au-delà du seuil.
   Jusqu'au seuil, le compte d'arrondi reste proposé. Seuil illisible, pour un loyer : `partial`. Toute autre facture :
   inchangé.
8. **AC-8 — Fenêtre *Régler des factures…*** avec un seul loyer payé en moins : phrase du reste dû, aucun compte demandé,
   aucun compte de pertes exigé. L'envoi suit `settleWithLoss` **sans sa dernière étape**. C'est aussi le chemin d'un
   payeur non reconnu. Ses issues d'échec (règlement fait, rattachement refusé) gardent leurs messages.
9. **AC-9 — La perte reste un geste explicite**, depuis la fiche de la facture (« Solder le reste »). Plusieurs factures
   payées en moins : inchangé, un compte est demandé.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-rent-partial` | { $paid } payé pour { $due } dû ; il restera { $rest } à payer. | { $paid } bezahlt für { $due } geschuldet; es bleiben { $rest } zu zahlen. | { $paid } pagato per { $due } dovuto; resteranno { $rest } da pagare. | { $paid } paid for { $due } due; { $rest } will remain to be paid. |
| `reconciliation-rent-of` | Loyer du { $start } au { $end }, { $tenant } | Mietzins vom { $start } bis { $end }, { $tenant } | Pigione dal { $start } al { $end }, { $tenant } | Rent from { $start } to { $end }, { $tenant } |
| `reconciliation-rent-partial-loss-hint` | Pour renoncer au reste, soldez-le depuis la fiche de la facture. | Um auf den Rest zu verzichten, buchen Sie ihn auf der Rechnungsseite aus. | Per rinunciare al resto, saldarlo dalla pagina della fattura. | To give up the balance, write it off from the invoice page. |

## Tests et mutations

- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_paye_en_moins_lu`, `facture_ordinaire_payee_en_moins_non_lue`,
  `loyers_a_cinq_centimes_pres_lus_une_seule_fois`, `decompte_paye_en_moins_non_lu`.
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `loyer_paye_en_moins_propose_par_le_nom`, `…_par_le_numero`,
  `prefixe_commun_ne_suffit_pas`, `payeur_inconnu_rien_de_propose`, `accepter_laisse_le_reste_du` (écriture, reste dû,
  aucune perte), `second_paiement_solde_le_loyer`, `loyer_partiel_passe_avant_une_regle`,
  `les_candidates_portent_genre_et_periode` ; `reconciliation_group_e2e.rs` : mêmes champs.
- **Concurrence** : `deux_acceptations_partielles_du_meme_loyer` — deux transactions, en parallèle : les deux règlements
  s'additionnent sans dépasser le dû, ou le second se refuse.
- **Vitest** : `group-settlement.test.ts` (`gapTreatment` : table complète, seuil illisible compris ; envoi sans perte),
  `proposal-gap.test.ts`, `GroupSettlementModal.test.ts`, `ReconciliationProposals.test.ts`.
- **Playwright** : `reconciliation-rent-partial.spec.ts` — payeur reconnu, puis payeur inconnu par la fenêtre.

| Mutation | Test qui rougit |
|---|---|
| M1 : filtre `lease_kind` retiré | `facture_ordinaire_payee_en_moins_non_lue` |
| M2 : `0.5` accepté comme identité | `prefixe_commun_ne_suffit_pas` |
| M3 : `partial` rendu pour toute facture | `gapTreatment`, facture ordinaire |
| M4 : perte maintenue après le règlement | `GroupSettlementModal`, aucun appel à la perte |
| M5 : borne basse sans la tolérance | `loyers_a_cinq_centimes_pres_lus_une_seule_fois` |

## Recette visuelle

Données inventées, hors du dépôt : ligne d'un loyer exact ; ligne d'un loyer payé en moins ; fenêtre avec un loyer payé en
moins ; même fenêtre avec une facture ordinaire (perte, inchangée).

## Tâches

- [ ] **T0** — Relire la 80-5a et la 116-1 livrées ; relire les états d'échec de `settleWithLoss`.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — Dépôt et routes (AC-1 à AC-5), guide de l'API ; commit.
- [ ] **T3** — Écran (AC-6 à AC-9), quatre langues, `sitesTotal` ; commit.
- [ ] **T4 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` : algorithme de proposition, lignes en écart,
  règlement groupé (la règle de la perte sur débiteur gagne son exception) ; `faq-et-depannage-utilisateur.tex`. Règles visibles : un loyer payé
  en moins est proposé si le nom ou le numéro est reconnu ; il reste dû ; jusqu'au seuil, la différence va au compte
  d'arrondi ; payeur inconnu : passer par *Régler des factures…* ; la perte se passe depuis la facture ; une facture
  ordinaire payée en moins garde sa règle ; vérifier qu'un virement plus petit concerne bien le loyer ; le reste se relance
  selon les règles des rappels.
- [ ] **T5** — Mutations, recette visuelle.
- [ ] **T6** — Gate complet (`kesh-db`), E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Angles morts assumés** : un virement du locataire sans rapport avec le loyer (clé, charges facturées à part) est
  proposé en partiel, et l'écran dit ce qui restera dû ; un nom de contact très court se reconnaît trop facilement, comme
  aujourd'hui ; au-delà de 200 loyers ouverts plus grands que le paiement, les derniers échus ne sont pas lus ; une
  facture de loyer écrite à la main garde les règles ordinaires.
- **Sauvegarde, export, audit** : rien ne change ; le règlement partiel garde sa trace d'audit.
- **Recoupement** : les Epics 86 et 87 changent `accept_one_invoice` et `settle_invoice` ; un partiel y transfère la TVA
  au prorata. Le test d'acceptation se rejoue après fusion.
- **Périmètre exclu** : choix entre loyers (116-2b), partiel proposé pour une facture ordinaire, trop-perçu.

### Écarts entre l'epic et le code

1. L'epic disait « jamais en perte par défaut » : au-delà de cinq centimes, la ligne ne propose aujourd'hui rien du tout.
2. L'epic citait `kesh-reconciliation` ; c'est `kesh-db` qui change.

## Questions au Project Lead

Aucune qui bloque. La place d'un loyer payé en moins derrière un montant exact est la question Q2 de l'epic, traitée en
116-2b.

## Notes de version

- Un loyer payé en moins est proposé en paiement partiel quand son locataire ou son numéro est reconnu ; le reste demeure
  dû. Kesh ne propose plus la perte pour un loyer.
- Le rapprochement affiche le locataire et la période d'un loyer. API : `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`.

## Change Log

- 2026-12-26 — Fiche rédigée, née de la coupe de la 116-2.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
