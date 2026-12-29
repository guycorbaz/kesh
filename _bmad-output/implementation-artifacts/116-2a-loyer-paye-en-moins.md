# Story 116-2a : loyer payé en moins, proposé en paiement partiel

Status: in-progress (validation terminée le 2026-12-26, six passes ; revue de code terminée le 2026-12-29, quatre passes ; restent l'E2E et le gate complet)

*Rédigée le 2026-12-26, sans interaction, sur `epic/80-baux-loyers` à `aa1b9b50a`. Sources :
`epic-116-reglement-loyers.md`, la section « Epic 116 » de l'epic 80, la fiche 80-5a, le code relu à cette tête. Née de la
coupe de la 116-2 : l'autre moitié est la 116-2b. Elle suppose les 80-5a, 116-1, 116-5 et 116-6
fusionnées. Les questions portent les
numéros du fichier d'epic.*

**Repli** : si la 116-6 sort de la release, la 116-2a sort avec elle. Une fois la 116-6 validée, une passe ciblée relit les AC-2,
AC-6 et AC-8 contre elle.

Epic : `_bmad-output/planning-artifacts/epic-116-reglement-loyers.md`. Issue : **#223**. Commits : `refs #223`, aucun
mot-clé de fermeture. Release visée : **v0.33.0** (numéro provisoire). Branche : `story/116-2a-loyer-paye-en-moins`.
**Aucune migration.** Dépend de : 80-5a, 116-1, 116-5, 116-6. Bloque : 116-2b.

## Ce qui est déjà décidé

- **D1** — Un loyer payé en moins laisse un **reste dû** ; la perte n'est jamais la proposition par défaut.
- **D2** — La règle ne vaut que pour les factures de loyer (`lease_kind = 'rent'`). Les autres ne changent pas.
- **D3** — Rien ne s'accepte sans un clic.
- **D4** (Q12, 2026-12-26) — Pour un loyer réglé **seul**, **jusqu'au seuil** de différence de la société, Kesh **demande à chaque
  fois** : garder le reste dû, ou l'abandonner. **Au-delà**, le reste demeure toujours dû. Règle entière à l'**AC-7**. Plusieurs
  factures réglées ensemble : **AC-9**, seul énoncé (Q13).
- **D5** — Un nom **douteux** (116-6) suffit à proposer, non à accepter : la confirmation reste demandée.
- **D6** — Un message qui suit un loyer payé en moins n'invite **jamais** à solder le reste en perte.
- **D7** (2026-12-26) — Au moment du choix, Kesh rappelle les abandons déjà faits pour ce bail. Il informe, il ne bloque jamais.

## Story

En tant que bailleur,
je veux qu'un loyer payé en moins soit proposé, que le reste demeure dû, et que Kesh me demande que faire des quelques centimes
qui manquent,
afin de ne rien perdre sans l'avoir décidé, ni devoir chercher la facture.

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
- **Des refus nets lus comme « non confirmés »** : `PAYMENT_REFUSALS` n'a pas tous les codes que le règlement rend sans rien
  écrire. Manquent au moins `PERIOD_LOCKED`, `ACCOUNT_FROZEN`, `LATER_FISCAL_YEAR_CLOSED`, `BANK_ACCOUNT_CLOSED`,
  `BANK_ACCOUNT_IS_PROVIDER`, `SETTLEMENT_ACCOUNT_IS_CREDIT_CARD` et `CONFIGURATION_REQUIRED`. Défaut antérieur.
- **Un virement ne se rattache qu'à un règlement** (`reconciliation_link.rs`), qui ne le dépasse pas et lui est inférieur de cinq
  centimes au plus. Un règlement groupé solde chacune de ses factures.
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
- **Jusqu'au seuil, le compte d'arrondi est proposé d'office** (`prefillAccount`), loyer ou non : un clic abandonne la différence.
- **Les deux issues existent au serveur, sans changement** : `acceptItemOf` envoie `invoice_group` à une facture, avec
  `differenceAccountId`, pour un écart porté à un compte, et `invoice` sans compte, donc un partiel. Le serveur ne lit jamais le
  seuil ; il refuse un règlement groupé dont l'écart dépasse le plafond de la société.
- **Un abandon se relit en base** (`grouped_settlements.rs`) : le règlement groupé garde dans `invoice_settlements` le montant soldé
  (`amount`), la part des frais (`fee_amount`) et l'écriture, dont la première ligne porte le montant reçu. Un solde depuis la
  fiche y est une ligne `write_off`. Annuler l'un ou l'autre supprime la ligne.
- **La note de référence `0.5`** ne demande que quatre caractères communs en tête (`matching.rs`) : deux factures de la
  même année les partagent. Ce n'est pas une identité.
- La ligne affiche le nom du client (116-6), le numéro et le montant de la facture : l'AC-6 n'y ajoute que la période. `ReconciliationCandidate` et
  `GroupCandidate` ne portent ni genre ni période.

## Écarts laissés (charte d'interface, § 14)

La story ne met pas l'écran du rapprochement en entier sur la charte. Règles exercées : ME1 (le succès nomme la facture), ME6,
VO3, CO2 (orange pour ce qui reste à traiter seulement), AC7. Écarts des fichiers modifiés, **relus au code** le 2026-12-26 :

| Fichier | Règle | Écart | Issue |
|---|---|---|---|
| `ReconciliationProposals.svelte` | TA1, TA3 | tableau à la main, sans `scope` | #2278 (ouverte) |
| idem | TA4 | bouton « jusqu'à 500 » au lieu de la pagination | #695 (ouverte) |
| idem | TA5 | liste vide en simple paragraphe | #2278 (ouverte) |
| idem | TA7 | erreur de chargement des propositions sans bandeau ni « Réessayer » | #2279 (ouverte) |
| idem | BO5, TA9 | jusqu'à quatre boutons texte par ligne | #2278 (ouverte) |
| idem, `ScoreBadge.svelte` | CO1, CO3 | couleurs brutes, badges faits main | #2278 (ouverte) |
| `GroupSettlementModal.svelte` | TE5, TA1 | fenêtre à lignes multiples, deux tableaux à la main | #2280 (ouverte) |
| idem | FO1 | champs sans `FormField` | #2280 (ouverte) |

`GapTreatmentPanel.svelte` (#2281) n'est plus modifié : il ne s'ouvre jamais pour un loyer payé en moins.

## Modules touchés (règle de splitting préventif)

**Cinq** : `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation`, et `kesh-reconciliation` (une fonction, depuis la revue P1).

## Critères d'acceptation

### Serveur

1. **AC-1 — Une lecture de plus.** `find_underpaid_rents_for_window` : même SQL commun (`unpaid_invoices_in_window_sql`,
   dont le `LIMIT` devient un **paramètre**, 50 pour les lectures actuelles), condition `lease_kind = 'rent'` (au `WHERE`) et reste dû
   **supérieur** au montant payé plus la tolérance de cinq centimes ; crédits seulement, même fenêtre de dates que la
   116-1, même ordre d'imputation. Aucun recouvrement avec la lecture actuelle. Elle ne sert ni une carte de crédit, ni une
   devise étrangère. Une lecture par crédit, sautée si la société n'a aucun loyer ouvert (une vérification par page).
2. **AC-2 — Une identité est exigée** : référence QR ou numéro complet (116-5), nom ferme (`1.0`), ou nom **douteux**
   (`0.5`), qui met la ligne en attente d'une confirmation. Un début commun de quatre caractères ne suffit pas.
   Le nom ne suffit pas non plus si la référence QR de Kesh que porte le paiement désigne un autre document (revue P1, M1).
3. **AC-3 — Un seul plafond, jamais muet.** `UNDERPAID_RENTS_LIMIT = 200` pour cette lecture ; elle en lit un de plus. S'il
   est atteint et qu'aucune facture client à identité ferme n'est proposée, la proposition porte `rentsTruncated: true`
   et la ligne invite à chercher le loyer par *Régler des factures…*, dont la recherche porte sur toutes les factures
   validées et ouvertes. **Aucune règle d'affectation n'est alors proposée**, comme le fait déjà la liste
   fournisseur pleine (`masking_full`) : un loyer ne doit pas passer en produit d'un clic. Choix de l'orchestrateur, par
   cohérence avec l'existant, non une décision du Project Lead. Un bailleur de plus de 200 loyers ouverts le voit chaque mois,
   de la validation des loyers à leur paiement : le manuel le dit.
   **Place dans la liste** : les deux lectures passent dans **un seul** appel de `propose_matches`, et `order_candidates` ne
   change pas. Un loyer partiel vient donc après un montant exact, avant une règle d'affectation. **Une égalité** : désigné par
   sa référence et par son nom ferme (0,40 + 0,10), il vaut un montant exact sans indice (0,50) ; l'ordre d'imputation tranche. L'acceptation d'une règle ne compte pas ces loyers (`load_rule_mask`
   inchangé, comme pour la liste fournisseur pleine ; l'inventaire de `rule_mask_for` le dit). Entre loyers du même locataire, l'échu le premier. Un montant exact d'un **autre** client placé devant se
   traite en 116-2b (Q2).
4. **AC-4 — Acceptation.** `{type: "invoice"}`, sans champ nouveau : règlement partiel existant, une écriture du montant
   payé, `paid_at` vide, reste dû exact. Aucune perte, aucune correction de TVA. Le partiel s'impute au **loyer seul** : les
   frais de rappel restent dus en entier, et la phrase du reste ne les compte pas.
5. **AC-5 — Champs additifs.** Les candidates de facture client et celles du règlement groupé portent `leaseKind`,
   `leasePeriodStart`, `leasePeriodEnd` (`null` hors bail). `dueDate` et `contactId` sont déjà livrés par la 116-6 : ne pas
   les ajouter deux fois.

### Écran

6. **AC-6 — La ligne** montre, pour un loyer, le locataire et la période. Quand le reste **demeure dû sans question** (AC-7), elle
   dit le payé, le dû et le reste (§ « Textes ») ; *Accepter* est actif, sans marque ni panneau. Quand Kesh **demande**, elle
   porte la marque et le bouton actuels, « Écart à traiter » et *Traiter l'écart* (AC-8). Un nom douteux la met en attente, et un
   nom qui correspond à plusieurs locataires oblige à choisir (116-6) : la question du reste vient après ce choix. La 116-2b y
   ajoute les mois restant dus ; le mois en cause n'y figure qu'une fois son reste gardé, ou dû d'office.
7. **AC-7 — Garder ou abandonner. Seul énoncé de la règle.** Elle vaut pour **une seule facture, de loyer, payée en moins**, dans la
   ligne comme dans la fenêtre *Régler des factures…*, quelle que soit la lecture qui l'a proposée :
   - la différence ne dépasse **ni le seuil** des paramètres de facturation de la société (`difference_rounding_threshold`, 0.05
     par défaut, de 0 à 1.00, borne comprise ; le même que pour toute facture) **ni le plafond** de l'écart : Kesh **demande** à
     chaque fois, entre « Garder … dû » et « Abandonner … », sans choix préalable. Abandonner solde la facture et porte la
     différence au compte de différences d'arrondi désigné, sans correction de TVA ;
   - **sinon**, ou si les réglages ne se lisent pas : le reste demeure **dû**, sans question ni abandon proposé.

   `gapTreatment` en est la seule définition : elle reçoit le genre de la facture et le plafond, et gagne deux genres, `ask` et
   `partial`. Toute autre facture : inchangé, seuil illisible compris. Aucun réglage neuf, aucune migration.
8. **AC-8 — Le geste, celui de la 116-6** (AC-5, AC-7 et AC-8 de sa fiche), sans second mécanisme.
   **Dans la ligne**, *Traiter l'écart* ouvre le panneau de la ligne de la 116-6, avec un genre de plus : la phrase
   `reconciliation-rent-rest-legend` en tête, deux boutons radio, rien de coché ; au pied, *Annuler*, puis *Traiter l'écart*, grisé
   tant que rien n'est coché. Focus, Échap, clavier, rôle Consultation : comme là-bas. `GapTreatmentPanel` ne s'ouvre pas pour ce cas.
   La réponse se range avec les écarts traités (`GapTreatmentChoice` gagne `partial` ; abandonner est le genre `account` actuel),
   se change par *Modifier*, et survit au rechargement par la même clé ; si elle tombe, la ligne le dit
   (`reconciliation-review-choice-lost`). Elle ne sert que si la ligne demande encore : si, au
   rechargement, le seuil abaissé fait du reste un dû d'office, elle tombe, et `acceptItemOf` envoie `invoice`. *Accepter* reste grisé, avec sa raison,
   tant qu'une ligne cochée attend, **lot compris** ; chaque ligne garde sa propre réponse, sans réponse commune à un lot.
   **Dans la fenêtre**, les deux boutons radio et la phrase remplacent le sélecteur de compte ; *Enregistrer* est grisé, la phrase
   en donnant la raison, tant que rien n'est coché. La réponse tombe si la différence **ou la facture** change. *Abandonner* envoie le compte
   de `prefillAccount`, jamais un compte choisi plus tôt dans le sélecteur pour une autre composition (`choice`). Tant que les
   réglages ne sont pas lus, *Enregistrer* attend, comme *Accepter* dans la liste : « pas encore lus » n'est pas « illisibles ».
   `gapTreatment` y reçoit le plafond de la recherche, celui que `submitBlocks` emploie déjà ; dans la ligne, celui des réglages.
   **Abandonner** est grisé si aucun compte de différences d'arrondi utilisable n'est désigné (`prefillAccount` rend `null`), avec
   `reconciliation-group-rounding-not-configured` pour raison ; *Garder* reste offert. Sous *Abandonner*, le compte se lit.

   **Le reste dû échappe au plafond, à la marque et au compte d'écart**, puisque rien n'y va. **Inventaire** des sites qui
   lisent l'écart, à refaire au T0 (`grep` de `proposalGap`, `gapTreatment`, `loadDifferenceAccountContext`) :

   | Site | `partial` d'office | `ask` |
   |---|---|---|
   | marque et phrase de la ligne (`gapMark`, `gapNoticeText`) | rien ; la phrase du reste | inchangé |
   | *Accepter*, compte des lignes à traiter, dernier contrôle d'`onAccept` (`isUntreatedGap`, donc `awaitingGesture`) | ne compte pas | compte jusqu'à la réponse |
   | ligne traitée, élément du lot, soldes après le lot (`treatedText`, `acceptItemOf`, `LossLine`) | `invoice` ; aucun solde | gardé : phrase du reste, `invoice` ; abandonné : `reconciliation-gap-treated`, `invoice_group` ; aucun solde |
   | fenêtre : `enoughInvoices`, `submitBlocks` | une seule facture admise ; ni `gap-too-large`, ni `account-required`, ni compte de pertes ou d'arrondi | une cause de plus, la réponse qui manque |
   | fenêtre : écart, arrondi, `showAccount`, aide du compte, `lossNotice` | l'écart, sans « trop grand » ; ni arrondi, ni sélecteur, ni perte ; la phrase du reste | l'écart et les deux boutons radio ; ni sélecteur, ni perte |
   | fenêtre : envoi et bilan | § suivant | gardé : § suivant ; abandonné : l'envoi groupé actuel |

   **Un seul prédicat** pour la marque et le bouton ; `isUntreatedGap` s'écrit avec lui. La page lit les réglages **en même temps
   que la liste**, par la lecture du panneau actuel (`loadDifferenceAccountContext`), si une ligne propose un loyer payé en
   moins ; *Accepter* attend la fin de cette lecture, dont le panneau de la ligne se sert aussi. La fenêtre lit les siens à son
   ouverture, comme aujourd'hui.
   **Fenêtre, reste gardé** : elle dit **avant l'enregistrement** ce qui restera dû. L'envoi suit `settleWithLoss`
   **sans sa dernière étape**. C'est aussi le chemin d'un payeur non reconnu. Au succès, elle dit le reste à payer ; si le
   rattachement est refusé, que le reste demeure dû. Les autres issues gardent leurs messages, qui ne parlent pas de perte.
   Tous les refus rendus **avant écriture** rejoignent `PAYMENT_REFUSALS` (inventaire au T0) : la fenêtre en donne la raison.
9. **AC-9 — La perte reste un geste explicite**, depuis la fiche de la facture (« Solder le reste ») ; l'écran du
   rapprochement n'y renvoie pas, le manuel l'explique.
   **Plusieurs factures, dont un loyer, payées en moins par un seul virement. Seul énoncé de la règle** (Q13).
   - **Dans la limite du plafond** de l'écart, le règlement groupé les solde toutes, et la différence va à un compte. `prefillAccount`,
     qui apprend qu'un loyer est du lot, rend `null` : le champ du compte reste vide (sauf compte déjà choisi à la
     main : angles morts, Dev Notes), avec la phrase actuelle
     `reconciliation-group-account-none-proposed`, et *Enregistrer* attend (`account-required`) que l'utilisateur en choisisse un.
   - **Au-delà du plafond**, Kesh refuse, comme aujourd'hui (`gap-too-large`), sans champ de compte.
   - Dans les deux cas, aucun reste ne peut être gardé dû (Epic 117).

   Sans loyer, pour un loyer seul (AC-7), ou si le paiement est supérieur, `prefillAccount` ne change pas.
10. **AC-10 — Rappel des abandons du bail** (D7). Sous les deux boutons radio, dans la ligne et dans la fenêtre, une phrase dit
    combien de loyers **de ce bail** ont déjà vu une différence abandonnée sur les douze derniers mois ; rien à zéro. Elle ne grise,
    ne coche et n'ordonne rien. Champ additif `leaseAbandonedCount` sur les candidates de loyer des deux routes (`null` hors
    bail). Une seule fonction, `count_abandoned_rents_by_lease` (`kesh-db`), une requête groupée par page, sur les baux des
    candidates : factures `lease_kind = 'rent'` **distinctes** dont un règlement, daté de moins de douze mois avant le jour de la lecture, est
    - un solde depuis la fiche (`settlement_type = 'write_off'`), quelle que soit sa nature ; ou
    - le seul règlement d'une écriture groupée dont le montant soldé, frais compris, dépasse d'un demi-centime au moins le montant
      reçu.

    Un abandon annulé ne compte plus. L'écart d'un règlement de plusieurs factures ne compte pas, même si toutes
    sont des loyers de ce bail : c'est un choix, l'écart n'étant porté par aucune d'elles. Le rappel peut donc compter trop peu.

## Textes

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `reconciliation-rent-partial` | { $paid } payé pour { $due } dû ; il restera { $rest } à payer. | { $paid } bezahlt für { $due } geschuldet; es bleiben { $rest } zu zahlen. | { $paid } pagato per { $due } dovuto; resteranno { $rest } da pagare. | { $paid } paid for { $due } due; { $rest } will remain to be paid. |
| `reconciliation-rent-rest-legend` | { $paid } payé pour { $due } dû. Que faire des { $rest } qui manquent ? | { $paid } bezahlt für { $due } geschuldet. Was soll mit den fehlenden { $rest } geschehen? | { $paid } pagato per { $due } dovuto. Che cosa volete fare dei { $rest } mancanti? | { $paid } paid for { $due } due. What should be done with the missing { $rest }? |
| `reconciliation-rent-rest-keep` | Garder { $rest } dû | { $rest } geschuldet lassen | Mantenere { $rest } dovuto | Keep { $rest } due |
| `reconciliation-rent-rest-drop` | Abandonner { $rest } | Auf { $rest } verzichten | Rinunciare a { $rest } | Give up { $rest } |
| `reconciliation-rent-rest-history` | Loyers de ce bail dont une différence a été abandonnée sur douze mois : { $count }. | Mietzinse dieses Mietvertrags, bei denen in zwölf Monaten auf eine Differenz verzichtet wurde: { $count }. | Pigioni di questo contratto con una differenza abbandonata in dodici mesi: { $count }. | Rents of this lease with a difference given up over twelve months: { $count }. |
| `reconciliation-rent-of` | Loyer du { $start } au { $end }, { $tenant } | Mietzins vom { $start } bis { $end }, { $tenant } | Pigione dal { $start } al { $end }, { $tenant } | Rent from { $start } to { $end }, { $tenant } |
| `reconciliation-rents-truncated` | Trop de loyers sont ouverts pour les comparer tous à ce paiement. Cherchez le loyer par « Régler des factures… ». | Es sind zu viele Mietzinse offen, um alle mit dieser Zahlung zu vergleichen. Suchen Sie den Mietzins über «Rechnungen begleichen…». | Ci sono troppe pigioni aperte per confrontarle tutte con questo pagamento. Cercate la pigione con «Salda fatture…». | Too many rents are open to compare them all with this payment. Look for the rent with “Settle invoices…”. |
| `reconciliation-rent-partial-success` | Paiement partiel de la facture { $number } enregistré ; il reste { $rest } à payer. | Teilzahlung der Rechnung { $number } erfasst; es bleiben { $rest } zu zahlen. | Pagamento parziale della fattura { $number } registrato; restano { $rest } da pagare. | Partial payment of invoice { $number } recorded; { $rest } remains to be paid. |
| `reconciliation-rent-partial-link-failed` | Paiement enregistré sur la facture, mais la transaction n’a pas été rapprochée : { $reason }. Rattachez-la depuis sa ligne (« Rattacher à une écriture existante »). Le reste de { $rest } demeure dû. | Zahlung auf der Rechnung erfasst, aber die Transaktion wurde nicht abgeglichen: { $reason }. Ordnen Sie sie über ihre Zeile zu («Einer bestehenden Buchung zuordnen»). Der Rest von { $rest } bleibt geschuldet. | Pagamento registrato sulla fattura, ma la transazione non è stata riconciliata: { $reason }. Collegatela dalla sua riga («Collega a una scrittura esistente»). Il resto di { $rest } rimane dovuto. | Payment recorded on the invoice, but the transaction was not reconciled: { $reason }. Link it from its row (“Link to an existing entry”). The remaining { $rest } is still owed. |

Dans les quatre langues, `reconciliation-rents-truncated` reprend le libellé exact du bouton
(`reconciliation-group-button-label`). Le compte, sous *Abandonner* et sur la ligne traitée, se dit par `reconciliation-gap-treated`.
L'aide du seuil, `settings-invoicing-rounding-threshold-hint`, gagne un renvoi : « Un loyer payé en moins suit une autre règle (voir le
manuel). » / « Für einen zu wenig bezahlten Mietzins gilt eine andere Regel (siehe Handbuch). » / « Per una pigione pagata in meno vale
un'altra regola (vedere il manuale). » / « A rent paid short follows another rule (see the manual). »

Deux textes existants gagnent une phrase, devenus faux sans elle pour un loyer :

- `reconciliation-group-button-hint` : « Un loyer réglé seul et payé en moins peut rester dû pour la différence. » / « Bei einem
  einzeln beglichenen, zu wenig bezahlten Mietzins kann die Differenz geschuldet bleiben. » / « Per una sola pigione pagata in meno, la
  differenza può rimanere dovuta. » / « For a single rent paid short, the difference can remain due. » ;
- `reconciliation-group-min-two` : « Un loyer seul, payé en moins, n'a pas cette limite. » / « Für einen einzelnen, zu wenig
  bezahlten Mietzins gilt diese Grenze nicht. » / « Per una sola pigione pagata in meno, questo limite non vale. » / « This limit
  does not apply to a single rent paid short. »

## Tests et mutations

- **`kesh-db`**, `tests/reconciliation_repository.rs` : `loyer_paye_en_moins_lu`, `facture_ordinaire_payee_en_moins_non_lue`,
  `loyers_a_cinq_centimes_pres_lus_une_seule_fois`, `decompte_paye_en_moins_non_lu`, `plafond_atteint_se_dit` (201
  loyers) ; `abandons_du_bail_comptes` (abandon par le relevé, solde depuis la fiche, les deux sur un même loyer : un) et
  `abandons_du_bail_non_comptes` (annulé, de plus de douze mois, autre bail, autre société, décompte, écart de plusieurs factures,
  payé exactement, payé en trop, frais de rappel encaissés, reste de 1000.0049 payé 1000.00, sous le demi-centime).
- **`kesh-api`**, `tests/reconciliation_e2e.rs` : `loyer_paye_en_moins_propose_par_le_nom`, `…_par_le_numero`,
  `prefixe_commun_ne_suffit_pas`, `payeur_inconnu_rien_de_propose`, `accepter_laisse_le_reste_du` (écriture, reste dû,
  aucune perte), `second_paiement_solde_le_loyer`, `loyer_partiel_passe_avant_une_regle`,
  `la_regle_reste_acceptable_malgre_un_loyer_partiel`, `loyer_paye_cent_francs_en_moins_accepte`,
  `nom_douteux_propose_a_confirmer`, `partiel_ne_touche_pas_aux_frais_de_rappel`, `carte_et_devise_etrangere_rien`,
  `loyers_tronques_signales`, `loyers_tronques_aucune_regle_proposee`,
  `loyer_partiel_a_egalite_avec_un_montant_exact` (l'échu le premier devant, dans les deux sens),
  `deux_loyers_partiels_de_locataires_au_nom_proche_choix` (« Martin », « Martin Dupont »),
  `les_candidates_portent_genre_et_periode`, `loyer_trois_centimes_en_moins_garde_reste_du`,
  `loyer_trois_centimes_en_moins_abandonne_solde` (compte d'arrondi, sans correction de TVA, puis `leaseAbandonedCount` à 1 pour
  le loyer suivant du bail) ; `reconciliation_group_e2e.rs` : mêmes champs.
- **Concurrence** : `deux_acceptations_partielles_du_meme_loyer` — deux transactions, en parallèle : les deux règlements
  s'additionnent sans dépasser le dû, ou le second se refuse.
- **`kesh-db`**, `tests/invoice_settlement.rs` : `reglement_partiel_cent_francs_en_moins_puis_rattache`, le chemin de la
  fenêtre.
- **Vitest** : `group-settlement.test.ts` (`gapTreatment` : table complète, pour un loyer et pour une facture ordinaire, dont
  0.20 d'écart pour un seuil de 0.50, l'écart **égal** au seuil et un centime au-dessus, 3 centimes pour un seuil à 0, le plafond
  inférieur à l'écart, et les réglages illisibles ; `enoughInvoices` et `submitBlocks` à **100 francs** d'écart, et réponse
  manquante ; envoi sans perte ; chaque code de l'inventaire du T0 rendu en refus ;
  `prefillAccount` à 3 centimes en moins : `null` pour deux loyers, et pour un loyer et une facture ordinaire ; compte d'arrondi
  pour un loyer seul (*Abandonner* offert), pour deux factures ordinaires, et pour deux loyers payés 3 centimes en trop), `proposal-gap.test.ts` (`isUntreatedGap` à
  **100 francs** d'écart et jusqu'au seuil, avant et après la réponse ; `acceptItemOf` pour les deux réponses, et pour un abandon retenu puis un seuil mis à 0 : `invoice`),
  `GroupSettlementModal.test.ts` (reste annoncé, **sans sélecteur** ni arrondi ; message de succès ; rattachement refusé sans
  le mot « soldez » ; jusqu'au seuil, rien de coché, *Enregistrer* grisé et sa raison reliée, chaque réponse et son envoi, réponse
  tombée quand la différence change, ou quand un loyer égal remplace le premier ; compte choisi pour deux factures, l'une retirée :
  *Abandonner* envoie le compte d'arrondi ; réglages pas encore lus : *Enregistrer* attend ; deux loyers payés 3 centimes en
  moins : champ vide, *Enregistrer* grisé, puis actif une fois le compte choisi ; rappel des abandons),
  `ReconciliationProposals.test.ts` (au-delà du seuil : **sans marque**, *Accepter* actif ; jusqu'au seuil : **rien de coché**,
  *Accepter* grisé et sa raison reliée, puis actif ; lot de deux loyers, une réponse chacun ; réponse gardée au rechargement, ou
  tombée et dite ; *Abandonner* grisé sans compte désigné ; réglages illisibles : aucune question, *Accepter* actif ; rappel des
  abandons montré sans rien griser, absent à zéro).
- **Playwright** : `reconciliation-rent-partial.spec.ts` — payeur reconnu, puis payeur inconnu par la fenêtre, 100 francs en
  moins chacun ; puis 3 centimes en moins, gardés sur une ligne et abandonnés sur l'autre.

| Mutation | Test qui rougit |
|---|---|
| M1 : filtre `lease_kind` retiré | `facture_ordinaire_payee_en_moins_non_lue` |
| M2 : note de **référence** `0.5` acceptée comme identité | `prefixe_commun_ne_suffit_pas` |
| M3 : `partial` rendu pour toute facture | `gapTreatment`, facture ordinaire |
| M4 : perte maintenue après le règlement | `GroupSettlementModal`, aucun appel à la perte |
| M5 : borne basse sans la tolérance | `loyers_a_cinq_centimes_pres_lus_une_seule_fois` |
| M6 : plafond appliqué au partiel, dans la ligne | `proposal-gap.test.ts`, 100 francs |
| M7 : plafond appliqué au partiel, dans la fenêtre | `group-settlement.test.ts`, 100 francs |
| M8 : reste dû d'office jusqu'au seuil, sans demander | `gapTreatment`, 0.20 pour un seuil de 0.50 |
| M9 : `rentsTruncated` jamais posé | `loyers_tronques_signales` |
| M10 : marque tirée du seul montant | `ReconciliationProposals.test.ts`, sans marque |
| M11 : `showAccount` inchangé | `GroupSettlementModal.test.ts`, sans sélecteur |
| M12 : message de la perte gardé au rattachement refusé | `GroupSettlementModal.test.ts`, rattachement refusé |
| M13 : règle offerte malgré la troncature | `loyers_tronques_aucune_regle_proposee` |
| M14 : `ACCOUNT_FROZEN` retiré des refus | `group-settlement.test.ts`, compte gelé |
| M15 : « Garder » coché d'avance | `ReconciliationProposals.test.ts` et `GroupSettlementModal.test.ts`, rien de coché |
| M16 : réglages illisibles, compte d'arrondi rendu pour un loyer | `gapTreatment`, réglages illisibles |
| M17 : « Garder » envoyé en règlement groupé | `proposal-gap.test.ts`, `acceptItemOf` |
| M18 : plafond ignoré dans la question | `gapTreatment`, plafond inférieur à l'écart |
| M19 : rappel compté sans le filtre du bail | `abandons_du_bail_non_comptes`, autre bail |
| M20 : tout règlement groupé compté comme abandon | `abandons_du_bail_non_comptes`, frais de rappel encaissés |
| M21 : *Abandonner* grisé dès un premier abandon | `ReconciliationProposals.test.ts`, rappel des abandons |
| M22 : abandon retenu envoyé malgré un seuil abaissé | `proposal-gap.test.ts`, seuil mis à 0 |
| M23 : *Abandonner* envoie le compte du sélecteur | `GroupSettlementModal.test.ts`, une facture retirée |
| M24 : compte d'arrondi rempli d'avance pour un lot de loyers | `group-settlement.test.ts`, `prefillAccount`, deux loyers |
| M25 : la référence QR d'un autre document ignorée | `reference_qr_d_un_autre_document_aucun_loyer_partiel` |
| M26 : succès annoncé à la fermeture sur une issue | `GroupSettlementModal.test.ts`, paiement refusé puis Annuler |
| M29 : message perdu à la fermeture | `GroupSettlementModal.test.ts`, solde refusé après le paiement |
| M30 : « aucun compte désigné » affirmé sans la liste (fenêtre, panneau) | les deux fichiers, liste des comptes pas encore lue |
| M31 : l'issue précédente gardée au nouvel envoi | `GroupSettlementModal.test.ts`, garder refusé puis abandonner refusé |
| M32 : aucune relecture due après une issue effacée | `GroupSettlementModal.test.ts`, issue inconnue puis une facture ajoutée |
| M38 : Échap ferme pendant l'envoi | `GroupSettlementModal.test.ts`, ni Échap, ni la croix |
| M39 : un clic au dehors ferme pendant l'envoi | idem |
| M40 : la croix reste pendant l'envoi | idem |
| M41 : compte de succès ancien gardé après un paiement non abouti | `ReconciliationProposals.test.ts`, après un lot en partie refusé |
| M42 : échecs d'un lot effacés par un paiement non abouti | idem |
| M43 : réponse qui ne dit rien, sans relecture due | `GroupSettlementModal.test.ts`, réponse qui ne dit rien |
| M44 : envoi groupé sans réponse, dit par la seule erreur du réseau | `GroupSettlementModal.test.ts`, abandonner, sans réponse |
| M45 : envoi groupé non confirmé, sans relecture due | idem |

M27, M28 et M33 à M37 sont retirées avec la fermeture pendant l'envoi (revue P3).

## Recette visuelle

Données inventées, hors du dépôt : ligne d'un loyer exact ; ligne d'un loyer payé en moins ; fenêtre avec un loyer payé en
moins, avant l'envoi et rattachement refusé ; loyer payé en moins jusqu'au seuil
(marque, panneau sans rien de coché, avec et sans rappel des abandons, ligne après chaque réponse, lot bloqué, *Abandonner* grisé
faute de compte, fenêtre) ; fenêtre avec deux loyers payés en moins, champ du compte vide ; nom douteux ; loyers tronqués ; même fenêtre avec une
facture ordinaire (perte, inchangée).

## Tâches

- [x] **T0** — Relire les 80-5a, 116-1, 116-5 et 116-6 livrées ; refaire l'inventaire de l'AC-8 ; relire les états d'échec de
  `settleWithLoss`, et **tous** les refus que `settle_invoice` et sa route rendent avant d'écrire, TVA de la 0.30.0 comprise, pour compléter
  `PAYMENT_REFUSALS`.
- [x] **T1** — Tests rouges ; commit.
- [x] **T2** — Dépôt et routes (AC-1 à AC-5, lecture de l'AC-10), guide de l'API ; commit.
- [x] **T3** — Écran (AC-6 à AC-10), quatre langues, `sitesTotal` ; commit.
- [x] **T4 — Manuel** (`.tex` seulement), aux sites de la liste close ci-dessous. La règle s'écrit une fois, au § « Régler des
  factures par une transaction » ; les autres sites y renvoient. Règles visibles : un loyer payé
  en moins est proposé si le nom ou le numéro est reconnu, à confirmer si le nom est douteux ; pour un loyer réglé seul, jusqu'au seuil,
  Kesh demande à chaque fois de garder ou d'abandonner la différence, au compte d'arrondi et sans correction de TVA ; au-delà, elle
  reste due, sans question ; il en va de même si elle dépasse le plafond, si le seuil est à 0 ou si les réglages ne se lisent pas ;
  sans compte d'arrondi désigné, on ne peut que garder ; une réponse par ligne, même dans un lot ; Kesh rappelle les loyers du bail
  dont une différence a été abandonnée sur douze mois, soldes depuis la fiche compris, écarts de plusieurs factures non compris, sans
  jamais bloquer ; plusieurs factures, dont un loyer, payées en moins par **un seul virement** : dans la limite du plafond de l'écart, elles
  se soldent toutes, et la différence va au compte que vous choisissez, jamais rempli d'avance ; au-delà, Kesh refuse ce règlement ;
  dans les deux cas, garder un reste dû n'est pas possible ; des loyers payés par des virements **séparés** se règlent un par un, et
  chaque reste peut être gardé ; un reste gardé figure aux impayés et peut être relancé ; le plafond de l'écart ne bloque pas un reste gardé ; les
  frais de rappel restent dus à part ; tant qu'un loyer est ouvert, il passe avant une règle d'affectation, et le petit
  versement qui ne le concerne pas s'enregistre par *Écriture manuelle* ; au-delà de 200 loyers ouverts supérieurs au
  paiement, la ligne le dit et aucune règle n'est proposée, ce qu'un bailleur de cette taille voit chaque mois de la validation
  des loyers à leur paiement ; payeur inconnu : passer par *Régler des factures…* ; la perte se passe depuis la facture ; une facture
  ordinaire payée en moins garde sa règle ; vérifier qu'un virement plus petit concerne bien le loyer ; le reste se relance
  selon les règles des rappels.
- [ ] **T5** — Mutations, recette visuelle.
- [ ] **T6** — Gate complet (`kesh-db`), E2E complet, Dev Agent Record, push de la branche `story/…`.

### Liste close des passages à reprendre (relevée le 2026-12-26, à refaire au T0)

`grep`, sans tenir compte de la casse, de « payée en moins », « payé moins », « moins-payé », « perte sur débiteur », « solder le
reste », « règlement partiel », « Régler des factures », « règle d'affectation » et « seuil », sur les `.tex` des deux manuels, le
guide de l'API, `website/`, `README.md`, les brochures, les fiches techniques et le catalogue fr-CH.

| Document | Passage | À écrire |
|---|---|---|
| `reconciliation-bancaire.tex` | l'algorithme de proposition ; la référence QR, qui « ne fait que classer » | un loyer payé en moins est candidat |
| idem | la règle proposée « quand aucune facture n'est candidate » | un loyer partiel passe avant elle ; plafond de 200 |
| idem | « Traiter l'écart » et la ligne marquée | la question du loyer, par renvoi |
| idem, § du règlement groupé | plafond d'une facture seule, `R1220`, `R1222`, le traitement proposé, la perte sur débiteur, l'échec après le paiement | **la règle, une fois** ; les autres y renvoient |
| `facturation.tex` | « Solder le reste » : la fenêtre « enchaîne aussi ce solde » | sauf pour un loyer |
| `faq-et-depannage-utilisateur.tex` | aucun match : le montant, et le score nul | un loyer payé en moins est proposé |
| `conformite-legale-suisse.tex` | `R1700` ; `R251`, `R1230`, `R1231`, `R1232`, et l'introduction du plafond | l'exception, par renvoi ; `R1230` : pour un loyer, le seuil lu est celui du chargement de la liste ; `R1231` : simple renvoi au § du règlement groupé ; `R1232` : au-delà du plafond, pas de question |
| `docs/api-external.md` | l'acceptation (champs des candidates) ; « n'accepte que deux montants exacts » ; la recherche de factures ; le plafond et le seuil des réglages | champs neufs, `leaseAbandonedCount` et `rentsTruncated` compris ; ⚠️ `candidates[0]` peut être un loyer supérieur au paiement (`amountScore` nul), même sans `review` : l'accepter enregistre un partiel ; comparer `invoiceAmount` au montant du paiement |
| catalogue, quatre langues | `settings-invoicing-rounding-threshold-hint`, `reconciliation-group-button-hint`, `reconciliation-group-min-two` | les phrases du § « Textes » |

**Relus, rien à changer** : `annexes.tex` et `mise-a-jour-de-kesh.tex` (histoire et glossaire), `rapports-comptables.tex`,
`lettrage-et-postes-ouverts.tex`, `factures-fournisseurs-et-paiements.tex` ; le site, le README, les brochures et les fiches
techniques, qui ne disent rien d'un paiement incomplet. **À reprendre aussi** : la phrase des 116-5 et 116-6, « n'élargit ni le
montant ni les dates », gagne l'exception du loyer.

## Dev Notes

- **Angles morts assumés** : un virement du locataire sans rapport avec le loyer (clé, charges facturées à part) est
  proposé en partiel, et l'écran dit ce qui restera dû ; un nom contenu en mots entiers dans un autre se reconnaît (116-6, AC-2 :
  « Martin » dans « Martin Dupont »), et la ligne montre le nom, ou demande de choisir si
  un autre locataire correspond aussi ; quand la lecture est tronquée, un second locataire au nom proche peut manquer au
  choix ; une facture de loyer écrite à la main garde les règles ordinaires ; un
  compte d'arrondi désigné mais inutilisable se dit « non désigné » ; un seuil changé pendant que la liste est ouverte vaut au
  chargement suivant ; dans la fenêtre, un compte choisi à la main survit à un changement de factures, comme aujourd'hui, même si un
  loyer entre dans le lot : il reste visible et modifiable ; le rappel ne compte ni un écart de plusieurs factures, ni les abandons choisis dans le même lot, pas encore
  enregistrés ; l'abandon accepté depuis la ligne n'envoie pas son montant, comme pour toute facture : si un règlement partiel du même
  loyer est annulé entre-temps, l'écart recalculé par le serveur peut être plus grand, dans la limite du plafond.
  **Ajoutés à la revue P1** : une lecture coupée se tait dès qu'un loyer au nom du payeur est parmi les 200 lus, même si la
  référence désigne un loyer au-delà ; un loyer que le paiement dépasse de un à cinq centimes n'est pas candidat, et le loyer suivant,
  plus cher, du même locataire peut alors être proposé en partiel, la ligne montrant sa période et le reste ; un seuil ou un compte changé
  entre deux lectures fait dire « La facture retenue pour ce paiement a changé », alors que ce sont les réglages ; *Accepter* et
  *Enregistrer* attendent la lecture des réglages, et *Abandonner* celle des comptes, grisés sans raison dite.
  **Ajoutés à la revue P2** : un ordre permanent qui répète la référence QR d'un mois déjà payé n'est pas proposé en partiel, même au nom du
  locataire, et une règle d'affectation peut prendre la ligne ; *Régler des factures…* reste ouvert (sa recherche et son règlement ne lisent ni la référence
  ni la note) ; au-delà de 200 loyers, un paiement partiel qui porte la référence QR d'une autre facture affiche la lecture coupée et retient la règle :
  la même référence peut désigner un loyer au-delà du plafond, et rien ne les distingue sans une lecture de plus.
  **Ajoutés à la revue P3** : une réponse dont le corps s'arrête en route n'a pas de délai, et la fenêtre, qui ne se ferme plus pendant l'envoi, reste
  bloquée ; il faut recharger la page (dit au manuel). Quitter la page pendant l'envoi : le succès et un
  refus qui ferme la fenêtre se disent encore, les autres issues non. Pour plusieurs factures, le message non confirmé parle de « la fiche de la facture ».
- **Sauvegarde, export, audit** : rien ne change ; le règlement partiel garde sa trace d'audit.
- **Une lecture par crédit, non une par page** : la fenêtre de dates dépend du paiement, et sa condition de TVA n'existe qu'en
  SQL (116-1, AC-2). Une lecture par page demanderait une seconde lecture de l'ancre et de cette condition, à tenir d'accord
  avec la première, et un plafond pour toute la société. La page borne les crédits à 500, et une société sans loyer ouvert n'en paie rien.
- **TVA** : le code des Epics 86 et 87 est dans `main` avant cette story ; un partiel y transfère la TVA au prorata. Le test
  d'acceptation le vérifie pour un loyer imposable.
- **Périmètre exclu** : choix entre loyers (116-2b), partiel proposé pour une facture ordinaire, trop-perçu, historique
  des loyers sur la fiche du bail (Epic 117).

### Écarts entre l'epic et le code

1. L'epic disait « jamais en perte par défaut » : au-delà de cinq centimes, la ligne ne propose aujourd'hui rien du tout.
2. L'epic citait `kesh-reconciliation` ; c'est `kesh-db` qui change.
3. Le plafond de l'écart et la marque de la ligne auraient grisé le partiel : l'epic ne les citait pas.

## Questions au Project Lead

Q2 est tranchée le 2026-12-26 et se traite en 116-2b. Aucune question ouverte.

**Q13, tranchée le 2026-12-26** — un seul virement règle plusieurs loyers et il manque quelques centimes : **oui à B**. Portée à l'AC-9.

**Q12, tranchée le 2026-12-26** — réponse du Project Lead : « on doit pouvoir accepter de passer une ou deux fois en pertes et profits
une différence jusqu'à 4 ct, mais au-delà, cela devient une créance que le locataire doit. Probablement que le plus simple est de
demander à chaque fois que faire. » Complément du même jour : les 4 centimes étaient un exemple, le seuil reste celui des
paramètres de facturation ; le rappel des abandons déjà faits est voulu. Elle écarte la recommandation de l'orchestrateur
(« jamais de compte d'écart ») et porte les AC-6 à AC-8 et l'AC-10. Kesh rappelle les abandons, il ne les limite pas.

- **Disparaît** : pour un loyer seul, le compte d'arrondi proposé d'office et le sélecteur de compte ; le panneau de l'écart
  actuel et son cas `partial` ; la troisième lecture du seuil ; la marque gardée quand les réglages sont illisibles.
- **Reste** : l'identité exigée, le plafond de 200, l'exemption du plafond de l'écart, la fenêtre et ses messages, la lecture du
  seuil par la page, les tests à ses bornes.

## Notes de version

- Un loyer payé en moins est proposé en paiement partiel quand son locataire ou son numéro est reconnu ; le reste demeure
  dû. Kesh ne propose plus la perte pour un loyer.
- Pour un loyer réglé seul, quand la différence ne dépasse pas le seuil des paramètres de facturation (0.05 par défaut), Kesh vous demande à chaque fois de
  la garder due ou de l'abandonner, et rappelle les abandons déjà faits pour ce bail sur douze mois. Plusieurs
  factures réglées ensemble suivent une autre règle, décrite au manuel.
- ⚠️ API : la première candidate d'une proposition peut être un loyer supérieur au paiement ; l'accepter enregistre un règlement
  partiel. Un client qui accepte `candidates[0]` compare d'abord `invoiceAmount` au montant reçu.
- Le rapprochement affiche le locataire et la période d'un loyer. API : `leaseKind`, `leasePeriodStart`, `leasePeriodEnd`,
  `rentsTruncated`, `leaseAbandonedCount`.
- *Régler des factures…* : pendant l'enregistrement, la fenêtre ne se ferme plus (ni Échap, ni la croix, ni un clic au dehors) ; le résultat s'y lit toujours.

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
- 2026-12-26 — **Validation, passe 3** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-1-2a-3-p3.md`). CRITICAL 0,
  HIGH 0, MEDIUM 2, LOW 7, prémisses relues au code, aucun réfuté, tous corrigés. **MEDIUM** : M1, `facturation.tex`, et liste
  close des passages, relevée par `grep` du symptôme ; elle ajoute aussi le guide de l'API ; M2, section « Écarts laissés ».
  **LOW** : égalité de note, un seul appel, test (L1) ; « aucune règle n'est proposée » (L2) ; M2 précisée (L3) ; réglages
  illisibles (L4) ; numéro au message de succès (L5) ; italien (L6) ; repli si la 116-6 sort (L7).
  **Recyclage déclaré** : les M1 et M2 de la passe 2 naissaient du correctif de H1 (passe 1), et le M1 de la passe 3 est le M3 de
  la passe 2 dans un autre fichier, à sévérité égale. Variante simple proposée au Project Lead : Q12, non portée. Reprise de la
  116-6 : `dueDate` et `contactId` déjà livrés ; phrase du manuel des 116-5 et 116-6.
  Après la passe : 9 critères, 7 tâches (T0 à T6), 14 mutations.
- 2026-12-26 — **Contrôle de la section « Écarts laissés »**, sur le M1 de la passe 4 de la 116-1, né de la même source : relue au
  code, lignes périmées retirées (droits du rôle Consultation, erreurs en toast, en-tête). Aucune règle ne change. 9 critères, 7 tâches (T0 à T6), 14 mutations.
- 2026-12-26 — « Écarts laissés » : les issues #2278 à #2281, ouvertes ce jour, remplacent « à tracer ». Aucune règle ne change.
- 2026-12-26 — **Réponse du Project Lead à Q12 et son complément ; contenu neuf décidé en cours de boucle, qui ouvre une boucle
  neuve.** Jusqu'au seuil des paramètres de facturation, Kesh demande à chaque fois ; au-delà, le reste est toujours dû ; il
  rappelle les abandons déjà faits pour le bail (AC-10 : une lecture de `kesh-db`, aucun module de plus, aucune migration). AC-6 à
  AC-10, textes (quatre clés neuves), tests, mutations, recette, manuel et notes de version repris ; la règle ne s'énonce qu'à
  l'AC-7. Choix de rédaction, relus au code : réglages illisibles, donc reste dû (un partiel ne perd rien) ; différence au-delà du
  plafond, donc reste dû, le serveur refusant l'abandon. « Écarts laissés » : la ligne de `GapTreatmentPanel.svelte` sort, ce
  fichier n'étant plus modifié. **La passe 4 est complète.** 10 critères, 7 tâches (T0 à T6), 21 mutations.
- 2026-12-26 — **Validation, passe 4** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-2a-p4.md`). CRITICAL 0, HIGH 0, MEDIUM 2, LOW 9, prémisses relues au code, aucun réfuté.
  **M1** : plusieurs loyers payés en moins ensemble s'abandonnent d'un clic ; Q13 posée, B recommandée, **non portée** ; l'AC-9 dit
  ce que fait le code. **M2** : « un par un » ne vaut que pour des virements séparés. **LOW**, corrigés en un lot : motif du décompte
  (L1) ; réponse et seuil abaissé (L2) ; montant de l'abandon, angle mort (L3) ; compte choisi plus tôt (L4) ; facture échangée,
  attente des réglages, plafond nommé (L5) ; refus nets (L6) ; deux textes (L7) ; guide et notes de version (L8) ; fichier d'epic,
  phrase de la 116-2b, test du demi-centime (L9). Après la passe : 10 critères, 7 tâches (T0 à T6), 23 mutations.
- 2026-12-26 — **Réponse du Project Lead à Q13 : oui à B**, portée dans D4, l'AC-9, les tests, M24, la recette, le manuel (T4, `R1231`)
  et les notes de version. Contenu décidé en cours de boucle, déclaré ici ; il précise la règle de Q12, sans texte neuf ni module de
  plus. La passe 5 est ciblée sur la remédiation de la passe 4 et sur ce lot. 10 critères, 7 tâches (T0 à T6), 24 mutations.
- 2026-12-26 — **Validation, passe 5** (ciblée sur `70560f003..fb605eb96`, contexte frais, Sonnet 5.6 ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-2a-p5-ciblee.md`). CRITICAL 0, HIGH 0, MEDIUM 1, LOW 5, prémisses relues au code, aucun réfuté.
  **M1** : la règle groupée oubliait le plafond, au-delà duquel Kesh refuse. **Recyclage déclaré** : il naît du M2 de la passe 4, la
  règle étant résumée à plusieurs endroits. Remède simple : elle ne s'énonce plus qu'à l'AC-9 et une fois au manuel ; les résumés de D4, des
  questions, de `R1231`, des notes de version et de l'epic disparaissent ou se réduisent à un renvoi. **LOW** : « réglé seul » aux textes, l'aide du seuil devenant un
  renvoi au manuel (L1) ; `prefillAccount` inchangé pour un loyer seul (L2) ; compte choisi à la main, angle mort (L3) ; `review`
  au guide (L4) ; tolérance du rattachement (L5). Texte seul. Après la passe : 10 critères, 7 tâches (T0 à T6), 24 mutations.
- 2026-12-26 — **Validation, passe 6** (ciblée sur `fb605eb96..bc7172f21`, contexte frais, Haiku ; rapport hors dépôt,
  `kesh-gate-logs/e116/validation-116-2a-p6-ciblee.md`). CRITICAL 0, HIGH 0, MEDIUM 1 **réfuté**, LOW 2, corrigés, texte seul.
  **M1, faux positif** : il juge « Un loyer seul, payé en moins, n'a pas cette limite » contre l'`enoughInvoices` d'aujourd'hui
  (`group-settlement.ts`, lignes 390 à 400), que la story change. L'inventaire de l'AC-8 le dit (« fenêtre : `enoughInvoices`,
  `submitBlocks` | une seule facture admise ; ni `gap-too-large` […] ») ; `group-settlement.test.ts` l'éprouve à 100 francs d'écart, et
  la mutation M7 le garde. Un loyer de 1500.00 payé 1400.00, plafond 5.00, est donc admis dans la fenêtre, reste dû. **LOW** :
  renvoi de l'AC-9 à l'angle mort du compte déjà choisi (L-a) ; `R1231`, simple renvoi (L-b).
- 2026-12-26 — **Validation terminée, six passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : 0/1/2/4 (Fable 5.2), 0/0/3/7 (Opus 5.6),
  0/0/2/7 (Fable 5.2), 0/0/2/9 (Opus 5.6), 0/0/1/5 (Sonnet 5.6, ciblée), 0/0/1/2 (Haiku, ciblée ; le MEDIUM réfuté). Aucun
  reclassement. Recyclage déclaré aux passes 3 et 5. Contenu décidé par le Project Lead en cours de boucle, déclaré à son entrée :
  Q12 et le rappel des abandons, après la passe 3, qui ouvrent une boucle neuve ; Q13, après la passe 4. 10 critères, 7 tâches (T0 à T6),
  24 mutations.
- 2026-12-29 — **T0, prémisses relues au code** (`story/116-1-reglement-anticipe-loyer` à `7c5423c35`). Tiennent : les 80-5a, 116-1,
  116-5 et 116-6 sont dans la base (`InvoiceChoicePanel`, `row_review`, `dueDate`, `contactId`) ; la requête s'arrête à cinq centimes ;
  `gapTreatment` rend `loss` au-delà du seuil ; `submitBlocks`, `enoughInvoices` et `gapPanelCase` appliquent le plafond au partiel.
  **Diffèrent** : (1) `PAYMENT_REFUSALS` **n'existe plus** : la Story 87-7c l'a remplacée par `netRefusal`, pour qui tout refus 4xx
  structuré est sûr ; les codes que l'état des lieux dit manquants sont donc déjà couverts, TVA comprise, l'inventaire de l'AC-8 est sans objet, et M14 se joue
  sur `netRefusal`. (2) La release visée est la **v0.33.0**, non la v0.31.0. (3) La requête commune a cinq liaisons communes, la
  date de paiement comprise (116-1), et `find_group_candidates` reçoit la fenêtre entière. (4) `reference_score = 1.0` couvre aussi
  la référence de l'original d'une facture émise ailleurs (115-5) : c'est une désignation complète, l'AC-2 la retient. (5) Une
  écriture groupée se reconnaît à `journal_entry_line_id` non nul. Aucune règle ne change ; aucune migration.
- 2026-12-29 — **Développement** (T1 à T4, mutations de T5). Restent la recette visuelle, l'E2E, le gate complet et la revue de code.
- 2026-12-29 — **Revue de code, passe 1 complète** (Opus 5.6, contexte frais, deux moitiés) : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 17 LOW
  (serveur 1 et 6, écran 1 et 11). **Remédiation**, en un lot ; prémisses des deux MEDIUM relues au code, aucune réfutée.
  *Serveur* : M1, `carries_kesh_qrr` et `designates_rent` ; L1, L4, L5, tests ; L6, filtre au `WHERE`, mêmes résultats ; L2, L3, angles morts.
  *Écran* : M1, la fermeture sur une issue passe par `onStale`, et la phrase d'un paiement enregistré ou non confirmé survit en toast ; le même faux succès
  existait quand la fenêtre se ferme **pendant** l'envoi (`onSettledInBackground`), non relevé par la passe, corrigé de même ; L1, L2, L4 à L10 corrigés ;
  L3, L11, angles morts. **Tests de la 101-9b adaptés** : « solde refusé après le paiement » et « délai dépassé au règlement »
  attendaient `onSuccess` à la fermeture ; ils attendent une relecture sans succès et le message gardé. Le toast du règlement groupé
  change de forme dans les quatre langues, pour une ou plusieurs factures.
- 2026-12-29 — **Revue de code, passe 2 complète** (deux moitiés, contexte frais) : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 13 LOW (serveur 1 et 4,
  écran 2 et 9). **Remédiation**, en un lot, sans code du serveur.
  *Serveur* : M1, phrase au manuel (R3314) et angle mort, le geste *Régler des factures…* relu au code ; L1, angle mort ; L2, AC-1 ; L3, L4, manuel.
  *Écran* : M1, M2, **une règle unique** : fenêtre fermée pendant l'envoi, toute issue autre qu'un succès complet laisse un message d'erreur qui reste,
  nomme les factures et dit ce qui est enregistré ou non, et la liste est relue ; les sorties de l'envoi groupé, celle d'une fermeture pendant la relecture des
  restes dus comprise, y passent ; un test par sortie. L1, relecture due même si le message a été effacé ; L2, L3, les échecs d'un lot restent, le compte de
  succès ancien tombe ; L4, séparateur de milliers partout dans la fenêtre, et dans les écarts du dialogue d'annulation, qui partage ces fonctions ; L5, région
  annoncée ; L6, tableau des mutations ; L7, L8, poste (la seconde moitié de L8 réfutée : `timeout` tue tout son groupe, serveur compris) ; L9, déjà déclaré.
- 2026-12-29 — **Revue de code, passe 3 ciblée** (contexte frais) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 7 LOW. M1 naît de la remédiation de la passe 2 :
  **premier recyclage**, d'où la variante la plus simple, décidée par l'orchestrateur, au lieu du remède rédigé : **la fenêtre ne se ferme plus pendant un
  envoi** (Échap, croix, clic au dehors, comme `ReminderSendDialog`) et l'issue s'y lit toujours. Retirés : les toasts d'arrière-plan,
  `onSettledInBackground`, la relecture différée de la **48-14 (#1262)**, qui n'avait pas d'autre objet, deux clés dans quatre langues, leurs tests, deux tests
  Playwright (un neuf les remplace) et sept mutations. Fermer **après** une issue de paiement non réussie ou non confirmée relit la liste, sans succès.
  L1, L3, L5 tombent avec ce code ; L2, un envoi groupé sans confirmation le dit et fait relire ; L4, séparateur de milliers pour la perte, les frais et
  le plafond ; L6, une phrase au manuel (R1242) ; L7, M41 et M42.
- 2026-12-29 — **Revue de code terminée, quatre passes.** Findings (CRITICAL/HIGH/MEDIUM/LOW) : passe 1 complète (Opus 5.6) 0/0/2/17 ; passe 2 complète
  0/0/3/13 ; passe 3 ciblée (Opus) 0/0/1/7 ; passe 4 ciblée (Sonnet) 0/0/0/4. Passe 4 : L1 à L3, texte (manuel R1242, note de version, angle mort de la
  page quittée) ; L4, angle mort. Aucun reclassement. Un recyclage, à la passe 3, résolu par la variante la plus simple.
- 2026-12-29 — **Spec E2E de la 116-1 adaptée** : au premier passage du poste, `reconciliation-rent-advance.spec.ts` a rougi. Son paiement de
  1480 francs, du même locataire, est proposé depuis la 116-2a pour le loyer de 1500 francs payé en moins ; elle n'attendait aucune
  proposition. Le code est juste, l'assertion change : le loyer est la seule candidate, la facture ordinaire n'y figure pas.
  Le reste du poste de la 116-2a est vert ; la spec accordée n'a pas encore été rejouée. Ses 33 mutations d'écran sont prouvées, rejugées
  depuis les journaux par l'orchestrateur : les couleurs du terminal cachaient « FAIL » au script, corrigé depuis.

## Dev Agent Record

### Agent Model Used

Claude Opus 5.6.

### Debug Log References

Contrôles joués sur la station le 2026-12-29, cible cargo propre à la story :

- **Serveur**, tests ciblés : `kesh-db` (`invoice_settlement`, `reconciliation_repository`, `grouped_settlements`) 153 verts ; `kesh-api`
  (`--lib`, `reconciliation_e2e`, `reconciliation_group_e2e`, `reconciliation_link_e2e`, `vat_transfert_client_e2e`,
  `textes_coherents`) 1531 verts, 7 ignorés ; `kesh-i18n` 46 verts. `cargo clippy` de ces trois crates, toutes cibles, sans avis ; `cargo fmt --check` vert.
- **Écran** : `npm run check` sans erreur ; `lint-i18n-ownership` vert ; Vitest complet, 13038 verts et 1 rouge (`fx-account-filter-inventory`,
  `RentRestPanel` sans exemption), corrigé, puis `reconciliation`, `accounts` et `shared` rejoués : 2330 verts.
- **Mutations** : M1 à M24 rougissent toutes sur le test attendu (M7 et M15 en deux sites chacune).
- **Manuels** : les deux PDF français se construisent, sans renvoi indéfini (PDF non commités).

**Après la remédiation de la passe 1**, mêmes conditions : `kesh-reconciliation` 177 verts ; `kesh-db` (mêmes binaires) 153 verts ;
`kesh-api` (mêmes binaires, sans `textes_coherents`) 1451 verts, 7 ignorés, et `textes_coherents` 85 verts ; `kesh-i18n` 46 verts ; `clippy` des quatre
crates et `fmt` verts ; `npm run check` sans erreur, `lint-i18n-ownership` et `build` verts ; Vitest complet, 13045 verts et 2 rouges
(`i18n-libelle-en-dur`, dont le décompte passe à 336 avec `outcomeText`), corrigés, puis `shared` et `reconciliation` rejoués verts.
Mutations touchées rejouées, et M25 à M31 ajoutées : toutes rouges. Manuel utilisateur construit, sans renvoi indéfini.

**Après la remédiation de la passe 2**, mêmes conditions et mêmes binaires : `kesh-reconciliation` 177 verts ; `kesh-db` 153 ; `kesh-api` 1451 verts,
7 ignorés ; `textes_coherents` 85 ; `kesh-i18n` 46 ; `clippy` des quatre crates et `fmt` verts ; `npm run check` sans erreur, `lint-i18n-ownership` et
`build` verts ; Vitest complet, 13062 verts. Mutations de l'écran, M3 à M37, toutes rouges sur le test attendu ; celles du serveur non rejouées, son code
n'ayant pas changé. `make fr` construit les quatre PDF (non commités), manuel utilisateur sans renvoi indéfini.

**Après la remédiation de la passe 3** (écran, textes) : `textes_coherents` 85 verts ; `kesh-i18n` 46 ; Vitest complet, 13045 verts ; `npm run check` sans
erreur, `lint-i18n-ownership` et `build` verts ; les 33 mutations de l'écran, M3 à M45, toutes rouges sur le test attendu. Code Rust inchangé, ses tests non rejoués.

**Non joués** : la spec Playwright `reconciliation-rent-partial.spec.ts` et celle de la 116-1, dont le décor a changé, et
`reconciliation-group.spec.ts`, modifiée à la passe 3 (toutes trois seulement listées), les captures de la recette visuelle, l'E2E complet, le gate complet (`kesh-db` est touché : obligatoire).

### Completion Notes List

- **Réponse d'un loyer** : garder est le genre `partial`, abandonner le genre `account`. `gapToTreat` est le seul prédicat de la marque et
  du bouton ; `settleWithLoss` appelle désormais `settleKeepingRest`, puis solde.
- **Test de la 116-1 modifié** : `accepter_un_loyer_imposable_a_dix_jours_refuse` comparait toutes les propositions ; les loyers suivants du même locataire
  sont désormais proposés en partiel (AC-1). La comparaison ne garde que les factures du montant payé.
- **`reglement_partiel_cent_francs_en_moins_puis_rattache`** est dans `kesh-api` (`reconciliation_link_e2e.rs`), non dans `kesh-db` : le
  rattachement est une route.
- **`invoice_settlement.rs`** : une liaison inutilisée de la 116-1 retirée.
- **Manuel, hors de la liste close** : un renvoi dans « Un loyer payé d'avance » (`factures-recurrentes.tex`, R3324). Repères neufs : R3313 à R3324.
- **Aides Playwright** : le décor d'un loyer, propre à la spec de la 116-1, devient `rentInvoicesViaApi`.
- **Lecture coupée dans la spec Playwright** : `rentsTruncated` y est posé sur la réponse réelle (201 loyers seraient trop longs) ; le vrai plafond est éprouvé
  par les tests du serveur.

### File List

- `crates/kesh-db/src/repositories/reconciliation.rs`, `reconciliation_group_candidates.rs` ; `crates/kesh-db/tests/invoice_settlement.rs`,
  `reconciliation_repository.rs`
- `crates/kesh-reconciliation/src/matching.rs`, `lib.rs`
- `crates/kesh-api/src/routes/reconciliation.rs`, `reconciliation_group.rs`, `reconciliation_vat.rs` ; `crates/kesh-api/tests/reconciliation_e2e.rs`,
  `reconciliation_group_e2e.rs`, `reconciliation_link_e2e.rs`, `vat_transfert_client_e2e.rs`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`
- `frontend/src/lib/features/reconciliation/` : `RentRestQuestion.svelte` et `RentRestPanel.svelte` (neufs), `GroupSettlementModal.svelte`,
  `ReconciliationProposals.svelte`, `gap-label.ts`, `group-settlement.ts`, `proposal-gap.ts`, `row-review.ts`, `reconciliation.types.ts`, `ModalSuccessStubGroup.test.svelte`, et les tests
  `GroupSettlementModal`, `ReconciliationProposals`, `group-settlement`, `proposal-gap`
- `frontend/src/lib/shared/i18n-keys.test.ts`, `i18n-libelle-en-dur.test.ts` ; `frontend/src/routes/(app)/settings/invoicing/+page.svelte`
- `frontend/tests/e2e/reconciliation-rent-partial.spec.ts` (neuf), `reconciliation-rent-advance.spec.ts`, `reconciliation-group.spec.ts`, `helpers/api-fixtures.ts`
- `docs/api-external.md` ; `docs/manual/fr/chapitres/administration/conformite-legale-suisse.tex`,
  `docs/manual/fr/chapitres/utilisateur/{reconciliation-bancaire,facturation,factures-recurrentes,faq-et-depannage-utilisateur}.tex`
