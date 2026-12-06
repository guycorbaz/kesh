# Story 91-2 : Champ de compte, listes de choix, bornes de saisie (#1005, #1081, #1085, #1166, #1168, #1170, #1185, #1186, #1238, #1335)

Status: drafted

*Fiche écrite le 2026-12-06 (Sonnet 5.5), sur la branche `epic/91-nettoyage-menu-parametres`, tête `c91ced286`
(fusion de `main` à `772c228c1` : `5371d3126`). Epic 91, nettoyage de la semaine : issues sans risque, regroupées par
module (`CLAUDE.md` § *Cadence*). Dix issues, toutes P4 : #1005, #1081, #1085, #1166, #1168, #1170, #1185,
#1186, #1238 et #1335 (étiquettes lues par `gh issue view` : `bug` pour neuf, `technical-debt` pour #1186 ; milestone v0.25.0). Release visée **v0.25.0** (provisoire). **Aucune migration. Aucun changement du contrat de l'API.
Aucun droit changé. Aucune route serveur.** Du frontend, un catalogue i18n (une clé neuve) et le manuel.*

*Code lu à `c91ced286`. Depuis `5371d3126`, `git diff --stat 5371d3126 HEAD -- frontend crates docs` est vide : les
lignes citées valent pour les deux. Les trois composants n'ont pas changé depuis leurs dernières livraisons
(`git log -3` : v0.23.0, v0.22.0, v0.19.1). **Les numéros de ligne des issues sont périmés** (le fichier a grossi depuis la
36-1) : les lignes de cette fiche sont celles d'aujourd'hui.*

## Story

En tant qu'utilisateur qui saisit une écriture, une facture ou une fiche de contact,
je veux que les champs de compte et de contact se comportent comme ils le montrent — une ligne désignée au clavier qui
reste dans la vue, un texte tapé qui n'est ni jeté par un clic sur l'ascenseur ni gardé sans effet, un lecteur d'écran
qui annonce la ligne désignée —, et que les champs à longueur bornée refusent un texte trop long avec un motif au lieu
de le couper en silence,
afin de ne plus voir à l'écran autre chose que ce que Kesh enregistrera.

## Ce qui se lit au code

Chemins relatifs à `frontend/src/` sauf mention. Lignes lues à `c91ced286`.

### Verdict par issue

| Issue | Priorité | Verdict | Preuve au code |
|---|---|---|---|
| #1081 | P4 | **réel**, à traiter | `lib/features/journal-entries/AccountAutocomplete.svelte:613-616` : le `<ul role="listbox">` n'a pas d'`onmousedown` ; seules les options en ont un (l. 625-628). `ContactPicker.svelte:342-347` l'a (V2-7). |
| #1085 | P4 | **réel** | l. 154-160 : l'effet qui jette le brouillon ne suit que `value` (`lastValue !== value`) ; `loadError` repassant à faux ne le jette pas ; `query = draft ?? displayLabel` (l. 142) garde l'identifiant tapé. |
| #1166 | P4 | **réel** | l. 336-340 : en mode dégradé, `Number(target.value)` ; hors `Number.isFinite(n) && n > 0`, `onSelect(null)` ; le champ continue d'afficher le texte (`query`, l. 142). Aucun message. **Voir le défaut voisin ci-dessous (`Number()` indulgent).** |
| #1168 | P4 | **réel** | `grep -n "aria-activedescendant" lib/features/journal-entries/AccountAutocomplete.svelte` : rien ; les `<li role="option">` (l. 623-634) n'ont pas d'`id`. `ContactPicker.svelte:333-336` et `:355` l'ont (modèle). |
| #1170 | P4 | **réel** | l. 126-130 : `displayLabel` rend `labelOf(selected)` = `''` tant que `accounts` ne contient pas le compte ; le champ paraît vide alors que `value` est posée. Le commentaire de `handleEnter` (l. 443-445) la nomme déjà « exception préexistante d'E2, #1170 ». |
| #1185 | P4 | **réel** | l. 197-214 : le troisième terme du filtre compare à `labelOf(a)` (« 3200 — Honoraires », tiret cadratin l. 116) ; « 3200 - Hon » (trait d'union) ne correspond à rien, `showNoMatch` s'affiche. |
| #1186 | P4 (`technical-debt`) | **réel**, trivial | l. 264-268 : `showNoMatch = !loadError && noMatchDraft !== null && draft === noMatchDraft && filtered.length === 0` ; pas de `active.length > 0`, alors que `handleEnter` (l. 433-448) ne pose `noMatchDraft` que si `active.length > 0`. Si `active` se vide ensuite, le message « choisissez un compte dans la liste » reste, faux. |
| #1238 | P4 | **réel**, deux composants | `grep -rn scrollIntoView lib/features/journal-entries/AccountAutocomplete.svelte lib/components/invoices/ContactPicker.svelte` : rien. Listes `max-h-60` (`account-autocomplete-classes.ts:20`) et `max-h-64` (`ContactPicker.svelte:345`), 20 et 50 lignes au plus. |
| #1335 | P4 | **réel** | `lib/features/contacts/ContactPersonsManager.svelte:149-153` : `maxlength` 70, 70, 100, 320, 50. **Les cinq sont refusées par le serveur** : `crates/kesh-api/src/routes/contact_persons.rs:23-26` (constantes), `:96` (prénom, nom), `:102` (fonction), `:109` (e-mail, plus la forme), `:116` (téléphone), tous en `chars().count()`. Le refus s'affiche (`errorMessageOf`, #1343, l. 78-85 du composant). Le retrait du `maxlength` est donc sûr, champ par champ. |
| #1005 | P4 | **réel** | `routes/(app)/bank-accounts/+page.svelte:1660` (création) et `:1958` (modification), `routes/onboarding/+page.svelte:814` (assistant) : `maxlength={BANK_ACCOUNT_DESCRIPTION_MAX}` (60, `lib/features/bank-accounts/format.ts:91`). Le serveur compte en **caractères** (`crates/kesh-api/src/routes/bank_accounts.rs:570`, message « La description ne peut pas dépasser 60 caractères »). L'assistant hérite du défaut (trois sites, pas deux). |

**Aucune issue n'est déjà corrigée par le code.** Aucune ne sort du lot comme défaut de comportement à part entière,
avec **deux réserves** déclarées ici (tranchées par Guy le 2026-12-06, Q1 et Q3) :

- **#1166 cache un défaut voisin, plus grave que son titre** (`AccountAutocomplete.svelte:338-339`) : `Number()` est
  indulgent. `Number('1e3')` vaut 1000, `Number('0x10')` 16, `Number('7.5')` 7,5 : en mode dégradé, taper « 1e3 »
  envoie le **compte 1000** pendant que le champ affiche « 1e3 », et « 7.5 » envoie un identifiant non entier. Ce n'est
  pas une perte de données (mode dégradé seulement, saisie d'un identifiant par un utilisateur qui sait ce qu'il fait,
  le serveur refuse un non-entier) ; mais « 1e3 → compte 1000 » est un faux compte possible. La règle « un identifiant
  se retient seulement s'il est fait de chiffres » (D3) le ferme **dans le même patch**, sans coût. **Décision de Guy
  (2026-12-06, Q3) : le défaut reste dans cette story**, le même `if` porte les deux.
- **#1935** (P3, `aria-expanded` sans `role="combobox"`) touche le même composant : sa propre story, après la 89-7 (§ *Renvoi*, Q2).

### Faits utiles aux décisions

- **Consommateurs de `AccountAutocomplete`** (`grep -rln AccountAutocomplete lib routes`, hors tests) : `routes/(app)/products/+page.svelte`, `ManualMatchModal.svelte`, `TransactionSplitModal.svelte`, `GroupSettlementModal.svelte`, `VatPurchaseAssistant.svelte`, `ConversionAssistant.svelte`, `JournalEntryForm.svelte`, `AccountMirrorField.svelte`, `InvoiceForm.svelte`, `routes/(app)/invoices/+page.svelte`, `routes/(app)/invoices/due-dates/+page.svelte` : le changement atteint tous ces écrans, par le seul composant.
- **`common-loading`** existe (`crates/kesh-i18n/locales/fr-CH/messages.ftl:1114` : « Chargement… ») : #1170 n'exige pas de clé neuve.
- **Une seule clé neuve** : le message de #1166 (`account-autocomplete-id-invalid`), dans les quatre locales.
- **`scrollIntoView` n'existe pas en jsdom** : les tests le posent sur `HTMLElement.prototype` (précédent
  `routes/(app)/journal-entries/[id]/journal-entry-page.test.ts:852`) ; le code l'appelle par `?.()` (précédent
  `GeneralLedgerView.svelte:124`).
- **`aria-activedescendant` est permis sur un `<input>` sans rôle de combobox** ; `aria-expanded`, non. D'où la séparation
  de #1935 (le rôle) et de #1168 (la ligne annoncée).
- **Le manuel ne dit rien du champ de compte** : `grep -rn -i "ne correspond\|aucun compte\|début du numéro\|autocompl"
  docs/manual/fr/chapitres` ne trouve que des phrases d'autres sujets ; la ligne `ecritures-comptables.tex:20` dit
  seulement « **Compte** : sélection dans le plan comptable ». Les règles de la 35-7 et de la 36-1 (brouillon jeté,
  *Entrée*, message) n'y sont pas non plus : c'est un écart préexistant, que la tâche « manuel » comble pour tout le
  champ, pas seulement pour ce que cette story change.

## Décisions de la fiche

- **D1 — #1081.** `onmousedown={(e) => e.preventDefault()}` sur le `<ul>` de la liste, comme sur ses options et comme
  `ContactPicker` (V2-7). Le champ garde le focus au clic sur la barre de défilement.
- **D2 — #1085.** Le brouillon se jette aussi quand `loadError` repasse à faux : un effet qui ne suit que `loadError`
  et assigne `draft = null` (lecture sans suivi du reste). Aucun autre effet de bord : au montage, `draft` est déjà `null`.
- **D3 — #1166.** En mode dégradé, une saisie ne se **retient** que si elle est faite de chiffres seulement
  (`/^\d+$/`), d'une valeur entière sûre et strictement positive. Sinon : `onSelect(null)` comme aujourd'hui **et** un
  message sous le champ, dans la région `role="status"` déjà présente (même place que « aucun compte ne correspond »),
  `aria-invalid="true"` et lié par `aria-describedby`. Le texte tapé reste affiché (il est le brouillon, § #1085) : ce
  qui change, c'est qu'il n'est plus donné pour retenu. Un champ vide ou blanc n'est pas une erreur (effacement).
  Texte du message, fr-CH : « Saisissez l'identifiant numérique du compte (des chiffres seulement). » ; clé
  `account-autocomplete-id-invalid`, quatre locales. *Écarté* : filtrer les caractères non numériques à la frappe — un
  texte qui disparaît sans avertissement est le défaut même de #1005 et #1335.
- **D4 — #1168.** Chaque `<li role="option">` porte un `id` (`account-opt-${uid}-${acc.id}`), le `<ul>` un `id` de liste ;
  le champ porte `aria-activedescendant` = l'`id` de la ligne désignée, **absent** quand rien n'est désigné, la liste
  fermée, ou le mode dégradé. Même condition que `ContactPicker.svelte:333-336`. Le rôle `combobox` et `aria-controls`
  restent hors de cette story (#1935, sa propre story, Q2).
- **D5 — #1170.** Tant qu'une valeur est posée (`value !== null`), que la liste est vide (`accounts.length === 0`) et
  qu'on n'est pas en mode dégradé, le champ montre « Chargement… » (`common-loading`) **comme `placeholder`** (le champ
  reste vide, on ne fabrique pas de texte qu'on prendrait pour une saisie) et porte `aria-busy="true"`. *Écarté* :
  afficher l'identifiant brut comme en mode dégradé — il entrerait dans le filtre de la liste (`query`) et
  changerait ce qu'elle propose pour une valeur non résoluble. L'exception d'E2 que décrit le commentaire des l. 443-445
  se réécrit : le champ ne paraît plus vide pendant le chargement.
- **D6 — #1185.** Le troisième terme du filtre compare des formes **normalisées** : toute suite
  `espaces* (— | – | -) espaces*` devient `—` des deux côtés (libellé et saisie). Seul le terme du libellé est concerné
  (le nom et le numéro ne changent pas : « Frais-bancaires » se cherche toujours tel quel).
- **D7 — #1186.** `showNoMatch` ajoute `active.length > 0` (la condition même sous laquelle `handleEnter` pose le message).
- **D8 — #1238.** Quand une option est désignée et la liste ouverte, elle est amenée dans la vue :
  `scrollIntoView({ block: 'nearest' })` (le défilement le plus court, sans sauter la page), appelé par `?.()`. Un petit
  module **dans `features/journal-entries/`** (à côté de `account-autocomplete-classes.ts`, même couplage que celui que
  `ContactPicker` assume déjà) porte la fonction, lue par les deux composants (DRY). Pas de défilement au survol à la
  souris (rien n'est désigné).
- **D9 — #1335.** Les cinq `maxlength` de `ContactPersonsManager` disparaissent ; le serveur borne et refuse (cf. tableau).
  Aucune borne serveur à ajouter. Le motif s'affiche sous le titre « Personnes de contact » (`role="alert"`, existant).
- **D10 — #1005.** Les trois `maxlength` de la description d'un compte bancaire disparaissent (création, modification,
  assistant) ; le refus du serveur et l'aide « 60 caractères au plus » (déjà visible, quatre locales) tiennent lieu de
  limite. **Aucun contrôle côté écran** : le serveur est la seule autorité, et un comptage en code dupliquerait sa règle.
  La constante `BANK_ACCOUNT_DESCRIPTION_MAX` n'a plus de lecteur : elle part avec son test (`format.test.ts:135-138`),
  pour ne pas laisser une borne morte qui laisserait croire qu'elle sert.

## Recoupements

Contrôle du 2026-12-06 : `git diff --name-only origin/main...origin/<branche>` sur `epic/70-factures-recurrentes`,
`epic/80-baux-loyers`, `epic/89-corrections-p1-p2`, `epic/90-corrections-audit-interface`, `epic/93-dependances-2027`,
`epic/94-nettoyage-issues-simples`, et sur les branches `story/…` poussées qui les nomment (`89-1`, `89-7`, `90-1`, `90-3`,
`94-1`, `80-1a`, `70-1…`). La plupart des branches `story/…` anciennes ne servent pas : leur diff contre `main` rend
toute leur histoire squashée.

- **Aucun des trois composants** (`AccountAutocomplete.svelte`, `ContactPicker.svelte`, `ContactPersonsManager.svelte`)
  ni leurs tests n'est touché par ces epics ni par ces stories. Seule `story/16-1…`/`16-2…` (anciennes, déjà squashées
  dans `main`) les nomment.
- **Epic 94** : `routes/(app)/bank-accounts/+page.svelte:1946` (libellé « Type de compte », clé `bank-accounts-labels-kind-colon`) ;
  mes lignes sont 1660 et 1958 : **voisines à douze lignes, non communes**. La 94 ajoute une clé aux catalogues
  (blocs distincts) et modifie `JournalEntryForm.svelte`, `ManualMatchModal.svelte` (consommateurs de `AccountAutocomplete`,
  pour #1812 : `id` et `ariaLabel` passés au champ, aucune ligne du composant). Elle change aussi `facturation.tex:968`
  (je touche la ligne 49). **`i18n-keys.test.ts` (`sitesTotal`)** : recomptage commun à toute fusion, § Tâches.
- **Epic 89** : `story/89-7` sort dans sa spec E2E `products-vat-disabled.spec.ts:95` l'exclusion
  `.exclude('#form-revenue-account')` (axe, #1935). **Elle n'est pas dans `main`** : #1935 est une story propre
  (Q2) : sa remédiation (« retirer l'exclusion ») attend l'entrée de la 89-7 dans `main`. La 89-7 touche aussi
  `carnet-d-adresses.tex:82-110` (je touche 58-64) et la 89-1 `comptes-bancaires.tex:125-140` (je touche 8) : lignes distinctes.
  La 89-5 touche la page `bank-accounts` (lignes différentes, kickoff).
- **Epic 70** : aucun fichier commun (`git diff --name-only … | grep -E "components/invoices|i18n"` : seuls les
  catalogues, bloc distinct) ; `ContactPicker.svelte` est voisin d'`InvoiceForm.svelte` et `ProductPicker.svelte` que la
  70-1b modifie, fichier distinct.
- **Epics 80, 90, 93** : `facturation.tex` (80-1a, 90-1, 90-3, 94-1 : lignes 35-36, 286, 721, 737, 934, 968, 1074 ; je touche 49) ; rien dans le code de cette story.
- **Epic 91 (91-1a1, 91-1b)** : aucun fichier commun (Paramètres, menu ; ici, composants et pages métier).
  Les catalogues : un bloc chacun.
- **Epic 77** : `ecritures-comptables.tex`, `carnet-d-adresses.tex`, `comptes-bancaires.tex`, `facturation.tex` et
  `onboarding.tex` sont des chapitres que l'Epic 77 réécrit à son rythme : si l'un l'est avant la coupure, le second
  arrivé résout, en gardant les phrases de cette story (règles visibles).
- **Aucun recoupement bloquant.**

## Renvoi : #1935, sa propre story (Q2)

**#1935 — `AccountAutocomplete` : `aria-expanded` sur un `<input>` sans `role="combobox"`** (P3, `bug`, milestone « Plus tard »,
ouverte le 2026-12-06 par la 89-7) n'est **pas dans cette story** et n'est pas comptée dans les dix. **Décision de Guy
(2026-12-06) : sa propre story de correction, après la 89-7** (après l'entrée de la 89-7 dans `main`, et après cette story,
D4 posant les `id` d'option dont elle aura besoin).

Pour cette story à venir, à garder : `role="combobox"` sur l'`<input>` (`AccountAutocomplete.svelte:516-544`, `aria-expanded`
l. 535, `aria-autocomplete` l. 534), `aria-controls` vers la liste, puis retrait de l'exclusion de la spec 89-7. Le rôle
accessible du champ passe de `textbox` à `combobox` : **vingt-deux** `getByRole('textbox')` de `AccountAutocomplete.test.ts`,
ceux de `ManualMatchModal.test.ts:302`, des tests de `JournalEntryForm.*`, `VatPurchaseAssistant.fx`, `InvoiceForm.test.ts`
(quatre `input[role="combobox"]`, qui visent aujourd'hui le seul `ContactPicker` et deviendraient ambigus) et des specs E2E
(`product-revenue-account`, `invoice-revenue-account`, `invoices`) se réécrivent.

## Questions au Project Lead

**Q1 — Règle de splitting : six modules, seuil de cinq.** Les modules de production touchés : (1) `features/journal-entries`
(`AccountAutocomplete`, nouveau petit module de défilement), (2) `components/invoices` (`ContactPicker`), (3) `features/contacts`
(`ContactPersonsManager`), (4) `features/bank-accounts` + la page `bank-accounts` (`format.ts`, `+page.svelte`),
(5) `routes/onboarding` (`+page.svelte:814`, **issue #1005 : l'assistant hérite**), (6) `kesh-i18n` (une clé).
Le kickoff en comptait cinq (sans `routes/onboarding`, que le fichier d'epic ne nommait pas). Les changements sont
mécaniques, indépendants, sans règle comptable, sans cycle de dépendances, et le plafond est une règle
de prévention contre le recyclage en validation. **Retenue : garder la story entière et déclarer la dérogation**
(section ci-dessous), les six modules étant chacun d'une ou deux lignes de production. Variantes : **(b)** sortir
**#1005 en entier** (une issue ne se scinde pas sur deux releases) vers la 91-6 de solde ou vers l'epic de
nettoyage suivant, ce qui ramène la story à cinq modules ; **(c)** scinder en deux stories (champ de compte + liste de
contacts | bornes de saisie). **Décision de Guy (2026-12-06) : variante (a), #1005 reste dans la story.** La dérogation ci-dessous est définitive.

**Q2 — #1935 : ajoutée, ou sa propre story ?** § *Renvoi*. **Décision de Guy (2026-12-06) : sa propre story, après la 89-7.**

**Q3 — Le « 1e3 » de #1166** (§ *Verdict*) : gardé dans cette story (reco), ou ouvert comme issue à part (priorité à fixer
par le Project Lead : le défaut ne s'atteint qu'en mode dégradé, par saisie d'un identifiant exponentiel) ?
**Décision de Guy (2026-12-06) : le « 1e3 » reste dans la story.**

**Q4 — Texte du message de D3 et du placeholder de D5** : « Saisissez l'identifiant numérique du compte (des chiffres
seulement). » et « Chargement… » (clé existante). Non bloquant : se corrige à la relecture du manuel et des captures.
**Décision de Guy (2026-12-06) : texte retenu, faute d'objection.**

## Dérogation règle de splitting

**Décision de Guy du 2026-12-06 (Q1, variante (a)) : la story garde ses six modules et n'est pas découpée.** La story
touche six modules (cinq plus `routes/onboarding`), d'une à trois lignes de production chacun, sans règle métier
changée, sans migration, sans changement d'API. Le découpage n'apporterait que des fusions intermédiaires et deux fois
les gates ; il ne préviendrait aucun recyclage, les dix issues étant indépendantes et déjà revues à leur ouverture.
Nombre de releases : une (v0.25.0).

## Critères d'acceptation

1. **#1081 — la barre de défilement ne jette rien.** Dans un champ de compte **strict** (sans `allowClear`) portant un
   brouillon, un `mousedown` sur le `<ul>` de la liste est empêché (`defaultPrevented`), le champ garde le focus, le
   brouillon et la liste restent.
2. **#1085 — le brouillon d'identifiant ne survit pas au retour de la liste.** Mode dégradé, « 7 » tapé ; `loadError` repasse
   à faux, `value` inchangée : le champ affiche le libellé du compte 7 (ou vide s'il est inconnu), non « 7 ».
3. **#1166 — une saisie non numérique est signalée.** Mode dégradé : « abc », « 7.5 », « 1e3 », « 0x10 », « -3 », « 0 » :
   `onSelect(null)`, le message de D3 s'affiche dans la région de statut, le champ porte `aria-invalid="true"` et
   `aria-describedby` le désigne. « 12 » : `onSelect(12)`, aucun message. Champ vide ou blanc : `onSelect(null)`, aucun
   message. Le message disparaît quand la saisie devient valable ou quand `loadError` repasse à faux. « 1e3 » **n'envoie
   plus 1000.**
4. **#1168 — la ligne désignée s'annonce.** Liste ouverte et option désignée (par la saisie ou une flèche) : le champ porte
   `aria-activedescendant` = l'`id` de cette ligne, et cet `id` existe dans le DOM. Rien de désigné, liste fermée ou mode
   dégradé : l'attribut est absent.
5. **#1170 — le chargement se voit.** `value` posée, `accounts` vide, hors mode dégradé : le champ est vide, son
   `placeholder` est « Chargement… », il porte `aria-busy="true"`. Les comptes arrivés : le libellé du compte, plus de
   `aria-busy`. `value` nulle : le `placeholder` d'origine (« Compte » ou celui du parent).
6. **#1185 — le trait d'union vaut le tiret cadratin.** « 3200 - Honoraires », « 3200-Honoraires », « 3200 – Hon » (tiret
   demi-cadratin) et « 3200 - Hon » désignent le compte « 3200 — Honoraires » (brouillon non blanc, liste ouverte).
   Une saisie sans séparateur (« 3200 », « honor ») se comporte comme avant ; le nom d'un compte portant un trait
   d'union se cherche toujours tel quel.
7. **#1186 — le message ne survit pas à la disparition des comptes.** « zzz » refusé par *Entrée* (message affiché) ; la
   liste des comptes proposables se vide : le message disparaît.
8. **#1238 — la ligne désignée reste dans la vue, sur les deux listes.** Avec 25 comptes (liste du champ de compte) et 50
   contacts (`ContactPicker`), des flèches vers le bas désignent une ligne hors de la vue : `scrollIntoView` est appelé
   sur elle avec `{ block: 'nearest' }`. Liste fermée, ou rien de désigné, ou survol à la souris : aucun appel.
9. **#1335 — le texte collé n'est plus coupé.** Aucun des cinq champs d'ajout d'un interlocuteur ne porte `maxlength`. Un
   texte trop long (prénom de 71 caractères, par exemple) part tel quel ; le refus du serveur s'affiche sous le titre
   « Personnes de contact », le formulaire garde ce qui a été saisi.
10. **#1005 — la description d'un compte n'est plus coupée.** Les champs de description (création, modification,
    assistant de démarrage) ne portent pas `maxlength` ; un texte de plus de 60 caractères part tel quel et le refus du
    serveur (« La description ne peut pas dépasser 60 caractères ») s'affiche, dans les trois écrans. L'aide « 60
    caractères au plus » reste. Un texte de 60 caractères hors du plan de base (60 emojis) n'est plus coupé à 30.
11. **Aucune régression des consommateurs.** `npm run test:unit` : tous les tests de `AccountAutocomplete`,
    `ContactPicker`, `JournalEntryForm.*`, `ManualMatchModal`, `InvoiceForm` passent sans modification d'attente
    (hors les attentes de `maxlength` de la 26-2a, 34-1 et 48-15 qui changent, listées au Dev Agent Record).
12. **Manuel** (FR) : chaque règle du § *Tâche « manuel »* y est écrite ; **PDF régénérés à la release seulement**.
13. **Recette visuelle** : une capture par état du § *Recette visuelle*, au Dev Agent Record et au prompt de la revue.
14. **Gates** : `cargo fmt`/`clippy` sans objet pour le code (aucun fichier Rust ne change), `cargo nextest` des tests
    de `kesh-i18n` (catalogues) ; `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ;
    E2E complet local au dernier commit de code, « vert » au sens de `docs/testing.md` § *Les échecs attendus*.

## Tests rouges d'abord et mutations

Les tests s'écrivent **avant** le correctif, constatés rouges sur la tête de la branche, puis verts. Fichiers :
`lib/features/journal-entries/AccountAutocomplete.test.ts`, `lib/components/invoices/ContactPicker.test.ts`,
`lib/features/contacts/ContactPersonsManager.test.ts`, `routes/(app)/bank-accounts/bank-accounts-page.test.ts`,
`routes/onboarding/onboarding-bank-step.test.ts`, `lib/features/bank-accounts/format.test.ts`.

| AC | Test | Mutation (doit rougir) |
|---|---|---|
| 1 | `fireEvent.mouseDown(ul)` rend `false` (`defaultPrevented`) ; champ strict, brouillon et liste conservés | retirer l'`onmousedown` du `<ul>` |
| 2 | rendu avec `loadError: true`, saisie « 7 », `rerender({ loadError: false })` : `input.value` = libellé | retirer l'effet de D2 |
| 3 | tableau de saisies (« abc », « 7.5 », « 1e3 », « 0x10 », « -3 », « 0 », « 12 », blanc) : appels d'`onSelect`, message, `aria-invalid`, `aria-describedby` | remettre `Number.isFinite(n) && n > 0` ; ne pas poser `aria-invalid` ; message sans région de statut |
| 4 | flèche bas : `aria-activedescendant` = `id` d'une option présente ; rien de désigné / liste fermée / mode dégradé : absent | retirer l'attribut ; poser l'`id` sur le `<ul>` seulement ; ne pas le retirer en mode dégradé |
| 5 | `value: 7`, `accounts: []` : `placeholder` « Chargement… », `aria-busy` ; `rerender` avec les comptes : libellé | calculer le chargement sans `accounts.length === 0` (alors « Chargement… » à tort sur un compte non résoluble après chargement) |
| 6 | trois formes de séparateur + non-régression (« 3200 », nom à trait d'union) | ne normaliser que la saisie (le libellé garde son tiret cadratin : plus de correspondance) ; normaliser aussi le nom (« Frais-bancaires » ne se retrouve plus tel quel) |
| 7 | message affiché, `rerender` avec comptes proposables vides : message absent | retirer `active.length > 0` |
| 8 | `HTMLElement.prototype.scrollIntoView` posé en `vi.fn()` (puis supprimé en `afterEach`) : appelé avec `{ block: 'nearest' }` sur la bonne ligne, deux composants ; non appelé liste fermée, rien désigné | retirer l'effet ; appeler sur `highlight - 1` ; appeler aussi au survol |
| 9 | cinq champs sans `maxlength` (`hasAttribute('maxlength')` faux) ; envoi d'un prénom de 71 caractères : `createContactPerson` reçoit les 71 ; `ApiError` du serveur : alerte avec son message | remettre un `maxlength` sur l'un des cinq |
| 10 | trois écrans : `hasAttribute('maxlength')` faux (précédents : `bank-accounts-page-credit-card.test.ts:173-180`, `onboarding-motif.test.ts:323-330`) ; refus serveur affiché ; l'attente `maxlength === '60'` des tests existants (`bank-accounts-page.test.ts:264,276`, `onboarding-bank-step.test.ts:325`) est **retournée**, non supprimée ; `format.test.ts:135-138` part avec la constante | remettre `maxlength` sur l'assistant seul (le troisième site) |

Une mutation se joue **fichier touché ensuite** (`touch`) : cargo et vitest gardent un cache périmé sinon (leçon
`mutation-restauree-binaire-perime`). Chaque mutation s'écrit au Dev Agent Record avec son résultat.

## Tâches

- [ ] **T0 — Recontrôles** (tous AC) : relire les lignes citées au § *Ce qui se lit au code* sur la tête de la branche ;
  relancer le contrôle de recoupement contre les branches du jour ; vérifier que l'assistant de démarrage affiche le
  refus du serveur sur la description (`routes/onboarding/+page.svelte`, garde `onboarding-catch-guard.test.ts`) ; poser
  les réponses de Q1 à Q4 : **faite** (2026-12-06), elles sont posées à la fiche.
- [ ] **T1 — Tests rouges** (AC 1-10) : écrire les tests du tableau ci-dessus, constatés rouges un à un.
- [ ] **T2 — `AccountAutocomplete`** (D1, D2, D3, D4, D5, D6, D7) ; le petit module de défilement (D8) et son appel ;
  mise à jour des commentaires que le changement périme (l. 443-445, en-tête de `handleBlur`).
- [ ] **T3 — `ContactPicker`** (D8).
- [ ] **T4 — `ContactPersonsManager`** (D9).
- [ ] **T5 — Description d'un compte bancaire** (D10) : page `bank-accounts` (deux sites), assistant (un site),
  constante et son test.
- [ ] **T6 — Catalogues** : `account-autocomplete-id-invalid` dans fr-CH, de-CH, it-CH, en-CH ; recompter
  `sitesTotal` de `i18n-keys.test.ts` **depuis la source** (la 94 le change aussi : à refaire à la fusion).
- [ ] **T7 — Manuel** : § suivant.
- [ ] **T8 — Recette visuelle** : § suivant.
- [ ] **T9 — Gates** : AC 14. Gate ciblé entre deux passes de revue ; gate complet avant push, avant `done`, au dernier
  commit d'une boucle ; base remise à zéro avant le gate complet (`CLAUDE.md` § *Base de gate*).
- [ ] **T10 — Revue** : la boucle de `CLAUDE.md` § *Review Iteration Rule*, prompts versionnés à côté de la fiche, **le
  manuel nommé parmi les axes** (PDF aplati avant de greper), axes exercés et non exercés déclarés.

### Tâche « manuel » (règles visibles, FR)

Chapitres de `docs/manual/fr/chapitres/utilisateur/`, **le `.tex` seul** (aucun PDF commité dans une branche d'epic).

1. **`ecritures-comptables.tex`** (ligne 20, « **Compte** : sélection dans le plan comptable »), un paragraphe *Le champ de
   compte* qui dit, **pour tous les écrans qui l'emploient** : on tape le début du numéro ou un fragment du nom ; la liste
   propose vingt comptes au plus, actifs et imputables seulement (et du type attendu, hors devise quand l'écran ne les
   accepte pas) ; la ligne **désignée** (fond plein) est la seule qu'*Entrée* choisit, et elle reste dans la vue quand on
   parcourt la liste aux flèches ; un libellé retapé (« 3200 — Honoraires ») retrouve son compte, **avec un trait d'union
   comme avec un tiret** ; *Entrée* sur un texte non choisi n'envoie pas le formulaire (la liste s'ouvre, ou le
   message « Aucun compte ne correspond à cette saisie » s'affiche) ; un texte tapé et non choisi **est jeté** au départ du
   champ, le compte retenu réapparaît ; une valeur posée alors que les comptes se chargent s'annonce par « Chargement… » ;
   **si la liste des comptes ne se charge pas**, le champ attend l'**identifiant numérique** du compte, chiffres seulement :
   toute autre saisie est signalée par un message et ne retient aucun compte.
2. **`facturation.tex`** (ligne 49, champ *Contact*) : la liste se parcourt aux flèches, la ligne désignée reste dans la
   vue, *Entrée* choisit la ligne désignée seule ; le texte tapé et non choisi est jeté au départ du champ (sauf sur
   la facture, qui le garde et **bloque l'envoi** tant qu'il est affiché — règle de la 75, à reprendre telle qu'écrite
   au chapitre si elle y figure ; à vérifier à T0).
3. **`carnet-d-adresses.tex`** (lignes 58-64, personnes de contact) : les **bornes** — prénom et nom 70 caractères,
   fonction 100, e-mail 320 (et d'une forme d'adresse valable), téléphone 50 — ; **un texte collé trop long n'est pas
   coupé : il est refusé à l'ajout, avec le motif du serveur**, et la saisie reste dans le formulaire.
4. **`comptes-bancaires.tex`** (ligne 8) et **`onboarding.tex`** (ligne 34) : la description de 60 caractères au plus **se
   compte en caractères** (un emoji compte pour un) ; **un texte plus long n'est pas coupé** : il est refusé, avec le
   motif, à l'enregistrement du compte comme à l'étape bancaire de l'assistant.

Chaque phrase se **greppe** sur les `.tex` avant la revue. Les traductions DE, IT, EN du manuel viendront plus tard
(`CLAUDE.md` § *Documentation à synchroniser*, 4-ter). L'annexe « Ce qui a changé » reçoit sa ligne à la release, par
l'orchestrateur (pas dans la story).

### Recette visuelle

Base de démonstration jetable (jamais le NAS), thème clair, 1440 px, backend lancé **depuis le worktree** (les
catalogues se lisent relativement au répertoire courant). Captures sous `kesh-gate-logs/e91-2/` :

1. Formulaire d'écriture : champ de compte, plan de 25 comptes au moins, **aux flèches**, la ligne désignée en bas de la
   liste visible ; avant et après (la liste défile).
2. Formulaire de facture : champ *Contact*, 50 contacts, même geste ; avant et après.
3. Champ de compte en **mode dégradé** (réponse de la liste des comptes en erreur, par `page.route` ou blocage réseau) : « abc »
   avec le message sous le champ ; « 12 » sans message.
4. Champ de compte à valeur posée **pendant le chargement** (réponse de la liste retardée) : « Chargement… » dans le champ.
5. Champ de compte : « 3200 - Hon » (trait d'union) avec la liste filtrée et la ligne désignée.
6. Fiche d'un contact Entreprise : un prénom de 71 caractères collé, *Ajouter* : le refus du serveur sous le titre ; le
   formulaire intact.
7. Compte bancaire : description de 61 caractères (puis de 31 emojis) : le refus du serveur, le texte intact, dans
   *Comptes bancaires* (création) **et** à l'étape bancaire de l'assistant.

Le clic sur la barre de défilement (AC 1) ne se montre pas en capture : il se prouve par le test.

## Dev Notes

- **Aucune migration, aucune route serveur, aucun droit changé** ; les bornes serveur (#1005, #1335) existent et
  refusent déjà (cf. tableau). Aucune borne à ajouter, contrairement à ce que prévoyait #1335 « sinon ajouter la borne serveur d'abord ».
- **`$derived` / `$effect` de Svelte 5** : D2 et D8 sont des effets ; le motif de `ContactPicker` (`untrack`, suivi d'un
  seul identifiant) est le modèle. `AccountAutocomplete` lit `highlightIndex` (un `$derived` réassignable) : l'effet de
  défilement suit l'**identifiant** de l'option désignée, non l'index seul.
- **Les cas rares s'écrivent** (`CLAUDE.md`) : le comportement d'une valeur persistée qui ne se résout jamais après le
  chargement (compte supprimé) n'est pas traité ici ; D5 n'annonce « Chargement… » que tant que `accounts` est vide.
  Un plan comptable vide et une valeur posée (cas hors usage réel) montrent « Chargement… » durablement : angle mort assumé,
  une phrase au manuel n'est pas justifiée.
- **Écarts connus des issues** : les lignes de #1081, #1085, #1166, #1170, #1186 renvoient à une version plus ancienne du
  fichier (leur `:387-390` est aujourd'hui `:613-616`, etc.). Le défaut reste, la ligne a bougé.
- **Un seul défaut de logique, déjà vu** : D3 (`Number()` indulgent). Le reste est du texte, des attributs et de la
  présentation.

### Modules (règle de splitting)

Voir **Q1** : `features/journal-entries`, `components/invoices`, `features/contacts`, `features/bank-accounts` (avec la
page `bank-accounts`), `routes/onboarding`, `kesh-i18n` : **six**. Les fichiers de test, la fiche et le manuel ne comptent pas.

## Notes de version

- Champ de compte : la ligne désignée au clavier reste dans la vue et s'annonce aux lecteurs d'écran ; un clic sur
  l'ascenseur de la liste ne fait plus perdre le texte tapé ; « 3200 - Honoraires », avec un trait d'union, retrouve
  son compte ; pendant le chargement des comptes, le champ le dit. Si les comptes ne se chargent pas, une saisie qui n'est
  pas un identifiant numérique est signalée. Liste des contacts : la ligne désignée reste dans la vue.
- Personnes de contact et description d'un compte bancaire : un texte trop long n'est plus coupé en silence ; il est refusé,
  avec le motif, à l'enregistrement.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-06 — Fiche écrite (Sonnet 5.5), statut `drafted`. Dix issues relues au code sur `c91ced286` : **aucune déjà
  corrigée** ; les numéros de ligne de cinq d'entre elles sont périmés. Deux réserves déclarées : #1166 cache un défaut
  voisin (`Number()` indulgent : « 1e3 » envoie le compte 1000), fermé par la règle de D3 ; #1935 proposée, non comptée
  (Q2). **Signal de splitting déclaré** (Q1) : six modules, dont `routes/onboarding`, que le kickoff ne nommait pas
  (#1005 : l'assistant hérite) ; dérogation provisoire sous Q1. Recoupements contrôlés sur les Epics 70, 80, 89, 90, 93,
  94 : aucun recoupement bloquant. Aucune validation encore.
- 2026-12-06 — décisions de Guy inscrites (Q1 : variante (a), #1005 reste dans la story, dérogation de splitting définitive ; Q2 : #1935 sa propre story après la 89-7, retirée de « Proposée » et renvoyée au § *Renvoi* ; Q3 : le « 1e3 » reste dans la story ; Q4 : texte retenu, faute d'objection). Entrée passée non réécrite.
