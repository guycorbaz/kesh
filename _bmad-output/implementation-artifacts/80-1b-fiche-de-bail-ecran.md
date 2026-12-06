# Story 80-1b : la fiche de bail (écran et chapitre)

Status: ready-for-dev

*Validée (Review Iteration Rule) ; `ready-for-dev`. Q-1 et Q-2 sont tranchées par Guy le 2026-12-05 et reportées ; Q-3 est tranchée par Guy le 2026-12-05 : le locataire est modifiable par le `PUT`, et `LEASE_TENANT_IMMUTABLE` est retiré de la 80-1a. **Cette fiche a été réécrite pour Q-3 le 2026-12-06 (texte seul) : une passe de revalidation est à faire avant le développement.***

Epic : `_bmad-output/planning-artifacts/epic-80-baux-loyers.md`. Issue : **#223** (versant loyers ; elle reste
ouverte après l'epic). Commits : `refs #223`. Née le 2026-12-05 de la **coupe de la 80-1a**, accordée par Guy après
le second recyclage de sa validation (P3, P4). Elle reprend l'écran (ancienne T6), le chapitre « Factures récurrentes »
(ancienne T7), la mutation M15 et la recette visuelle (ancienne T8) de la fiche 80-1a.

## Dépend de

- **80-1a** (`80-1a-fiche-de-bail.md`, la fiche de bail, serveur) : routes `/api/v1/leases`, codes `LEASE_*` et
  leurs `details`, clés d'erreur (23 clés `LEASE_*` par locale (AC-9), plus les deux clés de F18 et les énumérations de `error-account-currency-in-use` et `error-fx-account-revenue-account`) et d'audit des quatre catalogues, protection du compte du loyer (F18). **Les
  décisions F1 à F18 de la 80-1a font foi ici** ; cette fiche ne les répète pas, elle les cite. La 80-1b part de la
  tête de la 80-1a (T5 : gate complet vert, poussée).
- Pour l'instant, la fiche vit dans le même worktree et sur la même branche que la 80-1a
  (`story/80-1a-fiche-de-bail`) ; sa branche propre se crée au moment de son développement.

## Story

En tant que bailleur qui tient ses livres dans Kesh,
je veux voir, créer, modifier, archiver et réactiver mes fiches de bail depuis un écran, et trouver leurs règles au
manuel,
afin de saisir mes baux une fois, puis de laisser le lot du mois (80-2a) préparer les factures de loyer.

## Modules touchés (règle de splitting préventif)

**Deux** : `frontend/…/leases` (domaine neuf : liste, fiche, menu) et `kesh-i18n` (clés `leases-…` de l'écran, quatre
locales). Le manuel n'est pas un module. Les composants partagés (`ContactPicker`, `AccountAutocomplete`) sont
employés **tels quels**, sans modification.

## Critères d'acceptation

### Écran

1. *(Ancienne AC-12 de la 80-1a.)* Domaine `frontend/src/lib/features/leases/` (`leases.api.ts`, `leases.types.ts`,
   `lease-helpers.ts` et ses tests) ; pages `frontend/src/routes/(app)/leases/+page.svelte` (liste),
   `leases/new/+page.svelte` et `leases/[id]/+page.svelte` (fiche) ; **un seul formulaire**,
   `frontend/src/lib/features/leases/LeaseForm.svelte`, que les pages `new` et `[id]` emploient (règle DRY ; clés
   `leases-`) ; entrée **« Factures récurrentes »** au menu (clé `nav-recurring-invoices` aux quatre locales ; `'recurring-invoices'` entre à `FAMILLES_RESOLUES['nav-']` de `i18n-keys.test.ts`, comme les précédents de menu), qui mène à `/leases` ; titre d'onglet « Factures récurrentes » pour `/leases` (`titres-d-onglet.test.ts`) ; titre de page `leases-page-title` (« Factures récurrentes ») et titre de section `leases-section-leases` (« Baux »), aux quatre locales. La section de l'écran et l'entrée du glossaire portent le même libellé, « Garantie de loyer », que le chapitre reprend.
   - **Place au menu** (Q-1, **tranchée par Guy le 2026-12-05** : une entrée « Factures récurrentes », non « Baux ») :
     **aujourd'hui**, le menu (`routes/(app)/+layout.svelte`, l. 107 à `3c4742202`, à relever) range le catalogue
     dans le groupe *Quotidien*, à côté des factures : l'entrée **« Factures récurrentes »** y entre, à côté des
     factures. Dans la **maquette cible** (`gestion/2026-12-05-maquette-menu.html`, réponse A1 approuvée dans son
     principe), elle prend, dans le groupe « Ventes », la place de « Factures récurrentes — à venir ». **Recoupement
     déclaré** : l'epic « Menu, tranche 2 » (release B, vers le 18 décembre) réécrit `+layout.svelte` et précède
     l'Epic 80 ; la 80-1b **reprend `main` avant de toucher le menu** (déclaré aussi au fichier d'epic,
     § *Recoupements*). Le chemin de menu du chapitre est celui **du menu en place au tag**.
   - **Page « Factures récurrentes », un seul onglet** (Q-1) : la page porte le titre « Factures récurrentes » et une
     section **« Baux »** (la liste des baux, puis le lot du mois de la 80-2a). Les onglets « Abonnements » et
     « Cotisations » viendront plus tard, avec le composant d'onglets de la 91-1a : **tant qu'il n'y a qu'un seul
     onglet, aucun composant d'onglets n'est requis** (la 80-1b n'en écrit pas).
   - **Adresses** (variante la plus simple, choisie par l'orchestrateur) : **`/leases`** pour la liste, `/leases/new`
     et `/leases/{id}` pour les fiches ; l'entrée de menu « Factures récurrentes » mène à `/leases`. Pas de
     regroupement sous `/recurring` : il demanderait de déplacer les pages, d'ajouter des redirections et de
     désaligner les adresses de l'écran, de l'API (`/api/v1/leases`), de l'E2E et de la 80-2a, pour un onglet seul ;
     il se fera, s'il y a lieu, avec la 91-1a.
   - **Liste** : locataire, objet, entrée, fin, état (F12), loyer en vigueur ; **tri** : locataire, puis objet (tel
     que la 80-1a le fournit) ; **pas de champ de recherche** et **pas de pagination à l'écran** dans cette version
     (la liste de la 80-1a est bornée à 100 fiches ; au-delà, l'écran n'affiche que ces 100 et le dit par un avis
     sous le tableau, fondé sur `total` si la réponse le porte, sinon sur `items.length == 100`, relevé à T0 dans
     `docs/api-external.md` ; l'angle mort est écrit au manuel) ; case « Afficher les baux archivés » ; le loyer en vigueur d'un bail à venir vaut `null`
     (F12) et s'affiche « — » ;
     bouton « Nouveau bail » (masqué pour Consultation) ; état vide qui explique ce qu'est une fiche de bail.
   - **Fiche**, en sections : *Locataire et objet* (sélecteur de contact actif : le `ContactPicker` **tel quel**, qui liste les contacts
     actifs par nom, comme pour la facture ; le locataire n'a pas à être marqué client, F1 ; libellé de l'objet
     **obligatoire** ; adresse) ;
     *Durée* (entrée, durée indéterminée ou fixe, fin) ; *Loyer* (tableau daté : ajouter,
     retirer une ligne, **sauf la plus ancienne, qui n'a pas de bouton *Retirer*** ; **la ligne la plus ancienne prend toujours la date d'entrée ; si l'on corrige la date d'entrée, cette ligne la suit** (Q-2, **tranchée par Guy le 2026-12-05**)) ;
     *Échéance* (champ texte facultatif, « information seulement », exemple en filigrane « payable d'avance le 1er du
     mois » ; aide : « Kesh date les factures du lot du 1er du mois, quoi que dise ce champ », F10) ;
     *Comptabilisation* (compte du loyer, par `AccountAutocomplete` avec **`requiredAccountType="Revenue"`**, patron de
     `products/+page.svelte` l. 780 : sans lui, le composant proposerait aussi des charges ; TVA — propositions de F6 et
     F7 à la création seulement, F7 par la liste, archivées comprises) ; *Résiliation et adaptation* (préavis, termes, taux de référence, IPC, dernière
     adaptation, avec la mention « information seulement : Kesh ne calcule pas l'adaptation ») ; *Garantie de loyer* (case ;
     les trois champs n'apparaissent que cochée ; mention « aucune écriture ») ; *Remarque*. Aide du premier
     historique : pour un bail ancien, la date d'entrée réelle avec le loyer actuel (F3). Aucun champ d'acompte de
     charges : une aide courte dit que les acomptes de charges se facturent à part, par des factures séparées (F3).
   - **TVA** : le sélecteur affiche les libellés existants des taux (« 0,00 % — Exonéré », clé `product-vat-exempt`) ;
     l'aide « exclue, art. 21 LTVA » est **à côté du sélecteur**, sans renommer le taux (Q-E4, confirmée par Guy le
     2026-12-05) ; **elle ne s'affiche que si le taux choisi est 0,00** (à côté de 8,1 %, elle tromperait). Les
     options se construisent par **`distinctVatRates`** (réutilisé, jamais recopié) ; le libellé du taux passe par
     la clé dynamique du patron de l'article (`i18nMsg(opt.labelKey, …)`), dont le site entre à l'inventaire des
     **sites non résolus** de `i18n-keys.test.ts` (`ATTENDU.sitesNonResolus`, en plus de `sitesTotal`) : le test exige
     qu'un site neuf soit « RÉSOLU ou ÉCRIT comme angle mort, jamais simplement recompté » ; à T0, lire ce test
     (test « l'inventaire des sites non résolus est borné », l. 1892 ; `MOTIFS_DYNAMIQUES`, défini l. 1489) et **écrire ce site comme angle mort assumé** (clés `product-vat-*`, patron de
     l'article). Les libellés d'état de la liste passent par une **table de clés littérales** : un gabarit
     `leases-state-${…}` ferait rougir le test des préfixes dynamiques (l. 1876).
   - **Taux et compte inactifs (H1, défaut qui fausserait les comptes)**. `GET /vat-rates` ne rend que les taux
     actifs et la désactivation d'un taux est douce ; le patron de l'écran des articles (`products/+page.svelte`,
     l. 317-319) remplace en silence un taux enregistré devenu désactivé par la première option. **L'écran des baux ne
     recopie pas ce patron** :
     - **décision de Guy du 2026-12-06 (variante (b) de la 89-7, #1854)** : en **modification**, quand le taux
       enregistré est désactivé (aucun taux actif de même valeur) **et que les taux actifs sont chargés**
       (`vatLoadState === 'ready'`), le champ TVA s'ouvre **vide**, sans option « (désactivé) » ajoutée, avec un avis
       « Le taux de ce bail ({ $rate } %) a été désactivé : choisissez-en un. » ; l'enregistrement **exige un choix**
       parmi les taux actifs (bouton désactivé, ou refus près du champ) ; pendant le chargement ou après un échec de
       chargement, **aucun avis** ; le champ n'est jamais rempli par la première option. **Le serveur refuse toujours
       un taux désactivé, même inchangé** (F14 précisé de la 80-1a) : plus d'historique des taux à charger ;
     - la **liste des baux** marque d'un **« Taux désactivé »**, avec une bulle d'aide, chaque bail dont le taux est
       désactivé (calculé à l'écran contre les taux actifs, seulement à `'ready'`) ; le filtre sur ces baux n'est pas
       dans cette fiche ;
     - à la **création**, si le taux 0,00 n'est pas actif, **rien ne retombe sur 8,10** : le champ reste vide et
       l'enregistrement exige un choix explicite ;
     - le **compte** suit la même règle : comptes chargés **avec les archivés** (`fetchAccounts(true)`, patron de
       l'article, l. 134-139), sans `markInvalid` bloquant, puisque F14 accepte un compte inchangé ;
     - preuve : un test de `lease-helpers` (champ vide, sans remplacement), un test de liste (la marque) et trois
       **mutations** (le taux désactivé est remplacé par la première option ; la marque de la liste retirée ;
       l'obligation de choisir retirée : le test rougit chaque fois), nommés au Change Log.
   - **Modification et fiche archivée (M3)**. **Tous les paramètres du bail restent modifiables après l'ajout**
     (décision de Guy du 2026-12-05) : dates, loyers, compte, TVA, échéance, garantie, préavis, termes, remarque et
     le reste, par le `PUT` de la 80-1a (corps entier, F4, F14, F15 ; **vérifié : le `PUT` ne refuse que la fiche archivée, `LEASE_ARCHIVED`** ;
     `LEASE_TENANT_IMMUTABLE` est retiré de la 80-1a). **Le locataire aussi est modifiable** (décision de Guy du
     2026-12-05, Q-3 : un couple se sépare et l'un reprend le bail). En modification : le **locataire s'affiche dans le
     même sélecteur qu'à la création**, pré-rempli ; `contactId` est envoyé tel quel, et le serveur ne le contrôle que
     **s'il change** (`LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED`) : un locataire archivé depuis, inchangé, ne se
     perd donc pas (cas E2E « modifier une fiche dont le contact a été archivé »), et le changer pour un autre
     est possible. Les factures déjà émises restent au nom de l'ancien locataire. Une **fiche
     archivée ne se modifie pas** (F11) : elle s'affiche en lecture seule, avec le seul bouton « Réactiver ».
     **Décocher la garantie vide les trois champs** de la garantie ; ils ne sont pas envoyés, pour ne pas provoquer
     `LEASE_DEPOSIT_INCONSISTENT` sur des champs invisibles. Les lignes de l'historique se **trient par date au chargement** (la plus ancienne vaut toujours l'entrée, Q-2) et
     s'envoient **dans l'ordre affiché** (`rentIndex` suit la position dans la liste envoyée, 80-1a AC-9).
   - Boutons « Archiver » (avec confirmation : « Le lot du mois ignorera ce bail. ») et « Réactiver ».
   - Bouton d'enregistrement **verrouillé pendant l'envoi** ; **avertissement non bloquant** de doublon (F16), **à la création seulement** ; en
     modification, la fiche éditée est exclue de la comparaison (sinon elle s'avertirait elle-même, même contact,
     même objet, active). **Lecture de la liste (L7)** : le formulaire charge `GET /leases?includeArchived=true&limit=100`
     pour F7 (compte proposé, archivées comprises) et F16 ; à la création, **le compte proposé par F7 n'est pas
     proposé s'il est connu inactif** (le serveur le refuserait ; un refus survenu malgré tout s'affiche près du
     compte).
   - **Refus du serveur → place à l'écran (M4)**, table close, codée dans `lease-helpers.ts` et testée ; **les noms de champs sont ceux de la liste des noms JSON de la
     80-1a (AC-9), relevée à T0 dans `docs/api-external.md`**, jamais ceux de cette table seule ; un `details`
     inattendu ou un `field` inconnu retombe sur le message général :

     | Refus | Ce que fournit la 80-1a | Place à l'écran |
     |---|---|---|
     | `LEASE_END_BEFORE_START`, `LEASE_FIXED_TERM_WITHOUT_END` | `details.field` : `endDate` | près de « Fin » |
     | `LEASE_DEPOSIT_INCONSISTENT` | `details.field` : `depositHeld` | près de la case de garantie |
     | `LEASE_ACCOUNT_INVALID` (six raisons, sept clés de message) | `details.field` : `rentAccountId`, et la raison | près du compte du loyer |
     | `LEASE_AMOUNT_INVALID`, `LEASE_RENT_DATE_DUPLICATE`, `LEASE_RENT_AFTER_END`, `LEASE_FIRST_RENT_NOT_AT_START` | `details.field` : `rentAmount` ou `validFrom`, et `details.rentIndex` | près de la ligne désignée |
     | `LEASE_RENTS_EMPTY`, `LEASE_RENTS_TOO_MANY` | `field: "rents"` | près du tableau |
     | `LEASE_FIELD_INVALID` | `details.field` : `objectLabel`, `objectAddress`, `dueTerms`, `terminationTerms`, `noticeMonths`, `referenceRate`, `cpiAtSignature`, `depositAmount`, `depositBank`, `remark` (noms JSON fixés par la 80-1a, AC-9) | près du champ dont le nom JSON égale `details.field` |
     | `LEASE_VAT_RATE_INVALID` | `details.field` : `vatRate` | près de la TVA |
     | `LEASE_TENANT_INVALID`, `LEASE_TENANT_ARCHIVED` | aucun `details` | près du locataire |
     | `LEASE_ARCHIVED` (409 sur `PUT` et sur archivage), `LEASE_NOT_ARCHIVED` (409 sur réactivation) | aucun champ | bandeau, puis rechargement de la fiche |
     | `OPTIMISTIC_LOCK_CONFLICT` (409 du verrou) | aucun champ | bandeau qui propose de recharger (traité comme à l'article) |
     | `VALIDATION_ERROR` générique (montant illisible, etc.) | rien | message général |
     | `field` inconnu | — | message général (repli) |
   - **Contrôle avant l'envoi (L7)** : l'écran **ne contrôle pas** « fin avant l'entrée » avant l'envoi ; le refus est
     celui du serveur, et l'E2E vérifie ce message-là. Le verrou du bouton se teste en retardant la réponse
     (`page.route`).
   - **Consultation** : fiche en lecture seule, sans boutons d'écriture ; ouvrant `/leases/new` par son URL, il est
     **renvoyé à la liste** (L11).
   - **Accessibilité (M7)** : `<label for>` et `id` pour `ContactPicker` et `AccountAutocomplete` (sans la propriété
     `id`, le label ne se lie à rien : précédent de la Story 16-2b) ; `describedBy` pour les aides (TVA « exclue »,
     échéance « information seulement », compte vide de F7, acomptes de charges) ; `aria-invalid` et
     `aria-describedby` vers le message de refus près des champs de la fiche ; `AccountAutocomplete` a déjà
     `describedBy` (rendu en `aria-describedby`) : on lui passe l'id du message de refus, joint à celui de l'aide de
     F7 ; **angle mort assumé, réduit** : `AccountAutocomplete` n'offre pas `aria-invalid` sans `markInvalid` (que H1
     interdit de rendre bloquant), et `ContactPicker` n'offre ni `describedBy` ni état invalide ; on ne les modifie
     pas : le message de refus, placé près du champ, est annoncé (`role="alert"`) ; nom accessible par ligne de l'historique
     (« Loyer, ligne 2 ») et bouton « Retirer » avec `aria-label` ; focus du dialogue d'archivage ; avertissement de
     doublon annoncé (`role="status"`).
   - **Composants et utilitaires existants réutilisés** (aucun composant dupliqué) : `ContactPicker` et
     `AccountAutocomplete` (tels quels), la bulle d'information `lib/features/reports/AccountInfo.svelte`
     (déjà employée par `InvoiceForm`), et, pour les montants et dates au format suisse, les **utilitaires** de
     `lib/shared/utils/` : `number-input.ts`, `amount-ambiguity.ts`, `swiss-date.ts` (ce ne sont pas des composants).
   - **`lease-helpers.ts` et ses tests (M6)** : (a) choix du compte proposé de F7 : `createdAt` le plus récent, à
     égalité l'`id` le plus grand, archivées comprises ; (b) détection de doublon de F16 : même contact, objet
     comparé sans les blancs de tête et de fin et sans la casse, fiches actives seulement ; (c) première ligne qui
     suit l'entrée (M15) ; (d) la table refus → place ci-dessus, **qui énumère les dix-sept codes `LEASE_*`** : chacun a sa place, un code ou un
   `field` absent de la table retombe sur le message général ; **le test est écrit contre la liste des noms JSON de la
   80-1a relevée à T0 dans `docs/api-external.md`, jamais contre la table de l'écran seule** (sinon ses deux côtés
   sortent de la même source et il est vrai par construction) ; (e) la règle d'H1 (taux et compte inactifs).
2. *(Ancienne AC-13, part de l'écran.)* **i18n** : toutes les chaînes de l'écran dans les quatre catalogues
   (`kesh-i18n/locales/*/messages.ftl`), un repli par clé ; les clés utilisées sous `features/leases/` portent le
   préfixe **`leases-`** (`lint-i18n-ownership.js`) ; les codes d'erreur (23 clés `LEASE_*` par locale (AC-9), dont sept pour les raisons de `LEASE_ACCOUNT_INVALID`, plus les deux clés de F18 et les énumérations de `error-account-currency-in-use` et `error-fx-account-revenue-account`) et l'audit ont déjà
   leurs clés (80-1a, AC-9 et AC-13) ;
   `sitesTotal` de `i18n-keys.test.ts` recompté ; `npm run lint-i18n-ownership` vert.

### Manuel

3. *(Ancienne AC-14 de la 80-1a, part du chapitre neuf ; F18 aux chapitres existants est restée à la 80-1a, AC-15.)*
   **Chapitre neuf « Factures récurrentes »** (Q-1), `docs/manual/fr/chapitres/utilisateur/factures-recurrentes.tex`, inclus par `user-manual.tex` après la
   facturation, rédigé selon `docs/manual/guide-de-redaction.md` et le fichier de l'Epic 77 (§ *Contrôle commun*).
   **Sa ligne `utilisateur/factures-recurrentes` s'ajoute à `docs/manual/chapitres.txt` juste après
   `utilisateur/facturation`** (la garde G29 (i) exige l'ordre des `\input`), **et il ne porte qu'un seul
   `\section`, « Factures récurrentes »** (garde G29 (c), dont l'expression ne compte que `\section{` : les
   `\subsection{` ne la touchent pas), **avec une `\subsection` « Baux et loyers »** que les futurs onglets compléteront. Exigences du langage clair, toutes à cocher :
   - sections en trois parties (`\keshconcept`, `\keshmiseenoeuvre`, `\keshregles`) encadrées par
     `\keshdebuttroisparties` et `\keshfintroisparties` (guide §5) ; étiquette `\label{sec:factures-recurrentes}` (et `\label{sec:baux-et-loyers}` à la sous-section) ; marqueurs
     `% R###` ;
   - les trois mesures `python3 -I scripts/langage-clair.py mesure|glossaire|structure … --label sec:factures-recurrentes` (puis, si l'outil mesure une sous-section, `--label sec:baux-et-loyers`),
     lancées **avant le commit** ;
   - les éléments d'écran nommés par leur **libellé exact du catalogue fr-CH**, en italique (guide §8) ; le chemin de
     menu est celui du menu en place au tag ;
   - le chapitre ajouté à la liste des chapitres mesurés (D16), **si cette liste existe à T0** (la 77-1c la pose) ;
     sinon, le noter au Change Log ;
   - **glossaire** : « Bail », « Fiche de bail », « Loyer », « Locataire » et « Garantie de loyer » sont des notions
     neuves : une entrée `\keshterme` chacune au glossaire (`annexes.tex`) et à `docs/i18n-glossaire.md`, ou une raison
     écrite, au Change Log, de ne pas en ajouter (guide §4) ;
   - gardes de `textes_coherents.rs` : G2, G4-bis, G4-ter, G12, G18, G18-bis, G19, G20, G22, G23, G25, G26, G27.
   Renvoi de `facturation.tex` vers ce chapitre pour un loyer : la phrase (l. 895 à `3c4742202`, qui dit encore « est
   la mise en demeure » tant que la T5 de la 80-1a ne l'a pas corrigée) se **relève à T0, après la 80-1a**, et le
   renvoi s'écrit « pour un loyer, voir le chapitre Factures récurrentes, section Baux et loyers ». Il dit **chaque règle visible** de la fiche :
   - ce qu'est une fiche de bail, et qu'un nouveau locataire demande une nouvelle fiche (F1) ; que le locataire n'a
     pas à être marqué client et que la liste de choix présente les contacts actifs par nom (F1) ;
   - en une phrase, avec renvoi au plan comptable : qu'un compte désigné par un bail ne devient ni compte de
     regroupement, ni compte en devise étrangère, ni compte de gains ou de pertes de change ; qu'un compte de gains ou
     de pertes de change ne devient pas compte du loyer ; et, pour libérer le compte d'un bail archivé, la marche :
     réactiver la fiche, changer son compte, l'archiver de nouveau (F18) ;
   - les dates et leurs refus (F2) ; l'historique daté du loyer, la règle du montant en vigueur, la première ligne à
     la date d'entrée, une date par ligne, aucune ligne après la fin (F3) ; qu'une facture émise ne change pas quand on
     modifie l'historique (F4) ; **une fiche archivée ne se modifie pas** (F11) ; **le libellé de l'objet est
     obligatoire** ; **l'angle mort de F16** : au-delà de 100 fiches, l'avertissement de doublon peut ne pas voir un
     doublon (sans effet sur les comptes) ; l'écran n'affiche pas plus de 100 fiches et n'a pas de recherche ;
   - **les acomptes de charges ne figurent pas sur la fiche** : ils se facturent à part, par des factures séparées
     (F3 ; décision de Guy du 2026-12-05) ;
   - le compte du loyer : ses six refus (introuvable, archivé, pas un compte de produit, non imputable, en devise
     étrangère, compte de gains ou de pertes de change) (F5) ; la TVA à 0 % proposée, son libellé « Exonéré » et
     l'aide « exclue » (F6) ; la proposition du compte de la fiche la plus récente, et qu'aucun compte n'est créé :
     créer soi-même un compte « Produits des loyers » (F7) ;
   - l'échéance : notée pour information, elle ne change pas la date ni l'échéance des factures du lot, datées du 1er
     du mois (F10, B4) ;
   - archiver, réactiver, pourquoi on ne recrée pas une fiche archivée (F11) ; les états et le loyer affiché d'un
     bail terminé (F12) ; qui peut faire quoi, clé d'API en lecture seule comprise (F13) ; ce qui se contrôle à la
     création et à la modification, et le contact archivé (F14) ; l'avertissement de doublon (F16) ; l'adresse
     complète du locataire qu'exige le PDF de la facture (F17) ;
   - **les règles d'écran d'AC-1** : le taux de TVA désactivé n'est pas conservé : le champ s'ouvre vide
     avec un avis et le choix d'un taux actif est exigé (décision de Guy du 2026-12-06) ; la liste marque les baux à
     taux désactivé ; à la création, sans taux 0,00 actif, aucun taux n'est proposé et le choix est exigé ;
     le compte archivé reste affiché en modification ; le locataire se change en modification (Q-3) ; décocher
     la garantie vide les trois champs ; une modification concurrente rend le bandeau qui propose de recharger
     (`OPTIMISTIC_LOCK_CONFLICT`) ; l'écran n'affiche pas plus de 100 fiches ; l'avertissement de doublon vaut à la
     création seulement ; un utilisateur Consultation est renvoyé à la liste depuis `/leases/new` ;
   - **les informations de F8 et F9** et leurs bornes : préavis de 0 à 24 mois, taux de référence de 0 à 20 % à deux
     décimales au plus, garantie décochée avec un montant, une banque ou une date refusée, montant de la garantie de 0
     à 1 000 000 000 ;
   - **trois règles d'écran de plus** : aucun compte n'est proposé si celui de la fiche la plus récente est inactif ;
     le loyer d'un bail à venir s'affiche « — » ; le montant de la garantie a deux décimales au plus ;
   - **les bornes** : loyer > 0, d'au plus 1 000 000 000 à deux décimales, 120 lignes d'historique au plus,
     longueurs (objet 255, adresse 500, échéance 255, termes 255, IPC 64, banque 255, remarque 2000). *Pas de phrase
     sur une fiche « d'une autre société »* : c'est une règle d'API, déjà au guide de l'API (80-1a, AC-11), et la
     garde G18 la rejetterait (motif `MULTI_SOCIETE`) ;
   - **cas d'usage** : un **bail ancien** se saisit avec sa date d'entrée réelle et le loyer actuel (F3) ; une ligne
     datée **un 15** ne s'applique qu'au mois suivant, le lot prenant la valeur au 1er du mois ; un **loyer nul** est
     refusé : pour un mois offert, on corrige le brouillon ;
   - **les phrases « hors sujet » de l'analyse des loyers** :
     - *garantie* : pour un logement ou un local commercial, une garantie en espèces se dépose sur un compte au nom
       du locataire (art. 257e CO) et n'entre pas dans les livres du bailleur ; Kesh la note sans écriture ; une
       garantie que le bailleur détient lui-même (par exemple pour une place de parc louée seule) va sur un compte de
       passif, jamais en produit ;
     - *adaptation du loyer* (IPC, art. 269b CO ; taux de référence) : Kesh ne la calcule pas et ne produit pas la
       formule officielle (art. 269d CO) ; on ajoute à l'historique une ligne datée du jour d'effet ;
     - *rappels* : le rappel de niveau 3 de Kesh **n'est pas** la mise en demeure de l'art. 257d CO (délai de
       30 jours au moins, menace de résiliation, envoi séparé à chacun des époux, art. 266n CO) ; **le modèle
       d'e-mail par défaut du niveau 3 (« Nous vous mettons en demeure… », cité mot pour mot, guide §8) n'a pas
       l'effet de l'avis de l'art. 257d CO** ; des frais de rappel ne se réclament au locataire que si le bail les prévoit, et Kesh en
       pose par défaut aux niveaux 2 et 3 (20 et 40 CHF), à ajuster par un administrateur sous *Paramètres* → *Rappels débiteurs* (libellés exacts du catalogue fr-CH, comme
       `facturation.tex` l. 895) si le bail ne les prévoit pas ;
     - *résiliation* : poser une date de fin dans Kesh ne résilie pas le bail (formule officielle, art. 266l CO) ;
     - *colocation* : une fiche a un seul locataire, celui de la QR-facture ; pour des colocataires solidaires, un
       contact « A et B » ; Kesh ne répartit pas le loyer ;
     - *TVA* : un loyer de logement est exclu (art. 21 al. 2 ch. 21 LTVA) ; une place de parc louée seule peut être
       imposable pour un bailleur assujetti ;
     - *prorata* (Q-E2, tranchée par Guy le 2026-12-05) : Kesh ne calcule pas un mois partiel ; le
       brouillon du premier ou du dernier mois se corrige avant validation. (Dev Notes : la phrase se retire avec la
       80-2c.)
   - **Gardes du texte** : G18 ; G25 (jamais le mot « projet » : « compte analytique ») ; G26 (aucun nom
     d'entreprise ni de logiciel tiers) ; les gardes G4-bis (aucun numéro de compte absent des plans livrés) et G4-ter (forme « NNNN Nom »),
     par exemple 3400 ou 2030 : « Produits des loyers » s'écrit sans numéro). La **note en tête du manuel** qui liste
     les chapitres réécrits (Epic 77) se met à jour si elle existe.
   - **Contrôle** : chaque règle de F1 à F18, des AC-7 et AC-9 de la 80-1a **et d'AC-1 (règles d'écran)** se retrouve au chapitre (liste de
     contrôle au Change Log, règle → phrase) ; grep des sites sur le `.tex` et sur le PDF aplati
     (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' ' | sed "s/’/'/g"`).

### Tests rouges d'abord, et mutation

4. **Tests rouges** écrits et commités avant le code (un commit « test rouge ») : les tests de `lease-helpers.ts`, et
   l'E2E Playwright `frontend/tests/e2e/leases.spec.ts` : créer une fiche avec deux lignes d'historique, une échéance
   et une garantie, la relire, modifier le loyer par une ligne neuve, archiver, afficher les archivés, réactiver ; un
   refus « fin avant l'entrée » (message du serveur, L7) affiché près du champ ; le bouton d'enregistrement verrouillé
   pendant l'envoi (réponse retardée par `page.route`) ; Consultation en lecture seule ; **création d'une seconde
   fiche** qui reprend le compte de la première (F7), déclenche l'avertissement de doublon (F16) et propose la TVA
   à 0 % ; **modification d'une fiche dont le contact a été archivé** ; modification d'une fiche dont le taux de TVA
   a été désactivé (H1 : le taux enregistré reste affiché et envoyé) ; **le test crée son propre taux**
   (`POST /vat-rates`, rôle Administrateur), s'en sert pour le bail, puis le désactive : il ne touche à aucun taux
   semé, pour ne pas faire rougir les autres specs qui partagent la société. **La valeur du taux est unique** (par
   exemple 5,55, absente de tout taux semé, actif ou non : `validate_vat_rate` juge par valeur et `distinctVatRates`
   fusionne les doublons, le test ne prouverait sinon rien) et `validFrom` ou la valeur sont **propres à chaque
   exécution** (contrainte `uq_vat_rates_company_rate_valid_from`, `20260428000001_vat_rates.sql` l. 26). Les tests de `lease-helpers.ts` sont ceux de
   l'AC-1 (a à e).
5. **Mutations** (copie, mutation, `touch`, test, restauration, `touch`) ; un test nommé au Change Log doit rougir
   à chacune :
   - **M15** (numéro de la 80-1a, gardé) : l'écran n'envoie plus la date d'entrée comme date de la première ligne
     après un changement d'entrée (Q-2, tranchée) ;
   - **H1** : le taux de TVA enregistré mais désactivé est remplacé par la première option ; **M-liste** : la marque
    « Taux désactivé » de la liste des baux retirée ; **M-choix** : l'obligation de choisir un taux retirée.

### Recette visuelle

6. *(Ancienne AC-18 de la 80-1a.)* Captures sur une base de démonstration (thème clair), jointes au Dev Agent Record
   et au prompt de la revue de code, rangées dans `kesh-gate-logs/e80/80-1b/` (comme la 80-1a, `e80/80-1a/`) : liste vide ; liste avec un bail en cours,
   un à venir, un terminé ; liste avec les archivés ; fiche neuve avec les propositions (TVA 0 % et son aide, compte
   vide et aide ; puis compte repris d'une fiche existante) ; échéance notée ; garantie décochée puis cochée ;
   historique à deux lignes ; refus « fin avant l'entrée », « compte de gains de change » (qu'`AccountAutocomplete`
   propose : tout compte de produit actif, imputable et en CHF, dont le compte de gains de change désigné dans les
   paramètres de change, s'il est un compte de produit),
   « contact archivé », « compte non imputable », « taux de TVA refusé » ; le 409 du verrou avec son invite à recharger ; l'avertissement de
   doublon (F16) ; confirmation d'archivage ; fiche archivée avec « Réactiver » ; fiche vue par Consultation ; liste
   vue par Consultation ; fiche dont le taux de TVA a été désactivé (H1). **Les états « contact archivé », « compte
   non imputable » et « taux de TVA refusé » ne se produisent pas depuis l'écran seul** (`AccountAutocomplete` ne
   propose que des comptes actifs, imputables, de produit et en CHF, et les sélecteurs ne listent que des actifs ;
   le compte de gains de change, lui, se choisit directement) : on les obtient par un **second onglet** qui archive le contact, ou
   désactive le compte ou le taux, entre le chargement et l'enregistrement. Conditions : « taux de TVA refusé » peut se
   produire à la création et à toute modification (le serveur refuse toujours un taux désactivé, F14 précisé le 2026-12-06) ; « compte non imputable » par un
   second onglet n'est possible que sur un compte qu'aucun bail ne désigne (F18 refuse d'en faire un compte de
   regroupement). Rien sur la base du NAS.

## Tâches

- [ ] **T0** — reprise : tête de la 80-1a (T5 vert, poussée) ; branche propre de la story ; numéros de ligne
  relevés (`+layout.svelte`, `facturation.tex`) ; l'écran se branche sur les codes, `details` et **noms JSON** réellement livrés par
  la 80-1a (`docs/api-external.md`) ; relever si `GET /leases/{id}` porte `contact.name` (la 80-1a ne le garantit pas) :
  à défaut, l'écran lit le contact, archivé compris, pour le nom du locataire présélectionné en modification ; relever la forme de la réponse
  de la liste (`total` ou non) ; rejouer la place au menu contre le menu en place (l'epic « Menu, tranche 2 » réécrit
  `+layout.svelte`).
- [ ] **T1** — tests rouges de l'écran (AC-4), commit. - [ ] **T2** — écran, menu, i18n de l'écran (AC-1, AC-2), commit.
- [ ] **T3** — chapitre « Factures récurrentes » (section « Baux et loyers ») et renvoi de `facturation.tex` (AC-3), liste de contrôle au Change Log ; **citations légales vérifiées sur fedlex à la rédaction** (art. 257d, 257e, 266l,
  266n, 269b, 269d CO ; art. 21 LTVA) ; citation du modèle d'e-mail du niveau 3 grepée contre
  `email_template_defaults.rs` (l'issue en attente de la 80-1a doit le changer) ; glossaire ;
  `make fr` dans `docs/manual/` pour vérifier la compilation, PDF non commités ; commit.
- [ ] **T4** — mutations M15 et H1 (AC-5), recette visuelle (AC-6).
- [ ] **T5** — gates complets (CLAUDE.md § Test Locally First : Rust, frontend, E2E complet sous
  `LANG=fr_CH.UTF-8`), base remise à zéro avant ; Dev Agent Record ; push.

## Dev Notes

- **Aucun code serveur** : un manque de l'API découvert ici se traite dans la 80-1a si elle n'est pas close, sinon par
  une issue, jamais en passant.
- **Rien sur la base du NAS ; `~/kesh/` en lecture seule.** Bases de test : `kesh_<clé>` (docs/testing.md).
- **Défaut voisin de H1 : l'écran des articles** change en silence le taux d'un article dont le taux a été désactivé
  (`products/+page.svelte`, l. 317-319). Il est tracé par l'issue **#1854**, déjà ouverte ; sa priorité relève de
  l'orchestrateur. La 80-1b ne le corrige pas (module des articles) et ne recopie pas son patron.
- **Taille estimée : une journée et demie de travail d'agent**, sans découpage (deux modules, pas de recyclage) :
  trois pages et un formulaire de huit sections, 60 à 90 clés × 4 locales, l'E2E, les mutations, une vingtaine de
  captures, un chapitre complet de F1 à F18 mesuré au langage clair. Couper le chapitre irait contre la règle
  « toute règle visible s'écrit au manuel ».
- **Phrases qui décrivent le lot de la 80-2a (L9)** : la confirmation d'archivage (« Le lot du mois ignorera ce
  bail. »), l'aide de l'échéance (« Kesh date les factures du lot du 1er du mois »), la ligne datée un 15 et
  l'échéance du 1er décrivent un lot que la **80-2a** livrera. Si la 80-2a sort de l'epic, ces phrases deviennent
  des promesses fausses : elles se retirent alors dans la même fiche de sortie.
- **Menu et 80-1b** : reprendre `main` avant de toucher `+layout.svelte` (recoupement avec « Menu, tranche 2 »).

## Questions à Guy

- **Q-1 — Place de l'entrée de menu. Tranchée par Guy le 2026-12-05** : une entrée **« Factures récurrentes »**, non
  « Baux », dans le groupe de facturation (*Quotidien* aujourd'hui, « Ventes » dans le menu cible, à la place de
  « Factures récurrentes — à venir »). La page s'ouvre sur un seul onglet « Baux » ; « Abonnements » et
  « Cotisations » viendront avec la 91-1a. Adresses : `/leases` gardée (AC-1).
- **Q-2 — Date de la première ligne de l'historique. Tranchée par Guy le 2026-12-05** : variante simple. La ligne la
  plus ancienne prend toujours la date d'entrée et n'a pas de bouton *Retirer* ; si l'on corrige la date d'entrée,
  cette ligne suit. M15 se garde. Tous les autres paramètres du bail restent modifiables (AC-1).
- **Q-3 — Le locataire d'un bail est-il modifiable ? Tranchée par Guy le 2026-12-05 : oui.** Un couple loue, se
  sépare, et l'un reprend le bail : la même fiche. Le `PUT` de la 80-1a accepte `contactId` (F1, F14 de la 80-1a),
  `LEASE_TENANT_IMMUTABLE` est retiré, et les factures déjà émises restent au nom de l'ancien locataire.

## Notes de version

- **Nouveau : la fiche de bail à l'écran.** Le menu « Factures récurrentes » (section « Baux ») tient, pour chaque locataire et chaque objet loué, le
  loyer avec son historique daté, le compte, la TVA, la durée, l'échéance, le préavis, la garantie (pour information)
  et une remarque. Les acomptes de charges se facturent à part.

## Change Log

- 2026-12-05 — fiche créée (Opus 5.5) à la coupe de la 80-1a accordée par Guy, avec les décisions de Guy du même
  jour (acomptes de charges hors de la fiche, échéance notée, prorata en 80-2c, Q-E3 et Q-E4 confirmées) ; statut
  `backlog` ; validation à lancer (première passe complète, jamais ciblée).
- 2026-12-05 — Validation P1 (Opus) 0/1/8/13, remédiée ; M1 et L10 à Guy (Q-1 et Q-2, § *Questions à Guy*). H1,
  M2 à M8, L1 à L9 et L11 à L13 appliqués ; défaut voisin de H1 sur l'écran des articles : #1854.

- 2026-12-05 — **Validation P2 (Sonnet) 0/0/3/9, remédiée ; recyclage, variante simple : `clientsFirst` retiré**
  (Opus 5.5), en un seul lot ; rapport : `kesh-gate-logs/e80/80-1b/validation-P2.md`. Motif : « clients d'abord » était
  un choix de l'orchestrateur, que Guy n'a pas décidé, retiré au premier recyclage ; le `ContactPicker` s'emploie tel
  quel (tri par nom) ; F1 de la 80-1a corrigé de même (son Change Log le note).
  - **M1** `clientsFirst` retiré de la fiche (modules, AC-1, AC-3, T1) et du fichier d'epic. **M2** deux lignes
    `LEASE_FIELD_INVALID` et `LEASE_VAT_RATE_INVALID` à la table, test (d) sur les dix-sept codes. **M3** règles
    d'écran ajoutées à la liste d'AC-3 et au contrôle.
  - **L1** doublon à la création seulement ; **L2** « compte de gains de change » se choisit directement (AC-6) ;
    **L3** angle mort assumé, `ContactPicker` et `AccountAutocomplete` non modifiés (AC-1) ; **L4** l'E2E crée son
    propre taux (AC-4) ; **L5** D16 sous condition (AC-3) ; **L6** prorata au présent (AC-3) ; **L7** lecture de la
    liste écrite (AC-1) ; **L8** « — » et tri de l'historique par date (AC-1) ; **L9** renvoi de `facturation.tex`
    nommé, à relever à T0 (AC-3).

- 2026-12-05 — Validation P3 (Opus) 0/0/2/15, remédiée ; M1 corrigé à la source (noms JSON fixés dans la 80-1a).
  M2 : phrase sur la garantie réécrite (art. 257e CO, à vérifier sur fedlex à T3) ; L1 à L15 appliqués (L15 dans la
  80-1a).

- 2026-12-05 — **Validation P4 (Sonnet) 0/0/0/7 ; LOW de texte corrigés (Opus 5.5)** ; rapport :
  `kesh-gate-logs/e80/80-1b/validation-P4.md`. **L1** G4-bis et G4-ter distinguées (AC-3) ; **L2** section et glossaire
  portent « Garantie de loyer » (AC-1, AC-3) ; **L3** `'leases'` à `FAMILLES_RESOLUES['nav-']` (AC-1) ; **L4** emplacement
  des deux tests corrigé (AC-1) ; **L5** avis de liste fondé sur `total`, à défaut `items.length == 100`, relevé à T0 ;
  **L6** test d'API des noms JSON ajouté à la liste des tests de la 80-1a (son Change Log le note ; elle reste
  `ready-for-dev`) ; **L7** la place au menu se rejoue à T0 contre le menu en place, la boucle se clôt. Détail : le
  libellé d'un taux désactivé vient de `GET /vat-rates?history=true`, à défaut de la valeur seule (T2).
- 2026-12-05 — **Validation terminée** : P1 Opus 0/1/8/13, P2 Sonnet 0/0/3/9 (recyclage, `clientsFirst` retiré), P3 Opus
  0/0/2/15 (M1 corrigé à la source dans la 80-1a), P4 Sonnet 0/0/0/7 ; LOW de texte de la P4 corrigés et vérifiés par
  grep, sans passe de plus : validation terminée. Statut `ready-for-dev`.
- 2026-12-05 — **Décisions de Guy du 2026-12-05 (Q-1, Q-2) reportées ; passe ciblée à suivre** (Opus 5.5). Q-1 : entrée
  « Factures récurrentes », page à un seul onglet « Baux », adresses `/leases` gardées (variante simple, AC-1) ; clés
  `nav-recurring-invoices`, `leases-page-title`, `leases-section-leases` et `FAMILLES_RESOLUES['nav-']` ; chapitre
  « Factures récurrentes » (une `\section`, une `\subsection` « Baux et loyers », `chapitres.txt`, étiquettes et
  mesures, AC-3). Q-2 : variante simple ; tous les autres paramètres modifiables (vérifié au `PUT` de la 80-1a) ;
  Q-3 (locataire immuable) ouverte à Guy. Statut `ready-for-dev`.
- 2026-12-06 — **Q-3 propagée (locataire modifiable, `LEASE_TENANT_IMMUTABLE` retiré)** (Opus 5.5, texte seul, venu de
  la revue de code P1 de la 80-1a, LOW-5) : l. 5, AC modification, table des refus, liste des cas, Q-3. Le sélecteur du locataire est
  actif en modification. **Une passe de revalidation est à faire** (cas E2E et tests de l'écran à reprendre) ; statut
  `ready-for-dev` maintenu jusque-là (refs #223).
- 2026-12-06 — **Terme aligné sur la 89-7 et #882** : l'état d'un taux de TVA désactivé s'écrit « (désactivé) » (option,
  avis, manuel), non « inactif » ; texte de la fiche seul, aucune règle changée (refs #223).
- 2026-12-06 — **Décision de Guy (2026-12-06), variante (b) de la 89-7 (#1854)** : le taux de TVA désactivé d'un bail
  n'est plus conservé à l'écran ; le champ s'ouvre **vide** avec un avis, le choix d'un taux actif est exigé, la liste
  des baux porte la marque « Taux désactivé » (bulle d'aide), le filtre en est exclu. Le serveur de la 80-1a refuse
  toujours un taux désactivé, même inchangé (F14 de la 80-1a précisé, son Change Log). Plus d'historique des taux à
  charger (T2). Texte de la fiche seul ; les tests et mutations nommés (champ vide, marque, obligation) sont à écrire
  au développement (refs #223).

## Dev Agent Record

### Agent Model Used

### Debug Log References

### Completion Notes List

### File List
