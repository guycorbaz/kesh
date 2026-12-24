# Story 80-1d : les baux à la charte d'interface

Status: ready-for-dev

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
| remplace le `<select>` du taux (`LeaseForm.svelte:584-599`) par `VatCodeSelect`, avec un libellé « Code TVA (facultatif) » écrit à la main | la 80-1d met ce champ dans `FormField` (libellé, aide, erreur), sans toucher à `VatCodeSelect` ni à ses règles |
| retire `getVatRates`, l'avis « taux désactivé », la marque « Taux désactivé » de la liste, et les clés du taux | la 80-1d ne touche à rien de la TVA ; elle garde l'avis `lease-vat-code-issue` de la 80-1c tel quel (écart E-7) |
| **doit** retirer la ligne `LeaseForm.svelte` de `SELECTS_BRUTS` (`formulaires-inventory.test.ts:67`) et passer le total de 48 à 47 (l. 258-261) : la garde « toute ligne de la table écrit encore un `<select>` brut » (l. 247-250) **rougit** dès que le `<select>` disparaît. La fiche de la 80-1c dit le contraire (« inchangé, l'autre story l'en sortira », l. 139-140) : **à corriger dans la 80-1c** (point pour l'orchestrateur, § *Questions*) | la 80-1d vérifie l'absence de la ligne et retire la constante `BAUX` si elle reste (l. 48-49) ; elle retire seule la ligne de `DATES_NATIVES` |
| change les tests E2E du taux (`leases.spec.ts:101, 403, 452-497, 610-636`) | la 80-1d ne les reprend pas ; elle change les autres (§ *Inventaire des tests*) |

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

| N° | Règle | Ce qui reste | Tenu par | Issue |
|---|---|---|---|---|
| E-1 | TE3, EP4 | en-tête de fiche sans lien de retour ni pastille d'état | `DetailHeader` (à créer) | à ouvrir par l'orchestrateur : « Fiche d'un bail : en-tête sans lien de retour ni pastille d'état (charte TE3, EP4 ; attend `DetailHeader`) » |
| E-2 | FO7 | montants saisis dans un `Input` (loyer, garantie), sans alignement à droite ni deux décimales posées | `AmountInput` (à créer) | à ouvrir par l'orchestrateur : « Fiche d'un bail : loyer et garantie saisis sans alignement à droite ni deux décimales posées (charte FO7 ; attend `AmountInput`) » |
| E-3 | FO12 | Ctrl+S n'enregistre pas la fiche | `FormFooter` (à créer) ; BO1 est appliqué à la main en attendant (F-7) | à ouvrir par l'orchestrateur : « Fiche d'un bail : Ctrl+S n'enregistre pas (charte FO12 ; attend `FormFooter`) » |
| E-4 | TA5, Q6 | liste vide sans bouton de création (le texte nomme le bouton de l'en-tête) | `EmptyState` (action à ajouter) | à ouvrir par l'orchestrateur : « Liste des baux vide : pas de bouton de création (charte TA5, Q6 ; action d'`EmptyState` à ajouter) » |
| E-5 | NA9 | adresses `/leases`, `/leases/{id}`, et non `/<domaine>/<objet>` | menu par domaine (tranche 2 de C2) ; aucune route de Kesh n'a encore son domaine | à ouvrir par l'orchestrateur : « Baux : adresses `/leases` et `/leases/{id}` hors de la forme `/<domaine>/<objet>` (charte NA9 ; menu par domaine) » |
| E-6 | CO5 | fiche en lecture seule rendue par un `<fieldset disabled>` (aspect « désactivé », non « lecture seule ») | `Input`, `FormField` (état lecture seule à définir) | à ouvrir par l'orchestrateur : « Fiche d'un bail archivé : la lecture seule s'affiche comme des champs désactivés (charte CO5 ; état lecture seule d'`Input` et `FormField` à définir) » |
| E-7 | ME4 | avis d'attention (doublon, l. 788-795 ; avis du code TVA de la 80-1c) en `bg-badge-warning` écrit à la main | `Notice` : seul le ton `erreur` existe | à ouvrir par l'orchestrateur : « Fiche d'un bail : avis d'attention (doublon, code TVA) en couleur écrite à la main (charte ME4 ; `Notice` sans ton attention) » |
| E-8 | ME1 | toasts « Fiche de bail enregistrée. » / « créée. » sans nommer le bail | — (cas rare, sans effet sur les comptes) | à ouvrir par l'orchestrateur : « Fiche d'un bail : les toasts « enregistrée » et « créée » ne nomment pas le bail (charte ME1) » |
| E-9 | AC3 | les champs des lignes du loyer (date, montant) n'ont pas de libellé visible (`aria-label`, l. 455, 462, 475) : `FormField` ne s'y emploie pas, leur erreur reste reliée à la main | `FormField` (pas de variante sans libellé visible) | à ouvrir par l'orchestrateur : « Fiche d'un bail : date et montant des lignes du loyer sans libellé visible, erreur reliée à la main (charte AC3 ; `FormField` sans variante sans libellé) » |
| E-10 | AC3 | `ContactPicker` (locataire) ne reçoit que `id` : ni `aria-describedby` ni `aria-invalid` (`lib/components/invoices/ContactPicker.svelte:45-56`) ; son erreur s'affiche sous le champ sans lui être reliée | composant partagé, hors du domaine des baux | à ouvrir par l'orchestrateur : « `ContactPicker` : ni `aria-describedby` ni `aria-invalid`, l'erreur du champ ne lui est pas reliée (charte AC3) » |

## Critères d'acceptation

**Dates (F-1, F-6)**

1. `LeaseForm.svelte` n'écrit plus aucun `type="date"` : les six champs passent à `DateInput`
   (`$lib/components/ui/date-input`), `value` liée restant au format `AAAA-MM-JJ`. Les identifiants `lease-f-<clé>` sont
   conservés (passés à `FormField id=…` ou au `DateInput` des lignes), pour `focusFirst`, `onFormInput` et `refusalPlace`.
2. Le miroir de la première ligne (`rent-0-validFrom`) reste un `DateInput` désactivé qui montre la date d'entrée à la
   forme suisse.
3. Un texte de date illisible bloque l'envoi : `validateLeaseForm` reçoit l'ensemble des clés de date illisibles et rend
   pour chacune un refus `'date-format'` (qui l'emporte sur `'required'`), affiché « Saisissez une date au format
   04.12.2026. » (clé existante `common-err-date-format`) sous le champ, focus sur le premier fautif ; le message
   s'efface quand la valeur change. Un clic direct sur *Enregistrer*/*Créer le bail* lit la date tapée (sortie du champ
   avant l'envoi ; au besoin `commit()` des `DateInput`, voir leur doc-comment).
4. La garde `dates-inventory.test.ts` ne porte plus `LeaseForm.svelte` (l. 47-48 retirées) ; `TOTAL_FICHIERS` passe de
   **32 à 31** (l. 247), commentaire l. 246 mis à jour (« 31 à la story 80-1d, `LeaseForm.svelte` sorti »). Recompte :
   la garde « le total » (l. 194-197) le confirme.

**Liste de choix (F-2)**

5. `LeaseForm.svelte` n'écrit plus de `<select>` (par la 80-1c, fusionnée avant, Q3). La garde
   `formulaires-inventory.test.ts` ne porte plus la ligne l. 67 ni la constante `BAUX` (l. 48-49) ; total **47** lignes
   (l. 258-261 : « 48 fichiers à `<select>` brut au relevé, moins l'exempté »), commentaire d'en-tête l. 28-32 mis à jour.

**Champs (F-3, F-4, F-5)**

6. Chaque champ à libellé visible passe par `FormField` (`$lib/components/ui/form-field`) : libellé au-dessus, aide
   dessous (les aides actuelles `lease-end-help`, `lease-due-help`, `lease-account-help`, et les aides TVA de la 80-1c),
   erreur sous le champ en jeton `error`. Le snippet `fieldError`, `inv` et `desc` ne servent plus qu'aux lignes du loyer
   (E-9). `AccountAutocomplete` reçoit `describedBy` de `FormField` ; `ContactPicker` reçoit `id` (E-10).
7. Plus aucun astérisque ; les champs facultatifs portent « (facultatif) » par `FormField optional` (clé existante
   `common-optional`), les obligatoires `required`. Facultatifs : adresse de l'objet, fin du bail, échéance, code TVA
   (80-1c), préavis, termes de résiliation, taux de référence, IPC, dernière adaptation, montant, banque et date de la
   garantie, remarque. Obligatoires : locataire, objet loué, date d'entrée, compte du loyer.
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
    fiche ramène la même vue.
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
    est désactivé pendant l'envoi (BO6).
18. Garde « modifications non enregistrées » (**Q2**, Project Lead, 2026-12-24) : `LeaseForm` appelle
    `guardUnsavedChanges({ isDirty })`, `isDirty` comparant les valeurs courantes à celles du chargement (ou de la fiche
    vide) ; l'instantané se recale **avant** `onSaved` (sinon la redirection vers la fiche créée serait retenue) ; en
    lecture seule, jamais sale.

**Transverse**

19. Aucun appel à l'API ne change (mêmes routes, mêmes corps) ; aucune règle de contrôle ne change hormis la lecture des
    dates illisibles (AC 3), qui empêche un envoi que le champ natif rendait impossible.
20. L'en-tête de `LeaseForm.svelte` (l. 1-15) est réécrit pour dire l'état réel (composants employés, écarts E-6, E-9,
    E-10).

## Pagination — rien côté serveur

`crates/kesh-api/src/routes/leases.rs:38-41` : `MAX_LIST_LIMIT = 100`, `DEFAULT_LIST_LIMIT = 20` ; `limit` de 1 à 100
accepté (l. 409-413). Le client envoie déjà `limit` explicitement (`+page.svelte:55`) : passer à 50 ne touche ni le
serveur ni `docs/api-external.md:2480` (« 20 par défaut » reste vrai du serveur). La lecture du formulaire
(`LEASE_LOOKUP_LIMIT = 100`, `lease-helpers.ts:41`) ne change pas.

## Tâches

- [ ] **T0 — Préalable** : partir de la branche d'epic **après** la fusion de la 80-1c ; vérifier que `SELECTS_BRUTS`
      ne porte plus `LeaseForm.svelte` (sinon AC 5 ici) ; vérifier que les dix issues des écarts assumés sont ouvertes
      et leurs numéros écrits au tableau (§ *Écarts assumés*).
- [ ] **T1 — Tests rouges d'abord** (AC 3, 4, 5, 8, 10-14) — voir § *Tests qui rougissent sans le correctif* ; commit.
- [ ] **T2 — `lease-helpers.ts`** : `LEASE_PAGE_SIZE = 50` ; `ClientError` (`'date-format'`, `'amount-format'`,
      `'rate-format'`) ; `validateLeaseForm(values, …, invalidDates: ReadonlySet<string>)` ; lecture et écriture des
      paramètres d'adresse de la liste en fonctions pures (`leaseListStateFromUrl`, `leaseListSearch`), testées.
- [ ] **T3 — `LeaseForm.svelte`** : `FormField`, `DateInput` (six, `bind:invalide` par clé), astérisques retirés,
      `optional`/`required`, `clientMessage` (trois cas), pied (AC 9), garde de sortie (AC 18), en-tête (AC 20).
- [ ] **T4 — Liste** (`+page.svelte`) : AC 10 à 14.
- [ ] **T5 — Fiche** : `Notice` à la place de `LeaseBanner` (supprimer le fichier) ; *Archiver* en contour ;
      archivage sans fenêtre (AC 17) : supprimer `LeaseArchiveDialog.svelte`.
- [ ] **T6 — Gardes** : `dates-inventory.test.ts` (32 → 31), `formulaires-inventory.test.ts` (47, `BAUX` retiré),
      `notice-inventory.test.ts` (`EMPLOIS` : `routes/(app)/leases/+page.svelte: 1`, `routes/(app)/leases/[id]/+page.svelte: 1`,
      `routes/(app)/leases/new/+page.svelte: 1`) —
      entrées justifiées par cette story (la liste « ne grandit qu'avec un déploiement voulu »).
- [ ] **T7 — Textes (quatre locales)** — § *Textes* ; replis Svelte égaux à la valeur fr-CH ; compteurs des gardes i18n
      (`sitesTotal` de `i18n-keys.test.ts` et suivants) recomptés **par la garde**, entrée datée « 80-1d ».
- [ ] **T8 — E2E** `leases.spec.ts` — § *Inventaire des tests*.
- [ ] **T9 — Manuel** — § *Manuel*.
- [ ] **T10 — Recette visuelle** — § *Recette visuelle*.
- [ ] **T11 — Gates** — § *Gates* ; puis grep du symptôme (§ *Propagation*).

## Textes (quatre locales)

| Clé | fr-CH | de-CH | it-CH | en-CH | Sort |
|---|---|---|---|---|---|
| `leases-list-retry` | Réessayer | Erneut versuchen | Riprova | Retry | ajoutée (valeurs d'`invoice-list-retry`) |
| `leases-create-submit` | Créer le bail | Mietvertrag erstellen | Crea il contratto | Create lease | ajoutée |
| `leases-err-amount-format` | Saisissez un montant en francs, par exemple 1'250.00. | Geben Sie einen Betrag in Franken ein, zum Beispiel 1'250.00. | Inserite un importo in franchi, per esempio 1'250.00. | Enter an amount in francs, for example 1'250.00. | ajoutée |
| `leases-err-rate-format` | Saisissez un taux en pour cent, par exemple 1.75. | Geben Sie einen Satz in Prozent ein, zum Beispiel 1.75. | Inserite un tasso in percento, per esempio 1.75. | Enter a rate in percent, for example 1.75. | ajoutée |
| `leases-list-load-error` | Les baux n'ont pas pu être chargés. | Die Mietverträge konnten nicht geladen werden. | Non è stato possibile caricare i contratti di locazione. | The leases could not be loaded. | valeur changée (le bouton remplace « rechargez la page ») |
| `leases-err-invalid` | — | — | — | — | retirée si plus employée |
| `leases-archive-title`, `leases-archive-body` | — | — | — | — | retirées (archivage sans fenêtre, Q1) |

Décompte des clés (recompté sur ce tableau) : **4 ajoutées**, **1 valeur changée**, **3 retirées** (`leases-err-invalid`
sous réserve du grep, et les deux clés de la fenêtre d'archivage) ; chacune dans les quatre catalogues.

Réemployées sans changement : `common-err-date-format`, `common-optional`, `common-save`, `common-saving`,
`common-cancel`, `leases-banner-reload`. Mesurer chaque texte neuf au glossaire (`docs/i18n-glossaire.md`) ; « bail »
reste « Mietvertrag » / « contratto » / « lease » comme dans les clés existantes. Contrôle Rust :
`crates/kesh-api/tests/textes_coherents.rs` ne cite aucune de ces clés (grep fait le 2026-12-24) ; le refaire après coup.

## Manuel (`docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`)

Ce qui change de visible, à écrire (une règle, une fois ; ailleurs on renvoie) :

- l. 19-21 (créer) : le bouton de création s'appelle *Créer le bail* ; l. 57, 96, 136, 180 (*Enregistrer* en
  modification) restent justes — relire chacune selon qu'elle décrit une création ou une modification.
- **Dates** : une phrase qui dit que les dates de la fiche se saisissent à la forme suisse `04.12.2026`, avec renvoi au
  § des règles de saisie déjà écrites (`comptabilite-analytique.tex:37-40`, R058-R064, `\S\ref{sec:analytique-creer}`),
  sans les redire ; ajouter au tableau des refus la ligne « un texte illisible dans une date, par « Saisissez une date
  au format 04.12.2026. » ».
- **Champs facultatifs** : une phrase (les champs facultatifs portent « (facultatif) ») si le chapitre décrit les champs.
- **Refus** : « Valeur illisible » n'apparaît nulle part au chapitre (grep fait) ; ajouter les deux messages de format
  (montant, taux de référence) au tableau des refus de leur section, avec cause et remède.
- **R569** (l. 192) : « La liste montre **50** baux par page… » ; ajouter que la page et la case des archivés restent
  dans l'adresse (retour, signet).
- **Liste non chargée** : une phrase de renvoi, « Si la liste n'a pas pu être chargée, voir le
  \S\ref{sec:liste-non-chargee}. » (patron de `carnet-d-adresses.tex:141`).
- **R573** (l. 196) et l. 181 « puis confirmez » : l'archivage ne demande plus de confirmation (Q1) ; retirer
  « puis confirmez » et dire qu'un clic sur *Archiver* archive aussitôt et que *Réactiver* le défait ; la phrase « Le
  lot du mois ignorera ce bail » reste dite ailleurs (l. 173).
- **Modifications non enregistrées** (Q2) : une phrase qui dit que quitter une fiche de bail modifiée sans
  l'enregistrer demande confirmation, avec renvoi au § où le manuel décrit déjà cette fenêtre s'il en a un (grep
  « non enregistr » sur `docs/manual/fr/`), sinon la phrase complète, une fois.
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
« modifications non enregistrées ».

## Tests qui rougissent sans le correctif

Vitest (écrits en T1, rouges avant T2-T6) :

- `lib/features/leases/lease-helpers.test.ts` : `LEASE_PAGE_SIZE` vaut 50 (l. 376 dit 20 aujourd'hui) ;
  `lastPageOffset(51, 50) === 50` ; `validateLeaseForm` rend `'date-format'` pour une clé de date illisible (y compris
  `rent-1-validFrom`, et prioritaire sur `'required'`), `'amount-format'` pour `abc` au loyer et à la garantie,
  `'rate-format'` pour `1,7x` au taux de référence ; lecture et écriture des paramètres d'adresse (défauts omis, valeur
  illisible → défaut, `offset` négatif → 0).
- **Nouveau** `lib/features/leases/LeaseForm.test.ts` (testing-library, API simulée ; patron des tests de page de
  `routes/(app)/settings/projects/`) : aucun `input[type=date]` ni `select` rendu ; « (facultatif) » sur les treize
  facultatifs et aucun `*` dans un libellé ; une date tapée `31.02.2026` puis envoi → message `common-err-date-format`
  sous `#lease-f-startDate`, `aria-invalid="true"`, focus sur le champ, aucun appel `createLease` ; `4.1.2026` envoie
  `2026-01-04` ; pied : *Annuler* précède l'action, l'action dit « Créer le bail » sans fiche et « Enregistrer » avec ;
  garde de sortie (AC 18) : une modification puis navigation → navigation retenue ; après enregistrement → non
  retenue ; fiche en lecture seule modifiée par rien → non retenue.
- **Nouveau** `routes/(app)/leases/leases-list-page.test.ts` : `listLeases` appelé avec `limit: 50` ; adresse
  `?includeArchived=true&offset=50` → appel avec ces valeurs ; changement de page → `goto` avec `?offset=50`
  `replaceState` ; échec → `Notice` et *Réessayer* qui rappelle `listLeases` ; pendant une relecture, `aria-busy="true"`.
- Gardes : retirer les lignes de `DATES_NATIVES` et `SELECTS_BRUTS` **avant** le correctif fait rougir « tout fichier
  qui écrit … est à la table » ; ajouter les `EMPLOIS` de `Notice` avant fait rougir « les fichiers qui emploient Notice
  égalent la liste close ».

## Inventaire des tests touchés par le changement de composant

`frontend/tests/e2e/leases.spec.ts` (664 lignes ; sélecteurs `data-testid` et `id`, jamais un libellé traduit) :

| Lignes | Ce qui vise l'ancien écran | À faire |
|---|---|---|
| 105, 108, 130, 196, 197, 214 | `fill('AAAA-MM-JJ')` sur les dates natives | `DateInput` accepte la forme ISO (`swiss-date-parse.ts:7-8`) : ces lignes passent encore ; en écrire **au moins deux** à la forme suisse (`01.01.2026`) et vérifier l'affichage relu (`toHaveValue('01.01.2026')`) ; ajouter un cas de date illisible (message, aucun envoi). |
| 208, 211 | `getByTestId('lease-error-endDate')`, `aria-invalid` sur `#lease-f-endDate` | `FormField` n'a pas de `data-testid` d'erreur : viser `#lease-f-endDate-error` (`form-field.svelte`, `${champId}-error`). |
| 630, 635 | `lease-error-noticeMonths` | idem, `#lease-f-noticeMonths-error` (le test vit avec la 80-1c pour sa partie TVA, l. 631-632). |
| 138-140, 249-275 | fenêtre d'archivage (`lease-archive-dialog`, `-confirm`, `-cancel`, `-error`) | archivage direct (AC 17) : plus de fenêtre ; réussite par le toast, refus dans `lease-banner`. |
| 328, 335, 375-383 | `lease-banner`, `lease-banner-reload` | inchangés (testids conservés sur `Notice` et son action). |
| 567-606 | pagination « vingt par page » : 21 fiches, `toHaveCount(20)`, formule `(total-1)/20` | 51 fiches, 50 par page, formule `/50` ; vérifier `?offset=50` dans l'adresse et le retour depuis une fiche. |
| 640-664 | `leases-load-error` | garder le testid (`Notice`) ; ajouter *Réessayer* qui relit (route levée, puis liste visible). |
| 99-116 | parcours de création | bouton `lease-save` conservé (testid inchangé), libellé « Créer le bail » non visé. |
| 518-523 | contrôle axe de la fiche | à rejouer : `FormField` change les liaisons ARIA. |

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
`leases-archive-`, « confirmez » dans le chapitre,
`leases-err-invalid`, `lease-error-` sur tout le dépôt ; `\*` dans les libellés de `LeaseForm.svelte` ; `text-destructive`
dans le domaine des baux (seul un bouton irréversible y aurait droit : aucun).

## Modules comptés

1. `frontend/src/lib/features/leases` (avec ses routes `routes/(app)/leases`) ;
2. `kesh-i18n` (catalogues).

Ne comptent pas : les gardes de `components/ui/*.test.ts` (tests seuls), la fiche, le manuel. **Deux modules** : sous
la borne de cinq.

**Issues** : une traitée, #2219 ; dix à ouvrir pour les écarts assumés E-1 à E-10 (§ *Écarts assumés*), qui ne se
traitent pas ici.

## Notes de version

*À fondre dans l'entrée des baux de la v0.30.0 (les baux y paraissent pour la première fois) :* « La fiche de bail suit
la présentation commune de Kesh : les dates se saisissent à la forme suisse (04.12.2026), les champs facultatifs sont
marqués, la liste montre 50 baux par page et garde la page et l'affichage des baux archivés dans l'adresse ; une liste
qui n'a pas pu se charger propose *Réessayer* ; quitter une fiche modifiée sans l'enregistrer demande confirmation. »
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
  (`guardUnsavedChanges`) mais n'est employé que par un réglage. **Recommandation : oui**, ici : la fiche compte une
  vingtaine de champs et un clic sur *Annuler* les perd. À défaut, F-9 devient un écart assumé.
  **Réponse du Project Lead, 2026-12-24 : oui, garde « modifications non enregistrées » sur la fiche d'un bail** (AC 18).
- **Q3 — Ordre avec la 80-1c.** **Recommandation : 80-1c d'abord**, puis 80-1d (motif au § *Ordre*).
  **Réponse du Project Lead, 2026-12-24 : oui, la 80-1c d'abord, puis la 80-1d.**
- **Écarts assumés** : **réponse du Project Lead, 2026-12-24 : les dix restent assumés, chacun avec son issue**
  (§ *Écarts assumés* ; dix issues à ouvrir par l'orchestrateur, titres proposés au tableau).

Aucune question ne reste ouverte au Project Lead.

**Point pour l'orchestrateur (pas une décision du Project Lead)** : la fiche de la 80-1c (l. 139-140) laisse
`LeaseForm.svelte` dans `SELECTS_BRUTS` alors qu'elle retire le `<select>` : sa propre garde Vitest rougirait
(`formulaires-inventory.test.ts:247-250`). À corriger dans sa validation : la 80-1c retire la ligne et passe le total à
47 ; la 80-1d retire alors la constante `BAUX` si elle est restée.

## Dev Notes

- **Composants** (tous dans `frontend/src/lib/components/ui/`, lire leur doc-comment) : `form-field` (`FormField`,
  snippet `children(control)` à étaler ; `id` forcé à `lease-f-<clé>`), `date-input` (`DateInput`, `bind:value` ISO,
  `bind:invalide`, `commit()`), `notice` (`Notice tone="erreur"`,
  snippet `action`), `pagination` (inchangé). Pilotes : `routes/(app)/settings/projects/+page.svelte` (FormField +
  DateInput), `routes/(app)/invoices/+page.svelte` (adresse, `Notice` + *Réessayer*, l. 523-531).
- **`onFormInput`** (l. 232-235) efface l'erreur d'un champ dont l'`id` commence par `lease-f-` : il continue de marcher
  avec `FormField id="lease-f-…"` et les `DateInput` (évènement `input` qui remonte).
- **`refusalPlace`** (`lease-helpers.ts`) place les refus du serveur sur des clés `lease-f-<clé>` : clés inchangées.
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

### Debug Log References

### Completion Notes List

### File List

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
