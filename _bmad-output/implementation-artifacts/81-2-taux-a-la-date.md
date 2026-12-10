# Story tva1-2 : Taux contrôlé à la date

Status: split

> **Fiche découpée le 2026-12-03 (statut `split`)** : recyclage de sévérité aux passes P3 et P4 (MEDIUM nés des remédiations, tous côté écrans), découpe serveur / écrans, décision de l'orchestrateur (registre C-2-14). Filles : `81-2a-taux-a-la-date-serveur.md` (accès daté, contrôles serveur, erreur, contrat de l'API) et `81-2b-taux-a-la-date-ecrans.md` (formulaires, store, i18n d'écran, E2E, manuel). Cette fiche reste l'historique de la validation P1 à P4 ; le développement suit les filles.

<!-- Fiche écrite le 2026-12-03 par l'agent de fiche (bmad-create-story, mode non interactif).
     Statut `drafted` jusqu'à la clôture de la boucle de validation ; `ready-for-dev` ensuite. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-2-taux-a-la-date`, partie de
`epic/tva-1-codes` **après la fusion de tva1-1a dans la branche de l'epic** (le développement repart de la branche de
l'epic à ce moment : la fiche est écrite sur `fb291efc2`, sans le code de tva1-1a). **Issue** : #395, fermée par la PR
de l'epic (`closes #395` dans le corps de la PR, jamais dans un commit ; commits en `refs #395`). **Migration** : non.
**Dépend de** : tva1-1a (taux 2018-2023 du jeu suisse, `GET /vat-rates?date=`, filtre par défaut sans taux échu).
**Ne dépend pas** de tva1-1b ni de tva1-3 (fichiers communs : catalogues i18n, `docs/api-external.md`, manuel FR —
un bloc propre par story, union à la fusion). **Bloque** : la publication de tva1-1 (*tva1-1a ne doit pas être publiée
sans tva1-2* : sans elle, la validation d'une facture accepterait 7,7 % en 2026, et les formulaires de documents datés
d'avant 2024 perdraient leur taux de la liste, cf. ci-dessous).

**Modules touchés (signal de splitting)** : seuls les crates Rust et paquets npm comptent (choix C-0-2 de
l'orchestrateur) — `kesh-db` (accès daté, contrôles dans les transactions de validation de facture et de création
d'avoir), `kesh-api` (routes, erreur), `kesh-i18n` (messages, quatre locales), `frontend` : **quatre**, sous la borne
de cinq ; pas de découpe. Hors modules : `docs/api-external.md`, `docs/manual/fr/user-manual.tex`. ⚠️ La story est
toutefois **large en volume** (serveur et cinq formulaires) : une découpe serveur / écrans reste possible à la
validation si une passe relève une non-convergence (signal au rapport de fiche, non appliqué).

**Ce que reprend cette fiche de tva1-1a** (recopié de la fiche `81-1a-codes-tva-serveur.md`, AC-12, et du registre,
C-1-16, C-1-17, Q-1-3) :

1. **C-1-17 — passage des formulaires à `?date=`** : tva1-1a exclut les taux échus de `GET /vat-rates` sans
   paramètre et ajoute `?date=AAAA-MM-JJ` (taux actifs valides à cette date, prédicat de `find_for_category_at_date`).
   Un document daté d'avant le 2024-01-01 ne trouve donc plus son taux dans la liste par défaut, et l'écran de facture
   refuse même un brouillon qui le porte (« taux désactivé », `InvoiceForm.svelte:265-274`, `:710-720`). **Les
   formulaires de facture, d'avoir, de facture fournisseur et l'assistant d'achat demandent les taux à la date du
   document** : c'est l'objet des AC-9 à AC-12. Les articles, sans date, gardent la liste par défaut.
2. **« tva1-1a ne doit pas être publiée sans tva1-2 »** : la validation d'une facture à 7,7 % datée de 2026 reste
   acceptée par `verify_vat_rates_against_db` (`routes/vat.rs:79`, sans date) jusqu'à cette story ; les deux partent
   dans la même release (Notes de version).
3. **C-1-16** : le jeu suisse installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 ; sans lui, le contrôle à la
   date refuserait tout document à 0 % daté de 2018 à 2023. Cette story s'appuie dessus (tests de l'AC-16) ; une
   société **sans le jeu** (installation antérieure qui ne l'a pas installé) verra ses documents de 2018-2023 refusés
   tant qu'elle ne l'installe pas — à dire dans le message (AC-2) et au manuel (AC-15).

## Story

En tant que **comptable d'une société suisse**,
je veux que **Kesh refuse un taux de TVA qui n'est pas en vigueur à la date du document** — une facture de 2026 à
7,7 %, une facture de 2023 à 8,1 % — et que **les listes de taux de mes formulaires me proposent ceux de la date du
document**,
afin que **le taux d'une pièce soit celui que la loi applique à sa date** (#395) : le mécanisme de datation des taux
existe depuis la Story 11-1, le contrôle qui l'utilise n'existait pas.

**Ce que cette story ne fait pas** : aucun contrôle serveur du taux des **factures fournisseur** ni de l'assistant
d'achat (conception § 9.2 : TVA-5.5, #396 a) — leurs **listes** passent à la date (AC-10), leur enregistrement reste
inchangé ; aucun code TVA sur les documents (TVA-5) ; aucune migration ; aucune réécriture des pièces existantes.

## Contexte

**Conception** (§ 1.1, *Les taux*) : `vat_rates` reste la définition datée par catégorie, et
`find_for_category_at_date` devient son **seul accès** (#395). **§ 9.2, ligne TVA-1** : ⚠️ factures, articles, avoirs :
un taux non valide **à la date du document** est refusé (400, auparavant accepté) — correction d'un comportement,
release `b`. **§ 12, ligne 1.2** : `find_for_category_at_date` comme seul accès ; contrôles des factures, articles et
avoirs à la date du document ; `find_active_by_rate` retiré ; closes #395.

**#395** (relevé des issues TVA) : `find_for_category_at_date` (`vat_rates.rs:89`) n'est appelé nulle part en
production ; la validation branchée sur la facturation (`find_active_by_rate`, `vat_rates.rs:65-72`, `WHERE
company_id = ? AND rate = ? AND active = TRUE`) ignore la date. Rien n'empêche une facture datée de 2023 à 8,1 %, ni
une facture de 2025 à 7,7 % si l'administrateur a saisi ce taux historique.

**Lecture de « seul accès »** (choix C-2-1) : jusqu'à TVA-5, un document porte un **taux** (`vat_rate DECIMAL(5,2)`)
et non une catégorie ; le contrôle ne peut donc pas passer par la catégorie. Ce qui devient unique, c'est le
**prédicat daté** — `active = TRUE AND valid_from <= :date AND (valid_to IS NULL OR :date < valid_to)` —, écrit une
seule fois dans `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, par la liste datée de tva1-1a
(`?date=`) et par le contrôle de cette story. Tout accès **non daté** qui sert à choisir ou à contrôler un taux est
retiré.

## Acceptance Criteria

### Accès aux taux (serveur)

**AC-1 — Un prédicat daté, un contrôle.** Dans `crates/kesh-db/src/repositories/vat_rates.rs` :
- le prédicat daté est une **constante** (ou une fonction qui rend le fragment SQL) employée par
  `find_for_category_at_date` (`:89-108`), par la fonction de liste datée que tva1-1a ajoute pour `?date=` (nom lu au
  code à l'étape 0) et par le contrôle ci-dessous ; le filtre par défaut de tva1-1a (« non échu au jour », `valid_to IS
  NULL OR :aujourd_hui < valid_to`) en est la seconde forme, écrite au même endroit ;
- une fonction de contrôle **unique**, générique sur l'exécuteur (pool ou transaction, patron des fonctions
  `…_in_tx` du dépôt), reçoit la société, la **portée** (`ALaDate(date)` pour un document, `NonEchuAu(date)` pour un
  article, AC-6) et la liste des taux ; elle déduplique (`BTreeSet`, scale-invariant comme aujourd'hui, `vat.rs:71-77`),
  émet **une** requête `SELECT DISTINCT rate … WHERE company_id = ? AND <prédicat> AND rate IN (…)` et rend les taux
  **refusés** (vide = accepté), dans l'ordre croissant ; liste vide en entrée → acceptée sans requête ;
- `find_active_by_rate` (`:63-79`) est **retirée**, ses tests (`crates/kesh-db/tests/vat_rates_repository.rs:102-165`)
  réécrits sur la fonction de contrôle (cas : taux connu à la date, veille du `valid_from` refusée, jour du `valid_from`
  admis, jour du `valid_to` refusé — borne exclusive —, taux désactivé refusé à toute date, autre société refusée,
  `8.1` / `8.10` / `8.100` équivalents) ;
- `list_active_for_company` (`:49-60`) : remplacée par la liste datée de tva1-1a si celle-ci ne l'a pas déjà fait ;
  aucune autre fonction **non datée** du dépôt ne sert à choisir ou contrôler un taux (inventaire de l'AC-17).

**AC-2 — Le refus : `400 VAT_RATE_NOT_VALID_AT_DATE`.** Une variante neuve de `DbError` (par exemple
`VatRatesNotValidAtDate { date, rates, basis }`) porte le refus ; `crates/kesh-api/src/errors.rs` la rend en
**`400`**, code **`VAT_RATE_NOT_VALID_AT_DATE`**, `details` = `{ "date": "AAAA-MM-JJ", "rates": ["7.70"], "basis":
"documentDate" | "invoiceDate" | "today" }` (les taux en chaîne à deux décimales, comme la réponse de `/vat-rates`) et
un `message` traduit (catalogues serveur `crates/kesh-i18n/locales/*/messages.ftl`, fonction `t_args` avec littéral
de repli écrit en entier pour la garde G9, patron `designated_account_wrong_type_response`, `errors.rs:2600-2640`) :
- `documentDate` (`error-vat-rate-not-valid-at-date`) : « Taux de TVA hors vigueur au { $date } : { $rates } %.
  Choisissez un taux valide à cette date ; pour une date de 2018 à 2023, l'administrateur installe le jeu suisse
  (Paramètres → Codes TVA) ; sinon (dont une date d'avant 2018, que le jeu ne couvre pas) il saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne
  chevauche pas. » (phrase **sans accord en nombre** : `{ $rates }` porte un ou plusieurs taux, et aucun sélecteur de
  pluriel n'est employé, précédent `designated_account_wrong_type_response` ; date au format suisse `JJ.MM.AAAA`,
  `kesh_i18n::formatting::format_date`) ;
- `invoiceDate` (avoir, clé **propre** `error-vat-rate-not-valid-at-invoice-date`, validation P2, M-1) : « L'avoir
  reprend les taux de la facture du { $date } : { $rates } % n'y est pas en vigueur, ou a été désactivé depuis. Pour
  une date de 2018 à 2023, l'administrateur installe le jeu suisse (Paramètres → Codes TVA) ; un taux désactivé ne se
  réactive que par l'API (`PUT /api/v1/vat-rates/{id}`, `active: true`), l'écran ne le proposant pas. » — la phrase
  dit les deux causes et les deux remèdes qui existent ; aucun ne passe par une modification de la facture validée ;
- `today` (article, clé `error-vat-rate-not-valid-today`) : « Taux de TVA échu : { $rates } %. Un article ne peut porter qu'un taux valide aujourd'hui ou
  plus tard ; choisissez un taux en vigueur. »
Ce code remplace **tout** refus de taux de ces routes, y compris celui d'un taux inconnu de la société, rendu jusqu'ici
en `400 VALIDATION_ERROR` « Taux TVA non autorisé pour cette entreprise. » (`VAT_REJECTED_MSG`, `vat.rs:50`, retirée).
⚠️ Changement de contrat (AC-14). Le refus survient **avant toute écriture** : ni brouillon, ni numéro, ni écriture
comptable, ni version, ni audit.

**AC-3 — Retrait des accès non datés de `kesh-api`.** `crates/kesh-api/src/routes/vat.rs` : `validate_vat_rate`
(`:52-66`, aucun appelant), `verify_vat_rates_against_db` (`:68-110`, SQL non daté écrit hors du dépôt) et
`VAT_REJECTED_MSG` sont retirés ; les appelants (`invoices.rs:791`, `:894`, `products.rs:388`, `:416`) passent à la
fonction de l'AC-1 ; le doc-comment de tête du module (`:1-15`) est réécrit (il décrit le patron *shape-check sync /
VAT-check async*, qui reste, et `find_active_by_rate`, qui part). Les tests directs de
`crates/kesh-api/tests/vat_rates_e2e.rs:306-390` et le commentaire de `idor_multi_tenant_e2e.rs:208` suivent ; les
commentaires qui nomment `verify_vat_rates_against_db` dans `routes/invoices.rs` (`:599`, `:641`, `:2045`, `:2092`) et
`routes/products.rs` (`:537`) sont réécrits (le grep de T5 les attrape). Les tests de `list_active_for_company`
(`vat_rates_repository.rs:49-85`, `:178-264`, `:299` ; `vat_rates_e2e.rs:636`, `:666`) suivent le sort de cette
fonction (AC-1) : repris sur la liste datée de tva1-1a si elle la remplace.

### Documents contrôlés

**AC-4 — Facture : création et modification du brouillon.** `create_invoice` (`invoices.rs:779`) et `update_invoice`
(`:879`) contrôlent les taux des **seules lignes chiffrées** (`taux_des_lignes_chiffrees`, `:640-655`, inchangé : un
commentaire ne porte pas de taux appliqué) **à la date reçue** `req.date` (déjà bornée par `borner`, `:784`), portée
`ALaDate`, `basis = "documentDate"`. Un `PUT` qui change la date d'un brouillon est jugé à la **nouvelle** date. Les
devises étrangères (Epic 37) suivent la même règle.

**AC-5 — Facture : validation.** `invoices::validate_invoice` (`crates/kesh-db/src/repositories/invoices.rs:2197`)
contrôle, **dans sa transaction**, après le verrou de la facture et le contrôle du statut `draft`, et **avant** toute
consommation de numéro ou écriture — **juste avant** la re-validation au posting des comptes de produit (« (2 ter) »,
`:2346`), donc après le verrou partagé des comptes désignés (`(2 bis', suite)`, `:2333-2344`) —, les taux des lignes chiffrées à
`invoice.date` (choix C-2-4). Refus → `DbError` de l'AC-2, `basis = "documentDate"`, rien d'écrit (transaction
annulée : séquence de numéros, écriture, statut et version inchangés). C'est ce qui refuse un **brouillon existant**
saisi avant la mise à jour à un taux hors date (Question produit Q-2-2) et un taux désactivé entre l'enregistrement et
la validation. Le contrôle PDF du handler (`validate_invoice_handler`, `:976-993`) reste avant ; l'ordre des refus est
donc (validation P2, L-4) : capacité du PDF, puis, dans la transaction, statut, projet `(1 bis)`, réglages `(2)`, pièce
à zéro et montant minimum `(2 bis)`, compte d'arrondi, **taux**, comptes de produit `(2 ter)`, exercice et suivants. Le
doc-comment de `validate_invoice` (liste des `DbError`, `:2170-2196`) gagne la variante neuve, à sa place dans cet
ordre, et le bloc *Ordre des locks* (`:2102-2136`) gagne l'étape « taux, lu SANS verrou » à côté de `(1 bis)` et de la
phrase « L'étape (2 ter) ne prend aucun verrou » (validation P4, L-8 ; de même le bloc de `create_credit_note`,
`credit_notes.rs:345-357`, AC-7). La collecte des taux des **lignes chiffrées** côté dépôt (`line_type.is_priced()`,
validation et avoir) est **une** fonction de `kesh-db` (par exemple dans `vat_rates.rs`, à côté de la fonction de
contrôle), non deux filtres recopiés ; `taux_des_lignes_chiffrees` de la route, sur `NewInvoiceLine`, reste le
troisième site, d'un autre type (DRY, validation P4, L-8). La lecture de `vat_rates` est **sans verrou** (lecture simple dans la transaction, comme le projet
`(1 bis)`) : aucun verrou neuf, donc aucune inversion d'ordre ; une désactivation de taux commitée entre la lecture et
le commit de la validation peut passer (fenêtre de la milliseconde, même dette acceptée que le projet archivé, 19-4) —
dit au Change Log du développement, sans issue tant que rien ne la rend observable.

**AC-6 — Articles.** `create_product` (`products.rs:380`) et `update_product` (`:408`) contrôlent le taux de l'article
par la portée **`NonEchuAu(aujourd'hui)`**, aujourd'hui étant le jour de Zurich (`state.horloge.aujourd_hui()`) :
actif, et `valid_to` absente ou postérieure à aujourd'hui — **le même prédicat que la liste par défaut de tva1-1a**,
donc ce que l'écran des articles propose est exactement ce que le serveur accepte ; un taux **futur** (entrée en
vigueur annoncée) est admis (choix C-2-3). `basis = "today"`. Le contrôle s'applique à **chaque** modification, comme
aujourd'hui (un article à un taux échu ne s'enregistre plus, même pour un changement de nom, tant que son taux n'est pas
remplacé ; choix C-2-7). La lecture et la liste des articles ne changent pas ; un article à un taux échu ajouté à une
facture y apporte son taux, que la facture juge à sa date (AC-4).

**AC-7 — Avoirs.** `credit_notes::create_credit_note` (`crates/kesh-db/src/repositories/credit_notes.rs:366`)
contrôle, **dans sa transaction**, après le verrou et les contrôles de la facture d'origine et avant la numérotation,
les taux des lignes chiffrées recopiées de la facture **à la date de la facture créditée** (`invoice.date`), portée
`ALaDate`, `basis = "invoiceDate"` (choix C-2-2) : un avoir réduit la contre-prestation d'une prestation passée, au
taux de cette prestation (conception § 1.6 : les diminutions de contre-prestation sont codées *avec le code de la
vente* ; ⚠️ l'art. 41 LTVA, que `droit-tva.md` § 7.2 résume, fixe la **période** où l'ajustement se déclare, non son taux :
il ne fonde pas ce choix) — un avoir daté de 2024 sur une facture de 2023 à 7,7 % est **accepté**.

**Ce qui est implémenté en attendant la décision du mainteneur (Q-2-1)** (validation P2, M-1) — la proposition de la
conception, « un taux non valide à la date du document est refusé » (§ 9.2, § 12), lue avec le § 0.2 (« le taux en
découle à la date de l'**opération** ») et le § 1.6 (l'avoir se code avec le code de la **vente**) : le document dont
la date juge le taux d'un avoir est la **facture créditée**, et le prédicat est le prédicat daté de l'AC-1, `active`
compris. L'avoir est donc **refusé** (`400 VAT_RATE_NOT_VALID_AT_DATE`, `basis = "invoiceDate"`, `date` = date de la
facture, message propre de l'AC-2) dans **deux** cas, tous deux énumérés et testés (AC-16) :
1. un taux de la facture n'était pas valide à la date de la facture — facture **validée avant cette story** (7,70 en
   2026, 8,10 en 2023), ou taux 2018-2023 absents de la société ;
2. un taux de la facture a été **désactivé après sa validation** — ce cas vaut aussi pour les factures validées
   **après** cette story : l'écran *Taux de TVA* propose *Désactiver* (« restera dans l'historique ») et n'offre pas
   de réactivation (manuel, `user-manual.tex:1735`), et le jeu suisse ne réinstalle pas un taux dont la clé `(company_id,
   rate, valid_from)` existe déjà (tva1-1a, AC-7 : « signalé, jamais modifié ») ; le seul remède est la réactivation par
   l'API, que le message nomme (AC-2) et que le manuel dit (AC-15).
Rien n'est écrit sur un refus (séquence d'avoirs, écriture, statut de la facture inchangés). L'abandon de
créance (`POST /invoices/{id}/write-off`, TVA ventilée par taux de la facture, `write_off_vat_shares`,
`invoice_settlements_write.rs:675`) **n'est pas contrôlé** (hors du
§ 9.2) : l'incohérence — l'abandon d'une facture accepté là où son avoir est refusé — est versée à Q-2-1, non
corrigée ici.

**AC-8 — Factures fournisseur et assistant d'achat : inchangés côté serveur.** Aucun contrôle de taux n'est ajouté à
`routes/supplier_invoices.rs` (bornes 0-100, `:412-416` du dépôt, inchangées), à `imported_supplier_invoices.rs` ni aux
écritures ; un test de non-régression le constate (une facture fournisseur à 7,7 % datée de 2026 s'enregistre et se
valide), et le doc-comment du test renvoie à TVA-5.5 (#396 a).

### Écrans

**AC-9 — API cliente et cache des taux par date.** `frontend/src/lib/features/vat-rates/vat-rates.api.ts` :
`listVatRates(history = false, date?: string)` accepte une date (`?date=AAAA-MM-JJ`) en second argument (signature positionnelle conservée : `settings/vat-rates/+page.svelte:87` appelle `listVatRates(true)`, choix C-2-12) ; `getVatRates(date?: string)` ; `vat-rates.store.svelte.ts` met en cache
**par clé** (`'default'` ou la date), avec le même patron *inflight + génération* (une promesse en vol par clé ; un
`resetVatRatesCache()` neutralise toutes les clés). `getVatRates()` sans argument garde son sens (liste par défaut). Le
cache par date est **borné** (32 clés, la plus anciennement lue évincée) : une date change à chaque frappe valide, et la
liste d'une date est de quelques lignes mais l'état d'une session longue ne doit pas croître sans fin.
⚠️ **Invalidation après une mutation** (validation P2, M-4) : le store n'est vidé aujourd'hui qu'au logout
(`auth.svelte.ts:240`, `:270`) ; or le remède que dit le refus (installer le jeu suisse, saisir un taux daté) n'a d'effet
dans les formulaires que si leurs listes se rechargent. `resetVatRatesCache()` est donc appelé après **chaque
tentative** de création, modification ou désactivation de `settings/vat-rates/+page.svelte` (`createVatRate`,
`updateVatRate`, `deactivateVatRate`, bascule comprise), **quelle qu'en soit l'issue** (dans un `finally`) — validation
P4, M-1 : la bascule (`submitChange`, `:187-218`) enchaîne un `PUT` qui clôt l'ancien taux puis un `POST` ; si le
second échoue, ou si l'issue est inconnue (`isUnknownOutcome`, `:214`), l'état des taux **a changé** alors que l'action
a échoué, et un vidage réservé au succès laisserait dans les formulaires l'ancien taux, clos, jusqu'à la reconnexion ;
vider sur un échec ne coûte qu'un rechargement — et après l'installation du jeu suisse de l'écran des codes
(tva1-1b : l'appel s'ajoute à son action d'installation si tva1-1b est fusionnée au T0, sinon il est écrit au registre
pour l'union à la fusion, C-2-11). Vitest : une mutation réussie vide le cache, **une bascule dont le `POST` échoue
après le `PUT` le vide aussi**. Une mutation faite hors de cet écran (clé d'API, autre navigateur) n'invalide pas le
cache d'une session ouverte : le refus serveur reste l'arbitre (limite admise, dite ici).

**AC-10 — Formulaire de facture.** `frontend/src/lib/components/invoices/InvoiceForm.svelte` (`:71-95`, `:255-270`,
`:700-720`) charge les taux **à la date de la facture** et les recharge quand la date change et devient une date
valide (pas pendant la frappe d'une date incomplète) ; un chargement plus ancien qui revient après un plus récent est
ignoré (compteur de séquence, patron `reloadSeq` de `routes/(app)/bank-accounts/+page.svelte:311-325`). « Date valide » (validation P3, L-6) = `AAAA-MM-JJ` d'une date réelle dans la plage que le serveur accepte (années 1000 à 9999, `dates_recues::date_opt`) : une autre ne lance aucun chargement (le serveur la refuserait en `400`). Le test est **`estDateStockable`** (`frontend/src/lib/shared/utils/date-filtre.ts:19`, qui dit exactement cette règle), employé par les trois formulaires datés (AC-10, AC-11) — aucune copie locale (validation P4, L-4 : `JournalEntryForm.svelte:247`, `premier-exercice.ts:25` et `manual-statement.ts:102` en portent déjà trois variantes). **Pendant un rechargement**, la liste précédente reste affichée et jugée (ni liste vide, ni `<select>` désactivé) : le serveur reste l'arbitre à l'enregistrement. ⚠️ **Liste
vide à une date valide** (validation P2, M-7) : aujourd'hui `vatOptions` vide veut dire « en chargement ou en échec »
(`<select>` désactivé, `inactiveRates` vide, `validateClient` sans contrôle de taux, `:262-272`, `:710`) ; à une date où
la société n'a **aucun** taux valide (société sans le jeu suisse et facture de 2023 — le cas même que la story
documente —, ou date d'avant 2018), la ligne afficherait un `<select>` vide qui cache son taux. Le formulaire distingue
donc trois états (chargement, échec, liste chargée **éventuellement vide**) : une liste chargée vide garde et marque le
taux de chaque ligne chiffrée comme ci-dessous, et `validateClient` refuse par le message de ligne. Une ligne chiffrée dont le taux n'est pas dans la liste de la date
**garde son taux** (jamais changé en silence, leçon de #882, C-v0172b-27) : le `<select>` le propose suivi de « (non
valide au JJ.MM.AAAA) », qui remplace « (désactivé) », et `validateClient` refuse l'enregistrement par
« Ligne { $line } : le taux de TVA { $rate } % n'est pas en vigueur au { $date }. Choisissez un taux valide à cette
date. » La date du suffixe et du refus est celle de la **liste affichée** (celle qu'on a chargée), non celle du champ :
pendant un rechargement, la liste précédente est jugée à sa propre date (validation P4, L-5). Seules les lignes
`_vatPlaceholder` (créées avant le premier chargement) sont repointées, comme aujourd'hui, sur 8,10 s'il est dans la
liste, sinon sur son premier taux (`InvoiceForm.svelte:111-121`). ⚠️ Le drapeau se pose aujourd'hui sur
`vatOptions.length === 0` (`:150`, `:500`) : avec les trois états, il se pose sur « **aucune liste encore chargée** »
(chargement initial ou échec), **non** sur une liste chargée vide — sans quoi une ligne ajoutée à une date sans taux
serait repointée en silence au changement de date suivant (validation P4, L-3). Un refus serveur `VAT_RATE_NOT_VALID_AT_DATE` (création, modification, validation sur la
page de la facture `invoices/[id]/+page.svelte`) s'affiche par son `message` ; sur la page de la facture, le refus de la **validation** est ajouté à la liste des codes
qui ferment le dialogue (`invoices/[id]/+page.svelte:517-522`, à côté de `DESIGNATED_ACCOUNT_WRONG_TYPE` et
`NUMBER_FORMAT_UNRENDERABLE`) : rejouer la validation rend le même refus tant que le brouillon n'est pas corrigé, et la
page de modification est l'endroit où le corriger.

**AC-11 — Factures fournisseur et assistant d'achat (C-1-17).** ⚠️ **Qui charge, et quand** (validation P1, M-3) :
`SupplierInvoiceForm.svelte` possède la date (`fInvoiceDate`, `:274`) et ses deux pages parentes
(`supplier-invoices/new/+page.svelte:116`, `[id]/edit/+page.svelte:84`) possèdent la liste (`vatRates`, passée en prop,
`:129`) : une liste chargée par la page ne peut pas suivre une date que la page ne voit pas. Choix (registre C-2-9) : **la
page charge la liste de la date initiale, par `getVatRates(date)` du store et non plus par `listVatRates()` en direct** (validation P3, L-5 : la liste passe ainsi par le cache vidé après une mutation des taux, AC-9, et l'effet de montage du formulaire la trouve en cache ; C-2-12) (aujourd'hui, `todayLocal()`, pour une facture neuve, **pièce importée comprise** — validation P4, L-2 : une pièce
importée ne porte aucune date, `ImportedSupplierInvoice` n'en a pas, et le formulaire part de la date du jour, marquée
« à vérifier », `SupplierInvoiceForm.svelte:218-233` ; la date de la facture pour une modification — validation P4,
L-1 : `[id]/edit/+page.svelte:80-86` lit aujourd'hui la facture **et** les taux dans le même `Promise.all`, la date
n'est donc pas connue au moment du chargement des taux ; le taux se charge **après** la facture, par une promesse
enchaînée dans ce `Promise.all`, `getSupplierInvoice(id).then((inv) => getVatRates(inv.invoiceDate))`, les autres
lectures restant parallèles) **et la prop devient la liste initiale** ; **le formulaire
la tient ensuite dans un état local**, qu'il recharge par `getVatRates(date)` (store, AC-9) quand `fInvoiceDate` change et
devient une date valide (même règle qu'à l'AC-10 : jamais pendant la frappe, compteur de séquence contre les réponses
périmées). `formLineFromResponse(l, vatRates)` (`supplier-invoice-form.ts:289-296`) reçoit la liste de la date
initiale : un taux de ligne absent de la liste est gardé tel quel (comportement existant, `:296`). L'effet de
rechargement du formulaire s'exécute **aussi au montage**, sur sa propre date initiale (servie par le cache) : une page
qui aurait chargé la liste d'une autre date ne laisse pas de décalage (validation P2, L-7). Un rechargement qui
**échoue** garde la liste courante (validation P4, L-9). Les taux des lignes absents de la liste restent proposés, étiquetés « (non valide au
…) », **sans refus côté écran** (le serveur n'en a pas, AC-8) ; ⚠️ **`extraRates` (`:267-270`) devient dérivé**
(validation P2, M-2) : il est calculé **une fois**, depuis `start.lines` et la prop `vatRates` ; après un rechargement
à une autre date, une ligne dont le taux était dans la liste initiale mais n'est plus dans la nouvelle (8,10 quand la
date passe en 2023), ou une ligne saisie depuis, afficherait un `<select>` **vide** — le défaut même que `extraRates`
corrigeait (revue P1 E-7). Il se dérive donc (`$derived`) des lignes **courantes** et de la liste **courante**.
`VatPurchaseAssistant.svelte` charge les taux **à la date de
l'écriture** : la prop est **`entryDate`** (`:41` en est le commentaire de la prop, `entryDate?: string` ; **non** `date`),
que `JournalEntryForm.svelte:977-984` lui passe ; son chargement paresseux (`ensureRates`, `:70-79`, drapeau
`ratesLoaded` qui interdit tout second chargement) est **refait** : la liste se recharge si `entryDate` change et devient
une date valide, et `ratesLoaded` se ré-arme avec la date. Sans `entryDate` (écriture sans date saisie), la liste par défaut.
⚠️ **Le taux choisi dans l'assistant** (validation P2, M-3) : `ratePercent` (`:65`) survit au rechargement ; s'il
n'est plus dans la nouvelle liste, `selectedRate` (`:100`) vaut `null`, le déclencheur affiche « Choisir un taux »
(`:339-343`) alors que `canInsert` (`:189-201`) ne teste que `ratePercent !== null` — l'assistant insérerait un taux
**que l'écran ne montre plus**. Le taux choisi est donc gardé **et montré** : le déclencheur et la liste le portent,
suivi de « (non valide au …) » (même clé que les autres formulaires, AC-13) ; il n'est jamais changé ni vidé en
silence ; l'insertion reste permise (aucune garde serveur, AC-8).
⚠️ **Liste vide à la date** (validation P3, M-1) : `noRates` (`VatPurchaseAssistant.svelte:89`) vaut aujourd'hui « aucun taux configuré » ; il entre dans `canInsert` (`:191`) et dans le message (`:266`, `vat-purchase-no-rates` : « voir Paramètres → Taux de TVA »). À une date où la société n'a aucun taux valide (écriture de 2023, société sans le jeu suisse), ce message serait faux (des taux existent, hors de cette date) et, un taux déjà choisi étant gardé et montré, l'insertion promise ci-dessus serait bloquée. ⚠️ **Échec de chargement** (validation P4, M-2) : aujourd'hui `ensureRates` rabat l'échec sur une liste vide (`catch { rates = [] }` puis `ratesLoaded = true`, `:76-79`) ; repris tel quel, un échec réseau **avec** une `entryDate` valide deviendrait une « liste chargée vide » et afficherait la phrase datée ci-dessous — qui dit au comptable qu'aucun taux n'est en vigueur et lui fait installer le jeu suisse, ce qui est faux. L'assistant tient donc un état d'**échec** distinct (drapeau propre, non `rates.length === 0`) : un échec, avec ou sans date, garde le comportement d'aujourd'hui (`vat-purchase-no-rates`) ; seule une liste **datée** reçue vide affiche la phrase datée. `noRates` ne s'applique donc qu'à la liste par défaut vide (**sans `entryDate`**) et à l'échec de chargement (avec ou sans date) ; `canInsert` n'en dépend plus (`ratePercent !== null` suffit : sans liste ni taux choisi, rien ne s'insère) ; avec une `entryDate` valide, une liste chargée vide affiche une phrase propre, clé **`common-vat-rates-none-at-date`** (espace `common-` : une clé `vat-purchase-…` neuve exigerait une entrée de `KNOWN_VIOLATIONS` du lint, C-2-10) : « Aucun taux de TVA en vigueur au { $date }. Pour une date de 2018 à 2023, l'administrateur installe le jeu suisse (Paramètres → Codes TVA) ; sinon il saisit le taux daté (Paramètres → Taux de TVA). » (date au format suisse, reçue formatée).
Le parcours d'import (`supplier-invoices/import/+page.svelte`) ne charge aucun taux (relevé : aucune occurrence) ; il mène
à la page `new`, qui applique la règle ci-dessus.

**AC-12 — Articles et avoirs à l'écran.** `products/+page.svelte` (`:60`) garde la liste par défaut (non échue,
AC-6) et affiche le refus serveur par son `message` ; ⚠️ **un article dont le taux est échu n'est plus remplacé en
silence** (validation P1, M-4) : à l'ouverture en modification, `:317-319` repointe aujourd'hui tout taux absent de la
liste sur `vatOptions[0]` — pour un article au taux échu, le comptable enregistrerait, en changeant un nom, **un autre
taux que celui de l'article**, sans l'avoir vu (la fuite même de #882, ici sur les articles, rendue courante par
l'exclusion des taux échus de tva1-1a). L'écran **garde le taux de l'article** dans le `<select>`, suivi de « (hors
vigueur) » (clé neuve `product-vat-rate-expired-option`, AC-13 ; ni « échu » ni « désactivé » seuls : un taux absent
de la liste par défaut peut être échu **ou** désactivé, et l'écran ne sait pas lequel — validation P2, L-2), et refuse
l'enregistrement tant qu'il n'est pas remplacé (`validate` client : « Le taux de TVA { $rate } % n'est plus en vigueur.
Choisissez un taux en vigueur. », clé `product-vat-rate-expired-error`) ; l'ouverture en *création* garde `vatOptions[0]` ; la création d'avoir (`invoices/[id]/+page.svelte:117-125`,
`creditNoteError`) affiche le refus `VAT_RATE_NOT_VALID_AT_DATE` par son `message` (aucune liste de taux : l'avoir
recopie les lignes).

### Textes, documentation, tests

**AC-13 — Messages, quatre locales.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc propre à la story) : les trois messages
serveur de l'AC-2 (`error-vat-rate-not-valid-at-date`, `error-vat-rate-not-valid-at-invoice-date`,
`error-vat-rate-not-valid-today`), le refus de ligne de l'AC-10 (`invoice-line-vat-rate-not-valid-at-date-error`), le
suffixe d'option **commun** aux trois formulaires datés (`common-vat-rate-option-not-valid-at-date`, AC-10, AC-11), la phrase de l'assistant sans taux à la date
(`common-vat-rates-none-at-date`, AC-11, validation P3, M-1), et
les deux textes de l'article de l'AC-12 (`product-vat-rate-expired-option`, `product-vat-rate-expired-error`).
⚠️ **Espace de noms du suffixe** (validation P2, L-1) : `frontend/scripts/lint-i18n-ownership.js` n'admet, dans un fichier de
`src/lib/features/<f>/`, que les clés de `<f>` ou d'un espace global (`common`, `error`, …) ; une clé `vat-rate-…`
employée par `features/supplier-invoices/SupplierInvoiceForm.svelte` et `features/journal-entries/VatPurchaseAssistant.svelte`
rougirait le lint. Le suffixe est donc **une** clé `common-` (DRY, choix C-2-10), employée aussi par `InvoiceForm`
(`lib/components/`, hors du lint). `invoice-line-vat-rate-disabled-error` (`fr-CH:3144` et ses trois traductions) et
`invoice-line-vat-rate-disabled-option` (« (désactivé) », `InvoiceForm.svelte:1191`) sont retirées si plus rien ne les
emploie (un taux désactivé n'est valide à aucune date) ; `inactiveRates` (`:262-272`) est repris sur la même règle.
Les clés orphelines `product-error-vat-invalid` et `invoice-error-vat-invalid` (`fr-CH:620`, `:729` et leurs
traductions ; aucun emploi dans `frontend/src` ni `crates/*/src`, et la seconde écrit en dur « Valeurs acceptées :
0.00%, 2.60%, 3.80%, 8.10% », faux dès qu'un taux se juge à la date) sont **retirées** des quatre catalogues
(validation P2, L-5). Graphie : le taux suivi de « % » selon l'usage de chaque catalogue (les clés voisines écrivent
`{ $rate }%`, sans espace ; la fiche écrit « { $rates } % » par commodité, le catalogue tranche, une seule graphie par
locale) ; taux et date reçus en argument, déjà formatés. `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1376`, 4114 à `fb291efc2`) **recompté** depuis la source.

**AC-14 — Contrat de l'API.** `docs/api-external.md` : ⚠️ factures (`POST`/`PUT /invoices`, validation), avoirs
(`POST /credit-notes`) et articles (`POST`/`PUT /products`) — un taux non valide à la date du document (de la facture
créditée pour un avoir, un taux désactivé depuis la validation compris ; non échu au jour pour un article) est
refusé en `400 VAT_RATE_NOT_VALID_AT_DATE`, détails
`date`, `rates`, `basis`, là où un taux actif à une autre date était accepté et où un taux inconnu rendait `400
VALIDATION_ERROR` ; ligne du code au tableau du § 10 (titre `:1645`, lignes du tableau `:1666-1669`) ; la ligne *Taux de TVA* (`:241`) renvoie à `?date=` de
tva1-1a. Même texte, ⚠️ en tête, aux Notes de version.

**AC-15 — Manuel utilisateur FR.** `docs/manual/fr/user-manual.tex` : le passage des lignes de facture (`:1735`,
« Une ligne dont le taux de TVA a été désactivé… ») dit la règle à la date (liste des taux de la date de la facture,
taux hors date gardé et marqué, refus à l'enregistrement et à la validation, brouillons anciens) ; le *Catalogue
produits* (`:1690`) dit qu'un article porte un taux non échu ; *Avoirs et notes de crédit* (`:2218`) dit que l'avoir
garde les taux de la facture, jugés à sa date, et qu'il est refusé si l'un d'eux n'y était pas en vigueur ou a été
**désactivé** depuis — avec le remède (réactivation par l'API, l'écran ne la proposant pas) ; la phrase existante
« L'écran *Taux de TVA* ne propose pas de réactiver un taux désactivé » (`:1735`) gagne la conséquence : désactiver un
taux employé par des factures validées empêche leurs avoirs (validation P2, M-1) ; une phrase pour les sociétés sans
les taux de 2018 à 2023 (installer le jeu suisse ; avant 2018, aucun taux n'est fourni : l'administrateur saisit des taux datés) ; une **limite** : une prestation effectuée avant un changement de taux
et facturée après se voit refuser l'ancien taux (Question produit Q-2-3, validation P2, M-6). Seul le `.tex` change (PDF à la release). Les gardes des manuels (`crates/kesh-api/tests/textes_coherents.rs`)
restent vertes.

**AC-16 — Tests.**
- **`kesh-db`** (AC-1, AC-5, AC-7) : fonction de contrôle (cas de l'AC-1) ; validation d'un brouillon hors date
  refusée sans rien écrire (séquence de numéros, `journal_entries`, statut, version relus) ; avoir daté de 2024 sur
  facture de 2023 à 7,7 % accepté ; avoir sur facture dont le taux n'est pas valide à sa date refusé sans rien écrire ;
  avoir sur facture **validée à un taux valide puis désactivé** refusé (`basis "invoiceDate"`), puis accepté après la
  réactivation du taux (`update_for_company`, `active = true`) — les deux cas de l'AC-7.
  Les taux 2018-2023 s'obtiennent par l'installation du jeu (`vat_codes::install_swiss_set_in_tx`, tva1-1a) ou par un
  `INSERT` de test : la fixture `seed_accounting_company` ne les porte pas (C-1-18).
- **`kesh-api`** (tests d'intégration, fichier neuf `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`, patron
  `vat_rates_e2e.rs`) : facture datée 2023-06-30 à 7,70 acceptée, à 8,10 refusée ; datée 2026 à 7,70 refusée (code,
  `details`, message) ; `PUT` qui déplace la date d'un brouillon jugé à la nouvelle ; facture faite de commentaires
  non contrôlée ; validation d'un brouillon inséré hors date refusée ; article 8,10 accepté, 7,70 refusé (`basis
  "today"`), taux futur accepté, mise à jour d'un article à taux échu refusée ; avoir (cas de l'AC-7) ; facture
  fournisseur à 7,70 en 2026 acceptée (AC-8) ; multi-société : un taux d'une autre société n'est valide pour personne.
  Horloge injectée (`KESH_TEST_INSTANT` / horloge de test) pour « aujourd'hui ».
- **Vitest** : store par date (deux dates, deux appels ; même date, un appel ; reset en vol) ; ⚠️ le store est un
  cache **de module** : les tests de pages qui gardent le vrai store et ne moquent que `vat-rates.api`
  (`new-page.test.ts:61`, `edit-page.test.ts:68`, `import-page.test.ts:45`) appellent `resetVatRatesCache()` en
  `beforeEach`, et `SupplierInvoiceForm.test.ts`, qui ne passe aujourd'hui que la prop `vatRates` (`:134`), moque le
  store, que le formulaire appelle désormais au montage (validation P4, L-9) ; cache vidé après une
  mutation des taux, réussie ou non, bascule à moitié faite comprise (AC-9, validation P4, M-1) ; `InvoiceForm` (rechargement à la date, taux hors date gardé
  et marqué, refus nommant la ligne, réponse périmée ignorée, **liste vide à la date** : taux de ligne gardé et marqué,
  enregistrement refusé) ; `SupplierInvoiceForm` / pages (liste initiale à la date de la page, rechargement au
  changement de `fInvoiceDate` et au montage, réponse périmée ignorée, **ligne à 8,10 gardée et marquée quand la date
  passe en 2023** — `extraRates` dérivé) et `VatPurchaseAssistant` (appel avec `?date=` de `entryDate`, rechargement
  au changement de date, **liste vide à la date** (phrase `common-vat-rates-none-at-date`, non « aucun taux configuré » ; insertion permise avec un taux choisi gardé), **échec de chargement avec une date** (`vat-purchase-no-rates`, jamais la phrase datée — validation P4, M-2), **taux choisi absent de la nouvelle liste montré et marqué**, jamais un déclencheur
  « Choisir un taux » avec une insertion permise) ; page des articles (taux hors vigueur gardé, marqué « (hors
  vigueur) », enregistrement refusé, création sur `vatOptions[0]`) ; garde frontend de l'AC-17 ; cache borné (AC-9).
  **Tests existants à reprendre** (validation P2, M-5) : le bloc #882 d'`InvoiceForm.test.ts` (`:741-850`, il attend
  « 7.70% (désactivé) » et le message `invoice-line-vat-rate-disabled-error`, `:755`) passe à la règle à la date ;
  les mocks sans argument (`InvoiceForm.test.ts:46`, `products-page.test.ts:61-63`, `VatPurchaseAssistant.fx.test.ts:18`,
  `new-page.test.ts:61`, `edit-page.test.ts:68`) vérifient désormais l'argument de date là où il est attendu.
- **E2E** : spec neuve `frontend/tests/e2e/vat-rate-at-date.spec.ts` (jeu suisse installé par l'API d'abord) —
  facture datée 2023 : 7,70 proposé, brouillon enregistré ; date passée en 2026 : ligne marquée « non valide au… »,
  enregistrement refusé, message ; taux changé, enregistrement et validation acceptés. Specs existantes rejouées :
  `invoices`, `invoice-edit-guard`, `invoice-comment-lines`, `credit-notes`, `products`, `product-revenue-account`,
  `supplier-invoices`, `supplier-invoice-draft-cycle`, `vat-purchase-assistant`, `vat-rates`, `vat-rates-form`,
  **`fiscal-years`** (validation P2, M-5 : `fiscal-years.spec.ts:289` crée par l'API un brouillon daté du **1900-01-01**
  à 8,10 pour éprouver le refus « pas d'exercice » à la validation ; la création est désormais refusée par le taux, et
  aucun taux n'est valide en 1900, jeu suisse compris. Le scénario se reprend à une date où 8,10 est valide **hors** de
  l'exercice seedé « Exercice CI » 2020-2030 et de tout exercice qu'une autre spec crée, par exemple `2099-01-15`
(relu au T0 : à `fb291efc2`, l'exercice le plus lointain qu'une spec crée est 2031, `fiscal-years.spec.ts:72-73`, dans
le même fichier ; les autres specs créent des exercices de l'année du jour ou de la précédente — validation P4, L-7), sans quoi il ne prouve plus le refus d'exercice).
  ⚠️ L'installation du jeu suisse par la spec neuve est **persistante** dans la base E2E partagée (validation P2, L-6) :
  elle est idempotente (tva1-1a, AC-8), et la spec le dit en tête ; une spec de tva1-1b qui supposerait une société
  sans jeu installé dépendrait de l'ordre — signalé au registre (C-2-11) pour l'union.
- **Captures** (recette visuelle, thème clair, hors dépôt sous `kesh-gate-logs/epic-tva/tva1/tva12/`) : ligne de
  facture marquée « (non valide au …) », refus à l'enregistrement, refus d'un article, refus d'un avoir.

**AC-17 — Inventaire des sites non résolus.** Une garde (test de `kesh-api` ou de `kesh-db`, lecture des sources)
établit que **aucune lecture SQL de `vat_rates`** n'existe dans `crates/*/src` hors de `repositories/vat_rates.rs`, sauf
une liste close **justifiée** — **vide à `fb291efc2`** (validation P3, M-2) : le seul site hors `vat_rates.rs` est `routes/vat.rs:96`, retiré par l'AC-3 ; `test_fixtures.rs:971` (`SELECT COUNT(*) FROM vat_rates`) est dans `mod tests` (`:732-733`), que la garde coupe, et n'est donc **pas** un site : l'y inscrire ferait rougir la garde (« entrée sans cible »). Le motif est **large** (règle P7 :
chercher large) : `vat_rates` précédé de `FROM`, `JOIN` ou `UPDATE`/`DELETE` (écrits sur une ligne ou séparés d'une
continuation `\` + retour à la ligne : le texte est **normalisé** — continuations et espaces blancs repliés — avant la
recherche). ⚠️ **Exclusions, à écrire dans la garde même** (validation P2, L-3) : la lecture de
`tests/dates_recues_garde.rs` ne fait que **couper au premier `#[cfg(test)]\nmod `** (`:345`) ; elle ne retire aucun
commentaire. La garde coupe de même le module de test, **et** retire elle-même les commentaires (`//`, `///`, `//!`,
`/* … */`) avant de chercher, sans quoi un doc-comment qui cite une requête la ferait rougir, ou, pire, une liste
close s'allongerait d'un faux site. Elle porte ses **sondes** (patron `sonde_*` de `dates_recues_garde.rs:602-657`) :
un site synthétique `FROM vat_rates` sur une ligne, puis coupé par une continuation, est relevé ; le même site en
commentaire ne l'est pas ; une entrée de liste close sans cible rougit. Sans sonde, la garde peut passer à vide. ⚠️ **La
liste close se recalcule à T0, après la fusion de tva1-1a** : l'installation du jeu suisse et le CRUD des codes
(`vat_codes.rs`, tva1-1a) peuvent lire `vat_rates` hors du dépôt `vat_rates.rs` ; chaque site neuf est soit déplacé
dans `vat_rates.rs`, soit inscrit à la liste avec son motif — jamais toléré par un motif assoupli. Côté **frontend**,
un test Vitest (lecture des sources) tient la liste close des fichiers qui appellent `listVatRates(` / `getVatRates(`
(à `fb291efc2` : `InvoiceForm`, `products/+page`, `VatPurchaseAssistant`, les deux pages de facture fournisseur,
`settings/vat-rates/+page`, et le store `vat-rates.store.svelte.ts:38`, qui appelle déjà `listVatRates()` — validation
P4, L-10 ; l'AC-11 y ajoute `SupplierInvoiceForm`, qui appelle désormais `getVatRates(date)` ; les fichiers de test
`*.test.ts` sont hors de la liste) : un fichier neuf rougit ; et, dans les fichiers des **documents datés** (`InvoiceForm`,
`SupplierInvoiceForm`, les deux pages de facture fournisseur, `VatPurchaseAssistant`), **chaque** appel porte un
argument de date — un `getVatRates()` / `listVatRates()` sans argument y rougit (l'assistant sans `entryDate` passe
une valeur absente, `getVatRates(dateValide ?? undefined)`, non un appel vide), faute de quoi un formulaire listé
pourrait revenir à la liste non datée sans que la liste de fichiers le voie (validation P2, L-3) ; et que `find_active_by_rate`, `verify_vat_rates_against_db`, `validate_vat_rate` n'apparaissent plus
dans `crates/` (validation P3, M-3 : **hors du fichier de la garde**, qui les écrit en toutes lettres — elle s'exclut par son chemin, ou compose les noms par concaténation — et sa sonde prouve que le même nom dans un autre fichier est relevé ; sans cela la garde rougit sur elle-même ou passe à vide). Dans `vat_rates.rs`, les fonctions de lecture non datées restantes sont listées au doc-comment du
module avec leur motif : `list_all_by_company` (vue historique, export, sauvegarde), `find_by_id_for_company` et
`has_overlap_in_category` (CRUD admin). La garde rougit sur un site neuf.

**AC-18 — #395.** La PR de l'epic porte `closes #395` ; le commentaire de clôture dit la limite : les factures
fournisseur et l'assistant d'achat ne sont pas encore contrôlés côté serveur (TVA-5.5, #396 a) ; leurs listes sont
datées.

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [ ] **T0 — Étape 0** : partir de `epic/tva-1-codes` après la fusion de tva1-1a ; relire au code chaque ligne citée
  (elles valent à `fb291efc2`, sans tva1-1a) et le nom de la liste datée de tva1-1a ; écart déclaré au Change Log, ligne
  lue citée. Recensement des tests qui rougiront, temps 1 et 2 (Pièges, *Recensement exécutable*) ; le temps 3 se
  joue à la fin de T4.
- [ ] **T1 — Dépôt** (AC-1, AC-17) : tests de la fonction de contrôle et réécriture de
  `vat_rates_repository.rs:102-165` (rouges), puis prédicat unique, fonction de contrôle, retrait de
  `find_active_by_rate`, garde d'inventaire.
- [ ] **T2 — Erreur** (AC-2, AC-13 serveur) : test de la réponse (code, `details`, message en fr-CH et repli) d'abord,
  puis variante `DbError`, rendu dans `errors.rs`, clés serveur ×4.
- [ ] **T3 — Factures** (AC-4, AC-5) : tests d'intégration (rouges), puis routes et contrôle dans
  `validate_invoice`.
- [ ] **T4 — Articles et avoirs** (AC-6, AC-7, AC-8) : tests (rouges), puis routes et contrôle dans
  `create_credit_note` ; non-régression fournisseur.
- [ ] **T5 — Retrait de `kesh-api`** (AC-3) : `vat.rs` nettoyé, tests directs et commentaires suivis ; `grep -rn
  "find_active_by_rate\|verify_vat_rates_against_db\|validate_vat_rate\|VAT_REJECTED_MSG" crates/ frontend/ docs/` vide
  (hors historique daté des fiches, hors `docs/known-failures.md` et `docs/change_request.md`, archivés et jamais mis à jour — le premier porte `validate_vat_rate` à la ligne 62, validation P3, M-3 — et hors le fichier de la garde de l'AC-17).
- [ ] **T6 — Écrans** (AC-9 à AC-12, AC-13 écran) : Vitest (rouges), puis API cliente et store, `InvoiceForm`,
  formulaires fournisseur, assistant, affichage des refus ; clés ×4, `sitesTotal` recompté.
- [ ] **T7 — Documentation** (AC-14, AC-15, AC-18) : `docs/api-external.md`, manuel FR ; `cargo nextest run -E
  'binary(textes_coherents)'`.
- [ ] **T8 — E2E et captures** (AC-16) : spec neuve, specs existantes adaptées, captures.
- [ ] **T9 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-db`), gate frontend
  (`front.sh`), E2E partiel des specs de l'AC-16 ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

**Appelants des accès aux taux** (`grep -rn "find_active_by_rate\|verify_vat_rates_against_db\|find_for_category_at_date\|list_active_for_company\|validate_vat_rate" crates/ --include=*.rs`) :

| Site | Ce qu'il fait | Devient |
|---|---|---|
| `kesh-db/src/repositories/vat_rates.rs:49` `list_active_for_company` | actifs, sans date | liste datée / par défaut de tva1-1a |
| `vat_rates.rs:65` `find_active_by_rate` | actif par valeur, sans date | **retirée** (AC-1) |
| `vat_rates.rs:89` `find_for_category_at_date` | daté, appelé en tests seulement | prédicat partagé (AC-1) |
| `kesh-api/src/routes/vat.rs:59` `validate_vat_rate` | aucun appelant | **retirée** |
| `vat.rs:79-110` `verify_vat_rates_against_db` | SQL non daté écrit dans la route | **retirée** (AC-3) |
| `vat.rs:177` `list_vat_rates` | `GET /vat-rates` | tva1-1a (`?date=`, filtre par défaut) |
| `routes/invoices.rs:791` (création), `:894` (modification) | contrôle non daté | AC-4 |
| `routes/products.rs:388` (création), `:416` (modification) | contrôle non daté | AC-6 |
| `repositories/invoices.rs:2197` `validate_invoice` | **aucun** contrôle de taux | AC-5 |
| `repositories/credit_notes.rs:366` `create_credit_note` | **aucun** contrôle de taux (lignes recopiées) | AC-7 |
| `routes/supplier_invoices.rs`, `imported_supplier_invoices.rs` | bornes 0-100 seulement | inchangés (AC-8, TVA-5.5) |
| tests : `kesh-db/tests/vat_rates_repository.rs:49-520`, `kesh-api/tests/vat_rates_e2e.rs:306-390`, `:636`, `:666`, `idor_multi_tenant_e2e.rs:208` | | suivis (AC-1, AC-3) |

Lectures SQL de `vat_rates` hors du dépôt, hors commentaires et hors modules de test : `vat.rs:96` seul (retirée) ; `test_fixtures.rs:971` est un compte dans `mod tests` (`:732`), hors du champ de la garde de l'AC-17 (validation P3, M-2). Les
`INSERT` de `test_fixtures.rs:203`, `:357` et `post_restore.rs:1650` sont des écritures, hors de la garde de l'AC-17.

**Autres écrivains de documents** (`grep -rn "invoices::create(\|invoices::validate_invoice(\|credit_notes::create_credit_note(" crates`) :
`kesh-seed/src/pieges.rs:569-590` (fixture MCP : facture à 0 % datée du jour, validée — passe le contrôle de l'AC-5
puisque `exempt` 0.00 est valide dès 2024) ; `kesh-db/src/backup.rs:2528` (test, facture datée 2026-04-14, brouillon).

**Écrans qui chargent `/vat-rates`** (`grep -rln "listVatRates\|getVatRates" frontend/src`) : `InvoiceForm.svelte:47,83`
(store), `products/+page.svelte:60` (store), `VatPurchaseAssistant.svelte:75` (store), `supplier-invoices/new/+page.svelte:116`
et `[id]/edit/+page.svelte:84` (API directe, passées en prop à `SupplierInvoiceForm.svelte:129`), `settings/vat-rates/+page.svelte:87`
(`history=true`, inchangé). Le store (`vat-rates.store.svelte.ts`) est vidé au logout et à l'effacement de session seulement
(`auth.svelte.ts:240`, `:270` ; `:17` en est l'import) — jamais après une mutation des taux (AC-9).

**E2E concernés** : `vat-rates.spec.ts`, `vat-rates-form.spec.ts`, `invoices.spec.ts`, `invoice-*.spec.ts`,
`credit-notes.spec.ts`, `products.spec.ts`, `product-revenue-account.spec.ts`, `supplier-invoice*.spec.ts`,
`vat-purchase-assistant.spec.ts`. Specs portant des dates d'avant 2024 (`grep -lE "20(1[0-9]|2[0-3])-[01][0-9]-"`) :
`date-filtre-frappe`, `error-messages`, `fx-entries`, `stripe-import`, `wise-import`, `fiscal-years`, `paypal-import`
— à relire : celles qui créent des factures ou des articles à ces dates rougiront sans les taux 2018-2023.

### Pièges

- **Tests à dates anciennes** : la fixture `seed_accounting_company` n'a que les taux de 2024 (C-1-18). Tout test
  existant qui crée, modifie ou valide une facture (ou crée un avoir) **datée d'avant 2024** rougira. Onze fichiers de
  `crates/*/tests` et `crates/*/src` portent une date `from_ymd_opt` de 2010 à 2023 et parlent de facture, d'avoir ou
  d'article (`grep -rlE "from_ymd_opt\(20(1[0-9]|2[0-3])" crates/*/tests crates/*/src | xargs grep -l "invoice\|credit_note\|product"`
  — relevé **partiel**, la méthode complète est le recensement ci-dessous) :
  les inventorier à T0 ; corriger par une date de 2024 ou plus quand la date n'est pas l'objet du test, par
  l'installation des taux 2018-2023 sinon — **pour une date de 2018 à 2023 seulement** : avant le 2018-01-01, aucun
  taux n'est valide, jeu suisse compris, et seule une autre date répare le test (validation P2, M-5). Jamais en
  affaiblissant le contrôle.
- **Recensement exécutable des tests qui rougiront** (validation P2, M-5 ; le motif ci-dessus ne voit que
  `from_ymd_opt(2010…2023`, ni les dates en chaîne d'un corps JSON ou d'un SQL, ni celles d'avant 2010 —
  `fiscal-years.spec.ts:289` crée une facture au **1900-01-01** —, ni les tests d'écran). Trois temps, au T0 puis au
  T4 :
  1. **Statique, large** (avant tout code) — Rust :
     `grep -rlE "from_ymd_opt\((1[0-9]{3}|20(0[0-9]|1[0-9]|2[0-3]))|\"(1[0-9]{3}|20(0[0-9]|1[0-9]|2[0-3]))-[01][0-9]-[0-3][0-9]\"|'(1[0-9]{3}|20(0[0-9]|1[0-9]|2[0-3]))-[01][0-9]-[0-3][0-9]'" crates/*/tests crates/*/src | xargs grep -lE "validate_invoice|create_credit_note|/api/v1/(invoices|credit-notes|products)|invoices::create"`
     (25 fichiers à `fb291efc2`, dont une majorité de faux positifs — exercices `2020-01-01 → 2030-12-31` —, triés à la
     main : seule compte la **date d'un document contrôlé**), puis le croisement taux × date du piège suivant ;
     E2E : la même expression sur `frontend/tests/e2e/*.ts` croisée avec `invoices|credit-notes|products` (trois
     fichiers à `fb291efc2` : `audit-log`, `date-filtre-frappe`, `fiscal-years` — seul le dernier crée une facture
     datée) ;
     Vitest : `grep -rln "getVatRates\|listVatRates\|désactivé)" frontend/src --include=*.test.ts` (le bloc #882
     d'`InvoiceForm.test.ts` et les mocks sans argument, AC-16). Le résultat trié va au Change Log, fichier par fichier.
  2. **Ligne de base** : au T0, avant la première ligne de code, la nextest complète de la branche (place indiquée
     au prompt de développement) donne la liste des tests rouges **hors story**.
  3. **Dynamique, exhaustif** : au T4 (contrôles des factures, articles et avoirs en place, aucun test existant encore
     corrigé), une nextest complète ; les tests rouges dont la sortie porte `VAT_RATE_NOT_VALID_AT_DATE` ou
     `VatRatesNotValidAtDate`, hors ligne de base, **sont** l'inventaire — le grep n'en est qu'une estimation. Tout
     test rouge de ce relevé absent du relevé statique est écrit au Change Log (il dit ce que le grep a manqué). Même
     geste pour Vitest (`front.sh`) au T6 et pour l'E2E partiel au T8.
- **Tests existants à un taux hors de la fixture, daté d'aujourd'hui** (validation P1, M-1) : le piège ne tient pas
  qu'aux dates anciennes ; il tient à la **paire taux × date** contre les taux de 2024 de la fixture (8,10, 3,80, 2,60,
  0,00). Quatre sites créent puis **valident au dépôt** (`invoices::validate_invoice`, sans passer par la route) une
  facture **datée de 2026 à 7,70** — taux échu depuis 2024 — et rougiront à l'AC-5 : `pdf_avant_apres_e2e.rs:253-262`
  (pièce A, multi-taux 7,70 et 2,60, `:269-272`, puis avoir `:289`), `company_address_e2e.rs:214-232`,
  `invoice_pdf_e2e.rs:189-217` et `:276-285`. Le premier est un test de **non-régression de PDF** (avant/après) : y
  changer le taux change le contenu comparé, la correction est de reprendre les deux pièces à 8,10 et de **relire** ce
  que le test compare, non de fixer le taux par un `INSERT` de test qui rendrait 7,70 valide en 2026. Inventaire à
  T0, au-delà des dates : `grep -rnE "dec!\(7\.70\)|vat_rate: dec!\((19|20|5)" crates/*/tests` croisé avec les appelants de
  `validate_invoice` / `create_credit_note` (une quarantaine de fichiers, `grep -rlE "validate_invoice|create_credit_note"
  crates/*/tests crates/*/src`) ; les tests qui ne valident pas (fixtures `INSERT INTO invoice_lines`, `qrbill`) ne sont
  pas touchés.
- **Le contrôle dans la transaction** (AC-5, AC-7) se fait avec l'exécuteur de la transaction (`&mut *tx`), pas avec
  le pool : sous REPEATABLE READ, une lecture hors transaction ne voit pas le même état.
- **Ne jamais changer un taux de ligne en silence** (#882) : ni au changement de date, ni au rechargement.
- **Le message dit la date du jugement** : pour un avoir, la date de la **facture**, non celle de l'avoir.
- **Ordre des refus de la validation** : le contrôle de capacité du PDF reste avant la transaction ; un test fixe
  l'ordre relatif PDF / taux.
- **`Decimal` scale-invariant** : `8.1`, `8.10`, `8.100` sont un seul taux (MariaDB `DECIMAL(5,2)` et
  `BTreeSet<Decimal>`) ; les taux refusés s'écrivent à deux décimales dans `details`.
- **Chemins de création** (validation P1, relevé fait) : factures et avoirs ne naissent que des routes
  `POST /invoices`, `PUT /invoices/{id}`, la validation et `POST /credit-notes` (API externe comprise : mêmes routes) et
  de la fixture `kesh-seed/pieges.rs` ; le serveur MCP n'écrit aucune pièce ; aucune facture récurrente ni duplication
  n'existe (`grep -rniE "recurr|duplicat" crates/*/src/routes/invoices.rs` vide) ; l'import de pièces ne crée que des
  factures fournisseur (AC-8). Un chemin neuf devrait passer par la fonction de contrôle de l'AC-1.
- **Fichiers communs** avec tva1-1a (`vat_rates.rs`, `routes/vat.rs`) : la story part après sa fusion ; avec tva1-3
  (catalogues, manuel, `docs/api-external.md`) : bloc propre, union à la fusion ; `sitesTotal` recompté.

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, entrées **C-2-1 à C-2-13** :
prédicat daté unique et lecture de « seul accès » (C-2-1) ; avoir à la date de la facture créditée (C-2-2) ; article
« non échu au jour de Zurich » (C-2-3) ; contrôle de la validation et de l'avoir dans la transaction (C-2-4) ; code
d'erreur unique (C-2-5) ; cache des taux par date et taux de ligne jamais changé (C-2-6) ; article contrôlé à chaque
modification (C-2-7) ; aucune garde serveur côté fournisseur (C-2-8) ; la page charge la liste initiale, le formulaire
fournisseur la recharge au changement de date (C-2-9) ; suffixe « (non valide au …) » en clé `common-` unique
(C-2-10) ; cache des taux vidé après toute mutation des taux et l'installation du jeu suisse (C-2-11) ; signature des accès clients aux taux et pages fournisseur par le store (C-2-12) ;
assistant d'achat sans taux à la date (C-2-13).

### Cohérence avec tva1-3

tva1-3 règle l'assujettissement et la méthode par année ; cette story n'en lit rien : un taux se juge à la date, quel
que soit le réglage (une société non assujettie peut facturer à 0 % ; le refus d'un taux non nul hors assujettissement
n'appartient pas à TVA-1). Aucun fichier de code commun hors catalogues et manuel.

### Project Structure Notes

Fichiers neufs : `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`, `frontend/tests/e2e/vat-rate-at-date.spec.ts`, la
garde de l'AC-17 (fichier de test neuf ou ajout à un test de garde existant). Modifiés : ceux de la table ci-dessus,
`crates/kesh-db/src/errors.rs`, `crates/kesh-api/src/errors.rs`, catalogues ×4, `vat-rates.api.ts`,
`vat-rates.store.svelte.ts`, `InvoiceForm.svelte`, `SupplierInvoiceForm.svelte` et ses deux pages,
`VatPurchaseAssistant.svelte`, `products/+page.svelte`, `invoices/[id]/+page.svelte`,
`settings/vat-rates/+page.svelte` (vidage du cache, AC-9), les tests Vitest et la spec `fiscal-years.spec.ts` repris
(AC-16), `docs/api-external.md`, `docs/manual/fr/user-manual.tex`.

### References

- Conception finale de la TVA opposable (hors dépôt) : § 1.1 *Les taux*, § 1.6, § 9.2 (ligne TVA-1), § 12 (ligne 1.2).
- Issue #395 (relevé des issues TVA, hors dépôt) ; #396 a (TVA-5.5) ; #882 (taux de ligne jamais changé en silence).
- Fiche `81-1a-codes-tva-serveur.md` (AC-7, AC-12) et registre (C-1-16, C-1-17, C-1-18, Q-1-3).
- `CLAUDE.md` : *Review Iteration Rule* (inventaire des sites non résolus), *Test Locally First*, recette visuelle.

## Notes de version

- ⚠️ **API — taux de TVA contrôlé à la date** : la création et la modification d'une facture, sa validation, la
  création d'un avoir et l'enregistrement d'un article refusent un taux de TVA qui n'est pas en vigueur à la date du
  document (à la date de la facture créditée pour un avoir ; aujourd'hui ou plus tard pour un article) :
  `400 VAT_RATE_NOT_VALID_AT_DATE`, détails `date`, `rates`, `basis`. Un taux actif à une autre date était accepté ;
  un taux inconnu rendait `400 VALIDATION_ERROR`, il rend désormais ce code (#395).
- **Brouillons anciens** : un brouillon de facture enregistré avant la mise à jour à un taux hors de sa date se rouvre
  avec ce taux marqué « non valide au … » et ne se valide qu'une fois le taux corrigé.
- **Listes de taux datées** : les formulaires de facture, de facture fournisseur et l'assistant TVA achat proposent
  les taux en vigueur à la date du document ; une facture de 2023 propose 7,7 %. Une société qui n'a pas les taux
  d'avant 2024 les obtient, pour 2018 à 2023, en installant le jeu suisse (*Paramètres → Codes TVA*) ; avant 2018, elle
  saisit des taux datés (*Paramètres → Taux de TVA*).
- **Avoirs** : un avoir reprend les taux de la facture et les juge à la date de la facture ; il est refusé si l'un
  d'eux n'y était pas en vigueur ou a été **désactivé** depuis. Désactiver un taux employé par des factures validées
  empêche donc leurs avoirs ; la réactivation ne se fait que par l'API (`PUT /api/v1/vat-rates/{id}`, `active: true`).
- Limite : les factures fournisseur ne sont pas encore contrôlées côté serveur (à venir avec les documents codés).
- Limite : le taux se juge à la **date de la facture** ; une prestation effectuée avant un changement de taux et
  facturée après ne peut pas porter l'ancien taux (Q-2-3).

## Questions produit

Reportées au registre ; le développement suit la proposition en attendant.

- **Q-2-1** — Avoir : la conception dit « à la date du document » ; la fiche juge les taux à la date de la **facture
  créditée** (conception § 1.6 : l'avoir se code avec le code de la vente, donc au taux de la vente ; l'art. 41 LTVA ne
  fixe que la période, `droit-tva.md` § 7.2) et **refuse** l'avoir d'une facture dont un taux n'est pas valide à sa
  propre date. *Proposition suivie* : date de la facture, refus. ⚠️ **Le remède annoncé est étroit** (validation P1,
  M-2) : « l'administrateur saisit le taux daté » se heurte à l'invariant de non-chevauchement par catégorie
  (`has_overlap_in_category`) quand la catégorie du taux courant couvre déjà la date (un 7,70 daté de 2025 dans la
  catégorie `normal` chevauche le 8,10 ouvert) ; il faut une autre catégorie, ce qui laisse une facture à un taux hors
  loi sans issue propre, et la dévalidation n'est permise qu'à certaines conditions. **Recommandation de la passe
  P1** : accepter l'avoir sans contrôle de taux (il copie les lignes d'une facture déjà validée et annule exactement
  ce qui a été comptabilisé), avec une trace à l'audit — au mainteneur de trancher ; la fiche garde la proposition de la
  conception tant qu'il ne l'a pas fait, et le message de refus nomme le remède réel (installer le jeu suisse pour une date
  de 2018 à 2023 ; sinon saisir le taux daté sous une autre catégorie que celle qui couvre la date).
  **Précisé à la validation P2 (M-1)** — *ce qui est implémenté en attendant* est écrit à l'AC-7 : la proposition de
  la conception (« refusé si non valide à la date du document »), le document étant la facture créditée (§ 0.2 : le
  taux à la date de l'**opération** ; § 1.6), prédicat daté **`active` compris**, refus dans les deux cas énumérés,
  message propre (`error-vat-rate-not-valid-at-invoice-date`) qui nomme les deux remèdes existants. Trois faits
  s'ajoutent au dossier du mainteneur : (a) le refus frappe aussi une facture **validée régulièrement** dont un taux a
  été **désactivé** ensuite — l'écran propose la désactivation (« restera dans l'historique »), pas la réactivation, et
  le jeu suisse ne réinstalle pas une clé `(company_id, rate, valid_from)` existante ; seule l'API la rétablit ;
  (b) l'abandon de créance de la même facture (`POST /invoices/{id}/write-off`, TVA ventilée par ses taux) n'est pas
  contrôlé : l'avoir refusé et l'abandon accepté coexistent ; (c) si le mainteneur retient la recommandation de la
  P1, l'AC-7 se réduit à aucun contrôle (et une trace d'audit), la clé `error-vat-rate-not-valid-at-invoice-date` et
  la valeur `invoiceDate` de `basis` disparaissent — réversible avant publication.
- **Q-2-3** (validation P2, M-6) — **Prestation antérieure à un changement de taux, facturée après.** La conception
  juge le taux « à la date du document » (§ 9.2, § 12), et la fiche suit : une facture datée du 2024-01-10 pour une
  prestation de décembre 2023 à 7,7 % est **refusée**. Or le taux applicable est celui du **moment de la prestation**,
  non de la facture, aux changements de taux (régime transitoire, art. 115 LTVA, et l'Info TVA de l'AFC sur le
  relèvement des taux au 1er janvier 2024 ; ⚠️ **à confirmer**, `droit-tva.md` ne traite pas ce point et ne le cite
  pas). Kesh n'a pas de date de prestation sur ses factures ; le seul contournement serait d'antidater la facture.
  *Proposition suivie* : celle de la conception (refus à la date de la facture), la limite écrite au manuel (AC-15) et
  aux notes de version. Alternatives au mainteneur : un champ « date de la prestation » qui jugerait le taux (TVA-5,
  documents codés) ; ou un avertissement, et non un refus, pour un taux valide dans les douze mois qui précèdent la
  date (principe 0.5 de la conception : « avertit sur le discutable »), écrit à l'audit.
- **Q-2-2** — Les brouillons existants à un taux hors date sont refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, la note de version le dit.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-03 — Fiche écrite (bmad-create-story, mode non interactif), statut `drafted`.
- 2026-12-03 — **Validation P1** (modèle A, passe complète) : **0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW**. Remédiés dans la
  fiche : M-1 (tests existants à 7,70 daté de 2026 validés au dépôt : quatre sites, pas seulement les dates d'avant 2024,
  Pièges) ; M-2 (art. 41 LTVA cité à tort pour un taux : il fixe la période ; remède du refus d'avoir étroit par le
  non-chevauchement ; Q-2-1 reformulée avec la recommandation d'accepter sans contrôle, AC-7, AC-2) ; M-3 (AC-11 : la page
  charge, le formulaire possède la date — le rechargement n'avait pas de propriétaire ; prop de l'assistant `entryDate`
  et non `date`, `ratesLoaded` à refaire ; C-2-9) ; M-4 (AC-12 : un article au taux échu n'est plus remplacé en
  silence par `vatOptions[0]`, `products/+page.svelte:317-319`) ; M-5 (AC-17 : motif large et normalisé, liste close
  recalculée après tva1-1a, garde frontend). LOW remédiés : message sans accord en nombre (AC-2), cache par date borné
  (AC-9), codes du dialogue de validation (AC-10), doc-comment et lecture sans verrou de `validate_invoice` (AC-5),
  tests de `list_active_for_company` et commentaires à suivre (AC-3), chemins de création relevés (Dev Notes), clés
  `invoice-line-vat-rate-disabled-option` et articles ajoutées à l'AC-13. Rapport : `tva1-2-validate-p1.md` (hors dépôt).
- 2026-12-03 — **Validation P2** (modèle B, passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW**
  avant remédiation. Remédiés dans la fiche : M-1 (AC-7, AC-2, Q-2-1 : ce qui est implémenté en attendant le
  mainteneur écrit en clair — date de la facture créditée, prédicat `active` compris ; second cas de refus non énuméré,
  la facture **validée régulièrement** dont un taux est désactivé ensuite, sans remède à l'écran ; message propre
  `error-vat-rate-not-valid-at-invoice-date` ; abandon de créance non contrôlé versé à Q-2-1 ; tests, manuel, notes) ;
  M-2 (AC-11 : `extraRates` calculé une fois, `SupplierInvoiceForm.svelte:267-270`, rendrait un `<select>` vide après
  rechargement — dérivé) ; M-3 (AC-11 : taux choisi de l'assistant absent de la nouvelle liste, déclencheur « Choisir
  un taux » mais insertion permise, `VatPurchaseAssistant.svelte:100`, `:189-201` — gardé et montré) ; M-4 (AC-9 :
  cache jamais vidé après une mutation des taux ou l'installation du jeu suisse, le remède du refus restait invisible
  — C-2-11) ; M-5 (Pièges, AC-16 : recensement des tests qui rougiront rendu exécutable — statique large, ligne de
  base, relevé dynamique au T4 ; `fiscal-years.spec.ts:289` à 1900-01-01, bloc #882 d'`InvoiceForm.test.ts`, dates
  d'avant 2018 non réparables par le jeu suisse) ; M-6 (Q-2-3 neuve : taux du moment de la prestation aux changements
  de taux, art. 115 LTVA à confirmer ; limite au manuel et aux notes) ; M-7 (AC-10 : liste chargée vide à la date
  confondue avec le chargement, taux de ligne caché). LOW remédiés : L-1 clé de suffixe en `common-` (lint
  d'appartenance, C-2-10) et graphie ; L-2 « (hors vigueur) » au lieu de « (échu) » aux articles ; L-3 garde de
  l'AC-17 (commentaires non retirés par la lecture citée, sondes, `SupplierInvoiceForm` et argument de date au Vitest) ;
  L-4 place exacte du contrôle dans `validate_invoice` et ordre complet des refus ; L-5 citations (`auth.svelte.ts`,
  `reloadSeq`) et clés orphelines `product-error-vat-invalid`, `invoice-error-vat-invalid` retirées ; L-6 jeu suisse
  persistant dans la base E2E ; L-7 rechargement au montage du formulaire fournisseur. Registre : C-2-9 précisé,
  C-2-10, C-2-11, Q-2-1 complétée, Q-2-3. Rapport : `tva1-2-validate-p2.md` (hors dépôt).
- 2026-12-03 — **Validation P3** (modèle A, passe complète, contexte frais) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW**
  avant remédiation. Remédiés dans la fiche : M-1 (AC-11, AC-13, AC-16 : `noRates` de l'assistant, `:89`, `:191`, `:266`,
  rendait « aucun taux configuré » et bloquait l'insertion à une date sans taux valide — `noRates` limité au cas sans
  date, phrase propre en clé `common-`) ; M-2 (AC-17, Dev Notes : `test_fixtures.rs:971` est dans `mod tests`, coupé par
  la garde — la liste close part vide, l'inscrire la faisait rougir) ; M-3 (AC-17, T5 : le grep de retrait et la garde
  se heurtaient à `docs/known-failures.md:62` archivé et au fichier de la garde lui-même). LOW remédiés : L-1 (remède du
  message : jeu suisse « de 2018 à 2023 », pas « avant 2024 » — avant 2018 aucun taux n'existe), L-2 (signature de
  `listVatRates` / `getVatRates`, C-2-12), L-3 (clé du message article nommée à l'AC-2), L-4 (`api-external.md:1645` est le
  titre, tableau `:1666-1669`), L-5 (pages fournisseur par `getVatRates(date)`, cache et effet de montage), L-6 (« date
  valide » définie ; liste précédente gardée pendant un rechargement). Origine : M-1, M-2 et M-3 viennent des
  remédiations précédentes (recyclage : M-1 prolonge M-3 et M-7 de la P2, M-2 et M-3 sont des suites de la
  remédiation L-3 de la P2 et de M-5 de la P1, écrites sans relire le fichier cité) ; aucun défaut de conception
  d'origine. Découpe serveur / écrans : le signal reste **déclaré, non appliqué** — la sévérité décroît (P2 : 7 M, P3 : 3 M).
  Rapport : `tva1-2-validate-p3.md` (hors dépôt).
- 2026-12-03 — **Validation P4** (modèle B, passe complète, contexte frais, remédiations P1 à P3 relues ligne par ligne
  contre le code cité) : **0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW** avant remédiation. Remédiés dans la fiche : M-1 (AC-9,
  AC-16, C-2-11 : « un échec ne vide pas le cache » laissait l'ancien taux clos dans les formulaires après une bascule
  dont le `POST` échoue ou d'issue inconnue, `settings/vat-rates/+page.svelte:196-218` — vidage après toute tentative,
  dans un `finally`) ; M-2 (AC-11, AC-16, C-2-13 : `ensureRates` rabat l'échec sur une liste vide,
  `VatPurchaseAssistant.svelte:76-79` ; avec une date, un échec réseau aurait affiché la phrase datée, fausse — état
  d'échec propre, `vat-purchase-no-rates` conservé). LOW remédiés : L-1 (page de modification fournisseur : taux et
  facture lus dans le même `Promise.all`, `[id]/edit/+page.svelte:80-86` — taux enchaînés après la facture) ; L-2
  (« date lue du document » d'une pièce importée : aucune date, le formulaire part du jour) ; L-3 (drapeau
  `_vatPlaceholder` posé sur `vatOptions.length === 0`, `InvoiceForm.svelte:150`, `:500`, absent des trois états ;
  repli réel 8,10 puis premier taux) ; L-4 (date valide : `estDateStockable`, `date-filtre.ts:19`, au lieu d'une
  quatrième copie) ; L-5 (date du suffixe et du refus = celle de la liste affichée) ; L-6 (chemin du lint,
  `frontend/scripts/`) ; L-7 (`fiscal-years.spec.ts:72` crée un exercice 2031 : l'affirmation « aucun au-delà de 2030 »
  était fausse, 2099 reste juste) ; L-8 (blocs *Ordre des locks* de `validate_invoice` et `create_credit_note`, collecte
  des taux des lignes chiffrées en une fonction de `kesh-db`) ; L-9 (store de module dans les tests de pages,
  `SupplierInvoiceForm.test.ts` à moquer, échec d'un rechargement fournisseur) ; L-10 (le store appelle déjà
  `listVatRates`, garde frontend ; appel de l'assistant sans date). Origine : M-1 prolonge M-4 de la P2, M-2 prolonge
  M-1 de la P3 (recyclage, sévérité décroissante : P3 3 M, P4 2 M) ; aucun défaut de conception d'origine. Découpe
  serveur / écrans : le signal **est levé** (MEDIUM → MEDIUM, défauts nés des remédiations : le recyclage que vise la
  règle de splitting, tous deux côté écrans) — **déclaré au mainteneur, non appliqué** par la passe. Registre : C-2-11 et C-2-13 précisés. Rapport : `tva1-2-validate-p4.md` (hors dépôt).
