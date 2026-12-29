# Story 116-2b : loyers ambigus, choix du loyer et mois restant dus

Status: review

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`, reprise le même jour. Sources :
`epic-116-reglement-loyers.md`, la section « Epic 116 » de l'epic 80, les fiches 116-2a, 116-5 et 116-6, le code relu à
cette tête. Née de la coupe de la 116-2. Les questions portent les numéros du fichier d'epic.*

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.33.0** (numéro provisoire). Branche : `story/116-2b-loyers-ambigus`.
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

**Choix de l'orchestrateur, dits au Project Lead**, en application de sa décision de demander en cas de doute ; ce ne sont pas
des décisions de celui-ci :

- **O1** — Un seul contact au nom douteux : une confirmation avec les deux noms, non un choix parmi tous les loyers égaux.
- **O2** — Le choix vaut aussi pour un locataire **reconnu** dont un loyer et une autre facture sont à égalité.
- **O3** — Un loyer échu depuis plus de 30 jours, au payeur non reconnu, se confirme même s'il est seul. Effet durable : tant
  que ce loyer reste impayé, tout crédit inconnu du même montant le propose, demande cette confirmation, et n'obtient aucune
  règle d'affectation. Le manuel le dit.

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

## Écarts laissés (charte d'interface, § 14)

`ReconciliationProposals.svelte` n'est pas mis en entier sur la charte : ses écarts, relus au code le 2026-12-26, et leurs
issues sont au tableau de la fiche 116-2a (lignes de ce fichier et de `ScoreBadge.svelte`).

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
   **Une exception** (D2) : la première est au meilleur rang, et toutes celles de ce rang sont des loyers du **même bail et du même
   client**. La première reste proposée, mois affichés : le plus ancien, sauf si un morceau de numéro dans la référence en met un
   autre devant.
   `review` porte `choose` / `rent_uncertain`. Priorité : `several_customers` (116-6), cette règle, puis les confirmations.
2. **AC-2 — La liste** est celle de la 116-6 : toutes les factures client candidates, triées de même, jamais par ordre
   d'imputation. Une option de loyer dit la période. Les candidates portent `leaseId`. L'ordre des `candidates` ne change pas.
3. **AC-3 — Même geste, mêmes règles d'écran** que le choix de la 116-6 : rien de coché, première facture non montrée,
   *Accepter* grisé.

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
   `leaseId`, `unitLabel` et `buildingName` (objet et immeuble, 80-4b), `periodStart`, `periodEnd`, `amountDue`, `dueDate`. Une seule requête pour toute la page. La liste ne dépend
   ni du montant payé ni du plafond des candidates.
6. **AC-6 — La ligne le dit**, dès que `openRents` compte plus d'un loyer, sans clic ni bulle : le mois qui sera réglé ;
   chaque mois qui restera dû, avec son montant et son échéance ; pour un paiement partiel, le reste du mois visé en
   fait partie, sauf tant que la question du reste attend sa réponse, ou si la différence est abandonnée (116-2a, AC-6). Les loyers dont l'échéance suit la date du paiement sont à part (« pas encore échus »). Une phrase
   rappelle la règle (§ « Textes ») ; l'invitation à choisir ne s'y ajoute que si la ligne offre un bouton de choix. La ligne se compte
   **seule**, et le dit par une phrase fixe : « sans compter les autres paiements de cette liste ». Cette phrase coiffe les deux
   groupes, et paraît même si tous les loyers restants sont à échoir. Le **libellé de l'objet**, avec l'immeuble,
   accompagne le mois, ici comme dans la liste, quand les loyers affichés viennent de plusieurs baux.
   Au-delà de six mois, les deux groupes comptés ensemble, les six plus anciens, puis le nombre et le total des autres.
   Dans un choix obligatoire, l'affichage paraît une fois le choix fait.
   **Rôle Consultation** : sans objet, le serveur lui refuse la liste des propositions (116-6, AC-9).
7. **AC-7 — *Choisir un autre loyer*** : bouton de la ligne, facultatif, offert si une autre candidate est un loyer du
   même client et si la ligne ne porte pas déjà *Choisir une autre facture* (116-6).
   Il ouvre le panneau de la 116-6, **réduit aux loyers candidats du même client** (`contactId` de la facture
   proposée) : ni loyer d'un autre, ni facture ordinaire. Le loyer proposé y est coché ; rien ne change avant *Choisir la
   facture*. La ligne n'attend rien. Après le choix,
   les mois restant dus se recalculent.
8. **AC-8 — Deux lignes pour le même loyer.** Si **au moins deux** lignes cochées visent la même facture de loyer et que leur
   somme dépasse son reste dû plus ses frais de rappel, *Accepter* est grisé et la phrase nomme le locataire et invite à choisir un autre loyer sur
   l'une des lignes, ou à accepter l'une d'abord. Une ligne seule n'est jamais retenue par ce contrôle. Kesh ne répartit rien
   de lui-même. Deux moitiés d'un même loyer restent acceptables ensemble. Le serveur garde son refus.

### Confirmation et acceptation

9. **AC-9 — Vieux loyer, payeur inconnu.** Sans choix à faire, si la première candidate est un loyer **échu depuis plus de
   30 jours** à la date du paiement, compté comme aujourd'hui (`invoice_payment_anchor` : la plus tardive de la date, de
   l'échéance et du dernier rappel non annulé), et que ni numéro ni nom, même douteux, ne la
   désigne : `confirm` / `old_rent_unknown_payer`, avec les deux noms et la case de la 116-6.
   Un loyer rappelé il y a moins de 30 jours ne demande donc rien, comme aujourd'hui. Le loyer du mois payé par un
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
décembre sur la ligne que le locataire a désignée, laisse septembre sur l'autre, et accepte. Chaque ligne se compte seule :
elle annonce encore, parmi les restants, le mois que l'autre règle, et la phrase fixe le dit.

## Déroulés de la règle

| Cas | Meilleur rang | Résultat |
|---|---|---|
| **Mois ordinaire** : locataire reconnu, un loyer dû, dix voisins au même loyer | son loyer, seul | aucun geste |
| Le même, avec une place de parc réglée à part, au montant exact | la place de parc, seule | aucun geste |
| Locataire reconnu, quatre mois dus | ses quatre loyers, même bail | le plus ancien, mois affichés |
| Le même, un morceau du numéro de décembre dans la référence | ses quatre loyers, même bail | décembre, mois affichés |
| Locataire reconnu, son loyer et une autre de ses factures, à égalité | les deux | choix (O2) |
| Fragment de numéro sur le loyer de A, nom ferme de B | B, derrière A | choix |
| Loyer de B dépassant le paiement de 3 centimes, loyer exact de A, nom ferme de B | B, derrière A | choix |
| Novembre exact, décembre plus élevé cité par son numéro, locataire reconnu | décembre, derrière novembre | choix |
| Payeur inconnu, deux baux à égalité, ou un loyer et une facture ordinaire | toutes | choix |
| Payeur inconnu, loyers du même bail seulement | tous, même bail | le plus ancien, à confirmer s'il est échu depuis plus de 30 jours |
| « Müller Anna » pour « Anna Müller », dix loyers égaux | le sien, seul (nom ferme) | aucun geste |
| « Müller Anna, Rossi Marc » pour « Anna Müller », dix loyers égaux | le sien, seul (nom douteux) | confirmation, deux noms (O1) |
| Loyer payé en moins par un locataire reconnu, facture exacte d'un autre | le loyer, derrière | choix (Q2) |
| Numéro complet du loyer au montant exact | lui, seul | aucun geste |
| Conjoint inconnu, loyer du mois, seul candidat | lui, seul | aucun geste |
| Payeur inconnu, impayé de quatre mois, seul candidat | lui, seul | confirmation (O3) |
| Factures ordinaires seulement | sans loyer | ordre d'imputation |

## Textes

Les libellés de la liste et de la ligne en attente viennent de la 116-6.

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-review-rent-uncertain` | Plusieurs factures peuvent correspondre à ce paiement. Choisissez la bonne. | Mehrere Rechnungen können zu dieser Zahlung passen. Wählen Sie die richtige. | Più fatture possono corrispondere a questo pagamento. Scegliete quella giusta. | Several invoices may match this payment. Choose the right one. |
| `reconciliation-review-old-rent` | Ce loyer est échu depuis plus de 30 jours et le payeur n’est pas reconnu. Banque : { $bank }. Client : { $contact }. | Dieser Mietzins ist seit mehr als 30 Tagen fällig und der Zahler wurde nicht erkannt. Bank: { $bank }. Kunde: { $contact }. | Questa pigione è scaduta da più di 30 giorni e chi ha pagato non è riconosciuto. Banca: { $bank }. Cliente: { $contact }. | This rent has been due for more than 30 days and the payer is not recognised. Bank: { $bank }. Customer: { $contact }. |
| `reconciliation-review-option-rent` | { $client }{ $unit }, loyer du { $start } au { $end }, facture { $number }, { $due } dû, échéance { $dueDate } | { $client }{ $unit }, Mietzins vom { $start } bis { $end }, Rechnung { $number }, { $due } geschuldet, fällig am { $dueDate } | { $client }{ $unit }, pigione dal { $start } al { $end }, fattura { $number }, { $due } dovuto, scadenza { $dueDate } | { $client }{ $unit }, rent from { $start } to { $end }, invoice { $number }, { $due } due, payable by { $dueDate } |
| `reconciliation-rent-settles` | Ce paiement réglera le loyer : { $period }. | Diese Zahlung begleicht den Mietzins: { $period }. | Questo pagamento salderà la pigione: { $period }. | This payment will settle the rent: { $period }. |
| `reconciliation-rent-settles-partly` | Ce paiement réglera une partie du loyer : { $period }. | Diese Zahlung begleicht einen Teil des Mietzinses: { $period }. | Questo pagamento salderà una parte della pigione: { $period }. | This payment will settle part of the rent: { $period }. |
| `reconciliation-rent-remaining` | Resteront dus, sans compter les autres paiements de cette liste : | Weiterhin geschuldet, ohne die anderen Zahlungen dieser Liste: | Resteranno dovute, senza contare gli altri pagamenti di questo elenco: | Still owed, not counting the other payments in this list: |
| `reconciliation-rent-not-yet-due` | Pas encore échus : | Noch nicht fällig: | Non ancora scadute: | Not yet due: |
| `reconciliation-rent-remaining-more` | Autres loyers dus : { $count }, { $total } au total | Weitere offene Mietzinse: { $count }, insgesamt { $total } | Altre pigioni dovute: { $count }, { $total } in totale | Other rents owed: { $count }, { $total } in total |
| `reconciliation-rent-imputation` | Kesh propose d’ordinaire le plus ancien loyer échu : vérifiez le mois proposé. | Kesh schlägt in der Regel den ältesten fälligen Mietzins vor: Prüfen Sie den vorgeschlagenen Monat. | Kesh propone di solito la pigione scaduta da più tempo: verificate il mese proposto. | Kesh usually proposes the oldest rent due: check the month proposed. |
| `reconciliation-rent-imputation-choose` | Si le locataire a indiqué un autre loyer, choisissez-le. | Hat der Mieter einen anderen Mietzins angegeben, wählen Sie diesen. | Se l’inquilino ha indicato un’altra pigione, scegliete quella. | If the tenant stated another rent, choose it. |
| `reconciliation-rent-choose-other` | Choisir un autre loyer | Anderen Mietzins wählen | Scegliere un’altra pigione | Choose another rent |
| `reconciliation-rent-same-twice` | Les paiements sélectionnés pour { $tenant }, loyer { $period }, dépassent ce qui reste dû. Choisissez un autre loyer sur l’une des lignes, ou acceptez-en une d’abord. | Die für { $tenant }, Mietzins { $period }, ausgewählten Zahlungen übersteigen den offenen Betrag. Wählen Sie bei einer Zeile einen anderen Mietzins oder nehmen Sie zuerst eine an. | I pagamenti selezionati per { $tenant }, pigione { $period }, superano quanto resta dovuto. Scegliete un’altra pigione su una delle righe, oppure accettatene prima una. | The payments selected for { $tenant }, rent { $period }, exceed what is still owed. Choose another rent on one of the lines, or accept one first. |

Quand les loyers viennent de plusieurs baux, la période est suivie de l'immeuble et de l'objet, et `$unit` vaut « , immeuble,
objet » dans l'option de la liste ; sinon, il est vide. La phrase du haut de page vient de la
116-6 et ne change pas.

## Tests et mutations

- **`kesh-api`**, unitaires de `row_review`, un par déroulé : `mois_ordinaire_dix_loyers_egaux_rien`,
  `loyer_partiel_et_place_de_parc_exacte_rien`, `loyers_du_meme_bail_pas_de_choix`,
  `locataire_reconnu_loyer_et_autre_facture_choix`, `nom_ferme_derriere_un_fragment_choix` (loyer d'abord, facture
  ordinaire au meilleur rang),
  `nom_ferme_a_trois_centimes_derriere_un_exact_choix`, `mois_designe_par_son_numero_derriere_choix`,
  `payeur_inconnu_deux_baux_choix`, `un_loyer_et_une_facture_ordinaire_choix`,
  `meme_bail_et_une_facture_ordinaire_choix`, `nom_douteux_parmi_dix_loyers_confirmation` (un mot en plus),
  `nom_douteux_et_numero_d_une_autre_choix` (`choose`, non `confirm`), `meme_bail_autre_client_choix`,
  `meme_bail_fragment_propose_le_mois_designe`,
  `loyer_partiel_reconnu_derriere_un_montant_exact_choix` (facture ordinaire d'abord), `numero_complet_exact_rien`,
  `loyer_du_mois_payeur_inconnu_seul_rien`, `vieux_loyer_payeur_inconnu_confirmation` (30 et 31 jours ; rappel
  récent, rappel annulé),
  `prefixe_commun_n_est_pas_un_indice`, `factures_ordinaires_seules_pas_de_choix`.
- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_echu_depuis_quatre_mois_propose`,
  `facture_ordinaire_echue_depuis_quatre_mois_ecartee`, `borne_des_loyers_sql_et_rust_d_accord` (31 jours,
  un an, dix ans), `decompte_echu_depuis_quatre_mois_ecarte`,
  `loyers_ouverts_du_locataire` (deux baux, partiel, soldé, brouillon, autre société).
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `ancien_et_nouveau_locataire`, `avril_non_valide_mars_seul_candidat`,
  `quatre_mois_de_retard_propose_le_plus_ancien` (et `openRents` complet), `accepter_le_loyer_du_mois_choisi` (les
  arriérés intacts), `accepter_un_loyer_echu_depuis_quatre_mois`, `loyer_avec_frais_exacts_payeur_inconnu_choisi_accepte`.
- **Deux lignes d'un même lot** : `deux_lignes_meme_loyer_acceptees_ensemble` — appel direct : une seule écriture, la seconde dans
  `failed[]`, avec son code.
- **Vitest** : `rent-remaining.test.ts` (somme par facture, **une ligne seule payée avec ses frais
  jamais retenue**, mois restants, partiel compris, plus de six mois sur les deux groupes, **loyers tous à échoir**, objet et
  immeuble pour deux baux et non pour un),
  `ReconciliationProposals.test.ts` (rien de coché au choix obligatoire ; proposé coché au choix facultatif, **aucun autre
  client ni facture ordinaire dans cette liste** ; *Accepter* ; invitation à choisir absente sans autre candidate ; deux locataires
  pour le même mois, chacun nommé).
- **Playwright** : `reconciliation-rent-choice.spec.ts` et `reconciliation-rent-arrears.spec.ts`, les deux cas d'usage en
  entier.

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
| M17 : liste du choix facultatif non réduite au client | `ReconciliationProposals.test.ts`, choix facultatif |
| M18 : exception du même bail sans regarder le client | `meme_bail_autre_client_choix` |

## Recette visuelle

Données inventées, hors du dépôt : choix obligatoire avant et après ; loyer et facture ordinaire ; ligne d'un locataire en
retard, mois restants lisibles sans clic ; choix facultatif ouvert ; paiement partiel ; plus de six mois ; deux lignes pour
le même loyer, puis pour deux loyers ; vieux loyer à confirmer.

## Tâches

- [x] **T0** — Relire les 116-5, 116-6 et 116-2a livrées.
- [x] **T1** — Tests rouges ; commit.
- [x] **T2** — Dépôt : borne des loyers, loyers ouverts du locataire ; `amount_to_settle` ; **l'ancre** (`invoice_payment_anchor`), ou
  le résultat de la borne de 30 jours, rendue avec la candidate, qui ne la porte pas aujourd'hui (AC-9) ; commit.
- [x] **T3** — `row_review`, `openRents`, `leaseId`, guide de l'API (les deux passages sur les 30 jours compris) ; commit.
- [x] **T4** — Écran, quatre langues, gardes d'inventaire du frontend ; commit.
- [x] **T5 — Manuel** (`.tex` seulement). `reconciliation-bancaire.tex` : la borne de 30 jours, la candidate affichée, et
  deux sous-sections à la suite du § « À score égal, la facture échue la première », pour les deux cas d'usage ;
  **partout où la borne de 30 jours est écrite** (`grep` de « 30 jours » et « 30~jours », PDF aplati compris) :
  `reconciliation-bancaire.tex` (l'algorithme, la facture postérieure, la référence QR, le rattachement), `facturation.tex`
  (`R354`, `R355`, `R432`), `ecritures-comptables.tex` (la date d'un rappel), `faq-et-depannage-utilisateur.tex`. Règles
  visibles : quand Kesh oblige à choisir, et ce que la
  liste contient ; un loyer seul face à une facture ordinaire aussi, même si le locataire est reconnu ; quand il demande de
  confirmer ; **un loyer impayé reste proposé à tout crédit inconnu du même montant, avec une confirmation à
  chaque fois, et retient la règle d'affectation tant qu'il est ouvert** ; un rappel de moins de 30 jours dispense de cette
  confirmation ; la ligne dit quel mois sera réglé et lesquels resteront dus, sans compter les autres paiements de la liste
  (à la suite de « décembre impayé passe avant janvier ») ; un numéro complet désigne la dette, même celle d'un autre client que
  le payeur ; *Choisir un autre loyer* ne montre que les loyers du même client qui peuvent recevoir ce montant ; une facture de loyer **écrite à la main** ne figure pas dans les
  mois restant dus ; loyers du même bail : le plus ancien proposé, ou celui que la référence cite en partie, sans
  choix obligatoire ; un loyer au montant exact passe devant un arriéré d'un autre montant : pour imputer à l'arriéré, *Régler des
  factures…* ou la fiche de la facture ; ce que la ligne annonce ; selon la loi, le locataire peut désigner le loyer qu'il paie, sinon le paiement
  s'impute au plus ancien échu (art. 86 et 87 CO) ; sans bouton de choix sur la ligne, *Régler des factures…* ; lire la communication ; les loyers n'ont pas la limite de 30 jours et restent
  proposés tant qu'ils ne sont pas soldés ; un loyer auquel on renonce se solde depuis sa fiche ; deux paiements pour un
  même loyer ; un autre mois d'un montant différent se règle par *Régler des factures…* ; valider les loyers du mois avant
  de rapprocher ; corriger une erreur (annuler le rapprochement) ; en cas de mise en demeure, vérifier l'imputation avant
  d'accepter.
- [ ] **T6** — Mutations (jouées, toutes rouges) ; recette visuelle (à jouer au poste serveur).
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
  échues d'abord : au-delà manquent les plus récentes, **loyer du mois d'un locataire reconnu compris**, même citées par leur
  numéro. Le choix se fait alors sans la bonne facture : *Régler des factures…* la retrouve.
- **#76** (KF-026, une seule candidate à l'écran) : la liste y répond pour les loyers disputés ; l'issue reste ouverte.
- **Même bail, même client** : le locataire d'un bail ne change pas (80-4b, AC-11), et une facture n'a qu'un destinataire, cotitulaires
  ou non (116-3, AC-6). La condition sur le client ne coûte rien et couvre un bail modifié avant ces stories.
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

O1 à O3 sont des choix de l'orchestrateur, dits au Project Lead, qui peut les défaire. Celles de l'epic sont toutes tranchées le
2026-12-26 : **Q2**, **Q3**, **Q4** (D1 à D4), **Q8** (pas de coupe), **Q9** (borne levée, AC-4).

**En attente de décision** (revue de code, passe 1, 2026-12-29) — **le payeur est un autre client connu**. Rossi paie 1500 francs, son
loyer n'est pas encore validé ; Duval doit 1500 francs depuis dix jours. Kesh propose le loyer de Duval, au seul montant, sans rien demander :
il ne distingue pas un payeur inconnu d'un payeur connu mais autre. Les deux noms sont à l'écran. Remède possible : confirmer tout loyer que
ni numéro ni nom ne désigne, quelle que soit son ancienneté ; il en coûte une case à cocher quand un conjoint paie. Rien n'est codé.

*Annotation du 2026-12-29* : tranché par la story 116-2c (`116-2c-loyer-paye-par-un-tiers.md`), où la règle retenue est écrite.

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
- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p2.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 10,
  prémisses relues au code, aucun réfuté. **M1**, corrigé : *Choisir un autre loyer* ne montre que les loyers candidats du même
  client, M17. **Défaut né du correctif** de la passe 1 (liste unique), à sévérité moindre : déclaré, non un recyclage au sens de
  la règle. **Retiré** : le décompte croisé des lignes cochées (Q-2 du rapport), remplacé par une phrase fixe, avec sa clé, son
  cas Vitest, l'assertion Playwright et l'ancienne M17, qui le portaient ; les loyers non candidats de la liste ; la phrase du
  haut de page, livrée par la 116-6. **LOW** : première proposée, non toujours le plus ancien (L1) ; promesse de l'AC-3 (L2) ;
  L3 sans objet, le décompte croisé étant retiré ; pluriel évité (L4) ; même client, M18 (L5) ; tests précisés, cas de priorité
  (L6) ; O1 à O3 aux questions (L7) ; plafond de 50 (L8) ; release de l'Epic 80 corrigée dans son fichier, ce qui solde le L5
  de la passe 1 (L9) ; ancienneté comptée comme aujourd'hui, dernier rappel compris (L10) ; libellé de l'objet (L11). Nom aux
  mêmes mots désormais ferme (116-6, O1) : déroulés adaptés. Section « Écarts laissés » ajoutée. Après la passe : 10 critères, 8 tâches (T0 à T7), 18 mutations.
- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-5-6-2b-p3.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 4,
  prémisses relues au code et aux fiches, tous corrigés. **M1** : la phrase d'imputation dit ce que Kesh propose d'ordinaire, et
  de vérifier le mois ; elle affirmait que le plus ancien est toujours réglé d'abord, ce que l'AC-1 ne dit plus depuis la passe 2.
  **LOW** : immeuble avec l'objet, `buildingName` étant au contrat de la 80-4b (L1) ; Consultation (L2) ; deux groupes sous une seule
  phrase (L3) ; ancre au T2, O3 de l'epic complété (L4). Aucun sujet neuf. Après la passe : 10 critères, 8 tâches (T0 à T7), 18 mutations.
- 2026-12-26 — **Validation, passe 4** (ciblée sur `e1010516d` et `1d9cd7ae0`, contexte frais, Sonnet ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-6-2b-p4-ciblee.md`). CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2,
  corrigés, texte seul : l'invitation à choisir ne paraît qu'avec un bouton de choix (L1) ; paramètre de l'immeuble et de l'objet dans
  l'option de la liste (L2).
- 2026-12-26 — **Validation terminée, quatre passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : 0/1/7/5 (Opus 5.6), 0/0/1/10 (Fable
  5.2), 0/0/1/4 (Opus 5.6), 0/0/0/2 (Sonnet, ciblée). Aucun reclassement. Un défaut né d'un correctif, déclaré à la passe 2. 10 critères, 8 tâches (T0 à T7), 18 mutations.
- 2026-12-26 — **Après la validation** : une phrase à l'AC-6, par renvoi à la 116-2a (L9 de sa passe 4). Aucun décompte ne change.
- 2026-12-29 — **Étape 0 du développement** : fiche relue au code de la 116-2a (`51dbc878e`). Aucun écart ne change un critère.
  - Release : v0.33.0, et non v0.31.0.
  - `InvoiceDateAllowance` (116-1) existe : elle reçoit le second champ. L'ancre ne se calcule qu'en Rust
    (`invoice_payment_anchor`) : la candidate rend l'instant du dernier rappel, et le serveur la recompose.
  - Un loyer payé en moins n'est candidat que si l'identité le désigne (`designates_rent`, 116-2a) : pour un payeur inconnu,
    la règle ne compare donc que des montants exacts, à cinq centimes près. *Choisir un autre loyer* montre aussi les mois plus
    élevés que le paiement, dont la différence suit alors la règle de la 116-2a.
  - Lecture coupée (`rentsTruncated`, 116-2a) : la règle compare les candidates lues ; la phrase de la 116-2a demeure.
  - Référence QR de Kesh d'un **autre** document : un loyer au montant exact reste proposé sur le nom, comme avant ; angle mort.
  - *Choisir une autre facture* paraissait aussi après tout choix : la condition devra distinguer le choix facultatif.
  - Il manque au tableau des textes la clé d'un mois de la liste : `reconciliation-rent-remaining-item`, « { $period } : { $due },
    échéance { $dueDate } ». La période s'écrit « 01.09.2026 – 30.09.2026 », sans clé.
- 2026-12-29 — **Développement** : AC-1 à AC-10, prêts pour la revue de code. Écarts :
  - M7 et M11 se jouent en Vitest, en plus des specs Playwright prévues ; M19 à M22 s'ajoutent à celles de la fiche. 22 mutations.
  - R432 (rappel annulé) et `ecritures-comptables.tex` (jour d'un rappel) ne changent pas : leurs phrases restent vraies, les 30 jours
    comptant aussi pour la confirmation d'un vieux loyer.
  - *Choisir une autre facture* paraît si le serveur met la ligne en doute, ou après un choix antérieur ; *Choisir un autre loyer* sinon.
  - **Angles morts ajoutés** : deux lignes sur un même loyer, dont l'une abandonne la différence, ne se retiennent que par leur somme : le
    serveur refuse la seconde, les livres restent justes. Tant que les réglages ne sont pas lus, le reste d'un paiement partiel n'est
    pas annoncé.
- 2026-12-29 — **Revue de code, passe 1** (complète, contexte frais, Opus 5.6, deux volets ; rapports hors dépôt, `kesh-gate-logs/s116-2b/`).
  Serveur 0/0/0/7, écran et manuel 0/0/2/6. **M1** : le serveur refuse la liste au rôle Consultation ; ses deux tests et sa capture sont retirés, AC-6 et
  AC-7 corrigés, la route reste fermée. **M2** : la phrase des deux paiements nomme le locataire. **LOW** de l'écran, tous corrigés (manuel, accords
  italiens, commentaire déplacé). **LOW** du serveur : L3 à L6 corrigés (échéance dans l'ancre, écriture des frais, code du refus,
  commentaires) ; L1 en attente de décision (§ « Questions ») ; L2 et L7 en angles morts :
  - référence QR de Kesh d'un autre document, par exemple un ordre permanent qui garde celle d'un mois payé : un loyer au montant exact
    reste proposé, sur le nom **ou sur le seul montant** ;
  - `openRents` se répète sur chaque candidate du même locataire : sans effet à l'échelle visée.
  Spec `reconciliation-rent-advance.spec.ts` accordée à la 116-2a (fiches 116-1 et 116-2a) ; aucune autre spec ne rapproche un loyer.
  M23 (échéance retirée de l'ancre) et M24 (locataire tu) ajoutées : 24 mutations.
- 2026-12-29 — **Revue de code, passe 2** (complète, contexte frais, Sonnet ; rapport hors dépôt, `kesh-gate-logs/s116-2b/revue-p2.md`) : 0/0/1/3, texte
  seul, tous corrigés. **M1** : le manuel disait encore qu'un paiement reçu plus de 30 jours après l'échéance n'est pas proposé, loyer compris.
  Puis la valeur « 30 jours » relue au manuel, au guide de l'API, aux quatre catalogues et aux commentaires : exception des loyers ajoutée partout où elle
  manquait. Laissés tels quels : R432 et `ecritures-comptables.tex` (quel jour compte un rappel, vrai aussi pour un loyer) ; les notes des versions passées.
- 2026-12-29 — **Revue de code terminée, trois passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : passe 1 complète (Opus 5.6, deux volets) 0/0/2/13 ; passe 2
  complète (Sonnet) 0/0/1/3 ; passe 3 ciblée (Haiku, `kesh-gate-logs/s116-2b/revue-p3.md`) 0/0/0/2. Aucun reclassement. Passe 3 : L2 appliqué
  (renvoi au guide de l'API) ; L1 (R432) **écarté**, la phrase reste : pour un loyer aussi, un rappel annulé ne compte plus dans les 30 jours, ceux
  qui dispensent de confirmer (`avril_non_valide_mars_seul_candidat`, cas « rappel annulé ») ; y écrire « hors loyer » serait faux.
  Reste ouverte la question du payeur qui est un autre client connu (§ « Questions »).

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6.

### Debug Log References

Contrôles joués sur la station le 2026-12-29, cible cargo propre à la story :

- **Serveur** : `kesh-reconciliation` 177 verts ; `kesh-db` (`invoice_settlement`, `reconciliation_repository`, `grouped_settlements`) 158 verts ;
  `kesh-api` (`--lib`, `reconciliation_e2e`, `reconciliation_group_e2e`, `reconciliation_link_e2e`, `vat_transfert_client_e2e`) 1480 verts, 7 ignorés ;
  `textes_coherents` 85 verts ; `kesh-i18n` 46 verts ; `clippy` de ces quatre crates, toutes cibles, et `fmt` verts.
- **Écran** : Vitest complet, 13066 verts ; `npm run check` sans erreur ; `lint-i18n-ownership` et `build` verts.
- **Mutations** : M1 à M22, toutes rouges sur le test attendu.
- **Manuel** : le manuel utilisateur se construit, sans renvoi indéfini (PDF non commité).

**Après la remédiation de la passe 1**, mêmes conditions : `kesh-api` (mêmes binaires) 1480 verts, 7 ignorés ; `textes_coherents` 85 ; `kesh-i18n` 46 ;
`clippy` des quatre crates et `fmt` verts ; Vitest complet, 13066 verts ; `npm run check` sans erreur, `lint-i18n-ownership` et `build` verts ; manuel
utilisateur construit, sans renvoi indéfini. Mutations de l'écran et M23 rejouées, toutes rouges sur le test attendu ; M1 à M5, M8 à M10, M12 à M15 et M18
non rejouées, le code qu'elles visent n'ayant pas changé. `kesh-db` et `kesh-reconciliation` inchangés, non rejoués.

**Non joués** : `reconciliation-rent-choice.spec.ts` et `reconciliation-rent-arrears.spec.ts`, et `reconciliation-rent-advance.spec.ts` (116-1),
adaptée à la 116-2a (seulement listées), les captures de la recette
visuelle, l'E2E complet, le gate complet (`kesh-db` est touché : obligatoire).

### Completion Notes List

- **Ordre du travail** : les tests du serveur ont précédé leur code (commit rouge). Ceux de l'écran ont été écrits après le code, dans le même
  commit ; les mutations en tiennent lieu de preuve.
- **Une définition par règle** : `row_review` et `rent_is_disputed` au serveur, `amount_to_settle` pour la note de montant ; à l'écran,
  `rent-remaining.ts` pour les mois et les deux paiements d'un même loyer, `choiceScope` pour le bouton.
- **Tests de la 116-1 modifiés** (`reconciliation_repository.rs`) : la borne basse et le décor du bailleur.
- **Manuel** : repères neufs R3325 à R3338.

### File List

- `crates/kesh-db/src/repositories/reconciliation.rs`, `grouped_settlements.rs`, `invoice_settlements_write.rs` ;
  `crates/kesh-db/tests/reconciliation_repository.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`, `reconciliation_vat.rs` ; `crates/kesh-api/tests/reconciliation_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/reconciliation/` : `rent-remaining.ts` et `rent-remaining.test.ts` (neufs), `InvoiceChoicePanel.svelte`,
  `ReconciliationProposals.svelte` et son test, `reconciliation.types.ts`, `row-review.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts`
- `frontend/tests/e2e/reconciliation-rent-choice.spec.ts`, `reconciliation-rent-arrears.spec.ts` (neufs), `reconciliation-rent-advance.spec.ts`
- `docs/api-external.md` ; `docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,facturation,faq-et-depannage-utilisateur}.tex`
