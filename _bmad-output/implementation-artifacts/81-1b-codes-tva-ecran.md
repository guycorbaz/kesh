# Story tva1-1b : Codes TVA, écran, textes, manuel

Status: done

<!-- Fille de tva1-1 (découpe du 2026-12-03, règle de splitting préventif). Fiche autonome ; la mère
     `81-1-codes-tva.md` reste pour l'historique, statut `split`. -->

**Epic** : TVA-1 (fichier `_bmad-output/planning-artifacts/epic-81-codes-tva.md`). **Branche** :
`story/tva1-1b-codes-tva-ecran`, partie de `epic/tva-1-codes` **après la fusion de tva1-1a dans la branche de
l'epic**. **Issue** : refs #394 (le `closes` est porté par la PR de l'epic). **Migration** : non. **Dépend de** :
tva1-1a (API `/api/v1/vat-codes`, jeu suisse, clés de libellé `vat-code-std-…`). **Bloque** : tva1-3 (écran
*Paramètres → TVA* voisin, mêmes fichiers `settings/` et catalogues).

**Modules touchés (cinq, borne respectée)** : `frontend`, `kesh-i18n` (messages de l'écran, bloc propre), manuels
(`docs/manual/fr/*.tex`, sans PDF) ; plus deux fichiers de tests seuls, sans code de production : le test G1 de `kesh-db`
(`vat_rates.rs`, AC-3) et les gardes croisées de `crates/kesh-api/tests/textes_coherents.rs` (miroir des règles de
l'écran, AC-1, et tables de libellés, AC-2 ; lectures seules de fichiers du frontend).
**Aucune migration, aucune route.**

**Correspondance avec la mère `81-1-codes-tva.md`** : AC-16 mère → AC-1 ici ; AC-17 mère (messages de l'écran) →
AC-2 ici (les libellés du jeu sont à tva1-1a AC-18) ; AC-18 mère (manuels, test G1) → AC-3 ici (volet
`api-external.md` à tva1-1a AC-17) ; AC-20 mère → AC-4 ici.

## Story

En tant qu'**administrateur d'une société assujettie à la TVA**,
je veux **un écran *Paramètres → Codes TVA*** où je vois les codes, les complète, les désactive et installe le jeu
suisse d'un geste, et **un manuel qui me l'explique**,
afin d'**exploiter sans l'API** le référentiel que tva1-1a a posé (les trois régimes à 0 % distincts, #394).

**Ce que cette story ne fait pas** : aucune route ni règle de validation nouvelle (tout vient de tva1-1a) ; aucun
réglage par année (tva1-3) ; aucun code posé sur une ligne (tva1-4, tva1-5).

## Contexte

*Code TVA, `kind`, `form_box`, `rate_category`, méthodes, codes employés* : voir tva1-1a (Contexte, AC-2, AC-4,
AC-11). Principe : *un code n'est pas un taux* ; le code dit ce qu'est l'opération pour le formulaire, le taux en
découle à la date par la catégorie datée de `vat_rates`. L'écran n'invente aucune règle : il propose genre, chiffre et
catégorie selon la table de l'AC-4 de tva1-1a et montre le message du serveur à chaque refus.

## Acceptance Criteria

### Écran, textes

**AC-1 — Écran *Paramètres → Codes TVA*.** *(AC-16 de la mère.)* Route `frontend/src/routes/(app)/settings/vat-codes/`, réservée à
l'Administrateur (patron `settings/vat-rates/+page.ts`), feature `frontend/src/lib/features/vat-codes/` (types, client API, règles,
validation). La page *Paramètres* porte une carte « Codes TVA » avec *Gérer*, à côté de la carte « Taux de TVA »
(`settings/+page.svelte:1267-1275`) ; **contrairement à celle-ci, qui s'affiche à tous les rôles et mène un Comptable à
une redirection, la carte « Codes TVA » n'est montrée qu'à l'Administrateur** (`{#if isAdmin}`, patron de la section
*E-mail d'essai*, `:1294-1301` ; test de `settings-page.test.ts` : carte présente pour un Administrateur, absente pour un
Comptable). **Source des données** : une seule lecture `GET /vat-codes?includeInactive=true` au chargement et après chaque
mutation ; la case *Afficher les codes inactifs* filtre côté client (les cibles d'équivalence et les marques « employé »
se lisent sur la liste complète). L'écran :
- liste les codes groupés par genre, dans l'ordre du serveur (Ventes, Impôt préalable, Acquisitions, Hors champ,
  Corrections) : code, libellé, chiffre du formulaire (ou « selon le taux » quand `formBox` est nul), catégorie de taux,
  méthodes, part déductible, état ; case *Afficher les codes inactifs*. **Libellé** : `i18nMsg(label, label)` (patron de
  `settings/vat-rates/+page.svelte:63`), écrit **une seule fois**, dans une fonction de la feature qu'emploient la liste et
  le préremplissage du dialogue ; ce site unique, dont la clé vient d'une colonne, s'ajoute à l'inventaire des sites non
  résolus de la garde i18n (AC-2) ;
- crée et modifie un code dans un dialogue dont les champs sont : code (16 caractères au plus), libellé (128 au plus),
  genre, chiffre du formulaire, catégorie de taux, méthodes (cases à cocher, au moins une), **part déductible** (champ
  proposé pour les seuls genres `purchase` et `acquisition`, 0 à 100, deux décimales au plus, virgule ou point lus, envoyée
  en chaîne **au point décimal** — `Decimal::from_str` du serveur ne lit pas la virgule ; 100 sinon ; **le champ se lit par
  `decimalOf`** de `lib/shared/utils/number-input.ts` (#1761, patron `vat-rates.validate.ts`) : Svelte 5 lie un
  `<input type="number">` à un nombre, `null` si le champ est vidé, et `Number(null)` vaut 0 ; un champ **vidé est refusé**
  (`required`) pour `purchase` et `acquisition`, jamais enregistré à 0 % ; la virgule devient point **après** `decimalOf`,
  puis le texte est jugé par `^\d+(\.\d{1,2})?$` et la plage 0 à 100 ; cas de Vitest : nombre lié, `null`, virgule, trois
  décimales, 100.01), **état actif** (coché
  à la création) et équivalences. Code et libellé sont rognés avant le contrôle de longueur, comme au serveur (`analyser`,
  `trim`). **Règles proposées** : chiffres admis,
  présence ou absence de la catégorie, selon le tableau de l'AC-4 de tva1-1a, recopié dans un module `vat-codes.rules.ts`
  (une entrée par ligne : genre, chiffre — **ou aucun**, pour la vente imposable dont le chiffre suit le taux —, catégorie
  `required`/`forbidden`). **La table est le miroir exact du serveur, 200 compris** ; elle est **gardée contre dérive** par
  une garde de `crates/kesh-api/tests/textes_coherents.rs` (patron G24, voisine de la garde des tables de libellés de
  l'AC-2, **un seul extracteur** pour les deux) qui lit ce fichier et l'égale à `VatCodeKind::form_boxes()` et à
  `valider_code` pour chaque couple genre-chiffre, **le couple « vente, aucun chiffre » compris**, dans les deux sens.
  L'extracteur échoue fort, comme celui de G24 (`cles_de_la_table_des_reason`) : déclaration en début de ligne, toute
  ligne du bloc qui n'est pas une entrée est une erreur, bloc introuvable, non fermé ou vide est une erreur — jamais un
  ensemble vide muet ; témoins rouges dans un test de l'extracteur. L'extracteur est **un seul, paramétré par la
  déclaration et le motif d'entrée** (table des règles, tables de libellés) ; la constante `CHIFFRES_NON_PROPOSES`, d'une
  autre forme (liste sur une ligne), se lit par un motif unique de la même famille qui échoue aussi fort. Les gardes
  s'appellent G31 (miroir des règles) et G32 (tables de libellés) — G28 et G29 sur la branche jusqu'à la reprise de
  l'epic du 2026-12-05, qui les a renumérotées à la suite de G28 (81-3), G29 (manuels coupés) et G30 (vitrine du
  README, v0.24.1). Le serveur reste l'autorité : un refus montre son
  message (AC-1 dernier point). **Part déductible** : les genres qui la portent (`purchase`, `acquisition`) sont une
  constante nommée `GENRES_A_PART_DEDUCTIBLE` du même module (liste sur une ligne, lue comme `CHIFFRES_NON_PROPOSES`),
  que G31 égale, dans les deux sens, aux genres pour lesquels `valider_code` admet une part de 50 (champs par ailleurs
  valides) — la règle n'est pas écrite en dur dans le dialogue. **Chiffres proposés** : tous ceux de la table pour le genre, **sauf ceux d'une constante
  nommée `CHIFFRES_NON_PROPOSES = [200]`** (total calculé par le décompte, qu'aucune ligne ne porte : AC-6 de tva1-1a ;
  C-1b-1), que la garde exige incluse dans `form_boxes()` ; le serveur continue d'admettre 200 (point tracé, C-1b-1).
  **Valeur courante** : le dialogue d'un code existant montre toujours son chiffre et sa catégorie, même non proposés
  (200 posé par l'API, catégorie disparue de la liste). **Catégories proposées** : celles que porte `GET /vat-rates?history=true`
  (`listVatRates(true)`, patron de l'écran des taux), sans doublon, **sans `exempt`** (comparaison insensible à la casse,
  comme `est_categorie_refusee`), libellées par `vat-category-<catégorie>` avec la catégorie pour repli. ⚠️ **Ce gabarit
  ne s'écrit nulle part sous `src/lib/features/`** : `lint-i18n-ownership.js` extrait aussi les gabarits entre accents
  graves (`i18nMsg(\`vat-category-…\`, …)`) et, pour un dossier à tiret (`vat-codes`, `vat-rates`), n'admet que les clés
  qui commencent par son nom (`keyBelongsToFeature`). L'assistant partagé (AC-2) vit donc **hors de `lib/features/`**
  (`frontend/src/lib/shared/utils/vat-category-label.ts`), et l'écran des taux l'emploie aussi ; aucune entrée nouvelle à
  `KNOWN_VIOLATIONS` (`VatPurchaseAssistant.svelte`, qui écrit le même gabarit sous une entrée existante de la dette #30,
  n'est pas touché : module hors périmètre). **Aucun relais local neuf** (`msg(key, …)` défini dans le fichier : la
  cardinalité `relais: 6` de `i18n-keys.test.ts` ne bouge pas) — les fichiers neufs appellent `i18nMsg` directement,
  patron de l'écran des taux ; **aucun cache ni store de module** : l'état est celui de la page (aucun appel à ajouter
  dans `auth.svelte.ts`, que `resetVatRatesCache` oblige pour le cache des taux) ;
- **libellé d'un code du jeu** : le champ est prérempli par le texte résolu de la clé ; à l'enregistrement, **un champ non
  modifié renvoie la clé d'origine** (`label` reçu du serveur), un champ modifié le texte libre saisi. Il en va de même
  de tout enregistrement sans dialogue (désactivation, réactivation) : le `PUT` renvoie les valeurs reçues telles quelles
  (`label` brut, `deductiblePct` en chaîne, `methods`, `equivalences`, `version`), sans retraduire ni normaliser ;
- **équivalences** (une par méthode que le code ne couvre pas) : candidats = codes **actifs**, valides pour la méthode,
  autres que le code lui-même, groupés par genre (celui du code en premier ; C-1b-2) ; **les équivalences déjà portées
  sont renvoyées telles quelles au `PUT`**, y compris celles dont la cible a été désactivée depuis (marquées
  « inactif », conservables ou retirables ; le serveur ne refuse que les équivalences **neuves** vers un code inactif,
  C-1a-rp1-3) ; cocher une méthode pour laquelle une équivalence existe **retire cette équivalence** (le serveur refuse
  « le code est déjà valide pour la méthode ») ;
- les champs figés d'un code employé (`inUse`) — genre, chiffre, catégorie, méthodes — sont en lecture seule, avec la
  raison ; code, libellé, part déductible, état et équivalences restent modifiables ;
- désactive et réactive (`PUT` plein, ci-dessus) ; supprime un code sans emploi, après confirmation, par
  `DELETE /vat-codes/{id}` **avec le corps `{ version }`** (`apiClient.delete(url, { version })`, patron
  `features/api-keys/api-keys.api.ts:42`) ; le bouton *Supprimer* n'est pas offert pour un code employé ;
- offre *Installer le jeu suisse* (`POST /vat-codes/swiss-set`, sans corps) : un dialogue de confirmation dit, en termes
  généraux, que l'action ajoute les codes et les taux 2018-2023 qui manquent sans rien modifier (tva1-1a n'a pas de route
  d'aperçu : la liste exacte ne se connaît qu'après), puis le compte rendu détaillé de la route (`codesInstalled`,
  `codesSkipped` : listes de codes ; `ratesInstalled` : `{ category, validFrom }` ; `ratesSkipped` : `{ category,
  validFrom, reason }` avec `reason` `exists` « déjà présent » ou `overlap` « un taux actif de la catégorie couvre déjà
  la période » — tva1-1a AC-8), puis recharge la liste ;
- montre le message du serveur à chaque refus (400, 409 `VAT_CODE_DUPLICATE`, `VAT_CODE_IN_USE`), et recharge au
  conflit de version (`OPTIMISTIC_LOCK_CONFLICT`) comme au `404` d'un code supprimé entre-temps (`PUT` et `DELETE` rendent
  `DbError::NotFound` pour un code absent ou d'une autre société). Les `400 VALIDATION_ERROR` du serveur sont en français littéral
  préfixé du champ (`kind : …`, C-1a-dev-4) : la validation de l'écran, traduite, les devance (code, libellé, longueurs,
  genre, méthodes, déductible, règles du tableau) ; le message du serveur ne s'affiche que pour ce qu'elle ne couvre pas ;
- **identifiants de test** (`data-testid`, exigés par l'AC-4 : la garde `e2e-selecteurs-traduits` refuse
  `getByText`, `getByLabel`, `getByRole(…, { name })` figés sur du français), au préfixe `vat-codes-` sauf la carte :
  lien *Gérer* de la carte `settings-vat-codes-manage-link` (patron `settings-vat-rates-manage-link`,
  `settings/+page.svelte:1270`) ; sur la page, la case des inactifs, le bouton *Installer le jeu suisse*, sa
  confirmation, le compte rendu et ses quatre listes, le bouton de création ; par ligne (suffixée du code), la ligne,
  *Modifier*, *Supprimer* ; dans le dialogue, chaque champ (code, libellé, genre, chiffre, catégorie, chaque méthode,
  part déductible, état, chaque équivalence), la raison des champs figés, le message d'erreur, *Enregistrer* ; la
  confirmation de suppression.

**AC-2 — Messages de l'écran.** Clés i18n des quatre locales (`crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`),
dans un bloc propre à la story, **distinct** du bloc des libellés du jeu de tva1-1a (`vat-code-std-…`) : genres, méthodes,
chiffres du formulaire (libellés d'après l'objet des chiffres de l'eCH-0217, `droit-tva.md` § 9.2), intitulés, boutons,
avis et messages de l'écran, dont les deux raisons du compte rendu (`exists`, `overlap`). **Toutes les clés neuves
portent le préfixe `vat-codes-`** : la garde `lint-i18n-ownership` n'admet, dans `features/vat-codes/`, que les clés qui
commencent par le nom du dossier. Chaque repli Svelte égale la valeur `fr-CH` de sa clé, une clé n'ayant qu'un repli
(gardes `i18n-repli-divergent-actif`, `i18n-un-repli-par-cle`, `i18n-entrees-a-variables`, `i18n-libelle-en-dur`, toutes de
`npm run test:unit`). **Gardes d'inventaire de `i18n-keys.test.ts`, à tenir à jour en même temps** (chacune rougit
d'elle-même, relevé noté au Dev Agent Record) : `sitesTotal` **recompté** depuis la source, **`sitesNonResolus`** (+1 :
le libellé du code, clé portée par la donnée), et, pour chaque famille de clés construite par gabarit (genre, méthode,
chiffre du formulaire, catégorie), soit une table littérale dans un module de la feature (patron
`manual-statement-reason-label.ts`) entrée à `MOTIFS_DYNAMIQUES`, `CARDINALITES` et `SITES_GABARIT_ATTENDUS` (et
`sitesGabarit` relevé), avec **une garde croisée Rust** égalant la table aux ensembles fermés du serveur
(`VatCodeKind::ALL`, `VatMethod::ALL`, les chiffres admis — **200 compris**, qu'un code posé par l'API peut porter et que
la liste affiche ; patron G24, `textes_coherents.rs:2602`, même fichier et même extracteur que la garde du miroir des
règles de l'AC-1) — ou des clés écrites une à une en littéral, sans gabarit. **Les deux raisons du compte rendu**
(`exists`, `overlap`) sont de cette seconde sorte : `RateSkipReason` (`kesh-db`, `repositories/vat_codes.rs:324`) n'a pas
d'`ALL` et la story ne touche pas la production de `kesh-db` ; deux clés littérales, choisies par un `if`, un cas de
Vitest par raison, aucune famille de gabarit (C-1b-8). **Les valeurs du serveur qui portent un trait bas** (`net_tax_rate`,
`flat_rate`) sont écrites dans la table avec leur suffixe de clé à tirets (`net-tax-rate`, `flat-rate`), comme G24
(`too_long` → `too-long`). **Titres** : `i18n-keys.test.ts` nomme les nombres dans ses titres (« les 10 préfixes dynamiques
sont déclarés, et leurs 12 sites confrontés », `:1804`) et dans les commentaires de ses tables (« Les 10 préfixes
dynamiques », `:1391` ; « Les 12 sites de gabarit », `:1582`, avec leur ligne d'historique) : les mettre à jour avec
`sitesGabarit`. **Angle mort nommé et épinglé à
la ligne** : `ANGLE_MORT_CLE_EN_COLONNE` (`i18n-keys.test.ts:1474`) vaut `routes/(app)/settings/vat-rates/+page.svelte:63` ;
le retrait de `categoryLabel` (`:56-59`) décale `rateLabel` de quelques lignes, et le test « le troisième ensemble ouvert
est nommé » (`:1792`) rougit : relever la ligne **après** le retrait, par la garde (`releve.nonResolus`), la noter dans
le commentaire historique des décalages de la constante (`:52` → … → `:63`), et nommer de même le site neuf du libellé
de code (`vat-codes`, quatrième ensemble ouvert : colonne libre). La catégorie réutilise `vat-category-`
(déjà inventorié, `MOTIFS_DYNAMIQUES` et `CARDINALITES` inchangés) par **un assistant partagé** placé dans
`frontend/src/lib/shared/utils/` (hors de `lib/features/`, AC-1 : garde d'appartenance), qu'emploient cet écran et
`settings/vat-rates/+page.svelte` (`categoryLabel`, `:57-59`, retiré de la page) : l'entrée de cette page à
`SITES_GABARIT_ATTENDUS` (`i18n-keys.test.ts:1600`) est remplacée par celle de l'assistant (remplacement : **net zéro** pour `sitesGabarit`, qui ne monte que des familles neuves ci-dessus, relevé par la garde) (DRY). **Le repli Svelte du nombre de tables de
l'export est déjà fait par tva1-1a** (`export/+page.svelte:76`, « 33 tables », C-1a-dev-1, que `vocabulaire-analytique.test.ts`
impose avec le catalogue) : cette story n'y touche pas. `npm run lint-i18n-ownership` vert. *(Volet « messages » de
l'AC-17 de la mère.)*

### Manuel

**AC-3 — Manuel et test G1.** *(Volet manuel de l'AC-18 de la mère ; le volet `docs/api-external.md` est à tva1-1a.)*
- `docs/manual/fr/user-manual.tex` : une section *Codes TVA* (ce qu'est un code, différence avec un taux, les trois
  régimes à 0 % et leur code — exonéré, 220 ; exclu, 230 ; hors champ, 900 et 910 —, le jeu suisse et son installation,
  la règle des codes employés), et la mention des taux 2018-2023 installés avec le jeu ; renvoi depuis la ligne
  `\textbf{Taux TVA}` (`:1704`), qui garde ses quatre taux en vigueur sur la même ligne (G1 les y cherche) ; la section
  neuve **n'écrit pas** le repère `\textbf{Taux TVA}` (G1 prend la **première** ligne qui le porte, `vat_rates.rs:392-395`), ni le second repère de G1, `\textbf{TVA due} : la TVA facturée` (`user-manual.tex:5071`, même règle, ses quatre taux en vigueur).
  Les trois régimes y sont présentés comme ceux que la seule catégorie à 0 % confondait (#394), non comme les seuls
  chiffres sans impôt : 221, 225 et 280 le sont aussi, et le manuel les nomme parmi les réglages de départ ci-dessous. **Le manuel ne dit comme règle de droit que ce que le jeu et la conception établissent** :
  les méthodes de validité des codes du jeu (Q-1-2) et le contenu des codes 205, 221, 225, 280 (C-1-27) y sont donnés
  pour des **réglages de départ que l'administrateur peut modifier**, « à confirmer avec votre fiduciaire », non pour la
  lecture de la loi ; aucun renvoi à un article de loi qui ne figure pas aux libellés du jeu ; aucun nom de logiciel
  ou d'entreprise tiers (garde G26) et « compte analytique » (G25) s'il y est question d'analytique ;
- **les passages que tva1-1a a rendus faux ou incomplets** en installant le jeu à l'onboarding et à la démonstration
  (`onboarding.rs:1216-1245`, `kesh-seed/src/lib.rs:431-443` ; tva1-1a renvoie « le reste des manuels » à cette story),
  inventoriés à `080f869f3` et corrigés **sans citer de taux 2018-2023 hors du passage de G1** :
  `user-manual.tex:230` (la démonstration : « les quatre taux de TVA suisses » — s'y ajoutent le jeu de codes et les taux
  2018-2023), `:256` (la mise en place de l'onboarding : réglages, taux, exercice — et le jeu de codes), `:424-425`
  (*Paramètres* : « les taux de TVA » — et, pour les administrateurs, les codes TVA), `:5578-5583` (entrées d'audit de la
  finalisation : s'y ajoute *Jeu suisse de codes TVA installé*), `:5590-5591` (« le chargement des données de
  démonstration s'inscrit en une seule entrée » : il est désormais précédé de l'entrée *Jeu suisse de codes TVA installé*,
  `trace_swiss_set_in_tx` avant `installation.demo_seeded`), `:5593-5594` (« le nombre de taux de TVA créés » de cette
  entrée ne compte que les quatre taux de 2024 — `kesh-seed/src/lib.rs:432-434` ; codes et taux 2018-2023 sont au détail
  de l'entrée *Jeu suisse de codes TVA installé*, sans citer les taux) ; `admin-manual.tex:1780` (rôle Administrateur : « taux de
  TVA » — et codes TVA), `:3667` (routes d'administration fermées aux clés d'API : « taux de TVA » — et les mutations des
  codes TVA, montées dans `admin_routes`, `routes/vat_codes.rs:7-8`), `:1730` (la réinitialisation vide « taux, réglages » : elle vide aussi les codes TVA : `reset_cleared_tables`
  (`crates/kesh-db/src/backup.rs:299`) dérive de la liste canonique, qui porte `vat_codes` (`:126`) ; la configuration de production qui suit
  réinstalle le jeu, `onboarding.rs:1216`). Un grep de « taux de TVA » et de « quatre taux » sur les deux `.tex`, relevé au Dev Agent Record,
  confirme l'inventaire à l'étape 0 ;
- `docs/manual/fr/admin-manual.tex` : **pas de section « Passer à la 0.x »** (le numéro de la release est inconnu avant
  le tag : C-1a-dev-7 ; elle s'écrit à la préparation de la release, comme les autres sections de ce genre). La story
  ajoute **un paragraphe sans numéro de version** à la sous-section *Configuration de la company via l'onboarding*
  (`\label{sec:onboarding-config}`, `:1720`), après sa liste des étapes : *les sociétés existantes n'ont pas de code TVA après la mise à jour ; un administrateur installe le jeu
  suisse par* Paramètres → Codes TVA → Installer le jeu suisse *(les sociétés neuves et la démonstration l'ont d'office)* ;
  la sauvegarde d'avant la mise à jour reste exigée, par un renvoi à *Lire le numéro de version*
  (`\ref{sec:lire-numero-version}`, `:2819-2823`, qui la dit déjà pour toute migration), non recopiée ;
- le test **G1** `le_manuel_cite_les_taux_poses_par_kesh` (`crates/kesh-db/src/repositories/vat_rates.rs:387-419`),
  qui refuse aujourd'hui toute mention de 2.5 / 3.7 / 7.7 dans un manuel (expression `perimes`, `:406`), est adapté : il
  admet ces taux sur les seules lignes du passage qui les présente comme taux 2018-2023. **Le passage est un bloc
  marqué**, au patron de `bloc_marque` de G23 (`textes_coherents.rs:2430`) : deux lignes de commentaire TeX
  `% taux-2018-2023:debut` et `% taux-2018-2023:fin` dans `user-manual.tex`, le texte courant — retours à la ligne
  compris, un taux peut s'écrire sur une autre ligne que le repère — entre elles ; G1 ne lit ce bloc que dans `user-manual.tex` : les autres `.tex` de `docs/manual/fr` se jugent sans retrait, sans marqueur exigé, et refusent donc tout taux 2018-2023 ; G1 (qui ne peut importer une fonction
  de `kesh-api`) en retire ce bloc avant d'appliquer `perimes`, **échoue** si un marqueur manque, s'il n'est pas fermé ou
  si le bloc est vide, et exige que ce bloc cite les trois taux non nuls de
  `kesh_core::accounting::vat_codes::TAUX_SUISSES_2018_2023` (AC-7 de tva1-1a ; `kesh-db` dépend de `kesh-core`) **sous la
  forme que rend `forme_latex(rate_centiemes)`** (`vat_rates.rs:366`, `7.7\%`, graphie de la ligne `:1704`), recherchée
  dans le bloc ; toute autre occurrence reste refusée. **Ordre** : (1) écrire le passage du manuel, G1 d'origine **rouge** sur le taux cité ;
  (2) adapter G1, **vert** ; (3) preuve que l'adaptation garde : retirer provisoirement du passage un des trois taux, puis
  citer 7.7 hors du bloc, retirer un marqueur, G1 **rouge** les trois fois (mutations jouées, non commitées, relevé au
  Dev Agent Record).
  ⚠️ Ce fichier est dans `kesh-db` : **nextest complète** obligatoire (consignes communes) ;
- **aucun PDF** commité (régénérés à la release).

### Recette

**AC-4 — Tests et recette visuelle.** *(AC-20 de la mère.)*
- E2E Playwright neuve `frontend/tests/e2e/vat-codes.spec.ts` (`describe` en mode série — `test.describe.configure({ mode: 'serial' })`, patron `backup-schedule.spec.ts:44` : les étapes se suivent sur un même état, ce que `vat-rates.spec.ts` ne fait pas —, `seedTestState('with-company')`
  en `beforeAll`, patron `vat-rates.spec.ts:21-23`) : la société du préréglage `with-company` **ne porte pas** le jeu
  (`seed_accounting_company`, C-1-18 de tva1-1a) et ses quatre taux sont ceux de 2024 ; la spec l'installe d'abord par le
  bouton *Installer le jeu suisse* (compte rendu : **vingt et un codes installés, aucun ignoré, quatre taux installés**),
  puis l'écran liste les vingt et un codes ; créer un code, le modifier, le désactiver, le supprimer ; un refus (code en
  double) affiché ; **un code employé** (créer `X1`, vente à la catégorie normale, méthode effective, avec l'équivalence
  `flat_rate` vers `220`, valide pour les trois méthodes : `220` devient employé) : le dialogue de `220` montre ses
  champs figés en lecture seule, et sa ligne n'offre pas *Supprimer* ; **sélecteurs par `data-testid`**, jamais par un
  libellé traduit : la garde `e2e-selecteurs-traduits.test.ts` (`npm run test:unit`, allowlist décroissante) refuse un
  `getByText`, `getByRole(…, { name })` ou `has-text` neuf figé sur du français — les identifiants se posent dans la
  page et le dialogue (AC-1) ; *Installer le jeu suisse* après suppression de `VN` : **`VN` installé, vingt codes
  ignorés, aucun taux installé, quatre taux ignorés, raison `exists`** ; un Comptable (`createUser(page, 'Comptable')`,
  `helpers/api-fixtures.ts:37`) est redirigé et ne voit pas la carte de *Paramètres*. Les specs `vat-rates.spec.ts` et
  `vat-rates-form.spec.ts` restent vertes (AC-12 de tva1-1a).
- Vitest : client API (dont le `DELETE` avec corps, et le `PUT` qui renvoie le `label` brut), validation du formulaire
  (règles de l'AC-4 côté écran), page (libellé : clé résolue, texte libre, champ non modifié renvoyant la clé ;
  équivalence d'une cible inactive conservée ; méthode cochée retirant l'équivalence), carte de *Paramètres*.
- **Captures d'écran** (thème clair), sur une base de démonstration, jointes au Dev Agent Record et au prompt de la
  revue de code, hors dépôt (`kesh-gate-logs/epic-tva/tva1/tva11b/captures/`) : la carte de *Paramètres* ; la liste
  (actifs, puis inactifs affichés) ; le dialogue de création, genre `sale` puis `purchase` (part déductible
  visible) ; un refus ; le dialogue d'un code employé (champs figés) ; la confirmation de suppression ; le dialogue
  *Installer le jeu suisse* et son compte rendu — sur la démonstration, qui porte déjà le jeu, après suppression d'un
  code du jeu sans emploi (le compte rendu montre alors un code installé, et les autres ignorés).


## Tasks / Subtasks

Tests d'abord à chaque tâche (rouge constaté, puis vert).

- [x] **T0 — Étape 0** : tva1-1a fusionnée dans la branche de l'epic (elle l'est) ; relire au code chaque ligne citée
  par cette fiche (relevées au code de `080f869f3`, apport de tva1-1a compris) ; écart déclaré au Change Log, ligne lue
  citée.
- [x] **T1 — Écran** (AC-1, AC-2) : Vitest (client, validation, page, carte), puis feature, règles et leur garde
  (`textes_coherents.rs`, témoins rouges de l'extracteur d'abord), route, carte de *Paramètres*, clés i18n ×4, gardes d'inventaire de `i18n-keys.test.ts` (relevé de chacune
  au Dev Agent Record).
- [x] **T2 — Manuel et test G1** (AC-3) : passage du manuel (G1 d'origine rouge), G1 adapté (vert), mutations de
  preuve, puis le reste des manuels.
- [x] **T3 — E2E et captures** (AC-4).
- [x] **T4 — Gates** (consignes communes) : nextest **complète** (le test G1 est dans `kesh-db`), gate frontend, E2E
  partiel (`vat-codes.spec.ts`, `vat-rates*.spec.ts`) ; ne déclarer que ce qui a tourné, avec ses chiffres.

## Dev Notes

### L'existant, lu au code (`080f869f3`)

- **Écran des taux** : `frontend/src/routes/(app)/settings/vat-rates/` (`+page.ts` : redirection d'un non-administrateur ;
  `+page.svelte`, 456 lignes, patron du CRUD groupé par catégorie), feature `frontend/src/lib/features/vat-rates/`.
- **Carte de *Paramètres*** : `settings/+page.svelte:1267-1275` (carte « Taux de TVA », non limitée à l'Administrateur) ; section réservée à l'Administrateur prise pour patron : `:1294-1301`.
- **Test G1** : `crates/kesh-db/src/repositories/vat_rates.rs:387-419` (expression des taux périmés `:406`, refus `:414-416`).
- **API à consommer** (tva1-1a AC-10) : `GET/POST /vat-codes`, `PUT/DELETE /vat-codes/{id}`,
  `POST /vat-codes/swiss-set` ; représentation camelCase (`inUse`, `equivalences`, `methods`…), verrou optimiste
  `version`, refus `400`, `409 VAT_CODE_DUPLICATE`, `409 VAT_CODE_IN_USE`, `409 OPTIMISTIC_LOCK_CONFLICT`.
- **`GET /vat-rates`** (tva1-1a AC-12) ne rend plus les taux échus sans paramètre et gagne `?date=` (consommé par
  tva1-2, non par cet écran) ; l'écran *Taux de TVA* lit `?history=true` (`settings/vat-rates/+page.svelte:87`) et
  montre donc toujours les taux 2018-2023, libellés par leurs clés propres `product-vat-…-2018` (C-1-23).

### Décisions de conception propres à la story

Registre `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` : C-1-5 (libellés du jeu en clés i18n,
résolues par l'écran, texte libre sinon), C-1-14 (écran réservé à l'Administrateur, patron de *Taux de TVA*),
C-1-15 (la découpe), C-1a-rp1-3 (équivalences renvoyées telles quelles), C-1b-1 à C-1b-4 (validation P1 de cette fiche :
chiffre 200 non proposé, candidats d'équivalence, miroir des règles gardé, clé de libellé renvoyée), C-1b-5 et C-1b-6
(validation P2 : gardes dans `textes_coherents.rs`, table miroir 200 compris ; assistant de catégorie dans `lib/shared/`),
C-1b-7 à C-1b-9 (validation P3 : passage de G1 en bloc marqué ; raisons du compte rendu en clés littérales ; angle mort
épinglé à la ligne), C-1b-10 et C-1b-11 (validation P4 : fichiers communs avec tva1-2a, tva1-2b et tva1-3 ;
libellés des méthodes en double avec tva1-3).

### Pièges

- **Le test G1** rougira dès que le manuel cite 7.7 % : l'adapter (AC-3), ne pas éviter de documenter.
- **Fichiers communs** avec tva1-3 (`settings/+page.svelte`, catalogues i18n) : un bloc propre par story ; `sitesTotal`
  recompté à la fusion. **tva1-3 paramètre aussi l'extracteur de G24** (`cles_de_la_table_des_reason`,
  `textes_coherents.rs:2618`, par l'ouverture de la table : son AC-16) et ajoute sa propre garde de table : **la seconde
  arrivée reprend le paramétrage de la première** (un seul extracteur, jamais deux variantes) et **renumérote ses
  gardes** à la suite de celles déjà fusionnées (G28 et G29 étaient des noms provisoires ; la reprise de l'epic du
  2026-12-05, tva1-3 et la v0.24.1 fusionnées, en a fait G31 et G32).
  **Et avec les deux filles de tva1-2** : tva1-2a modifie `repositories/vat_rates.rs` (production),
  dont cette story change le module de tests (G1) ; tva1-2b modifie `settings/vat-rates/+page.svelte` — dont une ligne est
  épinglée par `ANGLE_MORT_CLE_EN_COLONNE`, que les deux stories décalent : **la seconde arrivée relève la ligne par la
  garde après la fusion**, jamais par fusion des deux valeurs — et `user-manual.tex` (la ligne `:1704` que G1 lit, et un
  texte sur les sociétés sans les taux de 2018 à 2023). **La règle que cette story pose à G1 vaut pour toute story
  suivante** : un taux 2018-2023 ne s'écrit dans un manuel qu'**à l'intérieur** du bloc `% taux-2018-2023`, sans quoi G1
  rougit ; la revue du code d'intégration de l'epic le vérifie (C-1b-10).
- **Un libellé du jeu est une clé** (`vat-code-std-…`) : l'écran la résout ; un code créé par l'utilisateur porte un
  texte libre. Ne pas afficher la clé brute — **et ne jamais la remplacer par son texte traduit à l'enregistrement** :
  un `PUT` plein qui renverrait « Vente au taux normal » ferait perdre la traduction du code (AC-1).
- **Le `PUT` remplace tout** : désactiver un code exige de renvoyer ses équivalences, son `label` brut et sa
  `deductiblePct` telles que reçues ; un champ oublié efface ou réinitialise la valeur (équivalences, part déductible
  ramenée à 100).
- **Les règles de l'écran copient celles du serveur** (`vat-codes.rules.ts`) : la garde de `textes_coherents.rs` rougit le jour
  où `form_boxes()` ou `valider_code` change sans elle.
- **Une garde épingle une ligne** : `ANGLE_MORT_CLE_EN_COLONNE` (`i18n-keys.test.ts:1474`) nomme `vat-rates/+page.svelte:63` ;
  retirer `categoryLabel` la décale (AC-2).
- **Le gabarit `vat-category-` ne s'écrit pas sous `lib/features/`** : la garde d'appartenance le refuserait (AC-1) ;
  l'assistant partagé vit dans `lib/shared/utils/`.
- **Libellés des méthodes en double** avec tva1-3 (`vat-settings-…`) : la garde d'appartenance impose à chaque feature
  son préfixe, d'où deux familles traduisant les trois mêmes méthodes. Dette assumée, non résolue ici (tva1-3 est
  en développement avec ses clés) : à tracer en issue à la story de solde (C-1b-11).

### Project Structure Notes

Fichiers neufs : `frontend/src/lib/features/vat-codes/` (dont `vat-codes.rules.ts`), `frontend/src/routes/(app)/settings/vat-codes/`,
`frontend/tests/e2e/vat-codes.spec.ts`. Modifiés : `settings/+page.svelte` et `settings-page.test.ts`, catalogues i18n (bloc
propre), `i18n-keys.test.ts` (inventaires et `sitesTotal`), `settings/vat-rates/+page.svelte` (`categoryLabel` remplacé par
l'assistant partagé neuf de `frontend/src/lib/shared/utils/`), `crates/kesh-api/tests/textes_coherents.rs` (garde du miroir des
règles et, si gabarit, gardes des tables de libellés : un seul extracteur), `docs/manual/fr/{user-manual,admin-manual}.tex`
et `crates/kesh-db/src/repositories/vat_rates.rs` (test G1 seulement).

**Place de l'écran dans *Paramètres* (note du mainteneur, reprise de l'epic du 2026-12-05).** La page *Paramètres* porte
maintenant deux cartes voisines : *Codes TVA* (cette story, `/settings/vat-codes`, Administrateur seul) et *TVA* (81-3,
`/settings/vat`, assujettissement et réglage de chaque année) ; la fusion les garde toutes deux, *Codes TVA* d'abord, à la
suite de *Taux de TVA*. Les réglages TVA iront dans l'onglet *TVA* de *Paramètres* (`/settings/vat`), qu'un epic interne
prépare ; **proposition de cette story : l'écran des codes TVA s'y range aussi**, comme sous-partie de cet onglet, avec
les taux — les trois écrans décrivent la même chose (ce qu'est une opération pour le décompte, le taux à la date, la
méthode de l'année) et un administrateur les règle ensemble ; la décision revient au mainteneur, dans cet epic interne
(registre, Q-1b-1). Ce déplacement appartient à cet epic, non à cette story : la route
`/settings/vat-codes` et sa carte restent telles quelles d'ici là, et les liens du manuel (§ *Codes TVA*) suivront le
déplacement.

### References

- Fiche `81-1a-codes-tva-serveur.md` (API, jeu suisse, AC-4) ; fiche mère `81-1-codes-tva.md`.
- `_bmad-output/planning-artifacts/epic-81-codes-tva.md` ; `CLAUDE.md` : *Recette visuelle*, *Review Iteration Rule*.

## Notes de version

- **Écran *Paramètres → Codes TVA*** : liste des codes par genre, création, modification, désactivation, suppression
  d'un code sans emploi, et *Installer le jeu suisse* (n'ajoute que ce qui manque, ne modifie rien ; compte rendu des
  codes et taux ajoutés ou ignorés).
- **Manuel** : section *Codes TVA* ; les taux 2018-2023 (7,7 / 2,5 / 3,7 %) installés avec le jeu y sont cités ;
  rappel de la sauvegarde complète avant mise à jour.

## Questions produit

Aucune propre à cette fiche. Voir le registre `epic-81-choix-autonomes.md` (Q-1-1 à Q-1-3 de tva1-1a ; Q-1-4 :
dérogation à la borne de six stories, sept).

## Dev Agent Record

### Agent Model Used

Agent de développement (modèle A), mode non interactif, skill `bmad-dev-story`.

### Debug Log References

Journaux hors dépôt, `kesh-gate-logs/epic-tva/tva1/tva11b/` : `fmt-1.log`, `guards-1..4.log`, `mutation-1.log`,
`mutation-2.log` (G28, G29), `g1-rouge.log`, `g1-vert*.log`, `g1-mutation-{a,b,c}.log`, `i18n-1.log`, `check-1.log`,
`clippy-1.log`, `front-1/`, `front-final/`, `final.log` (nextest complète), `e2e-2/`, `e2e-final/`,
`e2e-final-settings/`, `captures/` (dix captures), `zz-captures-tva11b.spec.ts` (spec temporaire des captures, retirée
du dépôt).

### Completion Notes List

**Étape 0 (T0)** — lignes relues au code de la branche (base `9149042c1`, tva1-1a et tva1-2a fusionnées) :
- confirmées : `settings/+page.svelte:1267-1275` (carte des taux, `settings-vat-rates-manage-link` `:1270`) et `:1294`
  (`{#if isAdmin}`) ; `vat-rates/+page.svelte:56-59` (`categoryLabel`), `:63` (`return i18nMsg(r.label, r.label);`) ;
  `i18n-keys.test.ts:1474` (`ANGLE_MORT_CLE_EN_COLONNE`), `:1600` (entrée `vat-rates` de `SITES_GABARIT_ATTENDUS`),
  `:1385` (`sitesGabarit: 12`), `sitesTotal: 4114` ; `textes_coherents.rs:2430` (`bloc_marque`), `:2618`
  (`cles_de_la_table_des_reason`) ; `vat_codes.rs:324` (`RateSkipReason`, sans `ALL`) ; `number-input.ts:13`
  (`decimalOf`) ; `lint-i18n-ownership.js:184-193` (`keyBelongsToFeature`) ; `user-manual.tex:230`, `:256`,
  `:424-425`, `:1704`, `:5071`, `:5578-5594` ; `admin-manual.tex:1720`, `:1730`, `:1780`, `:2817`
  (`\label{sec:lire-numero-version}`), `:3667`.
- **écart** : le test G1 n'est plus à `vat_rates.rs:387-419` mais à **`:565-598`** (`forme_latex` `:544`,
  `perimes` `:584`), décalé par tva1-2a ; constaté par `grep -n "fn le_manuel_cite_les_taux_poses_par_kesh"`.
- grep « taux de TVA » et « quatre taux » sur les deux `.tex` : 14 lignes après la story
  (`tva11b/grep-taux-manuels.txt`), toutes les lignes de l'inventaire de l'AC-3 comprises.

**T1 — écran (AC-1, AC-2)**. Tests d'abord : sept fichiers Vitest rouges constatés (six à l'import, la carte de
*Paramètres* à l'assertion), puis verts (`195` tests sur les huit fichiers touchés). Feature `lib/features/vat-codes/`
(types, client API, règles `vat-codes.rules.ts`, validation, libellés `vat-codes-labels.ts`, `VatCodeDialog.svelte`),
route `settings/vat-codes/` (redirection d'un non-administrateur), carte « Codes TVA » réservée à l'Administrateur,
assistant partagé `lib/shared/utils/vat-category-label.ts` qui remplace `categoryLabel` de la page des taux. 95 clés
`vat-codes-` par locale (72 moissonnées, 23 des trois familles). Gardes Rust G28 (miroir des règles) et G29 (tables de
libellés), un seul extracteur `entrees_d_une_table` paramétré par déclaration, motif d'entrée et fermeture
(`cles_d_une_table` en est le cas de G24), `liste_sur_une_ligne` pour les deux constantes ; témoins rouges dans
`g28_l_extracteur_des_regles_et_des_listes` et `g29_l_extracteur_des_tables_de_libelles` ; mutations jouées, non
commitées : règle 200 retirée et `flat_rate` retiré des libellés → G28 et G29 rouges (`mutation-1.log`) ;
`GENRES_A_PART_DEDUCTIBLE` sans `acquisition` → G28 rouge (`mutation-2.log`).
Relevés des gardes d'inventaire, par la garde : `sitesTotal` **4114 → 4203** ; `sitesNonResolus` **31 → 32** ;
`sitesGabarit` **12 → 15** ; `relais` 6 inchangé ; `MOTIFS_DYNAMIQUES` et `CARDINALITES` 10 → 13 préfixes (les trois
cardinalités neuves lues depuis la production) ; `ANGLE_MORT_CLE_EN_COLONNE` **`:63` → `:60`**, relevé après le
retrait ; `ANGLE_MORT_LIBELLE_DE_CODE` = `vat-codes-labels.ts:86` (quatrième ensemble ouvert) ; titres et
commentaires « 10 préfixes / 12 sites » → 13 / 15. Garde `i18n-libelle-en-dur` (non nommée par la fiche, rougie
d'elle-même) : `CANDIDATES_ATTENDUES` **178 → 186**, `conforme` 157 → 164, `ecartee` 21 → 22.
E-1 de tva1-2a : chemin « Paramètres → Codes TVA → Installer le jeu suisse » rétabli (C-1b-dev-6), `vat-codes-title`
à `SECTIONS_PARAMETRES` (10 → 11).

**T2 — manuel et G1 (AC-3)**. (1) section *Codes TVA* écrite, G1 d'origine **rouge** sur `7.7\%` (`g1-rouge.log`) ;
(2) G1 adapté (bloc `% taux-2018-2023` retiré du seul `user-manual.tex`, marqueurs comptés, bloc non vide, trois taux
non nuls de `TAUX_SUISSES_2018_2023` exigés sous `forme_latex`) **vert**, plus un test pur des témoins du retrait ;
(3) mutations jouées, non commitées, **rouges les trois fois** : `3.7\%` retiré du bloc (`g1-mutation-a.log`), `7.7\%`
cité hors du bloc (`-b`), marqueur de fin retiré (`-c`). Passages de l'inventaire corrigés (user `:230`, `:256`,
`:424-425`, `:1704` — renvoi, quatre taux gardés sur la ligne —, entrées d'audit de la finalisation et de la
démonstration ; admin `:1730`, `:1780`, `:3667`, paragraphe sans numéro de version après la liste des étapes de
`sec:onboarding-config`, renvoi à `sec:lire-numero-version`). `docs/api-external.md` : l'écran nommé. Aucun PDF.

**T3 — E2E et captures (AC-4)**. `vat-codes.spec.ts`, mode série, cinq tests (installation : 21 codes, 0 ignoré,
4 taux ; créer, modifier, doublon refusé, désactiver, supprimer ; code employé `X1` → `220` ; réinstallation après
suppression de `VN` : `VN` seul, 20 codes ignorés, 0 taux installé, 4 taux ignorés `exists` ; Comptable redirigé et
sans carte). Captures thème clair sur une base de démonstration : `tva11b/captures/01` à `10` (carte, liste, inactifs,
dialogue vente, dialogue impôt préalable avec part déductible, refus du doublon, code employé, confirmation de
suppression, dialogue *Installer le jeu suisse*, compte rendu après suppression de `280` : un code installé, vingt
ignorés, quatre taux ignorés « déjà présent »).

**T4 — gates réellement exécutés, au dernier commit de code `e92f254cc`** :
- `cargo fmt --all -- --check` vert ; `cargo clippy --workspace --all-targets -- -D warnings` vert (`clippy-1.log`) ;
- nextest **complète** (`place.sh 1 nextest.sh 1b final`, dev2) : **7391 exécutés, 7391 passés, 20 ignorés**
  (1265 s) ;
- gate frontend (`front.sh 1b front-final`) : `check` 0 erreur, `lint-i18n-ownership` vert, `test:unit`
  **6636 tests, 377 fichiers**, `build` vert ;
- E2E partiel (`e2e.sh 1b e2e-final 3461`) : `vat-codes.spec.ts`, `vat-rates.spec.ts`, `vat-rates-form.spec.ts` —
  **9/9** ; et, la page *Paramètres* étant touchée, `homepage-settings.spec.ts`, `settings-email-test.spec.ts` —
  **5/5** (`e2e-final-settings`).

**Tests ajoutés** (de `9149042c1` à `e92f254cc`) : Vitest — 50 sites `it`/`it.each` dans six fichiers neufs, plus
deux dans `settings-page.test.ts` (trois cas) ; Rust — 5 `#[test]` (G28 ×2, G29 ×2, témoins du retrait du bloc de
G1) ; E2E — 5 tests.

**Écarts à la fiche** :
- **E-1** — module touché en plus des cinq annoncés : `kesh-api` (`src/errors.rs`, repli fr-CH des deux refus) et
  `tests/vat_rate_at_date_e2e.rs`, par la demande E-1 de tva1-2a (chemin d'écran rétabli) ; `kesh-i18n/src/loader.rs`
  (garde des chemins).
- **E-2** — garde `i18n-libelle-en-dur.test.ts` relevée (186 candidates), non nommée par l'AC-2.
- **E-3** — le troisième message de `VAT_RATE_NOT_VALID_AT_DATE` (`-today`, article) ne cite pas le chemin : il ne
  parle pas du jeu (C-1b-dev-6).
- **E-4** — `data-count` et `vat-codes-report-skip-<raison>` ajoutés aux identifiants de l'AC-1 (C-1b-dev-5).
- **E-5** — G28 et G29 sont des noms provisoires ; tva1-3, non fusionnée, nomme sa garde G28 et paramètre l'extracteur
  sous le même nom `cles_d_une_table(source, ouverture)` : la seconde fusionnée renumérote (C-1b-10).
  *(Annoté le 2026-12-05, reprise de l'epic : renumérotées G31 et G32 — G30 est à la vitrine du README de la
  v0.24.1 ; une seule définition de `cles_d_une_table`, celle de cette story, qui délègue à `entrees_d_une_table` et
  sert G24, G28 et G32.)*

**Choix** : C-1b-dev-1 à C-1b-dev-6 au registre. **Questions produit** : aucune neuve.

### File List

- `_bmad-output/implementation-artifacts/epic-81-choix-autonomes.md` (ex-`epic-tva-1-choix-autonomes.md`)
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/81-1b-codes-tva-ecran.md` (ex-`tva1-1b-codes-tva-ecran.md`)
- `crates/kesh-api/src/errors.rs`
- `crates/kesh-api/tests/textes_coherents.rs`
- `crates/kesh-api/tests/vat_rate_at_date_e2e.rs`
- `crates/kesh-db/src/repositories/vat_rates.rs` (module de tests seul)
- `crates/kesh-i18n/locales/{fr-CH,de-CH,it-CH,en-CH}/messages.ftl`
- `crates/kesh-i18n/src/loader.rs`
- `docs/api-external.md`
- `docs/manual/fr/admin-manual.tex`, `docs/manual/fr/user-manual.tex`
- `frontend/src/lib/features/vat-codes/` (neufs) : `VatCodeDialog.svelte`, `VatCodeDialog.test.ts`,
  `vat-codes-labels.ts`, `vat-codes-labels.test.ts`, `vat-codes.api.ts`, `vat-codes.api.test.ts`,
  `vat-codes.rules.ts`, `vat-codes.rules.test.ts`, `vat-codes.types.ts`, `vat-codes.validate.ts`,
  `vat-codes.validate.test.ts`
- `frontend/src/lib/shared/utils/vat-category-label.ts` (neuf)
- `frontend/src/lib/shared/i18n-keys.test.ts`, `frontend/src/lib/shared/i18n-libelle-en-dur.test.ts`
- `frontend/src/routes/(app)/settings/+page.svelte`, `settings-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-codes/` (neufs) : `+page.svelte`, `+page.ts`, `vat-codes-page.test.ts`
- `frontend/src/routes/(app)/settings/vat-rates/+page.svelte`
- `frontend/tests/e2e/vat-codes.spec.ts` (neuf)

## Change Log

- 2026-12-03 — Fiche fille issue de la découpe de `81-1-codes-tva.md` (règle de splitting préventif, six modules) ;
  AC de la mère renumérotés (correspondance en tête) ; statut `drafted`, validation à lancer.
- 2026-12-03 — Propagation de la **validation P3 de tva1-1a** (passe P3 (modèle A)) : AC-1 (pas de route d'aperçu,
  confirmation en termes généraux, compte rendu détaillé avec `reason` `exists`/`overlap`) ; AC-2 (messages des deux
  raisons) ; AC-3 (constante du G1 nommée, `TAUX_SUISSES_2018_2023`, trois taux non nuls) ; AC-4 (le préréglage des E2E
  ne porte pas le jeu, C-1-18 : la spec l'installe d'abord — contradiction relevée en M-3) ; Dev Notes (`GET /vat-rates`
  filtré et `?date=`, clés de libellé `product-vat-…-2018`, C-1-23). Aucune validation de cette fiche n'a encore eu lieu.
- 2026-12-03 — Propagation de la **validation P8 de tva1-1a** (passe P8 (modèle B)) : AC-4, compte rendu de l'E2E
  « dix-sept codes » → « vingt et un codes » (propagation de la P7 de tva1-1a, C-1-27) ; AC-2, repli Svelte du nombre de
  tables de l'export global (`export/+page.svelte:76`, 31 → 33, C-1-28). Aucune validation de cette fiche n'a encore eu lieu.
- 2026-12-04 — **Validation P1** (passe P1 (modèle B), contexte frais ; code de tva1-1a fusionné lu au `grep -nF`, lignes
  citées). Décompte **avant remédiation : 0 CRITICAL, 0 HIGH, 9 MEDIUM, 6 LOW**. Remédié, tout dans la fiche (rapport :
  `kesh-gate-logs/epic-tva/tva1/tva1-1b-validate-p1.md`) : M-1 le repli Svelte de l'export est déjà fait par tva1-1a
  (C-1a-dev-1), retiré de l'AC-2 ; M-2 l'écran renvoie la clé de libellé d'origine à tout `PUT` (champ non modifié,
  désactivation), AC-1 ; M-3 équivalences renvoyées telles quelles (cibles inactives comprises), candidats, méthode
  cochée qui retire l'équivalence, AC-1 ; M-4 gardes d'inventaire de la garde i18n (`sitesNonResolus`, gabarits,
  `MOTIFS_DYNAMIQUES`, garde croisée), préfixe `vat-codes-`, replis, AC-2 ; M-5 champs oubliés du dialogue (part
  déductible, état, `DELETE` avec `{ version }`, chiffre 200 non proposé), AC-1 ; M-6 miroir des règles de l'écran gardé
  contre dérive (test de `kesh-db`), AC-1, Dev Notes ; M-7 source et filtre des catégories (`exempt` exclu), AC-1 ; M-8
  paragraphe de l'administrateur sans numéro de version ni section « Passer à la 0.x » inexistante, AC-3 ; M-9 le manuel
  ne donne pas pour loi ce que Q-1-2 et C-1-27 laissent à confirmer, AC-3. LOW remédiés : parenthèse orpheline de l'AC-1 ;
  numéros de ligne périmés (`+page.svelte:1267-1275`, G1 `:387-419`) ; ordre rouge-vert-mutation de G1 ; carte
  réservée à l'Administrateur ; chiffres attendus des E2E et scénario du code employé ; lecture unique
  `includeInactive=true`. Registre : C-1b-1 à C-1b-4. Propagation : valeurs `1266`, `387-421`, « rouge sur le manuel
  modifié », « 31 → 33 » grepées dans la fiche, plus de copie hors de ce journal et des entrées passées. Une passe
  suivante (modèle différent) est due.
- 2026-12-04 — **Validation P2** (passe P2 (modèle A), contexte frais ; code de `080f869f3` lu au `grep -nF`, lignes
  citées). Décompte **avant remédiation : 0 CRITICAL, 0 HIGH, 4 MEDIUM, 9 LOW**. Remédié, tout dans la fiche (rapport :
  `kesh-gate-logs/epic-tva/tva1/tva1-1b-validate-p2.md`) : M-1 contradiction de la table des règles « sans 200 » et de
  sa garde « dans les deux sens » : table miroir exacte (200 et « vente sans chiffre » compris), exclusion dans
  `CHIFFRES_NON_PROPOSES`, valeur courante toujours montrée, AC-1, AC-2 ; M-2 garde du miroir déplacée de `kesh-db` vers
  `textes_coherents.rs`, un seul extracteur avec la garde des tables de libellés, qui échoue fort (patron G24), AC-1,
  en-tête, T1, Pièges, Project Structure Notes ; M-3 passages des manuels rendus faux par l'installation du jeu à
  l'onboarding et à la démonstration (tva1-1a) inventoriés : `user-manual.tex:230`, `:256`, `:424`, `:5578-5583`,
  `:5590-5591`, `admin-manual.tex:1780`, AC-3 ; M-4 gabarit `vat-category-` refusé par `lint-i18n-ownership` sous
  `lib/features/` : assistant partagé dans `lib/shared/`, page des taux modifiée, `SITES_GABARIT_ATTENDUS`, AC-1, AC-2.
  LOW remédiés : en-tête des modules (cinq, tests de `kesh-api` comptés) ; `deductiblePct` envoyée au point, code et
  libellé rognés ; `404` rechargé comme un conflit ; libellé du code résolu en un seul site ; paragraphe de
  l'administrateur placé à `sec:onboarding-config` (`:1720`) avec renvoi à `sec:lire-numero-version` ; capture du
  compte rendu sur la démonstration ; rôle Administrateur du manuel ; Q-1-4 « sept » → huit ; repère `fb291efc2` →
  `080f869f3`. Registre : C-1b-5, C-1b-6. Propagation : valeurs `sauf 200`, `vat_codes.rs` (module de tests),
  `garde de \`kesh-db\``, `fb291efc2`, `sept)` grepées dans la fiche et le registre ; plus de copie hors des entrées
  passées. Une passe suivante (modèle différent) est due.
- 2026-12-04 — **Validation P3** (passe P3 (modèle B), contexte frais ; code de `080f869f3` lu au `grep -nF`, lignes
  citées ; relecture d'abord des remédiations de la P2 contre le code fusionné). Décompte **avant remédiation :
  0 CRITICAL, 0 HIGH, 5 MEDIUM, 6 LOW**, dont **un MEDIUM venu d'une remédiation précédente** (recyclage : M-1, effet de
  la P2 M-4). Remédié, tout dans la fiche (rapport : `kesh-gate-logs/epic-tva/tva1/tva1-1b-validate-p3.md`) : M-1 le
  retrait de `categoryLabel` décale la ligne que la garde `ANGLE_MORT_CLE_EN_COLONNE` épingle
  (`vat-rates/+page.svelte:63`), AC-2, Pièges ; M-2 les raisons du compte rendu n'ont pas d'ensemble fermé côté serveur
  (`RateSkipReason` sans `ALL`) : clés littérales, sans gabarit ni garde croisée, AC-2 ; M-3 champ de part déductible lu
  par `decimalOf` (nombre lié, `null`, champ vidé refusé et non enregistré à 0 %, #1761), AC-1 ; M-4 le « passage » que G1
  admet n'avait pas d'étendue : bloc marqué `% taux-2018-2023:debut/fin` au patron de `bloc_marque`, mutation de plus,
  AC-3 ; M-5 la garde `e2e-selecteurs-traduits` impose les `data-testid` à la spec neuve, AC-4. LOW remédiés : emplacement
  exact de l'assistant (`lib/shared/utils/vat-category-label.ts`) et `VatPurchaseAssistant` laissé à la dette #30 ; extracteur
  paramétré, constante `CHIFFRES_NON_PROPOSES` et noms G28 et G29 ; aucun relais local ni cache de module neuf ;
  `admin-manual.tex:1730` (la réinitialisation vide aussi les codes) à l'inventaire ; suffixes de clé à tirets pour
  `net_tax_rate` et `flat_rate` ; titres de tests qui nomment « 10 préfixes, 12 sites ». Registre : C-1b-7 à C-1b-9.
  Propagation : valeurs `repère textuel`, `lib/shared/`, `raison du compte rendu`, `les deux fois`, `deux raisons`
  grepées dans la fiche et le registre ; plus de copie hors des entrées passées. Une passe suivante (modèle différent)
  est due.
- 2026-12-04 — **Validation P4** (passe P4 (modèle A), contexte frais ; code de la branche, `080f869f3` et apport de
  tva1-1a, lu au `grep -nF`, lignes citées ; relecture d'abord des remédiations P1 à P3 : `ANGLE_MORT_CLE_EN_COLONNE`
  `:1474` et `vat-rates/+page.svelte:63` (`rateLabel`), `categoryLabel` `:56-59`, `RateSkipReason` sans `ALL`
  (`vat_codes.rs:324`), `decimalOf` (`number-input.ts:13`), `bloc_marque` (`textes_coherents.rs:2430`), G1
  (`vat_rates.rs:387-420`), `lint-i18n-ownership.js:184-193`, `SITES_GABARIT_ATTENDUS` `:1600`, `admin-manual.tex:1730`,
  `backup.rs:299` et `:126` — toutes confirmées). Décompte **avant remédiation : 0 CRITICAL, 0 HIGH, 1 MEDIUM, 9 LOW**
  (rapport : `kesh-gate-logs/epic-tva/tva1/tva1-1b-validate-p4.md`). Remédié, tout dans la fiche et le registre : M-1
  fichiers communs incomplets — tva1-2a (`vat_rates.rs`), tva1-2b (`settings/vat-rates/+page.svelte`, ligne épinglée ;
  `user-manual.tex:1704` et texte sur les taux 2018-2023, que G1 refusera hors du bloc), tva1-3 (extracteur de G24
  paramétré aussi, numéros de garde) : Pièges, C-1b-10. LOW remédiés : identifiants de test nommés à l'AC-1 (l'AC-4 y
  renvoyait sans qu'elle en nomme aucun ; venu de la P3) ; forme des taux que G1 cherche dans le bloc (`forme_latex`,
  venu de la P3) ; règle de la part déductible gardée par G28 (`GENRES_A_PART_DEDUCTIBLE`) ; inventaire des manuels :
  `user-manual.tex:5593-5594`, `admin-manual.tex:3667`, `:424` → `:424-425` ; titres et commentaires d'`i18n-keys.test.ts`
  (`:1391`, `:1582`, venu de la P3) ; repère `\textbf{Taux TVA}` non écrit dans la section neuve et ligne `:1704`
  gardant ses taux ; les trois régimes présentés comme ceux de #394, non comme les seuls chiffres sans impôt ; chemin
  `crates/kesh-db/src/backup.rs` ; « sept taux » de C-1b-7 annoté au registre ; libellés des méthodes en double avec
  tva1-3, dette tracée (C-1b-11). Propagation : valeurs `:424\``, `backup.rs:299`, `sept taux`, `Fichiers communs`,
  `les trois taux non nuls`, `validée avec ses clés` grepées dans la fiche et le registre ; plus de copie hors des
  entrées passées. Une passe suivante (modèle différent) est due (un MEDIUM rendu).
- 2026-12-04 — **Validation P5** (passe P5 (modèle B), contexte frais ; code de la branche lu au `grep -nF`, lignes
  citées ; relecture d'abord des remédiations de la P4 : fichiers communs avec tva1-2a, tva1-2b et tva1-3 (fiches
  lues), extracteur de G24 `textes_coherents.rs:2618`, absence de G28 et G29 ailleurs, bloc de G1 face à la phrase de
  tva1-2b, inventaire des manuels `:230`, `:256`, `:425`, `:1704`, `:5582`, `:5594`, `admin-manual.tex:1730`, `:1780`,
  `:3667`, `i18n-keys.test.ts:1391`, `:1474`, `:1582`, `:1600`, `:1804` — toutes confirmées). Décompte **avant
  remédiation : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW** (rapport : `kesh-gate-logs/epic-tva/tva1/tva1-1b-validate-p5.md`).
  Remédié, tout dans la fiche : L-1 la spec E2E à étapes successives est en mode série, patron `backup-schedule.spec.ts:44`
  (`vat-rates.spec.ts` ne l'est pas), AC-4 ; L-2 G1 a un second repère, `\textbf{TVA due} : la TVA facturée`
  (`user-manual.tex:5071`), que la section neuve n'écrit pas non plus, AC-3 ; L-3 G1 ne lit le bloc marqué que dans
  `user-manual.tex`, les autres `.tex` se jugent sans retrait ni marqueur exigé, AC-3 ; L-4 remplacer l'entrée de la
  page des taux par celle de l'assistant est net zéro pour `sitesGabarit`, AC-2. Registre : aucun choix neuf.
  Propagation : valeurs `patron \`vat-rates.spec.ts\``, `sitesGabarit\` relevé`, `repère \`\textbf{Taux TVA}\`` grepées dans
  la fiche ; plus de copie hors des entrées passées. Aucun MEDIUM rendu : boucle close sur cette passe si la règle de
  clôture (aucun finding au-dessus de LOW, remédiation hors production) est tenue — les quatre LOW ne touchent que la fiche.
- 2026-12-04/05 — **Développement** (agent de développement, modèle A ; skill `bmad-dev-story`, tests d'abord).
  Étape 0 : lignes de la fiche relues au code de `9149042c1`, une seule décalée — G1 à `vat_rates.rs:565-598`
  (`forme_latex` `:544`), non `:387-419` (Dev Agent Record). Commits : `7fd0eacc6` (écran, i18n, gardes G28 et G29,
  E-1 de tva1-2a), `6d9916647` (manuel, G1), `e92f254cc` (E2E ; dernier commit de code), puis ce compte rendu. Gates au
  dernier commit de code : nextest complète 7391/7391 (20 ignorés), Vitest 6636 (377 fichiers), `check`, lint
  d'appartenance et `build` verts, E2E partiel 9/9 et 5/5. Écarts E-1 à E-5, choix C-1b-dev-1 à C-1b-dev-6. Statut
  `review`.
- 2026-12-05 — **Reprise de l'epic** (agent de reprise). Deux fusions de `epic/tva-1-codes` : `97b328d65` (main
  v0.24.0, renommage en Epic 81, 81-1a, 81-2a, 81-3) et `7fd39e700` (main v0.24.1, G30 de la vitrine du README).
  Résolutions : **manuels** par la procédure « Reporter une branche » (`docs/manual/README.md`) — maîtres de l'epic,
  fusion à trois voies des monolithes depuis la base `fb291efc2` (utilisateur : 2 conflits, admin : 1), recoupe en
  chapitres, contrôle `cmp` identique pour les deux ; conflits tranchés en gardant les deux intentions (ligne
  *Taux TVA* : renvoi aux paramètres TVA de 81-3 **et** aux codes TVA ; liste des CSV et décompte du journal d'audit
  176 routes pris de l'epic, la story n'ajoutant aucune route) ; **fiche** sous son nom `81-1b-codes-tva-ecran.md`,
  l'ancien retiré ; **sprint-status** au bloc de l'epic, `81-1b-codes-tva-ecran: review`, clés `tva1-…` et
  `epic-tva-1` retirées ; **registre** `epic-81-choix-autonomes.md` par union (93 entrées de la branche, 125 de l'epic,
  142 réunies, aucune perdue ; C-1b-dev-7, C-1b-dev-8 et Q-1b-1 ajoutés) ; **gardes** de la story renumérotées
  **G31 et G32** (G28 est à 81-3, G29 aux manuels coupés, G30 à la vitrine du README), une seule définition de
  `cles_d_une_table` (celle de cette story, qui délègue à `entrees_d_une_table`) ; **G1** (`vat_rates.rs`) lit le
  bloc 2018-2023 dans les chapitres du manuel utilisateur, un seul porteur exigé (`rapports-comptables.tex`) ;
  **Paramètres** : cartes *Codes TVA* et *TVA* gardées toutes deux (Dev Notes, note sur l'onglet *TVA*).
  **Compteurs recomptés** (confirmés par les gardes, Vitest vert) : `sitesTotal` 4317 + 89 = **4406** ;
  `sitesNonResolus` **32** ; `sitesGabarit` 14 + 3 = **17** ; `MOTIFS_DYNAMIQUES` **15** préfixes ;
  `CANDIDATES_ATTENDUES` 195 + 8 = **203** (`conforme` 181, `ecartee` 22) ; `ANGLE_MORT_CLE_EN_COLONNE`
  inchangé (`vat-rates/+page.svelte:60`) ; `SECTIONS_PARAMETRES` 11, `COMPTE_CHAMPS` 79, inchangés et verts. Aucune
  migration. **Gates** à `7fd39e700` (code ; ce commit-ci ne touche que fiche et sprint-status) : `cargo fmt` vert,
  clippy workspace vert, nextest complète **7596/7596** (20 ignorés, dev4), front (`check`, lint d'appartenance,
  Vitest **7035** en 399 fichiers, `build`) vert, E2E partiel **14/14** (`vat-codes`, `vat-rates`, `vat-rates-form`,
  `vat-settings`, `homepage-settings`). Journaux : `kesh-gate-logs/epic-tva/tva1/tva11b/reprise*`. Statut `review`.
- 2026-12-05 — **Revue de code P1** (passe complète, modèle B ; contexte frais, lecture seule). Décompte : 0 CRITICAL,
  0 HIGH, 1 MEDIUM, 4 LOW (rapport : `kesh-gate-logs/epic-tva/tva1/81-1b-review-p1.md`). Prémisses relues au code, toutes
  confirmées. Corrigé en un lot : M-1 G28 → G31 (`vat-codes.rules.ts`, `vat-codes.rules.test.ts`), G29 → G32
  (`vat-codes-labels.ts`), doc de G1 (`vat_rates.rs`) : « dans un chapitre du manuel utilisateur (`chapitres/utilisateur/`) » ;
  L-1 manuel d'administration, « depuis la version qui les introduit » (le numéro se pose à la release, comme C-1a-dev-7)
  et phrase finale complétée (codes TVA, seconde exception) ; L-2 libellé du chiffre 220 « Prestations exonérées
  (exportations, art. 23 LTVA) » dans `vat-codes-labels.ts` et les quatre catalogues ; L-3 `loadCategories` dit la cause par
  `toast.error`, avec un test Vitest qui rougit sans le correctif ; L-4 captures reprises sur l'état actuel (thème clair,
  `kesh-gate-logs/epic-tva/tva1/tva11b/captures/`). Rejeté : rien. Renvoyé en issue : rien. Propagation : `\bG2[89]\b`
  grepé sur le dossier de l'écran et `vat_rates.rs` (les mentions restantes de la fiche sont des entrées passées ou
  l'historique du renommage, laissées) ; « à l'étranger » du 220 sans autre copie. Fichiers de production touchés : oui
  (`+page.svelte`, libellés, catalogues ; commentaire seul dans `kesh-db`). Gates : fmt et clippy workspace verts ; nextest
  complète 7596/7596 (20 ignorés) ; front : check, lint d'appartenance, Vitest 7036 (399 fichiers) et build verts ; E2E
  partiel `vat-codes.spec.ts` 5/5 (+ spec de captures). Les corrections de production sont des libellés et un avis
  d'erreur : passe ciblée de la boucle à tenir.
- **Revue de code P2** (passe ciblée sur `95862b555`, modèle C) : 0 CRITICAL, 0 HIGH, **0 MEDIUM**, 1 LOW — boucle close.
  LOW-1 corrigé par l'orchestrateur, sans ligne de production : `securite.tex` ne renvoie plus à l'encadré « Dans quelle
  version ? », qui ne parle pas des codes TVA. Tendance : P1 complète 0/0/1/4 → P2 ciblée 0/0/0/1. Statut `done`
  (2026-12-05).
