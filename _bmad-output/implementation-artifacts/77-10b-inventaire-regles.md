# 77-10b : relevé des règles des comptes PayPal, Stripe et Wise

Relevé refait le 2026-12-27 sur `18ff694af5b8cc151564df3684f7173ee8414fe1` ; il remplace celui du 2026-12-09 (64 lignes, dont 20 « à relever », numéros
R201 à R418), antérieur aux Epics 82, 96 et 101. Chaque règle a été lue au code. **269 règles**, R001 à R269, un marqueur `% R###` chacune.

Correctif #2302 (2026-12-27) : R046, R049 à R051, R055, R056, R059, R062, R063, R111, R127 et R215 à R217 réécrites ; huit règles neuves, R055a à R055g et R063a, soit **277**.

Story 120-9 (2026-12-28) : R2290 ajoutée, soit **278** (recomptées depuis le tableau).

Chemins : `api` = `crates/kesh-api/src/routes/` (`api/` = `crates/kesh-api/src/`) ; `db` = `crates/kesh-db/src/repositories/` ; `rec/` =
`crates/kesh-reconciliation/src/` ; `imp/` = `crates/kesh-import/src/` ; `fe` = `frontend/src/lib/features/` ou `frontend/src/routes/(app)/` ;
`ftl` = `crates/kesh-i18n/locales/fr-CH/messages.ftl`. Les gestes chez PayPal, Stripe et Wise (noms de leurs rapports et options) viennent de
l'ancien texte : aucun code ne les prouve, sauf les colonnes et l'option des frais, que l'import contrôle.

## Les règles

### Déclarer un compte PayPal, Stripe ou Wise

| Règle | Contenu | Preuve |
|---|---|---|
| R001 | Un prestataire tient un solde par devise. Kesh tient chaque solde comme un compte bancaire à part, lié à un compte du plan de … | api `bank_accounts.rs:855` (`check_provider_guards_in_tx`) |
| R002 | Cochez Compte PayPal, Compte Wise ou Compte Stripe. | fe page des comptes bancaires, `setFormProvider` (~709-728) ; api `bank_accounts.rs:778` |
| R003 | Le Comptable et l'Administrateur voient les trois pages. Le rôle Consultation ne les voit pas. | fe `(app)/+layout.svelte:~141-163` (`comptableOnly`) ; fe `provider/ProviderReviewPage.svelte:484-491, 561` |
| R004 | Sans compte déclaré, la page le dit et mène à Comptes bancaires. | fe `(app)/+layout.svelte:~141-163` (`comptableOnly`) ; fe `provider/ProviderReviewPage.svelte:484-491, 561` |
| R005 | Le libellé tient sur une ligne et compte 1 à 120 caractères. La casse et les accents ne distinguent pas deux libellés. Le … | api `bank_accounts.rs:740` (`normalize_provider_settings`), `:838` (collation) |
| R006 | Chez un prestataire, un libellé n'a qu'un compte bancaire non archivé par devise. | api `bank_accounts.rs:855` (`check_provider_guards_in_tx`) |
| R007 | Un compte bancaire sert à un seul prestataire : cocher une case décoche les deux autres. | fe page des comptes bancaires, `setFormProvider` (~709-728) ; api `bank_accounts.rs:778` |
| R008 | Le compte lié est obligatoire. Un compte en devise demande la comptabilité multi-devises (§). Sa devise se règle au plan … | api `bank_accounts.rs:855` ; ftl:2242-2296 |
| R009 | Le compte de frais est un compte de charge, actif et postable. Il est en CHF ou dans la devise du solde. Un même compte en CHF … | api `bank_accounts.rs:885-905` ; `rec/provider_review.rs:895` |
| R010 | Le compte de frais est facultatif. Sans lui, Kesh n'écrit aucun frais (§). | api `bank_accounts.rs:885-905` ; `rec/provider_review.rs:895` |
| R011 | L'IBAN est facultatif. Un tel compte n'a pas de QR-IBAN et n'est jamais le compte principal. | api `bank_accounts.rs:638-660` ; ftl:2242-2296 |
| R012 | Le solde d'ouverture se saisit ici pour un compte lié en CHF. En devise, passez-le par une écriture (§). | fe page des comptes bancaires ; fe `bank-accounts/provider.ts` (`providerSummaryLine`) |
| R013 | La liste des comptes bancaires montre une ligne comme « PayPal · PayPal boutique · EUR ». | fe page des comptes bancaires ; fe `bank-accounts/provider.ts` (`providerSummaryLine`) |
| R014 | Dès la première transaction, le prestataire, le libellé et le compte lié ne changent plus. Avant, ils se changent par Modifier. | api `bank_accounts.rs:985` (`refuse_provider_change_in_use`) |
| R2290 | Gardez le compte lié d’un solde, même si vous supprimez tous ses relevés (ajout de la story 120-9, #1579). | api `bank_accounts.rs` (`refuse_provider_change_in_use`), `provider_accept.rs` (`already_posted_entries`) |
| R015 | Le compte de frais et le compte de versement restent modifiables. | api `bank_accounts.rs:985` (`refuse_provider_change_in_use`) |
| R016 | Avant de traiter une conversion entre deux devises étrangères, réglez le compte de conversion (§). | api `provider_accept.rs:1697-1787` (`FX_ACCOUNT_INVALID`) |
| R017 | Sur un compte bancaire clos, Kesh refuse l'import et l'acceptation. Rouvrez-le d'abord (§). | api `provider_imports.rs:462` et api `provider_accept.rs:1735` (`BankAccountClosed`) |
| R018 | Ils manquent à l'import bancaire, à la saisie d'un relevé et à la réconciliation bancaire. Tout passe par la page du … | api `bank_imports.rs:78-87`, `bank_statements_manual.rs:471`, `reconciliation.rs:1341, 2257, 5918, 6403, 7603`, `reconciliation_group.rs:953` ; fe `reconciliation/+page.svelte:38` |
| R019 | Ils manquent aussi au règlement d'une facture client, au paiement d'une facture fournisseur et aux lots de paiement. | db `invoice_settlements_write.rs:249`, `supplier_invoices.rs:3150` ; fe `payment-batches/+page.svelte:221`, `supplier-invoices/[id]/+page.svelte:340`, `SettleInvoiceDialog.svelte:164` ; rattachement ouvert : api `reconciliation.rs:7786, 7911` |
| R020 | Une facture client ou fournisseur payée par un prestataire se règle en deux temps (§). | db `invoice_settlements_write.rs:249`, `supplier_invoices.rs:3150` ; fe `payment-batches/+page.svelte:221`, `supplier-invoices/[id]/+page.svelte:340`, `SettleInvoiceDialog.svelte:164` ; rattachement ouvert : api `reconciliation.rs:7786, 7911` |
| R021 | Un compte déjà rapproché à la réconciliation bancaire, puis déclaré compte de prestataire, garde ses rapprochements. | api `bank_accounts.rs:985` (aucune écriture touchée) |

### Traiter la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R022 | L'import enregistre des transactions, sans rien écrire dans les livres. La revue dit ensuite quoi en faire. Elle a trois listes : | `rec/provider_review.rs:711` (`build_review`) ; fe `provider/ProviderReviewPage.svelte:616, 718, 771` |
| R023 | La revue montre les transactions en attente datées dans l'exercice choisi. La page propose l'exercice en cours. | fe `provider/ProviderReviewPage.svelte:298` ; api `provider_accept.rs:290` (`load_review_in_tx`) |
| R024 | Rien n'est coché d'avance. Une proposition que vous n'acceptez pas revient à la revue suivante. | fe `provider/ProviderReviewPage.svelte:664` |
| R025 | Kesh traite les propositions dans l'ordre des dates, par lots de 500 au plus. | fe `provider/provider-review.api.ts:18` (500) |
| R026 | Un refus ne bloque pas les autres propositions. Le compte rendu en donne la raison. | api `provider_accept.rs:1248` (`run_batch`, point de sauvegarde par proposition) |
| R027 | L'écriture va au journal Banque, à la date de la transaction. | api `provider_accept.rs:1919` (`write_provider_entry`), `:1697` (`entry_refusal`) |
| R028 | Les comptes rendus de l'import et de l'acceptation s'effacent quand vous changez de compte ou d'exercice. | fe `provider/ProviderReviewPage.svelte:347-353` |
| R029 | Le lien Écriture manuelle d'une ligne ouvre la liste des écritures. | fe `provider/ProviderReviewPage.svelte:818-822` |
| R030 | La fenêtre de rattachement montre les écritures du compte du solde, dans la devise de la transaction (§). | fe fenêtre de rattachement ; fe `provider/ProviderReviewPage.svelte:810` |
| R031 | Une vente et son paiement de part et d'autre du 1er janvier paraissent en écarts dans les deux exercices. Les livres sont … | db `provider_review.rs:372-410` (écritures de l'exercice seules) |
| R032 | Kesh écrit un montant en devise au cours mensuel retenu par la société (§). Il lui faut ce cours pour : | api `provider_accept.rs:1787` (`month_rate`), `:1857` ; ftl:2222-2232 |
| R033 | Le cours est celui du mois de la transaction. Entre deux devises étrangères, c'est celui de la devise débitée. Une conversion … | api `provider_accept.rs:1787` (`month_rate`), `:1857` ; ftl:2222-2232 |
| R034 | Une règle d'affectation reconnaît aussi les transactions de PayPal et de Wise (§). Trois filtres facultatifs restreignent sa … | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R035 | Type chez le prestataire (exact) : pour PayPal, le type écrit dans le relevé, par exemple General Payment. Ce type peut … | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R036 | E-mail exact : l'adresse de l'autre partie ; | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R037 | Sens : les entrées, les sorties, ou les deux. | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R038 | Une règle vers un compte en CHF vaut pour toute devise. Vers un compte en devise, elle ne vaut que pour cette devise. | `rec/provider_review.rs:876` (contrepartie CHF ou de la devise) |
| R039 | la transaction, l'écriture, la règle ou un réglage a changé depuis la revue ; la proposition n'est peut-être plus juste ; … | api `provider_accept.rs:871` (`stale`), `:1433` (`rejudge`) |
| R040 | le cours du mois manque ; Kesh ne calculerait pas le montant en CHF ; récupérez-le ou saisissez-le (§), puis acceptez de nouveau | api `provider_accept.rs:1787` (`month_rate`), `:1857` ; ftl:2222-2232 |
| R041 | la date tombe hors d'un exercice ouvert, ou dans une période verrouillée ; Kesh n'écrit rien à une telle date ; un … | api `provider_accept.rs:1919` (`write_provider_entry`), `:1697` (`entry_refusal`) |
| R042 | un compte est gelé à cette date, un décompte de TVA déposé la couvre, ou un exercice postérieur est clos ; ces chiffres sont … | api `provider_accept.rs:1697-1770` (`entry_refusal`) |
| R043 | la règle désigne un compte tenu dans une autre devise que la transaction ; un compte en devise ne reçoit que sa devise ; … | api `provider_accept.rs:1565-1650` (`COUNTERPARTY_CURRENCY_MISMATCH`) |
| R044 | aucun compte de conversion ne convient ; la conversion passe par lui ; un administrateur le désigne (§) | api `provider_accept.rs:1697-1787` (`FX_ACCOUNT_INVALID`) |

### Une transaction ne s'écrit qu'une fois

| Règle | Contenu | Preuve |
|---|---|---|
| R045 | Un virement de Wise vers votre banque figure dans deux relevés. Une seule écriture le porte, et chaque transaction s'y … | `rec/provider_review.rs:1011-1175` (`entry_names`, `first_naming_entry`) |
| R046 | Une transaction est déjà comptabilisée quand une écriture porte le même mouvement, dans le même sens, sur le compte du solde. … | `rec/provider_review.rs` (`entry_names`, `first_naming_entry`, `FreeNames`) ; db `reconciliation_link.rs` (`posted_elsewhere_for_page`) |
| R047 | Pour la seconde moitié d'une conversion, il suffit que l'écriture soit rapprochée de la première. | `rec/provider_review.rs:1011-1175` (`entry_names`) |
| R048 | Ce motif passe avant tous les autres. Kesh refuse aussi l'acceptation, sans rien écrire. | api `provider_accept.rs` (`already_posted_entries`), `:1490` (`rejudge_writing`) |
| R049 | PayPal : « TXN » ou « transaction », un espace, puis l'identifiant de la transaction, par exemple « Commande 12 TXN … | `rec/paypal.rs:100` (`txn_ids_in`) |
| R050 | Stripe : pour un versement, l'identifiant qui commence par po_, par exemple « Versement po_1Exemple ». Pour une charge ou ses … | `rec/stripe.rs:136, 293-303` |
| R051 | Wise : l'identifiant entier, début compris, par exemple « Repas CARD-90000001 » ou « Frais FEE-CARD-90000001 ». | `rec/wise.rs:180, 297` |
| R052 | L'acceptation met elle-même cet identifiant au libellé. | `rec/paypal.rs:190` (`entry_label`) et homologues |
| R053 | Deux transactions du même montant ne se confondent donc pas : seule celle que l'écriture nomme est déjà comptabilisée. | `rec/provider_review.rs:1117` (`names_another`), `:1152` |
| R054 | Ne mettez jamais l'identifiant d'une autre transaction. L'écriture passerait pour celle de l'autre. Kesh pourrait alors écrire … | `rec/provider_review.rs:1117` (`names_another`), `:1152` |
| R055 | Kesh reconnaît une écriture que vous n'avez pas encore rattachée, si son libellé porte l'identifiant de la transaction, sous … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055a | Sinon, Kesh ne la voit pas. C'est le cas d'une écriture sans identifiant, d'une vente passée au net des frais ou par un autre … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055b | Si l'écriture trouvée n'est pas la bonne, corrigez son libellé. Ne la contre-passez que si elle est fausse. Rechargez la page … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055c | Si un paiement sortant et ses frais ont le même montant, une seule écriture les retient tous deux. Rattachez-y la bonne … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055d | Conversion passée à la main : rattachez d'abord le côté que le libellé nomme, puis rechargez la page. N'écrivez pas l'autre côté. | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055e | Paiement par carte converti passé en une écriture : elle n'accepte que l'une des lignes. Annulez ce rapprochement, puis … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055f | La même transaction importée sur deux comptes bancaires d'un même compte du plan : la seconde ligne reste À examiner. … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R055g | Retrait dont la banque a déduit des frais, passé en une écriture déjà rapprochée à la banque : la ligne du prestataire ne s'y … | `rec/provider_review.rs` (`FreeNames::nearest`) ; api `provider_accept.rs` (`already_posted_entries`) |
| R056 | Une écriture sans identifiant, rapprochée de l'autre compte seulement, vaut par prudence pour toute transaction du même … | `rec/provider_review.rs:1034-1050` (`unnamed_and_free`) |
| R057 | Si l'une de ces transactions n'a jamais été écrite, passez son écriture à la main. | `rec/provider_review.rs:1034-1050` (`unnamed_and_free`) |
| R058 | Si vous avez rattaché la mauvaise transaction, annulez d'abord ce rapprochement. Si l'autre compte reste rapproché de … | api `provider_accept.rs:2108` (`accept_link_entry`) |
| R059 | Ne passez jamais une vente deux fois. Kesh reconnaît la vente si son écriture porte l'identifiant du paiement, sous la forme … | api `reconciliation.rs:7786, 7911` ; db `reconciliation_link.rs` (`find_entry_candidates`, `link_entry_in_tx` : montant, devise, ni rapprochée ni contre-passée ; aucune date) |
| R060 | À examiner : rattachez la ligne à l'écriture de la vente. | api `reconciliation.rs:7786, 7911` ; db `reconciliation_link.rs` (`find_entry_candidates`, `link_entry_in_tx` : montant, devise, ni rapprochée ni contre-passée ; aucune date) |
| R061 | Écart, faute d'identifiant dans l'écriture : ajoutez-le au libellé de celle-ci (§). Rechargez la page : Kesh propose le … | `rec/provider_review.rs:711` (l'identifiant au libellé fait la proposition) ; fe `provider/ProviderReviewPage.svelte:771` (aucun bouton sur un écart) |
| R062 | Proposition de genre Règle : ne l'acceptez pas, elle compterait le produit deux fois. Ajoutez l'identifiant au libellé, puis … | `rec/paypal.rs:74-82` ; `rec/provider_review.rs:876` ; fe `provider/ProviderReviewPage.svelte:616-716, 847-905` (bouton de rattachement aux seules lignes à examiner) |
| R063 | Règle déjà acceptée : annulez ce rapprochement (§). Kesh contre-passe l'écriture de la règle, non celle de la vente. … | db `reconciliation_cancel.rs:473, 1009` |
| R063a | Contrôlez vos livres : deux écritures pour la même opération ; garder la vôtre, annuler les rapprochements de celle de Kesh. | api `reconciliation_cancel.rs` (`entry_cancel_outlook`) |
| R064 | Kesh a déjà compté cette vente. Réglez la facture par un compte de passage : un compte d'attente en CHF, qui doit revenir à zéro. | ftl:1085 ; db `invoice_settlements_write.rs:249` ; db `provider_review.rs:372` (`sale_entries`) |
| R065 | Prenez le montant brut, sans déduire les frais : Kesh les écrit à part. | ftl:1085 ; db `invoice_settlements_write.rs:249` ; db `provider_review.rs:372` (`sale_entries`) |
| R066 | Solde en devise : dans l'écriture, entrez le montant reçu en devise. Remplacez ensuite le montant en CHF par celui du … | db `invoice_settlements_write.rs` (`refuse_foreign_currency_accounts_in_tx`) ; db `reconciliation_link.rs:700` (mouvement égal, dans la devise du solde) |
| R067 | Une écriture à la main ne règle pas la facture : elle resterait à payer. Enregistrez donc d'abord le paiement sur sa fiche (§). | fe `supplier-invoices/[id]/+page.svelte:345-350` (`withoutForeignCurrency`), `:1424` ; db `reconciliation_link.rs:700, 1004` |
| R068 | Solde en devise : son compte n'est pas proposé sur la fiche. Faites ainsi : | fe `supplier-invoices/[id]/+page.svelte:345-350` (`withoutForeignCurrency`), `:1424` ; db `reconciliation_link.rs:700, 1004` |
| R069 | Pour les deux soldes, si la ligne est une proposition de genre Règle, ne l'acceptez pas : elle compterait la charge deux fois. … | `rec/paypal.rs:74-82` ; `rec/provider_review.rs:876` ; fe `provider/ProviderReviewPage.svelte:616-716, 847-905` (bouton de rattachement aux seules lignes à examiner) |
| R070 | À la réconciliation bancaire, Kesh refuse d'écrire deux fois la réception d'un versement de prestataire (§). Rattachez-la à … | api `reconciliation.rs` ; chapitre voisin, renvoi |

### Annuler un rapprochement

| Règle | Contenu | Preuve |
|---|---|---|
| R071 | Une transaction acceptée ou rattachée par erreur se détache. Si rien d'autre n'est rapproché de son écriture, Kesh … | db `reconciliation_cancel.rs:584-590, 1130` |
| R072 | Le geste se fait dans le détail du relevé importé, non sur la page du prestataire : | fe `bank-import/[id]/+page.svelte:195-217` ; fe `bank-import/+page.svelte:71` et db `bank_imports.rs:219-232` (aucun filtre de prestataire) |
| R073 | Un retrait, un versement, un virement ou une règle vers un autre compte bancaire ou une carte garde son écriture, si l'autre … | db `reconciliation_cancel.rs:584-590, 1130` |
| R074 | De même, si vous annulez le côté de la banque, l'écriture reste au prestataire. Rattachez-y de nouveau la réception. | db `reconciliation_cancel.rs:584-590, 1130` |
| R075 | Vente rattachée : rien d'autre n'est rapproché de l'écriture de la boutique. L'annulation la contre-passe donc. Repassez … | db `reconciliation_cancel.rs:473, 1009` |
| R076 | Conversion en une écriture : annuler un côté ne retire que son lien. Annuler le second contre-passe l'écriture. | db `reconciliation_cancel.rs:584-590, 1130` |
| R077 | Conversion en deux écritures : annulez chacune des deux transactions. Entre les deux, le compte de conversion n'est pas soldé. | db `reconciliation_cancel.rs:584-590, 1130` |
| R078 | Paiement par carte converti de Wise : annuler une ligne libère toutes les lignes du paiement (§). | db `reconciliation_cancel.rs:1205, 1465` (`PROVIDER_GROUP_SIBLING`) |

### PayPal : importer le relevé

| Règle | Contenu | Preuve |
|---|---|---|
| R079 | PayPal donne ses transactions dans un fichier CSV. Kesh le répartit par devise, chacune vers son compte bancaire. Si … | api `paypal_imports.rs:184, 264` |
| R080 | Kesh n'importe que les lignes au statut Completed. Le compte rendu montre les autres. | api `paypal_imports.rs:70, 80` ; fe `paypal/PaypalImportReport.svelte:38` |
| R081 | Il écarte les lignes Memo et les paires neutres : une retenue, puis sa libération pour le même montant. Le compte rendu les … | api `paypal_imports.rs:70, 80` ; fe `paypal/PaypalImportReport.svelte:38` |
| R082 | Chaque ligne donne une transaction pour le montant brut et une pour les frais. PayPal rend parfois des frais : ils font aussi … | api `paypal_imports.rs:264` (`provider_lines_of_row`) |
| R083 | Une transaction déjà importée est ignorée et comptée. Vous pouvez donc importer des périodes qui se chevauchent. | api `provider_imports.rs:378` (`dedupe_groups`) |
| R084 | Les dates sont celles du fichier, dans le fuseau horaire de votre compte PayPal. | `imp/paypal.rs:417` (aucune conversion) |
| R085 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez les comptes que nomme le message (§) | api `paypal_imports.rs:184, 264` |
| R086 | des colonnes manquent ; Kesh lit chaque colonne à son nom anglais ; exportez le bon rapport, colonnes en anglais | `imp/paypal.rs:35` (`REQUIRED_COLUMNS`) |
| R087 | une ligne est illisible, ou son net ne vaut pas le brut plus les frais ; le solde serait faux ; exportez de nouveau. Le … | `imp/paypal.rs:541` ; ftl:2411-2419 |
| R088 | aucune date ne dit si le jour ou le mois vient en premier ; « 03/04 » peut se lire de deux façons ; exportez une période qui … | `imp/paypal.rs:385, 417` (`decide_date_order`) |
| R089 | des dates suivent deux ordres différents ; Kesh ne saurait lequel croire ; exportez de nouveau, sans retoucher le fichier | `imp/paypal.rs:385, 417` (`decide_date_order`) |
| R090 | ce fichier a déjà été importé ; ses lignes sont déjà là ; exportez une autre période, ou passez à la revue | api `provider_imports.rs:654-665` |

### PayPal : télécharger sans fichier

| Règle | Contenu | Preuve |
|---|---|---|
| R091 | Kesh peut lire les transactions chez PayPal, sans passer par un fichier. Un administrateur pose d'abord les identifiants d'une … | ftl:2499-2526 ; fe `provider-download/ProviderDownloadDialog.svelte` |
| R092 | Le bouton ne paraît que pour un compte réglé. Sinon, seul l'administrateur lit que le téléchargement n'est pas configuré. … | ftl:2499-2526 ; fe `provider-download/ProviderDownloadDialog.svelte` |
| R093 | La mention « bac à sable » signale une installation d'essai : ces transactions ne sont pas réelles. | ftl:2499-2526 ; fe `provider-download/ProviderDownloadDialog.svelte` |
| R094 | La période proposée est l'exercice choisi, jusqu'à aujourd'hui. Une fin future est ramenée à aujourd'hui. | `api/provider_download.rs:185-205` (`check_period`) |
| R095 | PayPal peut mettre trois heures à publier une transaction. Le compte rendu dit jusqu'à quand ses données sont à jour. | ftl:2499-2526 |
| R096 | Kesh lit la période par tranches de 30 jours. La barre avance d'une « fenêtre » à chaque tranche. | `api/paypal_api/mod.rs:54, 56` |
| R097 | Si PayPal demande de patienter, Kesh attend et reprend seul. | `api/provider_download.rs:237` (`MAX_ATTEMPTS`) |
| R098 | Le fichier et le téléchargement se mélangent sans doublon. | api `provider_imports.rs:378` (`dedupe_groups`) |
| R099 | Les dates d'un téléchargement sont à l'heure suisse. Une transaction proche de minuit peut donc avoir une autre date que dans … | `api/paypal_api/` (conversion en heure de Zurich) |
| R100 | Un seul téléchargement tourne à la fois par compte. En relancer un reprend le suivi de celui qui court. Kesh vous dit alors … | `api/provider_download.rs:607` (`start`) |
| R101 | Si Kesh affiche « Suivi perdu », relancez votre période. Rien ne se double. | ftl:2499-2526 |
| R102 | le début suit la fin, ou tombe dans le futur ; il n'y aurait rien à lire ; corrigez les dates | `api/provider_download.rs:185-205` (`check_period`) |
| R103 | le début remonte à plus de trois ans ; PayPal ne garde pas plus ; importez un fichier, ou raccourcissez la période | `api/paypal_api/mod.rs:54, 56` |
| R104 | PayPal refuse les identifiants ou le droit de lecture ; Kesh n'a pas accès aux données ; demandez à l'administrateur de les … | ftl:2499-2526 ; api `paypal_downloads.rs` (un seul import, à la fin) |
| R105 | PayPal ne répond pas après six essais ; le service est indisponible ou limite les demandes ; relancez plus tard | `api/provider_download.rs:237` (`MAX_ATTEMPTS`) |
| R106 | la réponse du prestataire est illisible, ou les transactions d'un versement Stripe n'en font pas le montant ; Kesh importerait … | ftl:2533-2538 ; api `stripe_downloads.rs` (`response_invalid`), api/`stripe/rows.rs:379` |
| R107 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez le compte (§) | ftl:2499-2526 ; api `paypal_downloads.rs` (un seul import, à la fin) |
| R108 | Après un échec, rien n'est enregistré. Relancez la même période. | ftl:2499-2526 ; api `paypal_downloads.rs` (un seul import, à la fin) |

### PayPal : lire la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R109 | Votre boutique passe l'écriture de chaque vente, au débit du compte PayPal. Elle met « TXN » et l'identifiant de la … | `rec/paypal.rs:28, 66, 100` ; db `provider_review.rs:372-410` |
| R110 | Il ne le fait que pour un paiement reçu de l'un de ces types : | `rec/paypal.rs:28-35, 74-82` |
| R111 | Pour un paiement reçu d'un autre type, comme General Payment, Kesh ne propose pas de rattachement. Si l'écriture porte … | `rec/paypal.rs:28-35, 74-82` |
| R112 | Vente rattachée : le paiement rejoint l'écriture de la vente. Rien ne s'écrit. | `rec/paypal.rs:28, 66, 100` ; db `provider_review.rs:372-410` |
| R113 | Frais : une écriture entre le compte de frais et le compte PayPal. | `rec/paypal.rs:66` ; api `provider_accept.rs:2249` |
| R114 | Règle : une écriture à la contrepartie d'une règle d'affectation (§). | `rec/provider_review.rs:876` ; api `provider_accept.rs:2307` |
| R115 | Conversion : les deux côtés d'un change. Kesh passe une écriture si un côté est en CHF, sinon deux, par le compte de conversion. | `rec/provider_review.rs:976, 1220` |
| R116 | Retrait : un virement de PayPal vers votre banque. | `rec/paypal.rs:46` ; api `provider_accept.rs:2464-2475` (`accept_withdrawal`) |
| R117 | Une vente se rattache si une seule écriture de l'exercice porte l'identifiant, pour le même montant brut et la même devise. | `rec/paypal.rs:28, 66, 100` ; db `provider_review.rs:372-410` |
| R118 | Le retrait va au compte lié du compte bancaire principal, prérempli. Sans compte principal, choisissez dans la ligne le Compte … | `rec/paypal.rs:46` ; api `provider_accept.rs:2464-2475` (`accept_withdrawal`) |
| R119 | Une destination préremplie ne se change pas. Si l'argent est arrivé sur un autre compte, n'acceptez pas : voyez les étapes … | fe `reconciliation/paypal/+page.svelte:123-124` (`needsAccount`) |
| R120 | Remboursements, litiges et retenues isolées demandent une règle ou une écriture à la main. | `rec/paypal.rs:66` (genre « autre », règle seulement) |
| R121 | Encaissement sans vente ; aucune écriture ne porte l'identifiant ; importez la vente de la boutique, ou passez-la. Si elle est … | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R122 | Vente sans encaissement ; une vente porte un identifiant absent de PayPal ; importez le relevé manquant, ou corrigez la vente | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R123 | Montant ou devise différents ; la vente ne concorde pas. La ligne donne l'attendu et le trouvé ; corrigez l'écriture de la vente | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R124 | Vente déjà rattachée à une autre transaction ; la vente a été importée deux fois, ou rattachée à la main ; contrôlez l'autre … | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R125 | Plusieurs ventes portent cette TXN ; Kesh ne sait pas laquelle choisir ; rattachez la bonne | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R126 | Compte de frais non réglé ; le compte bancaire n'en a pas ; réglez-le (§) | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R127 | Conversion sans sa paire ; l'autre côté manque ; importez-le, ou passez l'écriture à la main. Si la conversion est déjà … | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R128 | Retrait d'un solde en devise ; Kesh n'écrit que les retraits en CHF ; passez l'écriture à la main | `rec/paypal.rs:46` ; api `provider_accept.rs:2464-2475` (`accept_withdrawal`) |
| R129 | Aucune règle ; rien ne reconnaît la ligne ; si la vente est déjà passée, rattachez la ligne à son écriture : n'en passez pas … | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R130 | Déjà comptabilisée ; l'écriture existe ; rattachez la ligne (§) | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |

### Stripe : importer le rapport

| Règle | Contenu | Preuve |
|---|---|---|
| R131 | Le compte du plan d'un solde Stripe est un compte de transit. Vos ventes y entrent. Les frais et les versements vers votre … | api `stripe_imports.rs:115` |
| R132 | Importez d'abord dans Kesh les ventes de votre boutique. | `rec/stripe.rs:136` (vente reconnue par la charge) |
| R133 | Chaque ligne donne une transaction pour le montant brut et une pour les frais. Chaque versement en donne une pour le net. | api `stripe_imports.rs:219, 269` |
| R134 | Une transaction déjà importée est ignorée et comptée. | api `provider_imports.rs:378` |
| R135 | Le compte rendu donne aussi les versements lus, avec leur net. | ftl:5060-5104 (« Versements lus ») |
| R136 | La date d'une ligne est celle du fuseau choisi à l'export. | `imp/stripe.rs:40-96` |
| R137 | Ne filtrez pas le rapport par catégorie. Kesh calcule chaque versement à partir de toutes ses lignes. Un rapport filtré … | api `stripe_imports.rs:269` (versement = moins la somme des nets) |
| R138 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez les comptes que nomme le message (§) | api `stripe_imports.rs:115` |
| R139 | une colonne manque, comme source_id ou charge_id ; Kesh lit chaque colonne à son nom. Ces deux-là portent l'identifiant de la … | `imp/stripe.rs:40-96, 279` |
| R140 | une ligne n'a pas d'identifiant de versement ; Kesh ne lit que les versements automatiques ; exportez le rapport des … | `imp/stripe.rs:40-96, 279` |
| R141 | un montant porte une virgule, ou le net ne vaut pas le brut moins les frais ; Kesh ne lirait pas le bon montant ; exportez-le … | `imp/stripe.rs:40-96, 279` |
| R142 | ce fichier a déjà été importé ; ses lignes sont déjà là ; exportez une autre période, ou passez à la revue | api `provider_imports.rs:654-665` |
| R143 | C'est le compte où Stripe verse le solde : une banque ou un compte Wise, dans la devise du solde. Ce n'est jamais un compte … | api `bank_accounts.rs:929` ; db `bank_accounts.rs:1920-1970` |
| R144 | Sans lui, les versements vont À examiner. | api `bank_accounts.rs:929` ; db `bank_accounts.rs:1920-1970` |
| R145 | Kesh le contrôle à chaque revue et à chaque acceptation. S'il est archivé, clos ou passé à une autre devise, le versement va À … | api `stripe.rs:108` (`destination_refusal`), `:404` |
| R146 | Dans Modifier, un compte de versement archivé ou clos reste affiché et marqué. Il se vide si vous changez le compte lié. | api `bank_accounts.rs:964` (`payout_is_unchanged`) ; ftl:5223-5229 |

### Stripe : télécharger sans fichier

| Règle | Contenu | Preuve |
|---|---|---|
| R147 | Kesh peut lire les versements directement chez Stripe. Un administrateur pose d'abord une clé en lecture. La marche à suivre … | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R148 | La période désigne les versements payés, selon leur date d'arrivée à l'heure suisse. | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R149 | Le début ne remonte pas à plus de trente ans. | `api/stripe/mod.rs:91` |
| R150 | La barre avance d'un versement à la fois. | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R151 | Un versement récent peut tarder à paraître chez Stripe. Relancez la période plus tard. | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R152 | Les versements manuels ne se téléchargent pas. Le compte rendu les nomme : passez leurs écritures à la main. | api `stripe_downloads.rs:46, 92, 250` |
| R153 | Une monnaie à trois décimales, comme le dinar koweïtien, fait échouer le téléchargement. | `api/stripe/rows.rs:62, 143` |

### Stripe : lire la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R154 | Une charge est le paiement d'un client chez Stripe. Votre boutique passe la vente au débit du compte de transit. Elle met au … | `rec/stripe.rs:136` (vente reconnue par la charge) |
| R155 | « Rattachement à la vente n° … » : la charge rejoint l'écriture de la vente. Rien ne s'écrit. | ftl:5060-5104 ; api `stripe.rs:404` |
| R156 | Frais : une écriture entre le compte de frais et le compte de transit. | ftl:5060-5104 ; api `stripe.rs:404` |
| R157 | « Versement vers … » : une écriture du compte de transit vers le compte de versement. | ftl:5060-5104 ; api `stripe.rs:404` |
| R158 | Une charge se rattache si une seule écriture de l'exercice porte l'identifiant, pour le même montant brut et la même devise. | db `provider_review.rs:372-410` |
| R159 | Aucune règle d'affectation ne s'applique à Stripe. | `rec/stripe.rs:293` |
| R160 | Kesh ne convertit rien : le versement garde la devise du solde. | api `bank_accounts.rs:929` (même devise exigée) |
| R161 | La vente et le versement peuvent avoir des cours différents. L'écart en CHF reste au compte de transit jusqu'à la réévaluation … | api `provider_accept.rs:1787` (cours du mois) |
| R162 | Charge sans vente ; aucune écriture ne porte l'identifiant ; importez les ventes de la boutique, ou passez la vente. Si elle … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R163 | Vente sans charge ; une vente porte un identifiant absent de Stripe ; importez le rapport manquant, ou corrigez la vente | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R164 | Montant ou devise différents ; la vente ne concorde pas. La ligne donne l'attendu et le trouvé ; corrigez l'écriture de la vente | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R165 | Vente déjà rattachée à une autre charge ; la vente a été importée deux fois, ou rattachée à la main ; contrôlez l'autre … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R166 | « Versement incomplet » ; les lignes importées ne font pas le montant du versement ; importez le rapport complet de ce versement | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R167 | « Versement sans réception » ; aucune transaction de la banque ou de Wise n'est encore rattachée à l'écriture du versement ; … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R168 | L'écart demeure jusque-là, même d'un exercice à l'autre. | `rec/stripe.rs:468` (`complete_review`) ; `rec/wise.rs:297` |
| R169 | plusieurs ventes portent le même identifiant ; Kesh ne sait pas laquelle choisir ; rattachez la bonne | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R170 | un frais sans compte de frais ; le compte bancaire n'en a pas ; réglez-le (§) | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R171 | un versement sans compte de versement utilisable ; il manque, ou ne convient plus ; réglez-le (§) | api `stripe.rs:108` (`destination_refusal`), `:404` |
| R172 | un remboursement, ou une autre catégorie Stripe comme un litige ; Kesh ne l'écrit pas ; passez l'écriture à la main | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R173 | un versement qui porte un retour de versement, ou d'un montant positif ou nul ; ce n'est pas un versement ordinaire ; passez … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R174 | « Déjà comptabilisée » ; l'écriture existe ; rattachez la ligne (§) | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |

### Wise : exporter les relevés

| Règle | Contenu | Preuve |
|---|---|---|
| R175 | Wise donne un relevé par solde. Kesh les lit au format CSV. L'export doit indiquer les frais à part, sinon Kesh ne pourrait … | `imp/wise.rs:644` (`check_fees_separated`) ; aucune route de téléchargement Wise |
| R176 | Cochez « Afficher les transactions dont les frais sont indiqués séparément ». | `imp/wise.rs:644` (`check_fees_separated`) ; aucune route de téléchargement Wise |
| R177 | Exportez des périodes jointives, sans trou. Kesh vérifie que l'ouverture d'un relevé égale la clôture du précédent. | api `wise_imports.rs:47-49` (`continuity_gap`) |
| R178 | Ce contrôle ne voit pas des lignes manquantes qui s'annulent, comme une recharge et une dépense du même montant. Un paiement … | api `wise_imports.rs:47-49` (`continuity_gap`) |
| R179 | Un relevé sans aucun frais est accepté, avec ou sans l'option. | `imp/wise.rs:625-661` |
| R180 | La ligne de frais d'une opération peut être tombée juste avant la période. Kesh l'admet une fois par fichier. | `imp/wise.rs:625-661` |
| R181 | Si cette opération est la seule du relevé à porter des frais, Kesh refuse pourtant le fichier. Exportez un jour de plus. | `imp/wise.rs:625-661` |
| R182 | Kesh ne voit pas toujours l'oubli de l'option. Un relevé qui ne porte qu'une seule opération à frais non séparés, et une ligne … | `imp/wise.rs:628-660` |

### Wise : importer les relevés

| Règle | Contenu | Preuve |
|---|---|---|
| R183 | Vous donnez à Kesh le zip de Wise, ou plusieurs fichiers CSV d'un coup. Chaque relevé va au compte bancaire de sa devise. … | api `wise_imports.rs:25, 442, 497-523` |
| R184 | Le compte rendu donne, par fichier, les transactions insérées, les doublons et les soldes d'ouverture et de clôture. | ftl:5148-5221 ; api `wise_imports.rs:413` |
| R185 | Une ligne déjà importée est ignorée et comptée. Un relevé peut donc chevaucher le précédent. | api `wise_imports.rs` (identifiant et sens) |
| R186 | Si un relevé ne commence pas où finissait le précédent, Kesh l'importe et vous en avertit. Il manque peut-être une période. | api `wise_imports.rs:47-49` (`continuity_gap`) |
| R187 | Kesh ne lit que les fichiers CSV à la racine du zip. Le compte rendu nomme les autres. | ftl:5148-5221 ; api `wise_imports.rs:413` |
| R188 | Les dates sont celles du relevé, sans changement de fuseau horaire. | `imp/wise.rs:42-95` |
| R189 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez les comptes que nomme le message (§) | api `wise_imports.rs:25, 442, 497-523` |
| R190 | un relevé n'indique pas les frais à part ; le montant réel de l'opération serait perdu ; exportez-le de nouveau, option cochée (§) | `imp/wise.rs:625-661` |
| R191 | une ligne est illisible, une colonne manque, ou le solde courant ne se suit pas ; le relevé a été retouché ou est incomplet ; … | `imp/wise.rs:538-609` |
| R192 | deux fichiers ont la même devise ; Kesh prend un seul relevé par solde ; importez-les l'un après l'autre | api `wise_imports.rs:25, 442, 497-523` |
| R193 | un relevé a déjà été importé ; ses lignes sont déjà là ; retirez-le de l'envoi | api `wise_imports.rs:25, 442, 497-523` |
| R194 | le zip est illisible, chiffré, trop gros, ou sans relevé CSV ; Kesh ne peut rien y lire ; exportez au format CSV, et donnez le … | api `wise_imports.rs:95, 393-413` |
| R195 | Un zip compte 64 éléments au plus, dossiers compris. | api `wise_imports.rs:95, 393-413` |
| R196 | Le message nomme le fichier en cause. Corrigez-le, puis redonnez tout l'envoi. | api `wise_imports.rs:393-470` (`zip_error`, `csv_error`, `duplicate_currency`) |

### Wise : lire la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R197 | Chaque ligne d'un relevé Wise a un identifiant, dont le début dit la nature. FEE- désigne un frais, CARD- un paiement par … | `rec/wise.rs:180` (`classify`) |
| R198 | Frais : une écriture au compte de frais du solde. | `rec/wise.rs:180` (`classify`) |
| R199 | Conversion : les deux côtés d'un change, au cours de Wise. Kesh passe une écriture si un côté est en CHF, sinon deux, par le … | `rec/provider_review.rs:976, 1220` |
| R200 | Rattachement : la ligne rejoint une écriture déjà passée de l'autre côté. Rien ne s'écrit. | `rec/wise.rs:101` (`LINK_MAX_DAYS`), `:297` |
| R201 | Règle : une écriture à la contrepartie d'une règle d'affectation (§). | `rec/wise.rs:306` (`ruleable`) |
| R202 | Paiement par carte : un paiement converti par Wise (§). | `rec/wise.rs:427, 491` |
| R203 | Un Rattachement ne vaut que pour un virement ou un versement reçu de Stripe. Il demande une écriture déjà rapprochée d'un … | `rec/wise.rs:101` (`LINK_MAX_DAYS`), `:297` |
| R204 | Kesh ne propose jamais l'écriture qui nomme un autre virement. | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R205 | Il peut proposer une réception du même montant venue d'ailleurs. En cas de doute, contrôlez le nom avant d'accepter. | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R206 | Un virement entre deux de vos comptes Wise figure dans deux relevés. Acceptez un côté par une règle, vers le compte du plan de … | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R207 | Au-delà de cinq jours, ce second côté passe Déjà comptabilisée : rattachez-la (§). | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R208 | Deux virements égaux à moins de cinq jours peuvent se proposer tous les deux pour la même écriture. N'acceptez que le bon. | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R209 | Kesh reconnaît un versement de Stripe au nom de l'autre partie, qui contient « stripe ». Aucune règle ne s'y applique. | `rec/wise.rs:306` (`ruleable`) |
| R210 | « L'autre moitié de cette conversion manque » ; le relevé de l'autre devise n'est pas importé, ou l'autre moitié est déjà … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R211 | un frais sans la ligne dont il vient ; le relevé est incomplet ; importez le relevé complet de la période | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R212 | le relevé ne commence pas où finissait le précédent ; une période manque peut-être ; importez-la | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R213 | un frais sans compte de frais ; le compte bancaire du solde n'en a pas ; réglez-le (§) | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R214 | aucune règle ne reconnaît la ligne ; Kesh ne connaît pas la contrepartie ; créez une règle, ou passez l'écriture à la main | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R215 | plusieurs écritures possibles pour un virement ; Kesh ne sait pas laquelle choisir ; rattachez la bonne : la ligne donne … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R216 | un versement Stripe sans son écriture ; Kesh ne trouve pas l'écriture du versement ; acceptez-le à la page Stripe. S'il est … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R217 | « Déjà comptabilisée » ; l'écriture existe ; rattachez la ligne (§). Pour un versement Stripe reçu plus de cinq jours après, … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |

### Wise : un paiement par carte converti

| Règle | Contenu | Preuve |
|---|---|---|
| R218 | Un commerçant suisse vous débite en CHF. Si le solde en CHF ne suffit pas, Wise convertit le reste depuis une autre devise. Le … | api `wise.rs:922-1230` (`accept_card_group`) |
| R219 | La charge prend le montant du commerçant en CHF. Chaque solde est crédité de sa part. | api `wise.rs:922-1230` (`accept_card_group`) |
| R220 | Les frais du paiement vont au compte de frais de leur solde. | api `wise.rs:922-1230` (`accept_card_group`) |
| R221 | La différence de change va au compte de perte ou de gain de la société (§). | api `wise.rs:922-1230` (`accept_card_group`) |
| R222 | Une ligne en CHF importée après l'acceptation de la part en devise se propose seule, par la règle. Rien n'est compté deux fois. | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |
| R223 | aucune règle ne donne un compte en CHF ; Kesh ne connaît pas la charge ; créez la règle. La ligne donne le montant | ftl:5148-5221 ; `rec/wise.rs:427` |
| R224 | un frais sans compte de frais ; Kesh n'en devine aucun ; réglez le compte de frais du solde, puis rechargez la page | api `wise.rs:733` (`fee_accounts_missing`) |
| R225 | une ligne du paiement peut manquer ; le relevé d'un solde ne couvre pas cette date ; importez-le, ou traitez les lignes à la main | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |
| R226 | une part est déjà rapprochée ; le paiement aurait deux écritures ; annulez ce rapprochement (§), ou finissez à la main | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |
| R227 | une ligne est déjà comptabilisée ; une écriture la porte ; rattachez-la. Voyez ce que l'écriture couvre avant de traiter les … | ftl:5148-5221 ; `rec/wise.rs:427` |
| R228 | les lignes n'ont pas la forme attendue ; Kesh ne saurait calculer les parts. Le motif le précise ; traitez chaque ligne à la main | ftl:5148-5221 ; `rec/wise.rs:427` |
| R229 | Chaque ligne d'un paiement à examiner a son propre bouton Rattacher à une écriture. | fe `provider/ProviderReviewPage.svelte:847` |
| R230 | Un solde peu employé peut retenir un paiement sans rapport avec lui, si ses relevés laissent un trou à cette date. Importez le … | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |

### Un montant identique déjà comptabilisé

| Règle | Contenu | Preuve |
|---|---|---|
| R231 | Vous avez peut-être comptabilisé la réception d'un versement à la banque avant de traiter la revue. Accepter le versement … | ftl:2472-2473 ; fe `provider/SameAmountReceivedLine.svelte` |
| R232 | Annulez le rapprochement de la réception (§). | db `reconciliation_cancel.rs:473, 1009` |
| R233 | La pastille ne bloque rien. Un montant égal n'est pas forcément la même opération. | ftl:2472-2473 ; fe `provider/SameAmountReceivedLine.svelte` |
| R234 | Elle ne vaut que pour trois propositions : un versement Stripe, un retrait PayPal et une règle vers un compte bancaire. | api `provider_accept.rs:652-732` |
| R235 | Elle demande une réception du même montant et de la même devise, à cinq jours au plus. Cette réception figure sur un autre … | db `reconciliation_link.rs:1673-1850` |
| R236 | L'écriture de la réception n'est ni contre-passée ni partagée avec une autre transaction. | db `reconciliation_link.rs:1673-1850` |
| R237 | Si plusieurs réceptions conviennent, Kesh montre la plus proche. Une même réception peut paraître sous deux propositions. | db `reconciliation_link.rs:1673-1850` |
| R238 | Une écriture saisie sans transaction rapprochée n'est pas signalée. | db `reconciliation_link.rs:1673-1850` |
| R239 | Pour un retrait, Kesh cherche sur le compte prérempli. Sans compte principal, il ne signale rien. | api `provider_accept.rs:652-732` |
| R240 | Une réception comptabilisée après l'ouverture de la page ne paraît qu'au rechargement. | ftl:2472-2473 ; fe `provider/SameAmountReceivedLine.svelte` |
| R241 | Annuler la réception contre-passe son écriture. Si elle réglait une facture, celle-ci redevient à régler. | db `reconciliation_cancel.rs:473, 1009` |
| R242 | Dans un exercice clos ou une période verrouillée, l'annulation est refusée. Un administrateur rouvre l'exercice ou recule le … | db `reconciliation_cancel.rs:473, 1009` |
| R243 | La pastille ne corrige pas un versement déjà compté deux fois. Contre-passez l'écriture en double. | db `reconciliation_cancel.rs:473, 1009` |

### Le code TVA à l'acceptation

| Règle | Contenu | Preuve |
|---|---|---|
| R244 | Certaines propositions écrivent une charge ou un produit. Kesh montre alors, avant l'acceptation, le code TVA et la ligne de … | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R245 | Trois lignes portent un code : le compte de frais, le compte d'une règle et la charge d'un paiement par carte. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R246 | Le code est celui du compte (§), ou son équivalent pour la méthode de décompte de l'année. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R247 | Un compte sans code par défaut ne propose rien. Si la société est inscrite à la TVA à cette date, vous pouvez en choisir un. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R248 | La liste offre les codes de vente, d'achat et hors du champ de la TVA suisse. Si un code est proposé, elle se limite à ceux de … | fe `provider/vat-proposal.ts:77, 161, 178` ; ftl:5911-5955 |
| R249 | Pour un autre code que celui proposé, la ligne dit « TVA calculée à l'acceptation ». | fe `provider/vat-proposal.ts:77, 161, 178` ; ftl:5911-5955 |
| R250 | Aucune écrit la ligne sans code et sans ligne de TVA. | fe `provider/vat-proposal.ts:77, 161, 178` ; ftl:5911-5955 |
| R251 | Votre choix vaut jusqu'au rechargement de la revue. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R252 | Le montant payé comprend la TVA. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R253 | Méthode effective : Kesh sépare la TVA du montant et l'écrit au compte de TVA désigné. Une part non déductible va à la charge. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R254 | Taux de la dette fiscale nette et taux forfaitaires : la ligne entière porte le code, sans ligne de TVA. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R255 | Société non assujettie à cette date : aucun code imposable. Seuls se posent un code hors champ, une vente non imposable et un … | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R256 | La TVA s'écrit à la date du paiement, même si l'année se décompte selon les contre-prestations reçues. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R257 | Les montants sont en CHF. Une transaction en devise prend le cours du mois du paiement. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R258 | L'impôt préalable d'un achat ne s'écrit que si vous choisissez le code. Kesh le calcule du montant payé, sans avoir vu la … | api `contrepartie_tva.rs:344` (`completer_codage`) |
| R259 | Si la pièce porte la TVA, passez plutôt l'achat par l'Assistant TVA de la saisie. | fe Assistant TVA de la saisie ; ftl:5911-5955 |
| R260 | aucun taux n'existe à cette date pour ce code ; la TVA ne se calcule pas ; un administrateur ajoute le taux dans Paramètres → … | api `contrepartie_tva.rs:412, 427` ; ftl:5911-5955 |
| R261 | le compte de TVA n'est pas désigné, ou ne convient plus ; Kesh ne saurait où écrire ; un administrateur le désigne dans … | api `contrepartie_tva.rs:412, 427` ; ftl:5911-5955 |
| R262 | le code ne vaut pas pour la méthode de l'année, ou pour ce type de compte ; le décompte serait faux ; choisissez un autre code | api `contrepartie_tva.rs:412, 427` ; ftl:5911-5955 |
| R263 | La revue annonce déjà les deux premiers cas. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R264 | Une contrepartie tenue en devise. | api `contrepartie_tva.rs:233` |
| R265 | Un code d'acquisition ou de correction. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R266 | Les frais et l'écart de change d'un paiement par carte converti. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R267 | Les versements, conversions, retraits et rattachements. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R268 | Le rapprochement à la main et l'éclatement d'une transaction bancaire. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R269 | Une charge ou un produit resté sans code se code ensuite par le recodage (§). Le recodage n'ajoute pas la ligne de TVA. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |

## L'ancien texte, phrase par phrase

Découpage mécanique de `git show 45991bb15` : une ligne par phrase ou par point de liste, titres de paragraphe compris. « étapes §N » : la liste d'étapes de la
section N du nouveau chapitre. **faux** : l'ancienne phrase ne se vérifie pas au code.

### Titre

| N° | Ancienne phrase | Sort |
|---|---|---|
| 1 | Comptes PayPal, Stripe et Wise | titre gardé |
| 2 | Ce chapitre garde sa rédaction ancienne. | encadré retiré, le chapitre est réécrit |
| 3 | Il sera réécrit en langage clair. | encadré retiré, le chapitre est réécrit |

### Comptes Wise

| N° | Ancienne phrase | Sort |
|---|---|---|
| 4 | Wise tient un solde par devise. | R001 |
| 5 | Kesh tient chaque solde comme un compte bancaire : un compte bancaire par compte Wise et par devise, lié … | R001 |
| 6 | Les relevés ne s'importent pas par l'import bancaire, mais par la page Mensuel → Wise, ouverte aux … | R018, R022, R003 |
| 7 | Créer les comptes. | titre |
| 8 | Administration → Comptes bancaires → Nouveau compte bancaire, type Compte bancaire, case Compte Wise … | R002, R007 ; étapes §1 |
| 9 | Compte Wise : le libellé qui réunit les soldes d'un même compte Wise (par exemple « Wise Pro »), le même … | R001, R005 |
| 10 | Compte comptable lié : obligatoire ; sa devise est celle du solde. | R008 ; étapes §1 |
| 11 | Un compte du plan en devise exige le multi-devises activé (§multi-devises) et une devise posée sur le … | R008, R006 |
| 12 | Compte de frais : un compte de charge actif et imputable, en CHF ou dans la devise du compte lié, … | R009, R010, R224 |
| 13 | Un même compte de frais en CHF peut servir à vos comptes PayPal, Stripe et Wise (un compte de frais en … | R009 |
| 14 | l'IBAN est facultatif ; le QR-IBAN et la case Compte principal disparaissent --- le compte principal ne … | R011 |
| 15 | Une conversion entre deux devises étrangères passe par le compte de conversion de la société … | R016 |
| 16 | La liste des comptes bancaires montre sous le nom « Wise · <compte> · <devise> ». | R013 |
| 17 | Le libellé et le compte du plan d'un compte Wise ne changent plus dès qu'il porte une transaction ; le … | R014, R015 |
| 18 | Importer les relevés. | titre |
| 19 | Exportez de Wise les relevés comme le dit la section suivante (§wise-export) --- format CSV, option des … | R183 ; étapes §12 |
| 20 | Sur la page Wise, choisissez le compte Wise, puis Importer des relevés Wise (zip ou CSV) : donnez le zip … | R183 ; étapes §12 |
| 21 | La consigne d'export est rappelée sous le bouton. | non repris, l'écran le montre |
| 22 | Chaque relevé va au compte bancaire de sa devise ; une devise sans compte bancaire fait refuser tout … | R183, R189 |
| 23 | Un refus n'importe rien, d'aucun fichier, et dit le fichier en cause : un relevé refusé à sa lecture --- … | R183, R191, R190, R192, R193, R194, R196 |
| 24 | Le compte rendu dit, par fichier : son nom et le zip d'où il vient, sa devise, les transactions insérées … | R184, R185, R187 |
| 25 | Quand un relevé ne commence pas où finissait le précédent du même compte, un avertissement donne les deux … | R186 |
| 26 | Un relevé déjà importé, seul ou dans son zip, est refusé comme déjà importé. | R193 |
| 27 | Le compte rendu reste affiché jusqu'à l'import suivant ou au changement de compte. | R028 |
| 28 | Le rapprochement. | titre |
| 29 | Sous l'import, la page Wise montre la revue du compte Wise choisi sur l'exercice choisi : les … | R022, R023 |
| 30 | Kesh propose, vous acceptez : rien n'est écrit à la lecture de la revue, et aucune proposition n'est … | R022, R024 |
| 31 | Les propositions forment une seule table, triée par date ; la colonne Genre dit leur nature, la colonne Ce … | étapes §2 |
| 32 | Frais : une ligne de frais de Wise (identifiant FEE-…), écrite au compte de frais du compte bancaire de … | R198, R197 |
| 33 | Conversion : les deux moitiés d'une conversion (une dans le relevé de chaque solde, même identifiant), au … | R199 |
| 34 | Rattachement : un virement ou un versement Stripe reçu dont l'autre côté est déjà passé --- une écriture … | R200, R203 |
| 35 | Règle : une règle d'affectation reconnaît la ligne (§comptes-paypal, Règles et filtres ; pour Wise, le … | R201, R035, R209 |
| 36 | Paiement par carte : un paiement par carte converti --- Wise débite le solde en francs, puis convertit le … | R218, R219, R220, R221, R202 |
| 37 | Sans compte de frais sur le solde qui porte le frais, le paiement ne se propose pas, et son acceptation … | R224 |
| 38 | Ses lignes s'affichent sous la proposition : la ligne principale, puis les autres, chacune avec sa date, … | étape 3 de la §14 |
| 39 | Cochez les propositions voulues (Tout cocher ne coche que des propositions), puis Accepter la sélection : … | R025 ; étapes §2 |
| 40 | Le compte rendu dit combien ont été acceptées et combien refusées, et chaque refus par sa transaction et … | R026 ; étapes §2 |
| 41 | Le compte rendu s'efface au changement de compte ou d'exercice. | R028 |
| 42 | Le cours mensuel retenu de la société (§cours-retenu) est exigé pour accepter un frais ou une règle sur un … | R032, R033, R040 |
| 43 | Récupérez ou saisissez le cours (§cours-de-change), puis acceptez de nouveau. | R040 |
| 44 | Une proposition dont la transaction, l'écriture, la règle ou les réglages ont changé depuis la revue est … | R039 |
| 45 | À examiner, et quoi faire. | titre |
| 46 | Chaque ligne dit son motif en une phrase : | R022 |
| 47 | Déjà comptabilisée : une écriture déjà passée porte la ligne (ci-dessous, Écrite une seule fois) ; … | R217, R045 ; étapes §3 |
| 48 | Frais sans compte de frais : réglez le compte de frais du compte bancaire du solde ; | R213 |
| 49 | Aucune règle : créez une règle d'affectation (filtre de type CARD, TRANSFER…), ou passez l'écriture à la … | R214 ; étapes §2 |
| 50 | Plusieurs écritures possibles pour l'autre côté d'un virement (leurs numéros sont cités) : rattachez la … | R215 |
| 51 | Versement Stripe sans l'écriture de son versement : importez le rapport Stripe et acceptez le versement … | R216 |
| 52 | Aucune règle ne s'applique à un versement Stripe. | R209 |
| 53 | Si la société a un compte Stripe, la ligne mène à la page Stripe ; | non repris, l'écran mène à la page |
| 54 | Paiement par carte sans règle : aucune règle ne donne un compte en francs au paiement (son montant est … | R223 |
| 55 | Paiement par carte de forme inattendue (une ligne qui n'est pas au débit, une conversion sans son montant … | R228 |
| 56 | Une ligne du paiement peut manquer : le relevé d'un solde (sa devise est citée) ne couvre pas la date du … | R225 |
| 57 | Une ligne du paiement est déjà comptabilisée : une écriture déjà passée la porte ; rattachez-la à cette … | R227 |
| 58 | Paiement par carte avec un frais, sans compte de frais : le compte bancaire du solde qui porte le frais … | R224 |
| 59 | Une part du paiement est déjà rapprochée : annulez ce rapprochement puis acceptez le paiement entier, ou … | R226 |
| 60 | Les lignes d'un paiement par carte « à examiner » s'affichent sous lui, chacune avec son propre bouton … | R229 |
| 61 | Une ligne qui n'est pas proposée se traite à la main : passez l'écriture (en devise pour un solde en … | étapes §2 |
| 62 | Les écarts. | titre |
| 63 | L'autre moitié de cette conversion manque : importez le relevé de l'autre devise (ou elle est déjà … | R210, R211, R212 |
| 64 | Écrite une seule fois. | titre |
| 65 | Une transaction Wise n'est écrite qu'une fois, par la même règle que les transactions PayPal et Stripe … | R046, R051, R052 |
| 66 | Elle passe alors à examiner sous Déjà comptabilisée, au lieu de toute proposition qui l'écrirait, et son … | R045, R048, R227 |
| 67 | Typiquement, un virement de Wise vers votre banque, rattaché des deux côtés, puis annulé côté Wise : … | R073 |
| 68 | Deux virements du même montant ne se confondent pas : seul celui que l'écriture nomme est déjà … | R053, R204 |
| 69 | Un virement entre deux de vos comptes Wise figure dans les deux relevés : acceptez-le d'un côté (sa règle, … | R206 |
| 70 | Au-delà des cinq jours, la ligne passe à examiner sous Déjà comptabilisée : rattachez-la depuis la … | **faux** : le geste est sur la page Wise, R207 |
| 71 | Sous deux identifiants différents, l'écriture ne dit pas laquelle de deux réceptions du même montant, dans … | R208 |
| 72 | Une réception venue d'ailleurs, du même montant dans les cinq jours, peut aussi vous être proposée : en … | R205 |
| 73 | Une écriture passée à la main, dont le libellé ne porte l'identifiant d'aucun virement --- aucun … | R056, R057 |
| 74 | Si vous passez vous-même l'écriture d'une ligne Wise, mettez au libellé son identifiant Wise : Kesh … | R051 ; étapes §2 |
| 75 | Une écriture que vous avez passée à la main et pas encore rattachée n'est pas vue : rattachez-la avant … | R055 |
| 76 | Annuler un paiement par carte groupé. | titre |
| 77 | Ses lignes sont rapprochées sur la même écriture : annuler le rapprochement de l'une d'elles, depuis la … | R078 ; « depuis la réconciliation » est **faux**, R072 |
| 78 | Limites. | titre |
| 79 | Les dates sont celles de l'export, sans conversion de fuseau horaire ; pas de téléchargement automatique … | R188, R175 |
| 80 | Le code TVA se pose à l'acceptation, au choix de l'utilisateur : voir §tva-acceptation. | renvoi unique, étape 6 de la §2 |
| 81 | Une facture fournisseur ne se paie pas depuis un compte Wise : réglez-la par un compte interne ou par une … | R019, R067 |
| 82 | Un compte Wise n'est proposé ni à l'import bancaire, ni à la saisie d'un relevé, ni au règlement d'une … | R018, R019 ; l'API est au guide de l'intégrateur |
| 83 | Ses lignes se traitent par la page Wise, sans quoi une conversion ou des frais pourraient s'écrire deux fois. | R018 |
| 84 | Continuité des relevés : Kesh tient pour complet l'intervalle entre deux relevés d'un solde quand … | R177 |
| 85 | Des lignes non importées qui s'annulent (une recharge et une dépense du même montant, ou un solde resté à … | R178 |
| 86 | Exportez chaque solde sur des périodes jointives, sans trou. | R177 |
| 87 | Solde en devise peu utilisé : si ses relevés encadrent la date d'un paiement par carte sans se suivre … | R230 |
| 88 | Importez le relevé qui comble l'intervalle, ou traitez la ligne à la main. | R230 |
| 89 | Part arrivée après coup : un paiement par carte dont une ligne de carte est déjà rapprochée passe « à … | R226 |
| 90 | La ligne en francs d'un paiement importée après le paiement groupé de sa part en devise se propose seule … | R222 |
| 91 | Un frais de carte passé seul ne bloque rien : il va au compte de frais, comme dans le paiement groupé, et … | non repris : cas rare, aucun compte faux (angle mort) |

### Exporter les relevés de Wise

| N° | Ancienne phrase | Sort |
|---|---|---|
| 92 | Wise tient un solde par devise ; Kesh importe ses relevés au format CSV, un par solde, par la page Mensuel … | R175 ; l'API est au guide de l'intégrateur |
| 93 | Pour les obtenir, dans Wise : | étapes §11 |
| 94 | ouvrez l'export des relevés, choisissez la période et le format CSV ; | étapes §11 |
| 95 | cochez l'option « Afficher les transactions dont les frais sont indiqués séparément ». | R176 |
| 96 | Sans elle, Wise met dans le montant de chaque opération ses frais compris, et aucune ligne de frais à part … | R175, R190 |
| 97 | Un tel relevé est refusé, avec la consigne de l'exporter de nouveau en cochant l'option ; | R190 |
| 98 | téléchargez le fichier zip que Wise propose, et donnez-le à Kesh tel quel, sans le décompresser : Kesh en … | R183 ; étapes §11 |
| 99 | Vous pouvez aussi donner les fichiers CSV un à un. | R183 |
| 100 | Ce qu'il faut savoir : | titre |
| 101 | Un relevé sans aucun frais sur la période est accepté, avec ou sans l'option : les deux exports sont alors … | R179 |
| 102 | Le contrôle des frais se fait par fichier. | R180 (« une fois par fichier ») |
| 103 | Une opération à frais dont la ligne de frais est restée hors de la période (elle la précède d'une … | R180 |
| 104 | Mais si c'est la seule opération à frais du relevé, le relevé est refusé alors même que l'option était … | R181 |
| 105 | Dans le zip, Kesh ne lit que les fichiers .csv placés à la racine ; un dossier, un PDF, un fichier XML ou … | R187 |
| 106 | Un zip sans aucun relevé CSV (un export CAMT ou PDF) est refusé : exportez au format CSV. | R194 |
| 107 | Un zip démesuré (plus de 64 entrées, dossiers et fichiers ignorés compris, ou plus décompressé que la … | R195, R194 |
| 108 | Si deux entrées de l'archive portent le même nom, Kesh n'en lit qu'une, sans le signaler ; Wise n'en … | non repris : cas rare, Wise n'en produit pas (angle mort) |
| 109 | Une limite du contrôle des frais : un relevé exporté sans l'option, mais qui contient une ligne de frais … | R182 |
| 110 | Wise n'a produit aucun tel relevé ; vérifiez que l'option était cochée. | R182 |
| 111 | Un refus n'importe rien : ni le fichier en cause, ni les autres relevés du zip. | R183 |
| 112 | Corrigez l'export, puis donnez de nouveau le zip entier. | R196 |
| 113 | Le compte rendu de l'import (fichier, zip d'origine, lignes lues, importées, ignorées comme doublons, … | non repris, sans conduite à tenir |
| 114 | Un relevé déjà importé, seul ou dans son zip, est refusé comme déjà importé. | R193 |

### Comptes PayPal

| N° | Ancienne phrase | Sort |
|---|---|---|
| 115 | Kesh tient le solde d'un compte PayPal comme celui d'un compte bancaire : un compte bancaire par compte … | R001 |
| 116 | Le relevé ne s'importe pas par l'import bancaire, mais par la page Mensuel → PayPal, qui importe le … | R018, R079, R022 |
| 117 | La page est ouverte aux comptables et aux administrateurs. | R003 |
| 118 | Créer les comptes. | titre |
| 119 | Administration → Comptes bancaires → Nouveau compte bancaire, type Compte bancaire, case Compte PayPal … | R002 ; étapes §1 |
| 120 | Compte PayPal : le libellé qui réunit les soldes d'un même compte PayPal (par exemple « PayPal www »), le … | R001 |
| 121 | La casse et les accents ne distinguent pas deux libellés (« PayPal Zürich » et « paypal zurich » désignent … | R005 ; « ß » et « ss » : cas rare (angle mort) |
| 122 | Compte comptable lié : obligatoire ; sa devise est celle du solde. | R008 |
| 123 | Un compte du plan en devise n'est offert qu'au compte PayPal --- il exige le multi-devises activé … | **faux** : Wise et Stripe l'admettent aussi ; R008, R006 |
| 124 | Compte de frais : un compte de charge actif et imputable, en CHF ou dans la devise du compte lié. | R009 |
| 125 | Il est facultatif : sans lui, les frais vont « à examiner » ; | R010, R126 |
| 126 | l'IBAN est facultatif ; le QR-IBAN et la case Compte principal disparaissent --- le compte principal ne … | R011 |
| 127 | Un compte en devise ne reçoit pas de solde d'ouverture par cet écran : passez-le par une écriture en … | R012 |
| 128 | La liste des comptes bancaires montre sous le nom « PayPal · <compte> · <devise> ». | R013 |
| 129 | Un compte PayPal n'a pas de bouton Lier : son compte du plan se change par Modifier, tant qu'il ne porte … | R008, R014, R015 |
| 130 | Exporter le relevé de PayPal. | titre |
| 131 | Dans PayPal, rapport d'activité, rapport « Balance affecting transactions », au format CSV, colonnes en … | étapes §5, R086 ; le message nomme les colonnes manquantes |
| 132 | Les dates doivent dire leur ordre : une date à barre oblique dont le jour dépasse 12 suffit ; un fichier … | R088 |
| 133 | Importer. | titre |
| 134 | Sur la page PayPal, choisissez le compte PayPal, puis Importer le CSV PayPal. | étapes §5 |
| 135 | Kesh répartit le fichier par devise, chacune vers le compte bancaire de sa devise ; une devise sans compte … | R079, R085 |
| 136 | Rien n'est importé d'un fichier refusé : colonnes manquantes nommées, lignes en erreur avec leur numéro et … | R086, R087, R088 |
| 137 | L'import : | titre |
| 138 | n'importe que les lignes au statut Completed ; les autres sont listées au compte rendu, avec les lignes … | R080, R081 |
| 139 | fait de chaque ligne deux transactions : le brut, et les frais sur une ligne à part --- y compris les … | R082 |
| 140 | écarte les doublons : une transaction déjà importée sur le même compte (même identifiant PayPal) est … | R083 |
| 141 | Le compte rendu reste affiché jusqu'à l'import suivant ou au changement de compte ou d'exercice : par … | R028, R080, R083 |
| 142 | Télécharger depuis PayPal. | titre |
| 143 | Quand l'administrateur a posé les identifiants d'une application PayPal pour ce compte (manuel … | R091, R092, R093 |
| 144 | Sans ces identifiants, le bouton n'apparaît pas et l'import du CSV reste seul (l'administrateur lit « … | R092 |
| 145 | Le bouton ouvre une fenêtre : | étapes §6 |
| 146 | La période : Du et Au, proposés sur l'exercice choisi en tête de page, la fin ramenée à aujourd'hui. | R094 ; étapes §6 |
| 147 | Le début ne peut être ni dans le futur, ni plus de trois ans en arrière (l'historique de PayPal ne remonte … | R102, R103, R094 ; la première heure du jour le plus ancien : détail interne, non repris |
| 148 | Le délai de PayPal : une transaction peut mettre jusqu'à trois heures à paraître dans l'API. | R095 |
| 149 | Le compte rendu dit « Données du prestataire à jour jusqu'au … » : une transaction plus récente n'y est … | R095 |
| 150 | La progression : Kesh lit la période par tranches de 30 jours, les « fenêtres » --- « fenêtre 2/3 », avec … | R096 |
| 151 | Quand PayPal limite le nombre de demandes, la fenêtre l'annonce (« Le prestataire demande de patienter : … | R097 |
| 152 | Le compte rendu est celui de l'import du CSV (par devise, insérées et doublons, puis les lignes écartées), … | étape 4 de la §6 |
| 153 | Un échec dit pourquoi --- identifiants refusés, application sans la fonction de lecture, PayPal … | R104, R105, R107, R106, R108 |
| 154 | Fermer la fenêtre n'arrête pas le téléchargement : le serveur le poursuit. | étape 4 de la §6 |
| 155 | Relancer le téléchargement de ce compte le retrouve et en reprend le suivi, quelle que soit la période … | R100 |
| 156 | Si la période que vous demandez n'est pas la sienne, la fenêtre le dit (« Un téléchargement du … au … est … | R100 |
| 157 | Une fin future comptant pour aujourd'hui, la même période demandée jusqu'à la fin de l'exercice n'est pas … | R094 |
| 158 | Si le suivi se perd (serveur redémarré, réseau), la fenêtre dit « Suivi perdu » : relancez la même … | R101 |
| 159 | Mélanger le CSV et le téléchargement est sans risque : les doublons se reconnaissent à l'identifiant de … | R098 |
| 160 | Relancer une période déjà téléchargée rend « 0 transaction insérée ». | R098 |
| 161 | Le rapprochement. | titre |
| 162 | En tête de page, à côté du compte PayPal, choisissez l'exercice : la page liste les propositions, les … | R023, R022 ; étapes §2 |
| 163 | Vente rattachée : les ventes viennent de vos boutiques, qui passent elles-mêmes l'écriture de vente au … | R109, R049 |
| 164 | Kesh propose de rattacher l'encaissement à l'écriture de même identifiant, de même montant brut et de même … | R112, R117, R110, R111 |
| 165 | Frais : une écriture entre le compte de frais et le compte PayPal ; | R113 |
| 166 | Règle : une règle d'affectation qui reconnaît la transaction (§regles-affectation) ; | R114 |
| 167 | Conversion : les deux côtés d'une conversion de devises, appariés par leur référence. | R115 |
| 168 | Quand un côté est en francs, une écriture au CHF réel de ce côté, que les deux transactions pointent ; … | R115, R032, R033 |
| 169 | Retrait : un virement du solde PayPal vers le compte du plan du compte bancaire principal de la société ; … | R116, R118, R128 |
| 170 | Cochez les propositions (Tout cocher au besoin), puis Accepter la sélection : Kesh les accepte par lots de … | R025, R026, R039, R040, R041 |
| 171 | Un retrait sans compte de destination reste décoché tant que vous n'en choisissez pas un. | R118 |
| 172 | Les écarts trouvent les erreurs des boutiques : Encaissement sans vente (aucune écriture ne porte … | R121, R122, R123, R124 |
| 173 | À examiner : plusieurs ventes portent la même TXN, compte de frais non réglé, conversion sans sa paire, … | R125, R126, R127, R128, R129, R130 |
| 174 | Pour une telle ligne --- sauf Déjà comptabilisée, qui se rattache à l'écriture existante sans en passer … | R030 ; étapes §2 |
| 175 | Règles et filtres. | titre |
| 176 | Une règle d'affectation peut porter, en plus de son critère, trois filtres facultatifs : Type chez le … | R034, R035, R036, R037 |
| 177 | Elle ne s'applique qu'à une transaction qui satisfait le critère existant et chaque filtre posé ; le … | R034 |
| 178 | Limite : deux règles actives ne peuvent pas porter le même critère et la même valeur, même avec des … | au chapitre de la réconciliation bancaire |
| 179 | La contrepartie d'une règle peut être un compte en devise : la règle ne vaut alors que pour les … | R038 |
| 180 | À l'acceptation, une règle dont la contrepartie est tenue dans une autre devise que celle de la … | R043 |
| 181 | Annuler. | titre |
| 182 | Une transaction rapprochée par la page se dé-rapproche comme toute autre (§annuler-rapprochement). | R071 |
| 183 | Pour une conversion à une écriture, annuler un côté ne retire que son lien ; annuler le second … | R076 |
| 184 | Pour une conversion à deux écritures, annulez chacune de ses deux transactions : entre les deux, le compte … | R077 |
| 185 | Une transaction n'est écrite qu'une fois : annuler le côté PayPal d'un retrait, ou d'une règle dont la … | R073 |
| 186 | Kesh ne propose alors plus la transaction : elle passe à examiner sous Déjà comptabilisée --- avant tout … | R045, R048 |
| 187 | Rattachez-la à cette écriture (Rattacher à une écriture). | étapes §3 |
| 188 | La règle vaut pour les règles, les conversions et les retraits : une transaction est déjà comptabilisée … | R046, R047, R052 |
| 189 | Deux transactions du même montant sur le même compte PayPal ne se confondent donc pas : seule celle que … | R053 |
| 190 | Une écriture qui nomme la transaction passe toujours avant les autres. | R053, R204 |
| 191 | Une écriture dont le libellé ne porte aucun identifiant (passée à la main, puis rattachée des deux côtés) … | R056, R057 |
| 192 | Une telle écriture encore rapprochée côté PayPal (le retrait d'un mois passé, du même montant) ne bloque rien. | R056 (« rapprochée de l'autre compte seulement ») |
| 193 | Les frais que Kesh écrit ne sont jamais déjà comptabilisés : leur écriture n'est rapprochée d'aucun autre … | non repris, aucune conduite à tenir |
| 194 | Si vous avez rattaché par erreur l'autre transaction à cette écriture, la transaction nommée reste Déjà … | R058 |
| 195 | Une écriture que vous avez passée à la main et pas encore rattachée n'est pas vue : rattachez-la avant … | R055 |
| 196 | À l'inverse, annuler le côté banque d'un retrait rattaché ne retire que le lien de la réception : … | R074, R070 ; la version est à l'annexe |
| 197 | Limites. | titre |
| 198 | Les dates d'un CSV sont celles de l'export, sans conversion de fuseau horaire (le fuseau du compte PayPal) … | R084, R099 |
| 199 | Une transaction proche de minuit peut donc tomber un autre jour selon la source --- jamais en double. | R099, R098 |
| 200 | Une vente et son encaissement de part et d'autre du 1er janvier paraissent en écarts dans les deux exercices. | R031 |
| 201 | Remboursements, litiges et retenues isolées vont « à examiner » : passez l'écriture à la main, puis … | R120 ; étapes §2 |
| 202 | Le code TVA se pose à l'acceptation, au choix de l'utilisateur (§tva-acceptation). | renvoi unique, étape 6 de la §2 |
| 203 | Aucune écriture de vente n'est créée (elles viennent des boutiques). | R079 |
| 204 | Le téléchargement depuis PayPal se lance à la main, période par période (§paypal-telecharger) ; Kesh ne … | R091 |
| 205 | Sans identifiants posés par l'administrateur, le fichier s'exporte et s'importe à la main. | R092 |
| 206 | Une facture fournisseur ne se paie pas depuis un compte PayPal (ni depuis sa fiche, ni par un lot de … | R019, R020 |
| 207 | Remède : réglez la facture par un compte interne, ou passez l'écriture à la main (en devise pour un solde … | R067, R068 ; l'écriture à la main seule était **fausse** : la facture restait à payer |
| 208 | Un compte PayPal n'est proposé ni à l'import bancaire, ni à la saisie d'un relevé, ni au règlement d'une … | R018, R019 ; l'API est au guide de l'intégrateur |
| 209 | Restent ouverts le rattachement à une écriture passée à la main et l'annulation d'un rapprochement : c'est … | étapes §2, R071 ; le rejet et les règles n'écrivent rien, non repris |
| 210 | Un compte rapproché par la réconciliation générique avant d'être déclaré compte PayPal garde ses … | R021 |

### Compte Stripe

| N° | Ancienne phrase | Sort |
|---|---|---|
| 211 | Kesh tient le solde d'un compte Stripe comme celui d'un compte PayPal (§comptes-paypal) : un compte … | R001, R131 |
| 212 | Le rapport de Stripe ne s'importe pas par l'import bancaire, mais par la page Mensuel → Stripe, qui … | R018, R022 |
| 213 | La page est ouverte aux comptables et aux administrateurs ; sans compte Stripe, elle le dit et renvoie aux … | R003, R004 |
| 214 | Créer les comptes. | titre |
| 215 | Administration → Comptes bancaires → Nouveau compte bancaire, type Compte bancaire, case Compte Stripe … | R002, R007 ; « exclut *Compte PayPal* » : incomplet, exclut aussi *Compte Wise* |
| 216 | Compte Stripe : le libellé qui réunit les soldes d'un même compte Stripe (par exemple « Stripe boutique … | R001 |
| 217 | La casse et les accents ne distinguent pas deux libellés (« Stripe Zürich » et « stripe zurich » désignent … | R005 |
| 218 | Compte comptable lié : obligatoire ; sa devise est celle du solde (un compte en devise exige le … | R008, R006 |
| 219 | Compte de frais : un compte de charge, en CHF ou dans la devise du solde ; sans lui, les frais vont « à … | R009, R010 |
| 220 | Compte bancaire de versement : le compte où Stripe verse le solde --- une banque, ou un compte Wise, dans … | R143 |
| 221 | Le choix ne se vide que si vous changez le compte du plan lié : il se vide alors si la destination n'est … | R146 |
| 222 | Tant que le compte du plan lié ne change pas, une destination archivée ou close depuis reste choisie et … | R146, R144, R145 |
| 223 | l'IBAN est facultatif ; le QR-IBAN et la case Compte principal disparaissent --- le compte principal ne … | R011 |
| 224 | La liste des comptes bancaires montre sous le nom « Stripe · <compte> · <devise> » ; un compte Stripe n'a … | R013, R014 |
| 225 | Un compte Stripe n'est proposé ni à l'import bancaire, ni à la saisie d'un relevé, ni au règlement d'une … | R018, R019 |
| 226 | Exporter le rapport de Stripe. | titre |
| 227 | Dans Stripe, Rapports → Rapprochement des versements (Payout reconciliation), rapport détaillé (Itemized), … | étapes §8 |
| 228 | ajoutez la colonne source_id (ou charge_id) : c'est elle qui porte l'identifiant de la charge (ch_… ou … | R139 ; étapes §8 |
| 229 | les montants en points décimaux, tels que Stripe les exporte ; | R141 |
| 230 | choisissez le fuseau horaire voulu : la date de chaque ligne est celle du fuseau de l'export ; | R136 ; étapes §8 |
| 231 | ne filtrez pas le rapport par catégorie : Kesh calcule chaque versement à partir de toutes ses lignes ; un … | R137 |
| 232 | prenez le rapport des versements automatiques : une ligne sans identifiant de versement … | R140 |
| 233 | Importer. | titre |
| 234 | Sur la page Stripe, choisissez le compte Stripe, puis Importer un rapport Stripe. | étapes §8 |
| 235 | Kesh répartit le rapport par devise, chacune vers le compte bancaire de sa devise ; une devise sans compte … | R138 |
| 236 | Chaque ligne donne une transaction pour son brut et une pour ses frais, et chaque versement une … | R133, R134 |
| 237 | Le compte rendu, affiché jusqu'au prochain import, donne par devise les transactions insérées et les … | R028, R134, R135 |
| 238 | Les ventes, elles, viennent de vos boutiques : importez-les avant le rapport Stripe, pour que chaque … | R132 |
| 239 | Télécharger depuis Stripe. | titre |
| 240 | Quand l'administrateur a posé une clé restreinte en lecture pour ce compte Stripe (manuel … | R147, R092, R093 |
| 241 | Sans clé, le bouton n'apparaît pas et l'import du rapport reste seul (l'administrateur lit « … | R092 |
| 242 | Le bouton ouvre la même fenêtre que celle de PayPal (§paypal-telecharger) : | R147 |
| 243 | La période : Du et Au, proposés sur l'exercice choisi, la fin ramenée à aujourd'hui ; elle désigne les … | R148, R094 |
| 244 | Aucune limite de durée (un début plus de trente ans en arrière est refusé, et le refus dit cette limite) ; … | « aucune limite » : **imprécis**, R149 ; R094 |
| 245 | Les délais : un versement récent peut tarder à paraître chez Stripe ; relancez la période plus tard, il … | R151 |
| 246 | La progression : Kesh lit d'abord la liste des versements, puis les transactions de chaque versement --- « … | R150 |
| 247 | Quand Stripe limite le nombre de demandes, la fenêtre l'annonce et Kesh reprend seul. | R097 |
| 248 | Le compte rendu est celui de l'import du rapport (par devise, insérées et doublons, puis les versements … | R152 |
| 249 | Un échec dit pourquoi --- clé refusée, droits insuffisants, Stripe indisponible ou limitant les demandes … | R104, R105, R107, R106, R108 |
| 250 | Fermer la fenêtre n'arrête pas le téléchargement, et un seul tourne à la fois par compte, comme pour PayPal. | R100 ; étape 4 de la §6 |
| 251 | Mélanger le rapport et le téléchargement est sans risque : les doublons se reconnaissent à l'identifiant … | R098 |
| 252 | Relancer une période déjà téléchargée rend « 0 transaction insérée ». | R098 |
| 253 | Le schéma comptable. | titre |
| 254 | La boutique passe la vente au débit du compte de transit, dans la devise de la vente, l'identifiant de la … | R154 |
| 255 | Le rapport de Stripe porte ensuite la charge (le brut encaissé), ses frais, et le versement du net vers … | R154, R133 |
| 256 | Kesh rattache la charge à la vente, sans nouvelle écriture ; il écrit les frais (compte de frais contre le … | R155, R156, R157, R032, R027 |
| 257 | Le versement est écrit sans code TVA ; les frais portent le code que vous avez laissé ou choisi à … | R245, R267 |
| 258 | Les propositions. | titre |
| 259 | En tête de page, à côté du compte Stripe, choisissez l'exercice : la page liste les propositions, les … | R023, R022 |
| 260 | Rien n'est coché d'office : | R024 |
| 261 | Rattachement à la vente n° … : une charge, rattachée à l'unique écriture de vente de l'exercice qui porte … | R155, R158 |
| 262 | Frais : une écriture entre le compte de frais et le compte de transit ; | R156 |
| 263 | Versement vers <compte de versement> : l'écriture du versement vers le compte de versement réglé. | R157 |
| 264 | Cochez les propositions (ou Tout cocher), puis Accepter la sélection : Kesh rejuge chaque proposition, et … | R026, R039 ; étapes §2 |
| 265 | Une proposition que vous n'acceptez pas n'est pas perdue : elle reste proposée à la revue suivante. | R024 |
| 266 | Les écarts et quoi faire. | titre |
| 267 | Charge sans vente : aucune écriture de vente ne porte l'identifiant --- importez les ventes de la … | R162 |
| 268 | Vente sans charge : une écriture de vente porte un identifiant qu'aucune charge du rapport ne porte --- le … | R163 |
| 269 | Montant ou devise différents : la vente n'a pas le montant ou la devise de la charge (attendu et trouvé … | R164, R165 |
| 270 | Versement incomplet : les lignes importées du versement ne font pas son montant (typiquement un versement … | R166 |
| 271 | Versement sans réception : le versement est écrit, mais aucune transaction de votre banque ou de Wise … | R167 |
| 272 | Importez le relevé du compte de destination du versement. | R167 |
| 273 | Compte de banque ordinaire : à la Réconciliation bancaire, la ligne de la banque se signale --- « La … | R168, R070 ; la version est à l'annexe ; les boutons désactivés sont au chapitre de la réconciliation |
| 274 | Compte Wise : la réconciliation bancaire n'offre pas ce compte ; la ligne dit d'importer le relevé du … | R168, R200 |
| 275 | La réception n'est jamais comptée deux fois : ne passez pas d'autre écriture pour elle. | R168 |
| 276 | À examiner : plusieurs ventes portent le même identifiant, compte de frais non réglé, versement sans … | R169, R170, R171, R172, R173, R174 |
| 277 | Pour une telle ligne --- sauf Déjà comptabilisée, qui se rattache à l'écriture existante sans en passer … | étapes §2 |
| 278 | Annuler. | titre |
| 279 | Une transaction rapprochée par la page se dé-rapproche comme toute autre (§annuler-rapprochement). | R071 |
| 280 | Un versement n'est écrit qu'une fois, par la même règle que les transactions PayPal (§comptes-paypal) : … | R073 |
| 281 | Kesh ne propose alors plus le versement : il passe à examiner sous Déjà comptabilisée --- avant tout autre … | R045, R048 |
| 282 | Rattachez-le à cette écriture (Rattacher à une écriture). | étapes §3 |
| 283 | La règle vaut aussi pour les frais : une transaction est déjà comptabilisée quand une écriture non … | R046, R050, R052 |
| 284 | Deux versements du même montant sur le même compte Stripe ne se confondent donc pas : seul celui que … | R053 |
| 285 | Une écriture dont le libellé ne porte l'identifiant d'aucun versement (po_…) --- aucun identifiant Stripe, … | R056, R057 |
| 286 | Si vous passez vous-même l'écriture d'un versement, mettez au libellé l'identifiant du versement (po_…) : … | R050 ; étapes §2 |
| 287 | Citez le bon : un libellé saisi à la main qui porte le po_… d'un autre versement fait de l'écriture celle … | R054 |
| 288 | Mettez le po_… du versement que l'écriture porte, ou aucun. | R054 |
| 289 | Annuler un versement avant que sa réception soit rattachée contre-passe son écriture : il redevient … | R071 |
| 290 | À l'inverse, annuler le côté banque --- le rapprochement de la réception --- ne retire que le lien de la … | R074, R070 ; la version est à l'annexe |
| 291 | Une écriture que vous avez passée à la main et pas encore rattachée n'est pas vue : rattachez-la avant … | R055 |
| 292 | Limites. | titre |
| 293 | Remboursements, retours de versement et versements qui en portent se passent à la main, puis se rattachent. | R172, R173 ; étapes §2 |
| 294 | Une réception datée dans un autre exercice que le versement : l'écart Versement sans réception demeure … | R168 |
| 295 | Le rattachement se fait dans la devise de la transaction ; les autres gestes de la réconciliation restent … | R030 ; « les autres gestes en CHF » : chapitre de la réconciliation |
| 296 | Le code TVA se pose à l'acceptation, au choix de l'utilisateur (§tva-acceptation). | renvoi unique, étape 6 de la §2 |
| 297 | Aucune écriture de vente n'est créée (elles viennent des boutiques). | R132, R154 |
| 298 | Aucune conversion entre devises : le compte de versement est de la devise du solde. | R160 |
| 299 | Les monnaies à trois décimales ne sont pas servies. | R153 ; prouvé au téléchargement seulement |
| 300 | Un petit écart de change peut rester au compte de transit (vente et versement à des cours différents) : la … | R161 |
| 301 | Le téléchargement se lance à la main, depuis la page (aucun téléchargement périodique) ; les versements … | R091, R152 |

### Un montant identique déjà comptabilisé

| N° | Ancienne phrase | Sort |
|---|---|---|
| 302 | Les revues de Stripe, de PayPal et de Wise signalent, avant l'acceptation, qu'un montant identique est … | R231 |
| 303 | Le signal est une ligne sous la proposition, repérée par la pastille bleue Montant identique. | R231 |
| 304 | Elle donne le montant et sa devise, la date, le compte et le numéro de l'écriture. | R231 |
| 305 | Quelles propositions. | titre |
| 306 | Le signal ne concerne que les propositions qui débitent un compte bancaire de Kesh : un versement Stripe, … | R234 |
| 307 | Une conversion Wise débite aussi un compte bancaire, mais elle n'est jamais signalée. | R234 (liste close) |
| 308 | Il en va de même des frais, des rattachements, des paiements par carte groupés et d'une proposition qui … | R234 (liste close) |
| 309 | Quand elle s'affiche. | titre |
| 310 | Une réception de même montant et de même devise, de sens contraire, est comptabilisée sur un autre compte … | R235 |
| 311 | Sa date comptable est à cinq jours au plus de celle de la proposition. | R235 |
| 312 | Elle est rapprochée d'une écriture que ne partage aucune autre transaction, et qui n'est ni contre-passée … | R236 |
| 313 | Une réception qui a réglé une facture client est signalée aussi. | R241 |
| 314 | Si plusieurs réceptions conviennent, Kesh montre la plus proche de la proposition. | R237 |
| 315 | Une même réception peut être signalée pour deux propositions du même montant. | R237 |
| 316 | Retrait PayPal. | titre |
| 317 | Kesh cherche la réception sur les comptes bancaires liés à la contrepartie préremplie du retrait, celle du … | R239 |
| 318 | Sans compte principal, la contrepartie est vide et Kesh ne signale rien. | R239 |
| 319 | Si vous changez la contrepartie à l'acceptation, le signal portait sur l'ancienne. | **faux** : une destination préremplie ne se change pas, R119 |
| 320 | Elle ne bloque rien. | R233 |
| 321 | Kesh ne refuse pas la proposition et ne demande aucune confirmation. | R233 |
| 322 | Ce qu'elle ne voit pas. | titre |
| 323 | Tout ce qui ne remplit pas ces conditions, et en particulier une écriture saisie au journal sans … | R238 |
| 324 | Ce qu'elle ne prouve pas. | titre |
| 325 | Un montant identique n'est pas forcément la même opération. | R233 |
| 326 | C'est à vous d'en juger. | R233 |
| 327 | Si c'est la même entrée d'argent. | titre |
| 328 | Annulez le rapprochement de la réception (§annuler-rapprochement, page Wise pour un compte Wise) : Kesh … | R232, R241 ; « page Wise pour un compte Wise » : **faux**, R072 |
| 329 | Acceptez ensuite la proposition, puis rattachez la réception à l'écriture du prestataire. | étapes §15 |
| 330 | Dans un exercice clôturé ou une période verrouillée, l'annulation est refusée : un administrateur rouvre … | R242 |
| 331 | Ce qui reste refusé. | titre |
| 332 | Une transaction que l'écriture d'un prestataire nomme déjà (§comptes-paypal), et une réception dont … | R048, R070 |
| 333 | Le signal est lu à l'ouverture de la revue : une réception comptabilisée ensuite n'apparaît qu'au … | R240 |
| 334 | Il ne corrige pas les versements déjà comptés deux fois : une écriture en double se contre-passe. | R243 |

### Le code TVA à l'acceptation

| N° | Ancienne phrase | Sort |
|---|---|---|
| 335 | Les pages Wise (§comptes-wise), PayPal (§comptes-paypal) et Stripe (§compte-stripe), et les propositions … | R244, R245 |
| 336 | Rien n'est codé sans avoir été montré ; ce qui est écrit est ce qui est affiché. | R244 |
| 337 | D'où vient le code. | titre |
| 338 | Du code TVA par défaut du compte de contrepartie (§code-tva-defaut), ou, si la méthode de décompte de … | R246 |
| 339 | Un compte sans code par défaut ne propose rien : sans choix, l'écriture est celle d'avant, sans code ; si … | R247 |
| 340 | Le champ Code TVA, sous la colonne Ce qui sera fait, dit le code proposé (« Selon compte : … », « Selon … | R248 ; étapes §16 ; les libellés de la ligne : non repris, l'écran les montre |
| 341 | Un autre code choisi n'est pas recalculé à l'écran : la ligne dit « TVA calculée à l'acceptation ». | R249 |
| 342 | « Aucune » écrit la ligne sans code ni ligne de TVA. | R250 |
| 343 | Le choix vaut jusqu'au rechargement de la revue. | R251 |
| 344 | Ce que Kesh écrit. | titre |
| 345 | Le montant payé est un montant TVA comprise : | R252 |
| 346 | méthode effective : la ligne de base, codée, et une ligne de TVA au compte de TVA désigné (TVA due pour … | R253 ; le détail affiché : non repris |
| 347 | La ligne dit « dont TVA … CHF (compte …), calculée du montant payé » ; une part non déductible est portée … | R253 ; le détail affiché : non repris |
| 348 | taux de la dette fiscale nette et taux forfaitaire : la ligne entière, codée, sans ligne de TVA (« TVA … | R254 |
| 349 | société non assujettie à la date : aucun code imposable ; seul un code hors champ, ou de vente non … | **faux** : l'achat sans impôt préalable est admis aussi, R255 |
| 350 | Une société non inscrite ne voit aucun contrôle neuf sur les autres propositions. | non repris, sans conduite à tenir |
| 351 | L'écriture du paiement passe en rôles ordinaires, même quand l'année se décompte selon les … | R256 |
| 352 | L'impôt préalable d'un achat. | titre |
| 353 | La TVA déductible d'un achat est calculée du montant payé, non lue d'une pièce : Kesh l'annonce « à … | R258 ; étape 3 de la §16 |
| 354 | Il en va de même quand la revue signale un taux absent ou un compte d'impôt préalable non désigné : réglé … | R258 |
| 355 | Un achat dont la pièce porte la TVA se passe plutôt par l'Assistant TVA de la saisie, ou se recode ensuite. | R259, R269 |
| 356 | Les montants. | titre |
| 357 | Ils sont en CHF. | R257 |
| 358 | Une transaction en devise sur un compte de contrepartie tenu en CHF est codée sur son montant CHF, au … | R257, R219 |
| 359 | Les refus. | titre |
| 360 | L'acceptation d'une proposition codée est refusée, et le compte rendu dit pourquoi et quoi faire : aucun … | R260, R261, R262 ; le chemin du taux était **faux** : *Paramètres → Taux de TVA* |
| 361 | La revue annonce déjà les deux premiers cas. | R263 |
| 362 | Les limites. | titre |
| 363 | Un compte de contrepartie tenu en devise n'est jamais codé (la ligne dit « Sans code TVA --- à recoder ») … | R264, R265, R266, R267, R268 |
| 364 | Ces écritures se codent ensuite par le recodage. | R269 |
