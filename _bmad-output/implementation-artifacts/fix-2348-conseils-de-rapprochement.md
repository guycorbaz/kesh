# fix-2348 : la réconciliation ne conseille plus de geste, elle renvoie à un tableau joué

Status: review

Issues : #2348 (P1), #2349 (P2), #2350 (P2). Des textes et des tests : ni serveur, ni migration, ni API.
Branche : `story/fix-2348-conseils-de-rapprochement`. Gestes joués par `crates/kesh-api/tests/gestes_de_rapprochement_e2e.rs` (74 tests) ; textes, manuel et guide de l'API faits.

**En tant que** personne qui rapproche un relevé, **je veux** savoir quel geste règle vraiment la facture, **afin de** ne jamais laisser due, ni payer deux fois, une facture déjà payée.

## La règle

- **À l'écran** : le constat, au plus **une** mise en garde vraie dans tous les cas où le message paraît, puis le renvoi au manuel. Aucun geste, aucune écriture manuelle, aucun rejet conseillés.
- **Au manuel** : une seule section, « Quel geste pour quel paiement ». Chaque ligne a été jouée par un test. Les autres passages y renvoient.

*Motif.* Un message ne sait pas si la banque débite le lot en une ou plusieurs lignes, si un paiement a été refusé, si le montant diffère, ni si la page est celle d'un prestataire. Les passes 1 et 2 ont trouvé un conseil faux dans chaque version qui choisissait un geste.

## Les messages

**Le constat ne se réécrit pas** : c'est le début du texte actuel, coupé où la dernière colonne le dit, dans les quatre langues. S'y ajoutent les phrases ci-dessous, mot pour mot.

| | fr-CH | de-CH | en-CH | it-CH |
|---|---|---|---|---|
| **R** (renvoi) | La marche à suivre est au manuel, « Quel geste pour quel paiement ». | Das Vorgehen steht im Handbuch (auf Französisch), «Quel geste pour quel paiement». | The steps are in the manual (in French), “Quel geste pour quel paiement”. | Il procedimento è nel manuale (in francese), «Quel geste pour quel paiement». |
| **L** (lot) | Tant que la banque n'a pas exécuté ce lot, vérifiez que ce débit n'a pas déjà payé une de ses factures : elle serait payée deux fois. | Solange die Bank diesen Stapel nicht ausgeführt hat, prüfen Sie, ob diese Belastung nicht schon eine seiner Rechnungen bezahlt hat: Sie würde doppelt bezahlt. | As long as the bank has not executed this batch, check that this debit has not already paid one of its invoices: it would be paid twice. | Finché la banca non ha eseguito questo lotto, verificate che questo addebito non abbia già pagato una delle sue fatture: verrebbe pagata due volte. |
| **V** (vérifier) | Avant toute écriture, vérifiez que ce mouvement n'est pas déjà dans vos livres et qu'il ne règle aucune facture encore ouverte. | Prüfen Sie vor jeder Buchung, dass diese Bewegung noch nicht in Ihren Büchern steht und keine offene Rechnung begleicht. | Before any entry, check that this movement is not already in your books and settles no open invoice. | Prima di ogni scrittura, verificate che questo movimento non sia già nei vostri libri e non saldi alcuna fattura aperta. |

| N° | Clé (ligne fr / de, en, it) | Constat gardé | Suite |
|---|---|---|---|
| 1 | `reconciliation-labels-notice-supplier-invoice-in-batch` (1963 / 1874) | première phrase | L + R |
| 2 | `reconciliation-failed-supplier-invoice-in-batch` (2036 / 1946) | jusqu'aux deux-points | L + R |
| 3 | `reconciliation-failed-supplier-payment-hold` (2038 / 1948) | jusqu'aux deux-points | L + R |
| 4 | `reconciliation-failed-rule-masked-payment-batch` (2039 / 1949) | les deux propositions, jusqu'à « sur ce compte » | L + R |
| 5 | `reconciliation-failed-rule-masked-overpaid` (2041 / 1951) | jusqu'à « lui correspond » | R |
| 6 | `reconciliation-group-held-by-batch` (2133 / 2042) | première phrase, « peut-être le paiement » compris | L + R |
| 7 | `reconciliation-manual-claim-notice-receivable` (2084 / 1993) | les deux premières phrases (« …elle resterait due ») | R |
| 8 | `reconciliation-manual-claim-notice-payable` (2085 / 1994) | les deux premières phrases (« …elle resterait à payer ») | R |
| 9 | `reconciliation-gap-panel-window` (2196 / 2105) | jusqu'à la parenthèse fermante | R |
| 10 | `reconciliation-link-empty` (2100 / 2009) | première phrase | V + R |
| 11 | `reconciliation-link-entries-empty-debit` (2105 / 2014) | première phrase | V + R |
| 12 | `reconciliation-failed-group-too-few` (2200 / 2109) | jusqu'au point-virgule | R |

Pourquoi ces mises en garde sont vraies partout :
- **L** : un lot transmis mais pas encore exécuté peut toujours payer une seconde fois : la vérification vaut jusqu'à l'exécution, et non jusqu'à l'envoi. Tant que le lot n'est pas exécuté, ce débit ne peut pas venir de lui (tests `facture_deja_debitee_puis_mise_dans_un_lot`, `regle_refusee_par_un_lot_en_cours`).
- **V** : la fenêtre vide paraît aussi quand le mouvement est déjà aux livres (`lot_confirme_debite_en_une_ligne_n_aboutit_pas`, `paiement_enregistre_sur_le_mauvais_compte`) ou quand une facture reste à payer (`une_ecriture_seule_laisse_la_facture_a_payer`). La phrase couvre les deux. Elle vaut aussi sur la page d'un prestataire : **ni clé ni propriété neuve**.

Ajoutées depuis la passe 2 :
- la clé 8, dont le geste (« la facture vous sera proposée ») est faux dès que le montant diffère ;
- la clé 12, dont le conseil (« acceptez-la dans les propositions ») est faux si la facture n'est pas proposée (`client_montant_exact_non_propose`).

Hors des douze aussi, `payment-batches-confirm-hint` (page du lot) disait de confirmer dès le virement exécuté. Elle dit d'importer le relevé et de regarder comment la banque a débité, puis renvoie au manuel, avec son repli (`payment-batches/[id]/+page.svelte`).

Hors des douze, `supplier-invoices-pay-in-batch` (fiche d'une facture en lot) disait « Si la banque l'a exécuté, confirmez le lot » : faux si la banque débite le lot en une ligne (ligne 20). Elle renvoie maintenant au manuel, dans les quatre langues, avec son repli (`supplier-invoices/[id]/+page.svelte`).

Laissées telles quelles : `…-rule-masked`, `…-rule-masked-invoice-candidate`, `…-rule-masked-designated` et `reconciliation-link-gap-warning`. Elles ne conseillent une écriture manuelle que si aucune facture n'est en cause, ou pour le seul écart.

**Replis** (`frontend/src/lib/features/reconciliation/`) : `ReconciliationProposals.svelte:1076` (1) ; `failed-proposal-label.ts:792, 827, 840, 852, 1159` (2 à 5, 12), et le commentaire « jamais « confirmer » » (~788) à réécrire ; `GroupSettlementModal.svelte:1021` (6) ; `CounterpartyClaimNotice.svelte:46, 51` (7, 8) ; `GapTreatmentPanel.svelte:188` (9) ; `LinkSettlementModal.svelte:249, 256` (10, 11).

## Le tableau du manuel

`docs/manual/fr/chapitres/utilisateur/reconciliation-bancaire.tex`, section **« Quel geste pour quel paiement »**, `\label{sec:quel-geste}` (et `sec:que-faire-ligne`, l'étiquette du tableau du manuel réécrit, qu'elle remplace), juste avant « Accepter les propositions ». La colonne « Test » reste dans la fiche.

**Chapeau** : « Une écriture manuelle ne règle aucune facture. Avant d'en passer une, cherchez la facture. Si Kesh refuse un geste et que la ligne n'en dit rien, ne passez pas d'écriture à la place et ne payez rien : demandez à votre comptable ou à votre fiduciaire. »

**Les gestes, nommés une fois** (les boutons *Accepter*, *Rejeter*, *Écriture manuelle*, *Régler des factures…* sont sur la ligne du relevé, page *Réconciliation*) :
- « *Régler sur la fiche* : ouvrez la facture et cliquez sur *Enregistrer un règlement* (client) ou *Payer* (fournisseur). Choisissez *Virement bancaire*, le compte bancaire du relevé et la date du mouvement. »
- « *Rattacher* : sur la ligne du relevé, cliquez sur *Rattacher à une écriture existante*. »
- « *Régler par un compte* : le même geste sur la fiche, par *Espèces ou autre compte* (client) ou *Compte interne* (fournisseur), et le compte que dit le tableau. »
- « Le compte 2030 « Acomptes de clients » et le compte d'attente sont à créer s'ils manquent. Un compte d'attente, par exemple un actif « Acomptes versés aux fournisseurs », doit revenir à zéro. »
- En tête : « Lisez-le en entier, puis suivez la ligne la plus précise. » « Rechargez la liste après toute correction. »

### Déjà dans Kesh ? (à lire d'abord)

« Un règlement, un paiement ou une écriture existe-t-il déjà pour ce mouvement ? Alors n'employez ni *Accepter*, ni *Écriture manuelle*, ni *Éclater*, ni *Régler des factures…* avant d'avoir lu ce tableau. Un règlement réellement payé en espèces est un **autre** paiement. Un règlement ou une écriture déjà rapprochés d'une autre transaction aussi, sauf aux lignes 1 (virement) et 7. N'y touchez pas, et passez aux tableaux A à D. Si ce rapprochement était faux, annulez-le d'abord. »

| N° | Ce que vous trouvez dans Kesh | Ce que vous faites | Test |
|---|---|---|---|
| 1 | le règlement ou le paiement de ce mouvement, au bon montant et sur ce compte ; un virement déjà passé depuis l'autre compte ; ou une écriture juste, quand aucune facture n'est en cause | Vérifiez la date et le libellé, puis rattachez, et rien d'autre. Quelques centimes d'écart : voyez les règles. | `mouvement_deja_au_journal`, `virement_entre_deux_comptes`, `versement_d_un_prestataire` |
| 2 | une **écriture** de ce mouvement, alors que la facture est **encore à régler** (sauf vers le 2030 ou un compte d'attente : rattachez-la si elle ne l'est pas, puis finissez la ligne 13 ou 17) | *Supprimez* l'écriture. Déjà rapprochée de ce mouvement : *Annuler le rapprochement* la contre-passe à sa date, et la ligne revient. Suivez ensuite les tableaux A à C. Ne cliquez pas sur *Contre-passer* : l'inverse porterait la date du jour. Si Kesh refuse, demandez à votre comptable ou à votre fiduciaire avant tout paiement de cette facture. | `ecriture_passee_a_la_place_du_reglement`, `ecriture_passee_a_la_place_du_reglement_exercice_clos`, `ecriture_passee_a_la_place_du_reglement_supprimee`, `ecriture_non_rapprochee_exercice_clos_ne_se_supprime_pas` |
| 3 | **un seul** règlement ou paiement de ce mouvement, **saisi sur la fiche** pour un autre montant, que Kesh n'offre pas au rattachement (par un lot : ligne 21) | Annulez-le sur la fiche, puis suivez les tableaux A ou B. Si l'annulation est refusée, n'écrivez rien et demandez à votre comptable. | `fournisseur_payer_sur_la_fiche_malgre_un_ecart`, `client_paye_la_qr_d_un_rappel_remplace` |
| 4 | plusieurs factures réglées une à une **sur leurs fiches**, pour ce seul mouvement (par un lot : lignes 19 à 21) | Annulez ces règlements sur les fiches, puis *Régler des factures…* Si une annulation est refusée, refaites les règlements déjà annulés (même date, même compte), puis demandez à votre comptable ou à votre fiduciaire. | `client_factures_deja_reglees_une_a_une`, `fournisseur_factures_deja_payees_une_a_une`, `factures_reglees_une_a_une_seconde_annulation_refusee`, `factures_reglees_une_a_une_exercice_clos_n_aboutit_pas` |
| 5 | un règlement ou un paiement enregistré par erreur sur un **autre compte**, bancaire ou caisse | Annulez-le sur la fiche, réglez de nouveau sur le bon compte, puis rattachez. Si l'annulation est refusée, passez au journal une écriture entre les deux comptes, puis rattachez-la. Argent sorti : l'autre compte au débit, celui du relevé au crédit ; argent reçu : l'inverse. Datez-la du mouvement, ou du jour si cette date est refusée. | `paiement_enregistre_sur_le_mauvais_compte`, `paiement_sur_le_mauvais_compte_exercice_clos`, `paiement_saisi_en_especes_par_erreur`, `reglement_en_especes_par_erreur_annulation_refusee` |
| 6 | une **écriture saisie** par erreur **pour un autre montant**, ou sur un autre compte bancaire, quand aucune facture n'est en cause (sinon : ligne 2) | *Modifiez* l'écriture : son montant, ou le compte de la banque. Puis rattachez-la. Si Kesh le refuse pour un autre compte, passez l'écriture que dit la ligne 5. S'il le refuse pour un montant, **n'en passez pas une seconde** : demandez à votre comptable. | `ecriture_saisie_sur_le_mauvais_compte`, `ecriture_sur_le_mauvais_compte_exercice_clos`, `ecriture_fausse_modifiee_puis_rattachee`, `ecriture_fausse_qui_ne_se_modifie_plus` |
| 7 | la même transaction, importée deux fois | Vérifiez dans votre e-banking qu'il n'y a qu'un mouvement, puis *Rejeter* la seconde. S'il y en a deux, ce sont deux paiements : cherchez la facture de chacun (tableaux A à C). | `transaction_importee_deux_fois` |

### A. Un client vous a payé

| N° | Ce que montre votre relevé | Ce que vous faites | Test |
|---|---|---|---|
| 8 | une facture encore ouverte, au montant exact | Vérifiez le numéro de la facture proposée, puis *Accepter*. Si Kesh ne la propose pas : ligne 9. | `client_montant_exact_propose` |
| 9 | une facture au montant exact que Kesh ne propose pas, ou une partie d'une facture, le reste étant encore dû | Réglez sur la fiche, pour le montant reçu, puis rattachez. Reste jamais payé : `sec:solder-reste`. | `client_montant_exact_non_propose`, `client_paiement_partiel` |
| 10 | plusieurs factures, ou une facture avec tout ou partie de ses frais de rappel | *Régler des factures…*. Si Kesh refuse l'écart : ligne 13. | `client_plusieurs_factures_d_un_virement`, `client_facture_et_tous_les_frais_de_rappel`, `client_frais_de_rappel_payes_en_partie` |
| 11 | une facture, à un petit écart près, en moins ou en trop, **que personne ne réclame** | *Régler des factures…* solde la facture ; choisissez au besoin le compte de l'écart. Au-delà de quelques centimes, ce qui manque passe en perte. Si la différence reste due : par le client, ligne 9 ; par vous, ligne 13. | `client_petit_ecart`, `client_manque_abandonne_au_dela_du_seuil`, `client_paye_la_qr_d_un_rappel_remplace` |
| 12 | un second paiement d'une facture, ou le paiement d'une facture annulée (si une nouvelle la remplace, c'est elle qu'il règle : reprenez les tableaux pour elle) | *Écriture manuelle* vers le 2030, jusqu'au remboursement. N'acceptez pas une autre facture du même montant. | `client_second_paiement_d_une_facture_payee`, `client_paiement_d_une_facture_annulee`, `mouvement_d_une_facture_annulee_puis_refaite` |
| 13 | un paiement nettement trop élevé, reçu avant la facture, ou de plusieurs factures avec un écart que Kesh refuse | *Écriture manuelle* de tout le montant vers le 2030. Réglez ensuite chaque facture par ce compte, au plus du montant reçu (Kesh ne le compare pas), et pas avant la date de la facture. Le surplus reste au 2030 : vous le devez au client. | `client_paye_nettement_en_trop`, `client_paye_avant_la_facture`, `client_plusieurs_factures_ecart_au_dela_du_plafond`, `client_regle_par_acompte_au_dela_du_recu` |
| 14 | les seuls frais de rappel d'une facture déjà payée | *Écriture manuelle* vers le compte de produit des frais de rappel. | `client_frais_de_rappel_seuls` |

### B. Vous avez payé un fournisseur, sans lot

| N° | Ce que montre votre relevé | Ce que vous faites | Test |
|---|---|---|---|
| 15 | une facture encore ouverte, au montant exact | Saisissez-la et validez-la s'il le faut, rechargez la page, vérifiez le numéro de la facture proposée, puis *Accepter*. Si Kesh ne la propose pas : réglez sur la fiche, puis rattachez. Déjà payée par un **autre** mouvement, ou annulée : ligne 18. | `fournisseur_montant_exact_propose`, `fournisseur_montant_exact_non_propose`, `fournisseur_paye_avant_la_facture` |
| 16 | plusieurs factures, ou une facture avec un écart d'au plus 100.00 qui n'est plus dû | *Régler des factures…* Si Kesh refuse l'écart, vérifiez le montant saisi ; un administrateur peut relever l'écart admis. | `fournisseur_plusieurs_factures_d_un_debit`, `fournisseur_petit_ecart`, `fournisseur_ecart_au_dela_du_plafond` |
| 17 | une partie d'une facture, ou un écart de plus de 100.00 | *Écriture manuelle* de chaque débit vers un compte d'attente ; d'ici au dernier, ne mettez la facture dans aucun lot, Kesh la paierait en entier. Quand tout est payé, réglez la facture par ce compte. S'il y reste une différence, demandez à votre comptable : elle peut toucher la TVA. | `fournisseur_paiement_partiel`, `fournisseur_grand_ecart` |
| 18 | un second débit d'une facture, ou le débit d'une facture annulée (si vous l'avez ressaisie, c'est la nouvelle qu'il règle : reprenez les tableaux pour elle) | *Écriture manuelle* vers un compte d'attente, jusqu'au remboursement. N'acceptez pas une autre facture du même montant. | `fournisseur_second_debit_d_une_facture_payee`, `fournisseur_debit_d_une_facture_annulee`, `mouvement_d_une_facture_annulee_puis_refaite` |

### C. Un lot de paiement est en jeu

« **Ce débit vient-il du lot ?** Votre e-banking le dit : cherchez le lot parmi les ordres en attente **et** parmi les ordres exécutés. Oui : lignes 19 à 21. Non : lignes 22 à 25. Libérer une facture, ou annuler un lot dont le fichier a été téléchargé, demande un administrateur. »

| N° | Ce que montre votre relevé | Ce que vous faites | Test |
|---|---|---|---|
| 19 | un débit par facture, ou le débit d'une seule facture | Attendez les débits encore en attente à la banque, et faites *Libérer* toute facture qu'elle a refusée. *Confirmer le lot*, **à la date du débit** : Kesh prépare la date du jour, changez-la. Puis rattachez chaque débit. | `lot_en_cours_debite_facture_par_facture`, `lot_en_cours_un_paiement_refuse`, `lot_en_cours_une_seule_facture_payee`, `lot_confirme_a_une_autre_date_que_le_debit` |
| 20 | un seul débit pour **plusieurs** factures, lot en cours | Ne confirmez pas le lot. Faites *Libérer* toute facture que la banque a refusée. Puis *Annuler le lot*, avec le motif « Le débit de ce lot figure sur mon relevé », et *Régler des factures…* | `lot_en_cours_debite_en_une_ligne`, `lot_en_cours_debite_en_une_ligne_un_paiement_refuse` |
| 21 | un seul débit pour plusieurs factures, lot **déjà confirmé** | **Kesh ne sait pas le rattacher** : *Rejeter*, sans passer d'écriture. Si le débit est plus petit parce que la banque a refusé une facture, annulez d'abord le règlement de **cette facture seule** sur sa fiche. Elle repart dans un autre lot une fois *Libérée*. Les autres factures sont payées : n'annulez rien d'autre. | `lot_confirme_debite_en_une_ligne_n_aboutit_pas`, `lot_confirme_debite_en_une_ligne_un_paiement_refuse` |
| 22 | le paiement d'une **autre** facture, du même montant qu'une facture du lot | Réglez cette autre facture sur sa fiche, puis rattachez. Le lot ne change pas. | `autre_facture_du_montant_d_un_lot_en_cours` |
| 23 | le paiement de plusieurs **autres** factures, dont le total égale une facture du lot | **Kesh refuse tant que le lot est en cours.** Attendez que la banque ait exécuté le lot et que vous l'ayez confirmé, puis *Régler des factures…* D'ici là, ne payez pas ces factures une seconde fois. Lot jamais déposé : voyez sous le tableau. | `autres_factures_du_montant_d_un_lot_en_cours` |
| 24 | une facture payée à part, alors qu'elle est aussi dans un lot que la banque n'a **pas exécuté** | **N'envoyez pas son fichier.** S'il est déjà en attente à la banque, **supprimez-le d'abord dans votre e-banking**. Puis *Annuler le lot* (fichier déjà téléchargé : motif « rejetés ou supprimés »). Acceptez la proposition, et refaites un lot avec les autres factures. Si l'e-banking permet de supprimer ce seul paiement, supprimez-le, faites *Libérer* cette facture, puis acceptez la proposition. | `facture_deja_debitee_puis_mise_dans_un_lot`, `facture_payee_a_part_ordre_seul_supprime` |
| 25 | une facture payée à part, alors qu'elle est aussi dans un lot que la banque a **exécuté**, ou ne permet plus de supprimer | **N'annulez pas le lot comme rejeté ou supprimé, et ne libérez pas cette facture** : elle est payée deux fois, demandez le remboursement au fournisseur. Débit fait à part : *Écriture manuelle* vers un compte d'attente. Débit du lot, quand il paraît : lignes 19 à 21. | `facture_payee_a_part_et_par_un_lot_execute`, `facture_payee_a_part_et_par_un_lot_debite_en_une_ligne` |

« **Un lot que vous n'avez jamais déposé à la banque** bloque tout débit du montant d'une de ses factures, sans limite de date. Ne le confirmez pas. Vérifiez dans l'e-banking qu'il n'y est ni en attente, ni exécuté. Annulez-le ensuite, par le motif « rejetés ou supprimés » si son fichier a été téléchargé, puis rechargez la page. » (`lot_jamais_depose_a_la_banque`, `facture_deja_debitee_puis_mise_dans_un_lot`)

### D. Aucune facture

« Une somme avec TVA qui ne règle aucune facture se passe au journal avec son code TVA, puis se rattache : *Écriture manuelle* n'en porte pas. Un acompte fait exception. » (`mouvement_avec_tva_sans_facture`)

| N° | Ce que montre votre relevé | Ce que vous faites | Test |
|---|---|---|---|
| 26 | un virement entre deux de vos comptes, le prélèvement de votre carte, ou un versement de PayPal, Wise ou Stripe | Si le versement attend sur la page du prestataire, acceptez-le d'abord là. Sinon, *Écriture manuelle* vers l'autre compte. Puis, sur l'autre relevé, rattachez. | `virement_entre_deux_comptes`, `versement_d_un_prestataire` |
| 27 | un remboursement, rendu à un client ou reçu d'un fournisseur | *Écriture manuelle* vers le compte où est la somme : 2030, compte d'attente, ou compte d'origine. Facture fournisseur payée, puis annulée : vers les créanciers, puis lettrez avec l'ancien paiement. | `remboursement_rendu_a_un_client`, `fournisseur_second_debit_d_une_facture_payee`, `remboursement_d_une_facture_fournisseur_payee_puis_annulee` |
| 28 | une dépense ou une recette sans facture (pas un décompte de TVA : `sec:matching-tva`) | *Écriture manuelle* vers le compte qui convient : charge ou produit, dette (prêt ou dépôt reçu), compte privé ou capital (apport), caisse (argent déjà dans vos comptes). | `mouvement_sans_facture`, `mouvement_avec_tva_sans_facture` |

**Sur la page de PayPal, Wise ou Stripe** (renvoi à `sec:prestataire-une-fois`) :
- un client vous a payé par le prestataire : règlement sur la fiche par un compte de passage, écriture au journal, puis rattachement (`client_paye_par_un_prestataire`) ;
- vous avez payé un fournisseur par le prestataire : *Payer* sur la fiche par *Compte interne* et le compte du prestataire, puis rattachement (`fournisseur_paye_par_un_prestataire`).

**Phrases sous les tableaux** :
- « L'écart admis se règle dans *Administration* → *Facturation*, 100.00 au plus. *Régler des factures…* prend au plus 50 factures. »
- « Une transaction rejetée reste hors de vos livres et empêche de clore son compte bancaire (\S\ref{sec:clore-compte-bancaire}). »
- « Si Kesh dit qu'un montant est illisible, il ne traite pas la ligne ici : ligne 9 ou 15. »

Autres gestes joués hors des lignes : reste déjà soldé (`client_paye_un_reste_deja_solde`), centimes de trop (`client_centimes_de_trop_apres_rattachement`), facture retenue par un lot confirmé ou annulé et payée par la banque (`facture_retenue_par_un_lot_confirme_ou_annule_payee`).

### Quelle ligne plus haute en masque une autre ?

| Ligne | Ligne plus haute en concurrence | Ce qui les sépare |
|---|---|---|
| 1 | aucune | bon montant, sur ce compte, et aucune facture due s'il s'agit d'une écriture |
| 2 | 1 | la facture est encore à régler |
| 3 | 1 | autre montant |
| 4 | 1, 3 | plusieurs factures ; les lignes 1 et 3 en ont une seule |
| 5 | 1, 3 | autre compte ; si le montant est faux aussi, 3 et 5 disent d'annuler sur la fiche |
| 6 | 1, 2 | écriture fausse, sans facture |
| 7 | 1, chapeau | la transaction est en double ; le chapeau l'excepte |
| 8 | aucune | facture ouverte, montant exact |
| 9 | 8 | non proposée, ou reste encore dû |
| 10 | 8, 9 | plusieurs factures, ou des frais de rappel |
| 11 | 9, 10 | différence que personne ne réclame ; une seule facture |
| 12 | 8 | facture déjà payée ou annulée, donc non ouverte |
| 13 | 10, 11 | trop nettement élevé, avant la facture, ou écart refusé ; la ligne 10 y renvoie |
| 14 | 10, 12 | les frais seuls |
| 15 | aucune | facture ouverte, montant exact |
| 16 | 15 | plusieurs, ou écart qui n'est plus dû |
| 17 | 16 | reste encore dû, ou plus de 100.00 |
| 18 | 15 | facture déjà payée ou annulée ; la ligne 15 y renvoie |
| 19 | aucune | un débit par facture |
| 20 | 19 | un débit pour plusieurs, lot en cours |
| 21 | 19, 20 | lot confirmé |
| 22 | 19 à 21 | le débit ne vient pas du lot (question en tête du tableau) |
| 23 | 22 | plusieurs autres factures |
| 24 | 22 | la facture payée est elle-même dans le lot, non exécuté |
| 25 | 24 | lot exécuté |
| 26 | 1 | aucun des deux côtés n'est encore passé |
| 27 | 26 | l'argent revient d'un tiers, ou y retourne |
| 28 | 26, 27 | tout le reste ; la ligne 6 prend l'écriture déjà saisie et fausse |

### Ce qui n'aboutit pas

Dit dans les lignes mêmes, sans section à part : ligne 4 si une annulation est refusée (#1272), ligne 21 (#1236), ligne 23 tant que le lot est en cours. Le mauvais compte bancaire (#827) aboutit, même en exercice clos (lignes 5 et 6).

### Chaque geste à l'écran, pour le rôle nommé (lu au code)

| Geste | Écran | Rôle |
|---|---|---|
| *Écriture manuelle*, *Rattacher à une écriture existante*, *Régler des factures…* | sur la ligne, même quand un lot la retient ; en CHF pour les deux derniers (`ReconciliationProposals.svelte`, `canLink`, `canGroup`) | Comptable, administrateur |
| *Enregistrer un règlement*, *Annuler le règlement* | fiche de la facture client (`canManage`) | Comptable, administrateur |
| *Payer*, *Annuler le règlement* | fiche de la facture fournisseur (`canManage`) | Comptable, administrateur |
| *Confirmer le lot* ; *Annuler le lot* jamais téléchargé | fiche du lot (`ordinaryCancelAllowed`) | Comptable, administrateur |
| *Libérer* ; *Annuler le lot* téléchargé | fiche du lot (`isAdmin`) ; refus au Comptable joué, `403 FORBIDDEN` | administrateur |
| l'écart admis | *Administration* → *Facturation* ; refus au Comptable joué, `403 FORBIDDEN` | administrateur |

Les menus de compte de *Payer* et d'*Enregistrer un règlement* offrent tout compte actif, imputable, en CHF, hors créanciers ou débiteurs : le 2030 et le compte d'attente y sont.

### Les autres passages, qui renvoient à la section

- `reconciliation-bancaire.tex` : algorithme de matching (reste dû et frais, centimes de trop), lot en cours, référence QR (il y reste les trois cas que le tableau ne dit pas), encadré « Dépense déjà réglée », accepter ou rejeter, lignes à écart, transaction déjà comptabilisée, « Une écriture manuelle ne règle aucune facture », rattachement, règlement groupé, règles d'affectation.
- `factures-fournisseurs-et-paiements.tex` (facture d'un lot créé, confirmation, « Que faire quand… ») ; `conseils-d-utilisation-au-quotidien.tex` ; `faq-et-depannage-utilisateur.tex` ; `facturation.tex` (frais de rappel seuls) ; `comptes-bancaires.tex` (transaction rejetée). La carte (266-312) est déjà juste.
- `docs/api-external.md` : lot de paiement du compte, masquage d'une règle, dépense déjà réglée. Les tableaux de codes sont inchangés.
- `kesh-style.sty` : environnement `keshgestes`, pour les cinq tableaux.
- `comptes-prestataires.tex`, « Une transaction ne s'écrit qu'une fois » : déjà juste, inchangé.

## Critères d'acceptation

1. Les douze clés finissent par R, avec le titre exact de la section, dans les quatre langues.
2. Aucune des douze ne donne de geste : ni bouton, ni confirmation, annulation ou rejet, ni écriture à passer. Seules les clés 7 et 8 nomment l'écriture manuelle, pour dire qu'elle ne règle rien.
3. Les clés 1, 2, 3, 4 et 6 portent L ; les clés 10 et 11 portent V. Les autres n'ont pas de mise en garde ajoutée.
4. Chaque repli égale le catalogue fr-CH.
5. Le manuel porte le tableau « Déjà dans Kesh ? », les quatre tableaux A à D (28 lignes en tout, numérotées par un compteur et citées par `\ref`) et les deux cas des prestataires. Chaque ligne a son test vert, dans la limite des angles morts ; aucun autre passage du manuel ni du guide ne les contredit.
6. Aucune route, aucun code d'erreur ni aucun `details` ne change.

## Tâches

- [x] 0. Jouer les gestes : `gestes_de_rapprochement_e2e.rs`, 74 tests.
- [x] 1. Le test de catalogue, rouge.
- [x] 2. Les douze textes dans les quatre langues et leurs replis ; aucun site ajouté, les compteurs i18n ne changent pas.
- [x] 3. **Manuel** : la section et ses cinq tableaux, puis les passages listés ; guide de l'API.
- [x] 4. Recherche dans tout le dépôt, sans préposition : « écriture manuelle », « rejetez », « se rejette », « annulez le lot », et leurs équivalents. Chaque site se juge.
- [x] 5. Recette visuelle, cinq captures prises par `reconciliation-conseils.spec.ts` (tête `5baee3a5f`, avant les guillemets insécables). Demandés à l'origine : avis du lot, fenêtre groupée retenue, panneau d'écart, fenêtre de rattachement vide (banque et prestataire), avis des comptes débiteurs et créanciers.

## Tests et mutations

**Test de catalogue neuf**, `conseils-de-rapprochement-i18n.test.ts`, par clé et par langue :
- le texte finit par L ou V selon le critère 3, puis R ; le titre cité est lu dans le `.tex` ;
- ôté ces phrases, il reste **une** phrase (deux pour les clés 7 et 8), sans point-virgule, sans verbe de geste (liste par langue) ni libellé de bouton, lu au catalogue et cherché sans la casse ; *Payer* n'en est pas : la clé 8 dit « resterait à payer » ;
- le repli égale fr-CH.

`ecriture-manuelle-i18n.test.ts` ne porte plus les clés 1 à 5. Adaptés aussi : `failed-proposal-label`, `ReconciliationProposals`, `ManualMatchModal`, `GroupSettlementModal`, `LinkSettlementModal`.

L'avis de la fiche d'une facture en lot est contrôlé à part : il renvoie au manuel et ne dit pas de confirmer. *Libérer* et ses équivalents sont parmi les gestes interdits.

**E2E** : `reconciliation-conseils.spec.ts` est neuve (deux tests, cinq captures) ; jouée au serveur avec la suite complète sur `5baee3a5f` : **211 passés, 2 ignorés**, et les cinq captures. Pour le reste, aucune spec ne lit les phrases retirées. Une seule lit l'un des douze messages, `reconciliation-group.spec.ts:498` (« lot de paiement n° … »), mots gardés. Rien à adapter.

**Mutations, toutes jouées et restaurées** :

| Mutation | A rougi |
|---|---|
| remettre « ou saisissez l'écriture » (clé 10), en français puis en allemand | catalogue |
| remettre « ou rejetez la ligne » en italien (clé 9) | catalogue |
| remettre « annulez le lot » en anglais (clé 1) | catalogue |
| « Passez d'abord l'écriture au journal » (clé 11) | catalogue |
| « libérez la facture » en français (clé 1) ; *Freigeben* en allemand (clé 6) | catalogue |
| remettre l'ancien L en allemand | catalogue |
| remettre « confirmez le lot » sur la fiche de la facture, en français ; y retirer le renvoi en italien | catalogue |
| dater du jour la contre-passation d'une annulation | `ecriture_passee_a_la_place_du_reglement`, `factures_reglees_une_a_une_seconde_annulation_refusee` |
| retirer R en anglais (clé 6) ; retirer L en français (clé 2) ; retirer V en italien (clé 11) | catalogue |
| changer le titre de la section dans le `.tex` seul | contrôle du titre |
| garder l'ancien repli (clé 5) | égalité au catalogue |
| ajouter « ; sinon, acceptez-la » (clé 12) | catalogue |
| étendre `pay()` à la retenue d'un autre lot | `autre_facture_du_montant_d_un_lot_en_cours` |

## Contrat et notes de version

**Aucune rupture de l'API**, `c`.

> **Corrigé.** Réconciliation : plusieurs messages conseillaient une écriture manuelle, ou le rejet de la ligne, pour un paiement qui règle une facture. La facture restait due et pouvait être payée une seconde fois. Les messages ne donnent plus ce conseil et renvoient au manuel, où « Quel geste pour quel paiement » réunit tous les cas. **À vérifier** : si vous avez suivi l'ancien conseil, contrôlez vos factures fournisseurs encore ouvertes avant votre prochain lot de paiement ; la ligne 2 de ce tableau dit comment réparer. (#2348, #2349, #2350)

## Angles morts assumés

- Les tests jouent l'API, non l'écran : un bouton absent ou grisé ne s'y verrait pas. La recette visuelle ne couvre que les messages.
- Kesh n'empêche pas une écriture manuelle pour une facture saisie, et ne recherche pas les factures déjà laissées dues.
- Un lot peut porter 500 factures, *Régler des factures…* 50. Au-delà, confirmer le lot et suivre la ligne 21.
- Ligne 24 : pour un fichier téléchargé mais jamais envoyé, aucun motif ne dit exactement cela ; « rejetés ou supprimés » est le seul qui laisse les autres factures repartir.
- Les clés 10 et 11 disent « compte de la banque », aussi sur la page d'un prestataire : texte actuel, inchangé.
- *Accepter* échoue sur une facture proposée avec **tous** ses frais de rappel, quand ni la référence ni le nom du payeur ne la désignent (`score_zero_no_match`). C'est un défaut du code, hors de cette fiche : #2358 (v0.34.0). Le tableau l'évite (ligne 10). *Réunion des loyers, 2026-12-29 : corrigé par la Story 116-2b, l'acceptation notant le montant avec les frais ; le test joue désormais* Accepter *et* Régler des factures…, *et le tableau dit qu'*Accepter *suffit.*
- Un écart peut toucher la TVA. À la ligne 17, le manuel dit de demander au comptable ; le test est joué sans TVA.
- Un virement que la banque rend après l'avoir exécuté n'est pas au tableau : la facture reste « payée ».
- Un paiement passé sur un ancien compte du grand livre de la banque n'est pas joué : le manuel renvoie au comptable.
- Test de catalogue : un conseil tourné sans aucun des mots relevés, dans la phrase même du constat, passerait.
- Ligne 11 : la perte est jouée par les trois requêtes que la fenêtre enchaîne, non par la fenêtre. Elle demande un compte de pertes désigné par un administrateur ; la fenêtre le dit.
- L'acceptation d'un versement dans la revue du prestataire (ligne 26) est couverte par les tests des prestataires, non rejouée ici.
- Ligne 6 : le refus de *Modifier* est joué pour un exercice clos et une écriture rapprochée, non pour une TVA déposée ou une période verrouillée ; dans tous les cas, le manuel renvoie au comptable.
- Une transaction en double, dans un relevé dont une autre ligne est rapprochée : au comptable (`comptes-bancaires.tex`).
- Le manuel n'existe qu'en français ; les autres langues le disent.

## Change Log

- **2026-12-29, réécriture d'après les gestes joués.** Tendance des validations : passe 1, 1 CRITICAL, 2 HIGH, 5 MEDIUM, 7 LOW ; passe 2, 1 CRITICAL, 2 HIGH, 7 MEDIUM, 10 LOW. **Recyclage** déclaré au Project Lead : deux défauts de la passe 2 naissaient de la remédiation de la passe 1. Consigne du coordinateur : jouer d'abord, écrire ensuite, sans geste à l'écran.
  - Sans objet, faute de geste à l'écran : C-1, H-1, H-2, M-1 pour les messages, et la clé neuve des prestataires.
  - Au tableau, joués : H-1 (ligne 29), H-2 (15, 16), M-1 (22), M-2 (31, 32), M-3 (17 à 19), M-4 (10, 21), M-5 (7, 11).
  - M-6 : formes verbales interdites. M-7 : passages ajoutés à la liste.
- **2026-12-29, remédiation de la passe 3** (Sonnet : 0 CRITICAL, 3 HIGH, 8 MEDIUM, 10 LOW). Tout est appliqué. Les cas neufs ont été joués avant d'être écrits : de 43 à 53 tests (onze neufs, un retiré).
  - H-1 : tableau « Déjà dans Kesh ? » en tête. H-2 : ligne 22, selon ce que dit l'e-banking. H-3 : ligne 16. Le découpage proposé ramène 37 lignes à 25.
  - M-1 : une seule phrase, V, au lieu de C et D. M-2 : ligne 17. M-3 : ligne 15, les deux sens joués. M-4 : ligne 4. M-5 : ligne 9. M-6 : ligne 2. M-7 : ligne 24. M-8 : `comptes-bancaires.tex:372`.
  - LOW 1 à 6 et 8 : aux tableaux et sous eux. LOW 7 : commentaire corrigé, facture postérieure jouée. LOW 9 : liste close. LOW 10 : statut **et** code de chaque refus, et refus au Comptable pour la libération et l'écart admis.
  - **Ce que le jeu a changé** : le mauvais compte en exercice clos a une issue (ligne 3) ; *Accepter* échoue sur une facture avec tous ses frais, que la passe 3 proposait de mettre à la ligne « montant exact » (ligne 8) ; *Payer* accepte une date antérieure à celle d'une facture fournisseur (ligne 13).
- **2026-12-29, remédiation de la passe 4** (Opus : 0 CRITICAL, 1 HIGH, 5 MEDIUM, 10 LOW), **puis développement**. Les messages n'ont pas changé.
  - H-1 : la ligne 4 prend le geste de la ligne 3 ; ses deux tests lisent la charge à la date du relevé et dans les deux exercices. M-1 : une phrase sûre au lieu d'une marche à conditions. M-2, M-3, M-5 : aux tableaux. M-4 : joué (54 tests).
  - LOW 1 à 5, 7, 8, 9 : aux tableaux, au test de catalogue ou en angle mort. LOW 6 : refus joué pour un client. LOW 10 : section retirée.
  - **Ce que le jeu a changé** : une facture d'un lot confirmé dont on annule le règlement reste retenue par le lot ; un administrateur la libère avant qu'elle reparte (ligne 19).

- **2026-12-29, remédiation de la revue de code P1** (Sonnet : 0 CRITICAL, 3 HIGH, 5 MEDIUM, 9 LOW). Tout est appliqué, chaque geste neuf joué d'abord : de 54 à 59 tests. **La numérotation des lignes change** (28 lignes, compteur LaTeX) ; les entrées ci-dessus gardent celle de leur date.
  - H1 : ligne 2, par *Annuler le rapprochement*, qui contre-passe à la date de l'écriture ; *Contre-passer*, depuis l'écriture, la daterait du jour. Exercice clos : `409 FISCAL_YEAR_CLOSED`, renvoi au comptable. H2 : lignes 24 et 25. H3 : un renvoi.
  - M1 : la mise en garde des lots vaut jusqu'à l'exécution. M2 : ligne 15. M3 : ligne 3. M4 : QR d'un rappel remplacé, jouée ; lignes 11 et 13. M5 : ligne 4, second refus joué.
  - LOW 2 : la ligne 18 d'alors (20) était juste ; l'écran ne l'était que si la banque débite facture par facture. LOW 1, 3 à 9 : manuel, guide de l'API, test de catalogue.

- **2026-12-29, remédiation de la revue de code P2** (Opus, ciblée : 0 CRITICAL, 1 HIGH, 2 MEDIUM, 8 LOW). Tout est appliqué ; de 59 à 61 tests.
  - H1 : lignes 2 et 6. M1 : ligne 24. M2 : ligne 3. LOW 3 joué : la ligne 25 renvoie aux lignes 19 à 21, et n'interdit plus que l'annulation « rejeté ou supprimé ». Autres LOW : textes, codes exacts des deux refus, spec E2E, coupes.
  - **Inventaire des 28 lignes** (« facture soldée ? lot sûr ? refus prévu ? »), quatre écarts corrigés. Lignes 12 et 18 : une facture annulée puis refaite restait due, son paiement étant mis au 2030 ou en attente ; joué. Refus sans issue écrite : une règle générale en tête de section. Ligne 28 : un décompte de TVA renvoie à sa section, la phrase coupée sous les tableaux le disait seule. Ligne 2 : l'écriture vers le 2030 se rattache, puis on **finit** la ligne 13 ou 17, sans la recommencer.
- **2026-12-29, revue de code terminée en trois passes.** Tendance (CRITICAL/HIGH/MEDIUM/LOW) : Sonnet 0/3/5/9, Opus ciblée 0/1/2/8, Sonnet ciblée 0/0/0/5. Quatre LOW de mots corrigés, vérifiés par `grep` ; le cinquième (ancienne écriture en attente pour une facture d'un lot en cours) est un angle mort : Kesh refuse, et la règle en tête de section protège. Restent l'E2E, les cinq captures et le gate complet.
- **2026-12-29, E2E et captures** (serveur, tête `5baee3a5f`) : 211 passés, 2 ignorés ; cinq captures. Constat à l'écran : le guillemet ouvrant du titre restait seul en fin de ligne. Remède : espaces insécables en français, « collés » en allemand et en italien, “ ” en anglais ; catalogues, replis, tests.
- **2026-12-29, entrée dans `release/2026-12-30-petite`**, sur le manuel réécrit. Celui-ci avait déjà un tableau unique, « Que faire de cette ligne du relevé ? » (`sec:que-faire-ligne`, R3529) : la présente section le remplace et garde ses deux étiquettes, ses repères et ses mises en garde (rejet, mouvement déjà aux livres, TVA au journal, ancienne référence, brouillon, solde sans paiement). La ligne 5 couvre aussi la caisse, jouée (62 tests).
  - Gestes du manuel réécrit **écartés** : « supprimez ou contre-passez l'écriture » (ligne 2 : la contre-passation serait datée du jour) ; « corrigez-la » (ligne 6) ; *Rejeter* un paiement passé sur un ancien compte du grand livre (non joué : au comptable).
  - Ailleurs : confirmer un lot dès qu'il est exécuté (`sec:lot-que-faire`) et contre-passer l'écriture qui a payé une facture (chapitre du lettrage) renvoient au tableau.
- **2026-12-29, relecture indépendante de la fusion : 0 CRITICAL, 1 HIGH, 6 MEDIUM, 9 LOW.** Tout est appliqué, aucun constat réfuté ; de 62 à 74 tests, toujours 28 lignes.
  - H1 et M3 : ligne 6, élargie à un autre montant. *Modifier* passe d'abord ; l'écriture entre deux comptes ne sert plus que si Kesh le refuse. M4 : ligne 2, *Supprimer* si l'écriture n'est pas rapprochée ; le chapitre du lettrage y renvoie. *Contre-passer* reste écarté, parce que daté du jour.
  - M1 : le lot jamais déposé, sous le tableau C ; ligne 23. M2 : « la ligne la plus précise », et des situations qui s'excluent (tableau ci-dessus). M5 : `payment-batches-confirm-hint`, quatre langues et repli. M6 : ligne 27, joué, lettrage compris.
  - LOW 1 : joués. LOW 2 : une phrase commune, en tête du tableau D, jouée. LOW 3, 4, 5 : chapeau, lignes 1 et 5. LOW 6 : renvoi et guide de l'API. LOW 7 : tableau B, joué. LOW 8 : au comptable. LOW 9 : renvoi direct au tableau C, phrases coupées.
  - Trouvé par la recherche : `comptes-bancaires.tex` (R103) disait « confirmez-le, ou annulez-le » ; renvoi au tableau C.

## Dev Agent Record

- **A tourné** sur `release/2026-12-30-petite` : `gestes_de_rapprochement_e2e` 74/74, `textes_coherents`, `mcp_matrice_manuel`, `configuration_transmise`, `audit_route_registry`, `kesh-i18n`, `cargo fmt --check`, le test de catalogue et les tests vitest des messages changés. Le manuel compile, hors du dépôt, sans référence manquante. Sur `5baee3a5f`, l'E2E complet et les captures. Les mutations sont celles des revues, non rejouées.
- **Vitest complet**, avant la relecture : 12 985 passés et 2 rouges, dans `journal-entries/vat-refusals.test.ts`, dus au guide de l'API réécrit ; corrigés depuis par `5d7bf3f04`. Après la relecture : réconciliation, lots, factures fournisseurs et `shared`, 2 723 passés ; clippy de `kesh-api`.
- **N'a pas tourné** ici : gate complet, E2E sur cette branche. Les PDF ne sont pas régénérés.
- **Garde G29** (`textes_coherents.rs`) : le test de catalogue lit un chapitre du manuel ; il est ajouté à la liste des lecteurs autorisés, avec sa raison.
- **2026-12-29, passe ciblée sur la remédiation de la fusion** (Sonnet : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW), remédiée par l'orchestrateur. Ligne 23 : traiter le débit du lot, au lieu d'attendre sa confirmation. Ligne 3 : une facture réglée en plusieurs fois pour un seul mouvement, jouée par `client_facture_deja_reglee_en_deux_fois` (75 tests). Ligne 6 : montant faux, aucune écriture. Lot jamais déposé : ne plus déposer le fichier. Chapitre des fournisseurs : le lot se confirme ou s'annule.
