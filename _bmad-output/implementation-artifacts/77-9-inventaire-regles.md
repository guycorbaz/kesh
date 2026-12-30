# 77-9 : relevé des règles des factures fournisseurs et des paiements

Relevé du 2026-12-29 sur `d9ccdb02c`, qui contient la 0.32.0 au CHANGELOG, corrigé le même jour après les passes 1 à 6 de validation. Chapitre lu :
`docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, 1400 lignes. Le chapitre n'est pas touché par ce relevé.

**227 règles** : 208 numérotées ici (R3100 à R3299, R3400 à R3407) et 19 qui portent déjà un marqueur ; 18 de ceux-ci restent, R1876 sort avec sa
règle. Marqueurs à trouver au chapitre réécrit : **224** (206 neufs et 18 anciens). Recomptées depuis les tableaux.

| Bloc | Story | Règles | dont déjà marquées | garder | corriger | renvoyer | retirer | ajouter |
|---|---|---|---|---|---|---|---|---|
| A | 77-9a | 80 | 7 | 57 | 11 | 6 | 2 | 4 |
| B | 77-9b | 54 | 8 | 37 | 12 | 2 | 0 | 3 |
| C | 77-9c | 54 | 2 | 40 | 9 | 0 | 1 | 4 |
| D | 77-9d | 39 | 2 | 28 | 1 | 4 | 0 | 6 |
| **Total** | | **227** | **19** | **162** | **33** | **12** | **3** | **17** |

Les numéros ne suivent plus les blocs : la passe 1 a rempli R3100 à R3299. La passe 2 puise dans une seconde plage réservée à ce chapitre, **R3400 à
R3419** : R3400 à R3407 sont pris, R3408 à R3419 restent libres. R3300 à R3399 appartiennent à une autre story.

**Sorts** : *garder* (réécrire sans changer la règle), *corriger* (le chapitre est faux ou incomplet, l'écart est entre parenthèses), *renvoyer*
(la règle s'écrit ailleurs), *retirer* (motif entre parenthèses, aucun marqueur au chapitre), *ajouter* (règle visible du code, absente du
chapitre). Une règle à renvoyer porte son marqueur sur la phrase de renvoi.

**Chemins** : `api` = `crates/kesh-api/src/routes/` ; `api/` = `crates/kesh-api/src/` ; `db` = `crates/kesh-db/src/repositories/` ; `fe` =
`frontend/src/lib/features/` ou `frontend/src/routes/(app)/` ; `ftl` = `crates/kesh-i18n/locales/fr-CH/messages.ftl` ; `kesh-core/` et
`kesh-payment/` sous `crates/`. *Ligne actuelle* = ligne du chapitre.

## A. Saisir, corriger, valider (77-9a)

### A1. Enregistrer une facture

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R1754 | Le rôle Consultation ne voit pas le bouton *Enregistrer une facture* ; à l'adresse de saisie ou de modification, Kesh le renvoie à la liste. | 13-16 | fe `supplier-invoices/new/+page.ts`, `[id]/edit/+page.ts` ; api/ `lib.rs:1069-1156` | garder |
| R3100 | La saisie demande un fournisseur, une date et au moins une ligne ; numéro du fournisseur, échéance, compte analytique et coordonnées de paiement sont facultatifs. | 17-22 | ftl:3776-3785 ; db `supplier_invoices.rs:968` | garder |
| R3101 | Chaque ligne exige une description, un montant et un compte de charge. | 22 | ftl:3776 ; fe `SupplierInvoiceForm.svelte:812-909` | garder |
| R3102 | Le compte d'une ligne est un compte de charge, actif, imputable et tenu en CHF. | absente | db `supplier_invoices.rs:1019-1036` ; fe `new/+page.svelte:147` | ajouter |
| R3103 | Le contact doit être un fournisseur, à l'enregistrement comme à la validation. | 17 | db `supplier_invoices.rs:1002, 2606` | corriger (la validation le revérifie, le chapitre ne le dit pas) |
| R3403 | La liste des fournisseurs de la saisie et de la modification montre les 100 premiers par ordre alphabétique. S'il en manque un, archivez ceux dont vous ne vous servez plus et qui ne sont pas vos clients (un contact archivé ne se facture plus) ; ne le créez pas une seconde fois. Si tous servent encore, il n'y a pas d'autre moyen pour l'instant, sauf pour un fournisseur que Kesh propose à côté d'un document (R3284). | absente | api/ `services/carnet.rs:31, 112, 121` ; fe `new/+page.svelte:140`, `[id]/edit/+page.svelte:114` ; db `contacts.rs:160-161` (archivés exclus) ; api `invoices.rs:995` (facture client refusée) ; fe `SupplierInvoiceForm.svelte:700-705` (un fournisseur proposé entre dans la liste), `SupplierCreatePanel.svelte:300-307` (les noms proches s'affichent sans bouton) | ajouter (**temporaire** : à retirer quand le défaut est corrigé, #2336) |
| R3404 | Sur une facture, le message « Transition d'état interdite » ne dit pas sa cause : vérifiez d'abord le prix de chaque ligne, le fournisseur et le compte analytique ; si la facture était déjà enregistrée, ouvrez-la dans un autre onglet pour voir son état avant de recommencer. | 129 | api/ `errors.rs:10754` ; db `supplier_invoices.rs:521, 984, 1003, 1371, 2548, 2607, 3008, 3187` ; db `projects.rs:121` ; fe `[id]/edit/+page.svelte:183-210` (modification : constat C1) | corriger (seul le prix nul est dit ; une phrase, sans arbre de cas ; sur un lot : R3294) ; **temporaire** : à retirer quand le défaut est corrigé, #2337 |
| R3104 | L'enregistrement crée un brouillon : rien n'est passé au journal ; le brouillon n'entre dans aucun rapport, aucun lot et aucune proposition de la réconciliation. | 33-37, 315 | db `supplier_invoices.rs:1248` ; ftl:3839 | garder (dit deux fois : une seule) |
| R3105 | Sur la fiche, le compte de charge d'une ligne ouvre son grand livre. | 41 | fe `supplier-invoices/[id]/+page.svelte` ; note de 120-4a | garder |
| R3106 | *Scanner une QR-facture* lit une image et remplit IBAN, référence et montant ; l'image compte 15 Mo au plus. | 23-24 | fe `SupplierInvoiceForm.svelte:744-795` (taille `:750`) ; ftl:3821-3825 | corriger (la taille manque) |
| R3107 | Le bouton du scan n'est offert qu'à une facture sans document. | 394-395, 1281 | fe `SupplierInvoiceForm.svelte:247` | garder |
| R3108 | L'enregistrement attend la fin du scan et la fermeture du panneau *Nouveau fournisseur*. | absente | fe `SupplierInvoiceForm.svelte:1853` | ajouter |

### A2. Créer un fournisseur pendant la saisie

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R2022 | *Nouveau fournisseur* crée le contact sans enregistrer la facture ni perdre la saisie ; après une réponse perdue, *Retenir* sélectionne le fournisseur déjà créé ; *Annuler* est inactif pendant l'enregistrement. | 136-147 | fe `supplier-invoices/SupplierCreatePanel.svelte:156, 333, 357-372` | garder |
| R3109 | Kesh signale les contacts au nom proche, sans bloquer. | 137-139 | ftl:3941 ; fe `SupplierCreatePanel.svelte:296` | garder |
| R3110 | Réponse perdue : l'avis ne nomme que des fournisseurs, jamais un client du même nom. | 142-146 | fe `SupplierCreatePanel.svelte:317-347` | renvoyer (`sec:creation-contact-sans-reponse`, avec cette seule différence) |

### A3. Refuser une facture en double

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3111 | Même fournisseur, même numéro, même année civile de la date de facture : refus sans exception. | 47-55 | db `supplier_invoices.rs:712-752`, `:670-680` | garder |
| R3112 | Comparaison des numéros : majuscules, espaces, caractères invisibles et forme des tirets ne comptent pas ; un exposant compte. | 48-52 | `kesh-core/src/payment_text.rs:80` | garder (en une phrase) |
| R3113 | Même date et même total, l'une au moins sans numéro : refus que *Ce n'est pas un doublon, enregistrer* lève ; le journal d'audit garde la confirmation. | 57-61, 75-79 | db `supplier_invoices.rs:740-752, 851` ; ftl:3956 | garder |
| R3114 | Deux numéros différents ne sont jamais un doublon ; une facture annulée ne compte pas. | 60-63 | db `supplier_invoices.rs:712-752, 799` | garder |
| R3115 | Numérotation recommencée en cours d'année : ajoutez un caractère au numéro. | 55-56, 74, 358-361 | ftl:61 | garder (dit trois fois : une seule ; avec les deux autres issues d'un doublon déjà enregistré, l. 358-361 : supprimer le brouillon en trop, ou annuler la facture en double) |
| R3116 | La règle joue à la saisie, à la création depuis un document, à une modification du fournisseur, du numéro, de la date ou du total, et au repassage d'une annulée ; une clé d'API reçoit les mêmes refus. | 64-68, 354-361 | db `supplier_invoices.rs:1268, 1528, 2267` | garder |
| R3117 | La validation ne compare pas : valider deux brouillons équivalents double la dette. | 426-427, 867 | db `supplier_invoices.rs:2529-2983` (aucun appel de `guard_duplicates_in_tx`) | garder |
| R3118 | Le refus s'affiche sous le formulaire, garde la saisie et mène à la facture existante, dans un nouvel onglet. | 70-79, 382-384 | ftl:3953-3957 | garder (l'écran de modification renvoie ici) |

### A4. Les dates

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3119 | La date est proposée au jour même ; à côté d'un document elle est « à vérifier », sans bloquer, jusqu'à *C'est la bonne date*. | 81-86, 1271-1274 | fe `SupplierInvoiceForm.svelte:260-302` ; ftl:3884-3885 | garder (dit deux fois : une seule) |
| R3120 | L'échéance suit la date plus le délai du fournisseur, tant que vous ne l'avez pas saisie. | 86-89, 1273 | fe `SupplierInvoiceForm.svelte:260-302` | garder |
| R3121 | L'échéance ne précède pas la date ; égale ou absente, elle est admise. | 89-91 | api `supplier_invoices.rs:806` ; ftl:59 | garder |

### A5. Les montants et les lignes

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3122 | Virgule ou point décimal, quatre décimales au plus, apostrophe des milliers ; `1.250` est refusé comme ambigu. | 93-104 | fe `supplier-invoice-form.ts:197-278` ; api `supplier_invoices.rs:744-749` (quantité et prix seulement) ; ftl:3919-3920 | renvoyer (règle commune de la saisie d'une écriture ; garder l'exemple) |
| R3123 | Une quantité vide vaut 1 ; un prix est obligatoire. | 104-105 | fe `supplier-invoice-form.ts:327` | garder |
| R3124 | Le montant d'une ligne, quantité × prix, tombe au centime ; sinon la ligne est refusée. Saisissez-la au montant facturé, toujours au centime. | 108-116 | db `supplier_invoices.rs:533` ; ftl:3914-3918 | garder |
| R1872 | Quantité nulle ou négative et prix négatif refusés, et plafonds de quantité, de prix et de montant d'une ligne, comme en facturation (renvoi `sec:lignes-facture`) ; un prix nul est refusé aussi. | 129 | api/ `routes/limits.rs:58-84` (quantité et prix négatif, avec leur motif) ; db `supplier_invoices.rs:520-524` (prix nul) | garder (le message est à R3404) |
| R1873 | Aucune limite du nombre de lignes. | 131 | db `supplier_invoices.rs:968` (plancher seul) | garder |
| R1874 | Le total ne dépasse pas 100 000 000 000 000. | 132 | api `supplier_invoices.rs:795` ; ftl:3916 | garder (sans l'approximation près de la borne) |
| R1876 | Un ancien brouillon hors plafond est refusé à sa prochaine modification, sa validation reste possible. | 133 | db `supplier_invoices.rs:1525` | retirer (cas rare d'une ancienne donnée ; annexe ; le marqueur sort du chapitre) |
| R3125 | Kesh n'enregistre pas l'avoir d'un fournisseur : quantités et prix sont positifs, et aucun écran n'existe pour lui. | absente | db `supplier_invoices.rs:520-524` ; aucune route d'avoir d'achat dans api/ `lib.rs` | ajouter (deux rédactions prêtes, forme (a) et forme (b), à la fiche ; choix de Guy : Q1) |
| R3126 | Si plusieurs champs sont faux, Kesh signale d'abord le fournisseur, puis la date, l'échéance, le montant attendu et les lignes. | absente | fe `SupplierInvoiceForm.svelte:812-909` | retirer (ordre d'affichage sans conséquence ; angle mort) |

### A6. Les coordonnées de paiement

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3127 | L'IBAN est contrôlé (pays, longueur, chiffres de contrôle) ; un IBAN étranger valide est admis, un pays inconnu de Kesh est refusé. | 149-154, 167-168 | `kesh-core/src/types/iban.rs:135-174` ; ftl:3972 | garder |
| R3128 | Un QR-IBAN exige une référence QRR valide de 27 chiffres. | 155-158 | api `supplier_invoices.rs:639-645` ; ftl:3976-3977 | garder |
| R3129 | Un IBAN ou un QR-IBAN, jamais les deux ; un QR-IBAN ne passe pas pour un IBAN ordinaire, ni l'inverse. | 157-158 | api `supplier_invoices.rs:613-621` ; ftl:3973-3975 | corriger (« pas les deux » manque) |
| R3130 | Sans QR-IBAN, la référence est un texte libre de 64 caractères au plus. | 159-161 | api `supplier_invoices.rs:549` ; ftl:3978 | garder |
| R3131 | Le montant attendu saisi à la main n'est comparé à rien : ni signe, ni accord avec le total. L'écran n'en refuse que les nombres illisibles, ambigus ou de plus de quatre décimales. | 172-174 | api `supplier_invoices.rs:597-600` (aucun contrôle au serveur) ; fe `SupplierInvoiceForm.svelte:843` | corriger (« ni son nombre de décimales » contredit les l. 95-97 : c'est un contrôle d'écran, que le serveur n'a pas) |
| R3132 | Une facture à IBAN étranger se règle hors lot. | 168-172 | db `payment_batches.rs:588-782` ; ftl:4041 | renvoyer (refus d'un lot) |

### A7. Le code TVA des lignes

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3133 | La bascule HT / TTC prend la convention de l'année de la date, tant que vous ne l'avez pas touchée ; sans réglage, HT ; si Kesh n'a pas pu la lire, il demande de la vérifier. | 197-203 | fe `SupplierInvoiceForm.svelte:401-421` ; db `supplier_invoices.rs:1083` ; ftl:7216-7217 | garder |
| R3134 | Un brouillon rouvert garde sa bascule, même si la date change d'année. | 203-205 | fe `SupplierInvoiceForm.svelte:401-421` | garder |
| R3135 | Le compte de charge propose son code ; un code choisi à la main n'est jamais remplacé ; *Appliquer* pose un code au taux différent. Kesh ne choisit jamais un code d'acquisition à votre place. | 207-215, 218-220 | fe `SupplierInvoiceForm.svelte:483-523` ; ftl:7242-7243 | garder |
| R3136 | Seuls les codes d'achat suisses sont offerts ; un autre genre de code est refusé. | 215-220 | db `supplier_documents_vat.rs:501-520` ; ftl:7142 | garder |
| R3137 | En méthode effective, chaque ligne doit porter un code à la validation ; un brouillon s'enregistre sans code. | 277-279 | db `supplier_documents_vat.rs:546-580` ; ftl:7127 | corriger (le chapitre dit « quand un code est exigé » sans dire quand) |
| R3138 | Une ligne codée prend le taux de son code à la date, en lecture seule. | 220 | db `supplier_documents_vat.rs:360-381` | garder |
| R3139 | La liste des taux suit la date de la facture. Une ligne sans code doit porter un taux en vigueur à cette date, à l'enregistrement comme à la validation ; *Sans TVA* pour un achat sans TVA. | 26-31, 275-276 | db `supplier_documents_vat.rs:407, 413-431, 499` ; ftl:5737 | corriger (les l.28-30 disent « ne le refuse pas » : faux, et contraire à R1875) |
| R1875 | Un taux négatif ou supérieur à 100 est refusé ; un taux compte deux décimales au plus. | 119-127 | api `supplier_invoices.rs:752, 769` | garder (en une phrase : ces refus ne naissent que par l'API) |
| R3140 | « Sans impôt préalable » vaut pour une assurance, des frais bancaires ou un fournisseur suisse non assujetti ; une prestation achetée à l'étranger prend un code d'acquisition. Kesh avertit si le fournisseur est à l'étranger, sans refuser. | 222-228 | db `supplier_documents_vat.rs:155-166, 396-402` | garder |
| R3141 | TVA facturée : vide, Kesh retient la TVA attendue ; 0, rien n'est déduit ; un écart de plus d'un centime est signalé. | 230-234 | db `supplier_documents_vat.rs:386-395` ; ftl:7238, 7245 | garder |
| R3142 | En TTC, la TVA facturée reste inférieure au montant de la ligne. | 235 | `kesh-core/src/accounting/purchase.rs` ; ftl:7138, 7244 | garder |
| R3143 | Une ligne d'acquisition, sans impôt préalable ou de TVA seule ne porte pas de TVA facturée. | 235-236, 242 | db `supplier_documents_vat.rs:344-349` ; ftl:7139-7140 | garder |
| R3166 | Une ligne d'acquisition : la dette est le montant facturé ; Kesh calcule la TVA due et sa part déductible au taux du code. | 242-244 | `kesh-core/src/accounting/purchase.rs:155-177` ; ftl:7246-7248 | garder |
| R3144 | Un code déductible en partie porte le reste de la TVA à la charge de la ligne. | 238-240 | `kesh-core/src/accounting/purchase.rs:155-177` | renvoyer (`sec:factures-fournisseur-codees`) |
| R3145 | TVA d'importation : une ligne à part, avec le montant de la TVA et une valeur déclarée plus grande que zéro ; son compte de charge ne reçoit que la part non déductible. | 246-254 | db `supplier_documents_vat.rs:279-289` ; ftl:7225-7230 | garder |
| R3146 | Taux de la dette fiscale nette ou forfaitaire : aucun impôt préalable, le montant brut va à la charge, le code est facultatif, sauf celui d'une acquisition, dont le décompte calcule l'impôt (db `vat_form.rs:246, 263`). | 256-266 | db `supplier_documents_vat.rs:546-580` ; `kesh-core/src/accounting/purchase.rs` | garder (en trois phrases ; l'écriture se lit au chapitre TVA) |
| R3167 | Dette fiscale nette ou taux forfaitaire **en contre-prestations reçues** : Kesh ne sait pas tenir cette méthode ; une acquisition ou une TVA d'importation s'y écrit comme une charge, avec un avertissement. | 251-254 | db `supplier_documents_vat.rs:546-580` ; ftl:7231 | garder |
| R3147 | Contre-prestations reçues : l'impôt préalable se déduit au paiement. | 268-272 | db `supplier_invoices.rs:2708-2778` | renvoyer (`sec:paiement-recu-fournisseur` ; le refus de validation est à R3169) |
| R3169 | En contre-prestations reçues, la validation est refusée si aucun compte, ou plusieurs, portent le rôle *Impôt préalable sur dettes ouvertes* ; de même pour la TVA due d'une acquisition. | 270-272 | db `vat_received.rs:240-265` ; ftl:5558-5559 | corriger (« sans un seul compte » se lit mal ; le cas de plusieurs comptes et leur remède manquent) |
| R3148 | Les avertissements de l'enregistrement s'affichent une fois, en tête de la fiche ; à la validation, un code exigé et manquant est refusé, avec la liste des lignes et leur code proposé. | 274-279 | fe `[id]/edit/+page.svelte` (`retenir`) | garder |
| R3296 | La fiche dit si les prix sont HT ou TTC et donne le numéro TVA du fournisseur ; chaque ligne montre son code, son net, sa TVA et son brut. | 279-281 | fe `[id]/+page.svelte:1091-1098, 1364-1366` | garder (une phrase) |

### A8. Valider, et le numéro interne

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3149 | La validation passe l'écriture d'achat au journal *Achats*, datée de la facture. | 34-37, 365-367 | db `supplier_invoices.rs:2858` | corriger (le journal n'est pas nommé) |
| R3150 | Elle exige un exercice ouvert à la date, hors du verrou de période, des comptes actifs et imputables. | 367-371 | db `supplier_invoices.rs:2641-2701, 2779` | garder |
| R3151 | Le compte créanciers est un passif, la TVA récupérable un actif, tous deux imputables. Sinon la validation est refusée et nomme le compte ; un administrateur le remplace dans *Facturation*. | 177-188 | db `supplier_invoices.rs:2785, 2826` | garder |
| R3152 | Un refus s'affiche dans la fenêtre ou sur la fiche ; la facture reste un brouillon et rien n'est écrit. | 370-371, 277 | fe `[id]/+page.svelte:703-706` | garder |
| R3153 | Un compte analytique archivé est refusé dès l'enregistrement, et à la validation. | 361-364, 369 | db `supplier_invoices.rs:983, 2589` | corriger (le chapitre ne parle que de la validation) |
| R3154 | Le numéro interne naît à la validation, est unique, et reste à la facture repassée en brouillon ou passée dans un autre exercice. | 285-287, 293, 296, 407 | db `supplier_invoices.rs:1789-1861` ; ftl:3758-3759 | garder |
| R3155 | Supprimer un brouillon numéroté perd son numéro : annotez le papier et laissez le trou. | 294 | ftl:3851 | garder |
| R3156 | Seules la restauration d'une sauvegarde plus ancienne et la réinitialisation font revenir un numéro. | 295 | db `supplier_invoices.rs:1814, 1847` (compteur de `fiscal_years`, remis par la restauration et la réinitialisation) | corriger (retirer le cas propre à une ancienne version ; renvoyer au manuel d'administration) |
| R3157 | Le format se règle dans *Facturation* : un préfixe libre, `{YEAR}`, un séparateur sans chiffre, puis `{SEQ}` ou `{SEQ:NN}`, et rien après. Il vaut pour les numéros à venir ; l'année est celle du début de l'exercice, et la séquence repart à 1 chaque année. | 296-302 | db `supplier_invoices.rs:1789-1861` ; fe `settings/invoicing/+page.svelte:275-279` | garder |
| R3168 | Le libellé des écritures d'achat et de règlement porte le numéro interne et celui du fournisseur. | 285 | db `supplier_invoices.rs:1751, 2845, 3367` | garder |
| R3158 | Écrivez le numéro sur le papier après la validation. | 289-292 | conseil | garder |

### A9. Modifier ou supprimer un brouillon

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3159 | Seul un brouillon se modifie (comptable, administrateur). | 319-321 | db `supplier_invoices.rs:1357-1377` ; ftl:3867 | garder |
| R3160 | Facture modifiée entre-temps : Kesh garde votre saisie, nomme les champs qui diffèrent, et *Enregistrer* remplace alors ce qui est enregistré. | 322-353 | fe `[id]/edit/+page.svelte` ; ftl:3868-3879 | garder (quatre phrases au lieu de trente lignes) |
| R3161 | Seul l'administrateur supprime un brouillon ; son document revient aux documents à traiter. | 372-374 | api/ `lib.rs:448` ; ftl:3850 | garder |
| R3162 | Une clé d'API ne supprime pas de brouillon. | 423-424 | api/ `lib.rs:448, 748-756` | garder |
| R3163 | Un brouillon qui a figuré dans un lot de paiement ne se supprime pas : validez-le, puis annulez-le. | 374-379, 511-513 | db `supplier_invoices.rs:1661-1694` ; ftl:52 | garder (dit deux fois : une seule) |
| R3164 | Facture née d'un document à QR-facture : IBAN, référence et montant restent en lecture seule ; le total doit égaler le montant du QR. Un document joint après coup n'impose rien. | 388-393, 1276-1281 | api `supplier_invoices.rs:1115-1128` ; db `supplier_invoices.rs:1113` ; ftl:3907, 3947 | garder |
| R3406 | Un brouillon daté dans l'exercice est signalé à la préparation de la clôture : validez-le ou supprimez-le. | 385-386 | db `closing_checks.rs:529-530` | renvoyer (`sec:preparer-cloture` ; `exercices-comptables.tex` l. 111 renvoie ici) |

## B. Retrouver, régler, corriger, annuler (77-9b)

### B1. La liste

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3170 | Quatre états : Brouillon, Validée, Payée, Annulée. | 306-313 | ftl:3826-3829 | garder (sans la couleur des pastilles) |
| R500 | À l'ouverture, les factures annulées sont masquées. | 807 | fe `supplier-invoices/+page.svelte:89, 319-351` | garder |
| R501 | Cocher plusieurs statuts montre les factures de l'un ou l'autre. | 808 | fe `supplier-invoices/+page.svelte:319-351` | garder |
| R502 | Une case au moins reste cochée. | 809 | fe `supplier-invoices/+page.svelte:319-351` | garder |
| R506 | Masquer n'est pas supprimer : l'achat annulé et son écriture inverse restent aux livres. | 810-812 | db `supplier_invoices.rs:3868-4055` | garder |
| R505 | La liste montre les factures de tous les exercices. | 827 | db `supplier_invoices.rs:397-430` | garder |
| R503 | Le choix des statuts se garde dans l'adresse de la page. | 828 | fe `supplier-invoices/+page.svelte:20-22, 89` | garder (sans les paramètres d'adresse) |
| R504 | *Statuts par défaut* revient au choix d'ouverture et garde la recherche. | 830 | ftl:3832 | garder |
| R1704 | Liste non chargée : l'avis et *Réessayer*. | 832 | ftl:3771-3772 | renvoyer (`sec:liste-non-chargee`) |
| R3171 | 50 factures par page, les plus récentes d'abord. | 820-826 | fe `supplier-invoices/+page.svelte:79-80` ; db `supplier_invoices.rs:345-356` | corriger (l'ordre d'ouverture manque) |
| R3172 | Seule la colonne *N° interne* se trie ; la recherche lit les deux numéros et le nom du fournisseur, 128 caractères au plus. | 285, 829 | db `supplier_invoices.rs:419-423` ; ftl:3755-3756 | garder |

### B2. Régler une facture

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3173 | Seule une facture validée se règle, et toujours en entier. | 522, 537 | db `supplier_invoices.rs:3186` ; ftl:3813 | corriger (« en entier » n'est dit que pour les contre-prestations reçues) |
| R3174 | Trois voies : depuis la fiche, par un lot, ou dans la réconciliation (une facture, ou plusieurs d'un coup) ; payée depuis la fiche, la facture se rattache ensuite au débit. | 522-529 | db `supplier_invoices.rs:3166, 3602` | corriger (le chapitre en dit deux ; renvois `sec:matching-fournisseur`, `sec:reglement-groupe`, `sec:rattacher-reglement`) |
| R3175 | La date de règlement est celle de l'écriture et de la fiche ; un exercice ouvert doit la couvrir. | 531-535 | db `supplier_invoices.rs:3362, 3423` | corriger (l'exercice ouvert manque) |
| R3176 | Virement : le compte bancaire n'est ni archivé, ni clos, et il est lié au plan comptable. | 541-546 | db `supplier_invoices.rs:3244-3254` | corriger (le lien au plan manque) |
| R3177 | Le solde PayPal, Stripe ou Wise n'est pas offert au virement. | absente | db `supplier_invoices.rs:3244-3254` ; ftl:2318 | ajouter (renvoi `sec:comptes-prestataires`) |
| R3178 | Compte interne : un compte actif, imputable et tenu en CHF. | 547-548 | db `supplier_invoices.rs:3296, 3331` ; ftl:1525 | corriger (les trois conditions manquent) |
| R3179 | Le paiement s'écrit au journal *Banque* pour un virement, *Opérations diverses* pour un compte interne. | absente | db `supplier_invoices.rs:3261, 3311` | ajouter |
| R3180 | La contrepartie n'est jamais le compte créanciers de la facture. | 559-564 | db `supplier_invoices.rs:3321` ; ftl:36 | garder |
| R3181 | Une facture d'un lot « Créé », téléchargé ou non, ne se règle ni depuis sa fiche, ni par la réconciliation, ni par un règlement de plusieurs factures ; la fiche nomme le lot. Pour la payer seule, sortez-la d'abord du lot (renvoi : R3253, R3219). Si la banque a exécuté le lot, suivez « Que faire quand » (renvoi : R3400). | 551-557 | db `supplier_invoices.rs:2991, 3645-3656` ; db `reconciliation_group_candidates.rs:249` ; ftl:3740-3741 | corriger (les deux autres voies n'y sont pas dites ; aucun geste sur le lot ne s'écrit ici, seulement les deux renvois) |
| R3182 | Le paiement lettre la facture d'office, si le compte créanciers est lettrable. | 589-599 | db `supplier_invoices.rs:3453` | renvoyer (`sec:lettrage`) |
| R3183 | Réponse perdue : la fiche relit la facture ; vérifiez-la avant de réessayer ; un second envoi ne s'écrit pas deux fois. | 566-574 | ftl:3801-3804 ; db `supplier_invoices.rs:3137, 3186` | garder |
| R3165 | Réponse perdue à l'enregistrement : le formulaire se fige ; vérifiez, puis reprenez la saisie. | 574-587 | ftl:3958-3963 | garder (reste en 77-9b, avec ses lignes) |
| R3184 | Un seul geste à la fois : les autres boutons attendent. | 573-574 | fe `[id]/+page.svelte:359-369` | garder |

### B3. Annuler un règlement

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3185 | *Annuler le règlement* (comptable, administrateur) passe une écriture inverse datée du paiement ; la facture redevient validée. | 601-611 | db `supplier_invoices.rs:4204-4420` ; ftl:3745 | garder |
| R3186 | Refus : exercice clôturé ou suivi d'un exercice clôturé, lettrage figé, compte du règlement archivé ou gelé, période verrouillée, paiement rapproché. | 606-609, 617-629 | db `settlement_cancellation.rs:116` ; db `supplier_invoices.rs:4260, 4296` ; db `journal_entries.rs:781-854` (exercice postérieur clôturé et compte gelé, au clic) | corriger (l'exercice postérieur et le compte gelé manquent) ; un tableau de refus commun avec l'annulation de la facture |
| R3187 | Un paiement parti d'un compte bancaire clos ne s'annule qu'après sa réouverture ; la facture qu'il a payée non plus. Un compte bancaire archivé n'empêche rien. | 543-546, 1113-1114 | db `supplier_invoices.rs:3916, 4253` (« ne lit pas `archived` », `:3914, 4251`) | garder (dit deux fois : une seule) |
| R3188 | Annuler un règlement ne change pas la TVA, sauf en contre-prestations reçues. | 606-607, 629-632 | db `supplier_invoices.rs:4311` | corriger (la l.607 dit « un paiement n'en porte pas », l'exception est vingt lignes plus loin) |

### B4. Contre-prestations reçues

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3190 | Le paiement transfère l'impôt préalable en attente, non la part non déductible, déjà à la charge ; le décompte de la période du paiement le compte. Pour un lot, c'est la date donnée à la confirmation, non celle du débit. | 636-655 | db `vat_transfert.rs:770` ; db `supplier_invoices.rs:3347` | garder |
| R3191 | C'est la facture qui décide, non l'année du paiement ; la TVA d'importation n'est jamais en attente. | 660-665 | db `vat_transfert.rs:197, 770` | garder |
| R3192 | Annuler le paiement, ou son rapprochement, reprend le transfert ; après une transition, Kesh avertit que ce retour n'est pas compté. | 666-670 | db `supplier_invoices.rs:4311` | garder |
| R3193 | Une facture ainsi payée ne s'annule qu'après son paiement. | 671-675, 780-782 | db `supplier_invoices.rs:3750-3775` ; ftl:7478-7484 | garder (dit deux fois : une seule) |
| R3194 | Une écriture de transition de TVA bloque l'annulation, le repassage en brouillon et un paiement daté d'avant. | 676-681 | db `supplier_invoices.rs:2289, 3791` ; ftl:7679, 7684 | corriger (la liste des refus du repassage et celle de l'annulation l'omettent) |
| R3195 | Six refus du transfert, avec leur remède ; un septième, le paiement à une date d'une année au taux net ou forfaitaire, renvoie à `sec:recu-limites`. Pour un lot : levez le refus de la facture en cause, ou, si la banque n'a pas exécuté le fichier, sortez-la du lot (renvoi : R3253, R3219), puis renvoi à R3400. | 682-694 | db `vat_transfert.rs:662-817` ; ftl:7477-7478 | garder |
| R3196 | Une écriture manuelle au compte créanciers ne transfère rien. | 696-699 | db `vat_transfert.rs:770` (seul le règlement transfère) | garder (remis en puce) |

### B5. Repasser en brouillon

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3197 | Une facture validée non payée repasse en brouillon : son écriture d'achat est supprimée, un numéro d'écriture manque, le numéro interne reste. | 399-408 | db `supplier_invoices.rs:2046-2386` ; ftl:3847 | garder |
| R3198 | Une facture annulée repasse aussi : l'achat et son écriture inverse disparaissent ensemble ; le journal d'audit les garde. | 410-417, 813-818 | db `supplier_invoices.rs:2046-2386` ; ftl:3848 | garder (la lecture juridique des l.436-441 : une phrase) |
| R3199 | Si une facture équivalente existe, le repassage d'une annulée demande une confirmation. | 417-434, 483-488, 515-518, 864-868 | db `supplier_invoices.rs:2267` ; ftl:63, 3966 | garder (dit quatre fois : une seule) |
| R3200 | Une facture payée ne repasse qu'après l'annulation de son règlement ou de son rapprochement. | 456-461 | db `supplier_invoices.rs:2081` ; ftl:53, 56 | garder |
| R3201 | Une facture annulée alors qu'elle était payée : Kesh refuse tant que le paiement resté aux livres n'est pas contre-passé, même s'il a eu lieu ; on l'enregistre alors de nouveau. | 461-466 | db `supplier_invoices.rs:2187-2240` ; ftl:57-58 | garder |
| R3202 | Refus : lot en cours, écriture rapprochée, exercice clôturé ou suivi d'un exercice clôturé, TVA déposée, verrou, lettrage. | 468-502 | db `supplier_invoices.rs:2120-2257` ; db `journal_entries.rs:3328-3384` ; ftl:54-55, 3858-3863 | garder (tableau ; « en commençant par le plus récent » y reste ; y ajouter la transition de TVA, R3194 ; remède du lot en cours : renvoi à R3253 et R3219) |
| R3203 | Refus : l'écriture touche un compte gelé. | absente | db `journal_entries.rs:3384` ; ftl:3864 | ajouter |
| R3204 | Une facture d'un lot confirmé repasse, avec un avertissement : vérifiez le relevé avant de changer le montant. | 503-511 | ftl:3891-3893 ; fe `[id]/+page.svelte:651-672` | garder |
| R3205 | Facture annulée dont l'écriture d'annulation porte une autre date que l'achat (anciennes annulations) : la repasser en brouillon change les totaux des deux périodes, TVA comprise. Si l'une est déjà déclarée, faites-la verrouiller : Kesh refuse alors le geste. | 443-454 | db `supplier_invoices.rs:2386, 3979` (les deux écritures se suppriment ; date de l'achat depuis) ; db `journal_entries.rs:3328-3384` | corriger (se lit à la date des deux écritures, sans numéro de version ; reste au corps : ces factures sont encore aux livres et l'annexe n'a plus la place) |

### B6. Annuler une facture

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3206 | *Annuler la facture* (comptable, administrateur) vaut pour une facture validée ou payée ; l'écriture inverse est datée de l'achat. | 776-787 | db `supplier_invoices.rs:3868-4055` (date `:3979`) ; ftl:3726 | garder |
| R3207 | Annulez ce qui n'était pas dû ; repassez en brouillon une faute de saisie. | 612-615, 800-805 | ftl:3731 | garder (une seule fois, en tête des deux gestes) |
| R3208 | Les totaux de la période de l'achat changent, TVA comprise ; période déposée : un administrateur rouvre d'abord le décompte. | 787-798 | db `settlement_cancellation.rs:116` ; ftl:7184 | garder (renvoi `sec:decompte-tva-corriger`) |
| R3299 | Trimestre déclaré hors de Kesh : faites verrouiller la période pour empêcher l'annulation ; si vous annulez quand même, l'écart se corrige auprès de l'AFC, avec votre fiduciaire. | 788-791, 796-798 | db `settlement_cancellation.rs:208-240` (seuls le verrou et le décompte déposé dans Kesh arrêtent) | garder |
| R3209 | Facture payée : le paiement reste aux livres, détaché, et devient un poste ouvert du fournisseur, à lettrer à la main si l'argent est sorti, à contre-passer s'il n'est jamais parti. Si le paiement aussi est faux, annulez d'abord le règlement. | 834-847 | db `supplier_invoices.rs:3988` ; ftl:3727 | garder |
| R3210 | Refus : brouillon, exercice clôturé ou suivi d'un exercice clôturé, lettrage figé, compte archivé ou gelé, TVA déposée, verrou, transition de TVA, lot en cours, achat rapproché. | 849-862 | db `supplier_invoices.rs:3713-3816, 3969` ; db `journal_entries.rs:781-854` (exercice postérieur clôturé et compte gelé, au clic) ; ftl:3730-3739, 7184, 7679 | corriger (l'achat rapproché, la transition, l'exercice postérieur et le compte gelé manquent ; remède du lot en cours : renvoi à R3253 et R3219) |
| R3211 | Une facture annulée ne se « désannule » pas : repassez-la en brouillon. | 863-864 | db `supplier_invoices.rs:3739-3745` ; ftl:3730 | garder |

### B7. Un total sous le centime

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3212 | Une ancienne facture au total sous le centime reste payable, mais n'entre dans aucun lot et n'est jamais proposée à la réconciliation. Payée depuis sa fiche, elle laisse une fraction de centime au compte de la banque ; par un règlement de plusieurs factures, cette fraction va au compte de différences d'arrondi. | 701-738, 1097-1102 | db `payment_batches.rs:588-782` ; ftl:3921, 4050 | garder (titre inchangé : l'écran le cite) |
| R3405 | Tant qu'elle est à payer, une facture au total sous le centime peut empêcher la proposition d'une règle d'affectation pour un débit à 5 centimes près, si le paiement la désigne. | 713-716 | db `reconciliation.rs:974-1007` | garder (une phrase ; absente de `reconciliation-bancaire.tex`) |
| R3213 | Pour la corriger : annulez son règlement s'il existe, repassez-la en brouillon, saisissez-la au centime, revalidez. N'annulez pas le règlement si l'exercice de l'achat est clôturé : la facture ne pourrait pas repasser en brouillon. | 740-771 | db `supplier_invoices.rs:533, 2624` | garder (cinq cas ramenés à deux étapes) |

## C. Payer par fichier, sans payer deux fois (77-9c)

### C1. Créer un lot

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3220 | Le flux a deux temps : créer le lot et déposer son fichier à la banque, puis, une fois les paiements exécutés, confirmer le lot dans Kesh, comme le dit « Que faire quand » (renvoi : R3400). | 873-891 | db `payment_batches.rs:284, 817` ; ftl:4172 | garder |
| R3221 | Seules les factures validées sont offertes ; 500 au plus par lot. S'il en manque une, rechargez la page. | 880-885, 907-908 | api `payment_batches.rs:312-317` ; ftl:4198 | garder |
| R3222 | La date d'exécution est obligatoire, proposée au jour même ; Kesh admet une date passée. | 886 | fe `payment-batches/+page.svelte:91, 298-305` | corriger (la proposition et la date passée manquent) |
| R3223 | Le compte débité a un IBAN CH ou LI ordinaire ; sans IBAN, étranger ou QR-IBAN, il est refusé. | 897 | db `payment_batches.rs:367-380` ; ftl:1660-1662 | garder |
| R3224 | Il n'est ni archivé, ni clos, ni le solde d'un prestataire, et il est lié au plan comptable. | absente | db `payment_batches.rs:356-364, 391` ; fe `payment-batches/+page.svelte:254` | ajouter |
| R3225 | Une facture refusée n'empêche pas le lot des autres ; elle figure sous *Factures non incluses*, avec son motif. | 722-727, 905-907, 1082-1085 | db `payment_batches.rs:403-430` ; ftl:4202 | garder |
| R3226 | Motifs : sans coordonnées, IBAN ou QR-IBAN invalide, pas à payer, déjà dans un lot, retenue, plus de deux décimales, compte créanciers lié à la banque, écriture d'achat à vérifier. | 168-172, 722-728, 897, 913-915 | db `payment_batches.rs:588-782` ; ftl:4040-4050 | corriger (« pas de coordonnées », « QR-IBAN invalide » et « écriture d'achat sans ligne de crédit » n'ont pas leur remède) ; tableau ; « déjà dans un lot » et « retenue » : renvoi à R3253, R3219 et R3247 |
| R3227 | Un nom de fournisseur de plus de 70 caractères empêche tout le lot : raccourcissez-le au carnet d'adresses (réactivez d'abord un contact archivé), dans un autre onglet pour garder votre sélection. Lot déjà créé : c'est le téléchargement qui le refuse. | 895 | db `payment_batches.rs:420` ; `kesh-payment/src/pain001/mod.rs:31` ; ftl:4051, 4203 | garder |
| R3228 | Le nom de la société compte 70 caractères au plus ; sinon le téléchargement est refusé : un administrateur le raccourcit dans *Paramètres* → *Organisation*. | 895 | db `payment_batches.rs:1637-1695` ; ftl:1670 | garder |
| R3229 | Une facture d'un lot « Créé » est grisée et mène à ce lot. Une facture seulement retenue n'est **pas** grisée : Kesh la refuse à la création, en nommant le lot. | 901-908 | fe `payment-batches/+page.svelte:437-458` ; db `supplier_invoices.rs:440-446` ; db `payment_batches.rs:663-676` ; ftl:4048, 4199 | garder |
| R1744 | Liste des lots non chargée : la création disparaît, *Réessayer* relit tout. | 922 | ftl:4180-4181 | garder |
| R1262 | Une ligne de la liste, ou son icône, ouvre le lot. | 910-911 | ftl:4170 | garder |
| R3230 | La liste compte 50 lots par page, le plus récent d'abord. | 1082 | api `payment_batches.rs:358` ; db `payment_batches.rs:1586` | garder |
| R3231 | Réponse perdue : le formulaire se fige ; vérifiez la liste avant de recommencer. | 1075-1082 | fe `payment-batches/+page.svelte:468-487` ; ftl:4190-4192 | garder |

### C2. Ce que contient le fichier

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3232 | Le fichier est un pain.001.001.09, en CHF, au nom `pain001-<lot>.xml`. | 873-874 | api `payment_batches.rs:411` ; `kesh-payment/src/pain001/mod.rs:27` | garder (le format en une phrase ; le nom du fichier est neuf) |
| R3233 | Le QR-IBAN d'une facture, s'il existe, porte le paiement avec sa référence QRR ; sinon l'IBAN, avec la référence en texte. | absente | `kesh-payment/src/pain001/mod.rs:425-446` | ajouter |
| R3234 | Les montants s'arrondissent au centime, et le total du lot est leur somme. | 1087-1095 | `kesh-payment/src/pain001/mod.rs:223` ; db `payment_batches.rs:430` | garder (sans le cas des anciens lots) |
| R3235 | Guillemets et tirets typographiques deviennent simples ; un signe hors des lettres latines reste, et la banque peut refuser. | 893 | `kesh-payment/src/pain001/mod.rs:124-155` | garder |
| R3236 | Kesh lit la banque dans l'IBAN et n'écrit pas de BIC ; pas de paiement à l'étranger. | 897 | `kesh-payment/src/pain001/mod.rs:254, 369` | garder |
| R3237 | Un ancien fichier gardé porte une ancienne identification de banque. | 899 | db `payment_batches.rs:1424-1500` | retirer (historique : annexe ; remède : R3214) |

### C3. Télécharger

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3238 | Le fichier se fige au premier téléchargement : le suivant rend le même, même si vous avez corrigé depuis un IBAN ou un nom. | 934-938 | db `payment_batches.rs:1424-1500` | garder |
| R3239 | Kesh demande confirmation avant de rendre un fichier déjà téléchargé, et dès le premier téléchargement pour un lot confirmé ou au téléchargement inconnu. | 939-944, 949-952 | fe `payment-batch-helpers.ts:55-74` ; ftl:4211-4216 | corriger (le téléchargement inconnu manque : l'avis y vient dès le premier) |
| R3240 | Tout rôle et toute clé d'API peuvent télécharger ; chaque téléchargement s'inscrit au journal d'audit. | 927-931, 945-947 | api/ `lib.rs:1841-1865` ; api `payment_batches.rs:389-428` | garder (sans la requête `HEAD`) |
| R3241 | Kesh sait si le fichier a été téléchargé, jamais s'il est parti à la banque. | 948-949, 982-983 | ftl:4206 | garder |
| R3242 | Après une restauration, un lot jamais téléchargé devient « téléchargement inconnu » et se traite comme téléchargé. | 949-952, 994-996 | db `payment_batches.rs:170-181` ; ftl:4210 | garder |
| R3243 | Le fichier d'un lot annulé, ou dont une facture est libérée, ne se télécharge plus ; celui d'un lot confirmé reste une archive. | 953-954, 957-960 | db `payment_batches.rs:1424-1500` ; ftl:1666-1667 | garder (l'interdit de déposer une copie est à R3218) |
| R3218 | Ne déposez jamais à la banque la copie d'un fichier dont une facture a été libérée, ni le fichier d'un lot confirmé : ses paiements partiraient une seconde fois. | 940-944, 955-960 | ftl:1667, 4215 ; db `payment_batches.rs:1434-1452` | garder |

### C4. Confirmer

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3244 | Confirmer règle toutes les factures non libérées, à la *Date de règlement effective*, par défaut le jour même ; un seul refus arrête tout. | 887-890, 693 | db `payment_batches.rs:817-966` ; fe `payment-batches/[id]/+page.svelte:430-432` | corriger (la date, son défaut et le « tout ou rien » ne sont pas dits à cet endroit) |
| R3294 | La confirmation est refusée, et **rien n'est écrit**, pour toute cause qui refuserait un seul règlement : compte bancaire archivé, clos, non lié au plan ou solde de prestataire, aucun exercice ouvert à la date, période verrouillée ou TVA déposée, compte gelé, facture en attente de TVA qui ne se solde pas. Sur un lot, « Transition d'état interdite » veut dire : lot déjà confirmé ou annulé, et il n'y a rien à confirmer ; ou compte bancaire archivé, et ce lot ne se confirmera plus : regardez à l'e-banking si la banque a exécuté le fichier (exécuté, renvoi : R3255 ; non exécuté, renvoi : R3253, R3254). | 693, 915-917 | db `payment_batches.rs:838, 844-873, 886-946, 1082, 1182` ; db `supplier_invoices.rs:3241-3254, 3347, 3362` ; db `journal_entries.rs:781-854` | corriger (seuls deux cas y sont) ; tableau Cause / Que faire |
| R3245 | Compte bancaire relié au compte créanciers après la création : la confirmation est refusée. Si la banque a exécuté le fichier, reliez le compte à son propre compte de banque, puis suivez « Que faire quand » (renvoi : R3400) ; sinon, sortez la facture du lot (renvoi : R3253, R3219) et réglez-la depuis sa fiche. | 915-920 | db `payment_batches.rs:817-966` ; ftl:37 | garder |

### C5. La retenue, la libération, l'annulation du lot

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3247 | Une facture d'un lot téléchargé, inconnu ou confirmé est retenue : aucun autre **lot** ne la prend avant sa libération. Retenue par plusieurs lots, elle se libère lot par lot. | 963-977 | db `payment_batches.rs:101-121, 588-782` ; ftl:4048 | garder (seul endroit ; les six autres passages renvoient ici) |
| R3258 | Tant que le lot est « Créé », sa facture ne se règle pas autrement (R3181). Une fois le lot confirmé ou annulé, une facture à payer mais encore retenue se règle depuis sa fiche ou par la réconciliation. Avant tout nouveau virement, vérifiez d'abord dans l'e-banking que le virement du lot n'est ni exécuté ni programmé. Programmé : supprimez-le à la banque. Exécuté : ne payez pas, réglez la facture par la réconciliation. | 555-557 | db `payment_batches.rs:115-121` (retenue : lots « Créé », confirmés, ou annulés après téléchargement) ; db `supplier_invoices.rs:2991, 3030, 3645-3656` (règlement refusé : lots « Créé » seuls) | corriger (dit au détour d'une phrase, sans la mise en garde) |
| R3248 | La retenue survit à l'annulation du règlement ou du rapprochement, au repassage en brouillon et à l'annulation de la facture. | 970-973, 508-511, 628, 862 | db `payment_batches.rs:101-121` | garder |
| R3249 | Ne ressaisissez pas une facture retenue pour la remettre dans un lot : demandez sa libération (R3219). | 975-977, 1122 | conseil ; db `supplier_invoices.rs:712-752` | garder (dit deux fois : une seule) |
| R3250 | Seul un administrateur libère une facture, et coche une case. Lot téléchargé ou inconnu : il a vérifié dans l'e-banking que le paiement est rejeté ou supprimé. Lot confirmé jamais téléchargé : aucun ordre n'a pu partir, il confirme seulement son geste. | 979-997 | api/ `lib.rs:729, 748-756` ; fe `payment-batches/[id]/+page.svelte` (`releaseAttestationLabel`) ; ftl:4218-4223 | garder |
| R3219 | Libérer une facture ne retire rien à la banque : supprimez d'abord le paiement dans l'e-banking, date future comprise. Sinon, il partira. Puis un administrateur la libère (R3250). | 985-989 | ftl:4219-4220 (`payment-batches-release-warning`, `-unknown`) ; db `payment_batches.rs:1315-1412` (aucun effet hors de Kesh) | corriger (le chapitre décrit le dialogue, il ne donne pas la consigne) |
| R3251 | La libération est refusée si la facture est déjà libérée, n'est pas retenue par ce lot, est dans un lot « Créé » jamais téléchargé (annulez le lot : R3253), dans un lot annulé par « débit au relevé », ou n'est pas à payer. L'état du fichier d'un lot confirmé n'empêche jamais de libérer. | 1001-1014 | db `payment_batches.rs:1244-1266` | garder (tableau ; « Créé » est la condition, non le seul téléchargement) |
| R3252 | Libérer la dernière facture d'un lot « Créé » annule le lot. | 1000 | db `payment_batches.rs:1383` | garder |
| R3253 | Un lot jamais téléchargé s'annule par *Annuler le lot*, comptable compris ; ses factures redeviennent libres. | 1016-1017 | db `payment_batches.rs:1071-1093` ; ftl:1665, 4165 | garder |
| R3254 | Un lot « Créé » téléchargé ou inconnu ne s'annule que par un administrateur, qui choisit l'un des deux motifs. « Rejetés ou supprimés » libère toutes ses factures, sans rien retirer à la banque (R3219). | 1017-1032 | api/ `lib.rs:733` ; db `payment_batches.rs:1182-1213` ; ftl:4225-4231 | garder |
| R3255 | « Débit au relevé » annule le lot sans rien libérer : ses factures, déjà payées par la banque, se règlent dans Kesh par la réconciliation, et n'entrent plus jamais dans un lot. Tout lot annulé dont un débit figure au relevé prend ce motif, jamais « rejetés ou supprimés » ; quand confirmer plutôt qu'annuler : R3246. | 1025-1029, 967-969 | db `payment_batches.rs:1188-1200` (libère pour `PaymentsRejected` seul), `:1258-1260` ; ftl:4049, 4231 | garder |
| R3256 | Une déclaration fausse peut faire payer deux fois : Kesh ne peut pas la vérifier. | 1034-1037 | ftl:4229 | garder |
| R3295 | Consultation voit les lots et télécharge ; le comptable crée, confirme, annule un lot jamais téléchargé ; l'administrateur seul libère et annule un lot téléchargé. | 1039-1053 | api/ `lib.rs:729-756, 1069-1156, 1841-1865` | garder (tableau « qui fait quoi ») |
| R3257 | Une clé d'API ne libère aucune facture et n'annule aucun lot téléchargé. Elle peut annuler un règlement, sans la mise en garde de l'écran : la facture reste retenue. | 1054-1058, 1120-1121 | api/ `lib.rs:748-756` | garder (le tableau « qui fait quoi » la porte) |

### C6. Que faire quand (tableau Situation / Que faire, une règle par ligne)

> **2026-12-29** (`fix-2348`) : quand confirmer un lot, et le débit unique, se lisent au tableau C de `sec:quel-geste`. R3400 y est à la ligne 19, R3401 à la ligne 21. R3246 (date de confirmation) reste à `sec:lot-que-faire`, dans les règles.

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3400 | La banque a tout exécuté et le relevé n'est pas importé : confirmez le lot à la date du débit, puis, le relevé importé, rattachez chaque débit à son règlement. Si votre banque débite le lot en une seule ligne, ne confirmez pas : importez le relevé et suivez le cas du débit unique (R3246). | 1063-1064 | db `payment_batches.rs:817-966` (un règlement par facture) ; db `reconciliation_link.rs:555` (montant égal exigé) | corriger (la réserve du débit unique et le rattachement manquent) ; **seul endroit**, avec R3246, qui dit quand confirmer ; débit unique : #2346 le ferait éviter |
| R3246 | Le débit du lot est déjà importé, et le lot est encore « Créé » (lot confirmé : R3401). Si chaque paiement a son propre débit (toujours le cas d'un lot d'une facture), confirmez à la date du débit, puis rattachez chaque transaction ; la date est la même pour tout le lot, même si les débits s'étalent, et fixe la période de TVA en contre-prestations reçues (R3190). Si la banque a débité plusieurs factures en une ligne, faites annuler le lot par le motif « débit au relevé », puis réglez ses factures par la réconciliation. | 1063-1070 | db `reconciliation_link.rs:555, 830, 2059-2160` (une écriture au montant du débit, non rapprochée) ; db `payment_batches.rs:817-966` (la confirmation ne lit pas le relevé) ; db `payment_batches.rs:1188-1213` ; ftl:4231 | corriger (les l. 1063 et 1069 interdisent de confirmer un lot importé : trop strict ; `reconciliation-bancaire.tex` l. 18 et 131 a raison) ; débit unique : #2346 le ferait éviter |
| R3401 | Le lot est déjà confirmé et la banque l'a débité en une seule ligne : les factures sont payées dans Kesh, et la transaction n'a rien à quoi se rattacher. Dans la réconciliation, cochez-la et cliquez sur *Rejeter* ; ne la comptabilisez pas une seconde fois, par aucun autre geste. Rejetée, elle empêche encore de clore le compte bancaire. | absente | `reconciliation-bancaire.tex` l. 81-85, 101-104, 132 ; db `reconciliation_link.rs:555` ; ftl:2105, 2052 | ajouter (renvoi `sec:matching-fournisseur` ; débit unique : #2346 le ferait éviter) |
| R3259 | Une facture est rejetée avant la confirmation : supprimez-la à la banque si elle y est encore, sortez-la du lot (renvoi : R3219), puis traitez le reste comme un lot exécuté (R3400, ou R3246 si le débit est importé) ; les autres seules sont réglées. | 998-1000, 1065-1066 | db `payment_batches.rs:880-883, 1315` ; ftl:4222 | garder |
| R3214 | Tous les paiements sont rejetés ou supprimés : un administrateur annule le lot par le motif « rejetés ou supprimés ». | 1067-1068 | db `payment_batches.rs:1188-1200` ; ftl:4230 | garder |
| R3215 | Un rejet se découvre après la confirmation : annulez le règlement (R3189) ou son rapprochement, puis payez hors lot (R3258), ou faites libérer la facture (R3219) pour un nouveau lot. | 1105-1112 | db `supplier_invoices.rs:4204-4420` ; db `payment_batches.rs:101-121, 1244-1266` | garder |
| R3189 | Le règlement d'une facture payée par un lot confirmé s'annule après une mise en garde et une case : aucun virement n'a été exécuté. La facture reste retenue par le lot. | 1104-1123 | ftl:3746-3747 ; db `payment_batches.rs:1767` | garder (sans le « cas rare ») |
| R3217 | Une facture retenue définitivement est rejetée par la banque : payez-la hors lot (contrôle de R3258), puis réglez-la depuis sa fiche. | 1028-1029 | db `payment_batches.rs:1258-1260` ; db `supplier_invoices.rs:3030` | garder |
| R3216 | Le fichier est perdu : téléchargez-le de nouveau tant qu'aucune facture n'est libérée. Après une libération, Kesh ne le rend plus : contrôlez dans l'e-banking ce qui est parti. | 1071-1072 | db `payment_batches.rs:1434-1452` ; ftl:1667 | garder |
| R3407 | Une facture payée, ou son paiement, est mal enregistré, et l'argent est parti : retirer le paiement de Kesh, corriger, puis enregistrer le même paiement, sans payer de nouveau. Paiement d'un lot : rattacher le débit au règlement, puis annuler ce rapprochement ; jamais *Annuler le règlement* depuis la fiche, dont la case déclare qu'aucun virement n'a été exécuté. Relevé importé, aucun débit pour elle seule, ou total corrigé différent du montant sorti de la banque : ne rien défaire, fiduciaire. | 451-460, 748-770 | db `reconciliation_cancel.rs:1013` (aucune garde de lot), `supplier_invoices.rs:3166` (une facture retenue se paie) ; test `l11b` de `payment_batches_telechargement_e2e.rs` ; fe `supplier-invoices/[id]/+page.svelte:484-494` | ajouter (revue de code, passe 1) |

## D. Les documents à traiter (77-9d)

### D1. Importer le dossier

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R1755 | Le rôle Consultation est renvoyé à la liste des factures. | 1139 | api/ `lib.rs:1069-1156` | garder |
| R3260 | L'import ne se déclenche pas tout seul. | 1138 | api `imported_supplier_invoices.rs:59` | garder (phrase exigée mot pour mot par une garde) |
| R3261 | Kesh lit les fichiers PDF, PNG et JPEG, avec ou sans QR-facture. | 1133-1137 | api/ `inbox_import.rs:102` | garder |
| R3262 | Il lit le dossier d'import, jamais ses sous-dossiers. | absente | api/ `inbox_import.rs:442` | ajouter |
| R3263 | Le fichier importé quitte le dossier : Kesh le conserve. | 1142-1144 | api/ `inbox_import.rs:1233` | garder |
| R3264 | Un seul import à la fois. | absente | api/ `inbox_import.rs:360-367` ; ftl:3643 | ajouter |
| R3265 | Par défaut, un fichier compte 25 Mo au plus et un import 200 fichiers ; au-delà, relancez l'import pour traiter le reste. Kesh cherche le QR dans les 20 premières pages. | 1176-1178, 1245 | api/ `config.rs:1028, 1053, 1076` ; api/ `inbox_import.rs:447, 513` | corriger (les bornes ne sont pas chiffrées ; l'administrateur les règle ; garder « relancez l'import pour traiter le reste ») |
| R1745 | Liste non chargée : l'import reste possible. | 1204 | ftl:3637-3638 | garder |
| R3266 | Un import long peut être coupé : attendez, rechargez la page, relancez. Ce qui est fait reste fait ; le fichier en cours peut revenir comme déjà importé. | 1251-1267 | fe `imported-supplier-invoices.api.ts:33` | garder (sans marque de matériel ni les trois messages) |

### D2. Le rapport d'import

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3267 | Une ligne par fichier, par ordre de nom : importé, importé sans les données du QR, déjà importé, refusé ou non traité. | 1146-1167 | fe `imported-supplier-invoices.types.ts:204-206` ; ftl:3654-3657, 3665 | garder |
| R3268 | Un document au contenu déjà connu n'entre pas deux fois ; la ligne dit où il est. | 1153-1162 | api/ `inbox_import.rs:641-796` ; ftl:3659-3664 | garder |
| R3269 | Un fichier en cours de copie reste dans le dossier. | 1164-1166 | api/ `inbox_import.rs:527-548` ; ftl:3670 | garder |
| R3270 | Refus : autre type, contenu contraire à l'extension, image illisible ou de plus de 10 000 pixels de côté, fichier trop gros, lien symbolique. | 1322-1331 | api/ `inbox_import.rs:501-513, 605-635, 808-817` ; api/ `qr_decode.rs:47` ; ftl:3684-3691 | garder (tableau) |
| R3271 | Un fichier refusé ou déjà importé va dans `failed/`, sous un nom suffixé ; supprimez-le à la main, sauf si le rapport dit de le garder. | 1168-1176, 1325-1327 | api/ `inbox_import.rs:1157-1184, 1189` ; ftl:3666-3669 | garder (dit deux fois : une seule) |
| R3272 | Le rapport disparaît quand vous quittez la page. | 1180-1184 | fe `supplier-invoices/import/+page.svelte` (état local) | garder |

### D3. La liste et ses quatre gestes

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3273 | Le badge dit si une QR-facture a été lue ; sinon vous saisissez les coordonnées. | 1186-1202 | ftl:3697-3698, 3723 | garder (sans l'histoire du retour chariot) |
| R3274 | La liste montre les documents les plus récents d'abord. | absente | db `imported_supplier_invoices.rs:594` | ajouter |
| R3275 | L'aperçu est une lecture seule ; il peut omettre un élément : l'original fait foi. | 1208-1213 | ftl:3708-3713 | garder (texte de `sec:apercu-lecture-seule`, cité ailleurs) |
| R3276 | Un PDF protégé par un mot de passe se télécharge pour s'ouvrir. | absente | fe `pdf-reader.ts:161`, `PdfPages.svelte:159` ; ftl:3712 | ajouter |
| R3277 | Fichier manquant ou altéré : Kesh ne l'affiche pas. Un administrateur le recopie depuis une sauvegarde ; ou, si vous avez l'original, redéposez-le dans l'ordre de R3402, sans le premier geste. | 1214-1218, 1230-1233 | api `imported_supplier_invoices.rs:761-782` ; api/ `inbox_import.rs:642-782` ; ftl:3635 | garder |
| R3278 | Le téléchargement rend l'original, sous son nom. | 1219-1221 | api `imported_supplier_invoices.rs:761-782` | garder (renvoi `sec:nom-du-fichier-recu`) |
| R3279 | Retirer un document ne le supprime pas ; le redéposer le ramène (R3402). | 1225-1228 | api `imported_supplier_invoices.rs:454` ; api/ `inbox_import.rs:642-782` ; ftl:3630 | garder |
| R3402 | Pour redéposer un document, dans cet ordre : téléchargez-le (une fois retiré, la liste ne le propose plus), détachez-le de sa facture s'il y est joint, retirez-le de la liste, déposez-le dans le dossier et importez, puis joignez-le de nouveau. Redéposé sans avoir été retiré, il est refusé comme doublon. | 1216-1218, 1228-1230 | api/ `inbox_import.rs:642-660` (seul un document retiré revient), `:772-792` (sinon doublon) ; db `imported_supplier_invoices.rs:479-499` (seul un document à traiter se retire) | garder (étapes numérotées ; R3277 et R3280 y renvoient) |
| R3280 | Un QR manqué ne se relit pas de lui-même : redéposez le document (R3402). Un document dont le QR a été lu, ou joint à une facture, n'est jamais relu. | 1238-1249 | api/ `inbox_import.rs:642-782` ; api/ `qr_decode.rs:100-122` | garder (renvoi à R3402 ; sans les résolutions) |

### D4. Créer la facture d'un document

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3281 | La saisie s'ouvre à côté du document et crée un brouillon. | 1222-1224, 1269-1271, 1310-1315 | api `imported_supplier_invoices.rs:184-279` | garder (renvoi à la saisie) |
| R3298 | Sans QR, tout se saisit, coordonnées comprises, et la facture est en CHF. | 1282-1283 | api `imported_supplier_invoices.rs:303-330` | garder |
| R3282 | Avec un QR, le total des lignes égale exactement son montant. | 1276-1281 | db `supplier_invoices.rs:1113` ; ftl:3947 | renvoyer (règle de la facture née d'un document) |
| R3283 | Un QR au montant sous le centime ne donne pas de facture ; saisissez la facture sans document, au montant facturé, au centime, puis joignez-lui le document (l'écran conseille de le retirer de la liste : on ne pourrait plus le joindre). | absente | fe `SupplierInvoiceForm.svelte:1299-1308` ; ftl:3911 ; db `supplier_invoices.rs:533, 1113` | ajouter |
| R3284 | Pour un document avec QR, Kesh propose jusqu'à trois fournisseurs, par le même IBAN puis par un nom proche ; il n'en choisit aucun ; sans QR, il ne propose rien. Ni une proposition ni son absence ne prouvent rien : vérifiez. | 1285-1308 | api `imported_supplier_invoices.rs:391` ; fe `supplier-proposals.ts:30-60` ; ftl:3925-3928 | garder (la phrase « deux sociétés d'un même groupe… » reste : une garde la compte) |
| R3285 | Seul un QR en CHF donne une facture. QR en euros : retirez le document, ou saisissez la facture en CHF sans document, puis joignez-le. | 1381-1384 | api `imported_supplier_invoices.rs:308-317` ; ftl:3948 | garder |
| R3286 | Un QR dont l'IBAN et la référence se contredisent est refusé. | absente | api `imported_supplier_invoices.rs:331-345` ; ftl:3949 | ajouter |
| R3287 | Un document traité entre-temps mène à la facture créée ; une réponse perdue se relit. | 1291-1299, 1315-1320 | ftl:3950-3952, 3964 | garder (deux phrases) |

### D5. Le document d'une facture

| Règle | Contenu | Ligne actuelle | Preuve | Sort |
|---|---|---|---|---|
| R3288 | Tout rôle lit le document ; seuls comptable et administrateur joignent ou détachent. | 1342-1344 | api/ `lib.rs:1069-1156, 1841-1865` | garder |
| R3289 | Une facture a un seul document, quel que soit son statut ; Kesh ne compare pas les montants. | 1346-1355 | db `imported_supplier_invoices.rs:278-330` ; ftl:30 | garder |
| R3290 | Détacher remet le document à traiter ; la facture et ses écritures ne changent pas. | 1357-1364 | db `imported_supplier_invoices.rs:349-385` ; ftl:3798 | garder |
| R3297 | Une facture a déjà ce document : ne créez pas une seconde facture depuis le document détaché. Si la première est fausse, corrigez-la et joignez-lui de nouveau le document ; créez une facture depuis lui seulement si la première est annulée, ou son brouillon supprimé. Kesh refuse un doublon exact, non une saisie modifiée ou confirmée. | 1362-1373 | db `imported_supplier_invoices.rs:349-385` (redevient à traiter) ; db `supplier_invoices.rs:712-752` | garder |
| R3291 | Le document se voit depuis les écritures d'achat et de règlement de la facture ; un règlement annulé ou détaché ne le montre plus. | 1235-1236, 1375-1379 | api `supplier_invoices.rs` (pièces) ; note de 120-7c | renvoyer (`sec:pieces-justificatives`) |
| R3292 | Un document à traiter est signalé à la préparation de la clôture. | 1384-1386 | db `closing_checks.rs:84` | renvoyer (`sec:preparer-cloture`) |
| R3293 | La sauvegarde `.keshbackup` emporte les documents. | 1389-1399 | manuel d'administration | renvoyer (sans variable, version ni numéro d'issue) |

## Relecture de l'ancien texte, paragraphe par paragraphe

Faite le 2026-12-29 sur les 1400 lignes, après la passe 1. Chaque phrase va à une règle, ou figure ci-dessous. Une phrase abandonnée sans motif ici
est un défaut de la fiche.

### Phrases rattachées à une règle pendant cette relecture

| Lignes | Ce qui manquait | Règle |
|---|---|---|
| 26-31 | la liste des taux suit la date ; *Sans TVA* | R3139 |
| 68 | les doublons refusés aussi à une clé d'API | R3116 |
| 202-203 | la convention non lue | R3133 |
| 218-220 | un code d'acquisition n'est jamais choisi d'office | R3135 |
| 222-225 | quand choisir « sans impôt préalable » ou une acquisition | R3140 |
| 242-244, 251-254, 270-272 | dette d'une acquisition ; année non servie ; compte différé unique | R3166, R3167, R3169 |
| 279-281 | HT ou TTC et numéro TVA du fournisseur, sur la fiche | R3296 |
| 285, 294, 296, 300 | libellé des écritures, trou à laisser, changement d'exercice, format | R3168, R3155, R3154, R3157 |
| 315-316 | un brouillon n'entre ni aux rapports, ni aux lots, ni à la réconciliation | R3104 |
| 391-393 | un document joint après coup n'impose rien | R3164 |
| 543-546 | un compte bancaire archivé n'empêche pas l'annulation | R3187 |
| 555-557 | la facture retenue se paie depuis sa fiche | R3258 |
| 654-655 | date du transfert de TVA d'un lot | R3190 |
| 729-733, 750-752 | la fraction de centime ; ne pas annuler le règlement si l'exercice est clôturé | R3212, R3213 |
| 788-798 | trimestre déclaré hors de Kesh | R3299 |
| 840-841 | annuler d'abord un paiement faux | R3209 |
| 900-908 | la facture retenue n'est pas grisée | R3229 |
| 940-960, 985-989 | la copie à ne pas déposer ; le paiement à supprimer à la banque | R3218, R3219 |
| 974-975 | la libération lot par lot | R3247 |
| 1028-1029 | le rejet d'une facture retenue définitivement | R3217 |
| 1039-1058 | qui fait quoi | R3295 |
| 1061-1073 | les cas « Que faire quand » | R3246, R3259, R3214 à R3217, R3189 |
| 1177-1178, 1266-1267 | relancer l'import ; fichier en cours qui revient en doublon | R3265, R3266 |
| 1282-1283, 1302-1307 | document sans QR ; ce qu'une proposition ne prouve pas | R3298, R3284 |
| 1362-1373, 1376-1379, 1382-1384 | seconde facture, écritures qui ne montrent plus le document, QR en euros | R3297, R3291, R3285 |

### Phrases rattachées après la passe 2

| Lignes | Ce qui manquait | Règle |
|---|---|---|
| 115 | saisir la ligne au montant facturé | R3124, R3283 |
| 129 | les plafonds d'une ligne ; le message sans motif | R1872, R3404 |
| 385-386 | les brouillons signalés à la clôture | R3406 |
| 443-454 | l'annulation à une autre date que l'achat | R3205 |
| 553-557 | payer seule une facture d'un lot ; la condition du lot confirmé ou annulé | R3181, R3258 |
| 645-647 | la part non déductible, hors du transfert | R3190 |
| 713-716 | la règle d'affectation retenue | R3405 |
| 895 | le nom de la société ; l'autre onglet | R3228, R3227 |
| 907-908 | une facture manque à la liste | R3221 |
| 1057, 1120-1121 | l'annulation par une clé, sans mise en garde | R3257 |
| 1063-1064 | le lot exécuté en entier | R3400, R3401 |
| 1216-1218, 1228-1230 | l'ordre des gestes pour redéposer | R3402 |
| 1246-1247, 1291 | jamais relu ; rien n'est proposé sans QR | R3280, R3284 |

### Phrases abandonnées, avec leur motif

| Lignes | Phrase | Motif |
|---|---|---|
| 5-8, 38-40, 117, 192-195, 538, 1141, 1206 | introductions et renvois | refaits par le plan du chapitre |
| 17, 163-164, 307-313, 316-317, 831, 1333-1340, 822-826 | place du bouton, couleurs des pastilles, alignement, boutons de page, clavier | visible à l'écran |
| 99-106 | retrait du message du bandeau, réouverture sur quatre décimales, décimales du total | comportement d'affichage sans décision à prendre |
| 126-127 | l'import d'un document n'est jamais refusé pour un taux | sans objet pour le lecteur : l'import ne lit pas de taux |
| 132, 133 | l'approximation près du plafond ; l'ancien brouillon hors plafond | cas rares (R1874, R1876) |
| 159-161 | l'ancienne référence BVR | comprise dans « texte libre de 64 caractères » |
| 292, 295 | annoter les factures numérotées par une ancienne mise à jour ; retour à une ancienne version | historique |
| 345-353 | la comparaison des références, la relecture qui échoue | détail technique ; le message le dit |
| 436-441 | la lecture juridique | ramenée à une phrase (R3198) |
| 533-535, 597-599 | règlements d'anciennes versions | historique |
| 501-502, 515-518 | la portée des mots d'un message ; ce qui efface un avis | visible à l'écran |
| 561-563 | le compte qui a perdu son rôle reste proposé | le refus de R3180 le couvre |
| 735-738, 1090-1102 | anciens lots avec une facture sous le centime | cas rare d'anciennes données |
| 899, 937-938, 973-974 | fichiers et lots d'avant une mise à jour | historique (R3237) |
| 929-931 | requête `HEAD`, téléchargement préparé par le navigateur | technique ; R3240 dit « tout téléchargement » |
| 1125-1127 | le dialogue d'une facture rouverte puis payée depuis sa fiche | cas rare, angle mort de la fiche |
| 1180-1183 | la notification et le cadre orange | visible à l'écran |
| 1196-1201, 1239-1240 | histoire du retour chariot, résolutions de lecture | technique |
| 1254-1262 | les trois messages d'une coupure, la marque du matériel | R3266 donne la marche à suivre commune |
| 1391-1399 | sauvegardes d'anciennes versions, variable du dossier | manuel d'administration |
