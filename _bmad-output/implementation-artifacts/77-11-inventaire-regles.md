# 77-11 — Inventaire des règles : « Réconciliation bancaire » et « Lettrage et postes ouverts »

Établi le 2026-12-29 sur la branche `story/77-11-reconciliation-lettrage` (base
`release/2026-12-30`, version 0.32.0). Une ligne par règle visible.

**Sorts** : *garder* (vraie, à réécrire en langage clair), *corriger* (fausse ou incomplète
au code), *renvoyer* (écrite ailleurs : le chapitre n'en garde qu'un renvoi), *retirer*
(motif dit), *ajouter* (visible au code, absente du chapitre).

**Abréviations** : `R:n` = ligne `n` de `reconciliation-bancaire.tex` ; `L:n` = ligne `n` de
`lettrage-et-postes-ouverts.tex` ; `api` = `crates/kesh-api/src/routes/` ; `db` =
`crates/kesh-db/src/repositories/` ; `mm` = `crates/kesh-reconciliation/src/` ; `fe` =
`frontend/src/lib/features/` ; `ftl` = `crates/kesh-i18n/locales/fr-CH/messages.ftl`.
« (marqueur R…) » rappelle un marqueur que le chapitre porte déjà et qui se garde.

Preuve : ligne lue au code. « présentation » signale une règle de présentation ou de conseil
sans comportement propre du logiciel.

## Bloc A — Propositions et correspondance (R3500–R3549)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3500 | La réconciliation passe en comptabilité les transactions d'un compte bancaire, importées ou saisies ; soit elle écrit, soit elle rattache à une écriture déjà passée, sans rien écrire. | R:4 | `api/reconciliation.rs:2251,6190` ; `db/reconciliation_link.rs:441` | garder |
| R3501 | La page liste les transactions en attente du compte choisi, les 100 plus récentes d'abord. | R:113 | `api/reconciliation.rs:82,1441` | garder |
| R3502 | « Afficher aussi les plus anciennes » porte la liste à 500 ; le rechargement vide la sélection ; au-delà de 500, les plus anciennes paraissent quand les premières sont traitées. | R:125 | `api/reconciliation.rs:88` ; `fe/reconciliation/ReconciliationProposals.svelte:305,356,386` | garder |
| R3503 | Seuls l'Administrateur et le Comptable ouvrent la réconciliation ; la Consultation ne voit pas l'entrée et l'adresse la mène à la liste des relevés (nommée pour elle *Relevés bancaires*). | R:139 | `frontend/src/routes/(app)/+layout.svelte:172,269-270,288` ; `routes/(app)/reconciliation/+page.ts:16` ; `ftl:4032-4033` | corriger : nom de l'entrée des relevés pour la Consultation |
| R3504 | Un compte archivé ou un compte de prestataire ne s'ouvre pas dans cette page. | — | `api/reconciliation.rs:1441` (`archived`, `refuse_provider_account`) | ajouter, avec renvoi à `sec:comptes-paypal` |
| R3505 | Compte bancaire clos : accepter, rejeter et écrire sont refusés (« rouvrez d'abord le compte »). | — | `api/reconciliation.rs:8327,8388` ; `ftl:2001` | ajouter |
| R3506 | Deux personnes sur le même compte : « en cours de réconciliation par un autre utilisateur », réessayer. | — | `api/reconciliation.rs:104` ; `ftl` `reconciliation-errors-account-locked` | ajouter |
| R3507 | Page non chargée : renvoi à la section qui le décrit. (marqueur R1746) | R:123 | présentation (renvoi) ; `fe/reconciliation/ReconciliationProposals.svelte:907-921` | garder |
| R3508 | Une seule candidate par ligne, la première ; *Accepter* accepte ce que l'écran montre. | R:116 | `api/reconciliation.rs:427` (`order_candidates`) | garder |
| R3509 | Une entrée d'argent ne règle que des factures clients, une sortie que des factures fournisseurs ; transactions en CHF, de montant non nul. | R:12 | `api/reconciliation.rs:1441` (`TxDocuments`) ; `ftl:2023,2034,2035` | garder |
| R3510 | Une carte de crédit ne règle aucune facture client. | R:12 | `api/reconciliation.rs:1441` (`carte`) ; `ftl:2002` | garder |
| R3511 | Facture client candidate : validée, non payée, comptabilisée. | R:12 | `db/reconciliation.rs:796-798` | garder |
| R3512 | Fenêtre client : paiement au plus tard 30 jours après la plus tardive de la date, de l'échéance et du dernier rappel non annulé ; au plus tôt 1 jour avant la date de la facture. La date du paiement est la date de valeur, à défaut de comptabilisation. | R:12 | `db/reconciliation.rs:135,228,295,303` | garder, sans version |
| R3513 | Montant client : reste dû exact, ou inférieur de 5 centimes au plus si la référence ou le nom désigne la facture (note nulle sinon) ; un paiement supérieur n’est proposé que s’il égale le reste dû plus les frais. | R:12 | `api/reconciliation.rs:100,1520` ; `db/reconciliation.rs:694-706` ; `crates/kesh-reconciliation/src/matching.rs:112-160,403-455` | garder : la phrase du chapitre dit vrai ; l’écrire du point de vue du paiement |
| R3514 | Reste dû plus frais de rappel non encaissés, au centime exact : candidate ; un montant entre les deux ne l’est pas (geste : tableau R3529, ligne C2). | R:12 | `db/reconciliation.rs:694-705` | corriger : ne plus envoyer à la fiche, renvoyer au tableau |
| R3515 | Paiement un peu inférieur : proposé avec « Écart à traiter » (renvoi au traitement, R3560). | R:12 | `fe/reconciliation/proposal-gap.ts:75-77` | renvoyer (dans le chapitre) |
| R3516 | Hors fenêtre (plus de 30 jours) : pas proposé ; règlement sur la fiche puis rattachement. | R:12 | `db/reconciliation.rs:570-585` | renvoyer au tableau unique « que faire » (R3529) |
| R3517 | Facture datée de plus d'un jour après le paiement : pas proposée ; le refus à l'acceptation ne se voit que si la facture a été redatée ; un rappel annulé entre-temps peut aussi la faire refuser. | R:14 | `db/reconciliation.rs:570-585` ; `ftl:2028` | garder, en une phrase ; détail en angle mort |
| R3518 | Facture fournisseur candidate : validée, non payée, total exactement égal au débit ; ni partiel ni tolérance. | R:16 | `db/reconciliation.rs:888` | garder |
| R3519 | Fenêtre fournisseur : au plus 7 jours avant la date de la facture, au plus un an après la plus tardive de la date et de l'échéance. La date de saisie ne compte pas. | R:16 | `db/reconciliation.rs:500,504,890` | garder |
| R3520 | Un brouillon n'est jamais proposé ; la facture d'un lot en cours non plus. | R:16 | `db/reconciliation.rs:888-890` ; `api/reconciliation_group.rs:1064-1083` | garder |
| R3521 | Lot en cours sur ce compte avec une facture du montant : la ligne ne propose rien et nomme facture et lot. | R:18, R:118 | `db/reconciliation.rs:938-967` ; `api/reconciliation.rs:1441` (`notice`) ; `ftl:1963` | garder le fait, écrit une fois ; le geste : tableau, ligne L1 |
| R3522 | Les gestes du lot (annuler, déclarer le débit, confirmer, libérer) et le cas d'un lot de plusieurs factures débité en une ligne. | R:18 | `lib.rs:729-734` (`crates/kesh-api/src/`) ; 77-9 R3246, R3255 | renvoyer (`sec:lot-telecharge`, `sec:paiements-fournisseurs`) ; retirer le numéro d'issue |
| R3523 | Décompte TVA proposé : déjà déposé une fois (tout décompte non brouillon, rouvert ou remplacé compris), montant confirmé non nul, non payé. L’avertissement « pas encore comptabilisé » ne paraît pas pour tous. Sens : à payer contre un débit, à recevoir contre un crédit. | R:20 | `db/vat_liabilities.rs:266-284,400-416` ; `api/reconciliation_vat.rs:107,605` | corriger : « déposé » était trop étroit |
| R3524 | Score d'un décompte : référence RF 60 %, montant exact 40 % ; sans référence ou avec un autre montant, la ligne le dit. | R:20 | `mm/vat_liability.rs:43-47,90-126` | garder |
| R3525 | Accepter passe banque ↔ compte de décompte, à la date de valeur, au montant de la transaction ; le décompte devient Payé (ou Reçu) ; l'écart reste au compte ; un second paiement est refusé. | R:20 | `api/reconciliation_vat.rs:541-605` | garder ; la suite comptable du décompte se renvoie à `sec:decompte-tva-payer` |
| R3526 | Acompte de TVA non payé : proposé de même, contre un débit ; accepté, il devient Payé ; disparu ou payé : refusé. | R:20 | `db/vat_liabilities.rs:58-64,319` | garder |
| R3527 | Note d'une facture : montant exact 50 % (reste dû au centime, ou reste dû plus frais), référence 40 %, contact 10 % (un nom contient l'autre) ; score nul : pas proposée. | R:22-28 | `mm/matching.rs:403-455,484-499` | garder en un tableau |
| R3528 | Référence d'une facture client : référence QR ; sinon numéro contenu (dans un sens ou l'autre) ou quatre premiers caractères communs (demi-score) ; la référence lue est la référence, à défaut l'identifiant de bout en bout, à défaut celui de la transaction. Référence fournisseur : égalité avec la référence de paiement ou le numéro du fournisseur, 6 caractères au moins, jamais le numéro interne. | R:16, R:24-38 | `mm/matching.rs:112-187,457-525` | garder dans le même tableau |
| R3529 | **Tableau unique « Que faire de cette ligne du relevé ? »** : toute situation, un geste ; les autres règles y renvoient sans redire de geste. Détail : section *Le tableau unique*, ci-dessous. Étiquette `sec:que-faire-ligne`. | R:12, R:52-69, R:46 | présentation (tableau composé ; preuves aux règles de chaque ligne) | ajouter |
| R3530 | Référence QR : désigne sa facture et elle seule (sauf original émis ailleurs avec la même référence) ; lue sans espaces ; reste reconnue sans QR-IBAN aujourd'hui et sur le bulletin d'un rappel. | R:32-36 | `mm/matching.rs:122-143` ; `api/reconciliation.rs:608` | garder |
| R3531 | Une référence QR d'un autre créancier ne désigne aucune facture de Kesh ; une autre installation de Kesh peut désigner la facture de même numéro ; n'importer que les relevés de ses comptes. (marqueur R1600) | R:37 | `mm/matching.rs:122-143` | garder, en deux phrases |
| R3532 | Facture émise ailleurs : reconnue par la référence d'origine (citée en entier, 6 caractères au moins), à défaut par son numéro en mot entier ; numéro avec ajout : score moindre ; vérifier. (marqueur R1928) | R:38 | `mm/matching.rs:112-128,225-250` | garder, plus court |
| R3533 | La référence classe les candidates, elle n'en crée pas. | R:39 | `mm/matching.rs:410` ; `db/reconciliation.rs:694` | garder |
| R3534 | Une référence QR d'une facture déjà payée peut laisser proposer une autre facture du même montant : vérifier. | R:40 | `api/reconciliation.rs:608` | garder |
| R3535 | À score égal : la facture échue la première ; à échéance égale, la plus ancienne ; si aucune n'est échue, la plus proche de l'échéance. La référence et le montant exact priment. | R:46-50 | `mm/matching.rs:435-441` ; `db/reconciliation.rs:421-425` | garder, raccourci ; la mention de la loi tient en une phrase |
| R3536 | Règle d'affectation proposée seulement sans facture candidate ; score affiché 100 %, conventionnel. | R:52, R:119 | `api/reconciliation.rs:1441` (`rule_masked`) | garder, écrit une fois (section des règles) |
| R3537 | La règle est écartée quand : facture candidate ; facture client dépassée de 5 centimes au plus, **ou dont le paiement couvre une partie des frais de rappel**, désignée par référence ou nom ; facture fournisseur du montant à 5 centimes près désignée ; lot en cours sur ce compte ; 200 factures fournisseur ou plus à 5 centimes près ; référence QR d’une facture (crédit). Un brouillon ne masque rien ; sur une carte de crédit, aucune facture client ne masque. Étiquette `sec:regles-masquees`. | R:52, R:311 | `api/reconciliation.rs:523-640` ; `db/reconciliation.rs:735-768,984` | corriger : ajouter les frais partiels ; un seul tableau, section des règles |
| R3538 | L’acceptation d’une règle entre-temps écartée est refusée, avec le motif ; recharger ; si le mouvement ne règle aucune facture, *Écriture manuelle*. | R:131, R:330 | `api/reconciliation.rs:640-745` ; `ftl:2039-2043` | corriger : « recharger » ne suffit pas |
| R3539 | Référence QR d'une de vos factures : aucune règle ; la ligne nomme la facture, son état et l'ouvre ; une autre facture candidate reste proposée. (marqueur R2270) | R:54 | `api/reconciliation.rs:608` ; `ftl:1964-1969` | garder ; le message d'écran nomme le titre du chapitre |
| R3540 | Avant tout geste : vérifier que ce virement n'est pas déjà saisi ; s'il l'est, rattacher ; sinon annuler ce règlement ou contre-passer l'écriture puis choisir ; un règlement en espèces ou déjà rapproché est un autre paiement. (marqueur R2271) | R:56-58 | `db/reconciliation_link.rs:152-163` | garder : lignes D1, D2 et D4 du tableau |
| R3541 | Cette facture, en partie ou en retard : règlement sur la fiche (virement, compte qui a reçu, date du paiement) puis rattachement. | R:59 | `db/reconciliation_link.rs:152-163` | garder : ligne C1 du tableau |
| R3542 | Cette facture, à un petit écart près : *Régler des factures…*. | R:60 | `db/grouped_settlements.rs:666` | garder : ligne C2 du tableau |
| R3543 | Cette facture, payée au-delà de l’écart admis (R3659), ou avant sa date : ligne C3 du tableau. | R:61 | `db/invoice_settlements_write.rs:186,283-312,334` (date, compte 2030 admis s’il est actif, imputable, en CHF ; trop-perçu refusé) ; `fe/invoices/SettleInvoiceDialog.svelte:226,389` | garder, ligne C3 du tableau |
| R3544 | Ancienne référence, facture pas encore émise, somme non facturée, double paiement ou facture annulée, reste soldé, brouillon : un geste chacun. | R:62-68 | présentation (un geste par cas) ; factures proposables : `db/reconciliation.rs:794-800` | garder : phrase en tête des reçus et lignes C3 à C5 du tableau |
| R3545 | Contre-prestations reçues : un paiement mis d'abord au 2030 déclare sa TVA à la date du règlement de la facture. (marqueur R2272) | R:69 | `db/invoice_settlements_write.rs:414-421` (TVA en attente déclarée à la date du règlement) | garder : ligne C3 du tableau, vérifié avec `sec:reglement-recu` |
| R3546 | Rien n'est rapproché ni créé sans acceptation ; ni seuil réglable ni acceptation automatique. | R:40, R:52 | `api/reconciliation.rs:2251` | garder, une seule fois en tête |
| R3547 | Client qui a payé quelques centimes en trop : *Régler des factures…* (ligne C2). Le rattachement avec un écart de 5 centimes au plus ne sert que si le règlement est déjà saisi ; l’écart se passe alors par une écriture au journal (ligne D1). | R:12 | `db/grouped_settlements.rs:666-668` ; `db/reconciliation_link.rs:160-192` | corriger : ligne C2 ; l’ancien geste laissait la banque fausse de l’écart |
| R3548 | Sur une carte de crédit : la règle n'est pas écartée par une facture client, et s'accepte. | R:12 | `api/reconciliation.rs:1441` (`carte`) | renvoyer au tableau de R3537 |

## Bloc B — Accepter, rejeter, écart, « déjà comptabilisée » (R3550–R3599)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3550 | *Accepter (N)* accepte la candidate de chaque ligne cochée ; avant d’accepter, décochez les lignes sans proposition et traitez les écarts. | R:120, R:130 | `fe/reconciliation/ReconciliationProposals.svelte:937` | corriger : dire le geste, sans liste de causes de grisage |
| R3551 | Facture client : écriture banque / débiteurs ; avec frais de rappel, une ligne au produit des frais ; reste à plus de deux décimales : ligne d'arrondi. | R:130 | `api/reconciliation.rs:3715-3900` | garder |
| R3552 | Facture fournisseur : créanciers / banque, à la date du paiement, dans l'exercice ouvert qui la couvre ; la facture passe payée et se lettre avec son achat. | R:131 | `api/reconciliation.rs:4455` | garder |
| R3553 | Règle : écriture banque ↔ compte de contrepartie. | R:131 | `api/reconciliation.rs:5273` | garder |
| R3554 | Refus : aucun compte de produit des frais désigné, montant ni reste dû ni reste dû plus frais, trop-perçu. | R:130 | `api/reconciliation.rs:3727-3780` ; `ftl:2024` | renvoyer (table des refus, R3575) |
| R3555 | Refus : arrondi sans compte, ou compte d'arrondi égal au compte débiteurs ; compte bancaire lié au compte débiteurs ou créanciers. Réglage *Administration → Facturation*, réservé à l'Administrateur. (marqueur R1209) | R:130-131 | `api/reconciliation.rs:3798` ; `ftl:2025-2027` | renvoyer (table des refus, R3575) |
| R3556 | *Rejeter* écarte la transaction sans rien écrire, avec ou sans proposition ; confirmation seulement si une ligne est signalée « déjà comptabilisée ». Ce qui peut se rejeter : R3588. | R:132 | `api/reconciliation.rs:5772` ; `fe/…/ReconciliationProposals.svelte:649` | garder |
| R3557 | La transaction rejetée reste au détail de son import, « Rejetée le … », compte comme non rapprochée et empêche la clôture du compte. | R:132 | `ftl:1230` ; `routes/(app)/bank-import/[id]/+page.svelte:230` | garder |
| R3558 | *Annuler le rejet* (détail de l'import, Comptable et Administrateur) la rend proposable ; rien n'est écrit ; inscrit au journal d'audit. **Seul endroit** où ce geste se décrit. | R:132, R:233 | `api/reconciliation.rs` (`unreject`) ; `routes/(app)/bank-import/[id]/+page.svelte:46,230` | garder, les autres sites renvoient |
| R3559 | Pendant l'enregistrement, les fenêtres ne se ferment pas ; sinon Échap ou clic à côté ferme et la saisie est perdue. | R:135 | `fe/reconciliation/TransactionSplitModal.svelte:368` ; `modal-guards.ts` | garder, une fois |
| R3560 | Ligne à écart : marque « Écart à traiter », montant payé, dû, écart ; frais de rappel entiers : pas de marque. (marqueur R1234) | R:137 | `fe/reconciliation/proposal-gap.ts:72-77` ; `ftl:2186-2187` | garder |
| R3561 | *Traiter l'écart* ouvre un panneau ; compte proposé : arrondi jusqu'au seuil ; au-delà, perte sur débiteur (client payé en moins), frais bancaires (fournisseur payé plus), aucun sinon. (marqueur R1237) | R:138 | `fe/reconciliation/group-settlement.ts:261-295` | renvoyer au **tableau unique du traitement** (R3662) ; garder ici le geste |
| R3562 | *Confirmer* retient le traitement, *Modifier* le change, *Annuler* le garde ; rien n'est enregistré avant *Accepter* ; recharger fait revenir la marque. | R:138, R:140 | `fe/reconciliation/GapTreatmentPanel.svelte:146-247` | garder ; retirer le détail des deux Échap |
| R3563 | Accepter une ligne traitée solde la facture ; pour une perte, paiement puis solde à la date du paiement, TVA corrigée ; si le solde échoue ou si le reste a changé, les échecs le disent avec un lien vers la fiche. (marqueur R1238) | R:139 | `fe/reconciliation/proposal-gap.ts:313-331` ; `fe/reconciliation/group-settlement.ts:547` | garder ; la reprise d'une étape échouée se renvoie à R3672 |
| R3564 | Ligne marquée et cochée : *Accepter* grisé ; traiter ou décocher ; chaque relecture de la liste vide la sélection. (marqueur R1239) | R:140 | `ReconciliationProposals.svelte:736` ; `ftl:2192-2193` | garder ; retirer la note sur l'API |
| R3565 | Écart au-delà de l’écart admis : non traitable ici (geste : tableau, lignes C1 ou C3, qui finissent par le rattachement). | R:141 | `proposal-gap.ts:157` ; `ftl:2197` | corriger : « depuis la fiche » seul laissait la transaction en attente |
| R3566 | Montant illisible ou frais de rappel payés en partie : non traité dans le panneau (geste : ligne C2). | R:142 | `proposal-gap.ts:73` ; `ftl:2196` | corriger : retirer « ou rejeter », qui ferait manquer un vrai paiement |
| R3567 | L'écart montré peut différer d'un centime de celui de l'écriture (cas rare). | R:142 | aucune ligne : cas d’affichage, non établi au code | retirer : angle mort de la fiche |
| R3568 | Signal « semble déjà comptabilisée » : écriture non rapprochée du même montant sur le compte de la banque, ou règlement client par virement au montant ou 5 centimes de moins. | R:144-151 | `db/reconciliation_link.rs:1322-1385` | garder |
| R3569 | Signal « autre côté d'un virement » : écriture déjà rapprochée d'une transaction de sens contraire d'un autre compte ; la rattacher. | R:152 | `db/reconciliation_link.rs:782-795,853-858` | garder |
| R3570 | Signal « réception déjà comptabilisée » (versement de prestataire) : rattacher ; *Écriture manuelle*, *Éclater*, *Régler des factures…* désactivés ; *Accepter* refuse la ligne. | R:154 | `api/reconciliation.rs:8376` ; `ftl:5960` | corriger : retirer la version ; retirer le commentaire « Epic 74 » (R:148-153) |
| R3571 | Sur une ligne signalée, les gestes d'écriture et *Rejeter* demandent confirmation ; *Rattacher* non ; une relecture de la liste referme la confirmation. | R:156 | `ReconciliationProposals.svelte:309,587-716` | garder, en un tableau des trois signaux |
| R3572 | Le signal se fonde sur le montant, sans date : un montant récurrent ou l'écriture d'ouverture le déclenchent ; autre compte du grand livre ou virement de montants différents : pas signalé ; 100 écritures au plus comptées ; compte clos : aucun signal. | R:158 | `db/reconciliation_link.rs:85,541,1382-1385` | corriger : retirer les numéros d'issue ; les cas fins en angle mort |
| R3573 | Deux comptes bancaires sur le même compte du grand livre : le signal de virement ne les distingue pas ; vérifier date et libellé. | R:152 | `db/reconciliation_link.rs:785` | garder, une phrase |
| R3574 | Ce que le refus « réception de versement » ne couvre pas : autre montant, ordre inverse. Recette sans rapport du montant exact d’un versement, refusée elle aussi : rangée de la table des refus (R3575), geste : passer son écriture au journal, puis rattacher la transaction à cette écriture. | R:160-166 | `db/reconciliation_link.rs:1199` | garder deux cas utiles (autre montant, ordre inverse) ; le reste en angle mort ; recette sans rapport refusée : une phrase |
| R3575 | **Table des refus** (`keshrefus`) : un refus par rangée, motif à l’écran, geste. Comprend période verrouillée, exercice postérieur clos, compte gelé, période de TVA déposée, opération antérieure à une transition TVA, facture réglée entre-temps, compte non imputable, compte analytique archivé, transaction supprimée, rejetée ou rapprochée entre-temps, règle modifiée ; et les rangées groupées R3581 à R3587. | R:166 | `ftl:1996-2045,5949-5952,6219-6243,7065-7074,7453-7454,7469-7487,7811-7820,7856-7857` | ajouter (le chapitre n'en cite que sept en vrac) |
| R3576 | Compte gelé à la date de la transaction : refus, avec le compte et la date. | — | `api/reconciliation.rs:880-896` ; `ftl:2013` | ajouter (table) |
| R3577 | Contre-prestations reçues : le règlement écrit aussi le transfert de TVA ; il peut être refusé (période déposée, compte gelé). | — | CHANGELOG 0.32.0 ; `api/reconciliation.rs:3060-3092` | ajouter, avec renvoi à `sec:recu-tva` |
| R3578 | Facture reprise par un changement de mode de TVA : refus de régler à une date antérieure au changement ; contre-passer d’abord l’écriture de transition de cette facture, puis enregistrer l’opération à sa vraie date. Contre-prestations reçues, TVA en attente et date d’une année au TDFN ou au taux forfaitaire : régler tout le reste dû par un compte interne de bilan, au plus tard le dernier jour de la dernière année en méthode effective ; l'argent se passe ensuite contre ce compte (`sec:recu-limites`). | — | `ftl:2017-2018,6229` | ajouter (table), renvoi au chapitre TVA |
| R3579 | Chaque ligne est traitée pour elle-même : bilan et *Échecs partiels*, désignés par date, montant, contrepartie ; vaut pour *Rejeter*. | R:164 | `api/reconciliation.rs:2251` (`failed[]`) | garder |
| R3580 | Réponse perdue : recommencer ; une transaction traitée est refusée. Ligne à perte : vérifier la fiche avant tout geste. | R:168 | `api/reconciliation.rs:2882` (`classify_batch_transaction`) | garder |
| R3581 | Refus : code TVA d’une règle ou d’une acceptation (renvoi `sec:tva-acceptation`). | — | `ftl:6219-6228,6232-6235` | ajouter, rangée de la table des refus (R3575) |
| R3582 | Refus : décompte ou acompte de TVA qui ne correspond plus, non déposé, non confirmé, sans rien à payer ni à recevoir, ou déjà payé : rien à rapprocher tel quel. | — | `ftl:7065-7074,7453-7454` | ajouter, rangée de la table des refus (R3575) |
| R3583 | Refus : compte de TVA absent, inutilisable, de mauvais type ou rôle, ou égal au compte débiteurs ou créanciers : un administrateur le désigne dans *Administration → Facturation*. | — | `ftl:6230-6231,6236-6243,7469-7487,7811-7820` | ajouter, rangée de la table des refus (R3575) |
| R3584 | Refus : aucun compte de décompte utilisable : donner le rôle « Décompte TVA » à un compte actif et imputable du plan comptable. | — | `api/reconciliation_vat.rs:622-636` ; `ftl:7021` | ajouter, rangée de la table des refus (R3575) |
| R3585 | Refus : TVA en attente incohérente : suivre le message (renvoi `sec:reglement-recu`). | — | `ftl:7469-7487,7811-7820` | ajouter, rangée de la table des refus (R3575) |
| R3586 | Refus : compte de produit des frais de rappel absent ou égal au compte débiteurs : un administrateur le désigne dans *Paramètres → Rappels débiteurs*. | — | `ftl:5949-5952` | ajouter, rangée de la table des refus (R3575) |
| R3587 | Refus : facture modifiée pendant le traitement : recommencer. | — | `ftl:7856-7857` | ajouter, rangée de la table des refus (R3575) |
| R3588 | **Ne rejetez que ce qui est déjà comptabilisé ou ne doit pas l’être : un mouvement réel rejeté manque aux livres.** Ouvre le tableau R3529. | — | `ftl:1984-1985` | ajouter (tête du tableau) |

## Bloc C — Écriture manuelle, éclatement, rattachement (R3600–R3649)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3600 | *Écriture manuelle* : une écriture entre la banque et le compte choisi ; date de valeur et compte analytique au besoin. | R:172-183 | `api/reconciliation.rs:6190` | garder |
| R3601 | Contrepartie : tout compte actif et imputable sauf celui de la banque ; la liste vide montre les vingt premiers, taper pour les autres. | R:179 | `fe/reconciliation/reconciliation-counterparties.ts` ; `api/reconciliation.rs:6285,6311` | garder |
| R3602 | Libellé facultatif ; vide : texte de la transaction (200 caractères), sinon « Rapprochement manuel ». (marqueurs R1766, R1767) | R:185-188 | `api/reconciliation.rs:6100-6135` | garder ; retirer la règle de coupe autour de « ) - » (angle mort) |
| R3603 | Libellé saisi : blancs retirés, 200 au plus, refusé et jamais coupé. (marqueur R1768) | R:190 | `api/reconciliation.rs:6100,6190` | garder |
| R3604 | Le libellé ne se modifie pas ensuite : annuler le rapprochement et repasser. (marqueur R1769) | R:192 | `db/journal_entries.rs:1858-1891` (`modification_guard`) ; `fe/journal-entries/LineAttributesDialog.svelte:164-169` | garder |
| R3605 | Écriture manuelle, éclatement et règle ne règlent aucune facture (cas des acomptes : tableau, lignes C3 et F3). (marqueur R2273) | R:194 | `api/reconciliation.rs:6190,4678,5273` | garder, une seule fois |
| R3606 | Compte *Créances clients* ou *Dettes fournisseurs* : avis sans blocage, selon le rôle du compte et le sens ; geste juste rappelé. | R:195-200 | `fe/reconciliation/CounterpartyClaimNotice.svelte:17-46` ; `fe/reconciliation/reconciliation-counterparties.ts:100-110` | garder |
| R3607 | Un compte de TVA n'avertit pas ; sans code TVA, l'écriture n'entre pas au décompte. | R:200 | `fe/reconciliation/reconciliation-counterparties.ts:105-109` (seuls débiteurs et créanciers avertissent) ; `crates/kesh-core/src/accounting/vat_concordance.rs:223,658` | corriger : retirer le numéro d'issue |
| R3608 | Virement entre deux comptes : écriture manuelle d'un côté, rattachement de l'autre ; prélèvement de carte de même. | R:202 | `db/reconciliation_link.rs:782-838` | garder : ligne E1 du tableau (le fait écrit une fois, R3625) |
| R3609 | *Éclater* : de 2 à 50 lignes, somme égale au montant ; compte, montant, description (200, refusée) et compte analytique par ligne. | R:289-298 | `api/reconciliation.rs:2251` (bornes), `4678` ; `fe/…/TransactionSplitModal.svelte:75-77,231,277` | garder |
| R3610 | Montant : chiffres, point ou virgule, apostrophe des milliers, deux décimales ; espaces avant et après ignorées, entre les chiffres refusées ; ambigu ou plus fin signalé. | R:298 | `fe/reconciliation/TransactionSplitModal.svelte:149-155` ; `fe/journal-entries/balance.ts:90,113-125` | garder |
| R3611 | Bouton grisé tant qu'une ligne est incomplète ou la somme fausse ; le message dit ce qui manque. | R:299 | `TransactionSplitModal.svelte:298,577` | garder, plus court |
| R3612 | Une seule écriture à plusieurs lignes ; montants à deux décimales avec apostrophe dans les fenêtres. | R:297, R:302 | `mm/split.rs:55-80` | garder |
| R3613 | La contrepartie n'est jamais le compte de la banque (écriture manuelle, éclatement, règle). | R:303 | `api/reconciliation.rs:6285` ; `mm/split.rs` | garder, en deux phrases |
| R3614 | Refus : compte introuvable, archivé, non imputable ou en devise ; compte bancaire sans compte comptable actif ; exercice fermé ou clos à la date. | — | `api/reconciliation.rs:6255-6320,4764-4932` | ajouter (table) |
| R3615 | *Rattacher à une écriture existante* : quand le mouvement est déjà comptabilisé (règlement de la fiche ou des échéances, paiement fournisseur, lot d'une facture confirmé, écriture saisie, paiement resté d'une facture annulée). | R:204-206 | `db/reconciliation_link.rs:152-163,689-700` | garder |
| R3616 | Toute ligne en CHF de montant non nul ; une ligne en devise d'un compte PayPal se rattache depuis sa page. | R:208 | `fe/…/ReconciliationProposals.svelte:459` | garder, renvoi |
| R3617 | Deux sections : règlements de factures clients (crédits), 50 au plus, écart croissant puis date ; écritures du même montant, 50 au plus, date la plus proche. | R:209-212 | `db/reconciliation_link.rs:85,193-194,541,699` | corriger : les règlements sont bornés à 50 aussi |
| R3618 | Rien n'est choisi d'office ; une ligne ; si la liste a changé, Kesh relit et ne rattache rien ; sans écriture pour un débit, le dialogue conseille de rejeter. | R:214 | `api/reconciliation.rs:7931-8055` ; `ftl:2105` | corriger : le conseil de rejet se renvoie au tableau unique (R3529) |
| R3619 | Règlement rattachable : virement sur le même compte bancaire, égal ou inférieur de 5 centimes au plus, non rapproché ; la date ne compte pas ; l'excédent reste au compte de la banque. | R:216 | `db/reconciliation_link.rs:160-192` ; `api/reconciliation.rs:7702` | garder |
| R3620 | Écriture rattachable : même montant au centime et au signe sur le compte du grand livre actuel ; ni contre-passée ni contre-passation ; non rapprochée ; la date ne compte pas. | R:218 | `db/reconciliation_link.rs:689-700,981-986` | garder |
| R3621 | Exception : autre côté d'un virement (autre compte bancaire, sens contraire) ; deux transactions au plus. | R:218 | `db/reconciliation_link.rs:782-838` | garder |
| R3622 | Un règlement client par virement sur ce compte figure dans la première section, non dans la seconde ; par compte interne égal à la banque, dans la seconde. | R:218 | `db/reconciliation_link.rs:983-986` | retirer : la répartition des listes n'appelle aucun geste |
| R3623 | Rattacher n'écrit ni écriture, ni règlement, ni lettrage ; inscrit au journal d'audit. | R:220 | `db/reconciliation_link.rs:441` | garder |
| R3624 | Une transaction rejetée se rattache après *Annuler le rejet*. | R:222 | `api/reconciliation.rs:7848` | renvoyer à R3558 |
| R3625 | Virement entre deux comptes : une écriture, deux rattachements ; l'autre côté est proposé à montant opposé. Une écriture de règlement n'a pas d'autre côté. | R:226 | `db/reconciliation_link.rs:782-795` | garder |
| R3626 | Écriture d'un exercice clôturé : se rattache ; le rapprochement ne s'annule pas tant que l'exercice est clos, sauf un côté d'un virement rapproché des deux côtés. | R:105-107, R:224 | `db/reconciliation_cancel.rs:584-592` | garder, écrit une fois |
| R3627 | La fenêtre dit si l'annulation serait aujourd'hui possible ; sinon, motif et case à cocher avant de rattacher. | R:228 | `api/reconciliation.rs:8173-8191` ; `ftl:2113-2114` | garder, plus court |
| R3628 | Défaire un rattachement : *Annuler le rapprochement*, qui défait aussi l'écriture ou le paiement. | R:227 | `db/reconciliation_cancel.rs:1178-1300` | renvoyer à la section d'annulation ; retirer le numéro d'issue |
| R3629 | Ce qui ne se rattache pas : plus de 5 centimes au-delà du règlement ; autre compte bancaire ou ancien compte du grand livre ; plusieurs factures réglées séparément ; lot de plusieurs factures en une ligne ; troisième transaction. Facture fournisseur à plus de deux décimales : renvoi `sec:facture-fournisseur-sous-centime`. | R:230-238 | `db/reconciliation_link.rs:160-192,830-838` ; `ftl` `reconciliation-errors-settlement-not-linkable` | corriger : les faits ici, les gestes au tableau ; sans numéro d’issue ni version ; virement éclaté sur trois comptes : angle mort |
| R3630 | **Dépense ou recette déjà comptabilisée** : fondue dans le tableau R3529 (lignes D1 à D5) ; pas de second tableau. Remplace l’encadré. | R:71-108 | `db/reconciliation_link.rs:152-200,981-986` | renvoyer (tableau R3529) |
| R3631 | La réconciliation ne propose pas le débit d'une dépense déjà réglée ; elle peut proposer une règle ou une autre facture du même montant : tout accepter compterait la dépense deux fois. | R:74-86 | `db/reconciliation.rs:888` (`status = 'open'`) | garder, en tête de R3630 |
| R3632 | Restent à rejeter, parce que le mouvement est déjà aux livres : le débit unique d’un lot de plusieurs factures déjà confirmé ; un paiement passé sur l’ancien compte du grand livre de la banque, dont le solde a été repris sur le nouveau. Rejetée, la transaction empêche toujours la clôture du compte. | R:101-107 | `db/reconciliation_link.rs:160-192` ; `db/invoice_settlements.rs:249-251` ; 77-9 R3401 | corriger : ligne D5 ; les frais de rappel seuls et l’autre compte bancaire ne se rejettent pas |
| R3633 | Lot « Créé » dont la banque a débité la somme en une ligne : ne pas rejeter avant d'avoir suivi la section du lot, qui permet de solder les factures par la réconciliation. | R:18, R:103, R:287 | `db/reconciliation.rs:888-890` ; `db/reconciliation_group_candidates.rs:246-249` ; 77-9 R3246, R3255 | renvoyer (`sec:lot-telecharge`, puis `sec:reglement-groupe`) |

## Bloc D — Régler des factures (R3650–R3689)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3650 | Une transaction qui paie une ou plusieurs factures à régler, de tiers différents, d'une seule famille ; crédit : clients ; débit : fournisseurs validées. | R:240-243 | `db/grouped_settlements.rs:788-850` | garder |
| R3651 | Ligne en CHF de montant non nul ; rôles Comptable et Administrateur. | R:245, R:283 | `ReconciliationProposals.svelte:486` ; `db/grouped_settlements.rs:817-823` | garder |
| R3652 | Recherche par nom ou numéro ; préremplie, rien de choisi ; aucune facture datée de plus d’un jour (clients) ou 7 jours (fournisseurs) après la transaction n’est montrée ; « précisez » seulement quand Kesh dit que d’autres correspondent. | R:248 | `db/reconciliation_group_candidates.rs:224-251` ; `db/reconciliation.rs:530-542` ; `api/reconciliation_group.rs:983-991` ; `db/reconciliation_group_candidates.rs:224,248` (filtre ferme) ; `ftl:2141` | corriger : les bornes de date ; retirer la règle des mots et des signes (angle mort) |
| R3653 | Débit retenu par un lot en cours : liste vide, le lot est nommé. | R:248 | `db/reconciliation_group_candidates.rs:246-249` ; `api/reconciliation_group.rs:1064-1083` | garder, renvoi à la section du lot |
| R3654 | Ajouter et retirer ; 50 factures au plus. (marqueur R1221 sur le pied) | R:249-252 | `db/grouped_settlements.rs:50,640` | garder |
| R3655 | Pied : montant du relevé, total imputé, écart ; bouton grisé : la phrase dit pourquoi. | R:251-253 | `fe/reconciliation/GroupSettlementModal.svelte:1164,1168,1207,354-395` | garder |
| R3656 | Une écriture, un règlement par facture, chacune lettrée. | R:256 | `db/grouped_settlements.rs:744-1100,1522` | garder |
| R3657 | Écart dans les deux sens ; noms affichés selon la famille. | R:258-262 | `db/grouped_settlements.rs:491-510` | garder |
| R3658 | Compte de l'écart : actif, imputable, en CHF, ni la banque ni le compte débiteurs ou créanciers d'une facture du règlement. | R:263 | `db/grouped_settlements.rs:527-540,1452-1475` | garder |
| R3659 | Écart borné par le plafond de la société, 5.00 par défaut, réglé par un administrateur. | R:263 | `db/grouped_settlements.rs:502` ; `db/company_invoice_settings.rs:65-79` | garder, renvoi au manuel d'administration (`sec:ecart-admis-reglement-groupe`) |
| R3660 | Facture seule : au moins un centime d'écart dans le plafond, ou des frais de rappel qui l'absorbent ; sinon refusée (« acceptez-la dans les propositions »). (marqueurs R1226, R1220) | R:263-265 | `db/grouped_settlements.rs:666-668` ; `ftl:2200` | corriger : une phrase ; retirer les variantes propres à l'API |
| R3661 | La facture est soldée ; un règlement partiel se fait sur la fiche. (marqueur R1222) | R:265 | `db/grouped_settlements.rs:744` | garder |
| R3662 | **Tableau unique du traitement proposé** (commun au panneau d'écart) : jusqu'au seuil (0.05 par défaut, 0 à 1 CHF) : arrondi, sans correction de TVA ; au-delà : client seul payé en moins : perte sur débiteur ; plusieurs clients payés en moins, client payé en plus, fournisseur payé moins : aucun compte ; fournisseur payé plus : frais bancaires. (marqueurs R1224, R1223) | R:268-271, R:138 | `fe/reconciliation/group-settlement.ts:261-295` | garder, une seule fois |
| R3663 | Compte proposé, jamais imposé ; un compte n'est proposé que s'il est désigné et utilisable ; réglages illisibles : aucun. | R:268-272 | `group-settlement.ts:279-295` | garder |
| R3664 | Plusieurs factures payées en moins : Kesh ne corrige pas la TVA de l’écart ; pour une perte, correction avec la fiduciaire (après coup, une transaction ne se rapproche qu’une fois). | R:271 | `group-settlement.ts:261-270` | garder |
| R3665 | Frais de rappel avant l'écart, au produit des frais, dans l'ordre des factures ; compte non désigné : averti avant, refusé. | R:271, R:279 | `db/grouped_settlements.rs:690-698,976-977` | garder ; retirer la « règle du centime » (angle mort) |
| R3666 | Arrondi sous le centime : compte d'arrondi ; non désigné : l'enregistrement est retenu. | R:281 | `db/grouped_settlements.rs:1425-1445` | garder |
| R3667 | Trop-perçu d'un client : choisir un passif (2030 « Acomptes de clients », à créer), jamais un produit ; Kesh ne contrôle pas. (marqueur R1243) | R:273 | `db/grouped_settlements.rs:1452-1475` | garder |
| R3668 | Perte sur débiteur, facture seule : paiement, rapprochement, puis solde au compte des pertes ; la TVA suit la règle du solde du reste (`sec:solder-reste`) ; compte non désigné : bouton grisé ; bornée par le plafond. | R:275 | `fe/reconciliation/GroupSettlementModal.svelte:244-270,338-342,780-800` ; `fe/reconciliation/group-settlement.ts:427-431` ; `db/invoice_settlements_write.rs:954-973` | corriger : « TVA due corrigée » n’est vrai ni au TDFN ni en contre-prestations reçues ; retirer « un report viendra plus tard » |
| R3669 | Contre-prestations reçues : un règlement déclare la TVA en attente à la date du paiement ; un solde par escompte ou perte l’éteint sans la déclarer ; un solde par frais bancaires ou arrondi la déclare. | — | `db/grouped_settlements.rs:1012-1030` ; `db/invoice_settlements_write.rs:414-421,954-973` ; `db/supplier_invoices.rs:3347-3356` ; `crates/kesh-db/src/entities/invoice_settlement.rs:162-163` | ajouter, renvoi à `sec:recu-tva` |
| R3670 | Défaire une perte : annuler d'abord le solde sur la fiche, puis le rapprochement. | R:275 | `ftl:1204` | renvoyer à la section d'annulation (R3718) |
| R3671 | Ligne signalée « déjà comptabilisée » : confirmation d'abord. | R:283 | `ReconciliationProposals.svelte:653` | renvoyer à R3571 |
| R3672 | Étape échouée ou non confirmée : vérifier la fiche avant tout ; transaction en attente : rattacher puis solder ; transaction rapprochée ailleurs : annuler ce règlement, **ne rien solder** ; la facture redevient à payer. | R:277 | `fe/reconciliation/GroupSettlementModal.svelte:827-845` ; `fe/reconciliation/group-settlement.ts:594` | corriger : les trois issues ; retirer délais ; deux onglets : angle mort |
| R3673 | Refus à l'enregistrement : la facture non réglable est retirée et nommée ; un compte refusé se dit sous le sélecteur ; montants changés : relus, à revérifier. (marqueur R1227) | R:279 | `ftl:2126-2213` | corriger : table des refus ; retirer l'arbre des relectures (angle mort) |
| R3674 | Transaction plus à rapprocher : la fenêtre se ferme, la liste est relue. | R:284 | `db/grouped_settlements.rs:809-812` | garder |
| R3675 | Facture fournisseur réglée seule avec un écart : elle peut encore être annulée, la ligne restant rapprochée d’une écriture sans facture nommée. L’annulation est refusée, payée ou non, si un changement de mode de TVA a repris la facture ; et, en contre-prestations reçues, si le paiement a déclaré la TVA en attente (annuler d’abord le rapprochement). (marqueur R1228) | R:280 | `db/supplier_invoices.rs:3713-3797` (VAT : 3736-3756 ; transition : 3775-3795) ; `db/reconciliation_cancel.rs:300-308` ; `ftl:7479,7678` | corriger : dire le refus en contre-prestations reçues |
| R3676 | Défaire : en entier, jamais une facture seule ; messages au pluriel même pour une (cas rare). (marqueur R1225) | R:283 | `db/grouped_settlements.rs:2063-2110,2204` | renvoyer à la section d'annulation ; retirer la remarque sur le pluriel |
| R3677 | La banque et l'écart ne portent aucun compte analytique ; changer celui d'une facture réglée en groupe est refusé. | R:285 | `db/project_reassignment.rs:821` ; `ftl:5109` ; `db/grouped_settlements.rs:1055,1502,1540` | corriger : une phrase et renvoi |
| R3678 | Un règlement déjà enregistré ne s'ajoute pas ; transactions en CHF seulement. | R:285 | `db/grouped_settlements.rs:823-846` | garder |
| R3679 | Un lot de paiement n'est pas un règlement groupé : seules les factures validées hors de tout lot se règlent ici. | R:287 | `db/reconciliation_group_candidates.rs:246-249` ; `api/reconciliation_group.rs:1064-1083` | renvoyer à la section du lot ; aucune consigne propre |

## Bloc E — Règles d'affectation et annulation (R3690–R3739)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3690 | *Administration → Règles d'affectation* ; une règle propose, elle n'écrit jamais d'elle-même. | R:305-309 | `routes/(app)/+layout.svelte` ; `api/reconciliation.rs:1441` | garder |
| R3691 | La Consultation lit la liste sans aucun bouton. (marqueur R1753) | R:309 | `fe/reconciliation/rules/RulesList.svelte:164,203` | garder |
| R3692 | Libellé 120, valeur 255, type chez le prestataire 64, e-mail 254 ; plus long : refusé, jamais coupé. | R:318, R:322 | `api/reconciliation_rules.rs:57-67` | corriger : écrit deux fois |
| R3693 | Quatre types : contrepartie contient, exacte, référence contient, IBAN exact ; comparaison sans casse ; IBAN enregistré sans espaces, en majuscules. Le type ne se modifie plus. | R:319 | `mm/rules.rs:107-131` ; `api/reconciliation_rules.rs:365-369` | garder ; retirer la note de version sur les noms tronqués (marqueur R1983 : vers l'annexe ou retiré) |
| R3694 | Filtres facultatifs (type chez le prestataire, e-mail, sens *Entrées et sorties / Entrées / Sorties*), tous à satisfaire ; un filtre de type ou d'e-mail ne vaut que pour les transactions d'un prestataire. | R:319 | `mm/rules.rs:70-88` ; `ftl:2444-2487` | corriger : ajouter les deux précisions |
| R3695 | Deux règles actives de même type et valeur : refusées, même avec des filtres différents. | R:319 | `api/reconciliation_rules.rs:322-331` | garder |
| R3696 | Compte de contrepartie : existant, actif et imputable ; « de charge ou de produit » est un conseil, le code ne contrôle pas la classe. | R:320 | `api/reconciliation_rules.rs:294-316` | corriger |
| R3697 | Priorité de 1 à 1000, le plus petit l'emporte, 100 par défaut à l'API ; vide refusée à l'écran. (marqueur R1885) | R:323 | `api/reconciliation_rules.rs:59-61` ; `fe/…/RuleFormModal.svelte:331-332` | garder |
| R3698 | Compte analytique par défaut facultatif ; refusé s'il est archivé. | R:324 | `api/reconciliation_rules.rs:343-345` ; `RuleFormModal.svelte:379` | garder |
| R3699 | Une règle ne vaut que pour les transactions en CHF d'un compte bancaire (PayPal : aussi ses devises). | R:328 | `api/reconciliation.rs:1441` (`tx.currency == "CHF"`) | garder |
| R3700 | Compte de contrepartie en devise : non proposé sur un compte bancaire ordinaire ; règle en CHF : toute transaction, y compris chez un prestataire. | R:311 | `api/reconciliation.rs:1441` (`currency.is_none()`), `5363-5370` | corriger : une phrase |
| R3701 | La première règle active par priorité, puis ancienneté ; colonne *Appliquée*. | R:328 | `db/reconciliation_rules.rs:86-87` ; `RulesList.svelte:159` | garder |
| R3702 | Règle contre facture : voir le tableau de R3537 ; dépense déjà réglée : voir le tableau R3529. | R:328 | `api/reconciliation.rs:523-640` | renvoyer |
| R3703 | Code TVA de la règle montré avant l'acceptation, modifiable ; ce qui est écrit est ce qui est affiché. | R:330-332 | `api/reconciliation.rs:1441` (`remplir_vat_candidats`) | garder, renvoi à `sec:tva-acceptation` |
| R3704 | Compte de contrepartie et grand livre en lien, depuis la proposition et la liste. | R:328 | `fe/reconciliation/rules/RulesList.svelte:189` ; `fe/reconciliation/ReconciliationProposals.svelte:1154` | garder, une phrase |
| R3705 | *Désactiver* et *Archiver* donnent le même état « Archivée » ; *Réactiver* remet en service ; les écritures passées restent. | R:336 | `RulesList.svelte:201-223` | garder |
| R3706 | Compte archivé ou non imputable : la règle n'est plus proposée mais s'affiche « Active » ; la désactiver empêche de la réactiver sans changer de compte. | R:338 | `api/reconciliation.rs:1441` (`active_account_ids`) | garder, plus court |
| R3710 | Annuler : depuis le détail de l'import (Comptable, Administrateur), et depuis la fiche d'une facture client pour son règlement ; pas depuis la fiche d'une facture fournisseur. | R:340-355 | `api/reconciliation.rs` (`post_cancel_reconciliation`) ; `routes/(app)/invoices/[id]/+page.svelte:2464-2474` | corriger : le nom de l'entrée de menu selon le rôle ; dire le geste, pas quand le bouton paraît |
| R3711 | Kesh dit avant de confirmer ce qui va se passer ; écriture inverse à la date et dans l'exercice de l'écriture annulée. | R:357-362 | `db/reconciliation_cancel.rs:808-827,1257` | garder, sans version |
| R3712 | Effet par nature, en **un tableau** : facture client (règlement retiré), fournisseur (paiement retiré), décompte, acompte, écriture saisie (contre-passée) ; la transaction redevient à rapprocher. | R:363-378 | `db/reconciliation_cancel.rs:1237-1320` ; `ftl:1214-1216,7075-7076` | garder ; retirer « aucun geste ne défait le seul lien » (R3716) |
| R3713 | L’inverse change les soldes de la période ; en convenues les règlements ne portent pas de TVA ; en reçues le règlement et son annulation changent le décompte ; la régularisation d’un changement de mode de TVA est contre-passée avec le règlement, et Kesh l’affiche (renvoi au chapitre TVA) ; une écriture propre ne change le décompte que si elle porte des codes TVA. | R:380-392 | `ftl:1217` ; `db/invoice_settlements_write.rs:414-421,954-973,2274` ; `db/grouped_settlements.rs:1012-1030,2299-2304` ; `db/supplier_invoices.rs:3347-3356,4311` | corriger : un tableau par mode, sans phrase générale |
| R3714 | Réévaluation de fin d'exercice déjà passée : la rejouer. | R:392 | `db/fx_revaluation.rs:12-16` (l’écart se calcule sur les soldes cumulés au moment de la réévaluation) | garder, une phrase |
| R3715 | Règlement groupé : en entier ; la confirmation liste les factures, l'écart, son compte, les frais de rappel. | R:394-403 | `ftl:2214-2217,5957-5958` | garder ; retirer le détail du grand livre |
| R3716 | Un côté d'un virement rapproché des deux côtés : seul le lien est retiré, sans écriture, même exercice clos ou période verrouillée ; compte bancaire clos : refusé ; le dernier côté suit le cas ordinaire. | R:405-417 | `db/reconciliation_cancel.rs:584-592,1124,1145` | garder, sans version ; retirer la concurrence « au même instant » (angle mort) |
| R3717 | Ce rapprochement a changé entre-temps : rien n'est annulé, relire et confirmer. | R:421 | `db/reconciliation_cancel.rs:1154-1157` ; `ftl:1225` | garder |
| R3718 | **Table unique des refus d’annulation** : créditée ; reste soldé ; exercice clôturé ; un exercice plus récent clôturé (rouvrir en commençant par le plus récent ; l’écran ne l’annonce qu’au clic) ; lettrage figé ; période TVA déposée ; période verrouillée ; compte archivé ; compte gelé ; écriture rapprochée d’une autre transaction ; compte bancaire clos. | R:423-470 | `ftl:1202-1208,1210` ; `fe/reconciliation/reconciliation-cancel.ts:40-112` ; `db/reconciliation_cancel.rs:1120` ; `db/journal_entries.rs:883` ; `db/settlement_cancellation.rs:76-90` | corriger : ajouter reste soldé, autre transaction, compte clos, compte gelé ; retirer « aucun exercice ouvert » (inatteignable, `reconciliation-cancel.ts:114`) et les versions |
| R3719 | Lettrage figé : la marche (reculer le verrou, rouvrir les exercices « en commençant par le plus récent »). | R:446-455 | `ftl:1206` | garder, une fois ; garder l'expression exacte |
| R3720 | Exercice clôturé : rouvrir « en commençant par le plus récent » ; c'est l'exercice du paiement qui compte. | R:441-445 | `ftl:1205` | garder ; l'expression est comptée par une garde |
| R3721 | Compte gelé à la date de l’écriture : la confirmation de l’annulation est refusée, et le message nomme le compte et la date du gel. | — | `db/journal_entries.rs:883,5359` (la contre-passation passe par la garde du gel) ; `ftl:613-614` | ajouter |
| R3722 | Un exercice rouvert est ouvert comme un autre ; l’exercice du jour n’intervient pas. | R:471-473 | `db/journal_entries.rs:4533-4565` ; `db/settlement_cancellation.rs:225-265` ; `fe/reconciliation/reconciliation-cancel.ts:114` | corriger : une phrase ; aucun message « aucun exercice ouvert » |
| R3723 | Le journal d'audit nomme « Rapprochement annulé ». | R:418 | `db/reconciliation_cancel.rs:1391-1447` | corriger : retirer les noms de champs techniques |

## Bloc F — Lettrage et postes ouverts (R3740–R3789)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3740 | Un lettrage groupe des lignes d'un même compte qui se soldent exactement ; 2 à 200 lignes ; une ligne dans un groupe au plus ; code en lettres. | L:11-16 | `crates/kesh-core/src/lettering.rs:31,57` ; `ftl:66-73` | garder |
| R3741 | Se lettrent les comptes d'actif et de passif qu'aucun compte bancaire ne désigne, archivé ou non ; ni charges, ni produits, ni banques. | L:18-20 | `db/letterings.rs:356-366` | garder |
| R3742 | Trois origines : pièce, contre-passation, main. | L:24-38 | `db/letterings.rs:1405-1520` ; `ftl` `open-items-origin-*` | garder |
| R3743 | La pièce se lettre d'office quand la facture client est soldée ou la facture fournisseur payée ; partiel : rien. Pas de lettrage d'office si tout est en période close ou le compte non lettrable. | L:26-30 | `db/letterings.rs:1850-1889` | garder |
| R3744 | Contre-passer lettre chaque ligne encore ouverte d'un compte lettrable avec sa ligne miroir. | L:31-33 | `db/journal_entries.rs:5450-5470` | garder |
| R3745 | *Mensuel → Postes ouverts* ; comptes lettrables, archivés signalés ; date, aujourd'hui par défaut ; l'adresse garde compte, date et groupe ; lien vers le grand livre. | L:43-48 | `fe/open-items/OpenItemsScreen.svelte:129,415-420` ; `api/services/postes_ouverts.rs:61-70` | garder |
| R3746 | Champ *Code* et *Ouvrir le groupe*. | — | `OpenItemsScreen.svelte:436-445` | ajouter |
| R3747 | 50 lignes par page, *Précédent/Suivant*. | — | `fe/open-items/open-items.api.ts:16` | ajouter |
| R3748 | Chaque ligne : date, écriture (lien, surlignée), journal, libellé, pièce, débit ou crédit, motif ; les pièces comprennent le **décompte TVA**. | L:54-61 | `fe/open-items/DocumentCell.svelte` ; `ftl:7097` | corriger : ajouter le décompte TVA ; la transaction bancaire n'a pas de lien |
| R3749 | Retour du navigateur : même compte et date, première page, sans les lignes cochées. | L:56-58 | `OpenItemsScreen.svelte:143-157` | retirer : comportement de navigateur, angle mort |
| R3750 | Motif à la date choisie : non lettrée, ou lettrée après cette date (code et jour). | L:64-65 | `db/letterings/open_items.rs:160-205` | garder |
| R3751 | État de la **facture client**, au jour d’aujourd’hui : non réglée, partiellement, payée sans écriture, soldée sans lettrage posé ; aucun geste ici. | L:66-71 | `db/letterings/open_items.rs:160-205` ; `ftl:4634-4650` | corriger : sans versions ; dire le message de l'écran en le citant tel quel (il nomme une version) |
| R3752 | Total des postes ouverts égal au solde du compte à la date ; valeurs absolues avec sens. | L:75-82 | `db/letterings/open_items.rs:359-366` ; `fe/open-items/OpenItemsTable.svelte:44,221-228` ; `fe/open-items/open-items-labels.ts:223-233` | garder |
| R3753 | Une date passée se calcule sur le lettrage d'aujourd'hui ; stable en période close tant que rien n'est déverrouillé, rouvert ou restauré ; tirer la liste après clôture. | L:84-92 | `db/letterings.rs:607-614` | garder, encadré plus court |
| R3754 | Lettrer : au moins deux lignes, 200 au plus, somme nulle, une au moins en période ouverte ; le bouton dit ce qui manque. | L:96-99 | `db/letterings.rs:1203-1335` ; `ftl:4645-4648` | garder, avec la table des refus (R3766) |
| R3755 | La sélection survit au changement de page ; elle se vide si le compte ou la date changent ; *Vider la sélection* ; lignes hors page comptées. | L:99 | `OpenItemsScreen.svelte:520-525` ; `ftl:4625` | corriger |
| R3756 | Pas de case : ligne déjà lettrée ou ligne d'une pièce (facture, avoir, fournisseur, règlement) ; ligne seulement rapprochée ou d'un décompte : case. | L:100-104 | `api/journal_entries.rs:3633-3657` ; `db/letterings/open_items.rs:445` | garder |
| R3757 | Ligne changée entre-temps : refus, liste rechargée, rien lettré. | L:104-106 | `fe/open-items/OpenItemsScreen.svelte:322-350` | garder |
| R3758 | Propositions : paires du même montant exact, au moins une en période ouverte, contre-passations puis dates proches ; calculées aujourd'hui ; jamais posées d'office. | L:110-118 | `crates/kesh-core/src/lettering/proposals.rs:73` | garder |
| R3759 | 100 paires affichées ; les autres après lettrage ; au-delà de 2000 lignes à lettrer, aucune proposition et un message. | L:118-119 | `proposals.rs:41` ; `api/letterings.rs:294` ; `ftl:68,4634` | corriger : dire les deux bornes |
| R3760 | Après délettrage d'une contre-passation d'un règlement annulé, les lignes reviennent sans pièce et sont proposées en tête. | L:121-123 | `proposals.rs:73` | retirer : cas rare sans effet, angle mort |
| R3761 | Un groupe s'ouvre par son code partout ; la vue montre compte, grand livre, origine, lignes, pièces ; bouton vers les postes du compte. | L:127-135 | `fe/open-items/LetteringGroupPanel.svelte:58-161` | garder, raccourci |
| R3762 | *Délettrer* rouvre toutes les lignes ; refusé dans **quatre** cas : groupe d'une pièce ; une ligne d'une pièce ; toutes les lignes en période close ; une écriture touche un compte gelé complètement. | L:136-150 | `db/letterings.rs:1405-1520` ; `ftl:75-77` | corriger : quatre cas, table |
| R3763 | Le groupe d'une pièce se défait par les gestes de la pièce. | L:142-145 | `db/letterings.rs:1405` | renvoyer aux trois sections citées |
| R3764 | Lettrer et délettrer exigent une ligne en période ouverte (exercice ouvert, aucun postérieur clos, après le verrou). | L:154-158 | `db/letterings.rs:607-614` | garder, une fois |
| R3765 | Gel complet d'un compte : lettrage refusé ; le gel des montants ne l'empêche pas. | — | `db/letterings.rs:1251-1261` ; `ftl:267` | ajouter |
| R3766 | **Table des refus de lettrage** : moins de deux, plus de 200, comptes différents, compte non lettrable, ligne de pièce, déjà lettrée, écart, tout en période close, compte gelé, changé entre-temps. | — | `db/letterings.rs:1203-1335` ; `ftl:66-78` | ajouter |
| R3767 | Pas de lettrage partiel ni de tolérance. Entre des lignes sans pièce : écriture d’ajustement, puis lettrer. Reste d’une facture client : solder le reste. Écart d’une facture fournisseur : il se traite au paiement (tableau, lignes F2 et F3) ; sa ligne ne se lettre pas à la main. | L:166-173 | `db/letterings.rs:1286-1288` ; `db/journal_entries.rs:3640-3656` | corriger : « écriture puis lettrer » est impossible pour une pièce |
| R3768 | Contre-prestations reçues : solder le reste d’une facture touche la TVA en attente (escompte et perte l’éteignent ; frais bancaires et arrondi la déclarent). | — | `db/invoice_settlements_write.rs:954-973` | ajouter, renvoi à `sec:solder-reste` |
| R3769 | Facture payée par une écriture saisie à la main : elle ne se lettre pas avec elle. Supprimer ou contre-passer cette écriture (`sec:modifier-ecriture`), enregistrer le paiement sur la facture, puis rattacher la transaction s’il y en a une ; écriture rapprochée : annuler d’abord le rapprochement (`sec:annuler-rapprochement`). | L:174-177 | `db/letterings.rs:812-825` (ligne appartenant à une pièce : lettrage manuel refusé) | corriger : un seul geste, sans double comptabilisation |
| R3770 | Le code n'est pas dans les CSV et PDF du grand livre ; l'export global le porte. | L:178-181 | `crates/kesh-report/src/general_ledger.rs:254-257` ; `crates/kesh-api/src/exports/csv_tables.rs:441-442` ; `exports/global.rs:490` | garder, sans noms de colonnes |
| R3771 | Écriture lettrée : montants, date, comptes figés, non supprimable ; code TVA, comptes analytiques et libellé par *Modifier les attributs* ; délettrer pour modifier. | L:182-190 | `api/journal_entries.rs:3633-3657` | renvoyer à `sec:modifier-ecriture` (une phrase ici) |
| R3772 | Les comptes bancaires se rapprochent dans la réconciliation, qui lettre la facture d'office. | L:195-197 | `db/letterings.rs:363` | garder |
| R3773 | Tous les rôles lisent ; la Consultation ne lettre ni ne délettre et ne voit pas les motifs d'empêchement ; chaque geste est journalisé. | L:199-202, L:136 | `OpenItemsScreen.svelte:107` ; `LetteringGroupPanel.svelte:143` | corriger : « la vue dit pourquoi » vaut pour Comptable et Administrateur |

## Le tableau unique « Que faire de cette ligne du relevé ? » (R3529)

> **2026-12-29 : remplacé par « Quel geste pour quel paiement »** (`fix-2348`), dont chaque ligne a été jouée ; l'étiquette `sec:que-faire-ligne` reste. Les repères ont suivi leur règle : R3540 ligne 1, R2271 ligne 3, R3541 ligne 9, R3542 ligne 10, R3543 ligne 12, R2272 ligne 13, R3608 ligne 26 ; R3529, R3544, R3545, R3547, R3588, R3631 et R3632 autour des tableaux. Gestes changés : D3, D5 (ancien compte), L1. Repères neufs : R2720 à R2757 ; R2752 est le lot jamais déposé (L1). R3769 (lettrage) renvoie à la ligne 2, qui dit *Supprimer* ou *Annuler le rapprochement* ; la ligne 6 dit *Modifier*. Le tableau ci-dessous est l'état d'avant.

Il porte seul les gestes d'une ligne du relevé ; les règles des blocs y renvoient. Étiquette
`sec:que-faire-ligne`. En tête, quatre phrases :

1. R3588 : **ne rejetez que ce qui est déjà comptabilisé ou ne doit pas l'être : un mouvement
   réel rejeté manque aux livres.**
2. R3631 : pour un mouvement déjà aux livres, ni *Accepter*, ni *Écriture manuelle*, ni
   *Éclater*, ni *Régler des factures…*.
3. Une somme qui porte de la TVA et ne règle aucune facture se passe au journal avec son code,
   puis se rattache ; **sauf un acompte** (C3, F3, second paiement de F4).
4. Rechargez la liste après toute correction. Pour un mouvement qui n'est pas encore aux livres,
   si Kesh propose la bonne facture ou le bon décompte
   de TVA, acceptez-le ; le tableau sert aux autres lignes.

On lit le tableau dans l'ordre des groupes. Au chapitre, les règles qui parlent d'un geste sur
une ligne (R3516, R3540 à R3547, R3569, R3570, R3605, R3606, R3608, R3629) ne l'écrivent pas
hors du tableau : leur ligne aux blocs garde le fait et la preuve.

| Ligne | Situation | Geste unique | Renvoi | Marqueurs |
|---|---|---|---|---|
| | **Entre vos comptes** | | | |
| E1 | Virement entre deux comptes dont vous importez les relevés, prélèvement d'une carte de crédit compris, pas encore saisi | *Écriture manuelle* d'un côté, puis rattacher l'autre à la même écriture | `sec:ecriture-manuelle` | R3608 |
| | **Déjà saisi dans Kesh, ou signalé « déjà comptabilisé »** | | | |
| D1 | Une écriture ou un règlement fait pour ce mouvement est proposé au rattachement (vérifiez date et libellé), **sauf une écriture saisie à la main pour une facture encore ouverte dans Kesh** (D3) | *Rattacher à une écriture existante* ; un écart de quelques centimes sur un règlement se passe ensuite au journal, banque contre différences d'arrondi | `sec:rattacher-reglement` | R3540, R3547 |
| D2 | Un règlement à refaire : autre montant que le relevé (hors des 5 centimes de moins), factures d'un seul virement réglées une à une, ou saisi par erreur sur un autre compte bancaire, en espèces ou sur un autre compte | L'annuler, puis reprendre aussitôt le tableau : la facture est de nouveau à payer | `sec:annuler-reglement`, et `sec:annuler-reglement-fournisseur` après la 77-9 | |
| D3 | Une écriture saisie à la main d'un autre montant que le relevé, sur un autre compte bancaire, ou qui paie une facture encore ouverte | La corriger, puis la rattacher. Si elle paie une facture encore ouverte : la supprimer ou la contre-passer, puis reprendre aussitôt le tableau | `sec:modifier-ecriture` | |
| D4 | Un règlement **réellement** distinct (espèces reçues, autre transaction), ou une écriture déjà rapprochée d'une autre transaction | C'est un autre mouvement : ne pas l'annuler, reprendre le tableau pour celui-ci (si le rattachement est faux, annuler le rapprochement) | `sec:annuler-rapprochement` | |
| D5 | Aux livres, sans rien à rattacher : débit unique d'un lot **confirmé** ; paiement sur l'ancien compte du grand livre, dont le solde a été repris sur le nouveau | *Rejeter* (la transaction empêchera la clôture du compte) | `sec:lot-telecharge` | R3632 |
| | **Lot en cours** (seulement si la ligne n'est pas signalée « déjà comptabilisée ») | | | |
| L1 | Le débit est le paiement du lot (l'écran ne cite que l'annulation, qui ne convient qu'au débit unique de plusieurs factures) | Suivre la section du lot | `sec:lot-telecharge`, puis `sec:lot-que-faire` après la 77-9 | R3633 |
| L2 | Le débit n'est pas celui du lot et paie une facture, saisie ou à saisir | La saisir et la valider au besoin, enregistrer le paiement sur sa fiche, puis rattacher (sans facture : F4) | `sec:regler-facture-fournisseur` | |
| | **Argent reçu.** Une ancienne référence (ordre permanent) : suivez la ligne de la facture réellement payée, et faites corriger la référence. | | | |
| C1 | Facture payée en partie, ou trop tard pour être proposée | *Enregistrer un règlement* sur la fiche (virement, compte qui a reçu, date du paiement), puis rattacher ; si le reste ne sera pas payé, *Solder le reste* | `sec:reglement-client`, `sec:solder-reste` | R3541 |
| C2 | Facture non proposée à un petit écart près, quelques centimes en trop, reste dû et une partie des frais de rappel, ou plusieurs factures d'un seul virement | *Régler des factures…* (les frais passent avant l'écart) | `sec:reglement-groupe` | R3542 |
| C3 | Paiement dépassant le dû au-delà de l'écart admis, ou avant la date de la facture, paiement d'une facture à venir (ni émise ni en brouillon), double paiement, facture annulée | *Écriture manuelle* de tout le paiement vers **2030 « Acomptes de clients »** (à créer s'il manque) ; s'il y a une facture à régler, la régler par ce compte, à la date du paiement ou à celle de la facture si elle est postérieure, au plus ce qui est dû ; le surplus est dû au client. En contre-prestations reçues, la TVA se déclare à la date de ce règlement | `sec:reglement-client` | R3543, R3545 |
| C4 | Facture en brouillon, ou au reste soldé sans paiement | La valider, ou *Annuler le solde*, puis suivre la ligne qui convient | `sec:annuler-reglement` | R3544 |
| C5 | Somme sans facture : seuls frais de rappel d'une facture soldée, somme que vous ne facturez pas et qui n'est pas un remboursement (C6) | *Écriture manuelle* vers le compte qui convient : produit pour un revenu (celui des frais de rappel pour ces frais), dette pour un prêt ou un dépôt reçu, compte privé ou capital pour un apport, caisse ou compte d'origine pour de l'argent déjà dans vos comptes | `sec:frais-de-rappel` | |
| C6 | Remboursement, reçu **ou versé** | *Écriture manuelle* vers le compte où la somme à rendre a été mise (2030, acomptes versés, créanciers si la facture payée a été annulée, ou compte de charge ou de produit d'origine) | `sec:ecriture-manuelle` | |
| | **Argent payé** | | | |
| F1 | Facture pas encore saisie ou en brouillon, ou hors des dates de la proposition, **et du même montant que le débit** (sinon, la saisir, la valider, puis F2 ou F3) | La saisir et la valider au besoin (vérifier sa date), enregistrer le paiement sur sa fiche, puis rattacher | `sec:regler-facture-fournisseur` | |
| F2 | Montant un peu différent (dans l'écart admis), ou plusieurs factures d'un seul débit | *Régler des factures…* | `sec:reglement-groupe` | |
| F3 | Paiement partiel d'une facture, ou écart au-delà du plafond | Kesh ne règle une facture fournisseur que pour son total. Passez la somme par une *Écriture manuelle* vers un compte d'acomptes versés aux fournisseurs (actif, à créer s'il manque), ne la payez pas de nouveau en entier, et voyez la suite avec votre fiduciaire. La facture reste « à payer » : ne la cochez pas dans un lot de paiement | `sec:ecriture-manuelle` | |
| F4 | Aucune facture, saisie ou à saisir, ou second paiement d'une facture déjà payée (compte d'acomptes versés aux fournisseurs, jusqu'au remboursement) | *Écriture manuelle* (achat avec TVA : au journal, voir en tête ; remboursement versé : C6) | `sec:ecriture-manuelle` | |

Pointeurs, sans geste propre : échec d'une étape après le paiement (R3672), réponse perdue
(R3580).

Preuves propres au tableau (les autres sont aux règles des blocs) : D1, une écriture saisie à la
main reste proposée, seuls les contre-passations et les règlements clients sont écartés
(`db/reconciliation_link.rs:981-986`) ; phrase 3, *Écriture manuelle* n'a pas de code TVA
(`api/reconciliation.rs:6136-6146`) ; C3, l'écran refuse une date de règlement avant celle de la
facture (`fe/invoices/SettleInvoiceDialog.svelte:247,461`) ; F1 et F3, le paiement fournisseur
porte toujours sur le total (`db/supplier_invoices.rs:3166-3423`) et n'a pas de borne basse de
date (`routes/(app)/supplier-invoices/[id]/+page.svelte:1559`) ; F3, la facture n'a ni note ni
blocage de paiement (`crates/kesh-db/src/entities/supplier_invoice.rs:19-46`).

## Décomptes

Recomptés par le script de la section *Recompte* de la fiche, sur les tableaux ci-dessus.
Les numéros R3724 à R3739, R3589 à R3599, R3634 à R3649, R3680 à R3689 et
R3774 à R3799 restent libres. R3707 à R3709 servent depuis le 2026-12-29 à
`comptes-prestataires.tex`, hors du décompte (réunion de la v0.33.0) : montant arrondi à zéro ; compte
ordinaire déjà employé (R1476 du contributeur) ; identifiant PayPal en conflit (R1480).

## Réunion des loyers et de la 0.33.0 (0.34.0, 2026-12-29)

Hors du décompte ci-dessus. Les règles des loyers (R3300 à R3371, avec des trous) gardent leur numéro, au chapitre
« Réconciliation bancaire ». Les numéros R3500 à R3507, employés des deux côtés, sont renumérotés du
côté des loyers et des prix datés : R4722 à R4729. Les numéros libres suivants partent de R4743. R3492 est retirée (story 70-1b-4) et son numéro ne se réemploie pas.

| Règle | Contenu | Chapitre |
|---|---|---|
| R4722 à R4725 | Prix datés : quatre refus de l'historique d'un article | `carnet-d-adresses.tex` |
| R4726 | Une sauvegarde d'avant la 0.34.0 ramène un seul prix par article | `sauvegarde-et-restauration.tex` |
| R4727 à R4729 | Prix datés et type d'article dans l'export CSV | `exports-de-souverainete.tex` |
| R4730 | Prix passé, prix du jour : refus hors Administrateur connecté | `securite.tex` |
| R4731 à R4733 | Glossaire : fiche de bail, immeuble, objet | `annexes.tex` |
| R4734 | Limite : ni facture des charges, ni mois partiel | `annexes.tex` |
| R4735 | Couleurs de la pastille du score | `reconciliation-bancaire.tex` |
| R4736 | Tableau A : loyer payé en moins | `reconciliation-bancaire.tex` |
| R4737 | Tableau A : loyer payé par quelqu'un d'autre | `reconciliation-bancaire.tex` |
| R4738, R4739 | Tableau A : plusieurs loyers d'un virement, au montant exact ou en moins | `reconciliation-bancaire.tex` |
| R4740 | Loyer déjà payé, un autre mois étant ouvert | `reconciliation-bancaire.tex` |
| R4741, R4742 | Prix du jour remplacé : l'ancien montant au journal d'audit ; refus après minuit | `carnet-d-adresses.tex` |

Preuve des lignes R4736 à R4740 : `crates/kesh-api/tests/gestes_de_rapprochement_e2e.rs`, tests
`loyer_*` et `loyers_*`.
