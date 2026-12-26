# Epic 116 — Règlement des loyers et personnes du bail

*Rédigé le 2026-12-26 sur `epic/80-baux-loyers` à `aa1b9b50a`, d'après la section « Epic 116 » du fichier
`epic-80-baux-loyers.md`, qui fait foi pour les décisions, le modèle `modele-baux-charges.md` (§ 4.2) et le code relu à
cette tête. Branche `epic/116-reglement-loyers`, à créer depuis `epic/80-baux-loyers`. Issue : **#223** (P2), versant
loyers ; elle reste ouverte après l'epic. Commits en `refs #223`. Le numéro de l'epic est provisoire.*

## Objet

L'Epic 80 facture les loyers. Celui-ci les **encaisse** comme ils arrivent réellement : du 25 du mois précédent au 5 du
mois, sans référence structurée, parfois incomplets, parfois au nom d'une autre personne que le locataire. Il ajoute
aussi à la fiche de bail les personnes qui y sont liées.

Il ne se livre pas sans l'Epic 80, ni l'Epic 80 sans lui.

## Décisions en vigueur

Décisions du Project Lead des 25 et 26 décembre 2026, reprises de l'epic 80.

- **Un loyer peut être payé jusqu'à un mois avant la date de sa facture**, si elle est validée. Les autres factures
  gardent leur tolérance d'un jour.
- **Pas de référence structurée à exiger.** Le rapprochement se fait par le montant, le nom et le numéro.
- **Un loyer payé en moins laisse un reste dû.** La perte n'est jamais la proposition par défaut.
- **Plusieurs loyers ouverts du même montant et payeur non reconnu** : Kesh le signale, montre le locataire et la période
  de chacun, n'en met aucun en avant. *Accepter* reste grisé jusqu'au choix.
- **L'ordre d'imputation** (la facture échue la première) reste pour les factures ordinaires et pour les loyers d'un
  locataire reconnu.
- **Un ou plusieurs locataires par bail.** On ne change pas le locataire d'un bail. La facture garde un seul
  destinataire ; une seule créance, jamais répartie.
- **Kesh n'écrit aucun courrier.**
- **Un cas rare qui ne fausse ni les comptes ni les données s'écrit au manuel**, il ne se code pas.

### Le cas d'usage de l'epic

Un locataire part à la fin du mois sans avoir payé son dernier loyer. Le suivant entre le lendemain, au même loyer. Son
premier paiement arrive sans référence, sous un nom que Kesh ne connaît pas. Aujourd'hui, Kesh propose la facture échue
la première, c'est-à-dire **l'impayé de l'ancien** : d'un clic, le paiement du nouveau solde la dette de l'ancien. Un
test de bout en bout et un passage du manuel couvrent ce cas (116-2b).

## Stories

| Story | Objet | Modules | Migration |
|---|---|---|---|
| **116-1** règlement anticipé | un loyer validé admet un règlement daté jusqu'à un mois avant sa facture, sur les quatre chemins : proposition, acceptation, règlement groupé, fiche de la facture | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/invoices`, `frontend/…/reconciliation` | **oui** : `CHECK` remplacé |
| **116-2a** loyer payé en moins | le loyer d'un payeur reconnu est proposé même payé en moins, en paiement partiel ; la perte quitte la proposition par défaut ; locataire et période affichés | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-2b** loyers ambigus | plusieurs loyers possibles, payeur non reconnu : la ligne demande un choix | `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-3** personnes du bail | cotitulaires, conjoint, garant, occupant ; logement de la famille, solidarité | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `lease_parties`, deux colonnes de `leases` |
| **116-4** solde | dette des stories de l'epic ; plafond proposé : quatre issues, à fixer au lancement. Pas de fiche | selon la dette | non |

**La 116-2 est coupée en deux.** Les deux sujets n'ont ni le même serveur ni le même écran : le premier change la
requête des candidates et le traitement de l'écart, le second ajoute un signal et un choix dans la ligne. Ensemble, ils
faisaient deux règles neuves dans `ReconciliationProposals.svelte`, avec deux raisons de griser *Accepter*. L'epic a donc
**cinq stories**.

**Ordre.** 116-1, puis 116-2a, puis 116-2b : elles touchent les mêmes fichiers. La 116-3 avance en parallèle dès que la
80-4c est fusionnée. La 116-4 en dernier.

## Ce que le code impose, et que l'epic 80 ne disait pas

1. **Un loyer payé en moins de plus de cinq centimes n'est pas « proposé en perte » : il n'est pas proposé du tout.** La
   requête des candidates s'arrête à cinq centimes sous le reste dû. La perte par défaut n'apparaît que dans la fenêtre
   *Régler des factures…*, et dans le panneau de l'écart quand le seuil de la société est inférieur à l'écart. La 116-2a
   élargit donc la requête (`kesh-db`), que l'epic 80 ne citait pas.
2. **Le dialogue de règlement de la fiche de facture refuse toute date antérieure à la facture**, plus strictement que le
   serveur. Sans lui, un loyer payé d'avance sous un nom inconnu et incomplet n'a pas de chemin. La 116-1 touche donc
   `frontend/…/invoices`, soit cinq modules.
3. **`kesh-reconciliation` ne change pas.** Le score suffit ; la règle de la 116-2b se lit sur les sous-scores, dans
   `kesh-api`.
4. **La borne d'ancienneté trie déjà une partie du cas d'usage.** Une facture échue depuis plus de 30 jours, sans rappel
   récent, n'est plus candidate. L'ambiguïté existe donc surtout quand le nouveau locataire **paie d'avance** — ce que la
   116-1 rend possible — ou quand l'ancien a reçu un rappel. À l'inverse, si le loyer du nouveau n'est pas encore validé,
   l'impayé de l'ancien reste **seul** candidat, sans ambiguïté à signaler : l'affichage du locataire et de la période
   (116-2a) et une consigne du manuel (« validez les loyers du mois avant de rapprocher ») couvrent ce cas.
5. **La branche des Epics 86 et 87 écrit un transfert de TVA à la date du règlement** (relu à `0eb6caf20`,
   `repositories/vat_transfert.rs`). Voir « Questions au contributeur ».

## Modules et fichiers touchés

| Story | Fichiers principaux |
|---|---|
| 116-1 | migration neuve et ses suites ; `kesh-db/src/repositories/{reconciliation,reconciliation_group_candidates,invoice_settlements_write,grouped_settlements,invoices}.rs` ; `kesh-api/src/routes/{reconciliation,reconciliation_group,invoices}.rs`, `errors.rs` ; `SettleInvoiceDialog.svelte` et ses deux pages ; `failed-proposal-label.ts` ; `docs/api-external.md` ; manuel |
| 116-2a | `kesh-db/src/repositories/{reconciliation,reconciliation_group_candidates}.rs` ; `kesh-api/src/routes/{reconciliation,reconciliation_group}.rs` ; `group-settlement.ts`, `proposal-gap.ts`, `GroupSettlementModal.svelte`, `ReconciliationProposals.svelte` ; manuel |
| 116-2b | `kesh-api/src/routes/reconciliation.rs` ; `ReconciliationProposals.svelte`, un fichier de règle neuf ; manuel |
| 116-3 | migration neuve et ses suites ; `kesh-db` (`entities/lease.rs`, `repositories/leases.rs`, `backup.rs`) ; `kesh-api` (`routes/leases.rs`, `exports/`, `errors.rs`) ; `frontend/src/lib/features/leases/` ; manuel |

**Recoupements.**

- **Epics 86 et 87** : `invoice_settlements_write.rs`, `grouped_settlements.rs`, `routes/reconciliation.rs` et
  `routes/reconciliation_group.rs` y changent beaucoup. Les conflits se résolvent à l'intégration, en gardant les deux
  intentions ; à annoncer au contributeur avant la 116-1.
- **Epic 80** : `leases.rs`, `LeaseForm.svelte`, `factures-recurrentes.tex`. L'Epic 116 part de sa branche et la reprend.
- **Compteurs** : tables de la sauvegarde et de l'export, `docs/migrations-idempotence-audit.md`, `sitesTotal` de
  `i18n-keys.test.ts` : recomptés après chaque fusion.

## Migrations

Deux, **non breaking** ; `kesh_version_min_required` ne change pas.

- `<horodatage>_rent_early_settlement.sql` (116-1) : `chk_invoices_paid_at_after_date` remplacé. Elle lit
  `invoices.lease_kind` : elle doit passer **après** `invoice_lease_link` (80-5a).
- `<horodatage>_lease_parties.sql` (116-3) : une table, deux colonnes.

Horodatages fixés à la première tâche de chaque story, postérieurs à toute migration de `main` et des branches ouvertes.
La release fait monter `b` ; la sauvegarde complète d'avant la mise à jour est obligatoire, comme pour l'Epic 80.

## Release visée

**0.30.0**, numéro provisoire jusqu'au tag, estimée entre le 15 et le 18 janvier 2027, commune avec les Epics 70, 80, 86
et 87. La coupure se fixe quand les Epics 80 et 116 sont prêts.

## Dépendances

- **Dépend de** : 80-5a (genre de facture et période) pour les 116-1, 116-2a et 116-2b ; 80-4b et 80-4c pour la 116-3 ;
  réponse du contributeur de la TVA pour lever le repli de la 116-1, sans la bloquer.
- **Bloque** : l'Epic 117 (changement de locataire assisté, qui lit les personnes du bail).

## Questions au contributeur de la TVA

Les passages de TVA lui appartiennent. **Repli écrit** : une facture de loyer dont une ligne porte un taux de TVA
supérieur à zéro garde la tolérance d'un jour, quel que soit le mode de décompte. Une seule condition, une seule
fonction (`RENT_ADVANCE_ALLOWED_SQL`, 116-1, AC-2) : c'est **l'endroit à changer** après sa réponse.

1. **Contre-prestations reçues.** Un loyer imposable daté du 1er janvier est payé le 27 décembre. L'écriture du
   règlement porterait le transfert de la TVA différée à la date du paiement, **avant** l'écriture de vente qui crée ce
   différé. Le compte de TVA différée serait débiteur au 31 décembre, et l'impôt déclaré au quatrième trimestre. Est-ce
   voulu ? La transition de mode et la concordance de fin d'année le supportent-elles ? Que se passe-t-il si les deux
   années n'ont pas le même mode ?
2. **Contre-prestations convenues.** Un paiement encaissé avant la date de la facture fait-il naître l'impôt à
   l'encaissement, donc au trimestre précédent, ou à la date de la facture ? Kesh déclarerait à la date de la facture.
3. **Loyer exonéré portant un code**, en contre-prestations reçues : sa base se transfère aussi à la date du paiement,
   sans impôt. Le repli l'admet. Le chiffre d'affaires exonéré du décompte se rattache alors au trimestre du paiement :
   est-ce juste ?

## Questions au Project Lead

| # | Question | Recommandation |
|---|---|---|
| Q1 (116-1) | Entre un loyer payé le 27 décembre et sa facture du 1er janvier, le bilan au 31 décembre montre un débiteur négatif, et non un passif. Kesh doit-il passer une écriture de régularisation ? | **Non** : le résultat des deux années est juste. Le manuel l'explique et dit quelle écriture passer si le montant compte. |
| Q2 (116-2a) | Le loyer d'un payeur reconnu, payé en moins, se cache aujourd'hui derrière une facture au montant exact d'un autre client. Faut-il un choix explicite ? | **Oui**, avec le mécanisme de la 116-2b. |
| Q3 (116-2b) | Une seule facture de loyer est à égalité avec une facture ordinaire, payeur non reconnu : signal, ou ordre d'imputation ? | **Ordre d'imputation**, inchangé : la décision vise plusieurs loyers. La facture ordinaire figure dans le choix dès qu'il y a deux loyers. |
| Q4 (116-2b) | Les loyers à égalité sont tous **du même bail** (janvier en retard, février validé), payeur non reconnu : demander le choix ? | **Non** : le doute porte sur la personne, et la loi désigne l'échue la première. La décision, prise à la lettre, demanderait le choix. La fiche suit la lettre jusqu'à la réponse. |
| Q5 (116-3) | Imprimer les cotitulaires dans le bloc d'adresse de la facture ? Le PDF l'admet ; la QR-facture, non : elle n'a qu'un débiteur. | **Pas maintenant** : un seul destinataire. Qui veut les deux noms crée un contact « A et B ». |
| Q6 (116-3) | Le nom d'un cotitulaire ou du conjoint doit-il faire reconnaître le payeur ? | **Oui, mais à l'Epic 117** : le conjoint paie souvent. Une issue à ouvrir, pour ne pas alourdir la 116-3. |
| Q7 (116-4) | Plafond de la story de solde ? | **Quatre issues.** |

## Risques

| Risque | Portée | Parade |
|---|---|---|
| Un paiement s'impute au loyer d'un autre locataire. | Livres justes au total, mais faux client relancé. | 116-2a (nom et période visibles) et 116-2b (choix obligatoire). |
| Un `CHECK` MariaDB laisse passer une condition **inconnue** (`NULL`). | La contrainte ne protégerait plus aucune facture ordinaire. | Comparaison `<=>`, et test direct en base (116-1, AC-1). |
| La borne d'un mois s'écrit en SQL et en Rust. | Une facture proposée puis refusée. | Une seule expression, `date − 1 mois ≤ paiement` ; test d'accord aux fins de mois. |
| Une proposition de loyer partiel pour un virement sans rapport. | Un paiement de charges imputé au loyer. | Rien ne s'accepte sans clic ; la ligne dit le montant qui restera dû ; manuel. |
| La réponse sur la TVA tarde. | Aucun loyer imposable payé d'avance. | Repli écrit ; aucun autre loyer touché. |
| Fusion avec les Epics 86 et 87. | Deux règles dans les mêmes fonctions de règlement. | Test d'intégration propre : loyer anticipé en contre-prestations reçues. |

## Hors périmètre

Référence structurée sur l'ordre permanent du locataire ; trop-perçu porté au compte du client ; répartition du loyer
entre cotitulaires ; changement de locataire assisté, prorata, forfait et acompte (Epic 117) ; historique daté des
personnes du bail ; tout courrier (la 116-3 garde des données, elle n'écrit à personne) ; décompte de charges.
