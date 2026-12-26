# Story 116-2a : loyer payé en moins, proposé en paiement partiel

Status: draft (validation ouverte : passes 1 et 2 remédiées le 2026-12-26, passe 3 à lancer)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources :
`epic-116-reglement-loyers.md`, la section « Epic 116 » de l'epic 80, la fiche 80-5a, le code relu à cette tête. Née de la
coupe de la 116-2 : l'autre moitié est la 116-2b. Elle suppose les 80-5a, 116-1, 116-5 et 116-6
fusionnées. Les questions portent les
numéros du fichier d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire). Branche : `story/116-2a-loyer-paye-en-moins`.
**Aucune migration.** Dépend de : 80-5a, 116-1, 116-5, 116-6. Bloque : 116-2b.

## Ce qui est déjà décidé

- **D1** — Un loyer payé en moins laisse un **reste dû** ; la perte n'est jamais la proposition par défaut.
- **D2** — La règle ne vaut que pour les factures de loyer (`lease_kind = 'rent'`). Les autres ne changent pas.
- **D3** — Rien ne s'accepte sans un clic.
- **D4** — **Jusqu'au seuil** de différence de la société, rien ne change : compte de différences d'arrondi. Le partiel vaut
  **au-delà**. Le même seuil décide dans la ligne et dans la fenêtre.
- **D5** — Un nom **douteux** (116-6) suffit à proposer, non à accepter : la confirmation reste demandée.
- **D6** — Un message qui suit un loyer payé en moins n'invite **jamais** à solder le reste en perte.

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
- **Bien d'autres sites lisent l'écart** : la marque de la ligne vient de `proposalGap`, non d'`isUntreatedGap` ; la fenêtre
  décide seule de son sélecteur (`showAccount`), de ses phrases et de son bilan ; le panneau et la fenêtre lisent chacun le
  seuil à leur ouverture (`loadDifferenceAccountContext`). L'AC-8 en donne l'inventaire.
- **Deux messages poussent à la perte ou se trompent** : `reconciliation-group-loss-link-failed` finit par « puis soldez le
  reste » ; `reconciliation-group-success` dirait « 1 factures réglées » pour une facture encore due.
- **Deux refus nets lus comme « non confirmés »** : `PAYMENT_REFUSALS` n'a ni `PERIOD_LOCKED` ni `ACCOUNT_FROZEN`, que le
  règlement rend pourtant sans rien écrire. Défaut antérieur.
- `settleWithLoss` enchaîne : relecture de la facture, règlement (`settleInvoice`), rattachement à la transaction
  (`linkTransaction`), puis perte (`writeOffAfterPayment`).
- **Le plafond de l'écart bloquerait le partiel** (5 francs par défaut, 100 au plus). Dans la ligne, `isUntreatedGap`
  grise *Accepter* dès qu'il y a un écart, et `gapPanelCase` rend `too-large` **avant** d'appeler `gapTreatment`
  (`proposal-gap.ts`). Dans la fenêtre, `enoughInvoices` refuse une facture seule au-delà du plafond, et `submitBlocks`
  ajoute `gap-too-large` (`group-settlement.ts`).
- **Le serveur admet ce partiel sur les deux chemins**, sans plafond : la ligne par `accept_one_invoice`
  (`PaymentAgainstDue::Ordinary`) ; la fenêtre par le règlement de la fiche (`settle_invoice`, audit
  `invoice.partially_settled`), puis le rattachement. Le plafond serveur ne vit que dans le règlement **groupé**
  (`grouped_settlements.rs`), que ce cas n'emprunte pas.
- **La ligne ne connaît pas le seuil** : seul le panneau, une fois ouvert, lit les réglages.
- **La note de référence `0.5`** ne demande que quatre caractères communs en tête (`matching.rs`) : deux factures de la
  même année les partagent. Ce n'est pas une identité.
- La ligne affiche le numéro et le montant de la facture, **pas le nom du client**. `ReconciliationCandidate` et
  `GroupCandidate` ne portent ni genre ni période.

## Modules touchés (règle de splitting préventif)

**Quatre** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`.

## Critères d'acceptation

### Serveur

1. **AC-1 — Une lecture de plus.** `find_underpaid_rents_for_window` : même SQL commun (`unpaid_invoices_in_window_sql`,
   dont le `LIMIT` devient un **paramètre**, 50 pour les lectures actuelles), condition `lease_kind <=> 'rent'` et reste dû
   **supérieur** au montant payé plus la tolérance de cinq centimes ; crédits seulement, même fenêtre de dates que la
   116-1, même ordre d'imputation. Aucun recouvrement avec la lecture actuelle. Elle ne sert ni une carte de crédit, ni une
   devise étrangère. Une lecture par crédit, sautée si la société n'a aucun loyer ouvert (une vérification par page).
2. **AC-2 — Une identité est exigée** : référence QR ou numéro complet (116-5), nom ferme (`1.0`), ou nom **douteux**
   (`0.5`), qui met la ligne en attente d'une confirmation. Un début commun de quatre caractères ne suffit pas.
3. **AC-3 — Un seul plafond, jamais muet.** `UNDERPAID_RENTS_LIMIT = 200` pour cette lecture ; elle en lit un de plus. S'il
   est atteint et qu'aucune facture client à identité ferme n'est proposée, la proposition porte `rentsTruncated: true`
   et la ligne invite à chercher le loyer par *Régler des factures…*, dont la recherche porte sur toutes les factures
   validées et ouvertes. La **règle d'affectation est alors retenue**, à la proposition, comme le fait déjà la liste
   fournisseur pleine (`masking_full`) : un loyer ne doit pas passer en produit d'un clic. Choix de l'orchestrateur, par
   cohérence avec l'existant, non une décision du Project Lead.
   **Place dans la liste** : `order_candidates` sans changement, après un montant exact, avant une règle d'affectation, comme
   une facture ordinaire à indice aujourd'hui. L'acceptation d'une règle ne compte pas ces loyers (`load_rule_mask`
   inchangé, comme pour la liste fournisseur pleine ; l'inventaire de `rule_mask_for` le dit). Entre loyers du même locataire, l'échu le premier. Un montant exact d'un **autre** client placé devant se
   traite en 116-2b (Q2).
4. **AC-4 — Acceptation.** `{type: "invoice"}`, sans champ nouveau : règlement partiel existant, une écriture du montant
   payé, `paid_at` vide, reste dû exact. Aucune perte, aucune correction de TVA. Le partiel s'impute au **loyer seul** : les
   frais de rappel restent dus en entier, et la phrase du reste ne les compte pas.
5. **AC-5 — Champs additifs.** Les candidates de facture client et celles du règlement groupé portent `leaseKind`,
   `leasePeriodStart`, `leasePeriodEnd` (`null` hors bail).

### Écran

6. **AC-6 — La ligne** montre, pour un loyer, le locataire et la période. **Au-delà du seuil**, elle dit le payé, le dû et le
   reste (§ « Textes »), *Accepter* est actif, sans marque ni panneau d'écart. **Jusqu'au seuil**, elle garde sa marque et
   son panneau, compte d'arrondi proposé. Un nom douteux la met en attente, et un nom
   qui correspond à plusieurs locataires oblige à choisir (116-6). La 116-2b y ajoute les mois restant dus.
7. **AC-7 — `gapTreatment` gagne un genre `partial`**, seule définition pour les deux écrans : une seule facture, **de
   loyer**, payée en moins au-delà du seuil. Seuil illisible, écart jusqu'au seuil, toute autre facture : inchangé. La page
   lit le seuil une fois, avec les réglages déjà lus par le panneau, dès qu'une ligne propose un loyer payé en moins ;
   illisible, la ligne garde sa marque et le panneau offre l'issue (AC-8).
8. **AC-8 — Le partiel échappe au plafond, à la marque et au compte d'écart**, puisque rien n'y va. **Inventaire** des sites
   qui lisent l'écart, à refaire au T0 (`grep` de `proposalGap`, `gapTreatment`, `loadDifferenceAccountContext`) :

   | Site | Pour un partiel |
   |---|---|
   | marque et phrase de la ligne (`gapMark`, `gapNoticeText`) | rien ; la phrase du reste à la place |
   | *Accepter*, compte des lignes à traiter, dernier contrôle d'`onAccept` (`isUntreatedGap`) | ne compte pas |
   | cas du panneau (`gapPanelCase`) | `partial`, rendu **avant** la lecture du plafond |
   | panneau (`GapTreatmentPanel`) | la phrase du reste, sans sélecteur ; *Confirmer* actif, traitement `partial` |
   | ligne traitée, élément du lot, soldes après le lot (`treatedText`, `acceptItemOf`, `LossLine`) | la phrase du reste ; `invoice` ; aucun solde |
   | fenêtre : `enoughInvoices`, `submitBlocks` | une seule facture admise ; ni `gap-too-large`, ni `account-required`, ni compte de pertes ou d'arrondi |
   | fenêtre : écart, arrondi, `showAccount`, aide du compte, `lossNotice` | l'écart, sans « trop grand » ; ni arrondi, ni sélecteur, ni perte ; la phrase du reste |
   | fenêtre : envoi et bilan | § suivant |

   **Un seul prédicat** pour la marque et le bouton, seuil compris ; `isUntreatedGap` s'écrit avec lui. Le seuil se lit à
   trois endroits (la page, une fois ; le panneau et la fenêtre, à chaque ouverture) : s'ils diffèrent, le panneau peut
   toujours confirmer le partiel, aucune ligne n'est sans issue.
   **Fenêtre *Régler des factures…*** : elle dit **avant l'enregistrement** ce qui restera dû. L'envoi suit `settleWithLoss`
   **sans sa dernière étape**. C'est aussi le chemin d'un payeur non reconnu. Au succès, elle dit le reste à payer ; si le
   rattachement est refusé, que le reste demeure dû. Les autres issues gardent leurs messages, qui ne parlent pas de perte.
   `PERIOD_LOCKED` et `ACCOUNT_FROZEN` rejoignent `PAYMENT_REFUSALS` : la fenêtre donne la raison du refus.
9. **AC-9 — La perte reste un geste explicite**, depuis la fiche de la facture (« Solder le reste ») ; l'écran du
   rapprochement n'y renvoie pas, le manuel l'explique. Plusieurs factures
   payées en moins : inchangé, un compte est demandé.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-rent-partial` | { $paid } payé pour { $due } dû ; il restera { $rest } à payer. | { $paid } bezahlt für { $due } geschuldet; es bleiben { $rest } zu zahlen. | { $paid } pagato per { $due } dovuto; resteranno { $rest } da pagare. | { $paid } paid for { $due } due; { $rest } will remain to be paid. |
| `reconciliation-rent-of` | Loyer du { $start } au { $end }, { $tenant } | Mietzins vom { $start } bis { $end }, { $tenant } | Pigione dal { $start } al { $end }, { $tenant } | Rent from { $start } to { $end }, { $tenant } |
| `reconciliation-rents-truncated` | Trop de loyers sont ouverts pour les comparer tous à ce paiement. Cherchez le loyer par « Régler des factures… ». | Es sind zu viele Mietzinse offen, um alle mit dieser Zahlung zu vergleichen. Suchen Sie den Mietzins über «Rechnungen begleichen…». | Ci sono troppe pigioni aperte per confrontarle tutte con questo pagamento. Cercare la pigione con «Salda fatture…». | Too many rents are open to compare them all with this payment. Look for the rent with “Settle invoices…”. |
| `reconciliation-rent-partial-success` | Paiement partiel enregistré ; il reste { $rest } à payer. | Teilzahlung erfasst; es bleiben { $rest } zu zahlen. | Pagamento parziale registrato; restano { $rest } da pagare. | Partial payment recorded; { $rest } remains to be paid. |
| `reconciliation-rent-partial-link-failed` | Paiement enregistré sur la facture, mais la transaction n’a pas été rapprochée : { $reason }. Rattachez-la depuis sa ligne (« Rattacher à une écriture existante »). Le reste de { $rest } demeure dû. | Zahlung auf der Rechnung erfasst, aber die Transaktion wurde nicht abgeglichen: { $reason }. Ordnen Sie sie über ihre Zeile zu («Einer bestehenden Buchung zuordnen»). Der Rest von { $rest } bleibt geschuldet. | Pagamento registrato sulla fattura, ma la transazione non è stata riconciliata: { $reason }. Collegatela dalla sua riga («Collega a una scrittura esistente»). Il resto di { $rest } rimane dovuto. | Payment recorded on the invoice, but the transaction was not reconciled: { $reason }. Link it from its row (“Link to an existing entry”). The remaining { $rest } is still owed. |

Dans les quatre langues, `reconciliation-rents-truncated` reprend le libellé exact du bouton
(`reconciliation-group-button-label`). L'aide du seuil, `settings-invoicing-rounding-threshold-hint`, gagne « reste dû pour
un loyer » parmi les traitements au-delà du seuil.

## Tests et mutations

- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_paye_en_moins_lu`, `facture_ordinaire_payee_en_moins_non_lue`,
  `loyers_a_cinq_centimes_pres_lus_une_seule_fois`, `decompte_paye_en_moins_non_lu`, `plafond_atteint_se_dit` (201
  loyers).
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `loyer_paye_en_moins_propose_par_le_nom`, `…_par_le_numero`,
  `prefixe_commun_ne_suffit_pas`, `payeur_inconnu_rien_de_propose`, `accepter_laisse_le_reste_du` (écriture, reste dû,
  aucune perte), `second_paiement_solde_le_loyer`, `loyer_partiel_passe_avant_une_regle`,
  `la_regle_reste_acceptable_malgre_un_loyer_partiel`, `loyer_paye_cent_francs_en_moins_accepte`,
  `nom_douteux_propose_a_confirmer`, `partiel_ne_touche_pas_aux_frais_de_rappel`, `carte_et_devise_etrangere_rien`,
  `loyers_tronques_signales`, `loyers_tronques_retiennent_la_regle`,
  `deux_loyers_partiels_de_locataires_au_nom_proche_choix` (« Martin », « Martin Dupont »),
  `les_candidates_portent_genre_et_periode` ; `reconciliation_group_e2e.rs` : mêmes champs.
- **Concurrence** : `deux_acceptations_partielles_du_meme_loyer` — deux transactions, en parallèle : les deux règlements
  s'additionnent sans dépasser le dû, ou le second se refuse.
- **`kesh-db`**, `tests/invoice_settlement.rs` : `reglement_partiel_cent_francs_en_moins_puis_rattache`, le chemin de la
  fenêtre.
- **Vitest** : `group-settlement.test.ts` (`gapTreatment` : table complète, dont 0.20 d'écart pour un seuil de 0.50,
  l'écart **égal** au seuil et un centime au-dessus, 3 centimes pour un seuil à 0, et le seuil illisible ; `enoughInvoices` et `submitBlocks` à **100 francs** d'écart ; envoi sans perte ; période
  verrouillée et compte gelé rendus en refus), `proposal-gap.test.ts`
  (`isUntreatedGap` et `gapPanelCase` à **100 francs** d'écart, et jusqu'au seuil),
  `GroupSettlementModal.test.ts` (reste annoncé, **sans sélecteur** ni arrondi ; message de succès ; rattachement refusé sans
  le mot « soldez »), `GapTreatmentPanel.test.ts` (partiel confirmable alors que la page n'a pas lu le seuil),
  `ReconciliationProposals.test.ts` (**sans marque**, *Accepter* actif).
- **Playwright** : `reconciliation-rent-partial.spec.ts` — payeur reconnu, puis payeur inconnu par la fenêtre, 100 francs en
  moins chacun.

| Mutation | Test qui rougit |
|---|---|
| M1 : filtre `lease_kind` retiré | `facture_ordinaire_payee_en_moins_non_lue` |
| M2 : `0.5` accepté comme identité | `prefixe_commun_ne_suffit_pas` |
| M3 : `partial` rendu pour toute facture | `gapTreatment`, facture ordinaire |
| M4 : perte maintenue après le règlement | `GroupSettlementModal`, aucun appel à la perte |
| M5 : borne basse sans la tolérance | `loyers_a_cinq_centimes_pres_lus_une_seule_fois` |
| M6 : plafond appliqué au partiel, dans la ligne | `proposal-gap.test.ts`, 100 francs |
| M7 : plafond appliqué au partiel, dans la fenêtre | `group-settlement.test.ts`, 100 francs |
| M8 : partiel rendu jusqu'au seuil | `gapTreatment`, 0.20 pour un seuil de 0.50 |
| M9 : `rentsTruncated` jamais posé | `loyers_tronques_signales` |
| M10 : marque tirée du seul montant | `ReconciliationProposals.test.ts`, sans marque |
| M11 : `showAccount` inchangé | `GroupSettlementModal.test.ts`, sans sélecteur |
| M12 : message de la perte gardé au rattachement refusé | `GroupSettlementModal.test.ts`, rattachement refusé |
| M13 : règle offerte malgré la troncature | `loyers_tronques_retiennent_la_regle` |
| M14 : `ACCOUNT_FROZEN` retiré des refus | `group-settlement.test.ts`, compte gelé |

## Recette visuelle

Données inventées, hors du dépôt : ligne d'un loyer exact ; ligne d'un loyer payé en moins ; fenêtre avec un loyer payé en
moins, avant l'envoi et rattachement refusé ; panneau d'un partiel ; loyer payé en moins jusqu'au seuil (marque et panneau) ; nom douteux ; loyers tronqués ; même fenêtre avec une
facture ordinaire (perte, inchangée).

## Tâches

- [ ] **T0** — Relire les 80-5a, 116-1, 116-5 et 116-6 livrées ; refaire l'inventaire de l'AC-8 ; relire les états d'échec de
  `settleWithLoss`, et les refus nets que `settle_invoice` rend depuis la 0.30.0 (TVA), pour compléter `PAYMENT_REFUSALS`.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — Dépôt et routes (AC-1 à AC-5), guide de l'API ; commit.
- [ ] **T3** — Écran (AC-6 à AC-9), quatre langues, `sitesTotal` ; commit.
- [ ] **T4 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` : algorithme de proposition, lignes en écart,
  règlement groupé (la règle de la perte sur débiteur gagne son exception) ; `faq-et-depannage-utilisateur.tex` ; la phrase des 116-5 et 116-6
  « le numéro et le nom n'ajoutent pas de candidate » gagne l'exception du loyer. **Administration**,
  `conformite-legale-suisse.tex` : l'exception du loyer s'écrit une fois, à la règle de la perte (`R1700`) ; le plafond
  (`R251`), la lecture du seuil (`R1230`, la page des propositions le lit une fois) et le traitement proposé (`R1231`,
  `R1232`) y renvoient. Règles visibles : un loyer payé
  en moins est proposé si le nom ou le numéro est reconnu, à confirmer si le nom est douteux ; il reste dû ; jusqu'au seuil,
  la différence va au compte d'arrondi, au-delà elle reste due ; le plafond de l'écart ne joue pas pour ce partiel ; les
  frais de rappel restent dus à part ; tant qu'un loyer est ouvert, il passe avant une règle d'affectation, et le petit
  versement qui ne le concerne pas s'enregistre par *Écriture manuelle* ; au-delà de 200 loyers ouverts, la ligne le dit et aucune règle
  n'est proposée ; payeur inconnu : passer par *Régler des factures…* ; la perte se passe depuis la facture ; une facture
  ordinaire payée en moins garde sa règle ; vérifier qu'un virement plus petit concerne bien le loyer ; le reste se relance
  selon les règles des rappels.
- [ ] **T5** — Mutations, recette visuelle.
- [ ] **T6** — Gate complet (`kesh-db`), E2E complet, Dev Agent Record, push de la branche `story/…`.

## Dev Notes

- **Angles morts assumés** : un virement du locataire sans rapport avec le loyer (clé, charges facturées à part) est
  proposé en partiel, et l'écran dit ce qui restera dû ; un nom contenu dans un autre se reconnaît, comme aujourd'hui
  (« Martin » dans « Martin Dupont »), et la ligne montre le nom, ou demande de choisir si
  un autre locataire correspond aussi ; quand la lecture est tronquée, un second locataire au nom proche peut manquer au
  choix ; une facture de loyer écrite à la main garde les règles ordinaires.
- **Sauvegarde, export, audit** : rien ne change ; le règlement partiel garde sa trace d'audit.
- **Une lecture par crédit, non une par page** : la fenêtre de dates dépend du paiement, et sa condition de TVA n'existe qu'en
  SQL (116-1, AC-2). Une lecture par page demanderait une seconde lecture de l'ancre et de cette condition, à tenir d'accord
  avec la première, et un plafond pour toute la société. La page borne les crédits à 500, et une société sans loyer ouvert n'en paie rien.
- **TVA** : le code des Epics 86 et 87 est dans `main` avant cette story ; un partiel y transfère la TVA au prorata. Le test
  d'acceptation le vérifie pour un loyer imposable.
- **Périmètre exclu** : choix entre loyers (116-2b), partiel proposé pour une facture ordinaire, trop-perçu.

### Écarts entre l'epic et le code

1. L'epic disait « jamais en perte par défaut » : au-delà de cinq centimes, la ligne ne propose aujourd'hui rien du tout.
2. L'epic citait `kesh-reconciliation` ; c'est `kesh-db` qui change.
3. Le plafond de l'écart et la marque de la ligne auraient grisé le partiel : l'epic ne les citait pas.

## Questions au Project Lead

Aucune. Q2 est tranchée le 2026-12-26 et se traite en 116-2b.

## Notes de version

- Un loyer payé en moins est proposé en paiement partiel quand son locataire ou son numéro est reconnu ; le reste demeure
  dû. Kesh ne propose plus la perte pour un loyer.
- Le rapprochement affiche le locataire et la période d'un loyer. API : `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`,
  `rentsTruncated`.

## Change Log

- 2026-12-26 — Fiche rédigée, née de la coupe de la 116-2.
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e116/validation-116-1-2a-3-p1.md`). CRITICAL 0, HIGH 1, MEDIUM 2,
  LOW 4, prémisses relues au code, aucune réfutée, tous corrigés. **HIGH** : H1, le partiel échappe au plafond et à la
  marque, quatre fonctions nommées, tests à 100 francs ; le serveur l'admet sur les deux chemins. **MEDIUM** : M1, un
  plafond unique de 200, `LIMIT` paramétré, troncature signalée ; M2, le seuil départage le compte d'arrondi et le partiel,
  dans la ligne comme dans la fenêtre. **LOW** : règle d'affectation au manuel (L1) ; sous-chaîne (L2) ; frais de rappel
  (L3) ; carte et devise testées (L4). Même jour, décisions du Project Lead : nom douteux à confirmer, mois restant dus en
  116-2b ; dépendance à la 116-5. Après la passe : 9 critères, 7 tâches (T0 à T6), 9 mutations.

- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-2a-3-p2.md`).
  CRITICAL 0, HIGH 0, MEDIUM 3, LOW 7, prémisses relues au code, aucun réfuté. **MEDIUM**, tous corrigés : M1, inventaire des
  sites qui lisent l'écart, un seul prédicat pour la marque et le bouton, issue dans le panneau ; M2, reste annoncé avant
  l'envoi, deux messages neufs, aucun n'invite à la perte (l'aide `reconciliation-rent-partial-loss-hint` disparaît) ; M3,
  manuel d'administration. **LOW** corrigés : deux refus nets (L1) ; libellés exacts (L2) ; règle retenue quand la lecture est
  tronquée (L3, choix de l'orchestrateur) ; bornes du seuil (L5) ; arrondi (L6) ; dépendance à la 116-6 et phrase du manuel
  (L7). **Écarté en partie** : L4, lecture par page, qui dédoublerait la fenêtre de dates ; elle est sautée sans loyer
  ouvert. Release 0.31.0. Après la passe : 9 critères, 7 tâches (T0 à T6), 14 mutations.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
