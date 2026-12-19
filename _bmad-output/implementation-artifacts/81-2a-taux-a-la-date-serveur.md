# Story tva1-2a : Taux contrôlé à la date, côté serveur

Status: done

<!-- Fiche fille de tva1-2 (statut `split`), écrite le 2026-12-03 par découpage de la fiche mère
     `81-2-taux-a-la-date.md`, validée en quatre passes. Autonome : se lit sans la mère. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-2a-taux-a-la-date-serveur`, partie de
`epic/tva-1-codes` **après la fusion de tva1-1a dans la branche de l'epic** (le développement repart de la branche de
l'epic à ce moment : la fiche est écrite sur `fb291efc2`, sans le code de tva1-1a). **Issue** : #395, fermée par la PR
de l'epic (`closes #395` dans le corps de la PR, jamais dans un commit ; commits en `refs #395`). **Migration** : non.
**Dépend de** : tva1-1a (taux 2018-2023 du jeu suisse, `GET /vat-rates?date=`, filtre par défaut sans taux échu).
**Ne dépend pas** de tva1-1b ni de tva1-3 (fichiers communs : catalogues i18n, `docs/api-external.md` — un bloc propre
par story, union à la fusion), **sauf d'un texte** : les messages de l'AC-2 renvoient à l'écran *Paramètres → Codes TVA*,
que livre tva1-1b ; ils ne sont justes qu'une fois 1b fusionnée, ce que garantit la publication de l'epic en une release
(validation P5, L-8). **Précède** : tva1-2b (les écrans). ⚠️ **2a et 2b sont publiées ensemble**, avec tva1-1a :
tva1-1a exclut les taux échus de la liste sans date, et les formulaires (2b) en dépendent ; sans 2a, la validation d'une
facture accepterait 7,7 % en 2026 (*tva1-1a ne doit pas être publiée sans tva1-2*). Aucune des deux ne se publie seule.

**Modules touchés (signal de splitting)** : seuls les crates Rust et paquets npm comptent (choix C-0-2 de
l'orchestrateur) — `kesh-db` (accès daté, contrôles dans les transactions de validation de facture et de création
d'avoir), `kesh-api` (routes, erreur), `kesh-i18n` (trois messages serveur, quatre locales) : **trois**, sous la borne
de cinq. Hors modules : `docs/api-external.md`. Le frontend n'est pas touché (voir tva1-2b).

**Découpage** : fille serveur de tva1-2 (accès daté unique, retrait des accès sans date, contrôles serveur, code et
`details` d'erreur, messages serveur, garde serveur d'inventaire, tests Rust, contrat de l'API). Le versant écrans est
dans `81-2b-taux-a-la-date-ecrans.md`. Correspondance des AC avec la mère : AC-1 à AC-8 de la mère = AC-1 à AC-8 ici ;
AC-13 (partie serveur) = AC-9 ; AC-14 = AC-10 ; AC-16 (partie `kesh-db` et `kesh-api`) = AC-11 ; AC-17 (partie Rust) =
AC-12 ; AC-18 = AC-13. Le reste de la mère (AC-9 à AC-12, AC-13 partie écran, AC-15, AC-16 partie écran, AC-17 partie
frontend) est dans tva1-2b.

**Ce que reprend cette fiche de tva1-1a** (recopié de la fiche `81-1a-codes-tva-serveur.md`, AC-12, et du registre,
C-1-16, C-1-17, Q-1-3) :

1. **« tva1-1a ne doit pas être publiée sans tva1-2 »** : la validation d'une facture à 7,7 % datée de 2026 reste
   acceptée par `verify_vat_rates_against_db` (`routes/vat.rs:79`, sans date) jusqu'à cette story ; les deux partent
   dans la même release (Notes de version).
2. **C-1-16** : le jeu suisse installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 ; sans lui, le contrôle à la
   date refuserait tout document à 0 % daté de 2018 à 2023. Cette story s'appuie dessus (tests de l'AC-11) ; une
   société **sans le jeu** (installation antérieure qui ne l'a pas installé) verra ses documents de 2018-2023 refusés
   tant qu'elle ne l'installe pas — à dire dans le message (AC-2) et au manuel (tva1-2b, AC-6).
3. **C-1-17** (passage des formulaires à `?date=`) : versant écrans, dans tva1-2b ; cette story livre l'API qu'ils
   emploient (`?date=` de tva1-1a, prédicat unique de l'AC-1).

## Story

En tant que **comptable d'une société suisse**,
je veux que **Kesh refuse un taux de TVA qui n'est pas en vigueur à la date du document** — une facture de 2026 à
7,7 %, une facture de 2023 à 8,1 % —,
afin que **le taux d'une pièce soit celui que la loi applique à sa date** (#395) : le mécanisme de datation des taux
existe depuis la Story 11-1, le contrôle qui l'utilise n'existait pas.

**Ce que cette story ne fait pas** : aucun contrôle serveur du taux des **factures fournisseur** ni de l'assistant
d'achat (conception § 9.2 : TVA-5.5, #396 a) ; aucun écran (tva1-2b) ; aucun code TVA sur les documents (TVA-5) ;
aucune migration ; aucune réécriture des pièces existantes.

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
seule fois dans `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, par la liste datée de `GET /vat-rates`
(`?date=` de tva1-1a, écrite en SQL par cette story, AC-1) et par le contrôle de cette story. Tout accès **non daté** qui sert à choisir ou à contrôler un taux est
retiré.

## Acceptance Criteria

### Accès aux taux (serveur)

**AC-1 — Un prédicat daté, un contrôle.** Dans `crates/kesh-db/src/repositories/vat_rates.rs` :
- le prédicat daté est une **constante** (ou une fonction qui rend le fragment SQL) employée par
  `find_for_category_at_date` (`:89-108`), par la **fonction de liste datée** de `vat_rates.rs` et par le contrôle
  ci-dessous ; le filtre par défaut de tva1-1a (« non échu au jour », `valid_to IS NULL OR :aujourd_hui < valid_to`) en
  est la seconde forme, écrite au même endroit. ⚠️ **tva1-1a n'écrit pas cette liste en SQL** (validation P6, M-1 ; lu
  sur sa branche, commit `724150101`, `routes/vat.rs`, `list_vat_rates`) : elle garde `list_active_for_company` et
  **filtre en Rust dans la route** (`r.valid_from <= date && r.valid_to.is_none_or(|to| date < to)` pour `?date=`,
  `r.valid_to.is_none_or(|to| to > aujourd_hui)` sans date) — deux copies du prédicat hors du dépôt. Cette story écrit
  donc dans `vat_rates.rs` **une** fonction de liste (générique sur l'exécuteur, portée `ALaDate` / `NonEchuAu` comme
  le contrôle, tri `rate DESC` de tva1-1a conservé), `list_vat_rates` l'appelle et **perd ses deux filtres Rust** ; les
  tests de `?date=` et du filtre par défaut de tva1-1a restent verts sans modification (non-régression) — sinon, écart
  au Change Log, ligne lue citée. Si tva1-1a a changé à sa fusion, l'écart se lit à T0 ;
- une fonction de contrôle **unique**, générique sur l'exécuteur (pool ou transaction, patron des fonctions
  `…_in_tx` du dépôt), reçoit la société, la **portée** (`ALaDate(date)` pour un document, `NonEchuAu(date)` pour un
  article, AC-6) et la liste des taux ; elle déduplique (`BTreeSet`, scale-invariant comme aujourd'hui, `vat.rs:71-77`),
  émet **une** requête `SELECT DISTINCT rate … WHERE company_id = ? AND <prédicat> AND rate IN (…)` et rend les taux
  **refusés** (vide = accepté), dans l'ordre croissant ; liste vide en entrée → acceptée sans requête ;
- `find_active_by_rate` (`:63-79`) est **retirée**, ses tests (`crates/kesh-db/tests/vat_rates_repository.rs:102-165`)
  réécrits sur la fonction de contrôle (cas : taux connu à la date, veille du `valid_from` refusée, jour du `valid_from`
  admis, jour du `valid_to` refusé — borne exclusive —, taux désactivé refusé à toute date, autre société refusée,
  `8.1` / `8.10` / `8.100` équivalents) ;
- `list_active_for_company` (`:49-60`) : **retirée**, remplacée par la fonction de liste datée ci-dessus (seul appelant
  hors tests : `routes/vat.rs:177` à `fb291efc2`, `list_vat_rates`) ; aucune autre fonction **non datée** du dépôt ne
  sert à choisir ou contrôler un taux (inventaire de l'AC-12).

**AC-2 — Le refus : `400 VAT_RATE_NOT_VALID_AT_DATE`.** Une variante neuve de `DbError` (par exemple
`VatRatesNotValidAtDate { date, rates, basis }`) porte le refus — la variante s'ajoute à **trois** sites de `match`
exhaustifs : sa définition et l'arm de `DbError::error_code()` (`crates/kesh-db/src/errors.rs:3053`, patron `Self::
DesignatedAccountsWrongType(_) => "DESIGNATED_ACCOUNT_WRONG_TYPE"`, validation P5, L-5), puis le rendu de
`AppError` ; `crates/kesh-api/src/errors.rs` la rend en
**`400`**, code **`VAT_RATE_NOT_VALID_AT_DATE`**, `details` = `{ "date": "AAAA-MM-JJ", "rates": ["7.70"], "basis":
"documentDate" | "invoiceDate" | "today" }` (les taux en chaîne à deux décimales, comme la réponse de `/vat-rates` ; un taux reçu à plus de deux décimales, que
rien ne borne avant ce contrôle, s'écrit **tel que reçu, sans arrondi** — `8.101` et non `8.10`, qui est un taux
valide : validation P7, L-3 ; précisé en validation P8, L-5 : « deux décimales » se lit « **au moins** deux », chaque
taux refusé étant **normalisé** — zéros de fin retirés, puis complété à deux décimales : `8.1`, `8.10` et `8.100` →
`8.10`, `8.101` → `8.101`, `8.1010` → `8.101` —, faute de quoi le `BTreeSet`, qui garde le premier de deux taux égaux,
écrirait `8.1` ou `8.100` selon l'ordre des lignes) et
un `message` traduit (catalogues serveur `crates/kesh-i18n/locales/*/messages.ftl`, fonction `t_args` avec littéral
de repli écrit en entier pour la garde G9, patron `designated_account_wrong_type_response`, `errors.rs:2600-2640`) :
- `documentDate` (`error-vat-rate-not-valid-at-date`) : « Taux de TVA hors vigueur au { $date } : { $rates } %.
  Choisissez un taux valide à cette date ; pour une date de 2018 à 2023, l'administrateur installe le jeu suisse
  (Paramètres → Codes TVA) ; sinon (dont une date d'avant 2018, que le jeu ne couvre pas) il saisit le taux daté (Paramètres → Taux de TVA), sous une catégorie que ce taux ne
  chevauche pas. » (phrase **sans accord en nombre** : `{ $rates }` porte un ou plusieurs taux, et aucun sélecteur de
  pluriel n'est employé, précédent `designated_account_wrong_type_response` ; date au format suisse `JJ.MM.AAAA`,
  `kesh_i18n::formatting::format_date`) ;
- `invoiceDate` (avoir, clé **propre** `error-vat-rate-not-valid-at-invoice-date`, validation P2, M-1 ; reformulée à la
  validation P5, L-3 et M-2) : « L'avoir reprend les taux de la facture du { $date }. Taux refusés : { $rates } %
  (non en vigueur à cette date, ou désactivés depuis). Pour une date de 2018 à 2023, l'administrateur installe le jeu
  suisse (Paramètres → Codes TVA) ; pour une date d'avant 2018 ou un taux jamais défini, il saisit le taux daté
  (Paramètres → Taux de TVA), sous une catégorie que ce taux ne chevauche pas (validation P7, L-5) ; un taux désactivé ne se réactive pas depuis l'écran : seule une requête
  d'Administrateur en session à l'API le rétablit (PUT sur /api/v1/vat-rates/ suivi de l'identifiant du taux, actif
  à vrai, en renvoyant son libellé, sa fin de validité et sa version actuels). » — la phrase dit les deux causes et les
  deux remèdes qui existent, sans accord en nombre (comme `documentDate`) ; aucun ne passe par une modification de la
  facture validée. Elle ne porte **ni accolade ni apostrophe inverse** (validation P6, M-3) : en Fluent, `{id}` est un
  renvoi à un message `id`, et une accolade littérale s'écrit `{"{"}` (précédent `error-number-format-unrenderable-*`,
  `messages.ftl:389`) ; dans le repli Rust, `{{` — d'où « suivi de l'identifiant du taux » plutôt que le gabarit de
  route. ⚠️ **Le remède de la réactivation est étroit** (validation P5, M-2) : `PUT
  /api/v1/vat-rates/{id}` est une route d'**administration** (`crates/kesh-api/src/lib.rs:357-361`, Administrateur) ; une
  **clé d'API** y reçoit `403 API_KEY_ADMIN_FORBIDDEN` (`docs/api-external.md` § 4 ; la ligne *Taux de TVA* du tableau
  des routes, `:241`, ne ferme que `GET` aux clés). « Par l'API » ne veut donc dire que : une requête portant le jeton de
  session d'un Administrateur. ⚠️ **Et cette route remplace tout** (validation P6, M-2 ; `routes/vat.rs:225-232`,
  `UpdateVatRateBody` ; `:399-430`) : `label` et `validTo` absents valent « libellé = catégorie » et « sans fin » ;
  une requête qui n'enverrait que `active: true` et `version` **efface la fin de validité** du taux — refusée pour
  chevauchement si un autre taux actif de la catégorie couvre la suite (`has_overlap_in_category`, `:410-424`), mais,
  sinon (catégorie `custom` par exemple), elle rend le taux **valide sans fin** : un taux échu deviendrait accepté sur
  les documents d'aujourd'hui, ce que cette story existe pour empêcher. Le message, le manuel (2b, AC-6) et les notes de
  version disent donc de renvoyer les valeurs actuelles (lues par `GET /vat-rates?history=true`). Le remède n'a aucun
  geste d'écran : c'est un fait de plus au dossier de Q-2-1 ;
- `today` (article, clé `error-vat-rate-not-valid-today`) : « Taux de TVA non valable : { $rates } % (échu, désactivé
  ou inconnu de la société). Un article ne peut porter qu'un taux valide aujourd'hui ou plus tard ; choisissez un taux
  en vigueur. » (validation P5, L-3 : le code couvre aussi le taux jamais défini et le taux désactivé, que « échu »
  ne dit pas.)
Ce code remplace **tout** refus de taux de ces routes, y compris celui d'un taux inconnu de la société, rendu jusqu'ici
en `400 VALIDATION_ERROR` « Taux TVA non autorisé pour cette entreprise. » (`VAT_REJECTED_MSG`, `vat.rs:50`, retirée).
⚠️ Changement de contrat (AC-10). Le refus survient **avant toute écriture** : ni brouillon, ni numéro, ni écriture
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
fonction (AC-1) : repris sur la fonction de liste datée de `vat_rates.rs`.

### Documents contrôlés

**AC-4 — Facture : création et modification du brouillon.** `create_invoice` (`invoices.rs:779`) et `update_invoice`
(`:879`) contrôlent les taux des **seules lignes chiffrées** (`taux_des_lignes_chiffrees`, `:640-655`, inchangé : un
commentaire ne porte pas de taux appliqué) **à la date reçue** `req.date` (déjà bornée par `borner`, `:784`), portée
`ALaDate`, `basis = "documentDate"`. Un `PUT` qui change la date d'un brouillon est jugé à la **nouvelle** date. Le
taux ne dépend pas de la devise et une facture n'en porte aucune à `fb291efc2` (ni colonne `currency` sur `invoices`
ni champ de devise dans `routes/invoices.rs` ; `repositories/invoices.rs:734` refuse un compte de produit en devise
étrangère, « la facture se comptabilise en CHF », Story 37-3a) : aucun cas
de devise à prévoir ni à tester (validation P5, L-1 : la phrase « les devises étrangères suivent la même règle »,
reprise de la mère, ne décrivait aucun chemin existant).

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
facture, message propre de l'AC-2) dans **deux** cas, tous deux énumérés et testés (AC-11) :
1. un taux de la facture n'était pas valide à la date de la facture — facture **validée avant cette story** (7,70 en
   2026, 8,10 en 2023), ou taux 2018-2023 absents de la société ;
2. un taux de la facture a été **désactivé après sa validation** — ce cas vaut aussi pour les factures validées
   **après** cette story : l'écran *Taux de TVA* propose *Désactiver* (« restera dans l'historique ») et n'offre pas
   de réactivation (manuel, `user-manual.tex:1735`), et le jeu suisse ne réinstalle pas un taux dont la clé `(company_id,
   rate, valid_from)` existe déjà (tva1-1a, AC-7 : « signalé, jamais modifié ») ; le seul remède est la réactivation par
   l'API, **réservée à un Administrateur en session** (route d'administration : une clé d'API reçoit `403
   API_KEY_ADMIN_FORBIDDEN`, validation P5, M-2), **en renvoyant le libellé, la fin de validité et la version
   actuels** du taux (la route remplace tout, validation P6, M-2, AC-2), que le message nomme (AC-2) et que le manuel
   dit (2b AC-6). ⚠️ Cette réactivation est elle-même **refusée** (`400 VALIDATION_ERROR`, « Un autre taux actif de
   cette catégorie chevauche cette période de validité. », `routes/vat.rs:410-424`) si un autre taux actif de la
   catégorie couvre la période du taux — cas ordinaire d'un taux désactivé puis remplacé (validation P8, L-6 ; la P7,
   L-6, l'annonçait ici et ne l'écrivait qu'aux notes de version et à l'AC-2). Le seul remède restant est alors le
   second du message, un taux daté sous une autre catégorie, avec un `valid_from` **différent** de celui du taux
   désactivé (clé unique `uq_vat_rates_company_rate_valid_from`, `(company_id, rate, valid_from)`,
   `20260428000001_vat_rates.sql:26`) ; fait versé au dossier de Q-2-1, le message n'est pas changé.
Rien n'est écrit sur un refus (séquence d'avoirs, écriture, statut de la facture inchangés). L'abandon de
créance (`POST /invoices/{id}/write-off`, TVA ventilée par taux de la facture, `write_off_vat_shares`,
`invoice_settlements_write.rs:675`) **n'est pas contrôlé** (hors du
§ 9.2) : l'incohérence — l'abandon d'une facture accepté là où son avoir est refusé — est versée à Q-2-1, non
corrigée ici.

**AC-8 — Factures fournisseur et assistant d'achat : inchangés côté serveur.** Aucun contrôle de taux n'est ajouté à
`routes/supplier_invoices.rs` (bornes 0-100 tenues par le dépôt, `repositories/supplier_invoices.rs:413`, inchangées ;
validation P6, L-5), à `imported_supplier_invoices.rs` ni aux
écritures ; un test de non-régression le constate (une facture fournisseur à 7,7 % datée de 2026 s'enregistre et se
valide), et le doc-comment du test renvoie à TVA-5.5 (#396 a).

### Textes, documentation, tests

**AC-9 — Messages serveur, quatre locales.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc propre à la story) : les trois messages
serveur de l'AC-2 (`error-vat-rate-not-valid-at-date`, `error-vat-rate-not-valid-at-invoice-date`,
`error-vat-rate-not-valid-today`). Graphie : le taux suivi de « % » selon l'usage de chaque catalogue (les clés voisines
écrivent `{ $rate }%`, sans espace ; la fiche écrit « { $rates } % » par commodité, le catalogue tranche, une seule
graphie par locale) ; taux et date reçus en argument, déjà formatés. Les clés de l'écran (suffixe d'option, refus de
ligne, phrase de l'assistant, textes de l'article, retraits des clés orphelines et désactivées) sont à tva1-2b, AC-5.
**Garde G9** (`crates/kesh-api/tests/textes_coherents.rs:752`, `les_replis_rust_suivent_le_catalogue`) : sa table est
**fermée** — un repli absent de la table n'est comparé à rien et dérive en silence. Les trois clés y entrent, sous
l'entrée `crates/kesh-api/src/errors.rs`, avec leur nombre de sites (1 chacune si le rendu est une seule fonction,
patron `error-designated-account-wrong-type`) et leurs variables : `("{ $date }", "{date}")` et `("{ $rates }",
"{rates}")` (noms Rust lus au code écrit ; `today` n'a que `{ $rates }`) — validation P6, M-3. Aucun texte des trois
clés ne porte d'accolade littérale ni d'apostrophe inverse (AC-2).
⚠️ Fichier commun : chaque story écrit dans son propre bloc du catalogue ; le conflit à la fusion se résout en gardant
les deux côtés.

**AC-10 — Contrat de l'API.** `docs/api-external.md` : ⚠️ factures (`POST`/`PUT /invoices`, validation), avoirs
(`POST /credit-notes`) et articles (`POST`/`PUT /products`) — un taux non valide à la date du document (de la facture
créditée pour un avoir, un taux désactivé depuis la validation compris ; non échu au jour pour un article) est
refusé en `400 VAT_RATE_NOT_VALID_AT_DATE`, détails
`date`, `rates`, `basis`, là où un taux actif à une autre date était accepté et où un taux inconnu rendait `400
VALIDATION_ERROR` ; ligne du code au tableau du § 10 (titre `:1645`, lignes du tableau `:1666-1669`) ; la ligne *Taux de TVA* (`:241`) renvoie à `?date=` de
tva1-1a. La phrase du § *Lignes* sur le commentaire, « son taux neutre n'est pas contrôlé contre les taux de TVA
actifs » (`:629`), devient « … contre les taux de TVA en vigueur à la date de la facture » (validation P6, L-1). Même
texte, ⚠️ en tête, aux Notes de version.

**AC-11 — Tests Rust** (mère : partie serveur de l'AC-16 ; les tests Vitest, E2E et les captures sont à tva1-2b, AC-7).
Tests d'abord, rouge constaté, puis vert.
- **`kesh-db`** (AC-1, AC-5, AC-7) : fonction de contrôle (cas de l'AC-1) ; validation d'un brouillon hors date
  refusée sans rien écrire (séquence de numéros, `journal_entries`, statut, version relus) ; avoir daté de 2024 sur
  facture de 2023 à 7,7 % accepté ; avoir sur facture dont le taux n'est pas valide à sa date refusé sans rien écrire ;
  avoir sur facture **validée à un taux valide puis désactivé** refusé (`basis "invoiceDate"`), puis accepté après la
  réactivation du taux (`update_for_company`, `active = true`, `label` et `valid_to` **relus** et renvoyés tels quels :
  le test relit ensuite que `valid_to` n'a pas changé, validation P6, M-2) — les deux cas de l'AC-7. Fonction de liste
  datée (AC-1) : mêmes cas que la fonction de contrôle, pour les deux portées.
  Les taux 2018-2023 s'obtiennent par l'installation du jeu (`vat_codes::install_swiss_set_in_tx`, tva1-1a) ou par un
  `INSERT` de test : la fixture `seed_accounting_company` ne les porte pas (C-1-18).
- **`kesh-api`** (tests d'intégration, fichier neuf `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`, patron
  `vat_rates_e2e.rs`) : facture datée 2023-06-30 à 7,70 acceptée, à 8,10 refusée ; datée 2026 à 7,70 refusée (code,
  `details`, message) ; `PUT` qui déplace la date d'un brouillon jugé à la nouvelle ; facture faite de commentaires
  non contrôlée ; validation d'un brouillon inséré hors date refusée ; article 8,10 accepté, 7,70 refusé (`basis
  "today"`), taux futur accepté, mise à jour d'un article à taux échu refusée ; avoir (cas de l'AC-7) ; facture
  fournisseur à 7,70 en 2026 acceptée (AC-8) ; multi-société : un taux d'une autre société n'est valide pour personne.
  Horloge injectée (`KESH_TEST_INSTANT` / horloge de test) pour « aujourd'hui ». **Ajouts de la validation P5, L-4** :
  (i) un taux **jamais défini** pour la société (8,05) rend le **même** code `VAT_RATE_NOT_VALID_AT_DATE`, et non plus
  `400 VALIDATION_ERROR` (le changement de contrat de l'AC-2 et de l'AC-10, sinon sans test), sur une facture et sur un
  article ; (ii) **échu**, **désactivé** et **inconnu** sont trois cas distincts, chacun avec sa ligne de `vat_rates`
  posée par le test (7,70 `valid_to = 2024-01-01` pour l'échu, un taux `active = FALSE` pour le désactivé), faute de
  quoi le refus d'un 7,70 absent de la fixture ne prouve rien de la date ; (iii) l'**ordre des refus de la
  validation** (Pièges) : un brouillon qui cumule une capacité de PDF dépassée et un taux hors date rend d'abord
  `INVOICE_LINES_DO_NOT_FIT_PDF`, puis, la capacité rétablie, le refus du taux. **Ajouts de la validation P7** :
  (iv) un taux de plus de deux décimales (`8.101`) est refusé et écrit tel quel dans `details.rates` (L-3), et `8.1`
  sur une facture de 2023 est écrit `8.10` (normalisation, validation P8, L-5) ; (v) un
  `PUT` sur une facture validée à un taux hors de sa date rend `400 VAT_RATE_NOT_VALID_AT_DATE`, non `409` (L-4).

**AC-12 — Inventaire des sites non résolus (serveur, mère AC-17 partie Rust).** Une garde (test de `kesh-api` ou de `kesh-db`, lecture des sources)
établit que **aucune lecture SQL de `vat_rates`** n'existe dans `crates/*/src` hors de `repositories/vat_rates.rs`, sauf
une liste close **justifiée** — **vide à `fb291efc2`** (validation P3, M-2) : le seul site hors `vat_rates.rs` est `routes/vat.rs:96`, retiré par l'AC-3 ; `test_fixtures.rs:971` (`SELECT COUNT(*) FROM vat_rates`) est dans `mod tests` (`:732-733`), que la garde coupe, et n'est donc **pas** un site : l'y inscrire ferait rougir la garde (« entrée sans cible »). Le motif est **large** (règle P7 :
chercher large) : `vat_rates` précédé de `FROM`, `JOIN` ou `UPDATE`/`DELETE` (écrits sur une ligne ou séparés d'une
continuation `\` + retour à la ligne : le texte est **normalisé** — continuations et espaces blancs repliés — avant la
recherche), **le nom de table pouvant être entre apostrophes inverses et qualifié** (`` FROM `vat_rates` ``, `FROM
kesh.vat_rates` : motif `(?:\`?\w+\`?\.)?\`?vat_rates\`?`, validation P5, M-3 ; une sonde de plus pour chacune de ces
deux formes). ⚠️ **Angle mort assumé, écrit en tête de la garde** (validation P5, M-3) : elle ne voit pas un nom de
table **composé à l'exécution**, et il en existe plus d'une dizaine à `fb291efc2` (`grep -rnE "(FROM|JOIN|UPDATE|INTO|TABLE)\s+\`?\{"
crates/*/src` : `crates/kesh-db/src/backup.rs:367`, `:910`, `:962`, qui parcourent la liste des tables dont
`"vat_rates"` (`backup.rs:125`) ; `crates/kesh-api/src/exports/global.rs:137` ; `crates/kesh-seed/src/lib.rs:628` ;
`crates/kesh-db/src/test_fixtures.rs:433` ; `repositories/companies.rs:333`, `:367`, `:561`…). Aucun ne **choisit ni
ne contrôle un taux** : ils sauvegardent, exportent, effacent ou comptent des tables entières. Ils ne sont pas
inventoriés un à un — leur liste est ouverte par nature — et la garde ne prétend pas les couvrir : ce qu'elle établit,
c'est qu'**aucun SQL écrit en littéral** ne lit `vat_rates` hors du dépôt. ⚠️ **Exclusions, à écrire dans la garde même** (validation P2, L-3) : la lecture de
`tests/dates_recues_garde.rs` ne fait que **couper au premier `#[cfg(test)]\nmod `** (`:345`) ; elle ne retire aucun
commentaire. La garde coupe de même le module de test, **et** retire elle-même les commentaires (`//`, `///`, `//!`,
`/* … */`) avant de chercher, sans quoi un doc-comment qui cite une requête la ferait rougir, ou, pire, une liste
close s'allongerait d'un faux site. Elle porte ses **sondes** (patron `sonde_*` de `dates_recues_garde.rs:602-657`) :
un site synthétique `FROM vat_rates` sur une ligne, puis coupé par une continuation, est relevé ; le même site en
commentaire ne l'est pas ; une entrée de liste close sans cible rougit. Sans sonde, la garde peut passer à vide. ⚠️ **La
liste close se recalcule à T0, après la fusion de tva1-1a** : l'installation du jeu suisse et le CRUD des codes
(`vat_codes.rs`, tva1-1a) peuvent lire `vat_rates` hors du dépôt `vat_rates.rs` ; chaque site neuf est soit déplacé
dans `vat_rates.rs`, soit inscrit à la liste avec son motif — jamais toléré par un motif assoupli. Site déjà connu
(validation P6, L-3 ; branche de tva1-1a, `724150101`) : `repositories/vat_codes.rs:461`, `SELECT 1 FROM vat_rates WHERE
company_id = ? AND rate = ? AND valid_from = ?` dans `install_swiss_set_in_tx` (existence d'une clé avant
installation : ne choisit ni ne contrôle le taux d'un document) — à déplacer dans `vat_rates.rs` de préférence.
Second site connu (validation P8, L-3 ; même branche, `40b5220cd`) : `routes/vat_codes.rs:319`, `SELECT 1 FROM
vat_rates WHERE company_id = ? AND category = ? LIMIT 1` dans `controler_en_base` (existence d'une catégorie parmi les
taux de la société, actifs ou non, à l'enregistrement d'un code : ne choisit ni ne contrôle le taux d'un document) —
SQL écrit dans une **route**, à déplacer dans `vat_rates.rs` (fonction non datée de plus, listée au doc-comment du module
avec son motif) plutôt qu'inscrit à la liste.
La garde établit aussi que `find_active_by_rate`, `verify_vat_rates_against_db`, `validate_vat_rate`,
`list_active_for_company` n'apparaissent plus, **comme identifiants entiers** (borne de mot : `validate_vat_rate` est
préfixe d'un nom neuf plausible, `validate_vat_rates_at_date`, que la garde ne doit pas relever ; validation P8, L-4),
dans les fichiers `.rs` de `crates/*/src` et `crates/*/tests` — **jamais** dans `crates/kesh-db/migrations/`
(validation P7, M-1 : le commentaire de `20260613000001_vat_rates_crud.sql:23` cite `list_active_for_company` ; une
migration appliquée ne se modifie pas, pas même un commentaire, P8 ; cette occurrence reste, c'est un fait historique) (validation P3, M-3 : **hors du fichier de la garde**, qui les écrit en toutes lettres — elle s'exclut par son chemin, ou compose les noms par concaténation — et sa sonde prouve que le même nom dans un autre fichier est relevé ; sans cela la garde rougit sur elle-même ou passe à vide). Dans `vat_rates.rs`, les fonctions de lecture non datées restantes sont listées au doc-comment du
module avec leur motif : `list_all_by_company` (vue historique `?history=true`, export global — la sauvegarde ne
l'appelle pas, elle parcourt les tables, validation P6, L-4), `find_by_id_for_company` et
`has_overlap_in_category` (CRUD admin), plus celles que le T0 y déplace depuis `vat_codes` (existence d'une clé
avant installation, existence d'une catégorie ; validation P8, L-3). Les appelants de **`vat_rates::list_all_by_company`** (le nom nu est celui de vingt-cinq autres dépôts : le motif
est la forme **qualifiée** `vat_rates::list_all_by_company`, plus un `use …vat_rates::list_all_by_company` qui
l'importerait nu — validation P7, L-2) dans `crates/*/src` forment une liste
close à **deux** entrées (`routes/vat.rs`, `exports/global.rs` à `fb291efc2`), que la garde contrôle avec la même sonde
« entrée sans cible » (validation P6, M-1 : sans elle, une route pourrait relire toute la table et refiltrer en Rust,
comme le fait la branche de tva1-1a). La garde rougit sur un site neuf.
La garde frontend de la mère (liste close des fichiers qui appellent `listVatRates(` / `getVatRates(`, argument de date) est à tva1-2b, AC-8.

**AC-13 — #395.** La PR de l'epic porte `closes #395` ; le commentaire de clôture dit la limite : les factures
fournisseur et l'assistant d'achat ne sont pas encore contrôlés côté serveur (TVA-5.5, #396 a) ; leurs listes sont
datées (tva1-2b).

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [x] **T0 — Étape 0** : partir de `epic/tva-1-codes` après la fusion de tva1-1a ; relire au code chaque ligne citée
  (elles valent à `fb291efc2`, sans tva1-1a) et la forme du filtre de `?date=` de tva1-1a (filtre Rust dans la route sur sa branche, AC-1) ; écart déclaré au Change Log, ligne
  lue citée. Recensement des tests Rust qui rougiront, temps 1 et 2 (Pièges, *Recensement exécutable*) ; le temps 3 se
  joue à la fin de T4.
- [x] **T1 — Dépôt** (AC-1, AC-12) : tests de la fonction de contrôle et réécriture de
  `vat_rates_repository.rs:102-165` (rouges), tests de la fonction de liste datée (deux portées) et reprise des tests de
  `list_active_for_company` (AC-3), puis prédicat unique, fonction de contrôle, fonction de liste datée, `list_vat_rates`
  passée à celle-ci sans ses deux filtres Rust, retrait de `find_active_by_rate` et de `list_active_for_company`, garde
  d'inventaire (validation P8, L-1 : la liste datée, ajoutée à l'AC-1 en P6, n'avait pas de tâche).
- [x] **T2 — Erreur** (AC-2, AC-9) : test de la réponse (code, `details`, message en fr-CH et repli) d'abord,
  puis variante `DbError`, rendu dans `errors.rs`, clés serveur ×4, trois entrées à la table de G9 (AC-9) ; `cargo
  nextest run -E 'binary(textes_coherents)'`.
- [x] **T3 — Factures** (AC-4, AC-5) : tests d'intégration (rouges), puis routes et contrôle dans
  `validate_invoice`.
- [x] **T4 — Articles et avoirs** (AC-6, AC-7, AC-8) : tests (rouges), puis routes et contrôle dans
  `create_credit_note` ; non-régression fournisseur. Relevé dynamique des tests Rust rouges (temps 3).
- [x] **T5 — Retrait de `kesh-api`** (AC-3) : `vat.rs` nettoyé, tests directs et commentaires suivis ; `grep -rnw
  (mots entiers, validation P8, L-4) "find_active_by_rate\|verify_vat_rates_against_db\|validate_vat_rate\|VAT_REJECTED_MSG\|list_active_for_company" crates/ frontend/ docs/` vide
  **hors `crates/kesh-db/migrations/`** (`--exclude-dir=migrations` : le commentaire de
  `20260613000001_vat_rates_crud.sql:23` reste, migration appliquée, P8 — validation P7, M-1 ; la modifier ferait
  refuser le démarrage de toute base existante) et (hors historique daté des fiches, hors `docs/known-failures.md` et `docs/change_request.md`, archivés et jamais mis à jour — le premier porte `validate_vat_rate` à la ligne 62, validation P3, M-3 — et hors le fichier de la garde de l'AC-12).
- [x] **T6 — Documentation** (AC-10, AC-13) : `docs/api-external.md` ; `cargo nextest run -E
  'binary(textes_coherents)'`.
- [x] **T7 — Gates** (consignes communes) : nextest **complète** (la story touche `kesh-db`), `cargo fmt` et clippy ;
  ne déclarer que ce qui a tourné, avec ses chiffres. Le gate frontend et l'E2E sont ceux de tva1-2b (la story ne touche
  pas le frontend ; une régression d'E2E causée par le serveur — par exemple `fiscal-years.spec.ts:289` — se voit à
  2b, avec laquelle 2a est publiée).

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

**Appelants des accès aux taux** (`grep -rn "find_active_by_rate\|verify_vat_rates_against_db\|find_for_category_at_date\|list_active_for_company\|validate_vat_rate" crates/ --include=*.rs`) :

| Site | Ce qu'il fait | Devient |
|---|---|---|
| `kesh-db/src/repositories/vat_rates.rs:49` `list_active_for_company` | actifs, sans date | **retirée**, fonction de liste datée de `vat_rates.rs` (AC-1) |
| `vat_rates.rs:65` `find_active_by_rate` | actif par valeur, sans date | **retirée** (AC-1) |
| `vat_rates.rs:89` `find_for_category_at_date` | daté, appelé en tests seulement | prédicat partagé (AC-1) |
| `kesh-api/src/routes/vat.rs:59` `validate_vat_rate` | aucun appelant | **retirée** |
| `vat.rs:79-110` `verify_vat_rates_against_db` | SQL non daté écrit dans la route | **retirée** (AC-3) |
| `vat.rs:177` `list_vat_rates` | `GET /vat-rates` | `?date=` et filtre par défaut de tva1-1a (filtres Rust, `vat.rs:189-201` sur sa branche) ; appelle la fonction de liste datée de `vat_rates.rs`, perd ses filtres Rust (AC-1 ; validation P8, L-2) |
| `routes/invoices.rs:791` (création), `:894` (modification) | contrôle non daté | AC-4 |
| `routes/products.rs:388` (création), `:416` (modification) | contrôle non daté | AC-6 |
| `repositories/invoices.rs:2197` `validate_invoice` | **aucun** contrôle de taux | AC-5 |
| `repositories/credit_notes.rs:366` `create_credit_note` | **aucun** contrôle de taux (lignes recopiées) | AC-7 |
| `routes/supplier_invoices.rs`, `imported_supplier_invoices.rs` | bornes 0-100 seulement | inchangés (AC-8, TVA-5.5) |
| tests : `kesh-db/tests/vat_rates_repository.rs:49-520`, `kesh-api/tests/vat_rates_e2e.rs:306-390`, `:636`, `:666`, `idor_multi_tenant_e2e.rs:208` | | suivis (AC-1, AC-3) |

Lectures SQL de `vat_rates` hors du dépôt, hors commentaires et hors modules de test : `vat.rs:96` seul (retirée) ; `test_fixtures.rs:971` est un compte dans `mod tests` (`:732`), hors du champ de la garde de l'AC-12 (validation P3, M-2 ; « AC-17 », numéro de la mère, corrigé en validation P8, L-2). Les
`INSERT` de `test_fixtures.rs:203`, `:357` et `post_restore.rs:1650` sont des écritures, hors de la garde de l'AC-12.

**Autres écrivains de documents** (`grep -rn "invoices::create(\|invoices::validate_invoice(\|credit_notes::create_credit_note(" crates`) :
`kesh-seed/src/pieges.rs:569-590` (fixture MCP : facture à 0 % datée du jour, validée — passe le contrôle de l'AC-5
puisque `exempt` 0.00 est valide dès 2024) ; `kesh-db/src/backup.rs:2528` (test, facture datée 2026-04-14, brouillon).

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
     datée ; recompté à la validation P6, L-2 : `audit-log.spec.ts` est un faux positif, relevé par une date de filtre
     `'2000-01-01'` (`:119`) et le test-id `homepage-card-open-invoices` (`:151`) ; croisé avec
     `/api/v1/(invoices|credit-notes|products)`, la même expression n'en rend que deux. La fiche 2b, qui écrit « deux »
     et « `audit-log.spec.ts` ne portant aucune date d'avant 2024 », se trompe sur ce second point) ;
     Vitest : `grep -rln "getVatRates\|listVatRates\|désactivé)" frontend/src --include=*.test.ts` (le bloc #882
     d`InvoiceForm.test.ts` et les mocks sans argument, tva1-2b, AC-7). Le résultat trié va au Change Log, fichier par fichier.
  2. **Ligne de base** : au T0, avant la première ligne de code, la nextest complète de la branche (place indiquée
     au prompt de développement) donne la liste des tests rouges **hors story**.
  3. **Dynamique, exhaustif** : au T4 (contrôles des factures, articles et avoirs en place, aucun test existant encore
     corrigé), une nextest complète ; les tests rouges dont la sortie porte `VAT_RATE_NOT_VALID_AT_DATE` ou
     `VatRatesNotValidAtDate`, hors ligne de base, **sont** l'inventaire — le grep n'en est qu'une estimation. Tout
     test rouge de ce relevé absent du relevé statique est écrit au Change Log (il dit ce que le grep a manqué). Même
     geste pour Vitest et l'E2E partiel : tva1-2b.
- **Tests existants à un taux hors de la fixture, daté d'aujourd'hui** (validation P1, M-1) : le piège ne tient pas
  qu'aux dates anciennes ; il tient à la **paire taux × date** contre les taux de 2024 de la fixture (8,10, 3,80, 2,60,
  0,00). Quatre sites créent puis **valident au dépôt** (`invoices::validate_invoice`, sans passer par la route) une
  facture **datée de 2026 à 7,70** — taux échu depuis 2024 — et rougiront à l'AC-5 : `pdf_avant_apres_e2e.rs:253-262`
  (`PIECE_A` à 7,70, `:269`, `PIECE_B` à 7,70 et 2,60, `:271-274`, montées dans `derouler`, `:284-288`, puis l'avoir de
  `PIECE_B`, `:289`),
  `company_address_e2e.rs:214-232`, `invoice_pdf_e2e.rs:189-217` et `:276-285`. **Le premier ne se corrige pas en
  changeant le taux** (validation P5, M-1) : c'est un test de **non-régression de PDF** dont les références
  (`crates/kesh-api/tests/fixtures/avant-0.20.0/{a,b,d}-*.empreinte`) sont l'empreinte du **texte dessiné** par le code
  de la 0.19.0 (`crates/kesh-qrbill/src/empreinte.rs`, condensat des opérations de contenu, montants et taux compris) ;
  reprendre `PIECE_A` et `PIECE_B` à 8,10 change les montants dessinés, donc rougit trois références que **rien ne
  peut recapturer** sur le code courant (`ecrire_sans_ecraser` refuse d'écraser, et la capture se fait sur le commit de
  la 0.19.0 : en-tête du fichier). La correction est dans `seed()` du test (`pdf_avant_apres_e2e.rs:176`) : il **déclare
  lui-même** le taux de ses pièces, par un `INSERT INTO vat_rates` direct d'un 7,70 de catégorie `custom`,
  `valid_from = 2018-01-01`, `valid_to` absente, valide aux dates des pièces (2026-04-14 et 2026-04-20) ; les pièces,
  leur ordre, leurs dates et les identifiants des pièces ne changent pas (`vat_rates` a son propre compteur), les
  références restent égales, et le test dit en tête pourquoi (choix C-2-15 du registre). Ce n'est pas un affaiblissement
  du contrôle : l'`INSERT` est celui d'un test de rendu, qui n'éprouve pas le taux. Les trois autres sites n'ont pas de
  référence : les reprendre à 8,10 **après avoir relu** que leurs assertions ne lisent ni le taux ni un montant qui en
  découle. Inventaire à
  T0, au-delà des dates : `grep -rnE "dec!\(7\.70\)|vat_rate: dec!\((19|20|5)" crates/*/tests` croisé avec les appelants de
  `validate_invoice` / `create_credit_note` (68 fichiers à `fb291efc2`, `grep -rlE "validate_invoice|create_credit_note"
  crates/*/tests crates/*/src`, périmètre : tests et sources de tous les crates, 44 avec la parenthèse d'appel ; recompté
  à la validation P5) ; les tests qui ne valident pas (fixtures `INSERT INTO invoice_lines`, `qrbill`) ne sont pas
  touchés. **Troisième classe, ni date ni taux** (validation P5, L-6) : les tests dont la **société n'a aucun taux**
  en `vat_rates` — `validate_invoice` et `create_credit_note` ne contrôlaient aucun taux, une société montée à la main
  (et non par `seed_accounting_company`) y validait donc des factures à 0 % : `crates/kesh-api/tests/reports_e2e.rs:1591-1666`
  (société de `create_company`, `:145`, validée par `invoices::validate_invoice` à 0 %, aucun taux, aucune date
  ancienne) rougira à l'AC-5, et le grep des dates comme celui des taux ne le voient pas. Relevé : les fichiers de la
  liste ci-dessus dont la société ne vient pas de `seed_accounting_company`, `seed_demo` ou `seed_default_swiss_rates`
  (`grep -L`) ; correction : y poser les quatre taux 2024 par `vat_rates::seed_default_swiss_rates`, jamais en
  affaiblissant le contrôle ; le relevé dynamique (temps 3) reste le filet qui les attrape tous.
- **Le contrôle dans la transaction** (AC-5, AC-7) se fait avec l'exécuteur de la transaction (`&mut *tx`), pas avec
  le pool : sous REPEATABLE READ, une lecture hors transaction ne voit pas le même état.
- **Le message dit la date du jugement** : pour un avoir, la date de la **facture**, non celle de l'avoir.
- **Ordre des refus de la validation** : le contrôle de capacité du PDF reste avant la transaction ; un test fixe
  l'ordre relatif PDF / taux.
- **`Decimal` scale-invariant** : `8.1`, `8.10`, `8.100` sont un seul taux (MariaDB `DECIMAL(5,2)` et
  `BTreeSet<Decimal>`) ; les taux refusés s'écrivent à deux décimales au moins dans `details`, normalisés (sans arrondi
  au-delà : AC-2, validation P7, L-3, et P8, L-5 ; un test : `8.101` refusé, écrit `8.101` ; `8.1` envoyé sur une
  facture datée de 2023, refusé, écrit `8.10`).
- **Ordre taux / statut au `PUT`** (validation P7, L-4) : `update_invoice` contrôle les taux **avant** le statut
  (`invoices.rs:894`, comme aujourd'hui pour un taux inconnu) ; un `PUT` sur une facture déjà validée à un taux hors de
  sa date rend donc `400 VAT_RATE_NOT_VALID_AT_DATE` et non `409 ILLEGAL_STATE_TRANSITION`. Ordre conservé, un test
  le constate.
- **Chemins de création** (validation P1, relevé fait) : factures et avoirs ne naissent que des routes
  `POST /invoices`, `PUT /invoices/{id}`, la validation et `POST /credit-notes` (API externe comprise : mêmes routes) et
  de la fixture `kesh-seed/pieges.rs` ; le serveur MCP n'écrit aucune pièce ; aucune facture récurrente ni duplication
  n'existe (`grep -rniE "recurr|duplicat" crates/*/src/routes/invoices.rs` vide) ; l'import de pièces ne crée que des
  factures fournisseur (AC-8). Un chemin neuf devrait passer par la fonction de contrôle de l'AC-1.
- **Fichiers communs** avec tva1-1a (`vat_rates.rs`, `routes/vat.rs`) : la story part après sa fusion ; avec tva1-3
  (catalogues, manuel, `docs/api-external.md`) : bloc propre, union à la fusion ; `sitesTotal` recompté.

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, entrées **C-2-1 à C-2-5, C-2-7, C-2-8** :
prédicat daté unique et lecture de « seul accès » (C-2-1) ; avoir à la date de la facture créditée (C-2-2) ; article
« non échu au jour de Zurich » (C-2-3) ; contrôle de la validation et de l'avoir dans la transaction (C-2-4) ; code
d'erreur unique (C-2-5) ; article contrôlé à chaque modification (C-2-7) ; aucune garde serveur côté fournisseur
(C-2-8) ; le test de non-régression de PDF déclare son propre taux (C-2-15, validation P5). Le registre porte aussi
C-2-14 (le découpage). Les choix d'écran (C-2-6, C-2-9 à C-2-13) sont à tva1-2b.

### Cohérence avec tva1-3

tva1-3 règle l'assujettissement et la méthode par année ; cette story n'en lit rien : un taux se juge à la date, quel
que soit le réglage (une société non assujettie peut facturer à 0 % ; le refus d'un taux non nul hors assujettissement
n'appartient pas à TVA-1). Aucun fichier de code commun hors catalogues.

### Project Structure Notes

Fichiers neufs : `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`, la garde de l'AC-12 (fichier de test neuf ou ajout à
un test de garde existant). Modifiés : ceux de la table ci-dessus, `crates/kesh-db/src/errors.rs`,
`crates/kesh-api/src/errors.rs`, catalogues ×4 (trois clés), `crates/kesh-api/tests/textes_coherents.rs` (table de
G9, AC-9), les tests Rust repris (Pièges), `docs/api-external.md`.

### References

- Conception finale de la TVA opposable (hors dépôt) : § 1.1 *Les taux*, § 1.6, § 9.2 (ligne TVA-1), § 12 (ligne 1.2).
- Issue #395 (relevé des issues TVA, hors dépôt) ; #396 a (TVA-5.5).
- Fiche `81-1a-codes-tva-serveur.md` (AC-7, AC-12) et registre (C-1-16, C-1-17, C-1-18, Q-1-3).
- Fiche mère `81-2-taux-a-la-date.md` (statut `split`) ; fille `81-2b-taux-a-la-date-ecrans.md`.
- `CLAUDE.md` : *Review Iteration Rule* (inventaire des sites non résolus), *Test Locally First*.

## Notes de version

- ⚠️ **API — taux de TVA contrôlé à la date** : la création et la modification d'une facture, sa validation, la
  création d'un avoir et l'enregistrement d'un article refusent un taux de TVA qui n'est pas en vigueur à la date du
  document (à la date de la facture créditée pour un avoir ; aujourd'hui ou plus tard pour un article) :
  `400 VAT_RATE_NOT_VALID_AT_DATE`, détails `date`, `rates`, `basis`. Un taux actif à une autre date était accepté ;
  un taux inconnu rendait `400 VALIDATION_ERROR`, il rend désormais ce code (#395).
- **Brouillons anciens** : un brouillon de facture enregistré avant la mise à jour à un taux hors de sa date se rouvre
  avec ce taux marqué « non valide au … » (écrans, tva1-2b) et ne se valide qu'une fois le taux corrigé.
- **Avoirs** : un avoir reprend les taux de la facture et les juge à la date de la facture ; il est refusé si l'un
  d'eux n'y était pas en vigueur ou a été **désactivé** depuis. Désactiver un taux employé par des factures validées
  empêche donc leurs avoirs ; la réactivation ne se fait que par l'API (`PUT /api/v1/vat-rates/{id}`, `active: true`),
  avec le jeton de session d'un Administrateur : une clé d'API n'a pas accès à cette route. La réactivation est
  elle-même refusée (`400 VALIDATION_ERROR`, chevauchement) si un autre taux actif de la catégorie couvre déjà la
  période du taux (validation P7, L-6). Cette route remplace le
  taux en entier : renvoyez son libellé (`label`), sa fin de validité (`validTo`) et sa `version` actuels, lus par
  `GET /vat-rates?history=true` — un `validTo` omis rend le taux valide sans fin.
- Limite : les factures fournisseur ne sont pas encore contrôlées côté serveur (à venir avec les documents codés).
- Limite : le taux se juge à la **date de la facture** ; une prestation effectuée avant un changement de taux et
  facturée après ne peut pas porter l'ancien taux (Q-2-3).
- Les notes sur les listes de taux datées des formulaires sont à tva1-2b ; les deux stories se publient ensemble.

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
  le jeu suisse ne réinstalle pas une clé `(company_id, rate, valid_from)` existante ; seule l'API la rétablit — et
  **par une requête d'Administrateur en session** : `PUT /vat-rates/{id}` est une route d'administration, fermée aux
  clés d'API (`403 API_KEY_ADMIN_FORBIDDEN`), sans geste d'écran (validation P5, M-2) : le remède réel d'un comptable
  est de demander à un administrateur de forger une requête — qui **remplace tout** le taux : un `validTo` omis le
  rend valide sans fin (validation P6, M-2), d'où un remède qui, mal joué, rouvre le défaut que la story ferme ;
  (b) l'abandon de créance de la même facture (`POST /invoices/{id}/write-off`, TVA ventilée par ses taux) n'est pas
  contrôlé : l'avoir refusé et l'abandon accepté coexistent ; (c) si le mainteneur retient la recommandation de la
  P1, l'AC-7 se réduit à aucun contrôle (et une trace d'audit), la clé `error-vat-rate-not-valid-at-invoice-date` et
  la valeur `invoiceDate` de `basis` disparaissent — réversible avant publication ; (d) (validation P8, L-6) la
  réactivation est refusée pour chevauchement si un autre taux actif de la catégorie couvre la période — un taux
  désactivé puis remplacé — : il ne reste alors qu'un taux daté sous une autre catégorie, à un `valid_from` autre que
  celui du taux désactivé (clé unique `(company_id, rate, valid_from)`).
- **Q-2-3** (validation P2, M-6) — **Prestation antérieure à un changement de taux, facturée après.** La conception
  juge le taux « à la date du document » (§ 9.2, § 12), et la fiche suit : une facture datée du 2024-01-10 pour une
  prestation de décembre 2023 à 7,7 % est **refusée**. Or le taux applicable est celui du **moment de la prestation**,
  non de la facture, aux changements de taux (régime transitoire, art. 115 LTVA, et l'Info TVA de l'AFC sur le
  relèvement des taux au 1er janvier 2024 ; ⚠️ **à confirmer**, `droit-tva.md` ne traite pas ce point et ne le cite
  pas). Kesh n'a pas de date de prestation sur ses factures ; le seul contournement serait d'antidater la facture.
  *Proposition suivie* : celle de la conception (refus à la date de la facture), la limite écrite au manuel (tva1-2b, AC-6) et
  aux notes de version. Alternatives au mainteneur : un champ « date de la prestation » qui jugerait le taux (TVA-5,
  documents codés) ; ou un avertissement, et non un refus, pour un taux valide dans les douze mois qui précèdent la
  date (principe 0.5 de la conception : « avertit sur le discutable »), écrit à l'audit.
- **Q-2-2** — Les brouillons existants à un taux hors date sont refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, la note de version le dit.

- **Q-2-4** (découpage, 2026-12-03) — Dérogation à la borne de six stories d'un epic de correction : l'epic TVA-1
  compte huit stories avec le découpage de tva1-2 en 2a et 2b. *Proposition suivie* : découpage maintenu (règle de
  splitting préventif, recyclage aux passes P3 et P4 côté écrans) ; le mainteneur tranche.

## Dev Agent Record

### Agent Model Used

L'agent de développement (passe de développement, modèle A), skill `bmad-dev-story`, mode non interactif.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/tva1/tva12/` : `baseline.log` (ligne de base, T0), `rouge.log`
(tests neufs avant les contrôles de la validation et de l'avoir), `temps3.log` et `temps3-inventaire.txt`
(relevé dynamique, temps 3), `temps1-statique.txt`, `temps1-taux.txt` (relevé statique, temps 1), `cible1.log`
(gate ciblé après reprise), `final.log` (nextest complète au dernier commit de code), `final-front/`, `e2e-final/`,
`clippy*.log`.

### Completion Notes List

- **Accès daté unique (AC-1)** : `repositories/vat_rates.rs` porte `PorteeTaux` (`ALaDate`, `NonEchuAu`), les deux
  formes du prédicat écrites une fois (`PREDICAT_A_LA_DATE`, `PREDICAT_NON_ECHU_AU`), la liste datée
  `list_valid_for_company`, le contrôle `rates_not_valid` (dédupliqué par `BTreeSet<Decimal>`, une requête
  `SELECT DISTINCT rate … rate IN (…)`, liste vide sans requête, refusés croissants), `ensure_rates_valid` (le refus) et
  `rates_of_priced_lines` (collecte des lignes chiffrées côté dépôt). `find_for_category_at_date` emploie le même
  prédicat. `find_active_by_rate` et `list_active_for_company` sont retirées ; `list_vat_rates` appelle la liste
  datée et perd ses deux filtres Rust (tests de `?date=` et du filtre par défaut de tva1-1a verts sans modification).
  Les deux SQL de tva1-1a hors du dépôt sont déplacés dans `vat_rates.rs` (`key_exists_in_tx`,
  `canonical_category_in_tx`), listés au doc-comment du module avec les autres lectures non datées.
- **Refus (AC-2, AC-9)** : `DbError::VatRatesNotValidAtDate { date, rates, basis }` (`VatRateBasis`), code
  `VAT_RATE_NOT_VALID_AT_DATE` (`error_code()`), rendu `400` par `vat_rate_not_valid_at_date_response`
  (`details { date, rates, basis }`, taux normalisés par `kesh_db::errors::taux_affiche` : au moins deux décimales,
  sans arrondi), trois messages dans les quatre catalogues, trois entrées à la table G9.
- **Contrôles (AC-4 à AC-7)** : création et modification de facture (`controler_les_taux`, date reçue, avant le
  statut), validation (étape « (2 taux) » dans la transaction, avant « (2 ter) »), avoir (étape « (2 bis) », date de
  la facture créditée, avant les réglages), articles (`controler_le_taux`, `NonEchuAu(jour de Zurich)`, à chaque
  enregistrement). Doc-comments *Ordre des locks* de la validation et de l'avoir complétés. Factures fournisseur
  inchangées (AC-8, test de non-régression).
- **Retrait (AC-3, T5)** : `validate_vat_rate`, `verify_vat_rates_against_db`, `VAT_REJECTED_MSG` retirés ;
  doc-comment de tête de `routes/vat.rs` réécrit ; commentaires et tests directs suivis. Grep de T5 (mots entiers,
  `crates/ frontend/src frontend/tests docs/`, hors migrations, fichiers archivés et garde) : vide.
- **Garde d'inventaire (AC-12)** : `crates/kesh-api/tests/vat_rates_acces_garde.rs`, trois assertions (SQL sur
  `vat_rates` hors du dépôt, liste close vide ; noms retirés en mots entiers dans `src` et `tests` ; appelants de
  `vat_rates::list_all_by_company`, liste close de deux), huit fonctions de sondes, angle mort écrit en tête.
- **Contrat (AC-10)** : `docs/api-external.md`, section « Le taux de TVA à la date du document », ligne au § 10,
  note ¹ᵇ, phrase du § *Lignes*. Notes de version : celles de la fiche, inchangées sauf l'écart E-1 ci-dessous.
- **Tests** (attributs `#[test]` / `#[sqlx::test]` comptés dans les fichiers, de `0beb5ca3f` au dernier commit) :
  `crates/kesh-db/tests/vat_rates_at_date.rs` 11, `crates/kesh-api/tests/vat_rate_at_date_e2e.rs` 11, garde 11
  (3 assertions, 8 sondes) ; reprises : `vat_rates_repository.rs` (5 tests du contrôle au lieu des 4 de l'accès
  retiré, 2 renommés) et `vat_rates_e2e.rs` (7 tests directs sur le contrôle).
- **Écarts à la fiche** :
  - **E-1** (C-2a-dev-8) — les messages ne citent pas « Paramètres → Codes TVA » : la garde G3-bis
    (`kesh-i18n/src/loader.rs`, `les_chemins_cites_aux_catalogues_existent`) refuse un chemin d'écran qui n'existe
    pas, et l'écran est à tva1-1b ; ils disent « l’administrateur installe le jeu suisse de codes TVA, qui en pose les
    taux ». À rétablir par tva1-1b si l'écran le justifie.
  - **E-2** — la méthode de la portée s'appelle `jour()`, non `date()` : la garde `date_du_jour_garde.rs` relève
    toute méthode `date` sans argument.
  - **E-3** — `services_motif.rs` (AC12 (iii)) : l'inventaire de `routes/invoices.rs` passe à 17 `async fn`, l'aide
    `controler_les_taux` y entre (elle remplace l'appel au module `vat`).
  - **E-4** (C-2a-dev-7) — reprise des tests rougis : au-delà de `pdf_avant_apres_e2e` (C-2-15), quatre fichiers
    déclarent un taux `custom` au lieu de changer leurs dates ou leurs montants ; `invoices_validate_vat` change le
    taux normal par un taux daté.
  - **E-5** — aucun manuel ni capture : la fiche n'en prescrit pas (manuel à tva1-2b, AC-6 ; aucun contrôle visible).
- **Ordre des refus de la validation** constaté par test (AC-11 (iii)) : capacité du PDF d'abord, puis taux.
- **Dette acceptée** (AC-5) : la lecture des taux est sans verrou ; une désactivation commitée entre la lecture et
  le commit de la validation peut passer (fenêtre de la milliseconde, même dette que le projet archivé, 19-4). Pas
  d'issue tant que rien ne la rend observable.

### File List

- `crates/kesh-db/src/errors.rs`
- `crates/kesh-db/src/repositories/vat_rates.rs`
- `crates/kesh-db/src/repositories/vat_codes.rs`
- `crates/kesh-db/src/repositories/invoices.rs`
- `crates/kesh-db/src/repositories/credit_notes.rs`
- `crates/kesh-db/src/test_fixtures.rs`
- `crates/kesh-db/tests/vat_rates_at_date.rs` (neuf)
- `crates/kesh-db/tests/vat_rates_repository.rs`
- `crates/kesh-db/tests/invoice_ttc_parity.rs`
- `crates/kesh-db/tests/invoices_validate_vat.rs`
- `crates/kesh-db/tests/lettering_documents_backfill.rs`
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/src/routes/vat.rs`
- `crates/kesh-api/src/routes/vat_codes.rs`
- `crates/kesh-api/src/routes/invoices.rs`
- `crates/kesh-api/src/routes/products.rs`
- `crates/kesh-api/tests/vat_rate_at_date_e2e.rs` (neuf)
- `crates/kesh-api/tests/vat_rates_acces_garde.rs` (neuf)
- `crates/kesh-api/tests/vat_rates_e2e.rs`
- `crates/kesh-api/tests/idor_multi_tenant_e2e.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-api/tests/services_motif.rs`
- `crates/kesh-api/tests/services_rollout.rs`
- `crates/kesh-api/tests/admin_full_import_e2e.rs`
- `crates/kesh-api/tests/company_address_e2e.rs`
- `crates/kesh-api/tests/invoice_line_types_e2e.rs`
- `crates/kesh-api/tests/invoice_pdf_e2e.rs`
- `crates/kesh-api/tests/pdf_avant_apres_e2e.rs`
- `crates/kesh-api/tests/reports_e2e.rs`
- `crates/kesh-api/tests/vat_report_e2e.rs`
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/api-external.md`
- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`
- `_bmad-output/implementation-artifacts/81-2a-taux-a-la-date-serveur.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Change Log

- 2026-12-03 — **Historique de validation : passes P1 à P4 sur la fiche mère** `81-2-taux-a-la-date.md`, quatre
  passes, rapports `tva1-2-validate-p1.md` à `-p4.md` (hors dépôt) : P1 (modèle A) 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW ;
  P2 (modèle B) 0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW ; P3 (modèle A) 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW ; P4 (modèle B)
  0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW (décomptes avant remédiation). Tous les findings sont remédiés dans la fiche
  mère ; ceux qui concernent le serveur (M-1 de la P1 sur les tests à 7,70 daté de 2026, M-2 de la P1 sur l'art. 41 et le
  remède du refus d'avoir, M-1 et M-6 de la P2 sur l'avoir et Q-2-3, M-5 de la P2 sur le recensement des tests, M-2 et
  M-3 de la P3 sur la garde d'inventaire et le grep de retrait, L-4 et L-8 sur l'ordre des refus et les blocs *Ordre des
  locks*) sont repris ici. Les MEDIUM des passes P3 et P4 sont nés des remédiations précédentes et tous côté écrans
  (recyclage) ; le côté serveur n'a produit aucun MEDIUM aux passes P3 et P4.
- 2026-12-03 — **Découpage (2026-12-03)** de la fiche mère `tva1-2` (statut `split`) en tva1-2a (serveur) et tva1-2b
  (écrans), décision de l'orchestrateur (registre C-2-14 ; règle de splitting préventif du `CLAUDE.md` : non-convergence
  de sévérité aux P3 et P4, MEDIUM → MEDIUM, défauts nés des remédiations, côté écrans). Cette fille reprend
  les AC-1 à AC-8 de la mère inchangés, les parties serveur des AC-13, AC-14, AC-16, AC-17 et l'AC-18 (correspondance en
  tête). **3 modules** (`kesh-db`, `kesh-api`, `kesh-i18n`). Statut `drafted`, la validation de la fille repart à zéro
  (passe P1 sur cette fiche : modèle différent de P4, à définir par l'orchestrateur).
- 2026-12-03 — **Validation P5** (première passe sur cette fiche fille ; numérotation continue après les quatre passes
  de la mère). **0 CRITICAL, 0 HIGH, 3 MEDIUM, 8 LOW** avant remédiation (rapport
  `tva1-2a-validate-p5.md`, hors dépôt). Fidélité du découpage : AC-1 à AC-8 de la mère reprises à l'identique (diff
  texte : seuls les renvois d'AC changent), rien de perdu, rien de doublé sauf Q-2-2 et Q-2-3, recopiées dans 2b (L-7,
  signalé, 2b non touchée). Remédié : M-1 (le test de non-régression de PDF `pdf_avant_apres_e2e.rs` ne se reprend pas
  à 8,10, ses références `avant-0.20.0` étant l'empreinte du texte dessiné par la 0.19.0 : il déclare son propre
  taux, C-2-15) ; M-2 (la réactivation d'un taux est une route d'administration fermée aux clés d'API, sans geste
  d'écran : message, AC-7, notes de version, Q-2-1 et registre le disent) ; M-3 (motif de la garde de l'AC-12 :
  apostrophes inverses et nom qualifié, angle mort des noms de table composés à l'exécution écrit) ; L-1 (« devises
  étrangères » : aucune devise sur une facture) ; L-2 (68 fichiers, non « une quarantaine ») ; L-3 (messages de
  l'avoir et de l'article : accord en nombre, « échu » faux pour un taux inconnu) ; L-4 (trois tests ajoutés à
  l'AC-11 : taux inconnu, trois cas distincts, ordre PDF / taux) ; L-5 (arm de `DbError::error_code()`) ; L-6
  (troisième classe de tests rouges : société sans taux, `reports_e2e.rs:1591-1666`) ; L-8 (dépendance textuelle à
  l'écran *Codes TVA* de tva1-1b). Symptômes grepés sur la fiche et le registre après chaque patch (« par l'API »,
  « échu », « quarantaine », « devises », « 8,10 » des tests). Prémisses relues au code (`fb291efc2`), ligne citée
  au rapport : lignes de l'AC-3, AC-4, AC-5, AC-7, de la garde de l'AC-12 et de `docs/api-external.md` exactes.
- 2026-12-03 — **Validation P6** (passe complète, contexte frais). **0 CRITICAL, 0 HIGH, 3 MEDIUM, 5 LOW** avant
  remédiation (rapport `tva1-2a-validate-p6.md`, hors dépôt). Remédié : M-1 (tva1-1a, sur sa branche `724150101`, ne
  crée aucune liste datée en SQL : elle filtre en Rust dans `list_vat_rates` après `list_active_for_company` ; l'AC-1
  fait écrire la liste datée dans `vat_rates.rs`, retirer les deux filtres de la route et `list_active_for_company` ;
  la garde de l'AC-12 ajoute ce nom aux retirés et ferme la liste des appelants de `list_all_by_company` ; registre
  C-2-1 complété) ; M-2 (`PUT /vat-rates/{id}` remplace tout le taux : une réactivation par `active: true` seul efface
  `validTo` et peut rendre un taux échu valide sans fin — message, AC-7, AC-11, notes de version, Q-2-1 et registre
  disent de renvoyer libellé, fin de validité et version ; le manuel de 2b, AC-6, doit le dire aussi) ; M-3 (le
  message de l'avoir portait `{id}` et des apostrophes inverses, non écrivables tels quels en Fluent ni dans le repli ;
  la table fermée de G9 n'était pas nommée : AC-9 et T2 y font entrer les trois clés avec `{ $date }` et
  `{ $rates }`) ; L-1 (`api-external.md:629`, « taux de TVA actifs ») ; L-2 (recensement E2E : la commande de la
  fiche rend bien trois fichiers, `audit-log` en faux positif — le report « deux » de la P5 de 2b n'est vrai que
  croisé avec `/api/v1/…`, et 2b se trompe en disant `audit-log.spec.ts` sans date d'avant 2024, `:119`) ; L-3 (site
  connu de la liste close : `vat_codes.rs:461` sur la branche de tva1-1a) ; L-4 (`list_all_by_company` n'est pas
  appelé par la sauvegarde) ; L-5 (bornes 0-100 des factures fournisseur : `repositories/supplier_invoices.rs:413`).
  Prémisses de la P5 relues au code : `pdf_avant_apres_e2e.rs` (`:176`, `:269-289`, dates 2026-04-14 et 2026-04-20,
  aucun fichier de rendu ne lit `vat_rates`) et C-2-15 tiennent ; `lib.rs:357-361`, `api-external.md:241`, `:1645`,
  `:1666-1669` exacts ; motif de la garde AC-12 et son angle mort exacts ; L-1 à L-8 de la P5 tiennent (68 et 44
  fichiers, 25 et 11 recomptés). Symptômes grepés sur la fiche et le registre après chaque patch (« liste datée de
  tva1-1a », `list_active_for_company`, `{id}`, `active: true`, « sauvegarde », « 412-416 »).
- 2026-12-03 — **Validation P7** (passe complète, contexte frais ; la P8 est la dernière permise). **0 CRITICAL, 0
  HIGH, 1 MEDIUM, 5 LOW** avant remédiation (rapport `tva1-2a-validate-p7.md`, hors dépôt). Remédié : M-1 (le grep de
  T5 et la garde de l'AC-12, écrits sur `crates/`, relevaient le commentaire de la migration appliquée
  `20260613000001_vat_rates_crud.sql:23`, qui cite `list_active_for_company` : critère inatteignable, ou migration
  modifiée contre P8 ; périmètre réduit aux `.rs` de `src` et `tests`, migrations exclues) ; L-1 (registre C-2-1 :
  « export, sauvegarde » et « liste datée de tva1-1a » périmés après la P6) ; L-2 (la garde des appelants de
  `list_all_by_company` porte sur la forme qualifiée `vat_rates::…`, le nom nu étant celui de vingt-cinq dépôts) ;
  L-3 (`details.rates` : un taux à plus de deux décimales s'écrit sans arrondi ; test) ; L-4 (ordre taux / statut au
  `PUT`, `400` et non `409` sur une facture validée hors date ; test) ; L-5 (message de l'avoir : remède d'une date
  d'avant 2018 ou d'un taux jamais défini) ; L-6 (la réactivation peut être refusée pour chevauchement : AC-7 et notes
  de version). Prémisses de la P6 relues au code : tva1-1a (`e7abb60c3`) filtre bien en Rust dans `list_vat_rates`
  (`routes/vat.rs:189-201`) ; `list_all_by_company` a deux appelants (`vat.rs:179`, `exports/global.rs:343`) ;
  `vat_codes.rs:461` ; `PUT /vat-rates/{id}` remplace tout (`UpdateVatRateBody`, `has_overlap_in_category`) ; table G9
  fermée (`textes_coherents.rs:921-930`) ; les lignes de l'AC-2 à AC-7 exactes à `fb291efc2`. Symptômes grepés
  (`crates/`, `list_all_by_company`, « deux décimales », « sauvegarde », « liste datée de tva1-1a »).
- 2026-12-03 — **Validation P8** (passe complète, contexte frais ; dernière passe permise). **0 CRITICAL, 0 HIGH, 0
  MEDIUM, 6 LOW** avant remédiation (rapport `tva1-2a-validate-p8.md`, hors dépôt). Prémisses de la P7 relues au code :
  le commentaire de `20260613000001_vat_rates_crud.sql:23` est la seule occurrence des noms retirés hors des `.rs`
  (avec `docs/known-failures.md:62`, exclu) ; `vat_rates::list_all_by_company` n'a que deux appelants qualifiés
  (`routes/vat.rs:168`, `exports/global.rs:336` à `fb291efc2` ; `:179` et `:343` sur la branche de tva1-1a) ;
  `update_invoice` contrôle les taux (`routes/invoices.rs:894`) avant tout accès au statut ; `PUT /vat-rates/{id}`
  refuse le chevauchement (`routes/vat.rs:410-424`) ; aucune borne d'échelle sur `vat_rate` (`routes/invoices.rs:536`,
  `routes/products.rs:387`). Remédié : L-1 (T1 sans la fonction de liste datée ni le retrait de
  `list_active_for_company`) ; L-2 (Dev Notes : ligne `list_vat_rates` périmée depuis la P6, renvoi « AC-17 » de la
  mère) ; L-3 (second site SQL de tva1-1a hors du dépôt, `routes/vat_codes.rs:319`, et fonctions non datées déplacées ;
  registre C-2-1 complété) ; L-4 (garde de l'AC-12 et grep de T5 en mots entiers) ; L-5 (`details.rates` normalisé,
  au moins deux décimales, indépendant de l'ordre des lignes ; test) ; L-6 (réactivation refusée pour chevauchement
  écrite à l'AC-7 — la P7 l'y annonçait sans l'écrire — et remède restant versé à Q-2-1, registre complété).
  Symptômes grepés sur la fiche et le registre (« AC-17 », « deux décimales », `vat_codes.rs`, « chevauch »).
  **À recontrôler au T0** (aucun MEDIUM remédié ici ; prémisses tirées d'une branche non fusionnée) :
  (1) `routes/vat_codes.rs:319` et `repositories/vat_codes.rs:461-462` après la fusion de tva1-1a — sites SQL de
  `vat_rates` hors du dépôt, liste close recalculée ; (2) `routes/vat.rs` de tva1-1a fusionnée — `list_vat_rates`
  filtre toujours en Rust (`:189-201`) et appelle `list_active_for_company` (`:191`), `list_all_by_company` (`:179`) ;
  (3) `routes/vat.rs:410-424` — `update_vat_rate` refuse toujours le chevauchement en `400 VALIDATION_ERROR` et remplace
  tout le taux (`UpdateVatRateBody`, `:225-232`) ; (4) `routes/invoices.rs:894` — le contrôle des taux précède le
  statut (ordre `400` avant `409`) ; (5) aucun identifiant neuf contenant `validate_vat_rate`, `find_active_by_rate`
  ou `list_active_for_company` comme préfixe ne doit être confondu par la garde (mots entiers).
- 2026-12-04 — **Développement** (commits `f60c22ec5` code et tests, `147b436e9` documentation et registre,
  `deb779b1f` retrait d'une aide de test inutilisée — dernier commit de code ; branche partie de `0beb5ca3f`, qui
  porte tva1-1a fusionnée).
  **Étape 0 — recontrôle des cinq points de la P8, lignes lues à `0beb5ca3f`** :
  (1) `routes/vat_codes.rs:347` lit `SELECT category FROM vat_rates WHERE company_id = ? AND category = ? ORDER BY id
  LIMIT 1` (graphie canonique de la catégorie, et non le `SELECT 1 … LIMIT 1` cité à `:319`) ;
  `repositories/vat_codes.rs:462`, `SELECT 1 FROM vat_rates WHERE company_id = ? AND rate = ? AND valid_from = ?
  LIMIT 1`, confirmé — les deux déplacés dans `vat_rates.rs` (C-2a-dev-5), liste close de la garde vide ;
  (2) `routes/vat.rs` après la fusion de tva1-1a : `list_all_by_company` à `:217`, `list_active_for_company` à `:229`,
  filtres Rust à `:233` (`r.valid_from <= date && r.valid_to.is_none_or(|to| date < to)`) et `:239`
  (`r.valid_to.is_none_or(|to| to > aujourd_hui)`) — les numéros de la fiche (`:179`, `:191`, `:189-201`) avaient
  bougé, la forme non ; (3) `update_vat_rate` refuse le chevauchement à `:477-489` (« Un autre taux actif de cette
  catégorie chevauche cette période de validité. », `400 VALIDATION_ERROR`) et remplace tout le taux
  (`UpdateVatRateBody` à `:291`, libellé vide → catégorie à `:465`, `valid_to = body.valid_to`) ; (4)
  `routes/invoices.rs:894`, le contrôle des taux, précède `invoices::update` (`:931`), seul lecteur du statut ; (5)
  `git grep -nE "\b(validate_vat_rate|find_active_by_rate|list_active_for_company|verify_vat_rates_against_db)\w+"`
  à `0beb5ca3f` : seulement six noms de tests de `vat_rates_repository.rs` (`:49`, `:78`, `:102`, `:116`, `:144`,
  `:155`), renommés ; la sonde « mot entier » de la garde le couvre.
  **Recensement des tests rougis** : temps 1 (statique, commandes de la fiche, `temps1-statique.txt`,
  `temps1-taux.txt`) : 27 fichiers par les dates, 9 par les taux, dont une majorité de faux positifs ; temps 2
  (ligne de base, nextest complète au T0, place 1) : **7352 exécutés, 7351 passés, 1 échec**, 20 ignorés — l'échec,
  `dates_bornes_e2e::q_taux_tva_date`, est hors story (le message de `requete()` de tva1-1a, revue P3, ne porte plus
  la plage « 1000 à 9999 » que le test attend ; issue proposée au rapport) ; temps 3 (dynamique, contrôles en place,
  aucun test existant corrigé) : **7386 exécutés, 66 échecs**, dont **57** portant `VatRatesNotValidAtDate` ou
  `VAT_RATE_NOT_VALID_AT_DATE` (inventaire `temps3-inventaire.txt`) : `admin_full_import_e2e` 13,
  `invoice_pdf_e2e` 26, `company_address_e2e` 5, `services_rollout` 3, `lettering_documents_backfill` 3,
  `invoice_ttc_parity` 2, `pdf_avant_apres_e2e`, `reports_e2e`, `vat_report_e2e`, `invoice_line_types_e2e`,
  `invoices_validate_vat` 1 chacun ; et 9 autres : la ligne de base, `date_du_jour_garde` 6 (E-2),
  `services_motif` 1 (E-3), `kesh-i18n` `les_chemins_cites_aux_catalogues_existent` 1 (E-1). **Ce que le grep a
  manqué** : `invoice_line_types_e2e` (refus d'un taux désactivé, code changé), `reports_e2e` et
  `admin_full_import_e2e` (sociétés sans taux, troisième classe), `invoice_ttc_parity` (taux 1 %),
  `vat_report_e2e` (taux 8 %), `invoices_validate_vat` (taux réécrit en place), `lettering_documents_backfill`
  (factures de 2019 et 2022 montées par un module de support) et `services_rollout` relevé par les dates mais
  non par le taux. Corrections : C-2a-dev-7 ; aucune n'affaiblit le contrôle.
  **Tests d'abord** : les tests neufs ont été écrits avant le code de l'AC-1 à l'AC-7 ; ceux de l'AC-1, de l'AC-2 et
  de l'AC-4 ont d'abord rougi par la compilation (fonctions et variante absentes) ; une passe ciblée, le code des
  routes en place mais avant les contrôles de la validation et de l'avoir, a rendu **70 exécutés, 8 échecs** —
  les cinq tests de validation et d'avoir de `kesh-db` et les trois de `kesh-api` (`rouge.log`), verts ensuite.
  **Gates réellement exécutés** : `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D
  warnings` vert (sous mem-guard, env.sh 2) ; gate ciblé après les reprises (`cible1.log`, vingt binaires et
  `kesh-i18n`) : **516 exécutés, 516 passés**, 1 ignoré ; **nextest complète au dernier commit de code**
  (`deb779b1f`, place 1, `final.log`) : **7386 exécutés, 7385 passés, 1 échec — la ligne de base
  `dates_bornes_e2e::q_taux_tva_date`, identique au T0**, 20 ignorés ; gate frontend (`front.sh 2 final-front`) :
  `check` 0 erreur (30 avertissements préexistants), `lint-i18n-ownership` vert, Vitest **6570 passés (371
  fichiers)**, `build` vert ; `cargo clippy` relancé après `deb779b1f` (`clippy3.log`) : vert.
  **E2E partiel** (`e2e.sh 2 e2e-final 3462`, place 1, binaire de `deb779b1f`) — la story ne touche aucune spec ; les
  neuf specs que le serveur atteint par les factures, avoirs, articles et taux : `fiscal-years`,
  `date-filtre-frappe`, `vat-rates`, `vat-rates-form`, `invoices`, `invoice-comment-lines`,
  `product-revenue-account`, `annulations-datees-origine`, `supplier-invoice-draft-cycle` : **63 tests, 62 passés,
  1 échec** — `fiscal-years.spec.ts:282` (« FISCAL_YEAR_INVALID — validateInvoice avec date hors plage »), dont le
  brouillon daté du 1900-01-01 à 8,10 est désormais refusé à la création (`create draft invoice failed: 400`),
  régression annoncée par la fiche (T7, Pièges) et laissée à tva1-2b, publiée avec cette story.
  Écarts à la fiche : E-1 à E-5 du Dev Agent Record. Statut `review`.

### Revue de code P1 (passe complète, modèle A)

**Décompte : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 8 LOW** (deux hors périmètre). Prémisses relues au code avant correction.

- **Corrigés, en un lot (dans le périmètre)** :
  - L-1 : virgule parasite « anlegt,; » retirée aux deux messages de-CH (`messages.ftl`, lignes 4816 et 4817 ; `grep -rnF "anlegt,;"` ensuite : vide).
  - L-2 : le commentaire du verrou de période (24-4c) est recollé à son bras `DbError::PeriodLocked` (`errors.rs`), le bras du taux n'en porte plus.
  - L-3 : ligne `VAT_RATE_NOT_VALID_AT_DATE` ajoutée au tableau des refus de `POST /credit-notes` (`docs/api-external.md`).
  - L-4 : `validate_uses_line_rate_snapshot_immune_to_vat_rates_change` réécrit le taux normal en place à 9.00 et déclare 8.10 sous `custom` (`declare_custom_vat_rate`) : une lecture par catégorie rendrait 90.00, le test ne passe que sur l'instantané de la ligne.
  - L-5 : la garde d'inventaire ne coupe plus qu'au premier module de test **en ligne** (`#[cfg(test)]\nmod x {`), une déclaration `mod x;` ne masque plus le reste ; sonde neuve ; angle mort des appels par alias ou `super::` écrit en tête de la garde.
  - L-6 : commentaire de `sprint-status.yaml` mis à jour (validation terminée au plafond de huit passes).
- **Rejetés** : aucun.
- **Renvoyés** : L-7 (manuel utilisateur FR, « taux actif ») et L-8 (E2E de l'epic rouge entre 2a et 2b) relèvent de tva1-2b, non touchés ; pas d'issue.
- **Fichiers de production touchés** : `errors.rs` (déplacement d'un commentaire, aucune ligne de code) ; les catalogues de-CH (texte).
- **Gates** : voir l'entrée de clôture ci-dessous (écrite après leur passage).
  **Gates de la revue P1 (réellement exécutés, au dernier commit de code)** : `cargo fmt --all -- --check` vert ;
  `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy-p1.log`) ; nextest complète (un fichier de
  `crates/kesh-db/tests/` touché ; place 1, `review-p1.log`) : **7386 exécutés, 7385 passés, 1 échec — la ligne de base
  `dates_bornes_e2e::q_taux_tva_date`, identique au développement**, 20 ignorés ; les 11 sondes de la garde
  d'inventaire et le test de L-4 passent. Gate frontend et E2E non rejoués : aucun fichier du frontend ni aucune
  spec touchés. Rouge de L-4 et de la sonde de L-5 non rejoué sur l'ancien code (correctifs de test et de garde).
- **Revue de code P2** (passe ciblée sur `8bd382103`, modèle C) : 0 CRITICAL, 0 HIGH, **0 MEDIUM**, 2 LOW — boucle
  close. Les deux LOW, corrigés par l'orchestrateur, ne touchent aucune ligne de production : la ligne
  `VAT_RATE_NOT_VALID_AT_DATE` passe en tête du tableau des refus de `POST /credit-notes` (le contrôle précède les
  réglages, `credit_notes.rs:479`) ; le commentaire de `invoices_validate_vat.rs:339` ne présente plus la réécriture en
  place comme un changement légal. Tendance : P1 complète 0/0/0/8 → P2 ciblée 0/0/0/2. Statut `done` (2026-12-04).
