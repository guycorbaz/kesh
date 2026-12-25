# Story 80-1d : les baux à la charte d'interface

Status: review

*Rédigée le 2026-12-24 par `bmad-create-story`, sans interaction, sur `epic/80-baux-loyers` à `da46e30cb` (reprise de
`main` v0.29.0 faite). Story décidée par le Project Lead le 2026-12-24 (issue #2219). Validation à ouvrir (P1) avant le
développement. Constat de départ : revue de la fusion de `main`, `kesh-gate-logs/e80/revue-fusion-main-0290.md`, M-3.
Réponses du Project Lead du 2026-12-24 reportées (Q1, Q2, Q3 : § Questions).*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#2219** (P3, `technical-debt`, milestone
v0.30.0). Commits : `refs #2219`. Release visée : **v0.30.0** (numéro provisoire jusqu'au tag), celle qui publie les
baux. Branche : `story/80-1d-baux-a-la-charte`, partie de `origin/epic/80-baux-loyers`.

**Aucune migration, aucun changement du contrat de l'API, aucune règle métier changée.** La pagination à 50 ne demande
rien au serveur (voir § *Pagination*).

## Story

En tant que bailleur qui tient ses baux dans Kesh,
je veux que la liste, la fiche et le formulaire des baux se comportent comme les autres écrans de Kesh (dates à la
forme suisse, champs facultatifs marqués, 50 lignes par page, erreurs qui disent quoi faire),
afin de ne pas réapprendre l'écran des baux et de ne pas me tromper de date selon la langue de mon navigateur.

## Ordre avec la 80-1c (code TVA du bail) — à lire d'abord

La 80-1c (`/home/gcorbaz/devel/kesh-80-1c`, fiche `80-1c-code-tva-du-bail.md`) remplace le taux de TVA du bail par un
**code TVA** et touche le même formulaire (`LeaseForm`, section *Comptabilisation*) et la même liste.

**Ordre décidé (Q3, Project Lead, 2026-12-24) : la 80-1c d'abord, puis la 80-1d**, partie de la branche d'epic après
la fusion de la 80-1c.
Motif : la 80-1c retire le `<select>` brut du taux (remplacé par `VatCodeSelect`, composant de la charte) ; si la 80-1d
passait d'abord, elle mettrait ce `<select>` dans `NativeSelect` pour qu'il disparaisse le lendemain.

| Ce que fait la 80-1c | Ce que la 80-1d lui laisse / en reprend |
|---|---|
| remplace le `<select>` du taux (`LeaseForm.svelte:584-599`) par `VatCodeSelect`, avec un libellé « Code TVA (facultatif) » écrit à la main | la 80-1d **laisse ce champ hors de `FormField`** (écart assumé E-11) : `VatCodeSelect` (composant du contributeur de la TVA, `features/vat-codes`) pose lui-même son `id` depuis `idPrefix` (`lease-f` → `lease-f-vat-code`) et ne reçoit ni `aria-describedby` ni `aria-invalid` (`VatCodeSelect.svelte:63, 89, 260, 317`), et son libellé garde la mention « (facultatif) » écrite par la 80-1c ; la 80-1d ne touche ni au composant ni à ses règles |
| retire `getVatRates`, l'avis « taux désactivé », la marque « Taux désactivé » de la liste, et les clés du taux | la 80-1d ne touche à rien de la TVA ; elle garde l'avis `lease-vat-code-issue` de la 80-1c tel quel (écart E-7) |
| retire la ligne `LeaseForm.svelte` de `SELECTS_BRUTS` (`formulaires-inventory.test.ts:67`), la constante `BAUX` (l. 48-49) et passe le total de 48 à 47 (l. 258-262) : fiche de la 80-1c à `f9437cba7`, l. 160-168 | la 80-1d vérifie au T0 que la ligne et la constante sont parties (sinon AC 5 ici) ; elle retire seule la ligne de `DATES_NATIVES` |
| change les tests E2E du taux (`leases.spec.ts:101, 403, 452-497, 610-636`) | la 80-1d ne les reprend pas (le champ du code TVA restant hors `FormField`, leurs sélecteurs ne changent pas) ; elle change les autres (§ *Inventaire des tests*) |

L'ordre inverse est écarté (Q3) : la 80-1d n'emploie pas `NativeSelect` et ne touche pas au `<select>` du taux. Si,
au préalable (T0), la 80-1c n'est pas fusionnée, la 80-1d attend.

## État des lieux (relu au code le 2026-12-24, `da46e30cb`)

La charte : `_bmad-output/planning-artifacts/charte-interface.md` (règles TE, EP, BO, FO, TA, ME, VO, NA, AC, CO ;
décisions Q1 à Q12 du 2026-12-10, et du 2026-12-15 sur les rôles). Les gardes : `frontend/src/lib/components/ui/*-inventory.test.ts`.

### Les deux exceptions des gardes

- `frontend/src/lib/components/ui/dates-inventory.test.ts:47-48` : `'lib/features/leases/LeaseForm.svelte': DEPLOIEMENT`
  (motif « à la story de déploiement de #1897 », alors que #1897 ne la compte pas) ; total `TOTAL_FICHIERS = 32` (l. 247,
  commentaire l. 246).
- `frontend/src/lib/components/ui/formulaires-inventory.test.ts:48-49` (constante `BAUX`, « story à planifier dans
  l'Epic 80 ») et l. 67 ; total 48 (l. 258-261 ; commentaire d'en-tête l. 28-32).
- Les deux motifs diffèrent, aucun ne nomme une story : c'est le M-3 de la revue de fusion.

### Écarts relevés — formulaire (`frontend/src/lib/features/leases/LeaseForm.svelte`, 807 lignes)

| N° | Règle | Constat (fichier:ligne) |
|---|---|---|
| F-1 | FO6 (dates : jamais le champ natif) | **six** `<Input type="date">` : `startDate` l. 381-387, `endDate` l. 400-406, `rent-0-validFrom` (miroir désactivé de la date d'entrée) l. 450-456, `rent-{i}-validFrom` l. 458-465, `lastAdjustmentDate` l. 688-694, `depositDate` l. 755-761. L'en-tête du fichier (l. 8-11) dit « cinq dates » et renvoie à des stories « absentes de la branche » : `DateInput`, `FormField`, `NativeSelect` sont pourtant dans `components/ui/` depuis la reprise de `main`. |
| F-2 | FO8 (listes : un seul composant) | `<select>` brut du taux, l. 584-599, classes écrites à la main l. 591. **Traité par la 80-1c** (voir ci-dessus). |
| F-3 | FO1, AC3, CO4 (champ par `FormField` ; erreur sous le champ, en jeton `error`) | dix-sept champs à libellé `<label for>` écrit à la main (l. 329-342, 345-355, 358-368, 378-388, 397-414, 523-541, 550-578, 581-617, 633-643, 646-656, 659-669, 672-682, 685-695, 726-737, 739-750, 752-763, 773-783) ; erreurs par un snippet maison `fieldError` (l. 313-319) en `text-destructive` (le rouge des boutons irréversibles, CO4), liaisons ARIA à la main (`inv`, `desc`, l. 237-241). |
| F-4 | FO2 et Q7 (facultatif marqué ; pas d'astérisque) | astérisques sur les obligatoires (l. 330, 346, 379, 551, 582), rien sur les facultatifs (adresse, fin, échéance, préavis, termes, taux de référence, IPC, dernière adaptation, garantie, banque, date de la garantie, remarque). |
| F-5 | FO5 (un message dit quoi faire) | `clientMessage` 'invalid' → « Valeur illisible. » (l. 218-219), rendu pour un montant illisible (`amountError`, `lease-helpers.ts:394-406`) et pour un taux de référence illisible (`lease-helpers.ts:462-464`). |
| F-6 | FO6 / FO5 (date illisible) | avec le champ natif, une date illisible n'existe pas ; avec `DateInput`, un texte illisible laisse `value` telle quelle et lève `invalide` : `validateLeaseForm` (`lease-helpers.ts:432-466`) ne le voit pas, la fiche partirait avec l'ancienne date. **À coder avec F-1**, sans quoi le passage à `DateInput` introduit un défaut. |
| F-7 | BO1 (« Annuler » puis l'action, à droite) | pied l. 797-806 : *Enregistrer* puis *Annuler*, alignés à gauche (`flex gap-2`). |
| F-8 | VO2, BO3 (« Créer » enregistre une création) | *Enregistrer* à la création comme en modification (l. 800). |
| F-9 | FO11 (quitter un formulaire modifié demande confirmation) | aucune garde : `guardUnsavedChanges` (`lib/shared/navigation/unsaved-changes.svelte.ts`) n'est pas appelé ; un clic sur *Annuler*, le menu ou *Retour* perd une fiche de vingt champs. **Q2 : oui (Project Lead, 2026-12-24)**, traité par AC 18. |

### Écarts relevés — liste (`frontend/src/routes/(app)/leases/+page.svelte`, 233 lignes)

| N° | Règle | Constat |
|---|---|---|
| L-1 | TA4, Q8 (50 lignes par page, baux compris) | `LEASE_PAGE_SIZE = 20` (`lease-helpers.ts:34`), employé l. 55, 58-59, 227. |
| L-2 | TA7 (erreur de chargement : avis avec *Réessayer*) | `<p class="text-destructive" role="alert">` sans action, l. 159-162, texte « rechargez la page » (`leases-list-load-error`). |
| L-3 | TA10, Q5 (filtres et page dans l'adresse de chaque liste touchée) | `includeArchived` et `offset` en état local seulement (l. 37-38) : *Retour* depuis une fiche ramène à la page 1, archives masquées. |
| L-4 | TA6 (ensuite, l'ancien contenu reste, grisé, `aria-busy`) | au changement de page, rien ne dit le chargement (l. 157 ne vaut qu'au premier) ; pas d'`aria-busy`. |
| L-5 | TA12 (lignes archivées atténuées, avec pastille) | la pastille « Archivé » existe (l. 193-198) ; le texte de la ligne n'est pas atténué (l. 184). |

### Écarts relevés — fiche (`frontend/src/routes/(app)/leases/[id]/+page.svelte`, 185 lignes ; `new/+page.svelte`, 26 lignes) et composants du domaine

| N° | Règle | Constat |
|---|---|---|
| D-1 | FO4, ME4, P1 (erreur générale en `Notice`) | `LeaseBanner.svelte` (29 lignes) écrit à la main un bandeau rouge (`border-destructive bg-destructive/10`, l. 18-21) ; employé par `[id]/+page.svelte:154-160` et `new/+page.svelte:22-24`. `Notice tone="erreur"` existe et porte une action (`components/ui/notice/notice.svelte`). |
| D-2 | BO4 (archiver : contour neutre) | *Archiver* en bouton plein, `[id]/+page.svelte:142` et `LeaseArchiveDialog.svelte:93`. |
| D-3 | ME5 (pas de confirmation pour un geste réversible) | `LeaseArchiveDialog.svelte` confirme l'archivage, réversible par *Réactiver* ; son erreur est un bloc rouge fait main (l. 75-83). **Q1 : archivage sans fenêtre (Project Lead, 2026-12-24)**, traité par AC 17. |

### Conforme (relu, rien à faire)

TE2 (fiche à son adresse `/leases/{id}`, page entière ; le panneau de page TE5 ne s'applique pas à une fiche à
historique) ; EP1-EP3 (`PageHeader`, *Nouveau bail* seul bouton plein, titre = entrée du menu « Factures récurrentes »,
`+layout.svelte:110-111`) ; TA1, TA2, TA8 (`ui/table`, `Amount` à droite, dates `formatSwissDate`, lien sur le
locataire en première colonne) ; BO6 (bouton désactivé « Enregistrement… », l. 799-801) ; BO7, NA4 et décision du
2026-12-15 (boutons d'écriture cachés hors Comptable et Admin, `+page.svelte:46-48, 130-135`, `[id]/+page.svelte:34-36,
140-150` ; `/leases/new` renvoie Consultation à la liste sans message, `new/+page.ts:9-14`) ; ME1, ME2 (`notifySuccess`,
`notifyError`) ; ME3 (erreur de champ sous le champ) ; FO3 (focus au premier champ fautif, `focusFirst` l. 244-250) ;
AC8 (un `<h1>`, des `<h2>` de section) ; FO9 (huit groupes titrés en `<h2>` ; `Section` reste à créer).

### Écarts assumés (non traités ici, avec ce qui les tient)

Chacun attend un composant que la charte range « à créer » (§ 13) ; l'écrire à la main dans les baux irait contre P1
(« un geste, un composant »). **Réponse du Project Lead, 2026-12-24 : les dix écarts restent assumés, chacun avec son
issue.** Recherche faite le 2026-12-24 (`gh issue list --state all --search`, sur les noms des composants, des règles
et des symptômes ; et `charte-interface-ecarts.md`) : **aucune issue ne tient l'un d'eux** (#1164, Ctrl+S, est fermée
depuis le 2026-12-16 sur la seule saisie d'écriture ; #1525 et #1238 portent sur autre chose). Les dix sont **à ouvrir
par l'orchestrateur**, une issue par écart, dans les limites du `CLAUDE.md` (§ *Issue Tracking Rule* : 5 s au moins
entre deux créations), avant le développement ; leur numéro remplace alors « à ouvrir » dans la colonne *Issue*.
**Ajouts de la validation (passe 1, 2026-12-24 ; non décidés par le Project Lead, qui n'avait vu que les dix)** : E-11
(le champ du code TVA de la 80-1c, que `FormField` ne peut pas recevoir sans toucher au composant du contributeur) ;
et la *Remarque* jointe à E-9 (même cause : `FormField` n'a pas de libellé masqué). **Ajout de la passe 2** : E-12
(`AccountAutocomplete` sous `FormField`, liaisons partielles). Cela fait **douze** issues à ouvrir.

| N° | Règle | Ce qui reste | Tenu par | Issue |
|---|---|---|---|---|
| E-1 | TE3, EP4 | en-tête de fiche sans lien de retour ni pastille d'état | `DetailHeader` (à créer) | à ouvrir par l'orchestrateur : « Fiche d'un bail : en-tête sans lien de retour ni pastille d'état (charte TE3, EP4 ; attend `DetailHeader`) » |
| E-2 | FO7 | montants saisis dans un `Input` (loyer, garantie), sans alignement à droite ni deux décimales posées | `AmountInput` (à créer) | à ouvrir par l'orchestrateur : « Fiche d'un bail : loyer et garantie saisis sans alignement à droite ni deux décimales posées (charte FO7 ; attend `AmountInput`) » |
| E-3 | FO12 | Ctrl+S n'enregistre pas la fiche | `FormFooter` (à créer) ; BO1 est appliqué à la main en attendant (F-7) | à ouvrir par l'orchestrateur : « Fiche d'un bail : Ctrl+S n'enregistre pas (charte FO12 ; attend `FormFooter`) » |
| E-4 | TA5, Q6 | liste vide sans bouton de création (le texte nomme le bouton de l'en-tête) | `EmptyState` (action à ajouter) | à ouvrir par l'orchestrateur : « Liste des baux vide : pas de bouton de création (charte TA5, Q6 ; action d'`EmptyState` à ajouter) » |
| E-5 | NA9 | adresses `/leases`, `/leases/{id}`, et non `/<domaine>/<objet>` | menu par domaine (tranche 2 de C2) ; aucune route de Kesh n'a encore son domaine | à ouvrir par l'orchestrateur : « Baux : adresses `/leases` et `/leases/{id}` hors de la forme `/<domaine>/<objet>` (charte NA9 ; menu par domaine) » |
| E-6 | CO5 | fiche en lecture seule rendue par un `<fieldset disabled>` (aspect « désactivé », non « lecture seule ») ; « (facultatif) » reste affiché en lecture seule (comportement de `FormField`, composant partagé ; revue de code, passe 1, L3) | `Input`, `FormField` (état lecture seule à définir) | à ouvrir par l'orchestrateur : « Fiche d'un bail archivé : la lecture seule s'affiche comme des champs désactivés (charte CO5 ; état lecture seule d'`Input` et `FormField` à définir) » |
| E-7 | ME4 | avis d'attention (doublon, l. 788-795 ; avis du code TVA de la 80-1c) en `bg-badge-warning` écrit à la main | `Notice` : seul le ton `erreur` existe | à ouvrir par l'orchestrateur : « Fiche d'un bail : avis d'attention (doublon, code TVA) en couleur écrite à la main (charte ME4 ; `Notice` sans ton attention) » |
| E-8 | ME1 | toasts « Fiche de bail enregistrée. » / « créée. » sans nommer le bail | — (cas rare, sans effet sur les comptes) | à ouvrir par l'orchestrateur : « Fiche d'un bail : les toasts « enregistrée » et « créée » ne nomment pas le bail (charte ME1) » |
| E-9 | AC3, FO2 | les champs des lignes du loyer (date, montant) n'ont pas de libellé visible (`aria-label`, l. 455, 462, 475) ; la *Remarque* a un libellé masqué (`sr-only`, l. 773) sous le titre de section « Remarque » (l. 768-770) : `FormField` ne s'emploie pas pour ces trois champs (il afficherait « Remarque » deux fois, `form-field.svelte:82`), leur erreur reste reliée à la main, et la *Remarque* ne porte pas « (facultatif) » ; l'erreur d'une ligne du loyer (snippet `fieldError`) n'a ni l'icône ni la taille (`text-xs` contre `text-sm`) des erreurs de `FormField` (revue de code, passe 1, L2) | `FormField` (pas de variante sans libellé visible) | à ouvrir par l'orchestrateur : « Fiche d'un bail : lignes du loyer et remarque sans libellé visible, erreur reliée à la main, remarque non marquée facultative (charte AC3, FO2 ; `FormField` sans variante sans libellé) » |
| E-10 | AC3 | `ContactPicker` (locataire) ne reçoit que `id` : ni `aria-describedby` ni `aria-invalid` (`lib/components/invoices/ContactPicker.svelte:45-56`) ; son erreur s'affiche sous le champ sans lui être reliée | composant partagé, hors du domaine des baux | à ouvrir par l'orchestrateur : « `ContactPicker` : ni `aria-describedby` ni `aria-invalid`, l'erreur du champ ne lui est pas reliée (charte AC3) » |
| E-11 | AC3, FO1, FO2 | le champ du code TVA (80-1c) reste hors de `FormField` : `VatCodeSelect` pose seul son `id` (`${idPrefix}-vat-code`, l. 89 ; `idPrefix="lease-f"` → `lease-f-vat-code`, fiche 80-1c AC-13) et son `aria-describedby` (l. 260, 317 : aide et « aucun résultat » seulement) ; son erreur (snippet `fieldError('vat-code')`, `lease-e-vat-code`) n'est pas reliée au champ ; « (facultatif) » est écrit dans la valeur du libellé (`leases-field-vat-code`), non par `FormField optional` | `VatCodeSelect` (composant du contributeur de la TVA, `features/vat-codes`) : props `describedBy` et `invalid` à ajouter, avec son accord | à ouvrir par l'orchestrateur : « `VatCodeSelect` : ni `aria-invalid` ni liaison de l'erreur, champ inutilisable dans `FormField` (charte AC3, FO1) » |
| E-12 | AC3, FO1 | `AccountAutocomplete` (compte du loyer) sous `FormField` ne reçoit que `id`, `describedBy` et `ariaLabel` (AC 6) : `aria-invalid` n'y suit que `markInvalid` (compte inutilisable, `AccountAutocomplete.svelte:294-296, 596`), non l'erreur du formulaire, et l'`aria-required` de `FormField` n'est pas rendu | composant partagé (`features/journal-entries`), hors du domaine des baux | à ouvrir par l'orchestrateur : « `AccountAutocomplete` : ni `aria-invalid` pour une erreur de formulaire ni `aria-required`, liaisons de `FormField` perdues (charte AC3, FO1) » |

## Critères d'acceptation

**Dates (F-1, F-6)**

1. `LeaseForm.svelte` n'écrit plus aucun `type="date"` : les six champs passent à `DateInput`
   (`$lib/components/ui/date-input`), `value` liée restant au format `AAAA-MM-JJ`. Les identifiants `lease-f-<clé>` sont
   conservés (passés à `FormField id=…` ou au `DateInput` des lignes), pour `focusFirst`, `onFormInput` et `refusalPlace`.
   Seul le champ du code TVA (80-1c, E-11) garde l'`id` que pose `VatCodeSelect` : la 80-1d n'y touche pas.
2. Le miroir de la première ligne (`rent-0-validFrom`) reste un `DateInput` désactivé qui montre la date d'entrée à la
   forme suisse.
3. Un texte de date illisible bloque l'envoi : `validateLeaseForm` reçoit l'ensemble des clés de date illisibles et rend
   pour chacune un refus `'date-format'` (qui l'emporte sur `'required'`), affiché « Saisissez une date au format
   04.12.2026. » (clé existante `common-err-date-format`) sous le champ, focus sur le premier fautif ; le message
   s'efface quand la valeur change. **L'ensemble se recalcule à chaque envoi, et seulement là** (variante simple
   approuvée par le Project Lead le 2026-12-24, validation passe 2) : au début de `submit`, avant `validateLeaseForm`,
   le formulaire **vide** l'ensemble des drapeaux, puis appelle `commit()` sur chaque `DateInput` **monté** (références
   par clé, `bind:this` ; une référence nulle, composant démonté, est sautée). `commit()` lit le texte affiché
   (`date-input.svelte:74-86`) : il relève le drapeau d'un texte illisible et pose la `value` d'une date tapée mais pas
   encore lue (un clic direct sur *Enregistrer*/*Créer le bail* lit donc la date tapée). L'ensemble est alors exactement
   celui des champs affichés dont le texte est illisible : une date illisible dans un champ masqué (garantie décochée)
   ou retiré (ligne de loyer) n'y est pas, une date illisible dans un champ resté affiché y est, quelle que soit la
   ligne retirée avant elle. **Aucune purge au fil des gestes** : ni `toggleDeposit` ni `removeRent` ne touchent aux
   drapeaux. *Motif* : un drapeau remis à faux par le parent ne réécrit pas le texte (l'effet de `date-input.svelte:63-71`
   ne suit que `value`), et la liste des lignes est indexée par position (`LeaseForm.svelte:445`, `(i)`) : une purge des
   clés `rent-*` laisserait partir l'ancienne date d'une ligne restante dont l'écran montre un texte illisible (F-6).
4. La garde `dates-inventory.test.ts` ne porte plus `LeaseForm.svelte` (l. 47-48 retirées) ; `TOTAL_FICHIERS` passe de
   **32 à 31** (l. 247), commentaire l. 246 mis à jour (« 31 à la story 80-1d, `LeaseForm.svelte` sorti »). Recompte :
   la garde « le total » (l. 194-197) le confirme.

**Liste de choix (F-2)**

5. `LeaseForm.svelte` n'écrit plus de `<select>` (par la 80-1c, fusionnée avant, Q3). La garde
   `formulaires-inventory.test.ts` ne porte plus la ligne l. 67 ni la constante `BAUX` (l. 48-49) ; total **47** lignes
   (l. 258-261 : « 48 fichiers à `<select>` brut au relevé, moins l'exempté »), commentaire d'en-tête l. 28-32 mis à jour.

**Champs (F-3, F-4, F-5)**

6. Chaque champ à libellé visible passe par `FormField` (`$lib/components/ui/form-field`) : libellé au-dessus, aide
   dessous (les aides actuelles `lease-end-help`, `lease-due-help`, `lease-account-help`), erreur sous le champ en jeton
   `error`. Quinze champs sur les dix-sept à `<label for>` (F-3) : tous sauf le code TVA (E-11) et la remarque (E-9).
   Restent hors `FormField`, avec le snippet `fieldError`, `inv` et `desc` : les lignes du loyer et la clé `rents`
   (l. 500, `refusalPlace` l. 254, 271 ; E-9), la case `depositHeld` (l. 710-723, `LEASE_DEPOSIT_INCONSISTENT` : une
   case à cocher, que `FormField` exclut), la remarque (E-9) et le code TVA (E-11). Le snippet gardé passe du jeton
   `text-destructive` au jeton `text-error` (CO4), garde son `data-testid="lease-error-<clé>"` **et son `role="alert"`**
   (`LeaseForm.svelte:315`) : le refus du code TVA, non relié au champ, ne s'annonce que par lui (fiche 80-1c, AC-13) ;
   ne pas l'aligner sur `FormField`, qui n'en porte pas (`form-field.svelte:91`).
   `AccountAutocomplete` reçoit `id` et `describedBy` de `FormField`, et `ariaLabel` = le libellé « Compte du loyer »
   (`leases-field-account`) : sans lui, son `aria-label` par défaut « Compte » (`AccountAutocomplete.svelte:593`)
   remplace le libellé comme nom accessible ; son `aria-invalid` et son `aria-required` restent hors d'atteinte (E-12).
   `ContactPicker` reçoit `id` (E-10).
7. Plus aucun astérisque ; les champs facultatifs portent « (facultatif) » par `FormField optional` (clé existante
   `common-optional`), les obligatoires `required`. **Onze facultatifs** : adresse de l'objet, fin du bail (sauf en
   durée fixe), échéance, préavis, termes de résiliation, taux de référence, IPC, dernière adaptation, montant, banque et
   date de la garantie. **Quatre obligatoires** : locataire, objet loué, date d'entrée, compte du loyer. La **fin du
   bail** suit la durée : `optional={!form.fixedTerm}`, `required={form.fixedTerm}` (le serveur refuse une durée fixe
   sans fin, manuel R525 ; l'aide le dit déjà). 11 + 4 = 15 champs de l'AC 6. Le code TVA garde la mention « (facultatif) »
   de son libellé (80-1c, E-11) ; la remarque n'en porte pas (E-9).
8. Un montant illisible dit « Saisissez un montant en francs, par exemple 1'250.00. » (`leases-err-amount-format`) ; un
   taux de référence illisible « Saisissez un taux en pour cent, par exemple 1.75. » (`leases-err-rate-format`) :
   `ClientError` remplace `'invalid'` par `'amount-format'` et `'rate-format'` (`lease-helpers.ts:384-392, 404-405,
   462-464`). `leases-err-invalid` se retire des quatre catalogues s'il ne sert plus (grep).

**Pied du formulaire (F-7, F-8)**

9. Le pied porte *Annuler* (contour) puis l'action (plein), alignés à droite ; l'action dit « Créer le bail »
   (`leases-create-submit`) à la création, « Enregistrer » (`common-save`) en modification ; « Enregistrement… »
   pendant l'envoi dans les deux cas.

**Liste (L-1 à L-5)**

10. `LEASE_PAGE_SIZE = 50` ; la liste demande `limit=50` ; compteur et boutons de `Pagination` inchangés de forme.
11. Une lecture de la liste qui échoue affiche `Notice tone="erreur"` (`data-testid="leases-load-error"` conservé), texte
    « Les baux n'ont pas pu être chargés. » (`leases-list-load-error`, valeur changée ×4), avec un bouton *Réessayer*
    (`leases-list-retry`, `data-testid="leases-list-retry"`) qui relit la page courante. Jamais `EmptyState` à la place.
12. La case *Afficher les baux archivés* et la page vivent dans l'adresse : `?includeArchived=true` et `?offset=<n>`
    (noms de l'API, patron de `invoices/+page.svelte:107-197` : lecture au montage, écriture par
    `goto(…, { replaceState: true, keepFocus: true, noScroll: true })`, valeurs par défaut omises). Une valeur illisible
    retombe sur le défaut. Le repli « page vidée → dernière page » (l. 57-61) réécrit l'adresse. *Retour* depuis une
    fiche ramène la même vue. **Angles morts assumés** (revue de code, passe 1 ; cas rares, sans effet sur les comptes ni
    les données, non codés) : pendant le repli, « Aucun bail » peut paraître un instant avant la relecture de la
    dernière page (arrivée directe sur une page hors borne seulement) ; un `offset` qui n'est pas un multiple de 50,
    saisi à la main dans l'adresse, est pris tel quel (la liste part de cette ligne, *Précédent* aussi).
13. Au changement de page ou de case, le tableau déjà affiché reste, atténué, avec `aria-busy="true"` jusqu'à la réponse ;
    « Chargement… » ne paraît qu'à la première lecture.
14. Une ligne archivée a son texte atténué (`text-text-muted`, contraste ≥ 4,5:1 tenu par le jeton) et garde sa pastille.

**Fiche (D-1, D-2, D-3)**

15. `LeaseBanner.svelte` disparaît : `[id]/+page.svelte` et `new/+page.svelte` affichent le refus général par
    `Notice tone="erreur"` (`data-testid="lease-banner"` conservé), avec, après une modification concurrente, l'action
    *Recharger* (`leases-banner-reload`, `data-testid="lease-banner-reload"` conservés). Comportement inchangé
    (rechargement seulement au clic).
16. *Archiver* est un bouton contour (`variant="outline"`).
17. Archivage sans fenêtre de confirmation (**Q1**, Project Lead, 2026-12-24) : *Archiver* archive aussitôt ; réussite
    par le toast existant « Fiche de bail archivée. » ; un refus va à la `Notice` de la fiche (AC 15) ;
    `LeaseArchiveDialog.svelte` et les clés `leases-archive-title`, `leases-archive-body` se retirent (×4) ; le bouton
    est désactivé pendant l'envoi (BO6). **Tant que la fiche est modifiée (AC 18), *Archiver* est désactivé**, avec une
    bulle (`Button` + `Tooltip`, BO7) : « Enregistrez ou annulez vos modifications avant d'archiver. »
    (`leases-archive-dirty-hint`). Un `<button disabled>` ne reçoit pas les évènements de pointeur : patron du dépôt,
    le déclencheur est un `<span>` qui enveloppe le bouton (snippet `child` de `Tooltip.Trigger`,
    `invoices/[id]/+page.svelte:1491-1513`, `send-email-disabled-wrapper`). *Motif* : l'archivage n'est pas une navigation (`guardUnsavedChanges` ne garde que
    `beforeNavigate`, `unsaved-changes.svelte.ts:93-104`) ; il relit la fiche et remonte `LeaseForm`
    (`[id]/+page.svelte:90-94`, `{#key loadCount}`) : la saisie serait perdue sans un mot. `LeaseForm` rend son état
    « modifié » à la page (prop liable ou rappel, au choix du développeur).
18. Garde « modifications non enregistrées » (**Q2**, Project Lead, 2026-12-24) : `LeaseForm` appelle
    `guardUnsavedChanges({ isDirty })`, `isDirty` comparant les valeurs courantes à un **instantané de l'état initial
    réel** du formulaire : la fiche relue en modification ; à la création, la fiche vide **plus les valeurs que le
    formulaire propose seul** — compte du loyer (`proposedRentAccountId`, `LeaseForm.svelte:183-189`) et code TVA de la
    80-1c (`proposedLeaseVatCode`, sa « Proposition à la création ») : chaque proposition automatique écrit la même
    valeur dans le champ **et** dans l'instantané (ce champ seul). Une fiche neuve ouverte puis quittée sans geste ne
    retient donc rien ; une fiche remise à ses valeurs non plus. L'instantané se recale **avant** `onSaved` (sinon la
    redirection vers la fiche créée serait retenue) ; en lecture seule, jamais sale. **Angle mort assumé** (cas rare,
    sans effet sur les comptes) : `isDirty` compare des valeurs ; une date tapée et pas encore lue (aucune sortie du
    champ, puis *Retour* au clavier) ou un texte de date illisible laisse `value` intacte : le départ n'est pas retenu
    et la frappe est perdue. Non codé.

**Transverse**

19. Aucun appel à l'API ne change (mêmes routes, mêmes corps) ; aucune règle de contrôle ne change hormis la lecture des
    dates illisibles (AC 3), qui empêche un envoi que le champ natif rendait impossible.
20. L'en-tête de `LeaseForm.svelte` (l. 1-15) est réécrit pour dire l'état réel (composants employés, écarts E-6, E-9,
    E-10, E-11, E-12).

## Pagination — rien côté serveur

`crates/kesh-api/src/routes/leases.rs:38-41` : `MAX_LIST_LIMIT = 100`, `DEFAULT_LIST_LIMIT = 20` ; `limit` de 1 à 100
accepté (l. 409-413). Le client envoie déjà `limit` explicitement (`+page.svelte:55`) : passer à 50 ne touche ni le
serveur ni `docs/api-external.md:2480` (« 20 par défaut » reste vrai du serveur). La lecture du formulaire
(`LEASE_LOOKUP_LIMIT = 100`, `lease-helpers.ts:41`) ne change pas.

## Tâches

- [x] **T0 — Préalable** : partir de la branche d'epic **après** la fusion de la 80-1c ; vérifier que `SELECTS_BRUTS`
      ne porte plus `LeaseForm.svelte` ni la constante `BAUX` (sinon AC 5 ici) ; les douze issues des écarts assumés
      (E-1 à E-12) **restent à ouvrir par l'orchestrateur**, leurs numéros à écrire alors au tableau (§ *Écarts
      assumés*) : non ouvertes au développement (aucune écriture GitHub permise au sous-agent). **Relever à nouveau, sur la branche
      fusionnée**, ce que la 80-1c a déplacé : les `fichier:ligne` de cette fiche (pris à `da46e30cb` : `LeaseForm.svelte`,
      section (e) de `lease-helpers.ts` et `validateLeaseForm`, la liste), les sélecteurs de `leases.spec.ts`, les `% R###`
      du chapitre, l'`id` réel du champ du code TVA et la clé où `refusalPlace` place ses trois refus (attendus : `lease-f-vat-code` et
      `vat-code`, fiche 80-1c à `5d71f7cc0`, AC-12, AC-13).
- [x] **T1 — Tests rouges d'abord** (AC 2, 3, 4, 5, 7, 8, 10-14, 16, 17, 18) — voir § *Tests qui rougissent sans le
      correctif* ; commit.
- [x] **T2 — `lease-helpers.ts`** : `LEASE_PAGE_SIZE = 50` ; `ClientError` (`'date-format'`, `'amount-format'`,
      `'rate-format'`) ; `validateLeaseForm(values, …, invalidDates: ReadonlySet<string>)` ; lecture et écriture des
      paramètres d'adresse de la liste en fonctions pures (`leaseListStateFromUrl`, `leaseListSearch`), testées.
- [x] **T3 — `LeaseForm.svelte`** : `FormField` (quinze champs), `DateInput` (six, `bind:invalide` et `bind:this` par
      clé ; à l'envoi, ensemble vidé puis `commit()` de chaque `DateInput` monté, avant `validateLeaseForm` ; aucune
      purge dans `toggleDeposit` ni `removeRent`, AC 3), astérisques retirés, `optional`/`required` (fin du bail selon la
      durée), `clientMessage` (trois cas), snippet `fieldError` en `text-error`, pied (AC 9), garde de sortie avec
      instantané recalé par les propositions (AC 18), état « modifié » rendu à la page, en-tête (AC 20).
- [x] **T4 — Liste** (`+page.svelte`) : AC 10 à 14.
- [x] **T5 — Fiche** : `Notice` à la place de `LeaseBanner` (supprimer le fichier) ; *Archiver* en contour ;
      archivage sans fenêtre (AC 17) : supprimer `LeaseArchiveDialog.svelte` ; *Archiver* désactivé avec sa bulle tant
      que la fiche est modifiée.
- [x] **T6 — Gardes** : `dates-inventory.test.ts` (32 → 31), `formulaires-inventory.test.ts` (47, `BAUX` retiré),
      `notice-inventory.test.ts` (`EMPLOIS` : `routes/(app)/leases/+page.svelte: 1`, `routes/(app)/leases/[id]/+page.svelte: 1`,
      `routes/(app)/leases/new/+page.svelte: 1`) —
      entrées justifiées par cette story (la liste « ne grandit qu'avec un déploiement voulu »).
- [x] **T7 — Textes (quatre locales)** — § *Textes* ; replis Svelte égaux à la valeur fr-CH ; compteurs des gardes i18n
      (`sitesTotal` de `i18n-keys.test.ts` et suivants) recomptés **par la garde**, entrée datée « 80-1d ».
- [x] **T8 — E2E** `leases.spec.ts` — § *Inventaire des tests*.
- [x] **T9 — Manuel** — § *Manuel*.
- [x] **T10 — Recette visuelle** — § *Recette visuelle*.
- [ ] **T11 — Gates** — § *Gates* ; puis grep du symptôme (§ *Propagation*).

## Textes (quatre locales)

| Clé | fr-CH | de-CH | it-CH | en-CH | Sort |
|---|---|---|---|---|---|
| `leases-list-retry` | Réessayer | Erneut versuchen | Riprova | Retry | ajoutée (valeurs d'`invoice-list-retry`) |
| `leases-create-submit` | Créer le bail | Mietvertrag erstellen | Crea il contratto | Create lease | ajoutée |
| `leases-err-amount-format` | Saisissez un montant en francs, par exemple 1'250.00. | Geben Sie einen Betrag in Franken ein, zum Beispiel 1'250.00. | Inserite un importo in franchi, per esempio 1'250.00. | Enter an amount in francs, for example 1'250.00. | ajoutée |
| `leases-err-rate-format` | Saisissez un taux en pour cent, par exemple 1.75. | Geben Sie einen Satz in Prozent ein, zum Beispiel 1.75. | Inserite un tasso in percento, per esempio 1.75. | Enter a rate in percent, for example 1.75. | ajoutée |
| `leases-archive-dirty-hint` | Enregistrez ou annulez vos modifications avant d'archiver. | Speichern oder verwerfen Sie Ihre Änderungen, bevor Sie archivieren. | Salvate o annullate le modifiche prima di archiviare. | Save or discard your changes before archiving. | ajoutée (bulle d'*Archiver* désactivé, AC 17) |
| `leases-list-load-error` | Les baux n'ont pas pu être chargés. | Die Mietverträge konnten nicht geladen werden. | Non è stato possibile caricare i contratti di locazione. | The leases could not be loaded. | valeur changée (le bouton remplace « rechargez la page ») |
| `leases-err-invalid` | — | — | — | — | retirée si plus employée |
| `leases-archive-title`, `leases-archive-body` | — | — | — | — | retirées (archivage sans fenêtre, Q1) |

Décompte des clés (recompté sur ce tableau) : **5 ajoutées**, **1 valeur changée**, **3 retirées** (`leases-err-invalid`
sous réserve du grep, et les deux clés de la fenêtre d'archivage) ; chacune dans les quatre catalogues. La valeur de
`leases-field-vat-code` (80-1c, « Code TVA (facultatif) ») ne change pas : le champ reste hors `FormField` (E-11).

Registre it-CH : les textes neufs disent « Inserite »/« Salvate » (forme majoritaire du catalogue : 20 « Inserite »
contre 8 « Inserisca », relevé du 2026-12-24) ; `common-err-date-format` dit « Inserisca » (`it-CH/messages.ftl:6605`).
Les deux adresses se côtoient dans le formulaire : écart cosmétique (P4) hors de cette story, `common-*` n'étant pas aux
baux ; ne pas changer la clé commune ici.

Réemployées sans changement : `common-err-date-format`, `common-optional`, `common-save`, `common-saving`,
`common-cancel`, `leases-banner-reload`. Mesurer chaque texte neuf au glossaire (`docs/i18n-glossaire.md`) ; « bail »
reste « Mietvertrag » / « contratto » / « lease » comme dans les clés existantes. Contrôle Rust :
`crates/kesh-api/tests/textes_coherents.rs` ne cite aucune de ces clés (grep fait le 2026-12-24) ; le refaire après coup.

## Manuel (`docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`, et trois sites voisins nommés ci-dessous)

Ce qui change de visible, à écrire (une règle, une fois ; ailleurs on renvoie) :

- l. 19-21 (créer) : le bouton de création s'appelle *Créer le bail* ; l. 57, 96, 136, 180 (*Enregistrer* en
  modification) restent justes — relire chacune selon qu'elle décrit une création ou une modification.
- **Dates** : une phrase qui dit que les dates de la fiche se saisissent à la forme suisse `04.12.2026`, avec renvoi au
  § des règles de saisie déjà écrites (`comptabilite-analytique.tex:37-40`, R058-R064, `\S\ref{sec:analytique-creer}`),
  sans les redire ; ajouter au tableau des refus la ligne « un texte illisible dans une date, par « Saisissez une date
  au format 04.12.2026. » ».
- **Deux phrases deviennent fausses hors du chapitre** : `comptabilite-analytique.tex:44` (R068) et `facturation.tex:75`
  (R1702) disent que « les autres écrans gardent pour l'instant le champ de date de leur navigateur » ; le PDF en vigueur
  les imprime. Les réécrire pour nommer aussi la fiche de bail parmi les écrans à la forme suisse (ou retirer
  l'énumération), sans redire la règle. `facturation.tex` est aussi modifié par `epic/70-factures-recurrentes` : la
  ligne 75 se résout à l'intégration. L'annexe « Ce qui a changé » (`annexes.tex:122`) décrit une version passée : on
  n'y touche pas.
- **Champs facultatifs** : le chapitre décrit les champs (R519, `factures-recurrentes.tex:30`, qui ne nomme que
  l'objet et la date d'entrée). Réécrire R519 au patron de R002 (`comptabilite-analytique.tex:31`) : locataire, objet
  loué, date d'entrée et compte du loyer sont obligatoires ; les autres champs portent « (facultatif) », et un champ
  sans cette mention est obligatoire ; la *Fin du bail* devient obligatoire en durée fixe (renvoi à R525).
- **Refus** : « Valeur illisible » n'apparaît nulle part au chapitre (grep fait) ; ajouter les deux messages de format
  (montant, taux de référence) au tableau des refus de leur section, avec cause et remède.
- **R569** (l. 192) : « La liste montre **50** baux par page… » ; ajouter que la page et la case des archivés restent
  dans l'adresse (retour, signet), et qu'*Annuler* sur la fiche ramène à la première page de la liste, baux archivés
  masqués (`href="/leases"`, `LeaseForm.svelte:802`, inchangé), quand le *Retour* du navigateur ramène la vue quittée.
- **Liste non chargée** : une phrase de renvoi, « Si la liste n'a pas pu être chargée, voir le
  \S\ref{sec:liste-non-chargee}. » (patron de `carnet-d-adresses.tex:141`). Et ajouter « des baux » à l'énumération de
  ce § (`conseils-d-utilisation-au-quotidien.tex`, R1720 : « Sur les listes des factures client et fournisseur, des
  contacts… »), qui ne vaut que « sur les écrans nommés ».
- **R573** (l. 196) et l. 181 « puis confirmez » : l'archivage ne demande plus de confirmation (Q1) ; retirer
  « puis confirmez » et dire qu'un clic sur *Archiver* archive aussitôt et que *Réactiver* le défait ; la phrase « Le
  lot du mois ignorera ce bail » reste dite ailleurs (l. 173). Ajouter la règle de l'AC 17 : *Archiver* est désactivé
  tant que la fiche porte des modifications non enregistrées (« Enregistrez ou annulez vos modifications avant
  d'archiver. »).
- **Modifications non enregistrées** (Q2) : le manuel n'a pas de § commun pour cette fenêtre ; chaque écran gardé la
  dit en une phrase (`onboarding.tex:170`, `comptes-bancaires.tex:17`, `comptabilite-multi-devises.tex:39, 204` ; grep
  « Quitter sans enregistrer », non « non enregistr », qui ne les trouve pas). Écrire une phrase au patron
  d'`onboarding.tex:170` : quitter une fiche de bail modifiée sans l'enregistrer demande *Rester sur la page* ou
  *Quitter sans enregistrer* ; une fiche ouverte sans rien changer, ou remise à ses valeurs, ne retient rien.
- Les PDF ne se commitent pas (régénérés à la release). Les baux étant neufs en v0.30.0, l'annexe « Ce qui a changé »
  ne porte qu'une entrée pour eux : rien à y ajouter de propre à cette story.
- DE, IT, EN : le chapitre n'existe qu'en français (traductions à venir) : rien.

## Recette visuelle

Captures (base de démonstration, thème clair, `kesh-gate-logs/e80/80-1d/`), avant et après, jointes au Dev Agent Record
et au prompt de la revue de code :

1. liste pleine, page 1 (50 lignes, compteur) ; 2. liste page 2 et adresse `?offset=50` ; 3. archives affichées
(ligne archivée atténuée, adresse `?includeArchived=true`) ; 4. liste en erreur de chargement (`Notice` et *Réessayer*) ;
5. liste vide ; 6. création vide (libellés, « (facultatif) », pied *Annuler* / *Créer le bail* à droite) ; 7. création
refusée côté client (champs obligatoires, date illisible, montant illisible) ; 8. fiche en modification (*Archiver* en
contour) ; 9. refus général avec *Recharger* (`Notice`) ; 10. fiche archivée en lecture seule ; 11. rôle Consultation ;
12. fiche après archivage direct (toast, fiche en lecture seule) et archivage refusé (`Notice`) ; 13. fenêtre
« modifications non enregistrées » ; 14. fiche modifiée, *Archiver* désactivé avec sa bulle.

Données : `kesh-seed` ne sème aucun bail. Les captures 1 à 3 demandent **51 fiches** (une archivée au moins), créées
par l'API (`POST /api/v1/leases`) sur une **base jetable** de démonstration, jamais sur le NAS.

## Tests qui rougissent sans le correctif

Vitest (écrits en T1, rouges avant T2-T6) :

- `lib/features/leases/lease-helpers.test.ts` : `LEASE_PAGE_SIZE` vaut 50 (l. 376 dit 20 aujourd'hui) ;
  `validateLeaseForm` rend `'date-format'` pour une clé de date illisible (y compris
  `rent-1-validFrom`, et prioritaire sur `'required'`), `'amount-format'` pour `abc` au loyer et à la garantie,
  `'rate-format'` pour `1,7x` au taux de référence ; lecture et écriture des paramètres d'adresse (défauts omis, valeur
  illisible → défaut, `offset` négatif → 0). (`lastPageOffset(51, 50) === 50` est déjà vert, fonction pure
  `lease-helpers.ts:44-46` : il peut s'écrire comme contrôle, il ne compte pas parmi les tests rouges.)
- **Nouveau** `lib/features/leases/LeaseForm.test.ts` (testing-library, API simulée ; patron des tests de page de
  `routes/(app)/settings/projects/`) : aucun `input[type=date]` ni `select` rendu ; « (facultatif) » sur les onze
  facultatifs de l'AC 7 — état simulé **garantie cochée, durée indéterminée** (trois champs sont sous `{#if
  form.depositHeld}`), le champ du code TVA n'étant pas compté (E-11) — et aucun `*` dans un libellé ; durée fixe cochée
  → la *Fin du bail* perd « (facultatif) » et porte `aria-required` ; miroir de la première ligne (AC 2) : un
  `DateInput` désactivé qui montre la date d'entrée tapée `01.03.2026` ; une date tapée `31.02.2026` puis envoi → message `common-err-date-format`
  sous `#lease-f-startDate`, `aria-invalid="true"`, focus sur le champ, aucun appel `createLease` ; `4.1.2026` envoie
  `2026-01-04` ; pied : *Annuler* précède l'action, l'action dit « Créer le bail » sans fiche et « Enregistrer » avec ;
  date illisible dans la garantie puis case décochée → l'envoi part (AC 3) ; date illisible dans une ligne de loyer
  puis **cette** ligne retirée → l'envoi part ; **fiche à trois lignes, `1.13.2026` tapé dans la date de la ligne 2,
  puis clic sur *Retirer* de la ligne 3, *Enregistrer* →
  envoi refusé, message `common-err-date-format` sous `#lease-f-rent-1-validFrom`, aucun appel `updateLease`** (AC 3 ;
  rouge sans le correctif : une purge des clés `rent-*`, ou l'absence de `commit()` à l'envoi, laisse partir l'ancienne
  date) ; date valide tapée sans sortie du champ puis clic direct sur l'action → la date tapée part ;
  garde de sortie (AC 18) : **fiche neuve, compte du loyer (et code TVA) proposés, aucune saisie → navigation non
  retenue** ; une modification puis navigation → navigation retenue ; modification puis valeur remise → non retenue ;
  après enregistrement → non retenue ; fiche en lecture seule → non retenue.
- **Nouveau** `routes/(app)/leases/leases-list-page.test.ts` : `listLeases` appelé avec `limit: 50` ; adresse
  `?includeArchived=true&offset=50` → appel avec ces valeurs ; changement de page → `goto` avec `?offset=50`
  `replaceState` ; échec → `Notice` et *Réessayer* qui rappelle `listLeases` ; pendant une relecture, `aria-busy="true"` ;
  ligne archivée : texte en `text-text-muted` et pastille (AC 14).
- **Nouveau** test de la fiche (`routes/(app)/leases/[id]/`, même patron) : *Archiver* porte `variant="outline"`
  (AC 16) ; un clic archive sans fenêtre et appelle l'API une fois (AC 17) ; fiche modifiée → *Archiver* désactivé,
  bulle `leases-archive-dirty-hint`, aucun appel.
- Gardes : retirer les lignes de `DATES_NATIVES` et `SELECTS_BRUTS` **avant** le correctif fait rougir « tout fichier
  qui écrit … est à la table » ; ajouter les `EMPLOIS` de `Notice` avant fait rougir « les fichiers qui emploient Notice
  égalent la liste close ».

## Inventaire des tests touchés par le changement de composant

`frontend/tests/e2e/leases.spec.ts` (664 lignes ; sélecteurs `data-testid` et `id`, jamais un libellé traduit) :

| Lignes | Ce qui vise l'ancien écran | À faire |
|---|---|---|
| 105, 108, 130, 196, 197, 214 | `fill('AAAA-MM-JJ')` sur les dates natives | `DateInput` accepte la forme ISO (`swiss-date-parse.ts:7-8`) : ces lignes passent encore ; en écrire **au moins deux** à la forme suisse (`01.01.2026`) et vérifier l'affichage relu (`toHaveValue('01.01.2026')`) ; ajouter un cas de date illisible (message, aucun envoi). |
| 208, 210, 211 | `getByTestId('lease-error-endDate')`, son `role="alert"` (l. 210), `aria-invalid` sur `#lease-f-endDate` | `FormField` n'a ni `data-testid` d'erreur ni `role` (`form-field.svelte:91`) : viser `#lease-f-endDate-error` (`${champId}-error`) et retirer l'assertion du `role="alert"`. |
| 630, 635 | `lease-error-noticeMonths` | idem, `#lease-f-noticeMonths-error` (le test vit avec la 80-1c pour sa partie TVA, l. 631-632). |
| 138-140, 249-275 | fenêtre d'archivage (`lease-archive-dialog`, `-confirm`, `-cancel`, `-error`) | archivage direct (AC 17) : plus de fenêtre ; réussite par le toast, refus dans `lease-banner`. |
| 328, 335, 375-383 | `lease-banner`, `lease-banner-reload` | inchangés (testids conservés sur `Notice` et son action). |
| 567-606 | pagination « vingt par page » : 21 fiches, `toHaveCount(20)`, formule `(total-1)/20` | 51 fiches, 50 par page, formule `/50` ; vérifier `?offset=50` dans l'adresse et le retour depuis une fiche. |
| 640-664 | `leases-load-error` | garder le testid (`Notice`) ; ajouter *Réessayer* qui relit (route levée, puis liste visible). |
| 99-116 | parcours de création | bouton `lease-save` conservé (testid inchangé), libellé « Créer le bail » non visé. |
| 518-523 | contrôle axe de la fiche | à rejouer : `FormField` change les liaisons ARIA. |
| (nouveau) | garde de sortie (AC 18) | un cas : fiche modifiée, *Annuler* → `unsaved-changes-dialog` visible, *Rester sur la page* garde la saisie ; fiche neuve sans geste, *Annuler* → retour à la liste sans dialogue (patron `account-links-k9.spec.ts:124-157`). |

Hors de ce fichier : `sidebar-navigation.spec.ts` ne compte que l'entrée du menu (inchangée). Vitest : aucun test
existant ne vise les champs natifs des baux (grep `lease-f-`, `type="date"` sur `src/**/*.test.ts` : seuls les deux
inventaires) ; `vat-rates-appels.test.ts` relève de la 80-1c.

## Gates

- Frontend : `npm run check`, `npm run lint-i18n-ownership`, `npm run test:unit`, `npm run build` (sous
  `scripts/mem-guard.sh`).
- **E2E complet** au dernier commit de code, contre `docs/testing.md` § *Prérequis Playwright local* (« vert » = les
  échecs attendus seulement, jugés fichier par fichier).
- Rust : les catalogues sont lus par `kesh-i18n` et par `textes_coherents.rs` : **gate complet** au push
  (`scripts/gate-ci.sh`, base remise à zéro).
- Entre deux passes de revue : gate ciblé Vitest (`leases`, `components/ui/*-inventory`, gardes i18n).

## Propagation (grep du symptôme, avant chaque passe)

`type="date"` et `<select` dans `frontend/src/lib/features/leases` et `routes/(app)/leases` (vides) ; `\b20\b` dans
`leases.spec.ts`, `lease-helpers*.ts`, le chapitre (R569) ; `LeaseBanner`, `LeaseArchiveDialog`, `lease-archive-`,
`leases-archive-title`, `leases-archive-body`, « confirmez » dans le chapitre,
`leases-err-invalid` sur tout le dépôt ; `lease-error-` sur tout le dépôt (ne restent que les clés hors `FormField` de
l'AC 6 : lignes du loyer, `rents`, `depositHeld`, `remark`, `vat-code`) ; « champ de date de leur navigateur » et
« Quitter sans enregistrer » dans `docs/manual/fr/` ; `\*` dans les libellés de `LeaseForm.svelte` ; `text-destructive`
dans le domaine des baux (seul un bouton irréversible y aurait droit : aucun).

## Modules comptés

1. `frontend/src/lib/features/leases` (avec ses routes `routes/(app)/leases`) ;
2. `kesh-i18n` (catalogues).

Ne comptent pas : les gardes de `components/ui/*.test.ts` (tests seuls), la fiche, le manuel. **Deux modules** : sous
la borne de cinq.

**Issues** : une traitée, #2219 ; douze à ouvrir pour les écarts assumés E-1 à E-12 (§ *Écarts assumés*), qui ne se
traitent pas ici. `features/vat-codes` n'est pas touché (E-11 assumé plutôt que changer `VatCodeSelect`).

## Notes de version

*À fondre dans l'entrée des baux de la v0.30.0 (les baux y paraissent pour la première fois) :* « La fiche de bail suit
la présentation commune de Kesh : les dates se saisissent à la forme suisse (04.12.2026), les champs facultatifs sont
marqués, la liste montre 50 baux par page et garde la page et l'affichage des baux archivés dans l'adresse ; une liste
qui n'a pas pu se charger propose *Réessayer* ; quitter une fiche modifiée sans l'enregistrer demande confirmation, et
*Archiver* attend que la saisie soit enregistrée ou annulée. »
L'archivage sans fenêtre (Q1) ne s'annonce pas comme un changement : les baux paraissent pour la première fois en
v0.30.0 et n'ont jamais été publiés avec la fenêtre ; l'entrée des baux dit seulement qu'*Archiver* archive aussitôt
et que *Réactiver* le défait.

## Questions au Project Lead

- **Q1 — Archiver sans confirmation ?** La charte (ME5, décidée par Guy) ne veut pas de confirmation pour un geste
  réversible ; l'archivage d'un bail se défait par *Réactiver*, avant comme après le lot du mois. **Recommandation :
  variante A** (archivage direct, toast, erreur au bandeau ; un composant et deux clés en moins). Variante B : garder la
  fenêtre, écrite en écart assumé.
  **Réponse du Project Lead, 2026-12-24 : oui, archiver un bail sans fenêtre de confirmation** (variante A ; AC 17).
- **Q2 — Garde « modifications non enregistrées » sur la fiche de bail ?** FO11 l'exige ; le composant existe
  (`guardUnsavedChanges`) mais n'est employé que par un réglage *(prémisse fausse, sans effet sur la décision —
  validation, passe 1, 2026-12-24 : sept hôtes l'appellent, dont `settings/+page`, `bank-accounts/+page` et
  `RevaluationPanel`)*. **Recommandation : oui**, ici : la fiche compte une
  vingtaine de champs et un clic sur *Annuler* les perd. À défaut, F-9 devient un écart assumé.
  **Réponse du Project Lead, 2026-12-24 : oui, garde « modifications non enregistrées » sur la fiche d'un bail** (AC 18).
- **Q3 — Ordre avec la 80-1c.** **Recommandation : 80-1c d'abord**, puis 80-1d (motif au § *Ordre*).
  **Réponse du Project Lead, 2026-12-24 : oui, la 80-1c d'abord, puis la 80-1d.**
- **Écarts assumés** : **réponse du Project Lead, 2026-12-24 : les dix restent assumés, chacun avec son issue**
  (§ *Écarts assumés* ; dix issues à ouvrir par l'orchestrateur, titres proposés au tableau).

Aucune question ne reste ouverte au Project Lead.

**Décision du Project Lead en validation (2026-12-24, passe 2)** : pour les dates illisibles (AC 3), **variante
simple** — l'ensemble des drapeaux se vide et se recalcule par `commit()` de chaque `DateInput` monté à l'envoi, sans
purge au fil des gestes. Premier recyclage de la fiche (le défaut naissait du correctif de la passe 1).

**Points pour l'orchestrateur (pas des décisions du Project Lead ; validation, passes 1 et 2, 2026-12-24)** :

- **Numéro de l'écart d'accessibilité du code TVA** : la fiche 80-1c (à `5d71f7cc0`, AC-13, l. 477-483) joint cet
  écart à « l'écart **E-7** de la fiche 80-1d » (avis d'attention hors `Notice`, autre problème) ; la 80-1d le tient
  en **E-11**. À corriger dans la 80-1c (renvoi à E-11), pour une issue par problème ; la 80-1d ne touche pas à la
  fiche de la 80-1c.
- **Écarts ajoutés par la validation** (E-11, E-12, et la *Remarque* jointe à E-9) : douze issues à ouvrir au lieu de
  dix ; les annoncer au Project Lead avec les dix qu'il a décidés.
- ***Archiver* désactivé tant que la fiche est modifiée** (AC 17) : variante la plus simple retenue en validation pour
  ne pas perdre une saisie (au lieu d'une phrase au manuel) ; à porter à la connaissance du Project Lead, sans bloquer.
- **Registre it-CH** (« Inserite » / « Inserisca » dans le même formulaire, § *Textes*) : vérifier qu'une issue P4 le
  tient, sinon l'ouvrir.
- **Suivi** : `sprint-status.yaml` de la branche n'a pas de clé `80-1d-…` (fiche `ready-for-dev`) ; le fichier d'epic
  de la branche ne nomme la 80-1d qu'après la fusion de la 80-1c. La fiche ne touche ni à l'un ni à l'autre.

## Dev Notes

- **Composants** (tous dans `frontend/src/lib/components/ui/`, lire leur doc-comment) : `form-field` (`FormField`,
  snippet `children(control)` à étaler ; `id` forcé à `lease-f-<clé>`), `date-input` (`DateInput`, `bind:value` ISO,
  `bind:invalide`, `commit()`), `notice` (`Notice tone="erreur"`,
  snippet `action`), `pagination` (inchangé). Pilotes : `routes/(app)/settings/projects/+page.svelte` (FormField +
  DateInput), `routes/(app)/invoices/+page.svelte` (adresse, `Notice` + *Réessayer*, l. 523-531).
- **`onFormInput`** (l. 232-235) efface l'erreur d'un champ dont l'`id` commence par `lease-f-` : il continue de marcher
  avec `FormField id="lease-f-…"` et les `DateInput` (évènement `input` qui remonte).
- **Drapeaux de date** : un objet de drapeaux par clé (lié par `bind:invalide`) et un objet de références par clé
  (`bind:this`) ; `invalidDates` se construit **à l'envoi** : drapeaux vidés, `commit()` de chaque référence non nulle,
  puis lecture des drapeaux levés (AC 3). Ni `toggleDeposit` ni `removeRent` n'y touchent ; `removeRent` continue de
  purger les **erreurs** `rent-*` (l. 257-261), non les drapeaux. Le miroir désactivé `rent-0-validFrom` montre
  toujours une date lisible : son `commit()` est sans effet.
- **`refusalPlace`** (`lease-helpers.ts`) place les refus du serveur sur des clés `lease-f-<clé>` : clés inchangées ; la
  80-1c place les trois refus du code TVA sous la clé **`vat-code`**, et le champ rendu par `VatCodeSelect`
  (`idPrefix="lease-f"`) a l'`id` **`lease-f-vat-code`** (fiche 80-1c à `5d71f7cc0`, AC-12, AC-13) ; le T0 le revérifie
  sur la branche fusionnée.
- **Ne pas** toucher au serveur, à `leases.api.ts`, aux types, ni à la TVA (80-1c).
- **Données réelles** : rien du NAS ; recette sur base de démonstration.
- Règles du `CLAUDE.md` : commit à chaque étape (`refs #2219`, aucun mot de fermeture), push de la seule branche
  `story/…`, boucle de revue avec la charte **et le manuel** (PDF compris) nommés dans le prompt.

### Références

- Charte : `_bmad-output/planning-artifacts/charte-interface.md` (TE2, TE3, BO1, BO4, BO6, BO7, FO1-FO12, TA4-TA12,
  ME4, ME5, VO2, NA4, NA9, Q5-Q8, décision du 2026-12-15).
- Revue de fusion : `kesh-gate-logs/e80/revue-fusion-main-0290.md`, M-3.
- Fiches : `80-1b-fiche-de-bail-ecran.md` (l'écran d'origine), `98-5-formulaire-qui-dit-ou-corriger.md`,
  `98-6-champ-de-date-suisse.md`, `101-3-factures-erreur-de-chargement.md` (les composants et leurs gardes) ;
  80-1c : `/home/gcorbaz/devel/kesh-80-1c/_bmad-output/implementation-artifacts/80-1c-code-tva-du-bail.md`.

## Dev Agent Record

### Agent Model Used

Opus 5.5 (sous-agent de l'orchestrateur), 2026-12-24 et 2026-12-25.

### Debug Log References

- Notes hors dépôt : `kesh-gate-logs/e80/80-1d/captures-et-controles.md` (captures, contrôles),
  `kesh-gate-logs/e80/80-1d/mutations.md` (onze mutations), images sous `kesh-gate-logs/e80/80-1d/captures/`.
- Erreur rencontrée puis levée : `props_invalid_value` de Svelte (`bind:invalide={undefined}` sur un `DateInput` dont
  la prop a un repli) — les quatre clés fixes de `dateInvalid` sont initialisées à `false`, les lignes du loyer passent
  par un binding de fonction.

### Completion Notes List

**T0 — état relevé sur la branche (tête de départ `4a4e308f1`, 80-1c comprise)** :
- `dates-inventory.test.ts:247` `TOTAL_FICHIERS = 32`, `LeaseForm.svelte` dans `DATES_NATIVES` (l. 47-48) : conforme
  à la fiche (32 → 31).
- `formulaires-inventory.test.ts:255-260` : déjà **47** (« 47 depuis la Story 80-1c »), `BAUX` et la ligne
  `LeaseForm` déjà retirés : **l'AC 5 était fait par la 80-1c**, rien à faire ici.
- `notice-inventory.test.ts` : 17 entrées `EMPLOIS` avant la story, 20 après.
- `leases.spec.ts` : 772 lignes et 14 tests au départ (la fiche disait 664 lignes, relevé à `da46e30cb`) ; 16 tests
  après.
- `LeaseForm.svelte` : 846 lignes au départ (la fiche disait 807), 912 après.
- Code TVA : `id` réel `lease-f-vat-code` (`VatCodeSelect.svelte:89`), clé de `refusalPlace` `vat-code`
  (`lease-helpers.ts:363-367`) : conformes aux attendus.
- `leases_e2e.rs` : 42 `#[sqlx::test]` (route inchangée, non rejoué).
- Les douze issues des écarts assumés (E-1 à E-12) **ne sont pas ouvertes** : recherche `gh` faite, seule #2219 trouvée ;
  laissé à l'orchestrateur (aucune écriture GitHub permise ici). `sprint-status.yaml` n'a pas de clé `80-1d`.

**T1** : 36 tests rouges sur 104 dans six fichiers avant le correctif. Verts dès avant le correctif, par construction
(gardes de régression) : garantie décochée, ligne retirée, « modification : Enregistrer », et les trois tests de garde
« non retenue » (passent faute de garde) — ces trois-là sont prouvés par les mutations M6, M7-M8 et M9.

**T2-T6** : tests des baux 78/78, liste 7/7, fiche 4/4, inventaires verts après chaque étape.

**T7** : 5 clés ajoutées, 1 valeur changée, 3 retirées, dans les quatre catalogues ; `sitesTotal` 5846 → **5848**,
relevé par la garde (« expected 5848 to be 5846 »), entrée datée « 80-1d ». Replis Svelte relus contre fr-CH à
l'octet. `textes_coherents.rs` ne cite aucune de ces clés. Écart : en fr-CH, l'apostrophe typographique ’ (« d’archiver »,
« n’ont ») là où le tableau du § Textes écrit ', pour suivre le catalogue ; les replis suivent.

**T8** : `leases.spec.ts` seul, sur un serveur à moi (port 3190, base `kesh_e2e_80_1d`) : **16 passed**. Changements :
dates à la forme suisse (`1.1.2026` relu `01.01.2026`, `01.07.2026`, `31.12.2026` à Entrée), date illisible (nouveau
test), `#lease-f-endDate-error` et `#lease-f-noticeMonths-error`, archivage direct (test réécrit : verrou pendant
l'envoi, refus dans `lease-banner`, désactivé si modifiée), garde de sortie (nouveau test), pagination à 51 fiches
avec `?offset=50`, Retour depuis une fiche et `?includeArchived=true`, *Réessayer* qui relit. L'assertion de la 80-1c
sur le titre du code TVA est gardée.

**T9** : manuel français, `\item` neufs **sans marqueur R** (à numéroter par l'orchestrateur) :
`factures-recurrentes.tex:31` (bouton *Créer le bail*, *Annuler*), `:32` (dates à la forme suisse, renvoi à
`sec:analytique-creer`), `:43` (refus : date illisible), `:84` (refus : montant illisible), `:201` (refus : taux
illisible), `:229` (vue dans l'adresse, *Annuler* → page 1), `:230` (renvoi à `sec:liste-non-chargee`), `:235`
(*Archiver* désactivé si modifiée), `:236` (garde de sortie). Réécrits : R519, R569 (50), R573 (sans confirmation),
R576 et R577 (« avis d'erreur » au lieu de « bandeau »), l. 21 et l. 217 ; R068 et R1702 nomment la fiche de bail ;
R1720 ajoute « des baux ». Aucun PDF régénéré.

**T10** : seize captures (les quatorze états, 11 et 12 en deux images), base jetable `kesh_80_1d` (port 3191, 52
fiches, une archivée), toutes regardées ; inventaire dans `captures-et-controles.md`. Serveurs arrêtés par PID.

**Mutations** : onze, toutes vues rouges puis restaurées (`mutations.md`) : pagination à 50, `date-format`,
`amount-format`, `rate-format`, `commit()` à l'envoi, instantané recalé après enregistrement, propositions dans
l'instantané (code TVA, compte), lecture seule, *Archiver* désactivé si modifiée, `offset` lu dans l'adresse.

**Contrôles joués ici** (sous `scripts/mem-guard.sh`) : `npm run check` 0 erreur (32 avertissements, aucun des baux) ;
`lint-i18n-ownership` PASS ; `npm run test:unit` 613 fichiers, 11004/11004 ; `npm run build` vert ; `cargo fmt`
vert ; `cargo clippy --workspace --all-targets -D warnings` vert ; `cargo nextest run -p kesh-i18n` 45/45 ;
`cargo nextest run -p kesh-api --test textes_coherents` 79/79 ; E2E `leases.spec.ts` seul 16/16.
**Non joués** (T11, orchestrateur) : gate complet, `gate-ci.sh`, E2E complet ; T11 non coché.

**Propagation** (grep du § Propagation, fait le 2026-12-25) : `type="date"` et `<select` vides dans le domaine ;
`LeaseBanner`, `LeaseArchiveDialog`, `lease-archive-dialog`/`-confirm`, `leases-archive-title`/`-body`,
`leases-err-invalid` : aucun site ; `lease-error-` : ne reste que le snippet des champs hors `FormField` (AC 6), un test
Vitest de ligne de loyer et `lease-error-vat-code` (E2E, compte 0) ; `\b20\b` : seul le commentaire de la route
(« défaut 20 » de l'API, juste) ; « confirmez » absent du chapitre ; `text-destructive` absent du domaine ; « champ de
date de leur navigateur » reste aux deux phrases réécrites, pour les autres écrans (juste).

### File List

Production :
- `frontend/src/lib/features/leases/lease-helpers.ts`
- `frontend/src/lib/features/leases/LeaseForm.svelte`
- `frontend/src/lib/features/leases/LeaseBanner.svelte` (supprimé)
- `frontend/src/lib/features/leases/LeaseArchiveDialog.svelte` (supprimé)
- `frontend/src/routes/(app)/leases/+page.svelte`
- `frontend/src/routes/(app)/leases/[id]/+page.svelte`
- `frontend/src/routes/(app)/leases/new/+page.svelte`
- `crates/kesh-i18n/locales/{fr,de,it,en}-CH/messages.ftl`

Tests :
- `frontend/src/lib/features/leases/lease-helpers.test.ts`
- `frontend/src/lib/features/leases/LeaseForm.test.ts` (nouveau)
- `frontend/src/routes/(app)/leases/page-state.test-helper.svelte.ts` (nouveau)
- `frontend/src/routes/(app)/leases/leases-list-page.test.ts` (nouveau)
- `frontend/src/routes/(app)/leases/[id]/lease-detail-page.test.ts` (nouveau)
- `frontend/src/lib/components/ui/` : `dates-inventory.test.ts`, `notice-inventory.test.ts`
- `frontend/src/lib/shared/i18n-keys.test.ts`
- `frontend/tests/e2e/leases.spec.ts`

Manuel :
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`
- `docs/manual/fr/chapitres/utilisateur/comptabilite-analytique.tex`
- `docs/manual/fr/chapitres/utilisateur/facturation.tex`
- `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex`

## Change Log

- 2026-12-24 — Fiche rédigée (`bmad-create-story`, Opus 5.5, sans interaction) : 17 écarts relevés au code (9 du
  formulaire dont F-2 laissé à la 80-1c, 5 de la liste, 3 de la fiche), plus les deux exceptions des gardes, et 10 écarts
  assumés ; trois questions au Project Lead ; un point pour l'orchestrateur sur la fiche de la 80-1c.
- 2026-12-24 — Réponses du Project Lead reportées (Opus 5.5, fiche seule, aucun code) : Q1 oui (archivage sans
  fenêtre : AC 17 réduit à cette variante, T5, T6 sans l'entrée `LeaseArchiveDialog`, E2E l. 138-140 et 249-275,
  manuel R573, recette 12, Notes de version) ; Q2 oui (AC 18 ferme, T3, test de la garde, manuel, recette 13, Notes de
  version) ; Q3 oui (ordre 80-1c puis 80-1d ; variante inverse et `NativeSelect` retirés, AC 5, Dev Notes). Les dix
  écarts assumés restent assumés : recherche `--state all` faite, aucune issue existante ; dix titres proposés, à
  ouvrir par l'orchestrateur (colonne *Issue*, T0). Décomptes recomptés : 2 modules (inchangé) ; issues : 1 traitée,
  10 à ouvrir ; clés : 4 ajoutées, 1 changée, 3 retirées. Aucune question ne reste ouverte.
- 2026-12-24 — Validation, passe 1 (Fable 5.2), rapport `kesh-gate-logs/e80/validation-80-1d-p1.md` : CRITICAL 0,
  HIGH 0, MEDIUM 5, LOW 10 (15 findings). Prémisses relues au code du worktree (`LeaseForm.svelte:128-135, 183-189,
  232-268, 315, 768-773`, `VatCodeSelect.svelte:63, 89, 260, 317`, `form-field.svelte:60-95`,
  `date-input.svelte:62-71`, `[id]/+page.svelte:90-94`, manuel `comptabilite-analytique.tex:44`, `facturation.tex:75`,
  `conseils-d-utilisation-au-quotidien.tex` R1720, `onboarding.tex:170`, fiche 80-1c à `f9437cba7` l. 160-168 et
  AC-12/13) : **toutes confirmées, aucune écartée**. Remédiés en un lot, fiche seule :
  M1 → AC 18 : instantané de l'état initial réel, recalé par chaque proposition automatique (compte du loyer, code TVA),
  test « fiche neuve sans geste → non retenue » ; M2 → variante la plus simple (consigne de l'orchestrateur) : le code
  TVA reste hors `FormField`, **E-11** ajouté (composant du contributeur non touché, toujours deux modules), AC 1, 6, 7,
  tableau de l'ordre ; le défaut d'`id` de la 80-1c (M2-2) va aux *Points pour l'orchestrateur* ; M3 → § Manuel : R068,
  R1702, R1720 et la phrase de la garde au patron d'`onboarding.tex:170` ; M4 → AC 17 : *Archiver* désactivé avec bulle
  tant que la fiche est modifiée (variante simple, clé `leases-archive-dirty-hint`) ; M5 → AC 3 : drapeaux de date des
  seuls champs affichés, purgés par `toggleDeposit` et `removeRent`, deux tests. LOW : L1 ligne de l'ordre réécrite,
  ancien point pour l'orchestrateur retiré ; L2 T0 relève lignes, sélecteurs, `% R###` et `id` après la fusion de la
  80-1c ; L3 AC 6 (ce qui reste hors `FormField`, snippet en `text-error`) ; L4 fin du bail `optional`/`required` selon
  la durée ; L5 remarque jointe à E-9 ; L6 `lastPageOffset` sorti des tests rouges, tests ajoutés pour AC 2, 14, 16,
  état simulé dit ; L7 l. 210 à l'inventaire, E2E de la garde ; L8 51 fiches par l'API sur base jetable ; L9 prémisse
  de Q2 annotée (datée) ; L10 registre it-CH écrit au § Textes, `sprint-status.yaml` et issue P4 laissés à
  l'orchestrateur (hors de la fiche). Propagation : grep sur « dix », « treize », `lease-error-`, `leases-archive-`,
  « non enregistr », « champ de date de leur navigateur » dans toute la fiche ; § Propagation complété. Décomptes
  recomptés : clés 5 ajoutées, 1 changée, 3 retirées ; champs à `FormField` 15 (11 facultatifs + 4 obligatoires) sur
  17 ; écarts assumés 11 (E-1 à E-11 au tableau) ; issues 1 traitée, 11 à ouvrir ; modules 2 (inchangé).
- 2026-12-24 — Validation, passe 2 (Opus 5.5) ; variante simple approuvée par le Project Lead. Rapport
  `kesh-gate-logs/e80/validation-80-1d-p2.md` : CRITICAL 0, HIGH 0, MEDIUM 1, LOW 8 (9 findings). Prémisses relues au
  code du worktree (`date-input.svelte:59-71, 74-86`, `LeaseForm.svelte:257-276, 315, 445, 802`,
  `AccountAutocomplete.svelte:294-296, 593, 596`, `invoices/[id]/+page.svelte:1491-1513`,
  `factures-recurrentes.tex:30`, `comptabilite-analytique.tex:31`) et à la fiche 80-1c à `5d71f7cc0` (AC-12, AC-13,
  l. 415-427, 477-483) : **toutes confirmées, aucune écartée**. Remédiés en un lot, fiche seule :
  M1 (premier recyclage, né du correctif M5 de la passe 1) → variante simple approuvée par le Project Lead : AC 3
  réécrit (ensemble vidé puis `commit()` de chaque `DateInput` monté à l'envoi, aucune purge dans `toggleDeposit` ni
  `removeRent`), T3, Dev Notes, § des décisions ; test rouge ajouté (trois lignes, date illisible en ligne 2, ligne 3
  retirée → envoi refusé, aucun appel) et test de la date tapée lue au clic direct ; tout ce qui décrivait la purge
  retiré. LOW : L1 clé `vat-code` et `id` `lease-f-vat-code` (`idPrefix="lease-f"`) au tableau de l'ordre, E-11, T0,
  Dev Notes et § Propagation ; point périmé du défaut d'`id` retiré ; L2 E-11 gardé (une issue par problème), point
  pour l'orchestrateur : la 80-1c renvoie encore à E-7 ; L3 AC 6 : le snippet garde `role="alert"` ; L4 AC 6 :
  `ariaLabel` passé à `AccountAutocomplete`, **E-12** ajouté pour `aria-invalid` et `aria-required` ; L5 § Manuel :
  R519 réécrite au patron de R002, tâche ferme ; L6 AC 17 : patron du `<span>` enveloppant ; L7 AC 18 : angle mort
  assumé écrit ; L8 § Manuel (R569) : *Annuler* ramène à la première page, archives masquées. Propagation : grep sur
  `vatCodeId`, `lease-f-vat-code-vat-code`, « purge », « remis à faux », « onze », `E-7`, `E-1 à E-1` dans toute la
  fiche (seules restent les entrées passées du Change Log et les « onze facultatifs »). Décomptes recomptés : écarts
  assumés 12 (E-1 à E-12 au tableau) ; issues 1 traitée, 12 à ouvrir ; clés 5 ajoutées, 1 changée, 3 retirées
  (inchangé) ; champs à `FormField` 15 (11 + 4) sur 17 (inchangé) ; modules 2 (inchangé, `AccountAutocomplete` non
  modifié).
- 2026-12-25 — Développement (`bmad-dev-story`, Opus 5.5, sous-agent) : T0 à T10 faits, T11 laissé à l'orchestrateur.
  Commits `aa8c02dda` (T1, rouges) à `52fafa5b0` (T8), puis ce compte rendu. Nombres réalignés au T0 : `leases.spec.ts`
  664 → 772 lignes au départ (16 tests à l'arrivée), `LeaseForm.svelte` 807 → 846 au départ, `formulaires-inventory`
  déjà à 47 (AC 5 fait par la 80-1c) ; `TOTAL_FICHIERS` 32 → 31 ; `EMPLOIS` de `Notice` 17 → 20 ; `sitesTotal`
  5846 → 5848. Onze mutations vues rouges. Contrôles joués : voir *Completion Notes*. Neuf `\item` neufs du manuel sans
  marqueur R. Écarts : apostrophe typographique en fr-CH ; douze issues des écarts assumés non ouvertes (aucune
  écriture GitHub permise au sous-agent).
- 2026-12-25 — Revue de code (`bmad-code-review`), entrée vivante. **Passe 1** (Fable 5.2, complète, contexte frais),
  rapport `kesh-gate-logs/e80/revue-80-1d-p1.md` : CRITICAL 0, HIGH 0, MEDIUM 3, LOW 8 (11 findings). Prémisses relues
  au code de `228a62898` (`+page.svelte:72-76, 81, 156, 237`, `LeaseForm.svelte:400`, `lease-detail-page.test.ts`,
  `invoices/+page.svelte:259-267` pour le patron sans toast) : **toutes confirmées, aucune écartée**. Remédiation
  (sous-agent Opus 5.5, décisions de l'orchestrateur), finding par finding :
  M1 test du repli « page vidée → dernière page » (`?offset=100`, 51 fiches → `goto('/leases?offset=50')`) ;
  M2 test de la case des archivés gardée par *Suivant* et par *Réessayer* ; M3 `role="alert"` et `text-error` du
  snippet `fieldError` (`LeaseForm.test.ts`) — tous trois prouvés par les mutations A, B, B', D, D'
  (`kesh-gate-logs/e80/80-1d/revue-p1-mutations.md`), aucun code de production ; L1 toast d'erreur de la liste retiré
  (`+page.svelte`, patron des factures), Vitest `notifyError` non appelé, E2E `aucunToast` prouvé par mutation, aucune
  clé i18n retirée ; L2 et L3 ajoutés aux écarts E-9 et E-6 ; L4 le test lit le texte de la bulle ; L5 et L6 angles
  morts assumés à l'AC 12 ; L7 capture `15b-fiche-code-tva.png` (société inscrite) et note de la capture 11a à
  l'inventaire ; L8 T0 dit que les douze issues restent à ouvrir par l'orchestrateur, `Status: review`. Commits
  `3e6ded717`, `bcaaebb38`, `ba52c2431` et celui de cette entrée. Contrôles joués : `npm run check` 0 erreur,
  `lint-i18n-ownership` PASS, `test:unit` 11006/11006, `build` vert, `leases.spec.ts` seul 16 passed ; aucun catalogue
  changé (Rust non rejoué). Restent : passe 2 (modèle différent), gate complet et E2E complet (T11).

  **Passe 2 (Sonnet 5.5), ciblée** sur la seule remédiation `228a62898..74d6bc227` : **0 CRITICAL, 0 HIGH, 0 MEDIUM,
  1 LOW** (rapport `kesh-gate-logs/e80/revue-80-1d-p2-ciblee.md`) ; le LOW (taille `text-xs` de l'erreur d'une ligne
  de loyer, non figée par un test) est déjà déclaré à l'écart E-9, sans changement. **Boucle de revue terminée** :
  3 MEDIUM + 8 LOW → 0 MEDIUM + 1 LOW ; modèles Fable 5.2, Sonnet 5.5. Reste avant `done` : gate complet et E2E
  complet (T11, run `80-1d` du serveur d'exécution), les douze issues des écarts, les marqueurs R à la fusion.
