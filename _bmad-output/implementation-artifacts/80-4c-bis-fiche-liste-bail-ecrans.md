# Story 80-4c-bis : fiche et liste de bail, écrans

Status: draft (passe 1 de validation remédiée le 2026-12-26 ; passe suivante à lancer)

*Née le 2026-12-26 de la coupe de la 80-4c, décidée par le Project Lead le même jour. Son contenu vient de cette
fiche, rédigée sur `story/80-4-fiches` à `c35718736` et jamais validée ; rien n'y est neuf, sauf ce que le Change
Log déclare. Sources : le fichier d'epic (§ 80-4c-bis), le modèle (`modele-baux-charges.md`, § 2 et § 4.1), les contrats
des fiches 80-4a, 80-4b, 80-5a et 80-5a-bis, la fiche 80-4c, la charte d'interface, les fiches 80-1b et 80-1d, le code du
frontend relu à cette tête. Le serveur de la 80-4b n'est pas encore livré : ses noms sont repris de sa fiche et se
recontrôlent au T0.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au tag). Branche :
`story/80-4c-bis-fiche-liste-bail-ecrans`, partie de `epic/80-baux-loyers` après les 80-4b et 80-4c. **Aucune migration,
aucun code serveur.** Dépend de : 80-4b, 80-4c. Bloque : 80-5b, et la publication de l'epic (l'écran des baux ne fonctionne
pas entre la 80-4b et cette story).

## Ce qui est déjà décidé

Les numéros « D » sont ceux de la 80-4c d'avant la coupe, gardés.

- **D1 — Trois notions à l'écran** : l'immeuble, l'objet (80-4c), le bail (ici), chacune en une phrase, celle du modèle
  (§ 2).
- **D2 — Un bail porte un seul objet** ; deux objets, deux baux.
- **D3 — Ni le locataire ni l'objet d'un bail ne se changent** (80-4b, AC-11).
- **D4 — Deux régimes de charges offerts** : « comprises » et « au décompte, sans acompte ». Forfait et acompte
  n'apparaissent pas : ils viennent avec l'Epic 117.
- **D5 — Une aide au petit bailleur**, guidée et simple : une phrase par choix ; un rôle ne voit pas ce qu'il ne peut pas
  faire ; 50 lignes par page ; un seul thème, clair.
- **D6 — Le sélecteur de code TVA du bail** reste celui du contributeur, sans changement.
- **D7 — `frontend/tests/e2e/leases.spec.ts` est rétabli ici** : la 80-4b le suspend en entier.

## Story

En tant que petit bailleur,
je veux créer un bail en choisissant l'objet dans une liste, dire à quel rythme je facture, et retrouver mes baux par
immeuble,
afin que Kesh sache à qui je loue quoi, et quand facturer.

## État des lieux (relu au code le 2026-12-26, `c35718736`)

- **Domaine des baux** — `frontend/src/lib/features/leases/` : `LeaseForm.svelte` (huit sections, `id` `lease-f-<clé>`),
  `lease-helpers.ts` (`leaseListStateFromUrl`, `leaseListSearch`, `findDuplicateLease`, `syncFirstRent`, `refusalPlace`,
  `FIELD_INVALID_FIELDS`, `validateLeaseForm`, `buildLeaseBody`), `leases.api.ts`, `leases.types.ts` (`objectLabel`,
  `rents`), `LeaseForm.test.ts`, `lease-helpers.test.ts`.
- **Pages** — `frontend/src/routes/(app)/leases/` : la liste, `new/` (`+page.ts` renvoie Consultation à la liste),
  `[id]/`. La liste n'a ni filtre ni recherche ; la case des archivés et la page vivent dans l'adresse.
- **Menu** — le groupe « Loyers et baux », ses entrées *Baux* et *Immeubles* et le titre « Baux » de la liste viennent
  de la fiche 80-6 (lot A) et de la 80-4c, à relire au T0. Aucune entrée de menu ici.
- **Composants présents** : `PageHeader`, `PagePanel`, `Dialog`, `FormField`, `DateInput`, `NativeSelect`, `Table`,
  `Pagination`, `EmptyState` (texte seul), `StatusBadge`, `Amount`, `IconLink`, `Tooltip`, `Notice` (un seul ton, erreur),
  `guardUnsavedChanges`. **Absents** : `NavTabs`, `DetailHeader`, `ConfirmDialog`, `FormDialog`, `FormFooter`,
  `FilterBar`, `RowActions`. Cette story n'en crée aucun.
- **Gardes à tenir** : `notice-inventory`, `tableaux-inventory`, `formulaires-inventory`, `dates-inventory`,
  `gabarit-inventory`, `pastilles-inventory`, `boutons-rouges-inventory` (sous `lib/components/ui/`),
  `routes/(app)/titres-d-onglet.test.ts`, `lib/shared/i18n-keys.test.ts` (`sitesTotal`),
  `e2e-selecteurs-traduits.test.ts`, `account-autocomplete-retry-inventory.test.ts`, `scripts/lint-i18n-ownership.js`.
- **Domaine des immeubles** — `frontend/src/lib/features/buildings/` et `routes/(app)/leases/buildings/` : livrés par la
  80-4c, à relire au T0.

## Modules touchés (règle de splitting préventif)

**Trois** : `frontend/src/lib/features/leases` (avec `routes/(app)/leases/`), `frontend/src/lib/features/buildings` (les
liens de l'objet vers ses baux, AC-8), `kesh-i18n`.

## Critères d'acceptation

Les noms de clés, de `data-testid` et de fonctions sont des propositions ; un nom changé se change partout.

### Fiche et liste de bail

1. **AC-1 — Choisir l'objet** (création) : deux listes, *Immeuble* (`#lease-f-building`) puis *Objet*
   (`#lease-f-unitId`), nourries par **un seul** `GET /api/v1/building-units?available=true`. Un immeuble unique est
   choisi d'office. `?unitId=` présélectionne les deux ; une valeur inconnue est ignorée. *Immeuble* et *Objet* sont
   obligatoires à l'écran : un champ vide est refusé sous lui, à l'envoi, sans appel, et reçoit le focus.
   **Aucun objet disponible** : la page ne montre que la phrase et le lien « Ouvrir les immeubles » vers
   `/leases/buildings`, **sans formulaire**. **Lecture en échec** : la phrase d'erreur et *Réessayer*, sans formulaire non
   plus. *Objet loué* et *Adresse de l'objet* disparaissent.
2. **AC-2 — Fiche existante** : le locataire et l'objet s'affichent en **texte** (`lease-tenant`, `lease-unit` :
   « immeuble, objet »), avec la phrase qui dit pourquoi ils ne se changent pas et quoi faire. Le `PUT` ne les envoie pas.
3. **AC-3 — Périodicité et ordre permanent** : section neuve « Facturation du loyer », entre *Loyer* et *Échéance*.
   *Périodicité* : Mensuelle (défaut), Trimestrielle, Semestrielle, Annuelle. Hors « Mensuelle », la liste *Premier mois
   d'une période* apparaît, avec la phrase des mois facturés, par exemple « Kesh facture en janvier, avril, juillet et
   octobre. », tirée d'une fonction pure (`moisFactures(billingMonths, anchor)`). Repasser à « Mensuelle » **garde**
   l'ancrage saisi, sans effet. Case *Le locataire paie par ordre permanent*.
4. **AC-4 — Montants datés** : chaque ligne porte *Dès le*, *Loyer mensuel hors taxe (CHF)* et *Charges* (« Comprises
   dans le loyer » par défaut, « Au décompte, sans acompte ») ; la phrase du régime choisi s'affiche sous la ligne. Une
   ligne ajoutée reprend le régime de la ligne la plus récente. Le corps envoyé porte `amounts`, sans `chargesAmount`.
   Le loyer saisi est toujours celui **d'un mois**, même pour un bail trimestriel ou annuel : l'aide le dit.
5. **AC-5 — Refus neufs à leur place** (`refusalPlace`) :
   - sous *Objet*, à la création : `LEASE_UNIT_INVALID`, `LEASE_UNIT_ARCHIVED` (400), `LEASE_UNIT_OVERLAP` ;
   - sur la ligne `rentIndex` : `LEASE_CHARGES_REGIME_NOT_AVAILABLE`, et `LEASE_FIELD_INVALID` de champ `chargesAmount` ou
     `chargesRegime` ; sur le tableau des montants : le champ `amounts`, dont l'`id` devient `lease-f-amounts` ;
   - sous leur champ : `billingMonths`, `billingAnchorMonth` ; `LEASE_PERIODICITY_NOT_AT_BOUNDARY` → *Périodicité* (le
     serveur l'envoie dès la 80-5a-bis ; la place se pose ici, avec son test unitaire) ;
   - dans l'**avis de la fiche** : `LEASE_UNIT_OVERLAP` au `PUT`, où l'entrée comme la fin peuvent le causer, et à la
     réactivation ; `LEASE_UNIT_ARCHIVED` (409) à la réactivation ;
   - avis général, inatteignables par l'écran : `LEASE_TENANT_IMMUTABLE`, `LEASE_UNIT_IMMUTABLE`.

   Partout où `LEASE_UNIT_OVERLAP` s'affiche, un **lien ouvre le bail en conflit** (`details.leaseId`), fût-il archivé (la
   80-5a l'admet). `FIELD_INVALID_FIELDS` perd `objectLabel` et `objectAddress`.
6. **AC-6 — L'avertissement de doublon disparaît** (`findDuplicateLease`, sa clé, ses tests) : le refus de chevauchement
   le remplace. La lecture qui propose le compte du loyer de la fiche la plus récente (`proposedRentAccountId`) **reste**,
   avec sa borne `LEASE_LOOKUP_LIMIT`, dont le commentaire ne parle plus du doublon.
7. **AC-7 — Liste des baux par immeuble et par objet** : sous le titre, la phrase du bail ; colonnes *Locataire*,
   *Immeuble*, *Objet*, *Entrée*, *Fin*, *État*, *Loyer en vigueur* (le loyer d'**un mois**, quelle que soit la
   périodicité ; Q2) ; une ligne à ordre permanent porte la pastille « Ordre permanent ». La case des archivés reste le
   **dernier** contrôle avant le tableau (un test au clavier s'y appuie).

   **Deux filtres** au-dessus du tableau, *Immeuble* puis *Objet* (`leases-filter-building`, `leases-filter-unit`), nourris
   par un seul `GET /api/v1/building-units`, archivés compris ; *Objet* ne propose que les objets de l'immeuble choisi, et
   se vide quand l'immeuble change. Ils vivent dans l'adresse (`buildingId`, `unitId`) ; `unitId` seul suffit, l'écran en
   tire l'immeuble ; une valeur illisible ou inconnue est ignorée. « Effacer les filtres » dès qu'un filtre est posé ;
   changer un filtre ramène à la première page. Vide sous filtre : « Aucun bail pour ces filtres. ». Lecture des objets en
   échec : la phrase d'erreur et *Réessayer* à la place des filtres ; la liste des baux reste.
8. **AC-8 — De l'objet au bail**, sur la fiche de l'immeuble (80-4c) : chaque objet gagne « Voir les baux »
   (`/leases?unitId=<id>&includeArchived=true`), montré à tout rôle, et, pour un objet actif d'un immeuble actif, « Nouveau
   bail » (`/leases/new?unitId=<id>`), caché à Consultation. Supprimer un objet cité par un bail : au refus du serveur
   (`BUILDING_UNIT_IN_USE`), que la fenêtre affiche déjà, s'ajoute le **lien vers le bail** (`details.leaseId`).

### E2E, textes, manuel

9. **AC-9 — `leases.spec.ts` est rétabli.** Le `test.skip` posé en tête par la 80-4b est **retiré** ; les seize tests
   tournent au contrat neuf, aucun n'est supprimé ni sauté : `grep -n "skip\|fixme" frontend/tests/e2e/leases.spec.ts` ne
   rend rien, et le compte rendu de Playwright en montre seize, plus les neufs. Table de reprise au § *Tests*.
10. **AC-10 — Textes** : quatre locales, aucune chaîne en dur, aucune clé orpheline (celles des champs retirés partent).
11. **AC-11 — Manuel** : tâche T6. Chaque règle visible y figure une fois, et aucune phrase fausse ne reste.
12. **AC-12 — Charte et accessibilité** : `axe` sans violation sur la liste des baux, filtres compris, et sur la fiche de
    bail ; chaque champ a son libellé et son erreur reliée ; tout se fait au clavier.

## Textes (fr-CH, de-CH, it-CH, en-CH)

Les catalogues suivent la convention du bloc `leases-*` (apostrophe typographique en français, « Mietvertragsblatt »,
« scheda di locazione », « property »). Clés des baux, neuves ou changées (†) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `leases-page-description` † | Un bail lie un objet et un locataire entre deux dates. Deux objets, deux baux. | Ein Mietvertrag verbindet ein Objekt und einen Mieter zwischen zwei Daten. Zwei Objekte, zwei Mietverträge. | Un contratto lega un oggetto e un inquilino tra due date. Due oggetti, due contratti. | A lease links one property and one tenant between two dates. Two properties, two leases. |
| `leases-col-building` | Immeuble | Liegenschaft | Immobile | Building |
| `leases-filter-building` | Immeuble | Liegenschaft | Immobile | Building |
| `leases-filter-unit` | Objet | Objekt | Oggetto | Property |
| `leases-filter-all-buildings` | Tous les immeubles | Alle Liegenschaften | Tutti gli immobili | All buildings |
| `leases-filter-all-units` | Tous les objets | Alle Objekte | Tutti gli oggetti | All properties |
| `leases-filter-clear` | Effacer les filtres | Filter zurücksetzen | Cancella i filtri | Clear filters |
| `leases-empty-filtered` | Aucun bail pour ces filtres. | Kein Mietvertrag für diese Filter. | Nessun contratto per questi filtri. | No lease for these filters. |
| `leases-standing-badge` | Ordre permanent | Dauerauftrag | Ordine permanente | Standing order |
| `leases-field-building` | Immeuble | Liegenschaft | Immobile | Building |
| `leases-field-unit` | Objet | Objekt | Oggetto | Property |
| `leases-unit-choose` | Choisir… | Auswählen… | Scegli… | Choose… |
| `leases-unit-none` | Aucun objet disponible. Inscrivez d’abord l’immeuble et l’objet que vous louez. | Kein Objekt verfügbar. Erfassen Sie zuerst die Liegenschaft und das Objekt, das Sie vermieten. | Nessun oggetto disponibile. Inserite prima l’immobile e l’oggetto che affittate. | No property available. First enter the building and the property you rent out. |
| `leases-buildings-open` | Ouvrir les immeubles | Liegenschaften öffnen | Apri gli immobili | Open the buildings |
| `leases-unit-load-error` | Les objets n’ont pas pu être chargés. | Die Objekte konnten nicht geladen werden. | Impossibile caricare gli oggetti. | The properties could not be loaded. |
| `leases-fixed-note` | Ni le locataire ni l’objet d’un bail ne se changent. Pour un nouveau locataire, posez la fin de ce bail et créez-en un autre. | Weder Mieter noch Objekt eines Mietvertrags lassen sich ändern. Setzen Sie für einen neuen Mieter das Ende dieses Vertrags und erstellen Sie einen neuen. | Né l’inquilino né l’oggetto di un contratto si modificano. Per un nuovo inquilino, impostate la fine di questo contratto e createne un altro. | Neither the tenant nor the property of a lease can be changed. For a new tenant, set the end of this lease and create another one. |
| `leases-overlap-link` | Ouvrir l’autre bail | Den anderen Mietvertrag öffnen | Apri l’altro contratto | Open the other lease |
| `leases-section-billing` | Facturation du loyer | Verrechnung des Mietzinses | Fatturazione della pigione | Rent invoicing |
| `leases-field-periodicity` | Périodicité | Periodizität | Periodicità | Billing frequency |
| `leases-periodicity-help` | Le loyer se facture d’avance, par mois, trimestre, semestre ou année. | Der Mietzins wird im Voraus verrechnet: pro Monat, Quartal, Halbjahr oder Jahr. | La pigione si fattura in anticipo, per mese, trimestre, semestre o anno. | The rent is invoiced in advance, by month, quarter, half-year or year. |
| `leases-periodicity-1` / `-3` / `-6` / `-12` | Mensuelle / Trimestrielle / Semestrielle / Annuelle | Monatlich / Vierteljährlich / Halbjährlich / Jährlich | Mensile / Trimestrale / Semestrale / Annuale | Monthly / Quarterly / Half-yearly / Yearly |
| `leases-field-anchor` | Premier mois d’une période | Erster Monat einer Periode | Primo mese di un periodo | First month of a period |
| `leases-anchor-months` | Kesh facture en { $months }. La première période part du mois d’entrée et peut être plus courte. | Kesh verrechnet in diesen Monaten: { $months }. Die erste Periode beginnt im Einzugsmonat und kann kürzer sein. | Kesh fattura in questi mesi: { $months }. Il primo periodo parte dal mese di entrata e può essere più breve. | Kesh invoices in these months: { $months }. The first period starts in the move-in month and may be shorter. |
| `leases-field-standing-order` | Le locataire paie par ordre permanent | Der Mieter zahlt per Dauerauftrag | L’inquilino paga con ordine permanente | The tenant pays by standing order |
| `leases-standing-order-help` | La facture est préparée pour vos livres ; elle n’est pas imprimée avec les autres. | Die Rechnung wird für Ihre Bücher vorbereitet; sie wird nicht mit den anderen gedruckt. | La fattura è preparata per la vostra contabilità; non è stampata con le altre. | The invoice is prepared for your books; it is not printed with the others. |
| `leases-rent-amount` † | Loyer mensuel hors taxe (CHF) | Monatlicher Mietzins ohne MWST (CHF) | Pigione mensile IVA esclusa (CHF) | Monthly rent excluding VAT (CHF) |
| `leases-rent-amount-aria` † | Loyer mensuel hors taxe, ligne { $n } | Monatlicher Mietzins ohne MWST, Zeile { $n } | Pigione mensile IVA esclusa, riga { $n } | Monthly rent excluding VAT, line { $n } |
| `leases-rent-monthly-help` | Saisissez toujours le loyer d’un mois, même pour une facture par trimestre ou par an. | Erfassen Sie immer den Mietzins eines Monats, auch bei einer Rechnung pro Quartal oder Jahr. | Inserite sempre la pigione di un mese, anche per una fattura trimestrale o annuale. | Always enter the rent for one month, even when invoicing by quarter or year. |
| `leases-rent-charges` | Charges | Nebenkosten | Spese accessorie | Service charges |
| `leases-rent-charges-aria` | Charges, ligne { $n } | Nebenkosten, Zeile { $n } | Spese accessorie, riga { $n } | Service charges, line { $n } |
| `leases-charges-included` | Comprises dans le loyer | Im Mietzins inbegriffen | Comprese nella pigione | Included in the rent |
| `leases-charges-included-help` | Rien n’est facturé à part : les charges sont dans le loyer. | Nichts wird separat verrechnet: Die Nebenkosten sind im Mietzins enthalten. | Nulla è fatturato a parte: le spese sono nella pigione. | Nothing is invoiced separately: the charges are in the rent. |
| `leases-charges-statement` | Au décompte, sans acompte | Nach Abrechnung, ohne Akonto | A conguaglio, senza acconto | By statement, without advance |
| `leases-charges-statement-help` | Rien ne s’ajoute au loyer ; le locataire paie sa part une fois les frais connus. Kesh n’établit pas encore ce décompte. | Nichts kommt zum Mietzins hinzu; der Mieter zahlt seinen Anteil, sobald die Kosten bekannt sind. Kesh erstellt diese Abrechnung noch nicht. | Nulla si aggiunge alla pigione; l’inquilino paga la sua quota quando le spese sono note. Kesh non allestisce ancora questo conteggio. | Nothing is added to the rent; the tenant pays their share once the costs are known. Kesh does not yet draw up this statement. |
| `leases-empty` † | Aucun bail. Inscrivez d’abord l’immeuble et l’objet, puis créez le bail avec le bouton « Nouveau bail ». | Kein Mietvertrag. Erfassen Sie zuerst Liegenschaft und Objekt, dann den Vertrag mit der Schaltfläche «Neuer Mietvertrag». | Nessun contratto. Inserite prima l’immobile e l’oggetto, poi create il contratto con il pulsante «Nuovo contratto». | No lease. First enter the building and the property, then create the lease with the "New lease" button. |

Sur la liste vide, `leases-buildings-open` suit la phrase, en lien. `leases-detail-description` (« { $tenant } — {
$object } ») reste, l'objet s'y écrivant « immeuble, objet ».

Clés des immeubles, pour l'AC-8 :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `buildings-unit-leases` | Voir les baux | Mietverträge anzeigen | Vedi i contratti | View leases |
| `buildings-unit-new-lease` | Nouveau bail | Neuer Mietvertrag | Nuovo contratto | New lease |
| `buildings-unit-open-lease` | Ouvrir le bail | Mietvertrag öffnen | Apri il contratto | Open the lease |

**Retirées** : `leases-field-object-label`, `leases-field-object-address`, `leases-duplicate-warning`,
`leases-rent-charges-help`. `leases-section-tenant` reste. Les noms des mois viennent d'`Intl.DateTimeFormat`, dans la
locale de l'interface, et se joignent par `Intl.ListFormat` : aucune clé par mois.

La phrase « Kesh n'établit pas encore ce décompte » est vraie à cette release ; l'epic du décompte la retire.

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`, jamais par un libellé traduit.

**Unitaires (Vitest)** :

- `features/leases/lease-helpers.test.ts` : `moisFactures` (mensuel ; trimestre ancré en janvier, en février ; semestre
  ancré en juillet ; année ancrée en octobre), corps du `POST` et du `PUT` (le second sans `contactId` ni `unitId`),
  régime repris par une ligne ajoutée ; ancrage gardé au retour à « Mensuelle » ; immeuble et objet obligatoires ; chaque
  refus neuf de l'AC-5 avec sa place ; filtres dans l'adresse, valeur illisible ignorée, immeuble tiré de `unitId`.
- `features/leases/LeaseForm.test.ts` : objets filtrés par immeuble ; immeuble unique choisi d'office ; changer d'immeuble
  vide l'objet ; `?unitId=` ; **aucun objet : la phrase et le lien, aucun champ ni bouton d'envoi** ; lecture en échec,
  puis *Réessayer* ; envoi sans objet refusé sous le champ, qui reçoit le focus ; ancrage caché en mensuel ; forfait et
  acompte absents des choix ; locataire et objet en texte sur une fiche existante ; lien du chevauchement.
- `routes/(app)/leases/[id]/lease-detail-page.test.ts` : « immeuble, objet » dans l'en-tête ; chevauchement au `PUT` et
  à la réactivation dans l'avis, avec son lien.
- `routes/(app)/leases/leases-list-page.test.ts` : filtres lus dans l'adresse et envoyés à l'API ; objets bornés à
  l'immeuble choisi ; changer un filtre ramène à la première page ; « Effacer les filtres » ; vide sous filtre ; objets en
  échec, la liste reste ; pastille « Ordre permanent » ; liste vide avec son lien.
- `routes/(app)/leases/buildings/building-detail-page.test.ts` : « Voir les baux » et « Nouveau bail » selon l'état et le
  rôle ; refus de suppression avec son lien.

**E2E neufs**. Dans `leases.spec.ts` : `bail trimestriel et ordre permanent`, `filtres par immeuble et par objet`,
`réactivation refusée pour chevauchement`. Dans `buildings.spec.ts` (créé par la 80-4c) : `de l'immeuble au bail`, le
parcours entier (un immeuble, deux objets, puis un bail depuis l'objet) ; `suppression refusée pour un objet loué`, avec
son lien.

**Reprise des seize tests de `leases.spec.ts`** (lignes à `c35718736`). L'aide `leaseViaApi` crée elle-même un immeuble et
un objet distincts quand on ne lui en donne pas, et envoie `amounts` ; `pickUnit` choisit l'objet à l'écran ; les baux
s'ouvrent par l'aide de menu de la 80-6. Le test de la ligne 89 reste le **premier** du fichier (il part d'une liste
vide) ; les trois tests neufs se placent avant celui de la ligne 716, qui reste le dernier.

| Ligne | Test | Reprise |
|---|---|---|
| 89 | créer, relire, modifier, archiver, réactiver | objet choisi dans les listes ; assertions sur `amounts` et le régime |
| 171 | ouverture au clavier | aide seule |
| 194 | fin avant l'entrée | objet choisi dans les listes |
| 236 | archivage direct | la fiche se modifie par `#lease-f-remark`, non par l'objet |
| 290 | garde de sortie | même remplacement ; relire `remark` |
| 340 | date illisible | le remplissage de l'objet tombe ; il n'était pas le sujet |
| 364 | réactivation refusée | aide seule |
| 426 | modification concurrente | l'objet se lit dans `lease-unit` |
| 471 | compte repris, doublon signalé | le compte repris reste ; le doublon devient le **refus de chevauchement**, sous l'objet, avec son lien |
| 498 | contact archivé depuis | le locataire se lit dans `lease-tenant` |
| 525 | accessibilité | objet lu en texte ; exclusion de `#lease-f-rentAccountId` (#1935) inchangée |
| 552 | Consultation | la lecture seule se prouve sur `#lease-f-remark` |
| 588 | pagination | un objet par bail : 51 baux du même objet se chevaucheraient |
| 655 | codes TVA illisibles | inchangé |
| 680 | liste en échec | inchangé |
| 716 | code TVA | reste **dernier** du fichier ; objets distincts |

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | « Forfait » ajouté aux choix du régime | `LeaseForm.test.ts`, régimes offerts |
| M2 | `contactId` et `unitId` envoyés au `PUT` | `lease-helpers.test.ts`, corps du `PUT` |
| M3 | place de `LEASE_UNIT_OVERLAP` rendue générale | unitaire de `refusalPlace` ; E2E du chevauchement |
| M4 | place de `LEASE_PERIODICITY_NOT_AT_BOUNDARY` retirée | unitaire de `refusalPlace` |
| M5 | changer d'immeuble garde l'ancien objet | `LeaseForm.test.ts` |
| M6 | ancrage ignoré par `moisFactures` | `lease-helpers.test.ts` |
| M7 | filtre `unitId` lu dans l'adresse, non envoyé à l'API | `leases-list-page.test.ts` ; E2E des filtres |
| M8 | l'`offset` gardé quand un filtre change | `leases-list-page.test.ts` |
| M9 | lien vers le bail retiré du refus de suppression | `building-detail-page.test.ts` ; E2E `suppression refusée pour un objet loué` |
| M10 | le formulaire montré sans objet disponible | `LeaseForm.test.ts`, aucun objet |
| M11 | `LEASE_UNIT_OVERLAP` au `PUT` placé sous un champ | `lease-helpers.test.ts` ; `lease-detail-page.test.ts` |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair ; jointes au
Dev Agent Record et au prompt de la revue. États à capturer :

1. création d'un bail : aucun objet disponible ; objet choisi ; périodicité trimestrielle avec ses mois ; les deux
   régimes et leur phrase ; chevauchement refusé, avec son lien ;
2. fiche existante : locataire et objet en texte ; lecture seule ;
3. liste des baux : sans filtre ; filtrée ; filtrée sans résultat ; pastille « Ordre permanent » ;
4. fiche d'un immeuble : ligne d'un objet avec ses deux liens ; suppression refusée, avec son lien ;
5. une largeur de 1280 px pour les tableaux, et le français puis l'allemand pour la fiche de bail (libellés longs).

La capture du manuel, `docs/manual/fr/screenshots/baux-liste.png`, se refait.

## Tâches

- [ ] **T0 — Départ** : relire les 80-4b, 80-4c et 80-6 (lot A) **livrées** (noms, statuts, messages) ; contrôler que
  chaque élément de la **liste** des baux porte `standingOrder` (la pastille en dépend) ; contrôler que `leases.spec.ts`
  porte bien la suspension.
- [ ] **T1 — Tests rouges** unitaires ; commit.
- [ ] **T2 — Fiche de bail** : types et corps, choix de l'objet, périodicité, montants, refus (AC-1 à AC-6) ; commit.
- [ ] **T3 — Liste des baux et liens de l'objet** (AC-7, AC-8) ; commit.
- [ ] **T4 — Textes** : quatre locales, clés orphelines retirées, gardes d'inventaire (AC-10) ; commit.
- [ ] **T5 — E2E** : `leases.spec.ts` rétabli (AC-9), `buildings.spec.ts` complété ; commit.
- [ ] **T6 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté). Le chapitre
  `factures-recurrentes.tex` se réécrit autour des trois notions, dans l'ordre où l'on s'en sert : inscrire ses immeubles
  et ses objets (texte de la 80-4c, gardé), créer un bail, montants et charges, facturation du loyer, compte et TVA,
  informations, modifier et archiver, ce que la fiche ne fait pas. **Une règle, une fois** ; les règles que la 80-4b a
  écrites se **déplacent**, elles ne se recopient pas. Règles visibles à y trouver :
  - *Objet loué* : un objet cité par un bail ne se supprime pas, et le refus mène au bail ; archiver un immeuble
    n'arrête pas la facturation des baux ; « Voir les baux » montre aussi les baux archivés ; « Nouveau bail » n'est
    offert que pour un objet actif d'un immeuble actif.
  - *Bail* : un objet par bail ; seuls les objets actifs d'immeubles actifs sont proposés, **y compris ceux déjà
    loués**, que Kesh ne signale pas ; un immeuble unique est choisi d'office ; sans objet disponible, l'écran renvoie
    aux immeubles ; ni locataire ni objet ne se changent, que faire à la place ; deux baux d'un objet ne se chevauchent
    pas ; où le refus s'affiche (sous l'objet à la création, dans l'avis de la fiche ensuite) et son lien vers l'autre
    bail ; un bail sans fin bloque le suivant.
  - *Facturation* : quatre périodicités ; premier mois d'une période, gardé quand on repasse à « Mensuelle » ; première
    période écourtée ; le loyer saisi est celui d'un mois ; ordre permanent, et sa pastille dans la liste ; les deux
    régimes, leur phrase, et ce que Kesh ne fait pas encore ; une ligne ajoutée reprend le régime de la plus récente.
  - *Liste* : filtres par immeuble et par objet, archivés compris, gardés dans l'adresse ; changer un filtre ramène à la
    première page ; ce que dit une liste vide sous filtre ; la colonne du loyer montre le loyer d'un mois ; tri ; pas de
    recherche.
  - *Droits* : les mêmes que pour les immeubles et les objets (renvoi à la règle de la 80-4c).
  - *Limites* : garantie hors des livres, adaptation du loyer non calculée, aucun courrier.

  *Phrases à reprendre ou à retirer si la 80-4b ne l'a pas fait* : R519, R521, R522 (doublon), R562 (longueurs), R568
  (« ni recherche ni tri au clic » : ajouter les filtres), R573, R574, R575, R581. À reprendre aussi : l'étape
  « saisissez l'Objet loué » ; `conseils-d-utilisation-au-quotidien.tex`, § *Réessayer* (la lecture des objets, au
  formulaire et aux filtres). Le titre du chapitre et ses chemins de menu sont à la 80-6. Pas de mention
  « depuis la version » dans le corps ; l'historique va à l'annexe des versions.
- [ ] **T7 — Recette visuelle** et mutations M1 à M11 ; commit.
- [ ] **T8 — Gates** : contrôles du frontend, garde Rust `textes_coherents`, gate complet, E2E complet au dernier commit
  de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Variante simple retenue** : pas d'assistant à étapes (voir la 80-4c). Le guidage tient à la phrase de chaque notion et
  à l'enchaînement immeuble → objet → bail.
- **Écarts à la charte** : les listes d'immeubles et d'objets du formulaire et des filtres sont sans recherche au-delà de
  quinze choix (FO8), à déclarer « laissé », avec son issue, ouverte par l'orchestrateur après recherche. Les écarts de la
  80-1d (#2236 à #2247) ne s'aggravent pas.
- **Code partagé** : le domaine des baux importe la lecture des objets de `features/buildings` ; aucune seconde copie des
  types.
- **Cas rares, écrits et non codés** : un objet archivé entre l'ouverture du formulaire et l'envoi est refusé par le
  serveur, sous le champ ; `?unitId=` périmé est ignoré sans message.
- **Angles morts assumés** : la liste des objets proposés ne dit pas lesquels sont déjà loués, l'API ne le donne pas — le
  refus nomme le locataire et les dates ; un parc de plusieurs milliers d'objets chargerait une longue liste.
- **Périmètre exclu** : écrans des immeubles et des objets (80-4c) ; lot, PDF, brouillon (80-5b) ; personnes du bail
  (Epic 116) ; forfait, acompte, prorata, changement de locataire assisté (Epic 117) ; décompte de charges ; recherche
  libre dans la liste des baux, que l'API permet ; données de démonstration (80-4b, Q1).
- **Recoupements** : `sitesTotal`, catalogues et inventaires avec tout epic qui touche l'écran ; menu avec la 80-6 ;
  `factures-recurrentes.tex` avec les 80-5a, 80-5a-bis et 80-5b, menées en parallèle : le second arrivé garde les deux
  textes.

### Écarts entre l'epic, les contrats et le code

1. `LEASE_PERIODICITY_NOT_AT_BOUNDARY` naît à la 80-5a-bis, qui n'a pas d'écran : aucune fiche ne disait où il s'affiche.
   AC-5 le prend.
2. Le modèle dit de la facture à ordre permanent qu'elle « n'est pas imprimée » ; elle reste téléchargeable seule depuis
   sa fiche. Le texte d'écran dit « avec les autres ».
3. Le modèle donne la phrase « Montants » avec acompte et forfait : elle serait fausse aujourd'hui, elle ne s'affiche pas.

## Questions au Project Lead

Deux ouvertes, *due avant le T2* ; la fiche suit la recommandation en attendant.

- **Q1 — Quel premier mois proposer quand on quitte « Mensuelle » ?** *Recommandation* : **janvier**, comme aujourd'hui (le
  serveur le pose par défaut, 80-4b, AC-14). Il donne les trimestres et l'année civils, il ne bouge pas quand on corrige la
  date d'entrée, et la phrase « Kesh facture en… » montre aussitôt les mois à qui veut autre chose. *Variante* : le mois
  d'entrée ; il évite une première période écourtée, mais décale les factures d'un bailleur dont les baux commencent à des
  mois différents.
- **Q2 — Que montre « Loyer en vigueur » pour un bail trimestriel ou annuel ?** *Recommandation* : **le loyer d'un mois**,
  comme aujourd'hui, en le disant dans l'en-tête, « Loyer mensuel en vigueur » : tous les baux se comparent, et c'est le
  montant saisi sur la fiche. *Variante* : le montant de la période ; il annonce la facture, que l'écran « Loyers du mois »
  montre déjà. La réponse ne change qu'un libellé, ou une colonne.

**Réglées ailleurs** : l'accès aux immeubles par le menu « Loyers et baux » (80-4c, D8 ; 80-6), les adresses ne changent
pas ; le local à TVA mixte (80-4b, Q3), deux objets et deux baux, ce que D2 dit déjà.

## Notes de version

- **Fiche de bail** : l'objet se choisit dans une liste ; facturation par mois, trimestre, semestre ou année ; charges
  comprises ou au décompte ; ordre permanent. Kesh refuse deux baux du même objet au même moment.
- **Liste des baux** : filtres par immeuble et par objet.

## Change Log

- 2026-12-26 — **Fiche née de la coupe de la 80-4c**, décidée par le Project Lead. Anciens numéros de la 80-4c → ceux-ci :
  AC-10 → AC-1, AC-11 → AC-2, AC-12 → AC-3, AC-13 → AC-4, AC-14 → AC-5, AC-15 → AC-6, AC-16 → AC-7, AC-6 (liens de
  l'objet et lien du refus) → AC-8, AC-17 → AC-9 ; AC-18, AC-19 et AC-20 partagés → AC-10, AC-11 et AC-12. Mutations : M1 à
  M6 gardent leur numéro, M9 → M7, M10 → M8. Tâches : T3 → T2, T4 → T3, T5 → T4, T6 → T5, T7 → T6, T8 → T7, T9 → T8.
  Écarts : 3 → 1, 4 → 2, 5 → 3. **Ajoutés à la coupe** : la mutation M9, et les cas de test nommés de la liste des baux.
  Trois modules, 12 critères, 9 tâches (T0 à T8), 9 mutations, aucune question propre. Validation à lancer.

- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`),
  remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 2 (B-M1, B-M2), LOW 11 (B-L1 à B-L11).
  Prémisses relues dans le code, les fiches 80-4b et 80-5a et le manuel ; tous corrigés, sauf la part de B-L7 sur
  « Periodizität », écartée (le catalogue allemand l'emploie déjà pour la TVA), et B-L8, porté en question (Q2).
  **Changent** : sans objet disponible, ou lecture en échec, pas de formulaire (B-M1) ; immeuble et objet obligatoires à
  l'écran ; le chevauchement au `PUT` va à l'avis de la fiche (B-L3), avec son lien partout (B-L4) ; source et bornes
  des filtres (B-L5) ; la phrase du bail prend la place de la description de la liste (B-L2). **Précisions** : règles du
  manuel (B-M2), borne de lecture (B-L1), tests (B-L6), textes (B-L7), `standingOrder` au T0 (B-L9), place de la section
  et liens (B-L10, B-L11). Décisions du Project Lead portées : menu, local à TVA mixte. Après la passe : trois modules,
  12 critères, 9 tâches (T0 à T8), 11 mutations, 2 questions ouvertes (Q1, Q2).
- 2026-12-26 — **Release visée : 0.31.0** (décision du Project Lead) ; la 0.30.0 devient une release de TVA seule. Rien d'autre ne
  change ici.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
