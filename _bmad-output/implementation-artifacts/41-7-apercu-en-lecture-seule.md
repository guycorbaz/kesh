# Story 41-7 : l'aperçu d'une pièce devient une lecture seule

Status: review

*Fiche rédigée le 2026-12-25. Epic 41 (`planning-artifacts/epic-41-pieces-justificatives.md`), issue #235. Écran et manuel
seulement : aucune migration, aucune route, aucun code Rust. **Variante et moment décidés par le mainteneur** : elle part avec
l'Epic 41 : les deux se publient ensemble. Commit distinct, pour l'essayer à part. Code relu sur `08ae2848f`. Commits `refs #235`.*

## Story

En tant que comptable, je veux voir une pièce dans Kesh sans que rien n'y soit actif, et la télécharger intacte quand j'ai
besoin d'en faire autre chose que la lire.

## Règle de conception

Décision du mainteneur, 2026-12-25 :

> 1. L'aperçu de Kesh est inerte, ni lien actif ni script.
> 2. Kesh ne contrôle pas si une pièce est dangereuse, et ne la modifie jamais. Il peut en lire le contenu pour aider à la
>    saisie : aujourd'hui le code QR, demain davantage.
> 3. La phrase du manuel : « Kesh ne vérifie pas qu'une pièce est sans danger ; une pièce téléchargée s'ouvre sous la
>    protection de votre poste. »

## Ce que l'utilisateur voit

- Les pages du PDF l'une sous l'autre, à la largeur de l'aperçu, dans un cadre à barres de défilement, dans les
  deux sens quand la page zoomée dépasse. Au-dessus : *Réduire*, *Agrandir*, le nombre de pages, *Télécharger*.
- PDF à champs de formulaire : un avis au-dessus des pages (AC5). PDF protégé ou illisible : une phrase, et *Télécharger*.
- Images : inchangées. Autres types : un bouton *Télécharger*, sans adresse où ouvrir le document.

## Prémisses vérifiées au code

1. **Un seul composant** : `features/imported-supplier-invoices/DocumentPreview.svelte` choisit entre image (`:107-113`), PDF
   par le lecteur du navigateur dans une `<iframe>` (`:114-120`) et lien *Télécharger* (`:121-130`). C'est la seule
   `<iframe>` de `frontend/src`.
2. **Six appelants directs**, sans lien avec le mode de rendu : `EntryDocumentsViewer.svelte:89` (seul à passer `hideThumbnails`),
   `AttachDocumentPicker.svelte:198`, et les pages `supplier-invoices/import:651`, `supplier-invoices/new:276`,
   `supplier-invoices/[id]:1247`, `journal-entries/[id]:964`. Le bloc des pièces d'une écriture (`EntryPieces.svelte:340`) et
   le dialogue des Rapports passent par `EntryDocumentsViewer`. ⚠️ `EntryDocuments.svelte:109-111` fixe la hauteur de l'aperçu
   par `[&_iframe]:h-[…]`.
3. **La CSP suffit** (`csp.rs:34-44`) : module et worker sont servis par Kesh. `connect-src 'self'` interdit de relire une URL
   `blob:` : pdf.js reçoit les **octets**. La CSP ne se pose que sur le HTML (`:59`), donc WebAssembly fonctionne dans le
   worker.
4. **Un fichier statique absent répond `200` avec la page HTML** (`lib.rs`, `service_statique`) : une page numérisée
   resterait blanche, sans message. `ServeDir` n'envoie pas de `Cache-Control`.
5. L'image Docker construit le frontend par `npm run build` (`Dockerfile:20-22`) : un script `prebuild` y passe.
6. **Session** : les gestes faits dans l'aperçu PDF ne comptent pas comme activité ; dessiné dans la page, ils compteront
   (`session-idle.svelte.ts:38-44`).

## Choix techniques

- **`pdfjs-dist` 6.5.438**, version exacte, Apache-2.0, variante `legacy`. Pages dessinées sur `<canvas>` ; **aucune** couche
  de texte, d'annotations ou de formulaire ; ni le visualiseur ni le bac à sable de scripts ne sont livrés.
- **Options**, dans le seul `pdf-reader.ts` : `enableXfa: false` ; `annotationMode: ENABLE` (tampons, notes et champs dessinés
  sur le canevas) ; `isImageDecoderSupported: false` (sinon Chromium garde la mémoire des numérisations) ;
  `disableWorkerRendering: true` ; `cMapUrl`, `standardFontDataUrl`, `wasmUrl`, `iccUrl` sous `/pdfjs/<version>/`.
- **Champs de formulaire** : Kesh n'en dessine ni n'en complète aucun lui-même. Selon le PDF, pdf.js peut omettre une valeur
  saisie, ou montrer une valeur par défaut que personne n'a saisie, sans donner de quoi les distinguer. D'où l'avis : à
  chaque page dessinée, `page.getAnnotations()` ; un widget de texte, de choix, une case ou un bouton radio le fait paraître,
  et il reste jusqu'à la fermeture ou au changement de pièce. Une signature ou un bouton seul n'en donne pas.
- **Fichiers d'appoint** : `scripts/copy-pdfjs-assets.js` vide `static/pdfjs/` (ignoré par Git), puis y copie, sous la version
  lue dans le paquet, cartes de caractères, polices, profil ICC, décodeurs `jbig2`, `openjpeg` et `qcms`, avec leurs
  licences et celle de pdf.js ; pas `quickjs-eval`. Ces décodeurs servent aux documents numérisés.
- `pdfjs-dist` tire `@napi-rs/canvas`, facultatif et natif : il alourdit `npm ci`, non l'image finale.
- **Hauteur** : barre, avis et cadre dans un seul bloc `data-pdf-preview`, à la hauteur de l'`<iframe>` d'aujourd'hui ; le
  cadre prend le reste. `EntryDocuments.svelte` vise ce bloc, mêmes valeurs.

## Critères d'acceptation

- **AC1 — Inerte.** Le contenu d'un PDF ne crée dans la page que des `<canvas>` : aucun `a`, `form`, `input`, `iframe`,
  `object`, `embed` ni `script`. À l'ouverture, au clic et au clavier : ni navigation, ni fenêtre, ni dialogue, ni requête
  hors de Kesh.
- **AC2 — Tous les aperçus** passent par ce rendu ; les appelants ne changent pas, hors `hideThumbnails` et la hauteur.
- **AC3 — Original intact.** *Télécharger* rend les octets reçus du serveur, sous le nom du fichier.
- **AC4 — Fidèle.** Se voient : texte aux polices incorporées ou non, page pivotée, tampon, numérisations JBIG2, CCITT et
  JPEG 2000. Une case enregistrée non cochée ne paraît pas cochée. Le code d'une QR-facture se relit.
- **AC5 — Avis et refus.** « Ce PDF contient des champs de formulaire. L'aperçu peut ne pas les montrer tels qu'ils sont :
  téléchargez-le pour les vérifier. » ; « Ce PDF est protégé par un mot de passe. Téléchargez-le pour l'ouvrir. » ; « Ce PDF
  n'a pas pu être affiché. Téléchargez-le pour l'ouvrir avec un autre programme. », aussi quand pdf.js ne se charge pas. Une
  page seule en échec dit à sa place : « La page 3 n'a pas pu être affichée. Téléchargez le PDF pour la voir. » ; les autres se montrent, même
  quand c'est la première.
  L'avis paraît dès qu'une page dessinée porte un champ, et reste.
- **AC6 — Mémoire.** Seules les pages à moins d'une hauteur de cadre de la vue sont dessinées, chacune dans la limite de 16
  millions de pixels et de 16 384 de côté ; fermer ou changer de pièce arrête le worker et vide tout.
- **AC7 — Zoom et déplacement.** Zoom de 100 à 300 % de la largeur. Le cadre a une barre de défilement verticale quand les
  pages le dépassent, et une horizontale quand la page zoomée est plus large que lui ; tous les bords de la page s'atteignent,
  à la souris comme au clavier. La page lue reste à l'écran ; net sur écran dense ; redimensionner redessine.
- **AC8 — Accessible.** Le cadre prend le focus, défile au clavier et s'annonce « Aperçu de facture-mai.pdf, lecture seule » ;
  chaque page est une image nommée « Page 2 sur 5 » ; avis et refus s'annoncent (`role="status"`). Aucune violation axe.
- **AC9 — Rien ne manque en silence.** La construction échoue si un fichier d'appoint manque. Rien ne vient d'un tiers, rien
  ne reste d'une version d'avant. pdf.js ne se charge qu'au premier aperçu PDF. La CSP ne change pas.
- **AC10 — Mise en page.** Le dialogue des Rapports, avec ou sans liste, tient dans 85 % de la fenêtre sans second défilement,
  et Échap le ferme aussi depuis l'aperçu. Rien ne déborde à 1280 px en allemand et en italien.

## Tâches

- [x] **T1** — `pdfjs-dist` en version exacte, `engines` à ce qu'exige pdf.js (Node 22.13), comme README et guide ; script de copie en `prebuild` et `predev`.
- [x] **T2** — `pdf-reader.ts`, chargé par `import()` dynamique, worker par `?url`.
- [x] **T3** — `PdfPages.svelte` : pages, zoom, avis, refus, *Télécharger* par `triggerDownload` et la clé
  `imported-supplier-invoices-preview-download`. Là où l'écran a déjà ce bouton, les deux restent : même effet.
- [x] **T4** — `DocumentPreview.svelte` monte `PdfPages` ; retirer `hideThumbnails` ; en-tête récrit avec la règle ;
  `EntryDocuments.svelte`. Corriger les commentaires devenus faux : `csp.rs:27-33`, `session-idle.svelte.ts:41-42` et `:283`.
- [x] **T5** — Quatre catalogues ; `sitesTotal` recompté.
- [x] **T6 — Tests existants** : `document-preview-frame` devient `document-preview-pdf`. Vitest (`DocumentPreview`,
  `EntryDocumentsViewer`, `EntryDocuments`, `GeneralLedgerView.documents`) : `pdf-reader.ts` simulé, avec des doublures
  d'`IntersectionObserver`, `ResizeObserver` et `clientWidth`. E2E : `session-idle-warning`, `reports-entry-documents`,
  `supplier-documents`, `entry-pieces`, `reconciliation-vat-liability`, dont le PDF n'a aucune page : prendre `PDF_SANS_QR`
  (`helpers/inbox.ts`).
- [x] **T7** — Manuel, guide, E2E, captures.

## Tests et mutations

| Test | Mutation qui doit le faire rougir |
|---|---|
| **E2E — inertie**, sur un PDF interactif synthétique ouvert dans Kesh. **Avant tout geste** : première page dessinée, encre à l'endroit de chaque élément, aucun refus. Puis l'AC1, éléments et effets. Dans le même test, un **témoin positif par effet compté** (navigation, fenêtre, dialogue, requête), provoqué hors de l'aperçu et vu par le détecteur | **M1** ajouter la couche d'annotations de pdf.js ; **M1b** un effet au montage du composant |
| Vitest — un PDF ne rend aucun élément de la liste de l'AC1 ; les options passées à pdf.js sont celles de la fiche | **M2** remettre l'`<iframe>` ; **M3** `annotationMode` à `DISABLE` |
| E2E — polices non incorporées, tampon et numérisation JBIG2 (flux figé en base64) : de l'encre à l'endroit attendu ; case non cochée sans apparence `Off` : aucune ; la QR-facture se relit par `jsqr` | **M4** ne pas copier les décodeurs |
| E2E — un vrai PDF de plusieurs pages, un champ de texte **absent de `AcroForm/Fields`** sur la dernière : aucun avis à l'ouverture ; en défilant jusqu'à lui, l'avis paraît, dans un élément `role="status"`, et reste au retour en haut. Vitest — texte, choix, case et radio le font paraître ; signature et bouton, non | **M5** détecter par la liste `Fields` du document au lieu des widgets de la page |
| E2E — zoomer à 300 % : le contenu dépasse le cadre dans les deux sens. Molette et clavier atteignent le bord droit et le bas de la page, puis reviennent au bord gauche et en haut, chaque bord étant vu dans le cadre ; la fenêtre, elle, ne défile pas | **M9** `overflow-x: hidden` sur le cadre |
| E2E — dans le dialogue des Rapports, à 300 % puis de retour à 100 %, le cadre garde sa largeur | **M10** retirer `contain: inline-size` |
| Vitest — mot de passe, illisible, module non chargé, page seule en échec : la bonne phrase, et *Télécharger* | **M6** une seule phrase pour tout |
| E2E — *Télécharger* depuis l'aperçu affiché : mêmes octets que le fichier déposé | **M7** le même tampon pour pdf.js et le téléchargement |
| Vitest — page éloignée, fermeture, changement de pièce : dessin annulé, canevas à zéro, worker arrêté, réponse tardive ignorée | **M8** retirer la libération |
| Vitest — bornes d'un canevas ; `devicePixelRatio` à 2 : canevas deux fois plus large que son affichage ; zoom et redimensionnement : un redessin, page lue gardée ; image : pdf.js jamais chargé | — |
| Vitest (Node) — le script échoue si un fichier manque, vide le dossier, suit la version | — |
| E2E — clavier, noms, axe ; hauteur du dialogue des Rapports et Échap ; défiler garde la session | — |

Firefox n'est pas dans la suite E2E : inertie, fidélité et mémoire s'y rejouent à la recette, avec CCITT, JPEG 2000 et page
pivotée.

## Manuel et guide (français, sources seulement)

- `factures-fournisseurs-et-paiements.tex:1096` (« Aperçu »), à la place de « dans la visionneuse du navigateur » : « L'aperçu
  est une lecture seule. Kesh ne vérifie pas qu'une pièce est sans danger ; une pièce téléchargée s'ouvre sous la protection
  de votre poste. » Pour chercher, copier, imprimer ou vérifier un champ : *Télécharger*.
- `ecritures-comptables.tex`, « Pièces justificatives » : la même règle, par un renvoi.
- `rapports-comptables.tex:487` : un renvoi ; retirer « Échap reste sans effet quand le curseur est dans le PDF lui-même ».
- `premiers-pas.tex:40`, `administration/securite.tex:49` : la lecture dans l'aperçu compte désormais comme activité.
- `docs/guide-developpeur.md`, § 5 : les trois points de la règle, mot pour mot.

**Captures**, thème clair, base jetable : plusieurs pages, zoom avec ses deux barres de défilement (lancer sans
`--hide-scrollbars`, que Playwright passe d'office), avis, les deux refus, les six lieux ; barre et avis en allemand et en
italien.

## Hors périmètre et limites

- Resserrer la CSP ; retirer le code de session propre aux `<iframe>`.
- Plus de recherche, de copie, d'impression ni de texte pour un lecteur d'écran dans l'aperçu : *Télécharger* les donne.
- pdf.js peut omettre un élément qu'il ne sait pas lire (une note sans apparence, un formulaire XFA pur) ; une police absente
  est remplacée. L'original fait foi, et le manuel le dit.
- Ni la taille d'une image du PDF ni le nombre de pages ne sont bornés : une image refusée manquerait sans message. Un PDF
  démesuré peut donc demander beaucoup de mémoire, rendue à la fermeture.
- Une page de Kesh restée ouverte pendant une mise à jour qui change pdf.js demande un rechargement.
- L'avis des champs, s'il paraît quand on est tout en bas, prend une à trois lignes au cadre : un geste de plus atteint le bas.
- Dans le dialogue des Rapports avec une liste, à fort zoom du navigateur, le cadre n'a presque plus de hauteur (la formule
  de hauteur du dialogue est antérieure) ; *Télécharger* reste accessible.

## Fichiers

`frontend/` : `package.json`, `package-lock.json`, `.gitignore`, `scripts/copy-pdfjs-assets.js` ; `DocumentPreview.svelte`,
`PdfPages.svelte`, `PdfPage.svelte`, `pdf-geometry.ts`, `pdf-reader.ts`, `EntryDocumentsViewer.svelte`, `EntryDocuments.svelte` ; tests de T6, une spec E2E, une
aide de PDF synthétiques, `i18n-keys.test.ts`. Catalogues, manuel, guide ; commentaires de T4.
Suivi : `sprint-status.yaml`, et le fichier d'epic (tableau des stories, fichiers communs) là où il se trouve.
*Croisement* : la 41-5 emploie ce composant tel quel et touche aussi catalogues, `sitesTotal` et manuel ; la seconde livrée des deux adapte ses attentes d'aperçu.

## Dev Agent Record

Ce qui a tourné, sur le dernier commit de code sauf mention :

- **Front complet** : `check` sans erreur, `lint-i18n-ownership` vert, Vitest 11 071 passés (619 fichiers), `build` vert.
- **E2E des écrans touchés** (six specs, 35 tests) : Chromium 35 passés ; Firefox 34 passés et un échec,
  `entry-pieces:263` : la connexion de l'aide `createUser` dépasse 5 s, avant tout aperçu. Rejouée trois fois, la spec passe
  21/21 dans chaque navigateur. Échec intermittent, déjà vu une fois ; cause non établie.
- **E2E complet : à la fin de l'epic.**
- **Mutations** : M1, M1b, M4, M5, M7, M9 rouges sous Chromium, M10 rouge dans les deux navigateurs, témoin vert. En Vitest, M2,
  M3, M5, M6 et M8 rouges sur l'avant-dernière version du code ; une garde de M8 sans effet observable a été retirée depuis.
- **Image Docker** (étape `frontend`) : construite, 3,1 Mo sous `/pdfjs/6.5.438/` ; sans `jbig2.wasm`, la construction échoue.
- **Backend**, sur l'avant-dernière version du code, sans changement de Rust depuis : `fmt`, `kesh-i18n` (45), textes cohérents et CSP (80), verts.
  Les E2E emploient le binaire de cette version ; les catalogues y diffèrent d'une phrase, que ces deux gates n'ont donc pas relue.
- **Recette** : six lieux, états et refus en français, allemand et italien sous Chromium, en français sous Firefox ; CCITT,
  JPEG 2000, page pivotée, 200 pages (deux canevas vifs au plus, aucun worker après la fermeture). Captures regardées, hors
  dépôt.

## Notes de version

**L'aperçu des pièces est une lecture seule.** Les PDF s'affichent page par page dans Kesh, avec un zoom, des barres de
défilement et un bouton *Télécharger*. Pour chercher, copier du texte ou imprimer, téléchargez la pièce : vous recevez
l'original, inchangé.

## Change Log

- **2026-12-25** — Fiche rédigée.
- **2026-12-25** — Validation P1, complète : 0/2/4/8, tous corrigés.
- **2026-12-25** — Validation P2, complète : 0/0/3/9, tous corrigés. Le test d'inertie exige une page dessinée et un témoin
  par effet ; `engines` inchangé. Un avis remplace le dessin des champs par Kesh.
- **2026-12-25** — Validation P3, ciblée : 0/0/1/5, tous corrigés. L'avis se décide sur les widgets de chaque page dessinée.
- **2026-12-25** — Validation P4, ciblée : 0/0/0/2, tous corrigés.
- **2026-12-25** — Décision du mainteneur portée : variante acceptée, règle en trois points et phrase du manuel, zoom et
  défilement en critère (AC7, M9). La story se livre aussi bien depuis `main`. Statut `ready-for-dev`.
- **2026-12-26** — Étape 0 : prémisses relues sur `08ae2848f`. La 41-5 a ajouté un lieu, le bloc des pièces d'une écriture, qui
  passe par la visionneuse existante, et la spec `entry-pieces` ; rien d'autre ne change.
- **2026-12-27** — Développement (T1 à T6), puis revue de code P1, complète : 0/0/5/12. Corrigés en un lot : les cinq MEDIUM
  (types sans aperçu, détecteurs posés avant l'ouverture, images rendues à l'annulation, worker arrêté dans un délai borné,
  zone d'annonce toujours rendue) et onze LOW. L6 (taille des images et nombre de pages non bornés) : limite écrite.
  Premier passage des E2E touchées : trois rouges sous Chromium, deux sous Firefox, tous des défauts de test (numérisation
  JBIG2, pointeur hors de l'écran, molette non attendue) ; front : un type et deux sélecteurs traduits. Corrigés.
- **2026-12-27** — Revue de code P2, ciblée sur le lot de la P1 : 0/0/0/4. Une ligne de code (le canevas d'une page en échec
  se vide, avec son test), trois commentaires et une phrase du manuel.
- **2026-12-27** — Deuxième passage des E2E : la numérisation JBIG2 du test était en négatif (et son flux mal recopié, corrigé
  avant) ; `/Decode[1 0]`, contrôlé par poppler. Le test de redimensionnement passait sous 1280 pixels, largeur que Kesh ne
  quitte pas (`min-w-[1280px]` du layout) : il élargit puis rétrécit désormais la fenêtre, au-dessus de cette borne.
- **2026-12-27** — Défaut du composant, trouvé par la recette : dans le dialogue des Rapports, une grille suit la largeur de
  son contenu ; à 300 %, le cadre s'élargissait donc sans fin (831 pixels, puis des millions) et ne revenait pas à 100 %.
  `contain: inline-size` sur le cadre : la largeur des pages ne compte plus dans celle des parents, chez tout appelant. Un
  test E2E l'éprouve, rouge sans le correctif dans les deux navigateurs. Cadre stable mesuré aux six lieux.
  Deux défauts de test, mesurés : la molette n'était tournée qu'une fois, or Firefox borne un cran à une hauteur de cadre, et
  sous Chromium l'avis de la dernière page, en paraissant, raccourcit le cadre de 28 pixels ; et le canevas de la QR-facture
  passait au test en 3,8 millions de nombres (22 s), désormais en base64.
- **2026-12-27** — Revue de code P3, ciblée sur ce correctif : 0/0/0/3, boucle terminée. Deux limites écrites, une mutation
  ajoutée (M10 : retirer `contain: inline-size`). Aucune ligne de production changée.
