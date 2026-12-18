# Story 82-1b : Assistant de TVA côté serveur — l'écran

Status: done

<!-- Fille de `82-1-assistant-tva-serveur.md` (mère `split`, découpée à sa création le 2026-12-05, choix C-82-1-8).
     Les dépendances, le contexte, les choix C-82-1-1 à C-82-1-7 et les questions Q-82-1-1 à Q-82-1-3 sont dans la
     mère. Lignes citées vérifiées au `grep -nF` sur `epic/82-saisie-recodage` à `4b904e8f6` : elles valent **avant**
     81-5a, qui touchera les mêmes fichiers ; T0 les relit. *(Validation PA1, L-1 : depuis, 81-2b (assistant d'achat,
     manuel), 88-2 (formulaire) et les catalogues ont déplacé des lignes — `JournalEntryForm.svelte` d'environ +16
     (`pendingAssistant` `:591`, `applyAssistant` `:594`, `canWriteEntry` `:602`, montage `:1023`, `<fieldset>` `:965`,
     modale `:1558-1585`, `recoverableAccountId` `:115`, `:147`), `VatPurchaseAssistant.svelte` à 477 lignes (`rateLabel`
     `:104`, exemption `fx-filtre-comptes` `:59`, bouton `:269`), catalogue fr-CH (`vat-purchase-*` `:462-478`,
     `journal-entries-vat-fx-rate`, `-vat-ht-currency`, `-vat-two-currencies` `:4611-4613`), `SITES_GABARIT_ATTENDUS`
     (`i18n-keys.test.ts:1809`), pages d'écritures (`[id]/+page.svelte` `:428`, `:640`), manuel (`ecritures-comptables.tex`
     `:25`, `:55`, `rapports-comptables.tex:527`). Les numéros écrits plus bas sont ceux d'avant ; ce sont les
     **symboles** qui font foi, et T0 relit chaque ligne.)* -->

**Epic** : 82 — Saisie assistée et recodage (`_bmad-output/planning-artifacts/epic-82-saisie-recodage.md`).
**Branche** : `story/82-1b-assistant-tva-ecran`, partie de `epic/82-saisie-recodage` **après la fusion de 82-1a et de
81-5a** (et donc de 81-1b, 81-2b, 81-4a, 81-4b) dans la branche de l'epic. **Issue** : refs #396 (b, c) — aucun
mot-clé de fermeture. **Migration** : aucune.

**Modules touchés : deux** — `frontend` (assistant, formulaire, pages, tests, E2E) et `kesh-i18n` (textes, quatre
locales). **Un troisième seulement si T0 constate que le montage E2E exige de changer le seed de test de `kesh-api`** (inscription TVA et année réglée de la société de démonstration, AC-9) : la story passe à trois modules, sous la borne ; le montage par l'API de 81-3 depuis la spec est préféré. Hors modules : quatre chapitres du manuel utilisateur, `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex`,
`comptabilite-multi-devises.tex`, `annexes.tex` et `rapports-comptables.tex` (AC-8 ; sans PDF : régénérés à la release). Aucun crate Rust touché hors catalogues.

## Dépendances

| Story | Ce que cette fiche en attend | État au 2026-12-05 |
|---|---|---|
| **82-1a** | `POST /api/v1/journal-entries/vat-assistant` (AC-3 : corps, réponse `lines[]` postable avec `part`, `subject`, `method`, `pricesIncludeVat`, `amountMode`, `codeSource`, `vatSource`, `warnings`), refus `VAT_ASSISTANT_*` (AC-4 : dont `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` avec `details.field`, et `VAT_ASSISTANT_CODE_KIND_MISMATCH` jugé dans tous les statuts — règle 0) et leurs messages i18n : quatre clés `-tax-account-{not-configured,wrong-role}-{purchase,sale}` et cinq clés `-line-*` qui rendent les refus de 81-4b **sans rang de ligne** (AC-6, C-82-1a-7 ; le rang 8 retiré par la validation P4 de 82-1a ; Q-82-1b-1 et Q-82-1b-2 de cette fiche, résolues) | **fusionnée, `done`** *(validation PA1, M-5 : la fiche disait « drafted »)* — route, corps et réponse relus au code (`routes/journal_entries.rs:1280-1350` ; `vatCodeId` est **toujours** présent dans la réponse, `null` sans code ; `kesh-core/src/accounting/vat_assistant.rs`, règles 0 et 3 : AC-1) |
| **81-5a** | `LineDraft.vat` (`LineVatDraft` : code, rôle, groupe, provenance, « choisi ») et `uid` attribué par le module au premier geste qui en a besoin (AC-7) ; la marque « choisi » qui soustrait une ligne à la proposition (AC-3) ; le texte du manuel sur l'assistant (AC-12, que cette fiche réécrit, AC-8) ; l'envoi de `vat` au `POST` ; l'état `vatCodes` (AC-1 — **chargé à la date de l'écriture par `CodesALaDate`, avec `atDate`**, comme l'exige « Ce que 81-5a devra reprendre » de 81-1d ; sa fiche, encore `drafted`, dit toujours `listVatCodes()` sans date : **l'adaptation de 81-5a à 81-1d est un préalable de cette story**, sans quoi les libellés « taux à la date » du sélecteur manquent *(validation PA1, M-5)*) et le statut TVA de la date (AC-2, `getVatStatus(entryDate)`) tenus par le formulaire ; le module `vat-lines.ts` (AC-4), qui réemploie `lineVatAmount` ; l'affichage de l'écart (AC-6) et des refus sous la ligne (AC-8) ; **`vat-entry-warnings.ts`** (AC-6 : table close des textes d'avertissement, clés `journal-entries-vat-warning-*`, **réemployée** par l'assistant, AC-3) ; **AC-9, que cette fiche remplace** (ci-dessous) ; **le client de la proposition de code**, nommé **`proposeVatCode`** dans la feature `vat-codes` (81-5a AC-3, T2) — le nom que cette fiche réemploie, sans second client *(validation PA1, M-5 : elle disait `getVatCodeProposal`)* | fiche drafted |
| **81-2b** | AC-3 : `VatPurchaseAssistant.svelte` charge les taux **à la date** (`TauxALaDate`, `vat-rates-at-date.svelte.ts`) — ce chargement **disparaît** avec le choix du taux ; **fusionnée** : son manuel (`ecritures-comptables.tex:25`, paragraphe « Les taux de l'assistant TVA achat »), sa spec Vitest `VatPurchaseAssistant.date.test.ts` et la garde `vat-rates-appels.test.ts` (`FORMULAIRES_DATES`, `:46`) suivent le retrait (AC-4, AC-8) *(validation PA1, M-3)* | **fusionnée** |
| **88-1b, 88-2** (gels de compte) | `409 ACCOUNT_FROZEN` à l'enregistrement, déjà traité par le formulaire (`JournalEntryForm.svelte:902`) : l'assistant n'écrit rien et ne contrôle aucun gel (*Multi-société, RBAC, audit*) *(validation PA1, L-7)* | fusionnées |
| **81-1b** | `frontend/src/lib/features/vat-codes/` : type `VatCodeResponse` (`kind`, `methods`, `active`, `rateCategory`, `code`, `label`), `listVatCodes(date?)` (`vat-codes.api.ts:29`), libellé `codeLabel` (`vat-codes-labels.ts:85`) — relus sur `epic/82-saisie-recodage` après la fusion de 81-1d | fusionnée |
| **81-1c** (codes lisibles) | jeu suisse aux codes lisibles (`TVA`, `TVARED`, `IPM`, `IPI`, `EXPORT`…, `JEU_SUISSE`, `crates/kesh-core/src/accounting/vat_codes.rs:431`), `jurisdiction` des codes, `GET /vat-codes?date=` et `atDate` (taux et chiffre du formulaire à la date) ; les anciens noms (`VN`, `400N`…) n'existent plus | fusionnée |
| **81-1d** (sélecteur de code) | le composant partagé `VatCodeSelect.svelte` (`frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`, props `:39-66`, `data-testid` `:261`), ses fonctions pures (`vat-code-select.ts` : `optionsDuSelecteur` `:109`, `libelleOption` `:162`, `texteDeValeur` `:264`) et le chargeur daté `CodesALaDate` (`vat-codes-at-date.svelte.ts:39`) ; ses textes `vat-codes-select-*` (`fr-CH/messages.ftl:5155-5169`) | fusionnée |
| **81-3** | `VatStatusResponse.setting.pricesIncludeVat` et `.method` (`frontend/src/lib/features/vat-settings/vat-settings.types.ts:28-37`, `:58-64`) | fusionnée |
| **81-4b** | refus `VAT_*` rendus aussi par la route de 82-1a : code et `details` de 81-4b (`details.line`, `details.part`), mais **message sans rang de ligne** (clés `error-vat-assistant-line-*` de 82-1a ; sauf `TaxLineJurisdictionMismatch`, qui garde le message de 81-4b : un code étranger n'est pas offert, AC-1) | **fusionnée** *(validation PA1, M-5)* |

**Ce que cette fiche fait de 81-5a AC-9.** Elle le **remplace** : l'assistant ne pose plus de lignes non codées que le
formulaire coderait après coup ; il insère les lignes **déjà codées** rendues par la route. Disparaissent donc : la
proposition demandée à l'insertion pour la ligne de charge, le codage tardif repéré par `uid`, les règles de réponse
périmée de ce codage, le renoncement à coder quand `deductiblePct` < 100 (la route scinde). Restent, repris : la
confirmation de remplacement du brouillon (`JournalEntryForm.svelte:598-622`, modale `:1523-1545`), la remise à zéro des
séquences du module par `applyAssistant` (AC-7 de 81-5a ; les `uid` des lignes insérées sont attribués par ce module,
jamais par l'assistant), et l'absence de codage quand le compte d'impôt préalable désigné n'a pas le rôle
`VatRecoverable` — devenue le refus `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` affiché dans l'assistant. Les tests de l'AC-9
de 81-5a qui portent sur le codage tardif sont retirés (liste à T0, Change Log).

## Story

En tant qu'**utilisateur qui saisit un achat ou une vente à la main**,
je veux **un Assistant TVA, Achat ou Vente, où je choisis le compte, le code TVA (proposé), le montant de la pièce et sa
TVA facturée, et qui insère dans mon écriture les lignes codées que Kesh calcule**,
afin de **saisir la pièce telle qu'elle est** (TTC ou HT selon la convention de l'année, TVA facturée) et de ne plus
dépendre d'un calcul fait dans le navigateur.

## Acceptance Criteria

**AC-1 — L'Assistant TVA remplace l'assistant d'achat.** `VatPurchaseAssistant.svelte` (441 lignes) est remplacé par
`frontend/src/lib/features/journal-entries/VatAssistant.svelte`, monté au même endroit (`JournalEntryForm.svelte:993-1003`,
création seulement, `{#if !isEdit}`), titre « Assistant TVA », racine `data-testid="vat-assistant"`. **Le panneau reste
repliable** comme aujourd'hui (bouton d'ouverture nommé « Assistant TVA », `aria-expanded`, `aria-controls` ;
`VatPurchaseAssistant.svelte:241-257`) : le chargement des taux à l'ouverture (`ensureRates`) disparaît avec eux.
**Props** : celles d'aujourd'hui (`accounts`, `accountsLoadError`, `onApply`, `multiCurrency`, `entryDate`,
`lookupRate`), moins `recoverableAccountId` (AC-6), plus, tenus par le formulaire (C-82-1b-3), `vatCodes` et le statut TVA de
la date (types de 81-1b et de 81-3 : `VatStatusResponse | null`, `null` tant qu'il n'est pas lu ou s'il est illisible) ;
`onApply` rend `{ lines, description, journal, settled? }` (`settled`, rappel facultatif : AC-3, C-82-1b-8 ; le type de
`pendingAssistant`, `JournalEntryForm.svelte:575`, et les signatures d'`applyAssistant` et d'`handleAssistantApply` le suivent).
`vatCodes` absent, vide ou en échec de chargement : le sélecteur n'offre que « Aucune » et la proposition (la route juge). *(Revue de code P1, L-5, 2026-12-06 : la phrase contredit la règle du masquage ci-dessous, « principales vides » ; le masquage est retenu — `vatCodes` vide masque le sélecteur, la route propose quand même ; C-82-1b-22.)* Il porte : un choix **Achat / Vente** (`vat-assistant-kind`, Achat
par défaut ; groupe de boutons radio nommé, étiquette du groupe « Assistant TVA ») ; le **compte** (« Compte de charge »
à l'achat, « Compte de produit » à la vente, `AccountAutocomplete`) ; le **code TVA**, par le **sélecteur partagé de
81-1d** — `VatCodeSelect` (`frontend/src/lib/features/vat-codes/VatCodeSelect.svelte`, props `:39-66`), **aucune liste
déroulante ni fonction de libellé propre à l'assistant** *(adaptation à 81-1d, C-82-1b-11)* — avec :
`idPrefix="vat-assistant"` (champ `vat-assistant-vat-code`, options `vat-assistant-vat-code-option-<code>`, « Aucune »
`vat-assistant-vat-code-none`, « Autres codes… » `vat-assistant-vat-code-others`) ; `label` = le texte de
`journal-entries-vat-assistant-code` ; `codes` = `vatCodes` du formulaire (la liste du chargeur daté `CodesALaDate` à la
date de l'écriture, avec `atDate`, que 81-5a tient depuis sa reprise par 81-1d — « Ce que 81-5a devra reprendre », AC-1 ;
T0 relit le nom réel) **réduite à ce que la route accepte** *(validation PA1, M-1)* — un filtre de la liste, non une
seconde règle d'offre, **en deux cas selon le statut** : en **méthode effective** (statut connu et assujetti), la règle 3
de 82-1a (`vat_assistant.rs:303-304` ; messages `error-vat-assistant-code-kind-mismatch-{purchase,sale}`) n'admet que le
**genre exact** — `purchase` à l'achat, `sale` à la vente : une acquisition, une correction ou un code hors champ est refusé
(`VAT_ASSISTANT_CODE_KIND_MISMATCH`), on ne les offre donc ni en tête ni sous « Autres codes… » ; en **TDFN, au taux
forfaitaire ou à statut inconnu**, seule la règle 0 tient (`sale` à l'achat, `purchase` à la vente, jugée dans tous les
statuts : `vat_assistant.rs:258-264`) et les autres genres restent offerts sous « Autres codes… » (la route et 81-4b jugent
le reste) **tant que le sélecteur est affiché** — c'est-à-dire **à la vente**, et à l'achat seulement si la méthode est
inconnue : un **achat en TDFN ou au forfait masque le sélecteur** (ci-dessous), si bien que ses acquisitions, corrections
et hors champ (`APSETR`, `COR`, `SUBV`… valent pour toutes les méthodes) ne s'offrent pas dans l'assistant et se codent à
la ligne du formulaire après l'insertion (colonne de 81-5a) *(validation PA2, M-1)* ; « non assujettie » masque aussi le
sélecteur et ne réduit `codes` que par la règle 0 *(validation PA2, L-2)*. **Les codes d'une autre juridiction que `CH` ne
sont offerts nulle part et sortent aussi de `codes`** *(validation PA1, L-2 ; PA2, L-3 : sans quoi une proposition étrangère
serait gardée en tête par `optionsDuSelecteur`, qui garde une `value` présente dans `codes`)* :
`jurisdiction` = `'CH'` (constante nommée de `vat-assistant.ts` : la juridiction du seul compte de TVA désigné que la route
sait employer ; pour un code étranger, `TaxLineJurisdictionMismatch` rendrait le message de 81-4b **avec son rang**, ce
que l'écran ne montre pas) ; `kind` = `purchase` à l'achat, `sale` à la vente (genre préféré : ses codes en tête, groupés ;
hors effective, acquisitions, corrections et hors champ sous « Autres codes… » tant que le sélecteur est affiché, ci-dessus
*(validation PA4, L-1)*) ; `method` =
`setting.method` du statut **connu et assujetti**, sinon `null` (statut inconnu : toutes méthodes, la route juge) — le
sélecteur n'offre alors que les codes valables pour la méthode de la date (`optionsDuSelecteur`, `vat-code-select.ts:109`) ;
le libellé de chaque option est celui du sélecteur, « nom clair, taux à la date (CODE · chiffre) » (`libelleOption`,
`:162`), recalculé quand la date de l'écriture change. **Masqué** quand le statut connu est « non assujettie », où le code ne
se choisit pas (AC-2), et quand **aucun code du genre de l'assistant n'est valable pour la méthode** — les principales de
`optionsDuSelecteur(codes, { kind, method, accountType: null, jurisdiction: 'CH', stored: null, value: null, exclude: null })`
(`codes` déjà réduite comme ci-dessus) sont vides *(validation P3, M-3, reformulée)* : dans le jeu suisse, les codes d'achat
(`IPM`, `IPI` et leurs taux réduit et spécial, par exemple) ne valent qu'en méthode effective, si bien qu'un **achat en TDFN
ou au taux forfaitaire** masque le sélecteur (la route ne propose aucun code et rend deux lignes sans code, 82-1a AC-5),
tandis qu'une vente en TDFN offre ses codes de vente valables. **Un sélecteur masqué n'envoie aucun code** *(validation PA1,
M-2, même règle que la TVA facturée masquée ci-dessous)* : quel que soit le motif du masquage (non assujettie, achat en TDFN
ou au forfait, liste vide), le corps omet `vatCodeId` — la route propose alors le défaut du compte, que la date admet ou non —
et l'instantané de la réponse périmée (AC-3) prend le corps envoyé ; le choix **est gardé** et revient si le sélecteur
réapparaît (changement de date ou de statut). Sans cette règle, un code choisi à une date assujettie puis une date reportée
dans une année non assujettie, ou en TDFN, partirait caché et ferait refuser l'appel (`VAT_CODE_NOT_VALID_FOR_METHOD`,
`line-not-registered`…) sur un champ que l'utilisateur ne voit plus. **Un code choisi qui sort de `codes` par le filtre de
genre** (un code d'acquisition choisi **à la vente** en TDFN, puis la date reportée en méthode effective) **revient à la proposition**, comme
au changement de genre : il ne reste pas affiché `#id` ; seuls l'inactif et le hors méthode restent choisis et marqués.
**La proposition dans le champ** *(C-82-1b-11)* : tant que l'utilisateur n'a rien choisi, `value` = le code proposé pour le
compte choisi à la date de l'écriture, lu par `GET /api/v1/vat-codes/proposal?accountId=&date=` (81-4b,
`crates/kesh-api/src/routes/vat_codes.rs:564`, route `lib.rs:1389` ; par le client que 81-5a ajoute pour la proposition de
ligne, réemployé : **`proposeVatCode`** de la feature `vat-codes`, le nom de 81-5a ; s'il n'existe pas à T0, il s'ajoute à
`vat-codes.api.ts` sous ce nom et le Change Log le dit — jamais un second client, *validation PA1, M-5*), et
`provenance` = sa `source` (`account` ou `equivalence`) : le champ fermé dit « Selon compte : … » ou « Selon compte,
équivalent pour la méthode : … » (`texteDeValeur`, `:264`) ; sans compte, sans proposition ou en échec de lecture,
`value` = `null` (« Aucune ») — et la route juge à l'insertion. Un changement de compte ou de date relit la proposition
tant que rien n'est choisi, **et une lecture dépassée n'écrit rien** *(validation PA1, L-4)* : chaque lecture porte un jeton
(patron de `fxLookupToken`, `VatPurchaseAssistant.svelte:167`) et sa réponse est ignorée si le compte, la date ou le genre ont
changé, ou si le code a été choisi entre-temps ; la lecture ne se fait pas tant que le sélecteur est masqué. Une proposition
dont le code n'est **pas dans `codes`** (code d'un autre genre que la route admet, ou d'une autre juridiction : un compte
« produit » pris à l'achat par exemple) donne `value` = `null` : la route re-propose la même chose à l'insertion et la
refuse par son message, qui dit quoi choisir ; le champ ne montre pas un `#id` sans nom. `onchoose(id)` marque le code **choisi** (`provenance` `null`) ; `onchoose(null)` (« Aucune »)
**ramène à la proposition** : la route ne sait pas recevoir « aucun code » explicitement (`vatCodeId` absent = proposé,
82-1a AC-3), et un « Aucune » qui enverrait la proposition en silence mentirait. Un code **choisi** que la date ou le statut
reçu du formulaire rend inactif ou hors méthode **reste choisi**, marqué « (inactif) » ou « (hors méthode) » par le
sélecteur (`etatDuCode`, `:74` ; 81-1d, Pièges : « un changement de date ne change pas le choix ») — la route juge
(`VAT_CODE_NOT_VALID_FOR_METHOD`, message sans rang) ; le
**montant** ; la **TVA facturée** (facultative) ; la **contrepartie** ; en multi-devises, le **cours** (AC-5) ; le
bouton « Insérer les lignes » (`vat-assistant-insert`). **Changer le genre** (Achat ↔ Vente) ramène le sélecteur de code à
la proposition, vide la TVA facturée et le résultat affiché, et garde les comptes et le montant (un code d'achat
resté choisi sur une vente ferait refuser l'appel : `VAT_ASSISTANT_CODE_KIND_MISMATCH` ; il sortirait d'ailleurs de `codes`). Le choix d'un **taux** et le
chargement de la liste des taux (`getVatRates`, `VatPurchaseAssistant.svelte:9`, `:72-81` ; le chargeur daté de 81-2b)
disparaissent. **Garde des sélecteurs de comptes** *(validation P3, L-1)* : `fx-account-filter-inventory.test.ts`
(37-3b) exige de chaque composant qui offre des comptes soit `excludeForeignCurrency`, soit le commentaire
`fx-filtre-comptes : exempté — …` ; le composant neuf **reprend l'exemption** de l'ancien
(`VatPurchaseAssistant.svelte:56-58` : en multi-devises ses deux sélecteurs offrent les comptes en devise, l'assistant
restreint lui-même à CHF plus une devise), sans quoi la garde rougit. La **TVA facturée** est aussi masquée quand le code
**choisi** n'a pas de catégorie de taux (`rateCategory` nul : vente exonérée ou exportée — la route refuserait
`VAT_ASSISTANT_NO_TAX_LINE`, `no_rate_category`) ; tant que le code n'est pas choisi (proposition), elle reste offerte et la route juge. *(Revue de code P1, L-3, 2026-12-06 : la proposition affichée décide comme un code choisi — sans catégorie de taux, la TVA facturée est masquée et omise ; sans code affiché, elle reste offerte ; C-82-1b-19.)*
**Une TVA facturée masquée n'est jamais envoyée** *(validation P4, M-1)*, quel que soit le motif du masquage (méthode
autre qu'effective, non assujettie : AC-2 ; code choisi sans catégorie de taux : ci-dessus) : le corps l'omet, et
l'instantané de la réponse périmée (AC-3) prend le corps envoyé. Sa saisie est gardée et revient si le champ réapparaît
(changement de code ou de statut) ; seul le changement de genre la vide. Sans cette règle, une valeur tapée avant le choix
d'un code exonéré partirait cachée et ferait refuser l'appel (`VAT_ASSISTANT_NO_TAX_LINE`, 82-1a AC-2 règle 3) sur un
champ que l'utilisateur ne voit plus.

**AC-2 — Le montant suit la convention de l'année.** Le libellé du montant se lit du statut de la date que tient le
formulaire (81-5a AC-2) : assujettie en méthode `effective` et `pricesIncludeVat` vrai → « Montant TTC » ; `effective` et
faux → « Montant HT » ; `net_tax_rate` ou `flat_rate` (TDFN, taux forfaitaire) → « Montant TVA comprise » ; non assujettie
→ « Montant ». Ces quatre libellés se tirent d'**une** fonction pure de `vat-assistant.ts`,
`amountLabelKind(subject, method, pricesIncludeVat)` → `'plain' | 'net' | 'gross' | 'vatIncluded'`, appliquée **au statut du
formulaire comme à la réponse** (`subject`, `method`, `pricesIncludeVat` de 82-1a AC-3) : `amountMode` seul (deux valeurs et
`null`) ne distingue ni « TTC » de « TVA comprise » ni « Montant » d'un statut inconnu *(validation P2, M-1)*.
`subject` faux l'emporte (`plain`) ; `pricesIncludeVat` de la réponse se lit `boolean | null` (`null` hors
assujettissement : fixé par 82-1a, AC-3 et AC-5, *validation P3, L-2, P5, L-3* ; T0 relit la forme réelle de la réponse). L'assistant ne dit pas **pourquoi** une société est non
assujettie (`not_registered` ou `year_not_set`) : le motif est celui de l'avis du formulaire (81-5a AC-2), qui s'affiche
sous le tableau pour une année non réglée (*validation P3, L-10*). Le statut n'est
**connu** que s'il est lu **et** que sa `date` (`VatStatusResponse.date`, `vat-settings.types.ts:58-59`) est la date de
l'écriture : pendant la lecture du statut d'une nouvelle date, 81-5a garde celui de la précédente (81-5a AC-1), que l'assistant
tient alors pour inconnu. **Statut inconnu** (pas encore lu, illisible, ou d'une autre date) → « Montant », et la **réponse fait
foi** : aucun refus « convention changée » n'est opposé tant que le statut est inconnu (sinon une société assujettie dont le
statut ne se lit pas ne pourrait jamais insérer) ; les lignes sont insérées au mode que la réponse rend, le libellé du champ le
suit ensuite (même mécanisme que ci-dessous), et l'avis « Montant lu comme : {libellé} » (`vat-assistant-amount-read`,
variable `$label` = le libellé résolu, région `role="status"`) dit après l'insertion comment le montant a été lu. La TVA
facturée n'est offerte qu'en méthode `effective` ou statut inconnu (sinon masquée, et jamais envoyée).
Après l'appel, avec un statut **connu**, la réponse fait foi : si `amountLabelKind` de la réponse diffère de celui du
libellé affiché (statut changé entre-temps ; y compris `plain` contre `net`, société devenue non assujettie à la date, et
`gross` contre `vatIncluded`, passage en TDFN, où le montant se lit pareil mais où aucune ligne de TVA n'est rendue),
l'assistant n'insère rien, affiche l'avis « La convention de prix de l'année a changé : vérifiez le montant »
(sans variable), et **tient le genre rendu pour la date en cours** : le libellé du champ passe à ce genre et y reste jusqu'au prochain
changement de date ou de statut reçu du formulaire (sans quoi le clic suivant rendrait le même avis). Le montant se lit par la
lecture du journal (`readJournalAmount`, règles de la 36-3 : apostrophe des milliers admise, « 1.234 » ambigu, montant
qui s'arrondit à 0.00 refusé), messages existants (`journal-entry-form-amount-*`, `VatPurchaseAssistant.svelte:307-328`) ;
même lecture pour la TVA facturée (0.00 admis), ses refus sous son champ (`data-testid`
`vat-assistant-invoiced-vat-ambiguous`, `-unreadable` ; textes : les deux mêmes messages `journal-entry-form-amount-*`,
aucune clé neuve — *validation P6, L-3*).

**AC-3 — L'insertion appelle la route, puis insère.** « Insérer les lignes » appelle `POST
/api/v1/journal-entries/vat-assistant` (client neuf `postVatAssistant` dans `journal-entries.api.ts`) avec `kind`,
`date` (date de l'écriture du formulaire), les deux comptes, `vatCodeId` (absent tant que le code n'est pas choisi, après le choix d'« Aucune » et **tant que le sélecteur est masqué** : AC-1, C-82-1b-11, C-82-1b-12),
`amount` et `invoicedVat` normalisés (point décimal, sans apostrophe ; `invoicedVat` absent si le champ est vide ou masqué, AC-1). Bouton désactivé (et motif affiché, patron
d'aujourd'hui `:189-202`, `:400-432`) tant que : un compte manque ou le montant est vide (motif
`vat-assistant-incomplete`), le montant n'est pas utilisable (messages de lecture, AC-2), les deux comptes
sont égaux (`-same-account`), la date n'est pas valide (`-date-invalid`), le cours en devise est illisible (AC-5,
`journal-entries-fx-rate-invalid`, existant), ou un appel est en vol (`aria-busy`, sans texte). La saisie figée désactive
déjà le bouton : l'assistant est monté dans le `<fieldset disabled>` du formulaire (`JournalEntryForm.svelte:946`), et
il ne reçoit **aucune** prop de phase *(validation P2, L-7)*. À la réponse `200` : les `lines` deviennent des `LineDraft`
(**sans `uid`** : l'identité de ligne est attribuée par le module de 81-5a au premier geste qui en a besoin, AC-7 de 81-5a,
et `applyAssistant` remet ses séquences à zéro ; un compteur propre à l'assistant doublerait des `uid` et adresserait une
proposition à la mauvaise ligne — *validation P2, M-3* ; `vat` recopié en `LineVatDraft` de 81-5a, code, rôle et groupe
de la réponse, marqué **choisi** et de provenance tirée de `codeSource`, C-82-1b-7 ; `debit` / `credit` en chaînes, la
valeur `"0.00"` du côté vide devenant `''`, patron d'aujourd'hui), le code
retenu s'affiche **sous le sélecteur, sans en changer la valeur** (le sélecteur reste sur la proposition, afin qu'un
changement de compte re-propose), sur une ligne dont le texte est **celui du sélecteur** : `texteDeValeur` de 81-1d
(`vat-code-select.ts:264`) avec `value` = `vatCodeId` de la réponse, `provenance` = `codeSource` (`account` →
« Selon compte : … », `equivalence` → « Selon compte, équivalent pour la méthode : … » ; `entered` ou `null` → le libellé
seul), `codes` = `vatCodes` **non réduite** (le code retenu peut être d'un genre que le sélecteur n'offre pas), `method` =
la méthode de la réponse, `accountDefault` = `null` (jamais « (défaut du compte) » : le code retenu se dit par sa
provenance), `locale` = celle de l'écran *(validation PA1, L-3)* — soit « nom clair, taux à la date (CODE · chiffre) »,
marques comprises, et **aucune clé neuve ni fonction de libellé propre à l'assistant** *(validation P3, L-8 ; adaptation à
81-1d : les clés `-code-proposed`, `-code-source-account`, `-code-source-equivalence` sont retirées de l'AC-7)* ; `vatCodeId` `null` de la réponse (82-1a le rend **toujours**, `null` sans code : `VatAssistantResponse.vat_code_id`,
`Option<i64>` sans `skip_serializing_if` ; la lecture tolère aussi un champ absent, *validation P7, L-2, PA1, L-6* ; aucun
code : achat en TDFN, non assujettie sans défaut du compte) → aucune ligne de code retenu ; un code absent de `vatCodes` (liste en échec) → `#id`,
ce que `texteDeValeur` rend déjà, comme le libellé proposé ci-dessous *(validation P6, L-4)*, et l'insertion passe par `handleAssistantApply` (confirmation de
remplacement si le brouillon n'est pas vierge, `:598-605`). **Ce que l'assistant montre après l'appel n'est montré que si les lignes sont
entrées** *(validation P3, M-1)* : les avertissements (ci-dessous), l'avis « Montant lu comme » (AC-2) et le code retenu
parlent de lignes du formulaire, et le brouillon peut ne pas les recevoir (« Annuler », Échap, clic à côté ou saisie figée
pendant la confirmation). Le résultat de `onApply` porte donc un rappel `settled(applied: boolean)` : `applyAssistant`
l'appelle avec `true` ; chaque chemin qui abandonne la confirmation en attente (le bouton *Annuler*, `onOpenChange`
fermé, l'effet de gel `:613-615`) ou qui refuse l'insertion (`canWriteEntry(phase)` faux, `:586`) l'appelle avec `false`.
`settled` s'appelle **une seule fois** par réponse : le formulaire le porte avec le résultat en attente et l'appelle là où
il vide `pendingAssistant` (une seule fonction pour tous ces chemins), et l'assistant ignore tout appel après le premier
*(validation P4, L-4 ; `onOpenChange` de bits-ui 2.16.5 ne part que sur une fermeture interne — Échap, clic à côté —,
`bits/dialog/components/dialog.svelte:16-21`, non sur le bouton *Annuler*, qui vide l'état lui-même)*.
L'assistant garde sa réponse en attente tant que `settled` n'est pas venu, l'affiche sur `true` et l'efface sur `false`
(la saisie de l'assistant reste, rien n'est annoncé pour des lignes absentes) ; `settled` est facultatif dans le type
(le stub de test ne l'appelle pas, les tests du formulaire l'exercent avec un `vi.fn()`) ; le journal devient « Achats » à l'achat, « Ventes » à la vente
(`applyAssistant`, `:578-596`, gagne le journal dans son résultat) ; le libellé proposé (seulement si le libellé est
vide, comme aujourd'hui) : « Achat — {code} » / « Vente — {code} », `$code` = le code court (`code` de 81-1b, par exemple `IPI` dans le jeu de 81-1c) du
code retenu lu dans `vatCodes`, `#id` s'il n'y est pas (liste en échec) ; « Achat » / « Vente » sans code (clés
`-description-*` et `-kind-*`, AC-7).

**Réponse périmée.** Le jeton d'appel (patron `fxLookupToken`, `:145-162`) porte **l'instantané du corps de la requête**
(genre, date, comptes, code, montant, TVA facturée) **et** le cours de l'assistant ; une réponse n'insère rien si, à son
arrivée, l'un d'eux a changé, ou si un autre appel est parti entre-temps ; si la saisie s'est figée entre-temps, la
garde existante d'`applyAssistant` (`canWriteEntry(phase)`, `JournalEntryForm.svelte:586`) n'insère rien.
Les champs de l'assistant ne sont pas désactivés pendant l'appel (la réponse est courte) : c'est la comparaison qui
protège les montants, non l'espoir qu'on n'y touche pas.

**Avertissements.** Les `warnings` de la réponse s'affichent dans l'assistant après l'insertion, **par la table de
81-5a** (`vat-entry-warnings.ts`, AC-6 de 81-5a : `VAT_AMOUNT_DEVIATION` et `VAT_RATE_MISSING_AT_DATE`, un code inconnu
par son code ; « Ligne n » = `line` de l'avertissement tel quel : les lignes de la réponse remplacent toutes celles du
brouillon, dans leur ordre, si bien que le rang de la réponse **est** celui du formulaire — `formIndexOfServerLine`, qui
traduit le rang d'un corps envoyé où des lignes vides ont été sautées, ne s'applique pas ici, *validation P2, L-1*), jamais
par des textes propres à l'assistant : un seul jeu de phrases pour l'écran et pour l'envoi (DRY). `warnings` absent de la
réponse (82-1a l'omet quand il est vide) vaut liste vide. Ils s'effacent au prochain appel ou au prochain changement de la
saisie de l'assistant. Ils n'empêchent rien. **En devise** *(validation P6, L-5 ; C-82-1b-10)*, la route calcule dans
la devise de la pièce (AC-5) : `expected` et `found` d'un avertissement sont des montants **en devise**, que l'assistant
affiche suivis du code ISO de la devise entre parenthèses (étiquette non traduite, comme à côté du champ du montant,
aucune clé neuve), afin de ne pas les confondre avec les CHF des lignes insérées. L'écart de la TVA facturée
s'affiche donc deux fois, légitimement : une fois ici, à l'insertion, et sous la ligne par le calcul d'écart du formulaire
(81-5a AC-6a), qui le suit tant que les lignes existent (C-82-1b-5).

**Refus et erreurs.** Refus `400` : le message du serveur s'affiche tel quel dans l'assistant, sans rien insérer
(`VAT_ASSISTANT_*`, `VAT_CODE_*` et les refus de 81-4b). **Ces messages ne nomment aucune ligne** *(validation P3, M-2 ;
C-82-1a-7, qui tranche Q-82-1b-1)* : 82-1a garde le code et les `details` de 81-4b (`details.line`, `details.part`) mais
rend, pour les refus qu'une proposition peut produire, des messages sans « Ligne n » (clés `error-vat-assistant-line-*`) ;
l'assistant n'en tire aucun rang ni aucun ancrage, et un test vérifie que le message affiché est celui du serveur,
mot pour mot. Le compte de TVA pris pour l'un des deux comptes rend `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`
(`details.field` : `accountId` ou `counterpartyAccountId`) ; le compte de TVA non désigné ou de mauvais rôle, quatre
messages selon le genre et le motif (impôt préalable à l'achat, TVA due à la vente). Toute autre réponse d'erreur
(`403`, `404` d'un compte disparu, `5xx`) : son message s'il en porte un, sinon l'avis générique (`-network-error`, dont
le texte est neutre — « Le calcul de l'assistant n'a pas abouti : réessayez » — pour servir aussi hors réseau, *validation
P3, L-6*) ; erreur réseau : le même avis. Dans tous ces cas rien n'est inséré, la saisie de l'assistant reste.

**États et accessibilité.** Les refus, l'avis « convention changée » et les erreurs de lecture du montant s'affichent
dans une région `role="alert"` ; les avertissements et l'avis « Montant lu comme : {libellé} » (AC-2) dans une région `role="status"` ;
chaque champ porte son `<label>` associé, `aria-invalid` quand sa lecture est refusée et `aria-describedby` vers son
message ; le motif de désactivation du bouton est un texte visible relié au bouton par `aria-describedby` ; pendant l'appel
le bouton porte `aria-busy`. Le focus reste sur « Insérer les lignes » après un refus ; après une insertion, la
confirmation de remplacement garde le comportement de la 78-3 (focus initial sur « Annuler », retour sur
« Insérer les lignes », `JournalEntryForm.svelte:1523-1545`). Tout cela se teste (Vitest : rôles et attributs ; E2E : focus).

**AC-4 — Le calcul frontal retiré.** `frontend/src/lib/features/journal-entries/vat-purchase.ts` est **supprimé** :
`buildPurchaseVatLines` (`:77-103`), `purchaseVatEntry` (`:150-159`), `foreignPurchaseVatEntry` (`:189-245`) et
`round2` (`:48-50`) disparaissent sans remplaçant ; `lineVatAmount` (`:40-45`) **déménage** dans `vat-lines.ts` (le
module de 81-5a, qui l'emploie déjà) avec ses tests, et ses importeurs suivent
(`frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts:11` — la facture fournisseur garde son calcul
jusqu'à TVA-5.5 —, `vat-lines.ts`) ; `isDraftLineNonEmpty` (`:253-260`) déménage dans `form-helpers.ts`
(importeurs `JournalEntryForm.svelte:40` **et `fx-lines.test.ts:39`**) ; `readHtAmount` et `htAmountProblem`
(`:120-141`) deviennent la lecture des montants de l'assistant dans `vat-assistant.ts` (module neuf, fonctions pures :
lecture des montants, corps de la requête, conversion de la réponse en `LineDraft`, libellé). `vat-purchase.test.ts` et
`VatPurchaseAssistant.fx.test.ts` sont remplacés par `vat-assistant.test.ts` et `VatAssistant.test.ts` (le client
d'API simulé) ; **`VatPurchaseAssistant.date.test.ts`** (81-2b : huit cas du chargement daté des taux de l'assistant, que
le composant neuf n'a plus) est **supprimé** — ce que la date change se teste autrement (libellés d'option recalculés,
proposition relue : AC-9) —, **et la garde `frontend/src/lib/features/vat-rates/vat-rates-appels.test.ts` perd
`VatPurchaseAssistant.svelte` de `FORMULAIRES_DATES` (`:46`)** (sans quoi elle rougit : « introuvable ») ainsi que de son
commentaire d'en-tête (`:12`), et `vat-rates-at-date.svelte.ts:3-4` ne cite plus l'assistant (« les trois formulaires
datés » devient « les deux ») : le chargeur `TauxALaDate` reste celui d'`InvoiceForm` et de `SupplierInvoiceForm`
*(validation PA1, M-3)* ; de même le commentaire d'en-tête de `vat-rates-at-date.test.ts:3` (« facture, facture
fournisseur, assistant TVA achat ») *(validation PA2, L-1)* ; **`fx-support.test.ts`** (`:5`, `:19`, `:216-238` : les cas de `foreignPurchaseVatEntry`, dont
« ligne CHF dérivée arrondie à 0.00 ») perd ce bloc, **porté** dans `vat-assistant.test.ts` sur la conversion de la
réponse (mêmes cas, mêmes montants attendus), et son commentaire d'en-tête ne cite plus `vat-purchase.ts`. Commentaires
qui citent l'ancien composant, à suivre : `AccountAutocomplete.test.ts:8`, `AccountAutocomplete.svelte:81`,
`test-stubs/VatAssistantStub.svelte:1`. **Les commentaires d'historique des compteurs** de `i18n-keys.test.ts` (`:993-995`,
`:1046` : ce que les stories 36-3 et 37-x ont ajouté à `sitesTotal`, `VatPurchaseAssistant.svelte` et
`vat-purchase-ht-below-centime` compris) sont des relevés datés : ils **restent tels quels** (`CLAUDE.md`, *Recompter
n'est pas réécrire l'historique*) ; seule une ligne neuve s'ajoute au-dessus de `sitesTotal` pour cette story (AC-7)
*(validation P2, M-6 : la P1 faisait réécrire `:995`)*. Les commentaires de `JournalEntryForm.svelte` qui décrivent le
code présent sous l'ancien nom — `:572` (« Assistant TVA achat (Story 18-1c) : lignes en attente… ») et `:1519`
(« Modale de confirmation de remplacement par l'assistant TVA achat… ») — suivent le nouveau nom *(validation P6, L-2)* ;
celui de `:112` part avec la prop (AC-6). Contrôle *(validation P5, M-2 : le dossier `frontend/scripts` portait dix-sept entrées
`VatPurchaseAssistant.svelte:…` que le contrôle ne lisait pas ; L-1 : quatre commentaires nommaient « l'assistant TVA achat »)* :
`grep -rnE "vat-purchase|VatPurchase" frontend/src frontend/tests frontend/scripts docs` ne rend plus que les trois clés
`vat-purchase-replace-*` (C-82-1b-2 ; dont leurs trois entrées de `lint-i18n-ownership.js:119-121`), les commentaires
d'historique de `i18n-keys.test.ts` ci-dessus (et l'historique de même nature que T0 trouverait, listé au Change Log)
et, dans les fiches, leurs citations de l'existant ; `grep -rniE "assistant (tva )?(d'achat|achat)" frontend/src` ne rend plus que
des relevés datés : les commentaires de `amount-ambiguity.ts:10`, `balance.ts:97` (qui disent où la lecture « 1.234 » s'applique)
suivent le nouveau nom, ceux de `journal-entries/+page.svelte:63`, `:203` partent avec `recoverableAccountId` (AC-6),
ceux de `vat-rates-at-date.svelte.ts:3-4` et de `vat-rates-at-date.test.ts:3` suivent aussi (*validation PA1, M-3 ; PA2, L-1*) ; `grep -rnF "lineVatAmount" frontend/src` ne rend que `vat-lines.ts`, ses tests,
`supplier-invoice-form.ts` et les usages de 81-5a.

**AC-5 — Devises (C-82-1-5).** En société multi-devises, les règles de 37-3b restent : la charge (ou le produit) et la
contrepartie ne peuvent être de deux devises différentes (message **existant** `journal-entries-vat-two-currencies`,
`VatPurchaseAssistant.svelte:403`, clé gardée ; son **texte** « La charge et la contrepartie… » serait faux sur une vente :
il devient « Le compte et la contrepartie sont dans deux devises différentes… » dans les quatre catalogues
(`fr-CH/messages.ftl:4559`) et dans le repli du composant — *validation P2, L-3*), le sélecteur de l'autre compte n'offre que CHF et la devise choisie
(`accountsForCurrencies`), le cours est proposé par `lookupRate` et modifiable (`vat-assistant-fx-rate`, validé par
`readRate` ; libellé **existant** `journal-entries-vat-fx-rate`, `:366`, gardé). Le **montant** reste dans la devise de la
pièce : le code ISO de la devise s'affiche à côté du champ (étiquette non traduite, remplace l'ancien libellé
`journal-entries-vat-ht-currency`, `:291`, qui annonçait « HT » à tort dans une année « TTC » ; la clé est retirée, AC-7).
La route reçoit les montants **dans la devise de la pièce** ; la conversion de sa réponse, dans `vat-assistant.ts`, reprend
la règle de `foreignPurchaseVatEntry` (`vat-purchase.ts:201-230`) **ligne par ligne selon la devise du compte de la ligne**
(non selon son rôle : la ligne de la part non déductible suit le compte principal) : une ligne sur un compte en devise
porte `foreign { amount, side, rate }` et son CHF `syncDerivedChf` ; une ligne sur un compte CHF — la ligne de TVA
toujours — reçoit `computeChf(montant, cours)` marquée `chfFromForeign`. Si le compte d'une ligne rendue (celui de TVA, que
la route a choisi) est en devise **et d'une autre devise que celle de la pièce**, rien n'est inséré : refus
`journal-entries-vat-two-currencies` (une écriture ne porte qu'une devise étrangère) *(validation P3, L-7)*. Une ligne CHF qui s'arrondit à 0.00 : refus
`FX_LINE_ROUNDS_TO_ZERO` affiché **à l'insertion** (le calcul se fait au serveur : il ne s'annonce plus par avance sur
le bouton, écart assumé avec `VatPurchaseAssistant.svelte:408-415`), par `foreignProblemMessage` (`fx-refusals.ts:104-113`,
DRY, message `journal-entries-fx-rounds-to-zero`), rien n'est inséré. L'écart d'un centime des arrondis reste soldé par le
bouton de différence de change du formulaire.

**AC-6 — Le compte d'impôt préalable ne passe plus par les pages.** La route choisit le compte de TVA (C-82-1-4) :
la propriété `recoverableAccountId` du formulaire (`JournalEntryForm.svelte:112-113`, `:145`) et sa lecture par les
pages (`routes/(app)/journal-entries/+page.svelte:65`, `:205-206`, `:425` ; `[id]/+page.svelte:402`, `:425`, `:615`),
**avec les appels `getInvoiceSettings()` qui ne servaient qu'à cela** (`+page.svelte:204-206` ; `[id]/+page.svelte:420-427`,
où l'appel est l'un des quatre de `Promise.allSettled`), sont retirées **si** 81-5a ne les emploie plus ailleurs (T0 le
relit ; sinon elles restent et le Change Log le dit). Le refus `VAT_ASSISTANT_TAX_ACCOUNT_MISSING` (`details.reason` :
`not_configured` ou `wrong_role`), que la route rend en **quatre messages** selon le genre et le motif
(`error-vat-assistant-tax-account-{not-configured,wrong-role}-{purchase,sale}`, 82-1a AC-6 : le compte d'impôt préalable
à l'achat, le compte de TVA due à la vente), remplace l'avis `vat-purchase-config-required`
(`VatPurchaseAssistant.svelte:259-265`) : l'écran affiche le message du serveur tel quel et ne tient aucun texte de
remplacement *(validation P3, M-2 ; Q-82-1b-2 résolue par 82-1a)*. **Le garde-fou « la charge ou la contrepartie n'est pas le
compte d'impôt préalable »** (`vat-purchase-recoverable-conflict`, `:425-432`) **disparaît de l'écran**, qui ne connaît
plus ce compte : c'est la route qui refuse, par `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` (`details.field` : `accountId` ou
`counterpartyAccountId`, 82-1a AC-4, C-82-1a-7 ; ce n'est plus un `VALIDATION_ERROR` générique), et son message s'affiche
tel quel (C-82-1b-4).

**AC-7 — i18n, quatre locales, gardes.** Clés neuves, bloc propre à la story, dans
`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`. **Préfixe imposé par le lint de propriété** *(validation
P5, M-1)* : `VatAssistant.svelte` et `vat-assistant.ts` vivent dans `features/journal-entries/`, dossier à tiret, où
`keyBelongsToFeature` (`frontend/scripts/lint-i18n-ownership.js`) n'admet que les clés commençant par
`journal-entries-` (ou d'un espace global : `error`, `common`, …) ; des clés `vat-assistant-*` rougiraient le lint, et
`KNOWN_VIOLATIONS` (dette #30) ne s'allonge pas pour du texte neuf (81-5a AC-11 a tranché de même : `journal-entries-vat-*`).
Les clés neuves s'écrivent donc **`journal-entries-vat-assistant-<suffixe>`** au catalogue et dans les sites `i18nMsg`
(`journal-entries-vat-two-currencies` suit déjà ce patron) ; dans toute la fiche, un identifiant `vat-assistant-<suffixe>`
qui désigne un **texte** (AC-2, AC-3 : `-amount-read`, `-incomplete`, `-same-account`, `-date-invalid`…) est cette clé par son
suffixe, tandis que les `data-testid` gardent `vat-assistant-<suffixe>` (aucune garde ne les rapproche des clés) ; les clés
d'erreur de 82-1a (`error-vat-assistant-*`) sont dans l'espace global `error`, inchangées. Liste des suffixes :
`-title`, `-kind-purchase`,
`-kind-sale`, `-account-purchase`, `-account-sale`, `-code` (nom accessible du sélecteur de 81-1d), `-amount`, `-amount-net`, `-amount-gross`, `-amount-vat-included`, `-invoiced-vat`,
`-invoiced-vat-hint`, `-counterparty`, `-insert`, `-description-purchase`, `-description-sale`, `-mode-changed`, `-network-error`, `-same-account`,
`-amount-below-centime`, `-amount-read` (`$label`, AC-2), `-incomplete`, `-date-invalid` (motifs du bouton, AC-3)
(vingt-trois clés par catalogue ; les trois dernières, *validation P2, M-2* ; vingt-six avant l'adaptation à 81-1d, qui retire `-code-proposed`, `-code-source-account` et `-code-source-equivalence` : la proposition et sa source se disent par les textes du sélecteur, `vat-codes-select-by-account`, `-by-equivalence`, `-none`, jamais recréés ici — 81-1d, « Ce que 81-5a devra reprendre », AC-11). Variables : `-description-purchase` et
`-description-sale` (`$code`), `-amount-read` (`$label`), identiques dans les quatre locales. **Pas de clé neuve** pour les deux devises, le cours, l'arrondi à zéro
et les avertissements : `journal-entries-vat-two-currencies`, `journal-entries-vat-fx-rate`, `journal-entries-fx-rounds-to-zero`
et la table `journal-entries-vat-warning-*` de 81-5a sont **gardées et réemployées** (AC-3, AC-5). Les clés sont des
littéraux statiques, un site `i18nMsg` chacune (les quatre libellés du montant par une table de quatre littéraux, non par un
gabarit `journal-entries-vat-assistant-amount-${mode}`, sans quoi `sitesNonResolus` bouge) ; les textes DE, IT et EN suivent
`docs/i18n-glossaire.md` (TVA, code, compte de charge, compte de produit).
Retirées (plus aucun site) : les clés `vat-purchase-*` de `VatPurchaseAssistant.svelte` (`fr-CH/messages.ftl:427-440`) **et `journal-entries-vat-ht-currency`** (`fr-CH/messages.ftl:4558` ; site `VatPurchaseAssistant.svelte:291`, AC-5),
**sauf** `vat-purchase-replace-title`, `-message`, `-confirm` (`:441-443`), employées par la modale du formulaire
(`JournalEntryForm.svelte:1531-1545`) et gardées telles quelles (C-82-1b-2). Gardes : parité des catalogues ;
`frontend/src/lib/shared/i18n-keys.test.ts` — `sitesTotal` (`:1458`) **recompté** depuis la source après les
changements (jamais incrémenté de confiance), entrée `VatPurchaseAssistant.svelte  vat-category-` de
`SITES_GABARIT_ATTENDUS` (`:1700`) retirée — le site de gabarit `rateLabel` disparaît (`VatPurchaseAssistant.svelte:95`) :
`sitesGabarit` (`:1470`, 14 sur la branche avant 81-1b et 81-5a, qui en ajoutent chacune un) et le commentaire « Les N
sites de gabarit » (`:1688`) **recomptés** depuis la liste après les fusions ; le préfixe `vat-category-` reste déclaré
(`MOTIFS_DYNAMIQUES` `:1512`, `CARDINALITES` `:1608`), la page des taux l'emploie encore (`:1706`) *(validation P2, L-2)* ; `i18n-repli-divergent-actif.test.ts:231` (`vat-purchase-no-rates`) retirée ; `i18n-entrees-a-variables.test.ts`
(variables identiques) ; **`i18n-libelle-en-dur.test.ts`** *(validation P6, M-1)* : la garde relève toute déclaration
dont le nom finit en `Label`, `Text` ou `Display` (`SUFFIXES`, `.svelte` compris) et borne leur nombre
(`CANDIDATES_ATTENDUES`, `:561`, 195 sur la branche avant 81-5a) et leur partition (`ecartee` 21, `conforme` 174,
`:1078`) ; `rateLabel` (`VatPurchaseAssistant.svelte:92`) **disparaît** avec le composant, et toute déclaration neuve de
`VatAssistant.svelte` ou de `vat-assistant.ts` à l'un de ces suffixes (libellé du montant, de la source du code, du
libellé proposé…) s'y ajoute — `amountLabelKind` n'en est pas une (suffixe `Kind`). Le nombre et la partition se
**recomptent par la garde** après les changements (relevé « expected … to be … » cité au Dev Agent Record), avec une
ligne de commentaire datée au-dessus de `CANDIDATES_ATTENDUES` qui **nomme** chaque déclaration apparue ou disparue,
selon l'usage du fichier ; toute fonction neuve de libellé passe par `i18nMsg` (classe `conforme`), jamais par un
littéral rendu ; `npm run lint-i18n-ownership` vert, **ce que le fichier du lint demande** *(validation P5, M-2)* : dans
`KNOWN_VIOLATIONS` (`frontend/scripts/lint-i18n-ownership.js:94-118`) les dix-sept entrées `VatPurchaseAssistant.svelte:…`
sont **retirées** (le fichier disparaît), les trois `JournalEntryForm.svelte:vat-purchase-replace-*` (`:119-121`) restent, et
**deux entrées sont réécrites à l'identique pour le fichier neuf qui porte l'appel** — `VatAssistant.svelte:journal-entry-form-amount-ambiguous`
et `…:journal-entry-form-amount-unreadable` si le composant rend ces messages, `vat-assistant.ts:…` si c'est le module (le lint
juge **par fichier**, chemin relatif à `frontend/` : l'entrée nomme le fichier où est l'appel `i18nMsg`, *validation P6, L-1*) —,
les deux messages de lecture réemployés (AC-2, sous le champ du montant **et** sous celui de la TVA facturée, deux sites mais une
entrée par couple fichier-clé), même dette #30 que l'entrée de
l'ancien composant (`:102-104`), ni plus ni moins : le nombre d'entrées baisse de quinze ; aucune autre clé réemployée n'est hors
espace (`journal-entries-*`, `error-*`, `common-*`) — T0 relit chaque `i18nMsg` des **deux** fichiers neufs (`VatAssistant.svelte`,
`vat-assistant.ts`) contre le lint ; le bloc de commentaires
`Story 18-1c` (`:94-99`) suit le renommage ; `e2e-selecteurs-traduits.test.ts:177`
(`vat-purchase-assistant.spec.ts :: Valider`) suit le renommage de la spec ; `docs/i18n-glossaire.md:122` (cite `vat-purchase-charge-account`) est mis à jour (le terme « compte de charge » porte désormais `journal-entries-vat-assistant-account-purchase`) ; les commentaires d'historique de `i18n-keys.test.ts` (`:993-995`,
`:1046`) restent tels quels (AC-4). La spec renommée ne vise les contrôles de l'assistant que par `data-testid` (aucune
entrée neuve à l'allowlist de `e2e-selecteurs-traduits.test.ts`, hors le renommage ci-dessus et l'ouverture du panneau par
`/Assistant TVA/`, une regex que la garde ne relève pas).

**AC-8 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/ecritures-comptables.tex` : la mention de l'assistant à
`:21` (« L'assistant TVA achat applique la même règle à son montant HT… ») et le paragraphe « Remplacer le brouillon »
(`:47`, devenus `:21` et `:55`) suivent le nouveau nom, et ce dernier ne dit plus que *Remplacer* « passe le journal à
« Achats » » mais « à « Achats » ou « Ventes » selon le genre » ; **le paragraphe « Les taux de l'assistant TVA achat »**
(`ecritures-comptables.tex:25`, ajouté par 81-2b : « L'assistant propose les taux de TVA en vigueur à la date de
l'écriture… ») devient faux — l'assistant ne propose plus de taux — et est **réécrit** : l'assistant propose le **code** TVA
du compte à la date de l'écriture, dont le sélecteur affiche le taux et le chiffre à cette date, et recharge cette
proposition quand le compte ou la date change *(validation PA1, M-3)* ; **le texte que 81-5a écrit sur l'assistant** dans sa sous-section *Code TVA
des lignes* (81-5a AC-12 : « ce que fait l'assistant TVA achat quand la colonne est là » — codage après coup, renoncement
sans rôle `VatRecoverable` ou à `deductiblePct` < 100) décrit l'AC-9 que cette fiche remplace : il est **réécrit** (les
lignes de l'assistant arrivent codées, et leur code ne suit plus le compte, C-82-1b-7) ou renvoie au paragraphe neuf
*(validation P2, M-5)* ; `annexes.tex:118` (« impôt préalable sur les achats via l'assistant de saisie ») ajoute la TVA
due des ventes saisies à la main ; un paragraphe neuf « L'Assistant TVA » : Achat ou Vente, code proposé, montant TTC ou
HT selon la convention de l'année (*Paramètres → TVA*), TVA facturée prise telle quelle et écart averti (exemple :
TTC 108.15, TVA facturée 8.15), part non déductible portée au compte de la charge, en TDFN ou au taux forfaitaire aucune
ligne de TVA, société non assujettie : deux lignes ; ce qu'il faut configurer (compte d'impôt préalable et de TVA due
désignés et de rôle TVA) ; un avoir se saisit au formulaire (C-82-1-7). `comptabilite-multi-devises.tex:241-243` : le
paragraphe « Achat avec TVA en devise » suit (montant dans la devise, TVA calculée par Kesh, conversion au même cours),
la capture `docs/manual/fr/screenshots/md-assistant-tva-usd.png` (fichier versionné, hors PDF) est **remplacée** par la capture du nouvel écran en devise (légende « L'Assistant TVA en devise : montant en USD et cours USD → CHF ») ; une phrase dit que, même en année « reçu », une écriture saisie à la main porte des lignes ordinaires (conception § 1.5 : seules les factures et leurs règlements passent par les comptes différés) ; en société multi-devises le montant est dans la devise de la pièce. **Le décompte TVA actuel** *(validation P4, M-2)* :
`rapports-comptables.tex:515` (aujourd'hui `:527` : « Elle s'alimente via l'assistant de saisie d'achat […], qui pré-remplit
la ligne d'impôt préalable à partir d'un taux ») devient faux — l'assistant ne part plus d'un taux et la TVA est calculée par
Kesh ou prise de la pièce — et suit le nouveau nom. **Aucune « limite provisoire » du décompte ne s'écrit** *(validation PA1,
M-4 ; décision du mainteneur : les Epics 81, 82 et 83 sortent ensemble, le décompte tiré du grand livre paraît dans la même
release ; Q-82-1b-3 résolue)* : ni au paragraphe neuf, ni sous la TVA due, ni aux notes de version ; la puce « TVA due » de
`rapports-comptables.tex:526` (aujourd'hui, *validation PA3, L-2* ; « comptabilisée automatiquement lors de la validation de chaque facture de vente ») relève de
l'Epic 83 *(validation PA2, L-4 : la fiche citait une phrase « à partir des factures validées » absente du manuel)*, que cette fiche ne touche pas. Le paragraphe neuf ne porte **ni `\section`
ni `\subsection` neuve hors de la structure du chapitre** (garde G29 de `crates/kesh-api/tests/textes_coherents.rs` :
un seul `\section` par chapitre) ; `mise-a-jour-de-kesh.tex:276` (« l'assistant d'achat », notes de la 0.17.8) est un
relevé daté et **reste tel quel** *(validation P3, L-5, reporté ici par la validation P4, L-3)*. **Aucun PDF commité** (régénérés à la release). Le prompt de revue nomme
le manuel (`CLAUDE.md`, § *Le prompt d'une passe doit NOMMER le manuel*).

**AC-9 — Tests et E2E.**
- Vitest : `vat-assistant.test.ts` (lecture des montants, corps de la requête, conversion de la réponse en `LineDraft`
  CHF et en devise, ligne CHF à zéro, libellé) ; `VatAssistant.test.ts` (client simulé : libellé du montant par
  statut (et statut inconnu — non lu, illisible, ou d'une autre date que celle de l'écriture — : insertion au mode rendu,
  aucun refus de convention, avis « Montant lu comme : … »), `amountLabelKind` sur les quatre genres (dont `gross` contre
  `vatIncluded` et `net` contre `plain` : avis), motifs `-incomplete` et `-date-invalid`, autre erreur HTTP (`404`) affichée,
  `warnings` absent, TVA facturée masquée hors effective **et pour un code choisi sans catégorie de taux**, **et alors absente
  du corps envoyé** (valeur tapée, puis code exonéré choisi : le client simulé reçoit un corps sans `invoicedVat` ; code
  imposable rechoisi : la valeur revient et part), `settled` appelé deux fois (le second ignoré), sélecteur de
  code masqué hors assujettissement et ramené à la proposition au changement de genre, **sélecteur restreint aux codes valables
  pour la méthode (achat en TDFN et au taux forfaitaire : masqué ; vente en TDFN : codes de vente valables pour la méthode en tête, les autres genres sauf `purchase` sous « Autres codes… » *(validation PA3, M-1)* ; code
  choisi devenu hors méthode à un changement de date : gardé et marqué « (hors méthode) »)**, **proposition** (« Selon
  compte : … » et « Selon compte, équivalent pour la méthode : … » par un client de proposition simulé, relue au changement de
  compte ou de date tant que rien n'est choisi, `vatCodeId` absent du corps ; « Aucune » choisi → retour à la proposition,
  `vatCodeId` absent), `codes` réduits *(validation PA1, M-1, M-2, L-2, L-4)* : **en effective, aucune option hors du genre exact** (ni `sale`,
ni acquisition, correction ou hors champ à l'achat), **à la vente en TDFN, les autres genres sous « Autres codes… » sauf le genre
opposé** (acquisition et hors champ offerts, aucun `purchase`), **à l'achat en TDFN, sélecteur absent** même si des
acquisitions valent pour la méthode *(validation PA2, M-1)*, **à l'achat à statut inconnu, sélecteur affiché, acquisitions,
corrections et hors champ sous « Autres codes… », aucun `sale`** *(validation PA3, L-1)*, aucun code d'une autre juridiction ni proposé ni offert (fixture à
`jurisdiction` étrangère ; proposition étrangère → « Aucune », *PA2, L-3*) ; **sélecteur masqué → `vatCodeId` absent
du corps** (code choisi en effective, puis date reportée en année non assujettie, ou achat en TDFN : le client simulé reçoit un
corps sans `vatCodeId`, le choix revient quand le sélecteur réapparaît) ; code choisi sorti de `codes` par le filtre de
genre → retour à la proposition ; **proposition dépassée ignorée** (réponse d'un ancien compte arrivée après un changement de
compte ; code choisi entre-temps) et proposition d'un code hors `codes` → « Aucune » sans `#id` ; code retenu par `texteDeValeur`
  (« Selon compte : … », `#id` hors liste) — **les codes des tests se tirent de la fixture `jeu-suisse.test-helper.ts` de
  81-1d ou d'une fixture propre, retrouvés par genre et catégorie, jamais par un ancien nom (`VN`, `400N`…)** ; le
  sélecteur se pilote par ses `data-testid` (`vat-assistant-vat-code`, `-option-<code>`, `-none`, `-others`), le
  comportement du composant lui-même n'est pas re-testé (81-1d le couvre), bouton désactivé et motifs, insertion,
  **`settled`** (sur `true`, avertissements, avis « Montant lu comme » et code retenu s'affichent ; sur `false` — Annuler,
  Échap, gel, `canWriteEntry` faux, tests du formulaire avec un `vi.fn()` — ils s'effacent, rien n'est annoncé),
  **compte de TVA pris pour un compte (`VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`) et compte de TVA non désigné à la vente (message
  de la TVA due, non de l'impôt préalable)** affichés mot pour mot, **compte de TVA d'une autre devise** refusé à
  l'insertion, refus affiché sans numéro de ligne (le message du serveur, sans « Ligne n »), genre de libellé de la réponse divergent (avis, libellé tenu, second clic accepté), réponse ignorée après
  un changement de date, **de montant, de code, de TVA facturée, de compte ou de cours**, avertissements affichés par la table
  de 81-5a (dont `VAT_RATE_MISSING_AT_DATE`), rôles `alert` et `status`, `aria-invalid`, `aria-describedby`, `aria-busy`) ; `JournalEntryForm.assistant.test.ts`
  (`:27-29` : le stub `test-stubs/VatAssistantStub.svelte` remplace le nouveau composant, chemin du `vi.mock` suivi ; le
  stub rend aussi `journal`, « Achats » par défaut, et un second bouton `stub-vat-apply-sale` rend « Ventes ») reste
  vert, le journal « Ventes » ajouté par un test qui clique ce second bouton ; tests de 82-1b dans le formulaire : les lignes
  insérées portent leur code **choisi** (un changement de compte ou de date ne le repropose ni ne le retire, C-82-1b-7) et
  aucun `uid` posé par l'assistant (M-3) ; les tests de `lineVatAmount` et d'`isDraftLineNonEmpty`
  déménagent avec elles (`fx-lines.test.ts:39` suit) ; le bloc `foreignPurchaseVatEntry` de `fx-support.test.ts` est porté
  (AC-4).
- E2E : `frontend/tests/e2e/vat-purchase-assistant.spec.ts` renommée `vat-assistant.spec.ts` et réécrite : achat
  effective HT (trois lignes codées, enregistrée) ; achat TTC avec TVA facturée à 5 centimes d'écart (avertissement,
  ligne au montant facturé, enregistrée) ; vente (trois lignes, journal « Ventes ») ; « 1.234 » refusé ; la
  confirmation de remplacement et son focus (78-3, `:150`) ; compte d'impôt préalable non désigné (refus affiché, focus resté sur « Insérer les lignes ») ; société non assujettie (deux lignes, aucun sélecteur de code, libellé « Montant »)
  ; achat à code sans TVA (l'ancien cas « taux exempt », deux lignes) ; TDFN (deux lignes, libellé « Montant TVA comprise »)
  si le montage des réglages par l'API de 81-3 le permet (sinon Vitest seul, écrit au Dev Agent Record).
  Le montage de la société de démonstration pose inscription et année réglées (API de 81-3) ; T0 relit le seed E2E.
  *(validation P3, L-4)* Chaque spec (`vat-assistant.spec.ts`, `fx-entries.spec.ts`) pose **dans son `beforeAll`**, après
  `seedTestState`, l'inscription et l'année de sa date de saisie (méthode effective, convention **HT** : `pricesIncludeVat`
  faux) ; les cas TTC de `vat-assistant.spec.ts` changent la convention de l'année par l'API de 81-3 au début du cas (les
  conventions restent modifiables, 81-3 AC-6) ; le cas non assujettie et le cas TDFN posent leur propre réglage.
  *(validation P6, L-6)* Les specs partagent une base (`playwright.config.ts:53`, `workers: 1`) ; `fx-entries.spec.ts` est
  en mode `serial` (`:48`), l'ancienne `vat-purchase-assistant.spec.ts` ne l'est pas, et la spec renommée n'a pas à le devenir
  *(validation P7, L-1 : la P6 la disait `serial`)* : **chaque cas pose le réglage
  qu'il suppose** au début (le cas HT remet la convention HT et la méthode effective), plutôt que de compter sur l'ordre
  des cas ou sur le seul `beforeAll`. Le code se
  **choisit dans le sélecteur de 81-1d** pour les cas de base (clic sur `vat-assistant-vat-code`, puis sur
  `vat-assistant-vat-code-option-<code>`, ou saisie du chiffre dans le champ puis choix) ; **aucun nom de code n'est écrit
  en dur** : la spec retrouve le code voulu par l'API du catalogue (`GET /api/v1/vat-codes?date=<date du cas>`) par son
  genre et sa catégorie (achat : `kind` `purchase`, `rateCategory` `normal`, chiffre `atDate.formBox` 400 ; vente : `kind`
  `sale`, `rateCategory` `normal`, sans chiffre posé — `IPM` et `TVA` dans le jeu de 81-1c, cités ici pour l'exemple) et en
  tire son `code` pour le `data-testid` *(adaptation à 81-1c)* ; un cas « proposé par le compte » pose d'abord le code par
  défaut du compte par l'API (81-4a, `defaultVatCodeId`, retrouvé de même) et vérifie la provenance affichée (« Selon
  compte : … » dans le champ fermé, sans choix). Un cas **Annuler** de la confirmation de
  remplacement : aucun avertissement, aucun « Montant lu comme » ne reste affiché.
  `frontend/tests/e2e/fx-entries.spec.ts:305-316` suit : bouton d'ouverture `/Assistant TVA/` (non plus `/Assistant TVA achat/`), testids (`vat-assistant`,
  `vat-assistant-fx-rate`, `vat-assistant-insert`, sélecteur de code `vat-assistant-vat-code` de 81-1d au lieu de `vat-purchase-rate`), **et les montants attendus**
  (le cas 5 suppose un HT de 12.29 USD : sa date, 2026-03-18, se règle en HT dans son `beforeAll`, comme ci-dessus). Les testids neufs des refus de lecture (`vat-assistant-amount-ambiguous`, `-unreadable`, `-below-centime`)
  remplacent les `vat-purchase-ht-*`.
- *(validation P5, L-2, L-4, L-5)* Cas ajoutés : **TVA facturée `0.00` sur un code imposable en méthode effective** (axe de
  82-1a AC-3, validation P6) — le client simulé rend deux lignes sans ligne de TVA et **un seul** `VAT_AMOUNT_DEVIATION` (ligne
  `base`, `found` `"0.00"`, posé par 81-4b, non par la route) : l'assistant l'affiche une fois, par la table de 81-5a, et le
  formulaire offre ensuite son bouton « Ajouter la ligne de TVA » (81-5a AC-4) avec l'avis « aucune ligne de TVA » (AC-6a),
  sans que l'assistant le cache ni le double ; **assistant en devise**, cas de référence de l'ancien test (12.29 USD au cours
  0.8850, code à 8,1 %) : les lignes insérées passent par le calcul d'écart de 81-5a (AC-6a), dont T0 constate s'il avertit à
  tort d'un centime d'arrondi de conversion (la TVA est calculée en devise puis convertie, l'écart de 81-5a se juge sur le CHF) ;
  s'il le fait, la limite s'écrit au manuel et le Change Log l'annonce, sans que l'assistant recalcule ; un avertissement
  rendu pour un appel en devise s'affiche suivi du code ISO de la devise (C-82-1b-10, *validation P6, L-5*) ; **textes** : les quatre
  catalogues portent les vingt-trois clés et le repli français de chaque site `i18nMsg` est celui du catalogue fr-CH
  (`i18n-repli-divergent-actif.test.ts` ; garde de parité de `kesh-i18n`).
- **Captures** (recette visuelle, thème clair, hors dépôt sous `kesh-gate-logs/`) : assistant Achat en HT, en TTC avec
  TVA facturée, Vente, refus du compte non désigné, avertissement d'écart, assistant en devise ; jointes au Dev Agent
  Record et au prompt de revue.

## Tasks / Subtasks

- [x] **T0 — Relire au code les dépendances** : fusion de 81-5a **adaptée à 81-1d** (codes datés `CodesALaDate`, client
  `proposeVatCode` ; 82-1a, 81-1b, 81-1c, 81-1d, 81-2b, 88-2 sont déjà dans la branche de
  l'epic) ; props et `data-testid` de `VatCodeSelect` (`VatCodeSelect.svelte:39-66`, `:261`) et client de la proposition
  de ligne de 81-5a (`GET /vat-codes/proposal`, sinon `proposeVatCode` ajouté) ; forme de la réponse de la route
  (`routes/journal_entries.rs:1320-1350`, relue à PA1) ; noms réels de l'état `vatCodes`, du statut de la date, de `uid`, de
  `LineDraft.vat` et de `vat-lines.ts` dans le formulaire de 81-5a ; ce que 81-5a a écrit de l'AC-9 (tests à retirer,
  lignes) ; emploi restant de `recoverableAccountId` (AC-6) ; seed E2E (inscription TVA de la société de
  démonstration, codes installés par 81-1a) ; **le nom et la forme réels de `vat-entry-warnings.ts`** et de sa fonction de rendu (AC-3) ;
  la forme de `VatStatusResponse` à l'arrivée du statut dans le formulaire (état `null` ou illisible, statut gardé d'une
  date précédente : AC-2) ; l'attribution des `uid` et la forme de `LineVatDraft` (provenance, marque « choisi ») ; le
  texte que 81-5a a écrit au manuel sur l'assistant (AC-8) ; la
  liste des tests de 81-5a AC-9 à retirer ; `grep -rnE "vat-purchase|VatPurchase" frontend/src frontend/tests docs` (AC-4) ;
  les compteurs des gardes i18n après 81-5a (`sitesTotal`, `sitesGabarit`, `CANDIDATES_ATTENDUES` et partition de
  `i18n-libelle-en-dur.test.ts`, `KNOWN_VIOLATIONS`) ; toutes les lignes citées ici (elles valent avant 81-5a). Écarts au
  Change Log, lignes lues citées.
- [x] **T1 — Fonctions pures** (AC-4, AC-5) : `vat-assistant.test.ts` rouge, puis `vat-assistant.ts` ; déménagement de
  `lineVatAmount` et d'`isDraftLineNonEmpty` avec leurs tests.
- [x] **T2 — Composant et formulaire** (AC-1, AC-2, AC-3, AC-6) : `VatAssistant.test.ts` rouge, puis le composant, le
  client `postVatAssistant`, `applyAssistant` (journal), retrait de `VatPurchaseAssistant.svelte` et de `vat-purchase.ts`.
- [x] **T3 — i18n** (AC-7) : clés, retraits, `sitesTotal` recompté ; `CANDIDATES_ATTENDUES` et la partition de
  `i18n-libelle-en-dur.test.ts` recomptés par la garde, déclarations nommées.
- [x] **T4 — Manuel** (AC-8).
- [x] **T5 — E2E et captures** (AC-9).
- [x] **T6 — Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` ; parité i18n (`cargo test -p
  kesh-i18n`) et G9 (`textes_coherents.rs`) ; E2E partiel (`vat-assistant.spec.ts`, `fx-entries.spec.ts`,
  `journal-entries.spec.ts`) au dernier commit de code. Ne déclarer que ce qui a tourné.

## Dev Notes

### L'existant, lu au code (avant 81-5a)

- `VatPurchaseAssistant.svelte` : props `:29-55` (`accounts`, `accountsLoadError`, `recoverableAccountId`, `onApply`,
  `multiCurrency`, `entryDate`, `lookupRate`) ; taux `:68-89` ; lecture du HT `:106-108` ; gardes `:110-119` ; devise
  `:121-187` ; `canInsert` `:189-202` ; `insert()` `:204-238` ; gabarit `:241-441`.
- `JournalEntryForm.svelte` : imports `:40`, `:43` ; prop `recoverableAccountId` `:112-113`, `:145` ;
  `pendingAssistant` `:575` ; `applyAssistant` `:578-596` (journal forcé à « Achats » `:591`) ; `handleAssistantApply`
  `:598-605` ; effet de gel `:613-615` ; `confirmAssistantReplace` `:617-620` ; montage `:993-1003` ; modale
  `:1523-1545`.
- `vat-purchase.ts` : voir AC-4 ; `fx-lines.ts` : `newForeign` `:80`, `foreignChf` `:117`, `syncDerivedChf` `:132`,
  `applyLookup` `:298`.
- Stub de test : `test-stubs/VatAssistantStub.svelte` (53-1a), mocké par `JournalEntryForm.assistant.test.ts:28`.
- Manuel : `ecritures-comptables.tex:21`, `:47` ; `comptabilite-multi-devises.tex:241-243` ; `annexes.tex:118` ;
  `rapports-comptables.tex:514-515` ; `mise-a-jour-de-kesh.tex:276` (laissé, historique).
- Décompte TVA : `crates/kesh-report/src/vat_report.rs:1-11` tire encore la TVA due des factures validées ; l'Epic 83 le
  remplace dans la même release (décision du mainteneur : 81, 82 et 83 sortent ensemble) — **aucune limite n'en est écrite**
  par cette fiche (AC-8, *validation PA1, M-4*).

### Pièges

- **Les `uid` appartiennent au module de 81-5a** : `LineDraft.uid` est facultatif et attribué par le module du
  formulaire au premier geste qui en a besoin (AC-7 de 81-5a) ; l'assistant n'en pose aucun (un second compteur
  doublerait des identités) ; T0 relit l'attribution réelle et la remise à zéro par `applyAssistant`.
- **Un code inséré par l'assistant est « choisi »** (C-82-1b-7) : sans cette marque, la proposition de 81-5a (AC-3)
  reproposerait au changement de compte ou de date le code de la base, et laisserait la ligne de TVA sur l'ancien code —
  un groupe incohérent.
- **Ne pas recalculer à l'écran** ce que la route rend (montants, TVA, scission) : l'écran convertit seulement les
  devises (C-82-1-5). Toute arithmétique de TVA restante dans `journal-entries/` hors `vat-lines.ts` (81-5a) est un
  défaut de cette story.
- **Une réponse périmée n'insère rien** (jeton d'appel) — même faute que celle que 37-3b a évitée pour les cours.
- **Le formulaire juge encore** : les lignes insérées passent ensuite par l'écart de 81-5a (AC-6) et les refus du
  `POST` (81-4b) ; l'assistant n'ajoute aucun contrôle qu'il ne tienne de la route.
- **Une réponse n'insère que ce qu'on lui a demandé** : comparer l'instantané du corps (et le cours), non seulement la date
  (AC-3) ; sans cela un montant retapé pendant l'appel verrait les lignes de l'ancien insérées.
- **Statut inconnu n'est pas statut changé** (AC-2) : deux cas distincts, un seul refus.
- **Une réponse n'est annoncée que si ses lignes sont entrées** (AC-3, C-82-1b-8) : `settled(applied)`, faute de quoi
  l'assistant annonce des lignes que l'utilisateur vient d'annuler. Tous les chemins qui vident `pendingAssistant`
  (`:1531-1545`, `:613-615`, `confirmAssistantReplace`) sont à relire à T2.
- **Le sélecteur ne propose pas ce que la route refuse** (AC-1, C-82-1b-9, C-82-1b-12) : méthode de la date, genre (exact en
  effective, règle 3 ; non opposé sinon, règle 0), juridiction `CH`, `active`.
- **Ce qu'on ne voit pas ne part pas** (AC-1, C-82-1b-12) : TVA facturée **et code** d'un champ masqué sont omis du corps ;
  le choix est gardé.
- **Un seul sélecteur de code** (AC-1, C-82-1b-11) : `VatCodeSelect` de 81-1d, jamais une liste déroulante ni une fonction de
  libellé propre ; la proposition se dit par `provenance`, jamais par une option ajoutée ; la valeur liée reste
  l'identifiant du code (81-1d, Pièges). Aucun nom de code écrit en dur dans le code ni dans les tests (81-1c) : genre,
  catégorie, chiffre.
- **Les refus de 81-4b n'ont plus de rang dans leur message** (AC-3) : ne jamais rendre `details.line` à l'écran.
- **La garde `fx-account-filter-inventory.test.ts`** lit tout composant qui offre des comptes (AC-1) : l'exemption
  `fx-filtre-comptes : exempté —` se reporte dans le composant neuf.
- **Les clés de l'ancien composant ne sont pas toutes `vat-purchase-*`** : `journal-entries-vat-two-currencies`, `-vat-fx-rate`,
  `-vat-ht-currency`, `journal-entries-fx-rounds-to-zero` y sont employées (AC-5, AC-7).
- **Propagation** : greper `vat-purchase`, `VatPurchase`, `recoverableAccountId`, `Assistant TVA achat`, `journal-entries-vat-` sur
  `frontend/`, les catalogues, le manuel, `docs/` (dont `i18n-glossaire.md`) et les tests après chaque correctif.

### Project Structure Notes

Neufs : `VatAssistant.svelte`, `vat-assistant.ts`, `vat-assistant.test.ts`, `VatAssistant.test.ts`,
`tests/e2e/vat-assistant.spec.ts` (renommée). Supprimés : `VatPurchaseAssistant.svelte`, `vat-purchase.ts`,
`vat-purchase.test.ts`, `VatPurchaseAssistant.fx.test.ts`, `VatPurchaseAssistant.date.test.ts` (81-2b). Modifiés :
`vat-rates/vat-rates-appels.test.ts` (`FORMULAIRES_DATES`) et les commentaires de `vat-rates/vat-rates-at-date.svelte.ts` et `vat-rates/vat-rates-at-date.test.ts` (AC-4),
`vat-codes/vat-codes.api.ts` (`proposeVatCode`, s'il n'existe pas),  `JournalEntryForm.svelte`, `form-helpers.ts`,
`vat-lines.ts` (81-5a), `journal-entries.api.ts`, `supplier-invoice-form.ts` (import), les deux pages d'écritures
(AC-6) et leurs tests (`journal-entries-list-page.test.ts:40`, `[id]/journal-entry-page.test.ts:83`, `:956-958`,
`:982-984` : simulations de `getInvoiceSettings` devenues sans objet, retirées avec l'appel), `test-stubs/VatAssistantStub.svelte`
(commentaire, `journal` dans le résultat et second bouton `stub-vat-apply-sale`, AC-9), `JournalEntryForm.assistant.test.ts`,
`AccountAutocomplete.svelte:81` (commentaire qui cite l'ancien composant), `fx-entries.spec.ts`, les tests de gardes
i18n, les quatre catalogues, quatre chapitres du manuel (`ecritures-comptables.tex`, `comptabilite-multi-devises.tex`,
`annexes.tex`, `rapports-comptables.tex`) et la capture `md-assistant-tva-usd.png`.

### Multi-société, RBAC, audit

L'écran ne lit que ce que la session autorise ; Consultation ne voit pas le formulaire de saisie (inchangé) ; aucun
audit (l'écriture enregistrée est auditée par le `POST`). **Gels de compte** (Epic 88) *(validation PA1, L-7)* : l'assistant
est monté à la création seulement, n'écrit rien et ne contrôle aucun gel (la route d'assistant est hors de l'inventaire
`journal_frozen_inventory.rs`, 82-1a) ; un compte gelé à la date de l'écriture est refusé à l'enregistrement par
`409 ACCOUNT_FROZEN`, rendu par le formulaire (`JournalEntryForm.svelte:902`), non par l'assistant. Mode « reçu »
(`consideration` de la réponse) : informatif, l'assistant ne change pas (conception § 1.5, AC-8).

### API externe, MCP, registres *(validation P6, L-8)*

Aucun changement de contrat : la route, ses refus, la phrase de `docs/api-external.md:685` et son entrée au tableau des
écritures sont l'affaire de 82-1a (AC-6). Aucun outil MCP, aucune route d'écran neuve (la page des écritures garde son
chemin) : registres de structure des routes inchangés.

### References

- Conception (hors dépôt) § 1.3, § 1.4, § 3.1, § 12 (TVA-2.1). Fiches : mère `82-1-assistant-tva-serveur.md`,
  `82-1a-assistant-tva-route.md`, `81-5a-ligne-codee-formulaire.md` (AC-1, AC-2, AC-4, AC-6, AC-7, AC-9),
  `81-2b-taux-a-la-date-ecrans.md` (AC-3), `81-1b-codes-tva-ecran.md`. `CLAUDE.md` : *Recette visuelle*, *Test Locally
  First* (E2E), *Le prompt d'une passe doit NOMMER le manuel*.

## Notes de version

- **Assistant TVA** (écran de saisie d'une écriture) : l'assistant d'achat devient l'Assistant TVA, *Achat* ou
  *Vente* ; on y choisit un code TVA (proposé par le compte), on saisit le montant TTC ou HT selon la convention de
  l'année et la TVA facturée de la pièce ; les lignes insérées sont codées, et le calcul se fait au serveur.
  *(Orchestrateur, 2026-12-05 : la note de « limite » sur le décompte TVA tiré des factures est retirée — les Epics 81,
  82 et 83 sortent ensemble, décision du mainteneur.)*

## Choix autonomes et questions produit

Ceux de la mère (C-82-1-1 à C-82-1-7, Q-82-1-1 à Q-82-1-3). Propres à cette fille :

- **C-82-1b-1 — Insertion directe, sans aperçu dans l'assistant.** *Retenu* : la route est appelée à « Insérer les
  lignes » et ses lignes vont au formulaire, qui **est** l'aperçu (lignes modifiables, écart affiché, rien d'enregistré
  avant « Valider »). *Alternative* : un tableau d'aperçu dans l'assistant puis un second bouton (un clic et un écran de
  plus pour la même information). *Réversible* : oui.
- **C-82-1b-2 — Les clés de la modale gardent leur nom `vat-purchase-replace-*`.** *Retenu* : elles appartiennent au
  formulaire et ne changent pas de texte ; les renommer coûterait quatre catalogues et la garde des sélecteurs traduits
  pour rien. *Alternative* : `vat-assistant-replace-*`. *Réversible* : oui.
- **C-82-1b-3 — Le statut et les codes viennent du formulaire (81-5a), non d'un second chargement.** *Retenu* : props
  de l'assistant. *Alternative* : l'assistant appelle `getVatStatus` et `listVatCodes` lui-même (deux appels de plus par
  ouverture). *Réversible* : oui.
- **C-82-1b-4 — Aucun garde-fou de compte de TVA à l'écran.** *Contexte* : l'ancien assistant refusait de prendre le compte d'impôt préalable pour la charge ou la contrepartie (`vat-purchase-recoverable-conflict`) ; il le connaissait par la page. *Retenu* : l'écran ne connaît plus ce compte (AC-6) ; la route refuse (82-1a AC-4, `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE`, `details.field` — code propre depuis la validation P2 de 82-1a, C-82-1a-7 ; il valait `VALIDATION_ERROR` à la rédaction de ce choix) et son message s'affiche. *Alternative* : relire les réglages de facturation dans le formulaire pour conserver le garde-fou (un appel et une propriété conservés pour un cas rare). *Réversible* : oui.
- **C-82-1b-5 — L'écart de la TVA facturée s'affiche à l'insertion et sous la ligne.** *Retenu* : l'assistant montre les avertissements de la réponse par la table de 81-5a, et le formulaire montre son propre écart tant que les lignes sont là (81-5a AC-6a) ; ce sont deux moments (confirmation à l'insertion, état durable ensuite), un seul jeu de phrases. *Alternative* : taire l'assistant et laisser le formulaire seul (les avertissements `VAT_RATE_MISSING_AT_DATE`, que le calcul d'écart du formulaire ne rend pas, se perdraient). *Réversible* : oui.
- **C-82-1b-6 — Le panneau reste repliable, le sélecteur de code se masque hors assujettissement.** *Retenu* : comportement d'aujourd'hui conservé (`aria-expanded`), et pas de code à choisir quand la société n'est pas assujettie à la date (la route ne code alors que par le défaut du compte, rang 3 de 81-4b). *Alternative* : toujours afficher le sélecteur et laisser la route refuser un code imposable. *Réversible* : oui.

- **C-82-1b-7 — Les codes des lignes insérées sont « choisis »** *(validation P2, M-4)*. *Contexte* : 81-5a distingue
  le code **proposé** (il suit son compte et sa date, se repropose, se retire) du code **choisi** (aucune proposition ne le
  touche, AC-3 de 81-5a) ; la fiche ne disait pas lequel portent les lignes de l'assistant. *Retenu* : choisi — les lignes
  forment un tout calculé pour une date (base, TVA, part non déductible d'un même groupe) ; un changement de compte ou de
  date au formulaire ne retouche pas le code (le serveur juge au `POST`, l'écart de 81-5a l'avertit, et l'on réinsère
  l'assistant) ; la provenance (`account`, `equivalence`) reste affichée pour information. *Alternative* : proposé (une
  proposition de la base laisserait la ligne de TVA sur l'ancien code, ou la retirerait seule). *Réversible* : oui.

- **C-82-1b-8 — L'assistant n'annonce que des lignes entrées dans le brouillon** *(validation P3, M-1)*. *Contexte* :
  l'insertion peut passer par la confirmation de remplacement, que l'utilisateur annule ; les avertissements portent des
  rangs de lignes qui n'existent alors pas. *Retenu* : un rappel facultatif `settled(applied)` dans le résultat de
  `onApply`, appelé par `applyAssistant` (`true`) et par chaque chemin qui abandonne la confirmation (`false`) ; l'assistant
  garde sa réponse en attente jusqu'à lui. *Alternatives* : afficher les avertissements dans le formulaire seul (un second
  lieu de rendu, et les avis de l'assistant, dont « Montant lu comme », y suivraient) ; ne rien faire (rangs de lignes
  absentes). *Réversible* : oui.
- **C-82-1b-9 — Le sélecteur de code se restreint à la méthode de la date** *(validation P3, M-3)*. *Contexte* : 81-5a offre
  tous les codes actifs à la ligne d'écriture (le serveur refuse au rang 4, limite écrite) ; ici le genre est connu et la
  route propose elle-même, si bien qu'offrir des codes d'achat que le jeu suisse n'admet pas en TDFN conduit à un refus
  certain. *Retenu* : filtre par `methods` sur statut connu et assujetti, masquage si la liste est vide. *Alternative* :
  tout offrir et laisser la route refuser (`VAT_CODE_NOT_VALID_FOR_METHOD`). *Réversible* : oui. *(Amendé le 2026-12-05,
  adaptation à 81-1d, C-82-1b-11 : le filtre est celui du sélecteur, `method` ; un code **déjà choisi** que la date rend hors
  méthode n'est plus remis sur la proposition, il reste marqué « (hors méthode) » — règle de 81-1d.)*
- **C-82-1b-11 — Le code se choisit par le sélecteur partagé de 81-1d, la proposition s'y lit par `provenance`**
  *(adaptation à 81-1c et 81-1d, 2026-12-05)*. *Contexte* : la décision de conception de 81-1c (§ 4) factorise le choix d'un
  code dans un seul composant, réemployé par les fiches d'écran de l'Epic 82 ; l'option « Proposé par le compte » de la
  version précédente n'existe pas dans ce composant, qui dit « Aucune » ou « Selon compte : … » pendant la saisie.
  *Retenu* : `kind` = genre de l'assistant (ses codes en tête ; hors méthode effective, les autres genres admis par la route
  sous « Autres codes… » — *amendé, validation PA1, M-1* : en effective la route n'admet que le genre exact, règle 3, et rien
  ne s'offre sous « Autres codes… » ; *validation PA2, M-1* : hors effective, cela ne vaut qu'à la vente et à l'achat à statut inconnu, l'achat en TDFN
  ou au forfait masquant le sélecteur ; *PA3, L-1*), `codes` réduits aux codes que la route accepte (règle 0 ; règle 3 en effective ;
  juridiction `CH`, C-82-1b-12), `method` du statut connu ; tant que rien n'est choisi, `value` =
  la proposition de `GET /vat-codes/proposal` et `provenance` = sa source, `vatCodeId` absent du corps ; « Aucune » ramène
  à la proposition (la route n'accepte pas « aucun code » explicite) ; code retenu dit par `texteDeValeur`. *Alternatives* :
  `accountType` = type du compte choisi au lieu de `kind` (filtre moins précis : un compte de charge mettrait aussi les
  corrections en tête) ; garder une option « Proposé par le compte » hors du composant (doublon, contraire à la décision) ;
  « Aucune » qui enverrait « sans code » (exige un changement de la route de 82-1a, fusionnée : question produit
  Q-82-1b-4). *Réversible* : oui.

- **C-82-1b-10 — Les avertissements d'un appel en devise portent le code de la devise** *(validation P6, L-5)*.
  *Contexte* : la route calcule dans la devise de la pièce (C-82-1-5), si bien qu'`expected` et `found` sont en devise,
  alors que les lignes insérées montrent des CHF. *Retenu* : la phrase de la table de 81-5a, suivie du code ISO entre
  parenthèses (étiquette non traduite, aucune clé neuve). *Alternatives* : convertir les montants au cours (une
  arithmétique de plus à l'écran, contre les Pièges) ; ne rien dire (deux chiffres qui se contredisent en apparence).
  *Réversible* : oui.

- **C-82-1b-12 — Un sélecteur masqué n'envoie pas son code ; l'offre suit les règles 0 et 3 ; juridiction `CH`**
  *(validation PA1, M-1, M-2, L-2)*. *Contexte* : la route refuse tout code du genre opposé (règle 0, tous statuts) et, en
  méthode effective, tout code d'un genre autre que celui de la pièce (règle 3) ; un code choisi puis masqué par un
  changement de date partirait invisible. *Retenu* : filtre de `codes` selon le statut (AC-1), `vatCodeId` omis quand le
  sélecteur est masqué (choix gardé), `jurisdiction` = `'CH'`. *Alternatives* : tout offrir et laisser la route refuser (un
  refus certain à chaque choix d'une acquisition en effective) ; vider le choix au masquage (perte silencieuse au va-et-vient
  d'une date). *Réversible* : oui.

**Questions produit** (la proposition est suivie en attendant) :

- **Q-82-1b-3 — résolue** *(validation PA1, M-4)* — l'Assistant TVA *Vente* avant le décompte tiré du grand livre : les
  Epics 81, 82 et 83 sortent ensemble (décision du mainteneur), le décompte de la release est celui de l'Epic 83 ; *Vente*
  se livre sans limite écrite (ni manuel, ni notes de version). *(Contexte d'origine, validation P4, M-2 : le décompte de
  l'ancienne version tirait la TVA due des factures validées, `vat_report.rs:1-11`.)* Le fichier d'epic et la mère portent
  encore la question : à l'orchestrateur de les mettre à jour, non modifiés ici.

- **Q-82-1b-4 — « Aucune » dans l'assistant** *(adaptation à 81-1d, 2026-12-05)*. *Contexte* : le sélecteur de 81-1d offre
  « Aucune » ; la route de 82-1a lit `vatCodeId` absent comme « proposé par le compte » et n'a pas de forme « sans code ».
  *Proposition suivie* : « Aucune » ramène à la proposition (C-82-1b-11). *Alternative* : un `vatCodeId: null` explicite
  accepté par la route, qui écrirait les lignes sans code (changement de 82-1a). À trancher par le mainteneur.

*Aucune autre question ouverte à la validation P4.* Les deux posées aux passes précédentes sont **résolues par 82-1a**
(*validation P3*) :

- **Q-82-1b-1 — résolue** (82-1a, validation P2, C-82-1a-7) — les refus de 81-4b rendus par la route nommaient une
  « Ligne n » jamais montrée, et le refus « compte de TVA choisi comme charge ou contrepartie » n'avait pas de code propre.
  *Réponse de 82-1a* : message sans rang par des clés `error-vat-assistant-line-*` (six à sa validation P2, cinq depuis sa validation P4, qui retire le rang 8) (code et `details` de 81-4b conservés,
  plus `details.part`), et `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` avec `details.field`. L'écran affiche le message du
  serveur tel quel (AC-3, AC-6).
- **Q-82-1b-2 — résolue** (82-1a, validation P3) — 82-1a n'avait qu'une clé `error-vat-assistant-tax-account-not-configured`
  pour les deux genres. *Réponse de 82-1a* : quatre clés `-tax-account-{not-configured,wrong-role}-{purchase,sale}` (le
  compte d'impôt préalable à l'achat, le compte de TVA due à la vente). L'écran affiche le message tel quel (AC-6).

## Dev Agent Record

### Agent Model Used

Agent de développement de l'Epic 82 (`bmad-dev-story`, non interactif).

### Debug Log References

Journaux hors dépôt, sous `kesh-gate-logs/epic-tva/epic-82/e821b/` : `vitest-cible-1.log`, `vitest-cible-3.log`,
`final/front-*.log`, `check-2.log`, `final.log` (nextest), `e2e-final/e2e.log` ; captures sous `e821b/captures/`.

### Completion Notes List

**Gates réellement exécutés** (dernier commit de code `f758dc745`, branche reprenant l'epic à `554326e1e`) :

- **nextest complète**, place 2 (dev4), profil ci : **8026 exécutés, 8026 passés**, 20 ignorés (`final.log`, arbre de
  `f758dc745`, qui ne diffère de `45098f9e6` que par un fichier de test TypeScript). Couvre la parité des catalogues
  (`kesh-i18n`) et `textes_coherents.rs`.
- **Gate frontend** (`front.sh 1b final`) : `lint-i18n-ownership` vert ; `test:unit` **423 fichiers, 7567 tests
  passés** ; `build` vert ; `check` **rouge** au premier passage (11 erreurs de type, toutes dans
  `VatAssistant.test.ts` : le rappel `onApply` simulé était typé trop étroitement), corrigé par `f758dc745`, puis
  `npm run check` relancé seul : **0 erreur**, 31 avertissements (aucun dans les fichiers de la story) (`check-2.log`).
- **E2E partiel** (`e2e.sh 1b e2e-final 3826`, specs `vat-assistant`, `fx-entries`, `journal-entries`,
  `journal-entry-vat-codes`), au commit `f758dc745` : **45 passés, 6 ignorés, 0 échec** ; les neuf cas de
  `vat-assistant.spec.ts` verts (TDFN compris : le montage par l'API de 81-3 suffit).
- Vitest ciblés en cours : `vitest-cible-1` (57 fichiers, 1183 tests : 5 rouges — 4 du composant, une sélection de
  compte sans saisie dans l'aide de test, et `sitesTotal`), puis `vitest-cible-3` (`VatAssistant.test.ts` et
  `i18n-keys.test.ts` : 63/63).

**Tests d'abord, ce qui a réellement eu lieu** : les fichiers de test (`vat-assistant.test.ts`, `VatAssistant.test.ts`)
ont été écrits avant le code de chaque fichier, mais, le verrou des runs lourds étant tenu par d'autres gates, **aucun
run rouge n'a été observé avant le code** : `vat-assistant.test.ts` a passé au premier run ; `VatAssistant.test.ts` a
rendu 4 rouges au premier run, venus de l'aide de test (choix de compte), non du code.

**Compteurs relevés par les gardes** : `sitesTotal` **4552** (« expected 4552 to be 4537 », la base de l'epic étant
encore « à confirmer ») ; `sitesGabarit` **18 → 17** (entrée `vat-category-` de l'ancien assistant retirée,
`SITES_GABARIT_ATTENDUS` suivi) ; `i18n-libelle-en-dur.test.ts` **vert sans changement** (`CANDIDATES_ATTENDUES`
inchangé : `rateLabel` et `keptRateLabel` disparaissent, `amountLabel` et `kindLabel` de `vat-assistant.ts`
apparaissent, tous par `i18nMsg` — net zéro, aucune ligne de commentaire ajoutée faute de changement) ;
`KNOWN_VIOLATIONS` : dix-sept entrées `VatPurchaseAssistant.svelte:…` retirées, deux réécrites pour
`VatAssistant.svelte` (moins quinze).

**Constat demandé par l'AC-9 (devise)** : le cas de référence (12.29 USD, 0.8850, 8,1 %) ne rend **aucun**
avertissement d'écart à tort au formulaire (base CHF 10.88 → TVA attendue 0.88, saisie 0.89 : dans la tolérance d'un
centime par base) ; capture `07-assistant-tva-centime-solde.png`. Aucune limite à écrire.

**Écarts à la fiche** (détail au Change Log, T0) : `recoverableAccountId` et `getInvoiceSettings()` restent (lus par
81-5a) ; `lineVatAmount` reste dans `vat-amount.ts` ; deux tests de 81-5a gardés ; section de
`journal-entry-vat-codes.spec.ts` réécrite ; seed non touché (deux modules). Choix C-82-1b-13 à C-82-1b-18 au registre
de l'epic. `docs/api-external.md` inchangé (aucun contrat touché, aucun code `VAT_*` neuf).

**Captures** (thème clair, `e821b/captures/`) : `01-achat-ht`, `02-achat-ttc-tva-facturee-ecart`,
`03-vente-code-propose`, `04-refus-compte-non-designe`, `06-assistant-tva-usd` (reprise comme
`docs/manual/fr/screenshots/md-assistant-tva-usd.png`), `07-assistant-tva-centime-solde`,
`10-assistant-lignes-codees` ; les autres sont celles des specs voisines.

### File List

Ajoutés : `frontend/src/lib/features/journal-entries/VatAssistant.svelte`, `VatAssistant.test.ts`, `vat-assistant.ts`,
`vat-assistant.test.ts`, `vat-amount.test.ts` ; `frontend/tests/e2e/vat-assistant.spec.ts`.
Supprimés : `frontend/src/lib/features/journal-entries/VatPurchaseAssistant.svelte`, `VatPurchaseAssistant.fx.test.ts`,
`VatPurchaseAssistant.date.test.ts`, `vat-purchase.ts`, `vat-purchase.test.ts` ;
`frontend/tests/e2e/vat-purchase-assistant.spec.ts`.
Modifiés : `frontend/src/lib/features/journal-entries/` — `JournalEntryForm.svelte`, `JournalEntryForm.assistant.test.ts`,
`JournalEntryForm.vat.test.ts`, `AccountAutocomplete.svelte`, `AccountAutocomplete.test.ts`, `balance.ts`,
`form-helpers.ts`, `form-helpers.test.ts`, `fx-lines.test.ts`, `fx-support.test.ts`, `journal-entries.api.ts`,
`journal-entries.types.ts`, `test-stubs/VatAssistantStub.svelte`, `vat-amount.ts` ;
`frontend/src/lib/features/supplier-invoices/supplier-invoice-form.ts` ; `frontend/src/lib/features/vat-rates/`
`vat-rates-appels.test.ts`, `vat-rates-at-date.svelte.ts`, `vat-rates-at-date.test.ts` ;
`frontend/src/lib/shared/` `e2e-selecteurs-traduits.test.ts`, `i18n-keys.test.ts`, `i18n-repli-divergent-actif.test.ts`,
`utils/amount-ambiguity.ts` ; `frontend/src/routes/(app)/journal-entries/+page.svelte` ;
`frontend/scripts/lint-i18n-ownership.js` ; `frontend/tests/e2e/fx-entries.spec.ts`,
`journal-entry-vat-codes.spec.ts` ; `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl` ;
`docs/i18n-glossaire.md` ; `docs/manual/fr/chapitres/utilisateur/` `ecritures-comptables.tex`,
`comptabilite-multi-devises.tex`, `annexes.tex`, `rapports-comptables.tex` ;
`docs/manual/fr/screenshots/md-assistant-tva-usd.png` ; `_bmad-output/implementation-artifacts/epic-82-choix-autonomes.md`,
`sprint-status.yaml`, cette fiche.

## Change Log

- 2026-12-05 — Fiche créée (`bmad-create-story`, non interactif), fille de 82-1 (C-82-1-8). Deux modules. Remplace
  l'AC-9 de 81-5a (assistant codé après coup) par l'insertion des lignes codées de la route de 82-1a, et retire le
  chargement daté des taux de l'assistant (81-2b AC-3). Choix C-82-1b-1 à C-82-1b-3. Lignes citées avant 81-5a : T0
  les relit.
- 2026-12-05 — **Validation P1** (revue adversariale, contexte frais ; axes : contrat consommé de 82-1a, remplacement de
  l'AC-9 de 81-5a, appelants de `vat-purchase.ts`, i18n et manuel, vente et TDFN, accessibilité ; rapport
  `82-1b-validate-p1.md`, hors dépôt). **Avant remédiation : 0 CRITICAL, 0 HIGH, 7 MEDIUM, 11 LOW.** Tous issus de la
  conception d'origine (aucun recyclage). MEDIUM remédiés : M-1 importeurs et tests oubliés de `vat-purchase.ts`
  (`fx-support.test.ts`, `fx-lines.test.ts:39`, commentaires, glossaire ; contrôle élargi) — AC-4, AC-9 ; M-2 statut
  inconnu qui bloquait toute insertion — AC-2 ; M-3 réponse périmée limitée à la date, aux genres et aux comptes —
  AC-3 (instantané du corps et du cours) ; M-4 clés dupliquées et orphelines (`journal-entries-vat-two-currencies`,
  `-vat-fx-rate`, `-vat-ht-currency`, `fx-rounds-to-zero`) et devise du montant perdue — AC-5, AC-7 ; M-5 refus de 81-4b
  nommant une ligne jamais montrée, et « avec la ligne nommée » intestable — AC-3, Q-82-1b-1 ; M-6 aucun état ni
  accessibilité spécifiés — AC-3 ; M-7 avertissements : second jeu de phrases, `VAT_RATE_MISSING_AT_DATE` non traité,
  double affichage de l'écart — AC-3, C-82-1b-5. LOW remédiés : changement de genre, sélecteur de code hors
  assujettissement, props, panneau repliable et nom du bouton de `fx-entries.spec.ts`, motif « cours illisible »,
  montants attendus de `fx-entries.spec.ts`, couverture E2E (non assujettie, code sans TVA, TDFN), seed E2E (troisième module
  éventuel), jetons de méthode, capture du manuel (chemin du PNG) et mode reçu, clés dynamiques, `getInvoiceSettings`
  des pages, garde-fou du compte de TVA disparu (C-82-1b-4). Lignes lues : `VatPurchaseAssistant.svelte:241-257`, `:366`,
  `:403`, `:411`; `fx-support.test.ts:5,19,216-238`; `fx-lines.test.ts:39`; `fx-entries.spec.ts:305-316`;
  `journal-entries/+page.svelte:204-206`; `[id]/+page.svelte:402-427`; `vat-settings.types.ts:9`; `fx-refusals.ts:104-113`.
  Statut : `drafted` (MEDIUM trouvés : une passe de plus requise).
- 2026-12-05 — **Validation P2** (revue adversariale, contexte frais ; rapport `82-1b-validate-p2.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 6 MEDIUM, 11 LOW.** Trois MEDIUM viennent des remédiations de la P1
  (recyclage : M-1 de M-2, M-2 de M-6, M-6 de M-1), trois de la rédaction d'origine (M-3, M-4, M-5). MEDIUM remédiés :
  M-1 convention : `amountMode` seul ne distinguait ni TTC de TVA comprise ni « Montant » d'un inconnu, et un statut
  gardé d'une date précédente passait pour connu → `amountLabelKind(subject, method, pricesIncludeVat)` appliquée au
  statut et à la réponse, statut connu seulement à la date de l'écriture (AC-2) ; M-2 « Montant lu comme TTC » et les
  motifs du bouton sans clé → `-amount-read`, `-incomplete`, `-date-invalid` (vingt-six clés, AC-2, AC-3, AC-7) ; M-3
  « `uid` frais » contredisait 81-5a (AC-7 : `uid` attribué par le module) → aucun `uid` posé par l'assistant (AC-3,
  Pièges) ; M-4 provenance des codes insérés non dite (81-5a AC-3 les aurait reproposés) → C-82-1b-7, codes « choisis » ;
  M-5 manuel : le texte de 81-5a AC-12 sur le codage après coup et « journal à Achats » restaient → réécrits (AC-8,
  `annexes.tex:118` en plus) ; M-6 la P1 faisait réécrire des commentaires d'historique de `i18n-keys.test.ts` et le
  contrôle de l'AC-4 ne pouvait passer → historique laissé tel quel, contrôle borné (AC-4, AC-7). LOW remédiés : rang des
  avertissements (identité, non `formIndexOfServerLine`) et `warnings` absent ; `sitesGabarit` et « Les N sites de
  gabarit » recomptés ; texte de `journal-entries-vat-two-currencies` faux sur une vente ; autres statuts HTTP ; lignes
  citées (`:425-432`, `messages.ftl:4558`) ; saisie figée par le `<fieldset>` sans prop de phase ; stub à deux journaux ;
  `$code` du libellé ; testids de la TVA facturée ; allowlist des sélecteurs traduits. Rapporté à 82-1a (non modifiée) :
  Q-82-1b-2 (message du compte de TVA non désigné selon le genre). Signal de découpage déclaré (recyclage de trois
  MEDIUM) : deux modules, défauts de rédaction d'AC et non de périmètre, découpage non proposé — à l'orchestrateur.
  Lignes lues : `VatPurchaseAssistant.svelte:95`, `:403`, `:425-432` ; `JournalEntryForm.svelte:586`, `:946` ;
  `vat-settings.types.ts:58-59` ; `i18n-keys.test.ts:993-995`, `:1046`, `:1470`, `:1512`, `:1608`, `:1688`, `:1700`,
  `:1706` ; `fr-CH/messages.ftl:4558-4559` ; `ecritures-comptables.tex:47` ; `annexes.tex:118` ; 81-5a AC-3, AC-7, AC-12.
  Valeurs grepées après patch dans toute la fiche (`vingt-trois`, `uid` frais, `formIndexOfServerLine`, `lu comme TTC`,
  `:430-437`, `canWriteEntry`, `deux chapitres`, `amountMode`). Statut : `drafted` (MEDIUM trouvés : une passe P3 suit).
- 2026-12-05 — **Validation P3** (revue adversariale, contexte frais ; rapport `82-1b-validate-p3.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 3 MEDIUM, 10 LOW.** Remédiations de la P2 relues au code et justes : `amountLabelKind`
  et statut connu à la seule date de l'écriture (`vat-settings.types.ts:58-64`, `VatStatusResponse.date` ; 81-5a AC-1, AC-2),
  26 clés neuves recomptées (liste de l'AC-7 : 26), aucun `uid` posé (81-5a AC-7), codes « choisis » (81-5a AC-3),
  `ecritures-comptables.tex:47` et `annexes.tex:118` lus, commentaires d'historique de `i18n-keys.test.ts` (`:993`, `:995`,
  `:1046`) laissés tels quels ; lignes de `sitesTotal` `:1458`, `sitesGabarit` `:1470`, `:1512`, `:1608`, `:1688`, `:1700`, `:1706`
  relues, exactes. MEDIUM : **M-1** (*recyclage* de la remédiation P1 M-7, qui a fait afficher les avertissements dans
  l'assistant) — après un *Annuler* de la confirmation de remplacement, l'assistant garde à l'écran des avertissements « Ligne n »,
  un avis « Montant lu comme » et un code retenu pour des lignes jamais entrées → rappel `settled(applied)` (AC-3, C-82-1b-8,
  Pièges, AC-9) ; **M-2** (propagation des changements de la sœur 82-1a à ses P2 et P3, non d'une remédiation de 82-1b) —
  AC-6, C-82-1b-4, la question Q-82-1b-1/-2 et deux lignes des Dépendances disaient encore `VALIDATION_ERROR` pour le compte de TVA
  pris pour une ligne, une clé unique pour le compte non désigné, des refus de 81-4b à rang : code propre
  `VAT_ASSISTANT_TAX_ACCOUNT_AS_LINE` (`details.field`), quatre messages `-tax-account-*-{purchase,sale}`, six messages `-line-*`
  sans rang (AC-3 *Refus et erreurs*, AC-6, C-82-1b-4, Dépendances, questions marquées résolues) ; **M-3** (conception d'origine,
  axe 0 : règle 0 et codes d'achat en TDFN) — le sélecteur offrait des codes d'achat que le jeu suisse refuse en TDFN et au forfait,
  et un code choisi pouvait sortir de la liste à un changement de date → restreint aux codes dont `methods` contient la méthode,
  masqué si vide, remise sur « Proposé » (AC-1, AC-9, C-82-1b-9). LOW remédiés : L-1 garde `fx-account-filter-inventory.test.ts`
  (exemption `fx-filtre-comptes` à reporter) ; L-2 `pricesIncludeVat` de la réponse non défini hors assujettissement (lu
  `boolean | null`, rapporté à 82-1a) ; L-3 TVA facturée masquée pour un code choisi sans catégorie de taux ; L-4 montage E2E de
  chaque spec (convention HT, cas TTC par l'API de 81-3, code posé ou proposé) ; L-5 manuel : G29, historique 0.17.8 laissé ;
  L-6 texte neutre de l'avis générique ; L-7 compte de TVA d'une autre devise ; L-8 ligne du code retenu sans clé neuve ;
  L-9 noms réels de 81-1b (`VatCodeResponse`, `codeLabel` `:85`, `listVatCodes` `:26`) ; L-10 motif `year_not_set` porté par
  l'avis de 81-5a. Modules : toujours deux. Signal de découpage : **recyclage** d'un MEDIUM (M-1 de la P1 M-7) ; deux modules, défauts
  de rédaction d'AC, découpage non proposé — à l'orchestrateur. Valeurs grepées après patch dans toute la fiche
  (`VALIDATION_ERROR`, `Q-82-1b-`, `VatCode…`, `TAX_ACCOUNT_MISSING`, `Ligne 2`, `vingt-six`, `network-error`, `settled`) : seules
  restent les occurrences des entrées P1 et P2, historiques, laissées telles quelles. Statut : `drafted` (MEDIUM trouvés : une
  passe P4 suit).
- 2026-12-05 — **Validation P4** (revue adversariale, contexte frais ; rapport `82-1b-validate-p4.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 6 LOW.** MEDIUM : **M-1** (*recyclage* de la remédiation P3 L-3) — la
  TVA facturée masquée pour un code choisi sans catégorie de taux restait envoyée, et la route refusait
  `VAT_ASSISTANT_NO_TAX_LINE` sur un champ invisible → toute TVA facturée masquée est omise du corps, saisie gardée (AC-1,
  AC-3, AC-9) ; **M-2** (conception d'origine) — `rapports-comptables.tex:515` décrivait l'assistant par un taux, et la
  limite du décompte de cette release (TVA due tirée des factures validées, `vat_report.rs:1-11` : une vente saisie par
  l'Assistant n'y entre pas avant TVA-3) n'était écrite nulle part → AC-8, Notes de version, Dev Notes, quatre chapitres
  du manuel, Q-82-1b-3. LOW remédiés : L-1 cinq clés `-line-*` de 82-1a (non six) ; L-2 `settled` dans la signature de
  `onApply` de l'AC-1 et le type de `pendingAssistant` ; L-3 G29 et `mise-a-jour-de-kesh.tex:276`, déclarés remédiés en P3
  mais absents de l'AC-8 ; L-4 `settled` appelé une seule fois (bits-ui 2.16.5, `dialog.svelte:16-21`) ; L-5
  `pricesIncludeVat` `null` hors assujettissement, T0 relit 82-1a ; L-6 sélecteur sans `vatCodes`. Remédiations P3 relues
  et justes : chemins qui vident `pendingAssistant` (`JournalEntryForm.svelte:601`, `:614`, `:619`, `:1525`, `:1541`),
  filtre `methods` (`VatMethod` identique dans `vat-codes.types.ts:12` de 81-1b et `vat-settings.types.ts:9`), noms de
  81-1b (`vat-codes.api.ts:26`, `vat-codes-labels.ts:85`), exemption `VatPurchaseAssistant.svelte:56-58`. Vingt-six clés
  recomptées. Modules : toujours deux. Signal de découpage : **recyclage** d'un MEDIUM (M-1) ; défauts de rédaction,
  découpage non proposé — à l'orchestrateur. Signalé hors fiche : Q-82-1b-3 à la mère et au fichier d'epic. Valeurs
  grepées après patch (`six clés`, `trois chapitres`, `onApply\` rend`, `ne dit pas sa valeur`, `invoicedVat`,
  `rapports-comptables`) : seules restent les occurrences des entrées P1 à P3, historiques. Statut : `drafted` (MEDIUM
  trouvés : une passe P5 suit).
- 2026-12-05 — **Validation P5** (revue adversariale, contexte frais ; rapport `82-1b-validate-p5.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 4 LOW.** Les deux MEDIUM viennent de la **conception d'origine**
  (aucun recyclage : les remédiations de la P4 relues au code sont justes — `vat_report.rs:1-11`, `rapports-comptables.tex:514-515`,
  `bits-ui` 2.16.5 `dialog.svelte:16-21`, signature d'`onApply`, sélecteur sans `vatCodes`). **M-1** : les clés neuves
  `vat-assistant-*` d'un composant de `features/journal-entries/` rougissent `lint-i18n-ownership` (`keyBelongsToFeature`,
  dossier à tiret : préfixe `journal-entries-` exigé), alors que l'AC-7 annonçait le lint vert → clés écrites
  `journal-entries-vat-assistant-<suffixe>`, testids inchangés (AC-7). **M-2** : `frontend/scripts/lint-i18n-ownership.js:94-121`
  porte dix-sept entrées `VatPurchaseAssistant.svelte:…` de `KNOWN_VIOLATIONS`, hors du contrôle `grep` de l'AC-4 (qui ne lisait pas
  `frontend/scripts`), et le composant neuf réemploie deux messages hors espace (`journal-entry-form-amount-ambiguous`,
  `-unreadable`) → dix-sept entrées retirées, deux réécrites pour `VatAssistant.svelte`, contrôle élargi (AC-4, AC-7). LOW remédiés :
  L-1 commentaires `amount-ambiguity.ts:10`, `balance.ts:97`, `journal-entries/+page.svelte:63`, `:203` ; L-2 TVA facturée `0.00` sur un
  code imposable (axe 0 : un seul avertissement de 81-4b, bouton de 81-5a ensuite) absente des tests (AC-9) ; L-3 « T0 relit la forme »
  de `pricesIncludeVat` alors que 82-1a l'a fixée (AC-2) ; L-4 écart d'arrondi de conversion possible en devise sous le calcul
  d'écart de 81-5a (AC-9, T0 constate) ; L-5 repli et parité des textes (AC-9). Axe 0 vérifié contre 82-1a à `2d4c8eddf` : l'avertissement
  `0.00` n'est pas posé par la route (81-4b AC-5), `pricesIncludeVat` `null` hors assujettissement, `403 API_KEY_READ_ONLY`
  sans objet à l'écran (session) — rien à changer. Modules : toujours deux. Signal de découpage : aucun (pas de recyclage ; défauts
  d'outillage i18n, non de périmètre). Valeurs grepées après patch (`vat-assistant-title`, `vat-assistant-account-purchase`,
  `lint-i18n-ownership`, `KNOWN_VIOLATIONS`, `frontend/src frontend/tests docs`) : seules restent les occurrences des entrées P1 à P4,
  historiques. Statut : `drafted` (MEDIUM trouvés : une passe P6 suit).
- 2026-12-05 — **Validation P6** (revue adversariale, contexte frais ; rapport `82-1b-validate-p6.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 8 LOW.** Remédiations de la P5 relues au code et justes :
  `keyBelongsToFeature` (`frontend/scripts/lint-i18n-ownership.js`, dossier à tiret : préfixe `journal-entries-` exigé) ;
  `KNOWN_VIOLATIONS` `:94-118` — dix-sept entrées `VatPurchaseAssistant.svelte:…` recomptées (`:100`, `:102`, `:104` à `:118`),
  dont `:102-104` les deux messages de lecture, `:119-121` les trois `vat-purchase-replace-*` ; contrôle de l'AC-4 élargi à
  `frontend/scripts` ; commentaires `amount-ambiguity.ts:10`, `balance.ts:97`, `journal-entries/+page.svelte:63`, `:203` ;
  cas `0.00` contre 82-1a AC-5 (un seul `VAT_AMOUNT_DEVIATION`, de `controler_lignes`) ; repli et parité. Vingt-six suffixes
  recomptés sous `journal-entries-vat-assistant-` (liste de l'AC-7 : 26). **M-1** (conception d'origine, aucune passe ne
  l'avait relevé) : `i18n-libelle-en-dur.test.ts` absent des gardes de l'AC-7, alors que `rateLabel`
  (`VatPurchaseAssistant.svelte:92`) disparaît et que `CANDIDATES_ATTENDUES` (`:561`, 195) et la partition (`:1078`,
  `ecartee` 21, `conforme` 174) bougent → garde ajoutée à l'AC-7, à T0 et à T3 (recompte par la garde, déclarations nommées).
  LOW remédiés : L-1 (*recyclage léger* de la P5 M-2) l'entrée de `KNOWN_VIOLATIONS` nomme le fichier qui porte l'appel
  (`VatAssistant.svelte` ou `vat-assistant.ts`), T0 relit les deux ; L-2 (*recyclage* de la P5 L-1) commentaires
  `JournalEntryForm.svelte:572`, `:1519` omis du contrôle de l'AC-4 ; L-3 (*recyclage* de la convention de la P5 M-1)
  `vat-assistant-invoiced-vat-*` de l'AC-2 dits `data-testid`, textes réemployés ; L-4 code retenu sans `vatCodeId` ou hors
  `vatCodes` ; L-5 avertissements d'un appel en devise en montants de la devise (C-82-1b-10, AC-3, AC-9) ; L-6 E2E : chaque cas
  pose son réglage (`workers: 1`, `serial`) ; L-7 Project Structure Notes : stub modifié, simulations de `getInvoiceSettings` des
  tests de pages retirées ; L-8 API externe, MCP et registres dits sans changement. Modules : toujours deux. Signal de
  découpage : aucun (le MEDIUM vient de la rédaction d'origine ; les trois LOW recyclés sont des oublis de propagation, non de
  périmètre). Valeurs grepées après patch (`i18n-libelle-en-dur`, `CANDIDATES_ATTENDUES`, `(commentaire)`, `composant neuf contre`,
  `invoiced-vat-ambiguous`, `C-82-1b-10`) : aucun résidu. Statut : `drafted` (un MEDIUM trouvé : une passe P7 suit).
- 2026-12-05 — **Validation P7** (passe ciblée sur le commit de la P6, lentille unique ; rapport `82-1b-validate-p7.md`, hors dépôt).
  **Avant remédiation : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW.** Phrases changées par la P6 relues au code, justes :
  `i18n-libelle-en-dur.test.ts` (`SUFFIXES` `:72`, `CANDIDATES_ATTENDUES` `:561` = 195, partition `:1078` = `ecartee` 21,
  `conforme` 174, `rateLabel` `VatPurchaseAssistant.svelte:92`) ; `KNOWN_VIOLATIONS` `:94-118` jugé par fichier
  (`lint-i18n-ownership.js:213-219`) ; commentaires `JournalEntryForm.svelte:112`, `:572`, `:1519` ; `getInvoiceSettings`
  (`+page.svelte:204`, `[id]/+page.svelte:419`, tests `:40`, `:83`, `:956-958`, `:982-984`) ; stub (un seul bouton aujourd'hui) ;
  lieu de réglage nommé « *Paramètres → TVA* » (carte « TVA » de la page Paramètres, titre `Paramètres TVA`), même forme que
  82-5b ; C-82-1b-10 compatible avec la table de 81-5a (variables `$expected`, `$found`, étiquette ajoutée après la phrase).
  LOW remédiés : L-1 (*recyclage* de la P6 L-6) l'affirmation « la spec est en mode `serial` » était fausse au code (seule
  `fx-entries.spec.ts` l'est, `:48`) ; L-2 (*recyclage* de la P6 L-4) `vatCodeId` sans code : 82-1a ne dit pas `null` ou
  omis, les deux se lisent « aucun code ». Modules : toujours deux. Signal de découpage : aucun. Valeurs grepées après patch
  (`serial`, `vatCodeId` `null`) : aucun résidu. Statut : `ready-for-dev` (aucun finding au-dessus de LOW).
- 2026-12-05 — **Adaptation à 81-1c et 81-1d (orchestrateur)**. 81-1c (codes lisibles, `atDate`, juridiction) et 81-1d
  (sélecteur partagé `VatCodeSelect`, chargeur daté `CodesALaDate`) sont fusionnées dans la branche de l'epic ; relu au
  code : `VatCodeSelect.svelte:39-66` (props), `:261` (`data-testid`), `vat-code-select.ts:74`, `:109`, `:162`, `:264`,
  `vat-codes-at-date.svelte.ts:39`, `vat-codes.api.ts:29`, `routes/vat_codes.rs:564` (`GET /vat-codes/proposal`),
  `lib.rs:1389`, catalogue `fr-CH/messages.ftl:5155-5169`. Changements : Dépendances (81-1b, 81-1c, 81-1d fusionnées) ;
  AC-1, le code se choisit par `VatCodeSelect` (`kind` = genre de l'assistant, `codes` privés du genre refusé par la
  règle 0, `method` du statut connu ; masquage reformulé sur les principales de `optionsDuSelecteur`) ; la proposition
  s'affiche dans le champ par `provenance` (« Selon compte : … »), « Aucune » ramène à la proposition, un code choisi
  devenu hors méthode reste marqué (C-82-1b-9 amendé, C-82-1b-11, Q-82-1b-4) ; AC-3, le code retenu se dit par
  `texteDeValeur` ; AC-7, trois clés retirées (`-code-proposed`, `-code-source-account`, `-code-source-equivalence`),
  vingt-six → vingt-trois ; AC-9, Vitest et E2E sans ancien nom de code (codes retrouvés par genre, catégorie et chiffre
  via l'API du catalogue), sélecteur piloté par ses `data-testid` ; T0 ; Pièges. Exemples de codes écrits avec les noms de
  81-1c (`IPM`, `IPI`, `TVA`). Modules : toujours deux. Statut : `ready-for-dev` (inchangé) ; l'adaptation touche l'AC-1 et
  la proposition : une passe de validation complète est conseillée.
- 2026-12-05 — **Validation PA1** (série de l'adaptation à 81-1c et 81-1d, hors du compte des huit passes d'origine ; revue
  adversariale complète, contexte frais ; rapport `82-1b-validate-pA1.md`, hors dépôt). **Avant remédiation : 0 CRITICAL,
  0 HIGH, 5 MEDIUM, 7 LOW.** Aucun ne vient d'une remédiation d'une passe précédente : M-1, M-2 et M-4 viennent de
  l'adaptation elle-même, M-3 et M-5 de fusions postérieures à la fiche (81-2b, 82-1a, 88-2). MEDIUM remédiés : **M-1**
  la route n'admet, en méthode effective, que le genre exact (règle 3, `vat_assistant.rs:303-304`) alors que l'AC-1 offrait
  acquisitions, corrections et hors champ sous « Autres codes… » → filtre de `codes` selon le statut (AC-1, C-82-1b-11,
  C-82-1b-12, AC-9) ; **M-2** un sélecteur masqué (non assujettie, achat en TDFN ou au forfait) envoyait encore le code
  choisi, refusé sur un champ invisible (même famille que la TVA facturée de la P4, M-1) → `vatCodeId` omis, choix gardé,
  code sorti du filtre de genre ramené à la proposition (AC-1, AC-3, AC-9, Pièges) ; **M-3** les artefacts de 81-2b
  absents de la fiche — `VatPurchaseAssistant.date.test.ts`, garde `vat-rates-appels.test.ts:46` (`FORMULAIRES_DATES`, rougirait
  « introuvable »), commentaires, paragraphe « Les taux de l'assistant TVA achat » (`ecritures-comptables.tex:25`) devenu faux →
  AC-4, AC-8, Project Structure Notes ; **M-4** la « limite provisoire » du décompte restait écrite à l'AC-8, aux Dev Notes et en
  Q-82-1b-3, contre la décision de release commune (81, 82, 83) → retirée, Q-82-1b-3 résolue ; **M-5** Dépendances périmées
  (82-1a, 81-2b, 81-4b `done`), `vatCodes` de 81-5a dit `listVatCodes()` contre `CodesALaDate` de l'AC-1, client de proposition
  nommé `getVatCodeProposal` ici et `proposeVatCode` dans 81-5a → table corrigée, adaptation de 81-5a à 81-1d déclarée
  préalable, nom `proposeVatCode`. LOW remédiés : L-1 lignes citées décalées (81-2b, 88-2, catalogues) → note d'en-tête, les
  symboles font foi ; L-2 codes d'une autre juridiction (`TaxLineJurisdictionMismatch` garde le message de 81-4b avec rang) →
  `jurisdiction` `'CH'` ; L-3 `accountDefault` et `locale` de `texteDeValeur` ; L-4 lecture de la proposition sans jeton, et
  proposition d'un code hors `codes` affichée `#id` ; L-6 `vatCodeId` toujours présent (`null`) dans la réponse de 82-1a ; L-7
  gels de compte (Epic 88) et mode reçu non dits (*Multi-société, RBAC, audit*). L-5 : aucun écart (`VAT_ASSISTANT_*` de
  82-1a, 23 suffixes recomptés). Lignes lues : `vat_assistant.rs:51-60`, `:258-264`, `:303-304`, `:449-466` ;
  `routes/journal_entries.rs:1280-1350`, `:1404-1660` ; `errors.rs:2100-2290` ; `routes/vat_codes.rs:564` ;
  `VatCodeSelect.svelte:39-66`, `:261` ; `vat-code-select.ts:19`, `:48-63`, `:109`, `:162`, `:264` ; `vat-codes.types.ts:33-60` ;
  `jeu-suisse.test-helper.ts:19-45` ; `vat-codes-at-date.svelte.ts:39` ; `vat-rates-appels.test.ts:46` ;
  `VatPurchaseAssistant.svelte:9-95` ; `JournalEntryForm.svelte:591-635`, `:902`, `:965`, `:1023` ; `fr-CH/messages.ftl:462-478`,
  `:4611-4613`, `:5071-5090`, `:5155-5169` ; `ecritures-comptables.tex:21`, `:25`, `:55` ; `rapports-comptables.tex:523-527`.
  Modules : toujours deux (frontend, `kesh-i18n`). Signal de découpage : aucun (pas de recyclage ; M-2 est de la même famille que
  la P4, M-1, sur un autre champ). Valeurs grepées après patch dans toute la fiche (`getVatCodeProposal`, `Q-82-1b-3`, `limite`,
  `fiche drafted`, `privée du seul genre`, `jurisdiction: null`) : seules restent les occurrences des entrées P1 à P7 et de cette
  entrée, historiques. Statut : `drafted` (MEDIUM trouvés : une passe PA2 suit).
- 2026-12-05 — **Validation PA2** (passe ciblée, lentille unique « chasseur de régressions », contexte frais, sur le seul commit
  de la PA1 `9796435ce` ; rapport `82-1b-validate-pA2.md`, hors dépôt). **Avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  4 LOW.** **M-1** (introduit par la PA1, M-1) : l'AC-1 offrait, « en TDFN, au taux forfaitaire ou à statut inconnu », les
  autres genres sous « Autres codes… », alors que la même AC masque le sélecteur pour un achat en TDFN ou au forfait (aucun
  code `purchase` n'y vaut) ; or les acquisitions, corrections et hors champ du jeu suisse valent pour toutes les méthodes
  (`vat_codes.rs`, `APSETR`, `COR`, `SUBV` : `TOUTES`) — contradiction, et le test de l'AC-9 « en TDFN, les autres genres sous
  « Autres codes… » » ne pouvait pas passer à l'achat → précisé : l'offre hors effective vaut à la vente (et à méthode inconnue),
  l'achat en TDFN reste masqué et ses acquisitions se codent à la ligne du formulaire (AC-1, AC-9, C-82-1b-11). LOW remédiés :
  L-1 copie oubliée du symptôme de la PA1, M-3 : `vat-rates-at-date.test.ts:3` cite encore l'« assistant TVA achat » (le contrôle
  `grep` de l'AC-4 l'aurait rendu), et `vat-rates-at-date.svelte.ts:3` dit « les trois formulaires » → AC-4, Project Structure
  Notes ; L-2 « non assujettie » absent des deux cas du filtre → règle 0, sélecteur masqué ; L-3 une proposition d'une autre
  juridiction est dans `codes` non réduite par juridiction, donc gardée en tête par `optionsDuSelecteur`
  (`vat-code-select.ts:132-136`), contre « hors `codes` → Aucune » → la juridiction réduit aussi `codes` ; L-4 la phrase « à
  partir des factures validées » attribuée à `rapports-comptables.tex:523` n'existe pas (`grep -nF` vide) → citation corrigée.
  Relu sans écart au code : règles 0 et 3 (`vat_assistant.rs:257-264`, `:302-304`), `vat_code_id` sans `skip_serializing_if`
  (`routes/journal_entries.rs:1337`), `errors.rs:2290`, `JournalEntryForm.svelte:591`, `:594`, `:902`, `:965`, `:115`, `:147`,
  `VatPurchaseAssistant.svelte` (477 lignes, `:59`, `:104`, `:167`), `vat-rates-appels.test.ts:12`, `:46`, `:110`
  (« introuvable »), `VatPurchaseAssistant.date.test.ts` (8 cas), `i18n-keys.test.ts:1809`, `ecritures-comptables.tex:21`, `:25`,
  `:55`, `rapports-comptables.tex:527`, client `proposeVatCode` de la fiche 81-5a (`:167`, `:557`). Aucun ancien nom de code
  hors de l'interdit, aucune « limite provisoire » réintroduite. Valeurs grepées après patch (`en TDFN`, `vat-rates-at-date`,
  `factures validées`) : seules restent les entrées historiques. Modules : toujours deux. Statut : `drafted` (un MEDIUM trouvé :
  une passe de plus suit).
- 2026-12-05 — **Validation PA3** (passe ciblée, lentille unique « chasseur de régressions », contexte frais, sur le seul commit
  de la PA2 `16a4ecb80` ; rapport `82-1b-validate-pA3.md`, hors dépôt). **Avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM,
  2 LOW.** **M-1** (copie oubliée du symptôme de la PA2, M-1) : l'AC-9 prescrivait encore « vente en TDFN : codes de vente
  valables seulement », contre la ligne voisine (« à la vente en TDFN, les autres genres sous « Autres codes… » sauf le genre
  opposé ») — deux tests prescrits qui ne pouvaient pas passer ensemble → « codes de vente valables en tête, autres genres sauf
  `purchase` sous « Autres codes… » ». LOW remédiés : **L-1** « hors effective, cela ne vaut qu'à la vente » (C-82-1b-11) omettait
  l'achat à statut inconnu, où le sélecteur est affiché (méthode `null`, principales d'achat non vides) et où acquisitions,
  corrections et hors champ s'offrent ; cas ajouté à l'AC-9 ; **L-2** la puce « TVA due » est à `rapports-comptables.tex:526`
  (`docs/manual/fr/chapitres/utilisateur/`), non `:523` (`grep -nF "validation de chaque facture de vente"`). Relu sans écart au
  code : `vat_assistant.rs:257-264` (règle 0), `:302-304` (règle 3) ; `vat_codes.rs` (`APSETR`, `APSETRRED`, `COR`, `CORRED`,
  `SUBV`, `DONS`, `OPTION`, `EXPORT` en `TOUTES` ; `IPM*`, `IPI*`, `TVA*`, `DIMCP*` en `EFF`) ; `optionsDuSelecteur`
  (`vat-code-select.ts:109-142` : offerts filtrés par méthode et juridiction, valeur gardée si présente dans `codes`) ;
  `jeu-suisse.test-helper.ts` (fixture offrant de quoi exercer chaque cas) ; commentaires `vat-rates-at-date.svelte.ts:3-4` et
  `vat-rates-at-date.test.ts:3` (existants, cités à juste titre). Aucun ancien nom de code, aucune « limite provisoire »
  réintroduite. Valeurs grepées après patch (`vente en TDFN`, `seulement`, `rapports-comptables.tex:5`) : seules restent les
  entrées historiques. Modules : toujours deux. Statut : `drafted` (un MEDIUM trouvé : une passe
  ciblée de plus sur le commit PA3 ; la remédiation ne touche que du texte de fiche).
- 2026-12-05 — **Validation PA4** (passe ciblée, lentille unique « chasseur de régressions », contexte frais, sur le seul commit
  de la PA3 `eeb4bc518` ; rapport `82-1b-validate-pA4.md`, hors dépôt). **Avant remédiation : 0 CRITICAL, 0 HIGH, 0 MEDIUM,
  1 LOW.** **L-1** (copie restante du symptôme de la PA3, L-1, dans l'AC-1) : la parenthèse de `kind` disait « hors effective,
  acquisitions, corrections et hors champ sous « Autres codes… » » sans la réserve du masquage (achat en TDFN ou au forfait :
  sélecteur masqué) → « tant que le sélecteur est affiché, ci-dessus ». Relu sans écart au code : règle 0
  (`vat_assistant.rs:256-264`) et règle 3 (`:303`) ; `optionsDuSelecteur` (`vat-code-select.ts:109-142` : offerts filtrés
  par méthode, `null` = toutes ; principales du genre, autres genres sous « Autres codes… ») ; jeu suisse (`vat_codes.rs` :
  codes de vente `TOUTES` existants, dont `DIVERS`, si bien qu'une vente en TDFN garde des principales ; `APSETR*`, `COR*`,
  `SUBV`, `DONS` en `TOUTES`, `IPM*`, `IPI*`, `DEGR`, `REDDED` en `EFF` : achat à statut inconnu affiché, acquisitions,
  corrections et hors champ offerts) ; puce « TVA due » à `rapports-comptables.tex:526`
  (`grep -nF "validation de chaque facture de vente"`). Les tests prescrits de l'AC-9 (vente en TDFN, achat à statut inconnu)
  ne se contredisent plus et peuvent rougir (un masquage ou une offre de `purchase`/`sale` les ferait échouer). Aucun ancien
  nom de code hors de l'interdit, aucune « limite provisoire ». Valeurs grepées après patch (`qu'à la vente`, `statut
  inconnu`, `vente en TDFN`, `hors effective`) : aucun autre résidu. Modules : toujours deux. Statut : `ready-for-dev`
  (aucun finding au-dessus de LOW).
- 2026-12-06 — **Développement, T0 (relecture au code)**, branche partie de `7ec063969`, puis reprise de
  `epic/82-saisie-recodage` à `554326e1e` (classement des codes `VAT_*` de 82-1a). Lignes lues et écarts :
  81-5a est fusionnée et adaptée à 81-1d — l'orchestration TVA du formulaire est `VatEntry`
  (`vat-entry.svelte.ts:26-121` : `status`, `statusState`, `codes = new CodesALaDate()`, `propose`, `reset`), la liste
  des codes passée au sélecteur est `selectCodes` (`JournalEntryForm.svelte`, « la liste datée reçue, sinon celle de la
  page »), le client de la proposition existe sous le nom `proposeVatCode` (`vat-codes.api.ts:39`, aucun second client) ;
  `VatCodeSelect.svelte` : props `:39-66`, `data-testid` des options `${champId}-option-<code>`, `-none`, `-others`
  (`:261-265`), valeur écrite en interne au choix (`choisir`, `value = id`) — l'assistant la lie par une liaison à
  fonctions (lecture de la valeur affichée, écriture ignorée), sans quoi « Aucune » laisserait le champ vide quand la
  proposition ne change pas ; `vat-code-select.ts` : `optionsDuSelecteur` `:109`, `texteDeValeur` `:264` ;
  `vat-entry-warnings.ts` : `vatWarningText(w, sentIndexes)` (rang traduit par `formIndexOfServerLine`, l'identité
  passée par l'assistant) ; `uid` : `withUid` du formulaire (`nextUid`), `LineVatDraft` (`vat-lines.ts:116-128` :
  `source` `read`/`chosen`/`proposed`, `provenance`, `storedCodeId`) ; route de 82-1a :
  `routes/journal_entries.rs:1280-1350` (`vat_code_id` sans `skip_serializing_if`, `warnings` omis vide), ordre des
  lignes de `proposer_lignes` (`vat_assistant.rs:378-412` : achat base, TVA, part non déductible sans `vat`,
  contrepartie ; vente contrepartie, base, TVA). **Écarts** : (1) **`recoverableAccountId` reste** au formulaire et aux
  deux pages : 81-5a le lit (`vat-lines.ts:464`, règle du bouton « Ajouter la ligne de TVA », `vatCtx`) — seule la prop
  de l'assistant part, les commentaires suivent (AC-6, « sinon elles restent et le Change Log le dit ») ; les appels
  `getInvoiceSettings()` et leurs simulations de tests restent donc. (2) **`lineVatAmount` vit déjà dans
  `vat-amount.ts`** (81-5a, revue de code P1, L-3, pour rompre un cycle d'import) : il y reste, ses tests y déménagent
  (`vat-amount.test.ts`), `supplier-invoice-form.ts` l'importe de là (C-82-1b-13). (3) Tests de 81-5a AC-9 : seul
  « insertion sous une colonne affichée : aucune ligne codée, aucune proposition » (`JournalEntryForm.vat.test.ts`) est
  retiré ; les deux tests de lignes non codées codées à la main restent (C-82-1b-16). (4) `journal-entry-vat-codes.spec.ts`
  (81-5a) pilotait l'ancien assistant (lignes sans code, compte désigné 1000) : sa section est réécrite sur les lignes
  codées (fichier absent de la fiche). (5) Seed E2E : `with-company` désigne `1000` (impôt préalable) et `2000` (TVA due),
  **sans rôle** (`test_fixtures.rs:376-392`) — la route les refuserait ; les specs désignent par l'API des comptes de rôle
  et les restaurent (C-82-1b-17), le seed n'est pas touché : deux modules. (6) Compteurs i18n relevés par les gardes
  (Dev Agent Record). Manuel : texte de 81-5a sur l'assistant (`ecritures-comptables.tex`, « L'assistant TVA achat. Ses
  lignes sont insérées sans code ») réécrit ; `mise-a-jour-de-kesh.tex:276` laissé (relevé daté). Grep
  `vat-purchase|VatPurchase` après développement : ne restent que les trois `vat-purchase-replace-*` (catalogues,
  formulaire, `lint-i18n-ownership.js`), les commentaires d'historique de `i18n-keys.test.ts` et
  `i18n-libelle-en-dur.test.ts`, la mention d'historique du glossaire et les commentaires « déménagé de
  `vat-purchase.ts` ».
- 2026-12-06 — **Développement terminé** (T1 à T6). Assistant TVA (`VatAssistant.svelte`, `vat-assistant.ts`) sur la
  route de 82-1a, calcul frontal retiré, formulaire (`settlePending`, journal du résultat), i18n quatre locales (23 clés
  `journal-entries-vat-assistant-*`, clés `vat-purchase-*` sauf `-replace-*` et `journal-entries-vat-ht-currency`
  retirées, texte de `journal-entries-vat-two-currencies` reformulé), manuel FR (quatre chapitres, capture
  `md-assistant-tva-usd.png` remplacée), E2E `vat-assistant.spec.ts` (neuf cas) et deux specs suivies. Gates au dernier
  commit de code `f758dc745` : nextest 8026/8026, front (lint, 7567 tests unitaires, build ; `check` 0 erreur après
  correction de type), E2E partiel 45 passés / 6 ignorés. Statut : `review`.
- 2026-12-06 — **Revue de code P1** (passe complète, modèle A, trois lentilles, contexte frais ; rapport
  `82-1b-review-p1.md`, hors dépôt). **0 CRITICAL, 0 HIGH, 1 MEDIUM, 11 LOW.** Prémisse de chaque finding relue au code
  (`VatAssistant.svelte`, `const describedBy`, `const canInsert`, `fxRateValid`, `invoicedVatOffered`, `heldLabelKind` ;
  tests et specs cités) : toutes vraies, aucun rejet. **Corrigés, en un lot** :
  **M-1** — `describedBy` relie aussi au bouton les refus de lecture du montant (`-amount-issue`, dont « sous le
  centime »), de la TVA facturée (`-invoiced-issue`) et du cours (`-fx-rate-invalid`) ; le message du cours invalide
  passe en `role="alert"` (`data-testid="vat-assistant-fx-rate-invalid"`). **L-1** — cours vide (lecture en cours, aucun
  cours du mois) distingué du cours illisible : ni « Cours invalide » ni `aria-invalid`, motif du bouton « Saisissez le
  cours de la devise. » (clé neuve `journal-entries-vat-assistant-fx-rate-missing`, quatre locales : **vingt-quatre clés**
  de la story, non plus vingt-trois ; C-82-1b-21). **L-2** — code ISO de la devise à côté de la TVA facturée
  (`vat-assistant-invoiced-vat-currency`). **L-3** — la TVA facturée suit le code affiché, choisi **ou proposé** : une
  proposition sans catégorie de taux la masque et l'omet (C-82-1b-19, annotation datée à l'AC-1). **L-4** — après
  « convention changée », le statut corrigé par la réponse est tenu (`statusFromResponse`, `vat-assistant.ts`) :
  sélecteur, TVA facturée et libellé suivent la convention rendue ; reste un cas limite, un code choisi qui sort de la
  liste réduite par la nouvelle méthode revient à la proposition et efface l'avis (C-82-1b-20). **L-5** — contradiction
  de l'AC-1 tranchée dans la fiche : `vatCodes` vide masque le sélecteur (annotation datée, C-82-1b-22 ; code
  inchangé). **L-6** — test du focus après refus : réponse différée, focus déplacé sur le montant pendant l'appel, puis
  vérifié revenu sur « Insérer les lignes ». **L-7** — (a) `settled(false)` sur `canWriteEntry` faux et sur l'effet de
  gel : **non testé**, ces chemins ne sont pas atteignables depuis le stub (voir 78-3 D7) ; (b) test du formulaire : un
  changement de **date** ne repropose ni ne retire le code « choisi » des lignes insérées
  (`JournalEntryForm.vat.test.ts`) ; (c) conversion d'une ligne **codée sur un compte en devise** (charge USD : `foreign`
  et `vat` gardés, CHF dérivé ; `vat-assistant.test.ts`). **L-8** — écart déclaré ici : l'E2E prescrit « achat à code sans
  TVA (deux lignes) » est remplacé par « vente exonérée (code sans TVA) : deux lignes, TVA facturée masquée »
  (`vat-assistant.spec.ts`) ; en méthode effective, la règle 3 de 82-1a n'admet à l'achat que le genre `purchase`, dont
  tous les codes du jeu suisse portent une catégorie de taux (fixture `jeu-suisse.test-helper.ts:33-38`) : le cas d'achat n'est pas atteignable. **L-9** — ligne de commentaire datée au-dessus
  de `CANDIDATES_ATTENDUES` (`i18n-libelle-en-dur.test.ts`) : `rateLabel`, `keptRateLabel` partis ; `amountLabel`,
  `kindLabel` arrivés ; total 211 et partition inchangés, garde verte. **L-10** — `fx-entries.spec.ts` (cas 5) et
  `journal-entry-vat-codes.spec.ts` : le compte d'impôt préalable désigné d'avant est noté et restauré dans `afterEach`,
  que le cas réussisse ou échoue (inscriptions retirées de même). Manuel FR (`.tex`) suivi : TVA facturée « choisi ou
  proposé par le compte » et « tant que le réglage de la date n'est pas lu », convention changée qui fait suivre code et
  TVA facturée (`ecritures-comptables.tex`) ; code de la devise « à côté de chacun des deux champs » et cours vide
  (`comptabilite-multi-devises.tex`). **Renvoyé en issue (texte au registre, « Issues à ouvrir »)** : **L-11**
  (`annexes.tex`, « Nouveautés de la version 0.3.0 » : la saisie des ventes prêtée à la 0.3.0, et « le taux de la dette
  fiscale nette reste à venir », faux depuis l'Epic 81) ; la remarque hors périmètre du montant ≥ 10¹²
  (`VALIDATION_ERROR` technique, 82-1a). Valeurs grepées après patch (`fx-rate-invalid`, `invoicedVatOffered`,
  `côté du champ`, `ne s'offre qu`, `fx-rate-missing`) : aucune autre copie (le `journal-entries-fx-rate-invalid` de
  `fx-refusals.ts` est le refus du formulaire, hors périmètre). **Tests qui rougissent sans le correctif** : les sept
  tests neufs ou renforcés de `VatAssistant.test.ts` (M-1 ×3, L-1, L-2, L-3, L-4) rouges sur l'arbre du commit
  `cd8df7d21` (copie hors dépôt, 7 échecs / 57) ; le test de focus (L-6) rouge sur cette copie privée de
  `insertRef?.focus()` (3 échecs). **Gates** (aucun Rust compilé — station limitée à deux cibles cargo, la story ne
  change pas de Rust : la parité des catalogues de `kesh-i18n` n'a pas tourné, seulement les gardes frontales) : Vitest
  ciblé, 8 fichiers, 218/218 ; `npm run check` 0 erreur (31 avertissements préexistants) ; `lint-i18n-ownership` vert ;
  `front.sh 1b review-p1` : check, lint, Vitest complet **7575/7575 (423 fichiers)**, build vert (journaux `e821b/review-p1/`). `sitesTotal`
  **4553**, relevé par la garde (« expected 4553 to be 4552 »). **E2E partiel non joué** (il exige `cargo build -p
  kesh-api`) : `vat-assistant.spec.ts`, `fx-entries.spec.ts`, `journal-entries.spec.ts`,
  `journal-entry-vat-codes.spec.ts`, port 3826, **reste à rejouer par l'orchestrateur** quand une cible se libère (les
  deux specs retouchées par L-10 n'ont été que vérifiées par `npm run check`). Fichiers de production touchés : oui
  (`VatAssistant.svelte`, `vat-assistant.ts`, catalogues) : la boucle n'est pas close.
- 2026-12-06 — **Revue de code P2** (passe ciblée, une lentille, modèle B ; sur `04963574e`). Décompte : **0 CRITICAL,
  0 HIGH, 0 MEDIUM, 2 LOW**. (L-1) le registre C-82-1b-20 ne disait pas le cas limite (code choisi exclu par la
  nouvelle méthode : retour à la proposition, avis effacé) : complété (texte seul). (L-2) une TVA facturée tapée avant
  l'arrivée d'une proposition de code sans catégorie disparaît de l'écran sans avis ; elle n'est pas envoyée, aucune
  écriture n'est faussée : **non corrigée dans la story** (le correctif toucherait l'écran et rouvrirait la boucle pour
  un défaut cosmétique), tracée en issue à ouvrir (texte au registre). **Boucle de revue close** : P1 0/0/1/11 → P2
  ciblée 0/0/0/2. Reste à jouer : l'E2E partiel de la remédiation P1 (cible cargo libérée pour le disque), par
  l'orchestrateur avant la fusion.
- 2026-12-07 — **E2E partiel de la remédiation P1** (orchestrateur, port 3826, au commit `04963574e` plus documentation) :
  `vat-assistant.spec.ts`, `fx-entries.spec.ts`, `journal-entries.spec.ts`, `journal-entry-vat-codes.spec.ts` —
  **44 passés, 6 ignorés, 1 échec** : `vat-assistant.spec.ts:290`, délai dépassé **à la connexion** (bouton de
  connexion encore désactivé, aide `login`), sans lien avec la story ; `vat-assistant.spec.ts` rejoué seul : **9/9**.
  Statut : **`done`**.
