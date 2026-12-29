# Story 80-4c : immeubles et objets, écrans

Status: done (close le 2026-12-27)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `story/80-4-fiches` à `c35718736`, puis **coupée le
même jour** sur décision du Project Lead : la fiche et la liste de bail sont à la **80-4c-bis**. Sources : le fichier
d'epic (§ 80-4c), le modèle (`modele-baux-charges.md`, § 2 et § 4.1), le contrat de la fiche 80-4a, la charte
d'interface, les fiches 80-1b et 80-1d, le code du frontend relu à cette tête. Le serveur de la 80-4a n'est pas encore
livré : ses noms sont repris de sa fiche et se recontrôlent au T0. La clé de la story garde son nom d'avant la coupe.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.31.0** (numéro provisoire jusqu'au tag). Branche :
`story/80-4c-immeubles-objets-bail-ecrans`, partie de `epic/80-baux-loyers` après la 80-4a et le lot A de la 80-6.
**Aucune migration, aucun code serveur.** Dépend de : 80-4a, et 80-6 (lot A, le menu). Bloque : 80-4c-bis. Elle peut se
mener en même temps que la 80-4b, qui n'a pas d'écran.

## Ce qui est déjà décidé

Les numéros « D » sont ceux d'avant la coupe ; D3, D4, D6 et D7 sont à la 80-4c-bis.

- **D1 — Trois notions à l'écran** : l'immeuble et l'objet (ici), le bail (80-4c-bis). Chacune tient en une phrase, celle
  du modèle (§ 2).
- **D2 — Les places de parc se décrivent dans l'objet** ; deux objets feront deux baux.
- **D5 — Une aide au petit bailleur**, guidée et simple : une phrase par choix ; plus de trois données se saisissent dans
  un panneau de page ; un rôle ne voit pas ce qu'il ne peut pas faire ; 50 lignes par page ; un seul thème, clair.
- **D8 — Les immeubles s'ouvrent par l'entrée « Immeubles » du menu « Loyers et baux »** (Project Lead, 2026-12-26). Le
  groupe, sa place, l'ordre de ses entrées et la case qui l'affiche sont à la **fiche 80-6** ; cette story n'y pose que
  son entrée.
- **D9 — L'écran offre exactement ce que le serveur de la 80-4a admet**, ni plus ni moins (AC-4, AC-6, AC-7).

## Story

En tant que petit bailleur,
je veux inscrire mes immeubles et leurs objets,
afin que Kesh sache ce que je loue, prête ou occupe, avant d'y rattacher mes baux.

## État des lieux (relu au code le 2026-12-26, `c35718736`)

- **Menu** — `routes/(app)/+layout.svelte`, `navGroups` : le groupe « Loyers et baux » et son entrée *Baux* viennent du
  lot A de la 80-6, à relire au T0. Le domaine des baux n'est pas touché ici.
- **Serveur** — `crates/kesh-db/src/repositories/buildings.rs`, relu sur la branche de la 80-4a (`2649dce41`) : dans un
  immeuble archivé, `create_unit`, `update_unit` et la réactivation d'un objet sont refusés ; **archiver** et
  **effacer** un objet y sont admis. Un élément archivé ne se modifie pas, mais s'efface. Un immeuble archivé sans objet
  s'efface aussi.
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

**Deux** : `frontend/src/lib/features/buildings` (neuf, avec `routes/(app)/leases/buildings/`) et `kesh-i18n` ; plus le
cadre (`+layout.svelte`, une entrée de menu), qui n'est d'aucun domaine. Sous la borne de cinq.

## Critères d'acceptation

Les noms de clés, de `data-testid` et de fonctions sont des propositions ; un nom changé se change partout.

### Immeubles et objets

1. **AC-1 — Accès.** Le groupe « Loyers et baux » du menu gagne l'entrée « Immeubles » (`nav-buildings`) →
   `/leases/buildings`, à la place que la 80-6 lui donne (AC-5), montrée à **tout rôle** : Consultation lit. La liste
   n'a pas de lien de retour (EP4) ; la fiche d'un immeuble en porte un, vers la liste.
2. **AC-2 — Liste des immeubles** (`/leases/buildings`) : titre « Immeubles », comme l'entrée du menu, et la phrase de
   l'immeuble ; tableau *Nom* (lien, `building-link-{id}`), *Adresse*, *Objets* (nombre, archivés compris), pastille
   « Archivé » ; case « Afficher les immeubles archivés » ; tri par nom ; 50 lignes par page. L'écran lit la liste entière,
   archivés compris (`includeArchived=true`) ; le filtre et la page se font **à l'écran**, par une fonction pure
   `pageDe(items, offset)`, qui ramène un `offset` trop grand à la **dernière page** (`lastPageOffset`, réemployée).
   L'`offset` et `includeArchived` vivent dans l'adresse, comme pour les baux. Chargement et erreur avec *Réessayer* selon
   TA6 et TA7. Liste vide : une phrase s'il n'y a aucun immeuble, une autre si tous sont archivés et cachés.
3. **AC-3 — Créer un immeuble** : « Nouvel immeuble » (`building-new`), fenêtre à deux champs, *Nom* et *Adresse*
   (facultatif). La réussite ouvre la fiche de l'immeuble, où l'on ajoute les objets : c'est l'enchaînement du parcours.
4. **AC-4 — Fiche de l'immeuble** (`/leases/buildings/<id>`) : nom, adresse ; *Modifier* (même fenêtre), sur un immeuble
   actif seulement ; *Archiver* ou *Réactiver* (directs, réversibles) ; *Supprimer*. *Supprimer* est désactivé tant que
   l'immeuble a des objets, archivés compris, avec la raison en bulle (`buildings-delete-blocked`, voir ci-dessous) ; sinon, l'immeuble fût-il archivé, il ouvre une
   confirmation en question, bouton rouge plein. Dessous, le tableau des objets, trié par libellé : *Libellé*, *Usage*, *Ce
   que l'objet comprend*, *Surface (m²)*, *Volume (m³)*, pastille « Archivé », actions. Les objets archivés sont masqués
   par défaut ; 50 lignes par page, par `pageDe`. La case et la page de ce tableau sont un **état local** de la fiche, **hors
   de l'adresse** : `guardUnsavedChanges` retient tout `goto`, même celui qui ne change que l'adresse de la même page. Elles
   repartent du début quand on quitte la fiche. Surface et volume : à droite, à la suisse (`1’234.50`, « — » si vide).
   Objets tous archivés et masqués : une phrase le dit, et non « Aucun objet ». Lecture en échec : un avis et *Réessayer*.
   Identifiant inconnu ou illisible : « Immeuble introuvable », avec un lien vers la liste.

   **La bulle d'un bouton désactivé** suit le patron du dépôt (`routes/(app)/invoices/[id]/+page.svelte:1518`,
   `EmailTestSection.svelte:255`) : `Tooltip.Trigger` porte ses `props` sur un `<span>` qui entoure le bouton
   (`building-delete-disabled-wrapper`). Le bouton `disabled` ne reçoit ni survol ni focus (`button.svelte:8`) ;
   l'enveloppe, si : bits-ui lui donne `tabindex="0"` et ouvre la bulle au survol **et** au focus clavier. L'enveloppe à
   `title` de `settings/fiscal-years` ne convient pas : elle ne répond qu'à la souris.
5. **AC-5 — Objet** : « Nouvel objet » et l'icône *Modifier* ouvrent un **panneau de page** (`PagePanel`,
   `unit-form-panel`) à cinq champs : *Libellé*, *Usage* (Logement, Local commercial, Annexe, Autre), *Ce que l'objet
   comprend* (facultatif), *Surface (m²)* (facultatif), *Volume (m³)* (facultatif, aide « surface × hauteur »). *Libellé*
   est obligatoire (AC-8) ; à la modification, surface et volume reprennent la valeur de l'API. Échap et *Annuler* ferment
   sans enregistrer ; `guardUnsavedChanges` retient un départ de page. Après l'enregistrement, le panneau se ferme et la
   ligne apparaît.

   **Panneau ouvert, aucun autre geste sur la fiche** : *Modifier*, *Archiver*, *Réactiver* et *Supprimer* l'immeuble,
   « Nouvel objet » et les actions de chaque ligne sont **éteints**, panneau modifié ou non : ils reliraient la fiche ou
   remplaceraient le panneau, et la saisie serait perdue sans un mot.
   - *Modifier*, *Archiver*, *Réactiver* et *Supprimer* l'immeuble, et, sur chaque ligne, *Archiver*, *Réactiver* et
     *Supprimer* l'objet : l'attribut `disabled` ordinaire, que `Button` atténue déjà.
   - *Les deux gestes qui ouvrent ce panneau*, « Nouvel objet » et *Modifier* un objet : `aria-disabled`, sans effet au
     clic, et la même atténuation (`aria-disabled:opacity-50`). `PagePanel` rend le focus, à la fermeture, au bouton qui
     l'a ouvert : un bouton `disabled` ne le prendrait pas.
   - **Une phrase visible dit pourquoi** (`buildings-panel-open-note`), une seule fois, entre l'en-tête
     de la fiche et le panneau ; chaque geste éteint s'y rattache par `aria-describedby`. Elle disparaît avec le panneau.

   Panneau ouvert, *Supprimer* l'immeuble ne montre que cette phrase ; panneau fermé, il montre la raison de l'AC-4. La case des archivés et la
   pagination des objets restent actives.
6. **AC-6 — Actions d'un objet** : *Modifier* (icône), sur un objet actif seulement ; *Archiver* ou *Réactiver* ;
   *Supprimer* (confirmation), actif ou archivé. Panneau fermé, aucun de ces gestes n'est désactivé, donc aucune bulle de
   raison : c'est le serveur qui refuse. Un refus du serveur à la suppression s'affiche **dans la fenêtre**, avec
   son message. Les liens vers les baux de l'objet, et le refus d'un objet loué avec son lien, viennent à la 80-4c-bis
   (AC-8).
7. **AC-7 — Immeuble archivé** : ni « Nouvel objet », ni modification, ni réactivation d'objet, et une phrase dit de
   réactiver d'abord l'immeuble. *Archiver* un objet actif et *Supprimer* un objet restent offerts, comme au serveur. Ses
   objets gardent leur propre état.
8. **AC-8 — Refus à leur place** : `BUILDING_FIELD_INVALID`, `BUILDING_UNIT_FIELD_INVALID` (`details.field`),
   `BUILDING_NAME_TAKEN` et `BUILDING_UNIT_LABEL_TAKEN` s'affichent **sous leur champ**, avec le message du serveur ;
   `OPTIMISTIC_LOCK_CONFLICT` propose *Recharger* sans perdre la saisie avant le clic ; `BUILDING_ARCHIVED`,
   `BUILDING_UNIT_ARCHIVED`, `BUILDING_NOT_ARCHIVED`, `BUILDING_UNIT_NOT_ARCHIVED` relisent la fiche et le disent ;
   `BUILDING_IN_USE` (un objet ajouté depuis un autre onglet) s'affiche **dans la fenêtre de confirmation**, et la fiche se
   relit derrière elle.

   **Hors d'un formulaire**, *Archiver*, *Réactiver* ou *Supprimer* sur `OPTIMISTIC_LOCK_CONFLICT` relit la fiche aussitôt et le
   dit (il n'y a aucune saisie à garder ; la fenêtre de suppression se ferme, sa version étant périmée). `NOT_FOUND` :
   l'immeuble a disparu, « Immeuble introuvable » ; l'objet a disparu, la fiche se relit et le dit, le panneau ou la fenêtre
   se ferme.

   ***Nom* et *Libellé*** vides sont refusés sous leur champ, à l'envoi, sans appel (`buildings-required`), et le champ reçoit
   le focus.

   **Surface et volume** se lisent par une fonction pure, `lireMesure`, sous le champ, à l'envoi, sans appel. Elle
   réemploie la grammaire du dépôt (`classifyPriceInput` et `normalizePriceInput`), sans copie, et y ajoute les deux
   règles que celle-ci ne porte pas : plus grand que zéro, deux décimales au plus. « 82,5 » et « 82.5 » donnent `82.5` ;
   « 0 », « -1 », « abc », « 82.125 » (ambigu) et « 82.1250 » sont refusés, avec un seul message. Vide : `null`.
9. **AC-9 — Rôles** : Consultation voit les deux écrans, sans aucun bouton d'écriture, et aucune phrase ne l'invite à un geste
   qu'elle n'a pas : les clés `-hint` (listes vides, immeuble archivé, locaux à inscrire) ne lui sont pas montrées.

### Textes, manuel

10. **AC-10 — Textes** : quatre locales, aucune chaîne en dur, aucune clé orpheline.
11. **AC-11 — Manuel** : tâche T5. Chaque règle visible y figure une fois, et aucune phrase fausse ne reste.
12. **AC-12 — Charte et accessibilité** : `axe` sans violation sur les deux écrans, la fenêtre et le panneau ouverts ;
    chaque champ a son libellé et son erreur reliée ; tout se fait au clavier.

## Textes (fr-CH, de-CH, it-CH, en-CH)

Les catalogues suivent la convention du bloc `leases-*` (apostrophe typographique en français, « Mietvertragsblatt »,
« scheda di locazione », « property ») ; en italien, un bouton est à l'impératif (« Archivia », « Riprova »), comme dans ce
bloc. « Supprimer » est le verbe de la charte (VO2). Clés neuves des immeubles :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `buildings-page-title` | Immeubles | Liegenschaften | Immobili | Buildings |
| `buildings-page-description` | Un immeuble réunit les objets qui partagent les mêmes factures de charges. | Eine Liegenschaft umfasst die Objekte, die dieselben Nebenkostenrechnungen teilen. | Un immobile riunisce gli oggetti che condividono le stesse fatture di spese. | A building groups the properties that share the same expense invoices. |
| `buildings-back` | Retour aux immeubles | Zurück zu den Liegenschaften | Torna agli immobili | Back to buildings |
| `buildings-new` | Nouvel immeuble | Neue Liegenschaft | Nuovo immobile | New building |
| `buildings-create` | Créer l’immeuble | Liegenschaft erstellen | Crea l’immobile | Create building |
| `buildings-edit-title` | Modifier l’immeuble | Liegenschaft bearbeiten | Modifica l’immobile | Edit building |
| `buildings-include-archived` | Afficher les immeubles archivés | Archivierte Liegenschaften anzeigen | Mostra gli immobili archiviati | Show archived buildings |
| `buildings-empty` | Aucun immeuble. | Keine Liegenschaft. | Nessun immobile. | No building. |
| `buildings-empty-hint` | Créez le premier, puis ajoutez-y vos objets. | Legen Sie die erste an und fügen Sie dann Ihre Objekte hinzu. | Create il primo, poi aggiungete i vostri oggetti. | Create the first one, then add your properties. |
| `buildings-empty-archived` | Tous vos immeubles sont archivés. Cochez la case pour les voir. | Alle Liegenschaften sind archiviert. Aktivieren Sie das Kontrollkästchen, um sie zu sehen. | Tutti gli immobili sono archiviati. Attivate la casella per vederli. | All your buildings are archived. Tick the box to see them. |
| `buildings-load-error` | Les immeubles n’ont pas pu être chargés. | Die Liegenschaften konnten nicht geladen werden. | Impossibile caricare gli immobili. | The buildings could not be loaded. |
| `buildings-retry` | Réessayer | Erneut versuchen | Riprova | Retry |
| `buildings-reload` | Recharger | Neu laden | Ricarica | Reload |
| `buildings-count-one` / `-other` | { $count } immeuble / { $count } immeubles | { $count } Liegenschaft / { $count } Liegenschaften | { $count } immobile / { $count } immobili | { $count } building / { $count } buildings |
| `buildings-col-name` | Nom | Name | Nome | Name |
| `buildings-col-address` | Adresse | Adresse | Indirizzo | Address |
| `buildings-col-units` | Objets | Objekte | Oggetti | Properties |
| `buildings-archived` | Archivé | Archiviert | Archiviato | Archived |
| `buildings-archive` / `-reactivate` | Archiver / Réactiver | Archivieren / Reaktivieren | Archivia / Riattiva | Archive / Reactivate |
| `buildings-delete` | Supprimer | Löschen | Elimina | Delete |
| `buildings-delete-blocked` | Cet immeuble a des objets, archivés compris : il ne se supprime pas. | Diese Liegenschaft hat Objekte, archivierte inbegriffen: Sie lässt sich nicht löschen. | Questo immobile ha degli oggetti, compresi quelli archiviati: non si può eliminare. | This building has properties, archived ones included: it cannot be deleted. |
| `buildings-delete-title` | Supprimer l’immeuble « { $name } » ? | Liegenschaft «{ $name }» löschen? | Eliminare l’immobile «{ $name }»? | Delete the building "{ $name }"? |
| `buildings-delete-body` | La suppression est définitive. | Das Löschen ist endgültig. | L’eliminazione è definitiva. | Deletion is permanent. |
| `buildings-saved` | Immeuble « { $name } » enregistré. | Liegenschaft «{ $name }» gespeichert. | Immobile «{ $name }» salvato. | Building "{ $name }" saved. |
| `buildings-deleted` | Immeuble « { $name } » supprimé. | Liegenschaft «{ $name }» gelöscht. | Immobile «{ $name }» eliminato. | Building "{ $name }" deleted. |
| `buildings-archived-note` | Cet immeuble est archivé. | Diese Liegenschaft ist archiviert. | Questo immobile è archiviato. | This building is archived. |
| `buildings-archived-note-hint` | Réactivez-le pour ajouter, modifier ou réactiver un objet. | Reaktivieren Sie sie, um ein Objekt hinzuzufügen, zu ändern oder zu reaktivieren. | Riattivatelo per aggiungere, modificare o riattivare un oggetto. | Reactivate it to add, edit or reactivate a property. |
| `buildings-changed` | Cet élément a été modifié entre-temps. La fiche a été relue : recommencez. | Dieses Element wurde inzwischen geändert. Die Seite wurde neu geladen: Versuchen Sie es erneut. | Questo elemento è stato modificato nel frattempo. La scheda è stata riletta: riprovate. | This item has been changed in the meantime. The page was reloaded: try again. |
| `buildings-unit-gone` | Cet objet n’existe plus. La fiche a été relue. | Dieses Objekt existiert nicht mehr. Die Seite wurde neu geladen. | Questo oggetto non esiste più. La scheda è stata riletta. | This property no longer exists. The page was reloaded. |
| `buildings-detail-load-error` | L’immeuble n’a pas pu être chargé. | Die Liegenschaft konnte nicht geladen werden. | Impossibile caricare l’immobile. | The building could not be loaded. |
| `buildings-notfound` | Immeuble introuvable | Liegenschaft nicht gefunden | Immobile non trovato | Building not found |
| `buildings-units-title` | Objets | Objekte | Oggetti | Properties |
| `buildings-units-help` | Un objet est ce que vous louez, prêtez ou occupez : appartement, garage, cave, local. | Ein Objekt ist, was Sie vermieten, ausleihen oder selbst nutzen: Wohnung, Garage, Keller, Raum. | Un oggetto è ciò che affittate, prestate o occupate: appartamento, garage, cantina, locale. | A property is what you rent out, lend or occupy: flat, garage, cellar, room. |
| `buildings-units-help-hint` | Inscrivez aussi les locaux vides ou prêtés. | Erfassen Sie auch leere oder ausgeliehene Räume. | Inserite anche i locali vuoti o prestati. | Also enter empty or lent premises. |
| `buildings-panel-open-note` | Enregistrez ou annulez le formulaire pour retrouver les autres boutons de la fiche. | Speichern Sie das Formular oder brechen Sie ab, um die anderen Schaltflächen der Seite wieder zu nutzen. | Salvate il modulo o annullate per riattivare gli altri pulsanti della scheda. | Save or cancel the form to use the other buttons on this page again. |
| `buildings-units-empty` | Aucun objet. | Kein Objekt. | Nessun oggetto. | No property. |
| `buildings-units-empty-hint` | Ajoutez ce que vous louez, prêtez ou occupez. | Fügen Sie hinzu, was Sie vermieten, ausleihen oder selbst nutzen. | Aggiungete ciò che affittate, prestate o occupate. | Add what you rent out, lend or occupy. |
| `buildings-units-empty-archived` | Tous les objets sont archivés. Cochez la case pour les voir. | Alle Objekte sind archiviert. Aktivieren Sie das Kontrollkästchen, um sie zu sehen. | Tutti gli oggetti sono archiviati. Attivate la casella per vederli. | All the properties are archived. Tick the box to see them. |
| `buildings-units-include-archived` | Afficher les objets archivés | Archivierte Objekte anzeigen | Mostra gli oggetti archiviati | Show archived properties |
| `buildings-units-count-one` / `-other` | { $count } objet / { $count } objets | { $count } Objekt / { $count } Objekte | { $count } oggetto / { $count } oggetti | { $count } property / { $count } properties |
| `buildings-unit-new` | Nouvel objet | Neues Objekt | Nuovo oggetto | New property |
| `buildings-unit-create` | Créer l’objet | Objekt erstellen | Crea l’oggetto | Create property |
| `buildings-unit-edit` | Modifier l’objet { $label } | Objekt { $label } bearbeiten | Modifica l’oggetto { $label } | Edit property { $label } |
| `buildings-unit-label` | Libellé | Bezeichnung | Denominazione | Name |
| `buildings-unit-label-help` | Par exemple « 2e étage gauche » ou « Garage 3 ». | Zum Beispiel «2. Stock links» oder «Garage 3». | Per esempio «2° piano a sinistra» o «Garage 3». | For example "2nd floor left" or "Garage 3". |
| `buildings-unit-usage` | Usage | Nutzung | Uso | Use |
| `buildings-unit-usage-help` | L’usage est une indication : il ne change aucun calcul. | Die Nutzung ist ein Hinweis: Sie ändert keine Berechnung. | L’uso è un’indicazione: non cambia alcun calcolo. | The use is for information: it changes no calculation. |
| `buildings-usage-dwelling` | Logement | Wohnraum | Abitazione | Dwelling |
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
| `buildings-unit-delete-title` | Supprimer l’objet « { $label } » ? | Objekt «{ $label }» löschen? | Eliminare l’oggetto «{ $label }»? | Delete the property "{ $label }"? |
| `buildings-unit-saved` | Objet « { $label } » enregistré. | Objekt «{ $label }» gespeichert. | Oggetto «{ $label }» salvato. | Property "{ $label }" saved. |
| `buildings-unit-deleted` | Objet « { $label } » supprimé. | Objekt «{ $label }» gelöscht. | Oggetto «{ $label }» eliminato. | Property "{ $label }" deleted. |

*Annuler*, *Enregistrer*, *Enregistrement…*, *Actions*, *Modifier* et « (facultatif) » viennent de `common-*`.

Clé du menu, au nom proposé par la fiche 80-6 :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `nav-buildings` | Immeubles | Liegenschaften | Immobili | Buildings |

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`, jamais par un libellé traduit.

**Unitaires (Vitest)** :

- `features/buildings/building-helpers.test.ts` : `pageDe` (0, 50, 51 lignes ; `offset` au-delà ramené à la dernière page),
  place de chaque refus de l'AC-8, `BUILDING_IN_USE` compris, `lireMesure` (les sept saisies de l'AC-8 et leur résultat),
  corps envoyé (facultatifs vides → `null`), nom et libellé vides refusés.
- `routes/(app)/leases/buildings/buildings-list-page.test.ts` : `offset` et `includeArchived` lus dans l'adresse et écrits
  par la page et la case ; vide ; tous archivés ; erreur, réessayer ; Consultation sans bouton d'écriture ni
  `buildings-empty-hint`.
- `routes/(app)/leases/buildings/building-detail-page.test.ts` : « Immeuble introuvable » ; objets archivés masqués par
  défaut, puis montrés ; tous archivés ; Consultation sans bouton d'écriture ; *Supprimer* désactivé avec des objets, sa
  raison ouverte au survol puis au focus de l'enveloppe,
  offert sur un immeuble archivé sans objet ; pas de *Modifier* sur un immeuble ni sur un objet archivé ; immeuble
  archivé : ni « Nouvel objet », ni modification, ni réactivation d'objet, mais *Archiver* et *Supprimer* ;
  `BUILDING_IN_USE` dans la fenêtre et fiche relue ; refus de suppression d'un objet dans la fenêtre ; conflit de
  version : *Recharger* au clic, saisie gardée avant ; relecture sur chacun des quatre refus d'état ; départ de page retenu
  quand le panneau est modifié ; **panneau modifié, la case et la page des objets n'appellent pas `goto`** et gardent la
  saisie ; **panneau ouvert, chaque autre geste est éteint et n'appelle rien, la phrase est là et chacun la cite par
  `aria-describedby`**, « Nouvel objet » et *Modifier* un objet portent `aria-disabled:opacity-50` ; panneau fermé, plus de phrase, gestes actifs, focus revenu au bouton d'ouverture (« Nouvel objet »,
  puis *Modifier*) ; conflit à l'archivage et à la suppression : fiche relue, sans *Recharger* ; `NOT_FOUND` de l'immeuble,
  puis de l'objet ; lecture en échec, *Réessayer* ; surface à la suisse dans le tableau, brute dans le panneau ; libellé vide
  refusé sous son champ ; Consultation sans `buildings-archived-note-hint`,
  `buildings-units-help-hint` ni `buildings-units-empty-hint`.
- `routes/(app)/layout-menu-loyers.test.ts` (80-6) : `le groupe loyers porte Immeubles, à sa place`, pour Comptable et
  Consultation. Gardes du menu recomptées : `COUPLES_ATTENDUS`, `FAMILLES_RESOLUES['nav-']`, `sidebar-navigation.spec.ts`.

**E2E neufs** — `frontend/tests/e2e/buildings.spec.ts` : ouvrir les immeubles par le menu (`helpers/menu.ts`, 80-6) ; créer
un immeuble et deux objets ; nom déjà pris sous son champ ; supprimer un objet libre ; archiver un immeuble puis le
réactiver ; Consultation en lecture ; Échap ferme le panneau ; `axe` sur la liste, la fiche, la fenêtre et le panneau. Il
prouve aussi que `/leases/buildings` n'ouvre pas une fiche de bail. `leases.spec.ts` n'est pas touché : la 80-4b le
suspend, la 80-4c-bis le rétablit.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | garde de rôle retirée de la fiche d'un immeuble | `building-detail-page.test.ts` |
| M2 | *Supprimer* actif avec des objets | `building-detail-page.test.ts` |
| M3 | `offset` ignoré par `pageDe` | `building-helpers.test.ts` |
| M4 | place de `BUILDING_NAME_TAKEN` rendue générale | `building-helpers.test.ts` ; E2E du nom déjà pris |
| M5 | « Nouvel objet » montré dans un immeuble archivé | `building-detail-page.test.ts` |
| M6 | *Modifier* montré sur un élément archivé | `building-detail-page.test.ts` |
| M7 | la règle des deux décimales retirée de `lireMesure` | `building-helpers.test.ts` (« 82.1250 ») |
| M8 | l'entrée « Immeubles » cachée à Consultation | `layout-menu-loyers.test.ts` |
| M9 | la case des objets archivés écrite dans l'adresse par `goto` | `building-detail-page.test.ts`, panneau modifié |
| M10 | *Archiver* un objet laissé actif, panneau ouvert | `building-detail-page.test.ts`, gestes éteints |
| M11 | la phrase du panneau ouvert retirée | `building-detail-page.test.ts`, gestes éteints |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair ; jointes au
Dev Agent Record et au prompt de la revue. États à capturer :

1. liste des immeubles : vide ; tous archivés ; peuplée, avec un archivé ; en erreur ; vue par Consultation ;
2. fenêtre « Nouvel immeuble » : vide ; nom déjà pris ;
3. fiche d'un immeuble : sans objet ; avec objets, dont un archivé ; immeuble archivé, avec ses gestes restants ;
   *Supprimer* désactivé, bulle ouverte au survol, puis au clavier ;
4. panneau de l'objet : création, les autres gestes **visiblement** atténués et la phrase qui dit pourquoi ; modification ; surface refusée ; libellé vide ;
5. suppression : confirmation d'un objet ; refus d'un immeuble qui a reçu un objet entre-temps ;
6. menu « Loyers et baux » ouvert, avec l'entrée « Immeubles » ;
7. une largeur de 1280 px pour les tableaux.

## Tâches

- [x] **T0 — Départ** : relire la 80-4a **livrée** (noms, statuts, messages, et le verbe « supprimer » de ses textes
  français) et le lot A de la 80-6.
- [x] **T1 — Tests rouges** unitaires ; commit.
- [x] **T2 — Domaine `buildings`** : types, API, fonctions pures ; liste, fenêtre, fiche, panneau, entrée du menu
  (AC-1 à AC-9) ; commit à chaque écran.
- [x] **T3 — Textes** : quatre locales, gardes d'inventaire (AC-10) ; commit.
- [x] **T4 — E2E** : `buildings.spec.ts` ; commit.
- [x] **T5 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté). La sous-section courte de la 80-4a
  dans `factures-recurrentes.tex` devient « Inscrire ses immeubles et ses objets », avec ses étapes d'écran ; le reste du
  chapitre se réécrit à la 80-4c-bis. **Une règle, une fois** ; les règles que la 80-4a a écrites se **reprennent**, elles
  ne se recopient pas. Règles visibles à y trouver :
  - *Règles de la 80-4a* : la phrase de l'immeuble et celle de l'objet ; inscrire aussi les locaux vides ou prêtés ;
    places de parc décrites dans l'objet ; l'usage ne change aucun calcul ; nom et libellé uniques, archivés compris,
    sans distinguer majuscules ni accents ; bornes des champs ; l'immeuble d'un objet ne se change pas ; un immeuble qui
    a des objets ne se supprime pas ; un élément archivé ne se modifie pas, on le réactive ; archiver un immeuble ne
    touche pas ses objets ; dans un immeuble archivé, on n'ajoute, ne modifie ni ne réactive aucun objet, mais on peut
    en archiver ou en supprimer un ;
  - *Règles de l'écran* : où il se trouve (*Loyers et baux* → *Immeubles*) ; tri par nom, puis par libellé ; les
    archivés sont masqués, deux cases les montrent ; 50 lignes par page ; la page et la case de la **liste** restent
    dans l'adresse, celles du tableau des objets repartent du début quand on quitte la fiche ;
    la colonne *Objets* compte aussi les archivés ; créer un immeuble ouvre sa fiche ; archiver et réactiver sont
    immédiats, supprimer demande une confirmation et est définitif ; Échap ou *Annuler* ferment le panneau sans
    enregistrer ; quitter la page avec un panneau modifié demande confirmation ; **panneau ouvert, les autres
    boutons de la fiche sont éteints** jusqu'à ce qu'on l'enregistre ou l'annule ; nom et libellé obligatoires ; surface et volume : virgule ou point, «
    1.250 » refusé comme ambigu ; si quelqu'un a modifié l'élément entre-temps, *Recharger* au clic dans un formulaire,
    fiche relue d'office sinon ; « Immeuble
    introuvable » ;
  - *Droits* : Comptable et Administrateur écrivent, suppression comprise ; Consultation lit.

  *Phrases de la 80-4a que la story rend fausses*, dans la même sous-section : « cette version n'a pas d'écran pour eux » et
  « Une intégration crée l'immeuble, puis ses objets » (l'API reste, dite après l'écran). « La fiche de bail ne les cite pas
  encore » est à la 80-4c-bis, sauf si la 80-4b l'a déjà récrite.

  À reprendre aussi : `annexes.tex` (glossaire : immeuble, objet) ; `conseils-d-utilisation-au-quotidien.tex`,
  l'énumération des listes qui affichent *Réessayer* (la liste et la fiche des immeubles s'y ajoutent). Les phrases de
  la 80-4a qui disent « efface » passent à « supprime ». Pas de mention « depuis la version » dans le corps.
- [x] **T6 — Recette visuelle** et mutations M1 à M11 ; commit.
- [x] **T7 — Gates** : contrôles du frontend, garde Rust `textes_coherents`, gate complet, E2E complet au dernier commit
  de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Variante simple retenue** : pas d'assistant à étapes. L'epic parle d'un « parcours guidé » ; la charte (TE9) réserve
  l'assistant aux gestes rares, et aucun composant n'existe. Le guidage tient à la phrase de chaque notion, à
  l'enchaînement immeuble → objet → bail, et aux écrans vides qui disent quoi faire.
- **Écarts à la charte, à déclarer « laissés »** : en-tête de fiche écrit à la main (TE3, déjà E-1, #2236) ; liste vide
  sans bouton de création (TA5, déjà E-4, #2239) ; actions de ligne sans `RowActions` (TA9) ; tri par défaut non dit à
  l'écran (TA3) ; case et page du tableau des objets hors de l'adresse (TA10, qui vise les listes ; motif à l'AC-4) ; raison des gestes éteints, panneau ouvert, dite par une phrase visible et non par une bulle sur chacun (BO7, CO5) ; ligne non mise en évidence après l'enregistrement (NA7). Une issue par écart qui n'en a pas, ouverte par
  l'orchestrateur après recherche. FO7 vise les montants : surface et volume n'en sont pas. Les écarts de la 80-1d (#2236 à
  #2247) ne s'aggravent pas.
- **Adresses** : `/leases/buildings` et `/leases/buildings/<id>` sont des segments fixes, que SvelteKit préfère à
  `/leases/[id]` ; `buildings.spec.ts` le prouve, un test de page ne monte pas le routeur.
- **Code partagé** : le domaine des baux importera la lecture des objets (80-4c-bis).
- **Case décochée** (80-6, lot B) : l'écran reste ouvert par son adresse. Le second arrivé, d'elle ou de cette story, coche
  la case au montage de `buildings.spec.ts`.
- **Angle mort assumé** : un parc de plusieurs milliers d'objets chargerait une longue liste.
- **Périmètre exclu** : fiche et liste de bail, liens de l'objet vers ses baux, `leases.spec.ts` (80-4c-bis) ; lot, PDF,
  brouillon (80-5b, 80-5c) ; décompte de charges ; données de démonstration (80-4b, Q1) ; import d'immeubles.
- **Recoupements** : `sitesTotal`, catalogues et inventaires avec tout epic qui touche l'écran ; menu avec la 80-6 ;
  `factures-recurrentes.tex` avec la 80-4b, menée en parallèle : le second arrivé garde les deux textes.

### Écarts entre l'epic, les contrats et le code

1. L'epic veut un « parcours guidé » ; aucun composant d'étapes n'existe (voir plus haut).
2. L'API rend les immeubles et les objets sans pagination ; la règle des 50 lignes se tient à l'écran (AC-2, AC-4).

## Questions au Project Lead

Aucune ouverte.

- **Q1 — Où s'ouvrent les immeubles ?** **Tranchée le 2026-12-26** : par l'entrée « Immeubles » du menu « Loyers et baux »
  (D8, fiche 80-6), et non par un bouton de la page des baux.
- **Q2 — Faut-il couper la story ?** **Tranchée le 2026-12-26** : oui. 80-4c (cette fiche) et 80-4c-bis ; l'epic passe à
  douze stories.

## Notes de version

- **Immeubles et objets** : un écran pour inscrire ses immeubles et ce qu'on y loue, prête ou occupe.

## Change Log

- 2026-12-26 — Fiche rédigée. Trois modules, 20 critères, 10 tâches (T0 à T9), 10 mutations, 2 questions ouvertes.

- 2026-12-26 — **Coupe décidée par le Project Lead** (Q2 tranchée), avant toute validation. Anciens numéros → nouveaux :
  AC-1 à AC-9 gardent le leur (AC-6 perd ses liens vers les baux, AC-9 la mention de « Voir les baux ») ; AC-10 à AC-17 →
  80-4c-bis, AC-1 à AC-7 et AC-9 ; les liens de l'AC-6 → 80-4c-bis, AC-8 ; AC-18 à AC-20 partagés → AC-10 à AC-12 ici et
  là. Mutations : M7 → M1, M8 → M2 ; M1 à M6, M9 et M10 → 80-4c-bis. Tâches : T2 reste ; T5 → T3, T6 → T4, T7 → T5, T8 →
  T6, T9 → T7 ; T3 et T4 → 80-4c-bis. **Ajoutées à la coupe** : les mutations M3 à M5, dont les tests existaient déjà.
  La story ne dépend plus que de la 80-4a. Après la coupe : trois modules, 12 critères, 8 tâches (T0 à T7), 5 mutations,
  1 question ouverte (Q1).
- 2026-12-26 — **Validation, passe 1** (complète, contexte frais, Fable 5.2 ; rapport hors dépôt, `kesh-gate-logs/e80/`),
  remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 4 (C-M1 à C-M4), LOW 9 (C-L1 à C-L9).
  Prémisses relues dans le code, la charte et le serveur de la 80-4a ; tous corrigés, sauf la part de C-L7 sur FO7,
  écartée (la règle vise les montants). **Changent** : « Supprimer » au lieu d'« Effacer » (C-M1) ; gestes offerts
  alignés sur le serveur, `BUILDING_IN_USE` placé (C-M2, D9) ; tests d'un cas par critère (C-M3) ; règles d'écran au
  manuel (C-M4) ; `lireMesure` (C-L8), dernière page (C-L9), deux phrases de liste vide (C-L6). **Décision du Project
  Lead portée (D8)** : Q1 tranchée, entrée de menu ; le bouton de la liste des baux, sa clé, le lien de retour vers les
  baux et leur test disparaissent ; le titre de la page suit le menu. La story dépend aussi du lot A de la 80-6 et ne
  touche plus le domaine des baux. Après la passe : deux modules, 12 critères, 8 tâches (T0 à T7), 8 mutations, aucune
  question ouverte.
- 2026-12-26 — **Release visée : 0.31.0** (décision du Project Lead) ; la 0.30.0 devient une release de TVA seule. Rien d'autre ne
  change ici.
- 2026-12-26 — **Validation, passe 2** (complète, contexte frais, Opus 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`),
  remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 1 (N-M1), LOW 5 (N-L1 à N-L5) ; à la passe 1 :
  0, 0, 4, 9. Prémisses relues au code (`unsaved-changes.svelte.ts`, `client.js` de SvelteKit, `page-panel.svelte`,
  `buildings.rs`) ; tous corrigés. **N-M1** : défaut d'origine, resserré par le correctif de C-L9 ; variante simple retenue,
  qui **retire** du comportement : la case et la page des objets sortent de l'adresse, et le panneau ouvert éteint les autres
  gestes. Écart au rapport : ils sont éteints, non cachés, sinon le focus ne revient pas au bouton d'ouverture. **LOW** :
  conflit et disparition hors d'un formulaire (N-L1) ; lecture en échec de la fiche (N-L2) ; phrases d'invite cachées à
  Consultation (N-L3) ; phrases de manuel nommées (N-L4) ; champs obligatoires et format des mesures (N-L5). Après la passe :
  deux modules, 12 critères, 8 tâches (T0 à T7), 10 mutations, aucune question ouverte.

- 2026-12-26 — **Validation, passe 3** (ciblée sur la remédiation de la passe 2, contexte frais, Sonnet 5.6 ; rapport hors
  dépôt, `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings de cette fiche : CRITICAL 0, HIGH 0, MEDIUM 1 (T-M1), LOW 1
  (T-L1). Prémisses relues dans `button.svelte`, `page-panel.svelte` et la charte (BO7, CO5) ; tous corrigés. **Recyclage
  déclaré** : T-M1 naît du correctif de N-M1, dont les gestes éteints ne se voyaient pas et ne disaient rien. Variante simple
  retenue : une phrase visible, `disabled` ordinaire partout, `aria-disabled` pour les seuls gestes qui ouvrent le panneau ;
  M11. **T-L1** : « Inscrivez aussi les locaux vides ou prêtés. » passe dans une clé `-hint`, cachée à Consultation.
  Tendance (MEDIUM, LOW) : passe 1, 4 et 9 ; passe 2, 1 et 5 ; passe 3, 1 et 1. Après la passe : deux modules, 12 critères,
  8 tâches (T0 à T7), 11 mutations, aucune question ouverte.

- 2026-12-26 — **Validation, passe 4** (ciblée sur la remédiation de la passe 3, contexte frais, Haiku ; rapport hors
  dépôt, `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Rendu : CRITICAL 0, HIGH 0, MEDIUM 2, LOW 4. **Reclassés LOW par
  l'orchestrateur**, prémisses relues à la source : **P4-M1**, en deux, *a)* la phrase sur *Supprimer* visait le panneau
  ouvert, juste mais mal dite, récrite ; *b)* un bouton `disabled` ne porte pas de bulle lui-même, mais le dépôt a déjà
  l'enveloppe qui la porte, à la souris et au clavier : elle est citée à l'AC-4, aucune règle ne change ; **P4-M2**, T6
  disait « M1 à M10 » pour onze mutations, un décompte. **LOW** : une seule clé pour la phrase du panneau (P4-L1) ; gestes
  de ligne nommés (P4-L2) ; assertion sur l'atténuation, sans mutation de plus (P4-L3) ; clés cachées à Consultation
  nommées dans les tests (P4-L4). Texte seul, contrôlé au `grep` : la boucle se clôt, **validation terminée**. Tendance
  après reclassement (MEDIUM, LOW) : 4 et 9 ; 1 et 5 ; 1 et 1 ; 0 et 7. Deux modules, 12 critères, 8 tâches (T0 à T7), 11 mutations, aucune
  question ouverte.

- 2026-12-27 — **Développement** (T0 à T6), de `41aae4f99` à la tête de la branche. Aucun critère, aucune règle ne change.
  Une retouche hors du domaine : `scroll-margin-top` sur `PagePanel`, voir le compte rendu.

- 2026-12-27 — **Rejeu sur `0cb62467c`** : `textes_coherents` seul y avait tourné avant la revue. Le lot de rejeu a attendu son tour
  sur la station et a été fondu dans celui de la remédiation : Vitest, `check`, build et Playwright n'ont donc **pas** tourné sur
  ce commit-là, mais sur la remédiation ci-dessous.

- 2026-12-27 — **Revue de code, passe 1** (complète, contexte frais, Sonnet 5.6 ; rapport hors dépôt, `kesh-gate-logs/e80/`),
  remédiée par Opus 5.6. Findings : CRITICAL 0, HIGH 0, MEDIUM 1, LOW 9. Prémisses relues au code et dans `bits-ui` ; aucune
  écartée. **M1** : pendant l'envoi, Échap, l'appui dehors et la croix ne ferment plus aucune des deux fenêtres (patron de
  `VatReturnFileDialog`) ; tests écrits d'abord, rouge observé, puis chaque garde retirée seule fait rougir son test. **L1** :
  gardé et déclaré aux écarts. **L2** : *Réactiver* un objet, *Recharger* sur un immeuble ou un objet archivé, *Annuler* au
  clic, retour de la bulle : un test chacun. **L3** : R2095 et R2098 précisées. **L4** : le titre du panneau suit l'objet
  rechargé. **L5** : « La fiche a été relue » exige une relecture réussie ; sinon le panneau et la saisie restent. **L6** :
  en anglais, « property » et « name » partout, messages du serveur, journal et export compris, y compris les messages du
  bail (même mot). **L7** : le focus perdu revient au bouton qui remplace, à la ligne, ou au titre « Objets ». **L8** : un mot
  long se coupe dans le titre de page et le panneau (composants partagés), les fenêtres et les tableaux, vu à l'écran.
  **L9** : `role="status"`.
  **Contrôles** : sur `b4c2f2ca8`, Vitest ciblé 1636 verts (103 fichiers), `check`, `lint-i18n-ownership`, build,
  `textes_coherents`, Playwright `buildings` et `sidebar-navigation` 36 verts, captures ; sur le commit suivant `cf1e81ab3`
  (deux classes de cellule, un test), Vitest ciblé 1305 verts (90 fichiers), `check`, build, Playwright `buildings` 8 verts,
  captures. Ni gate complet ni E2E complet.

- 2026-12-27 — **Revue de code, passe 2** (ciblée sur la remédiation de la passe 1, contexte frais, Opus 5.6 ; rapport hors
  dépôt, `kesh-gate-logs/e80/`), remédiée par Opus 5.6. Findings : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 4 ; à la passe 1 : 0, 0,
  1, 9. **N1** : un panneau quitté ou remplacé pendant la lecture de *Recharger* n'est plus rouvert ni retitré. **N2** : le
  focus se rend sans faire défiler la page, et jamais au crayon, dont la bulle s'ouvrirait. **N3** : il se rend aussi quand
  *Recharger*, ou une disparition, ferme le panneau ou la fenêtre. Tests d'abord, six rouges observés. **N4** : déclaré, non
  corrigé (voir le compte rendu).

- 2026-12-27 — **Revue de code, passe 3** (ciblée sur la remédiation de la passe 2, contexte frais, Sonnet 5.6 ; rapport hors
  dépôt, `kesh-gate-logs/e80/`). Findings : CRITICAL 0, HIGH 0, MEDIUM 0, LOW 2. **P3-1** (une disparition fermait un panneau
  rouvert entre-temps) et **P3-2** (le focus se rendait à *Archiver*, qu'une Entrée de plus lançait) se corrigent dans la
  80-4c-bis, dont la revue complète les relit. **Revue terminée.** Tendance (CRITICAL, HIGH, MEDIUM, LOW) : 0/0/1/9, 0/0/0/4,
  0/0/0/2 ; modèles : Sonnet 5.6 (complète), Opus 5.6 (ciblée), Sonnet 5.6 (ciblée). Aucun reclassement.
- 2026-12-27 — **Gates** : un seul gate complet et un seul E2E complet, sur la tête de la 80-4c-bis, couvrent les deux stories
  (décision de l'orchestrateur). Ils restent à passer.
- 2026-12-27 — **clôture** : gate complet et E2E complet verts, communs à la réunion des loyers : `gate-ci.sh` 10 364 passés, 0 échec, 43 ignorés sur `c9837f7df` ; E2E 926 passés, 28 ignorés, 7 échecs, tous de la KF-029, sur `7e04451b4` (la fiche de la 80-5b seule les sépare).

## Dev Agent Record

### Agent Model Used

Opus 5.6 (Claude Code), sous-agent de développement.

### Debug Log References

Base `kesh_80_4c`. Journaux dans le dossier temporaire de l'agent ; captures et page `avant-apres.html` dans
`kesh-gate-logs/s80-4c/`.

### Completion Notes List

- **T0** : contrat de la 80-4a relu dans `routes/buildings.rs` ; codes, statuts, champs de `details` et textes « supprimer »
  conformes à la fiche. Lot A de la 80-6 présent : le groupe « Loyers et baux » existe, l'entrée « Immeubles » s'y ajoute.
- **Tests d'abord, avec une réserve** : le commit des tests précède celui des écrans, mais leur rouge n'a **pas** été observé
  avant l'implémentation (les deux places de la station étaient prises). La preuve qu'ils rougissent vient des mutations.
- **Mutations M1 à M11** : onze appliquées une à une par script, onze rouges, chacune dans le fichier que la fiche nomme ;
  sources restaurées.
- **Défauts trouvés par les contrôles, corrigés** : *Modifier* l'immeuble n'avait pas la garde « panneau ouvert » dans sa
  fonction, seulement sur le bouton ; à l'ouverture du panneau, l'en-tête collant de l'application en cachait le titre et la
  phrase des boutons éteints (vu sur les captures) : `PagePanel` gagne `scroll-margin-top`, ce qui profite aussi aux
  contacts et aux articles ; la bulle de *Supprimer* touchait le bord de l'écran.
- **Réponse perdue** : le motif de `unknown-outcome.ts` est repris ; dans une fenêtre ou un panneau, l'avis le dit et la saisie
  reste ; hors formulaire, la fiche est relue. Après une suppression, la relecture dit si l'élément existe encore.
- **Manuel** : R2090 à R2099, sans collision ; les règles de la 80-4a sont gardées, non recopiées.
- **Écarts à la charte laissés** (déjà déclarés en Dev Notes) : TE3, TA5, TA9, TA3, TA10, BO7 et CO5, NA7.
- **Écart FO4, laissé** (revue, L1) : l'avis d'un formulaire est au bas, près du bouton qui l'a provoqué, comme au formulaire
  des articles ; la charte le veut en tête.
- **Angle mort assumé, téléphone** (revue P2, N4) : sur un écran très étroit, les trois boutons de la fiche serrent le titre, qui
  peut se couper dans un mot ordinaire. `flex-wrap` sur `PageHeader` ferait passer les boutons sous le titre dès qu'un titre
  ou une description est long, sur ordinateur aussi, et contredirait le test de la 98-3 : non retenu.
- **Constat, non traité** : sur la fiche d'un immeuble, le menu ne déplie pas « Loyers et baux » : `findGroupKeyForPath`
  compare le chemin exact. Il en va de même de toute fiche de Kesh (`/leases/<id>`, `/invoices/<id>`).
- **Non passés par cette story** : gate complet, E2E complet (à l'orchestrateur).

### File List

- `crates/kesh-i18n/locales/de-CH/messages.ftl` (M)
- `crates/kesh-i18n/locales/en-CH/messages.ftl` (M)
- `crates/kesh-i18n/locales/fr-CH/messages.ftl` (M)
- `crates/kesh-i18n/locales/it-CH/messages.ftl` (M)
- `docs/manual/fr/chapitres/utilisateur/annexes.tex` (M)
- `docs/manual/fr/chapitres/utilisateur/conseils-d-utilisation-au-quotidien.tex` (M)
- `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex` (M)
- `frontend/src/lib/components/ui/notice-inventory.test.ts` (M)
- `frontend/src/lib/components/ui/page-header/page-header.svelte` (M)
- `frontend/src/lib/components/ui/page-panel/page-panel.svelte` (M)
- `frontend/src/lib/features/buildings/BuildingFormDialog.svelte` (A)
- `frontend/src/lib/features/buildings/DeleteDialog.svelte` (A)
- `frontend/src/lib/features/buildings/FormAlert.svelte` (A)
- `frontend/src/lib/features/buildings/UnitForm.svelte` (A)
- `frontend/src/lib/features/buildings/building-form.svelte.ts` (A)
- `frontend/src/lib/features/buildings/building-helpers.test.ts` (A)
- `frontend/src/lib/features/buildings/building-helpers.ts` (A)
- `frontend/src/lib/features/buildings/buildings.api.ts` (A)
- `frontend/src/lib/features/buildings/buildings.types.ts` (A)
- `frontend/src/lib/shared/i18n-keys.test.ts` (M)
- `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts` (M)
- `frontend/src/lib/shared/i18n-replis-objets.test.ts` (M)
- `frontend/src/routes/(app)/+layout.svelte` (M)
- `frontend/src/routes/(app)/layout-menu-loyers.test.ts` (M)
- `frontend/src/routes/(app)/leases/buildings/+page.svelte` (A)
- `frontend/src/routes/(app)/leases/buildings/[id]/+page.svelte` (A)
- `frontend/src/routes/(app)/leases/buildings/building-detail-page.test.ts` (A)
- `frontend/src/routes/(app)/leases/buildings/buildings-list-page.test.ts` (A)
- `frontend/src/routes/(app)/leases/buildings/page-state.test-helper.svelte.ts` (A)
- `frontend/tests/e2e/buildings.spec.ts` (A)
- `frontend/tests/e2e/helpers/menu.ts` (M)
- `frontend/tests/e2e/sidebar-navigation.spec.ts` (M)
- `_bmad-output/implementation-artifacts/80-4c-immeubles-objets-bail-ecrans.md`, `sprint-status.yaml` (M)
