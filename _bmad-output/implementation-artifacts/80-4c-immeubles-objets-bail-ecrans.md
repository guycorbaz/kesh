# Story 80-4c : immeubles et objets, écrans

Status: draft (fiche rédigée, puis coupée ; validation à ouvrir)

*Rédigée le 2026-12-26 par `bmad-create-story`, sans interaction, sur `story/80-4-fiches` à `c35718736`, puis **coupée le
même jour** sur décision du Project Lead : la fiche et la liste de bail sont à la **80-4c-bis**. Sources : le fichier d'epic
(§ 80-4c), le modèle (`modele-baux-charges.md`, § 2 et § 4.1), le contrat de la fiche 80-4a, la charte d'interface, les
fiches 80-1b et 80-1d, le code du frontend relu à cette tête. Le serveur de la 80-4a n'est pas encore livré : ses noms sont
repris de sa fiche et se recontrôlent au T0. La clé de la story garde son nom d'avant la coupe.*

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (elle reste ouverte après l'epic).
Commits : `refs #223`, aucun mot-clé de fermeture. Release visée : **v0.30.0** (numéro provisoire jusqu'au tag). Branche :
`story/80-4c-immeubles-objets-bail-ecrans`, partie de `epic/80-baux-loyers` après la 80-4a. **Aucune migration, aucun
code serveur.** Dépend de : 80-4a seule. Bloque : 80-4c-bis. Elle peut se mener en même temps que la 80-4b, qui n'a pas
d'écran.

## Ce qui est déjà décidé

Les numéros « D » sont ceux d'avant la coupe ; D3, D4, D6 et D7 sont à la 80-4c-bis.

- **D1 — Trois notions à l'écran** : l'immeuble et l'objet (ici), le bail (80-4c-bis). Chacune tient en une phrase, celle
  du modèle (§ 2).
- **D2 — Les places de parc se décrivent dans l'objet** ; deux objets feront deux baux.
- **D5 — Une aide au petit bailleur**, guidée et simple : une phrase par choix ; plus de trois données se saisissent dans
  un panneau de page ; un rôle ne voit pas ce qu'il ne peut pas faire ; 50 lignes par page ; un seul thème, clair.

## Story

En tant que petit bailleur,
je veux inscrire mes immeubles et leurs objets,
afin que Kesh sache ce que je loue, prête ou occupe, avant d'y rattacher mes baux.

## État des lieux (relu au code le 2026-12-26, `c35718736`)

- **Liste des baux** — `frontend/src/routes/(app)/leases/+page.svelte` : cette story n'y ajoute qu'un bouton. Le reste du
  domaine des baux est décrit à la 80-4c-bis.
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
`frontend/src/lib/features/leases` (un seul bouton, dans l'en-tête de la liste des baux), `kesh-i18n`. Sous la borne de
cinq.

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
6. **AC-6 — Actions d'un objet** : *Modifier* (icône), *Archiver* ou *Réactiver*, *Effacer* (confirmation). Un refus du
   serveur à l'effacement s'affiche **dans la fenêtre**, avec son message. Les liens vers les baux de l'objet, et celui du
   refus d'un objet loué, viennent à la 80-4c-bis (AC-8).
7. **AC-7 — Immeuble archivé** : ni « Nouvel objet », ni modification, ni réactivation d'objet ; une phrase dit de
   réactiver d'abord l'immeuble. Ses objets gardent leur propre état.
8. **AC-8 — Refus à leur place** : `BUILDING_FIELD_INVALID`, `BUILDING_UNIT_FIELD_INVALID` (`details.field`),
   `BUILDING_NAME_TAKEN` et `BUILDING_UNIT_LABEL_TAKEN` s'affichent **sous leur champ**, avec le message du serveur ;
   `OPTIMISTIC_LOCK_CONFLICT` propose *Recharger* sans perdre la saisie avant le clic ; `BUILDING_ARCHIVED`,
   `BUILDING_UNIT_ARCHIVED`, `BUILDING_NOT_ARCHIVED`, `BUILDING_UNIT_NOT_ARCHIVED` relisent la fiche et le disent. Une
   surface ou un volume illisible est refusé sous le champ, à l'envoi, sans appel. La grammaire d'un nombre saisi est
   celle du dépôt (`classifyPriceInput`, déjà employée par les baux), non une copie.
9. **AC-9 — Rôles** : Consultation voit les deux écrans, sans aucun bouton d'écriture.

### Textes, manuel

10. **AC-10 — Textes** : quatre locales, aucune chaîne en dur, aucune clé orpheline.
11. **AC-11 — Manuel** : tâche T5. Chaque règle visible y figure une fois, et aucune phrase fausse ne reste.
12. **AC-12 — Charte et accessibilité** : `axe` sans violation sur les deux écrans, la fenêtre et le panneau ouverts ;
    chaque champ a son libellé et son erreur reliée ; tout se fait au clavier.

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
| `buildings-unit-delete-title` | Effacer l’objet « { $label } » ? | Objekt «{ $label }» löschen? | Eliminare l’oggetto «{ $label }»? | Delete the property "{ $label }"? |
| `buildings-unit-saved` | Objet « { $label } » enregistré. | Objekt «{ $label }» gespeichert. | Oggetto «{ $label }» salvato. | Property "{ $label }" saved. |
| `buildings-unit-deleted` | Objet « { $label } » effacé. | Objekt «{ $label }» gelöscht. | Oggetto «{ $label }» eliminato. | Property "{ $label }" deleted. |

*Annuler*, *Enregistrer*, *Enregistrement…*, *Actions*, *Modifier* et « (facultatif) » viennent de `common-*`.

Clé du domaine des baux :

| Clé | fr-CH | de-CH | it-CH | en-CH |
|---|---|---|---|---|
| `leases-buildings-link` | Immeubles et objets | Liegenschaften und Objekte | Immobili e oggetti | Buildings and properties |

## Tests et mutations

Tests rouges d'abord. Sélecteurs par `data-testid` ou `id`, jamais par un libellé traduit.

**Unitaires (Vitest)** :

- `features/buildings/building-helpers.test.ts` : `pageDe` (0, 50, 51 lignes, `offset` au-delà), place de chaque refus,
  lecture d'une surface (« 82,5 », « 82.5 », « 0 », « -1 », « abc », trois décimales), corps envoyé (facultatifs vides →
  `null`).
- `routes/(app)/leases/buildings/buildings-list-page.test.ts` et `building-detail-page.test.ts` : vide, erreur, réessayer ;
  Consultation sans bouton d'écriture ; *Effacer* désactivé avec des objets ; immeuble archivé sans « Nouvel objet » ;
  refus d'effacement affiché dans la fenêtre ; un seul panneau à la fois.

**E2E neufs** — `frontend/tests/e2e/buildings.spec.ts` : créer un immeuble et deux objets ; nom déjà pris sous son champ ;
effacer un objet libre ; archiver un immeuble puis le réactiver ; Consultation en lecture ; Échap ferme le panneau ; `axe`
sur la liste, la fiche, la fenêtre et le panneau. `leases.spec.ts` n'est pas touché : la 80-4b le suspend, la 80-4c-bis le
rétablit.

**Mutations** (appliquer, constater le rouge, restaurer, **toucher le fichier**) :

| | Mutation | Test qui rougit |
|---|---|---|
| M1 | garde de rôle retirée de la fiche d'un immeuble | `building-detail-page.test.ts` |
| M2 | *Effacer* actif avec des objets | `building-detail-page.test.ts` |
| M3 | `offset` ignoré par `pageDe` | `building-helpers.test.ts` |
| M4 | place de `BUILDING_NAME_TAKEN` rendue générale | `building-helpers.test.ts` ; E2E du nom déjà pris |
| M5 | « Nouvel objet » montré dans un immeuble archivé | `building-detail-page.test.ts` |

## Recette visuelle

Captures sur une base de démonstration, données inventées, hors du dépôt (`kesh-gate-logs/`), thème clair ; jointes au
Dev Agent Record et au prompt de la revue. États à capturer :

1. liste des immeubles : vide ; peuplée, avec un archivé ; en erreur ; vue par Consultation ;
2. fenêtre « Nouvel immeuble » : vide ; nom déjà pris ;
3. fiche d'un immeuble : sans objet ; avec objets, dont un archivé ; immeuble archivé ; *Effacer* désactivé, bulle ouverte ;
4. panneau de l'objet : création ; modification ; surface refusée ;
5. effacement d'un objet : confirmation ; refus du serveur ;
6. en-tête de la liste des baux, avec le bouton ;
7. une largeur de 1280 px pour les tableaux.

## Tâches

- [ ] **T0 — Départ** : relire la 80-4a **livrée** (noms, statuts, messages) ; réponse à Q1.
- [ ] **T1 — Tests rouges** unitaires ; commit.
- [ ] **T2 — Domaine `buildings`** : types, API, fonctions pures ; liste, fenêtre, fiche, panneau, bouton de la liste des
  baux (AC-1 à AC-9) ; commit à chaque écran.
- [ ] **T3 — Textes** : quatre locales, gardes d'inventaire (AC-10) ; commit.
- [ ] **T4 — E2E** : `buildings.spec.ts` ; commit.
- [ ] **T5 — Manuel** (`.tex` seulement ; marqueurs à la suite du plus grand, recompté). La sous-section courte de la 80-4a
  dans `factures-recurrentes.tex` devient « Inscrire ses immeubles et ses objets », avec ses étapes d'écran ; le reste du
  chapitre se réécrit à la 80-4c-bis. **Une règle, une fois** ; les règles que la 80-4a a écrites se **reprennent**, elles
  ne se recopient pas. Règles visibles à y trouver :
  - la phrase de l'immeuble et celle de l'objet ; inscrire aussi les locaux vides ou prêtés ; places de parc décrites dans
    l'objet ; l'usage ne change aucun calcul ; nom et libellé uniques, archivés compris, sans distinguer majuscules ni
    accents ; bornes des champs ; l'immeuble d'un objet ne se change pas ; un immeuble qui a des objets ne s'efface pas ;
    effacer est définitif ; archiver un immeuble ne touche pas ses objets ; ce qu'on ne peut plus faire dans un immeuble
    archivé ; où trouver l'écran ;
  - droits : Comptable et Administrateur écrivent, effacement compris ; Consultation lit.

  À reprendre aussi : `annexes.tex` (glossaire : immeuble, objet). Pas de mention « depuis la version » dans le corps.
- [ ] **T6 — Recette visuelle** et mutations M1 à M5 ; commit.
- [ ] **T7 — Gates** : contrôles du frontend, garde Rust `textes_coherents`, gate complet, E2E complet au dernier commit
  de code ; Dev Agent Record ; push de la branche `story/…`.

## Dev Notes

- **Variante simple retenue** : pas d'assistant à étapes. L'epic parle d'un « parcours guidé » ; la charte (TE9) réserve
  l'assistant aux gestes rares, et aucun composant n'existe. Le guidage tient à la phrase de chaque notion, à
  l'enchaînement immeuble → objet → bail, et aux écrans vides qui disent quoi faire.
- **Écarts à la charte, à déclarer « laissés »** : en-tête de fiche écrit à la main (TE3, déjà E-1, #2236) ; actions de
  ligne sans `RowActions` (TA9). Une issue par écart qui n'en a pas, ouverte par l'orchestrateur après recherche. Les
  écarts de la 80-1d (#2236 à #2247) ne s'aggravent pas.
- **Adresses** : `/leases/buildings` et `/leases/buildings/<id>` sont des segments fixes, que SvelteKit préfère à
  `/leases/[id]` ; un test de page le prouve. Si l'epic du menu leur donne un autre domaine, l'adresse change sans
  redirection (règle du 2026-12-10).
- **Code partagé** : les clés restent dans leur domaine (`lint-i18n-ownership`) : d'où deux clés de même texte pour
  « Immeubles et objets ». Le domaine des baux importera la lecture des objets (80-4c-bis).
- **Angle mort assumé** : un parc de plusieurs milliers d'objets chargerait une longue liste.
- **Périmètre exclu** : fiche et liste de bail, liens de l'objet vers ses baux, `leases.spec.ts` (80-4c-bis) ; lot, PDF,
  brouillon (80-5b) ; décompte de charges ; données de démonstration (80-4b, Q1) ; import d'immeubles.
- **Recoupements** : `sitesTotal`, catalogues et inventaires avec tout epic qui touche l'écran ; menu avec l'epic du menu ;
  `factures-recurrentes.tex` avec la 80-4b, menée en parallèle : le second arrivé garde les deux textes.

### Écarts entre l'epic, les contrats et le code

1. L'epic veut un « parcours guidé » ; aucun composant d'étapes n'existe (voir plus haut).
2. L'API rend les immeubles et les objets sans pagination ; la règle des 50 lignes se tient à l'écran (AC-2, AC-4).

## Questions au Project Lead

- **Q1 — Où s'ouvrent les immeubles ?** *Recommandation* : un bouton « Immeubles et objets » dans l'en-tête des factures
  récurrentes, sans entrée de menu ; on y va rarement, et le groupe « Quotidien » dépasse déjà sept entrées. *Variante* :
  une entrée de menu. *Due avant le T2.* **Ouverte** : le Project Lead envisage un menu « Loyers et baux », avec des
  sous-menus au besoin, qui se cacherait si la fonction est désactivée ; rien n'est tranché.
- **Q2 — Faut-il couper la story ?** **Tranchée le 2026-12-26** : oui. 80-4c (cette fiche) et 80-4c-bis ; l'epic passe à
  douze stories.

## Notes de version

- **Immeubles et objets** : un écran pour inscrire ses immeubles et ce qu'on y loue, prête ou occupe.

## Change Log

- 2026-12-26 — Fiche rédigée. Trois modules, 20 critères, 10 tâches (T0 à T9), 10 mutations, 2 questions ouvertes.

- 2026-12-26 — **Coupe décidée par le Project Lead** (Q2 tranchée), avant toute validation. Anciens numéros → nouveaux :
  AC-1 à AC-9 gardent le leur (AC-6 perd ses liens vers les baux, AC-9 la mention de « Voir les baux ») ; AC-10 à AC-17 →
  80-4c-bis, AC-1 à AC-7 et AC-9 ; les liens de l'AC-6 → 80-4c-bis, AC-8 ; AC-18 à AC-20 partagés → AC-10 à AC-12 ici et là.
  Mutations : M7 → M1, M8 → M2 ; M1 à M6, M9 et M10 → 80-4c-bis. Tâches : T2 reste ; T5 → T3, T6 → T4, T7 → T5, T8 → T6,
  T9 → T7 ; T3 et T4 → 80-4c-bis. **Ajoutées à la coupe** : les mutations M3 à M5, dont les tests existaient déjà. La story
  ne dépend plus que de la 80-4a. Après la coupe : trois modules, 12 critères, 8 tâches (T0 à T7), 5 mutations,
  1 question ouverte (Q1).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
