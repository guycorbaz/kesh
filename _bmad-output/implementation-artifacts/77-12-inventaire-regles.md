# 77-12 — Inventaire des règles : « Rapports comptables » (rapports et TVA)

Établi le 2026-12-29 sur la branche `story/77-12-rapports-comptables` (base
`release/2026-12-30`, version 0.32.0). Une ligne par règle visible.

**Sorts** : *garder* (vraie, à réécrire en langage clair), *corriger* (fausse, incomplète, ou à
réduire comme il est dit), *renvoyer* (écrite ailleurs : le chapitre n'en garde qu'un renvoi),
*retirer* (motif dit), *ajouter* (visible au code, absente du chapitre).

**Abréviations** : la colonne *Ligne* vise `rapports-comptables.tex` ; `svc/` =
`crates/kesh-api/src/services/` ; `api/` = `crates/kesh-api/src/routes/` ; `src/` =
`crates/kesh-api/src/` ; `db/` = `crates/kesh-db/src/repositories/` ; `rep/` =
`crates/kesh-report/src/` ; `core/` = `crates/kesh-core/src/accounting/` ; `kcore/` =
`crates/kesh-core/src/` ; `vat/` = `crates/kesh-vat/src/` ; `fe/` = `frontend/src/lib/features/` ;
`rt/` = `frontend/src/routes/(app)/` ; `ftl` = `crates/kesh-i18n/locales/fr-CH/messages.ftl`.
R1926 et R1887 sont des marqueurs que le chapitre porte déjà et qui se gardent.

Preuve : ligne lue au code. « présentation », « procédure » ou « conseil » signale une règle sans
comportement propre du logiciel ; « règle de droit » renvoie au texte de l'écran, la loi elle-même
n'ayant pas été relue. Une règle *retirée* peut n'avoir pas de preuve : c'est dit.


## Bloc A — Période, bilan, résultat, groupes, comptes présentés de l'autre côté, balance (R3800–R3889)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3800 | Bilan, résultat, balance, journaux et rapports analytiques se règlent par le même bandeau : Exercice, Du, Au. | 4 | `rt/reports/+page.svelte:1545` ; `fe/reports/ReportSelector.svelte:111-199` | garder |
| R3801 | Le décompte TVA a sa propre page, réglée par année et période. | 5 | `rt/+layout.svelte:177` | retirer : renvoi à un autre chapitre, sans règle ici |
| R3885 | Quel rapport pour quelle question ? Un tableau des huit onglets, avec le renvoi au chapitre analytique et à la bulle d'information d'un compte (`sec:bulle-compte`). | — | `rt/reports/+page.svelte:1560-1578` ; présentation | ajouter : tableau ; porte aussi les chemins de menu |
| R3802 | À l'ouverture, les dates sont celles de l'exercice le plus récent ; choisir un exercice met ses bornes dans Du et Au. | 9 | `rt/reports/+page.svelte:110-113, 1368-1373` ; `db/fiscal_years.rs:153` | corriger : le chapitre ne dit pas quel exercice est proposé à l'ouverture (le plus récent, même futur) |
| R3803 | Le menu nomme l'exercice par ses années, ou par le nom que vous avez saisi ; les homonymes reçoivent leurs dates. | 7-9 | `fe/reports/fiscal-year-menu.ts:39-80` | garder |
| R3804 | Les dates se changent à la main ; dans le même exercice, le lien « Exercice entier » remet ses bornes. | 10-12 | `fe/reports/ReportSelector.svelte:178-186` ; `ftl:5260` | garder |
| R3805 | Deux dates de deux exercices : « Plusieurs » ; une date hors de tout exercice : « Hors exercice ». | 12-13 | `fe/reports/fiscal-year-menu.ts:97-109` | garder |
| R3806 | Bilan, résultat, balance, journaux et rapports analytiques en mode *Exercice* portent sur un seul exercice : sinon le rapport est retiré et un message le dit. | 13-16 | `rt/reports/+page.svelte:937-941` ; `ftl:5261` | garder : le mode *Cumulé depuis l'origine* et la balance âgée n'ont pas d'exercice |
| R3807 | Une date de début après la date de fin est signalée et rien n'est chargé. | 16-17 | `rt/reports/+page.svelte:481-484` ; `ftl:5262` | garder |
| R3808 | Le grand livre accepte une période qui couvre plusieurs exercices. | 17-19 | `rt/reports/+page.svelte:1560-1578` (unSeulExercice={false}) | garder : à `sec:grand-livre` |
| R3809 | Sans aucun exercice, les dates sont inactives et un message demande d'en créer un. Le grand livre, lui, garde ses dates. | — | `fe/reports/ReportSelector.svelte:76-81, 201-207` ; `ftl:2693` | ajouter |
| R3810 | Le rapport se charge seul : à l'arrivée, au choix d'un exercice, en quittant les dates ou par Entrée. | 21-23 | `rt/reports/+page.svelte:1332-1365` ; `fe/reports/ReportSelector.svelte:96-107` | garder |
| R3811 | Pendant un premier chargement : « Chargement… » ; ensuite l'ancien rapport reste grisé. | 23-24 | `rt/reports/+page.svelte:1806-1815` ; `ftl:2713` | retirer : se voit à l'écran |
| R3812 | Si vous changez encore la période avant la réponse, seule la dernière demande s'affiche. | 25-26 | `rt/reports/+page.svelte:272-281` | retirer : détail technique |
| R3813 | Compte de résultat et journaux sans écriture : « Aucune écriture sur cette période. » | 24-25 | `fe/reports/reports.api.ts:214-241` ; `ftl:2691` | corriger : la balance liste tous les comptes actifs (même à zéro) et le bilan cumule depuis l'origine ; le message n'y paraît guère |
| R3814 | Grand livre de tous les comptes et rapports analytiques gardent un bouton « Générer » ; la balance âgée se charge seule. | 26-28 | `rt/reports/+page.svelte:1619-1628, 1704-1712, 1344` | garder |
| R3815 | Après une erreur, rechoisissez l'exercice, quittez de nouveau les dates ou revenez sur l'onglet. | 28-29 | `rt/reports/+page.svelte:298-300, 1358-1365` | garder |
| R3816 | Chaque rapport affiché ou exporté est inscrit au journal d'audit, à chaque chargement. | 29-30 | `svc/rapports.rs:586-603` | garder |
| R3817 | L'en-tête donne la période réelle du rapport et dit si elle est un exercice, une partie, plusieurs, ou hors exercice. | 32-34 | `fe/reports/fiscal-year-menu.ts:127-156` ; `ftl:5263-5268` | garder |
| R3818 | On exporte le rapport affiché ; pendant un chargement, l'export est indisponible. | 34-35 | `rt/reports/+page.svelte:931-955` | garder |
| R3819 | Bilan, résultat, balance, journaux : l'export reste indisponible tant que les dates diffèrent du rapport. | 35-37 | `rt/reports/+page.svelte:944-954` | garder |
| R3820 | Grand livre et rapports analytiques exportent le rapport affiché, même si les dates ont changé. | 37-38 | `rt/reports/+page.svelte:1028-1048, 1051-1083` | garder |
| R3821 | Un rapport retiré de l'écran ne s'exporte pas. | 38-39 | `rt/reports/+page.svelte:1713-1727, 946-954` | garder |
| R3822 | Un export échoué après changement d'onglet est signalé par un avis nommant le rapport. | 39-40 | `rt/reports/+page.svelte:963-977` | retirer : cas rare que l'avis explique lui-même |
| R3823 | Tous les rôles, Consultation comprise, lisent et exportent bilan, résultat, balance, journaux, grand livre et les deux rapports par compte analytique. | — | `svc/rapports.rs:146-161` | ajouter |
| R3824 | Menu Mensuel, Rapports : onglets Bilan, Compte de résultat, Balance des comptes. | 46, 88, 246 | `rt/reports/+page.svelte:1108-1125` ; `ftl:135, 4038, 2649-2651` | corriger : l'onglet s'appelle « Balance des comptes », non « Balance » |
| R3825 | Le bilan montre les comptes d'actif, de passif et de fonds propres à solde non nul, à la date « Au ». | 46-47 | `rep/balance_sheet.rs:251-256, 381-389` | corriger : un compte à zéro en francs mais non en devise reste listé |
| R3826 | La date « Du » ne change rien au bilan : il cumule toutes les écritures jusqu'à « Au ». | — | `rep/balance_sheet.rs:251-253, 383-386` | ajouter |
| R3827 | Totaux : actifs, passifs, capitaux propres, puis passifs et capitaux propres ensemble, égal aux actifs ; idem PDF et CSV. | 47 | `fe/reports/BalanceSheetView.svelte:319-327` ; `rep/csv.rs:468-486` ; `rep/pdf.rs:1173-1215` | garder |
| R3828 | Si l'égalité ne tient pas, un avis « Équation bilan déséquilibrée » s'affiche. | — | `fe/reports/BalanceSheetView.svelte:330-337` ; `ftl:2704` | ajouter |
| R3829 | Les comptes s'affichent dans la hiérarchie de votre plan ; case décochée, liste à plat par numéro. | 48-51 | `fe/reports/reports-grouping.ts:58` ; `rep/balance_sheet.rs:389` | corriger : retirer « des versions précédentes » ; à plat, les fonds propres sont triés par rôle puis numéro |
| R3830 | Un compte archivé qui a encore un solde paraît grisé au bilan. | — | `rep/balance_sheet.rs:260-264` ; `fe/reports/BalanceSheetView.svelte:178` | ajouter |
| R3831 | Un solde de sens inverse paraît sous le compte miroir, de l'autre côté. | 51-53 | `rep/presentation.rs:42-49` | renvoyer : R3855 |
| R3832 | Le bilan suit vos groupes, non les rubriques de l'art. 959a CO : affichage de travail, à vérifier pour des comptes annuels. | 55-67 | `rep/groupes.rs:361-390` (seul l'arbre du plan regroupe) | garder |
| R3833 | Les capitaux propres sont séparés des dettes ; à plat, ils sont rangés par rôle : capital, autres fonds propres, bénéfice reporté, résultat. | 70 | `rep/balance_sheet.rs:152-160, 265-280` ; `ftl:240-243` | corriger : il y a quatre rôles (« Résultat de l'exercice » manque) ; ne pas invoquer « l'ordre légal » |
| R3834 | « Résultat reporté (calculé) » : résultats des exercices antérieurs, calculés, sans numéro de compte. À l'écran, il devient « Perte reportée » s'il est négatif. | 74-75 | `rep/balance_sheet.rs:308-309` ; `fe/reports/BalanceSheetView.svelte:136-140` ; `rep/csv.rs:450-458` | corriger : ajouter le libellé de perte, à l'écran seulement |
| R3835 | Cette ligne ne paraît que si elle n'est pas nulle, arrondie au centime. | 75 | `rep/balance_sheet.rs:141-143` ; `rep/csv.rs:450-458` | garder |
| R3836 | Votre report d'ouverture saisi sur un compte reste sous son numéro, distinct de la ligne calculée. | 74, 78 | `rep/balance_sheet.rs:265-267, 308-309` | garder |
| R3837 | L'API et le serveur MCP donnent toujours le résultat reporté, zéro compris. | 78 | `rep/balance_sheet.rs:91-97` | retirer : détail d'API |
| R3838 | Une ligne « Bénéfice de l'exercice » ou « Perte de l'exercice » cumule le résultat depuis le début de l'exercice jusqu'à « Au ». | — | `rep/balance_sheet.rs:296-306` ; `fe/reports/BalanceSheetView.svelte:103-109` ; `ftl:2696-2698` | ajouter : à zéro, « Résultat de l'exercice (avant clôture) » ; PDF et CSV écrivent « Résultat de l'exercice » |
| R3839 | Les deux lignes calculées n'appartiennent à aucun groupe : les totaux de groupes des capitaux propres disent « (comptes seuls) ». | 80, 144-147 | `fe/reports/GroupedReportRows.svelte:152, 181` ; `ftl:5154-5155` | garder |
| R3840 | Bilan : filtres « date de référence » et « exercice à comparer (N-1) ». | 82 | `fe/reports/ReportSelector.svelte:111-215` (seuls Exercice, Du, Au) | retirer : faux, ces filtres n'existent pas (seuls Exercice, Du, Au) |
| R3841 | Le compte de résultat liste les produits et les charges dont le solde de la période n'est pas nul, puis le *Résultat net*. Il compte les mouvements entre *Du* et *Au*, non un cumul. | 88-89 | `rep/income_statement.rs:74-90, 39-41` ; `ftl:2681` | corriger : ajouter « non un cumul » ; un compte nul en francs mais non en devise reste listé (R3918) |
| R3842 | Il suit la hiérarchie du plan ou s'affiche à plat, avec les mêmes miroirs. | 90-92 | `rt/reports/+page.svelte:307-311` | renvoyer : R3844 et R3855 |
| R3843 | Pas de présentation par nature ou par fonction ni de sous-totaux légaux (art. 959b CO) : à produire hors de Kesh. | 94-102 | `rep/income_statement.rs:30-52` (deux sections et un résultat net) | garder |
| R3844 | Case « Hiérarchie des groupes » (cochée) : chaque groupe porte le sous-total de ses comptes ; décochée, liste à plat. | 109-115 | `fe/reports/GroupingControls.svelte:61-69` ; `fe/reports/reports-grouping.ts:58` ; `ftl:5139` | garder |
| R3845 | « Niveau de détail » ne propose que les niveaux de votre plan ; « Tous les comptes » montre tout. | 116-120 | `fe/reports/reports-grouping.ts:304` ; `ftl:5140-5142` | garder |
| R3846 | Hiérarchie masquée, le niveau, les boutons et « Sous-totaux » sont inactifs ; le niveau aussi sans groupe. | 120-122, 130-131 | `fe/reports/GroupingControls.svelte:33, 97-124` | retirer : se voit à l'écran |
| R3847 | « Tout ouvrir » et « Tout fermer » reviennent à « Tous les comptes » et au niveau 1. | 123-124 | `fe/reports/reports-grouping.ts:280-286` | garder |
| R3848 | Sous-totaux « sur le titre » (par défaut) ou « en pied » ; un groupe fermé porte le sien sur sa ligne. | 125-127 | `fe/reports/GroupedReportRows.svelte:60` ; `ftl:5147-5149` | garder |
| R3849 | Une flèche (ou Entrée) ouvre ou ferme un groupe ; ce choix vaut jusqu'au prochain changement de niveau. | 133-134 | `fe/reports/reports-grouping.ts:258, 275` | garder |
| R3850 | Un groupe qui porte des écritures montre son « solde propre » en première ligne. | 134-136 | `rep/groupes.rs:689-692` ; `ftl:5153` | garder |
| R3851 | Un groupe dont les comptes sont tous dans une même devise montre aussi son sous-total en devise. | 136-137 | `rep/groupes.rs:453-460` | garder |
| R3852 | Un groupe fermé par le niveau et à sous-total nul n'est pas montré ; fermé à la main, il reste. | 137-139 | `rep/groupes.rs:677-682` | corriger : ajouter qu'un groupe fermé à la main reste affiché |
| R3853 | Un groupe réparti sur deux sections n'est montré nulle part ; ses sous-groupes remontent d'un rang. | 139-142 | `rep/groupes.rs:361-390, 1032-1038` | garder : avec un exemple du plan PME, le groupe *2 Passifs* au bilan |
| R3854 | Le navigateur retient la présentation par société et par rapport ; l'adresse de la page la porte aussi et l'emporte. | 155-166 | `fe/reports/reports-grouping.ts:168-189` | corriger : raccourcir ; dire « par navigateur, non par utilisateur » ; retirer le détail de l'adresse, des groupes disparus et de la navigation privée |
| R3855 | Un compte à solde de sens inverse qui a un miroir paraît, positif, sous ce miroir au bilan ou au compte de résultat. | 173-177 | `rep/presentation.rs:42-70` ; `svc/rapports.rs:884-889, 922-925` | garder |
| R3856 | Sous le miroir, « Solde de … » nomme les comptes d'origine ; leur numéro ouvre leur grand livre. | 177-182 | `fe/reports/MirrorOfNote.svelte` ; `ftl:2708-2709` | corriger : réduire à une phrase (retirer niveaux, à plat, groupe fermé) |
| R3857 | Rien n'est compensé ni comptabilisé : seule la présentation change. | 186-190 | `rep/presentation.rs:42-49` | garder |
| R3858 | Les exports PDF et CSV présentent de même, sans la mention « Solde de ». | 191-193 | `rep/pdf.rs:1102-1125` ; `svc/rapports.rs:889` | corriger : retirer MCP et API |
| R3859 | La ligne du miroir est en francs seulement ; la colonne devise peut alors disparaître du rapport. | 194-197 | `rep/presentation.rs:96-97` | corriger : une phrase ; le solde en devise se lit à la balance et au grand livre |
| R3860 | Balance et grand livre gardent les soldes réels ; le miroir y reste à zéro. | 198-199 | `svc/rapports.rs:884-925` | garder |
| R3861 | L'accueil montre aussi les soldes réels. | 200 | `svc/rapports.rs:884-925` (seuls le bilan et le résultat sont présentés) | retirer : renvoi à sec:graphiques-accueil, qui le dit |
| R3862 | Un miroir rangé sous un groupe de l'autre côté dissout ce groupe ; créez-le sans compte parent. | 201-204 | `rep/groupes.rs:361-390` | renvoyer : R3853 ; conseil à laisser à sec:compte-miroir |
| R3863 | Les comptes de capitaux propres n'ont pas de miroir. | — | `db/accounts.rs:4111-4115` | renvoyer : sec:compte-miroir (règle de pose) |
| R3864 | Exemple chiffré des miroirs : le même bilan avant et après. | 209-242 | `rep/presentation.rs:42-110` ; garde G27 (textes_coherents.rs:5110-5112) | garder : la garde G27 exige chaque montant de l'exemple entre `% exemple-presentation:debut` et `:fin` ; seule la prose autour se réduit |
| R3865 | La balance donne par compte : ouverture, débits, crédits et clôture de la période. | 246-247 | `fe/reports/TrialBalanceView.svelte:87-96` ; `ftl:2660, 2657, 2658, 2661` | garder |
| R3866 | Tous les comptes actifs y figurent, même à zéro ; un compte archivé seulement avec solde ou mouvement, marqué « archivé ». | 274-275 | `rep/trial_balance.rs:286-293` ; `fe/reports/TrialBalanceView.svelte:134-136` | corriger : le chapitre ne dit que le cas archivé |
| R3867 | L'ouverture d'un compte de bilan vient depuis l'origine ; produits et charges repartent de zéro à chaque exercice. | 250-252 | `rep/opening.rs:75-86` | garder |
| R3868 | Clôture : au bilan, le solde de fin ; pour produits et charges, le cumul depuis le début de l'exercice. | 253-257 | `rep/trial_balance.rs:295-297` ; `rep/opening.rs:75-86` | garder |
| R3869 | La balance concorde avec le grand livre et le bilan, sauf les comptes présentés sous un miroir. | 253-260 | `rep/opening.rs:1-22` | corriger : raccourcir ; les miroirs sont en R3860 |
| R3870 | Une ligne « Résultat reporté (calculé) » porte les résultats antérieurs ; elle paraît même à zéro. | 261-264 | `fe/reports/TrialBalanceView.svelte:156-163` ; `rep/trial_balance.rs:337` | garder |
| R3871 | Les montants sont positifs du côté naturel du compte : débit pour actif et charge, crédit sinon. | 265-266 | `rep/opening.rs:36-54` | garder |
| R3872 | Deux coches en pied contrôlent l'équilibre de l'ouverture et des mouvements. | 266-268 | `fe/reports/TrialBalanceView.svelte:165-183` | corriger : deux contrôles (sous Ouverture et sous Clôture), pas un |
| R3873 | Ouverture déséquilibrée : un avertissement à la place de la coche, écrit aussi au PDF. | 268-269 | `rep/trial_balance.rs:361` ; `rep/pdf.rs:1860` | garder |
| R3874 | Mouvements déséquilibrés : le rapport est refusé par une erreur. | — | `rep/trial_balance.rs:331` ; api errors `src/errors.rs:2553-2565` | retirer : ne peut pas arriver par la saisie |
| R3875 | Soldes de départ : au premier exercice ils sont des mouvements datés de son premier jour ; l'ouverture vaut zéro. | 270-271 | `api/opening_balances.rs:474` | garder |
| R3876 | Complément des soldes de départ : daté du jour, il apparaît en mouvements de l'exercice courant. | 272-273 | `db/opening_complement.rs:270-297` | corriger : il est daté du premier jour du premier exercice s'il est ouvert et non verrouillé, sinon du jour |
| R3877 | La balance n'a qu'un filtre : la période. | 277 | `rt/reports/+page.svelte:558-561` | retirer : évidence d'écran |
| R3878 | La balance a la même barre de groupes, avec sa propre mémoire ; hiérarchie et tous groupes ouverts par défaut. | 279-283 | `rt/reports/+page.svelte:307-311` ; `fe/reports/reports-grouping.ts:58` | garder |
| R3879 | Chaque groupe totalise les quatre colonnes ; totaux, contrôles et résultat reporté ne changent pas. | 283-288 | `rep/groupes.rs:1245-1270` ; `fe/reports/TrialBalanceView.svelte:100-163` | garder |
| R3880 | À la balance, un groupe mêlant comptes de débit et de crédit non nuls n'est pas montré : ses sous-groupes et ses comptes remontent d'un rang. | 292-297 | `rep/groupes.rs:1257-1264` ; `crates/kesh-core/assets/charts/pme.json` | corriger : garder la règle, avec un seul exemple du plan PME (classes 6 à 8) |
| R3881 | « 2 Passifs » reste un groupe à la balance. Au bilan, il n'est plus montré dès qu'un compte de capitaux propres a un solde. | 298-301 | `rep/groupes.rs:1262` | garder : une phrase, avec R3853 |
| R3882 | Un compte de groupe sans solde ni mouvement n'a pas de ligne propre. | 302-306 | `rep/groupes.rs:1251-1256` | retirer : cas rare sans conséquence |
| R3883 | Les exports PDF et CSV reprennent la présentation affichée des groupes. | 168-169, 308-309 | `rt/reports/+page.svelte:1051-1056` | renvoyer : sec:rapports-exports (bloc B) |
| R3884 | Chaque changement de présentation redemande le rapport au serveur ; un échec garde la présentation précédente. | 149-154 | `rt/reports/+page.svelte:358-376` | retirer : détail technique (journal d'audit : R3816) |

## Bloc B — Grand livre, devises, balance âgée, journaux, exports (R3890–R3979)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3890 | Le grand livre est l'extrait d'un compte : ouverture, une ligne par écriture, total des mouvements et clôture. | 313-320 | `fe/reports/GeneralLedgerView.svelte:526-669` ; `ftl:4281-4283` | corriger : supprimer les montants d'exemple et la comparaison avec le bilan |
| R3891 | La contrepartie d'une ligne, ce sont les autres comptes de la même écriture. | 320-323 | `fe/reports/GeneralLedgerView.svelte:553-600` | corriger : ne garder que ce mot ; les autres colonnes se lisent à l'écran |
| R3892 | Les colonnes « Justificatifs » et « Code TVA » ne paraissent que si une ligne affichée en a. | 321-322, 392-397 | `fe/reports/GeneralLedgerView.svelte:252-259` | corriger : une seule règle ; retirer l'ordre des colonnes et « comme avant » |
| R3893 | Choisir un exercice met Du et Au à ses bornes ; la période peut couvrir plusieurs exercices. | 326-329 | `rt/reports/+page.svelte:1488-1497, 1560-1578` | renvoyer : R3800 et R3808 |
| R3894 | Sans dates saisies, le grand livre reprend l'exercice des autres rapports ; des dates saisies restent. | 330-332 | `rt/reports/+page.svelte:1457-1469` | garder |
| R3895 | Au grand livre d'un compte de charges ou de produits, une ligne de clôture paraît à chaque fin d'exercice, et le solde repart de zéro. Un compte de bilan n'en a pas. | 332-338 | `rep/general_ledger.rs:844, 1106` ; `fe/reports/GeneralLedgerView.svelte:540-541, 637-639` | corriger : une phrase ; retirer les cas de tête et de fin de période |
| R3896 | La clôture d'un compte de charges ou produits est alors le solde du dernier exercice, non ouverture plus mouvements. | 339-345 | `rep/general_ledger.rs:1106-1120` | garder |
| R3897 | Sans compte choisi, « Générer » rend tous les comptes qui ont un mouvement ou un solde. | 346-347 | `rt/reports/+page.svelte:1617-1626` ; `rep/general_ledger.rs:999` | corriger : « mouvementés » omet les comptes à solde sans mouvement |
| R3898 | « Inclure les comptes sans mouvement » ajoute les comptes sans mouvement ni solde. | 348-349 | `rt/reports/+page.svelte:1599-1606` ; `ftl:4305` | ajouter |
| R3899 | Un compte choisi s'affiche de lui-même ; s'il manque une date, Kesh le dit et ne charge rien. | 347-350 | `rt/reports/+page.svelte:1439-1450, 1609-1615` ; `ftl:4307` | garder |
| R3900 | Un compte archivé figure s'il a un solde ou des mouvements, marqué « archivé ». | 351-353 | `rep/general_ledger.rs:480-512` ; `fe/reports/GeneralLedgerView.svelte:483-487` ; `rt/reports/+page.svelte:1590-1595` | corriger : les mouvements suffisent aussi |
| R3901 | « Solde contre nature » : le solde de clôture est du côté opposé à la nature du compte ; c'est une alerte. | 354-356 | `rep/general_ledger.rs:1145` ; `ftl:4291-4292` | garder |
| R3902 | Dans les rapports, un numéro de compte ouvre son grand livre sur la même période ; le Retour ramène au rapport. | 357-363 | `fe/reports/BalanceSheetView.svelte:180` ; `fe/reports/TrialBalanceView.svelte:130` ; `fe/reports/JournalReportView.svelte:112` ; `fe/reports/GeneralLedgerView.svelte:461-467, 588-593` | corriger : raccourcir ; retirer le soulignement, le rechargement, la liste des liens |
| R3903 | Ouvert sur une écriture, le grand livre la surligne et la centre, ou dit qu'elle n'a pas de ligne ici. | 364-370 | `fe/reports/GeneralLedgerView.svelte:121-127, 442-454` ; `ftl:5289` | corriger : une phrase ; retirer le style et les gestes qui retirent le surlignage |
| R3904 | Le numéro de pièce ouvre l'écriture ; le Retour du navigateur ramène à sa ligne. | 371-377 | `fe/reports/GeneralLedgerView.svelte:557-564` | corriger : retirer le second Retour et le bouton de la fiche |
| R3905 | Le grand livre affiche au plus 500 lignes par compte ; « Charger les 250 précédentes » ou « suivantes » donne le reste. | 378-383 | `rep/general_ledger.rs:87` ; `fe/reports/ledger-window.ts:10-26` ; `ftl:5290-5292` | garder |
| R3906 | Le code de lettrage d'une ligne ouvre son groupe. | 384-386 | `fe/reports/GeneralLedgerView.svelte:598-600` | renvoyer : sec:lettrage |
| R3907 | « Postes ouverts de ce compte », sur un compte lettrable, les montre au dernier jour de la période. | 386-390 | `fe/reports/GeneralLedgerView.svelte:500-510` ; `ftl:4289` | corriger : retirer le signe et l'égalité des totaux |
| R3908 | Lettrage et code TVA ne figurent pas dans les exports du grand livre. | 390-391, 396-397 | `rep/csv.rs:1041-1062` ; `rep/pdf.rs:2500-2545` | garder |
| R3909 | Le PDF répète l'en-tête du compte à chaque page, avec « À reporter » et « Report ». | 398-401 | `rep/pdf.rs:2520, 2685-2700` | garder |
| R3910 | Dans le CSV du grand livre, l'ouverture, les clôtures d'exercice, le total des mouvements et la clôture sont des lignes du tableau. | 401-405 | `rep/csv.rs:1080-1133, 1186-1200` | corriger : ajouter le total des mouvements ; retirer « additionnable », faux à cause de ce total (R3956) |
| R3911 | L'écran et l'impression du navigateur n'ont que les lignes chargées ; les exports les contiennent toutes. | 408-412 | `rt/reports/+page.svelte:1646-1652` ; `api/reports.rs:437-489` ; `ftl:5293` | garder |
| R3912 | Un compte en devise se lit en francs et dans sa devise ; un compte en francs ne change pas. | 416-422 | `rep/balance_sheet.rs:189-197` ; `fe/reports/GeneralLedgerView.svelte:602-616` | corriger : retirer « comme avant » et l'échappement CSV |
| R3913 | Le solde en devise suit les mêmes règles de cumul et de remise à zéro que le solde en francs. | 425-430 | `rep/general_ledger.rs:853-900` ; `rep/trial_balance.rs:278-288` | corriger : une phrase, sans la formule débit moins crédit |
| R3914 | Au grand livre, sous chaque ligne : montant en devise, cours par unité et solde en devise. | 431-435 | `fe/reports/GeneralLedgerView.svelte:602-616` ; `ftl:4299` | retirer : l'écran le montre |
| R3915 | Une réévaluation change le montant en francs seulement : elle n'a pas de montant en devise. | 435-436 | `ftl:4300` ; `rep/csv.rs:1140-1151` | garder |
| R3916 | « Solde contre nature » se juge sur le solde en francs. | 436-437 | `rep/general_ledger.rs:1145` | retirer : détail sans question d'utilisateur |
| R3917 | À la balance, une seconde ligne donne ouverture, mouvements et clôture en devise. | 438-439 | `fe/reports/TrialBalanceView.svelte:45-55, 143-150` | retirer : l'écran le montre |
| R3918 | Un compte nul en francs mais pas en devise reste listé. | 440-443 | `rep/balance_sheet.rs:388` ; `rep/trial_balance.rs:295-303` | garder |
| R3919 | Les totaux de la balance, du bilan et du résultat sont en francs seulement. | 444-446 | `rep/trial_balance.rs:386-391` ; `rep/csv.rs:414-426` | garder |
| R3920 | Le PDF et le CSV reprennent les montants en devise ; les colonnes précisent alors la devise. | 447-456 | `rep/pdf.rs:327-332` ; `rep/csv.rs:83-86, 1053-1062` | corriger : retirer noms de colonnes, version 0.23.0 et nombre de décimales |
| R3921 | Au journal, le montant en devise et le cours ne paraissent qu'à l'écran. | 457-458 | `fe/reports/JournalReportView.svelte:130-137` ; `rep/journal_report.rs:74, 151` | garder |
| R3922 | Décompte TVA, balance âgée, rapports analytiques, postes ouverts et lettrage restent en francs. | 459-461 | `rep/aged_receivables.rs:200-245` (aucune devise) | garder |
| R3923 | La balance âgée répartit le reste dû de chaque facture, TVA comprise, par client et par retard, à ce jour. La tranche suit l'échéance de la facture : un règlement partiel ne la rajeunit pas. | 472 | `rep/aged_receivables.rs:200-230` ; `svc/rapports.rs:183-195` | corriger : retirer « version 0.7 » et le commentaire sur le recouvrement |
| R3924 | Seules comptent les factures validées et non soldées. | — | `db/invoices.rs:425` ; `rep/aged_receivables.rs:217` | ajouter |
| R3925 | Colonnes : « Non échu » (ou sans échéance), 1-30, 31-60, 61-90 et plus de 90 jours. | 477 | `rep/aged_receivables.rs:200-212` ; `ftl:2747-2751` | corriger : une facture sans échéance compte en « Non échu » |
| R3926 | Pour comparer avec le compte clients du bilan, mettez *Au* à la date du jour. Les deux totaux diffèrent si ce compte porte autre chose que des factures, leurs règlements et leurs avoirs, un solde de départ par exemple. Ils diffèrent aussi si vous avez changé de compte clients. | 477 | `rep/aged_receivables.rs:200-230` ; `db/invoice_settlements.rs:811-827` (le règlement suit le compte de la vente) | corriger : ajouter la date ; garder le changement de compte clients ; retirer les versions |
| R3927 | Une ligne par client ; son nom ouvre ses factures. | 478 | `fe/reports/AgedReceivablesView.svelte:46-52` | retirer : l'écran le montre |
| R3928 | La balance âgée est consultable par tous ; seuls Comptable et Administrateur l'exportent, en CSV. | 479, 1315-1316 | `svc/rapports.rs:183-195` ; `rt/reports/+page.svelte:1742-1752` | garder |
| R3929 | Une facture aux rappels suspendus reste comptée. | 483 | `db/invoices.rs:425` (aucun filtre sur la suspension) | garder |
| R3930 | Une facture réglée en partie pèse son reste dû, dans la tranche de son échéance. | 483 | `rep/aged_receivables.rs:200-230` | renvoyer : R3923 (l'exemple chiffré est à retirer) |
| R3931 | Les journaux listent les écritures de la période par journal (Achats, Ventes, Banque, Caisse, OD), par date puis numéro. | 488 | `rep/journal_report.rs:110-116, 163` | corriger : « chronologique » omet le classement par journal |
| R3932 | Le numéro de compte ouvre son grand livre ; le numéro d'écriture ouvre sa fiche. | 488 | `fe/reports/JournalReportView.svelte:88-92, 112` | renvoyer : R3902 |
| R3933 | L'icône d'une écriture, au journal et au grand livre, ouvre ses justificatifs. | 490-491 | `fe/reports/JournalReportView.svelte:93-101` ; `fe/reports/GeneralLedgerView.svelte:568-578` | garder |
| R3934 | Justificatifs : PDF de la facture ou de l'avoir, et document de la facture fournisseur, achat comme règlement. | 490 | `rep/documents.rs:286-319` | garder |
| R3935 | L'écriture d'un règlement montre la ou les factures réglées. | 490 | `rep/documents.rs:295, 317` | garder |
| R3936 | L'écriture d'une transition de TVA montre la facture concernée. | 490 | `rep/documents.rs:345-355` | corriger : une phrase, sans la contre-passation |
| R3937 | L'écriture d'un décompte TVA montre les pièces de son dépôt. | 490 | `rep/documents.rs:320-333` | corriger : retirer le détail des versions et de l'annulation |
| R3938 | Les fichiers joints à l'écriture s'ajoutent aux autres justificatifs. | 490 | `rep/documents.rs:334` | renvoyer : sec:pieces-justificatives |
| R3939 | Une facture repassée en brouillon ou annulée sans PDF figé n'a pas de justificatif. | 490 | `rep/documents.rs:217-218` | garder |
| R3940 | Une facture dont le PDF n'est pas émis affiche « PDF pas encore émis » : l'ouvrir d'ici ne la fige pas. | 490 | `fe/reports/entry-documents.ts:50-63` ; `ftl:5282` | garder |
| R1926 | Si l'original d'une facture émise hors de Kesh manque, Kesh demande de le joindre depuis la facture. | 490 | `fe/reports/entry-documents.ts:216-224` ; `ftl:5283-5284` ; `rep/documents.rs:276-278` | corriger : la Consultation ne lit que « L'original de cette facture manque » |
| R3941 | Plusieurs justificatifs : leur liste paraît en haut, et un clic change le document affiché. | 490 | `fe/reports/EntryDocumentsViewer.svelte:62-83` | retirer : l'écran le montre |
| R3942 | La visionneuse se ferme par « Fermer », Échap ou un clic à côté ; elle est en lecture seule. | 491 | `fe/reports/EntryDocuments.svelte:135-139` | retirer : évident à l'écran |
| R3943 | Au journal et au grand livre, le code TVA d'une ligne s'affiche à l'écran, pas dans les exports. | 493-497 | `fe/reports/JournalReportView.svelte:33-37, 117-127` | corriger : une phrase, fondue avec R3892 ; retirer survol et lecteurs d'écran |
| R3944 | L'adresse de la page garde l'onglet, la période et la présentation, sauf pour les rapports par compte analytique. On peut la copier et la recharger. | 1296-1303 | `fe/reports/reports-url.ts:164-189` | corriger : deux phrases au plus ; retirer historique, flèches et rechargement |
| R3945 | Les rapports analytiques ne gardent dans l'adresse que leur onglet. | 1303-1304 | `fe/reports/reports-url.ts:168-172` | retirer : trop fin |
| R3946 | Un chargement interrompu par un autre rapport est abandonné puis relancé au retour. | 1304-1306 | — (non recherché : règle retirée) | retirer : détail de mise en œuvre |
| R3947 | Le menu « Rapports » ramène au bilan. | 1306-1307 | `rt/reports/+page.svelte:1169` ; `rt/+layout.svelte:175` | retirer : l'écran le montre |
| R3948 | PDF et CSV : bilan, résultat, balance, grand livre, journaux et rapports analytiques. | 1309-1314 | `rt/reports/+page.svelte:994-1079, 1716-1729` | garder |
| R3949 | Le décompte TVA s'exporte depuis sa page. | 1313-1314 | `rt/vat/+page.svelte:7` ; bloc E | renvoyer : sec:decompte-tva |
| R3950 | La balance âgée n'a qu'un CSV. | 1315-1316 | `rt/reports/+page.svelte:1734-1753` | renvoyer : R3928 |
| R3951 | À plat, l'export ne perd aucune ligne ; par groupes, un groupe fermé n'a qu'une ligne avec sa somme. | 1320-1323 | `api/reports.rs:437-489` ; `rep/csv.rs:153-160` | garder |
| R3952 | Le PDF abrège d'un « … » les textes trop longs ; le libellé d'un mouvement du grand livre reste entier. | 1323-1331 | `rep/pdf.rs:449-457, 1333, 1684, 1987` | corriger : retirer toutes les longueurs par profondeur |
| R3953 | Alignement des montants et accents du titre dans le fichier PDF. | 1331-1336 | `rep/pdf.rs:426-433, 590-592` | retirer : se voit dans le fichier, aucune question |
| R3954 | L'export du bilan, du résultat et de la balance suit l'écran : niveau, groupes et sous-totaux. | 1339-1345 | `rt/reports/+page.svelte:1069-1073` | garder |
| R3955 | Le paramètre d'API « detailLevel=flat » demande l'export à plat. | 1342-1344 | `svc/rapports.rs:234-237` | retirer : détail d'API (guide de l'API) |
| R3956 | Avant d'additionner une colonne d'un CSV, écartez les lignes de total et la ligne *ResultatNet*. Pour le bilan, le compte de résultat et la balance, décochez aussi *Hiérarchie des groupes* : sinon, un groupe répète les montants de ses comptes. | 1345 | `rep/csv.rs:414, 426, 465, 473, 551, 563, 568, 742, 1186-1200` | corriger : le chapitre ne vise que l'export groupé ; règle unique, à `sec:rapports-exports` |
| R3957 | Le PDF groupé indique le niveau imprimé et « détail ajusté à la main » le cas échéant. | 1347-1351 | `rep/pdf.rs:1461-1469` | retirer : se lit sur le PDF |
| R3958 | Retrait, gras et suffixes « (solde propre) » et « (comptes seuls) » des lignes groupées au PDF. | 1351-1358 | `rep/pdf.rs:1336, 1425-1470` | retirer : mise en page ; les suffixes sont expliqués au bloc A |
| R3959 | Les sous-titres de rôle des fonds propres ne s'impriment qu'à plat. | 1355-1357 | `rep/pdf.rs:1130-1137` | garder |
| R3960 | Le CSV groupé ajoute les colonnes Niveau et TypeLigne. | 1360-1371 | `rep/csv.rs:172-243, 585-594` | retirer : se lit dans le fichier |
| R3961 | Les montants s'arrondissent au centime à l'écriture : un sous-total peut différer d'un centime de la somme des lignes. | 1373-1376 | `rep/csv.rs:53-58` ; `rep/groupes.rs` (sommes exactes) | corriger : une phrase, sans exemple chiffré |
| R3962 | Pour préparer des comptes annuels, exportez *Tous les comptes* ou à plat, jamais un rapport replié. La mise en forme légale reste à faire hors de Kesh. | 1378-1383 | `rep/income_statement.rs:30-52` ; `rep/groupes.rs:361-390` ; conseil | corriger : l'export à plat n'est pas non plus un compte annuel (R3832, R3843) |
| R3963 | Dans un CSV, une cellule de texte commençant par =, +, - ou @ reçoit une apostrophe ; les montants restent intacts. | 1386-1394 | `kcore/csv.rs:34-54` ; `rep/csv.rs:37-43` | corriger : une phrase ; retirer l'historique de version |
| R3964 | Les titres et les colonnes des PDF et des CSV de rapport sont en français, quelle que soit votre langue. Les noms de vos comptes restent tels que saisis. | — | `api/reports.rs:1055-1072` ; `rep/csv.rs:414-426` | ajouter |

## Bloc C — Paramètres TVA, activités, parts, codes TVA (R3980–R4069)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R3980 | « Paramètres → TVA », réservé à l'Administrateur : l'assujettissement et le réglage de chaque année civile. | 501 | `rt/settings/vat/+page.ts` ; `src/lib.rs:407-417` ; `ftl:5754` | garder |
| R3981 | Sans inscription, ou sans année réglée, la société est non assujettie. | 501, 512 | `core/vat_settings.rs:598-617` | renvoyer : R3992 |
| R3982 | Une inscription porte le premier et le dernier jour assujetti (inclus, vide si en cours) et le numéro TVA. | 503 | `core/vat_settings.rs:587-594` ; `ftl:5788-5790` | garder |
| R3983 | Le numéro TVA est un numéro CHE valide ; l'IDE de la société est proposé à la création. | 503 | `core/vat_settings.rs:943-946` ; `fe/vat-settings/VatSettingsScreen.svelte:222` ; `kcore/types/che_number.rs:69-74` | corriger : retirer le suffixe par langue et la correction ultérieure de l'IDE |
| R3984 | La fin d'une inscription ne peut précéder son début, et deux inscriptions ne se chevauchent pas. | 503, 514 | `core/vat_settings.rs:937-942, 1435-1443` ; `ftl:5844` | corriger : ajouter la borne début/fin |
| R3985 | La période fiscale est l'année civile, même si l'exercice est décalé. | 505 | `core/vat_settings.rs:331-345` | garder |
| R3986 | Méthode : effective, taux de la dette fiscale nette (TDFN) ou taux forfaitaire. | 507 | `core/vat_settings.rs:305-311` | garder |
| R3987 | Kesh n'offre le taux forfaitaire qu'aux sociétés de type Association ; la loi l'ouvre aussi à d'autres. | 507, 514, 545 | `api/vat_settings.rs:466-476` ; `core/vat_settings.rs:1289-1298` ; `ftl:5801` | garder |
| R3988 | Périodicité : effective mensuelle, trimestrielle ou annuelle ; TDFN semestrielle ou annuelle ; forfaitaire, les quatre. | 508 | `core/vat_settings.rs:212-227` | garder : la périodicité forfaitaire autre qu'annuelle est « à confirmer » (ftl:5827) |
| R3989 | Mode : contre-prestations convenues ou reçues ; en mode reçu, date d'autorisation et référence de l'AFC. | 509 | `core/vat_settings.rs:884-918` ; `ftl:5795-5796` | garder |
| R3990 | Les champs de l'autorisation sont refusés en mode convenu ; la référence a au plus 64 caractères. | 514 | `core/vat_settings.rs:877, 897-916` | corriger : ajouter la borne de 64 |
| R3991 | Deux conventions. *Prix saisis TVA comprise* : proposée à la saisie d'une facture fournisseur et suivie par l'assistant TVA des écritures, sans effet sur vos factures. *Arrondir l'impôt dû aux 5 centimes* : arrondit le solde du décompte, en votre faveur. | 510 | `core/vat_assistant.rs:306-310` ; `fe/supplier-invoices/SupplierInvoiceForm.svelte:412-414` ; `core/vat_form.rs:1328, 1523-1524` ; `ftl:5797-5798` | corriger : dire l'effet de chacune |
| R3992 | Une date est assujettie si une inscription la couvre et que son année est réglée. | 512 | `core/vat_settings.rs:598-617` ; `ftl:5754` | garder |
| R3993 | La colonne « Couverture » dit si les inscriptions couvrent l'année : entière, partielle ou aucune. | 512 | `core/vat_settings.rs:424-448` ; `ftl:5820-5822` | retirer : l'écran le montre |
| R3994 | L'année a quatre chiffres. | 514 | `svc/parametres.rs:15-23` ; `fe/vat-settings/VatSettingsScreen.svelte:294-296` | retirer : évident à la saisie |
| R1887 | Une année avec une période déposée ne change plus de méthode, périodicité, mode, autorisation ni couverture. | 514 | `core/vat_settings.rs:352-356, 1282-1288, 1444-1450` ; `ftl:5845` | corriger : la date et la référence AFC sont aussi figées ; ajouter que l'année ne se supprime pas ; les deux conventions restent modifiables |
| R3995 | Avant d'enregistrer, Kesh montre les avertissements : exception (motif exigé), à vérifier, à savoir. | 516-520 | `api/vat_settings.rs:492-505` ; `ftl:5817-5819` | garder |
| R3996 | Un motif est exigé pour s'écarter d'une règle ; il a au plus 500 caractères. | 518 | `api/vat_settings.rs:55, 380-386, 501-502` | corriger : ajouter la borne de 500 |
| R3997 | Un motif est exigé pour changer trop tôt : trois périodes avant de passer à la TDFN (durée à confirmer), trois avant de revenir au décompte annuel, une dans les autres cas. Si une année précédente n'est pas réglée dans Kesh, il dit seulement « à vérifier ». Le mode reçu sans date d'autorisation demande aussi un motif. | 518 | `core/vat_settings.rs:229-256, 489-493, 1040-1069, 1105-1117, 1164-1170` ; `ftl:5831` | corriger : donner les durées en une phrase |
| R3998 | Changer la méthode, la périodicité ou le mode d'une année commencée, ou supprimer cette année, demande un motif : un réglage prend effet au 1er janvier. | 518 | `core/vat_settings.rs:359-363, 1322-1333` ; `ftl:5836` | corriger : dire quels réglages ; la suppression compte aussi, la création non |
| R3999 | « À vérifier » : seuils de chiffre d'affaires, délai d'annonce de 60 jours, conditions annuelle et mensuelle, seuil de libération. | 519, 522 | `core/vat_settings.rs:1070-1080, 1122-1163, 1485-1491` ; `ftl:5824-5841` | corriger : une phrase, avec « les seuils sont à l'état 2025, à confirmer » |
| R4000 | « À savoir » : année non couverte ou partiellement, années sans réglage, transition que Kesh ne propose pas. | 520 | `core/vat_settings.rs:1089-1097, 1171-1183, 1473-1483` | corriger : « écritures de transition pas encore proposées » ne vaut que pour certains changements ; retirer la limite de cinquante |
| R4001 | Un écart déjà enregistré ne redemande pas de motif. | 522 | `core/vat_settings.rs:1218-1224` | retirer : détail |
| R4002 | Chaque enregistrement est inscrit au journal d'audit, « Réglage TVA modifié », avec l'avant, l'après et le motif. | 524 | `api/vat_settings.rs:508-567` ; `ftl:5847` | corriger : une phrase |
| R4003 | Le formulaire d'année s'ouvre dans un panneau de la page ; inscriptions et suppressions dans une fenêtre. | 526 | `fe/vat-settings/VatSettingsScreen.svelte:194-204` | retirer : se voit à l'écran |
| R4004 | Supprimer le réglage d'une année rend non assujetties les dates qu'il couvrait. | — | `ftl:5802` ; `core/vat_settings.rs:598-617` | ajouter |
| R4005 | Si le mode change d'une année à l'autre, le bouton « Transition » ouvre la transition proposée. | 528 | `fe/vat-settings/VatSettingsScreen.svelte:131-145, 331-335, 569-578` ; `ftl:7799-7800` | renvoyer : sec:recu-transition |
| R4006 | Les activités servent aux années en TDFN ou au taux forfaitaire ; on peut les créer avant de régler l'année. | 530 | `ftl:7491` ; `fe/vat-settings/VatSettingsScreen.svelte:616` | garder |
| R4007 | Une activité porte le numéro de l'AFC (cinq chiffres, ou T et quatre chiffres) et un libellé de 128 caractères au plus. | 532 | `core/vat_activities.rs:30, 72-86` ; `ftl:7525` | corriger : un code T inconnu de la norme est refusé |
| R4008 | Le numéro d'une activité employée ne change plus. | 532 | `fe/vat-activities/VatActivitiesSection.svelte:1113` ; `db/vat_activities.rs:35-37` ; `ftl:7527` | garder |
| R4009 | Un numéro déjà pris est refusé. | 537 | `api/vat_activities.rs:650-655` ; `ftl:7582` | garder |
| R4010 | Les activités inactives se voient en cochant « Afficher les activités inactives ». | 532 | `fe/vat-activities/VatActivitiesSection.svelte:644` ; `ftl:7496` | retirer : l'écran le montre |
| R4011 | Désactiver une activité laisse ses codes actifs et ses lignes comptées ; elle n'est plus proposée ailleurs. | 533 | `ftl:7540` ; `api/vat_activities.rs:1139` | corriger : raccourcir |
| R4012 | Une activité employée ne se supprime pas : Kesh propose de la désactiver. | 533, 537 | `api/vat_activities.rs:667-670` ; `ftl:7537, 7584` | garder |
| R4013 | Chaque activité a un taux net par année civile : de plus de 0 à 100, deux décimales au plus. | 534 | `core/vat_activities.rs:131-148` ; `ftl:7557-7559` | corriger : ajouter le maximum de 100 ; retirer virgule ou point et les champs évidents |
| R4014 | La méthode « taux forfaitaire » n'est offerte que si l'année est au taux forfaitaire. | 534 | `fe/vat-activities/VatActivitiesSection.svelte:385-390` | retirer : l'écran ne propose que le possible |
| R4015 | « Taux propre » est coché d'office ; décochez si l'AFC applique le taux d'une autre activité. | 535 | `fe/vat-activities/VatActivitiesSection.svelte:414` ; `ftl:7550` | garder |
| R4016 | Kesh ne calcule aucun taux net : il enregistre celui que l'AFC a accordé. | 535, 553 | `ftl:7633` | garder |
| R4017 | Un taux d'une autre méthode que celle de l'année s'enregistre avec un avis. Le décompte reste bloqué tant que le taux de la bonne méthode manque. | 536 | `core/vat_form.rs:1090-1098` ; `ftl:6125` | corriger : « sans blocage » ne vaut qu'à la saisie |
| R4018 | Un code technique impose le taux de la norme ; un autre taux est refusé. | 537 | `core/vat_activities.rs:150-161` ; `ftl:7585` | garder |
| R4019 | Changer un taux après un dépôt n'est pas refusé : Kesh avertit que l'écart se reprend par rectificatif ou concordance annuelle. | 537 | `api/vat_activities.rs:494-514` ; `ftl:7614` | corriger : le chapitre omet l'avertissement |
| R4020 | À la création d'une activité, Kesh propose ses codes de vente ; rien n'est créé sans confirmation. | 538 | `ftl:7567, 7576` ; `api/vat_activities.rs:15-17, 585-600` | corriger : réduire à deux phrases (taux normal coché, « Proposer les codes ») |
| R4021 | La confirmation est tout ou rien ; les codes de vente rattachés deviennent employés. | 538 | `api/vat_activities.rs:1122-1200` ; `db/vat_codes.rs:52` | corriger : retirer le détail des cases et des attributs figés (voir R4050) |
| R4022 | Le taux net est annuel : un changement en cours d'année n'est pas géré. | 543 | `ftl:7553` ; `core/vat_activities.rs:131-135` | garder |
| R4023 | Le taux forfaitaire se règle, se saisit et se facture, mais son décompte n'est pas servi. | 544 | `core/vat_form.rs:716-717` ; `core/vat_settlement.rs:178-183` | garder : au tableau par méthode ; retirer « dans une version ultérieure » |
| R4024 | Les écritures de transition d'un changement de méthode se passent à la main. | 546 | `core/vat_settings.rs:1089-1097` ; `ftl:5837` | corriger : une phrase ; retirer l'interprétation juridique sur débiteurs et stocks, ou la garder en une ligne « à confirmer » |
| R4025 | En TDFN, Kesh ne passe pas l'écriture du décompte : saisissez-la à la main. | 547 | `core/vat_settlement.rs:178-183` ; `src/lib.rs:902` | corriger : « depuis le décompte déposé » est obscur |
| R4026 | Les exportations facturées s'écrivent sans activité et se rattachent après coup. | 548 | `ftl:7643` ; chapitre des écritures | renvoyer : sec:code-tva-lignes |
| R4027 | Limites du décompte TDFN en reçu, du XML d'avant 2025 et des anciens taux. | 549-550 | blocs E et F | renvoyer : sec:decompte-tva-tdfn et sec:depot-tva |
| R4028 | « Parts des activités » montre, pour information, la part TVA comprise de chaque activité sur trois années civiles closes. | 553, 556 | `svc/parts_activites.rs:146, 192, 221` ; `ftl:7633` | corriger : l'année en cours s'affiche « Provisoire » et ne compte pas ; retirer les articles abrogés |
| R4029 | Les parts ne se calculent qu'en TDFN ou au taux forfaitaire. | 553 | `ftl:7632` ; `fe/vat-activities/VatActivitySharesPanel.svelte:149` | retirer : la phrase de l'écran le dit |
| R4030 | La base compte les ventes des activités, les exportations et exonérées (ch. 220) et la procédure de déclaration (ch. 225). | 555 | `core/vat_activity_shares.rs:8-11, 246-253` | corriger : une phrase ; retirer la liste des chiffres exclus et les références |
| R4031 | Une exportation non rattachée à une activité reste « non ventilée » ; rattachez aussi ses avoirs et soldes. | 555 | `ftl:7643` ; `core/vat_activity_shares.rs:248` | corriger : raccourcir |
| R4032 | En TDFN, une activité sans taux propre qui dépasse 10 % pendant trois années closes de suite, toutes en TDFN, doit demander son taux. | 557 | `core/vat_activity_shares.rs:207-208, 250-270, 328-345` ; `ftl:7624` | corriger : plus de 10 % dans chacune des trois années |
| R4033 | Un taux propre resté sous 10 % trois ans devient caduc : annoncez-le à l'AFC. | 557 | `core/vat_activity_shares.rs:338` ; `ftl:7625, 7634` | corriger : retirer le détail de la certitude et des activités additionnées |
| R4034 | Activité nouvelle, hausse brusque de 25 % et passage à la TDFN restent à apprécier par vous. | 558 | `core/vat_activity_shares.rs:173-226` (deux avertissements seulement) | garder |
| R4035 | L'écran est réservé à l'administrateur ; la route d'API des parts se lit à tout rôle. | 559 | `src/lib.rs:1677` | retirer : détail d'API |
| R4036 | « Paramètres → Codes TVA », réservé à l'administrateur. | 1003 | `rt/settings/vat-codes/+page.ts` ; `src/lib.rs:372-381` | garder |
| R4037 | Un code dit la nature d'une opération pour le décompte : genre et chiffre ; le taux vient de sa catégorie à la date. | 1003-1009 | `core/vat_codes.rs:84-91, 355-366` | corriger : raccourcir |
| R4038 | Le chiffre des ventes imposables et des acquisitions suit le taux à la date : 302, 312, 342, 382 avant 2024, puis 303, 313, 343, 383. Une vente à l'ancien taux garde le chiffre de l'ancien taux. | 1011-1024 | `core/vat_chiffres.rs:29-46, 117-129` ; `core/vat_form.rs:2723-2736` (ventes seulement) | corriger : raccourcir ; la règle de l'ancien taux ne vaut que pour les ventes ; limite des acquisitions : R4174 |
| R4039 | Une TVA à un taux qui ne correspond pas à la date est signalée au décompte, sans blocage. | 1024-1026 | `core/vat_form.rs:2829` ; `ftl:6120, 6546` | renvoyer : sec:decompte-tva |
| R4040 | Trois régimes à 0 % : exonéré (220), exclu (230), hors champ (900, 910) ; 221, 225 et 280 sont aussi sans impôt. | 1028-1042 | `core/vat_codes.rs:673-736, 880-897` | corriger : fondre avec la liste du jeu (R4055) |
| R4041 | La liste se classe par genre ; les codes inactifs s'affichent par une case à cocher. | 1044-1051 | `rt/settings/vat-codes/+page.svelte:69-71, 253-254` | retirer : l'écran le montre |
| R4042 | Code de 16 caractères au plus et libellé de 128 ; au moins une méthode de décompte. | 1054-1055 | `fe/vat-codes/vat-codes.validate.ts:18` ; `core/vat_codes.rs:271, 448-450` ; `ftl:5701-5709` | garder |
| R4043 | La catégorie de taux est exigée pour les ventes imposables, 205, 235, l'impôt préalable chiffré, les acquisitions et 415. | 1055, 1061-1067 | `core/vat_codes.rs:355-366` | corriger : une phrase, l'écran ne propose que les chiffres admis |
| R4044 | La part déductible, de 0 à 100 avec deux décimales, ne se saisit que pour l'impôt préalable et les acquisitions. | 1067-1069 | `core/vat_codes.rs:451-461` ; `api/vat_codes.rs:369` | corriger : pas pour l'achat sans impôt préalable |
| R4045 | « Autoliquidation par le preneur » ne se coche que pour une vente sans taux aux chiffres 220 ou 221. | 1055-1059, 1188-1192 | `core/vat_codes.rs:469-482` ; `ftl:7286` | garder |
| R4046 | Cet attribut propose la case sur les factures à ce code ; il ne change ni les factures écrites ni le décompte. | 1059-1061, 1193-1196 | `fe/invoices/reverse-charge.ts:9-37` ; `ftl:7286` | corriger : une phrase ; renvoyer à sec:pied-mentions-pdf |
| R4047 | Une équivalence désigne le code à employer pour une méthode de décompte non couverte. | 1069-1076 | `ftl:5674` | corriger : une phrase ; retirer l'ordre des listes |
| R4048 | « Désactiver » retire un code des propositions ; « Supprimer » n'efface qu'un code sans emploi. | 1076-1078 | `rt/settings/vat-codes/+page.svelte:340-351` ; `api/vat_codes.rs:1192` | garder |
| R4049 | Un code déjà pris est refusé. | 1078-1079 | `api/vat_codes.rs:1036, 1114` ; `src/errors.rs:6558` | garder |
| R4050 | Un code employé ne change plus de genre, chiffre, catégorie, méthodes ni activité ; le reste se modifie. | 1129-1134 | `api/vat_codes.rs:1122-1129` ; `ftl:5664` | garder |
| R4051 | Employé : par un autre code, un compte, une écriture, un article ou une ligne de facture, d'avoir ou d'achat. | 1129-1131 | `db/vat_codes.rs:52-63` | garder |
| R4052 | Un code d'activité est une vente au taux légal, sans chiffre, valable en TDFN et forfaitaire seulement. | 1081-1087 | `core/vat_codes.rs:483-489` ; `ftl:7591` | corriger : retirer la colonne et le comportement du dialogue |
| R4053 | Une vente au taux légal valable en TDFN ou au forfaitaire exige une activité. | 1087-1090 | `core/vat_codes.rs:490-493` ; `ftl:7594` | garder |
| R4054 | « Installer le jeu suisse » ajoute les codes et les taux 2018-2023 qui manquent. Ce que vous avez déjà reste tel quel, aux deux exceptions de R4056 près. | 1136-1137, 1164-1165 | `db/vat_codes.rs:660-662, 681-745` ; `ftl:5648` | corriger : « sans toucher aux existants » a deux exceptions |
| R4055 | Le jeu compte trente et un codes, groupés par ventes, diminutions, ventes non soumises, acquisitions, achats, corrections, hors contre-prestation. | 1137-1162 | `core/vat_codes.rs:603-898` (31 codes recomptés, chacun vérifié) | corriger : un tableau des codes et chiffres, sans les explications |
| R4056 | Relancer l'installation change deux choses. OPTION, si vous ne l'avez pas modifié, ne vaut plus qu'en méthode effective. Les anciens codes APSETR et APSETRRED restés sans chiffre sont désactivés. | 1165-1170, 1177-1181 | `db/vat_codes.rs:681-745` ; `ftl:5648` | corriger : une phrase ; après une mise à jour, l'administrateur relance l'installation |
| R4057 | L'option (205) n'est admise qu'en méthode effective ; en TDFN ou forfaitaire, la facture est refusée. | 1170-1177 | `core/vat_codes.rs:632-643` ; `core/vat_lines_documents.rs:86-101` ; `ftl:7129` | corriger : raccourcir ; garder la limite des art. 21 al. 2 en une ligne « demandez à votre fiduciaire » |
| R4058 | L'assistant de démarrage et la démonstration installent le jeu d'office. | 1183-1184 | `api/onboarding.rs:1275` ; `crates/kesh-seed/src/lib.rs:435` | garder |
| R4059 | Sociétés antérieures : installer ou relancer l'installation pour recevoir PSETRUE et le reste. | 1184-1186 | `db/vat_codes.rs:659-679` | retirer : historique de version ; R4054 et R4056 suffisent |
| R4060 | Les taux installés sont ceux de 2018 à 2023 : 7,7 %, 3,7 %, 2,5 % et le taux nul. | 1198-1202 | `core/vat_codes.rs:955-1000` | garder |
| R4061 | Les méthodes et le contenu de certains codes sont des réglages de départ, à confirmer avec votre fiduciaire. | 1205-1212 | `core/vat_codes.rs:603-898` (contenu du jeu) ; conseil | corriger : deux phrases, sans la liste par code |
| R4062 | Les chiffres déduits du taux sont tenus par Kesh ; à confirmer contre le formulaire de l'AFC. | 1212-1215 | `core/vat_chiffres.rs:38-46` | corriger : fondre avec R4038 |
| R4063 | Le champ code TVA se cherche par nom, description, code, chiffre ou activité, sans égard aux accents. | 1117-1122 | `fe/vat-codes/vat-code-select.ts:415-438` | corriger : une phrase |
| R4064 | Il propose en tête les codes actifs adaptés au compte et à la méthode ; le reste est sous « Autres codes… ». | 1108-1116 | `fe/vat-codes/vat-code-select.ts:72-77, 271-315` | corriger : retirer le détail par type de compte |
| R4065 | Un code enregistré devenu inactif ou hors méthode reste affiché, marqué. | 1114-1116 | `fe/vat-codes/vat-code-select.ts:303-314` | garder |
| R4066 | Chaque code s'affiche avec son nom, son taux et son chiffre à la date ; un code d'activité avec son activité. | 1092-1106 | `fe/vat-codes/vat-code-select.ts:337-412` | retirer : l'écran le montre |
| R4067 | Si les activités n'ont pas pu être lues, le champ le signale. | 1101-1104 | `ftl:7598` | retirer : cas rare que l'écran dit |
| R4068 | Au clavier : flèche bas, Entrée, Échap et Tab. | 1123-1126 | `fe/vat-codes/VatCodeSelect.svelte:242-265` | retirer : comportement ordinaire d'une liste |
| R4069 | Libellé et description d'un code du jeu suivent la langue de l'interface ; le code ne change pas. | 1048-1050 | `db/vat_codes.rs:664-667` | garder |

## Bloc D — Contre-prestations reçues, changement de mode, limites (R4070–R4159)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4070 | En contre-prestations reçues et en méthode effective, la TVA d'une vente est due à l'encaissement, l'impôt préalable se déduit au paiement. | 564 | `core/vat_lines_documents.rs:251-253` ; `core/vat_form.rs:723-724` | corriger : préciser la méthode |
| R4071 | La TVA d'importation n'attend pas le paiement : Kesh la compte à la date de l'écriture. Datez la pièce dans la période de la décision de taxation. | 564 | `core/vat_received.rs:197-200` | corriger : Kesh ne connaît pas la date de la décision |
| R4072 | En contre-prestations reçues et en méthode effective, valider une facture client ou fournisseur met la TVA sur un compte différé jusqu'au règlement. | 564 | `db/vat_received.rs:200` | corriger : un avoir ne diffère rien : il suit la vente (R4085, R4086) |
| R4073 | Renseignez la date d'autorisation de l'AFC. Sans elle, Kesh demande un motif quand vous passez l'année en mode reçu, une seule fois. | 564 | `core/vat_settings.rs:1164-1170, 1218-1224, 1503` ; `api/vat_settings.rs:501-503` | corriger : « sans bloquer » est faux : le motif est exigé |
| R4074 | Chaque rôle (« TVA due sur créances ouvertes », « Impôt préalable sur dettes ouvertes ») exige un seul compte actif, imputable, en CHF. | 566 | `db/vat_received.rs:43-45` ; `core/vat_received.rs:123-135` | garder |
| R4075 | Une facture fournisseur avec acquisition demande les deux comptes ; une pièce sans TVA n'en demande aucun. | 566 | `core/vat_received.rs:185-216` | garder |
| R4076 | Paramètres TVA montre le bloc « Comptes différés » dès qu'une année en méthode effective est en reçu : compte retenu, manque ou doublon. | 568 | `fe/vat-settings/VatSettingsScreen.svelte:215` | garder |
| R4077 | Choisir le mode reçu pour une année en méthode effective montre les mêmes avertissements avant l'enregistrement, sans bloquer. | 568 | `fe/vat-settings/VatSettingsScreen.svelte:701-702` | corriger : seulement en méthode effective |
| R4078 | Liens ouverts dans un nouvel onglet ; un rôle corrigé n'apparaît qu'après réaffichage. | 568 | `fe/vat-settings/VatDeferredAccounts.svelte:104` | retirer : évidence d'écran et rafraîchissement |
| R4079 | Les fiches et formulaires de facture, d'avoir (et « Créer un avoir ») et de facture fournisseur portent la mention « Contre-prestations reçues ». | 570-574 | `fe/vat-settings/VatReceivedNotice.svelte:84` | garder |
| R4080 | La mention d'une facture fournisseur ne paraît qu'en méthode effective. | 574 | `fe/vat-settings/vat-received.ts:52-61` | garder |
| R4081 | L'avoir d'une vente écrite en reçu porte la mention même daté d'une année en convenu. | 573 | `fe/vat-settings/VatReceivedNotice.svelte:76` | garder |
| R4082 | La mention n'est ni dans les listes ni sur le PDF émis, et ne décrit pas l'écriture déjà passée. | 576 | `fe/vat-settings/VatReceivedNotice.svelte:76` | retirer : évidence d'écran |
| R4083 | Sans compte du rôle, ou avec plusieurs, la validation d'une facture ou facture fournisseur est refusée, rien n'est écrit, le rôle est nommé. | 578 | `ftl:5558-5559, 6257` | garder : l'avoir reprend le compte de sa vente, seules les factures sont refusées (corrigé le 2026-12-29, revue de la 77-12d) |
| R4084 | Sous le refus, un lien ouvre le Plan comptable ; l'Administrateur a aussi un lien vers Paramètres TVA. | 578 | `fe/vat-settings/VatDeferredRefusalLinks.svelte:28` | retirer : évidence d'écran |
| R4085 | L'avoir d'une vente écrite en reçu solde la TVA encore en attente sur le compte différé de la vente, quelle que soit sa date. | 580 | `db/credit_notes.rs:21-24, 636-645` | garder |
| R4086 | L'avoir d'une vente écrite en convenu, daté d'une année en reçu, corrige la TVA due. | 580 | `db/credit_notes.rs:21-30, 636-645` | garder |
| R4087 | Si une transition porte sur la facture, l'avoir corrige la TVA là où la transition l'a mise. | 580 | `db/credit_notes.rs:784` | renvoyer : R4146 |
| R4088 | En TDFN ou au taux forfaitaire, une année en reçu n'est pas comptée : les pièces s'écrivent sans code TVA, avec un avertissement. | 582 | `core/vat_lines_documents.rs:251` ; `ftl:7173` | garder |
| R4089 | Passer de convenu à reçu (ou l'inverse), en méthode effective les deux années, demande une correction des pièces ouvertes au 31 décembre (art. 106 OTVA). | 586 | `svc/transition_tva.rs:129` | garder |
| R4090 | Kesh propose la correction et n'écrit qu'à la confirmation : une écriture par pièce au 1er janvier, journal des opérations diverses. | 586 | `db/vat_mode_transitions.rs:2271-2302` | garder |
| R4091 | Convenu vers reçu : la TVA de la part encore due quitte la TVA due pour le compte différé ; l'impôt préalable est repris de même. | 590-595 | `ftl:7693` | garder |
| R4092 | Reçu vers convenu : la TVA différée restante est imposée et déduite au 1er janvier ; les règlements suivants ne déclarent plus rien. | 594 | `ftl:7694` | garder |
| R4093 | La proposition se lit dès que les deux années sont réglées, se confirme dès le 1er janvier de la nouvelle année. | 597 | `svc/transition_tva.rs:135` | garder |
| R4094 | Si la proposition a changé depuis son affichage, la confirmation est refusée : relisez, confirmez de nouveau. | 597 | `api/vat_mode_transitions.rs:170` | garder |
| R4095 | Une transition ne se confirme qu'une fois par année, sauf si toutes ses écritures ont été contre-passées. | 597 | `api/vat_mode_transitions.rs:153` ; `db/vat_mode_transitions.rs:523-527` | corriger : elle se propose alors de nouveau (R4128) |
| R4096 | Kesh ne propose pas les corrections d'un changement de méthode (TDFN, taux forfaitaire). | 597 | `ftl:7671` | garder |
| R4097 | Confirmer en retard est permis : chaque période porte ce qu'elle aurait porté si on avait confirmé le 1er janvier. | 599 | `db/vat_mode_transitions.rs:1565-1577` | garder |
| R4098 | La correction vise les factures encore dues à la fin de la première période de décompte, même réglées depuis. | 599 | `svc/transition_tva.rs:227` | garder |
| R4099 | Chaque règlement, solde ou avoir déjà enregistré, daté d'après la première période, reçoit une régularisation à sa date. | 601 | `db/vat_mode_transitions.rs:2128-2133` ; `ftl:7750` | corriger : les gestes saisis après la confirmation n'en ont pas besoin |
| R4100 | Par règlement, un arrondi de transition peut déplacer un ou deux centimes d'une période à l'autre ; le total est exact. | 601 | `core/vat_mode_transition.rs:816-850` ; borne reprise du chapitre, non prouvée au code | garder : une phrase commune avec R4104 et R4124 |
| R4101 | Si une régularisation tombe dans une période déposée ou sans exercice ouvert, un administrateur la rouvre ou l'exercice est créé d'abord. | 603 | `svc/transition_tva.rs:200` ; `ftl:7721-7722` | corriger : ajouter « aucun exercice ouvert » à la date ; l'exercice clôturé se rouvre ou se crée |
| R4102 | Un verrou de période couvrant une régularisation n'est pas annoncé dans l'aperçu : la confirmation est alors refusée, rien n'est écrit. | 603 | `db/vat_mode_transitions.rs:2288-2302` (écriture ordinaire, donc soumise au verrou) ; `svc/transition_tva.rs:181-201` (aucun blocage annoncé) | garder |
| R4103 | Annuler un règlement régularisé contre-passe aussi sa régularisation, et Kesh le dit. | 605 | `db/vat_mode_transitions.rs:1916` | garder |
| R4104 | L'annulation d'une transition peut changer les chiffres 200 et 235 sans changer la TVA due. | 605 | `db/vat_mode_transitions.rs:1856` | garder : une phrase commune avec R4100 et R4124 |
| R4105 | Annuler après confirmation un règlement de la première période ou d'avant n'est pas corrigé : Kesh avertit. Contre-passez alors toute la transition et confirmez-la de nouveau. Vers le mode convenu, suivez R4155 et R4156. | 607 | `db/vat_mode_transitions.rs:2595-2625` ; `ftl:7293` | corriger : le remède diffère selon le sens |
| R4106 | Une facture réglée, soldée ou annulée par un avoir pendant une période en TDFN, au taux forfaitaire ou hors inscription n'est pas corrigée. Le motif donne le montant s'il y en a un à vérifier. | 609 | `core/vat_mode_transition.rs:654-657` ; `ftl:7705-7709` | corriger : « réglée » ne suffit pas |
| R4107 | Convenu vers reçu : encaissée, rien à faire ; soldée par escompte, perte ou avoir, TVA déclarée en trop, à corriger. | 611-612 | `core/vat_mode_transition.rs:654` ; `ftl:7706` | garder |
| R4108 | Reçu vers convenu : encaissée, une part de TVA n'est dans aucun décompte, à vérifier ; soldée sans argent ou avoir, rien à déclarer. | 613-614 | `core/vat_mode_transition.rs:655` ; `ftl:7709` | garder |
| R4109 | Si un autre règlement de la facture date d'une transition contre-passée depuis, faites vérifier : le motif n'en tient pas compte. | 616 | `core/vat_mode_transition.rs:629-650` (seules les régularisations de la proposition comptent) | garder : limite déclarée, une phrase |
| R4110 | Une perte ou un escompte sur une facture qui a aussi une part sans impôt déplace les chiffres 200, 220 et 289, non la TVA due. Faites vérifier. | 620 | chapitre l. 620 (limite déclarée) ; effet sur les chiffres non établi au code | garder : une phrase ; sans numéro de chiffre si l'étape 0 ne les établit pas |
| R4111 | Perte, escompte ou avoir sans code TVA : la TVA de la régularisation reste au décompte ; du convenu au reçu, TVA due trop élevée, à vérifier. | 621 | `db/diminutions_tva.rs:52, 99` ; `core/vat_mode_transition.rs:816-850` | garder |
| R4112 | Deux transitions sur une même facture se confirment dans l'ordre des années ; Kesh refuse sinon et nomme l'année et les factures. | 624 | `svc/transition_tva.rs:315` | garder |
| R4113 | Si une année plus récente est déjà passée : contre-passez ses écritures, confirmez l'ancienne, puis la récente. | 624 | `ftl:7677, 7724` | garder |
| R4114 | Sans facture commune, l'ordre est libre ; Kesh signale seulement l'année non passée. | 624 | `ftl:7725` | garder |
| R4115 | Une pièce sans code TVA est listée non corrigée : recodez-la d'abord, sauf dans une année en contre-prestations reçues (R4116). | 626 | `core/vat_mode_transition.rs:738-742` ; `ftl:7701-7702` | corriger : le recodage y est refusé |
| R4116 | Sans code dans une année en reçu, le recodage la refuse : corrigez par une écriture (manuel d'administration). | 626 | `ftl:7702` | garder |
| R4117 | Avant de confirmer, validez les pièces et enregistrez tous les paiements de l'ancienne année, relevés de janvier compris. | 626 | `ftl:7776` ; `db/vat_mode_transitions.rs:1565-1577` | garder |
| R4118 | Une pièce de décembre validée après la confirmation reste hors transition : TVA déclarée une fois, mais dans une autre période. | 626 | `db/vat_mode_transitions.rs:1568-1577` (seules les pièces validées sont lues) | garder |
| R4119 | Un paiement, escompte ou perte daté d'avant la transition d'une facture reprise est refusé. | 628 | `db/vat_mode_transitions.rs:1116-1131` ; `ftl:7684` | garder |
| R4120 | Paiement complet d'avant la transition : vérifiez que la période est ouverte, contre-passez la transition de cette facture, enregistrez à la vraie date. | 628 | `ftl:7684` | corriger : un paiement partiel suit R4121 |
| R4121 | Paiement partiel : contre-passez toute la transition, enregistrez, reconfirmez ; si une autre facture est déjà réglée, faites vérifier. | 628 | `ftl:7684, 7748` (procédure) | garder |
| R4122 | Une transition s'annule par contre-passation d'une écriture de chaque facture ; les autres écritures de cette transition pour la même facture partent avec elle. | 630 | `ftl:7748` | corriger : « les autres écritures de la facture » est trop large |
| R4123 | La contre-passation est datée comme l'écriture, comme si la transition n'avait pas eu lieu. | 630 | `ftl:585` | garder |
| R4124 | Annuler une transition vers le mode convenu peut changer les chiffres 200 et 235 de la première période sans changer la TVA due. | 630 | `core/vat_form.rs:2632-2640` ; chapitre l. 630 | corriger : l'effet vient de l'annulation, non de la transition ; une phrase commune avec R4100 et R4104 |
| R4125 | Si le décompte de la période est déposé, un administrateur le rouvre, puis contre-passez, puis rectificatif. | 630 | `ftl:586` | garder |
| R4126 | Si la facture a bougé depuis, Kesh avertit ; défaites d'abord les gestes du plus récent au plus ancien. On peut confirmer malgré l'avertissement. | 630 | `api/journal_entries.rs:857-873` ; `db/vat_mode_transitions.rs:910` | corriger : dire que la contre-passation reste possible après confirmation explicite |
| R4127 | Si un avoir a annulé la facture, faites vérifier avant de contre-passer (l'avoir ne s'annule pas). | 630 | `db/vat_mode_transitions.rs:910` ; procédure | garder |
| R4128 | Contre-passée en entier, la transition se propose de nouveau avec les paiements enregistrés entre-temps. | 630 | `db/vat_mode_transitions.rs:523` | garder |
| R4129 | Les écritures d'une transition ne se modifient ni ne se suppriment, libellé compris. Pour les défaire, contre-passez-les. | 630 | `db/journal_entries.rs:1888-1896` ; `db/line_attributes.rs:583-593` | garder |
| R4130 | Tant qu'une transition vit sur une pièce, dévalider, annuler une facture fournisseur et repasser en brouillon sont refusés. | 630 | `db/invoices.rs:2286` ; `db/supplier_invoices.rs:2289` ; `db/supplier_invoices.rs:3940` | garder |
| R4131 | Pour lever ce refus : contre-passez la transition de la pièce ; pour une facture client, on peut aussi émettre un avoir. | 630 | `ftl:7680` | garder |
| R4132 | Le refus vaut même si deux transitions successives s'annulent en somme. | 630 | `db/vat_mode_transitions.rs:641` | retirer : R4130 suffit, aucun montant ne change |
| R4133 | La transition se lit aux réglages TVA (bouton « Transition » de l'année dont le mode diffère, ou après un mode changé). | 634 | `fe/vat-settings/VatSettingsScreen.svelte:579` | garder |
| R4134 | Au Décompte TVA, à la première période de l'année, en tête de page, même si la période est refusée. | 634 | `fe/vat-form/VatFormScreen.svelte:552` | garder |
| R4135 | La concordance des comptes différés signale la transition tant qu'elle n'est pas passée. | 634 | `fe/vat-form/VatDeferredConcordance.svelte:142` ; `ftl:7785` | garder |
| R4136 | Au décompte, le panneau ne paraît que s'il a quelque chose à dire. | 634 | `fe/vat-mode-transition/VatModeTransitionPanel.svelte:142` | retirer : évidence d'écran |
| R4137 | L'aperçu dit sens, date, puis pièce par pièce le reste dû, les lignes d'écriture et les régularisations, puis les totaux. | 636 | `fe/vat-mode-transition/VatModeTransitionPanel.svelte:355` | retirer : évidence d'écran ; garder seulement « vérifiez l'aperçu avant de confirmer » |
| R4138 | Toutes les pièces passent ensemble, ou aucune ; les non corrigées sont listées avec leur motif. | 636 | `core/vat_mode_transition.rs:715-782` | garder |
| R4139 | Une facture passée par plusieurs changements de mode est reprise à chaque transition, pour la part encore due. | 638 | `core/vat_mode_transition.rs:251-268, 715-786` ; garde de test (textes_coherents.rs:2041) | garder : phrase exigée mot pour mot par une garde |
| R4140 | Après un changement de taux légal, une facture arrondie par ligne peut voir sa TVA répartie au mauvais taux ; le total reste exact. | 638 | chapitre l. 638 (limite déclarée) ; non établie au code | garder : une phrase ; à établir à l'étape 0 |
| R4141 | Blocages : année non commencée, compte de TVA due ou préalable non désigné, compte différé manquant ou en double. | 640 | `db/vat_mode_transitions.rs:1989, 2051` ; `ftl:7714-7718` | corriger : ajouter le compte de TVA désigné d'un mauvais type, vu seulement à la confirmation |
| R4142 | Autres blocages : pas d'exercice ouvert au 1er janvier ou à la date d'une régularisation, l'une de ces périodes déposée, société non assujettie, autre année à traiter d'abord. | 640 | `svc/transition_tva.rs:181-216` ; `ftl:7719-7726` | corriger : ajouter les régularisations |
| R4143 | Les liens d'administration ne sont offerts qu'à l'Administrateur ; les autres lisent « Demandez-le à un administrateur ». | 640 | `fe/vat-mode-transition/VatModeTransitionPanel.svelte:504` | retirer : évidence d'écran |
| R4144 | « Passer la transition » est réservé au Comptable et à l'Administrateur ; les autres rôles lisent l'aperçu. | 642 | `svc/transition_tva.rs:45` | garder |
| R4145 | Une confirmation rappelle sens, date, nombre de pièces, totaux et les paiements à saisir d'abord. | 642 | `fe/vat-mode-transition/VatModeTransitionPanel.svelte:555` | retirer : évidence d'écran |
| R4146 | Escompte, perte ou avoir d'une facture reprise : datés au plus tôt du jour de la transition ; Kesh corrige la TVA là où elle est. | 632 | `db/credit_notes.rs:784` ; `ftl:7681` | garder |
| R4147 | Pour une facture reprise par une transition, un avoir que Kesh écrirait sans code TVA est refusé : vérifiez les codes actifs, le rôle du compte de TVA et la méthode effective. | 632 | `db/credit_notes.rs:1247-1254` | corriger : ailleurs, l'avoir s'écrit avec un avertissement |
| R4148 | Si le compte de TVA d'une facture n'a plus le rôle, la confirmation le refuse : rendez-lui le rôle le temps de confirmer. | 642 | `db/vat_mode_transitions.rs:2300` ; `ftl:7686` | garder |
| R4149 | Une réponse perdue : Kesh relit l'aperçu ; une transition ne se confirme pas deux fois. | 642 | `ftl:7740` | retirer : évidence d'écran |
| R4150 | Si le mode de l'année change encore après la transition, le panneau le signale : contre-passez-la. | 642 | `ftl:7747` | garder |
| R4151 | La TVA d'un même code, ou de factures ouvertes, sur deux comptes de TVA successifs : Kesh ne sait pas confirmer ; faites vérifier. | 649-650 | `db/vat_mode_transitions.rs:2304-2316` ; `ftl:7686` | garder |
| R4152 | Escompte, perte ou avoir d'une facture reprise dont le compte n'a plus le rôle TVA : refusé ou sans code ; rendez le rôle le temps du geste. | 650 | `db/credit_notes.rs:1247-1254` ; `db/diminutions_tva.rs:508` | garder |
| R4153 | Après la fin de l'assujettissement, encaisser ou payer une facture avec TVA en attente est refusé : réglez-la avant la fin par un compte interne. | 651 | `crates/kesh-api/tests/vat_mode_transitions_e2e.rs:3099-3107` | garder |
| R4154 | Créance ainsi réglée et jamais encaissée : Kesh n'écrit pas de perte et aucune période ne la corrige ; faites vérifier. | 652 | `db/vat_transfert.rs:760-801` (seul un règlement ou un solde de la facture déplace la TVA) | garder |
| R4155 | Annuler un règlement d'avant une transition vers le convenu remet la TVA au différé : elle sera déclarée au règlement suivant, pas avant ; rien à écrire à la main. | 653 | `db/vat_mode_transitions.rs:2575` ; `ftl:7293` | garder |
| R4156 | Si ce paiement n'a jamais eu lieu, ou si la facture était déjà ouverte au 1er janvier : quand aucune facture reprise n'est réglée, soldée ou annulée par un avoir, contre-passez toute la transition et confirmez-la de nouveau. Sinon, faites vérifier, sans rien contre-passer. | 653 | `ftl:7293` | corriger : le second cas manquait ; la condition passe avant le geste |
| R4157 | Une transition confirmée sans aucune écriture ne prévient pas quand vous annulez un règlement ; la concordance signale alors qu'elle est à passer. | 654 | `db/vat_mode_transitions.rs:523-545` ; `api/vat_mode_transitions.rs:172-176` | garder : limite déclarée, une phrase |
| R4158 | Passage à TDFN ou taux forfaitaire : une facture en attente avec TVA ne se règle ni ne se solde à une date de ces années ; réglez-la avant le 31 décembre par un compte interne de bilan. | 655 | `src/errors.rs:2793` ; `ftl:5572` | garder |
| R4159 | Une facture prise dans un lot de paiement en sort d'abord : lot annulé, ou facture libérée par un administrateur. Avoir sans code et factures sans TVA restent possibles. | 655 | `ftl:5572` | garder |

## Bloc E — Décompte d'une période, dette fiscale nette, concordance, fichier XML (R4160–R4259, R4450)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4160 | Le Décompte TVA est sous Mensuel ; il montre le formulaire de l'AFC rempli depuis les livres, avec le détail de chaque chiffre. Ouvert à tous les rôles. | 660 | `svc/rapports.rs:158` ; `rt/vat/+page.svelte:7` | garder |
| R4161 | Les échéances se lisent dans l'Échéancier TVA ; assujettissement, méthode et périodicité se règlent dans Paramètres TVA. | 660 | `rt/+layout.svelte:179` ; renvoi | renvoyer : sections Échéancier et Paramètres TVA |
| R4162 | Une ancienne adresse de l'onglet TVA des Rapports mène à cette page. | 660 | `rt/reports/+page.ts` | retirer : historique |
| R4163 | Seules les lignes d'écriture codées, datées dans la période et dans les jours inscrits, entrent au décompte ; aucun montant n'est repris des factures. | 662 | `svc/formulaire_tva.rs:127` ; `ftl:6152` | garder |
| R4164 | Une facture, un avoir ou un solde sans code n'entre pas au décompte : recodez son écriture (R4165) ou, si le recodage est refusé, passez une écriture de correction codée. | 662 | `ftl:6159, 6472, 7702` | corriger : « qu'après recodage » est trop absolu |
| R4165 | Le recodage est refusé pour une année en contre-prestations reçues, et en TDFN ou forfaitaire si l'écriture porte une ligne de TVA. | 662 | `ftl:7702` ; bloc c (recodage) | renvoyer : section du recodage |
| R4166 | Un avoir, un escompte ou une perte d'une facture codée reprend ses codes, dans la période de la diminution. | 662 | `db/diminutions_tva.rs:212-240` (codes lus sur la vente) ; `core/vat_lines_documents.rs:86-101` | renvoyer : sections Avoirs et Solder le reste |
| R4167 | Une diminution codée compte au 235, comme la contre-passation d'une vente imposable ; celle d'une vente non imposable diminue le 200 et son chiffre. | 662 | `core/vat_form.rs:2628-2640` | corriger : raccourcir et dire « chiffre 235 (diminutions) » une seule fois |
| R4168 | Le chiffre 235 ne descend pas sous zéro : l'excédent va au 200, la TVA ne change pas. | 662 | `core/vat_form.rs:2488-2519` | garder |
| R4169 | Le détail des chiffres 200 et 235 peut alors différer de la somme de ses lignes. | 662 | `core/vat_form.rs:2507` | retirer : cas rare |
| R4170 | Une ligne au code TVA d'un autre pays n'entre pas au décompte suisse. La concordance la montre si elle est sur un compte de TVA. | 662 | `db/vat_form.rs:108, 117-120` | corriger : aucun avertissement ne la signale : seules les lignes de codes suisses sont lues |
| R4171 | Ne comptent pas : une ligne sans code, une TVA différée, la base d'un achat, une ligne d'un jour non inscrit. Dans ce dernier cas, une ligne de TVA bloque le dépôt. | 664 | `core/vat_form.rs:1590-1618, 1096-1098` ; `db/vat_form.rs:108` | corriger : le jour non inscrit bloque ; les lignes différées ne sont pas listées |
| R4172 | Les « Lignes codées non comptées » montrent les lignes codées sans effet et ce qui les écarte, sauf la TVA différée et les codes étrangers. | 664 | `fe/vat-form/VatFormUncounted.svelte:23` ; `db/vat_form.rs:108` | corriger : ces deux genres ne sont pas lus |
| R4173 | En reçu, la TVA d'une vente entre au paiement (lignes de transfert), l'impôt préalable aussi ; les lignes en attente n'entrent jamais. | 666 | `core/vat_received.rs:185-216` ; `ftl:6468` | renvoyer : R4070 et R4072 (ne garder que « au paiement ») |
| R4174 | Contre-prestations reçues : une vente d'un ancien taux réglée plus tard se décompte au taux et au chiffre anciens, sans avertissement. L'impôt sur les acquisitions fait exception. Si la facture date d'avant un changement de taux et que vous la payez après, Kesh déclare la dette au taux et au chiffre du jour du paiement. Le journal est juste, mais le fichier XML annonce alors un montant dû faux. Ne déposez pas ce fichier : saisissez le décompte sur le portail, avec le taux et le chiffre de la date de la facture. | 666 | `core/vat_form.rs:2706-2742, 2973-3000` ; `svc/vat_xml.rs:728-746` | corriger : limite des acquisitions, texte déjà livré au chapitre (#2352) |
| R4175 | Le reçu est servi en méthode effective, pas en TDFN ni au forfait. | 666 | `core/vat_form.rs:716-725` | renvoyer : R4182 |
| R4176 | On choisit l'année puis la période ; Kesh propose la dernière période terminée. | 668 | `fe/vat-form/VatFormScreen.svelte:215` | garder |
| R4177 | L'année et la période sont dans l'adresse (Retour, copie). | 668 | `fe/vat-form/vat-form-url.ts:1` ; `fe/vat-form/VatFormScreen.svelte:267` | retirer : évidence d'écran |
| R4178 | Une période non terminée (jusqu'à son dernier jour inclus) est « provisoire » : ses chiffres changent encore. | 668 | `core/vat_form.rs:624` | garder |
| R4179 | Une période indisponible est grisée dans la liste, avec son motif. | 670 | `fe/vat-form/VatFormScreen.svelte:539` | retirer : évidence d'écran |
| R4180 | Motifs : année non réglée ; aucun jour inscrit ; les deux se lèvent dans Paramètres TVA. | 670 | `ftl:6053-6054` | garder |
| R4181 | Sans année réglée, l'écran le dit et renvoie vers Paramètres TVA (l'administrateur). | 670 | `ftl:6154` ; `ftl:6156` | garder |
| R4182 | Pas de décompte au taux forfaitaire, ni en TDFN selon les contre-prestations reçues. | 670, 702 | `core/vat_form.rs:716-725` | garder |
| R4183 | Trois sections : chiffre d'affaires, calcul de l'impôt (399, 479, 500 à payer ou 510 avoir), autres flux (900, 910). | 674 | `core/vat_form.rs:108` ; `core/vat_form.rs:112` | garder |
| R4184 | Si l'arrondi aux 5 centimes est réglé, le solde arrondi est montré. | 674 | `core/vat_form.rs:1522` | garder |
| R4185 | L'en-tête dit méthode, périodicité, mode et jours inscrits partiels. | 674 | `fe/vat-form/VatFormScreen.svelte:600` | retirer : évidence d'écran |
| R4186 | Un chiffre d'acquisition à plusieurs taux garde une ligne par taux ; le PDF et le XML n'en portent qu'une. | 674, 781 | `ftl:6169` | renvoyer : R4253 |
| R4187 | En méthode effective, la TVA due vient des lignes de TVA des ventes et des acquisitions ; l'impôt préalable, des lignes déductibles des achats et des acquisitions (400 ou 405), et des corrections. En TDFN, voir R4209. | 676 | `core/vat_form.rs:100-106, 2373-2453, 2723-2736, 2973-2990` | corriger : préciser la méthode ; acquisitions et corrections manquaient |
| R4188 | Un clic sur un chiffre (l'impôt pour une ligne par taux) montre ses lignes et leur contribution ; les totaux ne s'ouvrent pas. | 678 | `fe/vat-form/VatFormFigures.svelte:123, 165, 205` | corriger : une phrase ; le détail des colonnes est évident à l'écran |
| R4189 | Un avertissement bloquant (chiffre non résolu, taux absent, TVA sur code sans impôt, jour non inscrit, ligne non comptée par la méthode, taux net manquant) laisse une ligne hors décompte : à corriger avant le dépôt. | 682 | `core/vat_form.rs:1091` | corriger : ajouter la TDFN (ligne non comptée par la méthode, taux net manquant), aussi bloquants |
| R4190 | La ligne que la méthode ne compte pas, sans correction possible, se confirme au dépôt et avant le fichier XML. | 682, 718 | `svc/vat_xml.rs:1036` | renvoyer : R4211 |
| R4191 | Les autres avertissements (base déclarée, part non déductible, correction négative, taux d'une autre période) laissent la ligne comptée : vérifiez. | 682 | `core/vat_form.rs:1082` | garder |
| R4192 | Code d'achat sur un compte de produit : montant hors chiffre 200 (une acquisition modifie sa base), sans bloquer. | 682 | `core/vat_form.rs:1087` ; `ftl:6121` | garder |
| R4193 | (sans objet) Avertissement sur une ligne étrangère. | 682 | `db/vat_form.rs:108` (ces lignes ne sont pas lues) | retirer : l'avertissement ne paraît jamais (R4170) |
| R4194 | Sans aucune ligne codée, le formulaire est à zéro et le dit. | 682 | `ftl:6157` | retirer : évidence d'écran |
| R4195 | Un avis liste les factures écrites sans code TVA (20 puis leur nombre), sans bloquer ; il n'est ni au PDF, ni au CSV, ni au XML. | 686 | `svc/formulaire_tva.rs:251` ; `fe/vat-form/VatFormUncodedDocuments.svelte:22` | garder |
| R4196 | L'avis concerne le reçu (au jour du paiement) et la TDFN convenue (au jour de la facture). | 686 | `db/vat_form.rs:208` | corriger : la requête vise aussi le taux forfaitaire (sans effet, non décompté) ; dire seulement reçu et TDFN |
| R4197 | Une facture déjà corrigée par une écriture à part reste listée ; une facture créditée ne l'est pas (sauf TDFN, avoir d'une période suivante). | 686 | `ftl:6159` ; `db/vat_form.rs:230` | garder |
| R4198 | L'avis ne liste que des factures. Il omet les avoirs, escomptes et pertes sans code, les ventes sans TVA, les acquisitions sans code, les factures marquées payées sans règlement et, en méthode effective convenue, toute facture : voyez la concordance. | 688 | `db/vat_form.rs:213-262` | corriger : avoirs et soldes manquaient |
| R4199 | Les chiffres 410 et 420 (méthode effective) et 415 se remplissent par des écritures aux codes DEGR, REDDED, COR ou CORRED ; Kesh les additionne, il ne les calcule pas. | 690 | `core/vat_codes.rs:842-879` | corriger : 410 et 420 n'existent pas en TDFN |
| R4200 | Le libellé de l'écriture est le motif de la correction : écrivez-le comme justification (ex. part privée au 415). | 690 | `ftl:6477` | garder |
| R4201 | Le détail d'un chiffre de correction et le PDF les listent une par une ; un total négatif est signalé, sans bloquer. | 690 | `ftl:6118` | garder |
| R4202 | Part non déductible : la non-déductible d'un code partiel se porte à la charge à la saisie scindée. | 692 | `core/vat_lines.rs:1364, 1515-1520` | renvoyer : section « Saisir un code TVA » |
| R4203 | En méthode effective, la section « Part non déductible » est une information ; elle ne paraît que si la période a un tel code. | 692 | `core/vat_form.rs:1781-1782` | corriger : préciser la méthode |
| R4204 | Si l'impôt préalable déduit dépasse la part déductible attendue, un avertissement non bloquant le dit, avec le lien vers l'écriture. | 692 | `core/vat_form.rs:1084` ; `ftl:6117` | garder |
| R4205 | La part déductible lue est celle du code aujourd'hui : la changer modifie l'information, jamais les chiffres passés. | 696 | `core/vat_form.rs:2093, 2126` (part lue au code du moment) | garder |
| R4206 | À la saisie d'une écriture, une acquisition déductible en partie ne se scinde pas toute seule. Sur une facture fournisseur, Kesh le fait. | 696 | `core/vat_lines.rs:1490-1493` ; `core/purchase.rs:443` | corriger : le chapitre dit « à la saisie » sans distinguer la facture fournisseur, que Kesh scinde |
| R4207 | PDF et CSV téléchargent la période ; actifs même avec un avertissement bloquant, inactifs si la période est indisponible. | 698 | `fe/vat-form/VatFormScreen.svelte:625` ; `fe/vat-form/VatFormScreen.svelte:632` | garder |
| R4208 | Le formulaire suit les livres du moment ; un décompte déposé est conservé tel quel. | 702 | `svc/formulaire_tva.rs:177` | renvoyer : bloc dépôt |
| R4209 | En TDFN, section I en TVA comprise ; une ligne par activité au chiffre 323 (chiffre d'affaires x taux net) ; acquisitions au taux légal ; aucun impôt préalable (en convenues, seul mode servi). | 708 | `core/vat_form.rs:150` ; `ftl:6079` | garder |
| R4210 | En TDFN, le 415 (procédure de déclaration, art. 38) augmente le montant à payer ; 479 « Total du crédit d'impôt ». | 708 | `ftl:6092` ; `ftl:6093` | garder |
| R4450 | L'impôt de chaque activité s'affiche arrondi au centime ; la somme affichée peut différer d'un centime du 399. | 706 | `core/vat_form.rs:1849-1857` (somme exacte) ; présentation | ajouter : dit par le chapitre, oublié par l'inventaire |
| R4211 | En TDFN, une ligne non comptée s'ouvre par « voir les lignes non comptées », avec le geste permis ; tant qu'un geste existe, la période ne se dépose pas. Sinon, le dépôt demande confirmation et dit, pour une vente ou une diminution, de combien le chiffre d'affaires est faussé. | 718 | `core/vat_form.rs:1237` ; `ftl:6523-6526` | corriger : le montant n'est dit que pour ces lignes |
| R4212 | Une vente ne perd jamais son code. En TDFN, ressaisissez-la TVA comprise au code de son activité, et un achat TVA comprise, sans code ni ligne d'impôt préalable ; une acquisition garde sa base et son code, sans ses lignes de TVA. En méthode effective : base hors taxe et ligne de TVA. | 718 | `ftl:6494-6496` | corriger : le geste dépend de la méthode ; « sans code », car le sélecteur n'offre pas le code sans impôt préalable (R4448) |
| R4213 | L'écriture d'une facture se corrige par la facture : dévalider (ou repasser en brouillon), changer les codes, revalider. | 718 | `ftl:6497` ; `ftl:6498` | garder |
| R4214 | Kesh ne permet pas de corriger si la pièce est réglée, envoyée, rappelée, créditée, dans un lot, rapprochée, d'un exercice clos, ou un avoir ou un règlement ; le message nomme l'obstacle. | 718 | `ftl:6506-6522` | corriger : ajouter le décompte déposé, qui empêche aussi la correction ; un verrou ou un gel, lui, s'annonce à côté du geste |
| R4215 | Facture retenue par un seul règlement : annuler le règlement, dévalider, recoder, revalider, régler. Pas de chemin si règlements multiples ou groupés. | 718 | `ftl:6504` ; `ftl:6513` | garder |
| R4216 | L'achat d'une facture fournisseur annulée et sa contre-passation se compensent si elles ont la même date et les mêmes codes : rien à faire. | 718 | `db/journal_entries.rs:3757-3765` | corriger : condition de date et de codes |
| R4217 | Une correction d'impôt préalable non comptée venant du passage à la TDFN se déclare dans la dernière période effective (art. 79 al. 3 OTVA). | 718 | `ftl:6501` | garder |
| R4218 | Impôt préalable d'un ancien achat contre-passé en année au taux net : si la pièce était fausse, l'ancienne année se corrige par un rectificatif ou par sa concordance annuelle ; sinon (avoir, annulation), il se déclare dans la période de la correction. | 718 | `ftl:6492, 6499, 6502` ; règle de droit, sans calcul de Kesh | garder : deux phrases ; le reste (causes d'apparition) sort |
| R4219 | Le fichier XML d'une période avec lignes non comptées ne se produit que sur confirmation, gardée au journal d'audit ; le PDF les imprime. | 718, 775 | `svc/vat_xml.rs:1042` ; `ftl:6531-6534` | garder |
| R4220 | Taux net manquant : bloquant, XML et dépôt inactifs ; l'administrateur a le lien « Saisir le taux net ». | 716 | `core/vat_form.rs:1096` ; `ftl:6141-6143` | garder |
| R4221 | Un taux d'une autre méthode (forfaitaire en TDFN) accompagne le taux net manquant. | 717 | `core/vat_form.rs:1090` ; `ftl:6125` | retirer : cas rare couvert par R4220 |
| R4222 | Le détail d'une activité montre ses lignes en TVA comprise. | 712 | `ftl:6145` | retirer : évidence d'écran |
| R4223 | Parts des activités : deux avertissements sur trois années civiles closes (dépassement de 10 % sans taux propre ; caducité d'un taux propre), sans rien bloquer ni changer. | 724 | `core/vat_activity_shares.rs:30` ; `ftl:7624-7625` | renvoyer : section Activités TVA |
| R4224 | Le PDF et le CSV TDFN portent les lignes par activité et une colonne Activité. | 726 | `rep/csv.rs` | retirer : évidence du fichier |
| R4225 | Une période TDFN se dépose, se rectifie, entre à la concordance annuelle comme en effectif ; les lignes d'activité sont figées au dépôt. | 728 | `api/vat_returns.rs:364, 713` | renvoyer : bloc dépôt |
| R4226 | La concordance annuelle porte sur l'année entière, le formulaire sur la période choisie. | 728 | `core/vat_annual.rs:937` ; `svc/formulaire_tva.rs:119` | garder |
| R4227 | Le chiffre 379 n'est pas rendu en TDFN. | 732 | `core/vat_form.rs` (aucun chiffre 379) | retirer : détail de formulaire |
| R4228 | La concordance compare le formulaire aux comptes portant les rôles « TVA due » et « Impôt préalable », période calendaire entière. | 736 | `db/vat_concordance.rs:50` ; `svc/concordance_tva.rs:63` | garder |
| R4229 | Elle n'existe que là où le formulaire est servi. | 736 | `svc/concordance_tva.rs:52` | garder |
| R4230 | En TDFN, le formulaire n'attend rien sur ces comptes : toute ligne sans code ou de TVA y est un écart. | 738, 728 | `core/vat_concordance.rs:695-700, 941-950` | garder |
| R4231 | En TDFN, la seconde ligne est le solde des comptes d'impôt préalable, affichée seulement s'il n'est pas nul. | 728 | `ftl:6438` | retirer : détail d'affichage |
| R4232 | L'avis sur le compte désigné pour la TVA due reste en TDFN (avoir d'une vente à TVA séparée). | 728 | `ftl:6445` | retirer : cas trop rare |
| R4233 | Le résumé donne formulaire, comptes et différence, puis les comptes lus avec leur lien vers le grand livre. | 740 | `ftl:6433-6443` | retirer : évidence d'écran |
| R4234 | Écarts : ligne codée non comptée, TVA hors d'un compte de TVA, TVA sur le compte de l'autre côté, TVA s'écartant de base x taux, ligne sans code. | 742-750 | `core/vat_concordance.rs:224` | garder |
| R4235 | En méthode effective, l'écart base x taux tolère un centime par ligne de base et ne change pas la différence. | 747 | `core/vat_lines.rs:1387-1389` ; `core/vat_concordance.rs:698-699, 934` | corriger : aucune comparaison de ce genre en TDFN |
| R4236 | Une écriture de décompte datée hors de sa période paraît en écart : annulez la comptabilisation, puis recomptabilisez à une date de la période. Si la période est verrouillée ou close, si la date a été choisie exprès, ou si l'annulation est refusée, laissez l'écart : il est expliqué. | 749 | `core/vat_concordance.rs:235` ; `core/vat_settlement.rs:388-408` | corriger : si la période est verrouillée ou close, Kesh propose de nouveau la même date (R4369) |
| R4237 | L'écriture de décompte, datée dans sa période ou annulée, est exclue de la comparaison et nommée sous la liste. | 753 | `core/vat_concordance.rs:37` ; `ftl:7090` | garder |
| R4238 | L'API rend aussi ces écritures (settlementEntries). | 753 | `core/vat_concordance.rs:45` | retirer : détail d'API |
| R4239 | TVA sans code : recodez l'écriture là où le recodage est permis (R4165). Ne recodez pas la TVA reportée par l'écriture d'ouverture. | 755 | `ftl:6472, 6474, 5585-5586` | corriger : le recodage est refusé en contre-prestations reçues, et en TDFN avec une ligne de TVA |
| R4240 | Si le compte désigné dans Facturation n'a pas le rôle, un avis le dit, sans changer le statut. En TDFN, il ne vise que la TVA due. | 757 | `svc/concordance_tva.rs:81` ; `fe/vat-form/VatConcordanceSection.svelte:109` | corriger : préciser la TDFN |
| R4241 | En reçu, ou si un compte différé a un solde, un bloc « Comptes différés » rapproche chaque solde des pièces ouvertes. | 759-761 | `svc/concordance_tva.rs:113` | garder |
| R4242 | Il vérifie que chaque ligne s'explique par une pièce, une transition ou un règlement, sans recalculer la TVA attendue. | 759, 761 | `core/vat_concordance_differes.rs:179-215` ; `ftl:7798` | garder |
| R4243 | Une TVA remise au différé après une transition vers le convenu s'affiche comme écart tant que la pièce est ouverte. | 759 | `ftl:7782` | renvoyer : R4155 |
| R4244 | Une transition proposée et non passée est signalée, avec le lien « Voir la transition » ; la concordance annuelle n'a pas ce bloc. | 761, 759 | `ftl:7785-7786` | garder |
| R4245 | La concordance ne lit que les écritures, pas la TVA étrangère. | 765 | `core/vat_concordance.rs:11` | retirer : redite et détail technique |
| R4246 | Le bouton XML télécharge le décompte au format du portail AFC, rempli depuis le formulaire. | 771 | `svc/vat_xml.rs:1036-1042` | garder |
| R4247 | Le fichier porte les jours inscrits et le numéro TVA du dernier jour inscrit ; période partielle signalée par le portail, admise en début ou fin. | 771 | `svc/vat_xml.rs:1058` | garder |
| R4248 | Si les réglages changent à l'instant du téléchargement, une erreur peut survenir : relancez. | 771 | `svc/vat_xml.rs:1057-1059` | retirer : cas trop rare |
| R4249 | Une période en cours se télécharge, avec « provisoire » dans le nom et un avertissement. | 771 | `svc/vat_xml.rs:1194` ; `ftl:6063` | garder |
| R4250 | « Décompte rectificatif » produit la période entière depuis les livres du jour, sans rien enregistrer ; pour le garder, corrigez le décompte déposé. | 773 | `fe/vat-form/VatFormXmlExport.svelte:130` ; `ftl:6585` | garder |
| R4251 | Si le portail refuse le fichier rectificatif, saisissez-le à la main en suivant le PDF. La concordance annuelle se prépare à part. | 773 | chapitre l. 773 ; `svc/vat_xml.rs:242-248` | corriger : « aucune page de l'AFC ne confirme » n'a pas de source : voir la liste des points à vérifier |
| R4252 | Le bouton XML est inactif avec un avertissement bloquant. Kesh refuse un fichier que l'AFC refuserait et en donne les motifs ; un nouveau contrôle peut en montrer d'autres. | 775 | `svc/vat_xml.rs:1030-1034, 1150-1181` | corriger : « tous motifs listés » est faux : deux contrôles se suivent |
| R4253 | Le portail n'a qu'une ligne d'acquisitions : à plusieurs taux, une ligne au taux le plus élevé, signalée au compte rendu. | 781 | `ftl:6572` | garder |
| R4254 | Un chiffre à fractions de centime se corrige par une écriture au centime : Kesh n'arrondit pas ce chiffre. | 775 | `ftl:6575-6578` ; `svc/vat_xml.rs:1179` | corriger : « jamais » est trop absolu (solde aux 5 centimes) |
| R4255 | La liste des motifs du compte rendu (refus, avertissements) énumère chaque contrôle. | 777 | `svc/vat_xml.rs:446` | retirer : détail, le compte rendu le dit lui-même |
| R4256 | Le portail peut signaler à tort un écart sur le 500 ou le 510 : avertissement connu et faux. | 779 | `ftl:6573` | garder |
| R4257 | Le 500 du fichier (base x taux) peut différer de celui des livres : Kesh avertit sans refuser ; corrigez par une écriture. | 783 | `svc/vat_xml.rs:1188-1192` ; `ftl:6581` | garder |
| R4258 | En méthode effective, un code d'activité posé sur une ligne n'est pas compté : il bloque comme en TDFN. | — | `core/vat_form.rs:1045` ; `ftl:6495` | ajouter |
| R4259 | Une TVA saisie sur une ligne de TDFN (vente à TVA séparée, impôt préalable) n'est pas comptée : bloquant. | 718 | `ftl:6489-6492` | renvoyer : R4211 |

## Bloc F — Dépôt, correction, concordance annuelle, pièces (R4260–R4349)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4260 | Le dépôt se fait sur l'écran Décompte TVA, sous le choix de l'année et de la période ; l'API offre les mêmes gestes. | 787 | `rt/vat/+page.svelte:7` ; `ftl:6664` | corriger : retirer l'API et l'adresse |
| R4261 | « Dépôts de l'année » donne le statut de chaque période : Non déposée, Brouillon, Déposée (avec date) ou Rouverte, et le numéro de version au-delà de la première. | 789 | `svc/depots_tva.rs:166` ; `ftl:6664-6671` | garder |
| R4262 | Un clic sur une période l'ouvre ; son panneau dit où en est le dépôt et offre les gestes permis à votre rôle. | 789 | `fe/vat-returns/vat-returns-access.ts:12` | retirer : évidence d'écran |
| R4263 | Seuls le Comptable et l'Administrateur préparent, déposent ou suppriment ; la Consultation voit statuts, décomptes et fichiers. | 821 | `svc/depots_tva.rs:84` ; `fe/vat-returns/vat-returns-access.ts:8-12` | garder |
| R4264 | Préparer le dépôt fige les chiffres d'une période terminée dans un brouillon. | 793, 799 | `svc/depots_tva.rs:1373` | garder |
| R4265 | Une période en cours ne se fige pas ; le bouton est inactif et dit pourquoi. | 793 | `svc/depots_tva.rs:1394` ; `ftl:6681` | garder |
| R4266 | Le bouton est aussi inactif si le formulaire n'est pas servi ou porte un avertissement bloquant (lien vers les lignes non comptées). | 793 | `ftl:6682-6683` ; `ftl:6746` | garder |
| R4267 | Un seul brouillon par période : supprimez-le puis recréez-le pour reprendre les livres. | 799 | `core/vat_returns.rs:356` ; `ftl:6593` | garder |
| R4268 | Le brouillon fige chiffres, lignes comptées, numéro TVA, nom de la société et version de Kesh. | 799 | `db/vat_returns.rs:381-425` | corriger : garder « chiffres, lignes, numéro TVA et nom » ; la version de Kesh est un détail |
| R4269 | L'arrondi aux 5 centimes est celui de l'année ; l'écran n'offre pas d'en choisir un autre. | 799 | `svc/depots_tva.rs:1390` | retirer : choix par l'API seulement |
| R4270 | Le panneau du brouillon donne sa date, le montant à payer ou à recevoir et les chiffres figés. | 797 | `ftl:6687-6689` ; `ftl:6677-6678` | retirer : évidence d'écran |
| R4271 | Déposez au portail le XML du brouillon ; le bouton XML du formulaire n'est qu'un aperçu des livres actuels. | 797 | `svc/depots_tva.rs:597` ; `ftl:6680` | garder |
| R4272 | Le XML d'un brouillon ou d'un dépôt vient de ce qui a été figé : il ne change pas avec les livres. | 801 | `svc/depots_tva.rs:597` | garder |
| R4273 | Après une mise à jour de Kesh, l'ancien fichier peut différer de l'envoyé ; l'écran le dit, et le fichier envoyé, joint au dépôt, fait foi. | 801, 817 | `svc/depots_tva.rs:1139` ; `ftl:6693` | garder |
| R4274 | « J'ai déposé ce décompte » s'emploie après l'envoi au portail ; Kesh garde empreinte, instant et auteur, et le décompte ne change plus. | 803 | `db/vat_returns.rs:561` ; `ftl:6710` | garder |
| R4275 | La confirmation gèle les écritures comptées, quelle que soit leur date : ni montants ni codes TVA ne changent, pas de suppression. | 807 | `db/journal_entries.rs:1978` ; `ftl:6712` | garder |
| R4276 | Elle gèle aussi la période : aucune ligne codée n'y entre, ne s'y modifie ni ne s'y recode ; les taux de ces écritures sont figés. | 807 | `db/journal_entries.rs:1982` ; `ftl:6713-6714` | garder |
| R4277 | Après le dépôt, restent permis : le journal, le libellé, les comptes analytiques et le lettrage. Un ajustement s'écrit dans une période ouverte ; une erreur suit le tableau « Erreur ou ajustement ? ». | 807 | `ftl:6715` | corriger : « écriture correctrice datée d'une période ouverte » laisse croire qu'une erreur s'y corrige |
| R4278 | Le formulaire d'une écriture gelée grise ce qui ne se modifie plus et dit pourquoi. | 807 | `fe/journal-entries/JournalEntryForm.svelte:1481-1487` | renvoyer : section « Modifier une écriture » |
| R4279 | Après le dépôt, Kesh propose une fois d'avancer le verrou de période à la fin de la période ; vous pouvez refuser. | 803, 815 | `api/vat_returns.rs:709` ; `ftl:6735-6738` | garder |
| R4280 | Le verrou peut se poser plus tard dans Paramètres, Verrou de période ; le gel du décompte vaut sans lui. | 815 | `ftl:6702` | garder |
| R4281 | Un décompte déposé est en lecture seule : date, auteur, empreinte, chiffres et XML ; le formulaire du dessous suit les livres actuels et peut différer. | 817 | `ftl:6596, 6696` | corriger : garder « lecture seule ; les chiffres déposés peuvent différer du formulaire » ; le reste est évident |
| R4282 | Un décompte déposé montre aussi les panneaux Écriture de décompte et Paiement. | 817 | bloc G | renvoyer : sections comptabiliser et payer |
| R4283 | Seul un brouillon se supprime, avec confirmation ; la période redevient « Non déposée » (ou « Rouverte »). Un décompte déposé, jamais (art. 70 LTVA). | 819, 827 | `db/vat_returns.rs:453` ; `ftl:6596` ; `ftl:6741` | garder |
| R4284 | Si les livres, le nom ou le numéro TVA ont changé depuis le brouillon, Kesh liste les écarts au dépôt. | 809, 823 | `svc/depots_tva.rs:498` ; `ftl:6718-6724` | garder |
| R4285 | Vous pouvez enregistrer quand même en cochant *J'ai déposé les chiffres du brouillon*. Un écart de montant se déclare ensuite par un décompte rectificatif. | 811, 823 | `ftl:6727` ; `ftl:6725-6726` | corriger : l'écran (ftl:6725) ajoute « une période suivante », contraire à la règle de l'erreur |
| R4286 | Une écriture codée ajoutée dans la période après le brouillon paraît dans les écarts du dépôt. Si vous déposez quand même, elle est gelée sans être déclarée : déclarez-la par un rectificatif. | 823 | `core/freezes.rs:378, 410-412` ; `ftl:6722` | corriger : seules les écritures codées sont gelées, et Kesh les signale |
| R4287 | Si rien n'a été envoyé, supprimez le brouillon et recréez-le. | 823 | `ftl:6595` | renvoyer : R4267 |
| R4288 | Changement de règle des diminutions : un brouillon antérieur à la mise à jour est dit périmé (chiffres 200, 235, 289). | 823 | — (historique de version, règle retirée) | retirer : historique de version |
| R4289 | Si le réglage TVA de l'année a changé, le dépôt est refusé, même confirmé : rétablissez le réglage, ou recréez le brouillon. | 825 | `svc/depots_tva.rs:1546` ; `ftl:6647` | garder |
| R4290 | Des lignes que la méthode ne compte pas demandent au dépôt la case « J'ai fait vérifier… ». | — | `ftl:6729-6733` | ajouter |
| R4291 | Une année TDFN se dépose comme une année effective, avec ses chiffres par activité ; les écarts se listent par activité. | 829 | `ftl:6721` | garder |
| R4292 | Sans taux net d'une activité, le brouillon de la période est refusé. | 829 | `ftl:6683` | renvoyer : R4220 |
| R4293 | Le taux net d'une année déposée reste modifiable ; Kesh avertit, et l'écart se reprend par rectificatif ou concordance. | 831 | `api/vat_activities.rs:485-518` ; `ftl:7614` | garder |
| R4294 | Ne se déposent pas : le taux forfaitaire, et la TDFN avec contre-prestations reçues. | 833 | `core/vat_form.rs:716` | renvoyer : R4182 |
| R4295 | En TDFN, pas de fichier XML avant 2025. | 833 | `vat/checks.rs:68` ; `vat/checks.rs:463` | garder |
| R4296 | En TDFN, la ligne de base codée COR ou CORRED au débit ajoute son montant à l'impôt à payer, au chiffre 415 ; au crédit, elle le réduit. Si l'année repasse en méthode effective, ces lignes ne comptent plus. | 833 | `core/vat_form.rs:2373-2378, 2454-2459, 1849-1857` | garder |
| R4297 | Pour les activités aux codes T0011 à T0020 (anciens taux), Kesh écrit le chiffre 323. Faites vérifier ce chiffre. | 833 | `core/vat_form.rs:2406-2412` (toute activité au même chiffre) | garder : une phrase |
| R4298 | Erreur dans un décompte déposé : décompte rectificatif (art. 129 OTVA). Ajustement (escompte, perte, avoir) : période où il est comptabilisé (art. 41 LTVA). | 839 | règle de droit ; `core/vat_returns.rs:329-369` et `ftl:6715` (Kesh permet les deux voies, ne choisit pas) | garder : tableau « Erreur ou ajustement ? », avec les cas particuliers de la fiche |
| R4299 | Seul un Administrateur rouvre un décompte, avec un motif obligatoire de 500 caractères au plus ; pas avec une clé API. | 841, 853 | `api/vat_returns.rs:166-184` ; `src/lib.rs:629` ; `ftl:6596` | garder |
| R4300 | Seule la dernière version déposée d'une période se rouvre ; un brouillon, une version remplacée ou une concordance annuelle ne se rouvrent pas. | 841 | `core/vat_returns.rs:369` ; `ftl:6604-6608` | garder |
| R4301 | Le Comptable lit « un administrateur doit le rouvrir » ; la Consultation ne voit ni bouton ni phrase. | 853 | `fe/vat-returns/vat-returns-correction.ts:63` | retirer : évidence d'écran |
| R4302 | La réouverture dégèle les écritures de la période ; elle ne lève ni le verrou de période ni la clôture : un administrateur le fait. | 841 | `ftl:6611-6612` ; `ftl:6706` | garder |
| R4303 | Corrigez à la vraie date de l'opération, dans la période rouverte. | 843 | `ftl:6706` ; présentation (conseil) | garder : renvoyer au tableau pour le choix de la voie |
| R4304 | Préparer le rectificatif (Comptable, Administrateur) reprend toute la période depuis les livres, avec ses écarts à la version déposée. | 845, 859 | `api/vat_returns.rs:1000` ; `svc/depots_tva.rs:117` ; `ftl:6686` | garder |
| R4305 | Déposer le rectificatif remplace la version précédente, qui passe « remplacée » et reste conservée. | 847 | `db/vat_returns.rs:558, 581-595` ; `ftl:6672` | garder |
| R4306 | Si la version rouverte n'est plus rouverte, le rectificatif est refusé : rouvrez de nouveau. | 845 | `db/vat_returns.rs:581-596` ; `ftl:6597` | ajouter |
| R4307 | La période fiscale finie depuis plus de 5 ans (créance probablement prescrite) ou 10 ans (prescription absolue) est signalée, sans blocage (art. 42 al. 1 et 6 LTVA). | 851 | `svc/depots_tva.rs:1665` ; `ftl:6614-6615` | garder |
| R4308 | Après la concordance annuelle, un rectificatif déclare tout l'écart, y compris ce que la concordance a déjà déclaré pour la période. Kesh avertit et rappelle ces chiffres : ne déclarez pas deux fois la même différence. | 849, 867, 889 | `svc/depots_tva.rs:1852` ; `ftl:6613` | corriger : « peut-être » est trop faible (ftl:6613) |
| R4309 | La période rouverte encore ouverte au dépôt de la concordance est regelée par lui. | 849, 885 | `ftl:6654` | garder |
| R4310 | L'historique de la période garde chaque version, avec son motif de réouverture. | 863 | `ftl:6704-6705` | garder |
| R4344 | Une réouverture ne s'annule pas. La période reste ouverte jusqu'au dépôt d'un rectificatif, ou de la concordance annuelle si celle-ci n'est pas encore déposée. | 869 | `src/lib.rs:629` (aucune route d'annulation) ; `ftl:6654` | ajouter : dit par le chapitre, oublié par l'inventaire |
| R4311 | Rectificatif et brouillon rectificatif ne s'emploient pas pour une période jamais déposée. | 869 | `core/vat_returns.rs:329` | retirer : redite |
| R4312 | La concordance annuelle s'établit après la clôture des comptes ; Kesh signale un exercice encore ouvert sans bloquer. | 875 | `ftl:6656` | garder |
| R4313 | Le délai de correction court depuis la fin de l'exercice (art. 72 LTVA) : décompte du 180e jour ; AFC tient l'année pour finalisée au 240e jour. Kesh affiche et ne bloque rien. | 875 | `core/vat_annual.rs:49` ; `core/vat_annual.rs:52` ; `core/vat_annual.rs:1054` ; `ftl:6758` | garder |
| R4314 | Kesh compare la dernière version déposée de chaque période au grand livre de l'année entière, chiffre par chiffre, par période et par ligne. | 877 | `core/vat_annual.rs:253` ; `ftl:6784` | garder |
| R4315 | Les chiffres 500 et 510 de l'écart se lisent sur le solde. | 877 | `core/vat_annual.rs:338` | retirer : détail d'affichage |
| R4316 | Une erreur trouvée à la clôture se corrige à sa date, dans sa période rouverte, sans rectificatif : la concordance la déclare ; un ajustement d'une période ouverte entre dans son décompte. | 879 | `ftl:6654, 6613` (la concordance déclare la correction d'une période rouverte) | corriger : même tableau que R4298 ; la voie de la concordance attend la réponse de Guy |
| R4317 | La concordance ne porte que les différences (XML de type 3), y compris négatives, sur les jours inscrits de l'année. | 881 | `svc/vat_xml.rs:246` ; `svc/concordance_annuelle.rs:504` | garder |
| R4318 | Aucune page de l'AFC ne confirme que le portail l'importe : sinon, saisissez la colonne « Différence » ; la concordance n'a pas de PDF. | 881 | `ftl:6661` ; `ftl:6782` | garder |
| R4319 | La préparation est refusée tant que l'année n'est pas finie, qu'une période manque de dépôt, qu'un brouillon attend, ou sans aucune différence. | 883 | `svc/concordance_annuelle.rs:529` ; `ftl:6766-6770` | garder |
| R4320 | Une période déposée hors de Kesh compte comme non déposée : la concordance est refusée tant que son dépôt n'est pas enregistré. N'enregistrez ce dépôt que si les chiffres de Kesh sont ceux envoyés à l'AFC. Sinon, voyez la suite avec votre fiduciaire. | 883, 893 | `svc/concordance_annuelle.rs:529-573` ; `svc/depots_tva.rs:1373-1394` (le brouillon fige les chiffres des livres) | corriger : « impossible » est trop absolu ; un dépôt enregistré après coup fige les chiffres de Kesh |
| R4345 | La concordance annuelle ne compte pas une période déposée hors de l'inscription ; Kesh la signale. | — | `core/vat_annual.rs:287-296` ; `ftl:6660` | ajouter |
| R4321 | Une concordance déjà déposée ou en brouillon interdit d'en préparer une autre. | 883 | `svc/concordance_annuelle.rs:541` ; `ftl:6768-6769` | garder |
| R4322 | La concordance déposée ne se rouvre ni ne se corrige ; le dépôt exige « J'ai compris ». | 885 | `core/vat_returns.rs:369` ; `ftl:6828-6829` | garder |
| R4323 | Elle gèle toute l'année. | 885 | `ftl:6828` | renvoyer : R4275 et R4276 (même gel, année entière) |
| R4324 | Au dépôt, des chiffres changés depuis la préparation sont signalés (à confirmer) ; un réglage changé refuse. | 885 | `svc/concordance_annuelle.rs:728` ; `ftl:6647` | renvoyer : R4284 à R4289 |
| R4325 | Un brouillon rectificatif resté au dépôt devient sans objet : Kesh le signale, refuse son dépôt ; supprimez-le. | 887 | `ftl:6655` ; `ftl:6598` | garder |
| R4326 | Le brouillon gardé redevient déposable après réouverture, mais reprend la période entière : préférez un brouillon neuf. | 887 | `ftl:6598, 6613, 6655` | renvoyer : R4308 (double déclaration) et R4325 (brouillon sans objet) |
| R4327 | Rouvrir une période de l'année reste permis après la concordance ; l'écran ajoute la colonne « Déclaré par la concordance ». | 889 | `ftl:6789` ; `ftl:6821` | garder |
| R4328 | La différence de la concordance se paie avec le motif « J » suivi de l'année, « J2025 » par exemple. | 891 | `ftl:6828` ; `fe/vat-returns/VatAnnualReconciliation.svelte:715` | garder : motif à vérifier auprès de l'AFC |
| R4329 | Un décompte déposé garde ses pièces : XML envoyé, PDF du portail, autres. | 897 | `ftl:7032` | garder |
| R4330 | Une pièce se joint à un décompte déposé, rouvert ou remplacé (tout genre, concordance comprise), jamais à un brouillon. | 899 | `api/vat_return_documents.rs:202` ; `ftl:7007` | garder |
| R4331 | Comptable et Administrateur joignent ; tous les rôles lisent et téléchargent. | 899, 911 | `api/vat_return_documents.rs:396` ; `api/vat_return_documents.rs:454` | garder |
| R4332 | Le contenu est contrôlé, pas le nom : XML envoyé = XML bien formé sans DOCTYPE ; PDF du portail = PDF ; autre = PDF, PNG, JPEG ou XML. | 901 | `api/vat_return_documents.rs:182` ; `src/document_storage.rs:80` | garder |
| R4333 | Une pièce pèse au plus 10 Mio ; un fichier vide ou trop grand est refusé avant l'envoi. | 901, 911 | `api/vat_return_documents.rs:70` ; `ftl:6923-6924` | garder |
| R4334 | Un XML envoyé différent de celui du dépôt est signalé mais conservé ; c'est lui qui fait preuve. | 903 | `api/vat_return_documents.rs:363` | garder |
| R4335 | Aucune pièce ne se supprime ni ne se remplace (dix ans, vingt pour l'immobilier, art. 70 LTVA). | 905, 915 | `src/lib.rs:935, 1786` (aucune route de suppression) ; `ftl:6919` | garder |
| R4336 | La même pièce jointe deux fois est signalée comme déjà jointe, même sous un autre genre ; le genre d'origine reste. | 905, 911 | `api/vat_return_documents.rs:247` ; `ftl:6930` | garder |
| R4337 | Kesh garde chaque fichier sous son empreinte, la vérifie au téléchargement et à la restauration, et l'inscrit au journal d'audit. | 905 | `api/vat_return_documents.rs:479` | retirer : détail technique |
| R4338 | Le panneau « Pièces du dépôt » paraît sous le décompte déposé, rouvert ou remplacé et sous la concordance déposée ; sous un brouillon, il dit d'attendre. | 907 | `fe/vat-returns/VatFilingPanel.svelte:551, 671` ; `VatFilingSection.svelte:323` ; `VatAnnualReconciliation.svelte:652, 664` | corriger : une phrase |
| R4339 | La liste donne genre, nom, taille, date, auteur, empreinte et un bouton Télécharger. | 909 | — (évidence d'écran, règle retirée) | retirer : évidence d'écran |
| R4340 | Le genre présélectionné est le premier que le dépôt n'a pas encore (XML, PDF, autre). | 911 | `fe/vat-returns/VatReturnDocumentsPanel.svelte:132` | retirer : évidence d'écran |
| R4341 | Sans réponse (coupure), vérifiez la liste et rejoignez la pièce si elle manque. | 911 | `ftl:6932` | retirer : cas rare |
| R4342 | Télécharger rend les octets joints, sous le nom d'origine nettoyé. | 913 | `api/vat_return_documents.rs:497` | retirer : redite de la section « nom du fichier reçu » |
| R4343 | Fichier absent ou altéré : Kesh ne le sert pas ; un administrateur recopie ce seul fichier depuis la sauvegarde du dossier des documents. | 913 | `api/vat_return_documents.rs:479` ; `api/vat_return_documents.rs:494` | garder |

## Bloc G — Comptabiliser, payer, échéances, acomptes, achats codés (R4350–R4449)

| n° | Règle | Ligne | Preuve | Sort |
|---|---|---|---|---|
| R4350 | Les gestes passent aussi par l'API. | 919, 947 | `api/vat_returns.rs:1262, 1555` | retirer : détail d'API, dit au guide de l'API |
| R4351 | Seul un décompte **déposé** se comptabilise. Une version rouverte ou remplacée ne se comptabilise pas : c'est son rectificatif, une fois déposé, qui se comptabilise. | 921, 939 | `svc/decompte_ecriture.rs:956-965` ; `ftl:7010-7013` | garder (dit deux fois : une seule) |
| R4352 | Le panneau *Écriture de décompte* paraît sous un décompte déposé ou rouvert, sous une concordance déposée et sous une version remplacée, jamais sous un brouillon. | 921 | `fe/vat-returns/VatFilingPanel.svelte:673` ; `fe/vat-returns/VatAnnualReconciliation.svelte:654` | retirer : évidence d'écran |
| R4353 | Le Comptable et l'Administrateur comptabilisent et annulent. La Consultation voit l'état et le lien vers l'écriture. | 921, 941 | `api/vat_returns.rs:1269, 1399` ; `svc/depots_tva.rs:84-87` | garder (dit deux fois : une seule) |
| R4354 | L'écriture de décompte reprend ce que vous avez **déclaré** : elle solde les comptes de TVA de ces montants et porte la différence au compte de décompte. Au crédit, vous devez ; au débit, on vous rembourse. | 923 | `core/vat_settlement.rs:59, 232` | garder |
| R4355 | Le compte de décompte est le compte actif et imputable au rôle *Décompte TVA*. Celui des réglages de facturation n'y sert pas. | 923 | `ftl:7021` ; `svc/decompte_ecriture.rs:111-114` | garder |
| R4356 | Refus : aucun compte utilisable au rôle *Décompte TVA*. Remède : *Plan comptable*. | 923, 927 | `svc/decompte_ecriture.rs:111-114` ; `ftl:7021` | garder (tableau des refus) |
| R4357 | Un écart entre le grand livre et le déclaré reste sur les comptes de TVA ; la concordance le montre. | 923 | `core/vat_settlement.rs:59` (seules les lignes déclarées) | garder |
| R4358 | L'écriture va au journal des opérations diverses, sans code TVA ni compte analytique. | 923 | `api/vat_returns.rs:1180-1208` | garder |
| R4359 | Son libellé dit la période ; un rectificatif porte son numéro, une concordance son année. | 923 | `core/vat_settlement.rs:417-431` | retirer : se lit dans l'écriture |
| R4360 | Une TVA déclarée sur un compte sans rôle de TVA est soldée sur ce compte, avec un avertissement. | 923 | `svc/decompte_ecriture.rs:507-528, 769` | garder (cas rare, une phrase) |
| R4361 | Le dialogue montre le libellé, les lignes, les totaux et le solde. | 927 | `fe/vat-returns/VatReturnSettleDialog.svelte:129-169` | retirer : l'écran le montre |
| R4362 | *Confirmer* reste inactif tant qu'un empêchement est affiché. | 927 | `fe/vat-returns/VatReturnSettleDialog.svelte:256-269` | garder |
| R4363 | Changer la date ou le compte d'arrondi recalcule la proposition. | 927 | `fe/vat-returns/VatReturnSettleDialog.svelte:209-243` | garder (fondue dans l'étape) |
| R4364 | Si la proposition a changé entre-temps, Kesh montre la nouvelle et ne passe rien. | 927 | `svc/decompte_ecriture.rs:131-134` ; `ftl:7020` | garder (tableau des refus) |
| R4365 | Si le décompte a changé ailleurs, Kesh le relit et refuse : vérifiez, puis recommencez. Vaut pour la comptabilisation, son annulation et le paiement. | 927, 961 | `api/vat_returns.rs:1481-1483` ; `fe/vat-returns/VatReturnPaymentPanel.svelte:269-277` | garder (dit deux fois : une seule) |
| R4366 | L'écart d'un arrondi à 5 centimes va au compte d'arrondi. Kesh propose celui de la facturation s'il peut servir ; sinon, choisissez-en un. | 929 | `svc/decompte_ecriture.rs:361-380` | corriger : le compte n'est proposé que s'il est utilisable (R4368) |
| R4367 | Refus : écart d'arrondi sans compte. Choisissez-en un, ou faites désigner le compte par un Administrateur. | 929 | `svc/decompte_ecriture.rs:119-122` ; `ftl:7022` | garder (tableau) |
| R4368 | Refus : le compte d'arrondi est archivé, non imputable, en devise, miroir, de TVA, de décompte, ou déjà touché par l'écriture. | 929 | `svc/decompte_ecriture.rs:361-393` ; `ftl:7023` | garder (tableau) |
| R4369 | La date proposée est la fin de la période. Si elle est verrouillée, gelée, dans un exercice clos ou hors de tout exercice, Kesh propose la première date libre et le dit. | 931 | `core/vat_settlement.rs:388-412` ; `svc/decompte_ecriture.rs:571-583` | garder |
| R4370 | Refus : aucune date libre. Ouvrez un exercice, ou choisissez une date. | 931 | `svc/decompte_ecriture.rs:123-126` ; `ftl:7024` | garder (tableau) |
| R4371 | Le dépôt du décompte ne déplace pas cette date. | 931 | `core/vat_settlement.rs:380-387` | retirer : explication interne, sans geste pour le lecteur |
| R4372 | Vous pouvez choisir une date hors de la période : Kesh avertit. Les verrous s'appliquent comme à toute écriture. | 931 | `svc/decompte_ecriture.rs:584-600` | garder |
| R4373 | Un rectificatif passe seulement la **différence** avec ce que les autres versions ont déjà passé. Une comptabilisation annulée ne compte plus. | 933 | `core/vat_settlement.rs:247-257` | garder |
| R4374 | Si aucune version antérieure n'a été comptabilisée, le rectificatif passe tout, et Kesh le signale. | 933 | `svc/decompte_ecriture.rs:466, 611-620` | corriger : la seule version remplacée ne suffit pas |
| R4375 | Une concordance annuelle passe ses propres lignes : la différence de l'année. | 933 | `fe/vat-returns/VatReturnSettleDialog.svelte:189-195` | garder |
| R4376 | Un rectificatif passé après une concordance comptabilisée n'en est pas réduit : Kesh avertit, sans donner le montant à l'écran. À faire vérifier avant de confirmer. | 933 | `svc/decompte_ecriture.rs:628-652` | corriger : le montant n'est que dans les paramètres de l'API (`ftl:7029`, `fe/vat-returns/vat-returns-labels.ts:248`) |
| R4377 | Refus : le décompte ne change aucun montant déjà passé, il n'y a rien à comptabiliser. | 933 | `svc/decompte_ecriture.rs:127-130` ; `ftl:7019` | garder (tableau) |
| R4378 | L'écriture de décompte ne se modifie, ne se supprime et ne se contre-passe qu'à partir du décompte. Le lettrage reste permis. | 935 | `db/journal_entries.rs:3640, 4385-4408` | garder |
| R4379 | Le recodage ne propose ni cette écriture, ni sa paire annulée. | 935, 937 | `db/vat_recoding.rs:424-463` | retirer : cas sans geste, dit au recodage |
| R4380 | Annuler passe l'écriture inverse à la même date. Les deux restent au journal. Le décompte redevient comptabilisable s'il est encore déposé ; rouvert ou remplacé, non. | 937, 939 | `api/vat_returns.rs:1316-1343` ; `svc/decompte_ecriture.rs:835-852, 956-965` | corriger : condition d'état (R4351) |
| R4381 | Annulation refusée si le paiement est rapproché : annulez d'abord le rapprochement. | 937, 939 | `svc/decompte_ecriture.rs:839-843` ; `ftl:6941, 7016` | garder (tableau ; dit deux fois) |
| R4382 | Annulation refusée si une version plus récente est comptabilisée : annulez d'abord la plus récente. | 937, 939 | `svc/decompte_ecriture.rs:844-851` ; `ftl:6942, 7017` | garder (tableau ; dit deux fois) |
| R4383 | Un verrou refuse l'annulation comme toute contre-passation. | 937, 939 | `db/journal_entries.rs:4408` ; `fe/vat-returns/VatReturnSettlementCancelDialog.svelte:35` | garder (tableau) |
| R4384 | Une fois passé, le panneau donne le numéro, la date et le lien de l'écriture. | 939 | `ftl:6940` ; `fe/vat-returns/VatReturnSettlementPanel.svelte:463-470` | retirer : l'écran le montre |
| R4385 | Taux de la dette fiscale nette et taux forfaitaires : Kesh ne comptabilise pas le décompte. Passez l'écriture à la main ; le paiement se suit normalement. | 943 | `core/vat_settlement.rs:178` ; `ftl:6943, 6946, 7018` | garder |
| R4386 | Cette écriture à la main : l'impôt des ventes au débit d'un compte de produits, l'impôt sur les acquisitions au débit de la charge, le tout au crédit du compte au rôle *Décompte TVA*, jamais au compte *TVA due*. | 943 | `ftl:6944` | garder |
| R4387 | Pour un rectificatif, passez seulement l'écart, en sens inverse si l'impôt baisse. | 943 | `ftl:6945, 6870` | garder |
| R4388 | Cette écriture porte l'impôt déclaré, non le reste à payer après acomptes. | 943 | `svc/acomptes_tva.rs:391-392` | garder |
| R4389 | Le panneau *Paiement* montre le montant calculé, la référence RF, le montant confirmé, le statut et l'échéance. | 951 | `fe/vat-returns/VatReturnPaymentPanel.svelte:308-356` | garder (une phrase) |
| R4390 | Pour un rectificatif, le montant calculé affiché est le total de la période. Vous payez l'écart avec la version remplacée, ou vous le recevez s'il est négatif ; si celle-ci n'est pas encore payée, payez-la aussi. | 951 | `fe/vat-returns/VatReturnPaymentPanel.svelte:312-319` ; `core/vat_payment.rs:136-175` ; `ftl:6637` | corriger : « seul l'écart se paie » suppose la version précédente payée |
| R4391 | Une version remplacée peut rester à payer : sa référence et son montant se modifient encore. | 951 | `api/vat_returns.rs:1469-1480` (seuls brouillon et payé refusés) | garder |
| R4392 | Le Comptable et l'Administrateur saisissent la référence RF (facultative), le sens et le montant. | 953 | `api/vat_returns.rs:1562` ; `ftl:6630` ; `fe/vat-returns/VatReturnPaymentPanel.svelte:408-486` | garder |
| R4393 | Le montant est positif ou nul, à deux décimales au plus. « 1.234 » est refusé comme ambigu. | 953 | `core/vat_payment.rs:55-88` ; `fe/journal-entries/balance.ts:90` | corriger : zéro est admis (*Rien à payer*) ; renvoi à la règle commune des montants |
| R4394 | Une référence RF fausse est refusée. | 953 | `fe/vat-returns/VatReturnPaymentPanel.svelte:255-259` | garder (tableau) |
| R4395 | Un montant différent du montant calculé est accepté : Kesh signale l'écart. | 953 | `core/vat_payment.rs:215-252` ; `svc/paiement_tva.rs:173-208` | garder |
| R4396 | Une référence manquante pour un montant à payer est signalée. | 953 | `core/vat_payment.rs:215-252` | garder (fondue dans R4395) |
| R4397 | Rectificatif : si le montant saisi égale le total de la période, Kesh avertit : si la version précédente est payée, seul l'écart reste dû. | — | `core/vat_payment.rs:215-252` ; `svc/paiement_tva.rs:173-208` | ajouter |
| R4398 | Rectificatif : Kesh ne choisit le sens que si vous partez du PDF du portail. Vérifiez-le avant d'enregistrer. | 953 | `core/vat_payment.rs:647-654` ; `fe/vat-returns/VatReturnPaymentPanel.svelte:178-179` | corriger : la proposition remplit le sens |
| R4399 | *Proposer depuis le PDF du portail* remplit les champs ; rien n'est enregistré avant *Enregistrer*. | 955 | `fe/vat-returns/VatReturnPaymentPanel.svelte:158-207` | garder |
| R4400 | Si plusieurs valeurs sont possibles, Kesh les liste sans choisir. S'il ne trouve rien, il le dit. | 955 | `fe/vat-returns/VatReturnPaymentPanel.svelte:184-190` | garder |
| R4401 | Kesh lit les cinq premières pages des cinq derniers PDF du portail joints. Hors francs, il ne propose pas le montant. | — | `svc/paiement_tva.rs:50-52, 357-370` | ajouter (une phrase) |
| R4402 | Statuts : *Ouvert*, *Payé* (*Reçu* pour un remboursement), *En retard*, *Rien à payer*. | 957, 973, 989 | `core/vat_payment.rs:763-782` ; `ftl:6978-6982` | garder (dit trois fois : une seule) |
| R4403 | Échéance du paiement : celle de la remise, 60 jours après la période, ou le dernier jour de février en périodicité annuelle. | 957, 971, 973 | `core/vat_annual.rs:56, 937-944` ; `core/vat_payment.rs:714-729` | garder (dit trois fois : une seule, à l'échéancier) |
| R4404 | Remboursement : l'échéance est 60 jours après le dépôt. | 957, 973 | `core/vat_payment.rs:726-727` | garder (dit deux fois : une seule) |
| R4405 | Un rectificatif à payer garde l'échéance de sa période : déposé après, il est aussitôt *En retard*. S'il est à recevoir, l'échéance est à 60 jours du dépôt. | 957 | `core/vat_payment.rs:712-732` | garder |
| R4406 | Concordance annuelle : pas d'échéance dans Kesh, l'AFC la fixe dans sa facture. | 957 | `core/vat_payment.rs:721-722` | garder |
| R4407 | Passé l'échéance, Kesh signale l'intérêt et le jour d'où il court. Il ne calcule aucun intérêt. | 957, 975, 989 | `core/vat_payment.rs:763-782` ; `ftl:6986-6988` | garder (dit trois fois : une seule) |
| R4408 | Le paiement est proposé au rapprochement dès que le montant est confirmé, même avant la comptabilisation, jamais rapproché d'office. | 959 | `db/vat_liabilities.rs:270-273, 409-411` | garder |
| R4409 | Pour un décompte déposé en méthode effective et non comptabilisé, Kesh avertit : le compte de décompte ne se soldera qu'après la comptabilisation. | 959 | `crates/kesh-db/src/entities/vat_return.rs:120-132` | corriger : aucun avis pour un décompte rouvert, remplacé ou en TDFN |
| R4410 | Une fois le paiement rapproché, la référence et le montant ne changent plus. Annulez d'abord le rapprochement. | 959 | `api/vat_returns.rs:1476-1480` ; `ftl:6631` | garder |
| R4411 | L'échéancier montre, pour une année, chaque échéance de TVA et son statut au jour indiqué. Il ne modifie rien et s'ouvre à tous les rôles. | 965 | `svc/echeancier_tva.rs:65-68` ; `rt/+layout.svelte:179` | garder |
| R4412 | Année non réglée, société inscrite : les périodes sont inconnues ; les corrections et le seuil restent affichés. L'Administrateur la règle dans les paramètres. | 969 | `fe/vat-calendar/VatCalendarScreen.svelte:224-231, 387-388` | corriger : hors inscription, seul le seuil est suivi (R4413) |
| R4413 | Année sans inscription : aucune échéance, aucun acompte ; seul le seuil est suivi. | 969 | `core/vat_calendar.rs:279-281` ; `fe/vat-calendar/VatCalendarScreen.svelte:224-230` | corriger : un acompte déjà saisi pour l'année reste listé (`core/vat_calendar.rs:463-477` ne regarde pas l'inscription) |
| R4414 | Kesh compte 60 jours. La date que l'AFC indique peut différer. | 971 | `svc/echeancier_tva.rs:510` | corriger : « l'AFC indique parfois » n'a pas de source : point à vérifier |
| R4415 | Statuts d'une période : *Déposé*, *Rouvert*, *En retard*, *En brouillon*, *À déposer*, *À venir*, *Non inscrit*. | 971 | `core/vat_calendar.rs:216-240` | garder (tableau) |
| R4416 | Le jour de l'échéance n'est pas en retard, le lendemain l'est. Un brouillon ne protège pas du retard. | 971 | `core/vat_calendar.rs:230-233` | garder |
| R4417 | Le montant est le montant confirmé, sinon le montant calculé, « à confirmer ». Pour un rectificatif, c'est la différence avec la version remplacée. | 973 | `svc/paiement_tva.rs:258-260` ; `fe/vat-calendar/VatCalendarScreen.svelte:341-375` | garder |
| R4418 | Corrections de l'exercice : la période qui contient le 180e jour après la fin de l'exercice, et la finalisation au 240e. | 977 | `core/vat_annual.rs:49, 52` ; `core/vat_calendar.rs:271` | renvoyer : règle de la concordance annuelle (bloc f, `sec:concordance-tva`) |
| R4419 | Sans exercice, Kesh suppose une fin au 31.12 ; sans périodicité réglée, il la suppose et le dit. | 977 | `core/vat_calendar.rs:692-704` ; `fe/vat-calendar/VatCalendarScreen.svelte:409-417` | garder (cas rare, une phrase) |
| R4420 | Acomptes légaux du décompte annuel : trois d'un quart (30 mai, 30 août, 30 novembre), ou un seul de la moitié (30 août) au taux de la dette fiscale nette. | 979, 985 | `core/vat_calendar.rs:65-75, 310` | garder (une seule fois) |
| R4421 | Seuls figurent les acomptes dont l'échéance tombe pendant une inscription. | 979 | `core/vat_calendar.rs:331-355` | garder |
| R4422 | Un acompte légal n'est jamais « en retard » : Kesh ne sait pas s'il a été facturé. | 979 | `core/vat_calendar.rs:387` ; `fe/vat-calendar/VatCalendarScreen.svelte:488-489` | garder |
| R4423 | Dès qu'un acompte est saisi, l'échéancier ne montre plus que les acomptes saisis. L'écran *Acomptes TVA* garde les échéances légales restantes. | 979 | `core/vat_calendar.rs:463-477` ; `fe/vat-instalments/VatInstalmentsScreen.svelte:239-242` | corriger : le chapitre dit qu'un acompte saisi « remplace l'échéance légale », alors que toutes les autres disparaissent aussi |
| R4424 | Seuil de libération : chiffre d'affaires approché, d'après les ventes codées, sinon d'après les comptes de produits. | 981 | `core/vat_calendar.rs:518-528, 577-596` | garder |
| R4425 | Par les ventes codées, les prestations exclues ne comptent pas ; les ventes à l'étranger comptent. | 981 | `core/vat_calendar.rs:518-528` | garder |
| R4426 | Par les comptes de produits, entrent aussi les produits financiers et exceptionnels, et la TVA si vos produits la comprennent. | 981 | `core/vat_calendar.rs:543-545` | garder |
| R4427 | Une vente codée par sa seule ligne de TVA n'est pas comptée. | 981 | `core/vat_calendar.rs:518-528` | garder (une phrase ; l'explication sort) |
| R4428 | Si aucune vente n'est codée et que les produits sont nuls ou négatifs, Kesh n'affiche aucun chiffre. | — | `core/vat_calendar.rs:587-595` ; `fe/vat-calendar/VatCalendarScreen.svelte:515-518` | ajouter |
| R4429 | Société non inscrite, 100 000 CHF atteints : avis d'annoncer l'assujettissement à l'AFC dans les 30 jours. | 981 | `core/vat_settings.rs:282` ; `core/vat_calendar.rs:668-673` ; `svc/echeancier_tva.rs:452` | garder |
| R4430 | Société inscrite, année terminée, chiffre d'affaires et comptes de produits sous 100 000 CHF : avis inverse. | 981 | `core/vat_calendar.rs:674-682` | corriger : les deux montants doivent être sous le seuil |
| R4431 | Kesh avertit seulement : il ne change pas votre inscription. Le seuil des organisations sans but lucratif et la prévision à douze mois ne sont pas calculés. | 981 | `core/vat_calendar.rs:665` (aucun refus) ; `core/vat_settings.rs:282` (un seul seuil) | garder |
| R4432 | L'écran *Acomptes TVA* s'ouvre depuis l'échéancier, le décompte annuel ou une proposition de paiement ; pas de menu. | 985 | `rt/+layout.svelte:177-179` ; `fe/reconciliation/vat-liability-label.ts:188` ; `fe/vat-instalments/VatInstalmentsSummary.svelte:75` | garder |
| R4433 | Tous les rôles le lisent ; le Comptable et l'Administrateur saisissent, modifient, suppriment. | 985 | `svc/acomptes_tva.rs:52-62` ; `api/vat_instalments.rs:314, 435, 523` | garder |
| R4434 | Kesh signale, sans refuser : année sans décompte annuel, numéro ou échéance imprévus, montant sous 500 CHF (1 000 CHF au taux de la dette fiscale nette), paiement d'un autre montant. | 989 | `core/vat_instalments.rs:76-129, 183-195` ; `core/vat_calendar.rs:79, 83` | garder |
| R4435 | Numéro de 1 à 3 ; montant facturé plus grand que zéro, deux décimales au plus ; note de 500 caractères au plus. | 991 | `api/vat_instalments.rs:61, 129-180` ; `ftl:7376-7381` | corriger : le chapitre ne dit ni la borne de la note ni celle du montant |
| R4436 | Refus : référence RF fausse ; numéro déjà saisi pour l'année. | 991 | `api/vat_instalments.rs:272-287` ; `ftl:7375` | garder (tableau) |
| R4437 | Quitter une saisie non enregistrée demande une confirmation ; *Annuler* et Échap ferment sans enregistrer. | 991 | `fe/vat-instalments/VatInstalmentsScreen.svelte:487-489` | retirer : comportement commun aux formulaires |
| R4438 | Le numéro d'un acompte ne se modifie pas : supprimez-le, puis saisissez-le de nouveau. | 991 | `api/vat_instalments.rs:88-89` | garder |
| R4439 | L'acompte se paie par le rapprochement, au compte de décompte TVA. Il compte pour le montant réellement payé. | 993 | `db/vat_liabilities.rs:436-439, 559-561` ; `db/vat_instalments.rs:326` | garder |
| R4440 | Payé, il ne se supprime plus et seule sa note change. Annulez d'abord le rapprochement. | 993 | `api/vat_instalments.rs:393-403, 491-496` ; `ftl:7374` | garder |
| R4441 | Un acompte réglé autrement (écriture à la main, un virement pour deux) reste ouvert, puis en retard. | 993 | `db/vat_liabilities.rs:559-561` (seul chemin qui marque payé) | garder |
| R4442 | Après le dépôt du décompte annuel, le reste à payer est l'impôt moins les acomptes payés. Il devient le montant calculé du panneau *Paiement*. | 995 | `svc/paiement_tva.rs:104-137` ; `svc/acomptes_tva.rs:384-404` | garder |
| R4443 | Le rectificatif d'un décompte annuel ne déduit pas les acomptes : le montant calculé affiché est le total de la période, et ce qui se paie est l'écart (R4390). | 995 | `svc/paiement_tva.rs:145-163` | corriger : le chapitre (l. 995) dit que le montant affiché est l'écart |
| R4444 | Les acomptes ne demandent aucune écriture de plus : leurs paiements sont déjà au compte de décompte. | 995 | `core/vat_settlement.rs:59` | garder |
| R4445 | Acomptes sous la moitié de l'impôt (35 % au taux de la dette fiscale nette) : l'AFC peut révoquer le décompte annuel. Kesh avertit, après le dépôt et si un acompte est saisi. | 999 | `core/vat_instalments.rs:51-53, 154-175` | garder |
| R4446 | Tout ce que porte une ligne de facture fournisseur (code, TVA facturée, taux, part non déductible, acquisition, achat sans impôt préalable, TVA d'importation, méthodes forfaitaires) est écrit au chapitre des factures fournisseurs. | 1220-1286 | `core/purchase.rs:155, 177, 443, 577` ; `db/supplier_documents_vat.rs:360-431, 540-580` | renvoyer : R3135 à R3147, R3166, R3167 (`sec:code-tva-facture-fournisseur`) |
| R4447 | L'écriture d'un achat codé, en méthode effective et contre-prestations convenues : la charge au net plus la TVA non déductible, la TVA déductible au compte d'impôt préalable (400 ou 405), les créanciers au total. Acquisition : la TVA due est aussi au crédit. En reçues, la TVA attend le paiement sur un compte différé (`sec:recu-tva`). En TDFN ou au forfait, en convenues, la charge est au brut. | 1234-1249 | `core/purchase.rs:577, 630, 683-684` ; `core/vat_received.rs:185-216` | corriger : méthode, mode et part non déductible manquaient ; seule partie propre à ce chapitre |
| R4448 | À une date en TDFN ou au taux forfaitaire, Kesh ne propose nulle part un code « sans impôt préalable ». | 1257-1260 | `core/vat_lines_documents.rs:74-76` ; `core/vat_lines.rs:366-385` | corriger : la règle ne vaut qu'aux dates où la société est assujettie |
| R4449 | Kesh juge la déduction à la date de la pièce. En contre-prestations convenues, si vous recevez la facture dans une autre période, datez la pièce à sa réception. | 1288-1292 | `db/supplier_documents_vat.rs:360-381` (taux à la date de la pièce) ; conseil | garder |

## Décomptes

Recomptés par script au 2026-12-29.

| Bloc | Règles | garder | corriger | renvoyer | retirer | ajouter |
|---|---|---|---|---|---|---|
| A | 86 | 44 | 18 | 5 | 12 | 7 |
| B | 76 | 24 | 28 | 7 | 14 | 3 |
| C | 91 | 31 | 41 | 5 | 13 | 1 |
| D | 90 | 60 | 20 | 1 | 9 | 0 |
| E | 101 | 43 | 25 | 13 | 18 | 2 |
| F | 86 | 52 | 10 | 8 | 12 | 4 |
| G | 100 | 70 | 17 | 2 | 8 | 3 |
| Total | 630 | 324 | 159 | 41 | 86 | 20 |

Numéros libres de la plage : R3886 à R3889, R3965 à R3979, R4346 à R4349, R4451 à R4499.
