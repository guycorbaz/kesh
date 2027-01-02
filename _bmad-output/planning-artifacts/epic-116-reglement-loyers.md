# Epic 116 — Règlement des loyers et personnes du bail

> **Release des loyers : la 0.34.0** (décision du Project Lead du 2026-12-29). La 0.33.0 est une autre version, sans migration. Cette ligne remplace, pour les loyers, tout numéro cité plus bas ; les textes destinés à l'utilisateur annoncent la 0.34.0.

> **Numéros de version décalés le 2026-12-27** (décision du Project Lead). La release du 29 décembre devient la **0.30.0** (un comportement de l'API y change, #2302), la TVA et l'Epic 41 la **0.31.0**, les loyers la **0.32.0**, la release consacrée aux bugs la **0.33.0**, les Epics 72 et 62 et la file d'envoi (#1815) la **0.34.0**. Ce fichier, le registre et les fiches citent les anciens numéros : lire chacun avec cette correspondance. À l'intégration, tout texte destiné à l'utilisateur (manuels, guide de l'API, notes) qui annonce les loyers prend la 0.32.0.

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
- **Un loyer payé en moins laisse un reste dû.** La perte n'est jamais la proposition par défaut. Pour un loyer réglé seul, jusqu'au seuil de différence des
  paramètres de facturation, Kesh demande à chaque fois : garder la différence due, ou l'abandonner, en rappelant les abandons déjà
  faits pour ce bail (règle entière : 116-2a, AC-7 et AC-10 ; plusieurs factures ensemble : AC-9).
- **Un loyer disputé se choisit.** Dès qu'un loyer est en jeu et que la facture proposée n'est pas la seule que le paiement
  désigne le mieux (numéro, puis nom, puis montant exact), Kesh le signale, montre le client et la période de chacune, n'en met
  aucune en avant. *Accepter* reste grisé jusqu'au choix (116-2b, AC-1). Un locataire reconnu qui paie son seul loyer dû ne
  demande aucun geste, même dans un immeuble à loyers égaux.
- **Loyers à égalité du même bail** : pas de choix obligatoire, le plus ancien est proposé (art. 87 CO). Mais la ligne dit
  clairement quel mois sera réglé, lesquels resteront dus, et permet d'en choisir un autre, puisque le débiteur peut
  désigner la dette qu'il paie (art. 86 CO). Vaut aussi pour un locataire reconnu.
- **L'ordre d'imputation** reste seul juge entre factures ordinaires, homonymes et noms proches à part.
- **Le numéro complet d'une facture client dans la communication du virement** la désigne (116-5).
- **Le nom du payeur** écrit dans un autre ordre ou sans accents est reconnu ; un nom voisin peut demander une confirmation
  (règle entière : 116-6, AC-2). Un nom qui correspond à plusieurs clients
  (homonymes, « Martin » et « Martin Dupont ») : toujours un choix (116-6).
- **Un fragment de numéro dans la référence** ne vaut plus la note pleine, pour aucune facture client (116-5).
- **La borne de 30 jours après l'échéance est levée pour les loyers** : un loyer reste proposé tant qu'il n'est pas soldé
  (116-2b).
- **Pas de régularisation automatique** d'un loyer payé d'avance à cheval sur deux exercices : une explication au manuel.
- **Un ou plusieurs locataires par bail.** On ne change pas le locataire d'un bail. La facture garde un seul
  destinataire ; une seule créance, jamais répartie.
- **Kesh n'écrit aucun courrier.**
- **Un cas rare qui ne fausse ni les comptes ni les données s'écrit au manuel**, il ne se code pas.

### Les deux cas d'usage de l'epic

Un locataire part à la fin du mois sans avoir payé son dernier loyer. Le suivant entre le lendemain, au même loyer. Son
premier paiement arrive sans référence, sous un nom que Kesh ne connaît pas. Aujourd'hui, Kesh propose la facture échue
la première, c'est-à-dire **l'impayé de l'ancien** : d'un clic, le paiement du nouveau solde la dette de l'ancien. Un
test de bout en bout et un passage du manuel couvrent ce cas (116-2b).

Un locataire a quatre mois de retard. Il paie désormais, chaque mois, le loyer courant et un arriéré, en deux virements
égaux. L'écran doit dire quel mois chacun règle et lesquels restent dus (116-2b).

## Stories

| Story | Objet | Modules | Migration |
|---|---|---|---|
| **116-1** règlement anticipé | un loyer validé admet un règlement daté jusqu'à un mois avant sa facture, sur les quatre chemins : proposition, acceptation, règlement groupé, fiche de la facture | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/invoices`, `frontend/…/reconciliation` | **oui** : `CHECK` remplacé |
| **116-2a** loyer payé en moins | le loyer d'un payeur reconnu est proposé même payé en moins, en paiement partiel ; la perte quitte la proposition par défaut ; petite différence : garder ou abandonner, demandé à chaque fois ; locataire et période affichés | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-2b** loyers ambigus | loyer disputé : choix obligatoire, payeur reconnu ou non ; vieux loyer d'un payeur inconnu à confirmer ; mois réglé et mois restant dus affichés, choix facultatif ; deux virements pour un même loyer | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-2c** loyer payé par un tiers | loyer au montant exact dont le nom du payeur désigne plutôt un client étranger au bail : à confirmer ; règle à l'AC-1 de la fiche (décisions de Guy du 2026-12-29) | `kesh-db`, `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-5** numéro dans la communication | numéro complet lu dans la communication, affichée ; fin du fragment dans la référence | `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-6** nom du payeur | nom comparé mot à mot ; ligne en attente d'un choix ou d'une confirmation | `kesh-core`, `kesh-reconciliation`, `kesh-api`, `kesh-i18n`, `frontend/…/reconciliation` | non |
| **116-3** personnes du bail | cotitulaires, conjoint, garant, occupant ; logement de la famille, solidarité | `kesh-db`, `kesh-api`, `kesh-i18n`, `frontend/…/leases` | **oui** : `lease_parties`, deux colonnes de `leases` |
| **116-4** solde | dette des stories de l'epic ; plafond : quatre issues (décision de Guy du 2026-12-26). Pas de fiche | selon la dette | non |

**La 116-2 est coupée en deux.** Les deux sujets n'ont ni le même serveur ni le même écran : le premier change la
requête des candidates et le traitement de l'écart, le second ajoute un signal et un choix dans la ligne. Ensemble, ils
faisaient deux règles neuves dans `ReconciliationProposals.svelte`, avec deux raisons de griser *Accepter*. Avec la 116-5,
décidée le 26 décembre et coupée le même jour en 116-5 et 116-6, l'epic a **sept stories**, solde comprise. La 116-2b reste
entière. La **116-2c** s'y ajoute le 29 décembre, née d'une question de la revue de la 116-2b.

**Un seul mécanisme de ligne en attente.** L'écart à traiter, la petite différence d'un loyer, le choix d'une facture et la
confirmation d'un nom douteux passent par le même contrôle à l'écran, que la 116-6 livre ; les 116-2a et 116-2b n'en créent pas d'autre.

**Ordre.** 116-1 et 116-5 d'abord, en parallèle si l'on veut : leurs fichiers se recoupent peu. Puis 116-6, 116-2a et
116-2b, l'une après l'autre. La 116-3 avance en parallèle dès que la 80-4c est fusionnée. La 116-4 en dernier.

## Ce que le code impose, et que l'epic 80 ne disait pas

1. **Un loyer payé en moins de plus de cinq centimes n'est pas « proposé en perte » : il n'est pas proposé du tout.** La
   requête des candidates s'arrête à cinq centimes sous le reste dû. La perte par défaut n'apparaît que dans la fenêtre
   *Régler des factures…*, et dans le panneau de l'écart quand le seuil de la société est inférieur à l'écart. La 116-2a
   élargit donc la requête (`kesh-db`), que l'epic 80 ne citait pas. Le plafond de l'écart (5 francs par défaut, 100 au
   plus) bloquerait aussi ce partiel : elle l'en exempte.
2. **Le dialogue de règlement de la fiche de facture refuse toute date antérieure à la facture**, plus strictement que le
   serveur. Sans lui, un loyer payé d'avance sous un nom inconnu et incomplet n'a pas de chemin. La 116-1 touche donc
   `frontend/…/invoices`, soit cinq modules.
3. **`kesh-reconciliation` ne change que pour les 116-5 et 116-6.** Les règles de choix se lisent sur les sous-notes, dans
   `kesh-api`. Mais la note de référence donne aujourd'hui son plein à un **fragment** : une référence bancaire « 2026 »
   désigne toutes les factures de l'année. Tant que la 116-5 ne l'a pas corrigé, elle passe pour une identité (Q10).
4. **La borne d'ancienneté cache les vieux loyers.** Une facture échue depuis plus de 30 jours, sans rappel récent, n'est
   plus candidate. Un locataire en retard de quatre mois ne se voit donc pas proposer le plus ancien. La 116-2b lève cette
   borne pour les loyers (Q9). Par ailleurs, si le loyer du nouveau locataire n'est pas encore validé,
   l'impayé de l'ancien reste **seul** candidat, sans ambiguïté à signaler : l'affichage du locataire et de la période
   (116-2a) et une consigne du manuel (« validez les loyers du mois avant de rapprocher ») couvrent ce cas.
5. **Les Epics 86 et 87 écrivent un transfert de TVA à la date du règlement** (relu à `0eb6caf20`,
   `repositories/vat_transfert.rs`). Voir « Questions au contributeur ». Ils partent avant, dans la 0.30.0 : leur code sera
   dans `main` **avant le développement de la 116-1**, qui se développe et s'éprouve donc dessus.

## Modules et fichiers touchés

| Story | Fichiers principaux |
|---|---|
| 116-1 | migration neuve et ses suites ; `kesh-db/src/repositories/{reconciliation,reconciliation_group_candidates,invoice_settlements_write,grouped_settlements,invoices}.rs` ; `kesh-api/src/routes/{reconciliation,reconciliation_group,invoices}.rs`, `errors.rs` ; `SettleInvoiceDialog.svelte` et ses deux pages ; `failed-proposal-label.ts` ; `docs/api-external.md` ; manuel |
| 116-2a | `kesh-db/src/repositories/{reconciliation,reconciliation_group_candidates}.rs` ; `kesh-api/src/routes/{reconciliation,reconciliation_group}.rs` ; `group-settlement.ts`, `proposal-gap.ts`, `GroupSettlementModal.svelte`, `ReconciliationProposals.svelte` ; manuel |
| 116-2b | `kesh-db/src/repositories/reconciliation.rs` ; `kesh-api/src/routes/reconciliation.rs` ; `ReconciliationProposals.svelte`, un fichier de règle neuf ; manuel |
| 116-2c | `kesh-db/src/repositories/reconciliation.rs` ; `kesh-reconciliation/src/matching.rs` ; `kesh-api/src/routes/reconciliation.rs` ; `ReconciliationProposals.svelte` ; manuel |
| 116-5 | `kesh-reconciliation/src/matching.rs` ; `kesh-api/src/routes/reconciliation.rs` (un champ) ; `ReconciliationProposals.svelte` ; manuel |
| 116-6 | `kesh-core/src/text.rs`, `kesh-api/src/provider_env.rs` (retrait des accents partagé) ; `kesh-reconciliation/src/matching.rs` ; `kesh-api/src/routes/reconciliation.rs` ; `ReconciliationProposals.svelte`, un fichier de règle neuf ; manuel |
| 116-3 | migration neuve et ses suites ; `kesh-db` (`entities/lease.rs`, `repositories/leases.rs`, `backup.rs`) ; `kesh-api` (`routes/leases.rs`, `exports/`, `errors.rs`) ; `frontend/src/lib/features/leases/` ; manuel |

**Recoupements.**

- **Epics 86 et 87** : `invoice_settlements_write.rs`, `grouped_settlements.rs`, `routes/reconciliation.rs` et
  `routes/reconciliation_group.rs` y changent beaucoup. Il n'y a plus de fusion croisée à craindre : la branche des baux
  reprend `main` après la 0.30.0, avant la 116-1, et les sites cités par les fiches se **relisent** à ce moment.
- **Epic 80** : `leases.rs`, `LeaseForm.svelte`, `factures-recurrentes.tex`. L'Epic 116 part de sa branche et la reprend.
- **Compteurs** : tables de la sauvegarde et de l'export, `docs/migrations-idempotence-audit.md`, `sitesTotal` de
  `i18n-keys.test.ts` : recomptés après chaque fusion.

## Migrations

Deux, **non breaking** ; `kesh_version_min_required` ne change pas.

- `<horodatage>_rent_early_settlement.sql` (116-1) : `chk_invoices_paid_at_after_date` remplacé. Elle lit
  `invoices.lease_kind` : elle doit passer **après** `invoice_lease_link` (80-5a).
- `<horodatage>_lease_parties.sql` (116-3) : une table, deux colonnes.

Horodatages fixés à la première tâche de chaque story, postérieurs à toute migration de `main` et des branches ouvertes ; les
totaux se recomptent après la reprise de la 0.30.0, dont les migrations passent avant.
La release fait monter `b` ; la sauvegarde complète d'avant la mise à jour est obligatoire, comme pour l'Epic 80.

## Release visée

**0.34.0**, numéro provisoire jusqu'au tag, avec l'Epic 80 (décision du Project Lead du 2026-12-29). La TVA (Epics 86 et 87) est
sortie avant, dans la 0.32.0 ; la 0.33.0 est une autre version, sans migration.

## Dépendances

- **Dépend de** : 0.30.0 publiée et reprise, pour la 116-1 ; 80-5a (genre de facture et période) pour les 116-1, 116-2a et
  116-2b ; 80-4b et 80-4c pour la 116-3 ; 116-5 pour la 116-6 ; 116-6 pour les 116-2a et 116-2b ; réponse du contributeur de
  la TVA pour lever le repli de la 116-1, sans la bloquer.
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

Les fiches emploient ces numéros.

### Tranchées le 2026-12-26

| # | Question | Réponse |
|---|---|---|
| Q1 (116-1) | Écriture de régularisation d'un loyer payé d'avance au bouclement ? | **Non**, une explication au manuel. |
| Q2 (116-2b) | Choix quand le loyer payé en moins d'un payeur reconnu se heurte à un montant exact ? | **Oui.** |
| Q3 (116-2b) | Un seul loyer à égalité avec une facture ordinaire ? | **Choix obligatoire** : un paiement de facture ordinaire porte en général son numéro ; sans numéro, ce peut être le loyer. |
| Q4 (116-2b) | Loyers à égalité du même bail ? | **Pas de choix obligatoire**, le plus ancien proposé, avec l'affichage clair des mois. |
| Q5 (116-3) | Plusieurs noms sur la facture ? | **Non**, un seul. |
| Q8 (116-2b) | Couper la 116-2b ? | **Non.** |
| Q9 (116-2b) | Lever, pour les loyers, la borne de 30 jours après l'échéance ? | **Oui**, sans limite d'ancienneté. |
| Q10 (116-5) | Un fragment de numéro dans la référence ne vaut plus que la demi-note ? | **Oui**, pour toutes les factures client. |
| Q11 (116-5) | Couper la 116-5 ? | **Oui** : 116-5 (numéro) et 116-6 (nom, doute, ligne en attente). |
| Q12 (116-2a) | Pour un loyer, jamais de compte d'écart, quel que soit le seuil ? | **Non.** Jusqu'au seuil des paramètres de facturation, demander à chaque fois : garder dû ou abandonner, avec le rappel des abandons du bail sur douze mois. Au-delà, toujours une créance. |
| Q13 (116-2a) | Un seul virement règle plusieurs loyers, et il manque quelques centimes : que faire ? | **L'utilisateur choisit le compte**, rien n'est rempli d'avance (116-2a, AC-9). Garder le reste dû dans ce cas : Epic 117. |

### Choix de l'orchestrateur, dits au Project Lead

Ils valent tant que le Project Lead ne les défait pas.

| Story | Choix |
|---|---|
| 116-6, O1 | Le nom du payeur écrit dans un autre ordre ou sans accents est reconnu ; un nom voisin peut demander une confirmation (116-6, AC-2). |
| 116-2b, O1 | Un seul client au nom douteux : une confirmation, non un choix parmi tous les loyers égaux. |
| 116-2b, O2 | Un locataire reconnu dont un loyer et une autre facture sont à égalité : choix obligatoire. |
| 116-2b, O3 | Un loyer échu depuis plus de 30 jours, sans rappel depuis 30 jours, au payeur inconnu, se confirme même seul. Il reste proposé à tout crédit inconnu du même montant, et retient la règle d'affectation, tant qu'il est impayé. |

### Ouvertes

| # | Question | Recommandation |
|---|---|---|
| Q6 (116-3) | Le nom d'un cotitulaire ou du conjoint doit-il faire reconnaître le payeur ? | **Oui, à l'Epic 117**, par une issue à part. |
| Q7 (116-4) | Plafond de la story de solde ? | **Quatre issues.** |

## Risques

| Risque | Portée | Parade |
|---|---|---|
| Un paiement s'impute au loyer d'un autre locataire. | Livres justes au total, mais faux client relancé. | 116-2a (nom et période visibles) et 116-2b (choix obligatoire). |
| Un paiement règle un autre mois que celui que le locataire a désigné. | Conséquences légales possibles : mise en demeure, congé. | 116-2b : mois réglé, mois restant dus et choix sur la ligne ; communication affichée (116-5). |
| Un numéro ou un nom reconnu à tort. | Mauvaise facture en tête. | Numéro complet, bordé, avec une lettre hors de la référence (116-5) ; nom douteux à confirmer (116-6). |
| Un `CHECK` MariaDB laisse passer une condition **inconnue** (`NULL`). | La contrainte ne protégerait plus aucune facture ordinaire. | Comparaison `<=>`, et test direct en base (116-1, AC-1). |
| La borne d'un mois s'écrit en SQL et en Rust. | Une facture proposée puis refusée. | Une seule expression, `date − 1 mois ≤ paiement` ; test d'accord aux fins de mois. |
| Une proposition de loyer partiel pour un virement sans rapport. | Un paiement de charges imputé au loyer. | Rien ne s'accepte sans clic ; la ligne dit le montant qui restera dû ; manuel. |
| La réponse sur la TVA tarde. | Aucun loyer imposable payé d'avance. | Repli écrit ; aucun autre loyer touché. |
| Transfert de TVA des Epics 86 et 87 sous un règlement anticipé. | Transfert daté avant la vente. | Code présent dès le départ : test d'un loyer exonéré codé, payé d'avance, en contre-prestations reçues, dans la 116-1 même. |

## Renvoyé à l'Epic 117

**Un seul virement pour plusieurs loyers.** Pour un locataire reconnu, la fenêtre *Régler des factures…* s'ouvrirait
préremplie avec les plus anciens loyers dont la somme égale **exactement** le montant. La sélection reste modifiable, et la
fenêtre montre les mois réglés et les mois restant dus comme la ligne de la 116-2b. Sans somme exacte, rien n'est
prérempli. D'ici là, la fenêtre se remplit à la main.
**Avec elle, garder un reste dû quand ce virement unique est incomplet** : le règlement groupé solderait les plus anciens loyers et
laisserait la différence due sur l'un d'eux (suite de Q13).

**Historique des loyers sur la fiche du bail** (décision du Project Lead du 2026-12-26). Il **remplace** le suivi séparé des loyers payés
en moins, accepté plus tôt le même jour : leur nombre et le total manquant sur douze mois, différences abandonnées comprises, y figurent. Le
détail est au fichier de l'Epic 80, section de l'Epic 117. Pour la part abandonnée, la lecture de la 116-2a (AC-10) se réemploie ;
la fiche de la story dira ce que devient un loyer complété depuis.

## Hors périmètre

Référence structurée sur l'ordre permanent du locataire ; trop-perçu porté au compte du client ; répartition du loyer
entre cotitulaires ; changement de locataire assisté, prorata, forfait et acompte (Epic 117) ; historique daté des
personnes du bail ; tout courrier (la 116-3 garde des données, elle n'écrit à personne) ; décompte de charges.
