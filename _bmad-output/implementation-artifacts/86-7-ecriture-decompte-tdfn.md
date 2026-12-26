# Story 86-7 — L'écriture de décompte en TDFN et au taux forfaitaire

Status: moved

> **Sortie de l'Epic 86** (registre, C-0-16) : cette story passe à l'epic « Comptabiliser et payer »
> (`epic/tva-4b-comptabiliser`), qui reprend la fiche, la renumérote et la valide (aucune passe de validation faite
> dans l'Epic 86). Les renvois « 86-x » ci-dessous sont ceux de l'Epic 86 au moment du départ (86-1 est devenue
> 86-1a et 86-1b, 86-4 est devenue 86-4a et 86-4b).

<!-- Fiche écrite par bmad-create-story le 2026-12-10, en autonomie, sur `epic/tva-6-tdfn` (tête 403b05fe3 : bloc de
l'Epic 86 au registre ; partie de 75f6a73c5, Epics 81, 82, 88-gels, 83 jusqu'à 83-5b, 84-1 à 84-5). Aucune fiche sœur de
l'Epic 86 n'existait à l'écriture. L'epic « Comptabiliser et payer » (clés provisoires `tva4b-…`, branche
`epic/tva-4b-comptabiliser`, tête dcdc94494) n'a que son fichier d'epic, son registre et la fiche de solde tva4b-7 :
la fiche tva4b-1 (l'écriture de décompte, côté serveur) n'est pas écrite. Cette story est donc écrite comme le
**branchement TDFN** d'une écriture de décompte proposée générique, par les noms partagés de cet epic ; ce qu'elle en
attend est à la section « Dépendances », qui se recontrôle à la validation et à l'étape 0. Lignes citées : 403b05fe3
(e86) et dcdc94494 (e84b). Validation à lancer. -->

> ⛔ **Règle C-0-4 du registre de l'Epic 86 — à lire avant tout développement.** Cette story **ne se développe pas
> seule**. Si l'epic « Comptabiliser et payer » (TVA-4.3, #397) n'est pas dans `epic/tva-6-tdfn` quand 86-7 doit se
> développer, l'orchestrateur **déplace la story dans cet epic** (sa fiche couvre alors toutes les méthodes) et 86-9 le
> note. Développée ici sans lui, elle écrirait une seconde écriture de décompte, doublon de l'epic accepté par le
> mainteneur. L'étape 0 du développement commence par ce contrôle (T0).

## Story

En tant qu'**assujetti au taux de la dette fiscale nette (TDFN) ou au taux forfaitaire, qui a déposé le décompte d'une
période**,
je veux que le geste *Comptabiliser* de l'écran du décompte me **propose** une écriture datée de la fin de la période
qui porte l'impôt du formulaire au compte de décompte de la TVA, **contre un compte de produit ou de charge que je
choisis** (Kesh me rappelant celui de mon dernier décompte), et qui, pour un rectificatif ou une concordance annuelle,
ne porte que le **delta**,
afin que le solde du compte de décompte soit ma dette envers l'AFC (ou ma créance), sans que cette écriture compte
jamais dans un formulaire, et sans que je l'écrive à la main.

## Contexte

- **La conception** (§ 6.3, « Comptabiliser et payer ») : l'action « Comptabiliser » propose **une** écriture, datée
  de la fin de la période ; « en TDFN et en taux forfaitaire, l'impôt calculé passe au compte de décompte, contre un
  compte de produit ou de charge choisi » ; « pour un rectificatif ou une concordance, seul le delta se comptabilise ».
  Principe 6 (§ 0) : l'écriture du décompte est une **proposition**, que l'utilisateur confirme. § 1.4 : en TDFN, la
  vente est comptabilisée **TVA comprise, sans ligne de TVA** ; « l'impôt se calcule au décompte et s'écrit une fois, à
  la comptabilisation ». § 12, TVA-4.3 : « écriture de décompte proposée (effective ; TDFN et forfait branchés en
  TVA-6) » ; TVA-6.3 : « écriture de décompte contre un compte choisi ».
- **Le droit** (`droit-tva.md` § 1) : en TDFN et au taux forfaitaire, aucun impôt préalable ; l'impôt dû est le
  chiffre d'affaires TVA comprise × taux net ou forfaitaire (art. 37 LTVA). L'écriture n'a pas de règle de droit
  propre : le droit fixe le montant (chiffre 500/510, `payableTax`), la comptabilité sa contrepartie. La pratique
  suisse porte la dette TDFN en diminution du produit ou en charge : la conception laisse le compte au choix.
- **L'epic « Comptabiliser et payer »** (fichier d'epic `epic-tva4b-comptabiliser-payer.md`, e84b) : principe 4 —
  « TDFN et taux forfaitaire : l'impôt calculé passe au compte de décompte contre un compte de produit ou de charge
  choisi. **Branché par l'Epic 86** : dans cet epic, la proposition le dit et ne propose rien (C-0-6) » ; refus
  `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` « (TDFN, taux forfaitaire, jusqu'à l'Epic 86) » ; « tva4b-1 lui laisse un
  point d'entrée nommé dans la fiche (variante de méthode, refus `VAT_SETTLEMENT_METHOD_NOT_SERVED` à lever) ». Ses
  choix C-0-3 (lignes tirées de l'instantané déposé, non du grand livre), C-0-4 (delta), C-0-5 (annulation par
  contre-passation), C-0-7 (arrondi aux 5 centimes sur un compte choisi) et C-0-8 (date) sont la base sur laquelle
  cette story se branche.
- **Le fichier d'epic de l'Epic 86** (ligne 86-7) : « l'impôt calculé passe au compte de décompte (`VatSettlement`)
  contre un compte de produit ou de charge choisi ; delta d'un rectificatif ou d'une concordance ; branchée sur
  l'écriture de décompte de l'epic « Comptabiliser et payer » » ; dépend de 86-5a ; aucune migration (C-0-2 : la seule
  migration de l'epic est celle de 86-1).

### État du code lu (tête `403b05fe3`)

- `vat_returns.settlement_entry_id` est **déclarée, jamais écrite** :
  `crates/kesh-db/migrations/20261211000001_vat_returns.sql:75` (`settlement_entry_id BIGINT NULL COMMENT 'Écriture de
  règlement (hors de l''Epic 84)'`), clé étrangère `fk_vat_returns_settlement_entry` (`:94-95`, `ON DELETE RESTRICT`) ;
  `method` admet les trois méthodes (`:56-57`, `chk_vat_returns_method` `:110-111`) ; `rounding_5ct` (`:64`) ;
  `amount_due` (`:69`). Entité : `crates/kesh-db/src/entities/vat_return.rs:69` (`settlement_entry_id`), `:92`
  (`method()`), `:108` (`instantane()`).
- L'instantané : `crates/kesh-core/src/accounting/vat_returns.rs:555` (`InstantaneDecompte`, champ `method` `:562`,
  `round_payable_to_5ct` `:566`, `totals` `:570`) ; `TotauxInstantanes` `:481-488` (`tax_due`, `input_tax`,
  `payable`, `payable_rounded`, …) ; `LigneInstantanee` `:602-626` (`account_id`, `vat_role`, `amount` = contributions
  impôt, `base_amount`). Le delta entre instantanés : `:1118-1178` (`DeltaDesTotaux.payable_rounded`).
- Le rôle `VatSettlement` : `crates/kesh-core/src/chart_of_accounts/mod.rs:80`, singleton (`:165`) ; miroir
  `crates/kesh-db/src/entities/account.rs:102` ; verrou du compte de rôle utilisable :
  `crates/kesh-db/src/repositories/company_invoice_settings.rs:2087` (`lock_usable_role_account(…, VatSettlement, …)`).
- **Le formulaire ne lit que les lignes codées** : `crates/kesh-db/src/repositories/vat_form.rs:75`
  (`JOIN vat_codes c ON c.id = l.vat_code_id`) — une ligne sans code n'est jamais comptée, quel que soit son compte.
  C'est ce qui exclut l'écriture de décompte de tout formulaire, **à condition qu'aucune de ses lignes ne porte de
  code** (AC-7, AC-8).
- **La concordance** lit les comptes de rôle `VatPayable`/`VatRecoverable` et les lignes codées suisses `base`/`tax`
  ailleurs : `crates/kesh-db/src/repositories/vat_concordance.rs:57-71` (clause `a.role IN (?, ?) OR (l.vat_code_id IS
  NOT NULL …)`). La ligne de contrepartie TDFN (compte de produit ou de charge, sans code) et la ligne du compte de
  décompte n'y entrent pas ; l'exclusion de l'écriture de décompte de la période et l'écart « écriture de décompte d'une
  autre période » sont à tva4b-2.
- **Le formulaire refuse la TDFN** : `crates/kesh-core/src/accounting/vat_form.rs:398-405`
  (`motif_d_indisponibilite` → `MethodNotServed` hors effective) — levé par 86-5a (TDFN) et 86-6 (taux forfaitaire).
  Sans instantané TDFN déposé, cette story n'a rien à comptabiliser.
- **Le geste « attributs de ligne » ne connaît pas les propriétaires d'écriture** :
  `crates/kesh-db/src/repositories/line_attributes.rs:464` (`apply_in_tx`) ; aucune occurrence de `document_owners`,
  `DocumentKind` ni `Owned` dans ce module ni dans `vat_recoding.rs` (seule occurrence : `vat_recoding.rs:1299`,
  `LetteringLineOwnedByDocument`, sans rapport). Le recodage lit toute écriture portant une ligne **sans code** sur un
  compte choisi : `crates/kesh-db/src/repositories/vat_recoding.rs:447-453`. Une ligne de contrepartie TDFN posée sur un
  compte de produit qui porte un code d'activité par défaut y serait donc **proposée au codage** dès que la période est
  rouverte (la table des gels refuse `VatAttributes` tant que la période est déposée, `freezes.rs:388`, mais plus
  après la réouverture) — voir AC-8.
- Les gels : `crates/kesh-core/src/accounting/freezes.rs:352-398` (table de `verdict_of`) ; propriété des écritures :
  `crates/kesh-db/src/repositories/journal_entries.rs:3515-3545` (`DocumentKind`, sans variante `VatReturn` à ce
  commit), `:3680` (`document_owners`), `:3842` (`reversal_blockers`), `:1869` (`modification_guard`), `:535`
  (`create_in_tx`).
- Patron de refus d'un compte choisi : `PROVIDER_FEE_ACCOUNT_INVALID` avec `details.reason`
  (`crates/kesh-api/src/errors.rs:5137-5149` ; contrôle `crates/kesh-api/src/routes/bank_accounts.rs:887-906`, lecture
  `crates/kesh-db/src/repositories/accounts.rs:805` `fee_account_facts_in_share_mode`) ; `PRODUCT_REVENUE_ACCOUNT_INVALID`
  (`errors.rs:3940`, `routes/products.rs:361`).
- Écran : `frontend/src/lib/features/vat-returns/` (dépôt, rectificatif, concordance : `VatReturnFiledView.svelte`,
  `VatFilingPanel.svelte`, `vat-returns.api.ts`, `vat-returns.types.ts`) ; le geste *Comptabiliser* n'y existe pas
  encore (tva4b-5). Champ de compte : `frontend/src/lib/features/journal-entries/AccountAutocomplete.svelte`
  (`requiredAccountType` à un seul type, `:52` ; liste `accounts` passée par l'appelant).
- Manuel : `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex:597` (`sec:depot-tva`), `:643`
  (`sec:decompte-tva-corriger`), `:679` (`sec:concordance-tva`). API : `docs/api-external.md:2639` (« Les décomptes
  déposés »).

### Ce que la story ajoute (en gras dans la chaîne)

dépôt TDFN (86-5a) → *Comptabiliser* (tva4b-1, tva4b-5) → **branche TDFN/forfait : impôt du formulaire contre un
compte choisi, proposé d'après le dernier décompte** → écriture possédée par le décompte (tva4b-1) → **jamais codée,
jamais comptée** → paiement proposé au rapprochement (tva4b-4), inchangé.

## Critères d'acceptation

### La proposition (`GET /api/v1/vat-returns/{id}/settlement`)

**AC-1 — Méthode servie.** Pour un décompte déposé (`filed`) dont l'instantané porte `method = net_tax_rate` ou
`flat_rate`, la proposition ne rend plus `409 VAT_SETTLEMENT_METHOD_NOT_SERVED` : elle rend `200` avec la proposition.
Après cette story, ce code n'est plus rendu par aucun chemin ; il reste dans la liste close de `docs/api-external.md`
avec la mention « plus rendu depuis l'Epic 86 » (même traitement que `method_not_served`, fichier d'epic § *Contrat de
l'API*). La méthode lue est **celle de l'instantané** (`InstantaneDecompte.method`), jamais le réglage courant de
l'année. Test : un décompte TDFN et un décompte au taux forfaitaire déposés → `200` ; mutation M1.

**AC-2 — Les lignes proposées.** Pour une méthode TDFN ou forfaitaire, l'écriture proposée se compose de :
1. **(a) les lignes de TVA déclarées**, exactement comme tva4b-1 les tire pour la méthode effective (C-0-3 de
   tva4b) : les lignes de rôle `tax` de l'instantané, groupées par compte de TVA, passées au compte de décompte. En
   TDFN, cet ensemble est **normalement vide** (une ligne `tax` de code `CH` est refusée en TDFN, `vat_lines.rs`
   rang 5) ; il n'est pas supposé vide : une ligne `tax` déclarée (code étranger exclu du formulaire suisse, ou toute
   autre forme que l'instantané compterait) suit la règle commune ;
2. **(b) une ligne au compte de décompte** (`VatSettlement`) du montant `ΔS` (AC-4), au crédit si positif (dette), au
   débit si négatif (créance, chiffre 510) ;
3. **(c) une ligne de contrepartie** sur le compte choisi, du montant qui **équilibre** l'écriture :
   `contrepartie = ΔS − Σ(a)`, au débit si positive, au crédit si négative. Elle porte l'impôt calculé que nulle ligne
   de TVA n'a porté (activités × taux net, acquisitions, corrections sans ligne de TVA) ;
4. **aucune ligne d'arrondi séparée** : l'écart d'arrondi aux 5 centimes (`payable_rounded − payable`) est dans `ΔS`,
   donc dans la contrepartie (C-7-2) ; `roundingAccountId` n'est ni exigé ni lu pour ces méthodes.
Les contributions de rôle `base` de l'instantané (l'impôt calculé d'une activité sur une ligne de vente posée au compte
3200, par exemple) **ne deviennent jamais une ligne sur leur propre compte** : seule la contrepartie les porte. Une
ligne de montant nul n'est pas proposée ; si toutes le sont, la proposition suit le comportement de tva4b-1 pour une
écriture vide. Tests : T-1 à T-5 ; mutations M2, M3.

**AC-3 — Montant = impôt du formulaire.** Pour un décompte `initial`, `ΔS = totals.payable_rounded` de l'instantané
(le chiffre 500, ou 510 négatif, tel que 86-5a le fige pour la TDFN et 86-6 pour le taux forfaitaire). Après passage
de l'écriture, le solde du compte de décompte pour ce décompte égale le montant à payer de l'instantané, au centime.
Test T-1 (somme des crédits au compte de décompte = `payable_rounded`).

**AC-4 — Delta d'un rectificatif ou d'une concordance annuelle.** Pour un décompte `correction` ou `annual`, la
proposition ne porte que le delta, selon **la règle de tva4b-1** (C-0-4 de tva4b), appliquée ainsi :
- `ΔS` = le montant au compte de décompte que la version doit porter (pour `correction` : `payable_rounded` de son
  instantané ; pour `annual` : le montant déclaré par la concordance, réparti comme tva4b-1 le prescrit) **moins** le
  mouvement net au compte de décompte des écritures de décompte encore passées (non annulées) des versions antérieures
  de la même période (ou des périodes de l'année pour `annual`) ;
- `Σ(a)` = le delta par compte de TVA de tva4b-1 (inchangé) ;
- la contrepartie équilibre, comme à l'AC-2 : elle absorbe donc tout ce qui n'est ni compte de TVA ni compte de
  décompte, **quel que soit le compte de contrepartie des écritures antérieures**. Changer de compte de contrepartie
  d'une version à l'autre n'écrit aucune ligne sur l'ancien compte (C-7-3).
Une version antérieure jamais comptabilisée n'est pas déduite (la version courante porte alors tout, C-0-4 de tva4b).
Tests T-6 à T-8 ; mutation M4.

**AC-5 — Le compte proposé.** La réponse porte `counterAccount: { proposedAccountId: number | null, source:
"last_settlement" | null }` :
- `proposedAccountId` = le compte de la ligne de contrepartie de **la plus récente écriture de décompte encore passée**
  de la société pour un décompte TDFN ou forfaitaire (`vat_returns.settlement_entry_id IS NOT NULL`, `method IN
  ('net_tax_rate','flat_rate')`, par `period_end` puis `id` décroissants), la ligne de contrepartie étant **la ligne
  d'un compte de type `Revenue` ou `Expense`** de cette écriture (aucune autre ligne de l'écriture n'a ce type :
  comptes de TVA et compte de décompte sont des passifs ou des actifs) ; si ce compte n'est plus utilisable (AC-6),
  `proposedAccountId = null` ;
- sinon `null` : **Kesh ne propose aucun compte au premier décompte** (Q-7-1).
Aucune colonne n'est ajoutée (C-0-2) : la mémoire est dérivée des écritures passées (C-7-1). La proposition est
lue, jamais écrite. Les lignes rendues décrivent la contrepartie avec `accountId = proposedAccountId` (ou `null`) et son
montant, qui ne dépend pas du compte. Tests T-9, T-10.

### La confirmation (`POST /api/v1/vat-returns/{id}/settlement`)

**AC-6 — Le compte choisi.** Le corps de tva4b-1 (`{ version, date?, roundingAccountId? }`) gagne
`counterAccountId?: number`. Pour une méthode TDFN ou forfaitaire **avec une ligne de contrepartie non nulle**, il est
exigé et contrôlé ; un refus rend `400 VAT_SETTLEMENT_COUNTER_ACCOUNT_INVALID`, `details: { accountId, reason }`,
`reason` dans la liste close : `missing` (absent), `not_found` (inexistant ou d'une autre société — indiscernables,
garde anti-IDOR), `inactive`, `not_postable`, `wrong_type` (ni `Revenue` ni `Expense`), `currency` (compte tenu dans
une autre monnaie que le CHF). Les autres refus d'une ligne d'écriture (compte miroir, gel de compte, verrou de
période, exercice clos…) restent ceux de `create_in_tx` et de `edit_permission`, inchangés. Pour la méthode
effective, `counterAccountId` est **ignoré** (et ne se contrôle pas) ; pour une écriture sans contrepartie, de même.
Le contrôle se fait sur le compte **verrouillé en partage** dans la transaction d'écriture, dans l'ordre des verrous de
tva4b-1 (le compte de contrepartie rejoint les comptes de l'écriture). Tests T-11 à T-14 ; mutation M5.

**AC-7 — L'écriture passée.** L'écriture passée est celle de la proposition (AC-2 à AC-4), avec le compte choisi ;
**toutes ses lignes ont `vat_code_id = NULL`, `vat_role = NULL`, `vat_group = NULL`, `vat_base_amount = NULL`**, quel
que soit le code par défaut du compte (le serveur ne recopie aucun code par défaut, `create_in_tx` écrit ce qu'on lui
passe). Elle est possédée par le décompte (`DocumentKind::VatReturn` de tva4b-1), `settlement_entry_id` est posé,
l'audit `vat_return.settled` est écrit (AC-11). Le formulaire suivant et le formulaire de la même période (rectificatif
après réouverture) ne comptent **aucune** de ses lignes. Tests T-15 (lignes non codées, même sur un compte au code
d'activité par défaut), T-16 (formulaire de la période recalculé après passage : chiffres inchangés ; formulaire de la
période suivante : inchangé ; parts des activités de 86-3 : inchangées).

### Jamais codée, jamais comptée

**AC-8 — Une écriture de décompte ne porte aucun code TVA.** Classe de défauts à fermer : « une ligne d'écriture de
décompte qui viendrait à porter un code TVA, et compterait alors au formulaire ». Le geste « attributs de ligne »
(`PATCH …/line-attributes`, `line_attributes::apply_in_tx`) refuse de poser un code sur une ligne d'une écriture
possédée par un décompte : `409 VAT_SETTLEMENT_ENTRY_NOT_CODABLE` (refus de certitude : le code y compterait l'impôt
deux fois). Le recodage (82-3) et l'appariement (82-4), qui passent par ce geste, le reçoivent en `failed[]` par
élément (patron batch) ; la lecture du recodage (`vat_recoding::lire_page`) **n'affiche pas** ces écritures
(`NOT EXISTS (SELECT 1 FROM vat_returns r WHERE r.settlement_entry_id = je.id)`). **Si tva4b-1 pose déjà cette garde
pour la méthode effective** (le même risque y existe : une ligne codée `tax` sur un compte de TVA compterait), 86-7
n'ajoute rien et le vérifie par T-17 ; sinon, 86-7 la pose, générique pour toutes les méthodes (C-7-4). Les attributs
hors TVA (libellé, lettrage…) restent permis. Tests T-17, T-18 ; mutation M6. Inventaire : § *Inventaire des sites non
résolus*.

### Gel

**AC-9 — Gel de l'écriture et du décompte.** L'écriture de décompte TDFN suit tous les gels de tva4b-1 sans exception
propre : `PUT`/`DELETE` directs refusés (propriété `VatReturn`), annulation par `DELETE …/settlement`
(contre-passation, C-0-5 de tva4b), refusée si le paiement est rapproché (`409 VAT_SETTLEMENT_PAID`) ; verrou de
période, exercice clos, gel de compte (y compris sur le **compte de contrepartie**) refusent comme pour toute écriture.
Le décompte déposé reste figé (Epic 84) : la comptabilisation n'écrit rien dans `vat_returns` hors
`settlement_entry_id` et `version`, ni dans `vat_return_lines`. Le taux net d'une année dont un décompte déposé compte
une ligne reste modifiable (86-5a2 avertit, `VAT_NET_RATE_CHANGED_AFTER_FILING`, sans jamais refuser — décision du
décideur TVA du 2026-12-17) ; le décompte déposé, lui, ne change pas : l'écriture de décompte se tire de son instantané,
sans lien avec le taux net courant. Test T-19 (annulation puis
nouvelle comptabilisation avec un autre compte : la seconde écriture porte le nouveau compte ; la proposition suivante
le propose) ; T-20 (compte de contrepartie gelé → refus du gel de compte existant).

### Transverse

**AC-10 — RBAC et multi-société.** Mêmes rôles que tva4b-1 (lecture : tous ; confirmation : Comptable et
Administrateur ; clés d'API selon tva4b-1). `counterAccountId` d'une autre société → `400 …COUNTER_ACCOUNT_INVALID`
`not_found` (jamais un `404` qui révélerait l'existence). La proposition (AC-5) ne lit que les écritures de la société.
Tests T-12, T-21 (Lecteur → `403` au `POST`).

**AC-11 — Audit.** Aucune action neuve : `vat_return.settled` (tva4b) porte en plus, pour ces méthodes,
`details.method` et `details.counterAccountId` ; `vat_return.settlement_cancelled` inchangé. Le libellé d'audit (fichier
`audit_labels.rs`) n'a pas à changer s'il affiche déjà les `details` ; sinon, la ligne « compte de contrepartie » s'y
ajoute dans les quatre locales. Test T-22.

**AC-12 — L'écran : *Comptabiliser* en TDFN.** Dans le dialogue *Comptabiliser* de l'écran du décompte déposé
(tva4b-5), quand la méthode de l'instantané est TDFN ou forfaitaire :
- un champ **« Compte de contrepartie »** obligatoire (`AccountAutocomplete`, liste filtrée par l'appelant aux comptes
  `Revenue` et `Expense` actifs et imputables en CHF), prérempli par `proposedAccountId`, avec l'aide « L'impôt de la
  période passe au compte de décompte contre ce compte (diminution de produit ou charge) » ; quand il est prérempli, la
  mention « Compte employé au dernier décompte » ;
- l'aperçu montre la ligne de contrepartie intitulée « Impôt de la période (TDFN) » ou « (taux forfaitaire) » ;
- le champ « compte d'arrondi » de tva4b-5 n'est **pas** affiché (AC-2 point 4) ;
- *Confirmer* reste désactivé tant qu'aucun compte n'est choisi ; un refus `…COUNTER_ACCOUNT_INVALID` s'affiche sous le
  champ, par sa raison traduite ;
- en méthode effective, le dialogue de tva4b-5 est **inchangé** (test de non-régression).
Captures (thème clair, base de démonstration, hors dépôt) : dialogue TDFN sans proposition, avec proposition, refus
`wrong_type`, rectificatif (delta négatif), écriture passée dans la fiche d'écriture. Vitest : AC-12 point par point.
E2E : AC-13.

**AC-13 — E2E.** Spec neuve `frontend/tests/e2e/vat-return-settlement-tdfn.spec.ts` : année en TDFN, une activité et
son taux net, une vente codée, décompte déposé (routes de 86-5a, préparées par l'API), *Comptabiliser* → choix du
compte → confirmation → l'écriture apparaît avec trois lignes au plus et aucun code ; second décompte de l'année : le
compte est proposé. Sonde négative : confirmation sans compte → bouton désactivé ; `POST` direct sans
`counterAccountId` → `400`.

**AC-14 — i18n, manuel, API.** Clés neuves dans les quatre locales (`crates/kesh-i18n/locales/*/messages.ftl` pour le
refus et ses six raisons, et le refus AC-8 s'il est posé ici ; catalogues du frontend pour le dialogue) ; `sitesTotal`
de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la source. Manuel FR
(`rapports-comptables.tex`, sous-section neuve « Comptabiliser un décompte en TDFN ou au taux forfaitaire » après
`sec:depot-tva`, renvoyée depuis `sec:decompte-tva-corriger` et `sec:concordance-tva` pour le delta) : le compte de
contrepartie, la proposition d'après le dernier décompte, l'arrondi dans la contrepartie, l'effet sur le compte de
produit (il montre les ventes nettes de l'impôt TDFN si l'on choisit le compte des ventes ; le formulaire, lui, reste
TVA comprise), l'écriture jamais codée ; `.tex` seulement, sans PDF. `docs/api-external.md` § « Les décomptes
déposés » : `counterAccountId`, `counterAccount`, `VAT_SETTLEMENT_COUNTER_ACCOUNT_INVALID` et ses raisons,
`VAT_SETTLEMENT_ENTRY_NOT_CODABLE` (si posé ici), `VAT_SETTLEMENT_METHOD_NOT_SERVED` « plus rendu ». Le manuel et les
notes de version de tva4b (tva4b-7, D-8 : « TDFN et taux forfaitaire non pris en charge pour l'instant ») se
corrigent si ce texte est déjà dans la branche.

## Tâches

- [ ] **T0 — Étape 0** : contrôler la règle C-0-4 (l'epic « Comptabiliser et payer » est-il dans la branche ? sinon,
  arrêter et rendre la main à l'orchestrateur) ; relire chaque ligne citée ci-dessus et dans « Dépendances », écart
  écrit au Change Log, ligne lue citée.
- [ ] **T1 — Calcul pur** (AC-2 à AC-4) : dans le module de kesh-core de tva4b-1 (attendu
  `crates/kesh-core/src/accounting/vat_settlement.rs`, nom à confirmer), la variante de méthode : une fonction
  `contrepartie(delta_decompte, lignes_tva) -> Decimal` et le branchement par `VatMethod` (match **exhaustif**, aucun
  `_ =>`) ; tests d'abord (T-1 à T-8).
- [ ] **T2 — Lecture du compte proposé** (AC-5) : `kesh-db`, `vat_returns.rs`, `last_settlement_counter_account(conn,
  company_id) -> Option<i64>` (une requête, jointure `vat_returns` → lignes de l'écriture → `accounts.account_type IN
  ('Revenue','Expense')`) ; tests T-9, T-10.
- [ ] **T3 — Contrôle du compte choisi** (AC-6) : réemployer le contrôle de compte choisi de tva4b-1 (compte
  d'arrondi) s'il existe, paramétré par les types admis ; sinon une fonction `kesh-db` à la forme de
  `fee_account_facts_in_share_mode` (`accounts.rs:805`) qui rend `(type, actif, imputable, monnaie)` en partage, et
  une variante `AppError::VatSettlementCounterAccountInvalid { account_id, reason }` sur le patron
  `ProviderFeeAccountInvalid` (`errors.rs:5137`). Tests T-11 à T-14.
- [ ] **T4 — Route** (AC-1, AC-5 à AC-7, AC-10, AC-11) : lever `VAT_SETTLEMENT_METHOD_NOT_SERVED` ; `counterAccount`
  au `GET` ; `counterAccountId` au `POST` ; lignes non codées ; audit enrichi.
- [ ] **T5 — Garde « non codable »** (AC-8) : selon D-1 (posée ou non par tva4b-1) ; `line_attributes.rs`, lecture
  `vat_recoding.rs:447-453` ; refus en `failed[]` pour le lot.
- [ ] **T6 — Écran** (AC-12) : dialogue de tva4b-5, types et appels dans `vat-returns.types.ts`/`vat-returns.api.ts`,
  Vitest ; captures.
- [ ] **T7 — E2E** (AC-13).
- [ ] **T8 — i18n, manuel, API** (AC-14) ; `sitesTotal` recompté.
- [ ] **T9 — Gates** (§ *Gates prescrits*) ; Change Log, décomptes recomptés depuis la source.

## Dev Notes

### Ce que la story change, et ce qu'elle préserve

- **Change** : la branche de méthode de l'écriture de décompte (TDFN, forfait) ; un champ de corps, un champ de
  réponse, un refus neuf ; éventuellement la garde AC-8.
- **Préserve** : la méthode effective **à l'identique** (lignes, arrondi sur compte choisi, delta) — un test de
  non-régression rejoue une proposition effective de tva4b-1 et compare ses lignes ; les gels, la propriété, le
  paiement (tva4b-3, tva4b-4) ; le formulaire, la concordance et l'instantané (aucune écriture dans
  `vat_return_lines`, aucun changement de `figures`).

### Pièges

1. **Ne pas transformer les contributions `base` en lignes** : `LigneInstantanee.amount` est non nul sur les lignes
   d'activité en TDFN (impôt calculé) — un regroupement « par compte de toute ligne à impôt non nul » écrirait l'impôt
   au débit du compte des ventes **en plus** de la contrepartie. Seules les lignes `vat_role = tax` forment (a) (M2).
2. **`line_amount` ne se somme pas** (`vat_returns.rs:617-618`) : répété sur chaque ligne d'instantané d'une même
   ligne d'écriture.
3. **La méthode de l'instantané, non celle du réglage** : un réglage d'année modifié après dépôt (impossible tant
   qu'une période est déposée, garde des réglages de l'Epic 84, mais la règle ne doit pas en dépendre) (M1).
4. **Le code par défaut du compte de contrepartie** : un compte des ventes porte souvent un code d'activité par défaut ;
   aucune recopie ne doit avoir lieu, ni au serveur (AC-7), ni à l'écran (le dialogue n'a pas de colonne de code).
5. **Le signe** : 510 (avoir) en TDFN est rare mais possible (diminutions du chiffre 235 au-delà des ventes) ; la
   contrepartie passe alors au crédit (T-4).
6. **La mémoire du compte** se lit sur les écritures **encore passées** : une comptabilisation annulée
   (`settlement_entry_id` remis à NULL, C-0-5 de tva4b) ne propose plus son compte (T-10).

### Tests prescrits (rouges sans le code)

kesh-core (module de tva4b-1, tests `_tests.rs` du même nom) :
- **T-1** décompte TDFN initial, une activité, `payable_rounded = 1234.55` : deux lignes — crédit compte de décompte
  1234.55, débit contrepartie 1234.55 ; aucune ligne sur le compte des ventes.
- **T-2** arrondi : `payable = 1234.53`, `payable_rounded = 1234.55` : contrepartie 1234.55, aucune ligne d'arrondi.
- **T-3** une ligne `tax` déclarée de 10.00 sur un compte de TVA : trois lignes (débit TVA 10.00, débit contrepartie
  `payable_rounded − 10.00`, crédit décompte `payable_rounded`).
- **T-4** chiffre 510 (`payable_rounded = −50.00`) : débit décompte 50.00, crédit contrepartie 50.00.
- **T-5** taux forfaitaire : mêmes lignes que T-1 (la variante ne dépend que de la famille de méthode).
- **T-6** rectificatif : version 1 comptabilisée 1000.00 ; version 2 `payable_rounded = 1100.00` → crédit décompte
  100.00, débit contrepartie 100.00.
- **T-7** rectificatif à la baisse (1000.00 → 900.00) → débit décompte 100.00, crédit contrepartie 100.00.
- **T-8** version 1 jamais comptabilisée ; version 2 = 1100.00 → tout (1100.00).

kesh-api (`crates/kesh-api/tests/vat_return_settlement_tdfn_e2e.rs`, neuf ; montages de 86-5a pour l'année TDFN) :
- **T-9** second décompte de l'année : `proposedAccountId` = compte du premier, `source = "last_settlement"` ; premier
  décompte : `null`.
- **T-10** premier comptabilisé puis annulé : `null` ; compte archivé depuis : `null`.
- **T-11** `counterAccountId` absent → `400`, `reason = missing`.
- **T-12** compte d'une autre société → `not_found` ; inexistant → `not_found`.
- **T-13** compte archivé → `inactive` ; non imputable → `not_postable` ; actif (type `Asset`) → `wrong_type` ; compte
  en EUR → `currency`.
- **T-14** méthode effective avec `counterAccountId` d'un actif → ignoré, `201`/`200` selon tva4b-1 (non-régression).
- **T-15** contrepartie sur un compte au code d'activité par défaut : lignes passées toutes sans code.
- **T-16** formulaire de la période et de la suivante, et `…/vat-activities/shares` (86-3), identiques avant et après.
- **T-17** `PATCH …/line-attributes` posant un code sur la contrepartie → `409 VAT_SETTLEMENT_ENTRY_NOT_CODABLE` (après
  réouverture de la période, pour que ce soit cette garde, et non le gel, qui refuse).
- **T-18** recodage : l'écriture n'est pas lue ; lot qui la vise → `failed[]` du même code.
- **T-19** annuler puis recomptabiliser avec un autre compte (AC-9).
- **T-20** compte de contrepartie au gel complet → refus du gel de compte existant.
- **T-21** Lecteur → `403` ; décompte d'une autre société → `404 VAT_RETURN_NOT_FOUND`.
- **T-22** audit `vat_return.settled` : `details.method`, `details.counterAccountId`.

Frontend : Vitest du dialogue (champ affiché ou non selon la méthode, préremplissage, mention, *Confirmer* désactivé,
refus traduit par raison, aperçu « Impôt de la période (TDFN) », effective inchangé) ; E2E AC-13.

### Mutations prescrites (chacune doit faire rougir au moins un test nommé au Change Log)

- **M1** lire la méthode du réglage de l'année au lieu de l'instantané → T-1 (réglage modifié dans le montage).
- **M2** former (a) avec toutes les lignes à impôt non nul (rôle `base` compris) → T-1, T-15.
- **M3** remettre une ligne d'arrondi séparée en TDFN → T-2.
- **M4** calculer le delta du rectificatif par compte de contrepartie au lieu d'équilibrer → T-6 avec changement de
  compte entre versions (variante de T-6 au Change Log).
- **M5** omettre le contrôle de type → T-13 (`wrong_type`).
- **M6** retirer la garde AC-8 → T-17.

### Inventaire des sites non résolus (classe : « une ligne d'écriture de décompte qui porterait un code TVA »)

| # | Site | Résolution |
|---|---|---|
| 1 | création de l'écriture (`create_in_tx` via la route de tva4b-1) | résolu : lignes écrites `NULL` (AC-7, T-15) |
| 2 | `PATCH …/line-attributes` (`line_attributes.rs:464`) | résolu : refus AC-8 (T-17) |
| 3 | lot de recodage (82-3, via 2) | résolu : `failed[]` (T-18) |
| 4 | lecture du recodage (`vat_recoding.rs:447-453`) | résolu : écriture non lue (T-18) |
| 5 | appariement (82-4, `lire_page_appariement` `vat_recoding.rs:1060`, application via 2) | résolu par 2 ; la lecture de l'appariement porte sur des transactions bancaires, non sur l'écriture de décompte — à vérifier à l'étape 0, écrit au Change Log |
| 6 | `PUT /journal-entries/{id}` | résolu par la propriété `VatReturn` de tva4b-1 (refus) |
| 7 | contre-passation (annulation) | résolu : recopie des attributs, donc `NULL` |
| 8 | import d'un `.keshbackup` | angle mort assumé : la donnée restaurée est celle sauvegardée (aucune écriture de décompte codée ne peut y être produite par les sites 1 à 7) |

### Dérogation à la règle de splitting

La story touche `kesh-core` (calcul), `kesh-db` (lecture du compte proposé, garde AC-8), `kesh-api` (route, erreurs),
`kesh-i18n`, le frontend (dialogue) et la documentation : six modules, au-delà de cinq. Elle est **déjà le découpage
du kickoff** (C-0-5 : aucune fiche ne se découpe davantage sans accord de l'orchestrateur) et chaque touche est petite
(une variante de calcul, une requête, un champ). Le découpage possible serait 86-7a (serveur : T1-T5) et 86-7b (écran :
T6-T7) ; il n'est **pas appliqué**, proposé dans le rapport de création. Risque accepté : une revue plus large ;
mitigé par le contexte étroit (une branche de méthode sur un mécanisme existant).

### Gates prescrits (au dernier commit de code de la story)

- La story touche `crates/kesh-db/` (requête, garde) : **nextest complète, sans ciblage** ; `cargo fmt --check`,
  `cargo clippy --workspace --all-targets -D warnings`.
- Gate frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build`.
- E2E partiel : `vat-return-settlement-tdfn.spec.ts` (neuve) et la spec de tva4b-5 (non-régression effective), plus
  `vat-returns.spec.ts`. gate-ci et E2E complet : fin d'epic.
- Base remise à zéro avant le gate complet (CLAUDE.md, § « Un gate laisse la base piégée »).

### Références

- Conception `conception-finale.md` (hors dépôt) § 0 (principes 5, 6), § 1.4, § 3.1 (TDFN), § 3.2, § 6.1, **§ 6.3**,
  § 12 TVA-4 (4.3) et TVA-6 (6.3).
- `droit-tva.md` (hors dépôt) § 1, § 9.2 (500/510 `payableTax`), § 11.5.
- Fichier d'epic `_bmad-output/planning-artifacts/epic-86-tdfn-taux-forfaitaires.md` (ligne 86-7) ; registre
  `epic-86-choix-autonomes.md` (C-0-2, C-0-4, C-0-6).
- Epic « Comptabiliser et payer » (branche `epic/tva-4b-comptabiliser`, lecture seule) :
  `_bmad-output/planning-artifacts/epic-tva4b-comptabiliser-payer.md` (principes 2 à 4, noms partagés, ligne tva4b-1),
  `_bmad-output/implementation-artifacts/epic-tva4b-choix-autonomes.md` (C-0-3 à C-0-8), `tva4b-7-solde.md` (D-8).
- CLAUDE.md § Review Iteration Rule, § Pattern batch, § Règle de splitting préventif, § Test Locally First,
  § « Un appariement automatique propose, il ne crée jamais », § Travailler à plusieurs développeurs.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — tva4b-1 (l'écriture de décompte, côté serveur), fiche non écrite.** Attendu, par les noms partagés de son
  fichier d'epic : routes `GET`/`POST`/`DELETE /api/v1/vat-returns/{id}/settlement` ; corps `{ version, date?,
  roundingAccountId? }` ; calcul pur dans `kesh-core` des lignes depuis l'instantané (lignes `tax` groupées par compte
  de TVA, contre le compte de décompte), avec **un point d'entrée de méthode** (variante, ou fonction par méthode) que
  cette story remplit ; la règle exacte du delta (C-0-4 de tva4b) exposée comme `ΔS` et `Δ(a)` séparables ; refus
  `VAT_SETTLEMENT_METHOD_NOT_SERVED` à lever ; propriété `DocumentKind::VatReturn` ; date de fin de période proposée
  (C-0-8) ; audit `vat_return.settled` avec `details` ; ordre des verrous. **À vérifier aussi** : (i) si la garde AC-8
  (« écriture de décompte non codable ») y est posée — sinon 86-7 la pose ; (ii) si un contrôle de « compte choisi »
  (compte d'arrondi) y existe — 86-7 le réemploie (T3) ; (iii) le comportement d'une écriture vide. Si la fiche tva4b-1
  retient un autre découpage (par exemple lignes par chiffre et non par compte), l'AC-2 se réécrit pour que la
  contrepartie reste **la ligne qui équilibre**.
- **D-2 — tva4b-2.** Exclut l'écriture de décompte de la période du mouvement comparé par la concordance et liste
  celle d'une autre période comme écart ; en TDFN, les lignes de cette écriture sur les comptes de TVA (ensemble (a))
  entrent dans ce traitement ; la contrepartie et la ligne au compte de décompte n'y sont jamais lues
  (`vat_concordance.rs:57-71`). Rien d'autre attendu.
- **D-3 — tva4b-4 (paiement).** Inchangé : le paiement se rapproche contre le compte de décompte, quelle que soit la
  méthode ; `VAT_SETTLEMENT_PAID` bloque l'annulation (AC-9).
- **D-4 — tva4b-5 (écran *Comptabiliser*).** Un dialogue avec aperçu, date, compte d'arrondi, confirmation ; 86-7 y
  ajoute le champ de contrepartie (AC-12). Sa spec E2E sert de non-régression.
- **D-5 — tva4b-7 (solde) D-8.** Le manuel et les notes de version de tva4b disent « TDFN et taux forfaitaire non pris
  en charge » : 86-7 corrige ces textes s'ils sont dans la branche (AC-14).
- **D-6 — 86-5a (formulaire, XML et dépôt TDFN).** Un instantané TDFN déposé (`method = net_tax_rate`) dont
  `totals.payable` et `totals.payable_rounded` sont le chiffre 500 (positif) ou 510 (négatif) de la TDFN, arrondi aux
  5 centimes selon `round_payable_to_5ct` comme en effective ; les lignes d'activité figées dans `vat_return_lines` en
  rôle `base` (impôt calculé dans `amount`), **aucune** en rôle `tax` pour une vente d'activité ; dépôt et rectificatif
  TDFN servis (instantané) ; concordance annuelle TDFN (son montant déclaré). Montages de test réutilisables pour
  préparer une année TDFN avec un décompte déposé (T-9 à T-22).
- **D-7 — 86-6 (taux forfaitaire).** Même forme d'instantané avec `method = flat_rate` (T-5). Ordre de développement :
  86-6 avant 86-7 ; si 86-6 n'est pas fusionnée, T-5 se reporte et l'AC-1 ne lève le refus que pour `net_tax_rate`
  (écrit au Change Log).
- **D-8 — 86-3 (saisie et parts).** Les parts des activités (`GET /vat-activities/shares`) ne lisent que les lignes
  codées d'un code d'activité et des codes de vente au chiffre 220 (exportations et prestations exonérées dont le
  lieu est en Suisse ; décision Q-3-1 du décideur TVA, 86-3 AC-9) : la contrepartie, non codée, n'y entre pas (T-16).
- **D-9 — 86-1, 86-2, 86-4, 86-5b, 86-8.** Rien d'attendu au-delà de leurs noms partagés (86-1 : codes d'activité, qui
  peuvent être le code par défaut d'un compte de ventes — Piège 4 ; 86-8 : les écritures de transition sont codées et
  distinctes de l'écriture de décompte).
- **D-10 — Epic 85.** Aucune dépendance.
- **D-11 — Epic 87.** Les acomptes TDFN (une moitié au 30 août, conception § 6.3) se paient contre le compte de
  décompte par `vat_liability` (tva4b-4) ; aucune interaction avec la contrepartie. La TDFN en contre-prestations
  reçues n'a pas d'instantané avant l'Epic 87 (C-0-11).

## Choix autonomes et questions produit

- **C-7-1 — Mémoire du compte de contrepartie dérivée des écritures passées**, sans colonne : la plus récente écriture
  de décompte TDFN ou forfaitaire encore passée de la société donne le compte proposé. Motif : C-0-2 (une seule
  migration dans l'epic) ; la donnée existe déjà dans les écritures. Alternatives : colonne
  `company_invoice_settings.vat_settlement_counter_account_id` (migration ; écartée) ; réglage par année
  (`vat_years`, migration). Réversible : oui, une colonne pourra remplacer la lecture sans changer le contrat.
- **C-7-2 — L'arrondi aux 5 centimes va dans la contrepartie** en TDFN et au forfait, sans ligne d'arrondi : la
  contrepartie porte l'impôt effectivement dû (le chiffre 500/510 arrondi), ce que l'utilisateur supporte. Alternative :
  ligne séparée sur le compte d'arrondi, comme en effective (C-0-7 de tva4b) — écartée : en effective l'écart sépare
  deux soldes de comptes de TVA du montant dû, en TDFN il n'y a pas de solde à solder. Réversible : oui (calcul pur).
- **C-7-3 — La contrepartie est la ligne qui équilibre** l'écriture, aussi pour le delta : aucun calcul par compte de
  contrepartie, ce qui permet de changer de compte d'une version à l'autre sans écrire sur l'ancien. Alternative :
  delta par compte (écrirait une extourne sur l'ancien compte, contraire au choix de l'utilisateur).
- **C-7-4 — La garde « écriture de décompte non codable »** (`409 VAT_SETTLEMENT_ENTRY_NOT_CODABLE`) est générique et
  appartient d'abord à tva4b-1 ; 86-7 la pose seulement si elle n'y est pas. Motif : le risque existe aussi en
  effective ; sans elle, la réouverture d'une période permettrait de coder la contrepartie et de compter l'impôt deux
  fois.
- **C-7-5 — Un seul code de refus `VAT_SETTLEMENT_COUNTER_ACCOUNT_INVALID` avec `details.reason`** (liste close de six
  raisons), sur le patron `PROVIDER_FEE_ACCOUNT_INVALID`. Alternative : six codes (plus de clés, aucun gain).
- **C-7-6 — Le refus `VAT_SETTLEMENT_METHOD_NOT_SERVED` se lève pour les deux méthodes** dans cette story (86-6
  précède 86-7 dans l'ordre de développement) ; le code reste documenté « plus rendu ».
- **C-7-7 — Aucune action d'audit neuve** : `vat_return.settled` enrichi de `method` et `counterAccountId`.
- **C-7-8 — L'écran filtre la liste des comptes** passée à `AccountAutocomplete` (Revenue et Expense) plutôt que
  d'étendre `requiredAccountType` à plusieurs types : aucun changement du composant partagé.
- **Q-7-1 — Proposer un compte au premier décompte ?** *Réponse retenue* : non ; le champ est vide et obligatoire.
  Motif : un compte proposé sans fondement (le compte de produit par défaut, par exemple) serait confirmé par
  inattention et fausserait un compte de résultat (principe « un appariement propose, il ne crée jamais » : Kesh ne
  propose que sur un fondement). Dès le deuxième décompte, le compte précédent est proposé.
- **Q-7-2 — Quels types de comptes ?** *Réponse retenue* : `Revenue` et `Expense` seulement, refus sinon
  (`wrong_type`). Motif : la conception dit « un compte de produit ou de charge » ; porter l'impôt TDFN contre un actif
  ou un passif fausserait le résultat. C'est un refus de certitude au sens de la conception (le contraire de ce
  qu'elle prescrit).
- **Q-7-3 — Avoir (510) en TDFN** : *réponse retenue* — même écriture inversée (crédit de la contrepartie, débit du
  compte de décompte : créance envers l'AFC).
- **Q-7-4 — Plusieurs activités** : *réponse retenue* — une seule ligne de contrepartie pour toute la période (la
  conception dit « un compte choisi »). Une ventilation par activité est possible plus tard sans migration ; issue à
  ouvrir si le besoin se présente (« on trace toujours »), non ouverte par cette fiche.

## Notes de version (à assembler à la release)

- **Ajouté** — Le geste *Comptabiliser* d'un décompte déposé en **TDFN** ou au **taux forfaitaire** propose l'écriture
  de la période : l'impôt du formulaire (chiffre 500 ou 510) passe au compte de décompte de la TVA, contre un compte de
  produit ou de charge que vous choisissez ; Kesh propose le compte de votre dernier décompte. Pour un rectificatif ou
  une concordance annuelle, seul l'écart se comptabilise. L'écriture ne porte aucun code TVA et ne compte dans aucun
  formulaire.
- **Contrat de l'API** — `GET /api/v1/vat-returns/{id}/settlement` et `POST …/settlement` servent ces méthodes
  (`200`/succès au lieu de `409 VAT_SETTLEMENT_METHOD_NOT_SERVED`, qui n'est plus rendu) ; champ `counterAccountId` au
  corps, `counterAccount` à la réponse ; refus neuf `400 VAT_SETTLEMENT_COUNTER_ACCOUNT_INVALID` (raison dans
  `details.reason`) ; `409 VAT_SETTLEMENT_ENTRY_NOT_CODABLE` si posé par cette story.
- ⚠️ **Limite** — une seule ligne de contrepartie par décompte, toutes activités confondues ; l'écart d'arrondi aux
  5 centimes y est compris.

## Reprises transmises par l'Epic 86

*Écrites par la story de solde 86-9 le 2026-12-24 (son AC-17), depuis les reprises croisées et le registre de l'epic. Un
point par ligne, avec son origine. Les renvois « 86-1 », « 86-4 », « 86-5a » du reste de la fiche ne sont pas réécrits :
l'encadré de sortie donne la correspondance. À recontrôler au code à la validation.*

- ⚠️ **L'epic « Comptabiliser et payer » est entré dans la branche avec la v0.29.0 sans la TDFN** :
  `crates/kesh-core/src/accounting/vat_settlement.rs` refuse `NetTaxRate | FlatRate` (`VAT_SETTLEMENT_METHOD_NOT_SERVED`)
  et sa documentation dit que « l'Epic 86 le lève », ce qui n'est pas le cas : la levée est l'objet de cette fiche, qui
  n'a plus d'epic receveur ouvert. À décider avec le mainteneur (constat de 86-9, 2026-12-24).
- `vat_return_lines.amount` vaut 0 sur les lignes d'activité (86-5a, P1).
- L'instantané TDFN est celui de 86-5a1 ; il porte aussi, depuis 86-9, la raison d'une ligne non comptée et la
  confirmation du déposant (`linesNotCounted`) : une telle ligne n'entre pas dans l'écriture de décompte.
- La garde « écriture de décompte non codable » revient d'abord à l'écriture de décompte de l'epic « Comptabiliser et
  payer » (C-0-12).
- Aucune passe de validation faite. Issue de rattachement : #397, à relire (elle peut s'être fermée avec cet epic).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List

## Change Log

- 2026-12-10 — Fiche créée (bmad-create-story, mode non interactif), statut `drafted`. Validation à lancer.
- 2026-12-17 — **Alignement sur la décision Q-3-1** (décision du décideur TVA, registre, entrée datée du 2026-12-17 ; 86-3
  telle qu'intégrée, `8629d0cb8`, AC-9). D-8 : la base des parts comprend aussi les codes de vente au chiffre 220 ; la
  contrepartie non codée reste hors (T-16 inchangé). Valeurs grepées : « 10 % », « au-delà », « second taux », « deux
  taux », « 50 % », « sharePct », « total », « à confirmer », « vous avez le droit » — aucun site touchant les parts
  (restent « au-delà » au sens courant, « à confirmer » d'un nom de fonction). Statut `moved` gardé.
- 2026-12-17 — **Décision du décideur TVA sur les périodes déposées** (registre, entrée du 2026-12-17). AC-9 : le taux
  net « figé par 86-5a (`409 VAT_NET_RATE_FROZEN`) » devient « modifiable, averti par 86-5a2 » ; la garantie de l'AC
  (l'écriture se tire de l'instantané du décompte déposé) n'en dépendait pas et reste. Les gels de tva4b-1 et de
  l'Epic 84 cités par l'AC-9 sont des refus existants traversés (les seconds deviendront des avertissements à l'epic de
  suite des périodes déposées). (fiche `moved`, statut gardé : elle a quitté l'epic, C-0-16 à C-0-18 ; l'epic qui la reprendra relira ce point).
