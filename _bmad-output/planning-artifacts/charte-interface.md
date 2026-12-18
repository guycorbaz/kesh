# Charte de l'interface de Kesh

*Rédigée le 2026-12-10 (Opus 5.5) à la demande de Guy (« Nous rajoutons continuellement de nouvelles fonctionnalités, pages et menus, sans vraie stratégie graphique »). Planification seulement : aucun code. Inventaire des écarts écran par écran : `charte-interface-ecarts.md`.*

## Ce que ce document est

La règle unique de l'interface : ce qu'un écran neuf doit être, et ce vers quoi un écran existant doit aller. Chaque règle tient en une phrase, donne son **motif**, et nomme le **composant commun** qui la porte, pour qu'on l'applique en employant un composant plutôt qu'en relisant la charte.

**État d'un composant** : *existe* (dans `main`, v0.26.0) ; *Epic 100* (branche `epic/100-socle-interface-suite`, en cours) ; *Epic 91* (branche `epic/91-nettoyage-menu-parametres`, après la TVA) ; *à créer*.

**Sources, qui s'imposent à la charte et qu'elle ne redécide pas** :

- les décisions de Guy du **2026-12-05** sur l'audit de l'interface (C1, D1 à D4, S1, I2, C11, C12 ; fichier `epic-98-socle-interface.md`, § *Décisions de Guy*), et la cible du menu approuvée avec C2 (`kesh-gate-logs/ux-audit/analyses/architecture.md`, § 3.3 et § 3.5 ; A1 à A6) ;
- les règles que Guy a fixées pour cette charte, le **2026-12-10** : un formulaire de **quatre champs ou plus** s'ouvre dans un **panneau de page**, **trois ou moins** dans une **fenêtre** ; une **fiche à historique** (bail, contact, facture, article) a sa **page entière** avec son adresse ; une **fenêtre de création rapide** reste permise depuis un autre geste, champs indispensables seulement ; « Annuler » puis l'action, à droite ; les erreurs restent affichées jusqu'à ce qu'on les ferme ; installation mono-société ; pas de thème sombre ;
- les décisions de l'Epic 55 sur les Rapports (D1 à D3, D15 à D17 : état dans l'adresse, chargement sans *Générer*, style des liens) ;
- `ux-design-specification.md`, § *Visual Design Foundation* (police Inter, échelle des titres, deux densités Guidé et Expert, largeur minimale de 1280 px), là où D1 ne l'a pas corrigée.

**La règle du 2026-12-10 remplace la D2 du 2026-12-05** (« moins de six champs : un dialogue ; au-delà : une page ») pour le seuil et pour la forme : voir la décision Q1.

**Portée** : tout écran neuf ; tout écran qu'une story touche, en entier (§ *Application*). Bureau seulement (C12) ; aucune règle de téléphone.

---

## 1. Principes

| N° | Principe | Motif |
|---|---|---|
| P1 | **Un geste, un composant.** Un écran assemble des composants communs ; il n'écrit à la main ni bouton, ni tableau, ni champ, ni pastille, ni bandeau, ni titre. | D1, règle 1 : c'est la seule manière que deux écrans se ressemblent sans qu'on y pense. |
| P2 | **Chaque composant est montré sur `/design-system`** et gardé par un **inventaire clos** des sites qui ne l'emploient pas encore (modèle : `gabarit-inventory.test.ts`, `pastilles-inventory.test.ts`) ; la liste ne fait que raccourcir. | Une règle sans garde se perd à l'écran suivant. |
| P3 | **Le même mot, la même couleur, la même place** désignent partout la même chose. | L'utilisateur apprend une fois. |
| P4 | **Calme d'abord** : fond blanc, filets gris fins, une seule couleur d'action, la couleur réservée au sens. | « Agréable à regarder » (Guy, I2 et Q2 du 2026-12-08). |

---

## 2. Types d'écrans

Tout écran est de l'un des sept types ci-dessous. Un écran qui n'entre dans aucun se signale en revue.

| N° | Règle | Motif | Composant |
|---|---|---|---|
| TE1 | **Liste** : un titre, la barre de filtres, un tableau, la pagination ; une ligne s'ouvre sur sa fiche. C'est la page d'entrée de chaque domaine du menu. | Le chemin « trouver puis ouvrir » est le même partout. | `PageHeader`, `FilterBar` (à créer), `DataTable` (Epic 100, sur `ui/table`), `Pagination` (existe) |
| TE2 | **Fiche** : toute chose qui a un historique (contact, facture, facture fournisseur, avoir, article, bail, écriture, lot de paiement, relevé importé) a sa **page entière à son adresse** (`/x/[id]`), qu'on peut partager et rouvrir. | Décision de Guy du 2026-12-10 ; une fenêtre ne se met pas en signet et cache l'historique. | `DetailHeader` (à créer) |
| TE3 | **En-tête de fiche** : un lien de retour vers la liste, le nom de la chose et de son tiers, sa pastille d'état, **une** action principale selon l'état ; les autres gestes dans un menu « Plus ». | D4 du 2026-12-05 (aujourd'hui dix boutons de même poids sur la fiche facture). | `DetailHeader` (à créer), `StatusBadge` (existe), `DropdownMenu` (existe) |
| TE4 | **Fiche à onglets** : quand une fiche a plusieurs volets (Facture · Règlements · Rappels · Pièces), chacun est un onglet dont l'adresse porte le nom, **en segment** (`/sales/invoices/<id>/payments`, NA9). | Retour et lien partagé ramènent au bon volet (cible I-01, I-02, I-12 de l'audit). | `NavTabs` (Epic 91) |
| TE5 | **Panneau de page** : un formulaire de **quatre champs ou plus** s'ouvre dans la page, sous l'en-tête, la liste restant visible dessous ; un seul panneau ouvert à la fois ; il se ferme par « Annuler », par **Échap** (sans enregistrer, comme « Annuler », décision de Guy du 2026-12-11) ou après l'enregistrement. | Décision de Guy du 2026-12-10 : la saisie garde son contexte et sa largeur, sans masquer l'écran. | `PagePanel` (à créer, voir Q2 : dans le flux, sous l'en-tête, largeur bornée à 48 rem, jamais un tiroir) |
| TE6 | **Fenêtre** : un formulaire de **trois champs ou moins**, une confirmation, ou une **création rapide** depuis un autre geste (créer un contact depuis une facture). | Décision de Guy du 2026-12-10 : une petite saisie ne mérite pas de quitter l'écran. | `Dialog` (existe), `FormDialog` (à créer), `ConfirmDialog` (à créer) |
| TE7 | **Création rapide** : seulement les champs sans lesquels la chose ne peut exister ; après la création, un lien « Compléter la fiche » ; elle ne remplace jamais la création complète. | Décision de Guy du 2026-12-10. | `FormDialog` (à créer) |
| TE8 | **Page de saisie d'un document à lignes** (facture, facture fournisseur, écriture) : une page à part, `/x/new` et `/x/[id]/edit`, qui revient sur la fiche à l'enregistrement. | Les lignes demandent toute la largeur ; c'est l'usage actuel, gardé (Q3 : exception au panneau, décidée). | `PageHeader`, `FormField` (Epic 100), `FormFooter` (à créer) |
| TE9 | **Assistant** : une suite d'étapes numérotées (« Étape 2 sur 4 — … »), « Précédent » à gauche, « Suivant » ou l'action finale à droite ; on ne perd rien en revenant en arrière ; une étape inachevée se reprend. | Installation, import, clôture d'exercice (E-40) : des gestes rares, qu'on ne sait pas faire de mémoire. | `Stepper` (à créer ; l'installation et l'import en ont chacun un fait main) |
| TE10 | **Réglages** : des onglets à adresse, en segment (`/settings/organization`…, NA9), chaque onglet en sections titrées, un « Enregistrer » par section ; un rôle qui peut lire sans modifier voit les valeurs en lecture seule, avec une phrase qui dit qui peut les changer. | Cible C2 (Paramètres en onglets) et A3 (lecture par tous, écriture par l'Administrateur). | `NavTabs` (Epic 91), `Section` (à créer) |
| TE11 | **Rapport** : sélecteur de période en tête, le rapport se charge seul, les exports à droite de l'en-tête ; l'état est dans l'adresse. | Epic 55, D1, D15, D16. | `ReportSelector` (existe), `PageHeader` |

---

## 3. En-tête de page

| N° | Règle | Motif | Composant |
|---|---|---|---|
| EP1 | Chaque écran commence par `PageHeader` : **un** `<h1>` (24 px, demi-gras), une phrase d'aide facultative dessous, les actions de page à droite. | D1, règle 6 ; 61 `<h1>` faits main de trois tailles relevés à l'audit. | `PageHeader` (existe) |
| EP2 | **Une seule action principale** à droite (bouton plein) ; pour créer : « + Nouvelle facture », « + Nouveau contact ». Les actions secondaires de page (Exporter, Importer) en boutons contour, à gauche de la principale. | D1, règle 6 ; l'œil trouve toujours le même bouton au même endroit. | `PageHeader`, `Button` (existe) |
| EP3 | Le titre de la page et le titre de l'onglet du navigateur sont le **même mot** que l'entrée du menu. | On reconnaît l'écran qu'on a demandé (garde `titres-d-onglet.test.ts`). | `PageHeader` |
| EP4 | Ni fil d'Ariane ni bouton retour dans l'en-tête d'une liste ; le retour d'une fiche vers sa liste est dans l'en-tête de fiche (TE3). | Le menu marque déjà où l'on est (NA3). | `DetailHeader` (à créer) |
| EP5 | Les bandeaux propres à la page (avertissement, état) viennent **sous** l'en-tête, **au-dessus** des filtres. | Une alerte se lit avant d'agir. | `Notice` (à créer) |

---

## 4. Boutons

| N° | Règle | Motif | Composant |
|---|---|---|---|
| BO1 | **Pied d'un formulaire, d'un panneau ou d'une fenêtre : « Annuler » (contour) puis l'action (plein), alignés à droite.** | Décision de Guy (D2 du 2026-12-05, reprise le 2026-12-10). | `FormFooter` (à créer), `Dialog.Footer` (existe) |
| BO2 | **Un seul bouton plein par zone** (en-tête, pied, panneau) ; les autres en contour ou discrets. | Le bouton plein dit « voici ce qu'on attend de vous ». | `Button` (existe) |
| BO3 | Un libellé de bouton est un **verbe à l'infinitif**, suivi de l'objet quand le verbe seul est ambigu : « Créer la facture », « Enregistrer », « Valider la facture », « Supprimer le contact ». | On sait ce que fait le bouton avant de cliquer. | — |
| BO4 | **Rouge plein seulement pour l'irréversible** (supprimer), toujours derrière une confirmation ; archiver, désactiver, clore, annuler un lot : contour neutre. | D1, règle 2 (« deux niveaux de rouge ») ; #648. | `Button variant="destructive"` (existe), garde `boutons-rouges-inventory.test.ts` |
| BO5 | **Icône à bulle d'aide** pour voir et modifier dans une ligne ; **bouton texte** pour tout geste rare, irréversible ou réservé à un rôle (clôturer, rouvrir, réinitialiser un mot de passe, annuler un lot). | D3 du 2026-12-05. | `IconLink` (Epic 100), `RowActions` (à créer) |
| BO6 | Pendant l'envoi, le bouton d'action est **désactivé** et dit ce qui se passe (« Enregistrement… ») ; un second clic ne renvoie rien. | Aucun double envoi, surtout pour un paiement (P1 « double virement »). | `FormFooter` (à créer) |
| BO7 | Un bouton qu'un **rôle ne peut pas utiliser ne lui est pas montré** ; un bouton désactivé pour une autre raison dit pourquoi (bulle d'aide). **L'adresse d'une page de saisie qu'un rôle ne peut pas utiliser le renvoie à la liste de l'objet, sans message.** | Un bouton gris sans raison fait chercher ce qui manque. | `Button` + `Tooltip` (existent) |

---

## 5. Formulaires

| N° | Règle | Motif | Composant |
|---|---|---|---|
| FO1 | Chaque champ passe par `FormField` : **libellé au-dessus**, aide dessous, **erreur sous le champ fautif**, tous reliés au champ pour le lecteur d'écran. | D1, règle 7 ; C1b de l'audit (« l'erreur ne dit pas quel champ corriger »). | `FormField` (Epic 100, 98-5) |
| FO2 | **Les champs facultatifs sont marqués « (facultatif) »** ; un champ sans mention est obligatoire. | La plupart des champs de Kesh sont obligatoires ; marquer l'exception allège l'écran (Q7 : décidé). | `FormField` |
| FO3 | **On valide à l'envoi, puis à la sortie d'un champ déjà signalé** ; jamais à chaque frappe. Le focus va au premier champ fautif. | Ne pas gronder avant que l'utilisateur ait fini. | `FormField`, `FormFooter` |
| FO4 | **Une erreur du serveur qui vise un champ s'affiche sous ce champ** ; une erreur qui vise tout le formulaire s'affiche en `Notice` d'erreur en tête du formulaire, et y reste jusqu'à correction ou fermeture. | Décision de Guy : les erreurs restent ; « Erreur serveur (422) » n'aide personne (#950). | `FormField`, `Notice` (à créer) |
| FO5 | Un message d'erreur **dit quoi faire** : « Saisissez une date au format 04.12.2026 », non « Date invalide ». | Langage clair (C11). | catalogues i18n |
| FO6 | **Dates** : saisie et affichage au format suisse `04.12.2026` ; jamais le champ de date natif du navigateur. | D1, règle 7 ; le champ natif suit la langue du navigateur (« dd/mm/yyyy »). | `DateInput` (Epic 100, 98-6) |
| FO7 | **Montants** : saisis à droite, séparateur `’` accepté, deux décimales posées à la sortie du champ. | Lecture des colonnes de chiffres ; même forme en saisie et en lecture. | `AmountInput` (à créer, sur `number-input.ts`) |
| FO8 | **Listes de choix** : un seul composant, de même hauteur et de même bord que les champs texte ; recherche dans la liste au-delà de quinze choix. | D1 (« une seule apparence ») ; 101 `<select>` natifs de trois rendus. | `SelectField` (à créer, Epic 100 98-5 pour la forme) ; `AccountAutocomplete`, `ContactPicker` (existent) |
| FO9 | Un formulaire de plus de huit champs se range en **groupes titrés** (`<fieldset>` et sa légende). | On parcourt un formulaire par blocs. | `Section` (à créer) |
| FO10 | À l'ouverture d'un panneau ou d'une fenêtre, **le focus va au premier champ** ; à la fermeture, il revient au bouton qui l'a ouvert. | Clavier sans détour. | `PagePanel`, `Dialog` (bits-ui le fait) |
| FO11 | **Quitter un formulaire modifié demande confirmation**, partout de la même manière. | Aucune saisie perdue sans le vouloir. | `UnsavedChangesDialog` (existe) |
| FO12 | **Ctrl+S enregistre le formulaire ouvert** ; **Ctrl+N est retiré** jusqu'à un vrai « Nouveau » selon l'écran (Q9). | Le raccourci est aujourd'hui intercepté sans effet (§ *écarts*, cadre). | `FormFooter` (à créer) |

---

## 6. Tableaux

| N° | Règle | Motif | Composant |
|---|---|---|---|
| TA1 | Tout tableau passe par le composant commun ; sa **hauteur de ligne suit le mode** (Guidé 48 px, Expert 36 px). | D1, règles 1 et 8 ; 55 tableaux faits main sur 58. | `DataTable` / `ui/table` (Epic 100, 98-4), garde `tableaux-inventory.test.ts` (Epic 100) |
| TA2 | **Texte à gauche, montants à droite** (`Amount`), dates `04.12.2026`, états en pastille ; `font-mono` seulement pour les codes (IBAN, référence QR, clé). | D1, règle 5 ; 208 `font-mono` relevés. | `Amount`, `StatusBadge` (existent) |
| TA3 | En-têtes `scope="col"` ; **une colonne triable se trie au clavier** et dit son sens (`aria-sort`) ; le tri par défaut est dit (le plus récent d'abord). | #1975 ; accessibilité. | `TableSortHead` (Epic 100) |
| TA4 | **Pagination commune**, **cinquante lignes par page partout**, sans réglage de l'utilisateur, y compris les baux (Q8) ; compteur « 1–50 sur 120 », masqué s'il n'y a qu'une page. | D1, règle 8 ; #1525. | `Pagination` (existe) |
| TA5 | **Liste vide** : un message qui dit pourquoi (rien d'enregistré, ou rien pour ces filtres) ; quand rien n'est encore enregistré et que le rôle peut créer, l'action de création (Q6 : bouton seulement quand rien n'est enregistré et que le rôle peut créer, même libellé que l'en-tête). | `ux-design-specification.md`, § *États vides*. | `EmptyState` (existe ; action à ajouter) |
| TA6 | **Chargement** : « Chargement… » à la place du tableau la première fois ; ensuite, l'ancien contenu reste, grisé (`aria-busy`). | Epic 55, D16 : l'écran ne saute pas. | `DataTable` |
| TA7 | **Erreur de chargement** : un bandeau d'erreur à la place du tableau, avec « Réessayer » ; jamais un tableau vide qui ferait croire à l'absence de données. | Un vide trompeur est pire qu'une erreur. | `Notice` (à créer), `DataTable` |
| TA8 | **Une ligne s'ouvre par un lien** (l'identifiant, en première colonne) ; le survol de la ligne l'indique ; jamais un `<tr onclick>` seul. | #1976 : sinon la ligne ne s'ouvre pas au clavier. | `DataTable`, `EntityLink` (à créer, sur `LINK_CLASS`) |
| TA9 | **Actions de ligne** dans la dernière colonne, à place fixe, en icônes à bulle d'aide (BO5). | D3 ; colonnes alignées d'une ligne à l'autre. | `RowActions` (à créer), `IconLink` (Epic 100) |
| TA10 | **Filtres au-dessus du tableau**, sous l'en-tête, dans une barre ; un bouton « Effacer les filtres » dès qu'un filtre est posé ; filtres, tri et page dans l'adresse (Q5 : décidé, pour chaque liste touchée). | Retour et lien partagé gardent la vue (comme les Rapports, Epic 55, D1). | `FilterBar` (à créer) |
| TA11 | **Ligne de total** en pied de tableau (`<tfoot>`), en gras, montants alignés sur leur colonne. | Le total se lit là où l'œil l'attend. | `DataTable` |
| TA12 | Les lignes **archivées ou inactives** restent lisibles (texte atténué à 4,5:1 au moins) et portent une pastille « Archivé ». | La couleur seule ne dit pas l'état. | `StatusBadge` |

---

## 7. Messages

| N° | Règle | Motif | Composant |
|---|---|---|---|
| ME1 | **Réussite** : un toast court, qui nomme la chose (« Facture 2026-014 enregistrée. »), effacé seul après 4 s. | Le geste est confirmé sans interrompre. | `notifySuccess` (existe) |
| ME2 | **Erreur d'un geste** : un toast d'erreur **qui reste jusqu'à ce qu'on le ferme**, bouton de fermeture traduit, lu « Erreur » par le lecteur d'écran. | Décision de Guy ; #1893 ; aujourd'hui 6 s puis il disparaît. | `notifyError` (Epic 100, 98-7) ; plus aucun `toast.error` direct |
| ME3 | **Erreur de saisie** : sous le champ (FO4), jamais dans un toast. | L'erreur est là où l'on corrige. | `FormField` |
| ME4 | **Bandeau** pour un état durable de la page ou de l'installation (sauvegarde en retard, compte de frais manquant, données de démonstration) : quatre tons (information, attention, erreur, réussite), une icône, une phrase, au plus une action. | D1, règle 4 ; quatre palettes de bandeau écrites à la main (V-09) et une dizaine de `*Notice`/`*Banner`. | `Notice` (à créer) |
| ME5 | **Confirmation** pour l'irréversible ou le coûteux seulement : titre en question (« Supprimer le contact Dupont SA ? »), une phrase sur la conséquence, « Annuler » puis le verbe du titre. Jamais `window.confirm`. Pas de confirmation pour un geste réversible. | Une confirmation à chaque geste n'est plus lue. | `ConfirmDialog` (à créer, sur `Dialog`) |
| ME6 | Un message ne montre **ni code technique ni statut HTTP** ; le code va dans un détail repliable, pour le support. | Langage clair ; « Erreur serveur (422) ». | `notifyError`, `Notice` |
| ME7 | **Une information à garder** (clé d'API ou secret montrés une fois, numéro de lot) ne s'affiche jamais dans un toast : dans une fenêtre qui attend « J'ai copié ». | Un toast s'efface ; un secret perdu se recrée. | `Dialog` |

---

## 8. Vocabulaire

| N° | Règle | Motif | Composant |
|---|---|---|---|
| VO1 | **Le glossaire de l'Epic 77 vaut pour l'écran** : l'écran et le manuel emploient le même mot pour la même chose. | Le manuel décrit ce qu'on voit (règle du `CLAUDE.md`). | catalogues i18n, glossaire de l'Epic 77 |
| VO2 | **Les verbes** : « + Nouveau / Nouvelle … » ouvre une création ; « Créer » l'enregistre ; « Enregistrer » enregistre une modification ; « Annuler » ferme sans enregistrer ; « Fermer » ferme une vue sans saisie ; « Supprimer » efface pour de bon ; « Archiver » retire de la vue sans effacer ; « Importer » / « Exporter » pour les fichiers ; « Télécharger » pour un PDF ou un fichier produit. | Un verbe, un sens (P3). | catalogues i18n |
| VO3 | **Ni anglais ni jargon** à l'écran : pas de « pending », « matching », « MsgId », « Close », « Choose File », ni de nom de norme sans traduction ; un terme technique indispensable a sa bulle d'aide. | C11 ; brochure et manuel parlent à des non-informaticiens. | `Tooltip`, `AccountingTooltip` (existent) |
| VO4 | **Libellés courts** (trois mots au plus pour un bouton, une colonne, une entrée de menu), une bulle d'aide au besoin. | C11, demande de Guy. | `Tooltip` |
| VO5 | **Majuscule initiale seulement** ; les petites capitales sont réservées aux titres de groupe du menu. | Lisibilité ; même casse partout. | — |
| VO6 | **Nombres et dates suisses** : `1’234.50`, `04.12.2026`, devise après le montant quand elle n'est pas le franc. | D1, règles 5 et 7. | `formatSwissAmount`, `formatSwissDate` (existent) |
| VO7 | Un écran ne nomme pas un **lieu du menu** par une adresse ou un chemin qui a changé ; il donne un lien. | Les chemins « Administration → … » vieillissent (91-1c). | `EntityLink` (à créer) |

---

## 9. Navigation et menu

| N° | Règle | Motif | Composant |
|---|---|---|---|
| NA1 | **Le menu se range par domaine de travail** : Accueil, puis Ventes, Achats, Banque, Comptabilité, Exercice et TVA, Contacts et articles, Administration ; dans chaque groupe, les opérations d'abord, les fichiers de base ensuite. | Cible C2 approuvée (`architecture.md` § 3.3) ; la fréquence dépend de l'utilisateur et coupe un travail en deux. | menu de `routes/(app)/+layout.svelte` ; `navigation/menu.ts` (à créer) |
| NA2 | **Sept entrées au plus par groupe** ; une fonction, une entrée ; une fonction qui porte sur un objet existant devient un onglet de sa fiche, non une entrée (règle de placement, `architecture.md` § 3.5). | Le menu ne grossit plus à chaque epic. | `navigation/menu.ts` |
| NA3 | **La page courante est marquée** (fond clair, liseré, `aria-current="page"`) et son groupe est ouvert, **fiches et onglets compris** (rattachement au plus long préfixe de l'adresse). | I-14 de l'audit : aucune marque, et sur `/invoices/2` un autre groupe reste ouvert. | menu (à corriger) |
| NA4 | **Un menu ne montre que ce que le rôle peut ouvrir** ; une carte, un onglet ou un bouton non plus ; le menu et la garde de la page lisent **une même table des droits**. **L'adresse d'une page de saisie qu'un rôle ne peut pas utiliser le renvoie à la liste de l'objet, sans message.** | Décision de Guy ; liens morts et pages cachées mais ouvertes (RO-01 à RO-06, #1883 à #1887). | `navigation/droits.ts` (à créer, lu par le menu et par les `+page.ts`) |
| NA5 | **Une entrée n'apparaît que si sa fonction est en service** : PayPal, Wise, Stripe seulement si un tel compte existe ; Cours de change seulement en multi-devises. | D-06 de l'audit. | `navigation/menu.ts` |
| NA6 | **Les sous-pages d'un sujet sont des onglets** à adresse propre (un segment, NA9 ; le choix de regrouper suit NA8), sous l'en-tête de page (Réconciliation › Banque · PayPal · Règles ; Paramètres › Organisation…). | Cibles I-03, I-05, I-06, I-07, I-09. | `NavTabs` (Epic 91) |
| NA7 | **Après un enregistrement** : une création ouvre la fiche créée ; une modification dans un panneau revient à la liste, ligne mise en évidence. | L'utilisateur voit le résultat de son geste. | `PagePanel`, `DataTable` |
| NA8 | **Regrouper en onglets d'une même page** les pages qui portent sur le même objet ou le même sujet et qu'on consulte ensemble (Réconciliation › Banque · PayPal · Wise · Stripe · Règles). **Ne pas regrouper** quand un onglet servirait un autre rôle que les autres, quand le groupe dépasserait **six onglets**, ou quand une page vit seule (ouverte depuis le menu, sans passer par ses voisines). La liste des groupes proposés est au fichier des écarts, § *Regroupements en onglets (NA8)*. | Décision de Guy du 2026-12-10 : moins d'entrées au menu (NA2), un sujet qui se lit d'un seul coup d'œil. | `NavTabs` (Epic 91) ; voir TE4, TE10, NA2, NA6 |
| NA9 | **Adresses simples et régulières** : `/<domaine>/<objet>` pour une liste, `/<domaine>/<objet>/<id>` pour une fiche, `/<domaine>/<objet>/<id>/<onglet>` pour un volet de fiche, `/<domaine>/<sujet>/<onglet>` pour un groupe d'onglets (l'onglet par défaut à `/<domaine>/<sujet>` ; quand chaque onglet est déjà un objet du domaine, son adresse d'objet `/<domaine>/<objet>` fait l'adresse de l'onglet), `/new` et `/<id>/edit` pour la saisie d'un document à lignes (TE8) ; **un onglet est toujours un segment, jamais un paramètre** ; `?` ne porte que filtres, tri et page (TA10). Les adresses se simplifient pour suivre la charte, **sans redirection depuis les anciennes** ; les liens des manuels se corrigent dans la même story. **L'API** peut changer quand cela simplifie l'interface, en restant sous `/api/v1/` ; chaque rupture : ⚠️ en tête des notes de version, montée de `b`, `docs/api-external.md` et description OpenAPI dans la même story, message de synchronisation au contributeur ; les ruptures se regroupent par release (`CLAUDE.md`, § *Versions de l'API*). | Décision de Guy du 2026-12-10 : pas de redirections inutiles ; une adresse se devine et se partage. | `navigation/menu.ts` (à créer), `NavTabs` ; voir TE4, TE10, NA6 |
| NA10 | **Un lien « Aller au contenu »** en tête de page, visible au focus. | A-08 ; clavier. | `+layout.svelte` |
| NA11 | **Pas de contrôle inerte** : la recherche de l'en-tête et le choix de la langue ne s'affichent que lorsqu'ils fonctionnent. | #1882 ; un champ qui ne fait rien fait douter de tout le reste. | `+layout.svelte` |
| NA12 | **Un lien d'aide** dans l'en-tête ouvre le manuel à la page de l'écran. | E-46. | `+layout.svelte`, table « route → chapitre » (à créer) |
| NA13 | **Installation mono-société** : le nom de la comptabilité ouverte est dans l'en-tête ; ni sélecteur ni mention d'une autre société. | Décision de Guy. | `AppBrand` (existe) |

---

## 10. Accessibilité minimale

| N° | Règle | Motif | Composant |
|---|---|---|---|
| AC1 | **Tout se fait au clavier** ; l'anneau de focus est visible partout (règle `:focus-visible` d'`app.css`). | Usage sans souris ; exigence WCAG 2.1. | `app.css` |
| AC2 | **Chaque contrôle a un nom accessible** ; un bouton-icône porte `aria-label` et la même bulle d'aide. | A-14 ; une icône seule ne se lit pas. | `IconLink` (Epic 100), `RowActions` (à créer) |
| AC3 | **Chaque champ a son libellé relié** (`for`/`id` ou `aria-labelledby`) ; un champ sans libellé visible (Débit, Crédit d'une ligne) a un `aria-label`. | A-02 et A-03. | `FormField` |
| AC4 | **La couleur n'est jamais le seul signe** : un lien est souligné, une pastille porte un mot, une erreur porte une icône et un texte. | WCAG 1.4.1 ; Epic 55, D17. | `LINK_CLASS`, `StatusBadge`, `FormField` |
| AC5 | **Contraste** : 4,5:1 pour le texte, 3:1 pour les bords de champ et les icônes utiles. | D1 et C1a ; garde `theme-contrastes.test.ts`. | `app.css` |
| AC6 | **Fenêtres** : focus piégé, Échap ferme, le focus revient au déclencheur ; aucune fenêtre faite à la main. | A-01, #1848. | `Dialog` (existe) |
| AC7 | **Annonces** : le chargement en `role="status"`, une erreur en `role="alert"`. | Le lecteur d'écran entend ce que l'œil voit. | `DataTable`, `Notice`, `notifyError` |
| AC8 | **Un seul `<h1>`** par écran, puis des `<h2>` pour les sections, sans saut de niveau. | Navigation par titres. | `PageHeader`, `Section` |
| AC9 | Interface utilisable à **200 % de zoom** sur un écran de 1280 px ; cibles d'au moins 32 px (Expert) et 44 px (Guidé). | `ux-design-specification.md`. | variables `--kesh-*` |

---

## 11. Densité et espacements

| N° | Règle | Motif | Composant |
|---|---|---|---|
| DE1 | **Les espacements viennent des variables du mode** (`--kesh-gap`, `--kesh-padding`, `--kesh-section-margin`, `--kesh-table-row-height`) ; aucun écran ne pose ses propres marges de page. | D1 ; deux densités tenues sans effort. | `app.css` |
| DE2 | **Échelle des textes** : titre de page 24 px, section 20 px, sous-section 16 px, demi-gras ; corps 14 px ; jamais sous 12 px. | `ux-design-specification.md` ; D1, règle 8. | `PageHeader`, `Section` |
| DE3 | **Largeur** : listes et rapports sur toute la largeur ; formulaires et panneaux bornés à 48 rem (environ 768 px). | Une ligne de formulaire trop longue se lit mal. | `PagePanel`, `Section` |
| DE4 | **Sections et cartes** : un seul traitement — fond blanc, filet gris, coins arrondis, titre en `<h2>` ; pas de carte dans une carte. | V-13 : trois traitements relevés. | `Section` (à créer) |
| DE5 | **Multiples de 4 px** pour tout écart restant. | Rythme régulier. | Tailwind |

---

## 12. Couleurs et états

| N° | Règle | Motif | Composant |
|---|---|---|---|
| CO1 | **Jetons sémantiques seulement** ; aucune couleur brute de Tailwind (`bg-red-50`, `text-green-600`) dans un écran ; aucun `dark:`. | D1, règle 4 ; Kesh n'a pas de thème sombre, et un `dark:` s'activerait chez un utilisateur en sombre. | `app.css`, garde `jetons-non-definis.test.ts` (existe), garde des couleurs brutes (à créer) |
| CO2 | **Sens fixes** : bleu = action, lien, information ; vert = réussi, payé ; orange = attention, à traiter ; rouge = erreur, danger ; gris = neutre, brouillon, archivé. | D1, règle 4. | `app.css`, `STATUS_TONE_CLASSES` (existe) |
| CO3 | **Un état, une pastille, un ton**, fixés par une table « état → ton » par domaine : brouillon gris, validée bleu, payée vert, annulée rouge atténué. | D1, règle 3. | `StatusBadge` (existe), tables `*-status-tone.ts` |
| CO4 | **Deux rouges** : `destructive` pour le bouton irréversible ; `error` pour un message, un bord de champ, un solde négatif. | D1, règle 2. | `Button`, `FormField` |
| CO5 | **États d'un contrôle**, identiques partout : survol, focus, désactivé (atténué, et la raison en bulle d'aide), lecture seule (fond gris clair, texte plein), invalide (bord rouge et message). | Un champ en lecture seule ne doit pas ressembler à un champ désactivé. | `Input`, `FormField`, `Button` |
| CO6 | **Liens** : une seule apparence, bleue et soulignée légèrement. | D1, règle 9 ; Epic 55, D17. | `LINK_CLASS` (existe), `EntityLink` (à créer) |
| CO7 | Les **graphiques** ont leur palette propre, distincte des couleurs d'état. | Un graphique ne doit pas faire croire à une erreur. | jetons `--color-chart-*` (existent) |

---

## 13. Composants communs : état et ordre

| Composant | Porte | État |
|---|---|---|
| `PageHeader`, `Pagination`, `EmptyState`, `StatusBadge`, `Amount` | EP1-EP2, TA4-TA5, CO3, TA2 | existe (v0.26.0) ; déployés sur les trois pilotes |
| `Button`, `Dialog`, `Input`, `Select`, `Tooltip`, `DropdownMenu`, `UnsavedChangesDialog`, `LINK_CLASS`, `AccountLink`, `ReportSelector`, `notify.ts` | divers | existe |
| `DataTable` (sur `ui/table`), `TableSortHead`, `IconLink`, garde des tableaux | TA1-TA3, TA8-TA9 | Epic 100 (98-4) |
| `FormField`, forme commune des listes de choix | FO1-FO4, FO8 | Epic 100 (98-5) |
| `DateInput` | FO6 | Epic 100 (98-6) |
| erreurs qui restent | ME2 | Epic 100 (98-7) |
| `NavTabs` | TE4, TE10, NA6 | Epic 91 (91-1a1) |
| `PagePanel`, `FormFooter`, `FormDialog`, `ConfirmDialog`, `Notice` | TE5-TE7, BO1, BO6, ME4-ME5, FO12 | **à créer — en premier** : ce sont eux qui font appliquer les règles de Guy du 2026-12-10 |
| `DetailHeader`, `RowActions`, `FilterBar`, `EntityLink`, `Section`, `SelectField`, `AmountInput`, `Stepper` | TE3, TA9-TA10, CO6, DE4, FO7-FO9, TE9 | à créer, avec les epics d'écrans qui en ont besoin |
| `navigation/menu.ts`, `navigation/droits.ts` | NA1-NA5 | à créer (tranche 2 du menu) |

---

## 14. Application

- **Écran neuf** : conforme dès sa première story ; sa fiche liste les règles de la charte qu'il exerce, et la revue de code les vérifie.
- **Écran touché** : une story qui modifie un écran le met **en entier** sur la charte (en-tête, tableau, formulaires, messages), ou le déclare dans une section « Écarts laissés » de sa fiche, avec l'issue qui les tient.
- **Composant neuf** : sur `/design-system`, avec sa garde d'inventaire clos et un pilote ; les écrans suivants l'emploient sans le réécrire.
- **Recette visuelle** : captures avant et après de chaque état touché (règle du `CLAUDE.md`), thème clair, base de démonstration.
- **Manuel** : un écran qui change de forme change ses captures et ses mots au manuel dans la même story.
- **Revue** : tout prompt de passe sur un écran nomme la charte parmi ses axes, comme il nomme le manuel.
- **Déroger** : une dérogation s'écrit dans la fiche, avec son motif, et se soumet à Guy si elle touche une de ses règles.

---

## 15. Décisions de Guy des 2026-12-10 et 2026-12-15

Les douze questions posées sur la charte : **toutes les recommandations sont approuvées**. Elles sont intégrées aux règles ci-dessus ; la ligne dit la décision retenue.

- **Q1.** La règle du 2026-12-10 remplace entièrement la D2 du 2026-12-05 ; la « page » de D2 ne reste que pour les documents à lignes (Q3) et les fiches (TE2).
- **Q2.** Le panneau de page est dans le flux, sous l'en-tête, la liste restant dessous, borné à 48 rem ; pas de tiroir. Les six champs des Comptes analytiques restent dans leur panneau (tranche la Q3 de l'Epic 98).
- **Q3.** Les documents à lignes (facture, facture fournisseur, écriture) gardent leur page de saisie à part (`/new`, `/<id>/edit`), en exception au panneau.
- **Q4.** Une campagne bornée : d'abord les composants manquants (un epic de socle, après l'Epic 100), puis un epic par domaine du menu qui passe ses écrans en entier ; les gardes d'inventaire clos disent ce qui reste ; la TVA et les écrans du contributeur attendent l'entrée de ses epics.
- **Q5.** Filtres, tri et page dans l'adresse de chaque liste touchée.
- **Q6.** Une liste vide montre un bouton de création seulement quand rien n'est encore enregistré (pas pour un filtre sans résultat) et que le rôle peut créer, avec le même libellé que le bouton de l'en-tête.
- **Q7.** Les champs facultatifs sont marqués « (facultatif) » ; pas d'astérisque.
- **Q8.** Cinquante lignes par page partout, sans réglage, y compris les baux.
- **Q9.** Ctrl+S enregistre le formulaire ouvert (porté par `FormFooter`) ; Ctrl+N est retiré jusqu'à un vrai « Nouveau » selon l'écran.
- **Q10.** Contact et article ont une fiche à leur adresse ; #1985 (fenêtre élargie) est remplacée par « fiche du contact à son adresse, création en panneau de page, création rapide (nom, type, e-mail) depuis la facture » ; l'article suit avec l'epic des prix datés (#1832).
- **Q11.** Le menu par domaine (tranche 2 de C2) passe avant les epics d'écrans, juste après l'Epic 91.
- **Q12.** N'ouvrir maintenant que les P2 (une issue par défaut et par écran, étalées pour rester sous la trentaine de créations quotidiennes) et l'epic « Corrections P2 de l'interface » ; les P3 et P4 de forme s'ouvrent epic d'écran par epic d'écran, au kickoff.

**Décisions ultérieures du même jour** : le regroupement en onglets (NA8) et les adresses et l'API (NA9) ; **contradiction relevée entre TE4 et NA6/TE10** : TE4 écrivait l'onglet d'une fiche en paramètre (`?onglet=reglements`), NA6 et TE10 en segment (`/settings/organization`), et les Rapports d'aujourd'hui en `?tab=`. La charte retient **une seule forme, le segment**, confirmée par Guy le 2026-12-10 ; le paramètre est réservé aux filtres, au tri et à la page.

**Décision du 2026-12-15** — Un rôle ne voit pas ce qu'il ne peut pas faire : boutons, entrées de menu et liens cachés ; le serveur refuse de toute façon (cacher ne protège rien, cela évite de proposer un geste voué à l'échec). L'accès direct à l'adresse d'une page de saisie interdite renvoie à sa liste, sans message. L'avis des écrans en lecture seule (TE10 : une valeur affichée sans pouvoir la changer, avec la phrase qui dit qui le peut) reste tel quel. **La règle s'applique écran par écran**, chaque écran par sa propre correction.
