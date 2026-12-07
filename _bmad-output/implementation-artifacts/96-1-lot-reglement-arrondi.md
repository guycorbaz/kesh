# Story 96-1-lot-reglement-arrondi : le règlement d'un lot écrit au compte de banque le montant que la banque débite

Status: drafted

*Fiche rédigée le 2026-12-07 (Opus 5.5), workflow `bmad-create-story`, sans développement. Worktree `/home/gcorbaz/devel/kesh-e96`, branche `epic/96-corrections-p2` (partie de `origin/main` à la v0.25.0 ; la story se développera sur `story/96-1-lot-reglement-arrondi`). Fichier d'epic : `_bmad-output/planning-artifacts/epic-96-corrections-p2.md`. Release visée : v0.26.0 (provisoire). Issue : **#1844 (P2, `bug`, milestone v0.26.0)**. Ex-89-2 : la story a été sortie de l'Epic 89 le 2026-12-05 avec ses trois sœurs. Aucune décision de Guy n'est encore prise sur cette fiche : § *Questions au Project Lead*.*

## Story

En tant que Project Lead qui paie ses fournisseurs par un fichier pain.001, je veux que **le règlement d'un lot écrive au compte de la banque exactement le montant que la banque débite** (la somme des `InstdAmt` du fichier), pour que le grand livre de la banque et le relevé disent la même chose, que chaque débit puisse se rapprocher de son écriture, et que l'écart sous le centime, quand il existe, aille à un compte désigné au lieu de rester sans nom dans la banque.

## Vérification préalable : le défaut est-il déjà corrigé ?

Relu au code de `main` (v0.25.0 puis `19a1a43ed`) le 2026-12-07. **Non : le défaut est présent**, tel que l'issue le décrit. `gh issue view 1844 --comments` : OPEN, `bug`, `triage`, `P2`, milestone `v0.26.0`, aucun commentaire. Le développement de la 89-1 (livrée en v0.25.0) a touché `confirm_batch` sans changer ce point : le montant écrit au compte de banque n'a pas bougé.

## Ce qui se lit au code

### 1. Où le montant du fichier est arrondi

- **Une seule fonction**, `kesh_payment::pain001::instructed_amount` (`crates/kesh-payment/src/pain001/mod.rs:131`) : arrondi au centime, le demi-centime **loin de zéro** (`10.005` → `10.01`), un zéro rendu sans signe. Elle est employée par `generate_pain001` (même fichier, l. 164-167 : le `InstdAmt` écrit et le `CtrlSum` en sont la somme) et par `create_batch`.
- `create_batch` (`crates/kesh-db/src/repositories/payment_batches.rs:396-400`) : le **total du lot** (`payment_batches.total_amount`) est la somme des `instructed_amount(a.amount)`. Les **lignes** du lot (`payment_batch_items.amount`, insertion l. 457-464, valeur `acc.amount` l. 464) gardent le montant **brut**, c'est-à-dire `supplier_invoices.total_amount` lu par `validate_invoice_for_batch` (l. 587-597 et l. 709-712).
- `generate_pain001_xml_in` (`payment_batches.rs:1580`) passe `item.amount` (brut) au générateur, qui l'arrondit au moment d'écrire. Depuis la 89-1, le fichier est figé au premier téléchargement (`pain001_xml`) : un re-téléchargement rend **les mêmes octets**, donc les mêmes montants arrondis ; il ne régénère rien.
- Devise du fichier : `const CCY: &str = "CHF"` (`pain001/mod.rs:25`), écrite dans `Ccy` (l. 259).

### 2. Où l'écriture de règlement est construite

- `confirm_batch` (`payment_batches.rs:733`), étape (3) (l. 796-804) : pour chaque ligne non libérée, il appelle `supplier_invoices::pay_in_tx(…, SettlementChoice::BankTransfer { bank_account_id }, payment_date, user_id)`. **Il ne passe aucun montant** : ni `item.amount`, ni son arrondi.
- `pay_in_tx_as` (`crates/kesh-db/src/repositories/supplier_invoices.rs:2513`) lit le montant lui-même, `purchase_payable_line` (l. 2546), qui rend `(compte créanciers, TTC)` = la **ligne de crédit de l'écriture d'achat** (`SELECT jel.account_id, jel.credit …`, l. 2425-2445). Puis (l. 2698-2711) : `D créanciers ttc` / `C contrepartie ttc`, avec la **même** variable `ttc` des deux côtés. L'audit `supplier_invoice.paid` porte aussi `"amount": ttc` (l. 2788).
- Conséquence : la ligne **de banque** de l'écriture vaut le TTC exact de l'achat, à quatre décimales si la facture en porte (`journal_entry_lines.credit`).
- `pay_in_tx_as` est partagé par trois appelants (commentaire l. 2457-2467) : la fiche d'une facture (`pay`), la confirmation d'un lot, et l'acceptation d'une proposition « facture fournisseur » de la réconciliation (`accept_one_supplier_invoice`). Un changement de signature les touche tous.

### 3. Quelles factures sont concernées

- Seule une facture dont le TTC a plus de deux décimales (`TTC ≠ instructed_amount(TTC)`) produit un écart. Un TTC à deux décimales ne change **rien**.
- Les lignes d'une facture fournisseur doivent tomber au centime depuis la v0.17.0 (`purchase_line_total`, `crates/kesh-core/src/accounting/purchase.rs:56-69`, appelé par `purchase_lines_form`, `supplier_invoices.rs:392`, par la saisie et par la complétion d'un document importé) ; la TVA est arrondie **par ligne** (`line_vat_amount`, `kesh-core/src/accounting/vat.rs:40`, sommée par `purchase_invoice_totals`, `purchase.rs:96`). Un TTC neuf est donc toujours au centime. **Seules des factures validées avant la v0.17.0 (ou restaurées d'une sauvegarde qui en porte) ont un TTC sous le centime** : l'issue le dit, le code le confirme (un seul `INSERT INTO supplier_invoices`, l. 945, passe par `purchase_lines_form`).
- Le manuel le sait déjà : `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex` l. 493-514 (§ « Une facture fournisseur au total sous le centime ») et l. 822-833 (§ « Les montants du fichier ») décrivent l'écart comme une limite : « le règlement écrit au compte de la banque le montant exact ; l'écart reste au compte de la banque jusqu'à la correction de la facture ».

### 4. Ce que devient l'écart au rapprochement bancaire

- **Le rattachement d'une écriture à une transaction du relevé exige l'égalité exacte** : « son mouvement `M` sur le compte du grand livre actuel du compte bancaire de `t` **égale** `t.amount`, en décimal exact » (`crates/kesh-db/src/repositories/reconciliation_link.rs`, règle de rattachement à une écriture, condition 3, l. 513-516 ; le rattachement d'un règlement client tolère un écart borné, l. 48 ; **pas celui-ci**).
- Exemple de l'issue : 100.005 + 200.005 → fichier et total du lot 300.02 (100.01 + 200.01) ; règlement au grand livre 300.0100. Le débit du relevé (300.02, ou 100.01 et 200.01 s'il est détaillé) ne peut se rattacher à **aucune** des deux écritures de règlement : elles restent sans rapprochement, et le solde du compte de banque au grand livre diffère du relevé de la somme des écarts.
- **Le sens est systématique** : arrondir loin de zéro, sur des montants positifs, donne `arrondi ≥ TTC` ; la banque débite toujours **au moins** ce que le grand livre porte. L'écart d'un lot est la somme des demi-centimes arrondis vers le haut, d'au plus un demi-centime par facture (`< 0.005` chacun, plus exactement : `0.0049` au plus pour un TTC à quatre décimales).
- Le manuel écrit déjà que l'écart « reste au compte de la banque jusqu'à la correction de la facture » : corriger une facture déjà payée suppose d'annuler le règlement, de la repasser en brouillon et de la revalider, ce qui n'est pas toujours possible (exercice clos, `tex` l. 527-533).

### 5. Devises étrangères

- Les factures fournisseur sont en CHF : la saisie refuse un compte de charge en devise (`refuse_foreign_currency_accounts_in_tx`, `supplier_invoices.rs:~2234`, `ACCOUNT_IN_FOREIGN_CURRENCY`) et le fichier ne porte que du `CHF`.
- `create_batch` ne contrôle **pas** la devise du compte du grand livre de la banque (lecture l. 380-400 : `journal_account_id, archived, closed_on, iban, provider`). Un lot sur un compte bancaire dont le compte du plan est en devise écrirait une ligne de règlement en CHF sans montant en devise ; **je n'ai pas tracé le refus de `journal_entries::create_in_tx` dans ce cas** (la vérification de la 37-3a existe, voir `journal_entries.rs:246-310`, mais n'a pas été lue jusqu'à son terme). La correction ne change pas ce comportement : elle ne s'applique qu'à un montant en CHF. Tâche de test (T1, e) pour le prouver, non pour le modifier.
- Aucun arrondi n'est à faire entre devises : `instructed_amount` est l'arrondi du CHF.

### 6. Factures partiellement réglées

Sans objet : une facture fournisseur est `open` ou `paid`, jamais en règlement partiel (`pay_in_tx_as`, l. 2533 : « seule une facture validée peut être réglée » ; le règlement écrit toujours le TTC entier). Une ligne de lot **libérée** (89-1, M-4) n'est jamais réglée par le lot (`confirm_batch`, l. 796-797 : `released_at.is_none()`) : elle ne produit donc ni écriture ni écart, et le total du lot (qui compte les lignes libérées) n'est plus égal à la somme des règlements ; le fichier d'un lot partiellement libéré n'est de toute façon plus téléchargeable (89-1, `PAYMENT_BATCH_FILE_PARTLY_RELEASED`).

### 7. L'annulation d'un lot (story 89-1, livrée en v0.25.0)

- `cancel_batch` ne concerne que les lots `generated` (aucun règlement n'est encore écrit) : **aucun effet** sur ce défaut.
- Un lot **confirmé** ne s'annule pas ; chaque règlement s'annule **facture par facture** (`POST /supplier-invoices/{id}/settlement/cancel`, `cancel_settlement`), qui **contre-passe l'écriture de règlement entière** (relu : `cancel_settlement_in_tx` lit `settlement_journal_entry_id` ; la contre-passation de toutes les lignes n'a pas été retracée ligne par ligne). Une écriture à trois lignes (remède A ci-dessous) se contre-passe donc sans traitement particulier, **à vérifier par un test** (T1, d).
- La facture reste retenue par sa ligne de lot confirmé jusqu'à une libération par l'Administrateur (89-1, M-10) : ce que fait l'écriture de règlement n'y change rien.

### 8. Le re-téléchargement du fichier

Depuis la v0.25.0, le fichier se fige au premier téléchargement (89-1, M-1) et se rend à l'identique ensuite. Les montants du fichier ne dépendent donc plus de la date du téléchargement. Corollaire pour ce remède : le règlement doit calculer le **même** arrondi que le fichier, par **la même fonction** `instructed_amount` appliquée à `item.amount` (la ligne du lot, immuable tant qu'elle retient sa facture), non par une règle recopiée.

### Écart entre `item.amount` et `ttc`

`item.amount` vient de `supplier_invoices.total_amount` ; le `ttc` de `pay_in_tx_as` vient de la ligne de crédit de l'écriture d'achat. Les deux viennent de `purchase_invoice_totals` (`purchase.rs:96`) et doivent être égaux (la validation écrit l'écriture d'achat avec le même total). Un écart serait une incohérence de données : le remède le **refuse** (T2, e) au lieu d'écrire un grand écart au compte d'arrondi.

## Les remèdes comparés

**A. Écrire au compte de banque le montant débité ; l'écart va au compte d'arrondi désigné (recommandé).** L'écriture de règlement d'une facture sous le centime devient : `D créanciers TTC` ; `D compte de différences d'arrondi (arrondi − TTC)` ; `C banque arrondi`. Pour une facture au centime, **rien ne change** (deux lignes, pas de compte d'arrondi requis).
- Les créanciers se soldent **exactement** (le TTC), donc le lettrage de la pièce est inchangé ; la ligne de banque égale le débit du relevé, donc le rattachement (égalité exacte) devient possible ; l'écart a un nom et un montant dans les livres (au plus 0.005 par facture, toujours une charge puisque l'arrondi va loin de zéro sur des montants positifs).
- Le compte existe déjà : « compte de différences d'arrondi » (`company_invoice_settings.default_rounding_account_id`), lu sous verrou par `company_invoice_settings::rounding_account_for_write` (`company_invoice_settings.rs:810`, refus `ROUNDING_ACCOUNT_NOT_CONFIGURED`, **jamais de repli sur un compte déduit**), déjà employé pour le règlement des factures clientes (`invoice_settlements_write.rs:359`, `:390`) et le règlement groupé (`grouped_settlements.rs:1155`). Il se règle dans Administration → Facturation.
- Coût : `pay_in_tx_as` apprend à écrire une troisième ligne (nouveau paramètre facultatif « montant débité », que seul `confirm_batch` renseigne ; les deux autres appelants ne changent pas de comportement) ; un contexte de refus neuf `RoundingContext::PaymentBatch` (le message actuel de `Payment` dit « ce paiement solde la facture au centime », faux ici) ; un message i18n neuf dans quatre locales ; le manuel. **Modules touchés : `kesh-db` (deux fichiers + `errors.rs`), `kesh-api` (`errors.rs`), `kesh-i18n`, manuel.** Aucune migration.
- Effet de bord à connaître : si **aucun compte d'arrondi** n'est désigné et qu'un lot contient une facture sous le centime, la **confirmation est refusée** (400 `ROUNDING_ACCOUNT_NOT_CONFIGURED`, aucun règlement écrit, transaction atomique, le lot reste `generated`) tant que Guy n'en désigne pas un. C'est une confirmation autrefois acceptée qui devient refusée dans un cas étroit : ⚠️ aux notes de version. Aucun lot ne reste coincé : le compte se désigne, puis la confirmation se refait.

**B. Refuser au lot une facture dont le TTC a plus de deux décimales.** Plus simple (un `failed[]` de plus à `create_batch`, code neuf, aucune écriture changée), mais :
- il ne répare **pas** les lots déjà créés (`generated`, fichier peut-être déjà téléchargé et transmis) : leur confirmation écrirait toujours le TTC exact, ou serait refusée et le lot coincé ;
- il oblige à corriger chaque facture ancienne (annulation du règlement, brouillon, revalidation, réouverture d'un exercice clos par un administrateur), souvent impossible ou disproportionné pour un demi-centime ;
- il laisse la facture sous le centime hors de tout paiement par lot.

**C. Mettre l'écart au compte des créanciers** (D créanciers arrondi) : refusé. La dette ne se solderait pas (un résidu sous le centime sur la facture « payée »), le lettrage « document » ne tiendrait pas, et un trop-versé fournisseur est une créance, pas un écart d'arrondi.

**Recommandation : A.** C'est le plus simple qui tienne **à la fois** les comptes justes (créanciers soldés, banque = relevé, écart nommé), les lots déjà créés (la confirmation corrige ce qu'elle écrit) et les factures anciennes (aucune n'est à corriger). B est écartée sans autre décision de Guy qu'un refus de A.

## Décisions et questions

Rien n'est décidé. Le remède ci-dessous est la **recommandation de l'orchestrateur**, à confirmer.

- **D1 (proposée, à confirmer par Q1)** : remède A.
- **D2 (proposée)** : le montant de banque est `instructed_amount(item.amount)`, **la fonction du fichier**, jamais une règle recopiée ; le TTC des créanciers reste celui de l'écriture d'achat.
- **D3 (proposée)** : écrire l'écart **par facture** (une ligne par écriture de règlement), au débit du compte d'arrondi, au montant `arrondi − TTC` (jamais au crédit : voir § 4). Aucune ligne d'arrondi quand l'écart est nul.
- **D4 (proposée)** : pas de repli sur un autre compte (règle de `rounding_account_for_write`). Pas de compte désigné → refus de la confirmation, avec un message qui dit **où agir** (Administration → Facturation) et qui nomme le lot.
- **D5 (proposée)** : garde contre l'incohérence `item.amount` / TTC : si `|instructed_amount(item.amount) − TTC| ≥ 0.01`, la confirmation échoue (`DbError::Invariant`, 500, transaction annulée) et ne devine rien.

**Questions au Project Lead** (à numéroter dans la réponse) :

1. **Le remède.** Retenez-vous le remède A (le règlement écrit à la banque le montant débité, l'écart sous le centime va au compte de différences d'arrondi), plutôt que le refus d'une facture sous le centime dans un lot ?
2. **Le compte qui reçoit l'écart.** Est-ce le compte de différences d'arrondi déjà désigné dans Administration → Facturation (celui des règlements de factures clientes), ou voulez-vous un compte distinct pour les paiements fournisseurs ? Ma recommandation : le même, pour ne pas créer un second réglage.
3. **Aucun compte désigné.** Si le compte d'arrondi n'est pas désigné, je propose que la confirmation soit **refusée** avec un message qui vous dit de le désigner, et non qu'elle écrive l'écart ailleurs ni qu'elle écrive le TTC exact comme aujourd'hui. Êtes-vous d'accord ?
4. **Ce qui est déjà écrit.** Un règlement de lot **déjà confirmé** sur une facture sous le centime a la banque au TTC exact. Kesh ne le corrige pas (cas rare qui se règle par une écriture, règle du 2026-12-04, au manuel). Avez-vous, dans vos livres, un lot confirmé qui porte une telle facture ? *(Je n'ai rien lu de la production : `~/kesh/` est en lecture seule et l'API de production n'a pas été interrogée.)*
5. **Le texte du refus.** Texte proposé : « Ce lot contient une facture dont le total a plus de deux décimales : la banque débitera le montant arrondi, et la différence d'arrondi s'écrit dans le compte désigné. Aucun compte de différences d'arrondi utilisable n'est désigné : choisissez-en un dans Administration → Facturation, puis confirmez de nouveau le lot. » À arrêter.

## Critères d'acceptation (proposés, sous réserve des réponses)

1. **Facture au centime, inchangé.** Lot de deux factures au centime : confirmation → deux écritures à **deux lignes** (`D créanciers TTC`, `C banque TTC`), aucun compte d'arrondi lu comme requis, même audit `supplier_invoice.paid`. Les écritures sont identiques octet pour octet à celles de la v0.25.0.
2. **Exemple de l'issue.** Deux factures de TTC 100.005 et 200.005, compte d'arrondi désigné : lot de total 300.02 ; confirmation → écriture 1 : `D créanciers 100.0050`, `D arrondi 0.0050`, `C banque 100.0100` ; écriture 2 : `D créanciers 200.0050`, `D arrondi 0.0050`, `C banque 200.0100`. Somme des crédits de banque du lot = `payment_batches.total_amount` = `CtrlSum` du fichier (300.02). Solde du compte des créanciers : zéro pour les deux factures.
3. **Lettrage et statut.** Chaque facture passe `paid`, lettrée `document` (comme aujourd'hui) ; `settlement_journal_entry_id` pointe l'écriture à trois lignes ; l'audit `supplier_invoice.paid` porte le montant débité.
4. **Rapprochement.** Un débit de relevé égal au montant arrondi d'une facture (100.01) est proposé et se rattache à l'écriture de règlement (condition d'égalité exacte de `reconciliation_link.rs`) ; avant la correction, le même scénario n'a aucun candidat (test rouge).
5. **Aucun compte d'arrondi.** Lot avec une facture sous le centime, aucun compte d'arrondi désigné (ou archivé, ou non imputable) : confirmation → 400 `ROUNDING_ACCOUNT_NOT_CONFIGURED` avec le message du contexte « lot » ; **rien d'écrit** (lot `generated`, aucune écriture, aucune facture `paid`, y compris celles qui précèdent la fautive dans le lot) ; le message dit où agir.
6. **Lot sans facture sous le centime, aucun compte désigné.** Confirmation acceptée comme aujourd'hui (le compte d'arrondi n'est exigé que s'il y a un écart).
7. **Lignes libérées.** Une ligne libérée (89-1) n'est pas réglée et n'écrit aucun écart ; les autres suivent AC 1 à 3.
8. **Annulation du règlement.** `settlement/cancel` d'une facture réglée par un lot, écart non nul : l'écriture à trois lignes est contre-passée entièrement ; le solde du compte d'arrondi et celui de la banque reviennent à zéro pour cette facture ; la facture reste retenue par son lot (89-1).
9. **Règlement hors lot inchangé.** Règlement d'une facture sous le centime depuis sa fiche (`pay`) et acceptation de la réconciliation : comportement inchangé (TTC exact, deux lignes) ; test de non-régression des deux autres appelants de `pay_in_tx_as`.
10. **Garde d'incohérence (D5).** Ligne de lot forgée dont `instructed_amount(item.amount)` s'écarte du TTC de 0.01 ou plus : confirmation refusée (500 `Invariant`), rien d'écrit.
11. **Une seule règle d'arrondi.** Un test prouve que la ligne de banque et le `InstdAmt` du fichier viennent de `instructed_amount` (jamais un second arrondi) ; une garde de source rougit si `round_dp` ou un arrondi recopié apparaît dans `confirm_batch`.
12. **Devise.** Lot sur un compte de banque en devise : comportement **inchangé** (refus ou non, tel que la v0.25.0 le fait) ; test de non-régression qui le fige.
13. **Manuel** : § T4. **Notes de version** : § ci-dessous.

## Tâches

*Tests rouges d'abord : chaque correctif est précédé de son test qui échoue sur `main`, commité rouge (CLAUDE.md : un commit par étape).*

- **T0. Reprise.** Rebaser `story/96-1-…` sur l'epic ; contrôler que la 89-1 est bien dans `main` ; signaler la modification de `supplier_invoices.rs` à l'agent du contributeur (Epics 81 à 88) **avant** le développement.
- **T1. Tests rouges** (`crates/kesh-db/tests/payment_batches_repository.rs`, et `crates/kesh-api/tests/` pour le refus HTTP) :
  - a. l'exemple de l'issue (AC 2) : rouge sur `main` (la banque vaut 100.0050) ;
  - b. facture au centime, écritures identiques (AC 1) ;
  - c. aucun compte d'arrondi désigné (AC 5), et un lot sans facture sous le centime (AC 6) ;
  - d. annulation du règlement à trois lignes (AC 8) ;
  - e. garde d'incohérence (AC 10) et compte en devise (AC 12) ;
  - f. rapprochement (AC 4), sur la base de test de `reconciliation_link`.
- **T2. Correctif.**
  - `pay_in_tx_as` : paramètre facultatif « montant débité de banque » ; si présent et différent du TTC, écrire la troisième ligne (D arrondi, `rounding_account_for_write` sous verrou) ; sinon, le comportement d'aujourd'hui ; refus D5 ; l'audit porte le montant débité.
  - `confirm_batch` : passer `instructed_amount(item.amount)` ; ne pas recopier la règle.
  - `RoundingContext::PaymentBatch` (`crates/kesh-db/src/errors.rs`), message i18n dans `crates/kesh-api/src/errors.rs` (la clé de repli, les quatre catalogues, `npm run lint-i18n-ownership` n'est pas concerné : message serveur).
- **T3. Garde de source** (AC 11) et inventaire : tous les sites qui appellent `pay_in_tx`/`pay_in_tx_as` (fiche, lot, réconciliation) relus ; grep du symptôme (`ttc` des deux côtés, « montant exact ») sur tout le dépôt (code, doc-comments, fiches, i18n des quatre locales, manuels).
- **T4. Manuel** (« toute règle visible s'écrit au manuel », décision de Guy du 2026-12-01) : `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, **réécrire** les deux passages qui disent le défaut comme une limite (l. 493-514 et l. 822-833) et lister chaque règle visible :
  - le règlement d'un lot écrit à la banque **le montant du fichier** (l'arrondi du fichier, demi-centime loin de zéro) ;
  - l'écart sous le centime va au **compte de différences d'arrondi désigné** (Administration → Facturation), une ligne par facture, au débit ; il n'y en a pas pour une facture au centime ;
  - **sans compte désigné, la confirmation est refusée** avec le message, et rien n'est écrit ;
  - les créanciers de la facture se soldent exactement, la facture est lettrée comme avant ;
  - le débit du relevé se rattache à l'écriture de règlement (égalité exacte) ;
  - **ce qui n'est pas corrigé** : un règlement de lot déjà confirmé avant cette version garde le TTC exact ; l'écart se corrige par une écriture (cas rare écrit, non codé) ;
  - le règlement d'une facture depuis sa fiche et par la réconciliation est inchangé ;
  - qui peut confirmer un lot, et ce qui est refusé (droits inchangés).
  PDF **aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour la passe de revue ; DE/IT/EN viendront plus tard ; aucun PDF commité dans la branche.
- **T5. Contrat de l'API** : `docs/api-external.md` : `ROUNDING_ACCOUNT_NOT_CONFIGURED` peut maintenant être rendu par la confirmation d'un lot (ajout d'un cas à un code existant) ; relever la ligne.
- **T6. Notes de version** (ci-dessous) ; **pas de CHANGELOG** dans la story.
- **T7. Gates** : gate ciblé entre deux passes (`fmt`, `clippy`, `nextest -E 'binary(payment_batches_repository)'`) ; **gate complet** avant tout push, car le patch touche un repository de `kesh-db` (exception *kesh-db* de CLAUDE.md) ; E2E complet au dernier commit de code ; recette visuelle **non requise** (aucun contrôle visible ne change : un message d'erreur serveur seulement, à capturer si Guy l'exige).
- **T8. Validation** de la fiche (`bmad-create-story validate`, passes à contexte frais, modèles alternés) et revue de code (règle de *Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige la liste des axes exercés.

## Notes de version (pour le CHANGELOG, v0.26.0)

> ⚠️ **Lots de paiement : le règlement écrit au compte de la banque le montant que la banque débite.** Pour une facture fournisseur dont le total a plus de deux décimales (une facture enregistrée avant la version 0.17.0), le règlement d'un lot écrit au compte de la banque le montant arrondi du fichier pain.001, et l'écart sous le centime va au compte de différences d'arrondi désigné dans Administration → Facturation. Le débit du relevé se rattache alors à l'écriture de règlement. **Si aucun compte d'arrondi n'est désigné, la confirmation d'un lot qui porte une telle facture est refusée** (désignez-en un, puis confirmez de nouveau). Les règlements de lots déjà confirmés ne sont pas modifiés ([#1844](https://github.com/guycorbaz/kesh/issues/1844)).

*Aucune migration ; aucun nouveau code d'erreur (cas nouveau d'un code existant, `ROUNDING_ACCOUNT_NOT_CONFIGURED`).*

## Angles morts assumés (cas rares écrits, non codés)

- **Règlements de lots déjà confirmés** avant cette version, sur une facture sous le centime : le grand livre garde le TTC exact ; Kesh ne le corrige pas. S'il en existe, Guy les corrige par une écriture (le défaut a écrit faux : il se corrige dans les livres, CLAUDE.md § *Ce qu'impose la production*). Au manuel, une phrase (T4). Question Q4.
- **Règle d'arrondi du fichier qui changerait après un téléchargement** (le fichier est figé, le règlement recalcule) : les deux emploient `instructed_amount` ; un changement futur de cette fonction exigerait de relire cette fiche. Écrit ici et en commentaire de la fonction.
- **Ligne de lot dont le montant diverge du TTC** : refus D5 (500), pas de correction automatique.
- **Compte de banque du grand livre en devise** : comportement inchangé, non tracé jusqu'au bout (§ 5) ; prouvé seulement par un test de non-régression.
- **Écart de total entre un lot ancien et son fichier** (lot créé avant la 75-1, total enregistré à l'ancienne règle) : le manuel le décrit déjà (l. 825-828) ; non traité ici.
- **Demi-centimes dans le grand livre** : les créanciers et le compte d'arrondi portent des montants à quatre décimales (0.0050), comme l'écriture d'achat de la facture ancienne ; les états les affichent arrondis. Non traité.

## Fichiers touchés (prévus)

Production : `crates/kesh-db/src/repositories/payment_batches.rs` (`confirm_batch`), `crates/kesh-db/src/repositories/supplier_invoices.rs` (`pay_in_tx_as`, `pay_in_tx`), `crates/kesh-db/src/errors.rs` (`RoundingContext`), `crates/kesh-api/src/errors.rs` (message), catalogues i18n des quatre locales (si la clé du message y vit), `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`, `docs/api-external.md`. Lecture seule : `crates/kesh-payment/src/pain001/mod.rs`, `company_invoice_settings.rs`, `reconciliation_link.rs`. Tests : `crates/kesh-db/tests/payment_batches_repository.rs`, un test de `kesh-api`, une garde de source. **Modules de production : `kesh-db`, `kesh-api`, `kesh-i18n`** (trois, sous la borne de cinq de la règle de splitting).

## Questions au Project Lead

Voir § *Décisions et questions* (Q1 à Q5). Aucune n'est bloquante pour la rédaction ; **Q1 et Q3 le sont pour le développement**.

## Change Log

- 2026-12-07 — Fiche rédigée (Opus 5.5), statut `drafted`, sans code. Défaut vérifié présent sur `main` ; remède A recommandé, B et C comparés ; questions Q1 à Q5 au Project Lead. Validation à lancer après réponse de Guy.
