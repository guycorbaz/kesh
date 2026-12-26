# Story 116-2b : loyers ambigus, choix du loyer et mois restant dus

Status: draft (fiche rédigée, reprise le 2026-12-26 après les réponses du Project Lead ; validation à ouvrir)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`, reprise le même jour. Sources :
`epic-116-reglement-loyers.md`, la section « Epic 116 » de l'epic 80, les fiches 116-2a, 116-5 et 116-6, le code relu à
cette tête. Née de la coupe de la 116-2. Les questions portent les numéros du fichier d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire). Branche : `story/116-2b-loyers-ambigus`.
**Aucune migration.** Dépend de : 116-1, 116-5, 116-6, 116-2a. Bloque : rien.

## Ce qui est déjà décidé (Project Lead, 25 et 26 décembre 2026)

- **D1** — Payeur non reconnu, et un loyer à égalité avec **au moins une autre facture**, loyer ou non : Kesh le signale,
  montre le client et la période de chacune, n'en met aucune en avant. *Accepter* reste grisé jusqu'au choix (Q3).
- **D2** — Loyers à égalité tous **du même bail** : pas de choix obligatoire. Le plus ancien est proposé (Q4).
- **D3** — Un loyer payé en moins, au payeur reconnu, derrière la facture d'un autre client au montant exact : choix
  obligatoire (Q2).
- **D4** — Toute ligne qui propose un loyer alors que d'autres restent ouverts dit clairement **quel mois sera réglé,
  quels mois resteront dus**, et offre d'en choisir un autre. Locataire reconnu ou non. « Il faut que ce soit clairement
  affiché pour éviter des erreurs qui pourraient avoir des conséquences légales. »
- **D5** — Un nom **douteux** (116-6) n'est pas une identité : le choix ou la confirmation reste demandé.
- **D6** — Entre factures ordinaires seulement, l'ordre d'imputation reste seul juge, homonymes et noms proches à part (116-6).
- **D7** — La borne de 30 jours est **levée pour les loyers** (Q9).

## Story

En tant que bailleur,
je veux voir quel loyer un paiement va régler et ce qui restera dû, et choisir moi-même quand il y a un doute,
afin de ne pas solder la dette d'un autre, ni le mauvais mois.

## État des lieux (relu au code le 2026-12-26, `aa1b9b50a`)

- Le serveur rend **toutes** les candidates (`ReconciliationProposal.candidates`) ; `order_candidates` les trie par rang,
  note, puis ordre d'imputation. L'écran ne lit que `candidates[0]` (`ReconciliationProposals.svelte` :
  `acceptableCandidate`, `onAccept`, rendu de la ligne), et le dit au-dessus de la liste
  (`reconciliation-labels-priority-hint`).
- La 116-6 livre la ligne en attente d'un geste : `review` et `row_review` au serveur, `awaitingGesture` et `withChoice` à
  l'écran. Cette story y ajoute deux raisons, et rien d'autre.
- **La borne de 30 jours cache les vieux loyers.** `INVOICE_PAYMENT_ANCHOR_PREDICATE_SQL` et `InvoiceDateWindow::check`
  (`kesh-db/src/repositories/reconciliation.rs`) écartent une facture échue depuis plus de 30 jours sans rappel récent, à
  la proposition comme à l'acceptation. Un locataire en retard de quatre mois se voit donc proposer un loyer **récent, non
  le plus ancien**, sans que l'écran le dise. C'est contraire à D2.
- **Deux virements égaux du même locataire** reçoivent tous deux la même facture. Acceptés ensemble, le second échoue
  (facture déjà soldée) : les livres restent justes, mais l'échec n'explique rien.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`.

La fiche **ne se coupe pas** (Q8, tranchée le 2026-12-26). Un cinquième module ne la découpe pas ; un sixième se signalerait
au Project Lead avant d'aller plus loin. Aucun n'est en vue.

## Critères d'acceptation

**Identité forte** : la référence QR ou le numéro complet désigne la facture (116-5), ou la note de contact vaut `1.0`. Un
début commun de quatre caractères, ou un nom douteux, ne suffit pas.

### Choix obligatoire

1. **AC-1 — `row_review` gagne deux raisons de choix.** Soit :
   - **E**, les factures client au montant exact et sans identité forte, noms douteux compris ;
   - **P**, les loyers payés en moins proposés par la 116-2a, au nom ferme ou douteux.

   Le choix se pose si la première candidate est dans E, si E ∪ P compte **au moins deux** factures, dont **au moins un
   loyer**. Il ne se pose pas quand toutes sont des loyers du **même bail** et qu'aucune n'est désignée par la référence ou
   le numéro. Raison : `partial_rent_identified` si P n'est pas vide, `unidentified_payer` sinon.
   Priorité : `several_customers` (116-6), puis ces deux raisons, puis la confirmation du nom douteux.
2. **AC-2 — `invoiceIds`** = E ∪ P, triées comme en 116-6, jamais par ordre d'imputation, qui en mettrait une en avant.
   L'ordre des `candidates` ne change pas. Les candidates portent `leaseId`.
3. **AC-3 — Même geste, mêmes règles d'écran** que le choix de la 116-6 : rien de coché, *Accepter* grisé. La phrase du
   haut de page dit l'exception.

### Mois réglé, mois restant dus

4. **AC-4 — Le plus ancien loyer est vraiment proposé.** La borne de 30 jours ne s'applique plus aux factures de loyer
   (`lease_kind <=> 'rent'`). La proposition remonte alors **sans limite d'ancienneté** à tout loyer validé et non soldé, de
   l'échu le plus ancien au plus récent ; seul le nombre de factures lues la borne. Les autres factures, décomptes compris,
   gardent les 30 jours.
   **Une même règle à la proposition et à l'acceptation** : le prédicat de la requête commune
   (`unpaid_invoices_in_window_sql`, donc aussi les loyers payés en moins et les loyers dépassés de quelques centimes) et
   `InvoiceDateWindow::check`, qu'`accept_one_invoice` appelle. La structure que la 116-1 lui passe gagne un second champ,
   l'ancienneté levée, au lieu d'un booléen de plus. Sans la règle à
   l'acceptation, un vieux loyer serait proposé puis refusé (`PaymentTooLate`). La borne **haute**, un mois d'avance, ne change pas (116-1). Le règlement
   groupé et la fiche de la facture n'ont jamais eu de borne d'ancienneté.
5. **AC-5 — `openRents`** sur chaque candidate de loyer : tous les loyers validés à reste dû positif du **même
   locataire**, elle comprise, tous baux confondus, du plus ancien échu au plus récent : `invoiceId`, `invoiceNumber`,
   `leaseId`, `periodStart`, `periodEnd`, `amountDue`, `dueDate`. Une seule requête pour toute la page. La liste ne dépend
   ni du montant payé ni du plafond des candidates.
6. **AC-6 — La ligne le dit**, dès que `openRents` compte plus d'un loyer, sans clic ni bulle : le mois qui sera réglé ;
   chaque mois qui restera dû, avec son montant et son échéance ; pour un paiement partiel, le reste du mois visé en
   fait partie. Les loyers dont l'échéance suit la date du paiement sont à part (« pas encore échus »). Une phrase
   rappelle la règle (§ « Textes »). Au-delà de six mois, les six plus anciens, puis le nombre et le total des autres.
   Dans un choix obligatoire, l'affichage paraît une fois le choix fait.
7. **AC-7 — *Choisir un autre loyer*** : bouton de la ligne, facultatif, offert si une autre candidate est un loyer du
   même locataire. Il ouvre la liste de la 116-6, le loyer proposé coché. La ligne n'attend rien. Après le choix, les
   mois restant dus se recalculent. Un loyer ouvert qui n'est pas candidat (montant inférieur au paiement, par exemple)
   figure dans la liste sans pouvoir être choisi, avec renvoi à *Régler des factures…*.
8. **AC-8 — Deux lignes pour le même loyer.** Si les paiements sélectionnés pour une même facture de loyer dépassent son
   reste dû, *Accepter* est grisé et la phrase invite à choisir un autre loyer sur l'une des lignes, ou à accepter l'une
   d'abord. Kesh ne répartit rien de lui-même. Deux moitiés d'un même loyer restent acceptables ensemble. Le serveur garde
   son refus.

## Les deux cas d'usage

**Ancien et nouveau locataire.** L'ancien doit mars, 1500 francs. Le nouveau entre le 1er avril, au même loyer ; avril est
validé. Le 28 mars arrivent 1500 francs, sous un nom inconnu, sans numéro. Kesh montre les deux loyers et attend. Le
bailleur choisit avril ; mars reste dû par l'ancien. Si avril **n'est pas encore validé**, mars est seul : aucun choix à
poser. La ligne montre le nom de l'ancien (116-2a), et le manuel dit de valider les loyers avant de rapprocher.

**Quatre mois de retard.** Le locataire doit septembre à décembre, 1500 francs chacun. Fin décembre, il verse deux fois
1500 francs : le loyer du mois et un arriéré. Les deux lignes proposent septembre et annoncent octobre, novembre et
décembre restant dus. Sélectionnées ensemble, elles grisent *Accepter*. Le bailleur lit les communications, choisit
décembre sur la ligne que le locataire a désignée, laisse septembre sur l'autre, et accepte.

## Textes

Les libellés de la liste et de la ligne en attente viennent de la 116-6.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-unidentified-payer` | Plusieurs factures correspondent à ce montant et le payeur n’est pas reconnu avec certitude. Choisissez la bonne. | Mehrere Rechnungen passen zu diesem Betrag und der Zahler wurde nicht sicher erkannt. Wählen Sie die richtige. | Più fatture corrispondono a questo importo e chi ha pagato non è riconosciuto con certezza. Scegliere quella giusta. | Several invoices match this amount and the payer is not recognised with certainty. Choose the right one. |
| `reconciliation-review-partial-rent` | Ce paiement semble venir d’un locataire dont le loyer est plus élevé, mais il égale aussi une autre facture. Choisissez la bonne. | Diese Zahlung scheint von einem Mieter mit höherem Mietzins zu stammen, entspricht aber auch einer anderen Rechnung. Wählen Sie die richtige. | Questo pagamento sembra provenire da un inquilino con una pigione più alta, ma corrisponde anche a un’altra fattura. Scegliere quella giusta. | This payment seems to come from a tenant whose rent is higher, but it also equals another invoice. Choose the right one. |
| `reconciliation-rent-settles` | Ce paiement réglera le loyer : { $period }. | Diese Zahlung begleicht den Mietzins: { $period }. | Questo pagamento salderà la pigione: { $period }. | This payment will settle the rent: { $period }. |
| `reconciliation-rent-settles-partly` | Ce paiement réglera une partie du loyer : { $period }. | Diese Zahlung begleicht einen Teil des Mietzinses: { $period }. | Questo pagamento salderà una parte della pigione: { $period }. | This payment will settle part of the rent: { $period }. |
| `reconciliation-rent-remaining` | Resteront dus : | Weiterhin geschuldet: | Resteranno dovuti: | Still owed: |
| `reconciliation-rent-not-yet-due` | Pas encore échus : | Noch nicht fällig: | Non ancora scaduti: | Not yet due: |
| `reconciliation-rent-remaining-more` | et { $count } autres, { $total } au total | und { $count } weitere, insgesamt { $total } | e altri { $count }, { $total } in totale | and { $count } more, { $total } in total |
| `reconciliation-rent-imputation` | Si le locataire a indiqué quel loyer il paie, choisissez-le. Sinon, le plus ancien loyer échu est réglé d’abord. | Hat der Mieter angegeben, welchen Mietzins er bezahlt, wählen Sie diesen. Sonst wird der älteste fällige Mietzins zuerst beglichen. | Se l’inquilino ha indicato quale pigione paga, scegliere quella. Altrimenti è saldata per prima la pigione scaduta da più tempo. | If the tenant stated which rent is being paid, choose it. Otherwise the oldest rent due is settled first. |
| `reconciliation-rent-choose-other` | Choisir un autre loyer | Anderen Mietzins wählen | Scegliere un’altra pigione | Choose another rent |
| `reconciliation-rent-same-twice` | Les paiements sélectionnés pour le loyer { $period } dépassent ce qui reste dû. Choisissez un autre loyer sur l’une des lignes, ou acceptez-en une d’abord. | Die für den Mietzins { $period } ausgewählten Zahlungen übersteigen den offenen Betrag. Wählen Sie bei einer Zeile einen anderen Mietzins oder nehmen Sie zuerst eine an. | I pagamenti selezionati per la pigione { $period } superano quanto resta dovuto. Scegliere un’altra pigione su una delle righe, oppure accettarne prima una. | The payments selected for the rent { $period } exceed what is still owed. Choose another rent on one of the lines, or accept one first. |

`reconciliation-labels-priority-hint` gagne une phrase dans les quatre langues : « Dans le doute sur le payeur ou sur le
loyer, Kesh vous demande de choisir ou de confirmer. »

## Tests et mutations

- **`kesh-api`**, unitaires de `row_review` : `deux_loyers_de_deux_baux`, `un_loyer_et_une_facture_ordinaire`,
  `loyers_du_meme_bail_pas_de_choix`, `meme_bail_et_une_facture_ordinaire_choix`, `locataire_reconnu_pas_de_choix`,
  `nom_douteux_parmi_plusieurs_loyers_choix`, `loyer_partiel_reconnu_derriere_un_montant_exact`,
  `partiel_designe_par_son_numero_meme_bail_choix`, `prefixe_commun_n_est_pas_une_identite`,
  `factures_ordinaires_seules_pas_de_choix`.
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_echu_depuis_quatre_mois_propose`,
  `facture_ordinaire_echue_depuis_quatre_mois_ecartee`, `borne_des_loyers_sql_et_rust_d_accord` (31 jours,
  un an, dix ans), `decompte_echu_depuis_quatre_mois_ecarte`,
  `loyers_ouverts_du_locataire` (deux baux, partiel, soldé, brouillon, autre société).
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `ancien_et_nouveau_locataire`, `avril_non_valide_mars_seul_candidat`,
  `quatre_mois_de_retard_propose_le_plus_ancien` (et `openRents` complet), `accepter_le_loyer_du_mois_choisi` (les
  arriérés intacts), `accepter_un_loyer_echu_depuis_quatre_mois`.
- **Concurrence** : `deux_lignes_meme_loyer_acceptees_ensemble` — appel direct : une seule écriture, la seconde dans
  `failed[]`.
- **Vitest** : `rent-remaining.test.ts` (somme par facture, mois restants, partiel compris, plus de six mois),
  `ReconciliationProposals.test.ts` (rien de coché au choix obligatoire ; proposé coché au choix facultatif ; *Accepter*).
- **Playwright** : `reconciliation-rent-choice.spec.ts` et `reconciliation-rent-arrears.spec.ts`, les deux cas d'usage en
  entier.

| Mutation | Test qui rougit |
|---|---|
| M1 : deux loyers exigés au lieu d'un | `un_loyer_et_une_facture_ordinaire` |
| M2 : exception du même bail retirée | `loyers_du_meme_bail_pas_de_choix` |
| M3 : P ignoré | `loyer_partiel_reconnu_derriere_un_montant_exact` |
| M4 : nom douteux compté comme identité | `nom_douteux_parmi_plusieurs_loyers_choix` |
| M5 : `bears_identity_hint` au lieu de l'identité forte | `prefixe_commun_n_est_pas_une_identite` |
| M6 : première option cochée au choix obligatoire | `ReconciliationProposals.test.ts`, rien de coché |
| M7 : envoi de `candidates[0]` malgré le choix | `reconciliation-rent-choice.spec.ts` |
| M8 : borne de 30 jours gardée à l'acceptation seule | `accepter_un_loyer_echu_depuis_quatre_mois` |
| M9 : borne levée pour toute facture | `facture_ordinaire_echue_depuis_quatre_mois_ecartee` |
| M10 : `openRents` tiré des candidates | `quatre_mois_de_retard_propose_le_plus_ancien`, avec un reste inférieur au paiement |
| M11 : somme par loyer non contrôlée | `reconciliation-rent-arrears.spec.ts` |

## Recette visuelle

Données inventées, hors du dépôt : choix obligatoire avant et après ; loyer et facture ordinaire ; ligne d'un locataire en
retard, mois restants lisibles sans clic ; choix facultatif ouvert ; paiement partiel ; plus de six mois ; deux lignes pour
le même loyer.

## Tâches

- [ ] **T0** — Relire les 116-5, 116-6 et 116-2a livrées.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — Dépôt : borne des loyers, loyers ouverts du locataire ; commit.
- [ ] **T3** — `row_review`, `openRents`, `leaseId`, guide de l'API ; commit.
- [ ] **T4** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [ ] **T5 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` : la borne de 30 jours, la candidate affichée, et
  deux sous-sections à la suite du § « À score égal, la facture échue la première », pour les deux cas d'usage ;
  `faq-et-depannage-utilisateur.tex` : la borne de 30 jours. Règles visibles : quand Kesh oblige à choisir, et ce que la
  liste contient ; un loyer seul face à une facture ordinaire aussi ; loyers du même bail : le plus ancien proposé, sans
  choix obligatoire ; ce que la ligne annonce ; le locataire peut désigner le loyer qu'il paie, sinon le plus ancien échu
  d'abord (art. 86 et 87 CO) ; lire la communication ; les loyers n'ont pas la limite de 30 jours et restent
  proposés tant qu'ils ne sont pas soldés ; un loyer auquel on renonce se solde depuis sa fiche ; deux paiements pour un
  même loyer ; un autre mois d'un montant différent se règle par *Régler des factures…* ; valider les loyers du mois avant
  de rapprocher ; corriger une erreur (annuler le rapprochement) ; en cas de mise en demeure, vérifier l'imputation avant
  d'accepter.
- [ ] **T6** — Mutations, recette visuelle.
- [ ] **T7** — Gate complet (`kesh-db`), E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Angles morts assumés** : un nom court contenu par hasard dans celui du payeur vaut identité s'il est le seul reconnu parmi
  les candidates, et la ligne montre le nom ;
  un cotitulaire ou un conjoint n'est pas reconnu (Q6) ; un arriéré d'un montant **différent** passe après le loyer au
  montant exact, mais la ligne le montre restant dû ; Kesh ne connaît ni les poursuites ni une désignation faite hors du
  virement ; les mois restant dus d'une ligne ne tiennent pas compte des autres lignes encore à accepter ; `openRents`
  ignore les factures ordinaires et les frais de rappel du locataire ; la lecture des candidates au montant exact s'arrête à
  50 factures par paiement, et le champ de recherche de *Régler des factures…* atteint les autres ; un client de l'API peut ignorer `review`.
- **Ancienneté sans limite** : Kesh ne connaît pas la prescription ; un très vieux loyer jamais soldé passe en tête pour son
  locataire. Au-delà de 50 factures au même montant, ce sont les plus récentes que la lecture laisse de côté.
- **Conséquence de l'AC-4** : le loyer impayé d'un ancien locataire reste candidat des mois durant. Un paiement inconnu du
  même montant demandera donc plus souvent un choix : c'est l'effet voulu.
- **Sauvegarde, export, audit** : rien ne change ; l'audit du rapprochement nomme la facture réglée.
- **Périmètre exclu** : mémoriser le payeur (**un appariement automatique propose, il ne crée jamais**) ; choix entre
  factures ordinaires ou fournisseur ; un seul virement pour plusieurs loyers (Epic 117) ; lecture d'un nom de mois dans
  la communication ; répartition automatique de deux virements.

### Écarts entre l'epic et le code

1. La borne de 30 jours contredit « le plus ancien est proposé » ; l'AC-4 la lève pour les loyers.
2. `openRents` se lit par **locataire**, non par bail : les art. 86 et 87 CO raisonnent par débiteur, et un locataire peut
   avoir un logement et une place de parc.

## Questions au Project Lead (numéros de l'epic)

Toutes tranchées le 2026-12-26 : **Q2**, **Q3**, **Q4** (D1 à D4), **Q8** (pas de coupe), **Q9** (borne levée, AC-4).

## Notes de version

- Quand le payeur n'est pas reconnu avec certitude et qu'un loyer n'est pas la seule facture possible, Kesh montre les
  clients et les périodes et demande de choisir.
- La ligne d'un loyer dit quel mois sera réglé et lesquels resteront dus, et permet d'en choisir un autre.
- Un loyer impayé reste proposé au rapprochement tant qu'il n'est pas soldé, sans la limite de 30 jours après l'échéance.
- API : `leaseId` et `openRents` dans les candidates ; deux raisons de plus dans `review`.

## Change Log

- 2026-12-26 — Fiche rédigée, née de la coupe de la 116-2.
- 2026-12-26 — Réponses du Project Lead : règle du choix élargie à une facture ordinaire, exception du même bail, affichage
  des mois restant dus et choix facultatif, deux virements pour un même loyer, nom douteux ; borne de 30 jours à lever pour
  les loyers (Q9). Le mécanisme de choix passe à la 116-5. Contenu neuf écrit avant toute validation.
- 2026-12-26 — **Décisions du Project Lead** : Q8, la fiche n'est pas coupée ; Q9, la borne est levée, sans limite
  d'ancienneté, à la proposition comme à l'acceptation. La ligne en attente vient désormais de la 116-6, née de la coupe de
  la 116-5. Release : 0.31.0. 8 critères, 8 tâches (T0 à T7), 11 mutations. Deux loyers partiels
  de deux locataires au nom proche relèvent de la 116-6 (`several_customers`), non de cette fiche. Aucune passe de validation
  encore.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
