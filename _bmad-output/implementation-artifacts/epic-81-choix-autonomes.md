# Epic 81 — registre des choix autonomes et des questions produit

Mis à jour **par union** (une entrée par choix, numérotée `C-<story>-<k>` ; un numéro en double se renumérote).
Les choix ci-dessous ne changent pas le comportement du produit tel que la conception le décrit ; les questions
produit sont écrites à part, et le développement suit la proposition de la conception en attendant.

## Choix

- **C-0-8** (orchestrateur, 2026-12-05, décision de conception du décideur TVA transmise par le coordinateur) — Story
  **81-1c « Codes lisibles et chiffres datés »** ajoutée avant 81-4b : codes du jeu suisse lisibles et stables en
  français (TVA, TVARED, TVAHEB, EXPORT, EXONERE, EXCLU, PSETR, TRANS, OPTION, DIVERS, DIMCP…, APSETR, IPM…, IPI…,
  DEGR, COR, REDUC, MF1, MF2) ; chiffre du formulaire comme attribut daté (table genre et catégorie → chiffre par
  version du formulaire, tenue par Kesh) ; sélecteur de code unique (écran des codes, code par défaut d'un compte, ligne
  d'écriture), réemployé par l'Epic 82. Les fiches 81-5a et 81-5b sont adaptées à ce composant ; le développement de
  81-5b, commencé, est suspendu. **Les fiches d'écran de l'Epic 82 (82-1b, 82-2b, 82-3c, 82-4b, 82-5b) devront être
  adaptées à ce composant** (le coordinateur s'en charge après la fusion de 81-1c). L'epic compte onze stories.
- **C-0-9** (orchestrateur, 2026-12-05, consigne du coordinateur) — **81-1c suspendue** : sa conception peut encore
  changer (étude en cours sur la TVA étrangère et une dimension de pays pour les codes, les taux et les décomptes). Sa
  fiche s'écrit comme brouillon, sans validation ni code. Le reste de l'epic (81-4b, 81-5a, 81-5b, solde) continue
  avec les codes actuels ; le développement de 81-5b reprend. C-0-8 vaut pour la reprise de 81-1c.
- **C-0-10** (orchestrateur, 2026-12-05, consigne du coordinateur) — **81-1c reprise**, conception arrêtée
  (`codes-tva-final.md`, `tva-internationale.md` § 5.2, addendum de la conception) ; découpée par la règle de splitting
  en **81-1c** (serveur : jeu suisse définitif de 27 codes, chiffres datés, juridiction des codes, des taux et des
  inscriptions, rôles `ForeignVatPayable`/`ForeignVatRecoverable`, accès aux taux par juridiction) et **81-1d**
  (sélecteur unique). Les points de juridiction visant 81-4b (contrôle de la ligne `tax` par juridiction, filtre `CH`
  en TDFN) vont dans 81-1c, 81-4b étant déjà en développement ; ordre : 81-4b et 81-5b fusionnées, puis 81-1c, 81-1d,
  81-5a (qui emploie le sélecteur), le solde. L'epic compte douze stories.
- **C-0-11** (orchestrateur, 2026-12-05, validation P4 de 81-1c) — **81-1c simplifiée** : la règle d'antériorité des codes
  (C-1c-22, C-1c-24, C-1c-27) et le renommage de l'ancien jeu (C-1c-18, C-1c-25, Q-1c-7 ; moitié de C-1c-5) recyclaient
  depuis trois passes pour un cas qui n'existe que sur des bases de développement ou de démonstration non publiées
  (aucune version livrée n'a porté l'ancien jeu). *Installer le jeu suisse* n'installe que le jeu définitif et ignore un
  code présent ; l'ancien jeu se recrée ; `valider_code` s'applique au `POST` et au `PUT`, avec une seule exception testée
  — un `PUT` qui ne change que `active`. Alternative écartée : garder le renommage (coût de revue disproportionné).
  Réversible.
  *(Annoté en validation P5 de 81-1c : C-1c-24, cité ci-dessus parmi les retraits, est **maintenu pour l'exception
  seule** — sa propre annotation et la fiche le disent ; l'exception est restreinte à la désactivation, C-1c-28.)*
- **C-0-12** (orchestrateur, 2026-12-06, revue de code P3 de 81-5a) — **Rattachement d'une base au groupe d'une ligne
  de TVA, règle unique** : la règle recyclait depuis trois passes (H-1 en P1, M-1 en P2, M-1 en P3). Une ligne de base
  qui prend un code rejoint le plus petit groupe de ce code qui porte une ligne `tax` sans aucune ligne de base, que
  cette ligne `tax` ait ou non une base déclarée ; sinon un numéro libre. Quand une base rejoint un groupe dont la ligne
  `tax` porte une base déclarée, **cette base déclarée est effacée** (champ masqué comme pour tout groupe qui a des
  bases) : le groupe devient ordinaire, comparé à la somme de ses bases, avec son avis d'écart s'il y a lieu ; aucune
  valeur n'est envoyée que l'écran ne montre pas. Une ligne `tax` devenue base au changement de compte fait de même.
  Une ligne dont le code est rechoisi tel quel (groupe et rôle inchangés) n'efface rien : une écriture relue garde sa
  base déclarée. *Remplace* C-5a-r2-1 (filtre « sans base déclarée » retiré). *Alternatives écartées* : groupe neuf à
  bouton refusé (motif dédié, une règle de plus) ; avis « comparée à sa seule base déclarée » (deux comparaisons dans un
  groupe). *Réversibilité* : totale (fonctions pures du frontal).
- **C-0-6** (orchestrateur, 2026-12-05, demande du coordinateur pour l'Epic 82) — 81-4b livre ses fonctions de
  contrôle sous une forme **réemployable** par d'autres routes : `proposer_code`, `controler_lignes`, `scinder_tva` et
  le calcul de l'attendu de l'avertissement base × taux (AC-5), publics dans `kesh-core` (et, pour ce qui lit la base,
  dans `kesh-db`), et non internes à la route ; les fiches 82-1a, 82-2a, 82-3b, 82-4a et 82-5a les appellent par ces
  noms. Sans effet sur le comportement prévu.
- **C-0-7** (orchestrateur, 2026-12-05, même source) — 81-5a, AC-9 (codage tardif des lignes de l'assistant d'achat) :
  réduit au minimum, l'assistant de 82-1b le remplaçant. 81-5a ne code pas les lignes de l'assistant ; le calcul
  de l'assistant reste inchangé et ses lignes restent sans code (l'utilisateur peut les coder à la main par la colonne).
  Évite d'écrire du code jeté ; sans effet sur ce que la conception prévoit à terme (TVA-2.1).
- **C-0-2** (orchestrateur, 2026-12-03) — Décompte de modules de la règle de splitting préventif : seuls les crates
  Rust et paquets npm comptent ; les manuels et `docs/` n'en sont pas. tva1-3 (cinq modules) n'est donc pas découpée
  malgré le signal de sa fiche ; tva1-1 (six crates avec `kesh-seed`) l'est. Réversible : découpe possible à la
  validation si une passe relève une non-convergence.
- **C-0-3** (orchestrateur, 2026-12-03) — Signal de splitting de tva1-2 (P3 : trois MEDIUM venus des remédiations
  précédentes, recyclage) déclaré et non appliqué : sévérité décroissante (5, 7, 3 MEDIUM), quatre modules. La P4
  relit toutes les remédiations au code. Découpe serveur / écrans possible si la P4 recycle encore.
- **C-0-4** (orchestrateur, 2026-12-04, écrit en validation P5 de tva1-4a) — Le dispositif de verrous sur les codes
  TVA (lectures verrouillantes, fonctions `*_locked`, ordre `companies` → code, rejeu des routes des codes, tests à deux
  connexions) recyclait des défauts depuis trois passes (P1 → P4) : il est remplacé par le plus simple. (1) L'intégrité
  repose sur les clés étrangères `RESTRICT` : un `DELETE` de code employé échoue en 1451, traduit en
  `409 VAT_CODE_IN_USE` ; une ligne ou un compte qui vise un code supprimé entre-temps échoue en 1452, traduit en `400`
  nommant le champ (`lines[].vat.codeId` / `defaultVatCodeId`) ; aucune lecture verrouillante neuve, aucune fonction
  `*_locked` / `*_for_update`, aucun rejeu ajouté. (2) Le gel des champs structurants d'un code employé reste contrôlé
  sans verrou : la fenêtre de course (première utilisation pendant un `PUT` du code) est une limite écrite (fiche,
  `docs/api-external.md`), avec une issue à ouvrir. (3) Les AC, tâches, tests de concurrence et obligations reportées
  sur tva1-4b qui en dépendaient sont retirés. Sans effet sur le comportement visible hors de ces courses.
  Alternatives : garder le dispositif (recyclage constaté) ; verrou sentinelle sur toute écriture codée (sérialise la
  saisie). Réversible : un verrou se rajoute sans changer le contrat.
  *(Précisé en validation P6 de tva1-4a : « aucun rejeu ajouté » vaut pour les lectures et les routes d'écriture ; le
  `DELETE` d'un code est rejoué sur interblocage, décision de l'orchestrateur, C-4a-p6-1.)*
- **C-0-5** (orchestrateur, validation P6 de 81-5a, 2026-12-05) — **La ligne de TVA du formulaire d'écriture s'ajoute
  sur un bouton explicite** du groupe, « Ajouter la ligne de TVA » : le clic calcule base × taux à la date courante une
  fois, insère la ligne `tax` liée (et la part non déductible si `deductiblePct` < 100), puis la ligne n'est plus jamais
  recalculée ni retirée d'office ; l'écart éventuel s'avertit, comme pour une ligne retouchée. Le bouton n'est pas
  offert sans statut assujetti de la date, méthode effective, taux à la date, compte du rôle actif et imputable, base
  lisible et non nulle, ni quand l'écriture porte une ligne sans code sur le compte de TVA voulu. **Aucun rattrapage**
  des propositions : un compte choisi quand la demande ne peut pas partir (date illisible, colonne masquée) garde une
  cellule de code vide et visible. La proposition du code reste automatique au choix du compte, sans écraser un code
  choisi. Les lignes de l'assistant d'achat sont codées ensemble ou pas du tout (compte désigné sans rôle : aucune).
  Motif : la génération automatique a recyclé des défauts de la P1 à la P5 (P1 H-1, puis P4 M-1, P5 M-1, M-2, M-3) ; la
  conception dit seulement « ligne de TVA générée et liée » (§ 12, ligne 1.5). Alternative : génération d'office
  (C-5-4, C-5-15, C-5-27 c, C-5-29 a et b) ; écartée. **Remplace** C-5-4, C-5-15, C-5-19 c, la part « marques » de
  C-5-23 (`vatMark`, « TVA retirée »), C-5-27 c et C-5-29 a et b ; garde C-5-3, C-5-27 a et b, C-5-29 c, `uid`,
  `showVatCodeField`, `isVatAccountRole`. Tranche Q-5-1. Réversible (une génération d'office peut revenir sur le
  bouton, ses entrées étant les mêmes).
- **C-0-1** (kickoff) — Plafond de la story de solde fixé à 4 issues. Alternative : 2 (Epic 56) ; écartée, l'epic
  porte trois migrations et un écran neuf. Réversible au kickoff suivant.

### Story tva1-1 — Codes TVA (fiche du 2026-12-03)

- **C-1-1** — `methods` en **trois colonnes booléennes** (`valid_effective`, `valid_net_tax_rate`, `valid_flat_rate`)
  avec `CHECK` « au moins une ». Alternatives : type `SET` MariaDB (décodage en chaîne, et un élargissement serait un
  `MODIFY COLUMN`, breaking à la lettre de P3) ; table de liaison (une jointure de plus à chaque proposition de code).
  Une méthode future s'ajouterait par `ADD COLUMN`, non breaking. Réversible avant publication.
- **C-1-2** — **Pas de colonne `activity_id`** en tva1-1 : la conception (§ 9.1) l'ajoute en TVA-6.1 avec sa table
  cible `vat_activities` ; un `ADD COLUMN` nullable y est non breaking, et une colonne sans clé étrangère ni usage
  serait du schéma mort. Alternative : la déclarer dès maintenant (principe 7) ; écartée, le principe vise les
  valeurs d'énumération, non les colonnes.
- **C-1-3** — `form_box` et `rate_category` **sans liste fermée en base** (seulement une plage et « non vide ») ; les
  règles vivent dans `kesh-core` (`valider_code`) et l'API. Motif : les chiffres du formulaire changent avec les
  formulaires de l'AFC, et `vat_rates.category` est ouverte par décision de la Story 11-1 ; une liste en `CHECK`
  imposerait une migration breaking à chaque changement. `kind` reste en liste close (cinq valeurs, principe 7).
- **C-1-4** — La catégorie `exempt` est **refusée** comme `rate_category` d'un code : les régimes à 0 % se disent par
  le genre et le chiffre (220, 230, 900/910), catégorie `NULL`. C'est ce qui ferme #394 au niveau des codes.
- **C-1-5** — Les libellés du jeu suisse sont des **clés i18n** (`vat-code-std-…`) résolues à l'écran, patron des
  libellés de `vat_rates` (`product-vat-normal`) ; un libellé saisi par l'utilisateur est du texte libre.
- **C-1-6** — Contenu et codes courts du jeu suisse : dix-sept codes (`VN`, `VR`, `VS`, `220`, `230`, `900`, `910`,
  `400N/R/S`, `405N/R/S`, `383`, `410`, `415`, `420`), aucune équivalence ; `205`, `221`, `225` et `280` ne sont pas
  livrés (hors de la liste de la conception), l'utilisateur les crée au besoin.
  *(Amendé en validation P7 de tva1-1a par C-1-27 : vingt et un codes, `205`, `221`, `225` et `280` compris.)*
- **C-1-7** — `vat_codes` et `vat_code_equivalences` inscrites aux **absences admises** de l'import
  (`ABSENCES_ADMISES_EPIC_37`) : une sauvegarde antérieure se réimporte, tables vides. Le nom de la constante, propre
  à l'Epic 37, est gardé (renommage laissé à une story de dette). Alternative : refuser les sauvegardes antérieures
  (400) ; écartée, ce serait fermer la fenêtre d'import pour des tables de référentiel réinstallables d'un geste.
- **C-1-8** — Les deux tables entrent dans l'**export CSV global** (données comptables relues avec les lignes codées
  des stories suivantes). Alternative : `TABLES_HORS_EXPORT` avec motif.
- **C-1-9** — `DELETE` **supprime** un code sans emploi et refuse un code employé (`409 VAT_CODE_IN_USE`) ; les champs
  structurants (`kind`, `form_box`, `rate_category`, méthodes) d'un code employé sont figés. Les emplois sont lus
  d'une liste close gardée par un test sur les clés étrangères qui référencent `vat_codes`.
- **C-1-10** — Les équivalences s'écrivent par le `PUT` du code (remplacement complet), sans route propre.
- **C-1-11** — Les taux 2018-2023 font partie du jeu : installés à l'onboarding comme par l'action ; un taux qui
  chevaucherait un taux actif de sa catégorie n'est pas inséré, et le compte rendu le dit.
- **C-1-12** — La société de démonstration (`kesh-seed`) reçoit le jeu, pour que la démonstration et les captures le
  montrent.
- **C-1-13** — Une seule entrée d'audit `vat_code.swiss_set_installed` (compte rendu complet, taux compris), et non
  une entrée par code et par taux.
- **C-1-14** — Écran réservé à l'Administrateur (patron de *Taux de TVA*) ; routes dans un fichier neuf
  `routes/vat_codes.rs` (tva1-2 modifie `routes/vat.rs` en parallèle) ; colonne `version` pour le verrou optimiste.
- **C-1-15** — tva1-1 est découpée en **tva1-1a** (serveur : migration, catalogue, dépôt, onboarding et démo, API,
  sauvegarde et export, libellés du jeu, `docs/api-external.md`, cinq modules) et **tva1-1b** (écran, messages, manuels,
  test G1, E2E et captures, trois modules). Le test G1 va avec le manuel (1b) : il ne lit que les manuels, donc reste
  vert en 1a ; les clés de libellé du jeu vont en 1a (le catalogue les référence), les messages de l'écran en 1b ;
  le seul E2E de 1a est la non-régression des specs `vat-rates*`. Alternative écartée : mettre l'API dans la fille de
  l'écran (rompt la dépendance 1b → 1a). Réversible tant que les fiches ne sont pas en développement.
- **C-1-16** (tva1-1a, validation P1) — Le jeu installe aussi `exempt` 0.00 du 2018-01-01 au 2024-01-01 (libellé
  `product-vat-exempt`) : les documents choisissent un taux jusqu'à TVA-5, et `exempt` n'est valide que dès 2024 ;
  sans lui, le contrôle à la date (tva1-2) refuserait tout document à 0 % daté de 2018 à 2023. Alternative : le
  laisser à tva1-2 ; écartée, c'est le jeu qui porte les taux de 2018-2023. Réversible avant publication.
- **C-1-17** (tva1-1a, validation P1) — `GET /vat-rates` gagne `?date=AAAA-MM-JJ` (taux valides à cette date) ;
  le filtre par défaut (sans taux échu) ôterait sinon aux documents datés d'avant 2024 leur taux, et l'écran de
  facture refuserait un brouillon qui le porte. **Passage à tva1-2** : les formulaires de facture, d'avoir, de facture
  fournisseur et l'assistant d'achat demandent les taux à la date du document ; à recopier dans la fiche de tva1-2.
  Alternative : abandonner le filtre par défaut (les taux 2018-2023 paraîtraient dans toutes les listes) ; écartée.
- **C-1-18** (tva1-1a, validation P1) — La fixture de test partagée `kesh_db::test_fixtures::seed_accounting_company`
  (préréglages des E2E, 129 fichiers de tests) **n'installe pas** le jeu : l'y mettre changerait l'état de toute la
  suite pour un gain nul ; un test ou un E2E qui veut des codes appelle l'installation. Alternative : l'installer
  (la fixture se dit « reflet de l'état de production ») ; écartée pour son rayon d'impact. Réversible.
- **C-1-12, précisé** (tva1-1a, validation P1) — « la société de démonstration » est `kesh_seed::seed_demo`
  (`lib.rs:429`) ; la fixture du serveur MCP (`pieges.rs`, `societe_complete`) n'installe pas le jeu.

- **C-1-19** (tva1-1a, validation P2) — L'entrée d'audit `vat_code.swiss_set_installed` n'est écrite que si le compte
  rendu porte au moins un code ou un taux **installé**, et par un **écrivain unique** (`vat_codes::trace_swiss_set_in_tx`,
  `for_actor`) appelé par `finalize`, `seed_demo` et la route. Motif : patron de `vat_rate.created` (un taux réellement
  inséré), pas d'entrée de bruit au second `finalize`, une seule occurrence littérale de l'action pour
  `audit_label_registry.rs`. Alternative : écrire toujours l'entrée ; écartée. Réversible.
- **C-1-20** (tva1-1a, validation P2) — `vat_codes.code` reste en collation `utf8mb4_unicode_ci` (comme `vat_rates` ;
  une collation binaire est refusée au décodage par sqlx, C-37-1-1) : l'unicité est donc insensible à la casse et au
  remplissage ; le code est rogné par l'API, l'existence se décide par la base, le tri se fait en Rust. Alternative :
  `utf8mb4_bin` sur `code` ; écartée (décodage). Réversible avant publication.
- **C-1-21** (tva1-1a, validation P2) — Le compte rendu de l'installation du jeu est **détaillé** (listes de codes et de
  taux installés et ignorés, avec `reason` `overlap` ou `exists`), non des compteurs : l'écran de tva1-1b dit « ignorés et
  pourquoi ». Même forme dans le détail de l'audit. Réversible.
- **C-1-22** (tva1-1a, validation P2) — La migration est en `CREATE TABLE` simple (verdict P5 `tracked-by-sqlx`), non en
  `IF NOT EXISTS` : le test de garde des absences admises exige `CREATE TABLE <nom>`. Alternative : adapter le test ;
  écartée (assouplir une garde pour excuser une forme). Réversible avant publication.
- **C-1-23** (tva1-1a, validation P3) — Les taux 2018-2023 non nuls portent des clés de libellé **propres**,
  `product-vat-{normal,special,reduced}-2018` (« 7,70 % — Taux normal (2018-2023) »…), et le 0 % garde
  `product-vat-exempt` ; ils sont déclarés dans l'ordre de `DEFAULT_SWISS_RATES` (normal, special, reduced, exempt).
  Motif : le texte des clés 2024 porte le taux en vigueur (`product-vat-normal = 8,10 % — Taux normal`), si bien qu'un
  taux de 7.70 s'afficherait « 8,10 % ». Alternative : retirer le taux du texte des clés existantes ; écartée (change
  l'affichage de toutes les listes et des tests d'écran, hors périmètre). Réversible avant publication.
- **C-1-24** (tva1-1a, validation P4) — Le test du texte des clés de taux 2018-2023 tient une table `(locale,
  graphie)` : virgule en `fr-CH` et `it-CH`, point en `de-CH` et `en-CH`, comme les clés de 2024. Les clés de l'audit de
  l'installation du jeu sont en snake_case (convention des entrées neuves). Le `DELETE /vat-codes/{id}` rend `204`.
  Alternatives : une graphie unique (fausse en `de-CH` et `en-CH`) ; des clés d'audit en camelCase (celles de la
  réponse). Réversible avant publication.
- **C-1-25** (tva1-1a, validation P5) — Les corps des mutations de `/vat-codes` se lisent par un extracteur déclaré par
  `impl_validation_extractor!` (tout rejet du corps en `400 VALIDATION_ERROR` JSON), et `kind`, les valeurs de
  `methods`, `equivalences[].method` et `deductiblePct` se reçoivent en chaîne, analysées dans le handler pour que le
  refus nomme le champ. Motif : l'AC-11 promet un `400` qui nomme le champ, que le patron `Json<…>` nu de
  `routes/vat.rs` (`422` d'Axum) ne tient pas. Alternative : `Json<…>` nu et types serde (refus en `422` texte, contrat
  différent de la fiche). Réversible avant publication.

- **C-1-26** (tva1-1a, validation P6) — *Contexte* : `finalize` et `seed_demo` insèrent les taux de 2024 avant d'installer le jeu, si bien que
  la séquence réelle est `vat_rates → vat_codes → vat_rates`, non `vat_codes → vat_rates` comme la fiche l'écrivait. *Retenu* : écrire la
  séquence réelle au Pattern 5 et au doc-comment de `final_body` ; l'interblocage entre chemins est exclu par le verrou de société, tenu par
  chacun jusqu'à la fin de sa transaction. *Alternative* : installer le jeu avant les taux de 2024 (réordonne le seed, change l'ordre des
  entrées d'audit des taux, sans gain). *Réversibilité* : totale, sans effet sur le comportement du produit.

- **C-1-27** (tva1-1a, validation P7, décision de l'orchestrateur ; ferme Q-1-5) — *Contexte* : la conception est
  générique, et son § 1.1 énumère parmi les `form_box` les chiffres 205, 220, 221, 225, 230 et 280 ; le jeu de dix-sept
  codes (C-1-6) n'en couvrait que 220 et 230. *Retenu* : le jeu porte vingt et un codes, avec `205` (`sale`, 205,
  catégorie `normal`, option art. 22 LTVA), `221` (`sale`, 221, prestations fournies à l'étranger), `225` (`sale`, 225,
  procédure de déclaration) et `280` (`sale`, 280, divers), valides dans les trois méthodes ; libellés d'après l'objet
  des chiffres de l'eCH-0217 (`droit-tva.md` § 9.2), base légale, catégorie du `205` et méthodes « à confirmer »
  (Q-1-2). Un test de `kesh-core` exige que les `form_box` du jeu égalent la liste du § 1.1 sans 200 (total calculé
  par le rapport), plus 383. *Alternatives* : dix-sept codes et l'utilisateur crée les autres (proposition d'origine de
  Q-1-5, écartée : une société qui opte ou facture à l'étranger n'aurait rien pour coder ses lignes) ; un `205` par
  catégorie de taux (écarté : l'option se pratique surtout au taux normal, l'utilisateur ajoute les autres).
  *Réversibilité* : données du jeu, modifiables et désactivables par l'utilisateur ; avant publication, la constante
  se corrige sans migration.

- **C-1-28** (tva1-1a et tva1-1b, validation P8) — *Contexte* : deux tables entrent dans l'export global, dont le
  nombre (31) est écrit au manuel utilisateur (`user-manual.tex:5362`), dans la clé `export-global-content-includes`
  des quatre catalogues et dans son repli Svelte (`export/+page.svelte:76`) ; la Story 37-2 avait dû porter 30 à 31 aux
  mêmes sites. *Retenu* : 33 partout ; manuel et catalogues à tva1-1a (modules déjà touchés), repli Svelte à tva1-1b
  (seule story qui touche le frontend ; la borne de cinq modules de tva1-1a reste tenue). *Alternatives* : le repli
  Svelte à tva1-1a (écarté : sixième module) ; ne rien dire du nombre (écarté : un texte faux). *Réversibilité* :
  totale, textes seuls.
  *(Révisé au développement de tva1-1a, C-1a-dev-1 : le repli Svelte passe à tva1-1a.)*

### Story tva1-1a — développement (2026-12-03)

- **C-1a-dev-1** — *Contexte* : recontrôle (5) de l'étape 0 : `frontend/src/lib/shared/vocabulaire-analytique.test.ts`
  exige que le repli Svelte de `export-global-content-includes` égale sa valeur `fr-CH` ; changer le catalogue sans le
  repli fait rougir le gate frontend de tva1-1a. *Retenu* : le repli de `export/+page.svelte:76` change dans tva1-1a,
  avec le catalogue (une ligne de texte, aucun code frontend). *Alternatives* : laisser le repli à tva1-1b (écarté :
  gate rouge entre les deux stories) ; ne pas toucher le catalogue (écarté : AC-14). *Réversibilité* : totale ;
  tva1-1b n'a plus à toucher ce repli.
- **C-1a-dev-2** — *Contexte* : AC-12, filtre par défaut et `?date=` de `GET /vat-rates`. *Retenu* : filtrage en Rust
  dans le handler (`routes/vat.rs`), sur `list_active_for_company` inchangé ; aucune fonction de dépôt neuve dans
  `repositories/vat_rates.rs`, que tva1-2 modifie en parallèle. *Alternatives* : une requête SQL datée au dépôt
  (écartée : conflit avec tva1-2, gain nul sur des listes de quelques lignes). *Réversibilité* : totale.
- **C-1a-dev-3** — *Contexte* : AC-9, `vat_rate_rows_json` du test `production_path`. *Retenu* : `ORDER BY id LIMIT 4`
  (les taux de 2024, seuls tracés en `vat_rate.created`) ; les taux 2018-2023 sont vérifiés au détail de l'entrée
  `vat_code.swiss_set_installed`. *Alternatives* : comparer aux huit (écarté : l'entrée `vat_rate.created` n'en trace que
  quatre). *Réversibilité* : totale, test seul.
- **C-1a-dev-4** — *Contexte* : les deux refus `409` neufs. *Retenu* : deux variantes d'`AppError`
  (`VatCodeDuplicate { code }`, `VatCodeInUse { id }`), messages par les clés `error-vat-code-duplicate` et
  `error-vat-code-in-use` des quatre catalogues, `details` (`code`, `id`). Les `400` de validation restent des messages
  français littéraux préfixés du champ (`kind : …`, `equivalences[1] : …`), patron de `routes/vat.rs`.
  *Réversibilité* : totale.
- **C-1a-dev-5** — *Contexte* : `formBox` reçu comme nombre. *Retenu* : `Option<i64>`, borné en Rust (un nombre hors
  de `u16` ou d'un chiffre admis nomme `formBox`) ; une chaîne à la place d'un nombre rend le message générique de
  l'extracteur, comme tout champ numérique du dépôt. *Réversibilité* : totale.
- **C-1a-dev-6** — *Contexte* : régénération du squash par `scripts/regen-test-schema.sh` sur le serveur de la place 1 ;
  le client `mariadb-dump` de la station exige TLS par défaut, refusé par le serveur. *Retenu* : `MYSQL_HOME` vers un
  `my.cnf` hors dépôt (`skip-ssl`), sans toucher au script ; le client de la station écrit des en-têtes conditionnels
  `/*!40101 …*/` au lieu de `/*!50503 …*/` : diff cosmétique sur tout le fichier, schéma vérifié par le rejeu du script
  et par `test_schema_guard`. *Alternatives* : éditer le squash à la main (interdit). *Réversibilité* : la
  prochaine régénération par un autre client remet l'autre forme.
- **C-1a-dev-7** — *Contexte* : `docs/api-external.md` date chaque nouveauté par un numéro de version, inconnu tant que
  la release de l'epic n'est pas taguée. *Retenu* : « *depuis la release de l'Epic 81* », à remplacer par le numéro
  à la préparation de la release. *Réversibilité* : texte seul.
- **C-1a-dev-8** — *Contexte* : P8 et le registre `crates/kesh-db/migrations.sha384` (garde
  `published_migrations_keep_their_checksums`), qui exige la ligne de toute migration présente. *Retenu* : la ligne de
  `20261203000001` y est ajoutée dès cette story ; toute retouche de la migration avant la fusion dans l'epic doit
  la mettre à jour. *Réversibilité* : totale avant publication.

### Story tva1-1a — revue de code P1 (2026-12-03)

- **C-1a-rp1-1** — *Contexte* : L-1 de la revue P1, le squash régénéré par le client de la station changeait les
  en-têtes conditionnels de tout le fichier (C-1a-dev-6), d'où un conflit sur chaque table à chaque fusion avec un
  epic qui régénère par l'autre client. *Retenu* (décision de l'orchestrateur) : squash **minimal** — le fichier de
  la branche de l'epic, plus le compte de migrations de l'en-tête (99 → 100) et les deux tables neuves, à leur place
  alphabétique et dans la forme de l'en-tête d'origine (`/*!50503 …*/`) ; contrôlé par `test_schema_guard` (nextest
  complète). Remplace C-1a-dev-6 pour la forme du fichier. *Alternatives* : garder la régénération complète
  (conflits) ; corriger le script (hors périmètre). *Réversibilité* : toute régénération par le script.
- **C-1a-rp1-2** — *Contexte* : H-1 de la revue P1, la base compare les catégories en `utf8mb4_unicode_ci`.
  *Retenu* : la catégorie reçue est remplacée par la graphie **canonique** relue dans `vat_rates` (première ligne
  par `id`), et le refus `exempt` porte sur cette graphie (sans casse en `kesh-core` en plus). *Alternatives* :
  comparer sans casse ni accent en Rust (les accents exigeraient la collation de la base). *Réversibilité* : code seul.
- **C-1a-rp1-3** — *Contexte* : M-1 de la revue P1, `PUT` d'une source dont la cible a été désactivée. *Retenu* : une
  équivalence déjà portée par le code (même méthode, même cible) se garde sans le contrôle `active` ; une équivalence
  neuve vers un code inactif reste refusée. À reprendre par l'écran de tva1-1b (renvoyer les équivalences telles
  quelles). *Réversibilité* : code seul.

### Story tva1-4 — Ligne d'écriture codée, côté serveur (fiche du 2026-12-04)

- **C-4-1** — Migration `20261204000001_journal_lines_vat.sql`, postérieure à `20261203000003` de tva1-3. Réversible
  avant publication.
- **C-4-2** — Un seul champ `vat: Option<LineVat>` sur `NewJournalEntryLine` (et un objet `vat` dans la requête et la
  réponse de l'API, omis quand absent), patron de `foreign` (Story 37-3a). Alternatives : quatre champs à plat (quatre
  lignes de plus à chaque site de construction, JSON moins lisible) ; un `Default` (contraire au principe du type).
  Réversible avant publication.
- **C-4-3** — Index `idx_jel_vat_code (vat_code_id, entry_id)` ; la date vit sur `journal_entries` et son index
  `(company_id, entry_date)` existe déjà. Alternative : dénormaliser la date sur la ligne (colonne de plus, à tenir
  au `PUT`) ; écartée, mesure de performance laissée à TVA-3. Réversible (index seul).
- **C-4-4** — `vat_base_amount` positif, sens donné par le côté de la ligne ; `CHECK` de cohérence (tout ou rien,
  groupe 1-999, base sur rôle `tax`/`tax_deferred` seulement), en plus de la liste des quatre rôles. Alternative : les
  règles en Rust seulement ; écartée, la forme est stable (patron `chk_jel_fx_all_or_none`). Assouplir un `CHECK` plus
  tard reste hors de la liste de P3.
- **C-4-5** — Rôles différés **non singletons** : `singleton_role` inchangée (la modifier serait un `MODIFY COLUMN`),
  plans comptables inchangés. Alternative : singletons (garde des plans `chart_of_accounts/mod.rs:787` → comptes neufs
  dans les trois plans, rien pour les sociétés existantes). Question Q-4-3.
- **C-4-6** — `chk_accounts_role` supprimée puis recréée à douze valeurs, **sans** marqueur `-- breaking-skip-bump:` :
  l'opération n'est pas dans la liste de P3 et élargit la liste ; commentaire SQL explicatif. Alternative : le marqueur
  par prudence ; écartée (P4 vise les opérations listées). La passe de validation peut le contester.
- **C-4-7** — L'écran des comptes (liste des rôles, libellés `account-role-*`, tests de longueur du frontend) est
  laissé à tva1-5 : tva1-4 ne touche aucun fichier du frontend. Un compte de rôle différé posé par l'API s'affiche
  d'ici là sans libellé propre.
- **C-4-8** — Rôles `base_deferred` et `tax_deferred` admis par la base, **refusés par l'API** (`400
  VAT_ROLE_DEFERRED_NOT_SUPPORTED`) jusqu'à TVA-7. Réversible (TVA-7 lève le refus).
- **C-4-9** — Le contrôle des doublons du `POST` ignore les attributs de TVA.
- **C-4-10** — La contre-passation recopie les attributs de TVA (débit et crédit permutés) et ne les contrôle pas :
  elle reflète une écriture acceptée. Alternative : la contrôler (bloquerait une contre-passation datée d'une année
  non assujettie).
- **C-4-11** — Colonnes neuves **hors** `ABSENCES_ADMISES_EPIC_37` (précédent 47-1 ; la règle générique tolère une
  colonne nullable absente). Alternative : les y inscrire (patron 37-3a).
- **C-4-12** — `journal_entry_lines.vat_code_id` et `accounts.default_vat_code_id` sont deux **emplois** (`ON DELETE
  RESTRICT`) : un code défaut d'un compte ne se supprime pas et ses champs structurants se figent. Alternative : le
  défaut en `ON DELETE SET NULL`, hors emplois (modification des comptes sans entrée d'audit) ; écartée.
- **C-4-13** — La proposition est servie par une route de lecture `GET /vat-codes/proposal`, source unique pour
  tva1-5. Alternative : recalcul côté client depuis `GET /accounts`, `GET /vat-codes` et le statut (règle dupliquée).
- **C-4-14** — Le serveur ne recopie jamais d'office le défaut du compte sur une ligne reçue sans `vat`. Question Q-4-4.
- **C-4-15** — Au `PUT`, un code inactif déjà porté par l'écriture avant la modification est admis (patron C-1a-rp1-3).
- **C-4-16** — Hors assujettissement, refus des codes `sale` à catégorie de taux, `purchase`, `acquisition`,
  `correction`. Question Q-4-5.
- **C-4-17** — « Compte de TVA » se décide par le rôle du compte (`VatPayable`, `VatRecoverable`, et les variantes
  différées pour le refus d'une base), non par les désignations des paramètres de facturation ; une ligne `tax` exige
  `VatPayable` ou `VatRecoverable`. Question Q-4-2.
- **C-4-18** — Scission : la part non déductible est une ligne ordinaire sans code sur le compte de la charge ; le
  serveur contrôle la part déductible par l'avertissement base × taux × part déductible (`scinder_tva`, arrondi de
  `line_vat_amount`). Question Q-4-1.
- **C-4-19** — Découpage de tva1-4 (sept modules) : tva1-4a (partie A, schéma et transport ; dérogation écrite pour les trois
  crates qui ne reçoivent que `vat: None`) et tva1-4b (partie B, proposition et contrôles, quatre modules). Alternative :
  découpe plus fine du rollout mécanique ; écartée, il ne porte aucune règle. Réversible tant que tva1-4a n'est pas développée.
- **C-4a-v1-1** (validation P1 de tva1-4a) — `POST /journal-entries/conversions` partage la ligne de requête de la
  saisie : une ligne d'une conversion qui porte `vat` est **refusée** (`400 VALIDATION_ERROR`, `details.entry`), avant
  la transaction. Alternative : transporter le code comme à la saisie (les contrôles de tva1-4b s'appliqueraient par
  `create_in_tx_with_policy`) ; écartée, une conversion entre devises ne porte pas de TVA, et le refus laisse l'ouverture
  possible plus tard sans rupture. Réversible.
- **C-4a-v1-2** (validation P1 de tva1-4a) — tva1-4a ne lit pas le code reçu : inconnu → `400 FOREIGN_KEY_VIOLATION`
  générique, d'une autre société → enregistré ; remplacés par `400 VAT_CODE_NOT_FOUND` en tva1-4b ; la branche de
  l'epic ne se publie pas sans tva1-4b, et aucun test de tva1-4a ne fige ces comportements. Alternative : porter le rang 1
  de tva1-4b dans tva1-4a ; écartée pour garder la frontière transport / contrôles. Réversible.
- **C-4a-v1-3** (validation P1 de tva1-4a) — `codeId` et `group` reçus en `i64` : un `group` hors 1-999, même hors
  `i16`, rend le `400` de forme ; un type non entier rend le `422` d'Axum, comme `accountId`. Alternative : chaînes
  (patron `ForeignLineRequest`, `400` partout) ; écartée, `accountId` et `projectId` sont déjà des entiers. Réversible
  avant publication.
- **C-4a-v1-4** (validation P1 de tva1-4a) — `defaultVatCodeId` omis de la réponse d'un compte quand il n'est pas posé
  (patron `currency`, `mirrorAccountId`, C-37-9). Alternative : toujours rendu, `null` compris ; écartée, le JSON d'un
  compte sans défaut changerait. Réversible avant publication.
- **C-4a-v1-5** (validation P1 de tva1-4a) — Concurrence des emplois : `PUT` et `DELETE /vat-codes/{id}` lisent la
  ligne du code `FOR UPDATE` puis comptent les emplois en lecture verrouillante (`LOCK IN SHARE MODE`), les écritures
  et les comptes ne prenant pas le verrou sentinelle de la société. Alternative : faire prendre le verrou sentinelle à
  toute écriture codée ; écartée, elle sérialiserait toute la saisie d'une société. Réversible.
  *(Retiré en validation P5 de tva1-4a : C-0-4.)*
- **C-4a-p2-1** (validation P2 de tva1-4a) — `accepts_account_type` ne change pas pour `VatPayableDeferred` et
  `VatRecoverableDeferred` : son bras `_` accepte déjà actif et passif (décision D1 de la 14-3a). Alternative : fixer le
  côté (passif / actif) des rôles différés ; écartée, contraire à D1 (le plan de l'utilisateur décide du côté).
  Réversible.
- **C-4a-p2-2** (validation P2 de tva1-4a) — `AccountUpdate` porte le défaut par un type à trois états
  `DefaultVatCodeChange` (`Unchanged`, `Clear`, `Set`), patron `MirrorChange` ; les refus du défaut se jugent dans la
  transaction du dépôt, sous le verrou de la ligne du compte. Alternative : `Option<i64>` et contrôles en pré-vol de la
  route ; écartée, elle ne distingue pas « absent » de « `null` » et laisse une course avec l'archivage. Réversible.
- **C-4a-p2-3** (validation P2 de tva1-4a) — Le refus de `vat` dans une conversion se lit sur les lignes de la requête,
  avant `parse_entry_body` ; un `vat` de mauvais type rend le `400` de l'extracteur `ConversionBody` (et non le `422`
  de `POST` / `PUT`), écrit à `docs/api-external.md`. Alternative : refuser après l'analyse de forme ; écartée, un `vat`
  mal formé et un `vat` bien formé recevraient des messages différents pour la même raison. Réversible.
- **C-4a-p2-4** (validation P2 de tva1-4a) — Les lectures verrouillantes de la concurrence des emplois sont deux
  fonctions neuves du dépôt (`find_by_id_for_company_for_update`, `references_of_for_update_in_tx`) ; les fonctions
  existantes restent non verrouillantes, tva1-4b lisant le code de chaque ligne à chaque écriture. Alternative : rendre
  les fonctions existantes verrouillantes ; écartée (sérialisation de la saisie sur la ligne du code). Réversible.
  *(Précisé en validation P3 de tva1-4a, C-4a-p3-1 : la première fonction devient
  `find_by_id_for_company_locked` à deux modes ; le motif « sérialisation » ne vaut que pour un `FOR UPDATE`.)*
  *(Retiré en validation P5 de tva1-4a : C-0-4, aucune fonction verrouillante neuve.)*
- **C-4a-p2-5** (validation P2 de tva1-4a) — `LineVat` dérive `Debug, Clone, PartialEq, Eq, Serialize, Deserialize`,
  `VatLineRole` aussi et `Copy` : `JournalEntryLineDraft` les dérive et porte le champ. Sans alternative utile (le
  brouillon ne compilerait pas). Réversible.
- **C-4a-p2-6** (validation P2 de tva1-4a) — `insert_lines` nomme les quatre colonnes de TVA dans ses deux `INSERT`
  (NULL liés pour une ligne sans `vat`), les montages de schéma antérieur recevant les colonnes neuves. Alternative :
  ne nommer les colonnes que pour une ligne codée (quatre formes d'`INSERT`) ; écartée, la lecture exige de toute façon
  les colonnes sur ces montages. Réversible.
- **C-4a-p3-1** (validation P3 de tva1-4a) — Le code TVA lu pour une écriture qui le pose se lit en **lecture courante
  partagée** (`LOCK IN SHARE MODE`) : le défaut d'un compte dès tva1-4a, le code de chaque ligne en **tva1-4b**. Une
  fonction neuve `find_by_id_for_company_locked(tx, company_id, id, mode)` (`Partage` / `Exclusif`) sert ces lectures
  et celles du `PUT` / `DELETE` d'un code (`Exclusif`). Motif : une lecture non verrouillante peut précéder le commit
  d'un `PUT` structurant ou d'un `DELETE` du code (jugement sur un état ancien, ou `1452` au lieu du refus de forme) ;
  deux verrous partagés ne s'excluent pas, et le contrôle de clé étrangère de l'écriture en prend déjà un — la saisie
  n'est pas sérialisée. Ordre des verrous inchangé (`companies` d'abord dans les deux gestes, puis le code). Alternative :
  lecture non verrouillante et fenêtre écrite comme limite ; écartée, le contrôle de tva1-4b porterait sur un code
  qu'un geste concurrent vient de changer. Réversible.
  *(Retiré en validation P5 de tva1-4a : C-0-4 retient l'alternative — lecture non verrouillante, clés étrangères
  `RESTRICT`, fenêtre écrite comme limite.)*
- **C-4a-p3-2** (validation P3 de tva1-4a) — Un `PUT` d'écriture dont une ligne omet `vat` l'écrit **sans code**
  (sémantique de remplacement, comme `projectId` ; les lignes n'ont pas d'identifiant), écrit à `docs/api-external.md`
  § 8 bis et testé. **tva1-5** : le formulaire de modification relit et renvoie `vat` de chaque ligne (sinon l'écran
  retirerait les codes posés par l'API). Alternative : garder le code d'une ligne « inchangée » ; écartée, rien
  n'identifie une ligne d'un `PUT` à l'autre. Réversible avant publication.
- **C-4a-p3-3** (validation P3 de tva1-4a) — Les champs de `VatLineRequest` sont des `Option` à `#[serde(default)]`
  (patron `ForeignLineRequest`) : un `codeId`, un `role` ou un `group` absent rend le `400` de forme nommant le champ,
  et non le `422` « missing field » d'Axum ; `vat` absent ou `null` = ligne sans TVA. Alternative : champs requis
  (`422`) ; écartée, un client recevrait deux codes pour deux défauts de même nature. Réversible avant publication.
- **C-4a-p4-1** (validation P4 de tva1-4a) — Les routes `PUT` et `DELETE /vat-codes/{id}` rejouent leur transaction
  entière sur interblocage (`crate::retry::retry_app_on_deadlock`) : un cycle existe avec le `PUT` d'une écriture
  (lignes supprimées portant le code, puis réinsertion, contre le décompte verrouillant du code). Alternative : un
  décompte sans verrou sur les lignes (rouvre la fenêtre de C-4a-v1-5) ; écartée. Le `PUT` d'écriture est déjà rejoué.
  Réversible.
- **C-4a-p4-2** (validation P4 de tva1-4a) — Corrige « ordre des verrous inchangé » de C-4a-p3-1, vrai pour un compte,
  faux pour la création d'écriture : l'ordre à tenir est `companies` → code ; à la création, tva1-4b prend `companies`
  en partage (avancé, non neuf : l'en-tête le prend) avant la première lecture d'un code, seulement si une ligne porte
  `vat` ; à la modification, la lecture précède le `DELETE` des lignes. Alternative : lire le code après l'en-tête
  (le refus de forme viendrait après une écriture à défaire). Réversible.
- **C-4a-p4-3** (validation P4 de tva1-4a) — Les tests de concurrence des emplois : le détenteur du code est une
  **modification** d'écriture (la création et le compte prennent `companies` d'abord, la sentinelle bloquerait avant le
  verrou du code) ; le test du compte affirme l'attente sur `companies` ; mutation du `FOR UPDATE` constatée. Sans
  alternative utile (un test qui ne peut pas rougir ne protège rien). Réversible.
  *(C-4a-p4-1 à C-4a-p4-3 retirés en validation P5 de tva1-4a : C-0-4 — ni rejeu des routes des codes, ni ordre de
  verrous imposé à tva1-4b, ni test à deux connexions.)*
- **C-4a-p5-1** (validation P5 de tva1-4a, application de C-0-4) — Traductions : la 1451 d'un `DELETE /vat-codes/{id}`
  se traduit **dans la route** (`409 VAT_CODE_IN_USE`, `details.id` pris au chemin, le message de MariaDB ne portant
  pas l'identifiant du parent), sur le préfixe `Cannot delete or update a parent row` (toute clé vers `vat_codes` qui
  n'est pas un emploi est `CASCADE`) ; les 1452 de `fk_jel_vat_code` et `fk_accounts_default_vat_code` dans la
  traduction **globale** (nom de contrainte et préfixe `Cannot add or update a child row`, patron #184), en
  `400 VALIDATION_ERROR` nommant le champ, clé i18n `error-vat-code-reference-unknown` ; tests sans concurrence (forme
  du message au dépôt, traduction en unitaire). Alternatives : un numéro d'erreur porté par `DbError` (changement de
  la variante partagée, hors périmètre) ; un code d'erreur dédié (`VAT_CODE_NOT_FOUND` appartient à tva1-4b, avec
  `details.line`, que la 1452 ne peut pas fournir). Réversible.
  *(C-4a-v1-2 précisé du même coup : un `codeId` inexistant rend ce `400` nommant `lines[].vat.codeId`, et non plus le
  `FOREIGN_KEY_VIOLATION` générique.)*
- **C-4a-p6-1** (orchestrateur, validation P6 de tva1-4a ; remplace la limite (b) écrite en P5) — Le `DELETE
  /vat-codes/{id}` est rejoué sur interblocage au lieu d'écrire l'interblocage `DELETE` d'un code ↔ `PUT` d'une
  écriture qui le garde comme limite : la tentative entière de `delete_vat_code` est enveloppée dans l'enveloppe
  **`AppError`** `crate::retry::retry_app_on_deadlock` (`retry.rs:40`), la 1451 étant traduite dans la tentative et
  tout autre `AppError` (1213 compris) rendu inchangé. Ce n'est pas l'enveloppe `DbError`
  `kesh_db::retry::retry_on_deadlock` qu'emploie `update_journal_entry` (`routes/journal_entries.rs:1195`) : la
  tentative du `DELETE` ouvre sa transaction dans le handler et rend `AppError` ; les deux enveloppes partagent
  `retry_with`. Aucune lecture verrouillante ajoutée ; le `PUT` d'un code n'est pas rejoué ; test de forme (le corps
  de `delete_vat_code` appelle le rejeu avant `delete_in_tx`), pas de test à deux connexions. Alternative : limite
  écrite et issue (P5) ; écartée par l'orchestrateur. Réversible.
- **C-4a-p6-2** (validation P6 de tva1-4a) — Les refus du défaut d'un compte, jugés dans le dépôt, se portent par deux
  variantes neuves de `DbError` : `VatCodeReferenceRefused { field, reason }` (inconnu ou d'une autre société,
  inactif ; réponse `400 VALIDATION_ERROR` nommant le champ, clés `error-vat-code-reference-unknown` et
  `error-vat-code-reference-inactive`, la première étant aussi celle de la traduction des 1452) et
  `VatDefaultOnVatAccount { account_id }` (`400 VAT_DEFAULT_ON_VAT_ACCOUNT`, `details.accountId`). Alternatives :
  `DbError::InvalidInput(String)` (ne porte ni le champ ni l'identifiant) ; un contrôle en pré-vol de la route par le
  pool (écarté en P2 : refus jugés hors transaction). Réversible avant publication.
  *(Précisé en validation P7 de tva1-4a : `account_id` devient `Option<i64>`, C-4a-p7-1.)*
- **C-4a-p6-3** (validation P6 de tva1-4a) — `VAT_ROLE_DEFERRED_NOT_SUPPORTED` est une variante `AppError` dédiée avec
  `details.line` (rang 1-based) et un message sans argument, contrôlée dans `parse_entry_body` après le contrôle du
  rôle et avant celui du groupe. Alternative : un `VALIDATION_ERROR` de forme (perd le code stable que TVA-7 lèvera).
  Réversible (TVA-7 lève le refus).
- **C-4a-p7-1** (validation P7 de tva1-4a) — `VAT_DEFAULT_ON_VAT_ACCOUNT` à la **création** d'un compte : le refus
  précède l'`INSERT`, le compte n'a pas d'identifiant ; la variante porte `account_id: Option<i64>`, `details.accountId`
  posé à la modification, `details` absent à la création. Ordre des refus du défaut : code inconnu ou d'une autre
  société, code inactif, compte de TVA. Alternatives : `details.accountId: null` à la création (un champ toujours
  présent mais vide, contre la convention « omis quand absent ») ; `details.role` (le rôle refusé) à la place de
  l'identifiant (perd le compte visé à la modification). Réversible avant publication.

### Story tva1-4a — développement (2026-12-05)

- **C-4a-dev-1** — `chk_accounts_role` se reconstruit en **deux** instructions `ALTER TABLE` (suppression, puis repose
  sans `IF NOT EXISTS`), constaté au rejeu des migrations sur le serveur de dev ; le squash la reçoit en fin de liste des
  contraintes d'`accounts`, à la place où MariaDB la rend après la repose. Alternative : une seule instruction (forme
  dont le piège `IF NOT EXISTS` est documenté). Réversible avant fusion (P8).
- **C-4a-dev-2** — `baseAmount` : « plus de quatre décimales » se juge sur la valeur **normalisée** (`1.50000` passe,
  `1.23456` est refusé) ; la borne de `DECIMAL(19,4)` est `|v| < 10^15`. Alternative : refuser toute écriture à cinq
  décimales, zéros terminaux compris (refus d'une valeur représentable). Réversible.
- **C-4a-dev-3** — Message des refus de forme de `vat` : `ligne {rang} : lines[{index}].vat.{champ} …`, rang 1-based
  (celui de `details.line`) et index JSON 0-based dans le chemin du champ. Alternative : chemin à index 1-based (contraire
  à la lecture d'un chemin JSON). Réversible.
- **C-4a-dev-4** — L'instantané d'audit d'une ligne (`line_snapshot_json`) et la réponse (`JournalEntryLineResponse`)
  lisent les attributs TVA ainsi : l'audit sur les **colonnes** (un rôle illisible s'écrirait tel quel), la réponse par
  `JournalEntryLine::vat()` (typée, rôle relu par `FromStr`). Un rôle illisible est exclu par `chk_jel_vat_role` ;
  `vat()` le rendrait sans TVA. Alternative : les deux par `vat()`. Réversible.
- **C-4a-dev-5** — Le test de traduction du `DELETE` d'un code (AC-7 (3)) ne fabrique pas d'interblocage 1213 (le type
  `MySqlDatabaseError` n'a pas de constructeur public) : il exige que toute variante autre que la 1451 traverse la
  traduction **inchangée** (même `AppError::Database(DbError::Sqlx(_))`), ce que `is_app_deadlock` lit. Alternative :
  un test à deux connexions provoquant un interblocage réel (non déterministe, exclu par C-0-4). Réversible.
- **C-4a-dev-6** — Les montages des bases antérieures (`tests/common/mod.rs`) reçoivent une liste `COLONNES_TVA`
  (quatre colonnes de lignes, une de comptes, sans contrainte), chaînée à `colonnes_multi_devises` et à
  `colonne_miroir`, et une fonction `colonnes_tva` pour une base d'après le miroir et d'avant la tva1-4a. Alternative :
  rendre les colonnes de TVA facultatives à l'`INSERT` (contraire à C-4a-p2-6). Réversible.

### Story tva1-4b — Ligne codée, contrôles et proposition (validation P1, 2026-12-04)

- **C-4b-v1-1** — Les avertissements de TVA remontent du dépôt par un champ `vat_warnings: Vec<AvertissementTva>` de
  `JournalEntryWithLines` (vide hors contrôle), le refus par `DbError::VatLineRefused(RefusTva)` puis une variante
  `AppError` dédiée. Alternatives : nouveaux types de retour de `create_with_policy` et d'`update` (signatures de
  tous les appelants) ; recalcul des avertissements dans la route (lecture en double, et l'audit, écrit au dépôt, ne
  les aurait pas). Réversible avant publication.
- **C-4b-v1-2** — Le refus `VAT_CODE_NOT_REGISTERED` porte `details.reason` (`not_registered` / `year_not_set`, le
  motif de `StatutTva::NonAssujetti` de tva1-3) et deux messages. Alternative : un message unique (une société
  inscrite dont l'année n'est pas réglée lirait qu'elle n'est pas assujettie). Réversible.
- **C-4b-v1-3** — Hors assujettissement, la proposition rend le défaut du compte s'il est actif et admis par le rang 3
  (`outside`, `sale` sans catégorie), jamais d'équivalent. Alternative : ne rien proposer (une proposition plus
  stricte que les contrôles, sans motif). Réversible.
- **C-4b-v1-4** — En méthode effective, un groupe dont le code a une catégorie de taux et qui n'a aucune ligne `tax`
  reçoit l'avertissement `VAT_AMOUNT_DEVIATION` (`found` = `0.00`) quand l'attendu n'est pas nul. Alternative : ne
  contrôler que les lignes `tax` (la TVA oubliée passerait sans signal jusqu'à la concordance de TVA-3). Réversible.

### Story tva1-1b — validation P1 (2026-12-04)

- **C-1b-1** — *Contexte* : `VatCodeKind::form_boxes()` admet 200 pour `sale`, alors que 200 est le total des
  contre-prestations calculé par le décompte (conception § 3.1, `droit-tva.md` § 9.2) et que le jeu n'en porte aucun
  (AC-6 de tva1-1a). *Retenu* : l'écran ne propose pas 200 ; le serveur l'admet toujours (à tracer en issue par
  l'orchestrateur : refuser 200 serait un changement de tva1-1a). *Alternatives* : le proposer (un code sans effet) ;
  le refuser côté serveur (hors périmètre). *Réversibilité* : totale (table de l'écran).
- **C-1b-2** — *Contexte* : le serveur n'exige pas que la cible d'une équivalence soit du même genre que sa source.
  *Retenu* : l'écran propose les codes actifs valides pour la méthode, autres que le code, groupés par genre, celui du
  code en premier ; aucune restriction de genre. *Alternatives* : restreindre au genre (écarté : plus strict que le
  serveur, sans règle de droit pour l'imposer). *Réversibilité* : totale.
- **C-1b-3** — *Contexte* : les règles de l'AC-4 de tva1-1a (chiffres, catégorie) sont recopiées côté écran pour proposer
  les champs. *Retenu* : un module `vat-codes.rules.ts` en entrées d'une ligne, et un test de `kesh-db` qui l'égale à
  `form_boxes()` et `valider_code` dans les deux sens ; le serveur reste l'autorité. *Alternatives* : route de règles
  côté serveur (écartée : aucune route neuve dans cette story) ; recopie sans garde (écartée : dérive silencieuse).
  *Réversibilité* : totale.
- **C-1b-4** — *Contexte* : le `PUT` remplace tout ; le libellé d'un code du jeu est une clé i18n. *Retenu* : tout
  enregistrement renvoie le `label` brut reçu quand le champ n'est pas modifié ; une saisie modifiée est un texte libre.
  *Alternatives* : toujours renvoyer le texte affiché (écartée : perte de la traduction). *Réversibilité* : totale.

### Story tva1-1b — validation P2 (2026-12-04)

- **C-1b-5** (précise C-1b-1 et C-1b-3) — *Contexte* : la garde du miroir des règles était placée dans un module de
  tests de `kesh-db` (`repositories/vat_codes.rs`), alors que la garde des tables de libellés suit le patron G24 dans
  `crates/kesh-api/tests/textes_coherents.rs` (deux extracteurs de fichiers TypeScript dans deux crates) ; et la table
  « sans 200 » contredisait une égalité « dans les deux sens » avec `form_boxes()`. *Retenu* : les deux gardes dans
  `textes_coherents.rs`, un seul extracteur qui échoue fort (patron de `cles_de_la_table_des_reason`) ; la table de
  l'écran est le miroir exact du serveur, 200 et « vente sans chiffre » compris, et l'exclusion de 200 vit dans une
  constante nommée `CHIFFRES_NON_PROPOSES`, que la garde exige incluse dans `form_boxes()`. *Alternatives* : garde dans
  `kesh-core` (un module de plus) ou dans `kesh-db` (écartée : sans rapport avec la persistance, extracteur dupliqué).
  *Réversibilité* : totale (tests seuls).
- **C-1b-6** — *Contexte* : `lint-i18n-ownership.js` refuse un gabarit `vat-category-…` écrit sous
  `lib/features/vat-codes/` ou `lib/features/vat-rates/` (dossier à tiret : préfixe du dossier exigé). *Retenu* :
  l'assistant de libellé de catégorie vit dans `frontend/src/lib/shared/`, employé par l'écran des codes et par celui des
  taux ; l'entrée de la page des taux à `SITES_GABARIT_ATTENDUS` passe à l'assistant. *Alternatives* : entrée à
  `KNOWN_VIOLATIONS` (écartée : liste de dette) ; un second site de gabarit dans la route (écarté : DRY).
  *Réversibilité* : totale.

### Story tva1-1b — validation P3 (2026-12-04)

- **C-1b-7** — *Contexte* : le test G1 doit admettre sept taux 2018-2023 « sur les lignes du passage », mais le source
  LaTeX est coupé en lignes et un taux n'est pas forcément sur la ligne du repère. *Retenu* : le passage est un bloc
  entre deux commentaires `% taux-2018-2023:debut` / `:fin` (patron de `bloc_marque`, G23) ; G1 en retire le bloc avant
  `perimes` et échoue si un marqueur manque. *Alternatives* : repère sur une seule ligne (écarté : un taux sur la ligne
  suivante rougirait) ; G1 déplacé dans `kesh-api` (écarté : un test de plus déplacé sans rapport avec le sujet).
  *Réversibilité* : totale (test et un commentaire TeX).
- **C-1b-8** — *Contexte* : les deux raisons du compte rendu (`exists`, `overlap`) n'ont pas d'ensemble fermé
  énumérable côté serveur (`RateSkipReason` sans `ALL`), alors que la fiche les rangeait parmi les familles à gabarit et
  à garde croisée. *Retenu* : deux clés littérales, sans gabarit ni garde croisée ; un cas de Vitest par raison.
  *Alternatives* : ajouter `RateSkipReason::ALL` à `kesh-db` (écarté : production de `kesh-db` touchée, nextest et module
  de plus pour deux valeurs). *Réversibilité* : totale.
- **C-1b-9** — *Contexte* : `ANGLE_MORT_CLE_EN_COLONNE` est épinglée à la ligne `vat-rates/+page.svelte:63`, que le retrait
  de `categoryLabel` (C-1b-6) décale. *Retenu* : la ligne se relève après le retrait, par la garde ; le site neuf du
  libellé de code est nommé de même. *Alternatives* : épingler au nom de fonction (écarté : changer la garde sort du
  périmètre). *Réversibilité* : totale.

### Story tva1-1b — validation P4 (2026-12-04)

- *Annotation de C-1b-7 (validation P4, 2026-12-04)* : « admettre sept taux 2018-2023 » se lit « admettre les taux
  2018-2023 » — `TAUX_SUISSES_2018_2023` en porte quatre, dont trois non nuls, que G1 exige dans le bloc.
- **C-1b-10** — *Contexte* : tva1-1b, tva1-2a, tva1-2b et tva1-3 touchent des fichiers communs que la fiche ne
  nommait pas (`vat_rates.rs`, `settings/vat-rates/+page.svelte` épinglé par `ANGLE_MORT_CLE_EN_COLONNE`,
  `user-manual.tex:1704` lu par G1, l'extracteur de G24 que tva1-1b et tva1-3 paramètrent tous deux, les numéros de
  garde). *Retenu* : la seconde arrivée relève la ligne épinglée par la garde, reprend le paramétrage de l'extracteur de
  la première, renumérote ses gardes ; un taux 2018-2023 ne s'écrit dans un manuel que dans le bloc
  `% taux-2018-2023` ; la revue du code d'intégration de l'epic le vérifie. *Alternatives* : fixer d'avance l'ordre des
  fusions (écarté : la règle « première terminée, première fusionnée » vaut). *Réversibilité* : totale.
- **C-1b-11** — *Contexte* : la garde d'appartenance (`lint-i18n-ownership.js`) impose `vat-codes-` à tva1-1b et
  `vat-settings-` à tva1-3 : les trois méthodes de décompte se traduisent deux fois. *Retenu* : deux familles, dette
  tracée en issue à la story de solde (DRY, P4). *Alternatives* : famille partagée `vat-method-` dans
  `lib/shared/utils/` (écarté ici : tva1-3 est déjà en développement avec ses clés ; à reprendre par l'issue).
  *Réversibilité* : totale (clés et un assistant).

### Story tva1-1b — développement (2026-12-04)

- **C-1b-dev-1** — *Contexte* : AC-1, forme du dialogue. *Retenu* : un composant `VatCodeDialog.svelte` de la feature
  (`Dialog` du projet), la page en route ; confirmation de suppression et d'installation, compte rendu : trois
  `Dialog` de la page. *Alternatives* : formulaires en ligne (patron de la page des taux) ; tout dans la page.
  *Réversibilité* : totale.
- **C-1b-dev-2** — *Contexte* : AC-1, champ de la part déductible. *Retenu* : `<input type="text" inputmode="decimal">`
  lu par `decimalOf` (nombre, chaîne ou `null`), la virgule lue comme point : un champ numérique du navigateur ne
  laisse pas toujours passer la virgule. *Alternatives* : `type="number"` (patron des taux, avec le cas `badInput`).
  *Réversibilité* : totale.
- **C-1b-dev-3** — *Contexte* : AC-1, l'extracteur unique de G24, G28 et G29. *Retenu* : `entrees_d_une_table(source,
  ouverture, motif d'entrée, fermeture)` ; `cles_d_une_table(source, ouverture)` en est le cas `clé: [` / `};`, **même
  nom et même signature que chez tva1-3** (C-3-27), pour que la fusion n'ait qu'un extracteur ; `liste_sur_une_ligne`
  pour les deux constantes. *Alternatives* : paramétrer par l'ouverture seule (ne lit pas la table des règles, fermée
  par `];`). *Réversibilité* : totale (tests seuls).
- **C-1b-dev-4** — *Contexte* : AC-1, G28 « égale `valider_code` ». *Retenu* : les règles du serveur sont **déduites**
  de `valider_code` (chiffres de 0 à 999 et aucun, avec et sans catégorie), puis égalées à `form_boxes()` : le miroir
  ne recopie rien du serveur. *Alternatives* : recopier `categorie_exigee` (privée). *Réversibilité* : totale.
- **C-1b-dev-5** — *Contexte* : E2E, nombres du compte rendu. *Retenu* : attribut `data-count` sur chaque liste du
  compte rendu et `data-testid` par raison de taux ignoré (`vat-codes-report-skip-<raison>`), la spec ne lisant aucun
  libellé traduit. *Alternatives* : compter les éléments d'une liste séparée par des virgules (fragile).
  *Réversibilité* : totale.
- **C-1b-dev-6** — *Contexte* : E-1 de tva1-2a (C-2a-dev-8). *Retenu* : le chemin « Paramètres → Codes TVA → Installer
  le jeu suisse » rétabli dans les **deux** messages qui disent l'installation du jeu (`error-vat-rate-not-valid-at-date`,
  `-at-invoice-date`, quatre locales, repli Rust et test e2e), `vat-codes-title` inscrit à `SECTIONS_PARAMETRES` ; le
  troisième (`-today`, l'article) ne parle pas du jeu et reste tel quel. *Alternatives* : ajouter le chemin au troisième
  (sans objet : le remède y est de choisir un taux en vigueur). *Réversibilité* : totale.
  *(Annoté le 2026-12-05 pour C-1b-dev-3 et C-1b-dev-4 : G28 et G29 de cette story sont devenues G31 et G32 à la
  reprise de l'epic, C-1b-dev-7.)*

### Story tva1-1b — reprise de l'epic (2026-12-05)

- **C-1b-dev-7** — *Contexte* : fusion de la branche de l'epic (main v0.24.0, renommage en Epic 81, 81-1a, 81-2a,
  81-3, puis main v0.24.1) ; `textes_coherents.rs` y porte déjà G28 (81-3), G29 (manuels coupés), G30 (vitrine du
  README, v0.24.1) et une définition de `cles_d_une_table` écrite par 81-3. *Retenu* : les gardes de cette story
  deviennent **G31** et **G32** (en-tête, noms de tests, messages, commentaires ; G30 et G31 entre les deux fusions) ;
  **une seule définition** de `cles_d_une_table`, celle de cette story (qui délègue à `entrees_d_une_table`), même nom
  et même signature, employée par G24, G28 et G32 ; le message d'une table
  vide nomme l'ouverture (`table \`<ouverture>\` vide`) au lieu de « table des `reason` vide ». G1 (`vat_rates.rs`)
  cherche désormais le bloc 2018-2023 dans les chapitres du manuel utilisateur (un seul porteur exigé). *Alternatives* :
  garder la définition de 81-3 et y adjoindre `entrees_d_une_table` (deux corps pour la même lecture, contre DRY).
  *Réversibilité* : totale (tests seuls).
- **C-1b-dev-8** — *Contexte* : la page *Paramètres* reçoit deux cartes TVA (81-3 et cette story). *Retenu* : les
  deux gardées, *Codes TVA* (Administrateur seul) puis *TVA*, à la suite de *Taux de TVA*. *Alternatives* : une carte
  unique (anticipe l'onglet *TVA* de l'epic interne, Q-1b-1). *Réversibilité* : totale.

## Questions produit

- **Q-1b-1** (tva1-1b, reprise du 2026-12-05) — Les réglages TVA iront dans l'onglet *TVA* de *Paramètres*
  (`/settings/vat`), qu'un epic interne prépare (note du mainteneur). L'écran des codes TVA (`/settings/vat-codes`)
  s'y range-t-il aussi, avec les taux ? *Proposition suivie* : oui, comme sous-partie de l'onglet, décidé et fait dans
  cet epic interne ; d'ici là, route et carte inchangées (fiche 81-1b, Dev Notes).
- **Q-1-1** (tva1-1) — #394 se ferme-t-elle à tva1-1 (conception § 12), alors que factures, articles et avoirs
  choisissent encore un taux jusqu'à TVA-5 ? *Proposition suivie* : oui, la limite dite au commentaire de clôture.
- **Q-1-2** (tva1-1) — Méthodes de validité des codes du jeu (220, 230, 900, 910, 383 et 415 — et, depuis C-1-27,
  205, 221, 225 et 280 — valides dans les trois méthodes ; 410 et 420 en effective seulement) et chiffre 383 unique pour les acquisitions : lecture du droit et du
  formulaire à confirmer. *Proposition suivie* : telles qu'à l'AC-6 de la fiche, modifiables par l'utilisateur.
- **Q-1-3** (tva1-1) — `GET /vat-rates` sans `history` cesse de rendre les taux échus, pour que les taux 2018-2023 ne
  paraissent pas dans les listes déroulantes (changement de contrat de l'API). *Proposition suivie* : oui, dans la
  release de TVA-1 ; tva1-1 ne se publie pas sans tva1-2.
  *(Précisé en validation P1 de tva1-1a : `?date=` rend les taux d'une date, et les formulaires de documents
  l'emploient dès tva1-2, C-1-17.)*
- **Q-1-4** (epic) — Dérogation à la borne de six stories (sept, par le découpage de tva1-1). *Proposition suivie* :
  oui, la découpe n'ajoute rien au périmètre.
- **Q-1-5** (tva1-1a) — *Fermée en validation P7 de tva1-1a par C-1-27 (vingt et un codes).* Pas de code 221 (lieu de la prestation à l'étranger) au jeu suisse, ni 205, 225, 280 : la conception ne cite que l'exportation et les prestations exclues. *Proposition suivie* : dix-sept codes, l'utilisateur crée le 221 ; à décider avec la lecture du formulaire (Q-1-2).
### Story tva1-2 — Taux contrôlé à la date (fiche du 2026-12-03)

- **C-2-1** — « `find_for_category_at_date` comme seul accès » se lit comme **un prédicat daté unique**
  (`active AND valid_from <= date AND (valid_to IS NULL OR date < valid_to)`), écrit une fois dans
  `repositories/vat_rates.rs` et employé par `find_for_category_at_date`, la liste datée (écrite par tva1-2a) et le contrôle
  par valeur de taux ; les documents portant un taux et non une catégorie jusqu'à TVA-5, le contrôle ne peut pas passer
  par la catégorie. Retirés : `find_active_by_rate`, `validate_vat_rate`, `verify_vat_rates_against_db`. Restent non
  datés, avec motif au doc-comment : `list_all_by_company` (historique, export global ; la sauvegarde ne l'appelle pas), `find_by_id_for_company`,
  `has_overlap_in_category` (CRUD). Alternative : un appel de `find_for_category_at_date` par catégorie, puis
  comparaison (N requêtes, même résultat). Réversible. **Complété en validation P6 de tva1-2a** : tva1-1a (branche,
  `724150101`) ne crée pas de liste datée en SQL ; elle filtre en Rust dans `list_vat_rates` après
  `list_active_for_company`. tva1-2a écrit donc la liste datée dans `vat_rates.rs` (portées `ALaDate` / `NonEchuAu`),
  retire les deux filtres Rust de la route et retire `list_active_for_company`. `list_all_by_company` n'a que deux
  appelants (vue historique `?history=true`, export global) : la sauvegarde parcourt les tables sans passer par lui.
  **Complété en validation P8 de tva1-2a** : les deux lectures SQL de `vat_rates` écrites par tva1-1a hors du dépôt
  (`repositories/vat_codes.rs:461`, existence d'une clé avant installation ; `routes/vat_codes.rs:319`, existence d'une
  catégorie) se déplacent de préférence dans `vat_rates.rs`, comme fonctions non datées listées avec leur motif.
- **C-2-2** — Un avoir se juge à la **date de la facture créditée** (conception § 1.6 : avoir codé avec le code de la vente, donc au taux de la vente ; l'art. 41 LTVA ne fixe que la période),
  non à la sienne : un avoir de 2024 sur une facture de 2023 à 7,7 % est accepté. Alternative : date de l'avoir (lettre
  de la conception, refuserait une correction légitime). Question Q-2-1.
- **C-2-3** — Un article se juge par le prédicat « non échu au jour de Zurich » (actif, `valid_to` absente ou
  postérieure), celui de la liste par défaut de tva1-1a : un taux futur est admis. Alternatives : la date du jour stricte
  (refuserait de préparer les articles à un taux annoncé) ; tout taux actif (laisserait 7,7 % en 2026). Réversible.
- **C-2-4** — Le contrôle de la validation de facture et celui de l'avoir se font **dans la transaction** de
  `kesh-db` (patron « re-validation au posting » de la Story 16-1a), non dans le handler avec une course assumée
  (patron du contrôle PDF) ; il couvre aussi les appels directs au dépôt (fixture MCP). Réversible.
- **C-2-5** — Un **code unique** `VAT_RATE_NOT_VALID_AT_DATE` (400, `details { date, rates, basis }`) pour tout refus de
  taux de ces routes, taux inconnu compris (jusqu'ici `VALIDATION_ERROR`). Alternative : garder `VALIDATION_ERROR`
  (moins de rupture, mais le client ne distingue plus le refus du taux). Réversible avant publication.
- **C-2-6** — Écrans : cache des taux **par date** (patron inflight + génération par clé) ; un taux de ligne absent de
  la liste de la date est **gardé et marqué** « (non valide au …) », jamais changé en silence (#882). Réversible.
- **C-2-7** — Un article est contrôlé à **chaque** modification (comme aujourd'hui), non seulement quand son taux
  change (patron D4 des comptes de produit) : un article à taux échu doit être corrigé avant toute autre modification.
  Alternative : ne contrôler qu'au changement de taux (laisse des articles échus se propager aux factures, refusées
  ensuite). Réversible.
- **C-2-8** — Aucune garde serveur côté fournisseur (factures fournisseur, pièces importées, assistant d'achat) :
  TVA-5.5 (#396 a) ; leurs listes passent à la date (C-1-17). Un test de non-régression le constate.
- **C-2-9** — Facture fournisseur : le formulaire possède la date, la page la liste ; **la page charge la liste de la
  date initiale (prop) et le formulaire la recharge par le store au changement de date** (état local). Alternative :
  remonter la date à la page par un rappel (couplage, double état). Réversible. (Validation P1.) Précisé en
  validation P2 : l'effet de rechargement du formulaire joue aussi au montage, sur sa date initiale ; `extraRates`
  devient dérivé des lignes et de la liste courantes.
- **C-2-10** — Le suffixe « (non valide au …) » des trois formulaires datés (facture, facture fournisseur, assistant
  d'achat) est **une** clé de l'espace global `common-` (`common-vat-rate-option-not-valid-at-date`) : le lint
  d'appartenance (`frontend/scripts/lint-i18n-ownership.js`) refuserait une clé d'un autre préfixe dans
  `features/supplier-invoices/` et `features/journal-entries/`. Alternative : une clé par formulaire (trois textes
  identiques, contraire au DRY). Réversible. (Validation P2.)
- **C-2-11** — Le cache des taux (store) est vidé après toute création, modification ou désactivation réussie d'un taux
  (`settings/vat-rates/+page.svelte`) et après l'installation du jeu suisse (écran des codes, tva1-1b : appel ajouté
  par l'union si tva1-1b n'est pas fusionnée au T0 de tva1-2) ; sans cela, le remède que dit le refus n'apparaît pas
  dans les formulaires avant une reconnexion. La spec E2E de tva1-2 installe le jeu suisse dans la base E2E partagée
  (installation idempotente) : une spec de tva1-1b qui supposerait une société sans jeu dépendrait de l'ordre — à
  vérifier à l'union. Alternative : vider à chaque ouverture de formulaire (requêtes en plus, cache sans objet).
  Réversible. (Validation P2.) Précisé en validation P4 : vidé après **toute tentative** de mutation, quelle qu'en
  soit l'issue (`finally`) — la bascule d'un taux enchaîne un `PUT` puis un `POST`, et un `POST` en échec ou d'issue
  inconnue laisse l'état des taux changé ; un vidage réservé au succès y garderait l'ancien taux clos.
- **C-2-12** — Signature des accès clients aux taux : `listVatRates(history = false, date?: string)` et
  `getVatRates(date?: string)` (positionnelle conservée, aucun autre appelant à changer) ; les deux pages de facture
  fournisseur chargent par `getVatRates(date)` du store (cache vidé après une mutation, C-2-11) et non par
  `listVatRates()`. Alternative : objet d'options (`{ history, date }`), qui change `settings/vat-rates/+page.svelte` et
  ses mocks. Réversible. (Validation P3.)
- **C-2-13** — Assistant d'achat sur une date sans taux valide : phrase propre en clé `common-vat-rates-none-at-date`
  (et non « aucun taux configuré ») ; `noRates` ne vaut que sans date ; l'insertion ne dépend plus de `noRates`.
  Alternative : clé `vat-purchase-…` (entrée de `KNOWN_VIOLATIONS`). Réversible. (Validation P3.) Précisé en
  validation P4 : `noRates` vaut aussi sur un échec de chargement, avec ou sans date — l'échec est un état propre de
  l'assistant, non une liste vide ; seule une liste datée reçue vide prend la phrase datée.
- **C-2-14** — Découpage de tva1-2 en **tva1-2a** (serveur : accès daté, contrôles, erreur, contrat de l'API, 3 modules)
  et **tva1-2b** (écrans : formulaires, store, i18n d'écran, E2E, manuel, 2 modules), après quatre passes de
  validation de la fiche mère dont les MEDIUM des P3 et P4 sont nés des remédiations précédentes, tous côté écrans
  (recyclage, règle de splitting préventif du `CLAUDE.md`). 2a et 2b sont publiées ensemble (tva1-1a exclut les taux échus
  de la liste sans date, les formulaires en dépendent). Alternative : fiche unique à validation longue (la sévérité
  décroissait, 3 M puis 2 M). Réversible. (2026-12-03.)
- **C-2-15** (tva1-2a, validation P5) — Le test de non-régression de PDF `pdf_avant_apres_e2e.rs`, dont les pièces
  sont à 7,70 en 2026, **déclare lui-même** le taux de ses pièces (`INSERT` direct dans `seed()` d'un 7,70 de catégorie
  `custom`, valide depuis 2018-01-01 sans fin) au lieu d'être repris à 8,10 : ses références
  (`tests/fixtures/avant-0.20.0/*.empreinte`) sont l'empreinte du texte dessiné par le code de la 0.19.0 et ne se
  recapturent pas sur le code courant. Alternatives : reprendre les pièces à 8,10 et recapturer les références sur le
  commit de la 0.19.0 (travail d'une capture en worktree, références neuves sans témoin de l'ancien rendu) ;
  abandonner le test. Les trois autres tests à 7,70 de 2026 sont repris à 8,10. Réversible.
- **C-2-16** (tva1-2b, validation P5) — Un **chargeur daté unique** (`frontend/src/lib/features/vat-rates/
  vat-rates-at-date.svelte.ts`, une instance par formulaire) porte pour la facture, la facture fournisseur et
  l'assistant d'achat la liste affichée et sa date, les états chargement / échec / chargée (éventuellement vide), le
  filtre `estDateStockable`, le compteur contre les réponses périmées et la règle « un rechargement qui échoue garde la
  liste affichée » ; le libellé « (non valide au …) » y est résolu en un seul site. Dans l'assistant, une `entryDate`
  non valide (vide pendant l'édition du champ compris) garde la liste affichée ; la liste par défaut n'est chargée
  qu'au premier chargement sans date valide. Alternative : la mécanique écrite dans chaque formulaire (trois copies,
  contraire au DRY ; c'est elle qui a produit les MEDIUM recyclés des P3 et P4). Réversible.
  Précisé en validation P6 : le chargeur a **deux** entrées, `charger(date)` (date valide seulement) et
  `chargerParDefaut()` (seulement tant qu'aucune liste n'a été reçue, seul chemin de la liste par défaut), et **un seul**
  site d'appel du store (`lancer(cle)`, toujours avec un argument) ; il importe le store par `./vat-rates.store.svelte`
  et les formulaires le libellé d'option par `vat-rates-at-date.svelte` (jamais par l'index, que des tests moquent).
  Alternative : un `charger(date | null)` unique, qui mêle « date non valide : rien » et « pas de date : liste par
  défaut » — le défaut même de la rédaction précédente. Réversible.
  Précisé en validation P7 : `chargerParDefaut()` lit l'état du chargeur sous `untrack` et ne part pas tant qu'un
  chargement daté est en vol ; et, tant que la date de la liste affichée diffère de la date valide du champ
  (rechargement en vol ou en échec), un formulaire qui refuse côté écran (facture) garde le marquage mais ne refuse pas
  une ligne pour son taux — le serveur tranche. Alternative : refuser sur la liste périmée (refuserait un taux valide à
  la nouvelle date) ou bloquer l'enregistrement pendant le rechargement (une attente de plus pour un cas que le
  serveur juge déjà). Réversible.
  Précisé en validation P8 : le critère exact du refus client est « la date du champ égale la date de la liste
  affichée » ; un champ de date non valide, la liste restant à son ancienne date, n'est jamais refusé pour son taux.
  Réversible.

### Story tva1-2a — développement (2026-12-04)

- **C-2a-dev-1** — *Contexte* : AC-1, forme du prédicat unique et des accès datés. *Retenu* : dans
  `repositories/vat_rates.rs`, un `enum PorteeTaux { ALaDate(date), NonEchuAu(jour) }` qui rend le fragment SQL (deux
  constantes, `PREDICAT_A_LA_DATE`, `PREDICAT_NON_ECHU_AU`) et ses dates à lier ; `list_valid_for_company` (liste datée,
  tri `rate DESC`), `rates_not_valid` (contrôle : taux refusés, croissants), `ensure_rates_valid` (le contrôle ou le
  `DbError`), `rates_of_priced_lines` (collecte des lignes chiffrées côté dépôt), toutes génériques sur l'exécuteur
  sauf la dernière ; `find_for_category_at_date` passe au même prédicat. `taux_affiche` (normalisation des taux d'un
  refus) et `VatRateBasis` vivent dans `kesh_db::errors`, à côté de la variante. *Alternatives* : une fonction qui rend
  le fragment SQL par portée sans enum (deux signatures pour un même concept) ; le prédicat en Rust après une liste non
  datée (ce que la story retire). *Réversibilité* : totale, interne au dépôt.
- **C-2a-dev-2** — *Contexte* : AC-5, AC-7, place du contrôle. *Retenu* : validation — étape notée « (2 taux) », juste
  avant « (2 ter) » (l'étiquette « (2 bis'') » est déjà celle du montant minimum) ; avoir — étape « (2 bis) », juste
  après la copie des lignes et **avant** les réglages (3), si bien qu'un refus n'a pas même posé la ligne de réglages
  par `INSERT IGNORE`. *Alternatives* : après les réglages, comme la validation (le refus serait identique, la
  transaction annulée). *Réversibilité* : totale.
- **C-2a-dev-3** — *Contexte* : AC-12, garde d'inventaire. *Retenu* : un fichier de test neuf,
  `crates/kesh-api/tests/vat_rates_acces_garde.rs` (trois assertions, onze sondes) ; motif sans égard à la casse sur
  `FROM`, `JOIN`, `UPDATE` (`DELETE FROM` est couvert par `FROM`), les `INSERT` exclus (écritures, hors champ de l'AC-12) ;
  commentaires retirés par un petit analyseur qui respecte chaînes, chaînes brutes et caractères (une URL `https://`
  dans une chaîne ne coupe pas la ligne : sonde). Les noms retirés sont composés par concaténation dans la garde et le
  fichier est exempté par son chemin. *Alternatives* : ajout à `dates_recues_garde.rs` (garde d'un autre objet).
  *Réversibilité* : totale.
- **C-2a-dev-4** — *Contexte* : AC-9, graphie du taux. *Retenu* : `{ $rates } %` (espace) en fr-CH, de-CH et it-CH,
  comme `vat-purchase-description` ; `{ $rates }%` en en-CH, comme `invoice-detail-vat-rate` ; plusieurs taux joints
  par « , » (`7.70, 2.50 %`). *Alternatives* : l'espace insécable fine en français (aucune clé voisine ne l'emploie).
  *Réversibilité* : totale (textes).
- **C-2a-dev-5** — *Contexte* : AC-12, les deux SQL de tva1-1a hors du dépôt (recontrôle (1) de l'étape 0).
  *Retenu* : déplacés dans `vat_rates.rs`, `key_exists_in_tx` (installation du jeu suisse) et
  `canonical_category_in_tx` (catégorie d'un code), listés au doc-comment du module comme lectures non datées ; la liste
  close de la garde reste vide. *Alternatives* : les inscrire à la liste close (la fiche préfère le déplacement).
  *Réversibilité* : totale.
- **C-2a-dev-6** — *Contexte* : AC-3, tests de `vat_rates_e2e.rs` qui lisaient la liste non datée pour trouver un taux
  d'une autre société. *Retenu* : `vat_rates::list_all_by_company` filtré sur `active` (les tests ne sont pas dans le
  périmètre de la liste close des appelants, `crates/*/src`). *Alternatives* : la liste datée (une date arbitraire dans
  un test d'IDOR). *Réversibilité* : totale.
- **C-2a-dev-7** — *Contexte* : Pièges, tests existants rougis par le contrôle (relevé dynamique, temps 3). *Retenu* :
  une aide de fixture `test_fixtures::declare_custom_vat_rate` (taux `custom` dès 2018, sans fin), étendant C-2-15 aux
  tests dont le taux n'est pas l'objet et dont la date ou les montants le sont : `pdf_avant_apres_e2e` (7,70,
  C-2-15), `invoice_ttc_parity` (1 %, arrondi limite), `vat_report_e2e` (8 %, arrondi par ligne), `services_rollout`
  (8,10 en 2021, dates échues et TTC ronds aux 5 centimes de l'objet). Les sociétés montées à la main
  (`reports_e2e`, `admin_full_import_e2e`) reçoivent les quatre taux 2024 (`seed_default_swiss_rates`) ; les
  sites à 7,70 en 2026 sans référence (`company_address_e2e`, `invoice_pdf_e2e`) passent à 8,10 ; le montage de
  `lettering_documents_backfill` (factures de 2019 et 2022, schéma antérieur aux codes TVA) reçoit en SQL le
  `exempt` 0.00 de 2018-2023 que pose le jeu suisse ; `invoices_validate_vat` (photographie du taux) change le taux
  normal par un taux daté (fin du 8,10 au 2026-07-01, 9,00 ensuite) au lieu de le réécrire en place.
  *Alternatives* : installer le jeu suisse (codes compris) dans chaque test daté de 2018-2023 (impossible au montage
  du lettrage, dont le schéma précède les codes ; et rien de plus pour les autres) ; reprendre dates ou montants
  (changerait l'objet des tests). Jamais un affaiblissement du contrôle. *Réversibilité* : totale (tests).
- **C-2a-dev-8** — *Contexte* : garde G3-bis (`kesh-i18n/src/loader.rs`, `les_chemins_cites_aux_catalogues_existent`) :
  un chemin « Paramètres → X » d'un catalogue doit désigner une section réelle ; « Codes TVA » n'en est pas une
  avant tva1-1b. *Retenu* : les messages de l'AC-2 disent « l’administrateur installe le jeu suisse de codes TVA, qui
  en pose les taux » (quatre locales), sans chemin d'écran ; le jeu s'installe aujourd'hui par
  `POST /vat-codes/swiss-set`. *Alternatives* : inscrire une section « Codes TVA » à la garde et une clé de titre
  avant l'écran (fausse jusqu'à tva1-1b, et clé que 1b nommerait peut-être autrement) ; laisser la garde rouge.
  *Réversibilité* : totale — tva1-1b peut rétablir le chemin quand l'écran existe (proposé au rapport).

### Story tva1-2b — développement (2026-12-05)

- **C-2b-dev-1** — *Contexte* : AC-5, site unique du libellé « (non valide au …) ». *Retenu* :
  `libelleTauxHorsDate(taux, dateIso)` reçoit le taux **tel que le formulaire l'affiche** et la date **ISO** de la
  liste affichée, qu'il formate lui-même (`formatSwissDate`) ; sans date, le taux seul. *Alternatives* : la date déjà
  formatée par chaque appelant (la lettre de l'AC-5 : trois appels à `formatSwissDate` de plus, contraires au DRY que
  l'AC vise). *Réversibilité* : totale.
- **C-2b-dev-2** — *Contexte* : AC-1, AC-3, l'effet de montage du formulaire fournisseur. *Retenu* : `charger(date)`
  part **même** pour la date de la liste affichée (servie par le cache du store) — c'est ce qui resynchronise, au
  montage, une liste initiale posée à une date différente de celle de la page. *Alternatives* : sauter l'appel quand la
  date est celle de la liste (rend l'effet de montage muet). *Réversibilité* : totale.
- **C-2b-dev-3** — *Contexte* : AC-3, `extraRates` dérivé et l'écriture des taux. *Retenu* : `alignVatRate` extrait de
  `formLineFromResponse` (même règle, un seul site) ; après un rechargement, un effet aligne l'écriture d'un taux de
  ligne sur l'option de **même valeur décimale** (`7.7000` → `7.70`), sans quoi le `<select>` ne la trouverait pas ;
  ce n'est jamais un autre taux. *Alternatives* : comparer en `Big` dans `extraRates` sans aligner (deux options
  « 7.70% » à l'écran, ou une ligne qui ne trouve pas son option). *Réversibilité* : totale.
- **C-2b-dev-4** — *Contexte* : AC-4, article ouvert avant la fin du chargement. *Retenu* : le `<select>` porte
  toujours une option pour le taux du formulaire absent de la liste — « 7.70% » tant que la liste n'est pas chargée,
  « 7.70% (hors vigueur) » ensuite ; le refus passe par `formValidation` (bouton désactivé, motif au pied, comme le
  nom) et entre aux `nonPriceMessages` (la frappe du prix ne l'efface pas). *Alternatives* : refus au seul envoi
  (`submitForm`), bouton actif (incohérent avec les autres motifs du pied). *Réversibilité* : totale.
- **C-2b-dev-5** — *Contexte* : AC-2, ligne créée avant la première liste, liste reçue vide. *Retenu* : la marque
  provisoire `_vatPlaceholder` tombe sans changer le taux (aucun taux à proposer), la ligne est marquée et refusée.
  *Alternatives* : garder la marque (la ligne serait repointée en silence au changement de date suivant, P4 L-3).
  *Réversibilité* : totale.
- **C-2b-dev-6** — *Contexte* : AC-8, liste close des appelants. *Retenu* : `settings/vat-codes/+page.svelte`
  (`listVatRates(true)`, écran de tva1-1b, absent de la fiche écrite à `fb291efc2`) y entre, classé « sans date ».
  *Réversibilité* : totale.
- **C-2b-dev-7** — *Contexte* : garde `i18n-libelle-en-dur.test.ts` (« aucune classe dans src/, hors admises »).
  *Retenu* : `TauxALaDate` admise nommément, comme `SecretUnique` ; ses méthodes ne rendent aucun libellé, le libellé
  est la fonction libre `libelleTauxHorsDate`, que la garde voit. *Alternatives* : un chargeur en fermeture (fonction
  qui rend un objet à runes) — la fiche dit « une classe ». *Réversibilité* : totale.
- **C-2b-dev-8** — *Contexte* : AC-3, assistant d'achat. *Retenu* : le chargement suit l'ouverture du panneau par un
  effet (`expanded`, `entryDate`) : panneau fermé, rien ; ouvert, `charger(entryDate)` si la date est valide, sinon
  `chargerParDefaut()` (sans effet après une liste reçue). Le taux choisi absent de la liste est ajouté en fin de
  liste, marqué, et porté par le déclencheur. *Réversibilité* : totale.

## Questions produit

- **Q-2-1** (tva1-2) — Avoir : jugé à la date de la facture créditée (taux de la vente, conception § 1.6) et non « à la date du document »
  de la conception ; refus de l'avoir d'une facture dont un taux n'est pas valide à sa propre date. *Proposition
  suivie* : date de la facture, refus. Alternative, **recommandée par la validation P1** : accepter sans contrôle (l'avoir annule
  ce qui a été comptabilisé ; le remède du refus — saisir le taux daté — se heurte au non-chevauchement par catégorie), avec
  trace à l'audit. **Complété en validation P2** : le prédicat comprend `active`, si bien que l'avoir est refusé aussi
  pour une facture validée régulièrement dont un taux a été **désactivé** ensuite (l'écran n'offre pas la
  réactivation, le jeu suisse ne réinstalle pas une clé existante ; seule l'API la rétablit) ; l'abandon de créance de
  la même facture n'est pas contrôlé. Ce qui est implémenté en attendant est écrit à l'AC-7 de la fiche. **Complété en
  validation P5** : la réactivation d'un taux (`PUT /vat-rates/{id}`) est une route d'administration, fermée aux clés
  d'API (`403 API_KEY_ADMIN_FORBIDDEN`) et sans geste d'écran : seul un Administrateur en session peut la jouer.
  **Complété en validation P6 de tva1-2a** : cette route remplace tout le taux (`label`, `validTo` absents → libellé =
  catégorie, sans fin) ; une réactivation qui n'envoie que `active: true` et `version` rend un taux échu valide sans fin
  si aucun autre taux actif de sa catégorie ne la refuse pour chevauchement. Le message, le manuel et les notes de
  version disent de renvoyer les valeurs actuelles. **Complété en validation P8 de tva1-2a** : quand un autre taux
  actif de la catégorie couvre la période (taux désactivé puis remplacé), la réactivation est refusée pour
  chevauchement ; il ne reste qu'un taux daté sous une autre catégorie, à un `valid_from` autre que celui du taux
  désactivé (clé unique `(company_id, rate, valid_from)`).
- **Q-2-3** (tva1-2, validation P2) — Prestation effectuée avant un changement de taux et facturée après : le taux se
  juge à la date de la facture (conception § 9.2), si bien qu'une facture de janvier 2024 pour une prestation de
  décembre 2023 à 7,7 % est refusée, alors que le régime transitoire (art. 115 LTVA ; à confirmer, absent de
  `droit-tva.md`) applique le taux du moment de la prestation. *Proposition suivie* : refus à la date de la facture,
  limite écrite au manuel et aux notes de version. Alternatives : date de la prestation sur les documents (TVA-5) ;
  avertissement écrit à l'audit au lieu du refus pour un taux valide dans les douze mois précédents.
- **Q-2-2** (tva1-2) — Brouillons existants à un taux hors date refusés à la validation, sans migration ni
  avertissement préalable. *Proposition suivie* : oui, dit aux notes de version.
- **Q-2-4** (tva1-2, découpage) — Dérogation à la borne de six stories d'un epic de correction : l'epic TVA-1 compte huit
  stories avec le découpage de tva1-2 en 2a et 2b. *Proposition suivie* : découpage maintenu ; le mainteneur tranche.
- **Q-4-1** (tva1-4) — Part non déductible d'un code d'achat : ligne ordinaire sans code sur le compte de la charge, ou
  ligne codée (même code, rôle `base`) ? *Proposition suivie* : sans code (C-4-18).
- **Q-4-2** (tva1-4) — « Compte de TVA » par le rôle du compte seul, ou aussi par les désignations des paramètres de
  facturation ? *Proposition suivie* : le rôle seul (C-4-17).
- **Q-4-3** (tva1-4) — Rôles différés non singletons dès TVA-1 ; en faire des singletons plus tard serait un
  `MODIFY COLUMN` de `singleton_role`. *Proposition suivie* : non singletons (C-4-5).
- **Q-4-4** (tva1-4) — Le serveur recopie-t-il d'office le défaut du compte sur une ligne reçue sans code ?
  *Proposition suivie* : non, contrat des intégrations inchangé (C-4-14).
- **Q-4-5** (tva1-4) — Codes refusés hors assujettissement. *Proposition suivie* : ventes imposables, impôt préalable,
  acquisitions, corrections ; hors champ et ventes sans taux admis (C-4-16).
- **Q-4-6** (tva1-4) — Dérogation à la borne de six stories de l'epic : neuf stories, par les découpages de tva1-1, tva1-2 et tva1-4.
  *Proposition suivie* : oui, la découpe n'ajoute rien au périmètre.
- **Q-4b-1** (tva1-4b, validation P1) — Impôt sur les acquisitions hors assujettissement : l'art. 45 al. 2 let. b LTVA
  (*non relu dans `droit-tva.md`*) y soumet une personne non inscrite au-delà de 10 000 CHF d'acquisitions par année
  civile ; le rang 3 de tva1-4b refuse pourtant un code `acquisition` à une date non assujettie (C-4-16). *Proposition
  suivie* : refus (conception § 1.3, `droit-tva.md` § 5), limite écrite ; à trancher avant TVA-3.

### Story tva1-4b — validation P2 (2026-12-04)

- **C-4b-p2-1** — La course d'un changement de réglage TVA pendant l'écriture est une limite écrite : le réglage se lit
  sans verrou (`status_at_on`, instantané de la transaction), comme la borne du verrou de période. Alternative : verrou
  partagé sur les réglages (chaque écriture attendrait toute modification de réglage, gain nul). Issue à ouvrir : « une
  écriture codée peut être jugée sur le réglage TVA d'avant un changement validé pendant sa transaction » (limite
  assumée de tva1-4b, bornée dès TVA-4 par `VAT_PERIOD_FILED`). Réversible.
- **C-4b-p2-2** — Le refus de TVA du dépôt (`DbError::VatLineRefused`) est rendu par un bras du `match db_err` d'
  `AppError::Database` et une table `vat_line_db_refusal`, non par une variante `AppError` dédiée (que rien ne
  produirait). Alternative : variante dédiée avec conversion explicite dans les routes (un second chemin d'erreur).
  Corrige le transport de C-4b-v1-1 (le champ `vat_warnings` est inchangé). Réversible.
- **C-4b-p2-3** — `JournalEntryWithLines.vat_warnings` est `#[serde(skip)]` et la déstructuration du serveur MCP prend
  `..`. Alternative : dériver `serde` sur `AvertissementTva` et sérialiser (changerait un JSON qu'aucune route ne rend).
  Réversible.

### Story tva1-4b — validation P3 (2026-12-04)

- **C-4b-p3-1** — Les onze clés i18n des refus de ligne s'écrivent `error-vat-line-<code en minuscules à tirets>` (rang
  3 : `error-vat-line-not-registered`, `error-vat-line-year-not-set`), et le message d'un refus d'une ligne passe par
  `line_message` (`kesh-api/src/errors.rs`). Alternative : clés au soulignement du motif (`not_registered`), forme
  que le catalogue n'emploie pas. Réversible avant publication.
- **C-4b-p3-2** — La route de proposition lit compte, codes, équivalences et statut dans une seule transaction de
  lecture ; `accounts::find_by_id_in_company` devient générique sur l'exécuteur. Alternative : lecture du compte sur le
  pool, hors transaction (instantané différent des autres lectures). Réversible.

### Story tva1-4b — développement (2026-12-05)

- **C-4b-dev-1** — Noms et lieux réemployables (C-0-6) : `kesh_core::accounting::vat_lines` rend publics
  `proposer_code`, `controler_lignes`, `scinder_tva`, `tva_attendue` (l'attendu de l'avertissement : base × taux
  arrondi au centime, puis part déductible si `deductible_pct` < 100) et `controle_tva_requis` (la condition d'entrée :
  une ligne codée et pas une contre-passation), avec `CodeLu`, `LigneACoder`, `RefusTva`, `CodeRefusTva`,
  `AvertissementTva`, `CodeAvertissementTva`, `EntreeProposition`, `Proposition`, `SourceProposition` ; `kesh_db::
  repositories::vat_lines` rend publics les pendants qui lisent la base, sous les mêmes noms (`controler_lignes`,
  `proposer_code`), plus `code_lu` et `avertissement_json` / `avertissements_json` (JSON commun à la réponse et à
  l'audit). Alternative : les loger dans `journal_entries` (non réemployables par les routes de l'Epic 82). Réversible.
- **C-4b-dev-2** — `VAT_RATE_MISSING_AT_DATE` n'est émis que si une comparaison aurait eu lieu (groupe avec une ligne
  `tax`, ou groupe sans ligne `tax` en méthode effective) ; il porte la première ligne `tax` du groupe, sinon sa
  première ligne `base`. Alternative : l'émettre pour tout groupe à catégorie (un avertissement en TDFN, où rien ne se
  compare). Réversible.
- **C-4b-dev-3** — Pour un groupe sans ligne `tax` (TVA oubliée), la part déductible s'applique dès que
  `deductible_pct` < 100, sans regarder le genre ni un compte (il n'y a pas de ligne de TVA). Pour une ligne `tax`, elle
  s'applique sur un compte `VatRecoverable` seulement (AC-5) ; pour plusieurs lignes `tax` comparées ensemble, le compte
  de la première d'entre elles décide. Alternative : genre `purchase` seul. Réversible.
- **C-4b-dev-4** — Rang 8 : « ligne au débit » = débit > crédit. Rangs 6, 7, 10 : un rôle de ligne se lit par
  `VatLineRole::is_tax()` (les rôles différés, refusés en forme, suivraient leurs pendants). Réversible.
- **C-4b-dev-5** — `SourceProposition` porte `entered` et `article` en plus des deux valeurs de l'AC-3 ; la route ne les
  rend jamais (ni code saisi ni article ne lui sont passés). Réversible.
- **C-4b-dev-6** — Les tests de transport de tva1-4a (`journal_lines_vat_e2e.rs`, `journal_lines_vat_repository.rs`)
  codent désormais leurs lignes d'un code **hors champ** (900, trois méthodes) et donnent un rôle de TVA au compte de
  leur ligne `tax` : la société n'y est pas assujettie, et les contrôles de fond refuseraient un code imposable (rang 3)
  ou une ligne `tax` hors compte de TVA (rang 6). Un test qui changeait le code d'une seule ligne d'un groupe le change
  sur les deux lignes (rang 9). Alternative : assujettir la société de ces tests (montage plus lourd, hors de leur
  objet, le transport). Réversible.
- **C-4b-dev-7** — `status_at_on(tx, …)` (déréférencement automatique) au lieu de `status_at_on(&mut **tx, …)` écrit à
  l'AC-1 : clippy (`explicit_auto_deref`) refuse la forme explicite. Même appel. Réversible.
- **C-4b-dev-8** — Route de proposition : `accountId` non entier → `400 VALIDATION_ERROR` nommant `accountId` ;
  les équivalences ne se lisent que si le défaut existe et que la date est assujettie ; la transaction de lecture se
  termine par un `rollback`. Réversible.
- **C-4b-dev-9** — La table G9 de `textes_coherents.rs` n'est pas étendue aux onze clés : leurs replis Rust égalent la
  valeur `fr-CH` par construction (`line_message` et `format!` du même texte), comme les refus en devise de la 37-3a,
  hors table eux aussi. Alternative : les y inscrire (onze lignes de table). Réversible.

### Story tva1-4b — revue de code P1 (2026-12-05)

- **C-4b-rp1-1** — Avertissement base × taux d'un groupe à plusieurs lignes `tax` sans `baseAmount` : elles se
  comparent **côté par côté** — la somme des lignes sur un compte de TVA due (`VatPayable`, `VatPayableDeferred`, et
  tout autre rôle) d'une part, celle des lignes sur un compte d'impôt préalable (`VatRecoverable`,
  `VatRecoverableDeferred`) d'autre part (les rôles différés ne sont pas atteignables : rang 6, cf. C-4b-rp2-2) —, chaque côté à l'attendu de la somme des lignes `base`, avec sa propre part
  déductible (celle du code, du seul côté de l'impôt préalable), l'avertissement sur la première ligne du côté.
  Contexte : une acquisition porte les deux côtés dans le même groupe, de sens opposés ; leur somme valait zéro et
  avertissait chaque acquisition juste, et une part déductible inférieure à 100 % y donne deux attendus différents ;
  la part déductible ne dépend plus de l'ordre des lignes. Alternatives : écrire la limite et le contournement
  (`baseAmount` sur chaque ligne `tax`) ; comparer chaque ligne seule (deux lignes de TVA due d'une même base
  s'avertiraient l'une l'autre). Décision de l'orchestrateur ; AC-5 de la fiche et `docs/api-external.md` amendés.
  Réversible (fonction pure, aucune donnée écrite).
- **C-4b-rp1-2** — G9 étendue aux onze clés `error-vat-line-*` (revient sur C-4b-dev-9) : le repli se composant d'un
  préfixe commun (`line_message`, `format!` des refus de groupe) et d'une suite littérale, la garde contrôle le préfixe
  du catalogue contre le gabarit du code, la suite littérale une fois dans `errors.rs`, et les variables du préfixe
  dans les quatre locales — plutôt que d'inscrire onze lignes dans la table, qui cherche le repli entier. Réversible.

### Story tva1-4b — revue de code P2 (2026-12-05)

- **C-4b-rp2-1** — `expected` de la TVA oubliée (groupe imposable sans ligne `tax`, méthode effective) : celui du seul
  côté de l'impôt préalable, part déductible du code appliquée, même pour une acquisition dont la TVA due serait
  entière. Contexte : l'avertissement existe (`found` 0.00) ; seul `expected` est discutable, et le comportement est
  gardé, écrit à la fiche (AC-5), à `docs/api-external.md` et testé. Alternative : l'attendu entier pour `acquisition`.
  Réversible (fonction pure).
- **C-4b-rp2-2** — Les rôles différés dans la comparaison côté par côté (C-4b-rp1-1) : classés (TVA due / impôt
  préalable) mais inatteignables tant que le rang 6 n'admet, sur une ligne `tax`, que `VatPayable` et `VatRecoverable` ;
  « différés compris » ne vaut donc que pour le classement. Le rang 6 n'est pas touché (81-1c le reprend). Réversible.

### Story tva1-3 — Réglages TVA par année (fiche du 2026-12-03)

- **C-3-1** — Migration `20261203000003_vat_settings.sql` : postérieure à celle de tva1-1a (`20261203000001`),
  `…000002` laissé libre pour une seconde migration éventuelle de tva1-1 ; **tva1-4 prend un horodatage supérieur à
  `20261203000003`**. Réversible tant qu'aucune base persistante d'un autre agent ne l'a appliquée (P8).
- **C-3-2** — `vat_registrations.vat_number` stocké **normalisé** (`CHE` + 9 chiffres, `CHECK` patron de
  `companies.ide_number`), validé par `CheNumber` (modulo 11) ; le suffixe `TVA` / `MWST` / `IVA` / `VAT` est
  d'affichage, dans la langue de l'interface. Non dérivé de `companies.ide_number` (une inscription passée peut porter
  un autre numéro ; l'IDE est facultatif) ; l'écran le pré-remplit avec l'IDE. Alternative : stocker la chaîne
  affichée `CHE-…-TVA` (écartée : comparaison et contrôle plus fragiles). *(Précisé en validation P4 : le `CHECK`
  porte `BINARY`, comme `exchange_rates.currency`, la collation de la table rendant sinon le `REGEXP` insensible à la
  casse.)*
- **C-3-3** — Seules les **listes d'énumération** (`method`, `periodicity`, `consideration`, toutes leurs valeurs)
  sont en `CHECK` ; les règles croisées (périodicité selon la méthode, autorisation réservée au reçu, taux forfaitaire
  réservé aux associations, non-chevauchement des inscriptions) vivent dans `kesh-core` et l'API. Motif : un point de
  droit non confirmé (périodicité du taux forfaitaire) ne doit pas se figer dans une contrainte dont l'assouplissement
  serait breaking. `registered_to` **inclusif** (dernier jour assujetti).
- **C-3-4** — Trois natures d'avertissement : `exception` (règle calculée enfreinte : motif exigé, voie des
  exceptions de l'AFC), `to_verify` (données absentes de Kesh — seuils de chiffre d'affaires, dépôts, notification,
  historique antérieur : dit explicitement « à vérifier », sans motif), `information`. **Aucun seuil n'est calculé en
  tva1-3** (lignes codées en tva1-4, formulaire en TVA-3) : les avertissements de seuil sont tous `to_verify` jusqu'à
  ce qu'une story les calcule. Les durées minimales se calculent sur les années réglées (« période complète » = année
  réglée entièrement couverte par une inscription) ; un décompte qui bute sur une année inconnue rend `to_verify`.
  *(Précisé en validation P3 : couverte par la **réunion** des inscriptions, AC-5 ; voir C-3-21.)*
- **C-3-5** — Refus « année déposée » : décidé par la fonction pure (testée avec `annee_deposee = true`), alimenté
  par le seul site `vat_settings::year_has_filed_period`, qui rend `false` jusqu'à TVA-4.1 ; une garde rougit dès
  qu'une table `vat_returns` existe alors que le marqueur `ACCROCHE-TVA-4` est encore dans la source.
- **C-3-6** — Routes dans un fichier neuf `routes/vat_settings.rs` ; `PUT /vat-settings/years/{year}` crée ou
  remplace (l'année est la clé naturelle) ; simulation par `?dryRun=true` sur les mutations (mêmes contrôles), plutôt
  qu'une route de contrôle séparée ; `GET /vat-settings/status?date=` expose la lecture de l'AC-9.
- **C-3-7** — Les deux tables entrent dans l'**export CSV global** et dans `ABSENCES_ADMISES_EPIC_37` (patron C-1-7,
  C-1-8) : une sauvegarde antérieure se réimporte, la société y est non assujettie.
- **C-3-8** — L'onboarding n'écrit **aucun** réglage par défaut : l'assujettissement se déclare ; la démonstration
  (`kesh-seed`) n'est pas touchée (un module de moins ; les captures se font par l'écran).
- **C-3-9** — Une seule action d'audit `vat_settings.changed` pour toutes les mutations, types d'entité
  `vat_registration` et `vat_year`, détails `{ operation, before, after, warnings, reason }`.
- **C-3-10** (validation P1) — Refus `VALIDATION_ERROR` d'une date ou d'une référence d'autorisation de l'AFC sur une
  année en mode `agreed` (la conception § 2.2 ne parle que d'avertir sans autorisation en `received`). Motif :
  intégrité des données, l'écran ne montre ces champs qu'en reçu, et le passage reçu → convenu les vide. Alternative :
  les admettre sans effet (écartée : une valeur orpheline serait lue plus tard comme une autorisation valide).
  Réversible (règle de `kesh-core`, non de la base).
- **C-3-11** (validation P1) — `ANNOUNCEMENT_DEADLINE_PASSED` est de nature `to_verify` et non `exception` : le jour
  de saisie dans Kesh n'est pas la date de l'annonce faite à l'AFC (donnée absente de Kesh, définition de C-3-4).
  Alternative : `exception` avec motif (écartée : elle exigerait un motif pour toute reprise d'une année passée).
  Réversible.
- **C-3-12** (validation P1) — Toute mutation d'une année `N` évalue aussi l'année `N+1` réglée (avertissements,
  jamais de refus, `params.year`). Alternative : ne rien dire (écartée : le changement passerait sous silence).
  Réversible.
- **C-3-13** (validation P2) — Sur une année dont une période est déposée, `VAT_YEAR_FILED` refuse la création, la
  suppression et la modification de la méthode, de la périodicité, du mode et des champs d'autorisation ; les
  conventions `prices_include_vat` (non légale) et `round_payable_to_5ct` (« modifiable au dépôt », conception
  § 2.1) restent modifiables. Alternative : tout refuser (écartée : contredit la conception). Réversible.
- **C-3-14** (validation P2, précise C-3-12) — La réévaluation porte sur les années réglées `N+1` à `N+3` (plus
  longue remontée des règles), par les seuls avertissements de changement et `YEARLY_RETURN_TOO_EARLY` ; elle
  s'applique aussi aux mutations d'inscription (années dont la couverture change et leurs trois suivantes). Une
  année `N-1` non réglée ne déclenche aucun avertissement de changement. Alternative : `N+1` seule (écartée : un
  changement de `N` peut rendre `N+3` prématurée sans rien dire). Réversible.
- **C-3-15** (validation P2) — `GET /vat-settings` rend `rules` (`periodicitiesByMethod`, `flatRateAllowed`) tiré
  des constantes de `kesh-core` et d'`org_type` : l'écran ne recopie pas la table des périodicités (DRY).
  Alternative : table recopiée dans le frontend (écartée : deux sources). Réversible (champ ajouté).
- **C-3-16** (validation P2) — `CheNumber` retire aussi le suffixe `VAT` (affichage en anglais), pour qu'un numéro
  copié de l'écran se ressaisisse. Alternative : afficher `TVA` en anglais (écartée : `VAT` est l'usage anglais).
  Réversible.
- **C-3-17** (validation P3) — `VAT_FLAT_RATE_NOT_ALLOWED` ne se contrôle qu'à la création d'une année et quand la
  modification fait devenir `flat_rate` la méthode ; une année déjà en taux forfaitaire d'une société qui a cessé
  d'être `Association` reste modifiable. Alternative : refuser toute sauvegarde d'une telle année (écartée : elle
  bloquerait la correction d'une convention, sans rien protéger). Réversible (règle de `kesh-core`).
- **C-3-18** (validation P3) — `YEARLY_RETURN_TOO_EARLY` exige `N-1` non connue en annuel : une année annuelle qui
  prolonge l'annuel de `N-1` n'est pas un retour. Alternative : la formule sans cette condition (écartée : elle
  réavertissait `exception`, motif exigé, à chaque année annuelle qui suit un retour prématuré déjà motivé). Réversible.
- **C-3-19** (validation P3) — `NEW_REGISTRANT_NET_TAX_RATE` vise l'année du `registered_from` de toute inscription
  (la première, ou une reprise après cessation, nouvel assujettissement), non de la seule première ; nature
  `to_verify`, sans motif. Alternative : la première seule (écartée : une reprise est un nouvel assujettissement au
  sens de l'art. 78 OTVA, point à confirmer). Réversible.
- **C-3-20** (validation P4) — La migration crée ses deux tables par `CREATE TABLE` **sans** `IF NOT EXISTS`, verdict
  P5 `tracked-by-sqlx`. Motif : c'est la forme de toutes les migrations du dépôt et de tva1-1a, et la garde
  `absences_admises_epic_37_sont_gardees` (`backup.rs:1168`) cherche `CREATE TABLE <TABLE>` dans le SQL normalisé —
  la forme conditionnelle la ferait rougir. Alternative : garder `IF NOT EXISTS` et apprendre la forme à la garde
  (écartée : un fichier de plus touché, pour une idempotence que sqlx assure déjà). Réversible avant la première
  application dans une base persistante (P8).
- **C-3-21** (validation P4) — Conséquences de la couverture par la réunion des inscriptions : `YEAR_NOT_REGISTERED`
  et `YEAR_PARTIALLY_REGISTERED` se jugent sur la réunion ; une inscription **jointive** à la précédente (lendemain
  de son `registered_to`) n'est pas un nouvel assujettissement pour `NEW_REGISTRANT_NET_TAX_RATE` ; dans
  `YEARLY_RETURN_TOO_EARLY`, « connue » veut dire réglée, quelle que soit la couverture ; le refus `VAT_YEAR_FILED`
  d'une mutation d'inscription n'interroge que les années réglées (la différence des plages est infinie quand une
  borne vaut `NULL`, et une année déposée est toujours réglée). Alternative : la lecture par inscription (écartée :
  elle contredirait l'AC-5 et avertirait à tort d'un simple changement de numéro). Réversible (règles de
  `kesh-core`).
- **C-3-22** (validation P5) — `dryRun` n'exige jamais le motif : une simulation dont un avertissement est de
  nature `exception` rend `200 { warnings }` sans `reason`, et seule la mutation réelle rend
  `400 VAT_SETTINGS_REASON_REQUIRED`. Motif : l'écran appelle `dryRun` avant de savoir qu'il doit demander un motif.
  Alternative : rendre le `400` dès la simulation (écartée : le flux de l'écran, AC-15, s'y briserait). Réversible
  (règle de route). Le paramètre se lit à la main (`true` / `false`) pour rendre le JSON `VALIDATION_ERROR`.
- **C-3-23** (validation P6) — La section du manuel utilisateur, la ligne du guide d'API et les notes de version
  s'appellent « Paramètres TVA », du nom de l'écran (*Paramètres → TVA*), et non « Réglages TVA » : la garde G2
  `aucun_renvoi_au_menu_reglages` refuse le mot capitalisé « Réglages » dans les manuels français et le `README.md`.
  Alternatives : « Assujettissement et années de TVA » (écartée : ne renvoie pas à l'écran). Réversible (texte).
- **C-3-24** (validation P7) — Les avertissements d'une mutation se jugent **par différence** : ceux de l'état après,
  moins ceux déjà présents dans l'état avant (même fonction d'évaluation, clé `(code, params.year)`). Motif : sans
  cela, la modification d'une simple convention, ou d'une année éloignée, ferait exiger de nouveau un motif pour un
  avertissement `exception` d'une année voisine déjà enregistrée. Alternative : tout réémettre à chaque mutation
  (écartée : motif exigé pour un écart qui ne vient pas de la mutation). Réversible (règle de `kesh-core`).
  *(Amendée à la validation P8 : C-3-28.)*
- **C-3-25** (validation P7) — Ordre des contrôles d'une mutation, identique en simulation et en mutation réelle :
  tous les `VALIDATION_ERROR`, puis `404`, puis `409 OPTIMISTIC_LOCK_CONFLICT`, puis les refus de droit
  (`VAT_REGISTRATION_OVERLAP`, `VAT_YEAR_FILED`, `VAT_FLAT_RATE_NOT_ALLOWED`, `VAT_PERIODICITY_INCOMPATIBLE`), puis,
  pour la mutation réelle seule, `VAT_SETTINGS_REASON_REQUIRED`. Motif : un `Result<_, Refus>` unique rend le premier
  refus ; sans ordre écrit, deux règles violées à la fois rendraient un code au hasard de l'écriture. Alternative :
  laisser libre (écartée : test non déterministe). Réversible.
- **C-3-26** (validation P7) — L'écran affiche un refus par le libellé traduit de son **code** quand le code figure à
  la table des libellés (codes `VAT_*`), et le message du serveur (`errorMessageOf`) pour tout autre refus
  (`VALIDATION_ERROR`, qui nomme le champ, `OPTIMISTIC_LOCK_CONFLICT`). Alternative : toujours le message du serveur
  (écartée : en français littéral, il serait lu tel quel en allemand, en italien et en anglais). Réversible (écran).
- **C-3-27** (validation P7) — Libellés de l'écran : méthodes, périodicités, modes et natures par **clés littérales**
  (un `i18nMsg` par valeur) ; codes d'avertissement et de refus par deux tables littérales, patron de la G24, soit
  deux familles dynamiques de `i18n-keys.test.ts`. Alternative : tout en tables (écartée : cinq familles dynamiques
  de plus à tenir aux gardes pour douze valeurs). Réversible (écran).
- **C-3-28** (validation P8, amende C-3-24) — La différence des avertissements porte sur la clé
  `(code, params.year, nature)`, et **tout** avertissement d'année porte `params.year` (l'année mutée comprise). Motif :
  une mutation peut confirmer un écart — `NET_TAX_RATE_TOO_EARLY` d'une année passe de `to_verify` (décompte arrêté sur
  une année inconnue) à `exception` quand l'année manquante est créée dans une autre méthode ; sans la nature, l'écart
  confirmé serait tenu pour « déjà présent », ni rendu ni motivé. Les avertissements d'opération (`MID_YEAR_CHANGE`,
  `REGISTRATION_YEARS_NOT_SET`, `EXEMPTION_THRESHOLD`) restent hors différence. Alternative : ne rendre que
  l'avertissement dont la nature s'aggrave (écartée : un ordre des natures à définir pour un gain nul, un `to_verify`
  rendu de nouveau n'exigeant rien). Réversible (règle de `kesh-core`).
- **C-3-29** (validation P8) — La plage d'une inscription en cours, pour `REGISTRATION_YEARS_NOT_SET`, s'arrête au
  31 décembre de la plus grande des années du jour (Zurich) et de `registered_from`. Motif : sans borne, la liste
  des années non réglées irait jusqu'à 9999. Alternatives : la dernière année réglée (écartée : une société sans
  réglage n'aurait aucune borne), l'année suivant celle du jour (écartée : elle n'est pas encore à régler).
  Réversible (règle de `kesh-core`).
- **C-3-30** (validation P8) — Les libellés paramétrés des avertissements ont leur propre garde : `kesh-core` déclare
  les paramètres de chaque code, le test Rust de la liste close exige les mêmes variables dans les quatre catalogues,
  un test Vitest rend chaque libellé sans `{ $x }` survivant. Motif : `i18n-entrees-a-variables.test.ts` ne relève
  que les sites à clé littérale, et la table passe par un site à gabarit. Alternative : un `i18nMsg` littéral par code
  (écartée : dix-neuf sites au lieu d'une table, contre C-3-27). Réversible (tests).
- **C-3-31** (développement) — Le dépôt `vat_settings` expose deux formes de lecture : générique en exécuteur
  (`load_for_company`, `status_at`, par `sqlx::Acquire` : pool, connexion, transaction) et sur connexion
  (`load_for_company_on`, `status_at_on`, `&mut MySqlConnection`). Motif : le futur d'un handler Axum qui appelle la
  forme générique sur `&mut **tx` n'est pas `Send` (inférence de durée de vie de `Acquire<'a>`), ce qui rend le
  handler non montable ; la forme sur connexion le permet, et tva1-4 l'appellera dans sa transaction. Alternative :
  une seule forme sur connexion (écartée : l'export global et les tests lisent sur le pool). Réversible.
- **C-3-32** (développement ; *remplacé par C-3-37, annoté le 2026-12-05, revue P2*) — `year_has_filed_period` prend `&mut Transaction` (et non un exécuteur générique) :
  il n'est appelé que sous le verrou de société. Réversible à la branche des dépôts (TVA-4.1).
- **C-3-33** (développement) — L'avertissement d'année réévalué pour une **inscription** touche l'année elle-même
  (tous ses avertissements d'année, dont la couverture `YEAR_PARTIALLY_REGISTERED`) et ses trois suivantes réglées
  (avertissements de changement seuls), toujours par différence. Motif : « Couverture modifiée par une inscription »
  (AC-7) nomme les années touchées et leurs suivantes ; la couverture d'une année touchée est l'information la plus
  directe. Alternative : n'évaluer que les avertissements de changement aussi pour l'année touchée (écartée : la
  couverture devenue partielle ne serait pas dite). Réversible (`kesh-core`).
- **C-3-34** (développement) — Messages des refus `VAT_*` : `Display` de `Refus` dans `kesh-core`, première lettre
  capitalisée et point final par l'API ; `details` porte `{ method, periodicity }`, `{ otherRegistrationId }` ou
  `{ year }`. Le statut de `GET /status` rend `reason` `not_registered` ou `year_not_set`. Réversible.
- **C-3-35** (développement) — La garde Rust de la liste close est **G28** de `textes_coherents.rs` (numéro suivant
  G27) ; une autre story de l'epic qui ajouterait une garde la renumérote à la fusion. Le suffixe de clé d'un code se
  dérive du code (`VAT_` et `SETTINGS_` retirés, minuscules, tirets) et Vitest l'égale à la table. Réversible.
- **C-3-36** (développement) — Le numéro TVA s'affiche par une clé à variable (`vat-settings-number-display` :
  `{ $number } TVA`, `MWST`, `IVA`, `VAT`), et l'écran pré-remplit une inscription neuve avec l'IDE de la société
  (`GET /companies/current`), sans bloquer si la lecture échoue. Réversible.
- **C-3-37** (revue de code P1, L8) — `year_has_filed_period` devient générique en exécuteur (`Acquire`), comme
  l'AC-8 le nomme et comme `status_at` ; remplace C-3-32. Le corps ne lit encore rien (pas d'`acquire().await`) :
  les handlers restent `Send`. Si TVA-4.1, en branchant la requête, rend le futur d'un handler non `Send` (C-3-31),
  elle reprend le patron `status_at` / `status_at_on` (note au doc-comment). Alternative : garder `&mut Transaction`
  et écrire l'écart (écartée : l'AC-8 nomme un exécuteur). Réversible.
- **C-3-38** (revue de code P1, L7) — `REGISTRATION_YEARS_NOT_SET` liste au plus `ANNEES_NON_REGLEES_MAX`
  (cinquante) années, les **premières** sans réglage de l'inscription, dans l'ordre. Motif : une inscription du
  1000-01-01, admise par les bornes, ne doit emplir ni la réponse, ni l'audit, ni l'écran ; cinquante couvre toute
  inscription réelle (une borne de dix, essayée d'abord, tronquait les onze années d'un cas réel de
  `vat_settings_e2e`) ; garder les premières dit où le réglage commence à manquer. Alternatives : les plus récentes
  (écartée : une inscription jusqu'au 9999-12-31 rendrait les dernières années du calendrier) ; un paramètre « et N
  autres » (écartée : nouveau paramètre de libellé dans les quatre
  catalogues et G28 pour un cas d'école). Réversible (`kesh-core`).
- **C-3-39** (revue de code P1, M2) — Le refus `VAT_FLAT_RATE_NOT_ALLOWED`, l'aide de l'écran, le manuel et le guide
  d'API disent **la règle légale** (collectivités publiques, associations, fondations ; art. 37 al. 5 LTVA) **puis la
  limite de Kesh** (sociétés de type Association seulement), séparément. Le comportement ne change pas (Q-3-4).
  Réversible (textes).
- **C-3-40** (revue de code P1, L2, L3) — Écran : après un `409 OPTIMISTIC_LOCK_CONFLICT`, le dialogue reprend la
  ligne à jour (sa `version`) en gardant la saisie, et la simulation se refait ; une ligne disparue ferme le dialogue
  (refus en notification). La méthode **courante** d'une année en taux forfaitaire reste offerte dans la liste
  (`offeredMethods(rules, current)`), même si la société n'est plus Association (C-3-17). Réversible.
- **C-3-41** (revue de code P1, L6) — `MID_YEAR_CHANGE` se lit « changement d'une année déjà commencée » (quatre
  locales, repli, manuel) : il couvre l'année en cours comme une année passée qu'on corrige, conformément à la lettre
  de l'AC-7 (émis dès le 1er janvier N). Alternative : ne l'émettre que pour l'année en cours (écartée : change le
  comportement fixé par l'AC-7). Réversible (textes).

## Questions produit

- **Q-3-1** (tva1-3) — Périodicités admises pour le taux forfaitaire (la note de droit ne confirme que l'annuel,
  § 3.2 — précisé à la validation P2 de tva1-3 ; l'avertissement ne vise plus que les trois autres).
  *Proposition suivie* : les quatre admises, avertissement `to_verify` pour les trois non annuelles (systématique
  avant la validation P2), constante unique.
- **Q-3-2** (tva1-3) — Effective → TDFN : « trois ans » (loi) ou « trois périodes complètes » (Info TVA 12) ?
  *Proposition suivie* : trois périodes complètes, constante nommée, avertissement seulement.
- **Q-3-3** (tva1-3) — Société qui cesse d'être `Association` avec une année en taux forfaitaire : refuser le
  changement d'`org_type`, ou avertir ? *Proposition suivie* : rien en tva1-3 ; issue à ouvrir, refus proposé.
- **Q-3-4** (tva1-3) — Collectivités publiques et fondations non modélisées par `org_type` (taux forfaitaire).
  *Proposition suivie* : limite écrite, issue à ouvrir.
- **Q-3-5** (tva1-3) — Retrait rétroactif d'une autorisation (art. 80 OTVA) sur une année déposée : bloqué par
  `VAT_YEAR_FILED`. *Proposition suivie* : garder le refus ; la réouverture du dépôt (TVA-4.4) le lève.
- **Q-3-6** (tva1-3) — Motif exigé pour les seuls avertissements `exception`, non pour les « à vérifier ».
  *Proposition suivie* : oui.
- **Q-3-7** (tva1-3) — Radiation en cours d'année après le dépôt d'une période : `VAT_YEAR_FILED` se juge par année.
  *Proposition suivie* : garder le refus par année, la réouverture (TVA-4.4) le levant ; un refus par période se
  décidera en TVA-4 avec `vat_returns`.
- **C-3-42** (revue de code P3, 2026-12-05) — Choix d'affichage : sur l'écran des paramètres TVA, l'aide « le taux
  forfaitaire n'est pas offert » est masquée dès que la liste des méthodes contient `flat_rate`, y compris pour une
  société qui n'est plus de type Association et dont l'année est déjà en taux forfaitaire (la méthode courante reste
  offerte pour ne pas la perdre ; la limite est l'issue de Q-3-3). Réversible : une aide propre à ce cas.

### Story 81-6 — Solde (fiche du 2026-12-05)

- **C-6-1** — Retrait du 200 de `form_boxes()` sans migration ni reprise : l'epic n'est pas publié et l'écran ne
  proposait pas ce chiffre. Alternative : migration qui efface ou réécrit les lignes (écartée : aucune base publiée
  n'en porte). Réversible (une ligne).
- **C-6-2** — Libellé de méthode « Taux forfaitaire » (singulier) partout, texte des réglages. Alternative : le
  pluriel des codes ; écartée, la méthode porte un nom. Réversible (textes).
- **C-6-3** — `routes/tx.rs` ne couvre que les quatre routes aux copies identiques ; les sites en ligne aux messages
  différents restent. Alternative : tout unifier (écartée : changement de message observable). Réversible.
- **C-6-4** — « Epic 81 » appliqué aussi à `docs/MULTI-TENANT-SCOPING-PATTERNS.md`. Réversible.
  *(Annoté en validation P1 de 81-6, 2026-12-05 : C-6-3 — 25 sites en ligne portent le même message `begin tx: {e}` ;
  ils restent hors périmètre parce qu'ils sont antérieurs à l'epic et que le plafond est atteint, leur passage est
  tracé en issue (fiche, AC-11 point 9). C-6-4 — étendu à tout `docs/`, manuel compris (`securite.tex:70`).)*
  *(Annoté en validation P2 de 81-6, 2026-12-05 : C-6-3 — onze fichiers, non treize, dont `routes/vat.rs` que l'epic
  touche ; 18 `commit tx` hors des quatre copies, non 22.)*
  *(Annoté en validation P3 de 81-6, 2026-12-05 : C-6-4 — le manuel de 81-1b ne porte aucune occurrence de
  « Epic TVA-1 » : `securite.tex:70` dit « depuis la version qui les introduit » ; la règle vaut pour ce que T0
  relèverait. C-6-2 — le texte des réglages vaut dans chaque langue, TDFN comprise.)*
- **C-6-5** (validation P1) — Le test de `routes/tx.rs` passe par une fonction pure de construction de l'erreur,
  éprouvée sur `sqlx::Error::PoolClosed`, sans base. Alternative : pool fermé dans un `#[sqlx::test]` (écartée : une
  base pour éprouver un `format!`, et `commit` non couvert). Réversible.
- **C-6-6** (validation P4) — Trois choix de structure sans effet sur le comportement : `CHIFFRES_NON_PROPOSES`
  disparaît avec le 200, sa seule valeur (alternative : liste vide tolérée, écartée) ; la table des méthodes vit dans
  `lib/shared/utils/vat-method-label.ts` (alternative : la laisser aux codes, écartée : famille de clés interdite
  dans un dossier de feature à tiret) ; G32 lit chaque table dans son fichier (alternative : deux gardes, écartée :
  DRY). Réversible.
- **Q-6-1** (question produit, validation P1) — La conception se contredit sur le chiffre 200 : § 1.1 le cite parmi
  les `form_box`, § 3.1 en fait un total calculé. *Proposition suivie* : § 3.1 (200 n'est le chiffre d'aucun code),
  dans la ligne de C-1-27 et C-1b-1 ; § 1.1 à corriger au mainteneur. Réversible.
  *(Tranchée par l'orchestrateur le 2026-12-05, validation P2 de 81-6 : la proposition est suivie — le § 3.1 gouverne
  le calcul, le 200 est retiré des chiffres admis ; la correction du § 1.1 reste à faire au mainteneur.)*
- **C-6-7** (mise à jour du 2026-12-05) — Ordre et recouvrements : 81-6 passe en dernier (après 81-1c, 81-1d, 81-5a). Le
  refus du 200 reste ici (81-1c ne le retire pas) ; la limite de l'AC-4 est réduite (désactivation d'un code de 200
  employé admise par l'exception de 81-1c) ; le renommage de `docs/api-external.md` est déjà fait par la reprise de
  l'epic, AC-10 ne porte plus que sur l'audit d'idempotence et `MULTI-TENANT-SCOPING-PATTERNS.md`. Alternative : retirer
  le 200 dans 81-1c (écartée : 81-1c est validée, la modifier relancerait sa validation). Réversible (fiche).
- **C-6-8** (développement) — Le développement commence avant la fusion de 81-5a dans l'epic (développée en parallèle
  sur l'autre place), sur instruction de l'orchestrateur : 81-6 ne touche aucun fichier propre à 81-5a ; les catalogues,
  `sitesTotal` et `CANDIDATES_ATTENDUES` se recomptent à la fusion. Alternative : attendre la fusion (écartée par
  l'orchestrateur). Réversible (recompte à la fusion).
- **C-6-9** (développement) — `proposedFormBoxes` rend les chiffres du tableau du genre, puis la valeur courante si elle
  n'y est pas (branche `|| r.formBox === current` retirée avec `CHIFFRES_NON_PROPOSES`) : un 200 courant, posé hors
  des règles, s'affiche en fin de liste et non plus à sa place dans le tableau. Alternative : aucune (la place venait de
  la ligne du 200, retirée). Réversible.
- **C-6-10** (développement) — Le cas « code de 200 employé » de l'AC-4 est un test dédié
  (`un_code_200_employe_se_desactive`), l'emploi étant une équivalence posée par l'API (au sens de `EMPLOIS`) : le test
  de désactivation de 81-1c porte un code **non employé**, l'y étendre n'aurait pas montré que le gel ne bloque pas la
  désactivation. Alternative : ligne d'écriture ou compte par SQL (écartée : l'équivalence passe par la route, plus
  proche de l'usage). Réversible.
- **C-6-11** (développement) — Les commentaires d'historique de `i18n-keys.test.ts` qui disent « 200 compris » ou
  nomment `vat-codes-method-` (Story tva1-1b) restent tels quels et reçoivent une annotation datée de la Story 81-6
  (règle « recompter n'est pas réécrire l'historique ») ; les en-têtes vivants (`vat-codes.rules.ts`,
  `vat-codes-labels.ts`, G31, G32, tableau d'en-tête de `textes_coherents.rs`) sont corrigés. Réversible.
- **C-6-12** (développement) — Deux assertions E2E neuves tiennent l'AC-7 à l'écran : la ligne `EXPORT` de la liste des
  codes porte « Taux forfaitaire » au singulier (la ligne `TVA` d'abord visée ne porte que la méthode effective ; corrigé par `70cf28df9`, revue P1 L1) (`vat-codes.spec.ts`), la cellule de méthode de l'année porte le texte
  de la TDFN de l'assistant (`vat-settings.spec.ts`, avec une capture). Alternative : captures seules (écartée : une
  capture ne rougit pas). Réversible.


### Story tva1-5 — Ligne d'écriture codée, côté saisie (fiche du 2026-12-05)

- **C-5-1** — Le formulaire lit la méthode à la date par `GET /vat-settings/status?date=` (81-3), une fois par date, et
  non par le champ `method` de la proposition (qui n'est servie qu'au choix d'un compte). Alternative : la méthode de la
  dernière proposition ; écartée (un code choisi à la main n'en a pas). Réversible.
- **C-5-2** — Le compte de la ligne de TVA générée se trouve par rôle (`VatPayable` pour une vente, `VatRecoverable`
  pour un achat, singletons), comme le serveur juge la ligne `tax` (C-4-17) ; absent : pas de génération, avis.
  Alternative : les désignations des réglages de facturation (`defaultVatRecoverableAccountId`) ; écartée, le serveur
  refuserait une ligne `tax` sur un compte sans rôle. Question Q-5-2.
- **C-5-3** — Un groupe par code : les bases d'un même code partagent un groupe et une ligne de TVA ; un code neuf
  prend le plus petit numéro libre ; une ligne relue garde son groupe. Conforme à la conception § 1.3. Réversible.
- **C-5-4** — La ligne générée se recalcule tant que son montant n'est pas retouché ; retouchée, relue ou venue de
  l'assistant, elle est gardée et l'écart s'avertit. Alternative : recalcul toujours ; écartée (Kesh ne recalcule pas
  la TVA facturée, art. 28 LTVA). Réversible.
- **C-5-5** — Part non déductible : ligne ordinaire sans code au compte de la **première base** du groupe, même côté
  (C-4-18). Alternative : une ligne par base au prorata ; écartée (arrondis multiples). Question Q-5-3.
- **C-5-6** — Colonne « Code TVA » affichée seulement si la société a un code actif ou si une ligne en porte un ;
  sinon aucun appel neuf (patron de la colonne analytique). Réversible.
- **C-5-7** — Grand livre et journal : le code au JSON et à l'écran seulement ; CSV et PDF inchangés (précédents
  C-15-1b-6, 37-4). Question Q-5-4.
- **C-5-8** — Écran des comptes : `defaultVatCodeId` omis du `PUT` si la liste des codes ne s'est pas chargée (absent =
  inchangé) ; jamais un retrait par défaut de chargement. Réversible.
- **C-5-9** — Assistant TVA achat : calcul inchangé (TVA-2.1) ; à l'insertion, si un code d'achat est proposé pour la
  charge et que la méthode est effective, la charge devient `base` et la ligne d'impôt préalable de l'assistant la
  ligne `tax` du groupe (aucune génération, pas de doublon) ; sinon lignes sans code. Question Q-5-5.
- **C-5-10** — Avertissements de la réponse (`warnings`) : avis non bloquant après l'enregistrement ; l'écart est
  aussi calculé à l'écran avant l'envoi, par la règle de 81-4b AC-5 (le serveur reste juge). Réversible.
- **C-5-11** — Le rôle de la ligne se dérive du compte (compte de TVA → `tax`, sinon `base`) ; pas de sélecteur de
  rôle à l'écran ; rôles différés non offerts (TVA-7). Alternative : un sélecteur ; écartée (le serveur refuse toute
  autre combinaison, rangs 6 et 7). Réversible.
- **C-5-12** — Les codes arrivent au formulaire par une prop `vatCodes` (défaut `[]`) chargée par les pages, comme
  `projects` : les tests existants du formulaire restent verts sans nouveau mock. Réversible.
- **C-5-13** — Signal de taille déclaré (quatre écrans, trois modules) : découpe 5a (formulaire et fiche) / 5b (comptes,
  grand livre, journal) proposée, non appliquée ; la validation tranche. Question Q-5-6.

- **C-5-14** (validation P1, 2026-12-05) — Taille : **81-5 n'est pas découpée** (3 modules, deux écrans sur quatre sans
  logique propre, second gate et second E2E que la découpe coûterait). Déclencheur écrit à la fiche : non-convergence
  de la validation ou de la revue (règle de splitting préventif) → découpe 5a (formulaire et fiche, AC-1 à AC-10) /
  5b (comptes, grand livre, journal, AC-11 et AC-12). Tranche C-5-13 et Q-5-6. Réversible.
- **C-5-15** (validation P1) — La ligne de TVA ne se génère que sur un **geste de l'utilisateur** dans la session,
  jamais au chargement, jamais sur un groupe relu, jamais quand l'écriture porte déjà une ligne sur le compte de TVA
  voulu (avis : coder cette ligne pour la lier). Alternative : générer dès qu'un groupe est sans ligne `tax` codée ;
  écartée (double TVA silencieuse sur une écriture relue ou saisie à la main). Précise C-5-4. Réversible.
- **C-5-16** (validation P1) — Préfixes de clés i18n : `journal-entries-vat-*` (et non `journal-entry-vat-*`, dette
  #30), `reports-ledger-*`, `reports-journal-*`, `accounts-*` ; pas de clé fabriquée par gabarit : tables littérales
  pour les textes choisis par un code (patron `vat-settings-labels.ts`). Corrige la fiche. Réversible.
- **C-5-17** (validation P1) — Rapports : la jointure `vat_codes` porte le prédicat de société
  (`vc.company_id = je.company_id`) ; défense en profondeur, `journal_entry_lines` n'ayant pas de `company_id`.
  Alternative : se fier au rang 1 de 81-4b ; écartée (un code étranger s'est enregistré avant lui et pourrait
  survivre). Réversible.
- **C-5-18** (validation P1) — Assistant TVA achat : ne code pas quand le code proposé a `deductiblePct` < 100
  (l'assistant ne scinde pas) ; code sinon, un taux choisi différent de celui du code étant averti par le serveur.
  Précise C-5-9 et Q-5-5. Réversible (TVA-2.1 reprend l'assistant). Le champ « Code TVA par défaut » de l'écran des
  comptes n'est envoyé que s'il est affiché (précise C-5-8). C-5-6 et C-5-12 s'entendent **du formulaire** : les pages
  chargent la liste des codes (`includeInactive=true`, lot tolérant), un appel neuf pour toute société.
- **C-5-19** (validation P2, 2026-12-05) — Trois précisions du formulaire : (a) seule une ligne **sans code** sur le
  compte de TVA voulu bloque la génération (avis « codez-la ») ; une ligne codée y est la ligne `tax` de son propre
  groupe et ne bloque pas un autre groupe (précise C-5-15, dont « codée ou non » bloquait le second code d'une écriture
  relue) ; (b) un code **proposé** (non choisi, non relu) est retiré quand la proposition suivante rend `null`, échoue
  ou n'est pas demandée (compte vidé, compte de TVA) — alternative : le garder ; écartée (faux rattachement muet,
  p. ex. un code de vente laissé sur une ligne de banque après correction du compte) ; (c) la ligne déductible et la
  ligne non déductible d'une scission forment une paire : une retouche de l'une marque les deux, la suppression de
  l'une garde l'autre et marque le groupe « TVA retirée », le retrait seul retire les deux (précise C-5-5). Réversible.
- **C-5-20** (validation P2) — Les avertissements après envoi se libellent par une table et **un** gabarit
  `journal-entries-vat-warning-…`, patron de `vat-settings-labels.ts`, déclaré aux trois tables de
  `i18n-keys.test.ts` (`SITES_GABARIT_ATTENDUS`, `MOTIFS_DYNAMIQUES`, `CARDINALITES` ; `sitesGabarit` 14 → 15).
  Alternative : un appel `i18nMsg` littéral par code ; écartée (le patron du dépôt pour les codes du serveur, et la
  cardinalité en dur qui rougit sur un code ajouté à la table). Pas de garde Rust du type G28 liant la table aux codes
  de `AvertissementTva` (81-4b) : limite écrite, un code inconnu s'affichant par son code. Corrige la fiche (C-5-16
  disait « pas de clé fabriquée par gabarit »). Réversible.

- **C-5-21** (découpage, 2026-12-05) — **81-5 est découpée** en **81-5a** (formulaire et fiche de l'écriture, AC-1 à AC-10)
  et **81-5b** (écran des comptes, grand livre et journal, AC-11 et AC-12), chacune avec sa part des AC de textes, de
  manuel et de recette : l'orchestrateur applique le déclencheur C-5-14 dès la P2, quatre MEDIUM sur cinq étant nés des
  corrections de la P1, tous côté formulaire (la P2 jugeait le déclencheur non atteint, la sévérité baissant). Alternative :
  une P3 sur la fiche entière ; écartée (le recyclage est constaté, la P3 ne le résorberait pas). 81-5b dépend de 81-4a et
  de 81-1b, non de 81-5a ; les deux se fusionnent dans l'ordre où elles sont prêtes et la seconde recompte les compteurs
  de `i18n-keys.test.ts`. Remplace C-5-14 (« non découpée »). Réversible.
- **C-5-22** (validation P3 de 81-5a, 2026-12-05) — La colonne « Code TVA » du formulaire ne s'affiche pas sur
  « un code actif » seul : le jeu suisse est installé actif à toute société neuve (81-1a AC-9), si bien que ce critère
  l'aurait imposée, avec l'avis de non-assujettissement et des appels de proposition, à une société qui n'est pas
  assujettie. Elle s'affiche si une ligne porte un code, ou si un code est actif **et** que le statut TVA de la date
  est `subject` ou `year_not_set` ; jamais pour `not_registered` sans ligne codée ; statut illisible : affichée avec
  l'avis. Le statut se lit donc dès qu'un code est actif, la colonne ou non ; taux et propositions seulement colonne
  affichée. Alternative : la colonne pour tout code actif (critère d'origine, C-5-6) ; écartée (contredit le principe
  « la saisie d'une société sans TVA ne change pas »). Précise C-5-6. Réversible. Question Q-5-8.
- **C-5-23** (validation P3) — Les lignes du brouillon gagnent une identité (`LineDraft.uid`, attribuée par le module de
  saisie TVA, optionnelle) : séquences de proposition, marques et paire de la scission s'adressent par `uid`, jamais par
  rang, la ligne de TVA s'insérant au milieu du tableau et `removeLine` décalant les rangs. L'état d'écran des lignes
  générées vit dans `vatMark` (`group`, `part` `tax` ou `rest`, `touched`), séparé de `vat` : la part non déductible est
  une ligne sans code (C-4-18) et n'a pas de `vat`. « TVA retirée » est un état du module, par groupe. Précise C-5-4 et
  C-5-19 (c). Réversible.
- **C-5-24** (validation P3) — `isVatAccountRole` et `isVatTaxRole` (`vat-lines.ts`) prennent `string | null` : le type
  `AccountRole` du frontend ne gagne les rôles différés qu'à 81-5b, et 81-5a ne touche pas `accounts.types.ts`
  (indépendance des deux filles, C-5-21). Sur un compte de rôle différé, la cellule du code est désactivée. Réversible
  (le paramètre se resserre une fois les deux filles fusionnées).
- **C-5-30** (validation P8 de 81-5a, 2026-12-05) — Deux précisions du formulaire. (a) **Le groupe ne suit `groupFor`
  qu'à la pose d'un code** (neuf, changé, ou *Aucun*) ; le changement de compte ne re-dérive que le rôle, et
  `groupFor` rend le groupe actuel d'une ligne dont le code ne change pas. Alternative : regrouper aussi au changement
  de compte (lecture de la P7, L-1) ; écartée — une base du second groupe relu d'un même code passait au premier, la
  ligne de TVA du second restait sans base. Précise C-5-3 et C-5-27 b. (b) **Sur un compte de rôle différé, une ligne
  qui porte déjà un code** (choisi ou relu, gardé au changement de compte) garde une cellule qui n'offre que *Aucun*,
  pour que le refus `VAT_BASE_LINE_ON_VAT_ACCOUNT` ait un remède à l'écran ; sans code, la cellule reste désactivée.
  Alternative : retirer le code d'office ; écartée (un code choisi ou relu n'est jamais retiré sans geste, AC-3).
  Précise C-5-24. Réversible.
- **C-5-25** (validation P3 de 81-5b, 2026-12-05) — Écran des comptes : le champ « Code TVA par défaut » s'affiche
  quand la liste des codes s'est chargée **et** que le compte porte déjà un défaut, ou que la liste compte un code actif
  et que la société a au moins une inscription TVA (`GET /vat-settings`, `registrations` non vide ; lecture en échec :
  affiché, comme le statut illisible de C-5-22) ; jamais si la liste des codes a échoué. L'envoi suit le patron du compte
  miroir (`mirrorFieldForUpdate`) : la clé seulement si la valeur change. Alternatives : « la liste compte un code »
  (critère de la fiche avant P3) ; écartée — le jeu suisse est installé à toute société neuve (81-1a AC-9), le champ
  serait apparu à toute société non assujettie ; le statut à la date du jour (`/vat-settings/status`) ; écarté — un
  défaut de compte n'est pas daté, et une inscription future ou passée doit permettre de le poser ou de le retirer.
  Précise C-5-8 et C-5-18. Réversible. Question Q-5-9.
- **C-5-26** (validation P3 de 81-5b) — Les quatre rôles de TVA se reconnaissent à l'écran des comptes par le même
  prédicat que le formulaire, `isVatAccountRole` (`vat-lines.ts`, C-5-24) ; la première des deux filles qui en a besoin
  l'ajoute, l'autre l'importe (règle déjà écrite pour la fonction de libellé d'un code). Alternative : une liste propre
  à la page des comptes ; écartée (DRY : une troisième copie de `AccountRole::is_vat_account`). Réversible.
- **C-5-27** (validation P4 de 81-5a, 2026-12-05) — Trois précisions du formulaire. (a) **Prédicat d'affichage
  unique** : la colonne « Code TVA » du formulaire (C-5-22) et le champ « Code TVA par défaut » de l'écran des comptes
  (C-5-25) s'affichent par **une** fonction pure, `showVatCodeField({ carriesCode, hasActiveCode, registration })`
  (`frontend/src/lib/features/vat-codes/vat-code-visibility.ts`), vraie si `carriesCode`, ou si `hasActiveCode` et
  `registration` ∈ {`registered`, `unknown`} ; `registration` ∈ {`registered`, `not_registered`, `unknown`, `pending`}.
  Le formulaire tire `registration` du statut à la date (`subject` ou `year_not_set` → `registered`), l'écran des
  comptes de l'inscription non datée (`registrations` non vide), et ajoute sa condition « liste chargée ». La première
  des deux filles qui en a besoin l'ajoute, l'autre l'importe (règle de C-5-26). Alternative : deux règles écrites
  chacune dans son écran ; écartée (DRY, et la valeur « en vol » n'était dite que d'un côté). **81-5b doit s'aligner**
  (AC-1 de 81-5b : nommer le prédicat). (b) **Groupe d'une ligne dont le code change** : elle quitte son groupe pour
  celui des bases du nouveau code (le plus petit numéro), sinon le plus petit numéro libre ; « une ligne relue garde son
  groupe » ne vaut que tant que son code ne change pas (sans quoi `VAT_GROUP_MIXED_CODES`, que l'écran ne permet pas de
  lever). Précise C-5-3. (c) **Génération par groupe éligible** : un geste sur une base rend son groupe éligible, et la
  génération s'évalue à chaque changement de ses entrées, arrivées asynchrones comprises (code proposé, statut, taux,
  cours) ; la colonne qui apparaît fait proposer les comptes déjà posés. Précise C-5-15. Réversible.
- **C-5-28** (validation P4 de 81-5b, 2026-12-05) — Écran des comptes, quatre précisions. (a) **Chargement** : la liste
  des codes et les réglages TVA se lisent une fois, dans un `$effect` propre (patron `loadCompany`), non dans celui de
  `loadAccounts` relancé à chaque coche de `showArchived` ; deux lectures indépendantes à trois états. (b) **Refus du
  serveur** (`VALIDATION_ERROR` sur `defaultVatCodeId`, `VAT_DEFAULT_ON_VAT_ACCOUNT`) : au pied du formulaire, message
  du serveur tel quel ; alternative « sous le champ » écartée (aucun champ structuré dans `VALIDATION_ERROR`, il faudrait
  lire le texte). (c) **Rôle de TVA choisi** : le champ se vide et ne se restaure pas au retour à un autre rôle ; la
  requête porte alors le rôle et `defaultVatCodeId: null`, que 81-4a doit juger sur l'état résultant (contrôle à T0 ;
  sinon la story s'arrête et le dit). (d) *Aucun* réemploie `accounts-mirror-none`. Précise C-5-8, C-5-25, C-5-27.
  Réversible.
- **C-5-29** (validation P5 de 81-5a, 2026-12-05) — Trois précisions de la règle du geste (C-5-27 c) et du groupe
  (C-5-27 b). (a) **La marque d'éligibilité est portée par la ligne** (son `uid`), non par le groupe : une ligne sans
  code n'a pas de groupe, que la proposition crée ; un groupe est éligible s'il compte une base touchée, et un groupe
  qui compte une ligne dont le `vat` a été relu à l'ouverture est « gardé » (jamais généré tant que son code ne change
  pas). Alternative : marque par groupe, écartée (rien à marquer au geste du parcours nominal). (b) **Le rattrapage des
  propositions est borné aux comptes choisis par l'utilisateur dans la session** (registre des demandes différées) :
  en modification, tous les comptes sont posés au montage et le statut arrive ensuite ; sans cette borne, ouvrir une
  écriture pour en changer le libellé aurait codé ses lignes. Alternative : rattraper toute ligne sans code ; écartée
  (écriture silencieuse sur une écriture relue). (c) **Numéro de groupe libre** = porté par aucune ligne, ligne de TVA
  comprise, quel que soit son code (sans quoi la base passée au code B reprenait le numéro de la ligne de TVA du code
  A). S'ajoutent deux précisions sans alternative : évaluation de génération idempotente, et statut et taux datés
  (aucun recalcul sur ceux d'une autre date). Précise C-5-3, C-5-15, C-5-27. Réversible.
- **C-5-31** (validation P5 de 81-5b, 2026-12-05) — Écran des comptes, deux précisions. (a) **L'envoi du défaut suit
  l'affichage** : `vatDefaultFieldForCreate(selected, shown)` et `vatDefaultFieldForUpdate(account, selected, shown)`
  rendent `{}` quand `shown` (le booléen même qui affiche le champ) est faux. Sans quoi le rôle de TVA choisi, qui vide
  l'état du champ (C-5-28 c), envoyait `null` sur un compte qui porte un défaut alors que la liste des codes était en vol
  ou en échec — un défaut retiré sur un échec de chargement, contre C-5-8. Dans ce cas, la clé est absente et le refus
  `VAT_DEFAULT_ON_VAT_ACCOUNT` du serveur s'affiche au pied du formulaire. Alternative : ne vider l'état qu'à champ
  affiché ; écartée (deux conditions au lieu d'une, et la fonction pure resterait aveugle au masquage). (b) *Aucun* a sa
  clé, `accounts-vat-default-none`, et ne réemploie plus `accounts-mirror-none` : « Keines » (de-CH) s'accorde à
  « das Konto », non à « der MWST-Code ». Remplace C-5-28 (d) ; précise C-5-8, C-5-28 c. Réversible.
- **C-5-32** (validation P6 de 81-5b, 2026-12-05) — Écran des comptes, deux précisions. (a) **Le champ « Code TVA par
  défaut » est un composant**, `features/accounts/AccountVatDefaultField.svelte` (patron `AccountMirrorField.svelte` :
  `<select>` natif, `idPrefix` `account-create` / `account-edit`, `data-testid` `{idPrefix}-dialog-vat-default` et
  `-hint`), et les deux fonctions pures d'envoi sont dans `features/accounts/vat-default.ts` (patron `mirror.ts`).
  Alternative : deux blocs dans les deux dialogues de la page ; écartée (DRY, page de 1070 lignes, aucun sélecteur
  nommé pour les tests). (b) **Les lectures des codes et des réglages TVA ne se lancent que pour un rôle qui peut
  modifier** (`canModify()`) : la consultation n'ouvre aucun dialogue. Alternative : les lire pour tout rôle ;
  écartée (deux appels sans usage). Précise C-5-28 a. Réversible.
- **C-5-33** (validation P7 de 81-5b, 2026-12-05) — Écran des comptes, deux précisions. (a) **Les options du champ « Code
  TVA par défaut » se calculent depuis le défaut du compte ouvert** (propriété `current` du composant, fonction pure
  `vatDefaultOptions(codes, current)` de `features/accounts/vat-default.ts` : codes actifs, plus `current` s'il est
  inactif), non depuis la valeur courante du `<select>`, et sans l'effet d'`AccountMirrorField` qui vide une valeur
  absente des candidats. Alternative : options tirées de `value` ; écartée (l'option du code inactif disparaîtrait au
  premier changement de choix, sans retour possible). (b) **Le second compte de l'étape « rôle de TVA + `null` » de
  l'E2E est un compte de passif** : les rôles autres que `DefaultRevenue` n'admettent que l'actif ou le passif
  (`accepts_account_type`), un compte de produit recevrait `ACCOUNT_ROLE_INVALID_FOR_TYPE`. Précise C-5-32 a.
  Réversible.

### Story tva1-5b — développement (2026-12-05)

- **C-5b-dev-1** — *Contexte* : AC-1, source de `registration` et règle « liste chargée ». *Retenu* : le type des
  lectures à trois états (`Lecture<T>` : `pending`, `loaded`, `failed`), `registrationOf(settings)` et
  `vatDefaultShown(codes, settings, current)` sont des fonctions pures de `features/accounts/vat-default.ts`, testées
  seules (tableau de vérité) ; la page ne fait que lire et appeler. *Alternatives* : la règle écrite dans la page en
  `$derived` (non testable sans monter la page). *Réversibilité* : totale.
- **C-5b-dev-2** — *Contexte* : C-5-26, `vat-lines.ts` absent (81-5a non fusionnée). *Retenu* : le fichier est créé avec
  le seul `isVatAccountRole(role: string | null)` et son test ; `isVatTaxRole` et les fonctions du formulaire restent à
  81-5a, qui ajoute au fichier sans recopier. `vat-code-visibility.ts` (`showVatCodeField`) est créé de même, à la
  signature de 81-5a AC-1. *Alternatives* : poser aussi `isVatTaxRole` (code sans usage ici). *Réversibilité* : totale.
- **C-5b-dev-3** — *Contexte* : AC-1, « le choix d'un rôle de TVA vide le champ » (C-5-28 c). *Retenu* : le vidage est un
  `$effect` du composant (`disabled` vrai → `value = ''`), si bien que le banc le teste sans la page ; la page ne passe
  que `disabled = isVatAccountRole(rôle)`. *Alternatives* : effet dans la page, deux fois (création, modification).
  *Réversibilité* : totale.
- **C-5b-dev-4** — *Contexte* : AC-1, libellé d'une option. *Retenu* : « code — libellé » (`codeLabel` de 81-1b) ; un code
  inactif posé s'affiche sans marque « (inactif) », faute de clé prévue par la fiche. *Alternatives* : une clé de plus
  pour la marque. *Réversibilité* : totale (ajout d'une clé).
- **C-5b-dev-5** — *Contexte* : AC-5, constat « avant » de l'E2E. *Retenu* : le grand livre se lit sur un compte de
  produit neuf, le journal sur un seul jour de l'exercice propre au passage (dérivé de l'horodatage), après une
  écriture sans code ce jour-là ; une écriture codée d'une autre spec du même passage ne fausse ainsi pas l'« avant ».
  *Alternatives* : journal sur tout l'exercice (fragile dès qu'une autre spec code une ligne). *Réversibilité* : totale.
- **C-5b-dev-6** — *Contexte* : AC-2, tests Rust. *Retenu* : les codes sont posés en SQL direct (la société seedée n'en
  porte aucun) ; la ligne codée de la société passe par `journal_entries::create` avec `vat` (chemin réel de 81-4a), la
  ligne au code étranger par un `UPDATE` (avec `vat_role`, `vat_group`). Test neuf `tests/ligne_codee.rs`, patron de
  `tests/documents.rs`. *Réversibilité* : totale.
- **C-5b-dev-7** — *Contexte* : AC-4, G29. *Retenu* : `\subsubsection{Code TVA par défaut}` sous *Ajout d'un compte*
  (étiquette `sec:code-tva-defaut`), `\paragraph` pour les rôles différés sous *Rôles des comptes*, une puce au grand
  livre et un `\paragraph` au journal ; aucun `\section`. *Réversibilité* : totale.
- **C-5b-dev-8** — *Contexte* : AC-3, place des clés. *Retenu* : un bloc propre à la story en fin des quatre catalogues,
  les deux clés `account-role-*` des rôles différés comprises (et non à côté des dix autres rôles) : règle des fichiers
  communs, un bloc par epic. *Réversibilité* : totale.

## Questions produit

- **Q-5-1** (tva1-5) — La ligne de TVA se génère-t-elle d'office (conception § 12 : « générée et liée ») ou par un
  bouton ? *Proposition suivie* : d'office, retirable, non regénérée pour le groupe une fois retirée.
  **Tranchée** (validation P6 de 81-5a, 2026-12-05, C-0-5) : par un bouton explicite du groupe, « Ajouter la ligne de
  TVA », calculée une fois et jamais recalculée d'office.
- **Q-5-2** (tva1-5) — Compte de la ligne générée par le rôle du compte, alors que l'assistant d'achat emploie la
  désignation des réglages de facturation (deux réglages qui peuvent diverger). *Proposition suivie* : le rôle
  (C-5-2, C-4-17) ; l'écart des deux réglages se dit au manuel.
- **Q-5-3** (tva1-5) — Part non déductible au compte de la première base du groupe. *Proposition suivie* : oui (C-5-5).
- **Q-5-4** (tva1-5) — Code TVA absent des exports CSV et PDF du grand livre et du journal. *Proposition suivie* : oui
  jusqu'à TVA-3 (C-5-7).
- **Q-5-5** (tva1-5) — Lignes de l'assistant d'achat codées par la proposition ; non codées si le compte désigné n'a
  pas le rôle `VatRecoverable`. *Proposition suivie* : oui (C-5-9), le calcul de l'assistant étant repris en TVA-2.1.
- **Q-5-6** (tva1-5) — Découper 81-5 en 5a / 5b (dix stories à l'epic). *Proposition suivie* : non découpée à la fiche ;
  la validation tranche (C-5-13).
- **Q-5-7** (tva1-5) — L'epic compte dix stories (81-5 découpée en 81-5a et 81-5b). *Proposition suivie* : oui, découpée
  (C-5-21) ; dépasse la borne de six stories des epics de correction, mais l'Epic 81 est un epic de fonctionnalité nouvelle.
- **Q-5-8** (tva1-5a, validation P3) — Une société qui n'est pas inscrite à la TVA, mais dont le jeu suisse est installé,
  ne voit-elle ni la colonne « Code TVA », ni l'avis de non-assujettissement sur ses écritures ? *Proposition suivie* :
  oui, sauf si une ligne porte déjà un code (C-5-22) ; une société inscrite sans année réglée voit la colonne et l'avis.
- **Q-5-9** (tva1-5b, validation P3) — Le champ « Code TVA par défaut » de l'écran des comptes est-il masqué pour une
  société qui n'a aucune inscription TVA (jeu suisse installé ou non), sauf sur un compte qui porte déjà un défaut ?
  *Proposition suivie* : oui (C-5-25) ; le critère est l'inscription, quelle qu'en soit la période, et non le statut à
  la date du jour.
### Story 81-1c — Codes lisibles et chiffres datés (fiche du 2026-12-05, suspendue — conception à arrêter)

- **C-1c-1** (81-1c) — Jeu suisse de vingt-cinq codes lisibles (décision de conception du 2026-12-05). Écarts : `APSETR`
  à chiffre **dérivé** de la date (382 / 383) plutôt que fixe, la décision prévoyant le chiffre daté par version du
  formulaire ; `EXPORT` et `EXONERE` tous deux au 220 et valides pour les trois méthodes, comme l'ancien `220`.
  Alternative : `APSETR` à 383 fixe (écartée : faux pour une acquisition de 2023). Réversible (données du jeu).
- **C-1c-2** (81-1c) — `DIMCP`, `DIMCPRED`, `DIMCPHEB` : genre `sale`, chiffre 235, catégorie exigée (la diminution
  réduit aussi la base au taux), méthode effective seule (chiffre 235 en TDFN non confirmé, Q-1c-2). Réversible.
- **C-1c-3** (81-1c) — **Aucune migration** : le schéma de `20261203000001` admet déjà les codes lisibles, le chiffre
  vide d'une acquisition et le 235 ; le `COMMENT` de `form_box`, devenu incomplet, n'est pas modifié (P8 ; un
  `MODIFY COLUMN` pour un commentaire serait un site P3). Alternative : migration DDL de commentaire (écartée, sans
  effet). Réversible.
- **C-1c-4** (81-1c) — La version des chiffres se choisit par la date de l'opération (celle du taux), non par la
  période déclarée. Réversible (fonction pure) ; Q-1c-3.
- **C-1c-5** (81-1c) — Bases portant l'ancien jeu : *Installer le jeu suisse* renomme en place (même `id`) les anciens
  codes restés à leur définition d'origine, ignore les autres avec leur raison (`modified`, `target_exists`), et trace
  le tout à l'audit ; anciennes clés `vat-code-std-…` retirées des catalogues. Alternatives : accepter les doublons de
  sens (écartée : bases de dev de l'Epic 82) ; migration de données (interdite) ; renommage au démarrage (écartée : une
  écriture non demandée). Réversible.
  *(Annoté en validation P5 : le renommage est retiré par C-0-11 ; seul le retrait des anciennes clés
  `vat-code-std-…` des catalogues reste.)*
- **C-1c-6** (81-1c) — Libellés : sans « taux normal » pour les codes normaux (forme de l'exemple de la décision), la
  catégorie entre parenthèses pour les autres. Réversible (textes).
- **C-1c-7** (81-1c) — Filtre du sélecteur par type de compte : `Revenue` → ventes, hors champ ; `Expense` → impôt
  préalable, acquisitions, corrections ; `Asset` → impôt préalable, acquisitions ; `Liability` → hors champ ; le reste
  sous « Autres codes… ». Le taux et le chiffre à la date viennent du serveur (`GET /vat-codes?date=`), non d'un
  miroir côté écran. Réversible ; Q-1c-4.

#### Questions produit (81-1c)

- **Q-1c-1** — Correspondance des chiffres 3xx / 38x et des taux sur le formulaire 2024. *Proposition suivie* : 302,
  312, 342, 382 (2018-2023) et 303, 313, 343, 383 (depuis 2024), constantes nommées.
- **Q-1c-2** — Chiffre 235 en TDFN depuis 2025. *Proposition suivie* : `DIMCP*` en effective seule.
- **Q-1c-3** — Version des chiffres par date d'opération ou par période déclarée. *Proposition suivie* : date
  d'opération.
- **Q-1c-4** — Codes hors champ proposés sur un compte de passif. *Proposition suivie* : oui.

### Story 81-1c — reprise, conception arrêtée (fiche du 2026-12-05)

*(Annoté le 2026-12-05 à la reprise : la section précédente reste telle quelle. C-1c-2, C-1c-4, C-1c-5 et C-1c-6 restent
valables — C-1c-5 complété par C-1c-18, C-1c-6 par C-1c-19 ; C-1c-1 est remplacé par C-1c-17, C-1c-3 par C-1c-8 ; C-1c-7
passe à 81-1d, C-1d-1. Q-1c-1 à Q-1c-3 restent ; Q-1c-4 passe à 81-1d, Q-1d-1.)*

- **C-1c-8** (81-1c) — **Une migration DDL non breaking**, `20261205000001_vat_jurisdiction.sql`, remplace « aucune
  migration » (C-1c-3) : la juridiction des codes, des taux et des inscriptions, le régime, l'élargissement de
  `chk_accounts_role` ne tiennent pas dans le schéma de `20261203000001`. Les trois migrations TVA déjà passées sur des
  bases persistantes ne se modifient pas (P8). Alternative : modifier `20261203000001` (interdit, P8). Réversible avant la
  fusion dans l'epic.
- **C-1c-9** (81-1c) — Contrainte de forme de la juridiction en `BINARY jurisdiction REGEXP '^[A-Z]{2}$'` (forme des
  migrations récentes, C-37-1-1), non la forme de `companies.country`, qui sous `utf8mb4_unicode_ci` laisse passer `ch`.
  Le défaut de `companies.country` et `contacts.country` s'ouvre en issue au développement. Réversible.
- **C-1c-10** (81-1c) — `vat_registrations.scheme` sans liste `CHECK` fermée (forme seule, `^[a-z][a-z_]{0,19}$`) ; les
  cinq valeurs (`domestic`, `oss_union`, `oss_non_union`, `ioss`, `foreign_domestic`) déclarées en Rust (`VatScheme`) avec
  `regime_admis(juridiction, régime)`. Critère (a) de la note sur la TVA étrangère : un régime neuf (l'UE en annonce) ne
  doit élargir aucune contrainte. Alternative : `CHECK` à cinq valeurs (écartée, (a)). Réversible.
- **C-1c-11** (81-1c) — `vat_number` élargi à `VARCHAR(20)` (`MODIFY COLUMN`, cas P3 à la lettre, `-- breaking-skip-bump:`
  justifié) et `chk_vat_registrations_vat_number` reposée **conditionnelle** : `CHE` + 9 chiffres pour `CH`, `[A-Z0-9]{2,20}`
  sinon. Un numéro d'un État de l'UE dépasse douze caractères ; faire l'élargissement maintenant évite un second `MODIFY`.
  Alternatives : supprimer le filet `CHE` (écartée : la base perdrait un contrôle qu'elle tient) ; reporter à l'epic des
  inscriptions étrangères (écartée, (a)). Réversible.
- **C-1c-12** (81-1c) — `uq_vat_codes_company_code` inchangée : un nom de code reste unique dans la société, toutes
  juridictions confondues (il désigne le code dans les écrans et le sélecteur). Alternative : clé `(company_id,
  jurisdiction, code)` (écartée : deux codes `TVA` dans une liste). Réversible avant publication.
- **C-1c-13** (81-1c) — En 81-1c, l'API et les écrans ne créent que des codes, taux et inscriptions `CH` ; `jurisdiction`
  est rendue en lecture, non acceptée en écriture ; les objets étrangers n'existent que dans les fixtures de test. Les
  règles d'un code étranger (`valider_code` par juridiction) viendront avec l'epic qui crée les codes étrangers. Sans
  effet sur le comportement prévu. Réversible.
- **C-1c-14** (81-1c) — `GET /vat-rates` (liste datée) et les contrôles des taux des documents (factures, avoirs,
  articles) ne voient que les taux `CH` ; `?history=true` et l'export les rendent tous, avec `jurisdiction`. Les documents
  de Kesh sont suisses. Réversible (un paramètre de juridiction s'ajoutera).
- **C-1c-15** (81-1c) — Les lectures du réglage suisse (`load_for_company`, `status_at`, `find_registration_for_company`)
  et `GET /vat-settings` ne voient que les inscriptions `CH` / `domestic` ; réponse de l'API inchangée. Évite qu'une
  inscription étrangère rende la société assujettie en Suisse (critère (d)). Réversible.
- **C-1c-16** (81-1c) — Contrôle des lignes par juridiction, sur les sites de 81-4b : rang 3 (assujettissement suisse) et
  rang 5 (ligne de TVA en TDFN ou en taux forfaitaire) pour les seuls codes `CH` ; rang 6 par juridiction ; **rang 6 bis
  neuf**, `VAT_TAX_LINE_JURISDICTION_MISMATCH` (message clair plutôt que le rang 6 générique) ; rang 7 étendu aux rôles
  étrangers ; rang 4 pour tous. Alternative : réemployer le rang 6 avec `details.expectedJurisdiction` (écartée : message
  trompeur). Réversible ; Q-1c-5.
- **C-1c-17** (81-1c) — Jeu suisse de **vingt-sept** codes (liste arrêtée) ; chiffre dérivé pour `TVA`, `TVARED`,
  `TVAHEB`, `APSETR`, `APSETRRED` ; `COR` et `CORRED` portent une catégorie, d'où la règle « 415 : catégorie exigée » ;
  méthodes reprises de l'ancien jeu (`TOUTES` pour 205, 220-280, acquisitions, 415, hors champ). Réversible (données du
  jeu) ; Q-1c-6.
- **C-1c-18** (81-1c) — Renommage par *Installer le jeu suisse* : la ligne reçoit la définition entière du nouveau code ;
  troisième raison d'ignorer un renommage, `in_use`, quand la nouvelle définition change un champ gelé d'un code employé
  (`383` → `APSETR`, `415` → `COR`) ; le nouveau code s'installe alors à côté. Alternative : renommer quand même (écartée :
  contourne le gel des champs d'un code employé). Réversible ; Q-1c-7.
  *(Retiré par C-0-11 : plus de renommage de l'ancien jeu.)*
- **C-1c-19** (81-1c) — Deux clés par code du jeu : `vat-code-std-<code>` (nom clair, affiché dans les listes et le
  sélecteur) et `vat-code-std-<code>-description` (la description de la liste arrêtée, affichée sous le nom et cherchée
  par le sélecteur). Réversible (textes).
- **C-1c-20** (81-1c) — Les rôles `ForeignVatPayable` et `ForeignVatRecoverable` sont offerts par l'écran des comptes,
  comme les rôles différés depuis 81-5b, et comptent comme comptes de TVA (`is_vat_account`, `isVatAccountRole` : jamais
  de code par défaut). Réversible.
- **C-1c-21** (81-1c) — Acquisitions : un chiffre par version pour toutes les catégories (382 puis 383), le portail ne
  gardant qu'une ligne 383 (conception § 5) ; constantes « à confirmer ». Réversible (constantes) ; Q-1c-1.
- **C-1c-22** (81-1c, validation P1) — **Antériorité des codes hors des règles neuves** : un `PUT /vat-codes/{id}` qui
  garde inchangés genre, chiffre, catégorie et méthodes n'est refusé ni par `FormBoxDerived` ni par la catégorie exigée du
  415 ; un `POST`, ou un `PUT` qui change l'un de ces champs, suit les règles neuves. Sans cela, un ancien `383` ou `415`
  laissé en place (`in_use`) ne pourrait plus être désactivé (le `PUT` revalide le code entier, le gel interdit de le
  rendre conforme). Alternatives : garder 383 admis pour `acquisition` (écartée : le chiffre est dérivé, conception) ;
  une route de désactivation à part (écartée : élargit le contrat pour un seul cas). Réversible.
  *(Retiré par C-0-11 : plus de règle d'antériorité ; seule exception : un `PUT` qui ne change que `active`.)* *(Précisé en validation P5 : désactivation seule, C-1c-28.)*
- **C-1c-23** (81-1c, validation P1) — Routes suisses et objets étrangers : `PUT`/`DELETE /vat-rates/{id}` d'un taux non
  `CH` → `404`, comme les inscriptions (C-1c-15) ; l'export global lit toutes les inscriptions (lecture non filtrée), les
  lectures du réglage seules filtrent `CH`/`domestic`. Sans effet aujourd'hui (aucun objet étranger hors des fixtures).
  Réversible.
- **C-1c-24** (81-1c, validation P2) — Ordre du `PUT /vat-codes/{id}` : la **forme** du corps reste contrôlée avant toute
  lecture, mais les **règles** de `valider_code` passent après la lecture du code et le contrôle de version, parce que la
  règle d'antériorité (C-1c-22) a besoin de l'état antérieur. Conséquence visible : un `PUT` fautif sur un code absent ou
  périmé rend `404`/`409` et non `400`. Alternative : lire l'antérieur avant `analyser` (écartée : lecture et verrou avant
  tout contrôle de forme). Réversible.
  *(Annoté par C-0-11 : maintenu pour l'exception seule — la règle de `valider_code` se lève après la lecture du code.)*
- **C-1c-25** (81-1c, validation P2) — `REMPLACEMENTS_JEU_1A` porte la **définition d'origine complète** de chacun des
  vingt et un anciens codes (copie de la liste de 81-1a), non les seuls noms : « porte encore sa définition d'origine » ne
  se décide pas sans elle. Un ancien code désactivé et intact est renommé et reste inactif ; raison d'ignorance : première
  vraie de `target_exists`, `modified`, `in_use`. Réversible.
  *(Retiré par C-0-11 : plus de `REMPLACEMENTS_JEU_1A`.)*
- **C-1c-26** (81-1c, validation P2) — `COR` et `CORRED` (415 à catégorie) entrent dans les avertissements base × taux de
  81-4b : la correction se calcule base × taux, comme la liste arrêtée le dit en les distinguant par le taux ; le rang 8
  reste inchangé pour `DIMCP*` (un code de vente au débit d'une charge reste refusé). Alternative : couper les avertissements
  pour le genre `correction` (une condition ; Q-1c-8). Réversible.
- **C-1c-27** (81-1c, validation P3) — Réalisation du gel de l'antériorité (C-1c-22) : `valider_code` et
  `valider_code_modifie` partagent une fonction interne qui prend le gel en paramètre et, sous gel, saute le seul
  contrôle gelé (chiffre posé d'une acquisition, catégorie exigée du 415) puis poursuit les autres — filtrer après coup
  le résultat de `valider_code`, qui s'arrête au premier refus, sauterait les contrôles suivants (part déductible). Le dialogue
  de l'écran applique le même gel (`validateVatCodeForm` reçoit l'antérieur ; la catégorie d'un ancien `383` reste
  montrée et envoyée). Alternative : dupliquer `valider_code` sans les deux refus (écartée, DRY). Réversible.
  *(Retiré par C-0-11 : plus de gel ; sans objet.)* *(Annotation replacée sous son entrée en validation P5 : elle
  suivait par erreur le titre des questions produit.)*
- **C-1c-28** (81-1c, validation P5) — L'exception de l'AC-10 est un `PUT` de **désactivation** seule : corps égal au
  code lu (équivalences comparées comme ensembles) et `active` à `false` (`ne_fait_que_desactiver`). La réactivation
  d'un code hors des règles reste refusée, comme tout `PUT` qui change autre chose que l'état : un code inactif qui ne
  suit pas les règles ne revient pas à l'emploi sans être rendu conforme. C-0-11 disait « un `PUT` qui ne change que
  `active` », ce qui admettait aussi la réactivation, contraire à son objet (désactiver). Alternative : toute bascule de
  `active` (écartée : rouvre l'emploi d'un code non conforme). Réversible (une condition).

#### Questions produit (81-1c, reprise)

- **Q-1c-5** — Un code étranger se juge-t-il par l'assujettissement suisse (rang 3) ? *Proposition suivie* : non.
- **Q-1c-6** — `COR` et `CORRED` valides pour les trois méthodes ? *Proposition suivie* : oui, comme l'ancien `415`.
- **Q-1c-7** — Ancien code employé dont la nouvelle définition change un champ gelé : renommer ? *Proposition suivie* :
  non (`in_use`), le nouveau code s'installe à côté.
  *(Retiré par C-0-11 : question retirée.)*
- **Q-1c-8** — Le chiffre 415 se calcule-t-il base × taux (avertissements de 81-4b appliqués à `COR`/`CORRED`) ou est-il un
  montant d'impôt saisi tel quel ? *Proposition suivie* : base × taux (C-1c-26).

### Story 81-1c — développement (2026-12-05)

- **C-1c-dev-1** (81-1c) — *Contexte* : le squash du schéma de test (C-1a-rp1-1, forme minimale). *Retenu* : édition
  minimale du fichier de la branche (en-tête « 104 migrations », quatre blocs `CREATE TABLE` touchés) à l'outil
  d'édition, chaque ligne recopiée de la sortie de `mariadb-dump --no-data` lancé **dans le conteneur** du serveur de
  la place 2, sur une base migrée par `sqlx migrate run` (le client de la station exige TLS, que le serveur n'offre
  pas : `scripts/regen-test-schema.sh` n'a pas tourné). Blocs comparés à l'octet à la sortie du dump avant le commit.
  *Alternatives* : régénérer tout le fichier (autre client, conflits de fusion, C-1a-rp1-1). *Réversibilité* : toute
  régénération par le script.
- **C-1c-dev-2** (81-1c, AC-10) — *Contexte* : la règle de `valider_code` passe après la lecture du code au `PUT`.
  *Retenu* : `analyser(corps, Regles::Levees | Regles::Differees)` rend le refus de règle sans le lever au `PUT` ; le
  `POST` le lève au même point qu'avant (ordre des refus inchangé au `POST`). L'exception est la fonction pure
  `ne_fait_que_desactiver(code lu, équivalences lues, corps analysé)`, évaluée après `controler_en_base`.
  *Alternatives* : une seconde fonction d'analyse (doublon). *Réversibilité* : locale à la route.
- **C-1c-dev-3** (81-1c, AC-1.7) — `COLONNES_TVA` de `kesh-db/tests/common/mod.rs` gagne la seule
  `vat_rates.jurisdiction` : `vat_codes` et `vat_registrations` n'existent pas sur une base d'avant la tva1-4a, la
  seule que ces helpers montent. *Réversible.*
- **C-1c-dev-4** (81-1c, AC-2) — `valider_champs_inscription(juridiction, du, au, numéro)` rend le numéro normalisé
  en `String` (et non plus `CheNumber`) : un numéro étranger n'est pas un `CheNumber`. Le seul appelant (route du
  réglage suisse) passe `CH`. *Réversible.*
- **C-1c-dev-5** (81-1c, AC-5) — Le filtre du réglage suisse est un fragment unique `jurisdiction = ? AND scheme = ?`
  lié aux constantes `Juridiction::CH` et `VatScheme::Domestic` (jamais écrites dans le SQL), employé par les
  lectures et par l'`UPDATE` et le `DELETE` des inscriptions. *Réversible.*
- **C-1c-dev-6** (81-1c, AC-13) — Textes : la clé `vat-codes-form-box-by-rate` est gardée, son texte devient
  « chiffre déduit du taux à la date » (dialogue, et liste quand la date ne donne pas de chiffre) ; une clé neuve
  `vat-codes-form-box-derived-today` (« déduit du taux ({ $box } aujourd'hui) ») sert la liste. La description d'un
  code s'écrit par une clé **variable** (`i18nMsg(cle, '')`), non par un gabarit, pour rester un site non résolu à
  l'inventaire (un gabarit à préfixe vide aurait été compté comme famille dynamique). *Réversible.*
- **C-1c-dev-7** (81-1c, AC-4) — Le type `VatCodeResponse` de l'écran porte `jurisdiction` et `atDate`
  **facultatifs** (les fixtures antérieures restent valides) ; `payloadOf` ne les renvoie jamais. *Réversible.*
- **C-1c-dev-8** (81-1c, AC-15) — Le test « sauvegarde 0.17.6 » de `admin_full_import_e2e.rs` retire d'abord les
  tables absentes admises, puis les colonnes des tables encore présentes : `vat_codes.jurisdiction` et les deux
  colonnes de `vat_registrations` partent avec leur table ; le décompte des colonnes retirées passe de 13 à 14
  (`vat_rates.jurisdiction`). *Réversible.*
- **C-1c-dev-9** (81-1c, AC-17) — Le compte au rôle `ForeignVatPayable` se crée à l'écran dans
  `vat-codes.spec.ts` (dialogue de création du plan, rôle choisi par la valeur de l'entrée), plutôt que dans la spec
  de 81-5b, pour garder cette dernière telle que sa revue l'a close. *Réversible.*

#### Questions produit (81-1c, développement)

Aucune neuve. Q-1c-1, Q-1c-2, Q-1c-3, Q-1c-5, Q-1c-6 et Q-1c-8 restent ouvertes ; leurs propositions sont suivies.

### Story 81-1d — Le sélecteur de code TVA (fiche du 2026-12-05)

- **C-1d-1** (81-1d, ex C-1c-7) — Filtre par type de compte : `Revenue` → ventes, hors champ ; `Expense` → impôt
  préalable, acquisitions, corrections ; `Asset` → impôt préalable, acquisitions ; `Liability` → hors champ ; le reste sous
  « Autres codes… ». Réversible ; Q-1d-1.
- **C-1d-2** (81-1d) — Les codes d'une autre juridiction que `CH` vont sous « Autres codes… », la juridiction à la place
  du chiffre dans leur libellé. Sans effet tant qu'aucun code étranger n'existe. Réversible.
- **C-1d-3** (81-1d) — Un combobox au patron d'`AccountAutocomplete` (recherche, « Autres codes… », marques), non un
  `<select>` natif. Réversible.
- **C-1d-4** (81-1d) — Le taux et le chiffre du libellé viennent du serveur (`atDate` de `GET /vat-codes?date=`), chargés
  par un chargeur daté `CodesALaDate` au patron de `TauxALaDate`, jamais calculés à l'écran. Réversible.
- **C-1d-5** (81-1d) — Le champ du code par défaut d'un compte (81-5b) rend le sélecteur, sans méthode (le défaut n'est
  pas daté, C-5-25) ; sa valeur devient numérique et ses `data-testid` changent. Réversible ; Q-1d-2.
- **C-1d-6** (81-1d) — Le taux du libellé se formate par une fonction propre au module (« 8,1 % »), le formateur des
  articles rendant « 8.10% ». Réversible.
- **C-1d-7** (81-1d, validation P1) — Les options du sélecteur sont **groupées par genre** (ordre du serveur), comme les
  `<optgroup>` du dialogue des codes, et un genre préféré (`kind`) met son groupe en tête et filtre les principales à ce
  genre : dans le dialogue, une équivalence se cherche d'abord parmi les codes du genre du code édité, les autres sous
  « Autres codes… ». Alternative : liste plate sans genre (écartée : 27 codes sans repère, et la fiche de 81-1c annonce le
  groupement). Réversible.
- **C-1d-8** (81-1d, validation P1) — Deux valeurs gardées : `stored` (la valeur enregistrée, tirée du compte ou de la
  ligne ouverts) et `value` (la courante) ; une valeur non offerte (inactive, hors méthode) reste en tête, marquée. Reprend
  la règle de `vatDefaultOptions` (81-5b) : tirée de la seule valeur courante, l'option d'un code inactif disparaîtrait au
  premier autre choix. Réversible.
- **C-1d-9** (81-1d, validation P1) — Dans le dialogue des codes, une équivalence n'offre que des codes de la juridiction
  du code édité (`jurisdiction`) ; ailleurs, les codes étrangers restent sous « Autres codes… » (C-1d-2). Sans effet tant
  qu'aucun code étranger n'existe (C-1c-13). Réversible.
- **C-1d-10** (81-1d, validation P1) — Les clés neuves du sélecteur sont préfixées `vat-codes-` (contrainte de
  `lint-i18n-ownership`), « (inactif) » réemploie `vat-codes-inactive-mark`, et `vat-codes-equivalence-none` se retire
  quand plus rien ne la lit. Réversible (textes).
- **C-1d-11** (81-1d, validation P2) — Le texte du champ fermé porte la marque d'état de la valeur (« (inactif) »,
  « (hors méthode) »), par le prédicat unique `etatDuCode` que partagent la liste et le texte : le sélecteur absorbe ainsi
  le point « code inactif posé » de 81-5b (L-4). Alternative : marque dans la liste ouverte seulement (écartée : le défaut
  désactivé se verrait à l'ouverture, non à la lecture). Réversible.
- **C-1d-12** (81-1d, validation P2) — *Échap* liste ouverte est consommé par le sélecteur (le dialogue reste ouvert) ;
  « Autres codes… » est une option dont l'état se dit par son texte, non par `aria-expanded` ; « Aucune » n'est offerte
  que tant que la recherche est vide. Réversible.
- **C-1d-13** (81-1d, validation P3) — `CodesALaDate` gagne `recharger()` (relance à la date de la liste affichée, même
  déjà chargée), seul moyen de relire la liste après un enregistrement ; `charger(date)` et `chargerParDefaut()` gardent
  leur « rien à relancer ». Alternative : `charger(date)` qui relance toujours (écartée : plusieurs appels par date au
  rebond de la date d'une écriture, 81-5a). Réversible.
- **C-1d-14** (81-1d, validation P3) — Recherche : nom, description et code par sous-chaîne (sans casse ni accents),
  chiffre par début du nombre ; `tauxCourt` rend le nombre seul, le « % » et son espace sont dans le gabarit de chaque
  locale ; les principales sont de la juridiction `jurisdiction ?? 'CH'`. Alternatives : chiffre par sous-chaîne
  (écartée : « 0 » trouverait presque tout) ; « % » par `Intl` en style `percent` (écarté : division en `number`, et
  « 8,1% » sans espace en `fr-CH`). Réversible.

### Story 81-1d — développement (2026-12-05)

- **C-1d-15** (81-1d, développement) — Une recherche **désigne à la vue** son premier code trouvé
  (patron de 36-1, `AccountAutocomplete`) : *Entrée* choisit alors ce code, visiblement désigné ;
  champ vide ou sans recherche, rien n'est désigné et *Entrée* n'ouvre que la liste. Alternative :
  aucune désignation à la frappe (écartée : il faudrait *Flèche bas* après chaque recherche, à
  l'inverse du combobox des comptes). Réversible.
- **C-1d-16** (81-1d, développement) — `texteDeValeur` reçoit aussi `locale` (le libellé d'option
  formate le taux par la locale ; la signature de la fiche l'omettait). Le composant la lit par
  `i18nLocale()` ; les fonctions pures la reçoivent. Réversible.
- **C-1d-17** (81-1d, développement) — L'`id` du champ du code par défaut d'un compte est
  `account-{create|edit}-dialog-vat-default-vat-code`, égal à son `data-testid` (règle de l'AC-3,
  `{idPrefix}-vat-code`, avec l'`idPrefix` de l'AC-5) ; la fiche (AC-5, P4 L-1) écrivait aussi
  `{idPrefix}-vat-default-vat-code`, contradictoire avec l'égalité id = testid. Le `<label for>`
  vise cet `id`. Réversible.
- **C-1d-18** (81-1d, développement) — Les groupes d'options portent `{ kind, options }`, chaque
  option `{ code, inactive, horsMethode }` (la fiche écrivait `{ kind, codes }`) : la marque d'état
  voyage avec l'option, calculée une fois par `etatDuCode`. Une valeur gardée égale à `exclude`
  reste gardée (cas impossible côté serveur : une valeur enregistrée ne disparaît jamais).
  Réversible.
- **C-1d-19** (81-1d, développement) — Signe « % » des gabarits : « 8,1 % » (espace) en `fr-CH` et
  `de-CH`, « 8.1% » (sans espace) en `it-CH` et `en-CH` ; `tauxCourt` suit le séparateur de CLDR
  (`it-CH` écrit le point, comme `de-CH`). Réversible (textes).
- **C-1d-20** (81-1d, développement) — La liste s'ouvre au clic, à la frappe et au clavier, non à
  la prise de focus (un dialogue qui place le focus sur le champ n'ouvre pas la liste d'office) ;
  le texte du champ est sélectionné à la prise de focus, pour qu'une frappe le remplace. Réversible.
- **C-1d-21** (81-1d, développement) — Un banc de fixtures du jeu suisse
  (`jeu-suisse.test-helper.ts` : vingt-sept codes dans l'ordre du serveur, `atDate` à une date de
  2023 ou de 2024) partagé par les tests du module, du chargeur et du composant. Réversible.

- **C-1d-rp1-k** (81-1d, revue de code P1, M-1) — Le semis des quatre taux 2024 du préréglage E2E
  `with-company` (et de sa variante sans exercice) écrit désormais leur **catégorie**, en réemployant
  `DEFAULT_SWISS_RATES` (source unique, rendue `pub(crate)`), au lieu du défaut `'custom'` : sans elle,
  `atDate.rate` valait `null` dans la base E2E et rendait muets les E2E de taux (81-1d, 81-5a, Epic 82).
  Intégré à l'epic, non renvoyé en issue (décision de l'orchestrateur). La **juridiction n'est pas écrite**
  (défaut `'CH'`) : le semis sert aussi des tests montés sur un schéma antérieur à la colonne. Réversible.

#### Questions produit (81-1d)

- **Q-1d-1** *(ex Q-1c-4)* — Codes hors champ en tête pour un compte de passif. *Proposition suivie* : oui.
- **Q-1d-2** — Code par défaut d'un compte filtré par la méthode de l'année en cours ? *Proposition suivie* : non.

### Story 81-5a — mise à jour pour 81-1c, 81-1d, 81-4b, 81-5b (2026-12-05)

- **C-5a-u-1** (81-5a, mise à jour) — Deux listes de codes : les pages gardent la liste **sans date**
  (`listVatCodes()`, lot tolérant), qui décide de `hasActiveCode`, sert la fiche de l'écriture (code court et nom
  clair, sans taux ni chiffre) et le sélecteur tant que la liste datée n'est pas reçue ; le formulaire charge la liste
  **à la date de l'écriture** par `CodesALaDate` (81-1d), seulement colonne affichée, pour le libellé du sélecteur et le
  taux. *Contexte* : 81-1d demande la liste datée « au lieu de `listVatCodes()` sans date », mais une société sans code
  ne doit faire aucun appel neuf du formulaire (AC-1), et la page ne connaît pas la date du formulaire. *Alternatives* :
  la page instancie `CodesALaDate` et suit la date du formulaire (couplage page–formulaire) ; la fiche au sélecteur en
  lecture (taux et chiffre à la date de l'écriture : Q-5a-u-1). *Réversibilité* : totale (frontal).
- **C-5a-u-2** (81-5a, mise à jour ; application de C-0-7) — Le bouton « Ajouter la ligne de TVA » d'un groupe d'achat
  n'est pas offert quand l'écriture porte une ligne sans code sur le compte d'impôt préalable **désigné par le réglage de
  facturation** (`recoverableAccountId`), comme sur le compte du rôle. *Contexte* : les lignes de l'assistant restent
  sans code (C-0-7) ; si le compte désigné ne porte pas le rôle `VatRecoverable`, coder la charge à la main offrait une
  seconde ligne d'impôt préalable sur le compte du rôle (le défaut M-2 de la validation P6, rouvert par C-0-7).
  *Alternatives* : limite écrite seulement (TVA doublée d'un clic que l'avis « aucune ligne de TVA » invite à faire).
  *Réversibilité* : totale (fonction pure).
- **C-5a-u-3** (81-5a, mise à jour) — Sur un compte de rôle différé, le sélecteur de la ligne est désactivé (avec sa
  phrase `hint`) ; s'il porte déjà un code, il reste **actif** (le remède est « Aucune » ; un autre code choisi y serait
  refusé par le serveur, `VAT_BASE_LINE_ON_VAT_ACCOUNT`). *Contexte* : C-5-30 (b) offrait *Aucun* seul ; le sélecteur
  de 81-1d n'a pas ce mode. *Alternatives* : ajouter un mode « Aucune seule » au sélecteur (propriété de plus pour un cas
  rare). *Réversibilité* : totale.
- **C-5a-u-4** (81-5a, mise à jour) — Le bouton n'est offert que pour un code de juridiction `CH` ; un code étranger
  (fixtures seulement, C-1c-13) se code à la main, sa ligne de TVA sur un compte `Foreign*`. *Contexte* : 81-1c ajoute la
  juridiction et les rôles étrangers sans permettre de créer un code étranger. *Alternatives* : chercher le compte du
  rôle étranger (non singleton : plusieurs comptes possibles, aucun critère de choix). *Réversibilité* : totale.
- **C-5a-u-5** (81-5a, mise à jour) — Le taux du bouton et de l'écart se lit dans `atDate.rate` de la liste datée des
  codes (81-1c AC-12), non par le chargeur `TauxALaDate` de 81-2b, que le formulaire n'instancie plus. *Contexte* : un
  seul site de vérité, le même que le libellé du sélecteur (C-1d-4) ; un chargeur de moins. *Alternatives* : garder
  `TauxALaDate` en parallèle (deux lectures du même taux, risque d'écart). *Réversibilité* : totale.

- **C-5a-u-6** (81-5a, validation Pu1) — Sur une ligne dont le compte porte un rôle de TVA due ou d'impôt préalable
  (`isVatTaxRole`), le sélecteur reçoit `accountType = null` (aucun filtre par type de compte). *Contexte* : le filtre de
  81-1d range sous les principales d'un compte de passif le seul genre `outside` ; la ligne de TVA saisie sans code, que
  l'avis du bouton invite à coder, aurait caché `TVA` sous « Autres codes… ». *Alternatives* : laisser le filtre (remède
  à deux gestes) ; un mode du sélecteur (propriété de plus). *Réversibilité* : totale (frontal).
- **C-5a-u-7** (81-5a, validation Pu1) — La liste datée du formulaire ne se charge que colonne affichée (au montage si une
  ligne porte déjà un code, sinon à l'arrivée du statut qui affiche la colonne), jamais pour une société non inscrite dont
  le jeu est installé. *Contexte* : l'AC-2 la chargeait « aussi au montage », contre l'AC-1 (aucun appel neuf). *Alternatives* :
  la charger dès qu'un code est actif (un appel de plus pour toute société neuve). *Réversibilité* : totale.
- **C-5a-dev-1** (81-5a, développement) — L'état d'écran du code d'une ligne est `source` (`read` relu, `chosen` geste ou
  ligne ajoutée par le bouton, `proposed` proposition), `provenance` et `storedCodeId`, dans `LineVatDraft` ; « Aucune »
  laisse `codeId = null` avec `source = chosen` (la ligne n'est plus proposée). *Contexte* : la fiche dit « provenance,
  choisie » sans en fixer la forme. *Alternatives* : deux booléens. *Réversibilité* : totale (état d'écran, jamais envoyé).
- **C-5a-dev-2** (81-5a, développement) — `CodesALaDate.charger` rend la promesse du chargement lancé (ou `null`), pour que
  l'envoi attende la liste datée comme le statut et les propositions (AC-2). *Contexte* : le chargeur de 81-1d ne la rendait
  pas. *Alternatives* : attendre un changement d'`etat` par un effet. *Réversibilité* : totale (additif, appelants
  inchangés).
- **C-5a-r1-1** (81-5a, revue de code P1, H-1) — `groupFor` : à défaut d'autre ligne `base` du nouveau code, une ligne
  rejoint le plus petit groupe **orphelin** de ce code (groupe d'une ligne `tax` de ce code qui n'a plus aucune base),
  avant de chercher un numéro libre. *Contexte* : une base qui reprenait le code d'une ligne de TVA restée sans base
  (compte corrigé puis rétabli, code changé puis remis, ligne de TVA codée avant sa base) ouvrait un second groupe ;
  « Base déclarée » sous la ligne `tax` et le bouton sous la base menaient chacun à une TVA doublée. *Alternatives* :
  retirer d'office la ligne `tax` orpheline (contre l'AC-4 : jamais retirée d'office) ; un sélecteur de groupe à
  l'écran (geste de plus pour un cas rare). *Réversibilité* : totale (fonction pure, frontal).
- **C-5a-r1-2** (81-5a, revue de code P1, M-2) — La colonne « Code TVA » du formulaire passe à 28rem, et le champ du
  sélecteur porte en `title` son libellé complet (attribut ajouté à `VatCodeSelect`, sans propriété neuve : tous ses
  emplois en profitent). *Contexte* : le code court et le chiffre, qui distinguent deux codes au nom voisin, étaient
  coupés ; un champ `input` ne passe pas à la ligne. *Alternatives* : remplacer le champ par une zone qui passe à la
  ligne (changement du sélecteur de 81-1d, hors périmètre) ; une ligne de texte sous le champ (le formulaire n'écrit
  aucun libellé, AC-1). *Réversibilité* : totale (présentation).
- **C-5a-r2-1** (81-5a, revue de code P2, M-1) — Une ligne `tax` qui porte une **base déclarée** n'est jamais un groupe
  orphelin pour `groupFor` : n'est orphelin que le groupe d'une ligne `tax` du code, sans base dans l'écriture **et sans
  base déclarée**. *Contexte* : le serveur compare une telle ligne à sa seule base déclarée ; une base ajoutée qui la
  rejoignait perdait bouton et avis, et la base déclarée disparaissait de l'écran en restant envoyée (TVA absente sans
  signal). *Alternatives* : vider la base déclarée au rattachement (supprime une saisie). *Réversibilité* : totale
  (fonction pure, frontal).
- **C-5a-r2-2** (81-5a, revue de code P2, M-2) — La colonne « Code TVA » repasse de 28rem à 24rem (`w-96`), 18rem (`w-72`) avec la colonne du compte analytique, et le champ
  du compte (`AccountAutocomplete`) porte en `title` son libellé complet quand il en a un (additif : tous ses emplois
  en profitent). *Contexte* : à 1280 px, 28rem ne laissait au compte qu'environ 264 px, 88 px avec la colonne projet.
  *Alternatives* : largeur relative de la colonne (comportement moins prévisible). *Réversibilité* : totale
  (présentation).
  *(Annoté en revue de code P3 : C-5a-r2-1 est remplacé par C-0-12. Pour C-5a-r2-2, le `title` du champ du compte suit
  le seul libellé du compte choisi — non le texte tapé pendant la recherche — et reste absent sans compte (P3, L-3).)*

#### Questions produit (81-5a, mise à jour)

- **Q-5a-u-1** — La fiche de l'écriture doit-elle montrer, pour chaque code, le taux et le chiffre du formulaire à la
  date de l'écriture (comme le sélecteur), ou seulement le code et son nom clair ? *Proposition suivie* : le code et son
  nom clair (C-5a-u-1) ; le taux et le chiffre se lisent en modification, dans le sélecteur.
