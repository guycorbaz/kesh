# Story 99-2-fiche-contact-deux-colonnes : la fiche de contact s'ouvre dans une fenêtre élargie, sur deux colonnes

Status: done

*Fiche rédigée le 2026-12-09 (agent de rédaction, Sonnet 5.5, pour l'orchestrateur). Workflow `bmad-create-story`, sans développement. Branche `story/99-2-fiche-contact-deux-colonnes`, partie de la tête de la 99-1. Fichier d'epic : `_bmad-output/planning-artifacts/epic-99-listes-et-contacts.md`. Release visée : v0.27.0 (provisoire). Issue : **#1985 (P3, `enhancement`, milestone v0.27.0)**, décision de Guy du 2026-12-08. Modèle de forme : `99-1-contact-conflit-saisie-gardee.md`.*

## Story

En tant qu'utilisateur qui crée ou modifie un contact, je veux que la fiche s'ouvre dans une **fenêtre d'environ 770 pixels, sur deux colonnes** (identité et coordonnées d'un côté, adresse et paiement de l'autre), pour la voir presque entière sans défiler.

## Constat, vérifié au code

Lu sur la branche le 2026-12-09.

- **La cause de l'étroitesse.** `contacts/+page.svelte:1166` : `<Dialog.Content class="max-h-[90vh] max-w-lg overflow-y-auto">`. Le composant `ui/dialog/dialog-content.svelte:32` porte `sm:max-w-sm` (384 px) dans sa classe de base ; `cn` (fusion Tailwind) ne retire une classe que de **même variante** : `max-w-lg` sans préfixe ne remplace pas `sm:max-w-sm`, qui l'emporte dès 640 px. Le précédent qui marche : `settings/fiscal-years/+page.svelte:797`, `sm:max-w-2xl`. Même défaut latent à `products/+page.svelte:737` (`max-w-lg`), **hors fiche** (voir Angles morts).
- **Le formulaire** (`:1175-1575`) est **une seule colonne**, `<form class="space-y-3">`. Ordre actuel : type ; prénom, nom, civilité (personne) ou raison sociale (entreprise) ; zone « nom proche » (`aria-live`, `:1266`) ; cases Client et Fournisseur ; e-mail ; téléphone ; langue ; fieldset Adresse (rue, n°, NPA, localité, pays, avis de pays inconnu `col-span-3`, `:1373`) ; IDE (et son avertissement de doublon, `aria-live`, `:1399`) ; numéro de client ; délai de paiement ; conditions de paiement ; **`ContactPersonsManager`** (modification d'une entreprise seulement, `:1493`) ; région vive du conflit (99-1, `:1499`), erreurs, raison du bouton grisé ; pied (*Annuler* et le bouton d'enregistrement, intitulé *Créer* en création, *Enregistrer* en modification).
- **Aucun `tabindex`** dans la page ni dans `ContactPersonsManager.svelte` (`grep -nF "tabindex"` : vide, sur les deux fichiers). L'ordre de tabulation est donc l'ordre du DOM.
- **Personne de contact : pas de dialogue.** `ContactPersonsManager.svelte` ne contient pas `Dialog` (`grep -nF "Dialog"` : vide) ; c'est un bloc de la fiche (liste, puis une grille de saisie `grid-cols-2`, `:147`). Rien à élargir de son côté ; sa **place** dans la mise en page est le seul point.
- **Les autres dialogues de la page** (archivage `:1581`, conflit d'archivage `:1612`) sont des confirmations : restent `max-w-sm`.
- **Déjà couvert ?** Recherche `gh issue list --state all` sur la largeur des dialogues : rien. #1370 (la 99-1) touche le même formulaire, pas sa mise en page. Le défaut est **présent**.

## Comportement voulu

1. **Largeur.** Sur la seule fiche de contact : `sm:max-w-[min(48rem,calc(100%-2rem))]` (768 px, soit « environ 770 », sans jamais dépasser l'écran moins 2 rem : la classe de base `max-w-[calc(100%-2rem)]` est remplacée dès 640 px, et la classe élargie seule collerait la fenêtre aux bords de 640 à 800 px), en remplacement de `max-w-lg`. `max-h-[90vh] overflow-y-auto` restent : sur un écran bas, la fenêtre défile et le pied reste atteignable. **Le composant de dialogue partagé n'est pas modifié** (voir Questions pour Guy, Q1).
2. **Deux colonnes dès 768 px d'écran** (`md:`), **une colonne en dessous**. Le conteneur : `grid grid-cols-1 gap-x-6 gap-y-3 md:grid-cols-2`, ses deux enfants `min-w-0 space-y-3` (colonnes) pour qu'un champ long ne fasse pas déborder la grille. Entre 640 et 767 px la fenêtre est large mais sur une colonne : choix voulu, deux colonnes de moins de 290 px écraseraient l'adresse (à confirmer à la capture).
3. **Répartition** (les deux colonnes portent des `data-testid` : `contact-form-col-identity`, `contact-form-col-address`) :
   - **Colonne de gauche, identité et coordonnées** : type ; prénom, nom, civilité (personne) ou raison sociale (entreprise) ; zone « nom proche » ; cases Client et Fournisseur ; **IDE** (et son avertissement) ; e-mail ; téléphone ; langue de correspondance.
   - **Colonne de droite, adresse et paiement** : fieldset Adresse ; numéro de client ; délai de paiement ; conditions de paiement.
   - **Sous les deux colonnes, sur toute la largeur** : `ContactPersonsManager` (entreprise existante), avis de conflit (99-1), message d'erreur, raison du bouton grisé, pied.
4. **Ordre de lecture et de tabulation = ordre du DOM**, sans `order-*` ni `tabindex` : toute la colonne de gauche, puis toute celle de droite, puis les personnes de contact, puis *Annuler* et le bouton d'enregistrement. Sur une colonne, **le même ordre** (gauche puis droite) : l'ordre ne change pas avec la largeur.
5. **Rien d'autre ne change** : champs, libellés, règles, sondes de doublon, messages, droits. Les lignes « Enregistré entre-temps » de la 99-1 restent **sous leur champ**, donc dans sa colonne ; les régions `aria-live` (zone « nom proche », avertissement IDE, région de conflit) restent **toujours dans le DOM**, dans leur colonne.
6. **Création et modification** : même mise en page ; la modification d'une entreprise ajoute le bloc des personnes sous les colonnes ; la modification d'une personne n'a pas ce bloc (`:1492`). Entreprise et personne : la colonne de gauche change de contenu, pas de répartition.

## Critères d'acceptation

1. **Largeur** : le contenu de la fiche porte `sm:max-w-[min(48rem,calc(100%-2rem))]` et **ne porte plus `max-w-lg`** (garde : une classe non préfixée ne gagne jamais contre `sm:max-w-sm`). E2E à 1280 px d'écran : la fenêtre mesure entre 740 et 790 px (et non 384) ; à 700 px d'écran, elle laisse au moins 16 px de marge de chaque côté.
2. **Deux colonnes** (E2E, écran 1280 px) : `form-email` est à gauche de `form-street` (même fenêtre) ; `form-ide` est dans la colonne de gauche, `form-client-number`, `form-payment-terms-days` et `form-payment-terms` dans celle de droite ; `form-street` en haut de la colonne de droite.
3. **Une colonne** (E2E, écran 600 px) : `contact-form-col-identity` et `contact-form-col-address` ont la **même abscisse et la même largeur** ; le haut de la seconde est sous le bas de la première ; aucun défilement horizontal ; le bouton d'enregistrement (`contact-form-submit`) s'atteint par défilement interne. (Les grilles internes, adresse en `grid-cols-3` `:1346`, prénom et nom en `grid-cols-2` `:1207`, gardent plusieurs champs par ligne : aucune abscisse commune des champs n'est exigée.)
4. **Ordre de tabulation** (E2E) : en partant du champ *Type* d'une entreprise en création, des `Tab` successifs, **la raison sociale étant saisie au passage** (en création le bouton, intitulé *Créer*, reste désactivé tant qu'elle est vide), visitent exactement : type, raison sociale, Client, Fournisseur, IDE, e-mail, téléphone, langue, rue, n°, NPA, localité, pays, numéro de client, délai, conditions, *Annuler*, puis `contact-form-submit` (*Créer* en création, *Enregistrer* en modification) ; identique à 600 px. Pour une personne : type, prénom, nom, civilité, Client, Fournisseur, IDE… (la raison sociale n'existe pas). (La croix de fermeture du dialogue se place où le composant la met : hors fiche.)
5. **Vitest** (jsdom, sans mise en page) : l'ordre du DOM des `id` (`form-*`) est celui de l'AC4, chaque champ est dans la colonne de l'AC2 (`closest('[data-testid=...]')`), aucun `tabindex` positif, aucune classe `order-*` dans la fiche (motif `(^|\s)order-`, à frontière de mot : `border-input` le contient ; sonde positive sur une classe `order-first` injectée) ; le conteneur porte `grid-cols-1` **et** `md:grid-cols-2`.
6. **Blocs sous les colonnes** : en modification d'une **entreprise**, `contact-persons-manager` n'est dans aucune des deux colonnes ; absent pour une **personne** et en **création** (sonde positive : présent en modification d'une entreprise).
7. **Régions vives conservées** : à l'ouverture, `contact-duplicate-nearby`, `contact-duplicate-ide` et `contact-conflict-region` sont dans le DOM, vides, chacun dans sa colonne attendue (les deux premiers dans celle de gauche, le troisième sous les colonnes).
8. **99-1 intacte** : tous les tests de `contacts-conflict-page.test.ts` et de `contacts-page.test.ts` passent **sans modification** (hors celui qui, par hasard, ciblerait la classe `max-w-lg`, à prouver par grep).
9. **Autres dialogues** : l'archivage et le conflit d'archivage restent `max-w-sm` (sonde positive sur la fiche, absence sur eux).
10. **Quatre langues** : le formulaire s'affiche en fr-CH, de-CH, it-CH, en-CH sans libellé coupé ni chevauchement à 1280 et à 768 px (captures, recette ; pas de nouvelle clé i18n, `sitesTotal` inchangé).
11. **Manuel** : § T5.

## Tâches

*Tests rouges d'abord, commités rouges, puis le correctif.*

- [x] **T0. Reprise.** Se rebaser sur la tête **finale** de la 99-1 (sa revue n'est pas close : toute remédiation de sa page se reprend avant de déplacer des blocs). Recoupements : § ci-dessous.
- [x] **T1. Tests rouges.** Vitest `contacts-layout-page.test.ts` (neuf, motif de `contacts-conflict-page.test.ts`) : AC 1, 5, 6, 7, 9. E2E `frontend/tests/e2e/contact-form-layout.spec.ts` (neuf) : AC 1 à 4, écran fixé par `page.setViewportSize` (1280 × 900, puis 600 × 900), sélecteurs par `data-testid` ou `id` (garde KF-043 : jamais un libellé traduit). **Sonde positive** avant toute assertion d'absence ; ne pas conclure d'un test jsdom sur une largeur (pas de mise en page : seule l'E2E la prouve).
- [x] **T2. Correctif** (`contacts/+page.svelte`, **balisage seulement**, aucun changement du script) : classe du contenu ; conteneur de grille et deux colonnes ; les blocs de champs **déplacés tels quels**, sans réécriture ; les deux cases reçoivent `data-testid="contact-form-is-client"` et `"contact-form-is-supplier"` (`:1296-1307`, aujourd'hui sans identifiant ; requis par l'AC4, garde KF-043) (les `{@render conflictLine(...)}` suivent leur champ). Un seul module de production : `routes/(app)/contacts`.
- [x] **T3. Propagation** (grep de la valeur) : `max-w-lg` et `sm:max-w` dans `frontend/src` ; tests ou E2E qui supposent la fenêtre étroite ou la position d'un champ (`form-street`, `scrollIntoView`, `contact-form-submit`) dans `frontend/tests/e2e/contact*.spec.ts`, `company-contact-details.spec.ts`, `invoice-contact-tardif.spec.ts`, **`v0174-correctifs.spec.ts`** (#817 : `:264` remplit `#form-street` ; `:330-336` amène l'avis de pays inconnu dans la vue et exige `toBeInViewport({ ratio: 1 })`, à rejouer sous la nouvelle mise en page) ; manuels.
- [x] **T4. Mutations** (chacune nommée, rougit au moins un test nommé) : **M1** `max-w-lg` remis à la place de la classe élargie (AC1) ; **M2** `md:grid-cols-2` devenu `grid-cols-2` (AC3 rouge, AC5) ; **M3** l'IDE passé dans la colonne de droite (AC2, AC4) ; **M4** une colonne rendue avant l'autre par `order-first` (AC4, AC5) ; **M5** `ContactPersonsManager` rentré dans une colonne (AC6) ; **M6** région vive sortie du DOM quand elle est vide (AC7) ; **M7** `overflow-y-auto` retiré (E2E : *Enregistrer* hors d'atteinte à 600 × 500) ; **M8** `min-w-0` retiré des colonnes (E2E : débordement horizontal avec un e-mail long). Restaurer par `git checkout` puis `touch` (binaire périmé).
- [x] **T5. Manuel** (`docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`, § *Création d'un contact*), règles écrites :
  - **R1.** « La fiche s'ouvre dans une fenêtre à \textbf{deux colonnes}~: à gauche l'identité et les coordonnées (type, nom, client ou fournisseur, IDE, e-mail, téléphone, langue), à droite l'adresse et le paiement (adresse, numéro de client, délai et conditions de paiement). »
  - **R2.** « Sur un écran étroit, la fiche passe sur \textbf{une colonne}, dans le même ordre~: la colonne de gauche, puis celle de droite. »
  - **R3.** « La touche \emph{Tab} suit cet ordre~: toute la colonne de gauche, puis celle de droite, puis les personnes de contact, puis les boutons. »
  - **R4.** « Les personnes de contact d'une entreprise enregistrée figurent sous les deux colonnes, sur toute la largeur. »
  - **R5.** « Sur un écran peu haut, la fenêtre défile~: le bouton d'enregistrement et \emph{Annuler} restent atteignables. »
  - Réordonner la liste « Renseigner » sur les deux colonnes ; **reprendre la capture** `contact-nouveau.png` (`\keshscreenshot`, `:10`, aujourd'hui marquée `TODO capture`) ; relire le texte des personnes de contact (`:58-61`) pour la place du bloc. FR seulement (DE, IT, EN viendront plus tard). Aucun PDF commité ; **PDF aplati avant de greper** (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`) pour les passes de revue.
- [x] **T6. Recette visuelle** (thème clair, base de démonstration, données inventées, captures hors dépôt dans `kesh-gate-logs/e99/99-2/`, jointes au Dev Agent Record et au prompt de la revue de code). **Avant et après, en fr-CH et en de-CH** : (1) création d'une entreprise ; (2) création d'une personne ; (3) modification d'une entreprise avec ses personnes de contact ; (4) 600 px, une colonne ; (5) avertissement de nom proche et d'IDE pris, et l'avis de conflit de la 99-1, dans leur colonne ; (6) la ligne de l'avertissement de pays inconnu. À 1280 × 720, noter si la création d'une entreprise défile encore (constat, non critère).
- [x] **T7. Gates** : `npm run check`, `lint-i18n-ownership`, `test:unit`, `build` par `scripts/mem-guard.sh` ; pas de gate Rust ; manuel modifié : `cargo test -p kesh-api --test textes_coherents` ; E2E : les spécifications de contacts de T3 (dont `v0174-correctifs.spec.ts`) puis, au dernier commit de code, la suite complète ; gate complet sur le serveur d'exécution.
- [ ] **T8. Validation** puis revue de code (*Review Iteration Rule*) ; chaque prompt nomme le manuel, PDF compris, et exige les axes exercés et non exercés.

## Notes de version (v0.27.0)

> **Contacts** ([#1985](https://github.com/guycorbaz/kesh/issues/1985)) : la fiche de contact s'ouvre dans une fenêtre plus large, sur deux colonnes, identité et coordonnées d'un côté, adresse et paiement de l'autre ; sur un écran étroit, elle reste sur une colonne.

*Aucune migration ; aucun changement de l'API.*

## Recoupements

- **99-1** (même fichier, `contacts/+page.svelte`) : la 99-2 **déplace** des blocs que la 99-1 a modifiés (`conflictLine` sous chaque champ, région de conflit, avis de refus, `:1499-1545`). Elle ne touche pas au script. La 99-1 est en revue : rebaser sur sa tête finale (T0) ; les tests de la 99-1 sont le filet (AC8).
- **Epic 94 (94-3b)** : `contacts/+page.svelte`, mais les boutons *Précédent/Suivant* et le filtre *Non* de **la liste**, hors du formulaire : pas de ligne commune attendue ; le second arrivé résout.
- **Epic 91 (91-2)** : `ContactPersonsManager.svelte` (fichier distinct, **non modifié ici**) ; la 99-2 n'en change que la place. À dire à l'agent de la 91-2 : le bloc est désormais sur toute la largeur, sous deux colonnes.
- **Epic 98** : `98-5` (formulaire qui dit où corriger) vise les Comptes analytiques ; si son déploiement revient un jour sur le formulaire des contacts, il reprendra cette mise en page. Le gabarit de page (`gabarit-inventory.test.ts`) ne concerne ni les dialogues ni la fiche.
- **Epics 81 à 88 (TVA)** : pas de contacts selon la réponse de l'agent du contributeur du 2026-12-08 ; rien à reconfirmer pour cette story (balisage du formulaire seulement).
- **Catalogues i18n, `sitesTotal`** : inchangés (aucune clé).

## Angles morts assumés

- **Même largeur figée ailleurs** : `products/+page.svelte:737` (`max-w-lg`, donc 384 px) a la même cause ; **hors fiche** (autre écran, à traiter avec #1371 ou par une issue de plus selon Q1).
- **Entre 640 et 767 px** : fenêtre élargie (jamais plus que l'écran moins 2 rem) mais sur une colonne (écrite au manuel, R2).
- **Pas de titres de colonne** : aucune nouvelle clé ; les champs se suffisent. Un titre « Adresse » existe déjà (légende du fieldset).
- **Longueur des colonnes** : la gauche d'une personne est plus courte que la droite ; pas d'équilibrage.
- **Navigateur sans CSS Grid** : hors support.
- **Un nom sans espace très long peut dépasser l'avertissement IDE** (revue P1, L1) : mesuré, le texte de l'avertissement déborde de sa boîte (`scrollWidth` > `clientWidth`) sans toucher l'autre colonne ni le formulaire. Cas rare qui ne fausse ni les comptes ni les données : écrit, non codé. Le cas E2E ne garde que la géométrie de la grille ; `min-w-0` reste.

## Fichiers touchés (prévus)

Production : `frontend/src/routes/(app)/contacts/+page.svelte` (balisage) ; manuel `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`. Tests : `contacts-layout-page.test.ts` (neuf), `frontend/tests/e2e/contact-form-layout.spec.ts` (neuf). **Un seul module de production.** Aucun fichier Rust, aucune migration, aucun catalogue.

## Questions pour Guy

- **Q1. Où porter la largeur ?** L'epic prévoyait de toucher `ui/dialog`. *Recommandation : non, sur la seule fiche (la classe élargie).* Changer le composant partagé changerait la largeur de tous les dialogues (archivage, conflits, confirmations). La fiche des Articles (`products`, 384 px elle aussi) est à part : à élargir avec #1371 ? *Recommandation : oui, dans cette story ou celle de #1371, sans issue de plus, si Guy le demande.*
  Si la réponse est « composant partagé » : tous les dialogues s'élargiraient, l'AC9 tomberait, et chaque dialogue demanderait sa recette visuelle.
- **Q2. L'IDE : à gauche ou à droite ?** Il identifie l'entité (gauche, recommandé, colonnes plus équilibrées), mais sert aussi à la facturation. *Recommandation : à gauche.* Le numéro de client suit les conditions de paiement, à droite.
- **Q3. Les personnes de contact** : sous les deux colonnes, sur toute la largeur (recommandé : leur grille de saisie y est à l'aise), ou dans la colonne de droite ? *Recommandation : sous les colonnes.*
- **Q4. Seuil des deux colonnes** : 768 px d'écran (recommandé). Plus bas, l'adresse serait trop serrée.

**Réponses de Guy, 2026-12-09** : Q1 à Q4, les quatre recommandations sont retenues. **Q1** : la largeur se porte sur la seule fiche (le composant `ui/dialog` n'est pas modifié ; la fiche des Articles reste à part). **Q2** : l'IDE est à gauche. **Q3** : les personnes de contact sont sous les deux colonnes, sur toute la largeur. **Q4** : seuil des deux colonnes à 768 px d'écran (`md:`).

## Dev Agent Record

*Développement du 2026-12-09 (agent de développement, Sonnet 5.5, pour l'orchestrateur), worktree `kesh-99-2`, branche `story/99-2-fiche-contact-deux-colonnes`, partie de la tête de l'Epic 99 (99-1 comprise). Ni Rust, ni migration, ni clé i18n, ni changement de l'API. Réponses de Guy du 2026-12-09 : Q1 à Q4, les quatre recommandations retenues (écrites à la section *Questions pour Guy*).*

### Commits (du plus ancien au plus récent)

| Commit | Contenu |
|---|---|
| `fef1b5b60` | **Rouge** : `contacts-layout-page.test.ts` (11 tests). 8 rouges, 3 verts voulus (sonde positive d'`order-*`, absence de `tabindex`/`order-*`, absence des personnes en création et pour une personne : gardes). Chaque rouge vient de l'absence des colonnes, de l'ordre ancien (IDE après l'adresse) ou de la classe `max-w-lg`. |
| `dceeded3f` | **Rouge** : `contact-form-layout.spec.ts` (7 cas E2E) sur l'ancien build : 6 rouges (384 px au lieu de 740-790 ; e-mail et rue à la même colonne ; `data-testid` des colonnes et des cases absents ; ordre de tabulation ancien), un vert voulu (M7, garde de `overflow-y-auto`). |
| `9e5068744` | **Correctif, dernier commit de code de production** : `contacts/+page.svelte`, balisage seulement. Le test d'archivage de l'AC9 est repris dans le même commit (remontage de la page au lieu de la fermeture par *Annuler*, que jsdom ne voit pas aboutir). |
| `310f0ee2d` | **Dernier commit de code** (E2E seulement, aucun code de production) : le cas de débordement nomme un contact au nom d'un seul tenant (voir écart 3). |
| `4c8e5a3a4` | Manuel (R493 à R497) et capture `contact-nouveau.png`. |

### Ce qui a été fait

- **`+page.svelte`** (seul module de production, `routes/(app)/contacts`) : classe du contenu `max-h-[90vh] overflow-y-auto sm:max-w-[min(48rem,calc(100%-2rem))]` (`max-w-lg` retiré) ; conteneur `grid grid-cols-1 gap-x-6 gap-y-3 md:grid-cols-2` ; deux colonnes `min-w-0 space-y-3` (`contact-form-col-identity`, `contact-form-col-address`) ; le bloc IDE (avec son avertissement `aria-live` et sa ligne de conflit) déplacé tel quel après les cases Client et Fournisseur ; les deux cases reçoivent `data-testid="contact-form-is-client"` et `"contact-form-is-supplier"` ; `ContactPersonsManager`, la région de conflit de la 99-1, les erreurs, la raison du bouton grisé et le pied restent sous les colonnes. Aucun changement du script, ni de `ui/dialog`. L'indentation des blocs déplacés n'est pas reprise (le diff reste lisible avec `-w`).
- **Ordre du DOM = ordre de tabulation**, sans `order-*` ni `tabindex`, à toute largeur.
- **Manuel** (`carnet-d-adresses.tex`, § *Création d'un contact*) : liste « Renseigner » réordonnée gauche puis droite (IDE, e-mail et téléphone, langue, adresse, numéro de client, délai et conditions), R493 (deux colonnes) à R497 (fenêtre qui défile), R496 posée à la note des personnes de contact. Capture `docs/manual/fr/screenshots/contact-nouveau.png` reprise (données inventées) ; le commentaire `TODO capture` est retiré. Aucun PDF commité.

### Écarts à la fiche (déclarés)

1. **Deux puces de plus au manuel que la fiche** : la liste « Renseigner » ne mentionnait ni la langue de correspondance ni le délai de paiement, que R493 cite ; deux puces ajoutées (langue ; délai et conditions fusionnées avec l'ancienne puce *Conditions de paiement*). Numéros R493 à R497, libres sur les 816 refs locales et distantes et sur les worktrees voisins (plus haut marqueur relevé : R492, celui de la 99-1).
2. **R1 coupée en trois phrases** (39 mots dans la fiche, seuil de 25 du langage clair) ; même contenu. R4 est écrite deux fois selon la place : à la note des personnes de contact (R496), pas dans la liste.
3. **M8 n'est pas tuable, et le cas « Géométrie de la grille » garde le résultat, non la classe.** Retirer `min-w-0` des deux colonnes laisse tous les tests verts, **même avec `md:grid-cols-[1fr_1fr]`** (colonnes à minimum automatique) : Tailwind 4 écrit `grid-cols-N` en `repeat(N, minmax(0, 1fr))` et le navigateur coupe les longs mots (vérifié sur build muté, `kesh-gate-logs/s99-2/mut-e2e-M8*.log`). Le `min-w-0` de la fiche est donc une ceinture sans effet mesurable ; le cas E2E (un contact au nom de 201 caractères sans espace, IDE connu, avertissement sous le champ) vérifie que la colonne de gauche ne déborde ni sur celle de droite ni du formulaire. Il n'est plus nommé M8. Le cas du fiche, un e-mail très long, ne prouvait rien non plus (un `input` garde sa largeur) : remplacé.
4. **Test de l'AC9 repris au vert** : fermer la fiche par *Annuler* ne se voit pas aboutir en jsdom (animation de sortie du dialogue) ; le test remonte la page à la place. Même assertions.
5. **Constat demandé (T6)** : à 1280 × 720, la création d'une entreprise remplie **ne défile pas** (fenêtre de 625 px) ; la modification d'une entreprise avec ses personnes défile à 900 px de haut (fenêtre de 880 px environ avec deux personnes), le pied reste atteignable par défilement interne.

### Mutations (T4)

Chacune appliquée à `+page.svelte` (script `kesh-gate-logs/s99-2/mutations.py`), `vitest run` de `contacts-layout-page.test.ts` (M1 à M6) ou build muté puis E2E de la spec (M7, M8), puis `git checkout --` du fichier et `touch`.

| M | Mutation | Tests rougis |
|---|---|---|
| M1 | `max-w-lg` à la place de la classe élargie | 2 Vitest (AC1, AC9 par sa sonde positive) |
| M2 | `md:grid-cols-2` devenu `grid-cols-2` | 1 Vitest (conteneur) |
| M3 | IDE dans la colonne de droite | 4 Vitest (entreprise, personne, création, régions vives) |
| M4 | `order-first` sur la colonne de droite | 1 Vitest (garde `order-*`) |
| M5 | `ContactPersonsManager` rentré dans la colonne de droite | 1 Vitest |
| M6 | région vive de l'IDE sortie du DOM quand elle est vide | 1 Vitest |
| M7 | `overflow-y-auto` retiré | 2 E2E (M7 ; AC3, `contact-form-submit` hors de la vue à 600 px) |
| M8 | `min-w-0` retiré des colonnes ; M8b : et `md:grid-cols-[1fr_1fr]` | **0 : équivalente** (écart 3) |

### Gates (au HEAD `4c8e5a3a4`)

`npm run check` : 0 erreur (30 avertissements préexistants) ; `lint-i18n-ownership` : PASS ; `test:unit` : 427 fichiers, **7501 tests** passés ; `build` : vert. E2E ciblé (`contact-form-layout`, `contacts`, `contact-client-number`, `contact-duplicate-probe`, `contact-persons-delete`, `company-contact-details`, `invoice-contact-tardif`, `v0174-correctifs`) : **36 passés, 2 sautés** (`contacts.spec.ts:145-146`, `test.skip` préexistants), 0 échec ; `v0174-correctifs` (#817, avis de pays inconnu `toBeInViewport({ ratio: 1 })`) vert sous la nouvelle mise en page. Mesure de langage clair (`scripts/langage-clair.py mesure --lignes 1-36`) : aucune phrase neuve au-dessus de 25 mots ; le paragraphe de 8 phrases (ligne 20) et les phrases longues des lignes 18 à 21 sont de l'ancienne rédaction, simplement déplacées. **Non joués** : cargo (dont `textes_coherents`), E2E complet, gate complet (à l'orchestrateur).

### Recette visuelle (T6)

Dossier `kesh-gate-logs/s99-2/` : `avant/`, `apres/`, page `avant-apres.html` (avant et après côte à côte). Mode Guidé, thème clair, données inventées. Création d'une entreprise (1280, 768, 600, et 1280 × 720), création d'une personne, modification d'une entreprise avec ses personnes (1280, 768, 600), modification d'une personne, nom proche et IDE déjà pris, conflit de version de la 99-1, avertissement de pays inconnu ; français pour tous ; allemand pour tout sauf 600 px (la page montre les paires allemandes de la création et de la modification d'une entreprise à 1280 et 768, de la création d'une personne, des avertissements, du conflit et du pays inconnu). Regardées par l'agent : création et modification d'une entreprise à 1280, 768 et 600 px, création d'une personne, avertissements, conflit, pays inconnu, 1280 × 720 (français) ; création d'une entreprise à 1280 px, modification à 768 px et conflit (allemand). Aucun libellé coupé ni chevauchement ; à 600 px une colonne, la fenêtre défile. Les autres vues allemandes sont prises, non regardées une à une.

### File List

- `frontend/src/routes/(app)/contacts/+page.svelte` (balisage)
- `frontend/src/routes/(app)/contacts/contacts-layout-page.test.ts` (neuf)
- `frontend/tests/e2e/contact-form-layout.spec.ts` (neuf)
- `docs/manual/fr/chapitres/utilisateur/carnet-d-adresses.tex`
- `docs/manual/fr/screenshots/contact-nouveau.png` (neuf)
- `_bmad-output/implementation-artifacts/99-2-fiche-contact-deux-colonnes.md`, `99-2-review-prompt-p1.md` (neuf), `sprint-status.yaml`

## Notes de version (rappel)

Inchangées : voir la section *Notes de version (v0.27.0)* plus haut.

## Change Log

- 2026-12-09 — Fiche rédigée (Sonnet 5.5, `bmad-create-story`) ; `Status: drafted` ; prémisses prouvées au code (`+page.svelte:1166`, `dialog-content.svelte:32`) ; quatre questions pour Guy, recommandations écrites ; validation P1 à lancer (`99-2-validation-prompt-p1.md`, Opus).
- 2026-12-09 — Validation P1 (Opus) : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 4 LOW, remédiés en un lot après relecture de chaque prémisse au code (`:1346`, `:1207`, `:1567`, `:1292-1299`, `v0174-correctifs.spec.ts:264,330-336`) : AC3 reformulé sur les deux colonnes (M1) ; bouton *Créer* et raison sociale saisie à l'AC4 (L1) ; `data-testid` des deux cases (L2) ; largeur `min(48rem, 100% - 2rem)` (L3) ; spécification #817 aux tâches T3 et T7 (L4) ; ligne ajoutée à Q1. Validation P2 à lancer (`99-2-validation-prompt-p2.md`, Sonnet).
- 2026-12-09 — **Validation P2** (Sonnet, complète) : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 3 LOW, tous de texte, corrigés par l'orchestrateur et contrôlés par `grep` : lignes des cases (`:1296-1307`), coquille née du remède L3, motif `(^|\s)order-` pour l'AC5 et M4. Classe `sm:max-w-[min(48rem,calc(100%-2rem))]` vérifiée dans la source de tailwind-merge 3.5.0 et de Tailwind 4.2.2. Le prompt de la P2, vidé par `5ecdf459a`, est rétabli. **Validation terminée** (0/0/1/4 Opus, 0/0/0/3 Sonnet). Q1 à Q4 restent à Guy ; le développement attend leurs réponses ou part des recommandations, selon sa décision.
- 2026-12-09 — **Développement** (Sonnet 5.5, `bmad-dev-story`) : Q1 à Q4 tranchées par Guy (recommandations) ; rouges `fef1b5b60` et `dceeded3f`, correctif `9e5068744` (balisage seulement), dernier commit de code `310f0ee2d` (E2E) ; mutations M1 à M7 tuées, M8 équivalente (Tailwind `minmax(0,1fr)`) ; gates frontend verts (7501 tests, check, lint-i18n, build), E2E ciblé 36 passés ; manuel R493 à R497 ; captures `kesh-gate-logs/s99-2/avant-apres.html` ; `Status: review`, revue de code P1 à lancer (`99-2-review-prompt-p1.md`, Opus).
- 2026-12-09 — **Revue de code P1 (Opus)** : 0 CRITICAL / 0 HIGH / 0 MEDIUM / 2 LOW, remédiés en un lot, prémisses relues. **L1** : assertion `scrollWidth <= clientWidth` ajoutée au cas de débordement ; **rouge sur le code de la story** (le texte d'un nom sans espace déborde de l'avertissement IDE, sans toucher l'autre colonne) : cas rare sans effet sur les comptes, assertion retirée, cas renommé « Géométrie de la grille », angle mort écrit (§ *Angles morts assumés*), `min-w-0` gardé. **L2** : AC10, captures it-CH et en-CH (création et modification d'une entreprise, 1280 et 768 px, avant et après) prises, regardées (aucun libellé coupé), ajoutées à `avant-apres.html`. Code de production inchangé : pas de gate frontend ; E2E de la spec : 7 passés. Passe ciblée Sonnet à lancer sur ce seul commit (`99-2-review-prompt-p2-ciblee.md`).
- 2026-12-09 : **passe ciblée P2** (Sonnet, commit `4fa1caf0e`) : 0/0/0/1, un LOW de texte (fiche, ligne 130, « test de débordement » devenu « Géométrie de la grille ») corrigé par l'orchestrateur et contrôlé par `grep`. **Revue terminée** : P1 Opus 0/0/0/2, P2 Sonnet 0/0/0/1.
- 2026-12-09 : **story close**. Gate complet sur idefix à la tête `6e023a8b6` : `gate-ci` 7580 passés, 0 échoué ; frontend vert ; E2E 697 passés, 23 ignorés, 7 échecs, tous de la KF-029 (`mode-expert.spec.ts:26,41`, `onboarding-path-b.spec.ts:65,92`, `onboarding.spec.ts:57,77,150`). Revue : P1 Opus 0/0/0/2, P2 Sonnet ciblée 0/0/0/1.
