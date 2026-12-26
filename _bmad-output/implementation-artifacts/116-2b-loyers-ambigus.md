# Story 116-2b : loyers ambigus, choix du loyer et mois restant dus

Status: draft (validation ouverte : passe 1 remédiée le 2026-12-26, passe 2 à lancer)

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

**Choix de l'orchestrateur**, en application de la décision du Project Lead de demander en cas de doute, non des décisions de
celui-ci :

- **O1** — Un seul contact au nom douteux : une confirmation avec les deux noms, non un choix parmi tous les loyers égaux.
- **O2** — Le choix vaut aussi pour un locataire **reconnu** dont un loyer et une autre facture sont à égalité.
- **O3** — Un loyer échu depuis plus de 30 jours, au payeur non reconnu, se confirme même s'il est seul.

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
  l'écran. Cette story y ajoute la règle des loyers.
- **L'ordre des candidates n'est pas celui des indices** : un fragment de numéro vaut 0,20, un nom ferme 0,10, un montant
  exact 0,50 (`matching.rs`). Le loyer d'un autre, ou un autre mois, peut donc précéder celui que le paiement désigne mieux.
- **Défaut antérieur : frais de rappel notés à la proposition, non à l'acceptation.** `client_triples` donne la note de
  montant à un paiement égal au reste dû plus les frais ; `accept_one_invoice` note sur le reste dû seul. Sans nom ni
  numéro, la facture proposée est refusée (`RECONCILIATION_SCORE_TOO_LOW`). Établi par lecture.
- **Un loyer au montant exact retient la règle d'affectation** (`has_strong_invoice_match`, 0,50) : avec la borne levée, il
  la retient tant qu'il n'est pas soldé.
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

### Une seule règle de choix

1. **AC-1 — La règle.** Les factures client candidates se comparent par ce que le paiement en dit, dans cet ordre :
   référence QR ou numéro complet ; nom ferme ; nom douteux ; rien. À indice égal, un **montant exact** (reste dû, ou reste dû
   plus frais) l'emporte. Un début commun ou un fragment de numéro ne compte pas.
   Kesh **demande de choisir** si la première candidate **n'est pas la seule au meilleur rang** (une autre l'égale ou la
   dépasse), et si la première ou l'une des meilleures est un **loyer**.
   **Une exception** (D2) : la première est au meilleur rang, et toutes celles de ce rang sont des loyers du **même bail**. Le
   plus ancien reste proposé, mois affichés.
   `review` porte `choose` / `rent_uncertain`. Priorité : `several_customers` (116-6), cette règle, puis les confirmations.
2. **AC-2 — La liste** est celle de la 116-6 : toutes les factures client candidates, triées de même, jamais par ordre
   d'imputation. Une option de loyer dit la période. Les candidates portent `leaseId`. L'ordre des `candidates` ne change pas.
3. **AC-3 — Même geste, mêmes règles d'écran** que le choix de la 116-6 : rien de coché, première facture non montrée,
   *Accepter* grisé. La phrase du haut de page dit l'exception.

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
   rappelle la règle (§ « Textes »). **Les autres lignes cochées comptent** : ce qu'elles règlent sort des mois restant dus, et
   la ligne le dit (« Compte tenu des autres lignes cochées »). Une ligne qui attend un choix n'y compte pas.
   Au-delà de six mois, les six plus anciens, puis le nombre et le total des autres.
   Dans un choix obligatoire, l'affichage paraît une fois le choix fait.
7. **AC-7 — *Choisir un autre loyer*** : bouton de la ligne, facultatif, offert si une autre candidate est un loyer du
   même locataire et si la ligne ne porte pas déjà *Choisir une autre facture* (116-6) ; jamais au rôle Consultation, qui lit
   les mois. Il ouvre la liste de la 116-6, le loyer proposé coché. La ligne n'attend rien. Après le choix, les
   mois restant dus se recalculent. Un loyer ouvert qui n'est pas candidat (montant inférieur au paiement, par exemple)
   figure dans la liste sans pouvoir être choisi, avec renvoi à *Régler des factures…*.
8. **AC-8 — Deux lignes pour le même loyer.** Si **au moins deux** lignes cochées visent la même facture de loyer et que leur
   somme dépasse son reste dû plus ses frais de rappel, *Accepter* est grisé et la phrase invite à choisir un autre loyer sur
   l'une des lignes, ou à accepter l'une d'abord. Une ligne seule n'est jamais retenue par ce contrôle. Kesh ne répartit rien
   de lui-même. Deux moitiés d'un même loyer restent acceptables ensemble. Le serveur garde son refus.

### Confirmation et acceptation

9. **AC-9 — Vieux loyer, payeur inconnu.** Sans choix à faire, si la première candidate est un loyer **échu depuis plus de
   30 jours** à la date du paiement (`dueDate`, à défaut la date de la facture) et que ni numéro ni nom, même douteux, ne la
   désigne : `confirm` / `old_rent_unknown_payer`, avec les deux noms et la case de la 116-6. Le loyer du mois payé par un
   conjoint ne demande rien s'il est seul.
10. **AC-10 — Même note de montant à la proposition et à l'acceptation**, pour toute facture client : une fonction partagée,
    `amount_to_settle(due, fees, paid)`, que `client_triples` et `accept_one_invoice` appellent.

## Les deux cas d'usage

**Ancien et nouveau locataire.** L'ancien doit mars, 1500 francs. Le nouveau entre le 1er avril, au même loyer ; avril est
validé. Le 28 mars arrivent 1500 francs, sous un nom inconnu, sans numéro. Kesh montre les deux loyers et attend. Le
bailleur choisit avril ; mars reste dû par l'ancien. Si avril **n'est pas encore validé**, mars est seul : aucun choix à
poser. La ligne montre le nom de l'ancien (116-2a), et le manuel dit de valider les loyers avant de rapprocher. Si cet
impayé est échu depuis plus de 30 jours (février, par exemple), Kesh demande en outre de confirmer.

**Quatre mois de retard.** Le locataire doit septembre à décembre, 1500 francs chacun. Fin décembre, il verse deux fois
1500 francs : le loyer du mois et un arriéré. Les deux lignes proposent septembre et annoncent octobre, novembre et
décembre restant dus. Sélectionnées ensemble, elles grisent *Accepter*. Le bailleur lit les communications, choisit
décembre sur la ligne que le locataire a désignée, laisse septembre sur l'autre, et accepte. Les deux lignes n'annoncent plus
qu'octobre et novembre restant dus, compte tenu l'une de l'autre.

## Déroulés de la règle

| Cas | Meilleur rang | Résultat |
|---|---|---|
| **Mois ordinaire** : locataire reconnu, un loyer dû, dix voisins au même loyer | son loyer, seul | aucun geste |
| Le même, avec une place de parc réglée à part, au montant exact | la place de parc, seule | aucun geste |
| Locataire reconnu, quatre mois dus | ses quatre loyers, même bail | le plus ancien, mois affichés |
| Locataire reconnu, son loyer et une autre de ses factures, à égalité | les deux | choix (O2) |
| Fragment de numéro sur le loyer de A, nom ferme de B | B, derrière A | choix |
| Loyer de B dépassant le paiement de 3 centimes, loyer exact de A, nom ferme de B | B, derrière A | choix |
| Novembre exact, décembre plus élevé cité par son numéro, locataire reconnu | décembre, derrière novembre | choix |
| Payeur inconnu, deux baux à égalité, ou un loyer et une facture ordinaire | toutes | choix |
| Payeur inconnu, loyers du même bail seulement | tous, même bail | le plus ancien, à confirmer s'il est échu depuis plus de 30 jours |
| « Müller Anna » pour « Anna Müller », dix loyers égaux | le sien, seul | confirmation, deux noms (O1) |
| Loyer payé en moins par un locataire reconnu, facture exacte d'un autre | le loyer, derrière | choix (Q2) |
| Numéro complet du loyer au montant exact | lui, seul | aucun geste |
| Conjoint inconnu, loyer du mois, seul candidat | lui, seul | aucun geste |
| Payeur inconnu, impayé de quatre mois, seul candidat | lui, seul | confirmation (O3) |
| Factures ordinaires seulement | sans loyer | ordre d'imputation |

## Textes

Les libellés de la liste et de la ligne en attente viennent de la 116-6.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-rent-uncertain` | Plusieurs factures peuvent correspondre à ce paiement. Choisissez la bonne. | Mehrere Rechnungen können zu dieser Zahlung passen. Wählen Sie die richtige. | Più fatture possono corrispondere a questo pagamento. Scegliere quella giusta. | Several invoices may match this payment. Choose the right one. |
| `reconciliation-review-old-rent` | Ce loyer est échu depuis plus de 30 jours et le payeur n’est pas reconnu. Banque : { $bank }. Client : { $contact }. | Dieser Mietzins ist seit mehr als 30 Tagen fällig und der Zahler wurde nicht erkannt. Bank: { $bank }. Kunde: { $contact }. | Questa pigione è scaduta da più di 30 giorni e chi ha pagato non è riconosciuto. Banca: { $bank }. Cliente: { $contact }. | This rent has been due for more than 30 days and the payer is not recognised. Bank: { $bank }. Customer: { $contact }. |
| `reconciliation-review-option-rent` | { $client }, loyer du { $start } au { $end }, facture { $number }, { $due } dû, échéance { $dueDate } | { $client }, Mietzins vom { $start } bis { $end }, Rechnung { $number }, { $due } geschuldet, fällig am { $dueDate } | { $client }, pigione dal { $start } al { $end }, fattura { $number }, { $due } dovuto, scadenza { $dueDate } | { $client }, rent from { $start } to { $end }, invoice { $number }, { $due } due, payable by { $dueDate } |
| `reconciliation-rent-settles` | Ce paiement réglera le loyer : { $period }. | Diese Zahlung begleicht den Mietzins: { $period }. | Questo pagamento salderà la pigione: { $period }. | This payment will settle the rent: { $period }. |
| `reconciliation-rent-settles-partly` | Ce paiement réglera une partie du loyer : { $period }. | Diese Zahlung begleicht einen Teil des Mietzinses: { $period }. | Questo pagamento salderà una parte della pigione: { $period }. | This payment will settle part of the rent: { $period }. |
| `reconciliation-rent-remaining` | Resteront dus : | Weiterhin geschuldet: | Resteranno dovuti: | Still owed: |
| `reconciliation-rent-remaining-selection` | Compte tenu des autres lignes cochées. | Unter Berücksichtigung der anderen angekreuzten Zeilen. | Tenuto conto delle altre righe selezionate. | Taking the other checked lines into account. |
| `reconciliation-rent-not-yet-due` | Pas encore échus : | Noch nicht fällig: | Non ancora scaduti: | Not yet due: |
| `reconciliation-rent-remaining-more` | et { $count } autres, { $total } au total | und { $count } weitere, insgesamt { $total } | e altri { $count }, { $total } in totale | and { $count } more, { $total } in total |
| `reconciliation-rent-imputation` | Si le locataire a indiqué quel loyer il paie, choisissez-le. Sinon, le plus ancien loyer échu est réglé d’abord. | Hat der Mieter angegeben, welchen Mietzins er bezahlt, wählen Sie diesen. Sonst wird der älteste fällige Mietzins zuerst beglichen. | Se l’inquilino ha indicato quale pigione paga, scegliere quella. Altrimenti è saldata per prima la pigione scaduta da più tempo. | If the tenant stated which rent is being paid, choose it. Otherwise the oldest rent due is settled first. |
| `reconciliation-rent-choose-other` | Choisir un autre loyer | Anderen Mietzins wählen | Scegliere un’altra pigione | Choose another rent |
| `reconciliation-rent-same-twice` | Les paiements sélectionnés pour le loyer { $period } dépassent ce qui reste dû. Choisissez un autre loyer sur l’une des lignes, ou acceptez-en une d’abord. | Die für den Mietzins { $period } ausgewählten Zahlungen übersteigen den offenen Betrag. Wählen Sie bei einer Zeile einen anderen Mietzins oder nehmen Sie zuerst eine an. | I pagamenti selezionati per la pigione { $period } superano quanto resta dovuto. Scegliere un’altra pigione su una delle righe, oppure accettarne prima una. | The payments selected for the rent { $period } exceed what is still owed. Choose another rent on one of the lines, or accept one first. |

`reconciliation-labels-priority-hint` gagne une phrase dans les quatre langues : « Dans le doute sur le payeur ou sur le
loyer, Kesh vous demande de choisir ou de confirmer. »

## Tests et mutations

- **`kesh-api`**, unitaires de `row_review`, un par déroulé : `mois_ordinaire_dix_loyers_egaux_rien`,
  `loyer_partiel_et_place_de_parc_exacte_rien`, `loyers_du_meme_bail_pas_de_choix`,
  `locataire_reconnu_loyer_et_autre_facture_choix`, `nom_ferme_derriere_un_fragment_choix`,
  `nom_ferme_a_trois_centimes_derriere_un_exact_choix`, `mois_designe_par_son_numero_derriere_choix`,
  `payeur_inconnu_deux_baux_choix`, `un_loyer_et_une_facture_ordinaire_choix`,
  `meme_bail_et_une_facture_ordinaire_choix`, `nom_douteux_parmi_dix_loyers_confirmation`,
  `loyer_partiel_reconnu_derriere_un_montant_exact_choix`, `numero_complet_exact_rien`,
  `loyer_du_mois_payeur_inconnu_seul_rien`, `vieux_loyer_payeur_inconnu_confirmation` (30 et 31 jours),
  `prefixe_commun_n_est_pas_un_indice`, `factures_ordinaires_seules_pas_de_choix`.
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_echu_depuis_quatre_mois_propose`,
  `facture_ordinaire_echue_depuis_quatre_mois_ecartee`, `borne_des_loyers_sql_et_rust_d_accord` (31 jours,
  un an, dix ans), `decompte_echu_depuis_quatre_mois_ecarte`,
  `loyers_ouverts_du_locataire` (deux baux, partiel, soldé, brouillon, autre société).
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `ancien_et_nouveau_locataire`, `avril_non_valide_mars_seul_candidat`,
  `quatre_mois_de_retard_propose_le_plus_ancien` (et `openRents` complet), `accepter_le_loyer_du_mois_choisi` (les
  arriérés intacts), `accepter_un_loyer_echu_depuis_quatre_mois`, `loyer_avec_frais_exacts_payeur_inconnu_choisi_accepte`.
- **Concurrence** : `deux_lignes_meme_loyer_acceptees_ensemble` — appel direct : une seule écriture, la seconde dans
  `failed[]`.
- **Vitest** : `rent-remaining.test.ts` (somme par facture, **une ligne seule payée avec ses frais
  jamais retenue**, mois restants, partiel compris, autres lignes cochées, plus de six mois),
  `ReconciliationProposals.test.ts` (rien de coché au choix obligatoire ; proposé coché au choix facultatif ; *Accepter*).
- **Playwright** : `reconciliation-rent-choice.spec.ts` et `reconciliation-rent-arrears.spec.ts`, les deux cas d'usage en
  entier ; le second affirme qu'aucune des deux lignes n'annonce le mois que l'autre règle.

| Mutation | Test qui rougit |
|---|---|
| M1 : deux loyers exigés au lieu d'un | `un_loyer_et_une_facture_ordinaire_choix` |
| M2 : exception du même bail retirée | `loyers_du_meme_bail_pas_de_choix` |
| M3 : première tenue pour la meilleure | `nom_ferme_derriere_un_fragment_choix` |
| M4 : tout montant exact compté, malgré un nom reconnu | `mois_ordinaire_dix_loyers_egaux_rien` |
| M5 : fragment compté comme indice | `prefixe_commun_n_est_pas_un_indice` |
| M6 : première option cochée au choix obligatoire | `ReconciliationProposals.test.ts`, rien de coché |
| M7 : envoi de `candidates[0]` malgré le choix | `reconciliation-rent-choice.spec.ts` |
| M8 : borne de 30 jours gardée à l'acceptation seule | `accepter_un_loyer_echu_depuis_quatre_mois` |
| M9 : borne levée pour toute facture | `facture_ordinaire_echue_depuis_quatre_mois_ecartee` |
| M10 : `openRents` tiré des candidates | `quatre_mois_de_retard_propose_le_plus_ancien`, avec un reste inférieur au paiement |
| M11 : somme par loyer non contrôlée | `reconciliation-rent-arrears.spec.ts` |
| M12 : montant ignoré à indice égal | `loyer_partiel_et_place_de_parc_exacte_rien` |
| M13 : exception du même bail sans regarder le rang de la première | `mois_designe_par_son_numero_derriere_choix` |
| M14 : confirmation du vieux loyer retirée | `vieux_loyer_payeur_inconnu_confirmation` |
| M15 : frais ignorés à l'acceptation | `loyer_avec_frais_exacts_payeur_inconnu_choisi_accepte` |
| M16 : somme contrôlée dès une ligne | `rent-remaining.test.ts`, une ligne |
| M17 : autres lignes cochées ignorées | `reconciliation-rent-arrears.spec.ts` |

## Recette visuelle

Données inventées, hors du dépôt : choix obligatoire avant et après ; loyer et facture ordinaire ; ligne d'un locataire en
retard, mois restants lisibles sans clic ; choix facultatif ouvert ; paiement partiel ; plus de six mois ; deux lignes pour
le même loyer, puis pour deux loyers ; vieux loyer à confirmer ; rôle Consultation.

## Tâches

- [ ] **T0** — Relire les 116-5, 116-6 et 116-2a livrées.
- [ ] **T1** — Tests rouges ; commit.
- [ ] **T2** — Dépôt : borne des loyers, loyers ouverts du locataire ; `amount_to_settle` ; commit.
- [ ] **T3** — `row_review`, `openRents`, `leaseId`, guide de l'API (les deux passages sur les 30 jours compris) ; commit.
- [ ] **T4** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [ ] **T5 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` : la borne de 30 jours, la candidate affichée, et
  deux sous-sections à la suite du § « À score égal, la facture échue la première », pour les deux cas d'usage ;
  **partout où la borne de 30 jours est écrite** (`grep` de « 30 jours » et « 30~jours », PDF aplati compris) :
  `reconciliation-bancaire.tex` (l'algorithme, la facture postérieure, la référence QR, le rattachement), `facturation.tex`
  (`R354`, `R355`, `R432`), `ecritures-comptables.tex` (la date d'un rappel), `faq-et-depannage-utilisateur.tex`. Règles
  visibles : quand Kesh oblige à choisir, et ce que la
  liste contient ; un loyer seul face à une facture ordinaire aussi, même si le locataire est reconnu ; quand il demande de
  confirmer ; un loyer impayé, proposé à tout crédit du même montant, retient la règle d'affectation tant qu'il est ouvert ;
  les mois annoncés tiennent compte des lignes cochées ; une facture de loyer **écrite à la main** ne figure pas dans les
  mois restant dus ; loyers du même bail : le plus ancien proposé, sans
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
  virement ; `openRents` ignore les factures ordinaires, les loyers écrits à la main et les frais de rappel du
  locataire ; deux baux du même locataire au même loyer demandent un choix à chaque paiement ; le champ de recherche de *Régler des
  factures…* atteint les factures que la lecture laisse de côté ; un client de l'API peut ignorer `review`.
- **Ancienneté sans limite** : Kesh ne connaît pas la prescription ; un très vieux loyer jamais soldé passe en tête pour son
  locataire. La lecture s'arrête à 50 factures au même montant, loyers et factures ordinaires ensemble, les plus anciennes
  échues d'abord : au-delà, une facture ordinaire récente peut manquer, même citée par son numéro.
- **Conséquence de l'AC-4** : le loyer impayé d'un ancien locataire reste candidat des mois durant. Un paiement inconnu du
  même montant demandera donc plus souvent un choix ou une confirmation, et aucune règle d'affectation ne lui sera proposée :
  c'est l'effet voulu.
- **Une facture exacte d'un autre client ne dispute pas le loyer d'un locataire reconnu.** C'est ce qui épargne tout geste au
  mois ordinaire, dans un immeuble à loyers égaux.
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

- Quand un loyer n'est pas la seule facture que le paiement peut désigner, Kesh montre les clients et les périodes et demande
  de choisir. Un loyer échu depuis plus de 30 jours, au payeur inconnu, se confirme.
- Un paiement égal au reste dû plus les frais de rappel, d'un payeur inconnu, n'est plus refusé après avoir été proposé.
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
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p1.md`). CRITICAL 0, HIGH 1, MEDIUM 7, LOW 5,
  prémisses relues au code, aucun réfuté. **HIGH et MEDIUM**, tous corrigés : H1 et M1, **une seule règle** par rang d'indice
  remplace les ensembles E et P et leurs deux raisons ; M2, note de montant partagée (défaut antérieur) ; M3, contrôle dès
  deux lignes ; M4, autres lignes cochées comptées ; M5, confirmation (O1) ; M6, confirmation du vieux loyer (O3) et effet sur
  la règle d'affectation ; M7, sites de la borne au manuel et au guide. O2 répond à Q-C. O1 à O3 sont des choix de
  l'orchestrateur. **LOW** corrigés : L1 à L4. **Renvoyé** : L5, dans l'epic 80, hors du périmètre de cette branche. Après la passe : 10 critères, 8 tâches (T0 à T7),
  17 mutations.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
