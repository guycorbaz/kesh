# Story tva1-2b : Taux contrôlé à la date, côté écrans

Status: done

<!-- Fiche fille de tva1-2 (statut `split`), écrite le 2026-12-03 par découpage de la fiche mère
     `81-2-taux-a-la-date.md`, validée en quatre passes. Autonome : se lit sans la mère. -->

**Epic** : TVA-1 — Codes TVA, réglages par année, ligne codée (numéro provisoire ; fichier
`_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** : `story/tva1-2b-taux-a-la-date-ecrans`, partie de
`epic/tva-1-codes` **après la fusion de tva1-2a** (et de tva1-1a) dans la branche de l'epic : la fiche est écrite sur
`fb291efc2`, sans le code de tva1-1a ni de tva1-2a. **Issue** : #395, fermée par la PR de l'epic (`closes #395` dans le
corps de la PR, jamais dans un commit ; commits en `refs #395`). **Migration** : non.
**Dépend de** : tva1-2a (code `VAT_RATE_NOT_VALID_AT_DATE` et son `message`, contrôles serveur) et tva1-1a (`GET
/vat-rates?date=`, filtre par défaut sans taux échu). **Ne dépend pas** de tva1-1b ni de tva1-3 (fichiers communs :
catalogues i18n, manuel FR — un bloc propre par story, union à la fusion). ⚠️ **2a et 2b sont publiées ensemble**, avec
tva1-1a : tva1-1a exclut les taux échus de la liste sans date ; les formulaires de documents datés d'avant 2024
perdraient leur taux de la liste, et l'écran de facture refuserait même un brouillon qui le porte (« taux désactivé »,
`InvoiceForm.svelte:262-272`, `:709-720`). Aucune des deux ne se publie seule.

**Modules touchés (signal de splitting)** : seuls les crates Rust et paquets npm comptent (choix C-0-2 de
l'orchestrateur) — `frontend` (formulaires, store, tests Vitest et E2E) et `kesh-i18n` (clés d'écran, quatre locales) :
**deux**, sous la borne de cinq. Hors modules : `docs/manual/fr/user-manual.tex`.

**Découpage** : fille écrans de tva1-2 (formulaires facture, avoir, articles, facture fournisseur, assistant d'achat ;
store et cache des taux ; états de chargement ; suffixes et clés i18n de l'écran ; garde Vitest ; E2E ; manuel FR ;
captures). Le versant serveur est dans `81-2a-taux-a-la-date-serveur.md`. Correspondance des AC avec la mère :
AC-9 = AC-1 ; AC-10 = AC-2 ; AC-11 = AC-3 ; AC-12 = AC-4 ; AC-13 (partie écran) = AC-5 ; AC-15 = AC-6 ; AC-16 (partie
écran : Vitest, E2E, captures) = AC-7 ; AC-17 (partie frontend) = AC-8. Les AC-1 à AC-8 de la mère (serveur), la partie
serveur des AC-13, AC-14, AC-16, AC-17 et l'AC-18 sont dans tva1-2a. Les renvois « tva1-2a, AC-n » ci-dessous
désignent les critères de la fille serveur (AC-2 : refus et messages ; AC-6 : articles ; AC-8 : factures fournisseur
inchangées côté serveur).

**Ce que reprend cette fiche de tva1-1a** (recopié de la fiche `81-1a-codes-tva-serveur.md`, AC-12, et du registre,
C-1-17, Q-1-3) :

1. **C-1-17 — passage des formulaires à `?date=`** : tva1-1a exclut les taux échus de `GET /vat-rates` sans
   paramètre et ajoute `?date=AAAA-MM-JJ` (taux actifs valides à cette date, prédicat de `find_for_category_at_date`).
   Un document daté d'avant le 2024-01-01 ne trouve donc plus son taux dans la liste par défaut. **Les formulaires de
   facture, d'avoir, de facture fournisseur et l'assistant d'achat demandent les taux à la date du document** : c'est
   l'objet des AC-2 à AC-4. Les articles, sans date, gardent la liste par défaut.
2. **C-1-16** : le jeu suisse installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 ; une société **sans le jeu**
   verra ses documents de 2018-2023 refusés tant qu'elle ne l'installe pas — dit dans le message serveur (tva1-2a, AC-2)
   et au manuel (AC-6).

## Story

En tant que **comptable d'une société suisse**,
je veux que **les listes de taux de mes formulaires me proposent ceux de la date du document**, que **le taux d'une
ligne ne change jamais en silence** et que **les refus du serveur s'affichent clairement**,
afin que **le taux d'une pièce soit celui que la loi applique à sa date** (#395).

**Ce que cette story ne fait pas** : aucun contrôle serveur (tva1-2a) ; aucun contrôle de taux côté écran des factures
fournisseur ni de l'assistant d'achat (le serveur n'en a pas, TVA-5.5, #396 a) ; aucune migration.

## Contexte

Voir la fiche tva1-2a, § Contexte (conception § 1.1, § 9.2 ligne TVA-1, § 12 ligne 1.2 ; #395). Côté écrans :
`GET /vat-rates` sans date ne rend plus les taux échus (tva1-1a) ; les formulaires de documents datés chargent la liste
**à la date du document** par `?date=`, la mettent en cache par date, et gardent et marquent le taux d'une ligne qui
n'y figure pas (leçon de #882).

## Acceptance Criteria

### Écrans

**AC-1 — API cliente et cache des taux par date.** `frontend/src/lib/features/vat-rates/vat-rates.api.ts` :
`listVatRates(history = false, date?: string)` accepte une date (`?date=AAAA-MM-JJ`) en second argument (signature positionnelle conservée : `settings/vat-rates/+page.svelte:87` appelle `listVatRates(true)`, choix C-2-12) ; `getVatRates(date?: string)` ; `vat-rates.store.svelte.ts` met en cache
**par clé** (`'default'` ou la date), avec le même patron *inflight + génération* (une promesse en vol par clé ; un
`resetVatRatesCache()` neutralise toutes les clés). `getVatRates()` sans argument garde son sens (liste par défaut). Le
cache par date est **borné** (32 clés, la plus anciennement lue évincée) : une date change à chaque frappe valide, et la
liste d'une date est de quelques lignes mais l'état d'une session longue ne doit pas croître sans fin. `date` et
`history = true` ne se combinent jamais : le serveur rend `400` (tva1-1a, AC-12) ; `listVatRates(true, d)` est une
erreur de programmation, que la fonction refuse (la promesse rendue est rejetée, sans requête — fonction `async` ; test `rejects`) plutôt que d'envoyer (validation P5, L-3 ; validation P6, L-2).
⚠️ **Un seul chargeur daté** (validation P5, M-1 : DRY, règle du `CLAUDE.md`) : les trois formulaires datés (AC-2,
AC-3) ne réécrivent pas chacun la même mécanique. `frontend/src/lib/features/vat-rates/vat-rates-at-date.svelte.ts`
(fichier neuf) exporte un chargeur à runes (une classe, une instance par formulaire) qui porte, une fois pour toutes :
la **liste affichée** et sa **date** (`null` pour la liste par défaut) ; l'**état** — `loading` (aucune liste encore
reçue), `error` (aucune liste reçue, dernier chargement en échec), `loaded` (une liste reçue, **éventuellement
vide**) ; **deux méthodes d'entrée** (validation P6, M-1 : la fiche n'en écrivait qu'une, `charger(date)`, qui ne part
jamais sans date valide, alors que l'assistant doit charger la liste par défaut au premier chargement, AC-3 — et que la
garde de l'AC-8 exigeait un argument de date à chaque appel du chargeur) : `charger(date)` ne part que si
`estDateStockable(date)` (sinon rien ne change : la liste affichée reste, à sa propre date) ; `chargerParDefaut()` ne
part que si **aucune liste n'a encore été reçue** (état `loading` ou `error`) — seul chemin de la liste par défaut, il ne
remplace jamais une liste affichée, datée ou non. Les deux passent par **un seul site d'appel** du store, une méthode
privée `lancer(cle: string | undefined)` qui contient l'**unique** `getVatRates(` du fichier, avec un argument (la date,
ou `undefined` écrit pour la liste par défaut : ni appel vide, ni second site, AC-8) ; une réponse périmée est ignorée
(compteur de séquence interne, patron `reloadSeq` de `routes/(app)/bank-accounts/+page.svelte:311-325`). **Le chargeur
importe `getVatRates` de `./vat-rates.store.svelte` (chemin du fichier, non de l'index `$lib/features/vat-rates`)** et
chaque formulaire importe le libellé d'option de son fichier (`vat-rates-at-date.svelte`), non de l'index (validation P6,
M-2 : les tests existants moquent l'index — `InvoiceForm.test.ts:45`, `products-page.test.ts:62` — ou le fichier du
store — `VatPurchaseAssistant.fx.test.ts:17` —, deux chemins que `vi.mock` distingue ; l'AC-7 dit ce que les tests
reprennent). Un `$effect` de formulaire qui appelle `charger(date)` ne lit **que** `date` : la méthode ne lit aucun état
réactif du chargeur de façon synchrone (appel sous `untrack` au besoin), sans quoi l'effet se re-déclencherait à chaque
changement d'état du chargeur (validation P6, L-6) ; la règle vaut pour **les deux** entrées (validation P7, L-1) :
`chargerParDefaut()` lit l'état pour décider, et le lit sous `untrack` — sans quoi l'effet de l'assistant, re-déclenché
à chaque changement d'état, relancerait la liste par défaut après chaque échec, en boucle ; et elle ne part pas non
plus tant qu'un chargement **daté** est en vol (sinon une `entryDate` vidée pendant l'édition, avant la première
réponse, remplacerait la liste datée attendue par la liste par défaut) ; un rechargement qui
**échoue** alors qu'une liste est déjà affichée **garde** cette liste et sa date (état `loaded` inchangé, l'échec est
seulement signalé par un drapeau du dernier essai) — la règle vaut pour les trois formulaires (elle n'était écrite que
pour le fournisseur, validation P4, L-9). Une liste initiale fournie par l'appelant (prop de la page fournisseur, AC-3)
s'y pose avec sa date. Ce que chaque formulaire fait de l'état (marquage, refus, phrases) reste dans le formulaire.
Vitest du chargeur une fois (date invalide sans appel, réponse périmée ignorée, échec initial, échec d'un rechargement
qui garde la liste, liste vide reçue) ; les tests des formulaires ne rejouent que leur usage.
⚠️ **Invalidation après une mutation** (validation P2, M-4) : le store n'est vidé aujourd'hui qu'au logout
(`auth.svelte.ts:240`, `:270`) ; or le remède que dit le refus (installer le jeu suisse, saisir un taux daté) n'a d'effet
dans les formulaires que si leurs listes se rechargent. `resetVatRatesCache()` est donc appelé après **chaque
tentative** de création, modification ou désactivation de `settings/vat-rates/+page.svelte` (`createVatRate`,
`updateVatRate`, `deactivateVatRate`, bascule comprise), **quelle qu'en soit l'issue** (dans un `finally`) — validation
P4, M-1 : la bascule (`submitChange`, `:187-241`) enchaîne un `PUT` qui clôt l'ancien taux puis un `POST` ; si le
second échoue, ou si l'issue est inconnue (`isUnknownOutcome`, `:217` ; validation P5, L-12 : `:214` et `:187-218`
écrits jusqu'ici), l'état des taux **a changé** alors que l'action
a échoué, et un vidage réservé au succès laisserait dans les formulaires l'ancien taux, clos, jusqu'à la reconnexion ;
vider sur un échec ne coûte qu'un rechargement — et après l'installation du jeu suisse de l'écran des codes
(tva1-1b : l'appel s'ajoute à son action d'installation si tva1-1b est fusionnée au T0, sinon il est écrit au registre
pour l'union à la fusion, C-2-11). Vitest : une mutation réussie vide le cache, **une bascule dont le `POST` échoue
après le `PUT` le vide aussi**. Une mutation faite hors de cet écran (clé d'API, autre navigateur) n'invalide pas le
cache d'une session ouverte : le refus serveur reste l'arbitre (limite admise, dite ici).

**AC-2 — Formulaire de facture.** `frontend/src/lib/components/invoices/InvoiceForm.svelte` (`:71-95`, `:262-272`,
`:709-720`) charge les taux **à la date de la facture** et les recharge quand la date change et devient une date
valide (pas pendant la frappe d'une date incomplète) ; un chargement plus ancien qui revient après un plus récent est
ignoré — le tout par le **chargeur daté** de l'AC-1 (validation P5, M-1), et non par un compteur propre au formulaire
(qui porte déjà un `reloadSeq`, `InvoiceForm.svelte:284`, celui du rechargement après conflit). Un rechargement qui
échoue garde la liste affichée (AC-1) ; un échec **sans** liste reçue est l'état d'échec ci-dessous. « Date valide » (validation P3, L-6) = `AAAA-MM-JJ` d'une date réelle dans la plage que le serveur accepte (années 1000 à 9999, `dates_recues::date_opt`) : une autre ne lance aucun chargement (le serveur la refuserait en `400`). Le test est **`estDateStockable`** (`frontend/src/lib/shared/utils/date-filtre.ts:19`, qui dit exactement cette règle), employé par les trois formulaires datés (AC-2, AC-3) — aucune copie locale (validation P4, L-4 : `JournalEntryForm.svelte:247`, `premier-exercice.ts:25` et `manual-statement.ts:102` en portent déjà trois variantes). **Pendant un rechargement**, la liste précédente reste affichée et marquée (ni liste vide, ni `<select>` désactivé) : le serveur reste l'arbitre à l'enregistrement — ⚠️ c'est-à-dire que, tant que la date de la liste affichée diffère de la date valide du champ (rechargement en vol, ou dernier rechargement en échec), le marquage reste mais `validateClient` **ne refuse pas** une ligne pour son taux (critère exact, validation P8, L-2 : le refus client ne s'applique **que si la date du champ est égale à la date de la liste affichée** — un champ à date non valide, la liste restant à son ancienne date, n'est donc jamais refusé pour son taux) : la liste périmée refuserait un taux valide à la nouvelle date (7,70 d'une facture passée de 2026 à 2023, enregistrée avant la réponse) ; le refus serveur tranche (validation P7, L-6). ⚠️ **Liste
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
pendant un rechargement, la liste précédente est marquée à sa propre date (validation P4, L-5), sans refus client
(ci-dessus, validation P7, L-6). Seules les lignes
`_vatPlaceholder` (créées avant le premier chargement) sont repointées, comme aujourd'hui, sur 8,10 s'il est dans la
liste, sinon sur son premier taux (`InvoiceForm.svelte:111-121`). ⚠️ Le drapeau se pose aujourd'hui sur
`vatOptions.length === 0` (`:150`, `:500`) : avec les trois états, il se pose sur « **aucune liste encore chargée** »
(chargement initial ou échec), **non** sur une liste chargée vide — sans quoi une ligne ajoutée à une date sans taux
serait repointée en silence au changement de date suivant (validation P4, L-3). Le bandeau né de ce refus client se recalcule par l'effet de la Story 71-4 (`InvoiceForm.svelte:734-741`, `clientErrorShown`, qui rappelle `validateClient`) : `validateClient` lit l'état du chargeur (liste, date), réactif, si bien que le bandeau est retiré ou remplacé dès que la liste rechargée à la nouvelle date rend le taux valide ou change la date nommée (validation P8, L-6). Un refus serveur `VAT_RATE_NOT_VALID_AT_DATE` (création, modification, validation sur la
page de la facture `invoices/[id]/+page.svelte`) s'affiche par son `message` ; sur la page de la facture, le refus de la **validation** est ajouté à la liste des codes
qui ferment le dialogue (`invoices/[id]/+page.svelte:519-526`, à côté de `DESIGNATED_ACCOUNT_WRONG_TYPE` et
`NUMBER_FORMAT_UNRENDERABLE`) : rejouer la validation rend le même refus tant que le brouillon n'est pas corrigé, et la
page de modification est l'endroit où le corriger.

**AC-3 — Factures fournisseur et assistant d'achat (C-1-17).** ⚠️ **Qui charge, et quand** (validation P1, M-3) :
`SupplierInvoiceForm.svelte` possède la date (`fInvoiceDate`, `:274`) et ses deux pages parentes
(`supplier-invoices/new/+page.svelte:116`, `[id]/edit/+page.svelte:84`) possèdent la liste (`vatRates`, passée en prop,
`:129`) : une liste chargée par la page ne peut pas suivre une date que la page ne voit pas. Choix (registre C-2-9) : **la
page charge la liste de la date initiale, par `getVatRates(date)` du store et non plus par `listVatRates()` en direct** (validation P3, L-5 : la liste passe ainsi par le cache vidé après une mutation des taux, AC-1, et l'effet de montage du formulaire la trouve en cache ; C-2-12) (aujourd'hui, `todayLocal()`, pour une facture neuve, **pièce importée comprise** — validation P4, L-2 : une pièce
importée ne porte aucune date, `ImportedSupplierInvoice` n'en a pas, et le formulaire part de la date du jour, marquée
« à vérifier », `SupplierInvoiceForm.svelte:218-233` ; la date de la facture pour une modification — validation P4,
L-1 : `[id]/edit/+page.svelte:80-86` lit aujourd'hui la facture **et** les taux dans le même `Promise.all`, la date
n'est donc pas connue au moment du chargement des taux ; le taux se charge **après** la facture, par une promesse
enchaînée dans ce `Promise.all` — **la même promesse** de la facture sert aux deux : `const factureP =
getSupplierInvoice(id)`, puis `factureP` et `factureP.then((inv) => getVatRates(inv.invoiceDate))` dans le tableau
(un second `getSupplierInvoice(id)` ferait deux lectures de la facture ; validation P6, L-1), les autres lectures
restant parallèles) **et la prop devient la liste initiale** ; **le formulaire
la tient ensuite dans son chargeur daté** (AC-1 : la prop s'y pose comme liste initiale, à la date initiale du
formulaire, `start.invoiceDate`, celle à laquelle la page l'a chargée), qu'il recharge par ce chargeur — donc par
`getVatRates(date)` du store — quand `fInvoiceDate` change et devient une date valide (même règle qu'à l'AC-2 : jamais
pendant la frappe, réponses périmées ignorées). La date du suffixe « (non valide au …) » est celle de la **liste
affichée** (date du chargeur), comme à l'AC-2 (validation P5, L-7). `formLineFromResponse(l, vatRates)` (`supplier-invoice-form.ts:289-296`) reçoit la liste de la date
initiale : un taux de ligne absent de la liste est gardé tel quel (comportement existant, `:296`). L'effet de
rechargement du formulaire s'exécute **aussi au montage**, sur sa propre date initiale (servie par le cache) : une page
qui aurait chargé la liste d'une autre date ne laisse pas de décalage (validation P2, L-7). Un rechargement qui
**échoue** garde la liste courante (validation P4, L-9). Les taux des lignes absents de la liste restent proposés, étiquetés « (non valide au
…) », **sans refus côté écran** (le serveur n'en a pas, tva1-2a, AC-8) ; ⚠️ **`extraRates` (`:267-270`) devient dérivé**
(validation P2, M-2) : il est calculé **une fois**, depuis `start.lines` et la prop `vatRates` ; après un rechargement
à une autre date, une ligne dont le taux était dans la liste initiale mais n'est plus dans la nouvelle (8,10 quand la
date passe en 2023), ou une ligne saisie depuis, afficherait un `<select>` **vide** — le défaut même que `extraRates`
corrigeait (revue P1 E-7). Il se dérive donc (`$derived`) des lignes **courantes** et de la liste **courante**, en gardant l'exclusion existante du taux `'0'` (`.filter((r, i, all) => r !== '0' && …)`, `:269`) : la valeur `'0'` est portée par l'option fixe `<option value="0">0%</option>` (`:1099`) et par les lignes neuves (`emptyLine`, `supplier-invoice-form.ts:33`), jamais par une option « non valide au … » (validation P8, L-3).
`VatPurchaseAssistant.svelte` charge les taux **à la date de
l'écriture** : la prop est **`entryDate`** (`:41` en est le commentaire de la prop, `entryDate?: string` ; **non** `date`),
que `JournalEntryForm.svelte:977-984` lui passe ; son chargement paresseux (`ensureRates`, `:70-79`, drapeau
`ratesLoaded` qui interdit tout second chargement) est **refait** sur le chargeur daté de l'AC-1 : la liste se charge à
l'ouverture du panneau (chargement paresseux gardé) et se recharge si `entryDate` change et devient une date valide
(panneau ouvert ; panneau fermé, au prochain dépliage, à la date d'alors). ⚠️ **Une `entryDate` non valide ne change
pas la liste** (validation P5, M-2) : la même règle qu'à l'AC-2 — `entryDate` vaut `''` non seulement sans date saisie,
mais aussi **pendant l'édition** du champ (un `<input type="date">` dont un segment est vidé rend `''`,
`date-filtre.ts:11-12`) ; basculer alors sur la liste par défaut ferait changer la liste à chaque frappe et laisserait
le suffixe « (non valide au …) » sans date. La **liste par défaut** n'est donc chargée qu'au **premier** chargement,
par `chargerParDefaut()` du chargeur (AC-1, validation P6, M-1), si `entryDate` n'est pas valide à ce moment (cas que `JournalEntryForm.svelte:170`, qui part de la date du jour, ne
produit pas en pratique) ; ensuite une date non valide garde la liste affichée, à sa propre date. Le suffixe porte la
date de la liste affichée ; un taux choisi ne peut être absent que d'une liste datée chargée après son choix, si bien
que le suffixe a toujours une date.
⚠️ **Le taux choisi dans l'assistant** (validation P2, M-3) : `ratePercent` (`:65`) survit au rechargement ; s'il
n'est plus dans la nouvelle liste, `selectedRate` (`:100`) vaut `null`, le déclencheur affiche « Choisir un taux »
(`:339-343`) alors que `canInsert` (`:189-201`) ne teste que `ratePercent !== null` — l'assistant insérerait un taux
**que l'écran ne montre plus**. Le taux choisi est donc gardé **et montré** : le déclencheur et la liste le portent,
suivi de « (non valide au …) » (même clé que les autres formulaires, AC-5) ; il n'est jamais changé ni vidé en
silence ; l'insertion reste permise (aucune garde serveur, tva1-2a, AC-8).
⚠️ **Liste vide à la date** (validation P3, M-1) : `noRates` (`VatPurchaseAssistant.svelte:89`) vaut aujourd'hui « aucun taux configuré » ; il entre dans `canInsert` (`:191`) et dans le message (`:266`, `vat-purchase-no-rates` : « voir Paramètres → Taux de TVA »). À une date où la société n'a aucun taux valide (écriture de 2023, société sans le jeu suisse), ce message serait faux (des taux existent, hors de cette date) et, un taux déjà choisi étant gardé et montré, l'insertion promise ci-dessus serait bloquée. ⚠️ **Échec de chargement** (validation P4, M-2) : aujourd'hui `ensureRates` rabat l'échec sur une liste vide (`catch { rates = [] }` puis `ratesLoaded = true`, `:76-79`) ; repris tel quel, un échec réseau **avec** une `entryDate` valide deviendrait une « liste chargée vide » et afficherait la phrase datée ci-dessous — qui dit au comptable qu'aucun taux n'est en vigueur et lui fait installer le jeu suisse, ce qui est faux. L'assistant tient donc un état d'**échec** distinct (l'état `error` du chargeur daté, AC-1, non `rates.length === 0`) : un échec **sans liste reçue**, avec ou sans date, garde le comportement d'aujourd'hui (`vat-purchase-no-rates`) ; un rechargement qui échoue garde la liste affichée (AC-1) ; seule une liste **datée** reçue vide affiche la phrase datée. `noRates` ne s'applique donc qu'à la liste par défaut vide (premier chargement **sans date valide**, ci-dessus) et à l'échec sans liste reçue (avec ou sans date) ; `canInsert` n'en dépend plus (`ratePercent !== null` suffit : sans liste ni taux choisi, rien ne s'insère) ; une liste **datée** chargée vide affiche une phrase propre, clé **`common-vat-rates-none-at-date`** (espace `common-` : une clé `vat-purchase-…` neuve exigerait une entrée de `KNOWN_VIOLATIONS` du lint, C-2-10) : « Aucun taux de TVA en vigueur au { $date }. Pour une date de 2018 à 2023, l'administrateur installe le jeu suisse (Paramètres → Codes TVA) ; sinon il saisit le taux daté (Paramètres → Taux de TVA). » (date au format suisse, reçue formatée).
Le parcours d'import (`supplier-invoices/import/+page.svelte`) ne charge aucun taux (relevé : aucune occurrence) ; il mène
à la page `new`, qui applique la règle ci-dessus.

**AC-4 — Articles et avoirs à l'écran.** `products/+page.svelte` (`:60`) garde la liste par défaut (non échue,
tva1-2a, AC-6) et affiche le refus serveur par son `message` ; ⚠️ **un article dont le taux est échu n'est plus remplacé en
silence** (validation P1, M-4) : à l'ouverture en modification, `:317-319` repointe aujourd'hui tout taux absent de la
liste sur `vatOptions[0]` — pour un article au taux échu, le comptable enregistrerait, en changeant un nom, **un autre
taux que celui de l'article**, sans l'avoir vu (la fuite même de #882, ici sur les articles, rendue courante par
l'exclusion des taux échus de tva1-1a). L'écran **garde le taux de l'article** dans le `<select>`, suivi de « (hors
vigueur) » (clé neuve `product-vat-rate-expired-option`, AC-5 ; ni « échu » ni « désactivé » seuls : un taux absent
de la liste par défaut peut être échu **ou** désactivé, et l'écran ne sait pas lequel — validation P2, L-2), et refuse
l'enregistrement tant qu'il n'est pas remplacé (`validate` client : « Le taux de TVA { $rate } % n'est plus en vigueur.
Choisissez un taux en vigueur. », clé `product-vat-rate-expired-error`). ⚠️ L'ouverture en modification pose
**toujours** `formVatRate = p.vatRate`, que la liste soit chargée ou non (validation P5, L-8) : aujourd'hui, une
ouverture avant la fin du chargement (`vatOptions` vide) rabat sur `'8.10'` (`:319`), et ce `'8.10'` resterait choisi
une fois la liste arrivée — la même fuite, par la course ; la marque « (hors vigueur) » et le refus se **dérivent** de
la liste courante, une fois chargée. L'ouverture en *création* garde `vatOptions[0]` ; la création d'avoir (`invoices/[id]/+page.svelte:117-125`,
`creditNoteError`) affiche le refus `VAT_RATE_NOT_VALID_AT_DATE` par son `message` (aucune liste de taux : l'avoir
recopie les lignes).

### Textes, documentation, tests

**AC-5 — Messages d'écran, quatre locales.** Clés neuves dans les quatre catalogues
(`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`, bloc propre à la story) : le refus de ligne de
l'AC-2 (`invoice-line-vat-rate-not-valid-at-date-error`), le suffixe d'option **commun** aux trois formulaires datés
(`common-vat-rate-option-not-valid-at-date`, AC-2, AC-3), la phrase de l'assistant sans taux à la date
(`common-vat-rates-none-at-date`, AC-3, validation P3, M-1), et les deux textes de l'article de l'AC-4
(`product-vat-rate-expired-option`, `product-vat-rate-expired-error`). Les trois messages serveur
(`error-vat-rate-not-valid-at-date`, `…-at-invoice-date`, `…-today`) sont à tva1-2a, AC-9.
⚠️ **Espace de noms du suffixe** (validation P2, L-1) : `frontend/scripts/lint-i18n-ownership.js` n'admet, dans un fichier de
`src/lib/features/<f>/`, que les clés de `<f>` ou d'un espace global (`common`, `error`, …) ; une clé `vat-rate-…`
employée par `features/supplier-invoices/SupplierInvoiceForm.svelte` et `features/journal-entries/VatPurchaseAssistant.svelte`
rougirait le lint. Le suffixe est donc **une** clé `common-` (DRY, choix C-2-10), employée aussi par `InvoiceForm`
(`lib/components/`, hors du lint). Elle est résolue en **un seul site** — une fonction de `features/vat-rates/` (par
exemple dans le fichier du chargeur daté, AC-1) qui rend le libellé de l'option à partir du taux et de la date déjà
formatée —, appelée par les trois formulaires (validation P5, L-10 : DRY ; trois appels `i18nMsg` à replis recopiés
seraient trois textes à tenir égaux, que `frontend/src/lib/shared/i18n-repli-divergent-actif.test.ts` ferait rougir
au premier écart ; un site unique rend l'écart impossible). `invoice-line-vat-rate-disabled-error` (`fr-CH:3144` et ses trois traductions) et
`invoice-line-vat-rate-disabled-option` (« (désactivé) », `InvoiceForm.svelte:1191`) sont retirées si plus rien ne les
emploie (un taux désactivé n'est valide à aucune date) ; `inactiveRates` (`:262-272`) est repris sur la même règle.
Les clés orphelines `product-error-vat-invalid` et `invoice-error-vat-invalid` (`fr-CH:620`, `:729` et leurs
traductions ; aucun emploi dans `frontend/src` ni `crates/*/src`, et la seconde écrit en dur « Valeurs acceptées :
0.00%, 2.60%, 3.80%, 8.10% », faux dès qu'un taux se juge à la date) sont **retirées** des quatre catalogues
(validation P2, L-5). Graphie : le taux suivi de « % » selon l'usage de chaque catalogue (les clés voisines écrivent
`{ $rate }%`, sans espace ; la fiche écrit « { $rates } % » par commodité, le catalogue tranche, une seule graphie par
locale) ; taux et date reçus en argument, déjà formatés. `npm run lint-i18n-ownership` vert ; `sitesTotal` de
`frontend/src/lib/shared/i18n-keys.test.ts` (`:1376`, 4114 à `fb291efc2`) **recompté** depuis la source.

**AC-6 — Manuel utilisateur FR.** `docs/manual/fr/user-manual.tex` : le passage des lignes de facture (`:1735`,
« Une ligne dont le taux de TVA a été désactivé… ») dit la règle à la date (liste des taux de la date de la facture,
taux hors date gardé et marqué, refus à l'enregistrement et à la validation, brouillons anciens) ; le *Catalogue
produits* (`:1690`) dit qu'un article porte un taux non échu ; *Avoirs et notes de crédit* (`:2218`) dit que l'avoir
garde les taux de la facture, jugés à sa date, et qu'il est refusé si l'un d'eux n'y était pas en vigueur ou a été
**désactivé** depuis — avec le remède (réactivation par l'API, l'écran ne la proposant pas ; ⚠️ c'est une requête
d'**Administrateur en session**, `PUT /api/v1/vat-rates/{id}` avec `active: true` et le jeton de session, qu'une **clé
d'API ne peut pas jouer** : route d'administration, `403 API_KEY_ADMIN_FORBIDDEN` — tva1-2a, AC-2, validation P5
de 2a, M-2, reportée ici à la P5 ; ⚠️ **et la route remplace tout le taux** (validation P6, L-5, report de la P6 de 2a,
M-2 ; `routes/vat.rs:225-232`, `:399-430`) : le manuel dit, comme le message du serveur (tva1-2a, AC-2), de renvoyer
avec `active: true` le **libellé (`label`), la fin de validité (`validTo`) et la `version` actuels** du taux, lus
d'abord sur l'écran *Taux de TVA* ou par `GET /api/v1/vat-rates?history=true` — un `validTo` ou un `label` omis
efface la fin de validité ou ramène le libellé à la catégorie, et peut rendre valide sans fin un taux échu) ; ⚠️ **ce que l'utilisateur voit ailleurs** (validation P5, M-3 : le manuel ne
décrivait que la facture) — la saisie d'une facture fournisseur (*Saisir une facture fournisseur*, `:2377`, « taux de
TVA applicable ») propose les taux de la date de la facture, garde et marque « (non valide au …) » un taux de ligne
hors de cette date, **sans** le refuser (le serveur ne contrôle pas encore les factures fournisseur) ; l'*Assistant
TVA achat* (`:789` — l'item *Montant* de la liste des champs de ligne de la saisie d'une écriture, non un passage sur
l'assistant ; validation P7, L-5 — et le paragraphe *Achat avec TVA en devise*, `:1572` : le manuel n'a pas de section
propre à l'assistant, la phrase s'ajoute après la liste des champs de ligne qui finit à `:791`) propose les taux de la date de l'écriture, garde et marque le taux
choisi qui n'y est plus, et dit quand aucun taux n'est en vigueur à cette date ; le *Catalogue produits* (champ
*Taux TVA*, `:1704`) dit qu'un article dont le taux n'est plus en vigueur s'ouvre avec ce taux marqué « (hors vigueur) »
et ne s'enregistre qu'avec un taux en vigueur ; la phrase existante
« L'écran *Taux de TVA* ne propose pas de réactiver un taux désactivé » (`:1735`) gagne la conséquence : désactiver un
taux employé par des factures validées empêche leurs avoirs (validation P2, M-1) ; une phrase pour les sociétés sans
les taux de 2018 à 2023 (installer le jeu suisse ; avant 2018, aucun taux n'est fourni : l'administrateur saisit des taux datés) ; une **limite** : une prestation effectuée avant un changement de taux
et facturée après se voit refuser l'ancien taux (Question produit Q-2-3 de tva1-2a, validation P2, M-6). Seul le `.tex` change (PDF à la release). Les gardes des manuels (`crates/kesh-api/tests/textes_coherents.rs`)
restent vertes.

**AC-7 — Tests Vitest, E2E et captures** (mère : partie écran de l'AC-16 ; les tests Rust sont à tva1-2a, AC-11). Tests
d'abord, rouge constaté, puis vert.
- **Vitest** : store par date (deux dates, deux appels ; même date, un appel ; reset en vol) ; ⚠️ le store est un
  cache **de module** : les tests de pages qui gardent le vrai store et ne moquent que `vat-rates.api`
  (`new-page.test.ts:61`, `edit-page.test.ts:68`) appellent `resetVatRatesCache()` en `beforeEach` — non
  `import-page.test.ts:45`, dont le mock de `vat-rates.api` est un reste : la page d'import ne charge aucun taux (AC-3 ;
  validation P5, L-11) —, et `SupplierInvoiceForm.test.ts`, qui ne passe aujourd'hui que la prop `vatRates` (`:134`), moque le
  store, que le formulaire appelle désormais au montage (validation P4, L-9) ; cache vidé après une
  mutation des taux, réussie ou non, bascule à moitié faite comprise (AC-1, validation P4, M-1) — dans `settings/vat-rates/vat-rates-page.test.ts`, dont le mock de `vat-rates.api` (`:19`) reste et qui espionne `resetVatRatesCache` (validation P8, L-4) ; chargeur daté (AC-1,
  validation P5, M-1 : ses cas une fois, au test du chargeur) ; `InvoiceForm` (rechargement à la date, taux hors date gardé
  et marqué, refus nommant la ligne, réponse périmée ignorée, **liste vide à la date** : taux de ligne gardé et marqué,
  enregistrement refusé ; **bandeau du refus de taux retiré quand la date change vers une date où le taux est valide**, patron `InvoiceForm.test.ts` « bandeau d'erreur recalculé » (71-4) — validation P8, L-6 ; **aucun refus client pendant un rechargement ni pour un champ de date non valide** — L-2) ; `SupplierInvoiceForm` / pages (liste initiale à la date de la page, rechargement au
  changement de `fInvoiceDate` et au montage, réponse périmée ignorée, **ligne à 8,10 gardée et marquée quand la date
  passe en 2023** — `extraRates` dérivé) et `VatPurchaseAssistant` (appel avec `?date=` de `entryDate`, rechargement
  au changement de date, **une `entryDate` vidée en cours d'édition ne change pas la liste** — validation P5, M-2 —, **liste vide à la date** (phrase `common-vat-rates-none-at-date`, non « aucun taux configuré » ; insertion permise avec un taux choisi gardé), **échec de chargement avec une date** (`vat-purchase-no-rates`, jamais la phrase datée — validation P4, M-2), **taux choisi absent de la nouvelle liste montré et marqué**, jamais un déclencheur
  « Choisir un taux » avec une insertion permise) ; page des articles (taux hors vigueur gardé, marqué « (hors
  vigueur) », enregistrement refusé, création sur `vatOptions[0]`) ; garde frontend de l'AC-8 ; cache borné (AC-1).
  **Tests existants à reprendre** (validation P2, M-5) : le bloc #882 d'`InvoiceForm.test.ts` (`:740-878` — validation P7, L-3 : `:741-850` écrit jusqu'ici omettait les
  tests AC-B8, `:845-877`, qui attendent eux aussi « (désactivé) », `:860`, `:875` —, il attend
  « 7.70% (désactivé) » et le message `invoice-line-vat-rate-disabled-error`, `:755`) passe à la règle à la date ;
  les mocks sans argument (`InvoiceForm.test.ts:46`, `products-page.test.ts:61-63`, `VatPurchaseAssistant.fx.test.ts:18`,
  `new-page.test.ts:61`, `edit-page.test.ts:68`) vérifient désormais l'argument de date là où il est attendu.
  ⚠️ **Chemin des mocks** (validation P6, M-2) : le chargeur appelle le store par `./vat-rates.store.svelte` ; or
  `InvoiceForm.test.ts:45` moque l'**index** `$lib/features/vat-rates` (avec le seul `getVatRates`) et
  `VatPurchaseAssistant.fx.test.ts:17` le **fichier du store**. Un mock de l'index n'intercepte pas un import du
  fichier : `InvoiceForm`, qui passe désormais par le chargeur, appellerait le vrai store et le vrai réseau dans tous
  les tests d'`InvoiceForm.test.ts` (rouge en bloc, sans rapport avec la règle). Les tests d'`InvoiceForm` et de
  `SupplierInvoiceForm` (qui monte son chargeur, validation P4, L-9) moquent donc **`vat-rates.store.svelte`**, comme
  celui de l'assistant ; ceux de `products-page.test.ts` gardent le mock de l'index (la page des articles importe
  l'index et n'emploie pas le chargeur) ; `InvoiceForm.test.ts:758-875` (`:758`, `:762`, `:854`, `:864-866`) et `:2125-2136`, qui redéfinissent
  `getVatRates` par `vi.mocked(...)` depuis l'index, sont repris sur le nouveau chemin. Aucun formulaire n'importe le
  libellé d'option depuis l'index (un mock de l'index, sans cet export, ferait échouer l'import).
  **Refus serveur affichés** (validation P6, M-3 : l'AC-2 et l'AC-4 demandent d'afficher `VAT_RATE_NOT_VALID_AT_DATE`
  par son `message`, et de fermer le dialogue de validation, sans qu'aucun test ne l'éprouve — la spec E2E n'exerce que
  le refus **client**) : Vitest de `invoice-validate-page.test.ts` (la validation refusée par ce code affiche le
  `message` et **ferme** le dialogue, comme `DESIGNATED_ACCOUNT_WRONG_TYPE`), d'`InvoiceForm.test.ts` (refus à
  l'enregistrement d'un brouillon, **création et modification** : `createInvoice` / `updateInvoice` rejetés par ce
  code, `message` affiché ; `createInvoice` y est un `vi.fn()` anonyme (`:35`), le test le prend par `vi.mocked` — validation P8, L-5 ; validation P7, M-1 : la fiche plaçait ce test dans `invoice-edit-page.test.ts`, qui
  remplace le formulaire par un bouchon, `:31-33`, `invoice-form.stub.svelte` ; l'enregistrement et l'affichage de son
  refus vivent dans `InvoiceForm.svelte:841-860`, `errorMsg = err.message`), de `products-page.test.ts`
  (enregistrement d'un article refusé par le serveur : `message` affiché, branche `:463-465`) et
  d'`invoice-settlements-page.test.ts` (création d'avoir refusée : `creditNoteError` = `message`, sur le patron du rejet
  de `createCreditNoteMock` de `:232` ; le test vérifie que le `message` du serveur est affiché **tel quel** — qu'il
  nomme la date de la **facture** est éprouvé côté serveur, tva1-2a ; validation P7, L-4).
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
  facture marquée « (non valide au …) », refus à l'enregistrement, refus d'un article, refus d'un avoir ; et (validation
  P5, L-9 : la recette demande **chaque** état touché) l'article ouvert avec son taux marqué « (hors vigueur) », la
  ligne de facture fournisseur marquée « (non valide au …) », le taux choisi de l'assistant marqué après un changement
  de date, la phrase de l'assistant « Aucun taux de TVA en vigueur au … ».

**AC-8 — Inventaire des sites non résolus (frontend, mère AC-17 partie frontend).** Côté **frontend**, un test Vitest (lecture des sources) tient la liste close des fichiers qui **appellent** `listVatRates(` / `getVatRates(`
— un appel, non une définition : `vat-rates.api.ts:26` et `vat-rates.store.svelte.ts:34` portent `export async
function listVatRates(` / `getVatRates(`, que le motif textuel prendrait pour un appel ; la garde écarte la forme
`function <nom>(` (avec sa sonde) et **retire les commentaires** (`//`, `/* */`, et les commentaires de balisage) avant de chercher — le chargeur et les formulaires nomment `getVatRates(` dans leurs commentaires, et le compte « un seul appel » ne doit pas les compter (validation P8, L-1), faute de quoi `vat-rates.api.ts`, absent de la liste, la ferait rougir (validation
P5, L-2) — (à `fb291efc2` : `InvoiceForm`, `products/+page`, `VatPurchaseAssistant`, les deux pages de facture
fournisseur, `settings/vat-rates/+page`, et le store `vat-rates.store.svelte.ts:38`, qui appelle déjà `listVatRates()` —
validation P4, L-10 ; après la story, le **chargeur daté** de l'AC-1 (`vat-rates-at-date.svelte.ts`) y entre, et
`InvoiceForm`, `SupplierInvoiceForm` et `VatPurchaseAssistant` en **sortent** : ils passent par le chargeur, et un
appel direct dans l'un d'eux rougit (validation P5, M-1) ; les fichiers de test `*.test.ts` sont hors de la liste) : un
fichier neuf rougit ; et, dans les fichiers qui chargent pour un **document daté** (le chargeur, les deux pages de
facture fournisseur), **chaque** appel porte un argument de date — un `getVatRates()` / `listVatRates()` sans argument
y rougit (le chargeur n'a **qu'un** appel, `lancer(cle)` de l'AC-1, qui reçoit la date ou un `undefined` écrit pour la
liste par défaut du premier chargement de l'assistant sans date valide — non un appel vide ; validation P6, M-1 : la
première rédaction prêtait cet appel à l'assistant, qui n'appelle plus le store), faute de quoi un formulaire pourrait revenir à la liste
non datée sans que la liste de fichiers le voie (validation P2, L-3).

## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [x] **T0 — Étape 0** : partir de `epic/tva-1-codes` après la fusion de tva1-2a et de tva1-1a ; relire au code chaque
  ligne citée (elles valent à `fb291efc2`) ; écart déclaré au Change Log, ligne lue citée. Recensement des tests
  Vitest et E2E qui rougiront (Pièges, *Recensement exécutable*, volets Vitest et E2E).
- [x] **T1 — API cliente, store et chargeur daté** (AC-1) : Vitest du store par date, du cache borné, du vidage après
  mutation et du chargeur daté (rouges), puis `vat-rates.api.ts`, `vat-rates.store.svelte.ts`,
  `vat-rates-at-date.svelte.ts` (neuf), `settings/vat-rates/+page.svelte`.
- [x] **T2 — Facture** (AC-2) : Vitest d'`InvoiceForm` (rouges), puis le formulaire et le dialogue de validation de
  `invoices/[id]/+page.svelte`.
- [x] **T3 — Fournisseur et assistant** (AC-3) : Vitest (rouges), puis `SupplierInvoiceForm`, ses deux pages,
  `VatPurchaseAssistant`.
- [x] **T4 — Articles et avoirs** (AC-4) : Vitest (rouges), puis `products/+page.svelte` et l'affichage du refus d'avoir.
- [x] **T5 — Clés i18n** (AC-5) : clés ×4, retraits, `lint-i18n-ownership`, `sitesTotal` recompté ; garde frontend
  (AC-8).
- [x] **T6 — Manuel** (AC-6) : `user-manual.tex` ; `cargo nextest run -E 'binary(textes_coherents)'`.
- [x] **T7 — E2E et captures** (AC-7) : spec neuve, specs existantes adaptées (`fiscal-years.spec.ts:289` comprise),
  captures. Relevé dynamique des tests E2E rouges (celui des tests Vitest, `front.sh`, se fait à la fin de T5 —
  validation P5, L-6 : « T6 » écrit jusqu'ici venait de la numérotation de la mère ; T6 est ici le manuel).
- [x] **T8 — Gates** (consignes communes) : gate frontend (`front.sh`), E2E partiel des specs de l'AC-7, nextest
  complète si le code Rust a bougé (la story ne touche que les catalogues du crate `kesh-i18n` côté Rust) ; ne déclarer
  que ce qui a tourné, avec ses chiffres. 2b est publiée avec 2a : la nextest complète de 2a vaut pour le serveur.

## Dev Notes

### L'existant, lu au code (`fb291efc2`)

**Écrans qui chargent `/vat-rates`** (`grep -rln "listVatRates\|getVatRates" frontend/src`) : `InvoiceForm.svelte:47,83`
(store), `products/+page.svelte:60` (store), `VatPurchaseAssistant.svelte:75` (store), `supplier-invoices/new/+page.svelte:116`
et `[id]/edit/+page.svelte:84` (API directe, passées en prop à `SupplierInvoiceForm.svelte:129`), `settings/vat-rates/+page.svelte:87`
(`history=true`, inchangé). Le store (`vat-rates.store.svelte.ts`) est vidé au logout et à l'effacement de session seulement
(`auth.svelte.ts:240`, `:270` ; `:17` en est l'import) — jamais après une mutation des taux (AC-1).

**E2E concernés** : `vat-rates.spec.ts`, `vat-rates-form.spec.ts`, `invoices.spec.ts`, `invoice-*.spec.ts`,
`credit-notes.spec.ts`, `products.spec.ts`, `product-revenue-account.spec.ts`, `supplier-invoice*.spec.ts`,
`vat-purchase-assistant.spec.ts`. Specs portant des dates de 2010 à 2023 (`grep -lE "20(1[0-9]|2[0-3])-[01][0-9]-"` — expression étroite, qui manque
le 1900 de `fiscal-years` ; le relevé exécutable des Pièges, plus large, la remplace — validation P6, L-4) :
`date-filtre-frappe`, `error-messages`, `fx-entries`, `stripe-import`, `wise-import`, `fiscal-years`, `paypal-import`
— à relire : celles qui créent des factures ou des articles à ces dates rougiront sans les taux 2018-2023.

### Pièges

- **Recensement exécutable des tests qui rougiront** (volets Vitest et E2E ; le volet Rust est à tva1-2a, Pièges ;
  validation P2, M-5) : E2E : `grep -rlE` des dates d'avant 2024 sur `frontend/tests/e2e/*.ts` croisé avec
  `invoices|credit-notes|products` (**deux** fichiers à `fb291efc2` : `date-filtre-frappe`, `fiscal-years` — seul le
  second crée une facture datée, au **1900-01-01**, `fiscal-years.spec.ts:289` ; validation P6, L-4 : l'expression
  `20(1[0-9]|2[0-3])-[01][0-9]-` ne trouve **pas** ce 1900 — elle ne couvre que 2010-2023 ; le relevé se fait avec
  `(19[0-9]{2}|20(0[0-9]|1[0-9]|2[0-3]))-[01][0-9]-[0-3][0-9]`, relevé à `fb291efc2` : `audit-log` (`:119-120`,
  `'2000-01-01'`, filtre de date du journal, **sans création de document** : faux positif du recensement, dit tel quel),
  `error-messages` (`:69`, verrou de période), `date-filtre-frappe`, `fx-entries` (`:213`, exercice), `fiscal-years`,
  et `paypal-import`, `stripe-import`, `wise-import` (validation P7, L-2 : omis du relevé jusqu'ici, alors que
  l'expression large les trouve ; dates de 2020 — écritures de vente par l'API sans taux de TVA,
  `paypal-import.spec.ts:194-209`, `stripe-import.spec.ts:182-197`, noms de relevés Wise — sans document à taux ;
  croisée avec `invoices|credit-notes|products`, l'expression large rend `audit-log`, `date-filtre-frappe`,
  `fiscal-years`) ; hors `fiscal-years`, aucun n'y crée de document daté ; validation P5, L-5 : « trois fichiers »
  écrit jusqu'ici ; validation P6, L-3 : `audit-log.spec.ts` **porte** une date d'avant 2024 — `:119-120`, `'2000-01-01'`
  —, mais pour filtrer le journal, sans créer de document : c'est un faux positif de l'expression large de 2a, non
  l'absence de date que cette fiche affirmait) ; Vitest :
  `grep -rln "getVatRates\|listVatRates\|désactivé)" frontend/src --include=*.test.ts` (le bloc #882 d'`InvoiceForm.test.ts`
  et les mocks sans argument, AC-7). Le résultat trié va au Change Log, fichier par fichier. Relevé **dynamique,
  exhaustif** : Vitest (`front.sh`) à la fin de T5, E2E partiel au T7 ; tout test rouge absent du relevé statique
  est écrit au Change Log.
- **Ne jamais changer un taux de ligne en silence** (#882) : ni au changement de date, ni au rechargement.
- **Le message dit la date du jugement** : le refus d'un avoir affiche le `message` du serveur, qui nomme la date de la
  **facture**, non celle de l'avoir.
- **`Decimal` côté écran** : `8.1`, `8.10`, `8.100` sont un seul taux. Le serveur rend toujours deux décimales (taux
  des lignes, des articles et de `vat_rates` en `DECIMAL(5,2)`), si bien que la comparaison en chaîne d'`InvoiceForm`
  (`vatOptions.includes(l.vatRate)`, `:710`) et de la page des articles (`:317`) tient ; le formulaire fournisseur, lui,
  aligne la valeur d'une ligne sur celle de la liste (`formLineFromResponse`, `supplier-invoice-form.ts:289-296`, par
  `Big`). Une comparaison neuve (marquage, `extraRates` dérivé, taux choisi de l'assistant) suit la règle du formulaire
  où elle vit, sans normalisation de plus (validation P5, L-4 : « comme le fait déjà le formulaire » ne valait que pour
  le fournisseur).
- **Fichiers communs** avec tva1-1b et tva1-3 (catalogues, manuel) : bloc propre, union à la fusion ; `sitesTotal`
  recompté. Avec tva1-2a : catalogues (blocs distincts).

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md`, entrées **C-2-6, C-2-9 à C-2-13** :
cache des taux par date et taux de ligne jamais changé (C-2-6) ; la page charge la liste initiale, le formulaire
fournisseur la recharge au changement de date (C-2-9) ; suffixe « (non valide au …) » en clé `common-` unique
(C-2-10) ; cache des taux vidé après toute mutation des taux et l'installation du jeu suisse (C-2-11) ; signature des
accès clients aux taux et pages fournisseur par le store (C-2-12) ; assistant d'achat sans taux à la date (C-2-13) ;
un chargeur daté unique pour les trois formulaires datés, et la liste par défaut de l'assistant au seul premier
chargement (C-2-16, validation P5).
Le registre porte aussi C-2-14 (le découpage). Les choix serveur (C-2-1 à C-2-5, C-2-7, C-2-8) sont à tva1-2a.

### Cohérence avec tva1-3

tva1-3 règle l'assujettissement et la méthode par année ; cette story n'en lit rien. Aucun fichier de code commun hors
catalogues et manuel.

### Project Structure Notes

Fichiers neufs : `frontend/tests/e2e/vat-rate-at-date.spec.ts`, la garde frontend de l'AC-8 (Vitest), le chargeur daté
`frontend/src/lib/features/vat-rates/vat-rates-at-date.svelte.ts` et son test (AC-1). Modifiés :
`vat-rates.api.ts`, `vat-rates.store.svelte.ts`, `InvoiceForm.svelte`, `SupplierInvoiceForm.svelte` et ses deux pages,
`VatPurchaseAssistant.svelte`, `products/+page.svelte`, `invoices/[id]/+page.svelte`, `settings/vat-rates/+page.svelte`
(vidage du cache, AC-1), catalogues ×4, les tests Vitest et la spec `fiscal-years.spec.ts` repris (AC-7),
`docs/manual/fr/user-manual.tex`.

### References

- Fiche tva1-2a (contrat de l'erreur, AC-2 ; articles, AC-6 ; fournisseur, AC-8) et fiche mère `81-2-taux-a-la-date.md`
  (statut `split`).
- Issue #395 (relevé des issues TVA, hors dépôt) ; #396 a (TVA-5.5) ; #882 (taux de ligne jamais changé en silence).
- Fiche `81-1a-codes-tva-serveur.md` (AC-8, AC-12) et registre (C-1-16, C-1-17, C-1-18, Q-1-3).
- `CLAUDE.md` : *Review Iteration Rule* (inventaire des sites non résolus), *Test Locally First*, recette visuelle.

## Notes de version

- **Listes de taux datées** : les formulaires de facture, de facture fournisseur et l'assistant TVA achat proposent
  les taux en vigueur à la date du document ; une facture de 2023 propose 7,7 %. Une société qui n'a pas les taux
  d'avant 2024 les obtient, pour 2018 à 2023, en installant le jeu suisse (*Paramètres → Codes TVA*) ; avant 2018, elle
  saisit des taux datés (*Paramètres → Taux de TVA*).
- **Taux hors date gardés et marqués** : un taux de ligne qui n'est pas en vigueur à la date du document n'est jamais
  changé ; il reste proposé, marqué « (non valide au … ) » — la facture client ne s'enregistre qu'une fois le taux
  corrigé, la facture fournisseur et l'assistant TVA achat le gardent sans le refuser. Un article dont le taux n'est
  plus en vigueur s'ouvre avec ce taux marqué « (hors vigueur) » et ne s'enregistre qu'avec un taux en vigueur.
- Le changement de contrat de l'API (`400 VAT_RATE_NOT_VALID_AT_DATE`), les avoirs, les brouillons anciens et la
  limite de la date de la facture (Q-2-3) sont aux notes de tva1-2a, une seule fois (validation P5, L-1 : ils étaient
  écrits dans les deux fiches et seraient entrés deux fois au CHANGELOG) ; les deux stories se publient ensemble.

## Questions produit

Les questions produit de la story (Q-2-1 à Q-2-4) sont à la fiche tva1-2a, § *Questions produit*, et au registre ;
elles ne sont pas recopiées ici (validation P5, L-1, report de la P5 de 2a : deux copies divergeraient). Cette fiche
en applique deux : **Q-2-2** (brouillons existants à un taux hors date refusés à la validation, marqués à l'écran,
AC-2) et **Q-2-3** (taux jugé à la date de la facture ; limite au manuel, AC-6).

## Dev Agent Record

### Agent Model Used

L'agent de développement (modèle A), skill `bmad-dev-story`, mode non interactif.

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/tva1/tva12b/` : `final.log` (nextest complète),
`final/front-*.log` (gate frontend), `e2e-final/e2e.log` (E2E partiel), `textes.log` et `textes2.log`
(`binary(textes_coherents)`), `manuel-taux.log` (test de la garde G1, ciblé), `e2e-new*/`, `captures*/`
(répétitions). Captures (thème clair) : `kesh-gate-logs/epic-tva/tva1/81-2b/captures/`.

### Completion Notes List

**Base** : `da489fe9c` (`epic/tva-1-codes` : `main` v0.24.1, 81-1a, 81-1b, 81-2a, 81-3). **Dernier commit de
code** : `98220a0fb` ; commits suivants : documentation (manuel) et compte rendu.

**Gates réellement exécutés au dernier commit de code (`98220a0fb`)** :

- nextest complète, place 2 (`dev4`), profil `ci` : **7596 exécutés, 7595 passés, 1 échec, 20 ignorés** (1365 s). Le
  seul échec, `kesh-db repositories::vat_rates::tests::le_manuel_cite_les_taux_poses_par_kesh` (garde G1 de tva1-1b),
  venait du manuel de cette story (« une facture de 2023 propose 7,7 % » cité hors du bloc 2018-2023) ; corrigé dans le
  `.tex` (`3b96be18a`, documentation seule), puis le test rejoué seul : **1/1 passé**. `binary(textes_coherents)` :
  **50/50** avant et après cette correction.
- gate frontend (`front.sh 2b final`) : `check` rc 0 (0 erreur, 30 avertissements, aucun dans un fichier de la story),
  `lint-i18n-ownership` rc 0, `test:unit` rc 0 — **Vitest 7105 tests, 404 fichiers, tous passés** —, `build` rc 0. Une
  première exécution, au commit précédent, avait rendu `check` rc 1 (`fLines` lu avant sa déclaration dans
  `SupplierInvoiceForm.svelte`) : corrigé par `98220a0fb`, gate rejoué en entier.
- E2E partiel (`e2e.sh 2b e2e-final 3462`, 17 filtres) : **93 passés, 0 échec**, 21 fichiers de spec (dont la spec
  neuve `vat-rate-at-date`, `fiscal-years` reprise, `invoices*`, `invoice-*`, `credit-notes`, `products`,
  `product-revenue-account`, `supplier-invoice*`, `vat-purchase-assistant`, `vat-rates`, `vat-rates-form`,
  `vat-codes`).
- `cargo fmt`/`clippy` : non lancés — aucune ligne Rust touchée (seuls les catalogues `.ftl` du crate `kesh-i18n`) ;
  `cargo nextest run -p kesh-i18n` : **43/43**.

**Relevé Vitest et E2E (Pièges, *Recensement exécutable*)** — statique, à la base `da489fe9c` :
`git grep -lE "getVatRates|listVatRates|désactivé\)"` sur les `*.test.ts` : `InvoiceForm.account-info`, `InvoiceForm`,
`VatPurchaseAssistant.fx`, `products-page`, `vat-codes-page`, `vat-rates-page`, `edit-page`, `import-page`, `new-page`
(repris, hors `import-page`, laissé tel quel comme le dit l'AC-7) ; `BankImportUpload`, `DeleteBankImportAction`,
`McpSettingsSection` : faux positifs (« désactivé) » d'autres écrans). E2E, expression large : `audit-log`,
`date-filtre-frappe`, `error-messages`, `fiscal-years`, `fx-entries`, `paypal-import`, `stripe-import`, `wise-import`,
`helpers/dates.test.ts` et `reconciliation-already-booked-provider` (ces deux derniers absents du relevé de la fiche,
écrite à `fb291efc2` ; aucun ne crée de document à taux) ; croisés avec `invoices|credit-notes|products` :
`audit-log`, `date-filtre-frappe`, `fiscal-years` — seul le dernier crée une facture datée (`:289`, repris).
Dynamique : Vitest — en plus du relevé, les gardes `i18n-keys.test.ts` (`sitesTotal`, ligne épinglée de
`settings/vat-rates/+page.svelte`) et `i18n-libelle-en-dur.test.ts` (déclarations candidates, classe admise) ;
E2E — aucun rouge hors de la spec neuve (une échéance oubliée dans la spec elle-même, corrigée).

**Ce qui est livré, par AC** :

- AC-1 : `listVatRates(history, date?)` (rejet sans requête de `history` + `date`) ; store par clé (`'default'` ou la
  date), une promesse en vol par clé, cache des dates borné à 32 (la moins récemment lue évincée) ; chargeur daté
  `TauxALaDate` (`vat-rates-at-date.svelte.ts`) : `charger(date)`, `chargerParDefaut()`, un seul `getVatRates(cle)` ;
  `libelleTauxHorsDate` ; cache vidé dans le `finally` de création, bascule et désactivation (écran *Taux de TVA*) et de
  l'installation du jeu suisse (écran *Codes TVA*, tva1-1b fusionnée).
- AC-2 : `InvoiceForm` par le chargeur (effet sur `date` seule), trois états, taux hors date gardé et marqué à la date
  de la liste affichée, refus client seulement si la date du champ égale celle de la liste, liste vide marquée et
  refusée, `_vatPlaceholder` posé sur « aucune liste reçue » ; `VAT_RATE_NOT_VALID_AT_DATE` ferme le dialogue de
  validation.
- AC-3 : pages fournisseur par `getVatRates(date)` du store (modification : une lecture de la facture, taux enchaînés) ;
  formulaire par le chargeur (montage et changement de date), `extraRates` dérivé, alignement d'écriture (C-2b-dev-3),
  marquage sans refus ; assistant par le chargeur, taux choisi gardé et montré, `noRates` / phrase datée distincts,
  `canInsert` sans `noRates`.
- AC-4 : article ouvert avec son taux, marqué « (hors vigueur) », refusé (`formValidation`) ; création sur
  `vatOptions[0]` ; refus serveur affiché (article, avoir).
- AC-5 : cinq clés ×4, quatre retirées ×4 (`invoice-line-vat-rate-disabled-option`, `-error`,
  `product-error-vat-invalid`, `invoice-error-vat-invalid`) ; graphie `{ $rate }%` dans les quatre catalogues ;
  `sitesTotal` 4406 → 4409 (relevé par la garde).
- AC-6 : manuel FR (chapitres `facturation`, `carnet-d-adresses`, `factures-fournisseurs-et-paiements`,
  `ecritures-comptables`, `comptabilite-multi-devises`) ; aucun PDF.
- AC-7 : Vitest (store, API, chargeur, page des taux, page des codes, `InvoiceForm`, fournisseur et pages, assistant —
  fichier neuf `VatPurchaseAssistant.date.test.ts` —, articles, validation, avoir) ; E2E neuve et `fiscal-years`
  reprise ; sept captures.
- AC-8 : garde `vat-rates-appels.test.ts` (liste close de sept fichiers, sondes définition / commentaire, formulaires
  datés sans appel direct, un seul appel au chargeur, appels datés avec argument).

**Captures** (thème clair, `kesh-gate-logs/epic-tva/tva1/81-2b/captures/`) : `01-facture-ligne-marquee`,
`02-facture-refus-enregistrement`, `03-fournisseur-ligne-marquee`, `04-assistant-taux-marque`,
`05-assistant-aucun-taux`, `06-article-hors-vigueur` (le taux marqué et le refus au pied du formulaire),
`07-avoir-refus`. Prises par une spec Playwright temporaire, non versionnée, sur une base E2E jetable (place 2).
Le refus d'un article par le **serveur** n'a pas de capture (éprouvé en Vitest) : l'écran le refuse avant l'envoi.

**Écarts à la fiche** :

- `libelleTauxHorsDate` reçoit la date ISO et la formate (C-2b-dev-1) ; `charger(date)` part même pour la date affichée
  (C-2b-dev-2) ; alignement `7.7000` → `7.70` dans le formulaire fournisseur (C-2b-dev-3) ; `settings/vat-codes` dans la
  liste close de l'AC-8 (C-2b-dev-6) ; `TauxALaDate` admise par la garde des classes (C-2b-dev-7).
- Le manuel n'est pas un fichier unique `user-manual.tex` mais des chapitres (`docs/manual/fr/chapitres/utilisateur/`,
  depuis la v0.24.0) : les passages cités par numéro de ligne ont été retrouvés par leur titre.
- `docs/api-external.md` : non modifié — aucun changement de contrat dans cette story (ceux de `?date=` et de
  `VAT_RATE_NOT_VALID_AT_DATE` y sont depuis tva1-2a).
- Deux ajouts de tests ont été écrits par une commande de shell (`python3` sur `vat-rates-page.test.ts`, un `cat >>`
  sur `products-page.test.ts`) au lieu de l'outil d'édition, contrairement aux consignes ; le contenu est celui
  qu'aurait produit l'outil, relu ensuite par les tests. Tout le reste est passé par l'outil d'édition.

**Points à signaler à la revue** (non corrigés, LOW) : le `<select>` étroit d'une ligne de facture fournisseur tronque
le libellé « (non valide au …) » (capture 03) ; la page des articles garde son `<select>` désactivé et le message
« Chargement des taux TVA en cours » quand la liste par défaut est reçue **vide** (cas antérieur à la story).

### File List

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
- `docs/manual/fr/chapitres/utilisateur/comptabilite-multi-devises.tex`
- `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/factures-fournisseurs-et-paiements.tex`
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`
- `frontend/src/lib/components/invoices/InvoiceForm.test.ts`
- `frontend/src/lib/components/invoices/InvoiceForm.account-info.test.ts`
- `frontend/src/lib/features/journal-entries/VatPurchaseAssistant.svelte`
- `frontend/src/lib/features/journal-entries/VatPurchaseAssistant.date.test.ts` (neuf)
- `frontend/src/lib/features/journal-entries/VatPurchaseAssistant.fx.test.ts`
- `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`
- `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.test.ts`
- `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.account-info.test.ts`
- `frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts`
- `frontend/src/lib/features/vat-rates/vat-rates.api.ts`
- `frontend/src/lib/features/vat-rates/vat-rates.api.test.ts` (neuf)
- `frontend/src/lib/features/vat-rates/vat-rates.store.svelte.ts`
- `frontend/src/lib/features/vat-rates/vat-rates.store.test.ts` (neuf)
- `frontend/src/lib/features/vat-rates/vat-rates-at-date.svelte.ts` (neuf)
- `frontend/src/lib/features/vat-rates/vat-rates-at-date.test.ts` (neuf)
- `frontend/src/lib/features/vat-rates/vat-rates-appels.test.ts` (neuf)
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/+page.svelte`
- `frontend/src/routes/(app)/invoices/[id]/invoice-settlements-page.test.ts`
- `frontend/src/routes/(app)/invoices/[id]/invoice-validate-page.test.ts`
- `frontend/src/routes/(app)/products/+page.svelte`
- `frontend/src/routes/(app)/products/products-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-codes/+page.svelte`
- `frontend/src/routes/(app)/settings/vat-codes/vat-codes-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-rates/+page.svelte`
- `frontend/src/routes/(app)/settings/vat-rates/vat-rates-page.test.ts`
- `frontend/src/routes/(app)/supplier-invoices/new/+page.svelte`
- `frontend/src/routes/(app)/supplier-invoices/new/new-page.test.ts`
- `frontend/src/routes/(app)/supplier-invoices/[id]/edit/+page.svelte`
- `frontend/src/routes/(app)/supplier-invoices/[id]/edit/edit-page.test.ts`
- `frontend/tests/e2e/vat-rate-at-date.spec.ts` (neuf)
- `frontend/tests/e2e/fiscal-years.spec.ts`
- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` (C-2b-dev-1 à C-2b-dev-8)
- `_bmad-output/implementation-artifacts/sprint-status.yaml`, cette fiche

## Change Log

- 2026-12-03 — **Historique de validation : passes P1 à P4 sur la fiche mère** `81-2-taux-a-la-date.md`, quatre
  passes, rapports `tva1-2-validate-p1.md` à `-p4.md` (hors dépôt) : P1 (modèle A) 0 CRITICAL, 0 HIGH, 5 MEDIUM, 7 LOW ;
  P2 (modèle B) 0 CRITICAL, 0 HIGH, 7 MEDIUM, 7 LOW ; P3 (modèle A) 0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW ; P4 (modèle B)
  0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW (décomptes avant remédiation). Tous les findings sont remédiés dans la fiche
  mère ; ceux qui concernent les écrans (M-3 et M-4 de la P1 sur la page qui charge et le taux d'article remplacé en
  silence, M-2, M-3, M-4 et M-7 de la P2 sur `extraRates`, le taux choisi de l'assistant, l'invalidation du cache et la
  liste vide à la date, M-1 de la P3 sur `noRates`, M-1 et M-2 de la P4 sur le cache après une bascule à moitié faite et
  l'échec de chargement de l'assistant, L-1 à L-6 de la P3 et L-1 à L-5, L-9, L-10 de la P4) sont repris ici. **Les
  MEDIUM des passes P3 et P4 sont nés des remédiations précédentes, tous de ce côté (recyclage)** : P3 M-1 prolonge M-3
  et M-7 de la P2, P4 M-1 prolonge M-4 de la P2 et P4 M-2 prolonge M-1 de la P3.
- 2026-12-03 — **Découpage (2026-12-03)** de la fiche mère `tva1-2` (statut `split`) en tva1-2a (serveur) et tva1-2b
  (écrans), décision de l'orchestrateur (registre C-2-14 ; règle de splitting préventif du `CLAUDE.md` : non-convergence
  de sévérité aux P3 et P4, MEDIUM → MEDIUM, défauts nés des remédiations, côté écrans). Cette fille reprend les AC-9 à
  AC-12 de la mère (devenus AC-1 à AC-4), la partie écran de l'AC-13 (AC-5), l'AC-15 (AC-6), la partie écran de l'AC-16
  (AC-7) et la partie frontend de l'AC-17 (AC-8) ; correspondance en tête. **2 modules** (`frontend`, `kesh-i18n`).
  Statut `drafted`, la validation de la fille repart à zéro (passe P1 sur cette fiche : modèle différent de P4, à
  définir par l'orchestrateur). Dépend de tva1-2a.
- 2026-12-03 — **Validation P5** (première passe sur la fille, numérotation continue ; rapport
  `tva1-2b-validate-p5.md`, hors dépôt) : **0 CRITICAL, 0 HIGH, 3 MEDIUM, 12 LOW** (avant remédiation). Fidélité du
  découpage vérifiée par comparaison des AC-9 à AC-12, AC-15, et des parties écran des AC-13, AC-16, AC-17 de la mère :
  texte identique hors renvois, renvois « tva1-2a, AC-n » justes ; doublons trouvés aux Notes de version et aux
  Questions produit (L-1). Remédiés : **M-1** (DRY : la mécanique de chargement daté — date valide, réponses périmées,
  trois états, date de la liste, échec d'un rechargement — se serait écrite trois fois ; un chargeur daté unique,
  `vat-rates-at-date.svelte.ts`, AC-1, AC-2, AC-3, AC-7, AC-8, T1, C-2-16 ; la règle « un rechargement qui échoue garde
  la liste » vaut désormais pour la facture aussi) ; **M-2** (assistant : « sans `entryDate`, la liste par défaut »
  basculait de liste pendant l'édition du champ date, qui rend `''`, et laissait le suffixe sans date ; une date non
  valide garde la liste, la liste par défaut au seul premier chargement, AC-3, AC-7) ; **M-3** (manuel : facture
  fournisseur, assistant TVA achat, article « (hors vigueur) » ajoutés à l'AC-6 ; réactivation d'un taux = requête
  d'Administrateur en session, `403 API_KEY_ADMIN_FORBIDDEN` pour une clé d'API, report de la P5 de 2a). LOW
  remédiés : L-1 (Q-2-2, Q-2-3 et deux notes de version doublées avec 2a remplacées par un renvoi ; note neuve des taux
  gardés et marqués), L-2 (garde de l'AC-8 : appels, non définitions), L-3 (`date` et `history` exclusifs), L-4
  (piège `Decimal` : la comparaison en chaîne d'`InvoiceForm` tient, `DECIMAL(5,2)`), L-5 (recensement E2E : deux
  fichiers, non trois — même défaut dans 2a, signalé), L-6 (relevé Vitest à la fin de T5, non T6), L-7 (date du
  suffixe fournisseur), L-8 (article ouvert avant la fin du chargement : taux de l'article toujours posé), L-9
  (captures de chaque état touché), L-10 (libellé du suffixe résolu en un seul site), L-11 (`import-page.test.ts` sans
  reset), L-12 (lignes de `settings/vat-rates/+page.svelte`). Les remédiations touchent des AC (chargeur, assistant,
  manuel) : une passe de plus est due.
- 2026-12-03 — **Validation P6** (modèle différent de P5 ; rapport `tva1-2b-validate-p6.md`, hors dépôt) : **0 CRITICAL,
  0 HIGH, 3 MEDIUM, 6 LOW** (avant remédiation). Prémisses relues au code (store, API cliente, `InvoiceForm`,
  `SupplierInvoiceForm`, pages fournisseur, assistant, articles, page de facture, page des taux, tests Vitest cités,
  specs E2E, manuel `.tex`). Remédiés : **M-1** (le chargeur daté de la P5 n'avait que `charger(date)`, qui ne part jamais
  sans date valide : la liste par défaut du premier chargement de l'assistant n'avait aucun chemin, et la garde de
  l'AC-8 prêtait l'appel `getVatRates(dateValide ?? undefined)` à l'assistant, qui n'appelle plus le store ; deux
  entrées, `charger(date)` et `chargerParDefaut()`, un seul site d'appel `lancer(cle)`, AC-1, AC-3, AC-8, C-2-16) ;
  **M-2** (les tests moquent l'index `$lib/features/vat-rates` — `InvoiceForm.test.ts:45` — ou le fichier du store —
  `VatPurchaseAssistant.fx.test.ts:17` — : un chargeur qui importe le fichier du store n'est pas intercepté par un mock
  de l'index, et tout `InvoiceForm.test.ts` aurait appelé le vrai réseau ; chemin d'import fixé, tests repris, AC-1,
  AC-7) ; **M-3** (aucun test des refus **serveur** `VAT_RATE_NOT_VALID_AT_DATE` : message de la page de facture,
  fermeture du dialogue de validation, enregistrement d'un brouillon, article, avoir ; la spec E2E n'exerce que le refus
  client ; Vitest ajoutés à l'AC-7). LOW remédiés : L-1 (la page de modification fournisseur lit la facture **une**
  fois, la même promesse sert aux taux), L-2 (`listVatRates(true, d)` : promesse rejetée, fonction `async`), L-3 (report
  (a) de la P6 de 2a : `audit-log.spec.ts:119-120` porte `'2000-01-01'`, filtre du journal sans document, faux positif
  du relevé large, dit tel quel ; l'affirmation de la P5 de cette fiche était fausse), L-4 (l'expression du
  recensement, 2010-2023, ne trouve pas le 1900 de `fiscal-years` : expression élargie, relevé daté), L-5 (report (b) de
  la P6 de 2a : le manuel dit de renvoyer `label`, `validTo` et `version` actuels à la réactivation, le `PUT` remplaçant
  tout le taux), L-6 (un `$effect` ne lit que `date`, la méthode du chargeur ne lit aucun état réactif en synchrone).
  Les remédiations touchent des AC (chargeur, tests) : une passe de plus est due.
- 2026-12-03 — **Validation P7** (modèle différent de P6 ; rapport `tva1-2b-validate-p7.md`, hors dépôt) : **0 CRITICAL,
  0 HIGH, 1 MEDIUM, 5 LOW** (avant remédiation). Prémisses de la P6 relues au code (store `vat-rates.store.svelte.ts:34`,
  `:38` ; API `vat-rates.api.ts:26` ; mocks `InvoiceForm.test.ts:45`, `products-page.test.ts:62`,
  `VatPurchaseAssistant.fx.test.ts:17`, `new-page.test.ts:61`, `edit-page.test.ts:68` ; patron `reloadSeq` de
  `bank-accounts/+page.svelte:311-325` ; `estDateStockable`, `date-filtre.ts:19` ; pages fournisseur, assistant,
  articles, page de facture, page des taux, manuel) : justes, hors ce qui suit. Remédiés : **M-1** (le Vitest du refus
  serveur à l'enregistrement d'un brouillon était prescrit dans `invoice-edit-page.test.ts`, qui remplace
  `InvoiceForm` par un bouchon, `:31-33` ; l'enregistrement et l'affichage du refus vivent dans
  `InvoiceForm.svelte:841-860` : test déplacé dans `InvoiceForm.test.ts`, création et modification, AC-7). LOW
  remédiés : L-1 (`chargerParDefaut()` lit l'état sous `untrack` et ne part pas pendant un chargement daté en vol,
  AC-1, C-2-16), L-2 (relevé E2E large : `paypal-import`, `stripe-import`, `wise-import` omis, sans document à taux),
  L-3 (bloc #882 d'`InvoiceForm.test.ts` : `:740-878`, non `:741-850` ; redéfinitions `:758-875`), L-4 (refus d'avoir :
  `invoice-settlements-page.test.ts`, patron de `:232` ; la date de la facture dans le message est éprouvée par
  tva1-2a), L-5 (manuel `:789` : item *Montant* de la saisie d'une écriture, la phrase s'ajoute après la liste,
  `:791`), L-6 (`validateClient` ne refuse pas un taux sur une liste périmée — date de la liste différente de celle
  du champ —, le serveur tranche ; AC-2, C-2-16). La remédiation de M-1 et de L-6 touche des AC : la passe P8, dernière
  permise, est due.
- 2026-12-03 — **Validation P8** (huitième et dernière passe permise ; modèle différent de P7 ; rapport
  `tva1-2b-validate-p8.md`, hors dépôt) : **0 CRITICAL, 0 HIGH, 0 MEDIUM, 6 LOW** (avant remédiation). Prémisses de la
  P7 relues au code et justes : le refus de brouillon vit dans `InvoiceForm.svelte:841-860` (`errorMsg = err.message`),
  `createInvoice` est un `vi.fn()` anonyme et `updateInvoiceMock` un mock nommé (`InvoiceForm.test.ts:31-36`) ;
  `untrack` est déjà importé par `VatPurchaseAssistant.svelte` ; `invoice-settlements-page.test.ts:232` porte le patron
  du rejet d'avoir ; le manuel `:789`, `:791`, `:1572`, `:1690`, `:1704`, `:1735`, `:2218`, `:2377` ; les catalogues
  (`fr-CH:620`, `:729`, `:3143-3144`, et leurs positions de-CH, it-CH, en-CH) ; `?date=` et le filtre par défaut de
  tva1-1a (`routes/vat.rs`, `list_vat_rates`) ; aucun autre appelant UI de `createInvoice`, `updateInvoice`,
  `validateInvoice`, `createCreditNote`, `createProduct`, `updateProduct` hors les écrans de la fiche. Remédiés (tous
  LOW) : **L-1** (la garde de l'AC-8 retire les commentaires avant de chercher `getVatRates(`), **L-2** (critère exact du
  refus client : date du champ égale à celle de la liste ; champ non valide jamais refusé ; C-2-16), **L-3** (`extraRates`
  dérivé garde l'exclusion du taux `'0'` et l'option fixe `0%`, `SupplierInvoiceForm.svelte:269`, `:1099`), **L-4**
  (le Vitest du vidage du cache va dans `vat-rates-page.test.ts`), **L-5** (`createInvoice` anonyme : `vi.mocked`),
  **L-6** (bandeau du refus de taux recalculé par l'effet 71-4, `:734-741` : phrase d'AC et test) ; et trois lignes
  citées corrigées (`InvoiceForm.svelte:262-272`, `:709-720`, `invoices/[id]/+page.svelte:519-526`). Aucun finding
  au-dessus de LOW : la boucle se clôt sur cette passe, sous le plafond de huit passes.
  **À recontrôler à l'étape 0 du développement** (aucun MEDIUM remédié en P8 ; ces points sont des prémisses neuves de
  P8, relues à `b612c8b2a`, à relire ligne par ligne à `epic/tva-1-codes` après fusion de tva1-2a et tva1-1a) :
  (1) `InvoiceForm.svelte:734-741` (effet `clientErrorShown`) appelle `validateClient` et le réévalue à tout changement
  réactif lu, dont l'état du chargeur ; (2) `SupplierInvoiceForm.svelte:269` (`r !== '0'`) et `:1099` (`<option
  value="0">`) ; `supplier-invoice-form.ts:33` (`vatRate: '0'`) ; (3) `InvoiceForm.test.ts:35` (`createInvoice:
  vi.fn()`) ; (4) `vat-rates-page.test.ts:19` (mock de `vat-rates.api`) et l'import de `resetVatRatesCache` par la page
  des taux (index ou store) compatible avec ce mock ; (5) `invoices/[id]/+page.svelte:519-526` (liste des codes qui
  ferment le dialogue) ; (6) `InvoiceForm.svelte:262-272` et `:709-720`.
- 2026-12-05 — **Étape 0 du développement** (base `da489fe9c`, `epic/tva-1-codes` après tva1-1a, tva1-1b, tva1-2a,
  tva1-3 et `main` v0.24.1). Les six points renvoyés à l'étape 0 par la P8, relus au code : (1) l'effet 71-4 est à
  `InvoiceForm.svelte:767-773` (« `if (clientErrorShown === null || errorMsg !== clientErrorShown) return;` »,
  `:768`, puis `const fresh = validateClient();`) — il recalcule bien `validateClient`, qui lit désormais l'état du
  chargeur : tenu ; (2) `SupplierInvoiceForm.svelte:287` (« `.filter((r, i, all) => r !== '0' && all.indexOf(r) ===
  i)` ») et `:1178` (« `<option value="0">0%</option>` ») ; `supplier-invoice-form.ts:38` (« `vatRate: '0'` », non
  `:33`) : tenu ; (3) **écart** — `InvoiceForm.test.ts:36` porte « `createInvoice: (req: unknown) =>
  createInvoiceMock(req),` » : un mock **nommé**, non un `vi.fn()` anonyme ; le test le prend donc directement ; (4)
  `vat-rates-page.test.ts:19` (« `vi.mock('$lib/features/vat-rates/vat-rates.api', …` ») ; la page des taux importe
  `resetVatRatesCache` du **fichier du store**, que ce mock de l'API ne touche pas : compatible (le test moque en plus le
  store pour espionner le vidage) ; (5) `invoices/[id]/+page.svelte:672-677` (« `err.code === 'FISCAL_YEAR_INVALID'
  ||` » … « `err.code === 'LATER_FISCAL_YEAR_CLOSED'` ») : tenu, le code s'y ajoute ; (6) `InvoiceForm.svelte:270`
  (« `const inactiveRates = $derived(` ») et `:742` (« `if (vatOptions.length > 0 &&
  !vatOptions.includes(l.vatRate)) {` ») : décalées de quelques lignes depuis `fb291efc2`, contenu tenu. Autres lignes
  citées : décalages sans changement de contenu ; le manuel n'est plus un fichier unique (chapitres, v0.24.0).
- 2026-12-05 — **Développement** (agent de développement, modèle A) : tests d'abord, rouges constatés à chaque tâche
  (T1 : 13 rouges ; T2 : 12 ; T3 : 7 puis 6 ; T4 : 2 ; validation : 1), puis vert. Commits `d7ab2f36e` (store,
  chargeur, facture), `eebb475a0` (fournisseur, assistant), `95ad37139` (articles, refus serveur), `607850f34` (clés,
  garde de l'AC-8), `fc82a1d77` (manuel, E2E), `cabf55ee5` (E2E), `98220a0fb` (svelte-check, dernier commit de code),
  `3b96be18a` (manuel, garde G1). Choix au registre : C-2b-dev-1 à C-2b-dev-8. Gates au Dev Agent Record : nextest
  7595/7596 (le rouge, garde G1 du manuel, corrigé et rejoué 1/1), Vitest 7105, E2E partiel 93/93. Statut `review`.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle A ; rapport `81-2b-review-p1.md`, hors dépôt) : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 5 LOW. **Corrigés** : M-1 (la marque « (non valide au …) » tronquée dans le `<select>` fermé de la
  facture client et de la facture fournisseur : reprise en rouge sous le champ, `aria-describedby` sur le `<select>`,
  `data-testid` `invoice-line-vat-hint` et `supplier-invoice-line-vat-hint` ; manuel FR, deux puces ; captures 01 à 03
  refaites) ; L-1 (article : création ouverte avant la fin du chargement, taux provisoire repointé sur le premier taux
  reçu) ; L-2 (article : le refus « hors vigueur » posé par Entrée s'efface quand un taux en vigueur est choisi) ;
  L-3 (angles morts de la garde de l'AC-8 écrits en en-tête du test). **Sans objet** : L-5 (déjà déclaré au Dev Agent
  Record). **Renvoyé** : L-4 (inventaire des règles du manuel, R043/R044 : hors périmètre, texte d'issue dans le rapport
  de remédiation). Tests rouges sans le correctif constatés (4 rouges : facture, fournisseur, deux de l'article), puis
  verts. Ajouts de tests écrits par l'outil d'édition. Gates : Vitest ciblé 279/279 ; `front.sh` (`review-p1b`) :
  svelte-check 0 erreur, lint-i18n-ownership PASS, Vitest 7107/7107 (404 fichiers), build vert ; E2E partiel
  (`vat-rate-at-date`, `fiscal-years`, port 3462) 10/10 avec la spec temporaire de captures (non versionnée, retirée) ;
  nextest ciblée `binary(textes_coherents)` 50/50 (le manuel change ; aucun Rust, aucun catalogue). Pas de nextest
  complète : aucun fichier de `crates/kesh-db/` touché.
- **Revue de code P2** (passe ciblée sur `003f3484e`, modèle C) : 0 CRITICAL, 0 HIGH, **0 MEDIUM**, 2 LOW — boucle close.
  L-1 (indentation du `<select>` enveloppé dans `SupplierInvoiceForm.svelte`, sans effet) laissé tel quel ; L-2 hors
  périmètre et préexistant (liste des taux reçue vide), déjà listé en issue. Écart de méthode déclaré : la remédiation P1
  a appliqué M-1 aux deux `.svelte` par un script, relu et testé. Tendance : P1 complète 0/0/1/5 → P2 ciblée 0/0/0/2.
  Statut `done` (2026-12-05).
