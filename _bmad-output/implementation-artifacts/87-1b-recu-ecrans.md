# Story 87-1b : Reçu, les écrans

Status: done

*Epic 87 « Contre-prestations reçues, périodes et acomptes » (TVA-7 de la conception de la TVA opposable). Fiche écrite le
2026-12-10 en mode non interactif, à partir de `epic/tva-7-recu` (tête `061a2389e`). Les attentes envers les fiches sœurs
(87-1a, 87-3b) et envers les Epics 83, 84, 85, 86 et TVA-4b sont à la section « Dépendances » et se recontrôlent à
l'étape 0 (T0). Story déjà découpée au kickoff : elle ne se découpe pas davantage (frontend seul). Les choix sont sous « Choix autonomes et questions produit » (C-1b-k, Q-1b-k), à reporter au registre
par l'orchestrateur. Réalignée à l'étape 0 du développement (2026-12-17) sur le code des Epics 104 et 85 repris dans la
branche (tête `ca6d3c0db`) : lignes citées à cette tête (Change Log).*

## Story

En tant qu'**assujetti qui règle sa TVA selon les contre-prestations reçues**,
je veux **voir, aux réglages de TVA, sur quels comptes différés Kesh écrira (et être averti avant la première validation
s'il en manque ou s'il y en a plusieurs), et lire sur chaque facture, avoir ou facture fournisseur d'une année en reçu que
la TVA est due (ou l'impôt préalable déduit) au paiement, avec le refus de validation qui dit quoi faire**,
afin de **ne découvrir ni un compte absent ni une écriture « différée » inattendue au moment de valider, et de comprendre
d'un coup d'œil pourquoi le décompte ne compte pas encore cette pièce**.

- Epic **87**, partie écran de la story **7.1** de la conception (§ 1.5, § 12 TVA-7). Serveur : fiche sœur
  `87-1a-recu-validation-differee-serveur.md` (nom attendu ; à relire à l'étape 0).
- **Issues** : commits `refs` seulement ; aucune issue fermée par cette story.
- **Aucune migration, aucune route neuve, aucune action d'audit, aucun Rust** (lecture seule) : 87-1a exposera
  `deferredAccounts` sur `GET /api/v1/vat-settings` (87-1a, AC-11, développée avant cette story) ; cette story le lit.
- Modules touchés : `frontend/src/lib/features/vat-settings/` (écran des réglages : formulaire d'année passé en panneau
  de la page, AC-3 bis ; composants neufs), les pages de facture, d'avoir et de facture fournisseur et leurs
  formulaires (un import et une balise chacun), catalogues i18n, manuel FR, E2E. **Quatre zones** (réglages, factures
  client et avoirs, factures fournisseur, manuel) : sous la borne de cinq modules ; aucune dérogation.

## Contexte

- **L'écran des réglages existe (Epic 81, 81-3)** : `frontend/src/lib/features/vat-settings/VatSettingsScreen.svelte`
  (664 lignes), monté par `routes/(app)/settings/vat/+page.svelte` ; il liste les années (`:448-486`), ouvre un dialogue
  d'année où le mode se choisit (`yConsideration`, `:98`, `:577-584`), montre la date d'autorisation seulement en reçu
  (`showsAuthorization`, `:587`) et rend les avertissements de la **simulation** (`dryRun`, `:243-247`, groupés par
  nature, `:619-625`). `GET /api/v1/vat-settings` (tous rôles) rend `registrations`, `years[]`, `rules`
  (`crates/kesh-api/src/routes/vat_settings.rs:141-145`) ; `GET /api/v1/vat-settings/status?date=` rend le statut à une
  date, réglage de l'année compris (`:150-157`) — client `getVatStatus` (`vat-settings.api.ts:34`).
- **L'avertissement « reçu sans date d'autorisation » existe déjà** : `RECEIVED_NOT_AUTHORIZED`
  (`crates/kesh-core/src/accounting/vat_settings.rs:1083`, libellé `vat-settings-warning-received-not-authorized`,
  `vat-settings-labels.ts:40`, catalogue fr-CH `messages.ftl:5412`). **Il n'est pas refait** (AC-4 : test de non-régression
  seulement). L'avertissement `TRANSITION_ENTRIES_NOT_PROPOSED` (`vat_settings.rs:692`) relève de 87-3a et 87-3b.
- **Les rôles différés existent (Epic 81)** : `VatPayableDeferred`, `VatRecoverableDeferred`, non singletons
  (`crates/kesh-db/src/entities/account.rs:111-118`, `:137`, `:204-205`). Un compte ne porte pas de juridiction (seul le
  code TVA en porte une, `vat_code.rs:47`) : « de juridiction suisse » de C-0-3 est traduit par 87-1a (AC-3) en
  **compte de la société, du rôle, actif, imputable et en CHF** (`currency IS NULL`) ; les rôles étrangers sont
  `ForeignVat*`, rôles distincts. Le choix du compte est **celui du serveur** (87-1a, règle C-0-3) ; l'écran n'en
  recopie pas la règle (DRY), mais ses textes nomment les **quatre critères** pour que le remède soit juste (un compte du
  rôle tenu en EUR n'est pas candidat).
- **Le symétrique de la lecture d'un statut à la date d'une pièce existe** : `getVatStatus(date)` est employé par le
  formulaire d'écriture (`lib/features/journal-entries/vat-entry.svelte.ts:60`, séquence par date, réponse périmée
  ignorée) et par la fiche d'écriture (`routes/(app)/journal-entries/[id]/+page.svelte:454`). La mention des pièces le
  réemploie (une lecture par date, séquence de requête) au lieu d'ajouter une route.
- **Ce que l'Epic 85 a livré pour une année en reçu** : jusqu'à 87-1a, une pièce d'une année en reçu s'écrit sans code et
  la réponse porte `VAT_DOCUMENT_NOT_CODED` avec `details.reason = "received"` (85-4a AC-9 ; 85-7a AC-10) ;
  l'écran le montre par **une** table `NOT_CODED_REASON_LABELS` (`features/invoices/invoice-warnings.ts:98`, clé
  `invoices-not-coded-received` `:101`, une phrase par raison), comptée par la garde de cardinalité de
  `i18n-keys.test.ts` (`:1906-1924`). Après 87-1a, une pièce d'une année en reçu **en méthode effective** est codée et
  n'émet plus cette raison ; mais la variante **reste** (décision de l'epic du 2026-12-17 : l'Epic 87 s'aligne sur
  86-4a, qui la pose pour la TDFN et le forfait **en reçu**, `Received { au_taux_net }`, 87-1a AC-8). Cette story
  **garde** donc la clé et **reformule** son texte (AC-7) ; le commentaire de `invoice-warnings.ts:11` et celui de
  `i18n-keys.test.ts:1906` (« 87-1b en retire `received` ») sont réécrits.
- **L'Epic 85 lit déjà le statut à la date de la pièce, partout où la mention se monte sauf l'avoir** : `VatEntry` est
  instancié par le formulaire de facture (`InvoiceForm.svelte:712`, `statusNow` `:777-779`, chargement gardé par
  `estDateStockable` `:783-788`), la fiche de facture (`invoices/[id]/+page.svelte:202`, `:209`), le formulaire de
  facture fournisseur (85-7b : `SupplierInvoiceForm.svelte:379`, `statusNow` `:396`, garde `estDateStockable`
  `:407-417`) et la fiche de facture fournisseur (`supplier-invoices/[id]/+page.svelte:124`, `:128`). La mention
  **réemploie cette lecture** sur ces quatre sites (AC-5, prop `status`), au lieu d'en lancer une seconde ; seuls la
  fiche d'avoir et le dialogue de création d'un avoir lisent par date.
- **Le PDF émis ne porte pas la mention** (AC-5) : le mode de décompte est un choix de comptabilité interne, que la
  facture n'a pas à dire — l'art. 26 LTVA fixe les mentions de la facture (`droit-tva.md` § 1.2 : seules ces mentions sont
  « dues », avec le taux légal) et l'art. 39 LTVA (`droit-tva.md` § 2) règle le décompte, pas la pièce ; la conception
  (§ 1.5, § 1.6) n'en demande aucune sur le document. Le PDF est en outre **figé** à l'émission (Epic 85-6) : y inscrire
  un mode qui peut changer d'année en année l'ancrerait à tort. La mention vit donc à l'écran seulement.
- **Le décompte en reçu est aujourd'hui refusé par le formulaire** : `MotifFormulaireIndisponible::ConsiderationNotServed`
  (`crates/kesh-core/src/accounting/vat_form.rs:337`, `:407`) ; le texte affiché dit « pas encore pris en charge »
  (`errors.rs:2774`). Sa levée est à **87-3a** pour la méthode effective (registre C-0-10, même epic, même release ; la
  TDFN en reçu garde ce refus : décision de l'epic du 2026-12-17, petit epic des transitions de méthode après les
  Epics 86 et 87). La mention de cette story dit donc un **fait de droit** (quand la TVA naît, quand l'impôt préalable
  se déduit), jamais ce que le décompte compte ou comptera : elle reste vraie pendant le développement de l'epic et pour
  une année en TDFN et en reçu, que le décompte ne sert pas (voir D-6).

## Critères d'acceptation

### A. Les comptes différés, aux réglages

1. **AC-1 — Le bloc « Comptes différés ».** Un composant neuf `VatDeferredAccounts.svelte`
   (`data-testid="vat-deferred-accounts"`), dans `lib/features/vat-settings/`, monté dans `VatSettingsScreen.svelte` **par
   un import et une balise**, sous le tableau des années, **seulement si au moins une année réglée est en reçu**
   (`years.some(y => y.consideration === 'received')`). Il montre, pour chacun des deux rôles, le libellé du rôle par
   `accountRoleKey` (`accounts.types.ts:55` ; clés existantes `account-role-vat-payable-deferred` et
   `account-role-vat-recoverable-deferred`, `crates/kesh-i18n/locales/fr-CH/messages.ftl:5501-5502` — réemployées, aucune
   clé de libellé de rôle neuve) et l'état du compte retenu (AC-2). Il lit `deferredAccounts` de la réponse de
   `GET /api/v1/vat-settings` ; **aucune règle de choix n'est recopiée à l'écran** (ni filtre sur `role`, `active`,
   `postable`, `currency`) : l'état (`ok`, `missing`, `ambiguous`) est celui du serveur. Champ **absent** de la réponse
   (serveur sans 87-1a, pendant le développement) → bloc non rendu, sans erreur (test).
2. **AC-1 bis — La lecture de 87-1a (AC-11 de 87-1a) et la résolution des numéros.** Forme de 87-1a :
   `deferredAccounts: { payable: { status: 'ok'|'missing'|'ambiguous', accountIds: number[] }, recoverable: { … } }`,
   pour la société de l'utilisateur, **quel que soit le réglage des années** (c'est à cet écran de décider quand
   l'afficher). La réponse ne porte que des **identifiants** : les numéros et noms se résolvent par la liste des comptes
   existante (`fetchAccounts(true)`, `lib/features/accounts/accounts.api.ts:16`, archivés compris), lue **seulement** si
   un état est `ok` ou `ambiguous` ; un identifiant introuvable ou une lecture en échec → la ligne s'affiche sans numéro
   (« compte n° ? ») sans planter (même parti que 83-3b, AC-5). Le type `DeferredAccountsState` s'ajoute à
   `vat-settings.types.ts`. T0 relit le champ au code de 87-1a ; tout écart de nom ou de forme se dit au Change Log.
3. **AC-2 — Trois états par rôle, dits en texte (jamais par la couleur seule).**
   - **un seul compte** (`status === 'ok'`) : « TVA due sur créances ouvertes : *n° nom* » ; le numéro est un lien
     `AccountLink` (`lib/features/reports/AccountLink.svelte` : grand livre du compte, période résolue par
     `at={{ today: true }}` (`link-period.ts:23`, jour de Zurich), même patron que les liens de compte de 83-3b) ;
   - **aucun** (`status === 'missing'`) : avertissement (`role="status"`, pas `alert` : rien ne bloque) « Aucun compte
     actif, imputable et en CHF ne porte le rôle … : la validation d'une pièce de l'année qui porte de la TVA sera refusée
     (`VAT_DEFERRED_ACCOUNT_MISSING`). Posez ce rôle sur un compte actif, imputable et tenu en CHF du plan comptable. »
     avec le lien vers le plan comptable (`/accounts`) ; **écart (revue de code P1, M1)** : le code n'est pas dans la
     phrase affichée (charte ME6 : aucun code technique dans un message), il est porté par `data-code` de
     l'avertissement ;
   - **plusieurs** (`status === 'ambiguous'`) : avertissement « Plusieurs comptes actifs, imputables et en CHF portent le
     rôle … (liste : *n° nom*, …) : Kesh ne sait pas lequel utiliser, la validation sera refusée
     (`VAT_DEFERRED_ACCOUNT_AMBIGUOUS`). Gardez ce rôle sur un seul d'entre eux. » avec la liste (`accountIds` résolus,
     liens) et le lien vers le plan comptable ; même écart : code en `data-code`, non dans la phrase.
   Les deux rôles se jugent **indépendamment** — une facture client et un avoir demandent le compte de TVA due ; une
   facture fournisseur demande celui de l'impôt préalable, **et les deux** pour une ligne d'un code d'acquisition
   (art. 45 LTVA : dette sur `VatPayableDeferred`, déduction sur `VatRecoverableDeferred`, 87-1a AC-6) ; une pièce
   sans ligne de TVA (exonérée, exclue, hors champ, exportation) n'en demande aucun (87-1a AC-5) — : un état
   d'avertissement n'éteint pas l'autre, et le texte ne dit pas quelles pièces exigent quel rôle au-delà de « une pièce
   qui porte de la TVA » (le détail est au manuel, AC-11). Aucun refus d'enregistrer le réglage d'année : **signaler,
   jamais bloquer** (le refus vient de la validation, certitude).
4. **AC-3 — Avant l'enregistrement, dans le formulaire d'année.** Quand `yConsideration === 'received'` dans le
   formulaire d'année (sélecteur de mode, `VatSettingsScreen.svelte:576-585`), le même composant s'affiche **sous le
   sélecteur de mode** en variante compacte (`compact`), pour que l'Administrateur voie l'état **avant** d'enregistrer la
   première année en reçu (où le bloc de l'AC-1 n'existe pas encore). Un seul composant, deux emplacements (DRY). La
   variante compacte n'affiche que les états avertissants (un compte retenu sans histoire n'ajoute pas de bruit au
   formulaire) et la ligne « un compte par rôle suffit ». **Dans le panneau, aucun lien ne fait perdre la saisie** :
   les liens de la variante compacte (`/accounts` et `AccountLink`) s'ouvrent dans un **nouvel onglet** (`target="_blank"
   rel="noopener"` ; `AccountLink` porte déjà la propriété `newTab`, Story 74-4a, motif « ne jamais faire perdre ce qui
   est tapé »), sans quoi un clic effacerait les huit champs du formulaire d'année ; dans le bloc de l'AC-1 (hors
   formulaire), les liens restent ordinaires (test des deux variantes).
5. **AC-3 bis — Le formulaire d'année passe dans un panneau de la page** (règle d'interface du mainteneur du
   2026-12-10, registre C-0-16). Il compte huit champs (année, méthode, périodicité, mode, date d'autorisation,
   référence, deux cases : `VatSettingsScreen.svelte:536-608`) et s'ouvre aujourd'hui dans le `Dialog` commun de l'écran
   (`:501-664`) ; cette story le modifie (AC-3), elle le met donc en conformité : création et modification d'une année
   s'ouvrent dans un **panneau de la page** (`data-testid="vat-settings-year-panel"`), **au-dessus** de la section des
   années, le tableau restant visible dessous (charte TE5 ; écart à « sous le tableau », revue de code P1, L2), avec
   ses deux étapes inchangées (saisie, puis avertissements de la simulation et motif — même `appel`, même `dryRun`,
   même `enregistrer`). **Restent des dialogues** : l'inscription (trois champs, `:513-529`) et les deux confirmations
   de suppression (simples confirmations). Aucun comportement ne change : mêmes `data-testid` des champs
   (`vat-settings-year-*`, `vat-settings-warnings`, `vat-settings-reason`, `vat-settings-submit`, `vat-settings-cancel`,
   `vat-settings-error`), mêmes requêtes. ⚠️ **Deux assertions deviendraient muettes** (relevé du 2026-12-10,
   `grep -rn "vat-settings-dialog" frontend/src frontend/tests` : `VatSettingsScreen.svelte:506` (507 au relevé d'origine), `tests/e2e/vat-settings.spec.ts:112`
   et `:130` ; `VatSettingsScreen.test.ts` ne le lit pas, il passe par les `data-testid` des champs) : après
   l'enregistrement d'une année, `expect(getByTestId('vat-settings-dialog')).toHaveCount(0)` resterait **vert par
   construction** une fois le formulaire sorti du dialogue. Ces deux lignes de l'E2E sont **réécrites** sur
   `vat-settings-year-panel` (`toHaveCount(0)`), et l'E2E ajoute, avant l'enregistrement, `toBeVisible()` du panneau
   (sonde positive : sans elle le `toHaveCount(0)` ne prouve rien). Le reste de `VatSettingsScreen.test.ts` et de
   l'E2E suit le changement de conteneur sans autre édition. Un seul panneau ouvert à la fois ; *Annuler* le ferme
   sans écrire. 87-3b (D-2) monte sa transition par rapport à ce panneau,
   non plus au dialogue.
5. **AC-4 — La date d'autorisation de l'AFC : rien de neuf.** L'avertissement `RECEIVED_NOT_AUTHORIZED` reste celui de la
   simulation (inchangé) ; cette story n'ajoute ni second avertissement ni badge au tableau. **Test de non-régression** :
   une simulation en reçu sans date rend toujours la ligne `data-code="RECEIVED_NOT_AUTHORIZED"` ; avec une date, aucune.
   ⚠️ **Ce cas n'est couvert par aucun test d'écran** (relevé du 2026-12-10 : `grep -rn "RECEIVED_NOT_AUTHORIZED"
   frontend/src frontend/tests` ne rend que `vat-settings-labels.ts:40` et la liste de `i18n-keys.test.ts:1948` ; il est
   couvert côté serveur, `vat_settings_tests.rs:840`, `vat_settings_e2e.rs:903`) : cette story **écrit** le test Vitest
   dans `VatSettingsScreen.test.ts`, panneau d'année compris (AC-3 bis), simulation simulée rendant l'avertissement,
   puis sans. Écrit au Change Log : « avertissement de l'Epic 81 inchangé ; test d'écran ajouté ».
6. **AC-4 bis — Lecture seule et rôles.** Le bloc se montre à tout rôle qui voit l'écran (la page est réservée à
   l'Administrateur ; `GET /vat-settings` l'est à tous). Les liens vers le plan comptable pour un rôle sans droit de
   modification de compte restent des liens (la page des comptes s'ouvre en lecture) : aucun geste d'écriture dans
   cette story.

### B. La mention sur les pièces

7. **AC-5 — Le composant de mention.** `VatReceivedNotice.svelte` (`data-testid="vat-received-notice"`), dans
   `lib/features/vat-settings/` (clés `vat-settings-received-notice-*`, règle de propriété de la lint i18n), props
   `piece: 'sale' | 'credit_note' | 'purchase'`, et **soit** `status: VatStatusResponse | null` (statut déjà lu par la
   page à la date de la pièce), **soit** `date: string | null` (date de la pièce, `AAAA-MM-JJ`).
   - **Statut fourni** (sites où l'Epic 85 lit déjà `getVatStatus(date)` par `VatEntry` : formulaire et fiche de
     facture, 85-4b AC-3 ; formulaire et fiche de facture fournisseur, 85-7b) : le composant **ne lance aucune
     requête** et lit ce statut (DRY ; une seule lecture par date sur la page). Sur les deux formulaires, la page passe
     **`statusNow`** (`InvoiceForm.svelte:777-779`, `SupplierInvoiceForm.svelte:396`), qui ne vaut que pour la date
     courante du champ et suit la garde `estDateStockable` de 85-4b (`InvoiceForm.svelte:783-788`,
     `SupplierInvoiceForm.svelte:407-417`) : une date vide ou impossible à stocker donne `null`, donc aucune mention ; le
     composant ne lit jamais `VatEntry.status` brut (statut d'une date précédente). Sur les deux fiches, le statut lu par
     leur `VatEntry` à la date de la pièce, **retenu seulement si `statusState === 'ok'` et `status.date` égale la date
     de la pièce** (même garde que `statusNow`, fonction `statutRetenu` ; étape 0, L-1).
   - **Les deux props sont exclusives** (étape 0, L-5) : `status` fourni (même `null`) prime, `date` est alors ignorée
     et aucune requête ne part ; `status` omis, la date est lue.
   - **Avoir (décision C-0-21, 2026-12-18)** : l'avoir d'une vente écrite en reçu la suit (compte différé de la vente,
     quelle que soit la date de l'avoir) ; le composant reçoit aussi le statut (`saleStatus`) ou la date (`saleDate`)
     de la vente créditée, et la mention s'affiche si l'une ou l'autre date est en reçu.
   - **Date fournie** (autres sites) : il lit `getVatStatus(date)` **une fois par date** (séquence de requête : une
     réponse tardive d'une date abandonnée est ignorée ; patron de `VatEntry.loadStatus`, `vat-entry.svelte.ts:55-72`,
     **réemployé**, non recopié : si sa forme est trop liée au formulaire d'écriture, T0 en tire une petite fonction
     commune et le dit).
   Prédicat d'affichage, fonction pure exportée et testée (`afficheMentionRecu(status)`) : **seulement si**
   `status.subject === true` **et** `status.setting?.consideration === 'received'`. Texte — un **fait de droit**, jamais
   une promesse sur ce que le décompte compte (voir D-6) :
   - `sale` (facture) : « Contre-prestations reçues : TVA due au paiement » ; aide « La TVA de cette facture, s'il y en a,
     est due quand elle est encaissée, non à sa date (art. 39 al. 2 LTVA). » ;
   - `credit_note` (avoir) : même titre ; aide « En contre-prestations reçues, la TVA de cet avoir, s'il y en a, se compte
     quand elle est encaissée ou remboursée, non à la date de cet avoir (art. 39 al. 2 LTVA). » ;
     *(Annoté le 2026-12-26, 87-7b2 : l'aide dit désormais « Cet avoir corrige à sa date la TVA déjà déclarée de la facture, s'il y en a ; la TVA encore
     en attente n'est plus due. »)*
   - `purchase` (facture fournisseur) : « Contre-prestations reçues : impôt préalable déduit au paiement » ; aide
     « L'impôt préalable de cette facture, s'il y en a, se déduit quand elle est payée, non à sa date (art. 40 al. 1
     LTVA). La TVA d'importation se déduit dans la période de la décision de taxation. » (seconde phrase : décision
     C-0-23) — **en méthode effective seulement** : en TDFN et au forfait, aucun impôt préalable ne se déduit (étape 0,
     L-2 ; le prédicat reçoit la pièce).
   **Le texte affiché ne cite aucun document interne** (ni « conception », ni numéro de paragraphe, ni d'epic : même
   règle que 85-4b AC-8) ; l'art. 40 LTVA, absent de `droit-tva.md`, est cité d'après la conception (§ 1.5, qui le
   marque « non relu ») : à relire à l'étape 0 (T0) avant de figer la clé (C-1b-12). La mention dit le droit de
   **l'année telle qu'elle est réglée à la date de la pièce**, non la manière dont l'écriture d'une pièce déjà validée
   a été écrite (voir Pièges).
   Aucun affichage (ni erreur ni vide) pour : date nulle ou invalide, société non assujettie à la date
   (`subject === false`), année en convenu, **échec de la lecture** (la mention est une aide : rien à signaler, rien qui
   bloque la pièce — test). Aucune couleur seule : texte et icône à `aria-hidden`. La mention vaut pour le mode, quelle
   que soit la méthode (D-7) : elle s'affiche aussi pour une année en TDFN et en reçu, où elle reste vraie.
8. **AC-6 — Les sites de montage : inventaire fermé.** Chaque site monte `<VatReceivedNotice piece=… status={…} />` ou
   `<VatReceivedNotice piece=… date={…} />` par **un import et une balise**, près de la date de la pièce :
   | # | Site | Date lue | Résolution |
   |---|---|---|---|
   | 1 | `routes/(app)/invoices/[id]/+page.svelte` (fiche d'une facture, brouillon et validée), `piece="sale"` | statut du `VatEntry` de la page (`:202`, chargé `:209`) à la date de la facture (85-4b AC-3) | monté, `status` |
   | 2 | `lib/components/invoices/InvoiceForm.svelte` (création `invoices/new` et modification `invoices/[id]/edit`, champ `invoice-date`, `:1360-1361`), `piece="sale"` | `statusNow` du formulaire (`:777-779`, garde `estDateStockable` `:783-788`) | monté, `status`, suit chaque changement de date |
   | 3 | `routes/(app)/credit-notes/[id]/+page.svelte` (fiche d'un avoir, date `credit-note-date`, `:188`), `piece="credit_note"` | date de l'avoir (mode de l'avoir lu à sa date, 87-1a AC-7) | monté, `date` |
   | 4 | dialogue de confirmation de création d'un avoir de `invoices/[id]/+page.svelte` (`confirmCreateCreditNote`, `:162-191`, avoir daté du jour), `piece="credit_note"` | `todayLocal()` | monté dans le dialogue, `date` |
   | 5 | `routes/(app)/supplier-invoices/[id]/+page.svelte` (fiche), `piece="purchase"` | statut du `VatEntry` de la page (`:124`, chargé `:128`, 85-7b) à la date de la facture fournisseur | monté, `status` |
   | 6 | `lib/features/supplier-invoices/SupplierInvoiceForm.svelte` (création `supplier-invoices/new`, modification `supplier-invoices/[id]/edit`, **complétion d'une pièce importée** `supplier-invoices/new?document=<id>` — même composant, `supplier-invoices/import/+page.svelte:17-19`), `piece="purchase"` | `statusNow` du formulaire (`:396`, garde `estDateStockable` `:407-417` ; champ `supplier-invoice-date`, `:1349`) | monté, `status` (85-7b lit le statut à la date : relevé de l'étape 0 du 2026-12-17) |
   | 7 | liste des factures et des factures fournisseur | — | **angle mort assumé** : une mention par ligne alourdit la liste et coûterait une lecture par pièce ; la fiche de la pièce la porte |
   | 8 | rapports, grand livre, journal | — | angle mort assumé : l'écriture n'est pas une pièce ; l'écran d'écriture montre déjà ses rôles différés (Epic 81) |
   | 9 | PDF émis, QR-facture, relances | — | **hors périmètre, voulu** (voir Contexte) |
   Relevé du 2026-12-10 : `InvoiceForm` n'est importé que par `invoices/new` et `invoices/[id]/edit`,
   `SupplierInvoiceForm` que par `supplier-invoices/new` et `supplier-invoices/[id]/edit`. T0 relit le dépôt après la
   reprise de l'Epic 85 (`grep -rn "invoice-date\|credit-note-date\|supplier-invoice-date\|import InvoiceForm\|import
   SupplierInvoiceForm"` sur les pages et composants) et ajoute au tableau tout site de date de pièce oublié ; un site
   ajouté au code après cette fiche doit être résolu ou écrit en angle mort.
9. **AC-7 — Le texte de `VAT_DOCUMENT_NOT_CODED` pour `received` : gardé, reformulé.** Une fois 87-1a livrée, la
   validation d'une pièce d'une année en reçu **en méthode effective** n'émet plus cette raison (elle est codée et
   différée). La variante **reste** (décision de l'epic du 2026-12-17 : l'Epic 87 s'aligne sur 86-4a, qui la rend pour
   la TDFN et le taux forfaitaire **en reçu**, `Received { au_taux_net }` ; 87-1a AC-8) : l'entrée `received` de
   `NOT_CODED_REASON_LABELS` (`features/invoices/invoice-warnings.ts:101`) et la clé `invoices-not-coded-received` des
   quatre catalogues sont **gardées**, leur texte **reformulé** pour le seul cas qui la rend encore — fr-CH : « Cette
   année est décomptée au taux de la dette fiscale nette ou au taux forfaitaire selon les contre-prestations reçues, que
   ce décompte ne compte pas encore : la facture s'écrit sans code TVA. » (de-CH, it-CH, en-CH de même ; repli
   français de la table identique) ; le commentaire de `invoice-warnings.ts:11` et celui de `i18n-keys.test.ts:1906`
   (« 87-1b en retire `received` ») deviennent « 87-1b reformule `received` (TDFN et forfait en reçu) » ; la garde de
   cardinalité (`i18n-keys.test.ts:2112`) et `sitesTotal` ne bougent pas pour cette entrée. La même table sert la
   facture, l'avoir et le solde (85-5) et la facture fournisseur (85-7b) : un seul texte. Le frontend est servi par le
   même binaire que l'API : il n'y a pas de « serveur plus ancien » ; le repli exigé est celui de 85-4b — une raison
   inconnue d'un code connu s'affiche par son jeton brut, sans planter (test existant de 85-4b relu à T0, écrit s'il
   manque). Rien d'autre ne change au composant d'avertissement de l'Epic 85.
10. **AC-8 — Les refus de validation.** `400 VAT_DEFERRED_ACCOUNT_MISSING` et `400 VAT_DEFERRED_ACCOUNT_AMBIGUOUS`
    (87-1a, C-0-3), rendus à la **validation** d'une facture, d'un avoir ou d'une facture fournisseur, s'affichent par le
    message d'erreur commun (le serveur le localise et nomme le rôle : `error-vat-deferred-account-missing` /
    `-ambiguous`, clés de 87-1a, AC-12 ; `details.accountRole`, `details.accountIds` ; `err.message` comme aujourd'hui,
    `isApiError` de `lib/shared/utils/api-client.ts`) **suivi de deux liens** : le plan comptable (`/accounts`) et, pour
    l'Administrateur seul (`authState.currentUser?.role === 'Admin'`, même test que le repli de `CONFIGURATION_REQUIRED`,
    `invoices/[id]/+page.svelte:762` ; la page porte déjà `isAdmin`, `:136`), *Paramètres → TVA* (`/settings/vat`, où l'AC-1 montre la liste). Composant neuf
    `VatDeferredRefusalLinks.svelte` (prop `code: string | null`), monté **par une balise** sous le message de refus
    de chaque site. ⚠️ **Les pages ne gardent aujourd'hui que le message** (`validateError`, `creditNoteError` : des
    chaînes, relevé de l'étape 0 du 2026-12-17) : chaque site garde aussi, au même endroit et effacé en même temps que
    le message, le **code** de l'erreur (`isApiError(err) ? err.code : null`), qu'il passe au composant (prop `error:
    unknown` d'origine abandonnée : elle obligeait à garder l'objet d'erreur). Il ne s'affiche **que** pour ces deux
    codes (`code ∈ {…}`), jamais pour un
    autre refus. **Inventaire des sites de validation, fermé** (relevé du 2026-12-10 : `validateInvoice` n'est appelé
    que par `invoices/[id]/+page.svelte:708`, `createCreditNote` que par `:171`, `validateSupplierInvoice` que par
    `supplier-invoices/[id]/+page.svelte:628` (lignes relues à l'étape 0 du 2026-12-17) ; aucune validation en lot, aucune création validée côté écran — la
    complétion d'une pièce importée crée un brouillon, `supplier-invoices/new/+page.svelte:177`) :
    | # | Site | Où s'affiche le refus | Résolution |
    |---|---|---|---|
    | V1 | validation d'une facture (`confirmValidate`, `invoices/[id]/+page.svelte:703-817`) | dans le dialogue de validation (`validateError`, rendu `:2252-2257`) | monté dans le dialogue |
    | V2 | **création d'un avoir** (`POST /api/v1/credit-notes`, un avoir naît validé ; `confirmCreateCreditNote`, `:162-191`) | dans le dialogue de création de l'avoir (`creditNoteError`, posé `:189`) | monté dans le dialogue |
    | V3 | validation d'une facture fournisseur (`confirmValidate`, `supplier-invoices/[id]/+page.svelte:622-658`) | **85-7b a changé ce site** : un refus que `lireRefusDeValidation` lit (`validateRefusal`, `keepOpen`) reste **dans le dialogue** (`:645-648`) ; tout autre refus ferme le dialogue (`validateOpen = false`, `:650`) et pose `validateError = err.message` (`:653`), rendu **sous le bouton** (`:1147-1149`) | monté sous le message de `validateError` (les deux refus de 87-1a ne sont pas lus par `lireRefusDeValidation` : ils ferment le dialogue) ; si l'étape 0 du développement les trouve lus en `keepOpen`, monté aussi dans le dialogue |
    | V4 | fiche d'un avoir (`credit-notes/[id]/+page.svelte`) | — | sans objet : aucune validation (l'avoir naît validé, V2) |
    | V5 | routes de l'API externe et ventes externes qui valident par les mêmes dépôts | — | hors écran : `docs/api-external.md` (87-1a AC-15) |
    T0 refait ce relevé après la reprise des Epics 85 et TVA-4b ; un site neuf est monté ou écrit en angle mort. Les
    messages des dialogues de `invoices/[id]/+page.svelte` sont effacés à la fermeture par l'Epic 101 (101-4, cité par
    85-4b) : le composant suit le message qu'il accompagne. Test par site monté : un refus MISSING rend le message et
    les deux liens ; un autre refus, aucun lien.
11. **AC-9 — Aucun calcul, aucun `@html`.** L'écran ne calcule aucun montant ni aucun compte ; tout texte de serveur
    (libellé de compte, message) est rendu comme **texte** (jamais en HTML) : test avec un nom de compte `<b>x</b>`.

### C. i18n, manuel, captures, tests

12. **AC-10 — i18n quatre locales.** Clés neuves en fr-CH, de-CH, it-CH et en-CH
    (`crates/kesh-i18n/locales/*/messages.ftl`), bloc propre à la story, préfixe `vat-settings-` (lint de propriété :
    tous les composants neufs vivent dans `features/vat-settings/`) ; repli français à l'appel ; aucune clé en doublon.
    `sitesTotal` de `frontend/src/lib/shared/i18n-keys.test.ts` **recompté** depuis la garde après la fusion, jamais
    additionné de confiance (valeur à l'écriture de cette fiche : 5173 ; 5490 à la tête `ca6d3c0db`, `i18n-keys.test.ts:1738`). Test de cohérence des
    quatre catalogues (`npm run test:unit`).
13. **AC-11 — Manuel FR.** `docs/manual/fr/chapitres/utilisateur/rapports-comptables.tex` : après
    `\subsection{Paramètres TVA}` (`:495`), un `\subsubsection{Les contre-prestations reçues}\label{sec:recu-tva}` qui
    dit, en clair : ce que change le mode (la TVA naît au paiement, art. 39 al. 2 LTVA, l'impôt préalable se déduit au
    paiement ; l'écriture de validation passe par deux comptes « différés » ; le décompte compte la TVA au règlement —
    vrai à la release, le formulaire servant le reçu depuis 87-3a, C-0-10), les **deux comptes** à désigner par leur rôle
    (actif, imputable, en CHF, un seul par rôle ; la facture fournisseur d'un code d'acquisition demande les deux ; une
    pièce sans TVA aucun) et ce que Kesh dit s'il en manque ou s'il y en a plusieurs, la **mention** sur les pièces (trois
    variantes), le refus de validation et son remède (validation d'une facture, création d'un avoir, validation d'une
    facture fournisseur), l'autorisation de l'AFC (à demander ; Kesh avertit sans la date, ne bloque pas), et la
    **limite que 87-1a confie à cette story** (87-1a AC-7) : un avoir daté d'une année d'un autre mode que sa vente
    s'écrit dans son propre mode ; sans écriture de transition confirmée (87-3a), l'écart se voit à la concordance des
    comptes différés. Le texte décrit le formulaire d'année comme un **panneau de la page** (le sous-chapitre actuel, `:494-522`, ne parle d'aucune fenêtre d'année : rien à remplacer, rien à dire de « fenêtre » pour l'année). Les autres stories de l'epic
    ajoutent leurs paragraphes sous le même sous-chapitre (étiquettes `sec:recu-*`). Une phrase de renvoi dans
    `facturation.tex` et `factures-fournisseurs-et-paiements.tex`. **Reprise de 87-1a (AC-16 de 87-1a)** : le chapitre
    TVA, les écrans, la mention sur les pièces et la phrase de `ecritures-comptables.tex:71-73` (« une écriture saisie à la
    main … porte des lignes ordinaires ») sont à cette story ; le chapitre `plan-comptable.tex:371-376` est à 87-1a.
    **Attribution des phrases « pas encore » relevées le 2026-12-10** : à cette story, `ecritures-comptables.tex:575`
    (recodage), `:650` (appariement, compte de TVA différée) et `:655` (appariement en reçu) — lignes relues à la tête
    `ca6d3c0db` (`:555-556`, `:639`, `:643-644` au relevé d'origine) — « ce mode n'est pas
    encore pris en charge par Kesh » devient faux : réécrire en « non offert ici : en contre-prestations reçues, les
    rôles différés sont écrits par Kesh seul, à la validation et au règlement des pièces » (même règle que le message de
    `VAT_ROLE_DEFERRED_NOT_SUPPORTED`, 87-1a AC-13) ; à 87-3a (AC-17) et 87-3b (AC-12), `rapports-comptables.tex:532`
    et `:560` (décompte en reçu non produit), `:564` (concordance « ni contre-prestations reçues ») et `:528` (rôles
    différés non lus) — lignes relues à la tête `ca6d3c0db` (`:529`, `:561`, `:579` au relevé d'origine) — cette story ne les touche pas et ne les contredit pas (sa sous-section renvoie au décompte sans redire ce
    qu'il refuse). Au Dev Agent Record : `grep -n "version ultérieure\|pas encore" docs/manual/fr/chapitres/` refait,
    chaque site attribué. **Seul le `.tex` change** : aucun PDF commité (règle des
    branches d'epic). Le prompt de revue nomme le manuel et exige le contrôle du PDF régénéré à la release.
14. **AC-12 — Captures d'écran** (thème clair seulement, base de démonstration, hors du dépôt, `kesh-gate-logs/`) de chaque
    état touché : bloc au vert (un compte par rôle) ; avertissement « aucun » ; avertissement « plusieurs » ; **panneau**
    d'année en reçu avec la variante compacte, et son étape d'avertissements ; mention sur une fiche de facture, d'avoir
    et de facture fournisseur d'une année en reçu (trois textes) ; absence de mention en convenu ; refus de validation
    avec ses deux liens dans les trois sites V1 à V3.
15. **AC-13 — Tests.** Voir « Tests prescrits » : Vitest pour chaque composant (états, séquences, erreurs de lecture,
    texte non HTML), Vitest des pages montées, E2E Playwright d'un parcours réel.
16. **AC-14 — `docs/api-external.md`.** Aucun changement de contrat de cette story (écran seul) : `deferredAccounts` et
    les deux refus sont documentés par 87-1a (AC-15 de 87-1a). T0 le contrôle et n'écrit rien en double.
17. **AC-15 — Multi-société, RBAC, audit.** Toute lecture est scopée à la société de l'utilisateur par les routes
    existantes ; la mention est visible à tout rôle qui voit la pièce ; l'écran des réglages reste réservé à
    l'Administrateur ; **aucun geste d'écriture, donc aucune action d'audit neuve**. Isolation : la route est couverte par le
    test Rust de 87-1a ; la part de l'écran est un test **Vitest** (un identifiant que la liste des comptes de la
    société ne contient pas s'affiche « compte n° ? », jamais le nom d'un compte d'une autre société) — l'E2E ne
    monte pas une seconde société pour cela.

## Tâches

- **T0 — Étape 0 (recontrôle des interfaces, avant toute ligne).** Lire sur la branche d'intégration : la fiche et le
  code de 87-1a (nom exact du champ ou de la route des comptes différés ; codes et messages de refus ; fonction de choix
  du compte ; cas `received` de `VAT_DOCUMENT_NOT_CODED` gardé pour la TDFN et le forfait en reçu, 87-1a AC-8) ; les fiches et le code de l'Epic 85 (85-4b, 85-7b :
  noms des composants d'avertissement, table `invoice-warnings.ts`, pages réellement modifiées, objet de statut à la
  date exposé par le formulaire et la fiche de facture — 85-4b AC-3 —, `VAT_DOCUMENT_NOT_CODED`) ; l'Epic TVA-4b (aucun
  recouvrement attendu : `tva4b-5` touche l'écran du décompte, pas les pièces) ; l'état de `ConsiderationNotServed` (D-6).
  Écrire au Change Log chaque écart et sa conséquence. Relever les sites de l'AC-6 et de l'AC-8 par `grep -nF` (lignes
  citées).
- **T1 — Tests d'abord** (tous rouges sans le code) : états du bloc, mention, refus, sites, E2E ébauché.
- **T2 — Panneau d'année** (AC-3 bis) : le formulaire d'année sort du `Dialog` commun vers un panneau de la page,
  tests existants adaptés au conteneur, sans changement de comportement ; puis **`VatDeferredAccounts.svelte`** + types
  (`deferredAccounts` dans `vat-settings.types.ts`) + montage aux deux emplacements (écran, panneau d'année).
- **T3 — `VatReceivedNotice.svelte`** + prédicat pur + lecture du statut (fourni ou par date) + montage aux sites de
  l'AC-6.
- **T4 — `VatDeferredRefusalLinks.svelte`** + montage aux sites de validation de l'AC-8.
- **T5 — Texte de `VAT_DOCUMENT_NOT_CODED` pour `received`** (AC-7) : gardé, reformulé, commentaires réécrits.
- **T6 — i18n quatre locales**, `sitesTotal` recompté, lint de propriété.
- **T7 — Manuel FR** (`.tex`), **captures**, `docs/api-external.md` si l'AC-1 bis est posé ici.
- **T8 — Gates** : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` ; aucun Rust
  touché (fmt et clippy du workspace en pré-vol quand même) ; **E2E complet au dernier commit de code** (jamais
  « rejoué au push »).

## Tests prescrits (écrits avant le code ; chacun rougit sans lui)

- `VatDeferredAccounts.test.ts` : (a) un compte par rôle → deux lignes avec lien ; (b) liste vide d'un rôle → avertissement
  « aucun » avec le code `VAT_DEFERRED_ACCOUNT_MISSING` nommé et lien `/accounts`, l'autre rôle intact ; (c) deux comptes →
  « plusieurs », liste des deux, code `AMBIGUOUS` nommé ; **écart (b) et (c)** : le code est porté en `data-code` de
  l'avertissement, non dans la phrase (revue de code P1, M1 ; charte ME6) ; (d) bloc absent quand aucune année n'est en reçu ; (e)
  variante `compact` : états OK silencieux, avertissements affichés ; (f) nom de compte `<b>x</b>` rendu littéralement ;
  (g) (déplacé à `VatSettingsScreen.test.ts` : le composant ne voit pas le bouton) ; (h)
  champ `deferredAccounts` absent → rien rendu, aucune erreur ; (i) les textes « aucun » et « plusieurs » nomment
  « actif, imputable et en CHF » ; (j) identifiant absent de la liste des comptes → « compte n° ? » (isolation, AC-15) ;
  (k) variante `compact` : liens en nouvel onglet ; bloc de l'AC-1 : liens ordinaires.
- `VatSettingsScreen.test.ts` (étendu) : le bloc paraît avec une année en reçu et pas sans ; **création et modification
  d'une année ouvrent le panneau de la page** (`vat-settings-year-panel`), aucun `vat-settings-dialog` ; l'inscription et
  les suppressions restent en dialogue ; le panneau en reçu montre la variante compacte ; deux étapes du panneau
  (simulation puis confirmation) inchangées ; **(g, venu de `VatDeferredAccounts.test.ts`)** avec un état « aucun » ou
  « plusieurs », le bouton `vat-settings-submit` du panneau n'est jamais `disabled` par cet état (rien ne bloque) ; **test neuf** de `RECEIVED_NOT_AUTHORIZED` (AC-4 : simulation en reçu sans
  date → ligne `data-code` ; avec date → aucune).
- `VatReceivedNotice.test.ts` : (a) assujetti en reçu → mention ; (b) assujetti en convenu → rien ; (c) non assujetti
  → rien ; (d) lecture en échec → rien, **sans erreur remontée** ; (e) date changée : deux requêtes en vol, la première
  résolue **après** la seconde, l'état montre la seconde ; (f) date nulle → aucune requête ; (g) `status` fourni →
  **aucune** requête (`getVatStatus` espionné, zéro appel) et la mention suit le statut fourni ; (h) les trois textes
  selon `piece` (`purchase` dit « impôt préalable », jamais « TVA due ») ; (i) prédicat `afficheMentionRecu` sur
  `subject` faux, `setting` nul, convenu, reçu.
- Un test par page montée (sites 1 à 6 de l'AC-6) : la balise est rendue avec le statut ou la date de la pièce et la
  bonne `piece` ; les sites 2 et 6 suivent le changement du champ de date sans requête de plus que celle de 85-4b et
  de 85-7b (`getVatStatus` espionné : un appel par date, celui du `VatEntry` du formulaire), et une date vide ou
  impossible à stocker (`estDateStockable` faux) ne montre aucune mention ; les sites 1 et 5 lisent le statut du
  `VatEntry` de la fiche, sans requête de plus ; seuls les sites 3 et 4 lisent par date.
- `VatDeferredRefusalLinks.test.ts` et un test par site de validation V1 à V3 (`invoice-validate-page.test.ts`,
  `invoice-credit-note-unknown-outcome-page.test.ts` ou un fichier voisin pour V2, la page de facture fournisseur pour V3) :
  refus MISSING et AMBIGUOUS → message + liens ; un autre code → pas de lien ; l'Administrateur voit le lien vers les
  réglages, un Comptable non.
- Texte `VAT_DOCUMENT_NOT_CODED` : raison `received` présente, texte reformulé (TDFN et forfait en reçu, aucune
  mention de la méthode effective) ; raison inconnue → code brut sans planter.
- E2E `frontend/tests/e2e/vat-received-screens.spec.ts` (neuf) : sur une société de test, régler l'année en reçu →
  bloc avec avertissement « aucun » ; poser le rôle sur un compte → l'avertissement disparaît ; ouvrir une facture
  brouillon datée de l'année → mention ; valider sans compte différé (si le rôle est retiré) → refus avec liens ;
  **et** `tests/e2e/vat-settings.spec.ts` `:112` et `:130` réécrits sur `vat-settings-year-panel` avec sonde positive
  (AC-3 bis).

## Mutations prescrites (chacune rougit au moins un test nommé, relevée au Change Log)

1. `VatReceivedNotice` affiche aussi en convenu → test (b) rouge.
2. `VatReceivedNotice` affiche malgré un échec de lecture ou propage l'erreur → test (d) rouge.
3. Une réponse tardive est acceptée (séquence retirée) → test (e) rouge.
4. `VatDeferredAccounts` traite « plusieurs » comme « un » (premier élément) → test (c) rouge.
5. Un état d'un rôle éteint l'avertissement de l'autre → test (b) rouge.
6. `VatDeferredRefusalLinks` s'affiche pour tout refus → test « autre code » rouge.
7. Nom de compte rendu en HTML → test (f) rouge.
8. `VatReceivedNotice` lance sa lecture alors que `status` est fourni → test (g) de `VatReceivedNotice.test.ts` rouge.
9. Le formulaire d'année revient dans le `Dialog` → test « panneau » de `VatSettingsScreen.test.ts` rouge, **et** la
   sonde positive du panneau dans `vat-settings.spec.ts` rouge (le `toHaveCount(0)` seul ne le verrait pas).
10. L'avertissement `RECEIVED_NOT_AUTHORIZED` n'est plus rendu par l'écran → test neuf de l'AC-4 rouge.
11. L'entrée `received` retirée de `NOT_CODED_REASON_LABELS` → test « raison `received` présente » rouge (et garde de
    cardinalité de `i18n-keys.test.ts`).

## Dev Notes

### Ce qui existe et se réemploie (DRY)

- Statut à une date : `getVatStatus` (`vat-settings.api.ts:34`), `VatStatusResponse` (`vat-settings.types.ts`,
  `setting.consideration`), séquence : `vat-entry.svelte.ts:55-72`.
- Libellé de mode : `considerationLabel` (`vat-settings-labels.ts`). Lien de compte : `AccountLink`
  (`lib/features/reports/AccountLink.svelte`). Libellé de rôle : `accountRoleKey` (`accounts.types.ts:55`). Message
  d'erreur : `err.message`, `isApiError` (`lib/shared/utils/api-client.ts`), `errorMessageOf`
  (`lib/shared/utils/error-message.ts:59`). Statut à la date d'une facture : l'objet de 85-4b (AC-3).
- Avertissement de simulation : `RECEIVED_NOT_AUTHORIZED` (`vat-settings-labels.ts:40`) — non touché.
- Refus des réglages : `VAT_SETTINGS_REFUSAL_LABELS` est couplé par le test G28 aux listes closes de `kesh-core`
  (`vat-settings-labels.ts:1-14`) : **les deux refus neufs n'y entrent pas** (ils ne sont pas des refus de réglage) ;
  leur texte vient du serveur (87-1a), un petit tableau local sert de repli si le serveur n'envoie pas de message.

### Pièges

- Ne pas filtrer les comptes à l'écran (`role === 'VatPayableDeferred' && active && postable`) : c'est recopier la règle
  C-0-3, qui divergerait de la validation à la première évolution du choix (une désignation explicite viendrait par
  migration, Q-0-2).
- La mention lit le **réglage de l'année de la date de la pièce**, comme la validation (C-0-6 : mode lu à la date de la
  pièce). Une facture dont la date change d'année change de mention.
- **La mention dit le droit de l'année, non l'écriture déjà passée.** Pour une pièce **validée** dont l'année a changé
  de mode depuis (87-3a, transition), la mention suit le réglage d'aujourd'hui, alors que l'écriture a pu être écrite
  dans l'autre mode (87-1a AC-7 lit le mode d'une vente sur son écriture, jamais sur le réglage). Écart assumé : le
  texte reste un fait de droit vrai de l'année (la TVA d'une année en reçu se compte au paiement, transition faite)
  et ne prétend rien sur les lignes de l'écriture ; l'écran d'écriture montre les rôles réellement écrits.
- La complétion d'une pièce importée n'a pas toujours de date (champ vide : `date` nulle → aucune mention, aucune requête).
- Ne pas confondre `subject === false` (non assujettie à cette date) avec `year_not_set` : seule `subject === true` avec
  un réglage en reçu affiche.

### Sécurité, RBAC, multi-société

Lecture seule ; toutes les routes lues sont déjà scopées et ouvertes à tout rôle. Aucun `@html`. Aucune donnée d'une autre
société dans la réponse (test).

### Pas de dérogation à la règle de splitting

Zones touchées : réglages (dont le passage du formulaire d'année en panneau, AC-3 bis, sans changement de
comportement), pièces client, pièces fournisseur, manuel/catalogues : quatre, composants neufs petits et montés par une
balise.

## Dépendances (à recontrôler à la validation et à l'étape 0)

- **D-1 — 87-1a** (fiche `ready-for-dev`, relue au 2026-12-10 après sa validation P7) : (a) **AC-11** `deferredAccounts`
  sur `GET /api/v1/vat-settings`, forme de l'AC-1 bis, résultat de `choisir_compte_differe` (la **fonction même** de la
  validation) sur les candidats de son AC-3 (société, rôle, actif, imputable, `currency IS NULL`) ; (b) **AC-12** `400
  VAT_DEFERRED_ACCOUNT_MISSING` et `…_AMBIGUOUS` (`details.accountRole`, `details.accountIds`) sur `POST
  /invoices/{id}/validate`, `POST /credit-notes`, `POST /supplier-invoices/{id}/validate`, **messages localisés par le
  serveur** (clés `error-vat-deferred-account-missing`/`-ambiguous`) ; (c) une pièce d'une année en reçu **en méthode
  effective** n'émet plus `VAT_DOCUMENT_NOT_CODED` (`reason: "received"`), la variante restant (TDFN et forfait en reçu
  après 86-4a ; 87-1a AC-8) ; (d) **AC-16** : 87-1a réécrit seulement le paragraphe de
  `plan-comptable.tex`, le reste du manuel est à cette story ; (e) **mode de l'avoir lu à la date de l'avoir** (AC-7 de
  87-1a) : la mention du site 3 (fiche d'avoir) lit donc la date de l'avoir, comme le serveur ; (f) **AC-5 et AC-6** :
  une pièce sans ligne de TVA ne demande aucun compte différé, une facture fournisseur d'un code d'acquisition demande
  les deux (textes de l'AC-2) ; (g) **AC-7** : la limite « avoir à mode changé sans transition confirmée » est écrite au
  manuel par cette story (AC-11). Si (a) ou (b) manque au code à l'étape 0, la story est bloquée.
- **D-2 — 87-3b (sœur)** : même fichier `VatSettingsScreen.svelte` (87-3b y monte le panneau de transition au changement
  de mode) : deux balises distinctes, sous le tableau des années ; l'ordre de fusion décide qui rebase ; compteurs i18n
  recomptés. 87-1b ne touche pas la zone « transition ». **87-1b passe le formulaire d'année du dialogue à un panneau
  de la page (AC-3 bis)** : le site 2 de l'AC-5 de 87-3b (fermeture du panneau d'année avant l'ouverture de sa transition)
  est repris dans 87-3b, qui parle déjà du panneau (rapport de validation P1 de 87-1b, réconcilié à la passe P3 : la
  référence « AC-4 » était fausse). Dans l'ordre de développement (87-1b avant 87-3b), 87-3b part du panneau.
- **D-3 — Epic 85** (fiches lues sur `epic/tva-5-documents` le 2026-12-10 ; **livré, repris dans la branche,
  recontrôlé au code à l'étape 0 du 2026-12-17**, tête `ca6d3c0db`) : (a) 85-4b AC-3 : le formulaire et la fiche de
  facture lisent le statut à la date de la facture par `VatEntry` — la mention le réemploie (AC-5, prop `status` :
  `statusNow` du formulaire, gardé par `estDateStockable`, et le statut du `VatEntry` de la fiche) ; (b) 85-4b AC-8 :
  la table `NOT_CODED_REASON_LABELS` de `features/invoices/invoice-warnings.ts` (`:98`), `InvoiceWarnings.svelte` et
  `invoice-warnings.svelte.ts` (clé de pièce `invoice:<id>`, `credit-note:<id>`) — la variante `received` y est
  **gardée et reformulée** (AC-7) ; (c) 85-7b AC-1 et AC-7 : en tête du formulaire fournisseur, *Prix de la pièce : HT /
  TTC* et l'avertissement `VAT_DOCUMENT_NOT_CODED` — la mention se place près du champ de date, sous ces éléments, sans
  les déplacer ; **85-7b lit le statut à la date** (`SupplierInvoiceForm.svelte:379`, `statusNow` `:396` ; fiche
  `supplier-invoices/[id]/+page.svelte:124`) : sites 5 et 6 en `status` (la fiche le prévoyait en `date` : corrigé à
  l'étape 0) ; (c bis) 85-7b a changé le site V3 (`lireRefusDeValidation`, `validateRefusal`) : AC-8 ; (d) 85-4b AC-9 : le dialogue de validation de la fiche liste les
  lignes de `VAT_CODE_REQUIRED` — les liens de l'AC-8 se montent sous le message, à côté de cette liste, pour leurs
  seuls codes. **Conflit prévisible** : 85-4b et 85-7b réécrivent ces mêmes fichiers (balises du code, du pied, des
  avertissements, dialogue de validation) : reprise de la branche avant le développement ; le second arrivé garde les
  deux intentions.
- **D-4 — Epic 83 / 84** : aucun fichier commun ; la mention dit un fait de droit et n'annonce rien du décompte (AC-5).
- **D-5 — Epic TVA-4b** : aucun.
- **D-6 — Levée de `ConsiderationNotServed`** (`vat_form.rs:337`, `:407`) : **tranchée** — elle est à **87-3a**
  (registre C-0-10 ; fichier d'epic, ligne 87-3a), même epic, même release. Cette story **n'en dépend ni pour son
  code ni pour ses textes** : la mention dit un fait de droit (AC-5), vrai avant comme après la levée, et pour une année
  en TDFN et en reçu (non servie par l'Epic 87 — décision du 2026-12-17, petit epic des transitions de méthode après les
  Epics 86 et 87 — ; raison `net_tax_rate` de `VAT_DOCUMENT_NOT_CODED` avant l'intégration de 86-4a, `received` après) ; le manuel (AC-11)
  décrit le décompte en reçu tel qu'il est à la release, les phrases « pas encore » du chapitre du décompte étant
  réécrites par 87-3a et 87-3b.
- **D-7 — Epic 86 (TDFN combinée au reçu)** : la mention vaut pour le mode (`consideration`), indépendamment de la méthode ;
  aucun changement attendu. 86-4a garde la raison `received` (`Received { au_taux_net }`) pour la TDFN et le forfait en
  reçu : le texte reformulé de l'AC-7 est le sien ; 86-4b, qui ajoute ses raisons à la même table, garde cette entrée
  (le second arrivé à l'intégration garde les deux intentions).

## Notes de version

- **Aux réglages de TVA**, une année en contre-prestations reçues montre les comptes différés retenus et avertit s'il en
  manque ou s'il y en a plusieurs (sans rien bloquer).
- **Sur les factures, avoirs et factures fournisseur** d'une année en reçu, une mention dit que la TVA est due (ou
  l'impôt préalable déduit) au paiement ; les PDF émis ne la portent pas. Un refus de validation faute de compte
  différé, ou pour plusieurs, mène au plan comptable et aux réglages.
- *Paramètres → TVA* : la création et la modification d'une année s'ouvrent dans un panneau de la page, non plus dans
  une fenêtre.
- (⚠️ le changement de contrat de l'epic en reçu — écritures de validation et de règlement — est porté par 87-1a, 87-2a
  et 87-2b.)

## Choix autonomes et questions produit

### Choix

- **C-1b-1** — Les comptes différés se lisent par le champ **`deferredAccounts` de la réponse des réglages** (87-1a,
  AC-11), calculé par la fonction de la validation ; les numéros se résolvent par la liste des comptes (la réponse ne
  porte que des identifiants). Alternative écartée : filtrer la liste des comptes à l'écran (recopie de la règle C-0-3).
- **C-1b-2** — La mention d'une pièce lit le statut à sa date (`getVatStatus(date)`, route existante, tous rôles) plutôt
  qu'un champ de plus sur chaque document : une seule lecture à la date réellement saisie, sans changer le contrat des
  factures ; **là où l'Epic 85 lit déjà ce statut** (formulaire et fiche de facture, 85-4b AC-3 ; formulaire et fiche de facture
  fournisseur, 85-7b — ajoutés à l'étape 0 du 2026-12-17), elle reçoit l'objet lu au lieu de relire (validation P1).
- **C-1b-3** — La mention n'est **pas** sur le PDF émis (mode de décompte interne ; art. 26 LTVA ; PDF figé) — voir Contexte.
- **C-1b-4** — L'état des comptes différés **n'empêche jamais** d'enregistrer le réglage d'une année ; il avertit (signaler,
  jamais bloquer) ; le seul refus est celui de la validation, qui est une certitude (C-0-3).
- **C-1b-5** — La date d'autorisation de l'AFC n'est pas retraitée : l'Epic 81 avertit déjà à l'enregistrement ; pas de
  badge supplémentaire au tableau.
- **C-1b-6** — Aucune mention dans les listes (une lecture par ligne) ni aux rapports ; la fiche de la pièce suffit.
- **C-1b-7** — Composants dans `features/vat-settings/`, clés `vat-settings-*` (règle de propriété de la lint), montés dans
  les pages par une balise.
- **C-1b-8** — Nom de fichier E2E : `vat-received-screens.spec.ts` (un seul fichier pour la story).
- **C-1b-9** (validation P1) — **Le formulaire d'année passe en panneau de la page** (AC-3 bis), par la règle
  d'interface du mainteneur (C-0-16) : cette story est la première de l'epic à le modifier ; l'inscription (trois
  champs) et les suppressions (confirmations) restent des dialogues. Alternative écartée : laisser le dialogue à
  l'Epic 81 (la règle vaut pour tout formulaire que la fiche touche).
- **C-1b-10** (validation P1) — **Trois textes de mention** selon la pièce (`sale`, `credit_note`, `purchase`) : pour une
  facture fournisseur, c'est la déduction de l'impôt préalable qui attend le paiement (conception § 1.5, art. 40
  LTVA), non une « TVA due ». Chaque texte dit un fait de droit, jamais ce que le décompte compte (D-6).
- **C-1b-11** (validation P1) — Les textes d'avertissement nomment les quatre critères du serveur (actif, imputable, en
  CHF, un seul par rôle — 87-1a AC-3) sans en recopier la règle : le remède proposé doit être juste pour un compte du
  rôle tenu en devise.
- **C-1b-12** (validation P2) — Le texte affiché d'une mention ne cite aucun document interne (« conception § 1.5 »
  retiré) ; l'art. 40 LTVA y reste, à relire à l'étape 0 (absent de `droit-tva.md`). Les liens de la variante
  compacte du panneau d'année s'ouvrent en nouvel onglet (`newTab` d'`AccountLink`, 74-4a) pour ne pas perdre le
  formulaire. L'aide de l'avoir est ramenée à la règle générale (TVA comptée quand elle est encaissée ou remboursée) ;
  « s'il y en a » ajouté aux aides de la facture, de l'avoir et de la facture fournisseur (une pièce sans TVA porte la
  mention).

### Questions produit

- **Q-1b-1** — Faut-il, comme le fait la saisie manuelle en reçu (`docs/api-external.md:648`), avertir à l'écran de saisie
  d'une écriture que la TVA se compte à la date de l'écriture ? Proposé : **non ici** (hors périmètre 87-1b) ; relevé pour
  87-2a, qui change cette règle.
- **Q-1b-2** — La mention doit-elle nommer l'année ou le décompte (« décompte de l'année 2027 ») ? Proposé : non, texte
  court ; la date de la pièce est déjà à l'écran.

## Dev Agent Record

### Agent Model Used

Agent de développement de l'epic (worktree `e87-1b`).

### Debug Log References

Journaux hors dépôt : `kesh-gate-logs/epic-tva/epic-87/e871b/` (`final.log` nextest, `final/` et `final2/` front,
`mutations.log`, `mut3b.log`, `e2e-final/`) ; captures `kesh-gate-logs/epic-tva/epic-87/87-1b/captures/`.

### Completion Notes List

- **Gates réellement exécutés** (chiffres lus aux journaux) :
  - nextest complet, profil `ci`, base remise à zéro : **9386 passés, 32 ignorés**, au commit `447bc929d` (Rust
    inchangé depuis : la fusion `db3f23b09` ne touche `vat_received.rs` qu'en commentaires, la remédiation P1 aucun
    `.rs` ; elle change les quatre `.ftl` de `kesh-i18n`, lus par des tests Rust (`textes_coherents.rs`) : nextest non
    rejouée après eux, la remédiation ne retirant qu'un jeton de code de deux phrases ; à rejouer au gate de l'epic).
  - front (`check`, `lint-i18n-ownership`, `test:unit`, `build`) au commit `626eb1577` : verts, Vitest **9614 / 9614**
    (541 fichiers). Le premier passage, au `447bc929d`, rendait 1 rouge (garde `fx-account-filter-inventory` sur
    `VatDeferredAccounts.svelte`), corrigé en `626eb1577` (exemption justifiée).
  - Après la reprise de l'epic (`db3f23b09`) : gardes de compteurs (`i18n-keys`, `i18n-un-repli-par-cle`,
    `blocker-messages-keys`, `fx-account-filter-inventory`) 47 / 47 ; migrations 110 = 110 lignes d'audit.
  - **Au dernier commit de code, `58b7a6a5e`** (remédiation P1) : front (`check`, `lint-i18n-ownership`, `test:unit`,
    `build`) verts, Vitest **9614 / 9614** (541 fichiers ; journal `e871b/remed-p1/`) ; **E2E partiel** de neuf specs
    (`vat-received-screens`, `vat-settings`, `invoice-vat-codes`, `credit-notes`, `supplier-invoice-vat-codes`,
    `supplier-invoices`, `supplier-invoice-draft-cycle`, `invoice-validation-pdf`, `journal-entry-vat-codes`) et d'une
    spec temporaire de captures : **30 passés, 1 échec** — `supplier-invoice-vat-codes.spec.ts:323`, `page.goto('/login')`
    interrompu par `/login?reason=session_expired` (course au login, fichier non touché par la story) —, rejouée seule
    au même commit : **7 / 7** (journaux `e871b/e2e-remed-p1/`, `e871b/e2e-remed-p1-rejeu/`). L'E2E au `db3f23b09`
    (`e2e-final/`) ne compte pas : binaire compilé avec les catalogues déjà modifiés par M1. L'E2E complet se joue en
    fin d'epic (règle des gates par story).
- **Mutations** (Vitest des fichiers nommés, `mutations.log`) : les onze prescrites et deux de plus (12 : mention de
  l'avoir par sa vente, C-0-21 ; 13 : code du refus V3 non gardé) rougissent toutes, **sauf la 3** (séquence de lecture
  retirée de `vat-entry.svelte.ts`), restée verte : la garde `statutRetenu` (L-1) masque la réponse tardive. Les deux
  barrières retirées ensemble (`mut3b.py`), deux tests de `VatReceivedNotice.test.ts` rougissent (« statutRetenu :
  seulement la réponse reçue de la date demandée » et « (e) date changée, réponses croisées ») : le comportement est
  couvert, par deux défenses. Relevé : 1→6 rouges, 2→1, 3→0 (2 avec L-1 retirée), 4→4, 5→9, 6→1, 7→1, 8→1, 9→7,
  10→1, 11→2, 12→1, 13→1. La mutation 9 n'a pas été rejouée contre l'E2E (sonde de `vat-settings.spec.ts`).
- **AC-4** : avertissement de l'Epic 81 inchangé ; test d'écran ajouté :
  `VatSettingsScreen.test.ts:407` (« AC-4 : une simulation en reçu sans date d'autorisation rend
  RECEIVED_NOT_AUTHORIZED ; avec une date, rien (mutation 10) »).
- **Sites (AC-6, AC-8), relevés par `grep -nF`** au commit de remédiation : `<VatReceivedNotice` —
  `invoices/[id]/+page.svelte:1802` (fiche de facture, `status`), `:2523` (dialogue de l'avoir, `date` + `saleStatus`),
  `credit-notes/[id]/+page.svelte:207` (fiche d'avoir, `date` + `saleDate`), `supplier-invoices/[id]/+page.svelte:1006`
  (`status`), `InvoiceForm.svelte:1367` et `SupplierInvoiceForm.svelte:1411` (`status={statusNow}`) ;
  `<VatDeferredRefusalLinks` — `invoices/[id]/+page.svelte:2285` (V1), `:2534` (V2),
  `supplier-invoices/[id]/+page.svelte:1169` (V3). Les numéros de ligne valent avant la remédiation P1, qui ne touche
  aucun de ces fichiers.
- **AC-11, grep** `grep -rnE "version ultérieure|pas encore"` sur les quatre chapitres touchés, filtré `reçu|différ` :
  `facturation.tex:288` (TDFN et forfait, juste), `rapports-comptables.tex:544` (idem), `:556` et `:584` (décompte,
  à 87-3a, vrai à la release), `:723`, `:821` (sans rapport). Aucune phrase « pas encore » ne vise plus les écrans
  de cette story ; `ecritures-comptables.tex` n'en porte plus aucune sur le reçu.
- **Captures (AC-12)**, thème clair, hors dépôt (`kesh-gate-logs/epic-tva/epic-87/87-1b/captures/`), 15 images au
  commit `58b7a6a5e` : réglages aucun (`-01`), un (`-07`), plusieurs comptes (`-12`) ; panneau d'année (`-02`) et ses
  avertissements (`-03`) ; facture en convenu sans mention (`-04`) ; mention sur les six sites — fiche de facture (`-05`),
  formulaire de facture (`-13`), dialogue de l'avoir (`-08`), fiche d'avoir (`-09`), fiche (`-10`) et formulaire (`-14`) de
  facture fournisseur ; refus et liens **V1** (`-06`), **V2** création d'avoir (`-15`, vente convenue, avoir daté de
  l'année en reçu, C-0-21) et **V3** (`-11`). `-01`, `-02`, `-03`, `-12` et `-15` sont prises par une spec temporaire non
  versionnée, `-01` à `-03` et `-12` sans en-tête collant (`style` de Playwright, comme 85-7b `fefbd2dfb` ; revue P2,
  L5) ; les prises pleine page de `vat-received-screens.spec.ts` gardent l'artefact de l'en-tête collant.
- **Limite acceptée (revue P1, L5)** : la variante compacte du panneau lit les comptes différés chargés avec l'écran ;
  un rôle corrigé dans l'autre onglet n'y paraît qu'après l'enregistrement ou un nouvel affichage. Écrite au manuel
  (`rapports-comptables.tex`, paragraphe des comptes différés).

### File List

- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `docs/manual/fr/chapitres/utilisateur/{rapports-comptables,facturation,factures-fournisseurs-et-paiements,ecritures-comptables}.tex`
- `frontend/src/lib/features/vat-settings/` : `VatDeferredAccounts.svelte` (neuf), `VatDeferredRefusalLinks.svelte`
  (neuf), `VatReceivedNotice.svelte` (neuf), `vat-received.ts` (neuf), `VatSettingsScreen.svelte`,
  `vat-settings.types.ts`, et leurs tests
- `frontend/src/lib/components/invoices/InvoiceForm.svelte`, `frontend/src/lib/features/supplier-invoices/SupplierInvoiceForm.svelte`,
  `frontend/src/lib/features/invoices/invoice-warnings.ts`, et leurs tests
- `frontend/src/routes/(app)/{invoices,credit-notes,supplier-invoices}/[id]/+page.svelte`, et leurs tests de page
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/vat-received-screens.spec.ts` (neuf), `frontend/tests/e2e/vat-settings.spec.ts`

## Change Log

- 2026-12-10 — Fiche créée (`drafted`).
- 2026-12-10 — **Validation P1** (passe complète (P1), modèle A ; prompt `87-1b-validation-prompt-p1.md`) :
  **0 CRITICAL, 0 HIGH, 9 MEDIUM, 12 LOW**, tous de la fiche d'origine. Remédiés : AC-8 — inventaire fermé des sites de
  refus (V1 validation de facture, V2 **création d'avoir** dans le dialogue de la fiche de facture, V3 facture
  fournisseur sous le bouton ; la fiche d'avoir ne valide rien) ; AC-2 — acquisition (deux rôles, 87-1a AC-6), pièce
  sans TVA (aucun, AC-5), critère CHF des candidats (87-1a AC-3) dans les textes ; AC-4 — aucun test d'écran ne couvrait
  `RECEIVED_NOT_AUTHORIZED` (grep), test neuf prescrit ; AC-5 — prop `status` pour réemployer la lecture de 85-4b
  (AC-3) sans seconde requête, trois textes selon la pièce (impôt préalable pour un achat), texte = fait de droit et
  non promesse sur le décompte ; AC-3 bis — formulaire d'année en panneau de la page (règle d'interface C-0-16) ; D-6
  tranchée par C-0-10 ; AC-11 — limite de l'avoir à mode changé (87-1a AC-7) et attribution des phrases « pas encore »
  du manuel ; LOW : lignes citées (`accounts.api.ts:16`, `errors.rs:2774`, `:145-176`, 85-4a AC-9), clés de rôle
  existantes, table `invoice-warnings.ts`, complétion par `supplier-invoices/new?document=`, `AccountLink` (grand livre,
  `at`), champ absent, `isApiError`/`isAdmin`, notes de version. Choix C-1b-9 à C-1b-11 ajoutés. Statut : `drafted`.
- 2026-12-10 — **Validation P2** (passe ciblée (P2), modèle B ; prompt `87-1b-validation-prompt-p2.md`) : lentille unique,
  la remédiation de la P1. **0 CRITICAL, 0 HIGH, 3 MEDIUM, 6 LOW** avant remédiation. MEDIUM : (1) AC-3 bis — le
  relevé disait `VatSettingsScreen.test.ts` lecteur de `vat-settings-dialog` (faux : `grep` ne rend que
  `VatSettingsScreen.svelte:507` et `vat-settings.spec.ts:112`, `:130`), et ces deux `toHaveCount(0)` seraient
  devenus **verts par construction** une fois l'année sortie du dialogue → réécrits sur `vat-settings-year-panel`
  avec sonde positive, mutation 9 complétée (venu de la remédiation M6 de la P1) ; (2) AC-3 — les liens de la variante
  compacte, dans le panneau, auraient effacé les huit champs saisis → nouvel onglet (`newTab`, 74-4a) (fiche
  d'origine) ; (3) AC-5 — l'aide de la facture fournisseur citait « conception § 1.5 » dans le **texte affiché**
  → retiré, art. 40 LTVA à relire à T0 (venu de la remédiation M8 de la P1). LOW remédiés : aide de l'avoir ramenée à
  la règle générale et « s'il y en a » (pièce sans TVA) ; `at={{ today: true }}` ; lignes de V3 (`:554`,
  `:1022-1024`, `:547`) ; test (g) déplacé du composant à l'écran (il ne voit pas le bouton) ; isolation AC-15 en
  Vitest (pas d'E2E à deux sociétés) ; manuel : le sous-chapitre ne parle d'aucune fenêtre d'année ; piège « la
  mention dit le droit de l'année, non l'écriture déjà passée ». Choix C-1b-12 ajouté. Les neuf remédiations de la P1
  relues au code (V1 à V5, AC-2 contre 87-1a AC-3/5/6, critère CHF, test `RECEIVED_NOT_AUTHORIZED`, prop `status`,
  mention de droit, trois textes, limite de l'avoir) : justes, hormis les deux points ci-dessus ; reprises croisées
  visant 87-1b : toutes déjà appliquées. Statut : `drafted` (3 MEDIUM : une passe de plus est due).
- 2026-12-10 — **Validation P3** (passe ciblée (P3), modèle C ; prompt `87-1b-validation-prompt-p3.md`) : lentille unique,
  la remédiation de la P2. **0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** avant remédiation. Relu au code (`grep -nF`) : les deux
  MEDIUM de la P2 sont justes — `vat-settings-dialog` n'est lu que par `VatSettingsScreen.svelte:507` (le composant) et
  `tests/e2e/vat-settings.spec.ts:112` et `:130`, tous deux après l'enregistrement d'une année, donc la réécriture sur
  `vat-settings-year-panel` avec sonde positive vaut ; `AccountLink` porte `newTab` (`AccountLink.svelte:69`, `:115-116`) et
  `{ today: true }` existe (`link-period.ts:23`) ; le texte affiché de la facture fournisseur ne cite plus « conception ».
  LOW, tous recyclés de la P2 (ou de D-2 antérieur à elle) : (1) V3 — `validateOpen = false` est aux lignes `:543` et
  `:551`, non `:547` : corrigé dans le tableau de l'AC-8 (l'entrée P2 n'est pas réécrite, elle garde `:547`) ; (2) l'aide de
  l'avoir n'avait pas « s'il y en a » alors que la P2 l'ajoutait aux deux autres aides : ajouté, et C-1b-12 le dit ;
  (3) la mutation 8 renvoyait à « test (g) », label qui vit désormais dans trois fichiers de test : précisé en
  `VatReceivedNotice.test.ts` ; (4) D-2 citait « l'AC-4 de 87-3b » pour la fermeture du panneau avant sa transition : c'est
  l'AC-5 de 87-3b, qui parle déjà du panneau — réconcilié, rien à reprendre dans 87-3b. Aucune remédiation ne touche la
  prémisse d'une règle. Statut : `ready-for-dev` (0 finding au-dessus de LOW).
- 2026-12-17 — **Étape 0 du développement : réalignement sur les Epics 104 et 85** (reprises `8fc4dc290`, `a3e000764`,
  tête `ca6d3c0db`), sur le rapport de relecture de l'étape 0 (hors dépôt) ; chaque point vérifié au code avant d'être
  appliqué. **Appliqués** : (M1) 85-7b lit le statut à la date (`SupplierInvoiceForm.svelte:379`, `statusNow` `:396`,
  garde `estDateStockable` `:407-417` ; fiche `supplier-invoices/[id]/+page.svelte:124`) — sites 5 et 6 de l'AC-6 en
  `status`, D-3 (c) corrigé, Contexte, C-1b-2 et tests des pages ajustés (aucune seconde lecture par date) ; (M2) raison
  `received` : décision de l'epic appliquée (87 s'aligne sur 86-4a, variante gardée) — AC-7 réécrit : clé
  `invoices-not-coded-received` et entrée de `NOT_CODED_REASON_LABELS` **gardées et reformulées** (TDFN et forfait en
  reçu), commentaires de `invoice-warnings.ts:11` et `i18n-keys.test.ts:1906` réécrits, test et mutation 11 ; D-1 (c),
  D-6, D-7, Contexte et T0 alignés (TDFN en reçu hors epic) ; (L1) site 2 : `statusNow` (`InvoiceForm.svelte:777-779`,
  garde `:783-788`), champ de date `:1360-1361`, fiche `invoices/[id]/+page.svelte:202` ; (L2) sites de validation
  relus (V1 `:703-817`, V2 `:162-191`, V3 `supplier-invoices/[id]/+page.svelte:622-658`) : V3 changé par 85-7b
  (`lireRefusDeValidation`, dialogue gardé ouvert pour les refus lus, `validateError` sinon, rendu `:1147-1149`) ; les
  pages ne gardent que le message : chaque site garde aussi le code, et `VatDeferredRefusalLinks` prend `code: string |
  null` au lieu de `error: unknown` (AC-8) ; (L3) repères relus à la tête (`VatSettingsScreen.svelte:506`,
  `rapports-comptables.tex:495`, `ecritures-comptables.tex:575`, `:650`, `:655`, `rapports-comptables.tex:528`, `:532`,
  `:560`, `:564`, `messages.ftl:5501-5502`, `:5412`, `sitesTotal` 5490 à la tête, recompté de toute façon) ; (L4) sans
  effet : en-tête passé à `PageHeader` (AC-3 bis inchangé), le PDF de 85-6 ne porte aucune mention de mode (AC-5 juste).
  Reprise « garde `estDateStockable` de 85-4b au site 2 » (transmise par l'Epic 85) : appliquée (AC-5). **Écartés** :
  aucun. **Choix ou questions neufs** : aucun (la prop `code` d'AC-8 est un choix sans effet produit, écrit ici). Statut
  inchangé : `ready-for-dev`.
- 2026-12-18 — **Développement.** Passe ciblée de l'étape 0 (relecture de la fiche contre le code de 87-1a et de 85-7b
  avant la première ligne), trois points appliqués : **L-1** — une page qui passe `status` ne retient que le statut
  lu pour la date de la pièce (`statutRetenu`, `vat-received.ts` : `state === 'ok'` et `status.date === date`, même
  garde que `statusNow`) ; **L-2** — la mention d'achat en méthode effective seulement (au taux de la dette fiscale
  nette et au forfait, aucun impôt préalable ne se déduit ; le prédicat reçoit la pièce) ; **L-5** — `status` et
  `date` exclusifs (`status` fourni, même `null`, prime ; aucune requête). Décisions de l'epic reprises : C-0-21
  (l'avoir suit sa vente : `saleStatus` / `saleDate`), C-0-23 (phrase de la TVA d'importation dans l'aide d'achat et au
  manuel). Code `447bc929d` ; exemption `fx-filtre-comptes` `626eb1577` ; manuel et fiche `2b0ae4bad` ; reprise de
  l'epic (87-1a) `db3f23b09`. Gates et relevés au Dev Agent Record.
- 2026-12-19 — **Revue de code P1** (passe complète, rapport hors dépôt `87-1b-review-p1.md`) : **0 CRITICAL, 0 HIGH,
  4 MEDIUM, 8 LOW**. Remédiés : M1 — codes retirés des phrases des avertissements (quatre locales et replis), portés
  en `data-code` (écart à l'AC-2 écrit) ; M2 — `facturation.tex`, solde du reste : en reçu et méthode effective le solde
  est codé, seuls TDFN et forfait (convenus ou reçus) replient ; M3 — ce compte rendu ; L1 — raison de l'exemption
  (comptes du serveur, déjà en CHF) ; L2 — fiche alignée (panneau au-dessus) ; L3 — test V3 « autre refus » sur
  `DESIGNATED_ACCOUNT_WRONG_TYPE` (refus sans rapport avec la TVA, qui ferme le dialogue) au lieu d’un code de gel ; L5 — limite acceptée, écrite au manuel ; L7 — panneau sorti de la
  section « Années » (titres `<h2>` au même niveau). M4 (lignes de co-auteur dans trois messages de commit) : non
  réécrit, au message de squash de la PR. Hors périmètre, en issues : L4 (FO11), L6 (ton d'information) ; L8 note pour
  87-3a. Statut : `review`.
- 2026-12-19 — **Revue de code P2** (passe ciblée sur `db3f23b09..58b7a6a5e`, rapport hors dépôt `87-1b-review-p2.md`) :
  **0 CRITICAL, 0 HIGH, 1 MEDIUM, 6 LOW** ; remédiation de la P1 jugée juste, sans régression. Remédiés (fiche et
  captures seules, aucun code) : M1 — refus V2 capturé (`-15`) et inscrit au Dev Agent Record ; L1 — écart des tests (b)
  et (c) annoté ; L2 — gates au dernier commit de code recopiés ; L3 — « aucun fichier Rust » précisé (`.ftl` changés,
  nextest à rejouer au gate de l'epic) ; L5 — `-01`, `-02`, `-03`, `-12` reprises sans en-tête collant. L4 (course au
  login de `supplier-invoice-vat-codes.spec.ts:323`) et L6 (écarts de charte antérieurs à la story) : textes d'issue au
  rapport de remédiation. Statut : `review`.
- 2026-12-19 — **Boucle de revue close** (coordinateur) : P1 complète (modèle A) 0/0/4/8 → P2 (modèle B) 0/0/1/6 → P3 ciblée (modèle C) 0/0/0/1 (toast parasite sur la capture V2, accepté). Fusionnée dans `epic/tva-7-recu`. Statut `done`.
