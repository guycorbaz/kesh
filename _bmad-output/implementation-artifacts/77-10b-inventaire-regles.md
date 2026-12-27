# 77-10b : relevé des règles des comptes PayPal, Stripe et Wise

Relevé refait le 2026-12-27 sur `18ff694af5b8cc151564df3684f7173ee8414fe1` ; il remplace celui du 2026-12-09 (64 lignes, dont 20 « à relever », numéros
R201 à R418), antérieur aux Epics 82, 96 et 101. Chaque règle a été lue au code. **245 règles**, R001 à R245, un marqueur `% R###` chacune.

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
| R005 | Le libellé compte 1 à 120 caractères. La casse et les accents ne distinguent pas deux libellés. Le champ propose ceux que vous … | api `bank_accounts.rs:740` (`normalize_provider_settings`), `:838` (collation) |
| R006 | Il existe un seul compte bancaire par libellé et par devise. | api `bank_accounts.rs:855` (`check_provider_guards_in_tx`) |
| R007 | Un compte bancaire sert à un seul prestataire : cocher une case décoche les deux autres. | fe page des comptes bancaires, `setFormProvider` (~709-728) ; api `bank_accounts.rs:778` |
| R008 | Le compte lié est obligatoire. Un compte en devise demande la comptabilité multi-devises (§). Sa devise se règle au plan … | api `bank_accounts.rs:855` ; ftl:2242-2296 |
| R009 | Le compte de frais est un compte de charge, actif et postable. Il est en CHF ou dans la devise du solde. Un même compte en CHF … | api `bank_accounts.rs:885-905` ; `rec/provider_review.rs:895` |
| R010 | Le compte de frais est facultatif. Sans lui, Kesh n'écrit aucun frais (§). | api `bank_accounts.rs:885-905` ; `rec/provider_review.rs:895` |
| R011 | L'IBAN est facultatif. Un tel compte n'a pas de QR-IBAN et n'est jamais le compte principal. | api `bank_accounts.rs:638-660` ; ftl:2242-2296 |
| R012 | Le solde d'ouverture se saisit ici pour un compte lié en CHF. En devise, passez-le par une écriture (§). | fe page des comptes bancaires ; fe `bank-accounts/provider.ts` (`providerSummaryLine`) |
| R013 | La liste des comptes bancaires montre une ligne comme « PayPal · PayPal boutique · EUR ». | fe page des comptes bancaires ; fe `bank-accounts/provider.ts` (`providerSummaryLine`) |
| R014 | Dès la première transaction, le prestataire, le libellé et le compte lié ne changent plus. Avant, ils se changent par Modifier. | api `bank_accounts.rs:985` (`refuse_provider_change_in_use`) |
| R015 | Le compte de frais et le compte de versement restent modifiables. | api `bank_accounts.rs:985` (`refuse_provider_change_in_use`) |
| R016 | Avant de traiter une conversion entre deux devises étrangères, réglez le compte de conversion (§). | api `provider_accept.rs:1697-1787` (`FX_ACCOUNT_INVALID`) |
| R017 | Ils manquent à l'import bancaire, à la saisie d'un relevé et à la réconciliation bancaire. Tout passe par la page du … | api `bank_imports.rs:78-87`, `bank_statements_manual.rs:471`, `reconciliation.rs:1341, 2257, 5918, 6403, 7603`, `reconciliation_group.rs:953` ; fe `reconciliation/+page.svelte:38` |
| R018 | Ils manquent aussi au règlement d'une facture client, au paiement d'une facture fournisseur et aux lots de paiement. | db `invoice_settlements_write.rs:249`, `supplier_invoices.rs:3150` ; fe `payment-batches/+page.svelte:221`, `supplier-invoices/[id]/+page.svelte:340`, `SettleInvoiceDialog.svelte:164` ; rattachement ouvert : api `reconciliation.rs:7786, 7911` |
| R019 | Pour une facture fournisseur payée par un prestataire, réglez-la par un compte interne ou une écriture à la main. Rattachez … | db `invoice_settlements_write.rs:249`, `supplier_invoices.rs:3150` ; fe `payment-batches/+page.svelte:221`, `supplier-invoices/[id]/+page.svelte:340`, `SettleInvoiceDialog.svelte:164` ; rattachement ouvert : api `reconciliation.rs:7786, 7911` |
| R020 | Un compte déjà rapproché à la réconciliation bancaire, puis déclaré compte de prestataire, garde ses rapprochements. | api `bank_accounts.rs:985` (aucune écriture touchée) |

### Traiter la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R021 | L'import enregistre des transactions, sans rien écrire dans les livres. La revue dit ensuite quoi en faire. Elle a trois listes : | `rec/provider_review.rs:711` (`build_review`) ; fe `provider/ProviderReviewPage.svelte:616, 718, 771` |
| R022 | La revue montre les transactions en attente datées dans l'exercice choisi. La page propose l'exercice en cours. | fe `provider/ProviderReviewPage.svelte:298` ; api `provider_accept.rs:290` (`load_review_in_tx`) |
| R023 | Rien n'est coché d'avance. Une proposition que vous n'acceptez pas revient à la revue suivante. | fe `provider/ProviderReviewPage.svelte:664` |
| R024 | Kesh traite les propositions dans l'ordre des dates, par lots de 500 au plus. | fe `provider/provider-review.api.ts:18` (500) |
| R025 | Un refus ne bloque pas les autres propositions. Le compte rendu en donne la raison. | api `provider_accept.rs:1248` (`run_batch`, point de sauvegarde par proposition) |
| R026 | L'écriture va au journal Banque, à la date de la transaction. | api `provider_accept.rs:1919` (`write_provider_entry`), `:1697` (`entry_refusal`) |
| R027 | Les comptes rendus de l'import et de l'acceptation s'effacent quand vous changez de compte ou d'exercice. | fe `provider/ProviderReviewPage.svelte:347-353` |
| R028 | Le lien Écriture manuelle d'une ligne ouvre la liste des écritures. | fe `provider/ProviderReviewPage.svelte:818-822` |
| R029 | La fenêtre de rattachement montre les écritures du compte du solde, dans la devise de la transaction (§). | fe fenêtre de rattachement ; fe `provider/ProviderReviewPage.svelte:810` |
| R030 | Une vente et son paiement de part et d'autre du 1er janvier paraissent en écarts dans les deux exercices. | db `provider_review.rs:372-410` (écritures de l'exercice seules) |
| R031 | Kesh écrit un montant en devise au cours mensuel retenu par la société (§). Il lui faut ce cours pour : | api `provider_accept.rs:1787` (`month_rate`), `:1857` ; ftl:2222-2232 |
| R032 | Une conversion dont un côté est en CHF n'en a pas besoin : Kesh prend le montant réel en CHF. | api `provider_accept.rs:1787` (`month_rate`), `:1857` ; ftl:2222-2232 |
| R033 | Une règle d'affectation reconnaît aussi les transactions de PayPal et de Wise (§). Trois filtres facultatifs restreignent sa … | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R034 | Type chez le prestataire (exact) : pour PayPal, le type écrit dans le relevé, par exemple General Payment. Pour Wise, le début … | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R035 | E-mail exact : l'adresse de l'autre partie ; | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R036 | Sens : les entrées, les sorties, ou les deux. | ftl `reconciliation-rules-help-provider-type` ; `rec/provider_review.rs:876` (`matching_rule`) |
| R037 | Une règle vers un compte en CHF vaut pour toute devise. Vers un compte en devise, elle ne vaut que pour cette devise. | `rec/provider_review.rs:876` (contrepartie CHF ou de la devise) |
| R038 | la transaction, l'écriture, la règle ou un réglage a changé depuis la revue ; la proposition n'est peut-être plus juste ; … | api `provider_accept.rs:871` (`stale`), `:1433` (`rejudge`) |
| R039 | le cours du mois manque ; Kesh ne calculerait pas le montant en CHF ; récupérez-le ou saisissez-le (§), puis acceptez de nouveau | api `provider_accept.rs:1787` (`month_rate`), `:1857` ; ftl:2222-2232 |
| R040 | la date tombe hors d'un exercice ouvert, ou dans une période verrouillée ; Kesh n'écrit rien à une telle date ; un … | api `provider_accept.rs:1919` (`write_provider_entry`), `:1697` (`entry_refusal`) |
| R041 | la règle désigne un compte tenu dans une autre devise que la transaction ; un compte en devise ne reçoit que sa devise ; … | api `provider_accept.rs:1565-1650` (`COUNTERPARTY_CURRENCY_MISMATCH`) |
| R042 | aucun compte de conversion ne convient ; la conversion passe par lui ; un administrateur le désigne (§) | api `provider_accept.rs:1697-1787` (`FX_ACCOUNT_INVALID`) |

### Une transaction ne s'écrit qu'une fois

| Règle | Contenu | Preuve |
|---|---|---|
| R043 | Un virement de Wise vers votre banque figure dans deux relevés. Une seule écriture le porte, et chaque transaction s'y … | `rec/provider_review.rs:1011-1175` (`entry_names`, `first_naming_entry`) |
| R044 | Une transaction est déjà comptabilisée quand une écriture remplit ces conditions : | `rec/provider_review.rs:1011-1175` (`entry_names`, `first_naming_entry`) |
| R045 | Ce motif passe avant tous les autres. Kesh refuse aussi l'acceptation, sans rien écrire. | api `provider_accept.rs:373` (`already_posted_in_review`), `:1490` (`rejudge_writing`) |
| R046 | PayPal : « TXN » ou « transaction », suivi de l'identifiant de la transaction. | `rec/paypal.rs:100` (`txn_ids_in`) |
| R047 | Stripe : l'identifiant du versement, qui commence par po_. | `rec/stripe.rs:136, 293-303` |
| R048 | Wise : l'identifiant entier, qui commence par exemple par TRANSFER- ou CARD-. | `rec/wise.rs:180, 297` |
| R049 | L'acceptation met elle-même cet identifiant au libellé. | `rec/paypal.rs:190` (`entry_label`) et homologues |
| R050 | Deux transactions du même montant ne se confondent donc pas : seule celle que l'écriture nomme est déjà comptabilisée. | `rec/provider_review.rs:1117` (`names_another`), `:1152` |
| R051 | Ne mettez jamais l'identifiant d'une autre transaction. L'écriture passerait pour celle de l'autre. Kesh pourrait alors écrire … | `rec/provider_review.rs:1117` (`names_another`), `:1152` |
| R052 | Kesh ne voit pas une écriture que vous n'avez pas encore rattachée. Rattachez-la avant d'accepter la revue. | `rec/provider_review.rs:1034-1050` (`unnamed_and_free`) |
| R053 | Une écriture sans identifiant, rapprochée de l'autre compte seulement, vaut par prudence pour toute transaction du même … | `rec/provider_review.rs:1034-1050` (`unnamed_and_free`) |
| R054 | Si l'une de ces transactions n'a jamais été écrite, passez son écriture à la main. | `rec/provider_review.rs:1034-1050` (`unnamed_and_free`) |
| R055 | Si vous avez rattaché la mauvaise transaction, annulez d'abord ce rapprochement. Rattachez ensuite celle que l'écriture nomme. | api `provider_accept.rs:2108` (`accept_link_entry`) |
| R056 | À la réconciliation bancaire, Kesh refuse d'écrire deux fois la réception d'un versement de prestataire (§). Rattachez-la à … | api `reconciliation.rs` ; chapitre voisin, renvoi |

### Annuler un rapprochement

| Règle | Contenu | Preuve |
|---|---|---|
| R057 | Une transaction acceptée ou rattachée par erreur se détache. Si rien d'autre n'est rapproché de son écriture, Kesh … | db `reconciliation_cancel.rs:584-590, 1130` |
| R058 | Le geste se fait dans le détail du relevé importé, non sur la page du prestataire : | fe `bank-import/[id]/+page.svelte:195-217` ; fe `bank-import/+page.svelte:71` et db `bank_imports.rs:219-232` (aucun filtre de prestataire) |
| R059 | Un retrait, un versement ou un virement dont la réception est rattachée garde son écriture. La transaction détachée passe Déjà … | db `reconciliation_cancel.rs:584-590, 1130` |
| R060 | De même, si vous annulez le côté de la banque, l'écriture reste au prestataire. Rattachez-y de nouveau la réception. | db `reconciliation_cancel.rs:584-590, 1130` |
| R061 | Conversion en une écriture : annuler un côté ne retire que son lien. Annuler le second contre-passe l'écriture. | db `reconciliation_cancel.rs:584-590, 1130` |
| R062 | Conversion en deux écritures : annulez chacune des deux transactions. Entre les deux, le compte de conversion n'est pas soldé. | db `reconciliation_cancel.rs:584-590, 1130` |
| R063 | Paiement par carte converti de Wise : annuler une ligne libère toutes les lignes du paiement (§). | db `reconciliation_cancel.rs:1205, 1465` (`PROVIDER_GROUP_SIBLING`) |

### PayPal : importer le relevé

| Règle | Contenu | Preuve |
|---|---|---|
| R064 | PayPal donne ses transactions dans un fichier CSV. Kesh le répartit par devise, chacune vers son compte bancaire. Si … | api `paypal_imports.rs:184, 264` |
| R065 | Kesh n'importe que les lignes au statut Completed. Le compte rendu montre les autres. | api `paypal_imports.rs:70, 80` ; fe `paypal/PaypalImportReport.svelte:38` |
| R066 | Il écarte les lignes Memo et les paires neutres : une retenue, puis sa libération pour le même montant. Le compte rendu les … | api `paypal_imports.rs:70, 80` ; fe `paypal/PaypalImportReport.svelte:38` |
| R067 | Chaque ligne donne une transaction pour le montant brut et une pour les frais. PayPal rend parfois des frais : ils font aussi … | api `paypal_imports.rs:264` (`provider_lines_of_row`) |
| R068 | Une transaction déjà importée est ignorée et comptée. Vous pouvez donc importer des périodes qui se chevauchent. | api `provider_imports.rs:378` (`dedupe_groups`) |
| R069 | Les dates sont celles du fichier, dans le fuseau horaire de votre compte PayPal. | `imp/paypal.rs:417` (aucune conversion) |
| R070 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez les comptes que nomme le message (§) | api `paypal_imports.rs:184, 264` |
| R071 | des colonnes manquent ; Kesh lit chaque colonne à son nom anglais ; exportez le bon rapport, colonnes en anglais | `imp/paypal.rs:35` (`REQUIRED_COLUMNS`) |
| R072 | une ligne est illisible, ou son net ne vaut pas le brut plus les frais ; le solde serait faux ; exportez de nouveau. Le … | `imp/paypal.rs:541` ; ftl:2411-2419 |
| R073 | aucune date ne dit si le jour ou le mois vient en premier ; « 03/04 » peut se lire de deux façons ; exportez une période qui … | `imp/paypal.rs:385, 417` (`decide_date_order`) |
| R074 | des dates suivent deux ordres différents ; Kesh ne saurait lequel croire ; exportez de nouveau, sans retoucher le fichier | `imp/paypal.rs:385, 417` (`decide_date_order`) |

### PayPal : télécharger sans fichier

| Règle | Contenu | Preuve |
|---|---|---|
| R075 | Kesh peut lire les transactions chez PayPal, sans passer par un fichier. Un administrateur pose d'abord les identifiants d'une … | ftl:2499-2526 ; fe `provider-download/ProviderDownloadDialog.svelte` |
| R076 | Le bouton ne paraît que pour un compte réglé. Sinon, seul l'administrateur lit que le téléchargement n'est pas configuré. … | ftl:2499-2526 ; fe `provider-download/ProviderDownloadDialog.svelte` |
| R077 | La mention « bac à sable » signale une installation d'essai : ces transactions ne sont pas réelles. | ftl:2499-2526 ; fe `provider-download/ProviderDownloadDialog.svelte` |
| R078 | La période proposée est l'exercice choisi, jusqu'à aujourd'hui. Une fin future est ramenée à aujourd'hui. | `api/provider_download.rs:185-205` (`check_period`) |
| R079 | PayPal peut mettre trois heures à publier une transaction. Le compte rendu dit jusqu'à quand ses données sont à jour. | ftl:2499-2526 |
| R080 | Kesh lit la période par tranches de 30 jours. La barre avance d'une « fenêtre » à chaque tranche. | `api/paypal_api/mod.rs:54, 56` |
| R081 | Si PayPal demande de patienter, Kesh attend et reprend seul. | `api/provider_download.rs:237` (`MAX_ATTEMPTS`) |
| R082 | Le fichier et le téléchargement se mélangent sans doublon. | api `provider_imports.rs:378` (`dedupe_groups`) |
| R083 | Les dates d'un téléchargement sont à l'heure suisse. Une transaction proche de minuit peut donc avoir une autre date que dans … | `api/paypal_api/` (conversion en heure de Zurich) |
| R084 | Un seul téléchargement tourne à la fois par compte. En relancer un reprend le suivi de celui qui court. Kesh vous dit alors … | `api/provider_download.rs:607` (`start`) |
| R085 | Si Kesh affiche « Suivi perdu », relancez votre période. Rien ne se double. | ftl:2499-2526 |
| R086 | le début suit la fin, ou tombe dans le futur ; il n'y aurait rien à lire ; corrigez les dates | `api/provider_download.rs:185-205` (`check_period`) |
| R087 | le début remonte à plus de trois ans ; PayPal ne garde pas plus ; importez un fichier, ou raccourcissez la période | `api/paypal_api/mod.rs:54, 56` |
| R088 | PayPal refuse les identifiants ou le droit de lecture ; Kesh n'a pas accès aux données ; demandez à l'administrateur de les … | ftl:2499-2526 ; api `paypal_downloads.rs` (un seul import, à la fin) |
| R089 | PayPal ne répond pas après six essais ; le service est indisponible ou limite les demandes ; relancez plus tard | `api/provider_download.rs:237` (`MAX_ATTEMPTS`) |
| R090 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez le compte (§) | ftl:2499-2526 ; api `paypal_downloads.rs` (un seul import, à la fin) |
| R091 | Après un échec, rien n'est enregistré. Relancez la même période. | ftl:2499-2526 ; api `paypal_downloads.rs` (un seul import, à la fin) |

### PayPal : lire la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R092 | Votre boutique passe l'écriture de chaque vente, au débit du compte PayPal. Elle met « TXN » et l'identifiant de la … | `rec/paypal.rs:28, 66, 100` ; db `provider_review.rs:372-410` |
| R093 | Vente rattachée : le paiement rejoint l'écriture de la vente. Rien ne s'écrit. | `rec/paypal.rs:28, 66, 100` ; db `provider_review.rs:372-410` |
| R094 | Frais : une écriture entre le compte de frais et le compte PayPal. | `rec/paypal.rs:66` ; api `provider_accept.rs:2249` |
| R095 | Règle : une écriture à la contrepartie d'une règle d'affectation. | `rec/provider_review.rs:876` ; api `provider_accept.rs:2307` |
| R096 | Conversion : les deux côtés d'un change. Kesh passe une écriture si un côté est en CHF, sinon deux, par le compte de conversion. | `rec/provider_review.rs:976, 1220` |
| R097 | Retrait : un virement de PayPal vers votre banque. | `rec/paypal.rs:46` ; api `provider_accept.rs:2464-2475` (`accept_withdrawal`) |
| R098 | Une vente se rattache si une seule écriture de l'exercice porte l'identifiant, pour le même montant brut et la même devise. | `rec/paypal.rs:28, 66, 100` ; db `provider_review.rs:372-410` |
| R099 | Le retrait va au compte lié du compte bancaire principal. Sans compte principal, choisissez d'abord le Compte de destination … | `rec/paypal.rs:46` ; api `provider_accept.rs:2464-2475` (`accept_withdrawal`) |
| R100 | Remboursements, litiges et retenues isolées demandent une règle ou une écriture à la main. | `rec/paypal.rs:66` (genre « autre », règle seulement) |
| R101 | Encaissement sans vente ; aucune écriture ne porte l'identifiant ; importez la vente de la boutique, ou passez-la | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R102 | Vente sans encaissement ; une vente porte un identifiant absent de PayPal ; importez le relevé manquant, ou corrigez la vente | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R103 | Montant ou devise différents ; la vente ne concorde pas. La ligne donne l'attendu et le trouvé ; corrigez l'écriture de la vente | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R104 | Vente déjà rattachée à une autre transaction ; la vente a été importée deux fois, ou rattachée à la main ; contrôlez l'autre … | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R105 | Plusieurs ventes portent cette TXN ; Kesh ne sait pas laquelle choisir ; rattachez la bonne | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R106 | Compte de frais non réglé ; le compte bancaire n'en a pas ; réglez-le (§) | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R107 | Conversion sans sa paire ; l'autre côté manque ; importez-le, ou passez l'écriture à la main | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R108 | Retrait d'un solde en devise ; Kesh n'écrit que les retraits en CHF ; passez l'écriture à la main | `rec/paypal.rs:46` ; api `provider_accept.rs:2464-2475` (`accept_withdrawal`) |
| R109 | Aucune règle ; rien ne reconnaît la ligne ; créez une règle avec le type, le nom ou l'e-mail affichés, ou passez l'écriture à … | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |
| R110 | Déjà comptabilisée ; l'écriture existe ; rattachez la ligne (§) | ftl:2428-2495 ; `rec/provider_review.rs:711-895` |

### Stripe : importer le rapport

| Règle | Contenu | Preuve |
|---|---|---|
| R111 | Le compte du plan d'un solde Stripe est un compte de transit. Vos ventes y entrent. Les frais et les versements vers votre … | api `stripe_imports.rs:115` |
| R112 | Importez d'abord dans Kesh les ventes de votre boutique. | `rec/stripe.rs:136` (vente reconnue par la charge) |
| R113 | Chaque ligne donne une transaction pour le montant brut et une pour les frais. Chaque versement en donne une pour le net. | api `stripe_imports.rs:219, 269` |
| R114 | Une transaction déjà importée est ignorée et comptée. | api `provider_imports.rs:378` |
| R115 | Le compte rendu donne aussi les versements lus, avec leur net. | ftl:5060-5104 (« Versements lus ») |
| R116 | La date d'une ligne est celle du fuseau choisi à l'export. | `imp/stripe.rs:40-96` |
| R117 | Ne filtrez pas le rapport par catégorie. Kesh calcule chaque versement à partir de toutes ses lignes. Un rapport filtré … | api `stripe_imports.rs:269` (versement = moins la somme des nets) |
| R118 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez les comptes que nomme le message (§) | api `stripe_imports.rs:115` |
| R119 | la colonne source_id ou charge_id manque ; elle porte l'identifiant que la vente met à son libellé ; ajoutez-la à l'export | `imp/stripe.rs:40-96, 279` |
| R120 | une ligne n'a pas d'identifiant de versement ; Kesh ne lit que les versements automatiques ; exportez le rapport des … | `imp/stripe.rs:40-96, 279` |
| R121 | un montant porte une virgule, ou le net ne vaut pas le brut moins les frais ; Kesh ne lirait pas le bon montant ; exportez-le … | `imp/stripe.rs:40-96, 279` |
| R122 | C'est le compte où Stripe verse le solde : une banque ou un compte Wise, dans la devise du solde. Ce n'est jamais un compte … | api `bank_accounts.rs:929` ; db `bank_accounts.rs:1920-1970` |
| R123 | Sans lui, les versements vont À examiner. | api `bank_accounts.rs:929` ; db `bank_accounts.rs:1920-1970` |
| R124 | Kesh le contrôle à chaque revue et à chaque acceptation. S'il est archivé, clos ou passé à une autre devise, le versement va À … | api `stripe.rs:108` (`destination_refusal`), `:404` |
| R125 | Dans Modifier, un compte de versement archivé ou clos reste affiché et marqué. Il se vide si vous changez le compte lié. | api `bank_accounts.rs:964` (`payout_is_unchanged`) ; ftl:5223-5229 |

### Stripe : télécharger sans fichier

| Règle | Contenu | Preuve |
|---|---|---|
| R126 | Kesh peut lire les versements directement chez Stripe. Un administrateur pose d'abord une clé en lecture. La marche à suivre … | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R127 | La période désigne les versements payés, selon leur date d'arrivée à l'heure suisse. | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R128 | Le début ne remonte pas à plus de trente ans. | `api/stripe/mod.rs:91` |
| R129 | La barre avance d'un versement à la fois. | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R130 | Un versement récent peut tarder à paraître chez Stripe. Relancez la période plus tard. | ftl:5070-5076 ; api `stripe_downloads.rs` |
| R131 | Les versements manuels ne se téléchargent pas. Le compte rendu les nomme : passez leurs écritures à la main. | api `stripe_downloads.rs:46, 92, 250` |
| R132 | Une monnaie à trois décimales, comme le dinar koweïtien, fait échouer le téléchargement. | `api/stripe/rows.rs:62, 143` |

### Stripe : lire la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R133 | Une charge est le paiement d'un client chez Stripe. Votre boutique passe la vente au débit du compte de transit. Elle met au … | `rec/stripe.rs:136` (vente reconnue par la charge) |
| R134 | « Rattachement à la vente n° … » : la charge rejoint l'écriture de la vente. Rien ne s'écrit. | ftl:5060-5104 ; api `stripe.rs:404` |
| R135 | Frais : une écriture entre le compte de frais et le compte de transit. | ftl:5060-5104 ; api `stripe.rs:404` |
| R136 | « Versement vers … » : une écriture du compte de transit vers le compte de versement. | ftl:5060-5104 ; api `stripe.rs:404` |
| R137 | Une charge se rattache si une seule écriture de l'exercice porte l'identifiant, pour le même montant brut et la même devise. | db `provider_review.rs:372-410` |
| R138 | Aucune règle d'affectation ne s'applique à Stripe. | `rec/stripe.rs:293` |
| R139 | Kesh ne convertit rien : le versement garde la devise du solde. | api `bank_accounts.rs:929` (même devise exigée) |
| R140 | La vente et le versement peuvent avoir des cours différents. L'écart en CHF reste au compte de transit jusqu'à la réévaluation … | api `provider_accept.rs:1787` (cours du mois) |
| R141 | Charge sans vente ; aucune écriture ne porte l'identifiant ; importez les ventes de la boutique, ou passez la vente | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R142 | Vente sans charge ; une vente porte un identifiant absent de Stripe ; importez le rapport manquant, ou corrigez la vente | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R143 | Montant ou devise différents ; la vente ne concorde pas. La ligne donne l'attendu et le trouvé ; corrigez l'écriture de la vente | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R144 | Vente déjà rattachée à une autre charge ; la vente a été importée deux fois, ou rattachée à la main ; contrôlez l'autre … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R145 | « Versement incomplet » ; les lignes importées ne font pas le montant du versement ; importez le rapport complet de ce versement | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R146 | « Versement sans réception » ; aucune transaction de la banque ou de Wise n'est encore rattachée à l'écriture du versement ; … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R147 | Pour le dernier écart, ne passez pas d'autre écriture. Une réception à la banque se rattache à la réconciliation bancaire (§). … | `rec/stripe.rs:468` (`complete_review`) ; `rec/wise.rs:297` |
| R148 | plusieurs ventes portent le même identifiant ; Kesh ne sait pas laquelle choisir ; rattachez la bonne | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R149 | un frais sans compte de frais ; le compte bancaire n'en a pas ; réglez-le (§) | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R150 | un versement sans compte de versement utilisable ; il manque, ou ne convient plus ; réglez-le (§) | api `stripe.rs:108` (`destination_refusal`), `:404` |
| R151 | un remboursement, ou une autre catégorie Stripe comme un litige ; Kesh ne l'écrit pas ; passez l'écriture à la main | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R152 | un versement qui porte un retour de versement, ou d'un montant positif ou nul ; ce n'est pas un versement ordinaire ; passez … | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |
| R153 | « Déjà comptabilisée » ; l'écriture existe ; rattachez la ligne (§) | ftl:5060-5104, 2234-2240 ; `rec/stripe.rs:348, 468, 521` |

### Wise : exporter les relevés

| Règle | Contenu | Preuve |
|---|---|---|
| R154 | Wise donne un relevé par solde. Kesh les lit au format CSV. L'export doit indiquer les frais à part, sinon Kesh ne pourrait … | `imp/wise.rs:644` (`check_fees_separated`) ; aucune route de téléchargement Wise |
| R155 | Cochez « Afficher les transactions dont les frais sont indiqués séparément ». | `imp/wise.rs:644` (`check_fees_separated`) ; aucune route de téléchargement Wise |
| R156 | Exportez des périodes jointives, sans trou. Kesh vérifie que l'ouverture d'un relevé égale la clôture du précédent. | api `wise_imports.rs:47-49` (`continuity_gap`) |
| R157 | Ce contrôle ne voit pas des lignes manquantes qui s'annulent, comme une recharge et une dépense du même montant. | api `wise_imports.rs:47-49` (`continuity_gap`) |
| R158 | Un relevé sans aucun frais est accepté, avec ou sans l'option. | `imp/wise.rs:625-661` |
| R159 | La ligne de frais d'une opération peut être tombée juste avant la période. Kesh l'admet une fois par fichier. | `imp/wise.rs:625-661` |
| R160 | Si cette opération est la seule du relevé à porter des frais, Kesh refuse pourtant le fichier. Exportez un jour de plus. | `imp/wise.rs:625-661` |

### Wise : importer les relevés

| Règle | Contenu | Preuve |
|---|---|---|
| R161 | Vous donnez à Kesh le zip de Wise, ou plusieurs fichiers CSV d'un coup. Chaque relevé va au compte bancaire de sa devise. … | api `wise_imports.rs:25, 442, 497-523` |
| R162 | Le compte rendu donne, par fichier, les transactions insérées, les doublons et les soldes d'ouverture et de clôture. | ftl:5148-5221 ; api `wise_imports.rs:413` |
| R163 | Une ligne déjà importée est ignorée et comptée. Un relevé peut donc chevaucher le précédent. | api `wise_imports.rs` (identifiant et sens) |
| R164 | Si un relevé ne commence pas où finissait le précédent, Kesh l'importe et vous en avertit. Il manque peut-être une période. | api `wise_imports.rs:47-49` (`continuity_gap`) |
| R165 | Kesh ne lit que les fichiers CSV à la racine du zip. Le compte rendu nomme les autres. | ftl:5148-5221 ; api `wise_imports.rs:413` |
| R166 | Les dates sont celles du relevé, sans changement de fuseau horaire. | `imp/wise.rs:42-95` |
| R167 | une devise n'a pas de compte bancaire ; ses transactions n'iraient nulle part ; créez les comptes que nomme le message (§) | api `wise_imports.rs:25, 442, 497-523` |
| R168 | un relevé n'indique pas les frais à part ; le montant réel de l'opération serait perdu ; exportez-le de nouveau, option cochée (§) | `imp/wise.rs:625-661` |
| R169 | une ligne est illisible, une colonne manque, ou le solde courant ne se suit pas ; le relevé a été retouché ou est incomplet ; … | `imp/wise.rs:538-609` |
| R170 | deux fichiers ont la même devise ; Kesh prend un seul relevé par solde ; importez-les l'un après l'autre | api `wise_imports.rs:25, 442, 497-523` |
| R171 | un relevé a déjà été importé ; ses lignes sont déjà là ; retirez-le de l'envoi | api `wise_imports.rs:25, 442, 497-523` |
| R172 | le zip est illisible, chiffré, trop gros, ou sans relevé CSV ; Kesh ne peut rien y lire ; exportez au format CSV, et donnez le … | api `wise_imports.rs:95, 393-413` |
| R173 | Un zip compte 64 éléments au plus, dossiers compris. | api `wise_imports.rs:95, 393-413` |

### Wise : lire la revue

| Règle | Contenu | Preuve |
|---|---|---|
| R174 | Chaque ligne d'un relevé Wise a un identifiant, dont le début dit la nature. FEE- désigne un frais, CARD- un paiement par … | `rec/wise.rs:180` (`classify`) |
| R175 | Frais : une écriture au compte de frais du solde. | `rec/wise.rs:180` (`classify`) |
| R176 | Conversion : les deux côtés d'un change, au cours de Wise. Kesh passe une écriture si un côté est en CHF, sinon deux, par le … | `rec/provider_review.rs:976, 1220` |
| R177 | Rattachement : la ligne rejoint une écriture déjà passée de l'autre côté. Rien ne s'écrit. | `rec/wise.rs:101` (`LINK_MAX_DAYS`), `:297` |
| R178 | Règle : une écriture à la contrepartie d'une règle d'affectation. | `rec/wise.rs:306` (`ruleable`) |
| R179 | Paiement par carte : un paiement converti par Wise (§). | `rec/wise.rs:427, 491` |
| R180 | Un Rattachement demande une écriture déjà rapprochée d'un autre compte bancaire, du même montant, à cinq jours au plus. | `rec/wise.rs:101` (`LINK_MAX_DAYS`), `:297` |
| R181 | Kesh ne propose jamais l'écriture qui nomme un autre virement. | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R182 | Il peut proposer une réception du même montant venue d'ailleurs. En cas de doute, contrôlez le nom avant d'accepter. | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R183 | Un virement entre deux de vos comptes Wise figure dans deux relevés. Acceptez un côté par une règle, vers le compte du plan de … | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R184 | Au-delà de cinq jours, ce second côté passe Déjà comptabilisée : rattachez-la (§). | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R185 | Deux virements égaux à moins de cinq jours peuvent se proposer tous les deux pour la même écriture. N'acceptez que le bon. | api `wise.rs:205-555` ; `rec/provider_review.rs:1117` |
| R186 | Aucune règle ne s'applique à un versement reçu de Stripe. | `rec/wise.rs:306` (`ruleable`) |
| R187 | « L'autre moitié de cette conversion manque » ; le relevé de l'autre devise n'est pas importé, ou l'autre moitié est déjà … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R188 | un frais sans la ligne dont il vient ; le relevé est incomplet ; importez le relevé complet de la période | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R189 | le relevé ne commence pas où finissait le précédent ; une période manque peut-être ; importez-la | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R190 | un frais sans compte de frais ; le compte bancaire du solde n'en a pas ; réglez-le (§) | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R191 | aucune règle ne reconnaît la ligne ; Kesh ne connaît pas la contrepartie ; créez une règle, ou passez l'écriture à la main | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R192 | plusieurs écritures possibles pour un virement ; Kesh ne sait pas laquelle choisir ; rattachez la bonne : la ligne donne leurs … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R193 | un versement Stripe sans son écriture ; le versement n'est pas encore accepté ; acceptez-le à la page Stripe, puis revenez. … | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |
| R194 | « Déjà comptabilisée » ; l'écriture existe ; rattachez la ligne (§) | ftl:5148-5221 ; `rec/wise.rs:516` ; api `wise.rs:205-555` |

### Wise : un paiement par carte converti

| Règle | Contenu | Preuve |
|---|---|---|
| R195 | Un commerçant suisse vous débite en CHF. Si le solde en CHF ne suffit pas, Wise convertit le reste depuis une autre devise. Le … | api `wise.rs:922-1230` (`accept_card_group`) |
| R196 | La charge prend le montant du commerçant en CHF. Chaque solde est crédité de sa part. | api `wise.rs:922-1230` (`accept_card_group`) |
| R197 | Les frais du paiement vont au compte de frais de leur solde. | api `wise.rs:922-1230` (`accept_card_group`) |
| R198 | La différence de change va au compte de perte ou de gain de la société (§). | api `wise.rs:922-1230` (`accept_card_group`) |
| R199 | Une ligne en CHF importée après l'acceptation de la part en devise se propose seule, par la règle. Rien n'est compté deux fois. | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |
| R200 | aucune règle ne donne un compte en CHF ; Kesh ne connaît pas la charge ; créez la règle. La ligne donne le montant | ftl:5148-5221 ; `rec/wise.rs:427` |
| R201 | un frais sans compte de frais ; Kesh n'en devine aucun ; réglez le compte de frais du solde, puis rechargez la page | api `wise.rs:733` (`fee_accounts_missing`) |
| R202 | une ligne du paiement peut manquer ; le relevé d'un solde ne couvre pas cette date ; importez-le, ou traitez les lignes à la main | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |
| R203 | une part est déjà rapprochée ; le paiement aurait deux écritures ; annulez ce rapprochement (§), ou finissez à la main | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |
| R204 | une ligne est déjà comptabilisée ; une écriture la porte ; rattachez-la. Voyez ce que l'écriture couvre avant de traiter les … | ftl:5148-5221 ; `rec/wise.rs:427` |
| R205 | les lignes n'ont pas la forme attendue ; Kesh ne saurait calculer les parts. Le motif le précise ; traitez chaque ligne à la main | ftl:5148-5221 ; `rec/wise.rs:427` |
| R206 | Chaque ligne d'un paiement à examiner a son propre bouton Rattacher à une écriture. | fe `provider/ProviderReviewPage.svelte:847` |
| R207 | Un solde peu employé peut retenir un paiement sans rapport avec lui, si ses relevés laissent un trou à cette date. Importez le … | api `wise.rs:614-725` (`reconciled_card_lines`, `card_group_blocker`) |

### Un montant identique déjà comptabilisé

| Règle | Contenu | Preuve |
|---|---|---|
| R208 | Vous avez peut-être comptabilisé la réception d'un versement à la banque avant de traiter la revue. Accepter le versement … | ftl:2472-2473 ; fe `provider/SameAmountReceivedLine.svelte` |
| R209 | Annulez le rapprochement de la réception (§). | db `reconciliation_cancel.rs:473, 1009` |
| R210 | La pastille ne bloque rien. Un montant égal n'est pas forcément la même opération. | ftl:2472-2473 ; fe `provider/SameAmountReceivedLine.svelte` |
| R211 | Elle ne vaut que pour trois propositions : un versement Stripe, un retrait PayPal et une règle vers un compte bancaire. | api `provider_accept.rs:652-732` |
| R212 | Elle demande une réception du même montant et de la même devise, à cinq jours au plus. Cette réception figure sur un autre … | db `reconciliation_link.rs:1673-1850` |
| R213 | L'écriture de la réception n'est ni contre-passée ni partagée avec une autre transaction. | db `reconciliation_link.rs:1673-1850` |
| R214 | Si plusieurs réceptions conviennent, Kesh montre la plus proche. Une même réception peut paraître sous deux propositions. | db `reconciliation_link.rs:1673-1850` |
| R215 | Une écriture saisie sans transaction rapprochée n'est pas signalée. | db `reconciliation_link.rs:1673-1850` |
| R216 | Pour un retrait, Kesh cherche sur le compte prérempli. Sans compte principal, il ne signale rien. Si vous changez la … | api `provider_accept.rs:652-732` |
| R217 | Une réception comptabilisée après l'ouverture de la page ne paraît qu'au rechargement. | ftl:2472-2473 ; fe `provider/SameAmountReceivedLine.svelte` |
| R218 | Annuler la réception contre-passe son écriture. Si elle réglait une facture, celle-ci redevient à régler. | db `reconciliation_cancel.rs:473, 1009` |
| R219 | Dans un exercice clos ou une période verrouillée, l'annulation est refusée. Un administrateur rouvre l'exercice ou recule le … | db `reconciliation_cancel.rs:473, 1009` |
| R220 | La pastille ne corrige pas un versement déjà compté deux fois. Contre-passez l'écriture en double. | db `reconciliation_cancel.rs:473, 1009` |

### Le code TVA à l'acceptation

| Règle | Contenu | Preuve |
|---|---|---|
| R221 | Certaines propositions écrivent une charge ou un produit. Kesh montre alors, avant l'acceptation, le code TVA et la ligne de … | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R222 | Trois lignes portent un code : le compte de frais, le compte d'une règle et la charge d'un paiement par carte. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R223 | Le code est celui du compte (§), ou son équivalent pour la méthode de décompte de l'année. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R224 | Un compte sans code par défaut ne propose rien. Si la société est inscrite à la TVA à cette date, vous pouvez en choisir un. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R225 | La liste offre les codes de vente, d'achat et hors du champ de la TVA suisse. | fe `provider/vat-proposal.ts:77, 161, 178` ; ftl:5911-5955 |
| R226 | Pour un autre code que celui proposé, la ligne dit « TVA calculée à l'acceptation ». | fe `provider/vat-proposal.ts:77, 161, 178` ; ftl:5911-5955 |
| R227 | Aucune écrit la ligne sans code et sans ligne de TVA. | fe `provider/vat-proposal.ts:77, 161, 178` ; ftl:5911-5955 |
| R228 | Votre choix vaut jusqu'au rechargement de la revue. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R229 | Le montant payé comprend la TVA. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R230 | Méthode effective : Kesh sépare la TVA du montant et l'écrit au compte de TVA désigné. Une part non déductible va à la charge. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R231 | Taux de la dette fiscale nette et taux forfaitaires : la ligne entière porte le code, sans ligne de TVA. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R232 | Société non assujettie à cette date : aucun code imposable. Seul un code hors champ ou de vente non imposable se pose. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R233 | La TVA s'écrit à la date du paiement, même si l'année se décompte selon les contre-prestations reçues. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R234 | Les montants sont en CHF. Une transaction en devise prend le cours du mois du paiement. | api `contrepartie_tva.rs:267-427` ; api `provider_accept.rs:1857` |
| R235 | L'impôt préalable d'un achat ne s'écrit que si vous choisissez le code. Kesh le calcule du montant payé, sans avoir vu la … | api `contrepartie_tva.rs:344` (`completer_codage`) |
| R236 | aucun taux n'existe à cette date pour ce code ; la TVA ne se calcule pas ; ajoutez le taux dans Paramètres → TVA, ou … | api `contrepartie_tva.rs:412, 427` ; ftl:5911-5955 |
| R237 | le compte de TVA n'est pas désigné, ou ne convient plus ; Kesh ne saurait où écrire ; un administrateur le désigne dans … | api `contrepartie_tva.rs:412, 427` ; ftl:5911-5955 |
| R238 | le code ne vaut pas pour la méthode de l'année, ou pour ce type de compte ; le décompte serait faux ; choisissez un autre code | api `contrepartie_tva.rs:412, 427` ; ftl:5911-5955 |
| R239 | La revue annonce déjà les deux premiers cas. | api `contrepartie_tva.rs:267, 639` ; fe `provider/VatProposalLine.svelte` |
| R240 | Une contrepartie tenue en devise. | api `contrepartie_tva.rs:233` |
| R241 | Un code d'acquisition ou de correction. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R242 | Les frais et l'écart de change d'un paiement par carte converti. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R243 | Les versements, conversions, retraits et rattachements. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R244 | Le rapprochement à la main et l'éclatement d'une transaction bancaire. | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |
| R245 | Ces écritures se codent ensuite par le recodage (§). | fe `provider/vat-proposal.ts:161` ; api `wise.rs:922` ; api `provider_accept.rs:72, 808` (`sans_tva`) |

## L'ancien texte, et ce qu'il devient

Lu phrase par phrase ; les phrases qui disent la même chose sont réunies sur une ligne. « Trois fois » : dit pour chaque prestataire.

| Ancien passage | Sort |
|---|---|
| **Wise**. Un solde par devise, un compte bancaire par devise ; page *Wise* ; l'import n'écrit rien (trois fois) | R001, R021, R017, R003 |
| Case, libellé commun, casse et accents, libellés proposés (trois fois) | R002, R007, R005 |
| « ß » et « ss » distincts à l'écran | retiré, cas rare sans effet |
| Compte lié obligatoire, multi-devises, unicité (trois fois) | R008, R006 |
| « Un compte du plan en devise n'est offert qu'au compte PayPal » | **faux** : Wise et Stripe aussi. Remplacé par R008 |
| Compte de frais (trois fois) ; un frais va à examiner sans lui | R009, R010, R201 |
| IBAN facultatif, QR-IBAN, compte principal (trois fois) ; solde d'ouverture en devise | R011, R012 |
| Compte de conversion à régler avant | R016 |
| Ligne de liste ; pas de bouton *Lier* ; libellé et compte figés, compte de frais modifiable (trois fois) | R013, R014, R015 ; l'absence du bouton *Lier* se déduit de R008 |
| Importer Wise : export, bouton, zip ou CSV, devise sans compte | R161, R167 |
| Un refus n'importe rien et dit le fichier en cause (deux fois) | R161 et le tableau R167 à R172 ; le nom exact cité par chaque message n'est pas repris |
| Compte rendu par fichier, doublons, soldes, entrées non lues, avertissement de continuité | R162, R163, R164, R165 |
| Le compte rendu reste affiché jusqu'à l'import suivant (trois fois) | R027 |
| La revue, rien coché d'office, *Genre*, *Ce qui sera fait* (trois fois) | R021, R023 et les étapes de la section 2 |
| Cinq genres de propositions Wise | R175, R176, R177, R178, R179 |
| Paiement par carte : une écriture, frais, change, aucun compte deviné, lignes affichées | R195, R196, R197, R198, R201 |
| *Tout cocher*, *Accepter la sélection*, 500, ordre des dates, compte rendu (trois fois) | R024, R025 |
| Cours mensuel exigé, message cité | R031, R032, R039 |
| Proposition périmée refusée (trois fois) | R038 |
| Onze motifs Wise à examiner | R190 à R194, R200 à R205 |
| Lignes d'un paiement à examiner, bouton propre ; traiter à la main puis rattacher (trois fois) | R206 et les étapes de la section 2 |
| Trois écarts Wise | R187, R188, R189 |
| « Écrite une seule fois » (trois fois, 19 à 28 phrases) : définition, identifiant, prudence | R043, R044, R045, R046, R047, R048, R049, R050, R053, R054, R052, R055 |
| Une ligne d'un paiement groupé déjà comptabilisée retire le paiement | R204 |
| Virement entre deux comptes Wise ; deux identifiants ; réception venue d'ailleurs | R183, R185, R182, R181 |
| « Au-delà des cinq jours […] rattachez-la depuis la réconciliation » | **faux** : le geste est sur la page Wise. R184 |
| Annuler un paiement par carte groupé « depuis la réconciliation » | **faux** : dans le détail du relevé importé. R058, R063 |
| Dates de l'export sans conversion (trois fois) | R166, R069, R116 |
| Pas de téléchargement Wise ; téléchargement à la main ailleurs | R154, R075, R126 |
| Le code TVA se pose à l'acceptation (trois fois) | renvoi unique, étape 6 de la section 2 |
| Facture fournisseur non payable par un prestataire (deux fois) | R018, R019 |
| Compte non proposé ailleurs, API refusée (trois fois) ; ce qui reste ouvert ; rapprochements antérieurs | R017, R018, R020 ; l'API est au guide de l'intégrateur ; le rejet et les règles, qui n'écrivent rien, ne sont pas repris |
| Continuité des relevés, lignes qui s'annulent, périodes jointives | R156, R157 |
| Solde en devise peu utilisé | R207 |
| Part arrivée après coup ; frais de carte passé seul ; centime d'arrondi | R203, R199 ; le frais seul et le centime : cas rares, non repris |
| **Exporter de Wise** : CSV, option, zip tel quel, route de l'API | R154, R155 ; la route est au guide de l'intégrateur |
| Relevé sans frais, tolérance, seule opération à frais | R158, R159, R160 |
| Entrées ignorées du zip ; zip sans CSV, trop gros, chiffré | R165, R172, R173 |
| Nom de fichier du zip qui est un chemin | R172 (« illisible ») ; cas rare |
| Deux entrées de même nom ; relevé sans l'option qui passe | retirés, angles morts déclarés à la fiche |
| **PayPal** : exporter le relevé, colonnes, ordre des dates | étapes de la section 5, R071, R073, R074 ; la liste des colonnes n'est pas reprise, le message nomme celles qui manquent |
| Importer : devise, *Completed*, *Memo*, paires neutres, brut et frais, doublons | R070, R065, R066, R067, R068, R072 |
| Télécharger : bouton, bac à sable, période, trois ans, délai, tranches, attente | R076, R077, R078, R087, R079, R080, R081 |
| « La première heure du jour le plus ancien admis n'est pas lue » | retiré, détail interne |
| Échec : causes, rien d'enregistré ; fenêtre fermée, un seul téléchargement, suivi perdu | R088, R089, R090, R091, R084, R085 et l'étape 4 |
| Mélanger fichier et téléchargement ; « 0 transaction insérée » | R082 |
| Cinq propositions PayPal | R093, R094, R095, R096, R097, R098, R099 |
| Écarts et motifs PayPal | R101 à R104, R105 à R110 |
| Règles et filtres ; contrepartie en devise | R033, R034, R035, R036, R037, R041 ; deux règles de même condition : déjà au chapitre de la réconciliation |
| Annuler : conversion à une ou deux écritures, côté PayPal, côté banque | R057, R061, R062, R059, R060 |
| « depuis la version 0.24.0 » (trois fois) | sorti du corps, R056 ; annexe, version 0.24.0 |
| Les frais écrits par Kesh ne sont jamais déjà comptabilisés | non repris, aucune conduite à tenir |
| Dates du téléchargement en heure suisse ; vente et paiement de part et d'autre du 1er janvier | R083, R030 |
| Remboursements, litiges, retenues | R100, R151 |
| **Stripe** : compte de transit, ventes d'abord | R111, R112, R133 |
| Case Stripe « exclut la case *Compte PayPal* » | incomplet : exclut aussi Wise. R007 |
| Compte de versement (180 mots) | R122, R123, R124, R125 |
| Exporter : colonne, points décimaux, fuseau, catégories, versements automatiques | R119, R121, R116, R117, R120 |
| Importer : brut, frais, net, doublons, versements lus | R113, R114, R115, R118 |
| Télécharger : période, délais, progression, versements manuels | R126, R127, R130, R129, R131 ; le reste par renvoi à la section PayPal |
| « Aucune limite de durée » | **imprécis** : R128 |
| Schéma comptable ; trois propositions | R133, R134, R135, R136, R137 |
| Six écarts Stripe ; où rattacher la réception ; autre exercice | R141 à R146, R147 |
| Motifs Stripe à examiner | R148 à R153 |
| « Citez le bon » identifiant | R051, étendu aux trois prestataires |
| Annuler un versement avant sa réception | R057 |
| Aucune conversion, trois décimales, écart de change | R139, R132, R140 ; trois décimales : prouvé au téléchargement seulement |
| « Les autres gestes de la réconciliation restent en CHF » | retiré, chapitre voisin |
| **Montant identique** : pastille, propositions visées, conditions | R208, R211, R212, R213, R214 |
| Conversions, frais, rattachements, cartes jamais signalés | R211 (liste close) |
| Retrait PayPal, contrepartie changée | R216 |
| Ne bloque rien, ne voit pas, ne prouve pas | R210, R215 |
| Si c'est la même entrée d'argent ; facture réglée ; exercice clos | R209, R218, R219 |
| « page Wise pour un compte Wise » (annuler) | **faux**, comme ci-dessus : renvoi à l'annulation |
| Ce qui reste refusé | R045, R056 |
| Lu à l'ouverture ; versements déjà comptés deux fois | R217, R220 |
| **TVA** : lignes codées, origine, sans défaut, choix, *Aucune* | R221, R222, R223, R224, R225, R226, R227, R228 |
| Libellés exacts de la ligne (« Selon compte : … », « dont TVA … ») | non repris, l'écran les montre |
| Trois méthodes ; date du paiement ; CHF et cours | R229, R230, R231, R232, R233, R234 |
| Impôt préalable d'un achat, même réglé entre-temps ; Assistant TVA | R235 : « ne s'écrit que si vous choisissez le code » |
| Refus ; deux annoncés par la revue | R236, R237, R238, R239 |
| Limites, recodage | R240 à R244, R245 |
