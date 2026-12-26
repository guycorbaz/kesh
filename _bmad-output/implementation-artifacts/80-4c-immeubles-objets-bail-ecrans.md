# Story 80-4c : immeubles, objets et fiche de bail, écrans

Status: draft (fiche rédigée ; validation à ouvrir)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `story/80-4-fiches` à `c35718736`. Sources : le
fichier d'epic (§ 80-4c), le modèle (`modele-baux-charges.md`, § 2 et § 4.1), les contrats des fiches 80-4a, 80-4b, 80-5a
et 80-5a-bis, la charte d'interface, les fiches 80-1b et 80-1d, le code du frontend relu à cette tête. Le serveur des
80-4a et 80-4b n'est pas encore livré : ses noms sont repris des fiches et se recontrôlent au T0.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au tag). Branche :
`story/80-4c-immeubles-objets-bail-ecrans`, partie de `epic/80-baux-loyers` après la 80-4b. **Aucune migration, aucun
code serveur.** Dépend de : 80-4a, 80-4b. Bloque : 80-5b, et la publication de l'epic (l'écran des baux ne fonctionne pas
entre la 80-4b et cette story).

## Ce qui est déjà décidé

- **D1 — Trois notions à l'écran** : l'immeuble, l'objet, le bail. Chacune tient en une phrase, celle du modèle (§ 2).
- **D2 — Un bail porte un seul objet** ; deux objets, deux baux. Les places de parc se décrivent dans l'objet.
- **D3 — Ni le locataire ni l'objet d'un bail ne se changent** (80-4b, AC-11).
- **D4 — Deux régimes de charges offerts** : « comprises » et « au décompte, sans acompte ». Forfait et acompte
  n'apparaissent pas : ils viennent avec l'Epic 117.
- **D5 — Une aide au petit bailleur**, guidée et simple : une phrase par choix ; plus de trois données se saisissent dans
  un panneau de page ; un rôle ne voit pas ce qu'il ne peut pas faire ; 50 lignes par page ; un seul thème, clair.
- **D6 — Le sélecteur de code TVA du bail** reste celui du contributeur, sans changement.
- **D7 — `frontend/tests/e2e/leases.spec.ts` est rétabli ici** : la 80-4b le suspend en entier.

## Story

En tant que petit bailleur,
je veux inscrire mes immeubles et leurs objets, puis créer un bail en choisissant l'objet dans une liste,
afin que Kesh sache ce que je loue, à qui, et à quel rythme je facture.

## État des lieux (relu au code le 2026-12-26, `c35718736`)

- **Domaine des baux** — `frontend/src/lib/features/leases/` : `LeaseForm.svelte` (huit sections, `id` `lease-f-<clé>`),
  `lease-helpers.ts` (`leaseListStateFromUrl`, `leaseListSearch`, `findDuplicateLease`, `syncFirstRent`, `refusalPlace`,
  `FIELD_INVALID_FIELDS`, `validateLeaseForm`, `buildLeaseBody`), `leases.api.ts`, `leases.types.ts` (`objectLabel`,
  `rents`), `LeaseForm.test.ts`, `lease-helpers.test.ts`.
- **Pages** — `frontend/src/routes/(app)/leases/` : la liste, `new/` (`+page.ts` renvoie Consultation à la liste),
  `[id]/`. La liste n'a ni filtre ni recherche ; la case des archivés et la page vivent dans l'adresse.
- **Menu** — `routes/(app)/+layout.svelte` : « Factures récurrentes » → `/leases`, groupe « Quotidien », qui dépasse déjà
  les sept entrées de NA2.
- **Composants présents** : `PageHeader`, `PagePanel`, `Dialog`, `FormField`, `DateInput`, `NativeSelect`, `Table`,
  `Pagination`, `EmptyState` (texte seul), `StatusBadge`, `Amount`, `IconLink`, `Tooltip`, `Notice` (un seul ton, erreur),
  `guardUnsavedChanges`. **Absents** : `NavTabs`, `DetailHeader`, `ConfirmDialog`, `FormDialog`, `FormFooter`,
  `FilterBar`, `RowActions`. Cette story n'en crée aucun.
- **Aucun écran d'immeuble ni d'objet** :
  `grep -rli building frontend/src` ne rend que le numéro de
  bâtiment des adresses (contacts, organisation, installation).
- **Gardes à tenir** : `notice-inventory`, `tableaux-inventory`, `formulaires-inventory`, `dates-inventory`,
  `gabarit-inventory`, `pastilles-inventory`, `boutons-rouges-inventory` (sous `lib/components/ui/`),
  `routes/(app)/titres-d-onglet.test.ts`, `lib/shared/i18n-keys.test.ts` (`sitesTotal`),
  `e2e-selecteurs-traduits.test.ts`, `account-autocomplete-retry-inventory.test.ts`, `scripts/lint-i18n-ownership.js`.

## Modules touchés (règle de splitting préventif)

**Trois** : `frontend/src/lib/features/buildings` (neuf, avec `routes/(app)/leases/buildings/`),
`frontend/src/lib/features/leases` (avec `routes/(app)/leases/`), `kesh-i18n`. Sous la borne de cinq. La story reste
lourde : voir Q2.

## Critères d'acceptation

Les noms de clés, de `data-testid` et de fonctions sont des propositions ; un nom changé se change partout.

### Immeubles et objets

1. **AC-1 — Accès.** La liste des baux porte dans son en-tête un bouton en contour « Immeubles et objets »
   (`leases-buildings-link`) vers `/leases/buildings`, montré à **tout rôle** : Consultation lit. Aucune entrée de menu neuve
   (Q1). La liste et la fiche d'un immeuble portent un lien de retour, vers les baux et vers la liste des immeubles.
2. **AC-2 — Liste des immeubles** (`/leases/buildings`) : titre « Immeubles et objets », phrase de l'immeuble ; tableau *Nom*
   (lien, `building-link-{id}`), *Adresse*, *Objets* (nombre), pastille « Archivé » ; case « Afficher les immeubles
   archivés » ; 50 lignes par page. L'API rend la liste entière : la page se découpe **à l'écran**, par une fonction pure
   (`pageDe(items, offset)`), l'`offset` et `includeArchived` dans l'adresse comme pour les baux. Chargement, erreur avec
   *Réessayer* et liste vide selon TA5 à TA7.
3. **AC-3 — Créer un immeuble** : « Nouvel immeuble » (`building-new`), fenêtre à deux champs, *Nom* et *Adresse*
   (facultatif). La réussite ouvre la fiche de l'immeuble, où l'on ajoute les objets : c'est l'enchaînement du parcours.
4. **AC-4 — Fiche de l'immeuble** (`/leases/buildings/<id>`) : nom, adresse ; *Modifier* (même fenêtre), *Archiver* ou
   *Réactiver* (directs, réversibles), *Effacer*. *Effacer* est désactivé tant que l'immeuble a des objets, archivés
   compris, avec la raison en bulle ; sinon il ouvre une confirmation en question, bouton rouge plein. Dessous, le tableau
   des objets : *Objet*, *Usage*, *Ce qu'il comprend*, *Surface*, *Volume*, pastille « Archivé », actions. Les objets
   archivés sont masqués par défaut (`includeArchived` dans l'adresse) ; 50 lignes par page. Identifiant inconnu ou
   illisible : « Immeuble introuvable », avec un lien vers la liste.
5. **AC-5 — Objet** : « Nouvel objet » et l'icône *Modifier* ouvrent un **panneau de page** (`PagePanel`,
   `unit-form-panel`) à cinq champs : *Libellé*, *Usage* (Logement, Local commercial, Annexe, Autre), *Ce que l'objet
   comprend* (facultatif), *Surface (m²)* (facultatif), *Volume (m³)* (facultatif, aide « surface × hauteur »). Un seul
   panneau à la fois ; Échap et *Annuler* ferment sans enregistrer ; `guardUnsavedChanges` retient un départ de page.
   Après l'enregistrement, le panneau se ferme et la ligne apparaît.
6. **AC-6 — Actions d'un objet** : *Modifier* (icône), *Archiver* ou *Réactiver*, *Effacer* (confirmation), « Voir les
   baux » (`/leases?unitId=<id>&includeArchived=true`) et, pour un objet actif d'un immeuble actif, « Nouveau bail »
   (`/leases/new?unitId=<id>`). Effacer un objet cité par un bail : le refus du serveur (`BUILDING_UNIT_IN_USE`) s'affiche
   **dans la fenêtre**, avec le lien vers le bail (`details.leaseId`).
7. **AC-7 — Immeuble archivé** : ni « Nouvel objet », ni modification, ni réactivation d'objet ; une phrase dit de
   réactiver d'abord l'immeuble. Ses objets gardent leur propre état.
8. **AC-8 — Refus à leur place** : `BUILDING_FIELD_INVALID`, `BUILDING_UNIT_FIELD_INVALID` (`details.field`),
   `BUILDING_NAME_TAKEN` et `BUILDING_UNIT_LABEL_TAKEN` s'affichent **sous leur champ**, avec le message du serveur ;
   `OPTIMISTIC_LOCK_CONFLICT` propose *Recharger* sans perdre la saisie avant le clic ; `BUILDING_ARCHIVED`,
   `BUILDING_UNIT_ARCHIVED`, `BUILDING_NOT_ARCHIVED`, `BUILDING_UNIT_NOT_ARCHIVED` relisent la fiche et le disent. Une
   surface ou un volume illisible est refusé sous le champ, à l'envoi, sans appel. La grammaire d'un nombre saisi est
   celle du dépôt (`classifyPriceInput`, déjà employée par les baux), non une copie.
9. **AC-9 — Rôles** : Consultation voit les deux écrans et « Voir les baux », sans aucun bouton d'écriture.

### Fiche de bail

10. **AC-10 — Choisir l'objet** (création) : deux listes, *Immeuble* (`#lease-f-building`) puis *Objet*
    (`#lease-f-unitId`), nourries par **un seul** `GET /api/v1/building-units?available=true`. Un immeuble unique est
    choisi d'office. `?unitId=` présélectionne les deux ; une valeur inconnue est ignorée. Aucun objet disponible : une
    phrase remplace les deux listes, avec un lien vers `/leases/buildings` ; le reste du formulaire est là. Lecture en échec :
    phrase d'erreur et *Réessayer* à la même place. *Objet loué* et *Adresse de l'objet* disparaissent.
11. **AC-11 — Fiche existante** : le locataire et l'objet s'affichent en **texte** (`lease-tenant`, `lease-unit` :
    « immeuble, objet »), avec la phrase qui dit pourquoi ils ne se changent pas et quoi faire. Le `PUT` ne les envoie pas.
12. **AC-12 — Périodicité et ordre permanent** : section « Facturation du loyer ». *Périodicité* : Mensuelle (défaut),
    Trimestrielle, Semestrielle, Annuelle. Hors « Mensuelle », la liste *Premier mois d'une période* apparaît, avec la
    phrase des mois facturés, par exemple « Kesh facture en janvier, avril, juillet et octobre. », tirée d'une fonction
    pure (`moisFactures(billingMonths, anchor)`). Repasser à « Mensuelle » **garde** l'ancrage saisi, sans effet. Case
    *Le locataire paie par ordre permanent*.
13. **AC-13 — Montants datés** : chaque ligne porte *Dès le*, *Loyer mensuel hors taxe (CHF)* et *Charges* (« Comprises
    dans le loyer » par défaut, « Au décompte, sans acompte ») ; la phrase du régime choisi s'affiche sous la ligne. Une
    ligne ajoutée reprend le régime de la ligne la plus récente. Le corps envoyé porte `amounts`, sans `chargesAmount`.
    Le loyer saisi est toujours celui **d'un mois**, même pour un bail trimestriel ou annuel : l'aide le dit.
14. **AC-14 — Refus neufs à leur place** (`refusalPlace`) : `LEASE_UNIT_INVALID`, `LEASE_UNIT_ARCHIVED` (400),
    `LEASE_UNIT_OVERLAP` (création) → objet ; `LEASE_CHARGES_REGIME_NOT_AVAILABLE` et `LEASE_FIELD_INVALID` de champ
    `chargesAmount` ou `chargesRegime` → la ligne `rentIndex` ; champs `billingMonths` et `billingAnchorMonth` ;
    `LEASE_PERIODICITY_NOT_AT_BOUNDARY` → *Périodicité* (le serveur l'envoie dès la 80-5a-bis ; la place se pose ici, avec
    son test unitaire) ; refus de l'historique au champ `amounts`. `LEASE_UNIT_OVERLAP` ajoute un lien vers le bail en
    conflit (`details.leaseId`). Au `PUT`, où seules les dates peuvent le causer, il se place sous *Fin du bail*, avec le
    même lien ; à la réactivation, comme `LEASE_UNIT_ARCHIVED` (409), dans l'avis de la fiche. `LEASE_TENANT_IMMUTABLE` et
    `LEASE_UNIT_IMMUTABLE` : avis général, inatteignables par l'écran.
15. **AC-15 — L'avertissement de doublon disparaît** (`findDuplicateLease`, `LEASE_LOOKUP_LIMIT`, sa clé, ses tests) : le
    refus de chevauchement le remplace. La lecture qui propose le compte du loyer de la fiche la plus récente
    (`proposedRentAccountId`) **reste**, avec sa borne.
16. **AC-16 — Liste des baux par immeuble et par objet** : colonnes *Locataire*, *Immeuble*, *Objet*, *Entrée*, *Fin*,
    *État*, *Loyer en vigueur* ; deux filtres au-dessus du tableau, *Immeuble* puis *Objet* (`leases-filter-building`,
    `leases-filter-unit`), archivés compris, dans l'adresse (`buildingId`, `unitId`) ; « Effacer les filtres » dès qu'un
    filtre est posé ; changer un filtre ramène à la première page. Vide sous filtre : « Aucun bail pour ces filtres. ».
    Une ligne à ordre permanent porte la pastille « Ordre permanent ». La case des archivés reste le **dernier** contrôle
    avant le tableau (un test au clavier s'y appuie).

### E2E, textes, manuel

17. **AC-17 — `leases.spec.ts` est rétabli.** Le `test.skip` posé en tête par la 80-4b est **retiré** ; les seize tests
    tournent au contrat neuf, aucun n'est supprimé ni sauté : `grep -n "skip\|fixme" frontend/tests/e2e/leases.spec.ts` ne
    rend rien, et le compte rendu de Playwright en montre seize, plus les neufs. Table de reprise au § *Tests*.
18. **AC-18 — Textes** : quatre locales, aucune chaîne en dur, aucune clé orpheline (celles des champs retirés partent).
19. **AC-19 — Manuel** : tâche T7. Chaque règle visible y figure une fois, et aucune phrase fausse ne reste.
20. **AC-20 — Charte et accessibilité** : `axe` sans violation sur les deux écrans neufs, la fenêtre et le panneau
    ouverts, et la fiche de bail ; chaque champ a son libellé et son erreur reliée ; tout se fait au clavier.

## Textes (fr-CH, de-CH, it-CH, en-CH)

Les catalogues suivent la convention du bloc `leases-*` (apostrophe typographique en français, « Mietvertragsblatt »,
« scheda di locazione », « property »). Clés neuves des immeubles :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `buildings-page-title` | Immeubles et objets | Liegenschaften und Objekte | Immobili e oggetti | Buildings and properties |
| `buildings-page-description` | Un immeuble réunit les objets qui partagent les mêmes factures de charges. | Eine Liegenschaft umfasst die Objekte, die dieselben Nebenkostenrechnungen teilen. | Un immobile riunisce gli oggetti che condividono le stesse fatture di spese. | A building groups the properties that share the same expense invoices. |
| `buildings-back-leases` | Retour aux baux | Zurück zu den Mietverträgen | Torna ai contratti | Back to leases |
| `buildings-back` | Retour aux immeubles | Zurück zu den Liegenschaften | Torna agli immobili | Back to buildings |
| `buildings-new` | Nouvel immeuble | Neue Liegenschaft | Nuovo immobile | New building |
| `buildings-create` | Créer l’immeuble | Liegenschaft anlegen | Creare l’immobile | Create building |
| `buildings-edit-title` | Modifier l’immeuble | Liegenschaft ändern | Modificare l’immobile | Edit building |
| `buildings-include-archived` | Afficher les immeubles archivés | Archivierte Liegenschaften anzeigen | Mostrare gli immobili archiviati | Show archived buildings |
| `buildings-empty` | Aucun immeuble. Créez le premier, puis ajoutez-y vos objets. | Keine Liegenschaft. Legen Sie die erste an und fügen Sie dann Ihre Objekte hinzu. | Nessun immobile. Create il primo, poi aggiungete i vostri oggetti. | No building. Create the first one, then add your properties. |
| `buildings-load-error` | Les immeubles n’ont pas pu être chargés. | Die Liegenschaften konnten nicht geladen werden. | Impossibile caricare gli immobili. | The buildings could not be loaded. |
| `buildings-retry` | Réessayer | Erneut versuchen | Riprovare | Retry |
| `buildings-reload` | Recharger | Neu laden | Ricaricare | Reload |
| `buildings-count-one` / `-other` | { $count } immeuble / { $count } immeubles | { $count } Liegenschaft / { $count } Liegenschaften | { $count } immobile / { $count } immobili | { $count } building / { $count } buildings |
| `buildings-col-name` | Nom | Name | Nome | Name |
| `buildings-col-address` | Adresse | Adresse | Indirizzo | Address |
| `buildings-col-units` | Objets | Objekte | Oggetti | Properties |
| `buildings-archived` | Archivé | Archiviert | Archiviato | Archived |
| `buildings-archive` / `-reactivate` | Archiver / Réactiver | Archivieren / Reaktivieren | Archiviare / Riattivare | Archive / Reactivate |
| `buildings-delete` | Effacer | Löschen | Eliminare | Delete |
| `buildings-delete-blocked` | Cet immeuble a des objets : archivez-le. | Diese Liegenschaft hat Objekte: Archivieren Sie sie. | Questo immobile ha degli oggetti: archiviatelo. | This building has properties: archive it instead. |
| `buildings-delete-title` | Effacer l’immeuble « { $name } » ? | Liegenschaft «{ $name }» löschen? | Eliminare l’immobile «{ $name }»? | Delete the building "{ $name }"? |
| `buildings-delete-body` | L’effacement est définitif. | Das Löschen ist endgültig. | L’eliminazione è definitiva. | Deletion is permanent. |
| `buildings-saved` | Immeuble « { $name } » enregistré. | Liegenschaft «{ $name }» gespeichert. | Immobile «{ $name }» salvato. | Building "{ $name }" saved. |
| `buildings-deleted` | Immeuble « { $name } » effacé. | Liegenschaft «{ $name }» gelöscht. | Immobile «{ $name }» eliminato. | Building "{ $name }" deleted. |
| `buildings-archived-note` | Cet immeuble est archivé. Réactivez-le pour ajouter ou modifier un objet. | Diese Liegenschaft ist archiviert. Reaktivieren Sie sie, um ein Objekt hinzuzufügen oder zu ändern. | Questo immobile è archiviato. Riattivatelo per aggiungere o modificare un oggetto. | This building is archived. Reactivate it to add or edit a property. |
| `buildings-notfound` | Immeuble introuvable | Liegenschaft nicht gefunden | Immobile non trovato | Building not found |
| `buildings-units-title` | Objets | Objekte | Oggetti | Properties |
| `buildings-units-help` | Un objet est ce que vous louez, prêtez ou occupez : appartement, garage, cave, local. Inscrivez aussi les locaux vides ou prêtés. | Ein Objekt ist, was Sie vermieten, ausleihen oder selbst nutzen: Wohnung, Garage, Keller, Raum. Erfassen Sie auch leere oder ausgeliehene Räume. | Un oggetto è ciò che affittate, prestate o occupate: appartamento, garage, cantina, locale. Inserite anche i locali vuoti o prestati. | A property is what you rent out, lend or occupy: flat, garage, cellar, room. Also enter empty or lent premises. |
| `buildings-units-empty` | Aucun objet. Ajoutez ce que vous louez, prêtez ou occupez. | Kein Objekt. Fügen Sie hinzu, was Sie vermieten, ausleihen oder selbst nutzen. | Nessun oggetto. Aggiungete ciò che affittate, prestate o occupate. | No property. Add what you rent out, lend or occupy. |
| `buildings-units-include-archived` | Afficher les objets archivés | Archivierte Objekte anzeigen | Mostrare gli oggetti archiviati | Show archived properties |
| `buildings-units-count-one` / `-other` | { $count } objet / { $count } objets | { $count } Objekt / { $count } Objekte | { $count } oggetto / { $count } oggetti | { $count } property / { $count } properties |
| `buildings-unit-new` | Nouvel objet | Neues Objekt | Nuovo oggetto | New property |
| `buildings-unit-create` | Créer l’objet | Objekt anlegen | Creare l’oggetto | Create property |
| `buildings-unit-edit` | Modifier l’objet { $label } | Objekt { $label } ändern | Modificare l’oggetto { $label } | Edit property { $label } |
| `buildings-unit-label` | Libellé | Bezeichnung | Denominazione | Name |
| `buildings-unit-label-help` | Par exemple « 2e étage gauche » ou « Garage 3 ». | Zum Beispiel «2. Stock links» oder «Garage 3». | Per esempio «2° piano a sinistra» o «Garage 3». | For example "2nd floor left" or "Garage 3". |
| `buildings-unit-usage` | Usage | Nutzung | Uso | Use |
| `buildings-unit-usage-help` | L’usage est une indication : il ne change aucun calcul. | Die Nutzung ist ein Hinweis: Sie ändert keine Berechnung. | L’uso è un’indicazione: non cambia alcun calcolo. | The use is for information: it changes no calculation. |
| `buildings-usage-dwelling` | Logement | Wohnung | Abitazione | Dwelling |
| `buildings-usage-commercial` | Local commercial | Geschäftsraum | Locale commerciale | Commercial premises |
| `buildings-usage-annex` | Annexe (garage, cave, place de parc) | Nebenraum (Garage, Keller, Parkplatz) | Locale accessorio (garage, cantina, posteggio) | Annex (garage, cellar, parking space) |
| `buildings-usage-other` | Autre | Andere | Altro | Other |
| `buildings-unit-description` | Ce que l’objet comprend | Was das Objekt umfasst | Che cosa comprende l’oggetto | What the property includes |
| `buildings-unit-description-help` | Places de parc, cave, galetas loués avec lui. | Mitvermietete Parkplätze, Keller, Estrich. | Posteggi, cantina, solaio affittati insieme. | Parking spaces, cellar, attic rented with it. |
| `buildings-unit-area` | Surface (m²) | Fläche (m²) | Superficie (m²) | Floor area (m²) |
| `buildings-unit-volume` | Volume (m³) | Volumen (m³) | Volume (m³) | Volume (m³) |
| `buildings-unit-volume-help` | Surface multipliée par la hauteur. | Fläche mal Höhe. | Superficie moltiplicata per l’altezza. | Floor area multiplied by height. |
| `buildings-unit-number-error` | Saisissez un nombre supérieur à zéro, avec deux décimales au plus. | Geben Sie eine Zahl grösser als null mit höchstens zwei Dezimalstellen ein. | Inserite un numero maggiore di zero, con al massimo due decimali. | Enter a number greater than zero, with at most two decimals. |
| `buildings-required` | Ce champ est obligatoire. | Dieses Feld ist obligatorisch. | Questo campo è obbligatorio. | This field is required. |
| `buildings-unit-leases` | Voir les baux | Mietverträge anzeigen | Vedere i contratti | View leases |
| `buildings-unit-new-lease` | Nouveau bail | Neuer Mietvertrag | Nuovo contratto | New lease |
| `buildings-unit-delete-title` | Effacer l’objet « { $label } » ? | Objekt «{ $label }» löschen? | Eliminare l’oggetto «{ $label }»? | Delete the property "{ $label }"? |
| `buildings-unit-open-lease` | Ouvrir le bail | Mietvertrag öffnen | Aprire il contratto | Open the lease |
| `buildings-unit-saved` | Objet « { $label } » enregistré. | Objekt «{ $label }» gespeichert. | Oggetto «{ $label }» salvato. | Property "{ $label }" saved. |
| `buildings-unit-deleted` | Objet « { $label } » effacé. | Objekt «{ $label }» gelöscht. | Oggetto «{ $label }» eliminato. | Property "{ $label }" deleted. |

*Annuler*, *Enregistrer*, *Enregistrement…*, *Actions*, *Modifier* et « (facultatif) » viennent de `common-*`.

Clés des baux, neuves ou changées (†) :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `leases-buildings-link` | Immeubles et objets | Liegenschaften und Objekte | Immobili e oggetti | Buildings and properties |
| `leases-help` | Un bail lie un objet et un locataire entre deux dates. Deux objets, deux baux. | Ein Mietvertrag verbindet ein Objekt und einen Mieter zwischen zwei Daten. Zwei Objekte, zwei Mietverträge. | Un contratto lega un oggetto e un inquilino tra due date. Due oggetti, due contratti. | A lease links one property and one tenant between two dates. Two properties, two leases. |
| `leases-col-building` | Immeuble | Liegenschaft | Immobile | Building |
| `leases-filter-building` | Immeuble | Liegenschaft | Immobile | Building |
| `leases-filter-unit` | Objet | Objekt | Oggetto | Property |
| `leases-filter-all-buildings` | Tous les immeubles | Alle Liegenschaften | Tutti gli immobili | All buildings |
| `leases-filter-all-units` | Tous les objets | Alle Objekte | Tutti gli oggetti | All properties |
| `leases-filter-clear` | Effacer les filtres | Filter zurücksetzen | Cancellare i filtri | Clear filters |
| `leases-empty-filtered` | Aucun bail pour ces filtres. | Kein Mietvertrag für diese Filter. | Nessun contratto per questi filtri. | No lease for these filters. |
| `leases-standing-badge` | Ordre permanent | Dauerauftrag | Ordine permanente | Standing order |
| `leases-field-building` | Immeuble | Liegenschaft | Immobile | Building |
| `leases-field-unit` | Objet | Objekt | Oggetto | Property |
| `leases-unit-choose` | Choisir… | Auswählen… | Scegliere… | Choose… |
| `leases-unit-none` | Aucun objet disponible. Inscrivez d’abord l’immeuble et l’objet que vous louez. | Kein Objekt verfügbar. Erfassen Sie zuerst die Liegenschaft und das Objekt, das Sie vermieten. | Nessun oggetto disponibile. Inserite prima l’immobile e l’oggetto che affittate. | No property available. First enter the building and the property you rent out. |
| `leases-unit-load-error` | Les objets n’ont pas pu être chargés. | Die Objekte konnten nicht geladen werden. | Impossibile caricare gli oggetti. | The properties could not be loaded. |
| `leases-fixed-note` | Ni le locataire ni l’objet d’un bail ne se changent. Pour un nouveau locataire, posez la fin de ce bail et créez-en un autre. | Weder Mieter noch Objekt eines Mietvertrags lassen sich ändern. Setzen Sie für einen neuen Mieter das Ende dieses Vertrags und erstellen Sie einen neuen. | Né l’inquilino né l’oggetto di un contratto si modificano. Per un nuovo inquilino, impostate la fine di questo contratto e createne un altro. | Neither the tenant nor the property of a lease can be changed. For a new tenant, set the end of this lease and create another one. |
| `leases-overlap-link` | Ouvrir l’autre bail | Den anderen Mietvertrag öffnen | Aprire l’altro contratto | Open the other lease |
| `leases-section-billing` | Facturation du loyer | Verrechnung des Mietzinses | Fatturazione della pigione | Rent invoicing |
| `leases-field-periodicity` | Périodicité | Periodizität | Periodicità | Billing period |
| `leases-periodicity-help` | Le loyer se facture d’avance, par mois, trimestre, semestre ou année. | Der Mietzins wird im Voraus verrechnet: pro Monat, Quartal, Halbjahr oder Jahr. | La pigione si fattura in anticipo, per mese, trimestre, semestre o anno. | The rent is invoiced in advance, by month, quarter, half-year or year. |
| `leases-periodicity-1` / `-3` / `-6` / `-12` | Mensuelle / Trimestrielle / Semestrielle / Annuelle | Monatlich / Vierteljährlich / Halbjährlich / Jährlich | Mensile / Trimestrale / Semestrale / Annuale | Monthly / Quarterly / Half-yearly / Yearly |
| `leases-field-anchor` | Premier mois d’une période | Erster Monat einer Periode | Primo mese di un periodo | First month of a period |
| `leases-anchor-months` | Kesh facture en { $months }. La première période part du mois d’entrée et peut être plus courte. | Kesh verrechnet im { $months }. Die erste Periode beginnt im Einzugsmonat und kann kürzer sein. | Kesh fattura in { $months }. Il primo periodo parte dal mese di entrata e può essere più breve. | Kesh invoices in { $months }. The first period starts in the move-in month and may be shorter. |
| `leases-field-standing-order` | Le locataire paie par ordre permanent | Der Mieter zahlt per Dauerauftrag | L’inquilino paga con ordine permanente | The tenant pays by standing order |
| `leases-standing-order-help` | La facture est préparée pour vos livres ; elle n’est pas imprimée avec les autres. | Die Rechnung wird für Ihre Bücher vorbereitet; sie wird nicht mit den anderen gedruckt. | La fattura è preparata per la vostra contabilità; non è stampata con le altre. | The invoice is prepared for your books; it is not printed with the others. |
| `leases-rent-amount` † | Loyer mensuel hors taxe (CHF) | Monatlicher Mietzins ohne MWST (CHF) | Pigione mensile IVA esclusa (CHF) | Monthly rent excluding VAT (CHF) |
| `leases-rent-monthly-help` | Saisissez toujours le loyer d’un mois, même pour une facture par trimestre ou par an. | Erfassen Sie immer den Mietzins eines Monats, auch bei einer Rechnung pro Quartal oder Jahr. | Inserite sempre la pigione di un mese, anche per una fattura trimestrale o annuale. | Always enter the rent for one month, even when invoicing by quarter or year. |
| `leases-rent-charges` | Charges | Nebenkosten | Spese accessorie | Service charges |
| `leases-rent-charges-aria` | Charges, ligne { $n } | Nebenkosten, Zeile { $n } | Spese accessorie, riga { $n } | Service charges, line { $n } |
| `leases-charges-included` | Comprises dans le loyer | Im Mietzins inbegriffen | Comprese nella pigione | Included in the rent |
| `leases-charges-included-help` | Rien n’est facturé à part : les charges sont dans le loyer. | Nichts wird separat verrechnet: Die Nebenkosten sind im Mietzins enthalten. | Nulla è fatturato a parte: le spese sono nella pigione. | Nothing is invoiced separately: the charges are in the rent. |
| `leases-charges-statement` | Au décompte, sans acompte | Nach Abrechnung, ohne Akonto | A conguaglio, senza acconto | By statement, without advance |
| `leases-charges-statement-help` | Rien ne s’ajoute au loyer ; le locataire paie sa part une fois les frais connus. Kesh n’établit pas encore ce décompte. | Nichts kommt zum Mietzins hinzu; der Mieter zahlt seinen Anteil, sobald die Kosten bekannt sind. Kesh erstellt diese Abrechnung noch nicht. | Nulla si aggiunge alla pigione; l’inquilino paga la sua quota quando le spese sono note. Kesh non allestisce ancora questo conteggio. | Nothing is added to the rent; the tenant pays their share once the costs are known. Kesh does not yet draw up this statement. |
| `leases-empty` † | Aucun bail. Inscrivez d’abord l’immeuble et l’objet, puis créez le bail avec le bouton « Nouveau bail ». | Kein Mietvertrag. Erfassen Sie zuerst Liegenschaft und Objekt, dann den Vertrag mit der Schaltfläche «Neuer Mietvertrag». | Nessun contratto. Inserite prima l’immobile e l’oggetto, poi create il contratto con il pulsante «Nuovo contratto». | No lease. First enter the building and the property, then create the lease with the "New lease" button. |

**Retirées** : `leases-field-object-label`, `leases-field-object-address`, `leases-duplicate-warning`,
`leases-rent-charges-help`. `leases-section-tenant` reste. Les noms des mois viennent d'`Intl.DateTimeFormat`, dans la
locale de l'interface, et se joignent par `Intl.ListFormat` : aucune clé par mois.

La phrase « Kesh n'établit pas encore ce décompte » est vraie à cette release ; l'epic du décompte la retire.

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`, jamais par un libellé traduit.

**Unitaires (Vitest)** :

- `features/buildings/building-helpers.test.ts` : `pageDe` (0, 50, 51 lignes, `offset` au-delà), place de chaque refus,
  lecture d'une surface (« 82,5 », « 82.5 », « 0 », « -1 », « abc », trois décimales), corps envoyé (facultatifs vides →
  `null`).
- `routes/(app)/leases/buildings/buildings-list-page.test.ts` et `building-detail-page.test.ts` : vide, erreur, réessayer ;
  Consultation sans bouton d'écriture ; *Effacer* désactivé avec des objets ; immeuble archivé sans « Nouvel objet » ;
  refus d'effacement avec son lien ; un seul panneau à la fois.
- `features/leases/lease-helpers.test.ts` : `moisFactures` (mensuel ; trimestre ancré en janvier, en février ; semestre
  ancré en juillet ; année ancrée en octobre), corps du `POST` et du `PUT` (le second sans `contactId` ni `unitId`),
  régime repris par une ligne ajoutée, chaque refus neuf de l'AC-14 avec sa place, filtres dans l'adresse.
- `features/leases/LeaseForm.test.ts` : objets filtrés par immeuble ; changer d'immeuble vide l'objet ; `?unitId=` ;
  aucun objet ; ancrage caché en mensuel ; forfait et acompte absents des choix ; locataire et objet en texte sur une
  fiche existante ; lien du chevauchement.

**E2E neufs** — `frontend/tests/e2e/buildings.spec.ts` : créer un immeuble, deux objets, puis un bail depuis l'objet
(parcours entier) ; nom déjà pris sous son champ ; effacer un objet libre, refus pour un objet loué avec lien ; archiver un
immeuble puis le réactiver ; Consultation en lecture ; Échap ferme le panneau ; `axe` sur la liste, la fiche, la fenêtre et
le panneau. Dans `leases.spec.ts` : `bail trimestriel et ordre permanent`, `filtres par immeuble et par objet`,
`réactivation refusée pour chevauchement`.

**Reprise des seize tests de `leases.spec.ts`** (lignes à `c35718736`). L'aide `leaseViaApi` crée elle-même un immeuble et
un objet distincts quand on ne lui en donne pas, et envoie `amounts` ; `pickUnit` choisit l'objet à l'écran.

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
| M7 | garde de rôle retirée de la fiche d'un immeuble | `building-detail-page.test.ts` |
| M8 | *Effacer* actif avec des objets | `building-detail-page.test.ts` |
| M9 | filtre `unitId` lu dans l'adresse, non envoyé à l'API | `leases-list-page.test.ts` ; E2E des filtres |
| M10 | l'`offset` gardé quand un filtre change | `leases-list-page.test.ts` |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair ; jointes au
Dev Agent Record et au prompt de la revue. États à capturer :

1. liste des immeubles : vide ; peuplée, avec un archivé ; en erreur ; vue par Consultation ;
2. fenêtre « Nouvel immeuble » : vide ; nom déjà pris ;
3. fiche d'un immeuble : sans objet ; avec objets, dont un archivé ; immeuble archivé ; *Effacer* désactivé, bulle ouverte ;
4. panneau de l'objet : création ; modification ; surface refusée ;
5. effacement d'un objet : confirmation ; refus avec son lien ;
6. création d'un bail : aucun objet disponible ; objet choisi ; périodicité trimestrielle avec ses mois ; les deux
   régimes et leur phrase ; chevauchement refusé, avec son lien ;
7. fiche existante : locataire et objet en texte ; lecture seule ;
8. liste des baux : sans filtre ; filtrée ; filtrée sans résultat ; pastille « Ordre permanent » ;
9. une largeur de 1280 px pour les tableaux, et le français puis l'allemand pour la fiche de bail (libellés longs).

La capture du manuel, `docs/manual/fr/screenshots/baux-liste.png`, se refait.

## Tâches

- [ ] **T0 — Départ** : relire les 80-4a et 80-4b **livrées** (noms, statuts, messages) ; contrôler que `leases.spec.ts`
  porte bien la suspension ; réponses à Q1 et Q2.
- [ ] **T1 — Tests rouges** unitaires ; commit.
- [ ] **T2 — Domaine `buildings`** : types, API, fonctions pures ; liste, fenêtre, fiche, panneau (AC-1 à AC-9) ; commit
  à chaque écran.
- [ ] **T3 — Fiche de bail** : types et corps, choix de l'objet, périodicité, montants, refus (AC-10 à AC-15) ; commit.
- [ ] **T4 — Liste des baux** (AC-16) ; commit.
- [ ] **T5 — Textes** : quatre locales, clés orphelines retirées, gardes d'inventaire (AC-18) ; commit.
- [ ] **T6 — E2E** : `leases.spec.ts` rétabli (AC-17), `buildings.spec.ts` ; commit.
- [ ] **T7 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté). Le chapitre
  `factures-recurrentes.tex` se réécrit autour des trois notions, dans l'ordre où l'on s'en sert : inscrire ses immeubles
  et ses objets (remplace la sous-section courte de la 80-4a), créer un bail, montants et charges, facturation du loyer,
  compte et TVA, informations, modifier et archiver, ce que la fiche ne fait pas. **Une règle, une fois** ; les règles que
  la 80-4a et la 80-4b ont écrites se **déplacent**, elles ne se recopient pas. Règles visibles à y trouver :
  - *Immeuble et objet* : la phrase de chacun ; inscrire aussi les locaux vides ou prêtés ; places de parc décrites dans
    l'objet ; l'usage ne change aucun calcul ; nom et libellé uniques, archivés compris, sans distinguer majuscules ni
    accents ; bornes des champs ; l'immeuble d'un objet ne se change pas ; un immeuble qui a des objets ne s'efface pas,
    un objet cité par un bail non plus ; effacer est définitif ; archiver un immeuble ne touche pas ses objets et n'arrête
    pas la facturation des baux ; ce qu'on ne peut plus faire dans un immeuble archivé ; où trouver l'écran.
  - *Bail* : un objet par bail ; seuls les objets actifs d'immeubles actifs sont proposés ; un immeuble unique est choisi
    d'office ; ni locataire ni objet ne se changent, que faire à la place ; deux baux d'un objet ne se chevauchent pas ;
    un bail sans fin bloque le suivant.
  - *Facturation* : quatre périodicités ; premier mois d'une période ; première période écourtée ; le loyer saisi est
    celui d'un mois ; ordre permanent ; les deux régimes, leur phrase, et ce que Kesh ne fait pas encore.
  - *Liste* : filtres par immeuble et par objet, gardés dans l'adresse ; tri ; pas de recherche.
  - *Droits* : Comptable et Administrateur écrivent, effacement compris ; Consultation lit.
  - *Limites* : garantie hors des livres, adaptation du loyer non calculée, aucun courrier.

  *Phrases à reprendre ou à retirer si la 80-4b ne l'a pas fait* : R519, R521, R522 (doublon), R562 (longueurs), R568
  (« ni recherche ni tri au clic » : ajouter les filtres), R573, R574, R575, R581. À reprendre aussi : l'étape « saisissez l'Objet
  loué », `annexes.tex` (glossaire : immeuble, objet), `bienvenue-dans-kesh.tex` s'il décrit les baux. Pas de mention
  « depuis la version » dans le corps ; l'historique va à l'annexe des versions.
- [ ] **T8 — Recette visuelle** et mutations M1 à M10 ; commit.
- [ ] **T9 — Gates** : contrôles du frontend, garde Rust `textes_coherents`, gate complet, E2E complet au dernier commit
  de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Variante simple retenue** : pas d'assistant à étapes. L'epic parle d'un « parcours guidé » ; la charte (TE9) réserve
  l'assistant aux gestes rares, et aucun composant n'existe. Le guidage tient à la phrase de chaque notion, à
  l'enchaînement immeuble → objet → bail, et aux écrans vides qui disent quoi faire.
- **Écarts à la charte, à déclarer « laissés »** : listes d'immeubles et d'objets sans recherche au-delà de quinze choix
  (FO8) ; en-tête de fiche écrit à la main (TE3, déjà E-1, #2236) ; actions de ligne sans `RowActions` (TA9). Une issue par écart qui n'en a pas, ouverte par
  l'orchestrateur après recherche. Les écarts de la 80-1d (#2236 à #2247) ne s'aggravent pas.
- **Adresses** : `/leases/buildings` et `/leases/buildings/<id>` sont des segments fixes, que SvelteKit préfère à
  `/leases/[id]` ; un test de page le prouve. Si l'epic du menu leur donne un autre domaine, l'adresse change sans
  redirection (règle du 2026-12-10).
- **Code partagé** : le domaine des baux importe la lecture des objets de `features/buildings` ; aucune seconde copie des
  types. Les clés restent dans leur domaine (`lint-i18n-ownership`) : d'où deux clés de même texte pour « Immeubles et
  objets ».
- **Cas rares, écrits et non codés** : un objet archivé entre l'ouverture du formulaire et l'envoi est refusé par le
  serveur, sous le champ ; `?unitId=` périmé est ignoré sans message.
- **Angles morts assumés** : la liste des objets proposés ne dit pas lesquels sont déjà loués, l'API ne le donne pas — le
  refus nomme le locataire et les dates ; un parc de plusieurs milliers d'objets chargerait une longue liste.
- **Périmètre exclu** : lot, PDF, brouillon (80-5b) ; personnes du bail (Epic 116) ; forfait, acompte, prorata, changement
  de locataire assisté (Epic 117) ; décompte de charges ; recherche libre dans la liste des baux, que l'API permet ;
  données de démonstration (80-4b, Q1) ; import d'immeubles.
- **Recoupements** : `sitesTotal`, catalogues et inventaires avec tout epic qui touche l'écran ; menu avec l'epic du menu ;
  `factures-recurrentes.tex` avec les 80-5a, 80-5a-bis et 80-5b, menées en parallèle : le second arrivé garde les deux
  textes.

### Écarts entre l'epic, les contrats et le code

1. L'epic veut un « parcours guidé » ; aucun composant d'étapes n'existe (voir plus haut).
2. L'API rend les immeubles et les objets sans pagination ; la règle des 50 lignes se tient à l'écran (AC-2, AC-4).
3. `LEASE_PERIODICITY_NOT_AT_BOUNDARY` naît à la 80-5a-bis, qui n'a pas d'écran : aucune fiche ne disait où il
   s'affiche. AC-14 le prend.
4. Le modèle dit de la facture à ordre permanent qu'elle « n'est pas imprimée » ; elle reste téléchargeable seule depuis
   sa fiche. Le texte d'écran dit « avec les autres ».
5. Le modèle donne la phrase « Montants » avec acompte et forfait : elle serait fausse aujourd'hui, elle ne s'affiche pas.

## Questions au Project Lead

- **Q1 — Où s'ouvrent les immeubles ?** *Recommandation* : un bouton « Immeubles et objets » dans l'en-tête des factures
  récurrentes, sans entrée de menu ; on y va rarement, et le groupe « Quotidien » dépasse déjà sept entrées. *Variante* :
  une entrée de menu. *Due avant le T2.*
- **Q2 — Faut-il couper la story ?** *Recommandation* : **oui, avant la validation.** Deux moitiés se livrent et se
  relisent séparément : **80-4c**, immeubles et objets (AC-1 à AC-9), qui ne dépend que de la 80-4a et peut partir dès
  elle ; **80-4c-bis**, fiche et liste de bail, `leases.spec.ts` rétabli (AC-10 à AC-17), qui dépend des 80-4b et 80-4c.
  Les textes, le manuel et la recette se partagent de même. L'epic passe à douze stories, ce qui demande votre accord.
  *Variante* : la garder entière et ne couper que si la validation recycle, comme l'epic le prévoit.

## Notes de version

- **Immeubles et objets** : un écran pour inscrire ses immeubles et ce qu'on y loue, prête ou occupe.
- **Fiche de bail** : l'objet se choisit dans une liste ; facturation par mois, trimestre, semestre ou année ; charges
  comprises ou au décompte ; ordre permanent. Kesh refuse deux baux du même objet au même moment.
- **Liste des baux** : filtres par immeuble et par objet.

## Change Log

- 2026-12-26 — Fiche rédigée. Trois modules, 20 critères, 10 tâches (T0 à T9), 10 mutations, 2 questions ouvertes.

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
